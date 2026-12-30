use serde::{Serialize, Deserialize};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use os_core::{
    apply_match_xp_and_growth, apply_striker_training, apply_team_bonding,
    awakening_pool_for_striker, card_def, generate_canonical_rival, new_season_run,
    roll_hybrid_draft_choices, sync_bonds_for_lineup, AwakeningId, CardId, CardOwner, ClubRoster,
    CoachRelicId, FocusOrder, MatchConfig, MatchPhase, MatchState, MoveTarget, PersistentStriker,
    RoleSlot, RunOutcome, SeasonRunState, StrikerId, TeamSide, TrainingActivity,
    ClubEventId, ClubEventOffer, ClubEventTargetMode,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClubHubTab {
    Training,
    DeckBuilder,
    Shop,
    Matchup,
}

impl ClubHubTab {
    pub const ALL: [ClubHubTab; 4] = [
        ClubHubTab::Training,
        ClubHubTab::DeckBuilder,
        ClubHubTab::Shop,
        ClubHubTab::Matchup,
    ];

    pub fn season_label(self, in_season: bool) -> &'static str {
        match (self, in_season) {
            (ClubHubTab::Training, true) => "1. SCHEDULE & BONDS",
            (ClubHubTab::Training, false) => "1. TRAINING",
            (ClubHubTab::DeckBuilder, _) => "2. DECKS & COACH",
            (ClubHubTab::Shop, _) => "3. CLUB SHOP",
            (ClubHubTab::Matchup, true) => "4. RIVAL & SEASON",
            (ClubHubTab::Matchup, false) => "4. MATCHUP",
        }
    }

    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        self.season_label(false)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppScreen {
    TitleMenu,
    CareerDesk,
    SquadDraft,
    Clubhouse,
    SquadDecks,
    ClubShop,
    SeasonBracket,
    PreMatchVs,
    LiveMatch,
    PostMatchRewards,
    RunSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LastMatchReport {
    pub won: bool,
    pub player_score: u32,
    pub opponent_score: u32,
    pub rival_name: String,
    pub mvp_slot: RoleSlot,
    pub mvp_id: StrikerId,
    pub goals: u32,
    pub saves: u32,
    pub kos: u32,
    pub credits_earned: u32,
    pub bond_ups: Vec<String>,
    pub leveled_notes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DraftPrompt {
    Awakening { slot: RoleSlot },
    Card { slot: RoleSlot },
    CoachCard,
}

#[derive(Resource, Serialize, Deserialize, Clone)]
pub struct MatchResource {
    pub division: u8,
    #[serde(default)]
    pub fixtures: Vec<(u32,u32)>,
    #[serde(skip)]
    pub return_requested:bool,
    pub sponsor: usize,
    pub app_screen: AppScreen,
    pub screen_dirty: bool,
    pub club: ClubRoster,
    pub match_state: MatchState,
    pub sim_speed: SimSpeed,
    pub seed: u64,
    pub lineup_index: usize,
    pub opponent_lineup: [StrikerId; 3],
    pub awakenings_enabled: bool,
    #[serde(deserialize_with = "load_archetypes")]
    pub striker_archetypes: Vec<usize>,
    pub player_focus_orders: [FocusOrder; 3],
    pub seen_event_count: usize,
    pub pending_card_uid: Option<u64>,
    pub hand_dirty: bool,
    pub draft_open: bool,
    pub draft_queue: VecDeque<DraftPrompt>,
    pub card_choices: [CardId; 3],
    pub coach_card_choices: [CardId; 3],
    pub awakening_choices: [AwakeningId; 3],
    pub draft_dirty: bool,
    pub setup_open: bool,
    pub club_hub_tab: ClubHubTab,
    pub deck_builder_slot: RoleSlot,
    pub deck_view_coach: bool,
    pub reserve_open: bool,
    pub deck_page: usize,
    #[serde(skip)]
    pub shop_page: usize,
    pub setup_dirty: bool,
    pub scoreboard_open: bool,
    pub scoreboard_dirty: bool,
    pub scoreboard_refresh_timer: f32,
    pub tab_pressed_at: Option<f32>,
    pub hovered_drill: Option<(RoleSlot, TrainingActivity)>,
    pub last_training_banner: Option<String>,
    pub match_xp_awarded: bool,
    pub post_match_timer: Option<f32>,
    pub coach_waypoint: Option<(Vec2, f32)>,
    pub season_run: Option<SeasonRunState>,
    pub season_starter_indices: [usize; 3],
    pub selected_schedule_idx: usize,
    pub schedule_target_a: RoleSlot,
    pub schedule_target_b: RoleSlot,
    pub shop_target_slot: RoleSlot,
    pub season_banner_msg: Option<String>,
    pub last_match_report: Option<LastMatchReport>,
    /// Visual-novel "result beat" shown after a Club Turn event resolves.
    pub turn_result: Option<TurnResultBeat>,
}

/// Outcome of the last resolved Club Turn event, shown as a VN reaction beat.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TurnResultBeat {
    pub event: ClubEventId,
    /// Striker who reacts (first target); `None` means the coach speaks.
    pub speaker: Option<StrikerId>,
    pub reward_text: String,
}

pub fn week1_starter_choices(id: StrikerId) -> Vec<CardId> {
    let mut out = Vec::new();
    for &(lvl, cid) in os_core::striker_unlock_tiers(id) {
        if lvl <= 1 && !out.contains(&cid) {
            out.push(cid);
        }
    }
    if out.is_empty() {
        out.push(CardId::BasicSmack);
    }
    out
}

fn build_week1_starter_deck(starter_card: CardId) -> Vec<CardId> {
    vec![
        CardId::BasicSmack,
        CardId::BasicSmack,
        CardId::BasicSmack,
        CardId::BasicDash,
        CardId::BasicDash,
        CardId::BasicDash,
        CardId::BasicBlock,
        CardId::BasicBlock,
        starter_card,
        starter_card,
    ]
}

// Older career checkpoints only contain the first six or fifteen roster entries.
fn load_archetypes<'de, D: serde::Deserializer<'de>>(de: D) -> Result<Vec<usize>, D::Error> {
    let mut choices = Vec::<usize>::deserialize(de)?;
    choices.resize(os_core::all_strikers().len(), 0);
    Ok(choices)
}

pub fn striker_slot_idx(id: StrikerId) -> usize {
    os_core::all_strikers().iter().position(|&sid| sid == id).expect("registered striker")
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
        let archetypes = &self.striker_archetypes;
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
        let striker_archetypes = vec![0_usize; os_core::all_strikers().len()];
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

        let coach_card_choices = os_core::roll_coach_draft_choices(&club, seed);

        Self {
            app_screen: AppScreen::TitleMenu,
            division: 0,
            fixtures:Vec::new(),
            return_requested:false,
            sponsor: 0,
            screen_dirty: true,
            club,
            match_state,
            sim_speed: SimSpeed::Normal1x,
            seed,
            lineup_index,
            opponent_lineup: opp_ids,
            awakenings_enabled: false,
            striker_archetypes,
            player_focus_orders,
            seen_event_count,
            pending_card_uid: None,
            hand_dirty: true,
            draft_open: false,
            draft_queue: VecDeque::new(),
            card_choices,
            coach_card_choices,
            awakening_choices,
            draft_dirty: true,
            setup_open: false,
            club_hub_tab: ClubHubTab::Training,
            deck_builder_slot: RoleSlot::Striker,
            deck_view_coach: false,
            reserve_open:false,
            deck_page:0,
            shop_page:0,
            setup_dirty: true,
            scoreboard_open: false,
            scoreboard_dirty: true,
            scoreboard_refresh_timer: 0.0,
            tab_pressed_at: None,
            hovered_drill: None,
            last_training_banner: None,
            match_xp_awarded: false,
            post_match_timer: None,
            coach_waypoint: None,
            season_run: None,
            season_starter_indices: [0, 0, 0],
            selected_schedule_idx: 0,
            schedule_target_a: RoleSlot::Goalie,
            schedule_target_b: RoleSlot::Striker,
            shop_target_slot: RoleSlot::Striker,
            season_banner_msg: None,
            last_match_report: None,
            turn_result: None,
        }
    }

    pub fn is_season_mode(&self) -> bool {
        self.season_run.is_some()
    }

    pub fn is_week1_pre_match(&self) -> bool {
        self.season_run.as_ref().is_some_and(|r| {
            r.week == 1
                && r.wins == 0
                && r.losses == 0
                && r.playoff_round.is_none()
                && r.outcome == RunOutcome::InProgress
        })
    }

    pub fn week1_starter_card(&self, slot: RoleSlot) -> CardId {
        let id = self.club.strikers[slot.index()].id;
        let choices = week1_starter_choices(id);
        choices[self.season_starter_indices[slot.index()] % choices.len()]
    }

    pub fn sync_season_match_from_club(&mut self) {
        if let Some(ref run) = self.season_run {
            if matches!(self.match_state.phase, MatchPhase::CoachHuddle)
                && self.match_state.step_number == 1
                && self.match_state.arena.player_score == 0
                && self.match_state.arena.opponent_score == 0
            {
                let mut next = MatchState::new_from_club_and_rival(
                    &self.club,
                    &run.upcoming_rival,
                    self.seed,
                    MatchConfig::default(),
                );
                for slot in RoleSlot::ALL {
                    next.set_focus_order(
                        TeamSide::Player,
                        slot,
                        self.player_focus_orders[slot.index()],
                    );
                }
                next.arena.venue = os_core::Venue::for_round(run.run_seed, run.week, run.playoff_round);
                next.arena.hitstop_enabled = self.sim_speed != SimSpeed::Instant;
                self.seen_event_count = next.events.len();
                self.match_state = next;
                return;
            }
        }
        self.match_state.sync_from_club(&self.club);
    }

    pub fn start_new_season_run(&mut self) {
        self.fixtures.clear();
        let prev_gender = self.club.coach_gender;
        let next_seed = if self.season_run.is_some() {
            self.seed.wrapping_add(101)
        } else {
            self.seed
        };
        self.seed = next_seed;
        self.lineup_index = 0;
        self.season_starter_indices = [0, 0, 0];
        let ids = [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette];
        let starters = [
            (ids[0], week1_starter_choices(ids[0])[0]),
            (ids[1], week1_starter_choices(ids[1])[0]),
            (ids[2], week1_starter_choices(ids[2])[0]),
        ];
        let (club, run) = new_season_run("Team SSR", starters, prev_gender, next_seed);
        self.club = club;
        self.opponent_lineup = run.upcoming_rival.lineup;
        self.awakenings_enabled = true;
        let mut ms = MatchState::new_from_club_and_rival(
            &self.club,
            &run.upcoming_rival,
            next_seed,
            MatchConfig::default(),
        );
        ms.arena.hitstop_enabled = self.sim_speed != SimSpeed::Instant;
        for slot in RoleSlot::ALL {
            self.player_focus_orders[slot.index()] =
                ms.arena.striker(TeamSide::Player, slot).focus_order;
        }
        self.seen_event_count = ms.events.len();
        self.match_state = ms;
        self.season_run = Some(run);
        self.selected_schedule_idx = 0;
        self.schedule_target_a = RoleSlot::Goalie;
        self.schedule_target_b = RoleSlot::Striker;
        self.shop_target_slot = RoleSlot::Striker;
        self.deck_builder_slot = RoleSlot::Striker;
        self.club_hub_tab = ClubHubTab::Training;
        self.setup_open = true;
        self.draft_open = false;
        self.draft_queue.clear();
        self.scoreboard_open = false;
        self.pending_card_uid = None;
        self.match_xp_awarded = false;
        self.post_match_timer = None;
        self.coach_waypoint = None;
        self.last_training_banner = None;
        self.last_match_report = None;
        self.turn_result = None;
        self.deck_view_coach = false;
        self.season_banner_msg = None;
        self.setup_dirty = true;
        self.hand_dirty = true;
        self.draft_dirty = true;
        self.scoreboard_dirty = true;
        self.screen_dirty = true;
    }

    pub fn begin_season_squad_draft(&mut self) {
        self.start_new_season_run();
        self.setup_open = false;
        self.app_screen = AppScreen::SquadDraft;
        self.screen_dirty = true;
    }

    pub fn launch_season_match(&mut self) {
        if self.season_run.as_ref().is_some_and(|r|r.pending_turn_draft.is_some()){
            self.app_screen=AppScreen::Clubhouse;
            self.screen_dirty=true;
            return;
        }
        self.turn_result=None;
        self.sync_season_match_from_club();
        self.setup_open = false;
        self.draft_open = false;
        self.scoreboard_open = false;
        self.last_training_banner = None;
        self.post_match_timer = None;
        self.app_screen = AppScreen::LiveMatch;
        self.screen_dirty = true;
        self.hand_dirty = true;
        self.setup_dirty = true;
    }

    pub fn exit_to_exhibition_sandbox(&mut self) {
        self.season_run = None;
        self.season_banner_msg = None;
        self.last_match_report = None;
        self.draft_queue.clear();
        self.draft_open = false;
        self.awakenings_enabled = false;
        let next_seed = self.seed.wrapping_add(1);
        self.reset_match(next_seed, 0, true);
        self.club_hub_tab = ClubHubTab::Matchup;
        self.setup_open = false;
        self.app_screen = AppScreen::LiveMatch;
        self.screen_dirty = true;
        self.setup_dirty = true;
        self.hand_dirty = true;
        self.draft_dirty = true;
    }

    pub fn cycle_week1_starter(&mut self, slot: RoleSlot) {
        if !self.is_week1_pre_match() {
            return;
        }
        let next_idx = self.season_starter_indices[slot.index()] + 1;
        self.select_week1_starter(slot, next_idx);
    }

    pub fn select_week1_starter(&mut self, slot: RoleSlot, choice_idx: usize) {
        if !self.is_week1_pre_match() {
            return;
        }
        let id = self.club.strikers[slot.index()].id;
        let choices = week1_starter_choices(id);
        if choices.is_empty() {
            return;
        }
        let idx = choice_idx % choices.len();
        self.season_starter_indices[slot.index()] = idx;
        let starter = choices[idx];
        {
            let ps = &mut self.club.strikers[slot.index()];
            ps.choose_starter_path(starter);
            ps.deck = build_week1_starter_deck(starter);
            if !ps.unlocked_cards.contains(&starter) {
                ps.unlocked_cards.push(starter);
            }
            ps.upgraded_copies.clear();
        }
        self.sync_season_match_from_club();
        self.season_banner_msg = None;
        self.setup_dirty = true;
        self.hand_dirty = true;
        self.screen_dirty = true;
    }

    pub fn select_schedule_target(&mut self, slot_index: usize, role: RoleSlot) {
        if slot_index == 0 {
            if role == self.schedule_target_b {
                self.schedule_target_b = self.schedule_target_a;
            }
            self.schedule_target_a = role;
        } else {
            if role == self.schedule_target_a {
                self.schedule_target_a = self.schedule_target_b;
            }
            self.schedule_target_b = role;
        }
        self.setup_dirty = true;
        self.screen_dirty = true;
    }

    pub fn choose_selected_turn_event(&mut self, offer_idx: usize) {
        let Some(ref mut run) = self.season_run else {
            return;
        };
        let Some(offer) = run.current_turn_offers.get(offer_idx).cloned() else {
            return;
        };
        let targets: Vec<RoleSlot> = match offer.id.target_mode() {
            ClubEventTargetMode::Solo => vec![self.schedule_target_a],
            ClubEventTargetMode::Duo => vec![self.schedule_target_a, self.schedule_target_b],
            ClubEventTargetMode::RoleFixed(slot) => vec![slot],
            ClubEventTargetMode::Team => {
                if offer.id.uses_target_a_upgrade_focus() {
                    vec![self.schedule_target_a]
                } else {
                    Vec::new()
                }
            }
            ClubEventTargetMode::Coach => Vec::new(),
        };
        let reward_preview = offer.summary(&self.club, run);
        match run.choose_turn_event(&mut self.club, offer_idx, &targets) {
            Ok(_msg) => {
                let drafting = run.pending_turn_draft.is_some();
                let speaker = targets
                    .first()
                    .map(|&slot| self.club.strikers[slot.index()].id)
                    .or_else(|| {
                        (offer.id.target_mode() == ClubEventTargetMode::Team)
                            .then(|| self.club.strikers[RoleSlot::Striker.index()].id)
                    });
                self.turn_result = (!drafting).then(|| TurnResultBeat {
                    event: offer.id,
                    speaker,
                    reward_text: reward_preview,
                });
                self.season_banner_msg = None;
                self.selected_schedule_idx = 0;
                self.sync_season_match_from_club();
            }
            Err(err) => {
                self.season_banner_msg = Some(err.to_uppercase());
            }
        }
        self.setup_dirty = true;
        self.hand_dirty = true;
        self.screen_dirty = true;
    }

    pub fn dismiss_turn_result(&mut self) {
        self.turn_result = None;
        self.screen_dirty = true;
    }

    pub fn pick_turn_bonus_draft(&mut self, choice_idx: Option<usize>) {
        let Some(ref mut run) = self.season_run else {
            return;
        };
        match run.resolve_turn_bonus_draft(&mut self.club, choice_idx) {
            Ok(msg) => {
                self.season_banner_msg = Some(msg.to_uppercase());
                self.selected_schedule_idx = 0;
                self.sync_season_match_from_club();
            }
            Err(err) => {
                self.season_banner_msg = Some(err.to_uppercase());
            }
        }
        self.setup_dirty = true;
        self.hand_dirty = true;
        self.screen_dirty = true;
    }

    pub fn reroll_turn_events(&mut self) {
        let Some(ref mut run) = self.season_run else {
            return;
        };
        let salt = self.seed.wrapping_add(run.turns_remaining as u64 * 97);
        match run.reroll_turn_offers(&self.club, salt) {
            Ok(()) => {
                self.selected_schedule_idx = 0;
                self.season_banner_msg = None;
            }
            Err(err) => {
                self.season_banner_msg = Some(err.to_uppercase());
            }
        }
        self.setup_dirty = true;
        self.screen_dirty = true;
    }

    pub fn buy_shop_relic(&mut self, offer_idx: usize) {
        let Some(ref mut run) = self.season_run else {
            return;
        };
        match run.buy_shop_relic(&mut self.club, offer_idx) {
            Ok(msg) => {
                self.season_banner_msg = Some(msg.to_uppercase());
                self.sync_season_match_from_club();
            }
            Err(err) => {
                self.season_banner_msg = Some(err.to_uppercase());
            }
        }
        self.setup_dirty = true;
        self.hand_dirty = true;
        self.screen_dirty = true;
    }

    pub fn buy_shop_coach_card(&mut self, offer_idx: usize) {
        let Some(ref mut run) = self.season_run else {
            return;
        };
        match run.buy_shop_coach_card(&mut self.club, offer_idx) {
            Ok(msg) => {
                self.season_banner_msg = Some(msg.to_uppercase());
                self.sync_season_match_from_club();
            }
            Err(err) => {
                self.season_banner_msg = Some(err.to_uppercase());
            }
        }
        self.setup_dirty = true;
        self.hand_dirty = true;
        self.screen_dirty = true;
    }

    pub fn buy_shop_upgrade_card(&mut self, card_id: CardId) {
        let Some(ref mut run) = self.season_run else {
            return;
        };
        let slot = self.shop_target_slot;
        match run.buy_shop_card_upgrade(&mut self.club, slot, card_id) {
            Ok(msg) => {
                self.season_banner_msg = Some(msg.to_uppercase());
                self.sync_season_match_from_club();
            }
            Err(err) => {
                self.season_banner_msg = Some(err.to_uppercase());
            }
        }
        self.setup_dirty = true;
        self.hand_dirty = true;
        self.screen_dirty = true;
    }

    pub fn buy_shop_cut_basic(&mut self, card_id: CardId) {
        let Some(ref mut run) = self.season_run else {
            return;
        };
        let slot = self.shop_target_slot;
        match run.buy_shop_cut_basic(&mut self.club, slot, card_id) {
            Ok(msg) => {
                self.season_banner_msg = Some(msg.to_uppercase());
                self.sync_season_match_from_club();
            }
            Err(err) => {
                self.season_banner_msg = Some(err.to_uppercase());
            }
        }
        self.setup_dirty = true;
        self.hand_dirty = true;
        self.screen_dirty = true;
    }

    pub fn reroll_current_draft(&mut self) {
        let Some(front) = self.draft_queue.front().copied() else {
            return;
        };
        let Some(ref mut run) = self.season_run else {
            return;
        };
        let salt = self.seed.wrapping_add(self.match_state.step_number as u64 + 77);
        match front {
            DraftPrompt::Card { slot } => {
                if let Ok(choices) =
                    run.reroll_hybrid_draft_choices(&self.club.strikers[slot.index()], salt)
                {
                    self.card_choices = self.club.striker(slot).guide_draft(choices,salt);
                    self.seed = self.seed.wrapping_add(1);
                    self.draft_dirty = true;
                    self.screen_dirty = true;
                }
            }
            DraftPrompt::CoachCard => {
                if run.draft_rerolls_remaining > 0 {
                    run.draft_rerolls_remaining -= 1;
                    self.coach_card_choices =
                        os_core::roll_coach_draft_choices(&self.club, self.seed + salt);
                    self.seed = self.seed.wrapping_add(1);
                    self.draft_dirty = true;
                    self.screen_dirty = true;
                }
            }
            DraftPrompt::Awakening { .. } => {}
        }
    }

    pub fn complete_season_match_and_advance(&mut self) {
        let Some(mut run) = self.season_run.take() else {
            return;
        };

        let player_score = self.match_state.arena.player_score;
        let opponent_score = self.match_state.arena.opponent_score;
        let won = player_score > opponent_score;
        let rival_name = run.upcoming_rival.club_name.clone();
        let was_in_playoffs = run.playoff_round.is_some();
        let milestone_slot=match (run.week,run.playoff_round) {
            (4,None)=>Some(RoleSlot::Midfield),
            (8,None)=>Some(RoleSlot::Striker),
            (_,Some(0))=>Some(RoleSlot::Goalie),
            (_,Some(1))=>Some(RoleSlot::Striker),
            _=>None
        };

        let mut best_slot = RoleSlot::Striker;
        let mut best_rating = 0_u32;
        for slot in RoleSlot::ALL {
            let st = self.match_state.arena.striker(TeamSide::Player, slot);
            let c = &st.contribution;
            let rating = c.goals * 30
                + c.assists * 18
                + c.saves * 14
                + c.knockouts * 24
                + c.barriers_broken * 12
                + c.player_hits * 3
                + (c.damage_dealt / 120.0) as u32
                + c.core_strikes * 2;
            if rating >= best_rating {
                best_rating = rating;
                best_slot = slot;
            }
        }
        let mvp_ent = self.match_state.arena.striker(TeamSide::Player, best_slot);
        let mvp_id = mvp_ent.id;
        let goals = mvp_ent.contribution.goals;
        let saves = mvp_ent.contribution.saves;
        let kos = mvp_ent.contribution.knockouts;

        let prev_funds = self.club.club_funds;
        let prev_levels = [
            self.club.strikers[0].level,
            self.club.strikers[1].level,
            self.club.strikers[2].level,
        ];
        let prev_bonds: Vec<(StrikerId, StrikerId, u8)> =
            self.club.bonds.iter().map(|b| (b.a, b.b, b.level)).collect();

        let logs = match run.record_match_result_and_advance_week(&mut self.club, &self.match_state) {
            Ok(logs) => {
                self.season_banner_msg = Some(
                    logs.iter()
                        .take(3)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(" · ")
                        .to_uppercase(),
                );
                logs
            }
            Err(err) => {
                self.season_banner_msg = Some(err.to_uppercase());
                Vec::new()
            }
        };

        self.fixtures.push((player_score,opponent_score));
        let credits_earned = self.club.club_funds.saturating_sub(prev_funds);
        let mut bond_ups = Vec::new();
        for b in &self.club.bonds {
            let old_lvl = prev_bonds
                .iter()
                .find(|(a, bb, _)| (b.a == *a && b.b == *bb) || (b.a == *bb && b.b == *a))
                .map(|(_, _, l)| *l)
                .unwrap_or(0);
            if b.level > old_lvl {
                let na = os_core::striker_template(b.a).name.to_uppercase();
                let nb = os_core::striker_template(b.b).name.to_uppercase();
                if b.level >= 3 {
                    let dname = card_def(b.duo_card, CardOwner::Manager).name.to_uppercase();
                    bond_ups.push(format!("{} + {} LV{} · UNLOCKED {}", na, nb, b.level, dname));
                } else {
                    bond_ups.push(format!("{} + {} REACHED BOND LV {}", na, nb, b.level));
                }
            }
        }
        let mut leveled_notes = Vec::new();
        for (i, ps) in self.club.strikers.iter().enumerate() {
            if ps.level > prev_levels[i] {
                let sname = os_core::striker_template(ps.id).name.to_uppercase();
                leveled_notes.push(format!("{}   LV {}", sname, ps.level));
            }
        }
        for l in &logs {
            if l.starts_with("Milestone ") || l.starts_with("Top-Seed ") {
                leveled_notes.push(l.to_uppercase());
            }
        }

        self.last_match_report = Some(LastMatchReport {
            won,
            player_score,
            opponent_score,
            rival_name,
            mvp_slot: best_slot,
            mvp_id,
            goals,
            saves,
            kos,
            credits_earned,
            bond_ups,
            leveled_notes,
        });

        let milestone_coach_draft = won
            && (run.wins % 2 == 0 || was_in_playoffs)
            && matches!(run.outcome, RunOutcome::InProgress | RunOutcome::Champion);

        if run.outcome == RunOutcome::InProgress {
            run.upcoming_rival.stat_bonus_all += self.division as f32 * 4.0;
            self.seed = self.seed.wrapping_add(13);
            self.opponent_lineup = run.upcoming_rival.lineup;
            let mut next_ms = MatchState::new_from_club_and_rival(
                &self.club,
                &run.upcoming_rival,
                self.seed,
                MatchConfig::default(),
            );
            for slot in RoleSlot::ALL {
                next_ms.set_focus_order(
                    TeamSide::Player,
                    slot,
                    self.player_focus_orders[slot.index()],
                );
            }
            next_ms.arena.venue = os_core::Venue::for_round(run.run_seed, run.week, run.playoff_round);
            next_ms.arena.hitstop_enabled = self.sim_speed != SimSpeed::Instant;
            self.seen_event_count = next_ms.events.len();
            self.match_state = next_ms;
            self.match_xp_awarded = false;
            self.post_match_timer = None;
            self.pending_card_uid = None;
            self.coach_waypoint = None;

            self.draft_queue = VecDeque::from([
                DraftPrompt::Card {
                    slot: RoleSlot::Striker,
                },
                DraftPrompt::Card {
                    slot: RoleSlot::Midfield,
                },
                DraftPrompt::Card {
                    slot: RoleSlot::Goalie,
                },
            ]);
            if milestone_coach_draft {
                self.coach_card_choices =
                    os_core::roll_coach_draft_choices(&self.club, self.seed + 37);
                self.draft_queue.push_back(DraftPrompt::CoachCard);
            }
            if let Some(slot)=milestone_slot {
                self.draft_queue.push_back(DraftPrompt::Awakening{slot});
            }
            self.setup_open = false;
            self.draft_open = false;
            let week_salt = (run.week as u64) * 17 + 5;
            self.season_run = Some(run);
            self.refresh_current_choices(week_salt);
            self.app_screen = AppScreen::PostMatchRewards;
            self.screen_dirty = true;
            self.draft_dirty = true;
            self.setup_dirty = true;
            self.hand_dirty = true;
            self.scoreboard_dirty = true;
        } else {
            self.draft_queue.clear();
            if milestone_coach_draft {
                self.coach_card_choices =
                    os_core::roll_coach_draft_choices(&self.club, self.seed + 37);
                self.draft_queue.push_back(DraftPrompt::CoachCard);
            }
            self.season_run = Some(run);
            self.post_match_timer = None;
            self.draft_open = false;
            self.setup_open = false;
            self.app_screen = AppScreen::PostMatchRewards;
            self.screen_dirty = true;
            self.setup_dirty = true;
            self.draft_dirty = true;
            self.hand_dirty = true;
            self.scoreboard_dirty = true;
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
                let ps = &self.club.strikers[slot.index()];
                self.card_choices = if self.season_run.is_some() {
                    ps.guide_draft(roll_hybrid_draft_choices(ps, self.seed + salt),self.seed + salt)
                } else {
                    roll_three_cards_for_striker(ps, self.seed + salt)
                };
            }
            DraftPrompt::CoachCard => {
                self.coach_card_choices =
                    os_core::roll_coach_draft_choices(&self.club, self.seed + salt);
            }
        }
    }

    pub fn reset_match(&mut self, next_seed: u64, next_lineup: usize, rebuild_club: bool) {
        self.seed = next_seed;
        self.lineup_index = next_lineup;
        let (player_ids, default_opp_ids) = lineups_for_index(next_lineup);
        let opp_ids = if rebuild_club {
            self.fixtures.clear();
        let prev_gender = self.club.coach_gender;
            let club_name = if next_lineup % 2 == 0 {
                "Team SSR"
            } else {
                "Clarion Rivals"
            };
            self.club = ClubRoster::new(club_name, player_ids);
            self.club.coach_gender = prev_gender;
            self.apply_archetypes_to_club();
            self.opponent_lineup = default_opp_ids;
            default_opp_ids
        } else {
            self.opponent_lineup
        };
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
        self.coach_waypoint = None;
        self.setup_dirty = true;
        self.hand_dirty = true;
    }

    pub fn start_next_match(&mut self) {
        if self.season_run.is_some() {
            if matches!(self.match_state.phase, MatchPhase::MatchOver { .. }) {
                if !self.match_xp_awarded {
                    self.match_xp_awarded = true;
                    self.complete_season_match_and_advance();
                } else {
                    self.setup_open = false;
                    self.setup_dirty = true;
                    self.hand_dirty = true;
                }
                return;
            }
            self.sync_season_match_from_club();
            self.setup_open = false;
            self.last_training_banner = None;
            self.post_match_timer = None;
            self.setup_dirty = true;
            self.hand_dirty = true;
            return;
        }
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
            if self.season_run.is_some() {
                self.sync_season_match_from_club();
            }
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
        self.screen_dirty = true;
    }

    pub fn set_role_for_striker_slot(
        &mut self,
        team: TeamSide,
        from_slot: RoleSlot,
        to_slot: RoleSlot,
    ) {
        if from_slot == to_slot {
            return;
        }
        if team == TeamSide::Opponent && self.season_run.is_some() {
            return;
        }
        let moved_name =
            os_core::striker_template(self.match_state.arena.striker(team, from_slot).id)
                .name
                .to_string();
        match team {
            TeamSide::Player => {
                self.club.swap_roles(from_slot, to_slot);
                self.season_starter_indices
                    .swap(from_slot.index(), to_slot.index());
                if self.deck_builder_slot == from_slot {
                    self.deck_builder_slot = to_slot;
                } else if self.deck_builder_slot == to_slot {
                    self.deck_builder_slot = from_slot;
                }
                if self.shop_target_slot == from_slot {
                    self.shop_target_slot = to_slot;
                } else if self.shop_target_slot == to_slot {
                    self.shop_target_slot = from_slot;
                }
            }
            TeamSide::Opponent => {
                self.opponent_lineup
                    .swap(from_slot.index(), to_slot.index());
            }
        }
        self.match_state.swap_team_roles(team, from_slot, to_slot);
        if team == TeamSide::Player {
            self.player_focus_orders[from_slot.index()] = self
                .match_state
                .arena
                .striker(TeamSide::Player, from_slot)
                .focus_order;
            self.player_focus_orders[to_slot.index()] = self
                .match_state
                .arena
                .striker(TeamSide::Player, to_slot)
                .focus_order;
        }
        let step = self.match_state.step_number;
        self.match_state.events.push(os_core::SimEvent {
            step,
            message: format!("{} -> {}", moved_name, to_slot.display_role_name()),
            world_pos: None,
            tag: os_core::EventTag::Info,
        });
        self.pending_card_uid = None;
        self.setup_dirty = true;
        self.hand_dirty = true;
        self.scoreboard_dirty = true;
        self.screen_dirty = true;
    }

    pub fn assign_slot_character(&mut self, team: TeamSide, slot: RoleSlot, next_id: StrikerId) {
        if self.season_run.is_some() && (team == TeamSide::Opponent || !self.is_week1_pre_match()) {
            return;
        }
        let cur_id = match team {
            TeamSide::Player => self.club.strikers[slot.index()].id,
            TeamSide::Opponent => self.opponent_lineup[slot.index()],
        };
        if next_id == cur_id {
            return;
        }
        let other_slot = match team {
            TeamSide::Player => RoleSlot::ALL
                .into_iter()
                .find(|&r| r != slot && self.club.strikers[r.index()].id == next_id),
            TeamSide::Opponent => RoleSlot::ALL
                .into_iter()
                .find(|&r| r != slot && self.opponent_lineup[r.index()] == next_id),
        };
        if let Some(other) = other_slot {
            self.set_role_for_striker_slot(team, slot, other);
            if self.app_screen == AppScreen::SquadDraft {
                self.deck_builder_slot = slot;
            }
            return;
        }
        if self.season_run.is_some() && team == TeamSide::Player {
            self.club.assign_striker_to_slot(slot, next_id);
            self.season_starter_indices[slot.index()] = 0;
            let starter = week1_starter_choices(next_id)[0];
            {
                let ps = &mut self.club.strikers[slot.index()];
                ps.choose_starter_path(starter);
                ps.deck = build_week1_starter_deck(starter);
                if !ps.unlocked_cards.contains(&starter) {
                    ps.unlocked_cards.push(starter);
                }
                ps.upgraded_copies.clear();
            }
            let lineup = self.club.lineup_ids();
            self.club.bonds = sync_bonds_for_lineup(&self.club.bonds, lineup);
            if let Some(ref mut run) = self.season_run {
                run.upcoming_rival = generate_canonical_rival(
                    lineup,
                    run.week,
                    run.playoff_round,
                    run.run_seed,
                );
                run.upcoming_rival.stat_bonus_all += self.division as f32 * 4.0;
                self.opponent_lineup = run.upcoming_rival.lineup;
            }
            self.sync_season_match_from_club();
            let name = os_core::striker_template(next_id).name;
            self.season_banner_msg = Some(format!(
                "LINEUP UPDATED: {} ASSIGNED TO {} (RIVAL ROTATED)",
                name.to_uppercase(),
                slot.display_role_name().to_uppercase()
            ));
            self.pending_card_uid = None;
            self.setup_dirty = true;
            self.hand_dirty = true;
            self.scoreboard_dirty = true;
            self.screen_dirty = true;
            return;
        }
        let arch = self.archetype_index(next_id);
        match team {
            TeamSide::Player => {
                self.club.assign_striker_to_slot(slot, next_id);
                {
                    let ps = &mut self.club.strikers[slot.index()];
                    ps.unlock_all_tiers();
                    ps.deck = os_core::build_archetype_preset_deck(next_id, arch);
                    if !self.awakenings_enabled {
                        ps.awakenings.clear();
                    }
                }
                let deck = self.club.strikers[slot.index()].deck.clone();
                self.match_state
                    .assign_team_striker(TeamSide::Player, slot, next_id, Some(&deck));
                self.match_state.sync_from_club(&self.club);
                self.player_focus_orders[slot.index()] = self
                    .match_state
                    .arena
                    .striker(TeamSide::Player, slot)
                    .focus_order;
            }
            TeamSide::Opponent => {
                self.opponent_lineup[slot.index()] = next_id;
                let deck = os_core::build_archetype_preset_deck(next_id, arch);
                self.match_state.assign_team_striker(
                    TeamSide::Opponent,
                    slot,
                    next_id,
                    Some(&deck),
                );
            }
        }
        let step = self.match_state.step_number;
        let name = os_core::striker_template(next_id).name;
        let side_suffix = if team == TeamSide::Player { "" } else { " (Rival)" };
        self.match_state.events.push(os_core::SimEvent {
            step,
            message: format!("{} -> {}{}", name, slot.display_role_name(), side_suffix),
            world_pos: None,
            tag: os_core::EventTag::Info,
        });
        self.pending_card_uid = None;
        self.setup_dirty = true;
        self.hand_dirty = true;
        self.scoreboard_dirty = true;
    }

    pub fn cycle_slot_character(&mut self, team: TeamSide, slot: RoleSlot, delta: i32) {
        let roster = os_core::all_strikers();
        if roster.is_empty() {
            return;
        }
        let cur_id = match team {
            TeamSide::Player => self.club.strikers[slot.index()].id,
            TeamSide::Opponent => self.opponent_lineup[slot.index()],
        };
        let cur_pos = roster.iter().position(|&id| id == cur_id).unwrap_or(0) as i32;
        let next_pos = (cur_pos + delta).rem_euclid(roster.len() as i32) as usize;
        let next_id = roster[next_pos];
        self.assign_slot_character(team, slot, next_id);
    }

    pub fn toggle_coach_gender(&mut self) {
        self.club.coach_gender = self.club.coach_gender.toggle();
        self.match_state.arena.player_coach_gender = self.club.coach_gender;
        self.hand_dirty = true;
        self.setup_dirty = true;
        self.screen_dirty = true;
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
        // A stale selection must not consume an unrelated pending reward.
        let count = match self.draft_queue.front() {
            Some(DraftPrompt::Card { .. }) => self.card_choices.len(),
            Some(DraftPrompt::Awakening { .. }) => self.awakening_choices.len(),
            Some(DraftPrompt::CoachCard) => self.coach_card_choices.len(),
            None => 0,
        };
        if !self.draft_queue.is_empty() && choice_idx >= count {
            return;
        }
        let Some(prompt) = self.draft_queue.pop_front() else {
            self.draft_open = false;
            self.draft_dirty = true;
            self.screen_dirty = true;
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
                    ps.draft_card(picked);
                    let updated = ps.deck.clone();
                    self.match_state
                        .replace_striker_deck(TeamSide::Player, slot, &updated);
                    if self.club.draft_picks_available > 0 {
                        self.club.draft_picks_available -= 1;
                    }
                }
            }
            DraftPrompt::CoachCard => {
                if let Some(&picked) = self.coach_card_choices.get(choice_idx) {
                    self.club.manager_deck.push(picked);
                    self.match_state.sync_from_club(&self.club);
                    let cname = card_def(picked, CardOwner::Manager).name.to_uppercase();
                    self.season_banner_msg = Some(format!(
                        "MILESTONE COACH CARD ADDED: {}",
                        cname
                    ));
                }
            }
        }

        if self.draft_queue.is_empty() {
            self.draft_open = false;
            if self.season_run.is_some() && self.app_screen == AppScreen::LiveMatch {
                self.club_hub_tab = ClubHubTab::Training;
                self.setup_open = true;
            }
        } else {
            self.refresh_current_choices(
                self.match_state.step_number as u64 * 31 + choice_idx as u64,
            );
        }
        self.draft_dirty = true;
        self.hand_dirty = true;
        self.setup_dirty = true;
        self.screen_dirty = true;
    }

    pub fn skip_draft_pick(&mut self) {
        self.draft_queue.pop_front();
        if self.draft_queue.is_empty() {
            self.draft_open = false;
            if self.season_run.is_some() && self.app_screen == AppScreen::LiveMatch {
                self.club_hub_tab = ClubHubTab::Training;
                self.setup_open = true;
                self.setup_dirty = true;
            }
        } else {
            self.refresh_current_choices(self.draft_queue.len() as u64 * 73 + 17);
        }
        self.draft_dirty = true;
        self.screen_dirty = true;
    }

    pub fn close_draft(&mut self) {
        self.draft_open = false;
        self.draft_dirty = true;
        self.screen_dirty = true;
        if self.season_run.is_some() && self.app_screen == AppScreen::LiveMatch {
            self.club_hub_tab = ClubHubTab::Training;
            self.setup_open = true;
            self.setup_dirty = true;
        }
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

// Deterministic review fixtures. Keep the real reward, standings, rival and
// venue transitions together instead of editing the week counter in isolation.
fn showcase_results(state: &mut MatchResource, games: usize, pending_rewards: bool) {
    // Five regular-season victories, then three playoff victories.
    let scores = [
        (3, 1), (0, 3), (2, 3), (3, 0), (3, 1), (1, 3), (3, 2), (3, 0),
        (3, 1), (3, 2), (3, 1),
    ];
    state.start_new_season_run();
    for (i, &(home, away)) in scores[..games].iter().enumerate() {
        state.launch_season_match();
        let arena = &mut state.match_state.arena;
        arena.player_score = home;
        arena.opponent_score = away;
        arena.striker_mut(TeamSide::Player, RoleSlot::Striker).contribution.goals = home;
        arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).contribution.goals = away;
        let keeper = &mut arena.striker_mut(TeamSide::Player, RoleSlot::Goalie).contribution;
        keeper.saves = 7;
        keeper.knockouts = 1;
        state.complete_season_match_and_advance();
        if pending_rewards && i + 1 == games {
            return;
        }
        while !state.draft_queue.is_empty() {
            state.pick_draft_choice(0);
        }
    }
}

// Render a selected play at real card sizes without changing live rewards
// or having to roll a specific deck in a career save.
fn proof_move(name: &str) -> (CardId, Option<StrikerId>) {
    let id: CardId = serde_json::from_value(serde_json::Value::String(name.into()))
        .expect("unknown card in illustration proof");
    let owner = os_core::all_strikers()
        .into_iter()
        .find(|&s| os_core::strikers::striker_card_ids(s).contains(&id));
    (id, owner)
}

fn showcase_play(state: &mut MatchResource, name: &str, forge: bool) {
    let (id, owner) = proof_move(name);
    if forge {
        state.start_new_season_run();
        state.club.club_funds = 185;
        state.app_screen = AppScreen::ClubShop;
        state.setup_open = false;
        state.draft_open = false;
    } else {
        showcase_results(state, 1, true);
    }
    if id.is_coach_card() {
        if forge {
            // Coach cards use the shop row and the manager's playbook.
            let shop = &mut state.season_run.as_mut().expect("proof season").shop;
            shop.coach_cards.first_mut().expect("coach offer").0 = id;
            state.club.manager_deck[0] = id;
            state.deck_view_coach = true;
        } else {
            state.coach_card_choices[0] = id;
            state.draft_queue = VecDeque::from([DraftPrompt::CoachCard]);
        }
        state.screen_dirty = true;
        return;
    }
    let owner = owner.unwrap_or_else(|| state.club.striker(RoleSlot::Striker).id);
    if !forge {
        let pool = os_core::strikers::striker_card_ids(owner);
        if let Some(start) = pool.iter().position(|&card| card == id) {
            state.card_choices = std::array::from_fn(|i| pool[(start + i) % pool.len()]);
        } else {
            state.card_choices = [id, pool[0], pool[1]];
        }
    }
    let slot = RoleSlot::ALL.into_iter()
        .find(|&s| state.club.striker(s).id == owner)
        .unwrap_or(RoleSlot::Striker);
    let player = state.club.striker_mut(slot);
    *player = PersistentStriker::from_starter(owner, slot);
    if forge {
        // Basic moves sort after all signatures in both gallery and forge.
        if id.is_starter_default() {
            player.deck.retain(|card| card.is_starter_default());
        }
        player.deck[0] = id;
        state.shop_target_slot = slot;
    } else {
        state.draft_queue = VecDeque::from([DraftPrompt::Card { slot }]);
    }
    state.screen_dirty = true;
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
        res.app_screen = AppScreen::LiveMatch;
        res.club_hub_tab = ClubHubTab::Training;
        res.setup_open = true;
        res.setup_dirty = true;
        res.hand_dirty = true;
        res.screen_dirty = true;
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
                    res.app_screen = AppScreen::LiveMatch;
                    res.screen_dirty = true;
                    res.set_player_focus(RoleSlot::Striker, FocusOrder::Scoring);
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
                                MoveTarget::Striker {
                                    team: TeamSide::Player,
                                    slot: RoleSlot::Midfield,
                                },
                                MoveTarget::Striker {
                                    team: TeamSide::Player,
                                    slot: RoleSlot::Goalie,
                                },
                            ]
                            .into_iter()
                            .find(|t| {
                                def.target_rule.is_valid_target(
                                    TeamSide::Player,
                                    def.owner,
                                    *t,
                                    &res.match_state.arena,
                                )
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
                    res.setup_open = false;
                    res.draft_open = false;
                    res.app_screen = AppScreen::LiveMatch;
                    res.screen_dirty = true;
                    res.hand_dirty = true;
                }
                "action_vfx" => {
                    res.match_state.commit_huddle_and_kickoff();
                    res.setup_open = false;
                    res.draft_open = false;
                    res.app_screen = AppScreen::LiveMatch;
                    res.screen_dirty = true;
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
                            card_uid: None,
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
                            tempo_per_hit: 0,
                            tempo_self_draw_req: 0,
                            stun_secs: 0.0,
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
                    // Dubu winding up Frost/Heavy AoE in Player Goalie crease + placed edible & rock Tofu blocks
                    {
                        let dubu = arena.striker_mut(TeamSide::Player, RoleSlot::Goalie);
                        dubu.windup_card = Some((CardId::DubuTofuFortress, MoveTarget::None));
                        dubu.windup_duration = 0.46;
                        dubu.windup_timer = 0.20;
                        dubu.windup_aim_pos = dubu.pos + Vec2::new(120.0, 0.0);
                    }
                    let tofu_edible_id = arena.alloc_id();
                    arena.creations.push(os_core::Creation {
                        id: tofu_edible_id,
                        owner_team: TeamSide::Player,
                        owner_slot: RoleSlot::Goalie,
                        pos: Vec2::new(-505.0, -82.0),
                        radius: 35.0,
                        remaining: 8.0,
                        is_tofu_block: true,
                        is_rock_tofu: false,
                        edible_heal: 260.0,
                        age: 0.4,
                    });
                    let tofu_rock_id = arena.alloc_id();
                    arena.creations.push(os_core::Creation {
                        id: tofu_rock_id,
                        owner_team: TeamSide::Player,
                        owner_slot: RoleSlot::Goalie,
                        pos: Vec2::new(-505.0, 82.0),
                        radius: 38.0,
                        remaining: 8.0,
                        is_tofu_block: true,
                        is_rock_tofu: true,
                        edible_heal: 0.0,
                        age: 0.4,
                    });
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
                        card_id: Some(CardId::EstelleChargedShot),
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
                    res.setup_open = false;
                    res.draft_open = false;
                    res.app_screen = AppScreen::LiveMatch;
                    res.screen_dirty = true;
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
                "live_coaches" => {
                    res.match_state.commit_huddle_and_kickoff();
                    res.setup_open = false;
                    res.draft_open = false;
                    res.app_screen = AppScreen::LiveMatch;
                    res.screen_dirty = true;
                    res.match_state.player_coach.card_cooldown = 0.0;
                    let move_pt = Vec2::new(260.0, 496.0);
                    if res.match_state.command_coach_move(TeamSide::Player, move_pt) {
                        res.coach_waypoint =
                            Some((res.match_state.arena.player_sideline_coach.target_pos, 0.75));
                    }
                    res.match_state
                        .trigger_coach_emote(TeamSide::Player, os_core::CoachEmote::Taunt);
                    res.match_state
                        .trigger_coach_emote(TeamSide::Opponent, os_core::CoachEmote::Point);
                    res.set_player_focus(RoleSlot::Striker, FocusOrder::Scoring);
                    res.hand_dirty = true;
                }
                "career" => {
                    res.app_screen=AppScreen::CareerDesk;
                    res.screen_dirty=true;
                }
                // The showcase career is memory-only. Give career::checkpoint
                // one update to archive the pending decision or finished run
                // before navigating to a menu that reads the archive.
                "title_continue" if res.season_run.is_some() => {
                    res.app_screen = AppScreen::TitleMenu;
                    res.screen_dirty = true;
                }
                "career_returning" if res.app_screen == AppScreen::RunSummary => {
                    res.app_screen = AppScreen::CareerDesk;
                    res.screen_dirty = true;
                }
                "breakwater" | "summit" | "afterdark" => {
                    res.exit_to_exhibition_sandbox();
                    res.match_state.arena.venue=match mode.as_str() {
                        "breakwater"=>os_core::Venue::Breakwater,
                        "summit"=>os_core::Venue::Summit,
                        _=>os_core::Venue::Afterdark,
                    };
                }
                "title_menu" => {
                    res.setup_open = false;
                    res.draft_open = false;
                    res.scoreboard_open = false;
                    res.app_screen = AppScreen::TitleMenu;
                    res.screen_dirty = true;
                }
                "squad_draft" | "squad_draft_full" => {
                    res.begin_season_squad_draft();
                    if mode == "squad_draft_full" {
                        for (slot, id) in [
                            (RoleSlot::Goalie, StrikerId::Mako),
                            (RoleSlot::Midfield, StrikerId::Finii),
                            (RoleSlot::Striker, StrikerId::Vyce),
                        ] {
                            res.assign_slot_character(TeamSide::Player, slot, id);
                        }
                        res.deck_builder_slot = RoleSlot::Striker;
                    }
                }
                "season_hub" => {
                    res.start_new_season_run();
                    let line = res.club.lineup_ids();
                    {
                        let club = &mut res.club;
                        club.relics.push(CoachRelicId::TacticalHeadset);
                        let _ = os_core::award_pair_bond_xp(
                            &mut club.bonds,
                            line[0],
                            line[2],
                            75,
                            &club.relics,
                            &mut club.manager_deck,
                        );
                        let _ = os_core::award_pair_bond_xp(
                            &mut club.bonds,
                            line[1],
                            line[2],
                            155,
                            &club.relics,
                            &mut club.manager_deck,
                        );
                    }
                    let fwd_card = res.week1_starter_card(RoleSlot::Striker);
                    res.club.striker_mut(RoleSlot::Striker).upgrade_card(fwd_card);
                    if let Some(ref mut run) = res.season_run {
                        run.current_turn_offers = vec![
                            ClubEventOffer {
                                id: ClubEventId::ClarionChain1Invite,
                                bonus_card: None,
                                bonus_relic: None,
                            },
                            ClubEventOffer {
                                id: ClubEventId::DuoBobaHangout,
                                bonus_card: None,
                                bonus_relic: None,
                            },
                            ClubEventOffer {
                                id: ClubEventId::AcademyGuestMentor,
                                bonus_card: None,
                                bonus_relic: None,
                            },
                        ];
                    }
                    res.sync_season_match_from_club();
                    res.setup_open = false;
                    res.draft_open = false;
                    res.app_screen = AppScreen::Clubhouse;
                    res.screen_dirty = true;
                    res.setup_dirty = true;
                    res.hand_dirty = true;
                }
                "season_hub_duo" | "season_hub_result" | "season_hub_pending"
                | "title_continue" | "season_hub_done" => {
                    res.start_new_season_run();
                    if let Some(ref mut run) = res.season_run {
                        run.current_turn_offers = vec![
                            ClubEventOffer {
                                id: ClubEventId::ClarionChain1Invite,
                                bonus_card: None,
                                bonus_relic: None,
                            },
                            ClubEventOffer {
                                id: ClubEventId::DuoBobaHangout,
                                bonus_card: None,
                                bonus_relic: None,
                            },
                            ClubEventOffer {
                                id: ClubEventId::AcademyGuestMentor,
                                bonus_card: None,
                                bonus_relic: None,
                            },
                        ];
                    }
                    match mode.as_str() {
                        "season_hub_duo" => {
                            res.selected_schedule_idx = 1;
                            res.schedule_target_a = RoleSlot::Midfield;
                            res.schedule_target_b = RoleSlot::Striker;
                        }
                        "season_hub_result" => {
                            res.schedule_target_a = RoleSlot::Midfield;
                            res.choose_selected_turn_event(0);
                        }
                        "season_hub_pending" | "title_continue" => {
                            res.schedule_target_a = RoleSlot::Striker;
                            res.choose_selected_turn_event(2);
                            if mode == "title_continue" {
                                UI_SHOWCASE_DONE.store(false, Ordering::Relaxed);
                            }
                        }
                        _ => {
                            if let Some(ref mut run) = res.season_run {
                                run.turns_remaining = 0;
                                run.current_turn_offers.clear();
                            }
                        }
                    }
                    res.sync_season_match_from_club();
                    res.setup_open = false;
                    res.draft_open = false;
                    res.app_screen = AppScreen::Clubhouse;
                    res.screen_dirty = true;
                }
                "season_decks" => {
                    res.start_new_season_run();
                    let fwd_card = res.week1_starter_card(RoleSlot::Striker);
                    res.club.striker_mut(RoleSlot::Striker).upgrade_card(fwd_card);
                    if let Some(ref mut run) = res.season_run {
                        run.current_turn_offers = vec![
                            ClubEventOffer {
                                id: ClubEventId::ClarionChain1Invite,
                                bonus_card: None,
                                bonus_relic: None,
                            },
                            ClubEventOffer {
                                id: ClubEventId::DuoBobaHangout,
                                bonus_card: None,
                                bonus_relic: None,
                            },
                            ClubEventOffer {
                                id: ClubEventId::AcademyGuestMentor,
                                bonus_card: None,
                                bonus_relic: None,
                            },
                        ];
                    }
                    res.sync_season_match_from_club();
                    res.setup_open = false;
                    res.draft_open = false;
                    res.deck_builder_slot = RoleSlot::Striker;
                    res.deck_view_coach = false;
                    res.app_screen = AppScreen::SquadDecks;
                    res.screen_dirty = true;
                }
                "season_shop" | "season_shop_unavailable" => {
                    res.start_new_season_run();
                    res.club.club_funds = if mode == "season_shop" { 185 } else { 0 };
                    res.club.relics.push(CoachRelicId::GoldSponsorship);
                    res.sync_season_match_from_club();
                    res.setup_open = false;
                    res.draft_open = false;
                    res.app_screen = AppScreen::ClubShop;
                    res.screen_dirty = true;
                    res.setup_dirty = true;
                    res.hand_dirty = true;
                }
                "season_bracket" | "season_playoffs" | "season_decks_full" => {
                    let games = match mode.as_str() {
                        "season_bracket" => 3,
                        "season_decks_full" => 4,
                        _ => 10,
                    };
                    showcase_results(&mut res, games, false);
                    res.app_screen = if mode == "season_decks_full" {
                        // Post-match picks replace basics first. Exercise an
                        // actually full deck, long titles and overflow to reserve.
                        res.deck_builder_slot = RoleSlot::Striker;
                        let player = res.club.striker_mut(RoleSlot::Striker);
                        let mut pool: Vec<_> = (0..3)
                            .flat_map(|path| os_core::archetype_cards_for_path(player.id, path))
                            .collect();
                        pool.sort_by_key(|&id| {
                            std::cmp::Reverse(card_def(id, CardOwner::Striker(RoleSlot::Striker)).name.len())
                        });
                        for id in pool {
                            if !player.deck.contains(&id) {
                                player.receive_copy(id, false);
                            }
                            if player.deck.len() == 14 && !player.reserve.is_empty() {
                                break;
                            }
                        }
                        res.sync_season_match_from_club();
                        AppScreen::SquadDecks
                    } else {
                        AppScreen::SeasonBracket
                    };
                    res.screen_dirty = true;
                }
                "season_summary" | "career_returning" => {
                    showcase_results(&mut res, 11, false);
                    res.app_screen = AppScreen::RunSummary;
                    res.screen_dirty = true;
                    if mode == "career_returning" {
                        UI_SHOWCASE_DONE.store(false, Ordering::Relaxed);
                    }
                }
                "season_vs" => {
                    res.start_new_season_run();
                    res.sync_season_match_from_club();
                    res.setup_open = false;
                    res.draft_open = false;
                    res.app_screen = AppScreen::PreMatchVs;
                    res.screen_dirty = true;
                }
                "season_rewards" | "season_loss" => {
                    showcase_results(&mut res, if mode == "season_loss" { 2 } else { 1 }, true);
                }
                name if name.starts_with("proof_reward_") => {
                    showcase_play(&mut res, &name["proof_reward_".len()..], false);
                }
                name if name.starts_with("proof_forge_") => {
                    showcase_play(&mut res, &name["proof_forge_".len()..], true);
                }
                name if name.starts_with("proof_deck_") => {
                    showcase_play(&mut res, &name["proof_deck_".len()..], true);
                    res.deck_builder_slot = res.shop_target_slot;
                    res.app_screen = AppScreen::SquadDecks;
                }
                name if name.starts_with("proof_starter_") => {
                    let (id, owner) = proof_move(&name["proof_starter_".len()..]);
                    let owner = owner.expect("the opening draft requires a striker move");
                    let index = week1_starter_choices(owner).iter().position(|&c| c == id)
                        .expect("this move is not offered in the opening draft");
                    res.begin_season_squad_draft();
                    let slot = RoleSlot::Striker;
                    res.assign_slot_character(TeamSide::Player, slot, owner);
                    res.deck_builder_slot = slot;
                    res.season_starter_indices[slot.index()] = index;
                }
                _ => {
                    res.app_screen = AppScreen::LiveMatch;
                    res.screen_dirty = true;
                }
            }
        }
    }

    if res.app_screen == AppScreen::LiveMatch {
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
                "live_coaches" => {
                    res.match_state.commit_huddle_and_kickoff();
                    res.setup_open = false;
                    res.draft_open = false;
                    res.app_screen = AppScreen::LiveMatch;
                    res.screen_dirty = true;
                    res.match_state.player_coach.card_cooldown = 0.0;
                    let move_pt = Vec2::new(260.0, 496.0);
                    if res.match_state.command_coach_move(TeamSide::Player, move_pt) {
                        res.coach_waypoint =
                            Some((res.match_state.arena.player_sideline_coach.target_pos, 0.75));
                    }
                    res.match_state
                        .trigger_coach_emote(TeamSide::Player, os_core::CoachEmote::Taunt);
                    res.match_state
                        .trigger_coach_emote(TeamSide::Opponent, os_core::CoachEmote::Point);
                    res.set_player_focus(RoleSlot::Striker, FocusOrder::Scoring);
                    res.hand_dirty = true;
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
    let prev_hand_uids: Vec<u64> = res
        .match_state
        .player_coach
        .deck
        .hand
        .iter()
        .map(|c| c.uid)
        .collect();
    let prev_cd_ready = res.match_state.player_coach.card_cooldown <= 0.0;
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
        if r.season_run.is_none() {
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
            if res.season_run.is_some() {
                res.complete_season_match_and_advance();
            } else {
                res.club_hub_tab = ClubHubTab::Training;
                res.setup_open = true;
                res.setup_dirty = true;
                res.hand_dirty = true;
            }
        } else {
            res.post_match_timer = Some(remaining);
        }
    }

    let phase_changed =
        std::mem::discriminant(&prev_phase) != std::mem::discriminant(&res.match_state.phase);
    let hand_uids_changed = res.match_state.player_coach.deck.hand.len() != prev_hand_uids.len()
        || res
            .match_state
            .player_coach
            .deck
            .hand
            .iter()
            .zip(prev_hand_uids.iter())
            .any(|(c, uid)| c.uid != *uid);
    let cd_ready_changed = prev_cd_ready != (res.match_state.player_coach.card_cooldown <= 0.0);
    if phase_changed || hand_uids_changed || cd_ready_changed {
        if phase_changed
            || !matches!(
                res.match_state.phase,
                MatchPhase::CoachHuddle | MatchPhase::LivePoint { .. }
            )
        {
            res.pending_card_uid = None;
        }
        res.hand_dirty = true;
    }
    } // end if res.app_screen == AppScreen::LiveMatch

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_play_proofs_resolve_to_their_real_card_views() {
        let mut state = MatchResource::new();
        let mut counts = (0, 0);
        for &id in CardId::ALL_BUILTINS {
            let label = format!("{id:?}");
            let (resolved, owner) = proof_move(&label);
            assert_eq!(id, resolved);
            if owner.is_some() {
                continue;
            }
            showcase_play(&mut state, &label, true);
            if id.is_coach_card() {
                counts.0 += 1;
                assert!(state.deck_view_coach);
                assert_eq!(state.club.manager_deck[0], id);
                assert_eq!(state.season_run.as_ref().unwrap().shop.coach_cards[0].0, id);
            } else {
                counts.1 += 1;
                let deck = &state.club.striker(state.shop_target_slot).deck;
                assert_eq!(deck[0], id);
                if id.is_starter_default() {
                    assert!(deck.iter().all(|c| c.is_starter_default()));
                }
            }
        }
        assert_eq!(counts, (13, 9));
        showcase_play(&mut state, "DuoTwinBlitz", false);
        assert_eq!(state.draft_queue.front(), Some(&DraftPrompt::CoachCard));
        assert_eq!(state.coach_card_choices[0], CardId::DuoTwinBlitz);
        showcase_play(&mut state, "PowerStrike", false);
        assert_eq!(state.card_choices[0], CardId::PowerStrike);
    }

    #[test]
    fn draft_supports_each_new_kit_in_each_role_with_all_six_openers() {
        let mut state = MatchResource::new();
        state.begin_season_squad_draft();
        for slot in RoleSlot::ALL {
            for id in [
                StrikerId::Finii,
                StrikerId::Kazan,
                StrikerId::Mako,
                StrikerId::Nao,
                StrikerId::Octavia,
                StrikerId::Vyce,
            ] {
                state.assign_slot_character(TeamSide::Player, slot, id);
                let choices = week1_starter_choices(id);
                assert_eq!(choices.len(), 6, "{id:?}");
                for (index, card) in choices.into_iter().enumerate() {
                    state.select_week1_starter(slot, index);
                    let player = &state.club.strikers[slot.index()];
                    assert_eq!(player.id, id);
                    assert_eq!(state.match_state.arena.striker(TeamSide::Player, slot).id, id);
                    assert_eq!(state.week1_starter_card(slot), card);
                    assert_eq!(player.deck, build_week1_starter_deck(card));
                    assert!(os_core::archetype_cards_for_path(id, player.path).contains(&card));
                }
            }
        }
    }

    #[test]
    fn legacy_career_preserves_builds_and_extends_the_roster() {
        let mut snapshot = serde_json::to_value(MatchResource::new()).unwrap();
        snapshot["striker_archetypes"] = serde_json::json!([1, 0, 2, 1, 2, 0]);
        let restored: MatchResource = serde_json::from_value(snapshot).unwrap();
        assert_eq!(restored.archetype_index(StrikerId::Juliette), 1);
        assert_eq!(restored.archetype_index(StrikerId::Era), 2);
        for id in os_core::all_strikers().into_iter().skip(6) {
            assert_eq!(restored.archetype_index(id), 0);
        }
        let mut previous = serde_json::to_value(restored).unwrap();
        previous["striker_archetypes"] = serde_json::json!(vec![2; 15]);
        let upgraded: MatchResource = serde_json::from_value(previous).unwrap();
        for (index, id) in os_core::all_strikers().into_iter().enumerate() {
            assert_eq!(upgraded.archetype_index(id), if index < 15 { 2 } else { 0 });
        }
    }

    #[test]
    fn role_swap_updates_club_match_and_deck_slot() {
        let mut res = MatchResource::new();
        res.deck_builder_slot = RoleSlot::Goalie;
        assert_eq!(res.club.strikers[RoleSlot::Goalie.index()].id, StrikerId::Dubu);
        assert_eq!(res.club.strikers[RoleSlot::Striker.index()].id, StrikerId::Juliette);

        res.set_role_for_striker_slot(TeamSide::Player, RoleSlot::Goalie, RoleSlot::Striker);

        assert_eq!(res.club.strikers[RoleSlot::Goalie.index()].id, StrikerId::Juliette);
        assert_eq!(res.club.strikers[RoleSlot::Striker.index()].id, StrikerId::Dubu);
        assert_eq!(res.deck_builder_slot, RoleSlot::Striker);
        assert_eq!(
            res.match_state.arena.striker(TeamSide::Player, RoleSlot::Goalie).id,
            StrikerId::Juliette
        );
        assert_eq!(
            res.match_state.arena.striker(TeamSide::Player, RoleSlot::Striker).id,
            StrikerId::Dubu
        );
        assert_eq!(
            res.player_focus_orders[RoleSlot::Goalie.index()],
            res.match_state
                .arena
                .striker(TeamSide::Player, RoleSlot::Goalie)
                .focus_order
        );
    }

    #[test]
    fn cycle_slot_character_swaps_and_brings_in_strikers_and_preserves_on_rematch() {
        let mut res = MatchResource::new();
        // Cycle Player Goalie (Dubu -> Kai)
        res.cycle_slot_character(TeamSide::Player, RoleSlot::Goalie, 1);
        assert_eq!(res.club.strikers[RoleSlot::Goalie.index()].id, StrikerId::Kai);
        assert_eq!(
            res.match_state.arena.striker(TeamSide::Player, RoleSlot::Goalie).id,
            StrikerId::Kai
        );

        // Cycle across the original roster boundary (X -> Juno).
        res.cycle_slot_character(TeamSide::Opponent, RoleSlot::Striker, 1);
        assert_eq!(res.opponent_lineup[RoleSlot::Striker.index()], StrikerId::Juno);
        assert_eq!(
            res.match_state.arena.striker(TeamSide::Opponent, RoleSlot::Striker).id,
            StrikerId::Juno
        );

        // Rematch preserves custom lineups on both teams
        res.reset_match(res.seed + 1, res.lineup_index, false);
        assert_eq!(res.club.strikers[RoleSlot::Goalie.index()].id, StrikerId::Kai);
        assert_eq!(res.opponent_lineup[RoleSlot::Striker.index()], StrikerId::Juno);
        assert_eq!(
            res.match_state.arena.striker(TeamSide::Player, RoleSlot::Goalie).id,
            StrikerId::Kai
        );
        assert_eq!(
            res.match_state.arena.striker(TeamSide::Opponent, RoleSlot::Striker).id,
            StrikerId::Juno
        );

        // Swap matchup resets both lineups to the flipped trio
        res.swap_trio_matchup();
        assert_eq!(res.club.lineup_ids(), [StrikerId::Era, StrikerId::Kai, StrikerId::X]);
        assert_eq!(res.opponent_lineup, [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette]);
    }

    #[test]
    fn season_run_week1_setup_schedule_shop_and_exhibition_toggle() {
        let mut res = MatchResource::new();
        assert!(!res.is_season_mode());

        res.start_new_season_run();
        assert!(res.is_season_mode());
        assert!(res.is_week1_pre_match());
        assert!(res.setup_open);
        assert_eq!(res.club.club_funds, 100);
        assert_eq!(res.club.strikers[0].deck.len(), 10);

        // Week 1 starter card cycle updates the 2 signature copies cleanly
        let first_starter = res.week1_starter_card(RoleSlot::Striker);
        res.cycle_week1_starter(RoleSlot::Striker);
        let second_starter = res.week1_starter_card(RoleSlot::Striker);
        assert_ne!(first_starter, second_starter);
        assert_eq!(
            res.club.strikers[RoleSlot::Striker.index()]
                .deck
                .iter()
                .filter(|&&c| c == second_starter)
                .count(),
            2
        );

        // Week 1 striker swap keeps rival strictly non-overlapping
        res.cycle_slot_character(TeamSide::Player, RoleSlot::Goalie, 1);
        let player_ids = res.club.lineup_ids();
        let rival_ids = res.season_run.as_ref().unwrap().upcoming_rival.lineup;
        assert!(player_ids.iter().all(|p| !rival_ids.contains(p)));

        // Playing a Pick-3 Club Turn event consumes 1 turn, rolls 3 fresh options, and updates club/match
        let turns_before = res.season_run.as_ref().unwrap().turns_remaining;
        assert_eq!(turns_before, 5);
        assert_eq!(res.season_run.as_ref().unwrap().turns_total, 5);
        assert_eq!(res.season_run.as_ref().unwrap().current_turn_offers.len(), 3);
        // Replace offer 0 with deterministic non-draft event if needed
        if let Some(ref mut run) = res.season_run {
            run.current_turn_offers[0] = ClubEventOffer {
                id: ClubEventId::IronBodyDrill,
                bonus_card: None,
                bonus_relic: None,
            };
        }
        res.choose_selected_turn_event(0);
        let turns_after = res.season_run.as_ref().unwrap().turns_remaining;
        assert_eq!(turns_after, turns_before - 1);
        assert_eq!(res.season_run.as_ref().unwrap().current_turn_offers.len(), 3);

        // Shop upgrade (+) & cut basic
        res.shop_target_slot = RoleSlot::Striker;
        res.buy_shop_upgrade_card(second_starter);
        assert_eq!(
            res.club.strikers[RoleSlot::Striker.index()].upgraded_count(second_starter),
            1
        );
        let len_before = res.club.strikers[RoleSlot::Striker.index()].deck.len();
        res.buy_shop_cut_basic(CardId::BasicSmack);
        assert_eq!(
            res.club.strikers[RoleSlot::Striker.index()].deck.len(),
            len_before - 1
        );

        // Exiting to Exhibition Sandbox restores full preset mode
        res.exit_to_exhibition_sandbox();
        assert!(!res.is_season_mode());
        assert_eq!(res.app_screen, AppScreen::LiveMatch);
        assert!(!res.setup_open);
        assert_eq!(res.club.strikers[RoleSlot::Striker.index()].deck.len(), 10);
    }

    #[test]
    fn draft_swap_keeps_selected_position_and_lab_restores_career_stats() {
        let mut s = MatchResource::new();
        s.begin_season_squad_draft();
        let position = RoleSlot::Striker;
        let incoming = s.club.strikers[RoleSlot::Goalie.index()].id;
        s.select_week1_starter(RoleSlot::Goalie, 1);
        let card = s.week1_starter_card(RoleSlot::Goalie);
        s.deck_builder_slot = position;
        s.assign_slot_character(TeamSide::Player, position, incoming);
        assert_eq!(s.deck_builder_slot, position);
        assert_eq!(s.club.strikers[position.index()].id, incoming);
        assert_eq!(s.week1_starter_card(position), card);

        crate::career::sign_contract(&mut s);
        s.launch_season_match();
        for st in &mut s.match_state.arena.strikers { st.base_stats.power += 6.0; }
        let powers = |s: &MatchResource| s.match_state.arena.strikers.iter()
            .map(|st| st.base_stats.power).collect::<Vec<_>>();
        let before = powers(&s);
        let mut lab = crate::editor::EditorState::new();
        crate::editor::setup_lab_arena(&mut lab, &mut s);
        crate::editor::exit_lab_arena(&mut lab, &mut s);
        assert_eq!(powers(&s), before);
    }

    #[test]
    fn app_screen_roguelite_shell_lifecycle_and_coach_card_draft() {
        let mut res = MatchResource::new();
        assert_eq!(res.app_screen, AppScreen::TitleMenu);
        assert!(!res.setup_open);

        res.begin_season_squad_draft();
        assert_eq!(res.app_screen, AppScreen::SquadDraft);
        assert!(!res.setup_open);
        assert_eq!(
            res.club.manager_deck,
            vec![CardId::TacticalPress, CardId::DefensiveFormation]
        );

        res.app_screen = AppScreen::Clubhouse;
        res.app_screen = AppScreen::PreMatchVs;
        res.launch_season_match();
        assert_eq!(res.app_screen, AppScreen::LiveMatch);
        assert!(!res.setup_open);

        // Simulate 2nd win -> milestone CoachCard pushed after 3 Striker cards
        if let Some(ref mut run) = res.season_run {
            run.wins = 1;
        }
        res.match_state.arena.player_score = 3;
        res.match_state.arena.opponent_score = 1;
        res.match_state
            .arena
            .striker_mut(TeamSide::Player, RoleSlot::Goalie)
            .contribution
            .saves = 6;
        res.complete_season_match_and_advance();

        assert_eq!(res.app_screen, AppScreen::PostMatchRewards);
        assert!(!res.draft_open);
        assert!(!res.setup_open);
        let report = res.last_match_report.as_ref().expect("report recorded");
        assert!(report.won);
        assert_eq!(report.player_score, 3);
        assert_eq!(report.opponent_score, 1);
        assert_eq!(report.mvp_slot, RoleSlot::Goalie);
        assert_eq!(report.saves, 6);
        assert_eq!(res.draft_queue.len(), 4);
        assert_eq!(res.draft_queue.back(), Some(&DraftPrompt::CoachCard));

        // Pick all 3 Striker cards + milestone CoachCard
        for _ in 0..3 {
            res.pick_draft_choice(0);
        }
        assert_eq!(res.draft_queue.front(), Some(&DraftPrompt::CoachCard));
        let before_coach = res.club.manager_deck.len();
        res.pick_draft_choice(0);
        assert_eq!(res.club.manager_deck.len(), before_coach + 1);
        assert!(res.draft_queue.is_empty());
        assert_eq!(res.app_screen, AppScreen::PostMatchRewards);
    }
}
