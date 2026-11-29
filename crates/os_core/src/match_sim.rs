use glam::Vec2;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::ai;
use crate::arena::{
    ActivePointTactic, ArenaState, EventTag, GoalCelebrationInfo, QueuedCard, SimEvent,
    StrikerEntity, TofuDish, ARENA_HALF_H, ARENA_HALF_W, GOAL_HALF_H,
};
use crate::awakenings::AwakeningId;
use crate::campaign::ClubRoster;
use crate::cards::{
    build_coach_deck, build_striker_personal_deck, card_def, CardDef, CardEffect, CardId,
    CardOwner, DeckState, MoveTag, MoveTarget,
};
use crate::physics;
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

/// Effective stamina cost for a specific Striker after RollMomentum / PerpetualRoll discounts.
pub fn effective_stamina_cost_for_striker(s: &StrikerEntity, def: &CardDef) -> f32 {
    if def.stamina_cost <= 0.0 {
        return 0.0;
    }
    if def.tags.contains(&MoveTag::Mobility) {
        let discount = s.status_stacks(StatusKind::RollMomentum) * 4.0
            + if s.has_awakening(AwakeningId::PerpetualRoll) {
                6.0
            } else {
                0.0
            };
        (def.stamina_cost - discount).max(4.0)
    } else {
        def.stamina_cost
    }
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

/// Effective stamina cost after RollMomentum / PerpetualRoll discounts on Mobility cards.
pub fn effective_stamina_cost(arena: &ArenaState, side: TeamSide, def: &CardDef) -> f32 {
    let CardOwner::Striker(slot) = def.owner else {
        return def.stamina_cost;
    };
    let Some(idx) = arena.striker_index(side, slot) else {
        return def.stamina_cost;
    };
    effective_stamina_cost_in_arena(arena, idx, def)
}

/// Applies kickoff / point-start Awakening triggers (MirageDrive, ImmovableObject, FiveStarChef).
pub fn apply_step_start_awakenings(arena: &mut ArenaState, kickoff: bool) {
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
    #[serde(skip, default = "default_rng")]
    rng: ChaCha8Rng,
    sim_accumulator: f32,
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
        let mut opponent_coach_deck = build_coach_deck(&default_coach_card_pool(), &mut rng);
        player_coach_deck.draw_to_limit(&mut rng);
        opponent_coach_deck.draw_to_limit(&mut rng);

        let mut arena = ArenaState::new(player_lineup, opponent_lineup);
        arena.rng_state = seed ^ 0x5EED_CAFE_u64;
        let manager_limit = config.manager_play_limit;

        for (i, ps) in club.strikers.iter().enumerate() {
            let slot = RoleSlot::ALL[i];
            let deck_seed_offset = (i as u64 + 1).wrapping_mul(0x9E37_79B9);
            let mut lcg = arena.rng_state.wrapping_add(deck_seed_offset);
            let personal = build_striker_personal_deck(ps.id, slot, Some(&ps.deck), &mut lcg);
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
            s.focus_order = FocusOrder::default_for_role(slot);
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
            s.focus_order = FocusOrder::default_for_role(slot);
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
            },
            opponent_coach: CoachHuddleState {
                deck: opponent_coach_deck,
                manager_plays_used: 0,
                manager_play_limit: manager_limit,
                bonus_next_huddle_draws: 0,
                queued_card: None,
            },
            phase: MatchPhase::CoachHuddle,
            step_number: 1,
            events: Vec::new(),
            rng_seed: seed,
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
            },
            opponent_coach: CoachHuddleState {
                deck: opponent_coach_deck,
                manager_plays_used: 0,
                manager_play_limit: manager_limit,
                bonus_next_huddle_draws: 0,
                queued_card: None,
            },
            phase: MatchPhase::CoachHuddle,
            step_number: 1,
            events: Vec::new(),
            rng_seed: seed,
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

    /// Syncs trained stats, traits, awakenings, and edited personal decks from `ClubRoster`.
    pub fn sync_from_club(&mut self, club: &ClubRoster) {
        let mut lcg = self.arena.rng_state.wrapping_add(0xC10B_541C);
        for (i, ps) in club.strikers.iter().enumerate() {
            let slot = RoleSlot::ALL[i];
            let deck = build_striker_personal_deck(ps.id, slot, Some(&ps.deck), &mut lcg);
            let s = self.arena.striker_mut(TeamSide::Player, slot);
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
            let d = s.derived();
            s.stagger = s.stagger.min(d.max_stagger);
            s.stamina = s.stamina.min(d.max_stamina);
        }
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

    pub fn set_focus_order(&mut self, side: TeamSide, slot: RoleSlot, order: FocusOrder) {
        self.arena.striker_mut(side, slot).focus_order = order;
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

    /// Checks whether a Coach hand card with `card_uid` can be queued in the Huddle.
    pub fn can_play_coach_card(&self, side: TeamSide, card_uid: u64) -> Result<(), &'static str> {
        if !matches!(self.phase, MatchPhase::CoachHuddle) {
            return Err("Not in Coach Huddle");
        }
        let coach = self.coach_state(side);
        let Some(inst) = coach.deck.hand.iter().find(|c| c.uid == card_uid) else {
            return Err("Card not in Coach hand");
        };
        if inst.owner != CardOwner::Manager {
            return Err("Not a Coach card");
        }
        if coach.queued_card.as_ref().map(|q| q.card_uid) == Some(card_uid) {
            return Ok(());
        }
        if !self.arena.infinite_stamina_sandbox && coach.manager_plays_used >= coach.manager_play_limit
        {
            return Err("1 Tactic per Point");
        }
        Ok(())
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

    /// Queues a Coach card with `MoveTarget` in the Huddle (or toggles it off if already queued).
    pub fn play_coach_card(
        &mut self,
        side: TeamSide,
        card_uid: u64,
        target: MoveTarget,
    ) -> Result<CardPlayOutcome, &'static str> {
        if !matches!(self.phase, MatchPhase::CoachHuddle) {
            return Err("Not in Coach Huddle");
        }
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

    /// Locks in Opponent Huddle orders + optional Coach card, applies both sides' Tactics, and starts live point.
    pub fn commit_huddle_and_kickoff(&mut self) {
        if !matches!(self.phase, MatchPhase::CoachHuddle) {
            return;
        }
        ai::plan_opponent_huddle(&mut self.arena, &mut self.opponent_coach, TeamSide::Opponent);
        self.dispatch_coach_huddle_card(TeamSide::Player);
        self.dispatch_coach_huddle_card(TeamSide::Opponent);
        self.sim_accumulator = 0.0;
        self.phase = MatchPhase::LivePoint { elapsed: 0.0 };
    }

    fn dispatch_coach_huddle_card(&mut self, side: TeamSide) {
        let Some(qa) = self.coach_state_mut(side).queued_card.take() else {
            return;
        };
        let def = card_def(qa.card_id, CardOwner::Manager);
        let deck = &mut self.coach_state_mut(side).deck;
        if let Some(pos) = deck.hand.iter().position(|c| c.uid == qa.card_uid) {
            let card = deck.hand.remove(pos);
            if def.exhausts {
                deck.exhaust_pile.push(card);
            } else {
                deck.discard_pile.push(card);
            }
        }
        let side_label = if side == TeamSide::Player { "You" } else { "Rival" };
        let target_suffix = if qa.target == MoveTarget::None {
            String::new()
        } else {
            format!(" -> {}", self.arena.target_label(qa.target))
        };
        self.events.push(SimEvent {
            step: self.step_number,
            message: format!("[{}] Coach plays {}{}", side_label, def.name, target_suffix),
            world_pos: None,
            tag: EventTag::Card,
        });
        self.execute_coach_card(side, &def, qa.target);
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
            CardId::ExploitOpening => {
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

        self.arena.set_point_tactic(
            side,
            Some(ActivePointTactic {
                card_id: def.id,
                target: resolved_target,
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
                        s.stamina = (s.stamina + 14.0).min(max_stam);
                    }
                }
                self.arena.rng_state = seed;
            }
            CardId::SecondWind => {
                if let MoveTarget::Striker { team, slot } = resolved_target {
                    let s = self.arena.striker_mut(team, slot);
                    if !s.is_ko() {
                        let max_stam = s.derived().max_stamina;
                        s.stamina = (s.stamina + 24.0).min(max_stam);
                    }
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
                        CardEffect::DrawCards(n) => {
                            self.coach_state_mut(side).bonus_next_huddle_draws += *n;
                            for r in RoleSlot::ALL {
                                let mut seed = self.arena.rng_state;
                                let s = self.arena.striker_mut(side, r);
                                if !s.is_ko() {
                                    s.personal_deck.draw_lcg(*n, &mut seed);
                                }
                                self.arena.rng_state = seed;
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
            MatchPhase::CoachHuddle | MatchPhase::MatchOver { .. } => {}
            MatchPhase::GoalCelebration {
                scorer,
                mut remaining,
            } => {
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

        let mut events = Vec::new();
        let goal_scorer = physics::step_physics(
            &mut self.arena,
            dt,
            elapsed,
            POINT_OVERTIME_SECONDS,
            self.step_number,
            &mut events,
        );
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
                let s = self.arena.striker_mut(scorer, assist_slot);
                s.contribution.assists += 1;
                s.xp_in_match += 15;
                assister_id = Some(s.id);
                assister_name = Some(s.name.clone());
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

        self.opponent_coach.manager_plays_used = 0;
        self.opponent_coach.manager_play_limit = limit;
        self.opponent_coach.queued_card = None;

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
