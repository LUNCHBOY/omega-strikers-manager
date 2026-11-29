use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use os_core::{
    apply_match_xp_and_growth, apply_striker_training, apply_team_bonding,
    awakening_pool_for_striker, card_def, AwakeningId, CardId, CardOwner, ClubRoster, FocusOrder,
    MatchConfig, MatchPhase, MatchState, MoveTarget, PersistentStriker, RoleSlot, StrikerId,
    TeamSide, TrainingActivity,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimSpeed {
    Slow05x,
    Normal1x,
    Fast2x,
    Instant,
}

impl SimSpeed {
    pub const ALL: [SimSpeed; 4] = [
        SimSpeed::Slow05x,
        SimSpeed::Normal1x,
        SimSpeed::Fast2x,
        SimSpeed::Instant,
    ];

    pub fn multiplier(self) -> f32 {
        match self {
            SimSpeed::Slow05x => 0.5,
            SimSpeed::Normal1x => 1.0,
            SimSpeed::Fast2x => 2.0,
            SimSpeed::Instant => 100.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            SimSpeed::Slow05x => "0.5x",
            SimSpeed::Normal1x => "1x",
            SimSpeed::Fast2x => "2x",
            SimSpeed::Instant => "Max",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClubHubTab {
    Training,
    DeckBuilder,
    Matchup,
}

impl ClubHubTab {
    pub const ALL: [ClubHubTab; 3] = [
        ClubHubTab::Training,
        ClubHubTab::DeckBuilder,
        ClubHubTab::Matchup,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ClubHubTab::Training => "1. TRAINING & STATS",
            ClubHubTab::DeckBuilder => "2. DECK BUILDER",
            ClubHubTab::Matchup => "3. MATCHUP & RULES",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DraftPrompt {
    Awakening { slot: RoleSlot },
    Card { slot: RoleSlot },
}

#[derive(Resource)]
pub struct MatchResource {
    pub club: ClubRoster,
    pub match_state: MatchState,
    pub sim_speed: SimSpeed,
    pub seed: u64,
    pub lineup_index: usize,
    pub awakenings_enabled: bool,
    pub striker_archetypes: [usize; 6],
    pub player_focus_orders: [FocusOrder; 3],
    pub seen_event_count: usize,
    pub pending_card_uid: Option<u64>,
    pub hand_dirty: bool,
    pub draft_open: bool,
    pub draft_queue: VecDeque<DraftPrompt>,
    pub card_choices: [CardId; 3],
    pub awakening_choices: [AwakeningId; 3],
    pub draft_dirty: bool,
    pub setup_open: bool,
    pub club_hub_tab: ClubHubTab,
    pub deck_builder_slot: RoleSlot,
    pub setup_dirty: bool,
    pub scoreboard_open: bool,
    pub scoreboard_dirty: bool,
    pub scoreboard_refresh_timer: f32,
    pub tab_pressed_at: Option<f32>,
    pub hovered_drill: Option<(RoleSlot, TrainingActivity)>,
    pub last_training_banner: Option<String>,
    pub match_xp_awarded: bool,
    pub post_match_timer: Option<f32>,
}

pub fn striker_slot_idx(id: StrikerId) -> usize {
    match id {
        StrikerId::Juliette => 0,
        StrikerId::Dubu => 1,
        StrikerId::Kai => 2,
        StrikerId::Estelle => 3,
        StrikerId::Era => 4,
        StrikerId::X => 5,
    }
}

fn lcg_next(state: &mut u64) -> usize {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*state >> 32) as usize
}

fn roll_three_cards_for_striker(ps: &PersistentStriker, seed: u64) -> [CardId; 3] {
    let pool = ps.draftable_archetype_cards();
    let len = pool.len().max(1);
    let mut state = seed ^ 0x9E37_79B9_7F4A_7C15 ^ (ps.deck.len() as u64 * 17);
    let i0 = lcg_next(&mut state) % len;
    let mut i1 = (i0 + 4 + (lcg_next(&mut state) % 3)) % len;
    if len > 1 && i1 == i0 {
        i1 = (i0 + 1) % len;
    }
    let mut i2 = (i1 + 4 + (lcg_next(&mut state) % 3)) % len;
    if len > 2 && (i2 == i0 || i2 == i1) {
        i2 = (0..len).find(|&i| i != i0 && i != i1).unwrap_or(0);
    }
    [pool[i0], pool[i1], pool[i2]]
}

fn roll_three_awakenings_for_striker(ps: &PersistentStriker, seed: u64) -> [AwakeningId; 3] {
    let full = awakening_pool_for_striker(ps.id);
    let available: Vec<AwakeningId> = full
        .iter()
        .copied()
        .filter(|a| !ps.awakenings.contains(a))
        .collect();
    let pool: &[AwakeningId] = if available.len() >= 3 {
        &available
    } else {
        full
    };
    let mut state = seed ^ 0xA5A5_5A5A_1234_5678 ^ (ps.awakenings.len() as u64 * 29);
    let len = pool.len();
    let i0 = lcg_next(&mut state) % len;
    let mut i1 = (i0 + 1 + (lcg_next(&mut state) % (len - 1).max(1))) % len;
    if len > 1 && i1 == i0 {
        i1 = (i0 + 1) % len;
    }
    let mut i2 = (i1 + 1 + (lcg_next(&mut state) % (len - 1).max(1))) % len;
    if len > 2 && (i2 == i0 || i2 == i1) {
        i2 = (0..len).find(|&i| i != i0 && i != i1).unwrap_or(0);
    }
    [pool[i0], pool[i1], pool[i2]]
}

fn lineups_for_index(lineup_index: usize) -> ([StrikerId; 3], [StrikerId; 3]) {
    if lineup_index % 2 == 0 {
        (
            [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette],
            [StrikerId::Era, StrikerId::Kai, StrikerId::X],
        )
    } else {
        (
            [StrikerId::Era, StrikerId::Kai, StrikerId::X],
            [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette],
        )
    }
}

impl MatchResource {
    pub fn archetype_index(&self, id: StrikerId) -> usize {
        self.striker_archetypes[striker_slot_idx(id)] % 3
    }

    pub fn archetype_name(&self, id: StrikerId) -> String {
        os_core::striker_archetype_names(id)[self.archetype_index(id)].clone()
    }

    fn apply_archetypes_to_club(&mut self) {
        let archetypes = self.striker_archetypes;
        let awk_on = self.awakenings_enabled;
        for ps in &mut self.club.strikers {
            ps.unlock_all_tiers();
            let arch = archetypes[striker_slot_idx(ps.id)] % 3;
            ps.deck = os_core::build_archetype_preset_deck(ps.id, arch);
            if !awk_on {
                ps.awakenings.clear();
            }
        }
    }

    fn opponent_archetype_decks(&self, opp_ids: [StrikerId; 3]) -> [Option<Vec<CardId>>; 3] {
        [
            Some(os_core::build_archetype_preset_deck(
                opp_ids[0],
                self.archetype_index(opp_ids[0]),
            )),
            Some(os_core::build_archetype_preset_deck(
                opp_ids[1],
                self.archetype_index(opp_ids[1]),
            )),
            Some(os_core::build_archetype_preset_deck(
                opp_ids[2],
                self.archetype_index(opp_ids[2]),
            )),
        ]
    }

    pub fn new() -> Self {
        let seed = 2026;
        let lineup_index = 0;
        let striker_archetypes = [0_usize; 6];
        let (player_ids, opp_ids) = lineups_for_index(lineup_index);
        let mut club = ClubRoster::new("Team SSR", player_ids);
        for ps in &mut club.strikers {
            ps.unlock_all_tiers();
            ps.deck = os_core::build_archetype_preset_deck(ps.id, 0);
        }
        let opp_decks = [
            Some(os_core::build_archetype_preset_deck(opp_ids[0], 0)),
            Some(os_core::build_archetype_preset_deck(opp_ids[1], 0)),
            Some(os_core::build_archetype_preset_deck(opp_ids[2], 0)),
        ];
        let mut match_state = MatchState::new_from_club_with_rivals(
            &club,
            opp_ids,
            &opp_decks,
            false,
            seed,
            MatchConfig::default(),
        );
        match_state.arena.hitstop_enabled = true;
        let player_focus_orders = [
            FocusOrder::default_for_role(RoleSlot::Goalie),
            FocusOrder::default_for_role(RoleSlot::Midfield),
            FocusOrder::default_for_role(RoleSlot::Striker),
        ];
        let seen_event_count = match_state.events.len();
        let card_choices =
            roll_three_cards_for_striker(&club.strikers[RoleSlot::Striker.index()], seed);
        let awakening_choices =
            roll_three_awakenings_for_striker(&club.strikers[RoleSlot::Striker.index()], seed);

        Self {
            club,
            match_state,
            sim_speed: SimSpeed::Normal1x,
            seed,
            lineup_index,
            awakenings_enabled: false,
            striker_archetypes,
            player_focus_orders,
            seen_event_count,
            pending_card_uid: None,
            hand_dirty: true,
            draft_open: false,
            draft_queue: VecDeque::new(),
            card_choices,
            awakening_choices,
            draft_dirty: true,
            setup_open: false,
            club_hub_tab: ClubHubTab::Training,
            deck_builder_slot: RoleSlot::Striker,
            setup_dirty: true,
            scoreboard_open: false,
            scoreboard_dirty: true,
            scoreboard_refresh_timer: 0.0,
            tab_pressed_at: None,
            hovered_drill: None,
            last_training_banner: None,
            match_xp_awarded: false,
            post_match_timer: None,
        }
    }

    fn refresh_current_choices(&mut self, salt: u64) {
        let Some(&prompt) = self.draft_queue.front() else {
            return;
        };
        match prompt {
            DraftPrompt::Awakening { slot } => {
                self.awakening_choices = roll_three_awakenings_for_striker(
                    &self.club.strikers[slot.index()],
                    self.seed + salt,
                );
            }
            DraftPrompt::Card { slot } => {
                self.card_choices = roll_three_cards_for_striker(
                    &self.club.strikers[slot.index()],
                    self.seed + salt,
                );
            }
        }
    }

    pub fn reset_match(&mut self, next_seed: u64, next_lineup: usize, rebuild_club: bool) {
        self.seed = next_seed;
        self.lineup_index = next_lineup;
        let (player_ids, opp_ids) = lineups_for_index(next_lineup);
        if rebuild_club {
            let club_name = if next_lineup % 2 == 0 {
                "Team SSR"
            } else {
                "Clarion Rivals"
            };
            self.club = ClubRoster::new(club_name, player_ids);
            self.apply_archetypes_to_club();
        }
        let opp_decks = self.opponent_archetype_decks(opp_ids);
        self.match_state = MatchState::new_from_club_with_rivals(
            &self.club,
            opp_ids,
            &opp_decks,
            self.awakenings_enabled,
            next_seed,
            MatchConfig::default(),
        );
        for slot in RoleSlot::ALL {
            self.match_state
                .set_focus_order(TeamSide::Player, slot, self.player_focus_orders[slot.index()]);
        }
        self.match_state.arena.hitstop_enabled = self.sim_speed != SimSpeed::Instant;
        self.seen_event_count = self.match_state.events.len();
        self.pending_card_uid = None;
        self.scoreboard_open = false;
        self.scoreboard_dirty = true;
        self.hovered_drill = None;
        self.last_training_banner = None;
        self.match_xp_awarded = false;
        self.post_match_timer = None;
        self.setup_dirty = true;
        self.hand_dirty = true;
    }

    pub fn start_next_match(&mut self) {
        self.setup_open = false;
        self.last_training_banner = None;
        self.post_match_timer = None;
        let next_seed = self.seed + 13;
        let lineup = self.lineup_index;
        self.reset_match(next_seed, lineup, false);
    }

    pub fn swap_trio_matchup(&mut self) {
        let next_lineup = (self.lineup_index + 1) % 2;
        let next_seed = self.seed + 7;
        self.reset_match(next_seed, next_lineup, true);
        self.draft_queue.clear();
        self.draft_open = false;
        self.draft_dirty = true;
        self.setup_dirty = true;
    }

    pub fn toggle_setup(&mut self) {
        self.setup_open = !self.setup_open;
        if self.setup_open {
            self.pending_card_uid = None;
            self.draft_open = false;
            self.post_match_timer = None;
            self.draft_dirty = true;
            self.hand_dirty = true;
        }
        self.setup_dirty = true;
    }

    pub fn close_setup(&mut self) {
        if self.setup_open {
            self.setup_open = false;
            self.setup_dirty = true;
            self.hand_dirty = true;
        }
    }

    pub fn set_player_focus(&mut self, slot: RoleSlot, order: FocusOrder) {
        self.player_focus_orders[slot.index()] = order;
        self.match_state
            .set_focus_order(TeamSide::Player, slot, order);
        self.hand_dirty = true;
        self.setup_dirty = true;
    }

    pub fn train_striker(&mut self, slot: RoleSlot, activity: TrainingActivity) -> bool {
        if self.club.training_points == 0 {
            return false;
        }
        self.club.training_points -= 1;
        let unlocked = apply_striker_training(&mut self.club.strikers[slot.index()], activity);
        self.match_state.sync_from_club(&self.club);
        let st = self.match_state.arena.striker(TeamSide::Player, slot);
        let d = st.derived();
        let name = os_core::striker_template(st.id).name;
        let impact = match activity {
            TrainingActivity::ResilienceConditioning => {
                format!("+8 RES, +2 END · {:.0} MAX STAGGER · {:.0}% POISE", d.max_stagger, d.knockback_resist * 100.0)
            }
            TrainingActivity::PowerTraining => {
                format!("+8 PWR, +2 RES · {:.0} SHOT · {:.2}x HIT FORCE", d.core_hit_speed, d.power_mult)
            }
            TrainingActivity::EnduranceDrills => {
                format!("+8 END, +2 WIT · {:.0} MAX STAM · {:.0}/s REGEN", d.max_stamina, d.stamina_regen_per_step / 1.32)
            }
            TrainingActivity::SpeedWork => {
                format!("+8 SPD, +2 END · {:.0} MOVE SPD · {:.2}x DASH REACH", d.move_speed, d.mobility_range_mult)
            }
            TrainingActivity::WitFilmStudy => {
                format!("+8 WIT, +2 SPD · {:.2}s READ · {:.2}s STRIKE CD", d.lead_prediction_secs, d.strike_cooldown)
            }
            TrainingActivity::TeamBonding => {
                "+3 ALL STATS & +35 XP".to_string()
            }
        };
        self.last_training_banner = Some(format!(
            "{} · {} DRILL · {}",
            name.to_uppercase(),
            activity.label().to_uppercase(),
            impact
        ));
        let step = self.match_state.step_number;
        let extra = if unlocked.is_empty() {
            String::new()
        } else {
            format!(" (Unlocked {} card!)", unlocked.len())
        };
        self.match_state.events.push(os_core::SimEvent {
            step,
            message: format!("DRILL: {} trained {}{}", name, activity.label(), extra),
            world_pos: None,
            tag: os_core::EventTag::Info,
        });
        self.setup_dirty = true;
        self.hand_dirty = true;
        true
    }

    pub fn train_team_bonding(&mut self) -> bool {
        if self.club.training_points == 0 {
            return false;
        }
        self.club.training_points -= 1;
        let unlocked = apply_team_bonding(&mut self.club);
        self.match_state.sync_from_club(&self.club);
        self.last_training_banner = Some(
            "SQUAD BONDING COMPLETE: +3 ALL STATS & +35 XP TO ALL 3 STRIKERS!".to_string(),
        );
        let step = self.match_state.step_number;
        let extra = if unlocked.is_empty() {
            String::new()
        } else {
            format!(" (+{} squad card unlock)", unlocked.len())
        };
        self.match_state.events.push(os_core::SimEvent {
            step,
            message: format!("SQUAD BONDING: +3 ALL STATS +35 XP{}", extra),
            world_pos: None,
            tag: os_core::EventTag::Info,
        });
        self.setup_dirty = true;
        self.hand_dirty = true;
        true
    }

    pub fn remove_card_from_striker_deck(&mut self, slot: RoleSlot, card_idx: usize) -> bool {
        let deck = &mut self.club.strikers[slot.index()].deck;
        if deck.len() <= 5 || card_idx >= deck.len() {
            return false;
        }
        let removed = deck.remove(card_idx);
        let updated = deck.clone();
        self.match_state
            .replace_striker_deck(TeamSide::Player, slot, &updated);
        let step = self.match_state.step_number;
        self.match_state.events.push(os_core::SimEvent {
            step,
            message: format!(
                "DECK: Removed {} from {}",
                card_def(removed, CardOwner::Striker(slot)).name,
                os_core::striker_template(self.club.strikers[slot.index()].id).name
            ),
            world_pos: None,
            tag: os_core::EventTag::Info,
        });
        self.setup_dirty = true;
        true
    }

    pub fn add_card_to_striker_deck(&mut self, slot: RoleSlot, card_id: CardId) -> bool {
        let ps = &mut self.club.strikers[slot.index()];
        if ps.deck.len() >= 14 {
            return false;
        }
        let copies = ps.deck.iter().filter(|&&c| c == card_id).count();
        if copies >= 4 {
            return false;
        }
        ps.deck.push(card_id);
        let updated = ps.deck.clone();
        let name = os_core::striker_template(ps.id).name;
        self.match_state
            .replace_striker_deck(TeamSide::Player, slot, &updated);
        let step = self.match_state.step_number;
        self.match_state.events.push(os_core::SimEvent {
            step,
            message: format!(
                "DECK: Added {} to {} ({}/10)",
                card_def(card_id, CardOwner::Striker(slot)).name,
                name,
                updated.len()
            ),
            world_pos: None,
            tag: os_core::EventTag::Info,
        });
        self.setup_dirty = true;
        true
    }

    pub fn set_striker_archetype(&mut self, team: TeamSide, slot: RoleSlot, arch_idx: usize) {
        let sid = self.match_state.arena.striker(team, slot).id;
        let sidx = striker_slot_idx(sid);
        let arch = arch_idx % 3;
        if self.striker_archetypes[sidx] == arch {
            return;
        }
        self.striker_archetypes[sidx] = arch;
        let new_deck = os_core::build_archetype_preset_deck(sid, arch);
        if team == TeamSide::Player {
            self.club.strikers[slot.index()].deck = new_deck.clone();
        }
        self.match_state
            .replace_striker_deck(team, slot, &new_deck);
        let step = self.match_state.step_number;
        self.match_state.events.push(os_core::SimEvent {
            step,
            message: format!(
                "{} ({}) switched to {} archetype!",
                os_core::striker_template(sid).name,
                if team == TeamSide::Player { "Club" } else { "Rival" },
                os_core::striker_archetype_names(sid)[arch]
            ),
            world_pos: None,
            tag: os_core::EventTag::Info,
        });
        self.pending_card_uid = None;
        self.hand_dirty = true;
        self.setup_dirty = true;
    }

    pub fn cycle_striker_archetype(&mut self, team: TeamSide, slot: RoleSlot) {
        let sid = self.match_state.arena.striker(team, slot).id;
        let next = (self.archetype_index(sid) + 1) % 3;
        self.set_striker_archetype(team, slot, next);
    }

    pub fn toggle_awakenings(&mut self) {
        self.awakenings_enabled = !self.awakenings_enabled;
        let step = self.match_state.step_number;
        if !self.awakenings_enabled {
            for ps in &mut self.club.strikers {
                ps.awakenings.clear();
            }
            for s in &mut self.match_state.arena.strikers {
                s.awakenings.clear();
            }
            self.draft_queue
                .retain(|p| matches!(p, DraftPrompt::Card { .. }));
            if self.draft_queue.is_empty() {
                self.draft_open = false;
            }
            self.match_state.events.push(os_core::SimEvent {
                step,
                message: "Awakenings toggled OFF.".to_string(),
                world_pos: None,
                tag: os_core::EventTag::Info,
            });
        } else {
            self.match_state.events.push(os_core::SimEvent {
                step,
                message: "Awakenings toggled ON (click Draft Card to draft Awakenings).".to_string(),
                world_pos: None,
                tag: os_core::EventTag::Info,
            });
        }
        self.draft_dirty = true;
        self.setup_dirty = true;
    }

    pub fn pick_draft_choice(&mut self, choice_idx: usize) {
        let Some(prompt) = self.draft_queue.pop_front() else {
            self.draft_open = false;
            self.draft_dirty = true;
            return;
        };

        match prompt {
            DraftPrompt::Awakening { slot } => {
                if let Some(&awk) = self.awakening_choices.get(choice_idx) {
                    let ps = &mut self.club.strikers[slot.index()];
                    if !ps.awakenings.contains(&awk) {
                        ps.awakenings.push(awk);
                    }
                    let arena_st = self.match_state.arena.striker_mut(TeamSide::Player, slot);
                    if !arena_st.awakenings.contains(&awk) {
                        arena_st.awakenings.push(awk);
                    }
                    os_core::match_sim::apply_step_start_awakenings(
                        &mut self.match_state.arena,
                        false,
                    );
                }
            }
            DraftPrompt::Card { slot } => {
                if let Some(&picked) = self.card_choices.get(choice_idx) {
                    let ps = &mut self.club.strikers[slot.index()];
                    if ps.deck.len() < 10 {
                        ps.deck.push(picked);
                    } else if let Some(last) = ps.deck.last_mut() {
                        *last = picked;
                    }
                    let updated = ps.deck.clone();
                    self.match_state
                        .replace_striker_deck(TeamSide::Player, slot, &updated);
                    if self.club.draft_picks_available > 0 {
                        self.club.draft_picks_available -= 1;
                    }
                }
            }
        }

        if self.draft_queue.is_empty() {
            self.draft_open = false;
        } else {
            self.refresh_current_choices(
                self.match_state.step_number as u64 * 31 + choice_idx as u64,
            );
        }
        self.draft_dirty = true;
        self.hand_dirty = true;
        self.setup_dirty = true;
    }

    pub fn skip_draft_pick(&mut self) {
        self.draft_queue.pop_front();
        if self.draft_queue.is_empty() {
            self.draft_open = false;
        } else {
            self.refresh_current_choices(self.draft_queue.len() as u64 * 73 + 17);
        }
        self.draft_dirty = true;
    }

    pub fn close_draft(&mut self) {
        self.draft_open = false;
        self.draft_dirty = true;
    }

    pub fn open_single_draft_pick(&mut self) {
        if self.draft_queue.is_empty() {
            self.draft_queue = if self.awakenings_enabled {
                VecDeque::from([
                    DraftPrompt::Awakening {
                        slot: RoleSlot::Striker,
                    },
                    DraftPrompt::Card {
                        slot: RoleSlot::Striker,
                    },
                    DraftPrompt::Awakening {
                        slot: RoleSlot::Midfield,
                    },
                    DraftPrompt::Card {
                        slot: RoleSlot::Midfield,
                    },
                    DraftPrompt::Awakening {
                        slot: RoleSlot::Goalie,
                    },
                    DraftPrompt::Card {
                        slot: RoleSlot::Goalie,
                    },
                ])
            } else {
                VecDeque::from([
                    DraftPrompt::Card {
                        slot: RoleSlot::Striker,
                    },
                    DraftPrompt::Card {
                        slot: RoleSlot::Midfield,
                    },
                    DraftPrompt::Card {
                        slot: RoleSlot::Goalie,
                    },
                ])
            };
        }
        self.setup_open = false;
        self.setup_dirty = true;
        self.draft_open = true;
        self.refresh_current_choices(self.match_state.step_number as u64 * 19 + 11);
        self.draft_dirty = true;
    }
}

pub fn advance_match_system(
    mut commands: Commands,
    mut app_exit: EventWriter<AppExit>,
    time: Res<Time>,
    mut res: ResMut<MatchResource>,
    mut editor: ResMut<crate::editor::EditorState>,
    vfx_tracker: Res<crate::vfx::VfxTracker>,
) {
    static UPDATE_FRAME_COUNT: AtomicU32 = AtomicU32::new(0);
    let rendered_frames = UPDATE_FRAME_COUNT.fetch_add(1, Ordering::Relaxed);

    static OPEN_CLUB_TEST_DONE: AtomicBool = AtomicBool::new(false);
    if std::env::var_os("OS_OPEN_CLUB_HUB_TEST").is_some()
        && !OPEN_CLUB_TEST_DONE.load(Ordering::Relaxed)
        && time.elapsed_secs() > 0.25
    {
        OPEN_CLUB_TEST_DONE.store(true, Ordering::Relaxed);
        res.club_hub_tab = ClubHubTab::Training;
        res.setup_open = true;
        res.setup_dirty = true;
        res.hand_dirty = true;
    }

    static UI_SHOWCASE_DONE: AtomicBool = AtomicBool::new(false);
    if let Ok(mode) = std::env::var("OS_UI_SHOWCASE") {
        if !UI_SHOWCASE_DONE.load(Ordering::Relaxed)
            && rendered_frames >= 4
            && time.elapsed_secs() > 0.25
        {
            UI_SHOWCASE_DONE.store(true, Ordering::Relaxed);
            match mode.as_str() {
                "huddle" => {
                    res.set_player_focus(RoleSlot::Striker, FocusOrder::Scoring);
                    res.set_player_focus(RoleSlot::Midfield, FocusOrder::Combos);
                    let hand = res.match_state.player_coach.deck.hand.clone();
                    for inst in hand {
                        let def = inst.def();
                        if def.owner == CardOwner::Manager
                            && def.target_rule.is_valid_target(
                                TeamSide::Player,
                                def.owner,
                                MoveTarget::None,
                                &res.match_state.arena,
                            )
                        {
                            let _ = res.match_state.play_coach_card(
                                TeamSide::Player,
                                inst.uid,
                                MoveTarget::None,
                            );
                            break;
                        }
                    }
                    res.hand_dirty = true;
                }
                "club_training" => {
                    res.club.training_points = 8;
                    res.train_striker(RoleSlot::Striker, TrainingActivity::PowerTraining);
                    res.club_hub_tab = ClubHubTab::Training;
                    res.setup_open = true;
                    res.setup_dirty = true;
                    res.hand_dirty = true;
                }
                "club_deck" => {
                    res.club_hub_tab = ClubHubTab::DeckBuilder;
                    res.deck_builder_slot = RoleSlot::Striker;
                    res.setup_open = true;
                    res.setup_dirty = true;
                    res.hand_dirty = true;
                }
                "club_matchup" => {
                    res.club_hub_tab = ClubHubTab::Matchup;
                    res.setup_open = true;
                    res.setup_dirty = true;
                    res.hand_dirty = true;
                }
                "draft" => {
                    res.open_single_draft_pick();
                }
                "scoreboard" => {
                    let ms = &mut res.match_state;
                    ms.arena.player_score = 2;
                    ms.arena.opponent_score = 1;
                    let s0 = ms.arena.striker_mut(TeamSide::Player, RoleSlot::Striker);
                    s0.contribution.goals = 2;
                    s0.contribution.core_strikes = 14;
                    s0.contribution.player_hits = 9;
                    s0.contribution.damage_dealt = 840.0;
                    s0.contribution.knockouts = 1;
                    let m0 = ms.arena.striker_mut(TeamSide::Player, RoleSlot::Midfield);
                    m0.contribution.assists = 2;
                    m0.contribution.core_strikes = 18;
                    m0.contribution.barriers_broken = 2;
                    m0.contribution.damage_dealt = 620.0;
                    let g0 = ms.arena.striker_mut(TeamSide::Player, RoleSlot::Goalie);
                    g0.contribution.saves = 7;
                    g0.contribution.core_strikes = 11;
                    let r2 = ms.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker);
                    r2.contribution.goals = 1;
                    r2.contribution.knockouts = 2;
                    r2.contribution.player_hits = 12;
                    r2.contribution.damage_dealt = 1120.0;
                    res.scoreboard_open = true;
                    res.scoreboard_dirty = true;
                    res.setup_open = false;
                    res.setup_dirty = true;
                    res.hand_dirty = true;
                }
                "ko_banner" => {
                    res.match_state.commit_huddle_and_kickoff();
                    let ko_pos = Vec2::new(410.0, -os_core::ARENA_HALF_H + 26.0);
                    res.match_state.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = ko_pos;
                    res.match_state.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos =
                        Vec2::new(385.0, -os_core::ARENA_HALF_H + 82.0);
                    res.match_state.arena.last_ko_info = Some(os_core::KoCelebrationInfo {
                        attacker_team: TeamSide::Player,
                        attacker_id: StrikerId::Juliette,
                        attacker_slot: RoleSlot::Striker,
                        attacker_name: "Juliette".to_string(),
                        victim_id: StrikerId::X,
                        victim_name: "X".to_string(),
                        assister_id: Some(StrikerId::Estelle),
                        assister_name: Some("Estelle".to_string()),
                        ko_pos,
                    });
                    res.match_state.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).ko_timer = 20.0;
                    let step = res.match_state.step_number;
                    res.match_state.events.push(os_core::SimEvent {
                        step,
                        message: "KO! Juliette knocked out X!".to_string(),
                        world_pos: Some(ko_pos),
                        tag: os_core::EventTag::Knockout,
                    });
                    res.hand_dirty = true;
                }
                "action_vfx" => {
                    res.match_state.commit_huddle_and_kickoff();
                    let arena = &mut res.match_state.arena;
                    // Juliette mid-air SlamDown leaping toward X + landing crater ring ahead
                    let jul_start = Vec2::new(-50.0, 50.0);
                    let jul_end = Vec2::new(205.0, 15.0);
                    {
                        let jul = arena.striker_mut(TeamSide::Player, RoleSlot::Striker);
                        jul.pos = jul_start.lerp(jul_end, 0.48);
                        jul.facing = (jul_end - jul_start).normalize();
                        jul.last_cast_card = Some(CardId::JulietteSlamDown);
                        jul.last_cast_dir = jul.facing;
                        jul.cards_cast_count = 1;
                        jul.active_leap = Some(os_core::LeapMotion {
                            card_id: CardId::JulietteSlamDown,
                            start_pos: jul_start,
                            end_pos: jul_end,
                            elapsed: 0.16,
                            duration: 0.34,
                            apex_height: 126.0,
                            radius: 112.0,
                            damage: 0.0,
                            knockback: 0.0,
                            core_speed: 0.0,
                            spawn_creation: false,
                            burn_aoe: 0.0,
                            ignite_core: true,
                            slam_on_land: true,
                            swap_stance_on_land: true,
                            track_target: None,
                        });
                    }
                    // X burned & staggered near landing zone
                    {
                        let x_st = arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker);
                        x_st.pos = Vec2::new(218.0, 18.0);
                        x_st.facing = Vec2::NEG_X;
                        x_st.add_burn(50.0, 4.0);
                        x_st.add_status(os_core::StatusKind::Staggered, 2.0, 1.0);
                    }
                    // Estelle winding up Sniper Charged Shot corridor through a Reflection Prism & Kai winding up Fire Barrage
                    let est_pos = Vec2::new(-220.0, -135.0);
                    let est_prism = Vec2::new(10.0, -70.0);
                    let est_aim = est_prism;
                    {
                        let est = arena.striker_mut(TeamSide::Player, RoleSlot::Midfield);
                        est.pos = est_pos;
                        est.facing = (est_aim - est_pos).normalize();
                        est.windup_card = Some((CardId::EstelleChargedShot, MoveTarget::Core));
                        est.windup_duration = 0.46;
                        est.windup_timer = 0.18;
                        est.windup_aim_pos = est_aim;
                        est.last_cast_card = Some(CardId::EstelleChargedShot);
                        est.last_cast_dir = est.facing;
                        est.cards_cast_count = 1;
                    }
                    let prism_id = arena.alloc_id();
                    let u_in = (est_prism - est_pos).normalize();
                    let u_out = (Vec2::new(420.0, 20.0) - est_prism).normalize();
                    arena.reflection_prisms.push(os_core::ReflectionPrism {
                        id: prism_id,
                        owner_team: TeamSide::Player,
                        owner_slot: RoleSlot::Midfield,
                        pos: est_prism,
                        facet_normal: (u_out - u_in).normalize_or(Vec2::new(-u_in.y, u_in.x)),
                        out_dir: u_out,
                        radius: 32.0,
                        remaining: 6.0,
                        max_duration: 9.0,
                    });
                    let kai_pos = Vec2::new(340.0, -195.0);
                    let kai_aim = Vec2::new(-80.0, -155.0);
                    {
                        let kai = arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield);
                        kai.pos = kai_pos;
                        kai.facing = (kai_aim - kai_pos).normalize();
                        kai.windup_card = Some((CardId::KaiFireBarrage, MoveTarget::Core));
                        kai.windup_duration = 0.36;
                        kai.windup_timer = 0.14;
                        kai.windup_aim_pos = kai_aim;
                        kai.last_cast_card = Some(CardId::KaiFireBarrage);
                        kai.last_cast_dir = kai.facing;
                        kai.cards_cast_count = 1;
                    }
                    // Dubu winding up Frost/Heavy AoE in Player Goalie crease
                    {
                        let dubu = arena.striker_mut(TeamSide::Player, RoleSlot::Goalie);
                        dubu.windup_card = Some((CardId::DubuGreatWall, MoveTarget::None));
                        dubu.windup_duration = 0.46;
                        dubu.windup_timer = 0.20;
                        dubu.windup_aim_pos = dubu.pos + Vec2::new(120.0, 0.0);
                    }
                    // Persistent lingering zones for VFX showcase: Fire Ring, Fire Wall, Ignition Zone, Fire Trail
                    let ring_id = arena.alloc_id();
                    arena.fire_rings.push(os_core::arena::FireRingZone {
                        id: ring_id,
                        owner_team: TeamSide::Player,
                        owner_slot: RoleSlot::Striker,
                        center: Vec2::new(-310.0, 195.0),
                        radius: 118.0,
                        thickness: 32.0,
                        remaining: 2.6,
                        max_duration: 3.0,
                        burn_on_cross: 20.0,
                        hit_cooldowns: Vec::new(),
                    });
                    let wall_id = arena.alloc_id();
                    arena.fire_walls.push(os_core::arena::FireWallLine {
                        id: wall_id,
                        owner_team: TeamSide::Opponent,
                        owner_slot: RoleSlot::Midfield,
                        center: Vec2::new(145.0, -195.0),
                        normal: Vec2::NEG_X,
                        p0: Vec2::new(145.0, -295.0),
                        p1: Vec2::new(145.0, -95.0),
                        thickness: 34.0,
                        remaining: 2.8,
                        max_duration: 3.2,
                    });
                    let zone_id = arena.alloc_id();
                    arena.ignition_zones.push(os_core::arena::IgnitionZone {
                        id: zone_id,
                        owner_team: TeamSide::Opponent,
                        owner_slot: RoleSlot::Midfield,
                        center: Vec2::new(315.0, 195.0),
                        cast_dir: Vec2::NEG_X,
                        radius: 105.0,
                        fuse_remaining: 0.0,
                        fuse_duration: 0.65,
                        linger_remaining: 1.4,
                        linger_duration: 1.6,
                        ignited: true,
                        damage: 0.0,
                        knockback: 0.0,
                        core_speed: 0.0,
                        burn_stacks: 0.0,
                        hit_enemies: Vec::new(),
                    });
                    let trail_id = arena.alloc_id();
                    arena.fire_trails.push(os_core::arena::FireTrailPatch {
                        id: trail_id,
                        owner_team: TeamSide::Opponent,
                        owner_slot: RoleSlot::Midfield,
                        pos: Vec2::new(385.0, -195.0),
                        radius: 56.0,
                        remaining: 1.8,
                        max_duration: 2.2,
                        burn_stacks: 15.0,
                    });

                    // Active hitbox-fitted cast flashes across Laser, 180° Arc, Corridor Punch, and ShockRing
                    arena.beams.push(os_core::BeamFlash {
                        from: est_pos,
                        to: est_pos + Vec2::new(1.0, 0.25).normalize() * 440.0,
                        width: 24.0,
                        team: TeamSide::Player,
                        style: os_core::BeamStyle::Laser,
                        card_id: Some(CardId::EstelleChargedShot),
                        remaining: 0.26,
                        max_duration: 0.30,
                    });
                    arena.beams.push(os_core::BeamFlash {
                        from: Vec2::new(-95.0, 75.0),
                        to: Vec2::new(-95.0, 75.0) + Vec2::new(0.96, -0.28).normalize() * 205.0,
                        width: 205.0,
                        team: TeamSide::Player,
                        style: os_core::BeamStyle::MeleeSlash,
                        card_id: Some(CardId::JulietteCombustionKick),
                        remaining: 0.25,
                        max_duration: 0.28,
                    });
                    arena.beams.push(os_core::BeamFlash {
                        from: jul_end,
                        to: jul_end,
                        width: 224.0,
                        team: TeamSide::Player,
                        style: os_core::BeamStyle::ShockRing,
                        card_id: Some(CardId::JulietteSlamDown),
                        remaining: 0.26,
                        max_duration: 0.30,
                    });
                    arena.beams.push(os_core::BeamFlash {
                        from: kai_pos,
                        to: kai_pos + Vec2::new(-1.0, 0.20).normalize() * 420.0,
                        width: 28.0,
                        team: TeamSide::Opponent,
                        style: os_core::BeamStyle::Laser,
                        card_id: Some(CardId::GigaBlast),
                        remaining: 0.26,
                        max_duration: 0.30,
                    });
                    // Supercharged flame Core streaking toward Opponent goal
                    arena.core.pos = Vec2::new(310.0, -40.0);
                    arena.core.vel = Vec2::new(760.0, 95.0);
                    arena.core.flame_charge_timer = 3.5;

                    let step = res.match_state.step_number;
                    res.match_state.events.push(os_core::SimEvent {
                        step,
                        message: "CAST: Slam Down".to_string(),
                        world_pos: Some(jul_start),
                        tag: os_core::EventTag::AbilityCast(CardId::JulietteSlamDown),
                    });
                    res.match_state.events.push(os_core::SimEvent {
                        step,
                        message: "IMPACT!".to_string(),
                        world_pos: Some(Vec2::new(210.0, 18.0)),
                        tag: os_core::EventTag::ImpactVector {
                            dir_x_mill: 940,
                            dir_y_mill: 340,
                            power: 380,
                            attacker_id: StrikerId::Juliette,
                        },
                    });
                    res.hand_dirty = true;
                }
                "shotcaller_vfx" => {
                    res.match_state.commit_huddle_and_kickoff();
                    let arena = &mut res.match_state.arena;
                    // Opponent Kai winding up Pick Up the Pace (r=410)
                    let kai_pos = Vec2::new(240.0, -40.0);
                    {
                        let kai = arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield);
                        kai.pos = kai_pos;
                        kai.facing = Vec2::NEG_X;
                        kai.windup_card = Some((CardId::KaiPickUpThePace, MoveTarget::None));
                        kai.windup_duration = 0.44;
                        kai.windup_timer = 0.16;
                        kai.windup_aim_pos = kai_pos + Vec2::new(-180.0, 0.0);
                        kai.last_cast_card = Some(CardId::KaiPickUpThePace);
                        kai.last_cast_dir = Vec2::NEG_X;
                        kai.cards_cast_count = 1;
                    }
                    // Player Striker Kai (or swapped showcase) casting Get Off / Called Shot ShockRing on left
                    let shot_origin = Vec2::new(-210.0, 30.0);
                    {
                        let jul = arena.striker_mut(TeamSide::Player, RoleSlot::Striker);
                        jul.pos = shot_origin;
                        jul.facing = Vec2::X;
                    }
                    arena.beams.push(os_core::BeamFlash {
                        from: shot_origin,
                        to: shot_origin,
                        width: 520.0, // r=260 KaiGetOff
                        team: TeamSide::Player,
                        style: os_core::BeamStyle::ShockRing,
                        card_id: Some(CardId::KaiGetOff),
                        remaining: 0.24,
                        max_duration: 0.28,
                    });
                    res.hand_dirty = true;
                }
                _ => {}
            }
        }
    }

    static AUTOCOMMIT_DONE: AtomicBool = AtomicBool::new(false);
    if (std::env::var_os("OS_AUTOCOMMIT_TEST").is_some()
        || std::env::var_os("OS_CEREMONY_TEST").is_some())
        && std::env::var_os("OS_UI_SHOWCASE").is_none()
        && std::env::var_os("OS_OPEN_EDITOR_TEST").is_none()
        && !AUTOCOMMIT_DONE.load(Ordering::Relaxed)
        && time.elapsed_secs() > 0.35
        && res.match_state.step_number == 1
        && matches!(res.match_state.phase, MatchPhase::CoachHuddle)
    {
        AUTOCOMMIT_DONE.store(true, Ordering::Relaxed);
        res.set_player_focus(RoleSlot::Striker, FocusOrder::KoHunt);
        res.set_player_focus(RoleSlot::Midfield, FocusOrder::Combos);
        let hand = res.match_state.player_coach.deck.hand.clone();
        for inst in hand {
            let def = inst.def();
            if def.owner == CardOwner::Manager {
                let target = [
                    MoveTarget::None,
                    MoveTarget::Striker {
                        team: TeamSide::Player,
                        slot: RoleSlot::Striker,
                    },
                    MoveTarget::Striker {
                        team: TeamSide::Opponent,
                        slot: RoleSlot::Striker,
                    },
                ]
                .into_iter()
                .find(|t| {
                    def.target_rule
                        .is_valid_target(TeamSide::Player, def.owner, *t, &res.match_state.arena)
                });
                if let Some(t) = target {
                    if res
                        .match_state
                        .play_coach_card(TeamSide::Player, inst.uid, t)
                        .is_ok()
                    {
                        break;
                    }
                }
            }
        }
        res.match_state.commit_huddle_and_kickoff();
        res.hand_dirty = true;
    }

    static CEREMONY_TRIGGER_DONE: AtomicBool = AtomicBool::new(false);
    if let Ok(mode) = std::env::var("OS_CEREMONY_TEST") {
        if !CEREMONY_TRIGGER_DONE.load(Ordering::Relaxed)
            && AUTOCOMMIT_DONE.load(Ordering::Relaxed)
            && time.elapsed_secs() > 0.70
            && matches!(res.match_state.phase, MatchPhase::LivePoint { .. })
        {
            CEREMONY_TRIGGER_DONE.store(true, Ordering::Relaxed);
            let step = res.match_state.step_number;
            match mode.as_str() {
                "cutin" => {
                    let core_pos = res.match_state.arena.core.pos;
                    let jul = res.match_state.arena.striker_mut(TeamSide::Player, RoleSlot::Striker);
                    jul.windup_card = Some((CardId::JulietteCombustionKick, MoveTarget::Core));
                    jul.windup_duration = 0.46;
                    jul.windup_timer = 0.46;
                    jul.windup_aim_pos = core_pos;
                    let j_pos = jul.pos;
                    res.match_state.events.push(os_core::SimEvent {
                        step,
                        message: String::new(),
                        world_pos: Some(j_pos),
                        tag: os_core::EventTag::WindupStarted {
                            card_id: CardId::JulietteCombustionKick,
                            team: TeamSide::Player,
                            slot: RoleSlot::Striker,
                            tier: 2,
                        },
                    });
                }
                "unlock" => {
                    for b in &mut res.match_state.arena.barriers {
                        if b.team == TeamSide::Opponent && b.pos.y < 0.0 {
                            b.alive = false;
                        }
                    }
                    res.match_state.arena.core.pos = Vec2::new(560.0, 155.0);
                    res.match_state.arena.core.vel = Vec2::new(1150.0, 0.0);
                    res.match_state.arena.core.last_touched_by = Some((TeamSide::Player, RoleSlot::Striker));
                }
                "goal" => {
                    res.match_state.arena.unlock_goal_immediately(TeamSide::Opponent);
                    res.match_state.arena.core.last_touched_by = Some((TeamSide::Player, RoleSlot::Striker));
                    res.match_state.arena.core.previous_ally_touch = Some((TeamSide::Player, RoleSlot::Midfield));
                    res.match_state.arena.core.pos = Vec2::new(os_core::ARENA_HALF_W - 14.0, 0.0);
                    res.match_state.arena.core.vel = Vec2::new(1150.0, 0.0);
                }
                _ => {}
            }
        }
    }

    if res.scoreboard_open {
        res.scoreboard_refresh_timer += time.delta_secs();
        if res.scoreboard_refresh_timer >= 0.25 {
            res.scoreboard_refresh_timer = 0.0;
            res.scoreboard_dirty = true;
        }
    }

    let prev_phase = res.match_state.phase.clone();
    let prev_hand_len = res.match_state.player_coach.deck.hand.len();
    res.match_state.arena.hitstop_enabled = res.sim_speed != SimSpeed::Instant;

    if (editor.open && editor.sim_paused)
        || matches!(
            std::env::var("OS_UI_SHOWCASE").as_deref(),
            Ok("action_vfx" | "shotcaller_vfx")
        )
    {
        if editor.step_ticks_requested > 0 {
            editor.step_ticks_requested -= 1;
            res.match_state
                .step_real_time_scaled(1.0 / 60.0, 1.0 / 60.0);
        }
    } else {
        let in_goal_cel = matches!(res.match_state.phase, MatchPhase::GoalCelebration { .. });
        let sf_mult = if res.sim_speed == SimSpeed::Instant {
            1.0
        } else if vfx_tracker.impact_freeze_timer > 0.0 {
            0.02
        } else if vfx_tracker.ceremony_slow_timer > 0.0 {
            0.28
        } else if in_goal_cel {
            1.0
        } else if vfx_tracker.super_freeze_timer > 0.0 {
            0.06
        } else if vfx_tracker.micro_slow_timer > 0.0 {
            0.55
        } else {
            1.0
        };
        let raw_dt = time.delta_secs().min(0.05);
        let sim_dt = raw_dt * sf_mult;
        let mult = res.sim_speed.multiplier();
        let windup_mult = if res.sim_speed == SimSpeed::Instant {
            40.0
        } else {
            mult.sqrt()
        };
        res.match_state
            .step_real_time_scaled(sim_dt * mult, raw_dt * windup_mult);
    }

    if matches!(res.match_state.phase, MatchPhase::MatchOver { .. }) && !res.match_xp_awarded {
        let r = &mut *res;
        r.match_xp_awarded = true;
        let leveled = apply_match_xp_and_growth(&mut r.club, &r.match_state);
        if !leveled.is_empty() {
            let mut parts = Vec::new();
            for (sid, lvl, _) in &leveled {
                parts.push(format!("{} -> Lv.{}", os_core::striker_template(*sid).name, lvl));
            }
            let step = r.match_state.step_number;
            r.match_state.events.push(os_core::SimEvent {
                step,
                message: format!("LEVEL UP! {}", parts.join(" • ")),
                world_pos: None,
                tag: os_core::EventTag::Info,
            });
        }
        r.post_match_timer = Some(1.6);
        r.draft_dirty = true;
        r.hand_dirty = true;
        r.setup_dirty = true;
    }

    if let Some(mut remaining) = res.post_match_timer {
        remaining -= time.delta_secs().min(0.05);
        if remaining <= 0.0 {
            res.post_match_timer = None;
            res.club_hub_tab = ClubHubTab::Training;
            res.setup_open = true;
            res.setup_dirty = true;
            res.hand_dirty = true;
        } else {
            res.post_match_timer = Some(remaining);
        }
    }

    if std::mem::discriminant(&prev_phase) != std::mem::discriminant(&res.match_state.phase)
        || prev_hand_len != res.match_state.player_coach.deck.hand.len()
    {
        if !matches!(res.match_state.phase, MatchPhase::CoachHuddle) {
            res.pending_card_uid = None;
        }
        res.hand_dirty = true;
    }

    static SCREENSHOT_TRIGGERED: AtomicBool = AtomicBool::new(false);
    static SCREENSHOT_EXITED: AtomicBool = AtomicBool::new(false);
    if let Ok(shot_path) = std::env::var("OS_SCREENSHOT_PATH") {
        if !SCREENSHOT_TRIGGERED.load(Ordering::Relaxed)
            && rendered_frames >= 30
            && time.elapsed_secs() > 1.50
        {
            SCREENSHOT_TRIGGERED.store(true, Ordering::Relaxed);
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(shot_path));
        } else if !SCREENSHOT_EXITED.load(Ordering::Relaxed)
            && rendered_frames >= 45
            && time.elapsed_secs() > 2.10
        {
            SCREENSHOT_EXITED.store(true, Ordering::Relaxed);
            app_exit.send(AppExit::Success);
        }
    }
}
