#[allow(unused_imports)]
use glam::Vec2;

#[allow(unused_imports)]
use super::{
    card_windup_tier_and_secs, choose_best_core_shot_dir, nearest_ko_wall_dir,
    predict_ability_aim_pos, ray_segment_clear_of_enemies, CastExecCtx, CoreScoreCtx,
    DeckPacingCtx, EnemyScoreCtx,
};
#[allow(unused_imports)]
use crate::arena::{
    ArenaState, BeamFlash, BeamStyle, Creation, EventTag, FireTrailPatch, FireWallLine,
    IgnitionZone, PendingBurstShot, PendingLandingShot, Projectile, ReflectionPrism, SimEvent,
    StealthMine, StrikerEntity, TofuDish, ARENA_HALF_H, ARENA_HALF_W,
};
#[allow(unused_imports)]
use crate::cards::{
    CardCategory, CardDef, CardEffect, CardId, MoveTag, MoveTarget, StrikeMod,
};
#[allow(unused_imports)]
use crate::match_sim::effective_stamina_cost_in_arena;
#[allow(unused_imports)]
use crate::physics;
#[allow(unused_imports)]
use crate::stats::{FocusOrder, RoleSlot, StatusKind, TeamSide};

pub(crate) fn is_signature_special(id: CardId) -> bool {
    matches!(
        id,
        CardId::XMaximus
            | CardId::XUndyingRage
            | CardId::XApexSlayer
            | CardId::XVendettaDriver
    )
}

pub(crate) fn prefers_ko_flank() -> bool {
    true
}

pub(crate) fn default_focus_order(role: RoleSlot) -> Option<FocusOrder> {
    match role {
        RoleSlot::Midfield | RoleSlot::Striker => Some(FocusOrder::KoHunt),
        RoleSlot::Goalie => None,
    }
}

pub(crate) fn leap_apex_height(card_id: CardId) -> Option<f32> {
    (card_id == CardId::XVendettaDriver).then_some(126.0)
}

pub(crate) fn score_enemy_candidate(
    _arena: &ArenaState,
    _caster: &StrikerEntity,
    _def: &CardDef,
    _e: &StrikerEntity,
    _take_aim_charge: f32,
    _ctx: &EnemyScoreCtx,
) -> Option<Option<f32>> {
    None
}

pub(crate) fn execute_custom_effect(
    arena: &mut ArenaState,
    ctx: &CastExecCtx,
    effect: CardEffect,
    _events: &mut Vec<SimEvent>,
) -> Option<CardEffect> {
    #[allow(unused_variables)]
    let &CastExecCtx {
        side,
        slot,
        caster_idx,
        caster_pos,
        raw_t,
        pred_t,
        cast_dir,
        mob_mult,
        fwd,
        own_goal,
        target,
        aim_override,
        is_lab_call,
        card_id,
        active_take_aim,
        step_num,
        radius: _,
    } = ctx;
    match effect {
            CardEffect::MarkNemesis { duration } => {
                for st in &mut arena.strikers {
                    if st.team != side {
                        st.statuses.retain(|s| s.kind != StatusKind::NemesisMarked);
                    }
                }
                if let MoveTarget::Striker { team, slot: ts } = target {
                    if team != side && !arena.striker(team, ts).is_ko() {
                        arena
                            .striker_mut(team, ts)
                            .add_status(StatusKind::NemesisMarked, duration, 1.0);
                    }
                } else if let Some(rival_slot) = RoleSlot::ALL
                    .into_iter()
                    .filter(|r| !arena.striker(side.opposite(), *r).is_ko())
                    .min_by(|a, b| {
                        let da = arena.striker(side.opposite(), *a).pos.distance_squared(caster_pos);
                        let db = arena.striker(side.opposite(), *b).pos.distance_squared(caster_pos);
                        da.partial_cmp(&db).unwrap()
                    })
                {
                    arena
                        .striker_mut(side.opposite(), rival_slot)
                        .add_status(StatusKind::NemesisMarked, duration, 1.0);
                }
            }
            CardEffect::SelfSacrificeStaggerPct(pct) => {
                let max_stag = arena.strikers[caster_idx].derived().max_stagger;
                let s = &mut arena.strikers[caster_idx];
                s.stagger = (s.stagger - max_stag * pct).max(40.0);
            }
        other => return Some(other),
    }
    None
}
