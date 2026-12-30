pub mod dubu;
pub mod era;
pub mod estelle;
pub mod execution;
mod expansion;
pub mod juliette;
pub mod kai;
pub mod prediction;
pub mod scoring;
pub mod steering;
pub mod windup;
pub mod x;

#[allow(unused_imports)]
pub use estelle::find_prism_bank_aim;
#[allow(unused_imports)]
pub use execution::{execute_striker_card_in_lab, take_aim_multipliers};
#[allow(unused_imports)]
pub(crate) use execution::{execute_striker_card_inner, execute_striker_card_targeted};
#[allow(unused_imports)]
pub use prediction::{
    card_has_movement_effect, goalie_movement_intercept, nearest_ko_wall_dir,
    predict_ability_aim_pos, predict_core_pos, predict_core_pos_bouncing,
    predict_core_trajectory, predict_intercept_core, predict_striker_pos, resolve_move_target,
    solve_arena_core_intercept,
};
#[allow(unused_imports)]
pub(crate) use prediction::{is_target_in_cast_reach, primary_core_chaser_role};
#[allow(unused_imports)]
pub use scoring::{
    choose_best_card_target_for_striker, choose_best_card_target_for_striker_with_charge,
    choose_best_coach_card, evaluate_midpoint_focus_order, init_huddle_focus_orders,
    plan_opponent_huddle, tick_autonomous_striker_deck,
};
#[allow(unused_imports)]
pub(crate) use scoring::{choose_target_and_score_for_ai, would_blast_core_toward_own_goal};
#[allow(unused_imports)]
pub use steering::{choose_best_core_shot_dir, compute_striker_ai};
#[allow(unused_imports)]
pub(crate) use steering::ray_segment_clear_of_enemies;
#[allow(unused_imports)]
pub use windup::{
    card_windup_tier_and_secs, flush_remaining_armed_cards, is_signature_special,
    try_trigger_armed_cards,
};

#[allow(unused_imports)]
use glam::Vec2;

#[allow(unused_imports)]
use crate::arena::{
    ArenaState, BeamFlash, BeamStyle, CoreState, Creation, DashMotion, EventTag, LeapMotion,
    PendingBurstShot, Projectile, QueuedCard, SimEvent, TofuDish, ARENA_HALF_H, ARENA_HALF_W,
    GOAL_GATE_SLIDE_DURATION, GOAL_HALF_H,
};
use crate::awakenings::AwakeningId;
use crate::cards::{
    card_def, CardCategory, CardEffect, CardId, CardOwner, MoveTag, MoveTarget, StrikeMod,
    TargetRule,
};
use crate::match_sim::{effective_stamina_cost_for_instance, CoachHuddleState};
use crate::physics;
use crate::roster::StrikerId;
use crate::stats::{FocusOrder, RoleSlot, StatusKind, TeamSide};


pub(crate) struct DeckPacingCtx<'a> {
    pub arena: &'a ArenaState,
    pub striker_idx: usize,
    pub inf_stam: bool,
    pub cur_stam: f32,
    pub cur_tempo: u32,
    pub tempo_remaining: f32,
    pub regen_rate: f32,
    pub hand_snapshot: &'a [crate::cards::CardInstance],
}

#[allow(dead_code)]
pub(crate) struct CoreScoreCtx<'a> {
    pub arena: &'a ArenaState,
    pub side: TeamSide,
    pub slot: RoleSlot,
    pub fwd: f32,
    pub caster: &'a crate::arena::StrikerEntity,
    pub dist_core: f32,
    pub open_goal: bool,
    pub core_in_offense: bool,
    pub core_danger: bool,
    pub take_aim_charge: f32,
}

pub(crate) struct EnemyScoreCtx {
    pub enemy: TeamSide,
    pub dist_e: f32,
    pub wall_dist: f32,
    pub stag_pct: f32,
    pub burn: f32,
    pub is_imm_ko: bool,
    pub imm_ko_score: f32,
}

pub(crate) struct CastExecCtx {
    pub side: TeamSide,
    pub slot: RoleSlot,
    pub caster_idx: usize,
    pub caster_pos: Vec2,
    pub raw_t: Vec2,
    pub pred_t: Vec2,
    pub cast_dir: Vec2,
    pub mob_mult: f32,
    pub fwd: f32,
    pub own_goal: Vec2,
    pub target: MoveTarget,
    pub aim_override: Option<Vec2>,
    pub is_lab_call: bool,
    pub card_id: CardId,
    pub active_take_aim: f32,
    pub step_num: u32,
    pub radius: f32,
}

pub(crate) fn prefers_ko_flank_for_striker(s: &crate::arena::StrikerEntity) -> bool {
    match s.id {
        StrikerId::X => x::prefers_ko_flank(s),
        _ => false,
    }
}

pub(crate) fn striker_default_focus_order(
    s: &crate::arena::StrikerEntity,
    role: RoleSlot,
) -> Option<FocusOrder> {
    match s.id {
        StrikerId::Juliette => juliette::default_focus_order(s, role),
        StrikerId::X => x::default_focus_order(role),
        _ => None,
    }
}

pub(crate) fn on_windup_started_for_striker(
    s: &mut crate::arena::StrikerEntity,
    card_id: CardId,
    windup: f32,
) {
    if s.id == StrikerId::Juliette {
        juliette::on_windup_started(s, card_id, windup);
    }
}

pub(crate) fn should_hold_for_combo(
    id: StrikerId,
    ctx: &DeckPacingCtx,
    def: &crate::cards::CardDef,
    eff_cost: f32,
    score: f32,
) -> bool {
    match id {
        StrikerId::Juliette => juliette::should_hold_for_combo(ctx, def, eff_cost, score),
        StrikerId::Dubu => dubu::should_hold_for_combo(ctx, def, eff_cost, score),
        StrikerId::Kai => kai::should_hold_for_combo(ctx, def, eff_cost, score),
        StrikerId::Estelle => estelle::should_hold_for_combo(ctx, def, eff_cost, score),
        StrikerId::Era => era::should_hold_for_combo(ctx, def, eff_cost, score),
        StrikerId::X => x::should_hold_for_combo(ctx, def, eff_cost, score),
        _ => false,
    }
}

pub(crate) fn leap_apex_height_for_striker(card_id: CardId) -> f32 {
    juliette::leap_apex_height(card_id)
        .or_else(|| x::leap_apex_height(card_id))
        .unwrap_or(108.0)
}

pub(crate) fn beam_refract_aim_for_striker(
    arena: &ArenaState,
    ctx: &CastExecCtx,
    beam_aim: Vec2,
) -> (Option<Vec2>, bool) {
    estelle::beam_refract_aim(arena, ctx, beam_aim)
}

pub(crate) fn execute_striker_card_effect(
    arena: &mut ArenaState,
    ctx: &CastExecCtx,
    effect: CardEffect,
    events: &mut Vec<SimEvent>,
) -> Option<CardEffect> {
    let effect = juliette::execute_custom_effect(arena, ctx, effect, events)?;
    let effect = dubu::execute_custom_effect(arena, ctx, effect, events)?;
    let effect = kai::execute_custom_effect(arena, ctx, effect, events)?;
    let effect = estelle::execute_custom_effect(arena, ctx, effect, events)?;
    let effect = era::execute_custom_effect(arena, ctx, effect, events)?;
    x::execute_custom_effect(arena, ctx, effect, events)
}

pub(crate) fn score_enemy_candidate_by_striker(
    arena: &ArenaState,
    caster: &crate::arena::StrikerEntity,
    def: &crate::cards::CardDef,
    e: &crate::arena::StrikerEntity,
    take_aim_charge: f32,
    ctx: &EnemyScoreCtx,
) -> Option<Option<f32>> {
    match caster.id {
        StrikerId::Juliette => {
            juliette::score_enemy_candidate(arena, caster, def, e, take_aim_charge, ctx)
        }
        StrikerId::Estelle => {
            estelle::score_enemy_candidate(arena, caster, def, e, take_aim_charge, ctx)
        }
        StrikerId::Dubu => dubu::score_enemy_candidate(arena, caster, def, e, take_aim_charge, ctx),
        StrikerId::Kai => kai::score_enemy_candidate(arena, caster, def, e, take_aim_charge, ctx),
        StrikerId::Era => era::score_enemy_candidate(arena, caster, def, e, take_aim_charge, ctx),
        StrikerId::X => x::score_enemy_candidate(arena, caster, def, e, take_aim_charge, ctx),
        _ => expansion::score_enemy(arena, caster, def, e, ctx),
    }
}

pub(crate) fn is_character_brawl_card(id: StrikerId, card_id: CardId) -> bool {
    match id {
        StrikerId::Juliette => juliette::is_brawl_card(card_id),
        StrikerId::X => x::is_brawl_card(card_id),
        _ => false,
    }
}

pub(crate) fn score_untargeted_for_striker(
    arena: &ArenaState,
    side: TeamSide,
    enemy: TeamSide,
    fwd: f32,
    slot: RoleSlot,
    caster: &crate::arena::StrikerEntity,
    def: &crate::cards::CardDef,
) -> Option<Option<f32>> {
    match caster.id {
        StrikerId::Juliette => juliette::score_untargeted(arena, side, enemy, fwd, caster, def),
        StrikerId::Kai => kai::score_untargeted(arena, side, enemy, slot, caster, def),
        StrikerId::Estelle => estelle::score_untargeted(arena, caster, def),
        StrikerId::Dubu => dubu::score_untargeted(arena, side, enemy, slot, caster, def),
        StrikerId::Era => era::score_untargeted(arena, side, enemy, fwd, caster, def),
        StrikerId::X => x::score_untargeted(arena, side, enemy, slot, caster, def),
        _ => expansion::score_self_buff(arena, caster, def),
    }
}

pub(crate) fn untargeted_fallback_base_for_striker(id: CardId) -> Option<f32> {
    juliette::untargeted_fallback_base(id)
        .or_else(|| dubu::untargeted_fallback_base(id))
        .or_else(|| kai::untargeted_fallback_base(id))
        .or_else(|| estelle::untargeted_fallback_base(id))
        .or_else(|| era::untargeted_fallback_base(id))
        .or_else(|| x::untargeted_fallback_base(id))
}

pub(crate) fn score_ally_target_for_striker(
    arena: &ArenaState,
    side: TeamSide,
    enemy: TeamSide,
    caster_slot: Option<RoleSlot>,
    def: &crate::cards::CardDef,
    check_reach: &dyn Fn(RoleSlot, MoveTarget) -> bool,
    score_candidate: &dyn Fn(MoveTarget, f32) -> f32,
) -> Option<Option<(MoveTarget, f32)>> {
    if crate::strikers::expansion::card_index(def.id).is_some() {
        return Some(expansion::score_support(arena, side, caster_slot?, def, check_reach, score_candidate));
    }
    dubu::score_ally_target(
        arena,
        side,
        enemy,
        caster_slot,
        def,
        check_reach,
        score_candidate,
    )
}

pub(crate) fn score_ally_in_core_or_char_for_striker(
    arena: &ArenaState,
    side: TeamSide,
    caster: &crate::arena::StrikerEntity,
    def: &crate::cards::CardDef,
    check_reach: &dyn Fn(RoleSlot, MoveTarget) -> bool,
) -> Vec<(MoveTarget, f32)> {
    match caster.id {
        StrikerId::Era => era::score_ally_in_core_or_char(arena, side, caster, def, check_reach),
        _ => Vec::new(),
    }
}

pub(crate) fn score_enemy_only_target_for_striker(
    arena: &ArenaState,
    side: TeamSide,
    caster_slot: Option<RoleSlot>,
    def: &crate::cards::CardDef,
    target_e: &crate::arena::StrikerEntity,
) -> Option<Option<f32>> {
    juliette::score_enemy_only_target(arena, side, caster_slot, def, target_e)
}

pub(crate) fn veto_core_or_character_for_striker(
    arena: &ArenaState,
    side: TeamSide,
    caster: &crate::arena::StrikerEntity,
    def: &crate::cards::CardDef,
) -> bool {
    match caster.id {
        StrikerId::Kai => kai::veto_core_or_character(arena, side, caster, def),
        StrikerId::Estelle => estelle::veto_core_or_character(arena, side, caster, def),
        _ => false,
    }
}

pub(crate) fn allow_backward_core_projectile_for_striker(
    arena: &ArenaState,
    id: StrikerId,
    def: &crate::cards::CardDef,
    fwd: f32,
    core_danger: bool,
) -> bool {
    match id {
        StrikerId::Estelle => estelle::allow_backward_core_projectile(arena, def, fwd, core_danger),
        _ => false,
    }
}

pub(crate) fn should_skip_core_candidate_for_striker(ctx: &CoreScoreCtx, def: &crate::cards::CardDef) -> bool {
    match ctx.caster.id {
        StrikerId::Juliette => juliette::should_skip_core_candidate(ctx, def),
        StrikerId::Kai => kai::should_skip_core_candidate(ctx, def),
        StrikerId::X => x::should_skip_core_candidate(ctx, def),
        _ => false,
    }
}

pub(crate) fn has_special_aligned_core_setup(
    arena: &ArenaState,
    side: TeamSide,
    caster: &crate::arena::StrikerEntity,
    def: &crate::cards::CardDef,
) -> bool {
    kai::has_aligned_fire_wall(arena, side, caster.pos, arena.core.pos)
        || estelle::has_aligned_core_setup(arena, side, caster.pos, def)
}

pub(crate) fn score_core_candidate_for_striker(ctx: &CoreScoreCtx, def: &crate::cards::CardDef) -> Option<f32> {
    match ctx.caster.id {
        StrikerId::Kai => kai::score_core_candidate(ctx, def),
        StrikerId::Estelle => estelle::score_core_candidate(ctx, def),
        StrikerId::Dubu => dubu::score_core_candidate(ctx, def),
        StrikerId::Era => era::score_core_candidate(ctx, def),
        StrikerId::X => x::score_core_candidate(ctx, def),
        _ => None,
    }
}

pub(crate) fn max_core_shot_dist_for_striker(id: StrikerId, card_id: CardId) -> Option<f32> {
    match id {
        StrikerId::Kai => kai::max_core_shot_dist(card_id),
        StrikerId::Estelle => estelle::max_core_shot_dist(card_id),
        StrikerId::Era => era::max_core_shot_dist(card_id),
        _ => None,
    }
}

pub(crate) fn custom_offense_core_override_for_striker(
    ctx: &CoreScoreCtx,
    def: &crate::cards::CardDef,
    core_base: &mut f32,
) -> bool {
    match ctx.caster.id {
        StrikerId::Juliette => juliette::adjust_core_score_post(ctx, def, core_base),
        StrikerId::Era => era::custom_offense_core_override(ctx, def, core_base),
        StrikerId::X => x::custom_offense_core_override(ctx, def, core_base),
        _ => false,
    }
}

pub(crate) fn adjust_core_score_post_for_striker(
    ctx: &CoreScoreCtx,
    def: &crate::cards::CardDef,
    core_base: &mut f32,
) {
    match ctx.caster.id {
        StrikerId::Kai => kai::adjust_core_score_post(ctx, def, core_base),
        StrikerId::X => x::adjust_core_score_post(ctx, def, core_base),
        StrikerId::Finii | StrikerId::Nao | StrikerId::Vyce => {
            expansion::adjust_marked_shot(ctx, def, core_base);
        }
        _ => {}
    }
}
