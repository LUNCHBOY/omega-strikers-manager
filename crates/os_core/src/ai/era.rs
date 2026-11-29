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
        CardId::MagicMaelstrom
            | CardId::EraAscension
            | CardId::EraMonarchStorm
            | CardId::EraAbyssalVortex
    )
}

pub(crate) fn untargeted_fallback_base(id: CardId) -> Option<f32> {
    (id == CardId::FlutterFly).then_some(8.2)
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
            CardEffect::SpawnButterflies {
                count,
                damage,
                core_speed,
                slow_on_hit,
                ally_shield,
            } => {
                let base_dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                let origin = caster_pos + base_dir * 30.0;
                let base_angle = base_dir.y.atan2(base_dir.x);
                for i in 0..count {
                    let offset = if count <= 1 {
                        0.0
                    } else {
                        (i as f32 - (count - 1) as f32 * 0.5) * (0.65 / (count - 1) as f32)
                    };
                    let ang = base_angle + offset;
                    let dir = Vec2::new(ang.cos(), ang.sin());
                    let id = arena.alloc_id();
                    arena.projectiles.push(Projectile {
                        id,
                        card_id,
                        owner_team: side,
                        owner_slot: slot,
                        pos: origin,
                        vel: dir * 560.0,
                        radius: 14.0,
                        remaining: 1.45,
                        damage,
                        knockback: 260.0,
                        core_speed,
                        pierce_players: false,
                        slow_on_hit,
                        spin_overcharge: false,
                        refund_stam_on_core: 0.0,
                        homing_strength: 5.5,
                        ally_shield_on_pass: ally_shield,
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
                        split_wall_ids: Vec::new(),
                        buffed_allies: Vec::new(),
                        hit_enemies: Vec::new(),
                    });
                }
            }
        other => return Some(other),
    }
    None
}
