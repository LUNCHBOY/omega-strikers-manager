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
        CardId::DubuHeartyFeast | CardId::DubuUnbreakable | CardId::DubuBowlingBall
    )
}

pub(crate) fn score_ally_target(
    arena: &ArenaState,
    side: TeamSide,
    enemy: TeamSide,
    caster_slot: Option<RoleSlot>,
    def: &CardDef,
    check_reach: &dyn Fn(RoleSlot, MoveTarget) -> bool,
    score_candidate: &dyn Fn(MoveTarget, f32) -> f32,
) -> Option<Option<(MoveTarget, f32)>> {
    if !matches!(
        def.id,
        CardId::DubuSpicySoondubu | CardId::DubuSoupySoondubu
    ) {
        return None;
    }
    let c_pos = caster_slot
        .map(|cs| arena.striker(side, cs).pos)
        .unwrap_or(Vec2::ZERO);
    let mut best: Option<(MoveTarget, f32)> = None;
    for r in RoleSlot::ALL {
        let ally = arena.striker(side, r);
        if ally.is_ko() || !ally.can_eat_food() {
            continue;
        }
        let tgt = MoveTarget::Striker {
            team: side,
            slot: r,
        };
        if caster_slot.is_some_and(|cs| !check_reach(cs, tgt)) {
            continue;
        }
        let near_enemy_or_core = ally.pos.distance(arena.core.pos) < 360.0
            || arena.strikers.iter().any(|e| {
                e.team == enemy
                    && !e.is_ko()
                    && !e.is_untargetable()
                    && e.pos.distance(ally.pos) < 360.0
            });
        let base = if def.id == CardId::DubuSpicySoondubu {
            if ally.has_status(StatusKind::SpicyHeat)
                || ally.stagger < ally.derived().max_stagger * 0.30
            {
                continue;
            }
            if Some(r) != caster_slot {
                if near_enemy_or_core { 9.45 } else { 9.15 }
            } else if near_enemy_or_core {
                8.92
            } else {
                7.40
            }
        } else {
            if ally.has_status(StatusKind::SoupyBroth) {
                continue;
            }
            let pressured = nearest_ko_wall_dir(ally.pos).1 < 220.0
                || arena.strikers.iter().any(|e| {
                    e.team == enemy
                        && !e.is_ko()
                        && !e.is_untargetable()
                        && e.pos.distance(ally.pos) < 250.0
                });
            if Some(r) != caster_slot {
                if pressured { 9.42 } else { 9.08 }
            } else if pressured {
                8.88
            } else {
                7.35
            }
        };
        let dist_pen = (ally.pos.distance(c_pos) / 480.0).min(1.0) * 0.08;
        let sc = score_candidate(tgt, base - dist_pen);
        if best.is_none_or(|(_, bs)| sc > bs) {
            best = Some((tgt, sc));
        }
    }
    Some(best)
}

pub(crate) fn score_core_candidate(ctx: &CoreScoreCtx, def: &CardDef) -> Option<f32> {
    if def.id == CardId::DubuWallOfTofu {
        let has_tofu_wall = ctx
            .arena
            .creations
            .iter()
            .any(|c| c.owner_team == ctx.side && c.is_tofu_block && c.remaining > 1.0);
        if has_tofu_wall {
            return Some(4.50);
        } else if ctx.core_danger
            && ctx.dist_core < 400.0
            && (ctx.arena.core.pos.x - ctx.caster.pos.x) * ctx.fwd > -45.0
        {
            return Some(10.35);
        } else if ctx.dist_core < 400.0
            && ctx.arena.core.pos.x * ctx.fwd < 120.0
            && (ctx.arena.core.pos.x - ctx.caster.pos.x) * ctx.fwd > -35.0
        {
            return Some(9.55);
        } else {
            return Some(5.20);
        }
    }
    if def.id == CardId::DubuTofuSmash {
        return Some(if ctx.dist_core < 215.0 {
            if ctx.core_danger || ctx.open_goal {
                11.55
            } else {
                9.35
            }
        } else {
            6.10
        });
    }
    None
}

pub(crate) fn score_enemy_candidate(
    arena: &ArenaState,
    caster: &StrikerEntity,
    def: &CardDef,
    e: &StrikerEntity,
    _take_aim_charge: f32,
    ctx: &EnemyScoreCtx,
) -> Option<Option<f32>> {
    #[allow(unused_variables)]
    let &EnemyScoreCtx {
        enemy,
        dist_e,
        wall_dist,
        stag_pct,
        burn,
        is_imm_ko,
        imm_ko_score,
    } = ctx;
        match def.id {
            CardId::DubuTofuSmash => {
                if dist_e > 215.0 {
                    return Some(None);
                }
                if is_imm_ko {
                    return Some(Some(imm_ko_score));
                }
                let spicy_bonus = if caster.has_status(StatusKind::SpicyHeat) {
                    0.35
                } else {
                    0.0
                };
                let wall_bonus = if wall_dist < 220.0 { 0.25 } else { 0.0 };
                return Some(Some(9.22 + spicy_bonus + wall_bonus + (1.0 - stag_pct) * 0.22));
            }
            CardId::DubuWallOfTofu => {
                if dist_e > 400.0 {
                    return Some(None);
                }
                let existing_blocks = arena
                    .creations
                    .iter()
                    .any(|c| c.owner_team == caster.team && c.is_tofu_block && c.remaining > 1.0);
                if existing_blocks {
                    return Some(None);
                }
                let fwd = caster.team.forward_x();
                if e.pos.x * fwd < -210.0 {
                    return Some(Some(9.18 + (1.0 - stag_pct) * 0.15));
                }
                return Some(None);
            }
            _ => {}
        }

    None
}

pub(crate) fn execute_custom_effect(
    arena: &mut ArenaState,
    ctx: &CastExecCtx,
    effect: CardEffect,
    events: &mut Vec<SimEvent>,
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
            CardEffect::GainRollMomentum { stacks, duration } => {
                arena.strikers[caster_idx].add_roll_momentum(stacks, duration);
            }
            CardEffect::SpawnTofuDish {
                count,
                heal_stagger,
                restore_stamina,
                grant_wildfire,
                grant_supercharge,
            } => {
                let anchor = if matches!(target, MoveTarget::Striker { team, .. } if team == side) {
                    caster_pos.lerp(raw_t, 0.75)
                } else {
                    caster_pos + Vec2::new(fwd * 95.0, 0.0)
                };
                for i in 0..count {
                    let y_off = if count <= 1 {
                        0.0
                    } else {
                        (i as f32 - (count - 1) as f32 * 0.5) * 60.0
                    };
                    let pos = Vec2::new(
                        (anchor.x + i as f32 * fwd * 20.0)
                            .clamp(-ARENA_HALF_W + 70.0, ARENA_HALF_W - 70.0),
                        (anchor.y + y_off).clamp(-ARENA_HALF_H + 65.0, ARENA_HALF_H - 65.0),
                    );
                    let id = arena.alloc_id();
                    arena.tofu_dishes.push(TofuDish {
                        id,
                        team: side,
                        pos,
                        radius: 28.0,
                        heal_stagger,
                        restore_stamina,
                        grant_wildfire,
                        grant_supercharge,
                        remaining: 8.5,
                        soondubu_kind: None,
                        start_pos: pos,
                        flight_elapsed: 0.0,
                        flight_duration: 0.0,
                    });
                }
            }
            CardEffect::ThrowSoondubu {
                range,
                bowl_radius,
                duration,
                kind,
            } => {
                let target_pt = if aim_override.is_some()
                    || matches!(target, MoveTarget::Striker { team, .. } if team == side)
                {
                    raw_t
                } else {
                    caster_pos + Vec2::new(fwd * 140.0, 0.0)
                };
                let delta = target_pt - caster_pos;
                let clamped = if delta.length() > range {
                    caster_pos + delta.normalize() * range
                } else {
                    target_pt
                };
                let dest = Vec2::new(
                    clamped.x.clamp(-ARENA_HALF_W + 65.0, ARENA_HALF_W - 65.0),
                    clamped.y.clamp(-ARENA_HALF_H + 65.0, ARENA_HALF_H - 65.0),
                );
                let id = arena.alloc_id();
                arena.tofu_dishes.push(TofuDish {
                    id,
                    team: side,
                    pos: dest,
                    radius: bowl_radius,
                    remaining: duration,
                    heal_stagger: 0.0,
                    restore_stamina: 0.0,
                    grant_wildfire: false,
                    grant_supercharge: false,
                    soondubu_kind: Some(kind),
                    start_pos: caster_pos,
                    flight_elapsed: 0.0,
                    flight_duration: 0.20,
                });
            }
            CardEffect::SpawnTofuWall {
                range,
                block_count,
                block_radius,
                spacing,
                duration,
                heal_amount,
            } => {
                let dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                let raw_dist = (pred_t - caster_pos).length();
                let dist = raw_dist.clamp(85.0, range);
                let raw_center = caster_pos + dir * dist;
                let center = Vec2::new(
                    raw_center.x.clamp(-ARENA_HALF_W + 60.0, ARENA_HALF_W - 60.0),
                    raw_center.y.clamp(-ARENA_HALF_H + 60.0, ARENA_HALF_H - 60.0),
                );
                let perp = Vec2::new(-dir.y, dir.x);
                let cnt = block_count.max(1);
                for i in 0..cnt {
                    let off = (i as f32 - (cnt - 1) as f32 * 0.5) * spacing;
                    let bpos = center + perp * off;
                    let bpos = Vec2::new(
                        bpos.x.clamp(-ARENA_HALF_W + block_radius + 8.0, ARENA_HALF_W - block_radius - 8.0),
                        bpos.y.clamp(-ARENA_HALF_H + block_radius + 8.0, ARENA_HALF_H - block_radius - 8.0),
                    );
                    let id = arena.alloc_id();
                    arena.creations.push(Creation {
                        id,
                        owner_team: side,
                        owner_slot: slot,
                        pos: bpos,
                        radius: block_radius,
                        remaining: duration,
                        is_tofu_block: true,
                        edible_heal: heal_amount,
                        age: 0.0,
                    });
                }
            }
            CardEffect::TofuSmashDouble {
                range,
                half_width,
                first_damage,
                first_knockback,
                second_damage,
                second_knockback,
                second_delay,
                core_speed,
            } => {
                let dir = (pred_t - caster_pos).normalize_or(cast_dir);
                let _ = physics::execute_melee_with_mod(
                    arena,
                    caster_idx,
                    dir,
                    range,
                    half_width,
                    first_damage,
                    first_knockback,
                    core_speed * 0.88,
                    false,
                    StrikeMod::default(),
                    step_num,
                    events,
                );
                arena.beams.push(BeamFlash {
                    from: caster_pos,
                    to: caster_pos + dir * range,
                    width: half_width,
                    team: side,
                    style: BeamStyle::MeleeSlash,
                    card_id: Some(card_id),
                    remaining: 0.24,
                    max_duration: 0.24,
                });
                arena.strikers[caster_idx]
                    .pending_melee_swings
                    .push(crate::arena::PendingMeleeSwing {
                        delay: second_delay.max(0.06),
                        card_id,
                        dir,
                        range,
                        half_width,
                        damage: second_damage,
                        knockback: second_knockback,
                        core_speed,
                    });
            }
        other => return Some(other),
    }
    None
}
