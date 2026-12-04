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
        CardId::DubuWallOfTofu | CardId::DubuTofuFortress | CardId::DubuPinball
    )
}

pub(crate) fn should_hold_for_combo(
    ctx: &DeckPacingCtx,
    def: &CardDef,
    eff_cost: f32,
    score: f32,
) -> bool {
    if ctx.inf_stam {
        return false;
    }
    let caster = &ctx.arena.strikers[ctx.striker_idx];
    let side = caster.team;
    let fwd = side.forward_x();

    // Iron Wall: Grapple an unstunned nearby enemy before winding up Homerun only when Grapple can actually target them and crease is safe
    if def.id == CardId::DubuHomerun
        && score < 9.75
        && ctx.hand_snapshot.iter().any(|c| c.id == CardId::DubuGrapple)
        && ctx.cur_stam >= eff_cost + 20.0
        && ctx.arena.core.pos.x * fwd > -220.0
        && ctx.arena.core.pos.distance(caster.pos) >= 240.0
    {
        let unstunned_enemy_near = ctx.arena.strikers.iter().any(|e| {
            e.team != side
                && !e.is_ko()
                && !e.is_untargetable()
                && e.hitstun_timer <= 0.25
                && !e.has_status(StatusKind::Grappled)
                && if caster.role == RoleSlot::Goalie {
                    e.pos.distance(caster.pos) <= 205.0 && e.pos.x * fwd <= -300.0
                } else {
                    e.pos.distance(caster.pos) <= 230.0
                }
        });
        if unstunned_enemy_near {
            return true;
        }
    }

    // Rolly Poly: build Tempo with Roll before Butt Bounce when Tempo < 2
    if def.id == CardId::DubuButtBounce
        && score < 9.60
        && ctx.cur_tempo < 2
        && ctx.hand_snapshot.iter().any(|c| c.id == CardId::DubuRoll)
        && ctx.cur_stam >= eff_cost + 10.0
    {
        return true;
    }

    false
}

pub(crate) fn untargeted_fallback_base(id: CardId) -> Option<f32> {
    match id {
        CardId::DubuIronStance => Some(7.4),
        CardId::DubuRollyUnstoppable => Some(8.2),
        _ => None,
    }
}

pub(crate) fn score_untargeted(
    arena: &ArenaState,
    side: TeamSide,
    enemy: TeamSide,
    slot: RoleSlot,
    caster: &StrikerEntity,
    def: &CardDef,
) -> Option<Option<f32>> {
    match def.id {
        CardId::DubuIronStance => {
            let fwd = side.forward_x();
            let stacks = caster.status_stacks(StatusKind::Unbreakable);
            let core_danger = arena.core.pos.x * fwd < -320.0
                || (arena.core.vel.x * fwd < -240.0 && arena.core.pos.x * fwd < 40.0);
            if slot == RoleSlot::Goalie {
                if stacks >= 1.0 || core_danger || caster.stamina < 28.0 {
                    return Some(None);
                }
            } else if stacks >= 3.0 {
                return Some(None);
            }
            let core_close = arena.core.pos.distance(caster.pos) < 340.0
                && arena.core.pos.x * fwd < -80.0;
            let enemy_close = arena.strikers.iter().any(|e| {
                e.team == enemy
                    && !e.is_ko()
                    && !e.is_untargetable()
                    && e.pos.distance(caster.pos) < 320.0
            });
            let score = if core_close || enemy_close {
                9.85 - stacks * 0.20
            } else if stacks <= 0.01 && caster.stamina >= 32.0 {
                7.95
            } else {
                5.15
            };
            Some(Some(score))
        }
        CardId::DubuRollyUnstoppable => {
            let ally_kod = arena.strikers.iter().any(|a| a.team == side && a.is_ko());
            if !ally_kod {
                return Some(None);
            }
            let has_debuff = StatusKind::ALL
                .iter()
                .any(|&sk| sk.is_negative_status() && caster.has_status(sk));
            let score = if has_debuff || caster.stamina < 32.0 {
                9.75
            } else {
                8.15
            };
            Some(Some(score))
        }
        _ => None,
    }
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
    let fwd = side.forward_x();
    let goalie_must_hold_crease = caster_slot == Some(RoleSlot::Goalie)
        && (arena.striker(side, RoleSlot::Goalie).stamina < 34.0
            || arena.core.pos.x * fwd < -120.0
            || (arena.are_barriers_down(side) && arena.core.pos.x * fwd < -60.0)
            || arena.core.vel.x * fwd < -160.0);
    let active_team_bowls = arena
        .tofu_dishes
        .iter()
        .filter(|d| d.team == side && d.soondubu_kind.is_some())
        .count();
    if active_team_bowls >= 2 {
        return Some(None);
    }
    let want_kind = if def.id == CardId::DubuSpicySoondubu {
        crate::cards::SoondubuKind::Spicy
    } else {
        crate::cards::SoondubuKind::Soupy
    };
    let mut best: Option<(MoveTarget, f32)> = None;
    for r in RoleSlot::ALL {
        let ally = arena.striker(side, r);
        if ally.is_ko() || !ally.can_eat_food() {
            continue;
        }
        if caster_slot == Some(RoleSlot::Goalie) && goalie_must_hold_crease {
            continue;
        }
        let bowl_already_nearby = arena.tofu_dishes.iter().any(|d| {
            d.team == side
                && d.soondubu_kind == Some(want_kind)
                && d.pos.distance(ally.pos) < 240.0
        });
        if bowl_already_nearby {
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
                || ally.status_stacks(StatusKind::Burn) >= 1.5
                || (ally.fed_stacks() >= 2 && ally.id != crate::roster::StrikerId::Dubu)
                || ally.stagger < ally.derived().max_stagger * 0.30
            {
                continue;
            }
            if Some(r) != caster_slot {
                if caster_slot != Some(RoleSlot::Goalie) && r == RoleSlot::Goalie {
                    if near_enemy_or_core { 7.20 } else { 6.40 }
                } else if near_enemy_or_core {
                    9.45
                } else {
                    9.15
                }
            } else if near_enemy_or_core {
                9.10
            } else if caster_slot != Some(RoleSlot::Goalie) {
                8.55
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
    match def.id {
        CardId::DubuWallOfTofu | CardId::DubuTofuFortress => {
            let has_tofu_wall = ctx
                .arena
                .creations
                .iter()
                .any(|c| c.owner_team == ctx.side && c.is_tofu_block && c.remaining > 1.0);
            if has_tofu_wall {
                return Some(4.40);
            }
            if def.id == CardId::DubuTofuFortress
                && ((ctx.slot == RoleSlot::Goalie && ctx.arena.core.pos.x * ctx.fwd < -420.0)
                    || ctx.dist_core < 175.0
                    || (ctx.dist_core < 230.0 && ctx.arena.core.vel.x * ctx.fwd < -180.0))
            {
                return Some(5.10);
            }
            let max_d = if def.id == CardId::DubuTofuFortress {
                360.0
            } else {
                400.0
            };
            let ally_heal_bonus = if def.id == CardId::DubuWallOfTofu
                && ctx.arena.strikers.iter().any(|a| {
                    a.team == ctx.side
                        && !a.is_ko()
                        && a.can_eat_food()
                        && a.pos.distance(ctx.caster.pos) < 420.0
                        && a.stagger / a.derived().max_stagger.max(1.0) < 0.58
                }) {
                0.55
            } else {
                0.0
            };
            if ctx.slot != RoleSlot::Goalie {
                let core_x_fwd = ctx.arena.core.pos.x * ctx.fwd;
                let core_v_fwd = ctx.arena.core.vel.x * ctx.fwd;
                let blocking_own_shot =
                    core_x_fwd > -190.0 && (core_v_fwd > -120.0 || (ctx.arena.core.pos.x - ctx.caster.pos.x) * ctx.fwd > 0.0);
                if ctx.open_goal || ctx.core_in_offense || blocking_own_shot {
                    return Some(3.50);
                }
            }
            if ctx.core_danger
                && ctx.dist_core < max_d
                && (ctx.arena.core.pos.x - ctx.caster.pos.x) * ctx.fwd > -45.0
            {
                Some(if ctx.slot == RoleSlot::Goalie {
                    10.75 + ally_heal_bonus
                } else {
                    10.35 + ally_heal_bonus
                })
            } else if (ctx.dist_core < max_d
                || (ctx.slot == RoleSlot::Goalie && ctx.arena.core.pos.x * ctx.fwd < -60.0))
                && ctx.arena.core.pos.x * ctx.fwd < if ctx.slot == RoleSlot::Goalie { 140.0 } else { -190.0 }
                && (ctx.arena.core.pos.x - ctx.caster.pos.x) * ctx.fwd > -35.0
            {
                Some(10.45 + ally_heal_bonus)
            } else {
                Some(5.10)
            }
        }
        CardId::DubuTofuSmash | CardId::DubuHomerun => {
            let bonus = if def.id == CardId::DubuHomerun && ctx.take_aim_charge >= 55.0 {
                0.25
            } else {
                0.0
            };
            Some(if ctx.dist_core < 215.0 {
                if ctx.core_danger || ctx.open_goal {
                    11.80 + bonus
                } else {
                    10.30 + bonus
                }
            } else {
                6.05
            })
        }
        CardId::DubuGrapple => {
            if ctx.slot == RoleSlot::Goalie {
                let imminent_goal_shot = ctx.arena.core.vel.x * ctx.fwd < -520.0
                    && ctx.dist_core < 195.0
                    && (ctx.arena.core.pos.x - ctx.caster.pos.x) * ctx.fwd > 10.0;
                Some(if imminent_goal_shot { 10.85 } else { 4.10 })
            } else {
                let core_moving_fast_at_own_goal = ctx.arena.core.vel.length() > 680.0
                    && ctx.core_danger
                    && (ctx.arena.core.pos.x - ctx.caster.pos.x) * ctx.fwd > 20.0;
                Some(if core_moving_fast_at_own_goal && ctx.dist_core < 220.0 {
                    10.85
                } else {
                    4.10
                })
            }
        }
        CardId::DubuRoll => {
            if ctx.slot == RoleSlot::Goalie
                && !(ctx.core_danger || (ctx.dist_core < 300.0 && ctx.arena.core.pos.x * ctx.fwd < -225.0))
            {
                return Some(4.10);
            }
            Some(if ctx.dist_core < 390.0 {
                if ctx.core_danger || ctx.open_goal {
                    10.95
                } else {
                    9.70
                }
            } else {
                6.10
            })
        }
        CardId::DubuButtBounce => {
            if ctx.slot == RoleSlot::Goalie
                && !(ctx.core_danger || (ctx.dist_core < 300.0 && ctx.arena.core.pos.x * ctx.fwd < -225.0))
            {
                return Some(4.10);
            }
            let tempo_b = if ctx.caster.status_stacks(StatusKind::Tempo).round() >= 2.0 {
                0.45
            } else {
                0.0
            };
            Some(if ctx.dist_core < 440.0 {
                if ctx.core_danger || ctx.open_goal {
                    11.20 + tempo_b
                } else {
                    9.85 + tempo_b
                }
            } else {
                6.20
            })
        }
        CardId::DubuPinball => {
            if ctx.slot == RoleSlot::Goalie
                && !(ctx.core_danger || ctx.arena.core.pos.x * ctx.fwd < -195.0)
            {
                return Some(4.10);
            }
            Some(if ctx.dist_core < 740.0 {
                if ctx.core_danger || ctx.open_goal {
                    10.90
                } else {
                    9.90
                }
            } else {
                7.20
            })
        }
        _ => None,
    }
}

pub(crate) fn score_enemy_candidate(
    arena: &ArenaState,
    caster: &StrikerEntity,
    def: &CardDef,
    e: &StrikerEntity,
    take_aim_charge: f32,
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
    let spicy_bonus = if caster.has_status(StatusKind::SpicyHeat) {
        0.35
    } else {
        0.0
    };
    let wall_bonus = if wall_dist < 220.0 { 0.25 } else { 0.0 };
    match def.id {
        CardId::DubuTofuSmash | CardId::DubuHomerun => {
            if dist_e > 215.0 {
                return Some(None);
            }
            if is_imm_ko {
                return Some(Some(imm_ko_score));
            }
            let charge_b = if def.id == CardId::DubuHomerun {
                (take_aim_charge / 100.0).clamp(0.0, 1.0) * 0.45
            } else {
                0.0
            };
            if def.id == CardId::DubuHomerun
                && (e.hitstun_timer > 0.35 || e.has_status(StatusKind::Grappled))
            {
                return Some(Some(10.45 + wall_bonus + charge_b));
            }
            Some(Some(9.22 + spicy_bonus + wall_bonus + charge_b + (1.0 - stag_pct) * 0.22))
        }
        CardId::DubuGrapple => {
            let fwd = caster.team.forward_x();
            if caster.role == RoleSlot::Goalie {
                if dist_e > 245.0 || e.pos.x * fwd > -260.0 {
                    return Some(None);
                }
                return Some(Some(9.85 + spicy_bonus + (1.0 - stag_pct) * 0.25));
            }
            if dist_e > 290.0 {
                return Some(None);
            }
            let deep_threat = e.pos.x * fwd < -280.0;
            let base = 9.48 + spicy_bonus + if deep_threat { 0.42 } else { 0.0 } + (1.0 - stag_pct) * 0.25;
            Some(Some(base))
        }
        CardId::DubuRoll => {
            let fwd = caster.team.forward_x();
            if caster.role == RoleSlot::Goalie && (e.pos.x * fwd > -220.0 || dist_e > 290.0) {
                return Some(None);
            }
            if dist_e > 400.0 {
                return Some(None);
            }
            if is_imm_ko {
                return Some(Some(imm_ko_score));
            }
            Some(Some(9.20 + spicy_bonus + wall_bonus + (1.0 - stag_pct) * 0.20))
        }
        CardId::DubuButtBounce => {
            let fwd = caster.team.forward_x();
            if caster.role == RoleSlot::Goalie && (e.pos.x * fwd > -220.0 || dist_e > 290.0) {
                return Some(None);
            }
            if dist_e > 440.0 {
                return Some(None);
            }
            if is_imm_ko {
                return Some(Some(imm_ko_score));
            }
            let nearby_extra = arena
                .strikers
                .iter()
                .filter(|o| o.team == enemy && !o.is_ko() && o.role != e.role && o.pos.distance(e.pos) < 135.0)
                .count() as f32;
            let tempo_b = if caster.status_stacks(StatusKind::Tempo).round() >= 2.0 {
                0.45
            } else {
                0.0
            };
            Some(Some(9.34 + tempo_b + spicy_bonus + wall_bonus + nearby_extra * 0.30))
        }
        CardId::DubuPinball => {
            let fwd = caster.team.forward_x();
            if caster.role == RoleSlot::Goalie && (e.pos.x * fwd > -220.0 || dist_e > 320.0) {
                return Some(None);
            }
            if dist_e > 950.0 {
                return Some(None);
            }
            if is_imm_ko {
                return Some(Some(imm_ko_score));
            }
            Some(Some(9.38 + spicy_bonus + wall_bonus + (1.0 - stag_pct) * 0.24))
        }
        CardId::DubuWallOfTofu | CardId::DubuTofuFortress => {
            let max_d = if def.id == CardId::DubuTofuFortress {
                360.0
            } else {
                400.0
            };
            if dist_e > max_d {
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
            if caster.role == RoleSlot::Goalie {
                if e.pos.x * fwd < -190.0 {
                    return Some(Some(9.22 + (1.0 - stag_pct) * 0.15));
                }
            } else if (-190.0..=420.0).contains(&(e.pos.x * fwd)) {
                let blocking_own_core_lane = (arena.core.pos.x - caster.pos.x) * fwd > 0.0
                    && (e.pos.x - arena.core.pos.x) * fwd > 0.0
                    && arena.core.pos.distance(caster.pos) < 260.0
                    && arena.core.vel.x * fwd >= -60.0;
                if !blocking_own_core_lane {
                    return Some(Some(8.95 + (1.0 - stag_pct) * 0.15));
                }
            }
            Some(None)
        }
        _ => None,
    }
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
            CardEffect::ThrowSoondubu {
                range,
                bowl_radius,
                duration,
                kind,
            } => {
                let target_pt = if aim_override.is_some()
                    || matches!(target, MoveTarget::Striker { team, .. } if team == side)
                {
                    pred_t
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
                let mut dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                if slot != RoleSlot::Goalie
                    && !is_lab_call
                    && aim_override.is_none()
                    && target == MoveTarget::Core
                    && dir.x * fwd > 0.25
                    && arena.core.pos.x * fwd > -190.0
                    && arena.core.vel.x * fwd > -80.0
                {
                    let side_y = if caster_pos.y >= 0.0 { -1.0 } else { 1.0 };
                    dir = Vec2::new(0.0, side_y);
                }
                let raw_dist = (pred_t - caster_pos).length();
                let dist = if slot == RoleSlot::Goalie && !is_lab_call && aim_override.is_none() {
                    (raw_dist * 0.55).clamp(115.0, 215.0)
                } else {
                    raw_dist.clamp(85.0, range)
                };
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
                        is_rock_tofu: false,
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
                let dir = if slot == RoleSlot::Goalie && target == MoveTarget::Core {
                    cast_dir
                } else {
                    (pred_t - caster_pos).normalize_or(cast_dir)
                };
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
                        is_radial: false,
                        step_forward: 0.0,
                        beam_style: Some(BeamStyle::MeleeSlash),
                        tempo_on_hit: 0,
                        shared_flurry_punch_tempo: false,
                        lateral_offset: 0.0,
                        strike_mod: Default::default(),
                    });
            }
        other => return Some(other),
    }
    None
}
