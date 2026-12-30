use glam::Vec2;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::ai;
use crate::arena::{
    player_coach_rail_point, project_player_coach_rail, ActivePointTactic, ArenaState,
    BeamFlash, BeamStyle, CoachCommandKind, CoachEmote, EventTag, GoalCelebrationInfo,
    Projectile, QueuedCard, SimEvent, StrikerEntity, TofuDish, ARENA_HALF_H, ARENA_HALF_W,
    COACH_CARD_INTERVAL_SECS, COACH_OPENING_INTERVAL_SECS, COACH_TACTIC_DURATION_SECS,
    GOAL_HALF_H,
};
use crate::awakenings::AwakeningId;
use crate::campaign::ClubRoster;
use crate::cards::{
    build_coach_deck, build_striker_personal_deck, build_striker_personal_deck_with_upgrades,
    card_def, CardDef, CardEffect, CardId, CardInstance, CardOwner, DeckState, MoveTag, MoveTarget,
};
use crate::physics;
use crate::roguelite::{CoachRelicId, RivalClubSpec};
use crate::roster::StrikerId;
use crate::stats::{FocusOrder, RoleSlot, StatusKind, TeamSide};

const POINT_OVERTIME_SECONDS: f32 = 32.0;

fn default_coach_card_pool() -> Vec<CardId> {
    vec![
        CardId::TacticalPress,
        CardId::SecondWind,
        CardId::CoachsOverdrive,
        CardId::ExploitOpening,
        CardId::DefensiveFormation,
        CardId::PowerPlay,
    ]
}

/// Per-stack stamina cost reduction granted by `StatusKind::Tempo` (10% per stack, up to 60% off).
pub const TEMPO_STAMINA_DISCOUNT_PER_STACK: f32 = 0.10;
pub const TEMPO_MAX_STAMINA_DISCOUNT: f32 = 0.60;

/// Effective stamina cost for a specific Striker after Tempo / RollMomentum / PerpetualRoll discounts.
pub fn effective_stamina_cost_for_striker(s: &StrikerEntity, def: &CardDef) -> f32 {
    if def.stamina_cost <= 0.0 {
        return 0.0;
    }
    let mut cost = def.stamina_cost;
    if def.tags.contains(&MoveTag::Mobility) {
        let discount = s.status_stacks(StatusKind::RollMomentum) * 4.0
            + if s.has_awakening(AwakeningId::PerpetualRoll) {
                6.0
            } else {
                0.0
            };
        cost = (cost - discount).max(4.0);
    }
    let tempo_stacks = s.status_stacks(StatusKind::Tempo).round().max(0.0);
    if tempo_stacks > 0.0 {
        let discount = (tempo_stacks * TEMPO_STAMINA_DISCOUNT_PER_STACK)
            .min(TEMPO_MAX_STAMINA_DISCOUNT);
        cost = (cost * (1.0 - discount)).max(4.0);
    }
    cost
}

/// Effective stamina cost for a specific Striker including arena Point Tactic discounts.
pub fn effective_stamina_cost_in_arena(
    arena: &ArenaState,
    striker_idx: usize,
    def: &CardDef,
) -> f32 {
    let s = &arena.strikers[striker_idx];
    let mut cost = effective_stamina_cost_for_striker(s, def);
    if def.stamina_cost > 0.0
        && arena.point_tactic(s.team).is_some_and(|t| {
            t.card_id == CardId::SecondWind
                && t.target
                    == MoveTarget::Striker {
                        team: s.team,
                        slot: s.role,
                    }
        })
    {
        cost = (cost * 0.80).max(4.0);
    }
    cost
}

/// Effective stamina cost after Tempo / RollMomentum / PerpetualRoll discounts and Point Tactics.
pub fn effective_stamina_cost(arena: &ArenaState, side: TeamSide, def: &CardDef) -> f32 {
    let CardOwner::Striker(slot) = def.owner else {
        return def.stamina_cost;
    };
    let Some(idx) = arena.striker_index(side, slot) else {
        return def.stamina_cost;
    };
    effective_stamina_cost_in_arena(arena, idx, def)
}

/// Effective stamina cost for a specific `CardInstance`, applying `-2` (min `6.0`) when `upgraded`.
pub fn effective_stamina_cost_for_instance(
    arena: &ArenaState,
    striker_idx: usize,
    inst: &CardInstance,
) -> f32 {
    let def = inst.def();
    let cost = effective_stamina_cost_in_arena(arena, striker_idx, &def);
    apply_upgrade_discount(cost, inst.upgraded && def.stamina_cost > 0.0)
}

/// The same per-copy discount is shown in the deck gallery and applied in play.
pub fn apply_upgrade_discount(cost: f32, upgraded: bool) -> f32 {
    if upgraded { (cost - 2.0).max(6.0_f32.min(cost)) } else { cost }
}

#[test]
fn upgrade_discount_respects_floor_and_free_cards() {
    for (base, discounted) in [(0.,0.),(4.,4.),(7.,6.),(10.,8.),(20.,18.),(30.,28.)] {
        assert_eq!(apply_upgrade_discount(base, true), discounted);
        assert_eq!(apply_upgrade_discount(base, false), base);
    }
}

/// Applies kickoff / point-start Awakening and Relic triggers (MirageDrive, ImmovableObject, FiveStarChef, ConditioningShaker).
pub fn apply_step_start_awakenings(arena: &mut ArenaState, kickoff: bool) {
    let p_shaker = arena.team_has_relic(TeamSide::Player, CoachRelicId::ConditioningShaker);
    let o_shaker = arena.team_has_relic(TeamSide::Opponent, CoachRelicId::ConditioningShaker);
    for s in &mut arena.strikers {
        if s.is_ko() {
            continue;
        }
        if s.has_awakening(AwakeningId::MirageDrive)
            && s.status_stacks(StatusKind::DodgeCharges) < 0.5
        {
            s.add_dodge_charges(1, 3.5);
        }
        if s.has_awakening(AwakeningId::ImmovableObject) {
            s.add_guard(110.0);
        }
        if kickoff
            && ((s.team == TeamSide::Player && p_shaker)
                || (s.team == TeamSide::Opponent && o_shaker))
        {
            s.add_guard(65.0);
        }
    }

    for team in [TeamSide::Player, TeamSide::Opponent] {
        let has_chef = RoleSlot::ALL.into_iter().any(|r| {
            let s = arena.striker(team, r);
            !s.is_ko() && s.has_awakening(AwakeningId::FiveStarChef)
        });
        let existing = arena.tofu_dishes.iter().any(|d| d.team == team);
        if has_chef && (kickoff || !existing) {
            let id = arena.alloc_id();
            arena.tofu_dishes.push(TofuDish {
                id,
                team,
                pos: Vec2::new(team.forward_x() * 170.0, 0.0),
                radius: 28.0,
                heal_stagger: 120.0,
                restore_stamina: 12.0,
                grant_wildfire: false,
                grant_supercharge: false,
                remaining: 9.0,
                soondubu_kind: None,
                start_pos: Vec2::new(team.forward_x() * 170.0, 0.0),
                flight_elapsed: 0.0,
                flight_duration: 0.0,
            });
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchConfig {
    pub goals_to_win: u32,
    pub manager_play_limit: u32,
    pub step_duration: f32,
    pub fixed_dt: f32,
    pub goal_celebration_duration: f32,
}

impl Default for MatchConfig {
    fn default() -> Self {
        Self {
            goals_to_win: 3,
            manager_play_limit: 1,
            step_duration: 1.8,
            fixed_dt: 1.0 / 60.0,
            goal_celebration_duration: 2.65,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MatchPhase {
    /// Between points (and pre-kickoff): Coach assigns Focus Orders & optional Tactic card.
    CoachHuddle,
    /// Real-time point in progress: Strikers draw & cast moves autonomously from personal decks.
    LivePoint {
        elapsed: f32,
    },
    GoalCelebration {
        scorer: TeamSide,
        remaining: f32,
    },
    MatchOver {
        winner: TeamSide,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardPlayOutcome {
    Queued,
    Unqueued,
    ResolvedImmediate,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CoachHuddleState {
    pub deck: DeckState,
    pub manager_plays_used: u32,
    pub manager_play_limit: u32,
    pub bonus_next_huddle_draws: usize,
    pub queued_card: Option<QueuedCard>,
    #[serde(default)]
    pub card_cooldown: f32,
    #[serde(default)]
    pub focus_call_cooldown: f32,
}

pub type TeamTurnState = CoachHuddleState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchState {
    pub config: MatchConfig,
    pub arena: ArenaState,
    pub player_coach: CoachHuddleState,
    pub opponent_coach: CoachHuddleState,
    pub phase: MatchPhase,
    /// Current point number (1-indexed).
    pub step_number: u32,
    pub events: Vec<SimEvent>,
    pub rng_seed: u64,
    #[serde(default)]
    pub auto_player_coach: bool,
    #[serde(default = "default_rng", with = "match_random_stream")]
    rng: ChaCha8Rng,
    sim_accumulator: f32,
}

// Persist the deal stream, including how far play has advanced through it.
mod match_random_stream {
    use super::*;
    pub fn serialize<S: serde::Serializer>(rng: &ChaCha8Rng, serializer: S) -> Result<S::Ok,S::Error> {
        (rng.get_seed(),rng.get_stream(),rng.get_word_pos()).serialize(serializer)
    }
    pub fn deserialize<'de,D: serde::Deserializer<'de>>(deserializer:D)->Result<ChaCha8Rng,D::Error>{
        let (seed,stream,offset)=<([u8;32],u64,u128)>::deserialize(deserializer)?;
        let mut rng=ChaCha8Rng::from_seed(seed);
        rng.set_stream(stream);
        rng.set_word_pos(offset);
        Ok(rng)
    }
}

fn default_rng() -> ChaCha8Rng {
    ChaCha8Rng::seed_from_u64(42)
}

impl MatchState {
    pub fn new_from_club(
        club: &ClubRoster,
        opponent_lineup: [StrikerId; 3],
        seed: u64,
        config: MatchConfig,
    ) -> Self {
        Self::new_from_club_with_rivals(club, opponent_lineup, &[None, None, None], true, seed, config)
    }

    pub fn new_from_club_with_rivals(
        club: &ClubRoster,
        opponent_lineup: [StrikerId; 3],
        opponent_custom_decks: &[Option<Vec<CardId>>; 3],
        awakenings_enabled: bool,
        seed: u64,
        config: MatchConfig,
    ) -> Self {
        let player_lineup = [club.strikers[0].id, club.strikers[1].id, club.strikers[2].id];
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut player_coach_deck = build_coach_deck(&club.manager_deck, &mut rng);
        if club.relics.contains(&CoachRelicId::TacticalHeadset) {
            player_coach_deck.hand_limit = 4;
        }
        let mut opponent_coach_deck = build_coach_deck(&default_coach_card_pool(), &mut rng);
        player_coach_deck.draw_to_limit(&mut rng);
        opponent_coach_deck.draw_to_limit(&mut rng);

        let mut arena = ArenaState::new(player_lineup, opponent_lineup);
        arena.rng_state = seed ^ 0x5EED_CAFE_u64;
        arena.player_coach_gender = club.coach_gender;
        arena.player_relics = club.relics.clone();
        arena.player_bonds = club.bonds.clone();
        let manager_limit = config.manager_play_limit;

        for (i, ps) in club.strikers.iter().enumerate() {
            let slot = RoleSlot::ALL[i];
            let deck_seed_offset = (i as u64 + 1).wrapping_mul(0x9E37_79B9);
            let mut lcg = arena.rng_state.wrapping_add(deck_seed_offset);
            let personal = build_striker_personal_deck_with_upgrades(
                ps.id,
                slot,
                Some(&ps.deck),
                &ps.upgraded_copies,
                &mut lcg,
            );
            let s = arena.striker_mut(TeamSide::Player, slot);
            s.base_stats = ps.stats;
            s.traits = ps.traits.clone();
            if awakenings_enabled {
                s.awakenings = ps.awakenings.clone();
            }
            s.personal_deck = personal;
            if s.has_weight_shift_kit() {
                s.ensure_weight_stance();
            }
            s.focus_order = crate::ai::striker_default_focus_order(s, slot)
                .unwrap_or_else(|| FocusOrder::default_for_role(slot));
            let d = s.derived();
            s.stagger = d.max_stagger;
            s.stamina = d.max_stamina;
        }

        for (i, opp_id) in opponent_lineup.iter().enumerate() {
            let slot = RoleSlot::ALL[i];
            let mut lcg = arena
                .rng_state
                .wrapping_add((i as u64 + 4).wrapping_mul(0x9E37_79B9));
            let custom = opponent_custom_decks[i].as_deref();
            let personal = build_striker_personal_deck(*opp_id, slot, custom, &mut lcg);
            let s = arena.striker_mut(TeamSide::Opponent, slot);
            s.personal_deck = personal;
            if s.has_weight_shift_kit() {
                s.ensure_weight_stance();
            }
            s.focus_order = crate::ai::striker_default_focus_order(s, slot)
                .unwrap_or_else(|| FocusOrder::default_for_role(slot));
        }

        let mut state = Self {
            config,
            arena,
            player_coach: CoachHuddleState {
                deck: player_coach_deck,
                manager_plays_used: 0,
                manager_play_limit: manager_limit,
                bonus_next_huddle_draws: 0,
                queued_card: None,
                card_cooldown: 0.0,
                focus_call_cooldown: 0.0,
            },
            opponent_coach: CoachHuddleState {
                deck: opponent_coach_deck,
                manager_plays_used: 0,
                manager_play_limit: manager_limit,
                bonus_next_huddle_draws: 0,
                queued_card: None,
                card_cooldown: 0.0,
                focus_call_cooldown: 0.0,
            },
            phase: MatchPhase::CoachHuddle,
            step_number: 1,
            events: Vec::new(),
            rng_seed: seed,
            auto_player_coach: false,
            rng,
            sim_accumulator: 0.0,
        };
        state.events.push(SimEvent {
            step: 1,
            message: "Coach Huddle: Set Focus Orders & optionally play 1 Coach Tactic before Kickoff."
                .to_string(),
            world_pos: None,
            tag: EventTag::Info,
        });
        if awakenings_enabled {
            apply_step_start_awakenings(&mut state.arena, true);
        }
        state
    }

    /// Starts a match against a scaled `RivalClubSpec` (stat scaling, awakenings, upgraded cards, and relics).
    pub fn new_from_club_and_rival(
        club: &ClubRoster,
        rival: &RivalClubSpec,
        seed: u64,
        config: MatchConfig,
    ) -> Self {
        let mut state = Self::new_from_club_with_rivals(
            club,
            rival.lineup,
            &rival.custom_decks,
            true,
            seed,
            config,
        );
        state.arena.opponent_relics = rival.relics.clone();
        if rival.relics.contains(&CoachRelicId::TacticalHeadset) {
            state.opponent_coach.deck.hand_limit = 4;
            let mut rng = state.rng.clone();
            state.opponent_coach.deck.draw_to_limit(&mut rng);
            state.rng = rng;
        }
        let opp_shaker = rival.relics.contains(&CoachRelicId::ConditioningShaker);
        for (i, slot) in RoleSlot::ALL.into_iter().enumerate() {
            let mut lcg = state
                .arena
                .rng_state
                .wrapping_add((i as u64 + 10).wrapping_mul(0x9E37_79B9));
            let custom = rival.custom_decks[i].as_deref();
            let personal = build_striker_personal_deck_with_upgrades(
                rival.lineup[i],
                slot,
                custom,
                &rival.upgraded_copies[i],
                &mut lcg,
            );
            let s = state.arena.striker_mut(TeamSide::Opponent, slot);
            s.base_stats.resilience += rival.stat_bonus_all;
            s.base_stats.power += rival.stat_bonus_all;
            s.base_stats.endurance += rival.stat_bonus_all;
            s.base_stats.speed += rival.stat_bonus_all;
            s.base_stats.wit += rival.stat_bonus_all;
            s.awakenings = rival.awakenings[i].clone();
            s.personal_deck = personal;
            let d = s.derived();
            s.stagger = d.max_stagger;
            s.stamina = d.max_stamina;
            if s.has_awakening(AwakeningId::MirageDrive)
                && s.status_stacks(StatusKind::DodgeCharges) < 0.5
            {
                s.add_dodge_charges(1, 3.5);
            }
            if s.has_awakening(AwakeningId::ImmovableObject) {
                s.add_guard(110.0);
            }
            if opp_shaker {
                s.add_guard(65.0);
            }
        }
        state
    }

    pub fn new_seeded(
        player_lineup: [StrikerId; 3],
        opponent_lineup: [StrikerId; 3],
        seed: u64,
        config: MatchConfig,
    ) -> Self {
        Self::new_seeded_with_decks(
            player_lineup,
            opponent_lineup,
            &[None, None, None],
            seed,
            config,
        )
    }

    pub fn new_seeded_with_decks(
        player_lineup: [StrikerId; 3],
        opponent_lineup: [StrikerId; 3],
        player_custom_decks: &[Option<Vec<CardId>>; 3],
        seed: u64,
        config: MatchConfig,
    ) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let pool = default_coach_card_pool();
        let mut player_coach_deck = build_coach_deck(&pool, &mut rng);
        let mut opponent_coach_deck = build_coach_deck(&pool, &mut rng);
        player_coach_deck.draw_to_limit(&mut rng);
        opponent_coach_deck.draw_to_limit(&mut rng);

        let mut arena = ArenaState::new(player_lineup, opponent_lineup);
        arena.rng_state = seed ^ 0x5EED_CAFE_u64;
        for (i, pid) in player_lineup.iter().enumerate() {
            let slot = RoleSlot::ALL[i];
            let mut lcg = arena
                .rng_state
                .wrapping_add((i as u64 + 1).wrapping_mul(0x9E37_79B9));
            let custom = player_custom_decks[i].as_deref();
            let s_ent = arena.striker_mut(TeamSide::Player, slot);
            s_ent.personal_deck =
                build_striker_personal_deck(*pid, slot, custom, &mut lcg);
            if s_ent.has_weight_shift_kit() {
                s_ent.ensure_weight_stance();
            }
            s_ent.focus_order = crate::ai::striker_default_focus_order(s_ent, slot)
                .unwrap_or_else(|| FocusOrder::default_for_role(slot));
        }
        for (i, oid) in opponent_lineup.iter().enumerate() {
            let slot = RoleSlot::ALL[i];
            let mut lcg = arena
                .rng_state
                .wrapping_add((i as u64 + 4).wrapping_mul(0x9E37_79B9));
            let s_ent = arena.striker_mut(TeamSide::Opponent, slot);
            s_ent.personal_deck =
                build_striker_personal_deck(*oid, slot, None, &mut lcg);
            if s_ent.has_weight_shift_kit() {
                s_ent.ensure_weight_stance();
            }
            s_ent.focus_order = crate::ai::striker_default_focus_order(s_ent, slot)
                .unwrap_or_else(|| FocusOrder::default_for_role(slot));
        }

        let manager_limit = config.manager_play_limit;
        let mut state = Self {
            config,
            arena,
            player_coach: CoachHuddleState {
                deck: player_coach_deck,
                manager_plays_used: 0,
                manager_play_limit: manager_limit,
                bonus_next_huddle_draws: 0,
                queued_card: None,
                card_cooldown: 0.0,
                focus_call_cooldown: 0.0,
            },
            opponent_coach: CoachHuddleState {
                deck: opponent_coach_deck,
                manager_plays_used: 0,
                manager_play_limit: manager_limit,
                bonus_next_huddle_draws: 0,
                queued_card: None,
                card_cooldown: 0.0,
                focus_call_cooldown: 0.0,
            },
            phase: MatchPhase::CoachHuddle,
            step_number: 1,
            events: Vec::new(),
            rng_seed: seed,
            auto_player_coach: false,
            rng,
            sim_accumulator: 0.0,
        };
        state.events.push(SimEvent {
            step: 1,
            message: "Coach Huddle: Set Focus Orders & optionally play 1 Coach Tactic before Kickoff."
                .to_string(),
            world_pos: None,
            tag: EventTag::Info,
        });
        apply_step_start_awakenings(&mut state.arena, true);
        state
    }

    /// Syncs trained stats, traits, awakenings, upgraded cards, relics, bonds, manager deck, and edited personal decks from `ClubRoster`.
    pub fn sync_from_club(&mut self, club: &ClubRoster) {
        self.arena.player_coach_gender = club.coach_gender;
        self.arena.player_relics = club.relics.clone();
        self.arena.player_bonds = club.bonds.clone();
        let target_hand_limit = 3
            + if club.relics.contains(&CoachRelicId::TacticalHeadset) {
                1
            } else {
                0
            };
        let mut current_coach_ids: Vec<CardId> = self
            .player_coach
            .deck
            .draw_pile
            .iter()
            .chain(self.player_coach.deck.hand.iter())
            .chain(self.player_coach.deck.discard_pile.iter())
            .chain(self.player_coach.deck.exhaust_pile.iter())
            .map(|c| c.id)
            .collect();
        let mut target_coach_ids = club.manager_deck.clone();
        current_coach_ids.sort_by_key(|c| format!("{:?}", c));
        target_coach_ids.sort_by_key(|c| format!("{:?}", c));
        if current_coach_ids != target_coach_ids {
            let mut rng = self.rng.clone();
            self.player_coach.deck = build_coach_deck(&club.manager_deck, &mut rng);
            self.player_coach.deck.hand_limit = target_hand_limit;
            self.player_coach.deck.draw_to_limit(&mut rng);
            self.rng = rng;
        } else if self.player_coach.deck.hand_limit != target_hand_limit {
            self.player_coach.deck.hand_limit = target_hand_limit;
            let mut rng = self.rng.clone();
            self.player_coach.deck.draw_to_limit(&mut rng);
            self.rng = rng;
        }

        let mut lcg = self.arena.rng_state.wrapping_add(0xC10B_541C);
        for (i, ps) in club.strikers.iter().enumerate() {
            let slot = RoleSlot::ALL[i];
            let deck = build_striker_personal_deck_with_upgrades(
                ps.id,
                slot,
                Some(&ps.deck),
                &ps.upgraded_copies,
                &mut lcg,
            );
            let s = self.arena.striker_mut(TeamSide::Player, slot);
            let rebuilt = s.id != ps.id;
            if rebuilt {
                *s = StrikerEntity::from_template(
                    ps.id,
                    TeamSide::Player,
                    slot,
                    ArenaState::spawn_position(TeamSide::Player, slot),
                );
            }
            s.base_stats = ps.stats;
            s.traits = ps.traits.clone();
            s.awakenings = ps.awakenings.clone();
            s.personal_deck = deck;
            if s.has_weight_shift_kit() {
                s.ensure_weight_stance();
            } else {
                s.statuses
                    .retain(|st| !matches!(st.kind, StatusKind::OffenseStance | StatusKind::DefenseStance));
            }
            if rebuilt {
                s.focus_order = crate::ai::striker_default_focus_order(s, slot)
                    .unwrap_or_else(|| FocusOrder::default_for_role(slot));
                let d = s.derived();
                s.stagger = d.max_stagger;
                s.stamina = d.max_stamina;
            } else {
                let d = s.derived();
                s.stagger = s.stagger.min(d.max_stagger);
                s.stamina = s.stamina.min(d.max_stamina);
            }
        }
        self.arena.rng_state = lcg;
    }

    pub fn swap_team_roles(&mut self, side: TeamSide, slot_a: RoleSlot, slot_b: RoleSlot) {
        if slot_a == slot_b {
            return;
        }
        let idx_a = self
            .arena
            .striker_index(side, slot_a)
            .expect("striker slot must exist");
        let idx_b = self
            .arena
            .striker_index(side, slot_b)
            .expect("striker slot must exist");
        self.arena.strikers.swap(idx_a, idx_b);

        let snap_huddle = matches!(self.phase, MatchPhase::CoachHuddle);
        for (idx, new_role) in [(idx_a, slot_a), (idx_b, slot_b)] {
            let s = &mut self.arena.strikers[idx];
            s.role = new_role;
            if snap_huddle {
                let spawn = ArenaState::spawn_position(side, new_role);
                s.pos = spawn;
                s.prev_pos = spawn;
            }
            s.breakdown_corner = crate::arena::nearest_safe_corner(s.pos);
            s.focus_order = crate::ai::striker_default_focus_order(s, new_role)
                .unwrap_or_else(|| FocusOrder::default_for_role(new_role));
            for pile in [
                &mut s.personal_deck.draw_pile,
                &mut s.personal_deck.hand,
                &mut s.personal_deck.discard_pile,
                &mut s.personal_deck.exhaust_pile,
            ] {
                for card in pile.iter_mut() {
                    card.owner = CardOwner::Striker(new_role);
                }
            }
        }

        let remap_target = |t: &mut MoveTarget| {
            if let MoveTarget::Striker { team, slot } = t {
                if *team == side {
                    if *slot == slot_a {
                        *slot = slot_b;
                    } else if *slot == slot_b {
                        *slot = slot_a;
                    }
                }
            }
        };
        if let Some(q) = self.player_coach.queued_card.as_mut() {
            remap_target(&mut q.target);
        }
        if let Some(q) = self.opponent_coach.queued_card.as_mut() {
            remap_target(&mut q.target);
        }
        if let Some(t) = self.arena.player_point_tactic.as_mut() {
            remap_target(&mut t.target);
        }
        if let Some(t) = self.arena.opponent_point_tactic.as_mut() {
            remap_target(&mut t.target);
        }
    }

    pub fn assign_team_striker(
        &mut self,
        side: TeamSide,
        slot: RoleSlot,
        id: StrikerId,
        custom_deck: Option<&[CardId]>,
    ) {
        if let Some(other_slot) = RoleSlot::ALL
            .into_iter()
            .find(|&r| self.arena.striker(side, r).id == id)
        {
            if other_slot != slot {
                self.swap_team_roles(side, slot, other_slot);
            }
            if let Some(cards) = custom_deck {
                self.replace_striker_deck(side, slot, cards);
            }
            return;
        }
        let mut lcg = self.arena.rng_state.wrapping_add(slot.index() as u64 + 31);
        let spawn = ArenaState::spawn_position(side, slot);
        let mut entity = StrikerEntity::from_template(id, side, slot, spawn);
        entity.personal_deck = build_striker_personal_deck(id, slot, custom_deck, &mut lcg);
        if entity.has_weight_shift_kit() {
            entity.ensure_weight_stance();
        }
        entity.focus_order = crate::ai::striker_default_focus_order(&entity, slot)
            .unwrap_or_else(|| FocusOrder::default_for_role(slot));
        *self.arena.striker_mut(side, slot) = entity;
        self.arena.rng_state = lcg;
    }

    pub fn replace_striker_deck(&mut self, side: TeamSide, slot: RoleSlot, new_cards: &[CardId]) {
        let mut lcg = self.arena.rng_state.wrapping_add(slot.index() as u64 + 17);
        let id = self.arena.striker(side, slot).id;
        let personal = build_striker_personal_deck(id, slot, Some(new_cards), &mut lcg);
        let s = self.arena.striker_mut(side, slot);
        s.personal_deck = personal;
        s.statuses
            .retain(|st| !matches!(st.kind, StatusKind::Tempo | StatusKind::OffenseStance | StatusKind::DefenseStance | StatusKind::CounterStance));
        if s.has_weight_shift_kit() {
            s.ensure_weight_stance();
        }
        s.armed_cards.clear();
        s.armed_elapsed = 0.0;
        self.arena.rng_state = lcg;
    }

    pub fn command_coach_move(&mut self, side: TeamSide, arena_pt: Vec2) -> bool {
        match side {
            TeamSide::Player => {
                if let Some((rail_s, target_pos)) = project_player_coach_rail(arena_pt) {
                    let pc = &mut self.arena.player_sideline_coach;
                    pc.target_rail_s = rail_s;
                    pc.target_pos = target_pos;
                    true
                } else {
                    false
                }
            }
            TeamSide::Opponent => {
                let on_bottom = arena_pt.y <= -ARENA_HALF_H + 55.0
                    && arena_pt.y >= -580.0
                    && arena_pt.x.abs() <= 980.0;
                if on_bottom {
                    let cx = arena_pt.x.clamp(-760.0, 760.0);
                    let oc = &mut self.arena.opponent_sideline_coach;
                    oc.target_rail_s = cx;
                    oc.target_pos = Vec2::new(cx, -496.0);
                    true
                } else {
                    false
                }
            }
        }
    }

    /// Triggers a sideline emote on the specified team's coach during Huddle, LivePoint, or GoalCelebration.
    pub fn trigger_coach_emote(&mut self, side: TeamSide, emote: CoachEmote) {
        if !matches!(
            self.phase,
            MatchPhase::CoachHuddle
                | MatchPhase::LivePoint { .. }
                | MatchPhase::GoalCelebration { .. }
        ) {
            return;
        }
        let core_x = self.arena.core.pos.x;
        let has_mic = matches!(self.phase, MatchPhase::LivePoint { .. })
            && self.arena.team_has_relic(side, CoachRelicId::TrashTalkMic);
        let mic_ready = {
            let coach = self.arena.sideline_coach_mut(side);
            coach.facing_x = if core_x - coach.pos.x < -5.0 { -1.0 } else { 1.0 };
            coach.active_emote = Some((emote, emote.duration()));
            if has_mic && coach.emote_relic_cd <= 0.0 {
                coach.emote_relic_cd = 8.0;
                true
            } else {
                false
            }
        };
        if mic_ready {
            let c = self.coach_state_mut(side);
            c.card_cooldown = (c.card_cooldown - 2.0).max(0.0);
            let side_label = if side == TeamSide::Player { "You" } else { "Rival" };
            self.events.push(SimEvent {
                step: self.step_number,
                message: format!("[{}] Trash-Talk Mic! Coach Call CD -2.0s", side_label),
                world_pos: Some(self.arena.sideline_coach(side).pos),
                tag: EventTag::Info,
            });
        }
    }

    pub fn set_focus_order(&mut self, side: TeamSide, slot: RoleSlot, order: FocusOrder) {
        let changed = self.arena.striker(side, slot).focus_order != order;
        self.arena.striker_mut(side, slot).focus_order = order;
        if matches!(self.phase, MatchPhase::LivePoint { .. }) {
            let has_audible = changed && self.arena.team_has_relic(side, CoachRelicId::SnapAudible);
            let (s_pos, s_name, audible_proc) = {
                let s = self.arena.striker_mut(side, slot);
                let proc = if has_audible && !s.is_ko() && s.snap_audible_cd <= 0.0 {
                    s.add_guard(50.0);
                    s.add_status(StatusKind::Haste, 1.8, 1.0);
                    s.snap_audible_cd = 6.0;
                    true
                } else {
                    false
                };
                (s.pos, s.name.clone(), proc)
            };
            let coach = self.arena.sideline_coach_mut(side);
            coach.command_timer = 0.60;
            coach.command_kind = CoachCommandKind::StrategyCall;
            let dx = s_pos.x - coach.pos.x;
            coach.facing_x = if dx.abs() > 1.0 {
                dx.signum()
            } else {
                side.forward_x()
            };
            let side_label = if side == TeamSide::Player { "You" } else { "Rival" };
            self.events.push(SimEvent {
                step: self.step_number,
                message: if audible_proc {
                    format!(
                        "[{}] Snap Audible: {} -> {} (+50 Guard & Haste!)",
                        side_label,
                        s_name,
                        order.label()
                    )
                } else {
                    format!("[{}] Coach signals {} -> {}", side_label, s_name, order.label())
                },
                world_pos: Some(s_pos),
                tag: EventTag::Info,
            });
        }
    }

    pub fn coach_state(&self, side: TeamSide) -> &CoachHuddleState {
        match side {
            TeamSide::Player => &self.player_coach,
            TeamSide::Opponent => &self.opponent_coach,
        }
    }

    pub fn coach_state_mut(&mut self, side: TeamSide) -> &mut CoachHuddleState {
        match side {
            TeamSide::Player => &mut self.player_coach,
            TeamSide::Opponent => &mut self.opponent_coach,
        }
    }

    /// Checks whether a Coach hand card with `card_uid` can be queued in Huddle or played live.
    pub fn can_play_coach_card(&self, side: TeamSide, card_uid: u64) -> Result<(), &'static str> {
        let coach = self.coach_state(side);
        let Some(inst) = coach.deck.hand.iter().find(|c| c.uid == card_uid) else {
            return Err("Card not in Coach hand");
        };
        if inst.owner != CardOwner::Manager {
            return Err("Not a Coach card");
        }
        match self.phase {
            MatchPhase::CoachHuddle => {
                if coach.queued_card.as_ref().map(|q| q.card_uid) == Some(card_uid) {
                    return Ok(());
                }
                if !self.arena.infinite_stamina_sandbox
                    && coach.manager_plays_used >= coach.manager_play_limit
                {
                    return Err("1 Tactic per Point");
                }
                Ok(())
            }
            MatchPhase::LivePoint { .. } => {
                if !self.arena.infinite_stamina_sandbox && coach.card_cooldown > 0.0 {
                    return Err("Coach Tactic on Cooldown");
                }
                Ok(())
            }
            _ => Err("Cannot play Coach card now"),
        }
    }

    /// Unqueues the currently staged Coach card in the Huddle.
    pub fn unqueue_coach_card(&mut self, side: TeamSide) -> bool {
        if !matches!(self.phase, MatchPhase::CoachHuddle) {
            return false;
        }
        let coach = self.coach_state_mut(side);
        if coach.queued_card.take().is_some() {
            coach.manager_plays_used = coach.manager_plays_used.saturating_sub(1);
            true
        } else {
            false
        }
    }

    /// Queues a Coach card in Huddle (toggleable) or plays it immediately during `LivePoint`.
    pub fn play_coach_card(
        &mut self,
        side: TeamSide,
        card_uid: u64,
        target: MoveTarget,
    ) -> Result<CardPlayOutcome, &'static str> {
        match self.phase {
            MatchPhase::CoachHuddle => {
                if self
                    .coach_state(side)
                    .queued_card
                    .as_ref()
                    .map(|q| q.card_uid)
                    == Some(card_uid)
                {
                    self.unqueue_coach_card(side);
                    return Ok(CardPlayOutcome::Unqueued);
                }

                self.can_play_coach_card(side, card_uid)?;

                let inst = self
                    .coach_state(side)
                    .deck
                    .hand
                    .iter()
                    .find(|c| c.uid == card_uid)
                    .cloned()
                    .ok_or("Card not in hand")?;
                let def = inst.def();

                if !def
                    .target_rule
                    .is_valid_target(side, def.owner, target, &self.arena)
                {
                    return Err("Invalid target");
                }

                let coach = self.coach_state_mut(side);
                coach.manager_plays_used += 1;
                coach.queued_card = Some(QueuedCard {
                    card_uid,
                    card_id: def.id,
                    owner: CardOwner::Manager,
                    target,
                    stamina_cost: 0.0,
                    locked_draw: false,
                });
                Ok(CardPlayOutcome::Queued)
            }
            MatchPhase::LivePoint { .. } => {
                self.can_play_coach_card(side, card_uid)?;
                let inst = self
                    .coach_state(side)
                    .deck
                    .hand
                    .iter()
                    .find(|c| c.uid == card_uid)
                    .cloned()
                    .ok_or("Card not in hand")?;
                let def = inst.def();

                if !def
                    .target_rule
                    .is_valid_target(side, def.owner, target, &self.arena)
                {
                    return Err("Invalid target");
                }

                self.resolve_and_execute_coach_card(side, card_uid, &def, target);
                Ok(CardPlayOutcome::ResolvedImmediate)
            }
            _ => Err("Cannot play Coach card now"),
        }
    }

    /// Initializes Opponent Huddle Focus Orders, applies queued Huddle Tactics (or opening interval), and starts live point.
    pub fn commit_huddle_and_kickoff(&mut self) {
        if !matches!(self.phase, MatchPhase::CoachHuddle) {
            return;
        }
        ai::init_huddle_focus_orders(&mut self.arena, TeamSide::Opponent);
        self.dispatch_coach_huddle_card(TeamSide::Player);
        self.dispatch_coach_huddle_card(TeamSide::Opponent);
        self.sim_accumulator = 0.0;
        self.phase = MatchPhase::LivePoint { elapsed: 0.0 };
    }

    fn dispatch_coach_huddle_card(&mut self, side: TeamSide) {
        let Some(qa) = self.coach_state_mut(side).queued_card.take() else {
            let inf = self.arena.infinite_stamina_sandbox;
            let coach = self.coach_state_mut(side);
            coach.card_cooldown = if inf { 0.0 } else { COACH_OPENING_INTERVAL_SECS };
            coach.focus_call_cooldown = 2.5;
            return;
        };
        let def = card_def(qa.card_id, CardOwner::Manager);
        self.resolve_and_execute_coach_card(side, qa.card_uid, &def, qa.target);
    }

    fn resolve_and_execute_coach_card(
        &mut self,
        side: TeamSide,
        card_uid: u64,
        def: &CardDef,
        target: MoveTarget,
    ) {
        let inf = self.arena.infinite_stamina_sandbox;
        let base_cd = if self.arena.team_has_relic(side, CoachRelicId::ChronoWhistle) {
            (COACH_CARD_INTERVAL_SECS - 3.0).max(1.0)
        } else {
            COACH_CARD_INTERVAL_SECS
        };
        let mut rng = self.rng.clone();
        {
            let coach = self.coach_state_mut(side);
            if let Some(pos) = coach.deck.hand.iter().position(|c| c.uid == card_uid) {
                let card = coach.deck.hand.remove(pos);
                if def.exhausts {
                    coach.deck.exhaust_pile.push(card);
                } else {
                    coach.deck.discard_pile.push(card);
                }
            }
            coach.card_cooldown = if inf { 0.0 } else { base_cd };
            coach.deck.draw_to_limit(&mut rng);
        }
        self.rng = rng;

        let side_label = if side == TeamSide::Player { "You" } else { "Rival" };
        let target_suffix = if target == MoveTarget::None {
            String::new()
        } else {
            format!(" -> {}", self.arena.target_label(target))
        };
        self.events.push(SimEvent {
            step: self.step_number,
            message: format!("[{}] Coach plays {}{}", side_label, def.name, target_suffix),
            world_pos: None,
            tag: EventTag::Card,
        });

        self.execute_coach_card(side, def, target);

        let look_x = match target {
            MoveTarget::Striker { team, slot } => self.arena.striker(team, slot).pos.x,
            _ => self.arena.core.pos.x,
        };
        let sc = self.arena.sideline_coach_mut(side);
        sc.command_timer = 0.80;
        sc.command_kind = CoachCommandKind::PlayTactic;
        let dx = look_x - sc.pos.x;
        sc.facing_x = if dx.abs() > 1.0 {
            dx.signum()
        } else {
            side.forward_x()
        };
    }

    fn execute_coach_card(&mut self, side: TeamSide, def: &CardDef, target: MoveTarget) {
        let resolved_target = match def.id {
            CardId::SecondWind => {
                let slot = match target {
                    MoveTarget::Striker { team, slot }
                        if team == side && !self.arena.striker(side, slot).is_ko() =>
                    {
                        slot
                    }
                    _ => RoleSlot::ALL
                        .into_iter()
                        .filter(|r| !self.arena.striker(side, *r).is_ko())
                        .min_by(|a, b| {
                            let sa = self.arena.striker(side, *a);
                            let sb = self.arena.striker(side, *b);
                            (sa.stamina / sa.derived().max_stamina.max(1.0))
                                .partial_cmp(&(sb.stamina / sb.derived().max_stamina.max(1.0)))
                                .unwrap_or(std::cmp::Ordering::Equal)
                        })
                        .unwrap_or(RoleSlot::Striker),
                };
                MoveTarget::Striker { team: side, slot }
            }
            CardId::ExploitOpening | CardId::CoachShutdownHex => {
                let enemy = side.opposite();
                let slot = match target {
                    MoveTarget::Striker { team, slot }
                        if team == enemy && !self.arena.striker(enemy, slot).is_ko() =>
                    {
                        slot
                    }
                    _ => RoleSlot::ALL
                        .into_iter()
                        .filter(|r| !self.arena.striker(enemy, *r).is_ko())
                        .min_by(|a, b| {
                            let ra = self.arena.striker(enemy, *a);
                            let rb = self.arena.striker(enemy, *b);
                            (ra.stagger / ra.derived().max_stagger.max(1.0))
                                .partial_cmp(&(rb.stagger / rb.derived().max_stagger.max(1.0)))
                                .unwrap_or(std::cmp::Ordering::Equal)
                        })
                        .unwrap_or(RoleSlot::Striker),
                };
                MoveTarget::Striker { team: enemy, slot }
            }
            _ => MoveTarget::None,
        };

        let tactic_dur = COACH_TACTIC_DURATION_SECS
            + if self.arena.team_has_relic(side, CoachRelicId::LaminatedPlaybook) {
                3.0
            } else {
                0.0
            };
        self.arena.set_point_tactic(
            side,
            Some(ActivePointTactic {
                card_id: def.id,
                target: resolved_target,
                remaining: tactic_dur,
                max_duration: tactic_dur,
            }),
        );

        match def.id {
            CardId::DefensiveFormation => {
                for r in RoleSlot::ALL {
                    let s = self.arena.striker_mut(side, r);
                    if !s.is_ko() {
                        s.add_guard(120.0);
                    }
                }
            }
            CardId::CoachsOverdrive => {
                let mut seed = self.arena.rng_state;
                for r in RoleSlot::ALL {
                    let s = self.arena.striker_mut(side, r);
                    if !s.is_ko() {
                        s.personal_deck.draw_lcg(1, &mut seed);
                        let max_stam = s.derived().max_stamina;
                        s.stamina = (s.stamina + 3.0).min(max_stam);
                    }
                }
                self.arena.rng_state = seed;
            }
            CardId::SecondWind => {
                if let MoveTarget::Striker { team, slot } = resolved_target {
                    let s = self.arena.striker_mut(team, slot);
                    if !s.is_ko() {
                        let max_stam = s.derived().max_stamina;
                        s.stamina = (s.stamina + 8.0).min(max_stam);
                    }
                }
            }
            CardId::CoachEmergencyBarrier => {
                for r in RoleSlot::ALL {
                    let s = self.arena.striker_mut(side, r);
                    if !s.is_ko() {
                        s.add_guard(if r == RoleSlot::Goalie { 220.0 } else { 90.0 });
                        if r == RoleSlot::Goalie {
                            s.add_status(StatusKind::Unstoppable, 3.5, 1.0);
                            s.add_status(StatusKind::Shielded, 3.5, 1.0);
                        }
                    }
                }
            }
            CardId::CoachTempoSurge => {
                let mut seed = self.arena.rng_state;
                for r in RoleSlot::ALL {
                    let s = self.arena.striker_mut(side, r);
                    if !s.is_ko() {
                        s.personal_deck.draw_lcg(2, &mut seed);
                        let max_stam = s.derived().max_stamina;
                        s.stamina = (s.stamina + 15.0).min(max_stam);
                        s.add_status(StatusKind::Haste, 3.0, 1.0);
                    }
                }
                self.arena.rng_state = seed;
            }
            CardId::CoachShutdownHex => {
                if let MoveTarget::Striker { team, slot } = resolved_target {
                    let s = self.arena.striker_mut(team, slot);
                    if !s.is_ko() {
                        s.add_status(StatusKind::Shrunk, 4.5, 1.0);
                        s.add_status(StatusKind::Hexed, 4.5, 1.0);
                        s.add_status(StatusKind::Slowed, 2.5, 1.0);
                    }
                }
            }
            CardId::CoachBreakaway => {
                let fwd = side.forward_x();
                self.arena.core.vel.x += fwd * 320.0;
                if self.arena.core.vel.x * fwd < 420.0 {
                    self.arena.core.vel.x = fwd * 420.0;
                }
                self.arena.core.spin_boost_timer = self.arena.core.spin_boost_timer.max(3.5);
                self.arena.core.overcharge_pierce = true;
                for r in [RoleSlot::Midfield, RoleSlot::Striker] {
                    let s = self.arena.striker_mut(side, r);
                    if !s.is_ko() {
                        s.add_status(StatusKind::Haste, 3.5, 1.0);
                        s.add_status(StatusKind::CoreDynamo, 4.0, 1.0);
                    }
                }
            }
            CardId::DuoTwinBlitz => {
                let fwd = side.forward_x();
                let core_pos = self.arena.core.pos;
                let actors: Vec<RoleSlot> = [RoleSlot::Striker, RoleSlot::Midfield, RoleSlot::Goalie]
                    .into_iter()
                    .filter(|r| !self.arena.striker(side, *r).is_ko())
                    .take(2)
                    .collect();
                for r in actors {
                    let s_pos = {
                        let s = self.arena.striker_mut(side, r);
                        s.add_status(StatusKind::Haste, 4.0, 1.0);
                        s.add_status(StatusKind::Empowered, 4.0, 1.0);
                        let max_stam = s.derived().max_stamina;
                        s.stamina = (s.stamina + 15.0).min(max_stam);
                        s.pos
                    };
                    let dir = (core_pos - s_pos).normalize_or(Vec2::new(fwd, 0.0));
                    let pid = self.arena.alloc_id();
                    self.arena.projectiles.push(Projectile {
                        id: pid,
                        card_id: CardId::DuoTwinBlitz,
                        owner_team: side,
                        owner_slot: r,
                        pos: s_pos + dir * 28.0,
                        vel: dir * 1350.0,
                        radius: 20.0,
                        remaining: 0.90,
                        damage: 105.0,
                        knockback: 280.0,
                        core_speed: 960.0,
                        pierce_players: false,
                        slow_on_hit: false,
                        spin_overcharge: true,
                        refund_stam_on_core: 0.0,
                        homing_strength: 6.0,
                        ally_shield_on_pass: 0.0,
                        chill_stacks: 0.0,
                        apply_shrunk_hex: false,
                        burn_stacks: 0.0,
                        curve_spin: 0.0,
                        explode_radius: 0.0,
                        combust_on_hit: false,
                        empowered_snipe: false,
                        apply_mark_duration: 0.0,
                        seeks_marked: false,
                        assigned_mark_target: None,
                        stun_duration: 0.0,
                        stop_core_dead: false,
                        pierce_core: false,
                        hit_core: false,
                        curse_on_hit: 0,
                        ally_empower_on_pass: 0,
                        direct_seek_slot: None,
                        split_wall_ids: Vec::new(),
                        buffed_allies: Vec::new(),
                        hit_enemies: Vec::new(),
                    });
                }
            }
            CardId::DuoCrossfireVolley => {
                let fwd = side.forward_x();
                let enemy = side.opposite();
                let target_pos = RoleSlot::ALL
                    .into_iter()
                    .filter(|r| !self.arena.striker(enemy, *r).is_ko())
                    .min_by(|a, b| {
                        let ra = self.arena.striker(enemy, *a);
                        let rb = self.arena.striker(enemy, *b);
                        ra.stagger
                            .partial_cmp(&rb.stagger)
                            .unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .map(|r| self.arena.striker(enemy, r).pos)
                    .unwrap_or(self.arena.core.pos);
                let actors: Vec<RoleSlot> = [RoleSlot::Midfield, RoleSlot::Striker, RoleSlot::Goalie]
                    .into_iter()
                    .filter(|r| !self.arena.striker(side, *r).is_ko())
                    .take(2)
                    .collect();
                for (i, r) in actors.into_iter().enumerate() {
                    let s_pos = self.arena.striker(side, r).pos;
                    let aim = if i == 0 {
                        self.arena.core.pos
                    } else {
                        target_pos
                    };
                    let dir = (aim - s_pos).normalize_or(Vec2::new(fwd, 0.0));
                    let pid = self.arena.alloc_id();
                    self.arena.projectiles.push(Projectile {
                        id: pid,
                        card_id: CardId::DuoCrossfireVolley,
                        owner_team: side,
                        owner_slot: r,
                        pos: s_pos + dir * 28.0,
                        vel: dir * 1350.0,
                        radius: 22.0,
                        remaining: 1.0,
                        damage: 110.0,
                        knockback: 290.0,
                        core_speed: 980.0,
                        pierce_players: false,
                        slow_on_hit: true,
                        spin_overcharge: false,
                        refund_stam_on_core: 0.0,
                        homing_strength: 8.0,
                        ally_shield_on_pass: 0.0,
                        chill_stacks: 0.0,
                        apply_shrunk_hex: false,
                        burn_stacks: 0.0,
                        curve_spin: 0.0,
                        explode_radius: 0.0,
                        combust_on_hit: false,
                        empowered_snipe: false,
                        apply_mark_duration: 0.0,
                        seeks_marked: false,
                        assigned_mark_target: None,
                        stun_duration: 0.0,
                        stop_core_dead: false,
                        pierce_core: false,
                        hit_core: false,
                        curse_on_hit: 0,
                        ally_empower_on_pass: 0,
                        direct_seek_slot: None,
                        split_wall_ids: Vec::new(),
                        buffed_allies: Vec::new(),
                        hit_enemies: Vec::new(),
                    });
                }
            }
            CardId::DuoFortressCounter => {
                for r in RoleSlot::ALL {
                    let s = self.arena.striker_mut(side, r);
                    if !s.is_ko() {
                        s.add_guard(160.0);
                        s.add_status(StatusKind::Shielded, 3.5, 1.0);
                        s.add_dodge_charges(1, 4.0);
                    }
                }
                let origin_slot = [RoleSlot::Goalie, RoleSlot::Midfield, RoleSlot::Striker]
                    .into_iter()
                    .find(|r| !self.arena.striker(side, *r).is_ko())
                    .unwrap_or(RoleSlot::Goalie);
                if let Some(g_idx) = self.arena.striker_index(side, origin_slot) {
                    let center = self.arena.strikers[g_idx].pos;
                    let mut shock_events = Vec::new();
                    physics::execute_melee_with_mod(
                        &mut self.arena,
                        g_idx,
                        Vec2::new(side.forward_x(), 0.0),
                        220.0,
                        220.0,
                        95.0,
                        320.0,
                        940.0,
                        true,
                        Default::default(),
                        self.step_number,
                        &mut shock_events,
                    );
                    self.arena.beams.push(BeamFlash {
                        from: center,
                        to: center,
                        width: 440.0,
                        team: side,
                        style: BeamStyle::ShockRing,
                        card_id: Some(CardId::DuoFortressCounter),
                        remaining: 0.34,
                        max_duration: 0.34,
                    });
                    self.events.extend(shock_events);
                }
            }
            _ => {
                // Fallback if custom/unmapped card still carries immediate effects
                for effect in &def.effects {
                    match effect {
                        CardEffect::RestoreTeamStamina(amount) => {
                            for r in RoleSlot::ALL {
                                let s = self.arena.striker_mut(side, r);
                                if !s.is_ko() {
                                    let max_stam = s.derived().max_stamina;
                                    s.stamina = (s.stamina + *amount).min(max_stam);
                                }
                            }
                        }
                        CardEffect::AmplifyTeamBuffs { team_guard, .. } => {
                            if *team_guard > 0.0 {
                                for r in RoleSlot::ALL {
                                    let s = self.arena.striker_mut(side, r);
                                    if !s.is_ko() {
                                        s.add_guard(*team_guard);
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    /// Advances the match state by `real_dt` seconds (for interactive client rendering).
    pub fn step_real_time(&mut self, real_dt: f32) {
        self.step_real_time_scaled(real_dt, real_dt);
    }

    /// Advances the match state with separate physics delta and hit-stop delta.
    pub fn step_real_time_scaled(&mut self, mut sim_dt: f32, windup_dt: f32) {
        match self.phase.clone() {
            MatchPhase::CoachHuddle => {
                self.tick_coach_emote_and_command_timers(sim_dt);
            }
            MatchPhase::MatchOver { .. } => {}
            MatchPhase::GoalCelebration {
                scorer,
                mut remaining,
            } => {
                self.tick_coach_emote_and_command_timers(sim_dt);
                remaining -= sim_dt;
                if remaining <= 0.0 {
                    self.finish_goal_reset(scorer);
                } else {
                    if remaining < self.config.goal_celebration_duration - 0.32 {
                        let trigger_blast = if let Some(ref mut ginfo) = self.arena.last_goal_info {
                            if !ginfo.blast_triggered {
                                ginfo.blast_triggered = true;
                                Some(ginfo.goal_pos)
                            } else {
                                None
                            }
                        } else {
                            None
                        };
                        for s in &mut self.arena.strikers {
                            if s.is_ko() {
                                continue;
                            }
                            if let Some(gpos) = trigger_blast {
                                if s.team != scorer {
                                    let blast_dir = (s.pos - gpos)
                                        .normalize_or(Vec2::new(-scorer.forward_x(), 0.25));
                                    s.knockback_vel = blast_dir * 540.0;
                                    s.hitstun_timer = 0.9;
                                }
                            }
                            let rad = s.derived().radius;
                            s.pos += s.knockback_vel * sim_dt;
                            s.pos.x = s.pos.x.clamp(-ARENA_HALF_W + rad, ARENA_HALF_W - rad);
                            s.pos.y = s.pos.y.clamp(-ARENA_HALF_H + rad, ARENA_HALF_H - rad);
                            let drag = (1.0 - 2.6 * sim_dt).max(0.0);
                            s.knockback_vel *= drag;
                        }
                    }
                    self.phase = MatchPhase::GoalCelebration { scorer, remaining };
                }
            }
            MatchPhase::LivePoint { .. } => {
                self.arena.hitstop_cooldown = (self.arena.hitstop_cooldown - windup_dt).max(0.0);
                if self.arena.hitstop_enabled && self.arena.hitstop_remaining > 0.0 {
                    let used = windup_dt.min(self.arena.hitstop_remaining);
                    self.arena.hitstop_remaining = (self.arena.hitstop_remaining - used).max(0.0);
                    if self.arena.hitstop_remaining > 0.0 {
                        return;
                    }
                    let frac = ((windup_dt - used) / windup_dt.max(1e-5)).clamp(0.0, 1.0);
                    sim_dt *= frac;
                }

                self.sim_accumulator += sim_dt;
                let fixed_dt = self.config.fixed_dt;
                while self.sim_accumulator >= fixed_dt {
                    self.sim_accumulator -= fixed_dt;
                    if !self.advance_simulation_tick(fixed_dt) {
                        break;
                    }
                }
            }
        }
    }

    /// Runs `seconds` of live point simulation headlessly (starts point if in Huddle).
    pub fn simulate_seconds_headless(&mut self, seconds: f32) {
        let prev_hitstop = self.arena.hitstop_enabled;
        self.arena.hitstop_enabled = false;
        self.arena.hitstop_remaining = 0.0;
        self.arena.hitstop_cooldown = 0.0;

        if matches!(self.phase, MatchPhase::CoachHuddle) {
            self.commit_huddle_and_kickoff();
        }
        let ticks = (seconds / self.config.fixed_dt).round().max(1.0) as usize;
        for _ in 0..ticks {
            match self.phase.clone() {
                MatchPhase::CoachHuddle | MatchPhase::MatchOver { .. } => break,
                MatchPhase::GoalCelebration { scorer, .. } => {
                    self.finish_goal_reset(scorer);
                    break;
                }
                MatchPhase::LivePoint { .. } => {
                    let dt = self.config.fixed_dt;
                    self.advance_simulation_tick(dt);
                }
            }
        }
        self.arena.hitstop_enabled = prev_hitstop;
    }

    /// Simulates one full point headlessly from Huddle/LivePoint until goal reset or MatchOver.
    pub fn simulate_point_headless(&mut self) {
        let prev_hitstop = self.arena.hitstop_enabled;
        self.arena.hitstop_enabled = false;
        self.arena.hitstop_remaining = 0.0;
        self.arena.hitstop_cooldown = 0.0;

        if matches!(self.phase, MatchPhase::CoachHuddle) {
            self.commit_huddle_and_kickoff();
        }
        let max_ticks = 9000;
        for _ in 0..max_ticks {
            match self.phase.clone() {
                MatchPhase::CoachHuddle | MatchPhase::MatchOver { .. } => break,
                MatchPhase::GoalCelebration { scorer, .. } => {
                    self.finish_goal_reset(scorer);
                    break;
                }
                MatchPhase::LivePoint { .. } => {
                    let dt = self.config.fixed_dt;
                    self.advance_simulation_tick(dt);
                }
            }
        }
        self.arena.hitstop_enabled = prev_hitstop;
    }

    fn tick_coach_emote_and_command_timers(&mut self, dt: f32) {
        for coach in [
            &mut self.arena.player_sideline_coach,
            &mut self.arena.opponent_sideline_coach,
        ] {
            coach.command_timer = (coach.command_timer - dt).max(0.0);
            if coach.command_timer <= 0.0 {
                coach.command_kind = CoachCommandKind::None;
            }
            if let Some((emote, rem)) = coach.active_emote {
                let next = rem - dt;
                coach.active_emote = if next > 0.0 { Some((emote, next)) } else { None };
            }
            coach.emote_relic_cd = (coach.emote_relic_cd - dt).max(0.0);
        }
    }

    fn tick_sideline_coaches(&mut self, dt: f32) {
        self.tick_coach_emote_and_command_timers(dt);
        let core_x = self.arena.core.pos.x;

        // 1. Move Player Sideline Coach smoothly along its 3-edge perimeter rail at 340.0 u/s
        {
            let pc = &mut self.arena.player_sideline_coach;
            let prev_pos = pc.pos;
            let diff_s = pc.target_rail_s - pc.rail_s;
            let max_step = 340.0 * dt;
            if diff_s.abs() <= max_step {
                pc.rail_s = pc.target_rail_s;
            } else {
                pc.rail_s += diff_s.signum() * max_step;
            }
            pc.pos = player_coach_rail_point(pc.rail_s);
            let step_vel = if dt > 1e-5 {
                (pc.pos - prev_pos) / dt
            } else {
                Vec2::ZERO
            };
            pc.vel = step_vel;
            if pc.command_timer <= 0.0 && pc.active_emote.is_none() {
                if step_vel.x.abs() > 15.0 {
                    pc.facing_x = step_vel.x.signum();
                } else if (core_x - pc.pos.x).abs() > 1.0 {
                    pc.facing_x = (core_x - pc.pos.x).signum();
                }
            }
        }

        // 2. Move Opponent Sideline Coach along bottom rail (y = -496.0) at 290.0 u/s
        {
            let oc = &mut self.arena.opponent_sideline_coach;
            if oc.command_timer <= 0.0 {
                let anchor_x = (core_x * 0.62).clamp(-760.0, 760.0);
                oc.target_rail_s = anchor_x;
                oc.target_pos = Vec2::new(anchor_x, -496.0);
            }
            let prev_pos = oc.pos;
            let diff_x = oc.target_rail_s - oc.rail_s;
            let max_step = 290.0 * dt;
            if diff_x.abs() <= max_step {
                oc.rail_s = oc.target_rail_s;
            } else {
                oc.rail_s += diff_x.signum() * max_step;
            }
            oc.pos = Vec2::new(oc.rail_s.clamp(-760.0, 760.0), -496.0);
            let step_vel = if dt > 1e-5 {
                (oc.pos - prev_pos) / dt
            } else {
                Vec2::ZERO
            };
            oc.vel = step_vel;
            if oc.command_timer <= 0.0 && oc.active_emote.is_none() {
                if step_vel.x.abs() > 15.0 {
                    oc.facing_x = step_vel.x.signum();
                } else if (core_x - oc.pos.x).abs() > 1.0 {
                    oc.facing_x = (core_x - oc.pos.x).signum();
                }
            }
        }

        // 3. Tick cooldowns & run autonomous Coach decisions mid-point
        for side in [TeamSide::Player, TeamSide::Opponent] {
            {
                let coach = self.coach_state_mut(side);
                coach.card_cooldown = (coach.card_cooldown - dt).max(0.0);
                coach.focus_call_cooldown = (coach.focus_call_cooldown - dt).max(0.0);
            }
            let ai_enabled = side == TeamSide::Opponent || self.auto_player_coach;
            if !ai_enabled || self.arena.lab_sandbox_mode {
                continue;
            }
            if self.coach_state(side).focus_call_cooldown <= 0.0 {
                self.coach_state_mut(side).focus_call_cooldown = 5.5;
                if let Some((slot, order)) = ai::evaluate_midpoint_focus_order(&self.arena, side) {
                    self.set_focus_order(side, slot, order);
                    let sx = self.arena.striker(side, slot).pos.x;
                    if side == TeamSide::Opponent {
                        let cx = sx.clamp(-760.0, 760.0);
                        let oc = &mut self.arena.opponent_sideline_coach;
                        oc.target_rail_s = cx;
                        oc.target_pos = Vec2::new(cx, -496.0);
                    } else {
                        let _ = self.command_coach_move(TeamSide::Player, Vec2::new(sx, 496.0));
                    }
                }
            }
            if self.coach_state(side).card_cooldown <= 0.0 {
                let hand = self.coach_state(side).deck.hand.clone();
                if let Some((uid, tgt)) = ai::choose_best_coach_card(&self.arena, side, &hand) {
                    let _ = self.play_coach_card(side, uid, tgt);
                } else {
                    self.coach_state_mut(side).card_cooldown = 1.5;
                }
            }
        }
    }

    fn advance_simulation_tick(&mut self, dt: f32) -> bool {
        let MatchPhase::LivePoint { mut elapsed } = self.phase.clone() else {
            return false;
        };

        if !self.arena.overtime_active && elapsed >= POINT_OVERTIME_SECONDS {
            self.arena.overtime_active = true;
            self.events.push(SimEvent {
                step: self.step_number,
                message: "OVERTIME! Hit Power +35% & Core Speed +12%!".to_string(),
                world_pos: Some(self.arena.core.pos),
                tag: EventTag::Info,
            });
        }

        self.tick_sideline_coaches(dt);

        let mut events = Vec::new();
        let goal_scorer = physics::step_physics(
            &mut self.arena,
            dt,
            elapsed,
            POINT_OVERTIME_SECONDS,
            self.step_number,
            &mut events,
        );
        if self.arena.opponent_sideline_coach.active_emote.is_none() {
            if let Some(ko_ev) = events.iter().find(|e| e.tag == EventTag::Knockout) {
                let reaction = if let Some(ko) = &self.arena.last_ko_info {
                    match ko.attacker_team {
                        TeamSide::Opponent => Some(CoachEmote::Taunt),
                        TeamSide::Player => Some(CoachEmote::Frustrated),
                    }
                } else {
                    self.arena.strikers.iter().find_map(|s| {
                        ko_ev
                            .message
                            .starts_with(&format!("KO! {} knocked out of the arena!", s.name))
                            .then_some(match s.team {
                                TeamSide::Player => CoachEmote::Taunt,
                                TeamSide::Opponent => CoachEmote::Frustrated,
                            })
                    })
                };
                if let Some(emote) = reaction {
                    self.trigger_coach_emote(TeamSide::Opponent, emote);
                }
            }
        }
        self.events.extend(events);

        if let Some(scorer) = goal_scorer {
            self.handle_goal_scored(scorer);
            return false;
        }

        if self.arena.hitstop_enabled && self.arena.hitstop_remaining > 0.0 {
            self.sim_accumulator = 0.0;
            self.phase = MatchPhase::LivePoint {
                elapsed: elapsed + dt,
            };
            return false;
        }

        elapsed += dt;
        self.phase = MatchPhase::LivePoint { elapsed };
        true
    }

    fn handle_goal_scored(&mut self, scorer: TeamSide) {
        self.arena.hitstop_remaining = 0.0;
        self.arena.hitstop_cooldown = 0.0;
        match scorer {
            TeamSide::Player => self.arena.player_score += 1,
            TeamSide::Opponent => self.arena.opponent_score += 1,
        }

        let t_idx = if scorer == TeamSide::Player { 0 } else { 1 };
        let (scorer_slot, credited) = if let Some((slot, _)) = self.arena.core.team_last_touch[t_idx] {
            (slot, true)
        } else if let Some((touch_team, touch_slot)) = self.arena.core.last_touched_by {
            if touch_team == scorer {
                (touch_slot, true)
            } else {
                (RoleSlot::Striker, false)
            }
        } else {
            (RoleSlot::Striker, false)
        };
        let scorer_id = self.arena.striker(scorer, scorer_slot).id;
        let scorer_name = {
            let s = self.arena.striker_mut(scorer, scorer_slot);
            if credited {
                s.contribution.goals += 1;
                s.xp_in_match += 30;
            }
            s.name.clone()
        };

        let mut assister_id = None;
        let mut assister_name = None;
        let assist_slot_opt = self.arena.core.team_assist_touch[t_idx]
            .filter(|(slot, age)| *slot != scorer_slot && *age <= 9.5)
            .map(|(slot, _)| slot)
            .or_else(|| {
                self.arena
                    .core
                    .previous_ally_touch
                    .filter(|(team, slot)| *team == scorer && *slot != scorer_slot)
                    .map(|(_, slot)| slot)
            });
        if credited {
            if let Some(assist_slot) = assist_slot_opt {
                let aid = {
                    let s = self.arena.striker_mut(scorer, assist_slot);
                    s.contribution.assists += 1;
                    s.xp_in_match += 15;
                    assister_id = Some(s.id);
                    assister_name = Some(s.name.clone());
                    s.id
                };
                if scorer == TeamSide::Player {
                    self.arena.pair_assists.push((scorer_id, aid));
                }
            }
        }

        let goal_pos = Vec2::new(
            if scorer == TeamSide::Player {
                ARENA_HALF_W
            } else {
                -ARENA_HALF_W
            },
            self.arena.core.pos.y.clamp(-GOAL_HALF_H, GOAL_HALF_H),
        );
        self.arena.core.pos = goal_pos;
        self.arena.core.vel = Vec2::ZERO;
        self.arena.core.flame_charge_timer = 0.0;
        self.arena.core.spin_boost_timer = 0.0;
        self.arena.core.accel_timer = 0.0;
        self.arena.core.curve_spin = 0.0;
        self.arena.core.overcharge_pierce = false;
        self.arena.last_goal_info = Some(GoalCelebrationInfo {
            scoring_team: scorer,
            scorer_id,
            scorer_slot,
            scorer_name: scorer_name.clone(),
            assister_id,
            assister_name,
            goal_pos,
            blast_triggered: false,
        });

        // Clear active casts; shockwave blast releases after the 0.32s goal-line freeze
        for s in &mut self.arena.strikers {
            if s.is_ko() {
                continue;
            }
            s.windup_card = None;
            s.windup_timer = 0.0;
            s.active_dash = None;
            s.active_leap = None;
            if s.team == scorer {
                s.knockback_vel = Vec2::ZERO;
                s.hitstun_timer = 0.0;
            }
        }

        let label = if scorer == TeamSide::Player {
            "GOAL FOR YOUR CLUB!"
        } else {
            "RIVAL CLUB SCORES!"
        };
        self.events.push(SimEvent {
            step: self.step_number,
            message: format!("{} ({})", label, scorer_name),
            world_pos: Some(goal_pos),
            tag: EventTag::Goal,
        });

        self.phase = MatchPhase::GoalCelebration {
            scorer,
            remaining: self.config.goal_celebration_duration,
        };
        let rival_emote = match scorer {
            TeamSide::Opponent => CoachEmote::Cheer,
            TeamSide::Player => CoachEmote::Frustrated,
        };
        self.trigger_coach_emote(TeamSide::Opponent, rival_emote);
    }

    fn finish_goal_reset(&mut self, _scorer: TeamSide) {
        if self.arena.player_score >= self.config.goals_to_win {
            self.finalize_match_xp(TeamSide::Player);
            self.phase = MatchPhase::MatchOver {
                winner: TeamSide::Player,
            };
            return;
        }
        if self.arena.opponent_score >= self.config.goals_to_win {
            self.finalize_match_xp(TeamSide::Opponent);
            self.phase = MatchPhase::MatchOver {
                winner: TeamSide::Opponent,
            };
            return;
        }

        self.arena.reset_for_kickoff();
        self.step_number += 1;
        let limit = self.config.manager_play_limit;

        self.player_coach.manager_plays_used = 0;
        self.player_coach.manager_play_limit = limit;
        self.player_coach.queued_card = None;
        self.player_coach.card_cooldown = 0.0;
        self.player_coach.focus_call_cooldown = 0.0;

        self.opponent_coach.manager_plays_used = 0;
        self.opponent_coach.manager_play_limit = limit;
        self.opponent_coach.queued_card = None;
        self.opponent_coach.card_cooldown = 0.0;
        self.opponent_coach.focus_call_cooldown = 0.0;

        let mut rng = self.rng.clone();
        self.player_coach.deck.discard_hand();
        self.player_coach.deck.draw_to_limit(&mut rng);
        let p_extra = std::mem::take(&mut self.player_coach.bonus_next_huddle_draws);
        if p_extra > 0 {
            self.player_coach.deck.draw(p_extra, &mut rng);
        }

        self.opponent_coach.deck.discard_hand();
        self.opponent_coach.deck.draw_to_limit(&mut rng);
        let o_extra = std::mem::take(&mut self.opponent_coach.bonus_next_huddle_draws);
        if o_extra > 0 {
            self.opponent_coach.deck.draw(o_extra, &mut rng);
        }
        self.rng = rng;

        apply_step_start_awakenings(&mut self.arena, true);
        self.phase = MatchPhase::CoachHuddle;
    }

    fn finalize_match_xp(&mut self, winner: TeamSide) {
        for s in &mut self.arena.strikers {
            let won = s.team == winner;
            s.contribution.xp_earned = s.contribution.compute_match_xp(won);
        }
        let win_label = if winner == TeamSide::Player {
            "VICTORY! Your club wins the match!"
        } else {
            "DEFEAT! Rival club takes the match."
        };
        self.events.push(SimEvent {
            step: self.step_number,
            message: win_label.to_string(),
            world_pos: None,
            tag: EventTag::Goal,
        });
    }
}
