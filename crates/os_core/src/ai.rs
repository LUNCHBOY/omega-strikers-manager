use glam::Vec2;

use crate::arena::{
    ArenaState, BeamFlash, BeamStyle, CoreState, Creation, DashMotion, EventTag, FireTrailPatch,
    FireWallLine, IgnitionZone, LeapMotion, PendingBurstShot, PendingLandingShot, Projectile,
    QueuedCard, ReflectionPrism, SimEvent, StealthMine, TofuDish, ARENA_HALF_H, ARENA_HALF_W,
    GOAL_GATE_SLIDE_DURATION, GOAL_HALF_H,
};
use crate::awakenings::AwakeningId;
use crate::cards::{
    card_def, CardCategory, CardEffect, CardId, CardOwner, MoveTag, MoveTarget, StrikeMod,
    TargetRule,
};
use crate::match_sim::{effective_stamina_cost_in_arena, CoachHuddleState};
use crate::physics;
use crate::roster::StrikerId;
use crate::stats::{FocusOrder, RoleSlot, StatusKind, TeamSide};

/// Projects Core position forward by `lead_secs` with top/bottom wall reflection for Wit move optimization.
pub fn predict_core_pos(core: &CoreState, lead_secs: f32) -> Vec2 {
    if lead_secs <= 0.001 || core.vel.length_squared() < 1.0 {
        return core.pos;
    }
    let mut p = core.pos + core.vel * lead_secs;
    let y_limit = ARENA_HALF_H - core.radius;
    if p.y > y_limit {
        p.y = y_limit - (p.y - y_limit);
    } else if p.y < -y_limit {
        p.y = -y_limit + (-y_limit - p.y);
    }
    p.x = p.x.clamp(-ARENA_HALF_W + core.radius, ARENA_HALF_W - core.radius);
    p.y = p.y.clamp(-y_limit, y_limit);
    p
}

/// Predicts Core position after `lead_secs` including multi-bounce top/bottom wall reflections.
pub fn predict_core_pos_bouncing(core: &CoreState, lead_secs: f32) -> Vec2 {
    if lead_secs <= 0.001 || core.vel.length_squared() < 1.0 {
        return core.pos;
    }
    let y_limit = ARENA_HALF_H - core.radius;
    let raw_y = core.pos.y + core.vel.y * lead_secs;
    let mut y = raw_y;
    let mut bounces = 0;
    while (y > y_limit || y < -y_limit) && bounces < 4 {
        if y > y_limit {
            y = y_limit - (y - y_limit);
        } else {
            y = -y_limit + (-y_limit - y);
        }
        bounces += 1;
    }
    Vec2::new(
        (core.pos.x + core.vel.x * lead_secs)
            .clamp(-ARENA_HALF_W + core.radius, ARENA_HALF_W - core.radius),
        y.clamp(-y_limit, y_limit),
    )
}

/// Multi-bounce trajectory predictor simulating wall, barrier, creation, curve-spin, and drag physics.
pub fn predict_core_trajectory(arena: &ArenaState, horizon_secs: f32) -> Vec2 {
    let core = &arena.core;
    if horizon_secs <= 0.001 || core.vel.length_squared() < 1.0 {
        return core.pos;
    }
    let phys = crate::data_db::physics_config();
    let r = core.radius;
    let mut pos = core.pos;
    let mut vel = core.vel;
    let mut curve_spin = core.curve_spin;
    let mut spin_boost = core.spin_boost_timer;
    let mut accel_t = core.accel_timer;
    let mut gate_open = arena.goal_gate_open;
    let mut gate_delay = arena.goal_gate_unlock_delay;
    let barriers_down = [
        arena.are_barriers_down(TeamSide::Player),
        arena.are_barriers_down(TeamSide::Opponent),
    ];

    let steps = (horizon_secs / 0.04).ceil().clamp(1.0, 20.0) as usize;
    let dt = horizon_secs / steps as f32;

    for _ in 0..steps {
        for g_idx in 0..2 {
            if barriers_down[g_idx] {
                let used_delay = dt.min(gate_delay[g_idx]);
                gate_delay[g_idx] -= used_delay;
                let rem_dt = dt - used_delay;
                if rem_dt > 0.0 {
                    gate_open[g_idx] =
                        (gate_open[g_idx] + rem_dt / GOAL_GATE_SLIDE_DURATION).min(1.0);
                }
            }
        }
        spin_boost = (spin_boost - dt).max(0.0);
        accel_t = (accel_t - dt).max(0.0);
        if curve_spin.abs() > 1.0 && vel.length_squared() > 100.0 {
            let dir = vel.normalize();
            let perp = Vec2::new(-dir.y, dir.x);
            vel += perp * curve_spin * dt;
            curve_spin *= (-1.8 * dt).exp();
        }
        pos += vel * dt;
        if accel_t > 0.0 && vel.length_squared() > 25.0 {
            let spd = (vel.length() + 420.0 * dt).min(phys.max_core_speed);
            vel = vel.normalize() * spd;
        } else {
            let drag = if spin_boost > 0.0 { 0.12 } else { 0.42 };
            if vel.length() > 380.0 {
                vel *= (-drag * dt).exp();
            }
        }

        if pos.y <= -ARENA_HALF_H + r {
            pos.y = -ARENA_HALF_H + r;
            vel.y = vel.y.abs();
        } else if pos.y >= ARENA_HALF_H - r {
            pos.y = ARENA_HALF_H - r;
            vel.y = -vel.y.abs();
        }

        for b in &arena.barriers {
            if !b.alive {
                continue;
            }
            let diff = pos - b.pos;
            let min_d = r + b.radius;
            let d = diff.length();
            if d < min_d && d > 1e-4 {
                let n = diff / d;
                pos = b.pos + n * min_d;
                if vel.dot(n) < 0.0 {
                    vel = (vel - 2.0 * vel.dot(n) * n) * 0.88;
                }
            }
        }

        for c in &arena.creations {
            let diff = pos - c.pos;
            let min_d = r + c.radius;
            let d = diff.length();
            if d < min_d && d > 1e-4 {
                let n = diff / d;
                pos = c.pos + n * min_d;
                if vel.dot(n) < 0.0 {
                    vel -= 2.0 * vel.dot(n) * n;
                }
            }
        }

        let gap_open_at = |idx: usize, py: f32| -> bool {
            if !barriers_down[idx] {
                return false;
            }
            let t = gate_open[idx].clamp(0.0, 1.0);
            let eased = t * t * (3.0 - 2.0 * t);
            let open_half_h = GOAL_HALF_H * eased;
            let post_margin = r * (1.0 - 0.65 * eased);
            open_half_h >= r && py.abs() <= open_half_h - post_margin
        };
        if pos.x <= -ARENA_HALF_W + r {
            pos.x = -ARENA_HALF_W + r;
            if gap_open_at(0, pos.y) {
                break;
            }
            vel.x = vel.x.abs() * 0.92;
        } else if pos.x >= ARENA_HALF_W - r {
            pos.x = ARENA_HALF_W - r;
            if gap_open_at(1, pos.y) {
                break;
            }
            vel.x = -vel.x.abs() * 0.92;
        }
    }

    pos
}

/// Predicts a moving Striker's future field position over `horizon_secs`.
pub fn predict_striker_pos(arena: &ArenaState, target_idx: usize, horizon_secs: f32) -> Vec2 {
    let s = &arena.strikers[target_idx];
    if horizon_secs <= 0.001 {
        return s.pos;
    }
    let rad = s.derived().radius;
    let p = if let Some(leap) = &s.active_leap {
        let t = ((leap.elapsed + horizon_secs) / leap.duration.max(0.05)).clamp(0.0, 1.0);
        leap.start_pos.lerp(leap.end_pos, t)
    } else if let Some(dash) = &s.active_dash {
        let dash_spd = dash.speed.max(1.0);
        let dash_rem_t = (dash.remaining_distance / dash_spd).max(0.0);
        let used_dash = horizon_secs.min(dash_rem_t);
        let rem_h = (horizon_secs - used_dash).max(0.0);
        let walk_h = rem_h / (1.0 + rem_h * 0.50);
        s.pos + dash.dir * (dash_spd * used_dash) + s.vel * walk_h
    } else {
        let walk_h = horizon_secs / (1.0 + horizon_secs * 0.45);
        let kb_disp = if s.knockback_vel.length_squared() > 1.0 {
            s.knockback_vel * ((1.0 - (-2.85 * horizon_secs).exp()) / 2.85)
        } else {
            Vec2::ZERO
        };
        s.pos + s.vel * walk_h + kb_disp
    };
    Vec2::new(
        p.x.clamp(-ARENA_HALF_W + rad, ARENA_HALF_W - rad),
        p.y.clamp(-ARENA_HALF_H + rad, ARENA_HALF_H - rad),
    )
}

/// Solves where an ability will intersect a moving Core or Striker given remaining windup and travel speed.
pub fn predict_ability_aim_pos(
    arena: &ArenaState,
    caster_idx: usize,
    def: &crate::cards::CardDef,
    target: MoveTarget,
    remaining_windup_secs: f32,
) -> Vec2 {
    let caster = &arena.strikers[caster_idx];
    let fwd = caster.team.forward_x();
    if caster.role == RoleSlot::Goalie
        && card_has_movement_effect(def)
        && arena.core.vel.x * fwd < -115.0
        && arena.core.vel.x.abs() > 1e-3
    {
        let mut guard_x = if arena.are_barriers_down(caster.team) {
            -fwd * (ARENA_HALF_W - 112.0)
        } else {
            -fwd * 584.0
        };
        if (guard_x - caster.pos.x) * fwd < 18.0 {
            guard_x =
                (caster.pos.x + fwd * 18.0).clamp(-ARENA_HALF_W + 60.0, ARENA_HALF_W - 60.0);
        }
        let t_plane = ((guard_x - arena.core.pos.x) / arena.core.vel.x).clamp(0.04, 0.80);
        let plane_y = predict_core_pos_bouncing(&arena.core, t_plane)
            .y
            .clamp(-205.0, 205.0);
        return Vec2::new(guard_x, plane_y);
    }

    let caster_pos = caster.pos;
    let derived = caster.derived();
    let mob_mult = derived.mobility_range_mult;
    let (v_deliv, muzzle_offset) = match def.effects.first() {
        Some(
            CardEffect::SpawnProjectile { speed, .. }
            | CardEffect::MarkingShot { speed, .. }
            | CardEffect::MarkSeekingBolts { speed, .. }
            | CardEffect::TrueShotVolley { speed, .. },
        ) => (*speed, 32.0),
        Some(CardEffect::FanOfIceVolley { speed, .. }) => (*speed, 32.0),
        Some(CardEffect::AerialSalvo { bolt_speed, .. }) => (*bolt_speed, 30.0),
        Some(CardEffect::SpawnButterflies { .. }) => (560.0, 30.0),
        Some(CardEffect::DashHit { speed, .. }) => ((*speed * mob_mult).max(200.0), 0.0),
        Some(CardEffect::BlinkAndShoot { .. } | CardEffect::IceDualWarp { .. }) => (860.0, 26.0),
        Some(CardEffect::LeapSlam { .. }) => (960.0, 0.0),
        _ => (f32::INFINITY, 0.0),
    };
    let extra_delivery_delay = match def.effects.first() {
        Some(CardEffect::SpawnIgnitionZone { fuse_delay, .. }) => *fuse_delay * 0.85,
        Some(CardEffect::AerialSalvo { leap_duration, .. }) => *leap_duration * 0.36,
        _ => 0.0,
    };

    let target_striker_idx = match target {
        MoveTarget::Striker { team, slot } => arena
            .striker_index(team, slot)
            .filter(|&i| !arena.strikers[i].is_ko()),
        _ => None,
    };

    let mut est = if let Some(t_idx) = target_striker_idx {
        arena.strikers[t_idx].pos
    } else {
        arena.core.pos
    };

    for _ in 0..6 {
        let flight = if v_deliv.is_finite() {
            ((caster_pos.distance(est) - muzzle_offset).max(0.0) / v_deliv.max(200.0))
                .clamp(0.0, 1.35)
        } else {
            0.0
        };
        let lead_t =
            (remaining_windup_secs.max(0.0) + extra_delivery_delay + flight).clamp(0.0, 1.45);
        est = if let Some(t_idx) = target_striker_idx {
            predict_striker_pos(arena, t_idx, lead_t)
        } else {
            predict_core_trajectory(arena, lead_t)
        };
    }

    est
}

/// Samples trajectory timestamps to find the earliest point a Striker moving at `move_speed` can intercept the Core.
pub fn solve_arena_core_intercept(
    arena: &ArenaState,
    s_pos: Vec2,
    move_speed: f32,
    wit_factor: f32,
) -> Vec2 {
    if arena.core.vel.length_squared() < 1.0 {
        return arena.core.pos;
    }
    let spd = move_speed.max(120.0);
    let mut best = predict_core_trajectory(arena, 0.08 + 0.10 * wit_factor);
    let mut best_margin = f32::MAX;
    for t in [0.08_f32, 0.18, 0.30, 0.44, 0.60] {
        let h = t * (0.65 + 0.35 * wit_factor);
        let candidate = predict_core_trajectory(arena, h);
        let reach_t = s_pos.distance(candidate) / spd;
        if reach_t <= h + 0.05 {
            return candidate;
        }
        let margin = reach_t - h;
        if margin < best_margin {
            best_margin = margin;
            best = candidate;
        }
    }
    best
}

/// Returns `true` if `def` moves the caster across the pitch (dash, leap, blink, step-back).
pub fn card_has_movement_effect(def: &crate::cards::CardDef) -> bool {
    def.effects.iter().any(|e| match e {
        CardEffect::DashHit { .. }
        | CardEffect::LeapSlam { .. }
        | CardEffect::BlinkAndShoot { .. }
        | CardEffect::StepBackFromEnemies(_) => true,
        CardEffect::Blueprint(bp) => bp.has_movement_effect(),
        _ => false,
    })
}

/// Computes the Goalie's defensive-plane crossing point (`guard_x`, wall-bounced `y`) for
/// threatening incoming shots, returning `None` if no movement ability is needed.
pub fn goalie_movement_intercept(
    arena: &ArenaState,
    side: TeamSide,
    def: &crate::cards::CardDef,
) -> Option<Vec2> {
    if def
        .effects
        .iter()
        .any(|e| matches!(e, CardEffect::StepBackFromEnemies(_)))
        && arena.core.pos.x * side.forward_x() < -250.0
    {
        return None;
    }
    let fwd = side.forward_x();
    let core = &arena.core;
    if core.vel.x * fwd >= -115.0 || core.pos.x * fwd > 80.0 || core.vel.x.abs() < 1e-3 {
        return None;
    }
    let goalie = arena.striker(side, RoleSlot::Goalie);
    let mut guard_x = if arena.are_barriers_down(side) {
        -fwd * (ARENA_HALF_W - 112.0)
    } else {
        -fwd * 584.0
    };
    if (guard_x - goalie.pos.x) * fwd < 18.0 {
        guard_x = (goalie.pos.x + fwd * 18.0).clamp(-ARENA_HALF_W + 60.0, ARENA_HALF_W - 60.0);
    }
    let t_plane = ((guard_x - core.pos.x) / core.vel.x).clamp(0.04, 0.80);
    if t_plane < 0.12 {
        return None;
    }
    let plane_y = predict_core_pos_bouncing(core, t_plane)
        .y
        .clamp(-205.0, 205.0);
    // Do not dash/burn cooldown if already covering the shot's predicted crossing point
    if (plane_y - goalie.pos.y).abs() < 46.0 && (guard_x - goalie.pos.x).abs() < 75.0 {
        return None;
    }
    Some(Vec2::new(guard_x, plane_y))
}

/// Predicts where `s_pos` moving at `move_speed` will intersect the Core.
pub fn predict_intercept_core(s_pos: Vec2, move_speed: f32, core: &CoreState) -> Vec2 {
    let time_to_reach = (s_pos.distance(core.pos) / move_speed.max(120.0)).clamp(0.06, 0.48);
    predict_core_pos(core, time_to_reach)
}

/// Returns whichever alive field player (`Striker` or `Midfield`) on `team` is closest to intercepting the Core.
fn primary_core_chaser_role(arena: &ArenaState, team: TeamSide) -> Option<RoleSlot> {
    [RoleSlot::Striker, RoleSlot::Midfield]
        .into_iter()
        .filter(|r| !arena.striker(team, *r).is_ko())
        .min_by(|a, b| {
            let sa = arena.striker(team, *a);
            let sb = arena.striker(team, *b);
            let da_info = sa.derived();
            let db_info = sb.derived();
            let pa = solve_arena_core_intercept(arena, sa.pos, da_info.move_speed, da_info.wit_factor);
            let pb = solve_arena_core_intercept(arena, sb.pos, db_info.move_speed, db_info.wit_factor);
            let da = sa.pos.distance_squared(pa);
            let db = sb.pos.distance_squared(pb);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
}

/// Checks whether a candidate ability target lies within practical cast reach for `slot`.
fn is_target_in_cast_reach(
    arena: &ArenaState,
    side: TeamSide,
    slot: RoleSlot,
    def: &crate::cards::CardDef,
    target: MoveTarget,
) -> bool {
    let caster = arena.striker(side, slot);
    let idx = arena.striker_index(side, slot).unwrap_or(0);
    let (raw_t, _pred_t, t_rad) = resolve_move_target(arena, idx, target);
    let dist = caster.pos.distance(raw_t);
    let mob_mult = caster.derived().mobility_range_mult;
    let fwd = side.forward_x();

    if slot == RoleSlot::Goalie && target != MoveTarget::None {
        let max_goalie_reach_x = if arena.is_goal_open(side) { -460.0 } else { -280.0 };
        let allowed_ranged_or_util = match def.effects.first() {
            Some(
                CardEffect::InstantBeam { .. }
                | CardEffect::WarpChargedShot { .. }
                | CardEffect::SpawnProjectile { .. }
                | CardEffect::MarkingShot { .. }
                | CardEffect::MarkSeekingBolts { .. }
                | CardEffect::TrueShotVolley { .. }
                | CardEffect::FanOfIceVolley { .. }
                | CardEffect::SpawnIgnitionZone { .. }
                | CardEffect::SpawnFireWall { .. }
                | CardEffect::SpawnReflectionPrism { .. }
                | CardEffect::SpawnStealthMine { .. }
                | CardEffect::AerialSalvo { .. }
                | CardEffect::SpawnTofuDish { .. }
                | CardEffect::ThrowSoondubu { .. }
                | CardEffect::ApplyAllyStatus { .. },
            ) => true,
            Some(CardEffect::Blueprint(bp)) => {
                bp.projectile.is_some()
                    || bp.ally_status.is_some()
                    || bp.spawn.as_ref().is_some_and(|s| s.soondubu_kind.is_some())
            }
            _ => false,
        };
        if raw_t.x * fwd > max_goalie_reach_x && !allowed_ranged_or_util {
            return false;
        }
    }

    match def.effects.first() {
        Some(CardEffect::MeleeStrike { range, .. }) => dist <= range * 1.35 + t_rad + 75.0,
        Some(CardEffect::FrostLanceStab { range, .. }) => dist <= range * 1.35 + t_rad + 75.0,
        Some(CardEffect::DashHit { distance, .. }) => dist <= distance * mob_mult + t_rad + 110.0,
        Some(CardEffect::LeapSlam { radius, .. }) => dist <= 320.0 * mob_mult + radius * 0.6,
        Some(CardEffect::BlinkAndShoot { .. }) => dist <= 320.0 * mob_mult + 135.0,
        Some(CardEffect::WarpChargedShot {
            warp_range,
            beam_range,
            ..
        }) => dist <= warp_range * mob_mult + *beam_range,
        Some(CardEffect::SpawnReflectionPrism {
            max_cast_range, ..
        }) => dist <= max_cast_range + 420.0,
        Some(CardEffect::SpawnStealthMine {
            max_cast_range, ..
        }) => dist <= max_cast_range + 220.0,
        Some(CardEffect::IceDualWarp {
            warp_range,
            aoe_radius,
            ..
        }) => dist <= warp_range * mob_mult + *aoe_radius + t_rad,
        Some(CardEffect::InstantBeam { range, .. }) => dist <= range * 1.05 + t_rad,
        Some(
            CardEffect::SpawnProjectile {
                speed, lifetime, ..
            }
            | CardEffect::MarkingShot {
                speed, lifetime, ..
            }
            | CardEffect::MarkSeekingBolts {
                speed, lifetime, ..
            },
        ) => {
            let eff_range = (speed * lifetime * 0.90).min(1250.0);
            dist <= eff_range + t_rad
        }
        Some(CardEffect::TrueShotVolley {
            speed, lifetime, ..
        }) => {
            let eff_range = (speed * lifetime * 0.92).min(1950.0);
            dist <= eff_range + t_rad
        }
        Some(CardEffect::FanOfIceVolley {
            speed, lifetime, ..
        }) => {
            let eff_range = (speed * lifetime * 0.92).min(1850.0);
            dist <= eff_range + t_rad
        }
        Some(CardEffect::SpawnFireWall { .. }) => dist <= 1250.0 + t_rad,
        Some(CardEffect::AerialSalvo {
            bolt_speed,
            bolt_lifetime,
            ..
        }) => {
            let eff_range = (bolt_speed * bolt_lifetime * 0.90).min(1850.0);
            dist <= eff_range + t_rad
        }
        Some(CardEffect::SpawnIgnitionZone {
            max_cast_range,
            radius,
            ..
        }) => dist <= max_cast_range + radius * 0.45 + t_rad,
        Some(CardEffect::SpawnCreation { .. }) => dist <= 440.0,
        Some(CardEffect::ThrowSoondubu { range, .. }) => dist <= range + t_rad + 60.0,
        Some(CardEffect::SpawnTofuWall { range, .. }) => dist <= range + t_rad + 80.0,
        Some(CardEffect::TofuSmashDouble { range, .. }) => dist <= range * 1.35 + t_rad + 75.0,
        Some(CardEffect::TempoFlurry { kick_radius, .. }) => dist <= kick_radius * 1.65 + t_rad + 100.0,
        Some(CardEffect::JudoGrapple { range, .. }) => dist <= range * 1.30 + t_rad + 65.0,
        Some(CardEffect::Blueprint(bp)) => dist <= bp.effective_reach(mob_mult, t_rad),
        _ => true,
    }
}

/// Resolves `(raw_pos, predicted_pos, target_radius)` for a `MoveTarget`, falling back to Core if KO'd.
pub fn resolve_move_target(
    arena: &ArenaState,
    caster_idx: usize,
    target: MoveTarget,
) -> (Vec2, Vec2, f32) {
    let lead = arena.strikers[caster_idx].derived().lead_prediction_secs;
    match target {
        MoveTarget::None | MoveTarget::Core => (
            arena.core.pos,
            predict_core_trajectory(arena, lead),
            arena.core.radius,
        ),
        MoveTarget::Striker { team, slot } => {
            if let Some(t_idx) = arena.striker_index(team, slot) {
                let st = &arena.strikers[t_idx];
                if st.is_ko() {
                    (
                        arena.core.pos,
                        predict_core_trajectory(arena, lead),
                        arena.core.radius,
                    )
                } else {
                    let rad = st.derived().radius;
                    let pred = predict_striker_pos(arena, t_idx, lead * 0.85);
                    (st.pos, pred, rad)
                }
            } else {
                (
                    arena.core.pos,
                    predict_core_trajectory(arena, lead),
                    arena.core.radius,
                )
            }
        }
    }
}

/// Returns `(outward_unit_normal, distance_to_rail)` for the nearest KO arena edge.
/// Weights goal-mouth center X edges slightly farther so Strikers prefer top/bottom/corner KO rails.
pub fn nearest_ko_wall_dir(pos: Vec2) -> (Vec2, f32) {
    let d_top = (ARENA_HALF_H - pos.y).max(0.0);
    let d_bot = (ARENA_HALF_H + pos.y).max(0.0);
    let goal_pen = if pos.y.abs() < GOAL_HALF_H { 90.0 } else { 0.0 };
    let d_right = (ARENA_HALF_W - pos.x).max(0.0) + goal_pen;
    let d_left = (ARENA_HALF_W + pos.x).max(0.0) + goal_pen;

    let mut best = (Vec2::Y, d_top);
    if d_bot < best.1 {
        best = (Vec2::NEG_Y, d_bot);
    }
    if d_right < best.1 {
        best = (Vec2::X, d_right);
    }
    if d_left < best.1 {
        best = (Vec2::NEG_X, d_left);
    }
    best
}

/// Computes autonomous desired velocity and optional Basic Strike direction for one striker.
pub fn compute_striker_ai(arena: &ArenaState, striker_idx: usize) -> (Vec2, Option<Vec2>) {
    let s = &arena.strikers[striker_idx];
    if s.has_status(StatusKind::Frozen) {
        return (Vec2::ZERO, None);
    }
    if s.has_status(StatusKind::Breakdown) {
        let to_corner = s.breakdown_corner - s.pos;
        if to_corner.length() > 14.0 {
            return (to_corner.normalize() * (s.derived().move_speed * 1.25), None);
        }
        return (Vec2::ZERO, None);
    }
    let derived = s.derived();
    let team = s.team;
    let fwd = team.forward_x();
    let core = &arena.core;
    let smart_core_pos = predict_core_pos(core, derived.lead_prediction_secs);
    let own_goal = Vec2::new(-fwd * ARENA_HALF_W, 0.0);
    let enemy_goal = Vec2::new(fwd * ARENA_HALF_W, 0.0);

    let mut speed_mult = 1.0_f32;
    let mut target_pos = if let Some(armed) = s.armed_cards.first().copied() {
        let def = card_def(armed.card_id, CardOwner::Striker(s.role));
        if def.target_rule != TargetRule::Untargeted {
            speed_mult = 1.25;
            let (raw_t, pred_t, t_rad) = resolve_move_target(arena, striker_idx, armed.target);
            let is_enemy_target =
                matches!(armed.target, MoveTarget::Striker { team: t, .. } if t != team);
            match def.category {
                CardCategory::StrikePlay
                | CardCategory::RushPlay
                | CardCategory::RangedPlay
                | CardCategory::TempoPlay
                    if armed.target == MoveTarget::Core
                        && !matches!(
                            def.effects.first(),
                            Some(
                                CardEffect::BlinkAndShoot { .. }
                                    | CardEffect::SpawnCreation { .. }
                                    | CardEffect::SpawnTofuDish { .. }
                                    | CardEffect::ThrowSoondubu { .. }
                                    | CardEffect::SpawnTofuWall { .. }
                            )
                        ) =>
                {
                    let shot_dir =
                        choose_best_core_shot_dir(arena, team, s.role, raw_t, own_goal);
                    if matches!(def.category, CardCategory::RangedPlay) {
                        if (raw_t - s.pos).x * fwd < 20.0 {
                            let pocket = pred_t - shot_dir * (derived.radius + t_rad + 115.0);
                            let wrapped = wrap_behind_core_pocket(
                                s.pos,
                                raw_t,
                                pocket,
                                fwd,
                                derived.radius + t_rad + 22.0,
                            );
                            Vec2::new(
                                wrapped.x.clamp(-ARENA_HALF_W + derived.radius, ARENA_HALF_W - derived.radius),
                                wrapped.y.clamp(-ARENA_HALF_H + derived.radius, ARENA_HALF_H - derived.radius),
                            )
                        } else {
                            pred_t
                        }
                    } else {
                        let standoff = derived.radius
                            + t_rad
                            + if matches!(def.category, CardCategory::RushPlay) {
                                46.0
                            } else {
                                10.0
                            };
                        let pocket = pred_t - shot_dir * standoff;
                        let wrapped = wrap_behind_core_pocket(
                            s.pos,
                            raw_t,
                            pocket,
                            fwd,
                            derived.radius + t_rad + 14.0,
                        );
                        Vec2::new(
                            wrapped.x.clamp(-ARENA_HALF_W + derived.radius, ARENA_HALF_W - derived.radius),
                            wrapped.y.clamp(-ARENA_HALF_H + derived.radius, ARENA_HALF_H - derived.radius),
                        )
                    }
                }
                CardCategory::StrikePlay | CardCategory::RushPlay | CardCategory::RangedPlay
                    if is_enemy_target =>
                {
                    let (wall_dir, _wall_dist) = nearest_ko_wall_dir(raw_t);
                    let standoff = derived.radius
                        + t_rad
                        + if matches!(def.category, CardCategory::RangedPlay) {
                            315.0
                        } else {
                            30.0
                        };
                    let ideal_pocket = pred_t - wall_dir * standoff;
                    let to_enemy = raw_t - s.pos;
                    // Smooth single step behind victim when closely body-blocked in front; no wide orbit dance
                    let pocket = if to_enemy.dot(wall_dir) < 0.18 && to_enemy.length() < 165.0 {
                        let perp = Vec2::new(-wall_dir.y, wall_dir.x);
                        let side_sign = if (s.pos - raw_t).dot(perp) >= 0.0 {
                            1.0
                        } else {
                            -1.0
                        };
                        raw_t + perp * (side_sign * 48.0) - wall_dir * (standoff * 0.85)
                    } else {
                        ideal_pocket
                    };
                    Vec2::new(
                        pocket.x.clamp(-ARENA_HALF_W + derived.radius, ARENA_HALF_W - derived.radius),
                        pocket.y.clamp(-ARENA_HALF_H + derived.radius, ARENA_HALF_H - derived.radius),
                    )
                }
                CardCategory::DefensePlay => {
                    raw_t.lerp(Vec2::new(-fwd * (ARENA_HALF_W - 145.0), raw_t.y * 0.5), 0.45)
                }
                _ => pred_t,
            }
        } else {
            default_role_target(
                arena,
                striker_idx,
                fwd,
                smart_core_pos,
                enemy_goal,
                derived.radius,
            )
        }
    } else {
        default_role_target(
            arena,
            striker_idx,
            fwd,
            smart_core_pos,
            enemy_goal,
            derived.radius,
        )
    };

    // Goalie stays anchored inside defensive third even with armed rush/strike cards
    if s.role == RoleSlot::Goalie {
        if fwd > 0.0 {
            target_pos.x = target_pos.x.min(-185.0);
        } else {
            target_pos.x = target_pos.x.max(185.0);
        }
    }

    let to_target = target_pos - s.pos;
    let desired_vel = if to_target.length() > 10.0 {
        to_target.normalize() * (derived.move_speed * speed_mult)
    } else {
        Vec2::ZERO
    };

    // Autonomous Basic Strike check
    let strike_reach = derived.radius + core.radius + 36.0;
    let mut strike_dir = None;
    if s.strike_cooldown <= 0.0 && s.pos.distance(core.pos) <= strike_reach {
        strike_dir = Some(choose_best_core_shot_dir(
            arena, s.team, s.role, core.pos, own_goal,
        ));
    }

    (desired_vel, strike_dir)
}

fn default_role_target(
    arena: &ArenaState,
    striker_idx: usize,
    fwd: f32,
    smart_core_pos: Vec2,
    _enemy_goal: Vec2,
    radius: f32,
) -> Vec2 {
    let s = &arena.strikers[striker_idx];
    let core = &arena.core;
    let derived = s.derived();
    let move_speed = derived.move_speed;
    let intercept_core = solve_arena_core_intercept(arena, s.pos, move_speed, derived.wit_factor);
    let own_goal = Vec2::new(-fwd * ARENA_HALF_W, 0.0);

    // Pick up nearby landed friendly Soondubu bowls if able to eat food
    if s.can_eat_food() {
        if let Some(bowl) = arena
            .tofu_dishes
            .iter()
            .filter(|d| {
                if d.team != s.team || d.soondubu_kind.is_none() || d.flight_elapsed < d.flight_duration {
                    return false;
                }
                if d.pos.distance(s.pos) >= 230.0 {
                    return false;
                }
                if s.role == RoleSlot::Goalie
                    && (d.pos.x * fwd > -185.0 || core.vel.x * fwd < -120.0)
                {
                    return false;
                }
                match d.soondubu_kind {
                    Some(crate::cards::SoondubuKind::Spicy) => {
                        !s.has_status(StatusKind::SpicyHeat)
                            && s.stagger > s.derived().max_stagger * 0.25
                    }
                    Some(crate::cards::SoondubuKind::Soupy) => !s.has_status(StatusKind::SoupyBroth),
                    None => false,
                }
            })
            .min_by(|a, b| {
                a.pos
                    .distance_squared(s.pos)
                    .partial_cmp(&b.pos.distance_squared(s.pos))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
        {
            return bowl.pos;
        }
    }

    // Pick up nearby friendly legacy Tofu Dish or edible Wall of Tofu block when injured
    let low_vitality =
        s.stagger < s.derived().max_stagger * 0.85 || s.stamina < s.derived().max_stamina * 0.7;
    if low_vitality {
        if let Some(dish) = arena
            .tofu_dishes
            .iter()
            .filter(|d| {
                d.team == s.team
                    && d.soondubu_kind.is_none()
                    && d.pos.distance(s.pos) < 220.0
            })
            .min_by(|a, b| {
                a.pos
                    .distance_squared(s.pos)
                    .partial_cmp(&b.pos.distance_squared(s.pos))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
        {
            return dish.pos;
        }
    }
    if s.can_eat_food() && s.stagger < s.derived().max_stagger * 0.78 {
        if let Some(block) = arena
            .creations
            .iter()
            .filter(|c| {
                c.owner_team == s.team
                    && c.is_tofu_block
                    && c.edible_heal > 0.0
                    && c.age >= 0.15
                    && c.pos.distance(s.pos) < 200.0
                    && (s.role != RoleSlot::Goalie
                        || (c.pos.x * fwd <= -185.0 && core.vel.x * fwd >= -120.0))
            })
            .min_by(|a, b| {
                a.pos
                    .distance_squared(s.pos)
                    .partial_cmp(&b.pos.distance_squared(s.pos))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
        {
            return block.pos;
        }
    }

    if s.role == RoleSlot::Goalie {
        let alive_gates: Vec<Vec2> = arena
            .barriers
            .iter()
            .filter(|b| b.team == s.team && b.alive)
            .map(|b| b.pos)
            .collect();
        let incoming = core.vel.x * fwd < -65.0;

        if !alive_gates.is_empty() {
            // Stage A: Goal Gates alive -> stand right in front of barriers (x = ±584) and guard intact gates
            let guard_x = -fwd * 584.0;
            let core_behind_gates =
                core.pos.x * fwd < -545.0 && core.vel.length() < 460.0;
            if core_behind_gates {
                return intercept_core - Vec2::new(fwd * 18.0, 0.0);
            }
            let pred_y = if incoming && core.vel.x.abs() > 1e-3 {
                let react_lead = 0.08 + 0.14 * s.derived().wit_factor;
                let t_hit = ((guard_x - core.pos.x) / core.vel.x).clamp(0.0, react_lead);
                predict_core_pos(core, t_hit).y
            } else {
                smart_core_pos.y
            };
            let target_y = if alive_gates.len() >= 2 {
                if incoming {
                    pred_y.clamp(-90.0, 90.0)
                } else {
                    smart_core_pos.y.clamp(-72.0, 72.0)
                }
            } else {
                let gy = alive_gates[0].y;
                if incoming {
                    pred_y.clamp(gy - 85.0, gy + 85.0).clamp(-120.0, 120.0)
                } else {
                    (gy * 0.60 + smart_core_pos.y.clamp(-55.0, 55.0) * 0.18).clamp(-118.0, 118.0)
                }
            };
            return Vec2::new(guard_x, target_y);
        } else {
            // Stage B: Both Goal Gates shattered -> drop back to defend open goal mouth at crease line
            let guard_x = -fwd * (ARENA_HALF_W - 92.0);
            let raycast_y = if incoming && core.vel.x.abs() > 1e-3 {
                let react_lead = 0.10 + 0.18 * s.derived().wit_factor;
                let t_hit = ((guard_x - core.pos.x) / core.vel.x).clamp(0.0, react_lead);
                predict_core_pos(core, t_hit)
                    .y
                    .clamp(-GOAL_HALF_H * 0.66, GOAL_HALF_H * 0.66)
            } else {
                smart_core_pos
                    .y
                    .clamp(-GOAL_HALF_H * 0.58, GOAL_HALF_H * 0.58)
            };
            let core_deep_slow =
                core.pos.x * fwd < -560.0 && core.pos.y.abs() < 235.0 && core.vel.length() < 420.0;
            return if core_deep_slow {
                intercept_core - Vec2::new(fwd * 18.0, 0.0)
            } else {
                Vec2::new(guard_x, raycast_y)
            };
        }
    }

    let is_primary_chaser = primary_core_chaser_role(arena, s.team) == Some(s.role);
    let exploit_target = arena.point_tactic(s.team).and_then(|pt| {
        if pt.card_id == CardId::ExploitOpening {
            if let MoveTarget::Striker { team, slot } = pt.target {
                if team != s.team && !arena.striker(team, slot).is_ko() {
                    return Some(slot);
                }
            }
        }
        None
    });

    // KO hunters / X / ExploitOpening flankers pressure nearby vulnerable enemies,
    // except a primary chaser right on the Core clears/shoots first instead of walking past it.
    let should_flank = s.id == StrikerId::X
        || s.focus_order == FocusOrder::KoHunt
        || (!is_primary_chaser && exploit_target.is_some());
    if should_flank && (!is_primary_chaser || core.pos.distance(s.pos) > 155.0) {
        let search_r = if !is_primary_chaser { 460.0 } else { 270.0 };
        if let Some(target_enemy) = arena
            .strikers
            .iter()
            .filter(|e| {
                e.team != s.team
                    && !e.is_ko()
                    && e.pos.distance(s.pos) < search_r
                    && core.pos.x * fwd > -340.0
                    && (s.id == StrikerId::X
                        || s.focus_order == FocusOrder::KoHunt
                        || exploit_target == Some(e.role)
                        || e.has_status(StatusKind::NemesisMarked))
            })
            .min_by(|a, b| {
                let ab = if exploit_target == Some(a.role) { -0.4 } else { 0.0 };
                let bb = if exploit_target == Some(b.role) { -0.4 } else { 0.0 };
                let sa = (a.stagger / a.derived().max_stagger) + a.pos.distance(s.pos) * 0.001 + ab;
                let sb = (b.stagger / b.derived().max_stagger) + b.pos.distance(s.pos) * 0.001 + bb;
                sa.partial_cmp(&sb).unwrap_or(std::cmp::Ordering::Equal)
            })
        {
            let (wall_dir, _) = nearest_ko_wall_dir(target_enemy.pos);
            let flank = target_enemy.pos - wall_dir * (radius + target_enemy.derived().radius + 28.0);
            return Vec2::new(
                flank.x.clamp(-ARENA_HALF_W + radius, ARENA_HALF_W - radius),
                flank.y.clamp(-ARENA_HALF_H + radius, ARENA_HALF_H - radius),
            );
        }
    }

    let core_danger = core.pos.x * fwd < -280.0;
    let tactical_press = arena
        .point_tactic(s.team)
        .is_some_and(|t| t.card_id == CardId::TacticalPress);

    let raw_target = if is_primary_chaser {
        // Primary chaser runs cleanly around to behind-Core pocket without pushing Core backward
        let shot_dir = choose_best_core_shot_dir(arena, s.team, s.role, intercept_core, own_goal);
        let pocket = intercept_core - shot_dir * (radius + core.radius + 8.0);
        wrap_behind_core_pocket(s.pos, intercept_core, pocket, fwd, radius + core.radius + 14.0)
    } else {
        // Secondary field player supports lane, makes high-WIT off-ball weak-side runs, or grabs safe orbs
        let mate_role = if s.role == RoleSlot::Striker {
            RoleSlot::Midfield
        } else {
            RoleSlot::Striker
        };
        let mate = arena.striker(s.team, mate_role);
        let goalie = arena.striker(s.team, RoleSlot::Goalie);
        let nearest_enemy_to_core_sq = arena
            .strikers
            .iter()
            .filter(|e| e.team != s.team && !e.is_ko())
            .map(|e| e.pos.distance_squared(intercept_core))
            .fold(f32::MAX, f32::min);
        let mate_winning_core = !mate.is_ko()
            && mate.pos.distance(intercept_core) < 240.0
            && mate.pos.distance_squared(intercept_core) <= nearest_enemy_to_core_sq + 225.0;
        let team_controls_core = arena
            .core
            .last_touched_by
            .is_some_and(|(t, r)| t == s.team && r != s.role)
            || mate_winning_core
            || (!goalie.is_ko() && goalie.pos.distance(intercept_core) < 180.0);

        let nearby_orb = if !core_danger && !(derived.wit_factor >= 0.48 && team_controls_core) {
            arena
                .orbs
                .iter()
                .filter(|o| o.active && o.pos.distance(s.pos) < 235.0)
                .min_by(|a, b| {
                    a.pos
                        .distance_squared(s.pos)
                        .partial_cmp(&b.pos.distance_squared(s.pos))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
        } else {
            None
        };

        if let Some(orb) = nearby_orb {
            orb.pos
        } else if derived.wit_factor >= 0.48 && team_controls_core {
            let carrier_y = if mate_winning_core && !mate.is_ko() {
                mate.pos.y
            } else {
                core.pos.y
            };
            let enemy_goalie_y = arena
                .striker_index(s.team.opposite(), RoleSlot::Goalie)
                .map(|i| arena.strikers[i].pos.y)
                .unwrap_or(0.0);
            let weak_y = if carrier_y.abs() > 70.0 {
                -carrier_y.signum() * 175.0
            } else if enemy_goalie_y >= 0.0 {
                -175.0
            } else {
                175.0
            };
            Vec2::new(
                (intercept_core.x + fwd * (145.0 + 135.0 * derived.wit_factor)).clamp(-90.0, 510.0),
                weak_y,
            )
        } else {
            let lane_y = if core.pos.y >= 0.0 { -145.0 } else { 145.0 };
            let press_shift = if tactical_press { fwd * 75.0 } else { 0.0 };
            match s.focus_order {
                FocusOrder::Scoring => Vec2::new(
                    (intercept_core.x + fwd * 120.0 + press_shift).clamp(-160.0, 460.0),
                    lane_y,
                ),
                FocusOrder::Defensive => Vec2::new(
                    (intercept_core.x - fwd * 170.0).clamp(-450.0, 200.0),
                    (core.pos.y * 0.45).clamp(-220.0, 220.0),
                ),
                FocusOrder::KoHunt | FocusOrder::Combos | FocusOrder::Balanced => Vec2::new(
                    (intercept_core.x - fwd * 145.0 + press_shift).clamp(-380.0, 380.0),
                    (-intercept_core.y * 0.45).clamp(-240.0, 240.0),
                ),
            }
        }
    };

    // Teammate field-player separation (< 82px) to prevent two strikers from bunching
    let mate_role = if s.role == RoleSlot::Striker {
        RoleSlot::Midfield
    } else {
        RoleSlot::Striker
    };
    let mut final_target = raw_target;
    if !is_primary_chaser {
        let mate = arena.striker(s.team, mate_role);
        if !mate.is_ko() {
            let diff = final_target - mate.pos;
            let dist = diff.length();
            if dist < 82.0 {
                final_target += diff.normalize_or(Vec2::Y) * (82.0 - dist);
            }
        }
    }

    Vec2::new(
        final_target
            .x
            .clamp(-ARENA_HALF_W + radius, ARENA_HALF_W - radius),
        final_target
            .y
            .clamp(-ARENA_HALF_H + radius, ARENA_HALF_H - radius),
    )
}

/// Routes an upfield Striker cleanly around the side of the Core instead of running straight into its front face.
fn wrap_behind_core_pocket(
    s_pos: Vec2,
    core_pos: Vec2,
    pocket: Vec2,
    fwd: f32,
    clearance: f32,
) -> Vec2 {
    if (s_pos.x - core_pos.x) * fwd > 24.0 && (s_pos.y - core_pos.y).abs() < clearance {
        let side_sign = if s_pos.y >= core_pos.y {
            if core_pos.y + clearance <= ARENA_HALF_H - 45.0 {
                1.0
            } else {
                -1.0
            }
        } else if core_pos.y - clearance >= -ARENA_HALF_H + 45.0 {
            -1.0
        } else {
            1.0
        };
        Vec2::new(
            core_pos.x - fwd * 20.0,
            (core_pos.y + side_sign * clearance).clamp(-ARENA_HALF_H + 45.0, ARENA_HALF_H - 45.0),
        )
    } else {
        pocket
    }
}

fn ray_segment_clear_of_enemies(
    arena: &ArenaState,
    enemy: TeamSide,
    from: Vec2,
    to: Vec2,
    extra_pad: f32,
) -> bool {
    let seg = to - from;
    let len = seg.length();
    if len < 1e-3 {
        return true;
    }
    let dir = seg / len;
    for e in &arena.strikers {
        if e.team != enemy || e.is_ko() {
            continue;
        }
        let rel = e.pos - from;
        let proj = rel.dot(dir);
        if proj > 12.0 && proj < len - 18.0 {
            let perp = (rel - dir * proj).length();
            if perp < e.derived().radius + arena.core.radius + extra_pad {
                return false;
            }
        }
    }
    true
}

fn evaluate_tactical_pass_dir(
    arena: &ArenaState,
    team: TeamSide,
    shooter_role: RoleSlot,
    core_pos: Vec2,
    enemy_goalie_y: f32,
    shooter_core_speed: f32,
    wit_factor: f32,
) -> Option<(Vec2, f32)> {
    if wit_factor < 0.48 {
        return None;
    }
    let fwd = team.forward_x();
    let enemy = team.opposite();
    let mut best: Option<(Vec2, f32)> = None;
    let candidate_roles: &[RoleSlot] = if shooter_role == RoleSlot::Goalie {
        &[RoleSlot::Striker, RoleSlot::Midfield]
    } else if shooter_role == RoleSlot::Striker {
        &[RoleSlot::Midfield]
    } else {
        &[RoleSlot::Striker]
    };

    for &ally_role in candidate_roles {
        let Some(ally_idx) = arena.striker_index(team, ally_role) else {
            continue;
        };
        let ally = &arena.strikers[ally_idx];
        if ally.is_ko() {
            continue;
        }
        let raw_dist = core_pos.distance(ally.pos);
        if !(135.0..=670.0).contains(&raw_dist) {
            continue;
        }
        let t_pass = (raw_dist / shooter_core_speed).clamp(0.08, 0.55);
        let ally_recv = predict_striker_pos(arena, ally_idx, t_pass * (0.55 + 0.45 * wit_factor));
        if ally_recv.x * fwd <= core_pos.x * fwd - 35.0 {
            continue;
        }
        let delta = ally_recv - core_pos;
        let dist = delta.length();
        if !(145.0..=660.0).contains(&dist) {
            continue;
        }
        let pass_dir = delta / dist;
        if pass_dir.x * fwd < 0.20 {
            continue;
        }

        let min_enemy_dist = arena
            .strikers
            .iter()
            .filter(|e| e.team == enemy && !e.is_ko())
            .map(|e| e.pos.distance(ally_recv))
            .fold(f32::MAX, f32::min);

        let upfield_gain = (ally_recv.x - core_pos.x) * fwd * 0.006;
        let goalie_outplay = (ally_recv.y - enemy_goalie_y).abs() * 0.011;
        let open_space = if min_enemy_dist > 140.0 {
            1.2
        } else {
            (min_enemy_dist / 140.0) * 0.6
        };
        let step2_threat = if (ally_recv.y - enemy_goalie_y).abs() > 135.0 || ally_recv.x * fwd > 220.0 {
            0.7
        } else {
            0.0
        };
        let base_score = upfield_gain + goalie_outplay + open_space + step2_threat;

        if ray_segment_clear_of_enemies(arena, enemy, core_pos, ally_recv, 28.0) {
            if best.is_none_or(|b| base_score > b.1) {
                best = Some((pass_dir, base_score));
            }
        } else if wit_factor >= 0.68 && ally_recv.y.abs() > 40.0 {
            // High-WIT 1-bounce bank pass off top or bottom wall around screen defender
            let wall_y = ally_recv.y.signum() * (ARENA_HALF_H - arena.core.radius);
            let mirrored = Vec2::new(ally_recv.x, 2.0 * wall_y - ally_recv.y);
            let bank_delta = mirrored - core_pos;
            let bank_dir = bank_delta.normalize_or(pass_dir);
            if bank_dir.x * fwd >= 0.22 {
                let t_wall = if bank_delta.y.abs() > 1e-3 {
                    ((wall_y - core_pos.y) / bank_delta.y).clamp(0.05, 0.95)
                } else {
                    0.5
                };
                let wall_pt = core_pos + bank_delta * t_wall;
                if ray_segment_clear_of_enemies(arena, enemy, core_pos, wall_pt, 22.0)
                    && ray_segment_clear_of_enemies(arena, enemy, wall_pt, ally_recv, 22.0)
                {
                    let bank_score = base_score - 0.25;
                    if best.is_none_or(|b| bank_score > b.1) {
                        best = Some((bank_dir, bank_score));
                    }
                }
            }
        }
    }
    best
}

fn trace_clear_lane_clearance(
    arena: &ArenaState,
    enemy: TeamSide,
    core_pos: Vec2,
    dir: Vec2,
    speed: f32,
    max_dist: f32,
) -> (f32, Vec2) {
    let wall_limit = ARENA_HALF_H - arena.core.radius;
    let mut segs: [(Vec2, Vec2, f32); 2] = [(core_pos, core_pos + dir * max_dist, 0.0); 2];
    let mut seg_count = 1usize;
    let mut end_pos = core_pos + dir * max_dist;
    if dir.y.abs() > 1e-4 {
        let wall_y = if dir.y > 0.0 { wall_limit } else { -wall_limit };
        let t_wall = (wall_y - core_pos.y) / dir.y;
        if t_wall > 8.0 && t_wall < max_dist {
            let wall_pt = core_pos + dir * t_wall;
            let dir2 = Vec2::new(dir.x, -dir.y);
            let rem = max_dist - t_wall;
            end_pos = wall_pt + dir2 * rem;
            segs[0] = (core_pos, wall_pt, 0.0);
            segs[1] = (wall_pt, end_pos, t_wall);
            seg_count = 2;
        }
    }
    let mut min_margin = 260.0_f32;
    let eff_speed = speed.max(450.0);
    for e in &arena.strikers {
        if e.team != enemy || e.is_ko() {
            continue;
        }
        let ed = e.derived();
        for &(a, b, dist_off) in &segs[..seg_count] {
            let seg = b - a;
            let seg_len = seg.length();
            if seg_len < 1e-3 {
                continue;
            }
            let seg_dir = seg / seg_len;
            let rel = e.pos - a;
            let raw_proj = rel.dot(seg_dir);
            if dist_off == 0.0 && raw_proj <= 4.0 {
                continue;
            }
            let proj = raw_proj.clamp(0.0, seg_len);
            let closest = a + seg_dir * proj;
            let perp = e.pos.distance(closest);
            let t_along = (dist_off + proj) / eff_speed;
            let margin = perp - (ed.radius + arena.core.radius + 32.0 + ed.move_speed * (t_along * 0.36).min(0.45));
            if margin < min_margin {
                min_margin = margin;
            }
        }
    }
    (min_margin, end_pos)
}

fn choose_goalie_clear_or_pass_dir(
    arena: &ArenaState,
    team: TeamSide,
    core_pos: Vec2,
    shooter_core_speed: f32,
    wit_factor: f32,
) -> Vec2 {
    let fwd = team.forward_x();
    let enemy = team.opposite();

    let to_last_enemy_touch = match arena.core.last_touched_by {
        Some((t, slot)) if t == enemy => {
            let ep = arena.striker(enemy, slot).pos;
            (ep - core_pos).normalize_or(Vec2::ZERO)
        }
        _ => arena
            .strikers
            .iter()
            .filter(|e| e.team == enemy && !e.is_ko() && (e.pos.x - core_pos.x) * fwd > -20.0)
            .min_by(|a, b| {
                a.pos
                    .distance_squared(core_pos)
                    .total_cmp(&b.pos.distance_squared(core_pos))
            })
            .map(|e| (e.pos - core_pos).normalize_or(Vec2::ZERO))
            .unwrap_or(Vec2::ZERO),
    };
    let incoming_origin_dir = if arena.core.vel.x * fwd < -60.0 {
        (-arena.core.vel).normalize_or(Vec2::ZERO)
    } else {
        Vec2::ZERO
    };

    let mut best_dir = Vec2::new(fwd, 0.0);
    let mut best_score = f32::NEG_INFINITY;

    // 1. Evaluate clean direct and 1-bounce bank passes to open forward allies
    for ally_role in [RoleSlot::Striker, RoleSlot::Midfield] {
        let Some(ally_idx) = arena.striker_index(team, ally_role) else {
            continue;
        };
        let ally = &arena.strikers[ally_idx];
        if ally.is_ko() || (ally.pos.x - core_pos.x) * fwd <= 75.0 {
            continue;
        }
        let raw_dist = core_pos.distance(ally.pos);
        if !(125.0..=980.0).contains(&raw_dist) {
            continue;
        }
        let t_pass = (raw_dist / shooter_core_speed.max(500.0)).clamp(0.08, 0.70);
        let ally_recv = predict_striker_pos(arena, ally_idx, t_pass * (0.65 + 0.35 * wit_factor));
        if (ally_recv.x - core_pos.x) * fwd <= 70.0 {
            continue;
        }
        let delta = ally_recv - core_pos;
        let dist = delta.length();
        if dist < 110.0 {
            continue;
        }
        let direct_dir = delta / dist;
        let min_enemy_to_ally = arena
            .strikers
            .iter()
            .filter(|e| e.team == enemy && !e.is_ko())
            .map(|e| e.pos.distance(ally_recv))
            .fold(f32::MAX, f32::min);

        let mut cand_dirs = Vec::with_capacity(3);
        if direct_dir.x * fwd >= 0.25 {
            cand_dirs.push((direct_dir, 0.0_f32));
        }
        let wall_y_lim = ARENA_HALF_H - arena.core.radius;
        for wall_y in [wall_y_lim, -wall_y_lim] {
            let mirrored = Vec2::new(ally_recv.x, 2.0 * wall_y - ally_recv.y);
            let b_delta = mirrored - core_pos;
            let b_len = b_delta.length();
            if b_len > 120.0 {
                let b_dir = b_delta / b_len;
                if b_dir.x * fwd >= 0.24 {
                    cand_dirs.push((b_dir, -0.25));
                }
            }
        }

        for (p_dir, bank_pen) in cand_dirs {
            let (margin, _) = trace_clear_lane_clearance(
                arena,
                enemy,
                core_pos,
                p_dir,
                shooter_core_speed,
                dist.min(880.0),
            );
            let dot_shooter = if to_last_enemy_touch.length_squared() > 0.1 {
                p_dir.dot(to_last_enemy_touch)
            } else {
                0.0
            };
            if margin >= 18.0 && dot_shooter < 0.82 {
                let sc = 1.95
                    + bank_pen
                    + margin.min(180.0) * 0.012
                    + ((ally_recv.x - core_pos.x) * fwd) * 0.0035
                    + min_enemy_to_ally.min(220.0) * 0.006;
                if sc > best_score {
                    best_score = sc;
                    best_dir = p_dir;
                }
            }
        }
    }

    // 2. Evaluate 15 forward clearing lanes across both wings and center
    for deg in [-66_i32, -56, -46, -36, -26, -16, -8, 0, 8, 16, 26, 36, 46, 56, 66] {
        let ang = (deg as f32).to_radians();
        let cand_dir = Vec2::new(fwd * ang.cos(), ang.sin()).normalize();
        let (min_margin, end_pos) = trace_clear_lane_clearance(
            arena,
            enemy,
            core_pos,
            cand_dir,
            shooter_core_speed,
            840.0,
        );
        let shooter_pen = if to_last_enemy_touch.length_squared() > 0.1 {
            3.0 * ((cand_dir.dot(to_last_enemy_touch) - 0.68) / 0.32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let origin_pen = if incoming_origin_dir.length_squared() > 0.1 {
            2.2 * ((cand_dir.dot(incoming_origin_dir) - 0.72) / 0.28).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let ally_space_bonus = [RoleSlot::Striker, RoleSlot::Midfield]
            .into_iter()
            .filter_map(|r| arena.striker_index(team, r))
            .filter(|&i| !arena.strikers[i].is_ko())
            .map(|i| {
                let d = arena.strikers[i].pos.distance(end_pos);
                if d < 220.0 {
                    (1.0 - d / 220.0) * 1.25
                } else {
                    0.0
                }
            })
            .fold(0.0_f32, f32::max);
        let sc = min_margin.clamp(-220.0, 220.0) * 0.024
            + ((end_pos.x - core_pos.x) * fwd) * 0.0045
            - if min_margin < 0.0 { 4.5 } else { 0.0 }
            - shooter_pen
            - origin_pen
            + ally_space_bonus;
        if sc > best_score {
            best_score = sc;
            best_dir = cand_dir;
        }
    }

    best_dir
}

pub fn choose_best_core_shot_dir(
    arena: &ArenaState,
    team: TeamSide,
    role: RoleSlot,
    core_pos: Vec2,
    _own_goal: Vec2,
) -> Vec2 {
    let fwd = team.forward_x();
    let enemy = team.opposite();
    let mut wit_factor = arena
        .striker_index(team, role)
        .map(|i| arena.strikers[i].derived().wit_factor)
        .unwrap_or(0.5);
    if arena
        .striker_index(team, role)
        .is_some_and(|i| arena.strikers[i].has_status(StatusKind::CoreDynamo))
    {
        wit_factor = (wit_factor + 0.35).min(1.0);
    }

    let shooter_core_speed = arena
        .striker_index(team, role)
        .map(|i| arena.strikers[i].derived().core_hit_speed)
        .unwrap_or(650.0)
        .max(550.0);
    let t_shot = (core_pos.distance(Vec2::new(fwd * ARENA_HALF_W, 0.0)) / shooter_core_speed)
        .clamp(0.05, 0.60);
    let enemy_goalie_pos = arena
        .striker_index(enemy, RoleSlot::Goalie)
        .map(|i| {
            let g = &arena.strikers[i];
            let p = g.pos + g.vel * (t_shot * (0.35 + 0.65 * wit_factor));
            Vec2::new(
                p.x.clamp(-ARENA_HALF_W + 30.0, ARENA_HALF_W - 30.0),
                p.y.clamp(-GOAL_HALF_H, GOAL_HALF_H),
            )
        })
        .unwrap_or(Vec2::new(fwd * 576.0, 0.0));
    let enemy_goalie_y = enemy_goalie_pos.y;

    if role == RoleSlot::Goalie {
        return choose_goalie_clear_or_pass_dir(
            arena,
            team,
            core_pos,
            shooter_core_speed,
            wit_factor,
        );
    }

    if !arena.are_barriers_down(enemy) {
        let forward_barriers: Vec<_> = arena
            .barriers
            .iter()
            .filter(|b| b.team == enemy && b.alive && (b.pos.x - core_pos.x) * fwd >= -8.0)
            .collect();
        let chosen_forward = if forward_barriers.len() >= 2 {
            let b0_dist = forward_barriers[0].pos.distance_squared(core_pos);
            let b1_dist = forward_barriers[1].pos.distance_squared(core_pos);
            let (nearest, other) = if b0_dist <= b1_dist {
                (forward_barriers[0], forward_barriers[1])
            } else {
                (forward_barriers[1], forward_barriers[0])
            };
            if core_pos.x * fwd > 90.0 && enemy_goalie_pos.distance(nearest.pos) < 95.0 {
                Some(other)
            } else {
                Some(nearest)
            }
        } else {
            forward_barriers.first().copied()
        };

        let aim = if let Some(barrier) = chosen_forward {
            Vec2::new(
                barrier.pos.x,
                barrier.pos.y + barrier.pos.y.signum() * 32.0 * wit_factor,
            )
        } else if let Some(barrier) = arena
            .barriers
            .iter()
            .filter(|b| b.team == enemy && b.alive)
            .min_by(|a, b| {
                a.pos
                    .distance_squared(core_pos)
                    .partial_cmp(&b.pos.distance_squared(core_pos))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
        {
            // Core is behind enemy barrier: bank forward off back wall toward surviving barrier
            Vec2::new(fwd * ARENA_HALF_W, barrier.pos.y)
        } else {
            Vec2::new(fwd * ARENA_HALF_W, 0.0)
        };
        let mut d = (aim - core_pos).normalize_or(Vec2::new(fwd, 0.0));
        let lane_blocked = !ray_segment_clear_of_enemies(
            arena,
            enemy,
            core_pos,
            core_pos + d * 240.0,
            18.0,
        );
        if let Some((pass_dir, pass_score)) = evaluate_tactical_pass_dir(
            arena,
            team,
            role,
            core_pos,
            enemy_goalie_y,
            shooter_core_speed,
            wit_factor,
        ) {
            if (lane_blocked && pass_score >= 2.1)
                || (core_pos.x * fwd < 150.0 && pass_score >= 2.6)
                || pass_score >= 3.4
            {
                return pass_dir;
            }
        }
        if d.x * fwd < 0.28 {
            let sy = if d.y >= 0.0 { 1.0 } else { -1.0 };
            d = Vec2::new(fwd * 0.35, sy * 0.9367).normalize();
        }
        return d;
    }

    if core_pos.x * fwd > 650.0 && core_pos.y.abs() > GOAL_HALF_H - 12.0 {
        let slot_aim = Vec2::new(fwd * ARENA_HALF_W, -core_pos.y.signum() * 45.0);
        let mut d = (slot_aim - core_pos).normalize_or(Vec2::new(fwd, 0.0));
        if d.x * fwd < 0.06 {
            d = Vec2::new(fwd * 0.09, -core_pos.y.signum() * 0.9959).normalize();
        }
        return d;
    }

    let target = {
        let aim_half_h = arena.goal_gate_open_half_height(enemy).max(65.0);
        let best_corner_y = if enemy_goalie_y >= 0.0 {
            -aim_half_h * 0.88
        } else {
            aim_half_h * 0.88
        };
        let mut target_y = best_corner_y * (0.42 + 0.54 * wit_factor);

        if wit_factor >= 0.35 {
            for c in &arena.creations {
                if (c.pos.x - core_pos.x) * fwd > 0.0 && (c.pos.x - core_pos.x).abs() < 450.0 {
                    if (c.pos.y - 0.5 * (core_pos.y + target_y)).abs()
                        < c.radius + arena.core.radius + 10.0
                    {
                        target_y = if c.pos.y >= core_pos.y {
                            -GOAL_HALF_H * 0.75 * wit_factor
                        } else {
                            GOAL_HALF_H * 0.75 * wit_factor
                        };
                        break;
                    }
                }
            }
        }
        Vec2::new(fwd * ARENA_HALF_W, target_y)
    };
    let mut base_dir = (target - core_pos).normalize_or(Vec2::new(fwd, 0.0));
    let direct_blocked = !ray_segment_clear_of_enemies(
        arena,
        enemy,
        core_pos,
        core_pos + base_dir * 240.0,
        18.0,
    ) || (core_pos.x * fwd > 90.0 && (core_pos.y - enemy_goalie_y).abs() < 60.0);
    if let Some((pass_dir, pass_score)) = evaluate_tactical_pass_dir(
        arena,
        team,
        role,
        core_pos,
        enemy_goalie_y,
        shooter_core_speed,
        wit_factor,
    ) {
        if (direct_blocked && pass_score >= 2.1)
            || (core_pos.x * fwd < 150.0 && pass_score >= 2.6)
            || pass_score >= 3.4
        {
            return pass_dir;
        }
    }
    for e in &arena.strikers {
        if e.team == enemy && !e.is_ko() {
            let to_e = e.pos - core_pos;
            let proj = to_e.dot(base_dir);
            if proj > 0.0 && proj < 210.0 {
                let perp = to_e - base_dir * proj;
                let clearance = e.derived().radius + arena.core.radius + 14.0;
                if perp.length() < clearance {
                    let side_perp = Vec2::new(-base_dir.y, base_dir.x);
                    let sign = if perp.dot(side_perp) >= 0.0 { -1.0 } else { 1.0 };
                    let deflect = 0.48 * (0.45 + 0.55 * wit_factor) * sign;
                    let c = deflect.cos();
                    let s_ang = deflect.sin();
                    base_dir = Vec2::new(
                        base_dir.x * c - base_dir.y * s_ang,
                        base_dir.x * s_ang + base_dir.y * c,
                    );
                    break;
                }
            }
        }
    }
    if base_dir.x * fwd < 0.06 {
        let sign_y = if base_dir.y >= 0.0 { 1.0 } else { -1.0 };
        base_dir = Vec2::new(fwd * 0.10, sign_y * 0.995).normalize();
    }
    base_dir
}

/// Evaluates each Striker's behind-the-scenes personal deck in real time and arms the best affordable move.
pub fn tick_autonomous_striker_deck(
    arena: &mut ArenaState,
    striker_idx: usize,
    dt: f32,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) {
    let global_gap = arena.global_cast_gap_timer;
    let s = &mut arena.strikers[striker_idx];
    s.ai_cast_cooldown = (s.ai_cast_cooldown - dt).max(0.0);
    if s.is_ko()
        || s.has_status(StatusKind::Staggered)
        || s.has_status(StatusKind::Frozen)
        || s.has_status(StatusKind::Grappled)
        || s.has_status(StatusKind::Breakdown)
        || s.hitstun_timer > 0.0
        || s.active_dash.is_some()
        || s.active_leap.as_ref().is_some_and(|l| l.slam_on_land)
        || s.windup_card.is_some()
        || !s.armed_cards.is_empty()
        || s.ai_cast_cooldown > 0.0
        || global_gap > 0.0
    {
        return;
    }

    if s.personal_deck.hand.is_empty() {
        return;
    }

    let side = arena.strikers[striker_idx].team;
    let role = arena.strikers[striker_idx].role;
    let cur_stam = arena.strikers[striker_idx].stamina;
    let cur_tempo = arena.strikers[striker_idx].status_stacks(StatusKind::Tempo).round() as u32;
    let inf_stam = arena.infinite_stamina_sandbox;
    let hand_snapshot = arena.strikers[striker_idx].personal_deck.hand.clone();
    let tempo_remaining = arena.strikers[striker_idx]
        .statuses
        .iter()
        .find(|st| st.kind == StatusKind::Tempo)
        .map(|st| st.remaining)
        .unwrap_or(0.0);
    let regen_rate = arena.strikers[striker_idx].derived().stamina_regen_per_step / 1.32;
    let flurry_hand_cost: Option<f32> = if inf_stam {
        None
    } else {
        hand_snapshot
            .iter()
            .filter_map(|c| {
                let d = c.def();
                if d.min_tempo_to_cast >= 3 {
                    let ec = effective_stamina_cost_in_arena(arena, striker_idx, &d);
                    if ec >= 35.0 { Some(ec) } else { None }
                } else {
                    None
                }
            })
            .reduce(f32::min)
    };
    let has_cheap_tempo_builder = hand_snapshot.iter().any(|c| {
        let d = c.def();
        d.tags.contains(&MoveTag::Tempo)
            && d.min_tempo_to_cast == 0
            && effective_stamina_cost_in_arena(arena, striker_idx, &d) <= 12.0
    });
    let s_pos = arena.strikers[striker_idx].pos;
    let combust_hand_info: Option<(f32, f32, f32)> = if inf_stam {
        None
    } else {
        hand_snapshot
            .iter()
            .filter_map(|c| {
                let d = c.def();
                let reach_pad = match d.id {
                    CardId::JulietteCombustionKick => Some((440.0_f32, 0.50_f32)),
                    CardId::KaiInfernus => Some((880.0_f32, 0.85_f32)),
                    _ => None,
                };
                reach_pad.and_then(|(reach, pad)| {
                    let ec = effective_stamina_cost_in_arena(arena, striker_idx, &d);
                    if ec >= 35.0 {
                        Some((ec, reach, pad))
                    } else {
                        None
                    }
                })
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
    };
    let burned_enemy_rem: Option<f32> = combust_hand_info.and_then(|(_, reach, _)| {
        arena
            .strikers
            .iter()
            .filter(|e| e.team != side && !e.is_ko() && e.pos.distance(s_pos) <= reach)
            .filter_map(|e| {
                e.statuses
                    .iter()
                    .find(|st| st.kind == StatusKind::Burn && st.potency >= 0.9 && st.remaining > 0.25)
                    .map(|st| st.remaining)
            })
            .reduce(f32::max)
    });

    let mut chosen: Option<(
        u64,
        CardId,
        MoveTarget,
        f32,
        f32,
        usize,
        bool,
        CardCategory,
        Vec<MoveTag>,
        f32,
    )> = None;
    for inst in &hand_snapshot {
        let def = inst.def();
        let eff_cost = if inf_stam {
            0.0
        } else {
            effective_stamina_cost_in_arena(arena, striker_idx, &def)
        };
        if !arena.strikers[striker_idx].can_cast_card(&def, cur_stam, eff_cost, inf_stam) {
            continue;
        }
        let Some((target, score)) = choose_best_card_target_for_striker_with_charge(
            arena,
            striker_idx,
            &def,
            inst.take_aim_charge,
        ) else {
            continue;
        };
        // Once at Tempo >= 2 while holding Flurry (40–50), reserve stamina for Flurry:
        // build Tempo 2 -> 3 cheaply, then coast on passive regen whenever Tempo >= 3 will last until Flurry cost.
        let secs_at_tempo_3 = if cur_tempo >= 3 {
            tempo_remaining + (cur_tempo - 3) as f32 * 3.8
        } else {
            0.0
        };
        if let Some(flurry_cost) = flurry_hand_cost {
            if def.min_tempo_to_cast < 3 {
                let will_afford_before_expiry = cur_tempo >= 3
                    && (cur_stam + (secs_at_tempo_3 - 0.50).max(0.0) * regen_rate
                        >= flurry_cost);
                let build_or_refresh_tempo = if cur_tempo == 0 {
                    (eff_cost <= 12.0)
                        || (eff_cost <= 26.0 && (cur_stam >= 46.0 || !has_cheap_tempo_builder))
                } else if cur_tempo < 3 {
                    (eff_cost <= 12.0)
                        || (!has_cheap_tempo_builder && eff_cost <= 26.0 && cur_stam >= 38.0)
                } else if cur_tempo == 3
                    && cur_stam < flurry_cost - 10.0
                    && eff_cost <= 12.0
                    && cur_stam >= 20.0
                {
                    // Build 1 buffer stack (Tempo = 4) when still >= 2.4s from 50 stamina so a stray projectile hit (4 -> 3) keeps Flurry unlocked
                    true
                } else {
                    !will_afford_before_expiry
                        && secs_at_tempo_3 < 1.50
                        && ((eff_cost <= 12.0)
                            || (!has_cheap_tempo_builder
                                && eff_cost <= 26.0
                                && cur_stam >= 38.0))
                };
                if !build_or_refresh_tempo && score < 12.10 {
                    continue;
                }
            }
        } else if !inf_stam
            && cur_tempo >= 2
            && score < 10.60
            && ((def.id == CardId::JulietteTempoKick && cur_stam < 44.0)
                || (def.id == CardId::JulietteTempoPunch
                    && cur_tempo >= 3
                    && secs_at_tempo_3 >= 1.50
                    && cur_stam < 38.0))
        {
            continue;
        }
        if let (Some((combust_cost, _, flight_pad)), Some(burn_rem)) =
            (combust_hand_info, burned_enemy_rem)
        {
            if !matches!(
                def.id,
                CardId::JulietteCombustionKick | CardId::KaiInfernus
            ) {
                let will_afford_before_burn_ends =
                    cur_stam + (burn_rem - flight_pad).max(0.0) * regen_rate >= combust_cost;
                let refresh_burn_cheap = !will_afford_before_burn_ends
                    && eff_cost <= 12.0
                    && burn_rem < flight_pad + 1.15;
                if !refresh_burn_cheap && score < 12.10 {
                    continue;
                }
            }
        }
        // Preserve emergency reactive Evade Stamina unless a high-impact Scoring/KO/Save opportunity or cheap Tempo starter is open
        let phys_ev = crate::data_db::physics_config();
        let eff_evade_cost = arena.strikers[striker_idx].effective_evade_cost(phys_ev.evade_stamina_cost);
        if !inf_stam
            && cur_stam < eff_evade_cost
            && score < 8.6
            && !def.tags.contains(&MoveTag::Tempo)
            && def.stamina_cost > 11.0
        {
            continue;
        }
        if score >= 6.1 && score > chosen.as_ref().map(|c| c.4).unwrap_or(0.0) {
            chosen = Some((
                inst.uid,
                inst.id,
                target,
                eff_cost,
                score,
                def.draw_on_play,
                def.exhausts,
                def.category,
                def.tags,
                if def.take_aim { inst.take_aim_charge } else { 0.0 },
            ));
        }
    }

    if let Some((
        uid,
        card_id,
        target,
        eff_cost,
        _score,
        draw_on_play,
        exhausts,
        cat,
        tags,
        take_aim_charge,
    )) = chosen
    {
        let def_name = card_def(card_id, CardOwner::Striker(role)).name;
        let has_overdrive = arena
            .point_tactic(side)
            .is_some_and(|t| t.card_id == CardId::CoachsOverdrive);
        let mut rng_state = arena.rng_state;
        let s = &mut arena.strikers[striker_idx];
        s.last_played_card_uid = Some(uid);
        if let Some(pos) = s.personal_deck.hand.iter().position(|c| c.uid == uid) {
            let removed = s.personal_deck.hand.remove(pos);
            if exhausts {
                s.personal_deck.exhaust_pile.push(removed);
            } else {
                s.personal_deck.discard_pile.push(removed);
            }
        }
        if !inf_stam {
            s.stamina = (s.stamina - eff_cost).max(0.0);
        }
        s.stamina_rest_timer = 0.0;
        s.played_card_this_turn = true;
        s.contribution.cards_played += 1;
        s.hand_stall_timer = 0.0;
        let base_cd = if tags.contains(&MoveTag::Tempo) {
            0.42
        } else if tags.contains(&MoveTag::WeightShift)
            || tags.contains(&MoveTag::Burn)
            || tags.contains(&MoveTag::Sniper)
            || tags.contains(&MoveTag::ShotCaller)
            || tags.contains(&MoveTag::Marked)
        {
            0.58
        } else if s.stamina < 24.0 {
            1.65
        } else if tags.contains(&MoveTag::Combo) || matches!(cat, CardCategory::TempoPlay) {
            0.92
        } else {
            1.35
        };
        s.ai_cast_cooldown = if has_overdrive { base_cd * 0.75 } else { base_cd };
        if draw_on_play > 0 {
            s.personal_deck.draw_lcg(draw_on_play, &mut rng_state);
        }
        s.armed_elapsed = 0.0;
        s.queued_take_aim_charge = take_aim_charge;
        s.armed_cards.push(crate::arena::ArmedCard { card_id, target });
        let caster_name = s.name.clone();
        let caster_pos = s.pos;
        arena.global_cast_gap_timer = if has_overdrive { 0.18 } else { 0.24 };
        arena.rng_state = rng_state;

        let side_label = if side == TeamSide::Player { "You" } else { "Rival" };
        let tgt_suffix = if target == MoveTarget::None {
            String::new()
        } else {
            format!(" -> {}", arena.target_label(target))
        };
        events.push(SimEvent {
            step: step_num,
            message: format!("[{}] {} plays {}{}", side_label, caster_name, def_name, tgt_suffix),
            world_pos: Some(caster_pos),
            tag: EventTag::Card,
        });
    } else {
        arena.strikers[striker_idx].ai_cast_cooldown = 0.20;
    }
}

fn strategy_target_nudge(
    focus: FocusOrder,
    def: &crate::cards::CardDef,
    target: MoveTarget,
    side: TeamSide,
) -> f32 {
    let is_enemy_target = matches!(target, MoveTarget::Striker { team, .. } if team != side);
    let is_ally_target = matches!(target, MoveTarget::Striker { team, .. } if team == side);
    match focus {
        FocusOrder::Balanced => 0.0,
        FocusOrder::Scoring => {
            if target == MoveTarget::Core {
                let core_bonus = if def.tags.contains(&MoveTag::CoreCtrl)
                    || matches!(
                        def.category,
                        CardCategory::RangedPlay | CardCategory::StrikePlay | CardCategory::TempoPlay
                    )
                {
                    0.25
                } else {
                    0.0
                };
                1.45 + core_bonus
            } else if is_enemy_target {
                if def.tags.contains(&MoveTag::Burn) || def.tags.contains(&MoveTag::Combust) {
                    -0.45
                } else {
                    -0.75
                }
            } else if def.tags.contains(&MoveTag::CoreCtrl) {
                0.65
            } else {
                0.0
            }
        }
        FocusOrder::KoHunt => {
            if is_enemy_target {
                let ko_tag_bonus = if def.tags.contains(&MoveTag::Berserker)
                    || def.tags.contains(&MoveTag::Slayer)
                    || def.tags.contains(&MoveTag::Nemesis)
                    || def.tags.contains(&MoveTag::Burn)
                    || def.tags.contains(&MoveTag::Combust)
                {
                    0.25
                } else {
                    0.0
                };
                0.95 + ko_tag_bonus
            } else if target == MoveTarget::Core {
                -0.15
            } else if def.tags.contains(&MoveTag::Berserker)
                || def.tags.contains(&MoveTag::Slayer)
                || def.tags.contains(&MoveTag::Nemesis)
                || def.tags.contains(&MoveTag::Burn)
            {
                0.85
            } else if matches!(def.category, CardCategory::DefensePlay) {
                -0.60
            } else {
                0.0
            }
        }
        FocusOrder::Defensive => {
            let is_defensive_tool = matches!(def.category, CardCategory::DefensePlay)
                || def.tags.contains(&MoveTag::Defense)
                || def.tags.contains(&MoveTag::Wall)
                || def.tags.contains(&MoveTag::Freeze);
            if is_enemy_target {
                if is_defensive_tool {
                    1.65
                } else {
                    -0.55
                }
            } else {
                let mut bonus = if is_defensive_tool { 2.00 } else { 0.0 };
                if is_ally_target {
                    bonus += 0.90;
                } else if target == MoveTarget::Core {
                    bonus += 0.35;
                }
                bonus
            }
        }
        FocusOrder::Combos => {
            let is_combo_card = def.tags.contains(&MoveTag::Combo)
                || def.tags.contains(&MoveTag::Tempo)
                || def.tags.contains(&MoveTag::WeightShift)
                || def.tags.contains(&MoveTag::Support)
                || def.tags.contains(&MoveTag::Mobility)
                || def.draw_on_play > 0
                || matches!(def.category, CardCategory::TempoPlay);
            let has_enemy_combo_tag = def.tags.contains(&MoveTag::Combo)
                || def.tags.contains(&MoveTag::Tempo)
                || def.tags.contains(&MoveTag::WeightShift)
                || def.tags.contains(&MoveTag::Burn)
                || def.tags.contains(&MoveTag::Combust)
                || def.tags.contains(&MoveTag::Marked)
                || matches!(def.category, CardCategory::TempoPlay);
            if is_enemy_target {
                if has_enemy_combo_tag {
                    (if is_combo_card { 1.10 } else { 0.0 }) + 0.55
                } else {
                    0.0
                }
            } else {
                let mut bonus = if is_combo_card { 1.10 } else { 0.0 };
                if is_ally_target || target == MoveTarget::None {
                    bonus += 0.75;
                }
                bonus
            }
        }
    }
}

fn score_teammate_combo_synergy(
    arena: &ArenaState,
    striker_idx: usize,
    def: &crate::cards::CardDef,
    target: MoveTarget,
    base_score: f32,
) -> f32 {
    let caster = &arena.strikers[striker_idx];
    let wit_factor = caster.derived().wit_factor;
    if wit_factor < 0.45 {
        return base_score;
    }
    let side = caster.team;
    let role = caster.role;
    let mut score = base_score;

    match target {
        MoveTarget::Core => {
            if arena
                .core
                .last_touched_by
                .is_some_and(|(t, r)| t == side && r != role)
            {
                let to_caster = caster.pos - arena.core.pos;
                let travel_dir = arena.core.vel.normalize_or(Vec2::ZERO);
                if arena.core.vel.length() > 140.0
                    && to_caster.dot(travel_dir) > 60.0
                    && matches!(
                        def.category,
                        CardCategory::StrikePlay
                            | CardCategory::RangedPlay
                            | CardCategory::RushPlay
                            | CardCategory::TempoPlay
                    )
                {
                    score += 1.8 * wit_factor;
                }
            }
        }
        MoveTarget::Striker {
            team: tgt_team,
            slot: tgt_slot,
        } if tgt_team != side => {
            let ally_engaging = arena.strikers.iter().any(|ally| {
                ally.team == side
                    && ally.role != role
                    && !ally.is_ko()
                    && (ally
                        .windup_card
                        .is_some_and(|(_, t)| t == target)
                        || ally.armed_cards.iter().any(|a| a.target == target))
            });
            let (enemy_vulnerable, wall_align) = arena
                .striker_index(tgt_team, tgt_slot)
                .map(|ei| {
                    let e = &arena.strikers[ei];
                    let vuln = e.knockback_vel.length() > 120.0
                        || e.has_status(StatusKind::Slowed)
                        || e.has_status(StatusKind::Chill)
                        || e.has_status(StatusKind::Frozen)
                        || e.has_status(StatusKind::Shrunk)
                        || e.has_status(StatusKind::Hexed)
                        || e.has_status(StatusKind::Staggered);
                    let (wall_dir, _) = nearest_ko_wall_dir(e.pos);
                    let align = (e.pos - caster.pos).normalize_or(Vec2::ZERO).dot(wall_dir);
                    (vuln, align)
                })
                .unwrap_or((false, 0.0));
            if (ally_engaging || enemy_vulnerable) && wall_align >= 0.15 {
                score += 1.7 * wit_factor;
            } else if wall_align < -0.10 {
                score -= 0.6 * wit_factor;
            }
        }
        MoveTarget::Striker {
            team: tgt_team,
            slot: tgt_slot,
        } if tgt_team == side && tgt_slot != role => {
            let primary_role = primary_core_chaser_role(arena, side);
            if let Some(ai) = arena.striker_index(tgt_team, tgt_slot) {
                let ally = &arena.strikers[ai];
                if ally.windup_card.is_some()
                    || !ally.armed_cards.is_empty()
                    || primary_role == Some(tgt_slot)
                {
                    score += 1.5 * wit_factor;
                }
            }
        }
        _ => {}
    }

    score
}

/// Computes `(ceremony_tier, windup_secs)` for an ability card:
/// - `Tier 1 (0.11s)` for Goalie reactive movement intercepts so fast angled saves connect.
/// - `Tier 1 (0.20s)` for snappy untargeted stances/self-buffs.
/// - `Tier 1 (0.34s)` for standard targeted/offensive moves with floor telegraphs.
/// - `Tier 2 (0.46s)` for heavy signature moves (`stamina_cost >= 24`) triggering anime Super-Freeze.
pub fn is_signature_special(id: CardId) -> bool {
    matches!(
        id,
        CardId::JulietteFlurry
            | CardId::JulietteSlamDown
            | CardId::JulietteFirePrison
            | CardId::KaiInfernus
            | CardId::KaiSalvo
            | CardId::GigaBlast
            | CardId::CrystalThorns
            | CardId::MagicMaelstrom
            | CardId::XMaximus
            | CardId::DubuHeartyFeast
            | CardId::DubuUnbreakable
            | CardId::DubuBowlingBall
            | CardId::KaiPyroclasm
            | CardId::KaiGrandFinale
            | CardId::KaiSupernova
            | CardId::EstelleHorizonLance
            | CardId::EstelleShatterLance
            | CardId::EstelleStarlightDrive
            | CardId::EstelleFanOfIce
            | CardId::EstelleTrueShot
            | CardId::EraAscension
            | CardId::EraMonarchStorm
            | CardId::EraAbyssalVortex
            | CardId::XUndyingRage
            | CardId::XApexSlayer
            | CardId::XVendettaDriver
    )
}

pub fn card_windup_tier_and_secs(def: &crate::cards::CardDef, role: RoleSlot) -> (u8, f32) {
    if role == RoleSlot::Goalie && card_has_movement_effect(def) {
        return (0, 0.11);
    }
    if def.effects.iter().any(|e| matches!(e, CardEffect::ThrowSoondubu { .. })) {
        return (0, 0.16);
    }
    if def.effects.iter().any(|e| matches!(e, CardEffect::TofuSmashDouble { .. })) {
        return (1, 0.24);
    }
    if def.effects.iter().any(|e| matches!(e, CardEffect::SpawnTofuWall { .. })) {
        return (1, 0.30);
    }
    if is_signature_special(def.id) {
        return (2, 0.46);
    }
    let has_telegraphed_area = def.effects.iter().any(|e| {
        matches!(
            e,
            CardEffect::MeleeStrike { .. }
                | CardEffect::DashHit { .. }
                | CardEffect::InstantBeam { .. }
                | CardEffect::WarpChargedShot { .. }
                | CardEffect::IceDualWarp { .. }
                | CardEffect::FanOfIceVolley { .. }
                | CardEffect::FrostLanceStab { .. }
                | CardEffect::LeapSlam { .. }
                | CardEffect::SpawnCreation { .. }
                | CardEffect::SpawnTofuDish { .. }
                | CardEffect::SpawnFireRing { .. }
                | CardEffect::SpawnIgnitionZone { .. }
                | CardEffect::SpawnFireWall { .. }
                | CardEffect::SpawnReflectionPrism { .. }
                | CardEffect::SpawnStealthMine { .. }
                | CardEffect::StartBlazingTrail { .. }
                | CardEffect::AerialSalvo { .. }
                | CardEffect::ShoutAllyPressure { .. }
                | CardEffect::ActivateKingsPlan { .. }
                | CardEffect::TempoFlurry { .. }
                | CardEffect::JudoGrapple { .. }
        ) || matches!(e, CardEffect::Blueprint(bp) if bp.is_telegraphed_area())
    });
    if def.target_rule == TargetRule::Untargeted && !has_telegraphed_area {
        (0, 0.20)
    } else if has_telegraphed_area {
        (1, 0.34)
    } else {
        (1, 0.36)
    }
}

/// Advances planted pre-cast windup or checks if a striker's next armed move is in range to wind up.
pub fn try_trigger_armed_cards(
    arena: &mut ArenaState,
    striker_idx: usize,
    dt: f32,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) {
    if let Some((w_card, w_target)) = arena.strikers[striker_idx].windup_card {
        let s = &arena.strikers[striker_idx];
        let uncancellable = s.is_uncancellable_force_palm() || s.has_status(StatusKind::Unstoppable);
        if s.is_ko()
            || (!uncancellable
                && (s.has_status(StatusKind::Staggered)
                    || s.has_status(StatusKind::Frozen)
                    || s.has_status(StatusKind::Grappled)
                    || s.has_status(StatusKind::Breakdown)
                    || s.hitstun_timer > 0.0
                    || s.knockback_vel.length() > 95.0))
            || s.active_dash.is_some()
            || s.active_leap.as_ref().is_some_and(|l| l.slam_on_land)
        {
            return;
        }
        let role = arena.strikers[striker_idx].role;
        let w_def = card_def(w_card, CardOwner::Striker(role));
        let rem_windup = (arena.strikers[striker_idx].windup_timer - dt).max(0.0);
        let fwd = arena.strikers[striker_idx].team.forward_x();
        let is_goalie_intercept = role == RoleSlot::Goalie
            && card_has_movement_effect(&w_def)
            && arena.core.vel.x * fwd < -115.0
            && arena.core.vel.x.abs() > 1e-3;
        if w_target != MoveTarget::None || is_goalie_intercept {
            let mut rt = predict_ability_aim_pos(arena, striker_idx, &w_def, w_target, rem_windup);
            let s_pos = arena.strikers[striker_idx].pos;
            if w_target == MoveTarget::Core
                && !is_goalie_intercept
                && !matches!(
                    w_def.effects.first(),
                    Some(
                        CardEffect::BlinkAndShoot { .. }
                            | CardEffect::SpawnCreation { .. }
                            | CardEffect::SpawnTofuDish { .. }
                            | CardEffect::ThrowSoondubu { .. }
                            | CardEffect::SpawnTofuWall { .. }
                    )
                )
                && (rt.x - s_pos.x) * fwd < 0.0
            {
                rt.x = s_pos.x + fwd * 12.0;
            }
            let track_rate = if is_goalie_intercept || w_target == MoveTarget::Core {
                18.0
            } else {
                15.0
            };
            let prev_aim = arena.strikers[striker_idx].windup_aim_pos;
            let new_aim = if prev_aim.length_squared() < 1e-3 {
                rt
            } else {
                prev_aim.lerp(rt, (track_rate * dt).min(1.0))
            };
            arena.strikers[striker_idx].windup_aim_pos = new_aim;
            let dir = (new_aim - arena.strikers[striker_idx].pos)
                .normalize_or(arena.strikers[striker_idx].facing);
            arena.strikers[striker_idx].facing = dir;
        }
        arena.strikers[striker_idx].windup_timer -= dt;
        if arena.strikers[striker_idx].windup_timer > 0.0 {
            return;
        }
        let mut final_aim = predict_ability_aim_pos(arena, striker_idx, &w_def, w_target, 0.0);
        let s_pos = arena.strikers[striker_idx].pos;
        if w_target == MoveTarget::Core
            && !is_goalie_intercept
            && !matches!(
                w_def.effects.first(),
                Some(
                    CardEffect::BlinkAndShoot { .. }
                        | CardEffect::WarpChargedShot { .. }
                        | CardEffect::IceDualWarp { .. }
                        | CardEffect::SpawnReflectionPrism { .. }
                        | CardEffect::SpawnStealthMine { .. }
                        | CardEffect::SpawnCreation { .. }
                        | CardEffect::SpawnTofuDish { .. }
                        | CardEffect::ThrowSoondubu { .. }
                        | CardEffect::SpawnTofuWall { .. }
                )
            )
            && (final_aim.x - s_pos.x) * fwd < 0.0
        {
            final_aim.x = s_pos.x + fwd * 12.0;
        }
        arena.strikers[striker_idx].windup_card = None;
        arena.strikers[striker_idx].windup_timer = 0.0;
        arena.strikers[striker_idx].windup_duration = 0.0;
        if !arena.strikers[striker_idx].armed_cards.is_empty() {
            arena.strikers[striker_idx].card_chain_cooldown = 0.16;
        }
        let aim_override = if w_target != MoveTarget::None || is_goalie_intercept {
            Some(final_aim)
        } else {
            None
        };
        execute_striker_card_inner(
            arena,
            striker_idx,
            w_card,
            w_target,
            aim_override,
            false,
            step_num,
            events,
        );
        return;
    }

    if arena.strikers[striker_idx].armed_cards.is_empty()
        || arena.strikers[striker_idx].is_ko()
        || arena.strikers[striker_idx].has_status(StatusKind::Staggered)
        || arena.strikers[striker_idx].has_status(StatusKind::Frozen)
        || arena.strikers[striker_idx].has_status(StatusKind::Grappled)
        || arena.strikers[striker_idx].has_status(StatusKind::Breakdown)
        || arena.strikers[striker_idx].hitstun_timer > 0.0
        || arena.strikers[striker_idx].knockback_vel.length() > 95.0
        || arena.strikers[striker_idx].active_dash.is_some()
        || arena.strikers[striker_idx]
            .active_leap
            .as_ref()
            .is_some_and(|l| l.slam_on_land)
        || arena.strikers[striker_idx].card_chain_cooldown > 0.0
    {
        return;
    }

    arena.strikers[striker_idx].armed_elapsed += dt;
    let armed_elapsed = arena.strikers[striker_idx].armed_elapsed;
    let team = arena.strikers[striker_idx].team;
    let role = arena.strikers[striker_idx].role;

    let armed = arena.strikers[striker_idx].armed_cards[0];
    let remaining_cards = arena.strikers[striker_idx].armed_cards.len().saturating_sub(1) as f32;
    let fwd = team.forward_x();
    let pos = arena.strikers[striker_idx].pos;
    let mob_mult = arena.strikers[striker_idx].derived().mobility_range_mult;
    let def = card_def(armed.card_id, CardOwner::Striker(role));

    let (mut raw_t, _pred_t, mut t_rad) = resolve_move_target(arena, striker_idx, armed.target);
    let (tier, windup) = card_windup_tier_and_secs(&def, role);
    let pred_impact_pos =
        predict_ability_aim_pos(arena, striker_idx, &def, armed.target, windup);
    if role == RoleSlot::Goalie
        && card_has_movement_effect(&def)
        && arena.core.vel.x * fwd < -115.0
        && arena.core.vel.x.abs() > 1e-3
    {
        raw_t = pred_impact_pos;
        t_rad = arena.core.radius;
    }
    let dist_now = pos.distance(raw_t);
    let dist_at_impact = pos.distance(pred_impact_pos);
    let dist_reach = if armed.target == MoveTarget::None {
        dist_now
    } else {
        dist_now.min(dist_at_impact)
    };

    let min_telegraph = 0.0_f32;
    let (in_position, base_deadline) = match def.effects.first() {
        Some(CardEffect::MeleeStrike {
            range, strike_mod, ..
        }) => {
            let max_melee = if strike_mod.front_arc_180 || strike_mod.combust_on_hit {
                range * 0.84 + t_rad
            } else {
                range * 0.96 + t_rad + 24.0 * mob_mult
            };
            (armed_elapsed >= min_telegraph && dist_at_impact <= max_melee, 1.55)
        }
        Some(CardEffect::DashHit { distance, .. }) => (
            armed_elapsed >= min_telegraph && dist_reach <= distance * mob_mult + t_rad,
            1.30,
        ),
        Some(CardEffect::LeapSlam { .. }) => (
            armed_elapsed >= min_telegraph && dist_reach <= 320.0 * mob_mult + t_rad * 0.5,
            1.35,
        ),
        Some(CardEffect::BlinkAndShoot { .. }) => {
            let pocket = if armed.target == MoveTarget::Core {
                let shot_dir = choose_best_core_shot_dir(
                    arena,
                    team,
                    role,
                    pred_impact_pos,
                    Vec2::new(-fwd * ARENA_HALF_W, 0.0),
                );
                pred_impact_pos - shot_dir * 115.0
            } else {
                pred_impact_pos - (pred_impact_pos - pos).normalize_or(Vec2::new(fwd, 0.0)) * 120.0
            };
            (
                armed_elapsed >= min_telegraph && pos.distance(pocket) <= 320.0 * mob_mult,
                1.35,
            )
        }
        Some(CardEffect::WarpChargedShot {
            warp_range,
            beam_range,
            ..
        }) => (
            armed_elapsed >= min_telegraph && dist_reach <= warp_range * mob_mult + beam_range * 0.90,
            1.25,
        ),
        Some(CardEffect::SpawnReflectionPrism { .. }) => (armed_elapsed >= min_telegraph, 1.05),
        Some(CardEffect::SpawnStealthMine {
            max_cast_range, ..
        }) => (
            armed_elapsed >= min_telegraph && dist_reach <= max_cast_range + 180.0,
            1.15,
        ),
        Some(CardEffect::IceDualWarp {
            warp_range,
            aoe_radius,
            ..
        }) => (
            armed_elapsed >= min_telegraph && dist_reach <= warp_range * mob_mult + aoe_radius * 0.75,
            1.30,
        ),
        Some(CardEffect::FanOfIceVolley {
            speed, lifetime, ..
        }) => {
            let eff_range = (speed * lifetime * 0.90).min(1850.0);
            (armed_elapsed >= min_telegraph && dist_reach <= eff_range, 1.20)
        }
        Some(CardEffect::FrostLanceStab { range, .. }) => (
            armed_elapsed >= min_telegraph && dist_at_impact <= range * 0.96 + t_rad + 24.0 * mob_mult,
            1.50,
        ),
        Some(CardEffect::InstantBeam { range, .. }) => (
            armed_elapsed >= min_telegraph && dist_reach <= range * 0.95,
            1.20,
        ),
        Some(
            CardEffect::SpawnProjectile {
                speed, lifetime, ..
            }
            | CardEffect::MarkingShot {
                speed, lifetime, ..
            }
            | CardEffect::MarkSeekingBolts {
                speed, lifetime, ..
            },
        ) => {
            let eff_range = (speed * lifetime * 0.88).min(1250.0);
            (armed_elapsed >= min_telegraph && dist_reach <= eff_range, 1.15)
        }
        Some(CardEffect::TrueShotVolley {
            speed, lifetime, ..
        }) => {
            let eff_range = (speed * lifetime * 0.92).min(1950.0);
            (armed_elapsed >= min_telegraph && dist_reach <= eff_range, 1.25)
        }
        Some(CardEffect::SpawnFireWall { .. }) => (
            armed_elapsed >= min_telegraph && dist_reach <= 1250.0,
            1.05,
        ),
        Some(CardEffect::AerialSalvo {
            bolt_speed,
            bolt_lifetime,
            ..
        }) => {
            let eff_range = (bolt_speed * bolt_lifetime * 0.88).min(1850.0);
            (armed_elapsed >= min_telegraph && dist_reach <= eff_range, 1.15)
        }
        Some(CardEffect::SpawnIgnitionZone {
            max_cast_range,
            radius,
            ..
        }) => (
            armed_elapsed >= min_telegraph && dist_reach <= max_cast_range + radius * 0.35,
            1.15,
        ),
        Some(CardEffect::SpawnCreation { .. }) => {
            let ideal = raw_t.lerp(
                Vec2::new(-fwd * (ARENA_HALF_W - 145.0), raw_t.y * 0.5),
                0.45,
            );
            (
                armed_elapsed >= min_telegraph && pos.distance(ideal) <= 340.0 * mob_mult,
                1.25,
            )
        }
        Some(CardEffect::ThrowSoondubu { range, .. }) => (
            armed_elapsed >= min_telegraph && dist_reach <= range + t_rad,
            0.90,
        ),
        Some(CardEffect::SpawnTofuWall { range, .. }) => (
            armed_elapsed >= min_telegraph && dist_reach <= range + t_rad + 40.0,
            0.85,
        ),
        Some(CardEffect::TofuSmashDouble { range, .. }) => (
            armed_elapsed >= min_telegraph && dist_at_impact <= range * 0.96 + t_rad + 24.0 * mob_mult,
            1.45,
        ),
        Some(CardEffect::TempoFlurry { kick_radius, .. }) => (
            armed_elapsed >= min_telegraph && dist_at_impact <= kick_radius + t_rad + 20.0 * mob_mult,
            1.35,
        ),
        Some(CardEffect::JudoGrapple { range, .. }) => (
            armed_elapsed >= min_telegraph && dist_at_impact <= range + t_rad + 14.0,
            1.40,
        ),
        _ => (armed_elapsed >= min_telegraph, min_telegraph),
    };

    let adjusted_deadline = if base_deadline > 0.0 {
        (base_deadline - remaining_cards * 0.28).max(0.10)
    } else {
        0.0
    };

    let is_enemy_target =
        matches!(armed.target, MoveTarget::Striker { team: t, .. } if t != team);
    let is_directional_ko_move = matches!(
        def.effects.first(),
        Some(
            CardEffect::MeleeStrike {
                is_radial: false,
                ..
            } | CardEffect::DashHit { .. }
        )
    );
    let wall_angle_ready = if is_enemy_target
        && is_directional_ko_move
        && armed_elapsed < (adjusted_deadline * 0.72).max(0.45)
    {
        let (wall_dir, wall_dist) = nearest_ko_wall_dir(pred_impact_pos);
        if wall_dist < 320.0 {
            (pred_impact_pos - pos).normalize_or(Vec2::X).dot(wall_dir) >= 0.64
        } else {
            true
        }
    } else {
        true
    };

    let needs_goal_side_core = armed.target == MoveTarget::Core
        && !(role == RoleSlot::Goalie && card_has_movement_effect(&def))
        && !matches!(
            def.effects.first(),
            Some(
                CardEffect::BlinkAndShoot { .. }
                    | CardEffect::SpawnCreation { .. }
                    | CardEffect::SpawnTofuDish { .. }
                    | CardEffect::ThrowSoondubu { .. }
                    | CardEffect::SpawnTofuWall { .. }
            )
        );
    let blink_core_ok = if armed.target == MoveTarget::Core
        && matches!(def.effects.first(), Some(CardEffect::BlinkAndShoot { .. }))
    {
        let max_warp = 320.0 * mob_mult;
        let shot_dir = choose_best_core_shot_dir(
            arena,
            team,
            role,
            pred_impact_pos,
            Vec2::new(-fwd * ARENA_HALF_W, 0.0),
        );
        let ideal = pred_impact_pos - shot_dir * 115.0;
        let delta = ideal - pos;
        let dest = if delta.length() > max_warp {
            pos + delta.normalize_or(Vec2::ZERO) * max_warp
        } else {
            ideal
        };
        (pred_impact_pos.x - dest.x) * fwd >= 12.0
    } else {
        true
    };
    let core_forward_ok = !needs_goal_side_core
        || (pred_impact_pos - pos)
            .normalize_or(Vec2::new(fwd, 0.0))
            .x
            * fwd
            >= 0.08;
    let core_safe = core_forward_ok
        && blink_core_ok
        && !would_blast_core_toward_own_goal(
            arena,
            team,
            pos,
            &def,
            pred_impact_pos,
            armed.target,
        );

    if (in_position && core_safe && wall_angle_ready) || armed_elapsed >= adjusted_deadline {
        arena.strikers[striker_idx].armed_cards.remove(0);
        arena.strikers[striker_idx].armed_elapsed = 0.0;
        if !core_safe {
            return;
        }
        let aim_pos = if armed.target == MoveTarget::None
            && !(role == RoleSlot::Goalie && card_has_movement_effect(&def))
        {
            pos + arena.strikers[striker_idx].facing.normalize_or(Vec2::new(fwd, 0.0)) * 180.0
        } else {
            pred_impact_pos
        };
        if armed.target != MoveTarget::None
            || (role == RoleSlot::Goalie && card_has_movement_effect(&def))
        {
            let dir = (aim_pos - pos).normalize_or(arena.strikers[striker_idx].facing);
            arena.strikers[striker_idx].facing = dir;
        }
        arena.strikers[striker_idx].windup_card = Some((armed.card_id, armed.target));
        arena.strikers[striker_idx].windup_duration = windup;
        arena.strikers[striker_idx].windup_timer = windup;
        arena.strikers[striker_idx].windup_aim_pos = aim_pos;
        arena.strikers[striker_idx].windup_take_aim_charge =
            arena.strikers[striker_idx].queued_take_aim_charge;
        arena.strikers[striker_idx].queued_take_aim_charge = 0.0;
        if armed.card_id == CardId::JulietteForcePalm
            && arena.strikers[striker_idx].has_status(StatusKind::DefenseStance)
        {
            arena.strikers[striker_idx].add_status(StatusKind::Unstoppable, windup + 0.18, 1.0);
        }
        events.push(SimEvent {
            step: step_num,
            message: String::new(),
            world_pos: Some(pos),
            tag: EventTag::WindupStarted {
                card_id: armed.card_id,
                team,
                slot: role,
                tier,
            },
        });
    }
}

/// Fires remaining un-stunned armed cards at step end; stunned/broken/frozen moves fizzle cleanly.
pub fn flush_remaining_armed_cards(
    arena: &mut ArenaState,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) {
    for idx in 0..arena.strikers.len() {
        let s = &arena.strikers[idx];
        let uncancellable = s.is_uncancellable_force_palm() || s.has_status(StatusKind::Unstoppable);
        if s.is_ko()
            || (!uncancellable
                && (s.has_status(StatusKind::Staggered)
                    || s.has_status(StatusKind::Frozen)
                    || s.has_status(StatusKind::Grappled)
                    || s.has_status(StatusKind::Breakdown)
                    || s.hitstun_timer > 0.0
                    || s.knockback_vel.length() > 120.0))
        {
            arena.strikers[idx].windup_card = None;
            arena.strikers[idx].windup_timer = 0.0;
            arena.strikers[idx].windup_duration = 0.0;
            arena.strikers[idx].armed_cards.clear();
            continue;
        }
        let s_team = s.team;
        let s_pos = s.pos;
        let s_fwd = s.team.forward_x();
        let s_role = s.role;
        if let Some((wc, wt)) = arena.strikers[idx].windup_card.take() {
            arena.strikers[idx].windup_timer = 0.0;
            arena.strikers[idx].windup_duration = 0.0;
            let w_def = card_def(wc, CardOwner::Striker(s_role));
            let w_tgt_pos = resolve_move_target(arena, idx, wt).0;
            let blink_too_far_back =
                matches!(w_def.effects.first(), Some(CardEffect::BlinkAndShoot { .. }))
                    && (arena.core.pos.x - s_pos.x) * s_fwd < -220.0;
            let skip_back_core = (wt == MoveTarget::Core
                && (arena.core.pos.x - s_pos.x) * s_fwd < 0.0
                && (blink_too_far_back
                    || !matches!(
                        w_def.effects.first(),
                        Some(
                            CardEffect::BlinkAndShoot { .. }
                                | CardEffect::SpawnCreation { .. }
                                | CardEffect::SpawnTofuDish { .. }
                                | CardEffect::ThrowSoondubu { .. }
                                | CardEffect::SpawnTofuWall { .. }
                        )
                    )))
                || would_blast_core_toward_own_goal(arena, s_team, s_pos, &w_def, w_tgt_pos, wt);
            if !skip_back_core {
                execute_striker_card_targeted(arena, idx, wc, wt, step_num, events);
            }
        }
        let pending = std::mem::take(&mut arena.strikers[idx].armed_cards);
        for armed in pending {
            let a_def = card_def(armed.card_id, CardOwner::Striker(s_role));
            let a_tgt_pos = resolve_move_target(arena, idx, armed.target).0;
            let blink_too_far_back =
                matches!(a_def.effects.first(), Some(CardEffect::BlinkAndShoot { .. }))
                    && (arena.core.pos.x - s_pos.x) * s_fwd < -220.0;
            let skip_back_core = (armed.target == MoveTarget::Core
                && (arena.core.pos.x - s_pos.x) * s_fwd < 0.0
                && (blink_too_far_back
                    || !matches!(
                        a_def.effects.first(),
                        Some(
                            CardEffect::BlinkAndShoot { .. }
                                | CardEffect::SpawnCreation { .. }
                                | CardEffect::SpawnTofuDish { .. }
                                | CardEffect::ThrowSoondubu { .. }
                                | CardEffect::SpawnTofuWall { .. }
                        )
                    )))
                || would_blast_core_toward_own_goal(
                    arena,
                    s_team,
                    s_pos,
                    &a_def,
                    a_tgt_pos,
                    armed.target,
                );
            if !skip_back_core {
                execute_striker_card_targeted(arena, idx, armed.card_id, armed.target, step_num, events);
            }
        }
    }
}

/// Fires a move in the Move Editor Hitbox Lab with optional exact cursor aim coordinates.
pub fn execute_striker_card_in_lab(
    arena: &mut ArenaState,
    caster_idx: usize,
    card_id: CardId,
    target: MoveTarget,
    aim_override: Option<Vec2>,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) {
    execute_striker_card_inner(
        arena,
        caster_idx,
        card_id,
        target,
        aim_override,
        true,
        step_num,
        events,
    );
}

/// Resolves a Striker ability card specifically toward its chosen `MoveTarget`.
fn execute_striker_card_targeted(
    arena: &mut ArenaState,
    caster_idx: usize,
    card_id: CardId,
    target: MoveTarget,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) {
    execute_striker_card_inner(arena, caster_idx, card_id, target, None, false, step_num, events);
}

/// Computes damage, knockback, and core speed multipliers from a Sniper `TakeAim` charge (`0..=100`).
pub fn take_aim_multipliers(charge: f32) -> (f32, f32, f32, bool) {
    let c = charge.clamp(0.0, 100.0);
    let t = c / 100.0;
    if c >= 100.0 - 1e-3 {
        (2.00, 1.85, 1.32, true)
    } else {
        (1.0 + 0.65 * t, 1.0 + 0.55 * t, 1.0 + 0.22 * t, false)
    }
}

fn execute_striker_card_inner(
    arena: &mut ArenaState,
    caster_idx: usize,
    card_id: CardId,
    target: MoveTarget,
    aim_override: Option<Vec2>,
    is_lab_call: bool,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) {
    arena.strikers[caster_idx].cards_cast_count += 1;
    arena.strikers[caster_idx].last_cast_card = Some(card_id);
    let cast_count = arena.strikers[caster_idx].cards_cast_count;

    let side = arena.strikers[caster_idx].team;
    let slot = arena.strikers[caster_idx].role;
    let caster_pos = arena.strikers[caster_idx].pos;
    let derived = arena.strikers[caster_idx].derived();
    let mob_mult = derived.mobility_range_mult;
    let wit_factor = derived.wit_factor;
    let fwd = side.forward_x();
    let own_goal = Vec2::new(-fwd * ARENA_HALF_W, 0.0);
    let def = card_def(card_id, CardOwner::Striker(slot));

    let active_take_aim = if def.take_aim {
        if is_lab_call
            && arena.strikers[caster_idx].queued_take_aim_charge <= 0.0
            && arena.strikers[caster_idx].windup_take_aim_charge <= 0.0
            && !arena.strikers[caster_idx].has_status(StatusKind::TakeAim)
        {
            100.0
        } else {
            arena.strikers[caster_idx].take_active_take_aim_charge()
        }
    } else {
        0.0
    };
    let (ta_dmg, ta_kb, ta_core, ta_empowered) = if def.take_aim {
        take_aim_multipliers(active_take_aim)
    } else {
        (1.0, 1.0, 1.0, false)
    };
    if ta_empowered {
        arena.strikers[caster_idx].add_status(StatusKind::Empowered, 1.0, 1.0);
    }

    if def.tags.contains(&MoveTag::WeightShift) {
        arena.strikers[caster_idx].ensure_weight_stance();
    }

    events.push(SimEvent {
        step: step_num,
        message: def.name.to_uppercase(),
        world_pos: Some(caster_pos),
        tag: EventTag::AbilityCast(card_id),
    });

    let has_iron_footwork = arena.strikers[caster_idx].has_awakening(AwakeningId::IronFootwork);
    let has_perpetual_roll = arena.strikers[caster_idx].has_awakening(AwakeningId::PerpetualRoll);
    let has_captain = arena.strikers[caster_idx].has_awakening(AwakeningId::CaptainPresence);
    let has_fae = arena.strikers[caster_idx].has_awakening(AwakeningId::FaeBlessing);
    let has_cursed_ground = arena.strikers[caster_idx].has_awakening(AwakeningId::CursedGround);
    let has_kaleidoscope =
        arena.strikers[caster_idx].has_awakening(AwakeningId::KaleidoscopeSwarm);

    if has_iron_footwork
        && (def.tags.contains(&MoveTag::Mobility) || def.tags.contains(&MoveTag::Combo))
    {
        arena.strikers[caster_idx].add_guard(40.0);
    }
    if has_perpetual_roll && def.tags.contains(&MoveTag::Mobility) {
        arena.strikers[caster_idx].add_roll_momentum(1.0, 4.5);
    }

    let (mut raw_t, _default_pred_t, mut t_rad) = resolve_move_target(arena, caster_idx, target);
    let pred_t = if let Some(aim_pt) = aim_override {
        if slot == RoleSlot::Goalie
            && card_has_movement_effect(&def)
            && arena.core.vel.x * fwd < -115.0
        {
            raw_t = aim_pt;
            t_rad = arena.core.radius;
        }
        aim_pt
    } else if slot == RoleSlot::Goalie
        && card_has_movement_effect(&def)
        && arena.core.vel.x * fwd < -115.0
        && arena.core.vel.x.abs() > 1e-3
    {
        let intercept = predict_ability_aim_pos(arena, caster_idx, &def, target, 0.0);
        raw_t = intercept;
        t_rad = arena.core.radius;
        intercept
    } else {
        predict_ability_aim_pos(arena, caster_idx, &def, target, 0.0)
    };
    let cast_dir = if target == MoveTarget::None && aim_override.is_none() {
        Vec2::new(fwd, 0.0)
    } else {
        (pred_t - caster_pos).normalize_or(arena.strikers[caster_idx].facing)
    };
    arena.strikers[caster_idx].last_cast_dir = cast_dir;
    arena.strikers[caster_idx].facing = cast_dir;
    let targeting_enemy_striker = matches!(
        target,
        MoveTarget::Striker { team, .. } if team != side
    );

    // High-Wit brawlers bias knockback toward the closest KO rail when targeting a rival
    let rail_bias_dir = if targeting_enemy_striker && wit_factor >= 0.25 {
        let (edge_vec, edge_dist) = nearest_ko_wall_dir(pred_t);
        let direct = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
        let bias = if edge_dist < 320.0 {
            0.40 * (0.45 + 0.55 * wit_factor)
        } else {
            0.28 * wit_factor
        };
        direct.lerp(edge_vec, bias).normalize_or(direct)
    } else {
        (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
    };

    for effect in def.effects {
        match effect {
            CardEffect::ApplySelfStatus {
                status,
                duration,
                potency,
            } => {
                arena.strikers[caster_idx].add_status(status, duration, potency);
            }
            CardEffect::ApplyAllyStatus {
                status,
                duration,
                potency,
                all_allies,
            } => {
                let dur = if has_captain { duration * 1.35 } else { duration };
                if all_allies {
                    for r in RoleSlot::ALL {
                        let s = arena.striker_mut(side, r);
                        if !s.is_ko() {
                            s.add_status(status, dur, potency);
                            if has_fae {
                                s.add_guard(55.0);
                                let max_stam = s.derived().max_stamina;
                                s.stamina = (s.stamina + 8.0).min(max_stam);
                            }
                        }
                    }
                } else {
                    let chosen_slot = match target {
                        MoveTarget::Striker { team, slot: ts }
                            if team == side && !arena.striker(team, ts).is_ko() =>
                        {
                            ts
                        }
                        _ => slot,
                    };
                    {
                        let s = arena.striker_mut(side, chosen_slot);
                        if !s.is_ko() {
                            s.add_status(status, dur, potency);
                            if has_fae {
                                s.add_guard(55.0);
                                let max_stam = s.derived().max_stamina;
                                s.stamina = (s.stamina + 8.0).min(max_stam);
                            }
                        }
                    }
                    if has_fae && chosen_slot != slot && !arena.strikers[caster_idx].is_ko() {
                        let max_stam = arena.strikers[caster_idx].derived().max_stamina;
                        let s = &mut arena.strikers[caster_idx];
                        s.add_guard(55.0);
                        s.stamina = (s.stamina + 8.0).min(max_stam);
                    }
                }
            }
            CardEffect::ApplyEnemyStatus {
                status,
                duration,
                potency,
            } => {
                let dur = if has_cursed_ground
                    && matches!(status, StatusKind::Shrunk | StatusKind::Hexed)
                {
                    duration * 1.4
                } else {
                    duration
                };
                let target_slot = if let MoveTarget::Striker { team, slot: ts } = target {
                    (team != side && !arena.striker(team, ts).is_ko()).then_some((team, ts))
                } else {
                    RoleSlot::ALL
                        .into_iter()
                        .filter(|r| !arena.striker(side.opposite(), *r).is_ko())
                        .min_by(|a, b| {
                            let da = arena.striker(side.opposite(), *a).pos.distance_squared(caster_pos);
                            let db = arena.striker(side.opposite(), *b).pos.distance_squared(caster_pos);
                            da.partial_cmp(&db).unwrap()
                        })
                        .map(|ts| (side.opposite(), ts))
                };
                if let Some((t_team, ts)) = target_slot {
                    let s = arena.striker_mut(t_team, ts);
                    s.add_status(status, dur, potency);
                    if matches!(status, StatusKind::Frozen | StatusKind::Staggered)
                        && !s.has_status(StatusKind::Unstoppable)
                        && s.interrupt_armed_moves()
                    {
                        let sname = s.name.clone();
                        let spos = s.pos;
                        events.push(SimEvent {
                            step: step_num,
                            message: format!("INTERRUPTED! {}", sname),
                            world_pos: Some(spos),
                            tag: EventTag::HeavyHit,
                        });
                    }
                }
            }
            CardEffect::HealSelfStagger {
                base,
                resilience_mult,
            } => {
                let eff = arena.strikers[caster_idx].effective_stats();
                let max_stag = arena.strikers[caster_idx].derived().max_stagger;
                let heal = base + eff.resilience * resilience_mult;
                let s = &mut arena.strikers[caster_idx];
                s.stagger = (s.stagger + heal).min(max_stag);
            }
            CardEffect::GainSelfEnergy(amount) => {
                let s = &mut arena.strikers[caster_idx];
                s.energy = (s.energy + amount).min(100.0);
            }
            CardEffect::GainGuard { base, per_combo } => {
                let s = &mut arena.strikers[caster_idx];
                let gain = base + per_combo * (s.combo_hits as f32);
                s.add_guard(gain);
                if per_combo > 0.0 && s.combo_hits > 0 {
                    s.combo_timer = s.combo_timer.max(4.5);
                }
            }
            CardEffect::GainDodge { charges, duration } => {
                arena.strikers[caster_idx].add_dodge_charges(charges, duration);
            }
            CardEffect::DrawCards(n) => {
                let mut rng_state = arena.rng_state;
                arena.strikers[caster_idx]
                    .personal_deck
                    .draw_lcg(n, &mut rng_state);
                arena.rng_state = rng_state;
            }
            CardEffect::SpawnCreation { radius, duration } => {
                let max_range = 340.0 * mob_mult;
                let ideal = if aim_override.is_some() {
                    raw_t
                } else {
                    raw_t.lerp(
                        Vec2::new(-fwd * (ARENA_HALF_W - 145.0), raw_t.y * 0.5),
                        0.45,
                    )
                };
                let delta = ideal - caster_pos;
                let dest = if delta.length() > max_range {
                    caster_pos + delta.normalize() * max_range
                } else {
                    ideal
                };
                let dest = Vec2::new(
                    dest.x.clamp(-ARENA_HALF_W + 55.0, ARENA_HALF_W - 55.0),
                    dest.y.clamp(-ARENA_HALF_H + 55.0, ARENA_HALF_H - 55.0),
                );
                let id = arena.alloc_id();
                arena.creations.push(Creation {
                    id,
                    owner_team: side,
                    owner_slot: slot,
                    pos: dest,
                    radius,
                    remaining: duration,
                    is_tofu_block: false,
                    edible_heal: 0.0,
                    age: 0.0,
                });
            }
            CardEffect::DashHit {
                distance,
                speed,
                damage,
                knockback,
                core_speed,
                shield_self,
                dash_mod,
            } => {
                let scaled_dist = distance * mob_mult;
                let scaled_speed = speed * mob_mult;
                let base_dash_dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                let dir = if targeting_enemy_striker {
                    let (wall_dir, wall_dist) = nearest_ko_wall_dir(raw_t);
                    if wall_dist < 320.0
                        && (wall_dir.x * fwd >= -0.15
                            || arena.core.pos.distance(caster_pos) > scaled_dist + 65.0)
                    {
                        base_dash_dir.lerp(wall_dir, 0.30).normalize_or(base_dash_dir)
                    } else {
                        base_dash_dir
                    }
                } else {
                    base_dash_dir
                };
                if dash_mod.combo_payoff_min > 0
                    && arena.strikers[caster_idx].combo_hits >= dash_mod.combo_payoff_min
                {
                    let max_stam = arena.strikers[caster_idx].derived().max_stamina;
                    let s = &mut arena.strikers[caster_idx];
                    s.add_guard(110.0);
                    s.add_dodge_charges(1, 3.5);
                    s.stamina = (s.stamina + 10.0).min(max_stam);
                }
                let last_uid = arena.strikers[caster_idx].last_played_card_uid;
                let s = &mut arena.strikers[caster_idx];
                if shield_self {
                    s.add_status(StatusKind::Shielded, 1.8, 1.0);
                }
                arena.strikers[caster_idx].active_dash = Some(DashMotion {
                    card_id,
                    card_uid: last_uid,
                    dir,
                    speed: scaled_speed,
                    remaining_distance: scaled_dist,
                    total_distance: scaled_dist,
                    lateral_weave: 0.0,
                    vault_height: if card_id == CardId::Somersault {
                        72.0
                    } else {
                        0.0
                    },
                    hits: dash_mod.hits.max(1),
                    damage,
                    knockback,
                    core_speed,
                    burn_on_hit: dash_mod.burn_on_hit,
                    ignite_core: dash_mod.ignite_core,
                    spin_core: dash_mod.spin_core,
                    combo_payoff_min: dash_mod.combo_payoff_min,
                    phase_through: dash_mod.phase_through,
                    stop_on_first_hit: dash_mod.stop_on_first_hit,
                    tempo_gain_on_hit: dash_mod.tempo_gain_on_hit,
                    tempo_self_draw_req: dash_mod.tempo_self_draw_req,
                    swap_stance_after: dash_mod.swap_stance_after,
                    granted_tempo: false,
                    hit_enemies: Vec::new(),
                    hit_core: false,
                });
            }
            CardEffect::MeleeStrike {
                range,
                half_width,
                damage,
                knockback,
                core_speed,
                is_radial,
                strike_mod,
            } => {
                let mut lunge_bonus = 0.0;
                if !is_radial && target != MoveTarget::None {
                    let dist = caster_pos.distance(pred_t);
                    let min_sep = derived.radius + t_rad + 6.0;
                    if dist > min_sep + 2.0 {
                        let step = (46.0 * mob_mult).min(dist - min_sep);
                        let lunge_dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                        let raw_dest = caster_pos + lunge_dir * step;
                        let dest = Vec2::new(
                            raw_dest.x.clamp(-ARENA_HALF_W + derived.radius, ARENA_HALF_W - derived.radius),
                            raw_dest.y.clamp(-ARENA_HALF_H + derived.radius, ARENA_HALF_H - derived.radius),
                        );
                        arena.strikers[caster_idx].facing = lunge_dir;
                        lunge_bonus = step;
                        if step > 2.0 && arena.strikers[caster_idx].active_leap.is_none() {
                            arena.strikers[caster_idx].vel = Vec2::ZERO;
                            arena.strikers[caster_idx].active_leap = Some(LeapMotion {
                                card_id,
                                start_pos: caster_pos,
                                end_pos: dest,
                                elapsed: 0.0,
                                duration: 0.085,
                                apex_height: 14.0,
                                radius: 0.0,
                                damage: 0.0,
                                knockback: 0.0,
                                core_speed: 0.0,
                                spawn_creation: false,
                                burn_aoe: 0.0,
                                ignite_core: false,
                                slam_on_land: false,
                                swap_stance_on_land: false,
                                track_target: None,
                            });
                        }
                    }
                }
                let dir = if targeting_enemy_striker {
                    let (edge_vec, wall_dist) = nearest_ko_wall_dir(pred_t);
                    let direct = (pred_t - caster_pos).normalize_or(rail_bias_dir);
                    if edge_vec.x * fwd >= -0.15
                        || arena.core.pos.distance(caster_pos) > range + lunge_bonus + 45.0
                    {
                        let weight = if wall_dist < 320.0 {
                            (0.36 + 0.28 * wit_factor).min(0.65)
                        } else {
                            0.24 + 0.26 * wit_factor
                        };
                        direct.lerp(edge_vec, weight).normalize_or(direct)
                    } else {
                        direct
                    }
                } else {
                    (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
                };
                physics::execute_melee_with_mod(
                    arena,
                    caster_idx,
                    dir,
                    range + lunge_bonus,
                    half_width,
                    damage,
                    knockback,
                    core_speed,
                    is_radial,
                    strike_mod,
                    step_num,
                    events,
                );
                arena.beams.push(BeamFlash {
                    from: caster_pos,
                    to: if is_radial {
                        caster_pos
                    } else {
                        caster_pos + dir * (range + lunge_bonus)
                    },
                    width: if is_radial {
                        range * 2.0
                    } else if strike_mod.front_arc_180 {
                        range + lunge_bonus
                    } else {
                        half_width
                    },
                    team: side,
                    style: if is_radial {
                        BeamStyle::ShockRing
                    } else {
                        BeamStyle::MeleeSlash
                    },
                    card_id: Some(card_id),
                    remaining: if is_radial { 0.30 } else { 0.28 },
                    max_duration: if is_radial { 0.30 } else { 0.28 },
                });
            }
            CardEffect::InstantBeam {
                range,
                half_width,
                damage,
                knockback,
                core_speed,
                long_range_mult,
                chill_stacks,
                lifesteal,
                drain_enemy_stamina,
                per_buffed_ally_dmg,
            } => {
                let beam_aim = if aim_override.is_some()
                    && (is_lab_call || target == MoveTarget::Core)
                {
                    pred_t
                } else {
                    raw_t
                };
                let bank_pt = if card_id == CardId::EstelleChargedShot && !is_lab_call {
                    find_prism_bank_aim(arena, side, caster_pos, beam_aim)
                } else {
                    None
                };
                let dir = (bank_pt.unwrap_or(beam_aim) - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                physics::fire_charged_or_laser_beam(
                    arena,
                    caster_idx,
                    card_id,
                    dir,
                    range,
                    half_width,
                    damage * ta_dmg,
                    knockback * ta_kb,
                    core_speed * ta_core,
                    StrikeMod {
                        long_range_mult,
                        chill_on_hit: chill_stacks,
                        lifesteal,
                        drain_enemy_stamina,
                        per_buffed_ally_dmg,
                        ..Default::default()
                    },
                    card_id == CardId::EstelleChargedShot,
                    step_num,
                    events,
                );
            }
            CardEffect::SpawnProjectile {
                count,
                spread_rad,
                burst_interval,
                speed,
                radius,
                lifetime,
                damage,
                knockback,
                core_speed,
                pierce_players,
                slow_on_hit,
                burn_stacks,
                chill_stacks,
                apply_shrunk_hex,
                homing_strength,
                ally_shield_on_pass,
                curve_spin,
                explode_radius,
                combust_on_hit,
            } => {
                let scaled_dmg = damage * ta_dmg;
                let scaled_kb = knockback * ta_kb;
                let scaled_core = core_speed * ta_core;
                let base_dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                let origin = caster_pos + base_dir * 32.0;
                let base_angle = base_dir.y.atan2(base_dir.x);
                if burst_interval > 0.0 && count > 1 {
                    let id = arena.alloc_id();
                    arena.projectiles.push(Projectile {
                        id,
                        card_id,
                        owner_team: side,
                        owner_slot: slot,
                        pos: origin,
                        vel: base_dir * speed,
                        radius,
                        remaining: lifetime,
                        damage: scaled_dmg,
                        knockback: scaled_kb,
                        core_speed: scaled_core,
                        pierce_players,
                        slow_on_hit,
                        spin_overcharge: false,
                        refund_stam_on_core: 0.0,
                        homing_strength,
                        ally_shield_on_pass,
                        chill_stacks,
                        apply_shrunk_hex,
                        burn_stacks,
                        curve_spin,
                        explode_radius,
                        combust_on_hit,
                        empowered_snipe: ta_empowered,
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
                    for i in 1..count {
                        let angle_offset = if i % 2 == 1 {
                            -spread_rad * 0.5
                        } else {
                            spread_rad * 0.5
                        };
                        arena.strikers[caster_idx]
                            .pending_burst_shots
                            .push(PendingBurstShot {
                                delay: i as f32 * burst_interval,
                                card_id,
                                target,
                                base_dir,
                                angle_offset,
                                speed,
                                radius,
                                lifetime,
                                damage: scaled_dmg,
                                knockback: scaled_kb,
                                core_speed: scaled_core,
                                pierce_players,
                                slow_on_hit,
                                burn_stacks,
                                chill_stacks,
                                apply_shrunk_hex,
                                homing_strength,
                                ally_shield_on_pass,
                                curve_spin,
                                explode_radius,
                                combust_on_hit,
                                lateral_offset: 0.0,
                                ignore_airborne_cancel: false,
                                seeks_marked: false,
                                assigned_mark_target: None,
                                stun_duration: 0.0,
                                stop_core_dead: false,
                            });
                    }
                } else {
                    for i in 0..count {
                        let offset = if count <= 1 {
                            0.0
                        } else {
                            (i as f32 - (count - 1) as f32 * 0.5) * (spread_rad / (count - 1) as f32)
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
                            vel: dir * speed,
                            radius,
                            remaining: lifetime,
                            damage: scaled_dmg,
                            knockback: scaled_kb,
                            core_speed: scaled_core,
                            pierce_players,
                            slow_on_hit,
                            spin_overcharge: false,
                            refund_stam_on_core: 0.0,
                            homing_strength,
                            ally_shield_on_pass,
                            chill_stacks,
                            apply_shrunk_hex,
                            burn_stacks,
                            curve_spin,
                            explode_radius,
                            combust_on_hit,
                            empowered_snipe: ta_empowered,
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
            }
            CardEffect::BlinkAndShoot {
                damage,
                knockback,
                core_speed,
                spin_overcharge,
                refund_stam_on_core,
            } => {
                let max_warp = 320.0 * mob_mult;
                let shot_dir =
                    choose_best_core_shot_dir(arena, side, slot, arena.core.pos, own_goal);
                let ideal = if target == MoveTarget::Core {
                    raw_t - shot_dir * 115.0
                } else {
                    raw_t - (raw_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0)) * 120.0
                };
                let delta = ideal - caster_pos;
                let dest = if delta.length() > max_warp {
                    caster_pos + delta.normalize() * max_warp
                } else {
                    ideal
                };
                let dest = Vec2::new(
                    dest.x.clamp(-ARENA_HALF_W + 40.0, ARENA_HALF_W - 40.0),
                    dest.y.clamp(-ARENA_HALF_H + 40.0, ARENA_HALF_H - 40.0),
                );
                arena.beams.push(BeamFlash {
                    from: caster_pos,
                    to: dest,
                    width: 18.0,
                    team: side,
                    style: BeamStyle::BlinkTrace,
                    card_id: Some(card_id),
                    remaining: 0.28,
                    max_duration: 0.28,
                });
                arena.strikers[caster_idx].pos = dest;
                let shoot_dir = (pred_t - dest).normalize_or(shot_dir);
                let id = arena.alloc_id();
                arena.projectiles.push(Projectile {
                    id,
                    card_id,
                    owner_team: side,
                    owner_slot: slot,
                    pos: dest + shoot_dir * 26.0,
                    vel: shoot_dir * 860.0,
                    radius: 15.0,
                    remaining: 0.75,
                    damage,
                    knockback,
                    core_speed,
                    pierce_players: false,
                    slow_on_hit: false,
                    spin_overcharge,
                    refund_stam_on_core,
                    homing_strength: 0.0,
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
                    split_wall_ids: Vec::new(),
                    buffed_allies: Vec::new(),
                    hit_enemies: Vec::new(),
                });
            }
            CardEffect::LeapSlam {
                radius,
                damage,
                knockback,
                core_speed,
                spawn_creation,
                burn_aoe,
                ignite_core,
            } => {
                let max_leap = 320.0 * mob_mult;
                let aim_target = if target == MoveTarget::Core && !is_lab_call {
                    let shot_dir =
                        choose_best_core_shot_dir(arena, side, slot, pred_t, own_goal);
                    pred_t - shot_dir * (radius * 0.45)
                } else {
                    pred_t
                };
                let delta = aim_target - caster_pos;
                let dest = if delta.length() > max_leap {
                    caster_pos + delta.normalize() * max_leap
                } else {
                    aim_target
                };
                let dest = Vec2::new(
                    dest.x.clamp(-ARENA_HALF_W + 45.0, ARENA_HALF_W - 45.0),
                    dest.y.clamp(-ARENA_HALF_H + 45.0, ARENA_HALF_H - 45.0),
                );
                let leap_dist = caster_pos.distance(dest);
                let duration = (leap_dist / 960.0).clamp(0.20, 0.30);
                let apex_height =
                    if matches!(card_id, CardId::JulietteSlamDown | CardId::XVendettaDriver) {
                        126.0
                    } else {
                        108.0
                    };
                if leap_dist > 4.0 {
                    arena.strikers[caster_idx].facing = (dest - caster_pos).normalize();
                }
                arena.strikers[caster_idx].vel = Vec2::ZERO;
                arena.strikers[caster_idx].active_leap = Some(LeapMotion {
                    card_id,
                    start_pos: caster_pos,
                    end_pos: dest,
                    elapsed: 0.0,
                    duration,
                    apex_height,
                    radius,
                    damage,
                    knockback,
                    core_speed,
                    spawn_creation,
                    burn_aoe,
                    ignite_core,
                    slam_on_land: true,
                    swap_stance_on_land: def.tags.contains(&MoveTag::WeightShift),
                    track_target: if target != MoveTarget::None && target != MoveTarget::Core {
                        Some(target)
                    } else {
                        None
                    },
                });
            }
            CardEffect::GainRollMomentum { stacks, duration } => {
                arena.strikers[caster_idx].add_roll_momentum(stacks, duration);
            }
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
            CardEffect::AmplifyTeamBuffs {
                extra_duration,
                team_guard,
                self_supercharge_if_two,
            } => {
                let mut buffed_allies = 0usize;
                for r in RoleSlot::ALL {
                    let s = arena.striker_mut(side, r);
                    if s.is_ko() {
                        continue;
                    }
                    let mut had_buff = false;
                    for st in &mut s.statuses {
                        if matches!(
                            st.kind,
                            StatusKind::WildfireAura
                                | StatusKind::Supercharged
                                | StatusKind::Empowered
                                | StatusKind::CoreDynamo
                                | StatusKind::Haste
                                | StatusKind::Shielded
                                | StatusKind::Unstoppable
                        ) {
                            st.remaining = (st.remaining + extra_duration).min(10.0);
                            had_buff = true;
                        }
                    }
                    if had_buff {
                        buffed_allies += 1;
                    }
                    if team_guard > 0.0 {
                        s.add_guard(team_guard);
                    }
                }
                if self_supercharge_if_two && buffed_allies >= 2 {
                    arena.strikers[caster_idx].add_status(StatusKind::Supercharged, 4.0, 1.0);
                }
            }
            CardEffect::ManipulateCore {
                redirect_to_goal,
                min_speed,
                curve_spin,
                accel_duration,
                overcharge,
            } => {
                let core_pos = arena.core.pos;
                let shot_dir = choose_best_core_shot_dir(arena, side, slot, core_pos, own_goal);
                if redirect_to_goal {
                    let speed = arena.core.vel.length().max(min_speed);
                    arena.core.vel = shot_dir * speed;
                } else if min_speed > 0.0 {
                    let cur_dir = if arena.core.vel.length_squared() > 4.0 {
                        arena.core.vel.normalize()
                    } else {
                        shot_dir
                    };
                    arena.core.vel = cur_dir * arena.core.vel.length().max(min_speed);
                }
                if curve_spin.abs() > 0.01 {
                    let sign = if core_pos.y >= 0.0 { -1.0 } else { 1.0 };
                    arena.core.curve_spin += curve_spin.abs() * sign;
                }
                if accel_duration > 0.0 {
                    arena.core.accel_timer = arena.core.accel_timer.max(accel_duration);
                }
                if overcharge {
                    arena.core.flame_charge_timer = arena.core.flame_charge_timer.max(3.5);
                }
                arena.core.record_touch(side, slot, true);
            }
            CardEffect::SelfSacrificeStaggerPct(pct) => {
                let max_stag = arena.strikers[caster_idx].derived().max_stagger;
                let s = &mut arena.strikers[caster_idx];
                s.stagger = (s.stagger - max_stag * pct).max(40.0);
            }
            CardEffect::StepBackFromEnemies(dist) => {
                let threat_pos = arena
                    .strikers
                    .iter()
                    .filter(|e| e.team != side && !e.is_ko())
                    .min_by(|a, b| {
                        a.pos
                            .distance_squared(caster_pos)
                            .partial_cmp(&b.pos.distance_squared(caster_pos))
                            .unwrap()
                    })
                    .map(|e| e.pos)
                    .unwrap_or(caster_pos + Vec2::new(fwd * 100.0, 0.0));
                let away = (caster_pos - threat_pos).normalize_or(Vec2::new(-fwd, 0.0));
                let dest = caster_pos + away * (dist * mob_mult);
                let dest = Vec2::new(
                    dest.x.clamp(-ARENA_HALF_W + 40.0, ARENA_HALF_W - 40.0),
                    dest.y.clamp(-ARENA_HALF_H + 40.0, ARENA_HALF_H - 40.0),
                );
                arena.strikers[caster_idx].facing =
                    (threat_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                arena.strikers[caster_idx].vel = Vec2::ZERO;
                arena.strikers[caster_idx].active_leap = Some(LeapMotion {
                    card_id,
                    start_pos: caster_pos,
                    end_pos: dest,
                    elapsed: 0.0,
                    duration: 0.18,
                    apex_height: 20.0,
                    radius: 0.0,
                    damage: 0.0,
                    knockback: 0.0,
                    core_speed: 0.0,
                    spawn_creation: false,
                    burn_aoe: 0.0,
                    ignite_core: false,
                    slam_on_land: false,
                    swap_stance_on_land: false,
                    track_target: None,
                });
            }
            CardEffect::SpawnFireRing {
                radius,
                thickness,
                duration,
                slam_damage,
                slam_knockback,
                burn_on_cross,
            } => {
                physics::execute_melee_with_mod(
                    arena,
                    caster_idx,
                    cast_dir,
                    radius * 0.72,
                    radius * 0.72,
                    slam_damage,
                    slam_knockback,
                    820.0,
                    true,
                    StrikeMod {
                        burn_on_hit: 1.0,
                        ..Default::default()
                    },
                    step_num,
                    events,
                );
                let ring_id = arena.alloc_id();
                arena.fire_rings.push(crate::arena::FireRingZone {
                    id: ring_id,
                    owner_team: side,
                    owner_slot: slot,
                    center: caster_pos,
                    radius,
                    thickness,
                    remaining: duration,
                    max_duration: duration,
                    burn_on_cross,
                    hit_cooldowns: Vec::new(),
                });
                arena.beams.push(BeamFlash {
                    from: caster_pos,
                    to: caster_pos,
                    width: radius * 2.0,
                    team: side,
                    style: BeamStyle::ShockRing,
                    card_id: Some(card_id),
                    remaining: 0.28,
                    max_duration: 0.28,
                });
            }
            CardEffect::TempoFlurry {
                flurry_range,
                flurry_half_width,
                flurry_hits,
                flurry_damage,
                flurry_knockback,
                kick_radius,
                kick_damage,
                kick_knockback,
                core_speed,
            } => {
                let dir = (pred_t - caster_pos).normalize_or(cast_dir);
                let flurry_hit = physics::execute_melee_with_mod(
                    arena,
                    caster_idx,
                    dir,
                    flurry_range,
                    flurry_half_width,
                    flurry_damage,
                    flurry_knockback,
                    core_speed * 0.88,
                    false,
                    StrikeMod {
                        hits: flurry_hits,
                        ..Default::default()
                    },
                    step_num,
                    events,
                );
                if flurry_hit {
                    arena.strikers[caster_idx].add_tempo(1);
                }
                arena.beams.push(BeamFlash {
                    from: caster_pos,
                    to: caster_pos + dir * flurry_range,
                    width: flurry_half_width,
                    team: side,
                    style: BeamStyle::MeleeSlash,
                    card_id: Some(card_id),
                    remaining: 0.28,
                    max_duration: 0.28,
                });
                let roundhouse_hit = physics::execute_melee_with_mod(
                    arena,
                    caster_idx,
                    dir,
                    kick_radius,
                    kick_radius,
                    kick_damage,
                    kick_knockback,
                    core_speed,
                    true,
                    StrikeMod::default(),
                    step_num,
                    events,
                );
                if roundhouse_hit {
                    arena.strikers[caster_idx].add_tempo(1);
                }
                arena.beams.push(BeamFlash {
                    from: caster_pos,
                    to: caster_pos,
                    width: kick_radius * 2.0,
                    team: side,
                    style: BeamStyle::ShockRing,
                    card_id: Some(card_id),
                    remaining: 0.32,
                    max_duration: 0.32,
                });
            }
            CardEffect::JudoGrapple {
                range,
                throw_damage,
                throw_knockback,
                hold_damage,
                hold_duration,
            } => {
                arena.strikers[caster_idx].ensure_weight_stance();
                let in_offense = arena.strikers[caster_idx].has_status(StatusKind::OffenseStance);
                let grab_idx = match target {
                    MoveTarget::Striker { team, slot: ts } if team != side => arena
                        .striker_index(team, ts)
                        .filter(|&ei| {
                            let st = &arena.strikers[ei];
                            !st.is_ko()
                                && st.pos.distance(caster_pos)
                                    <= range + st.derived().radius + 22.0
                        }),
                    _ => None,
                }
                .or_else(|| {
                    (0..arena.strikers.len())
                        .filter(|&ei| {
                            let st = &arena.strikers[ei];
                            st.team != side
                                && !st.is_ko()
                                && st.pos.distance(caster_pos)
                                    <= range + st.derived().radius + 22.0
                        })
                        .min_by(|&a, &b| {
                            arena.strikers[a]
                                .pos
                                .distance_squared(caster_pos)
                                .partial_cmp(&arena.strikers[b].pos.distance_squared(caster_pos))
                                .unwrap_or(std::cmp::Ordering::Equal)
                        })
                });
                let grapple_to = if let Some(ei) = grab_idx {
                    let e_rad = arena.strikers[ei].derived().radius;
                    let c_rad = derived.radius;
                    if in_offense {
                        let throw_dir = if let Some(aim) = aim_override {
                            (aim - caster_pos).normalize_or(cast_dir)
                        } else {
                            let (wall_dir, _) = nearest_ko_wall_dir(arena.strikers[ei].pos);
                            wall_dir
                        };
                        let toss_origin = caster_pos + throw_dir * (c_rad + e_rad + 10.0);
                        arena.strikers[ei].pos = Vec2::new(
                            toss_origin.x.clamp(-ARENA_HALF_W + e_rad, ARENA_HALF_W - e_rad),
                            toss_origin.y.clamp(-ARENA_HALF_H + e_rad, ARENA_HALF_H - e_rad),
                        );
                        arena.strikers[caster_idx].facing = throw_dir;
                        physics::apply_hit_to_striker(
                            arena,
                            ei,
                            Some((side, slot)),
                            throw_damage,
                            throw_knockback,
                            throw_dir,
                            false,
                            step_num,
                            events,
                        );
                    } else {
                        let hold_dir = (arena.strikers[ei].pos - caster_pos).normalize_or(cast_dir);
                        let clinch_pos = caster_pos + hold_dir * (c_rad + e_rad + 4.0);
                        arena.strikers[ei].pos = Vec2::new(
                            clinch_pos.x.clamp(-ARENA_HALF_W + e_rad, ARENA_HALF_W - e_rad),
                            clinch_pos.y.clamp(-ARENA_HALF_H + e_rad, ARENA_HALF_H - e_rad),
                        );
                        arena.strikers[ei].vel = Vec2::ZERO;
                        arena.strikers[ei].knockback_vel = Vec2::ZERO;
                        if physics::apply_hit_to_striker(
                            arena,
                            ei,
                            Some((side, slot)),
                            hold_damage,
                            0.0,
                            hold_dir,
                            false,
                            step_num,
                            events,
                        ) {
                            arena.strikers[ei].add_status(
                                StatusKind::Grappled,
                                hold_duration,
                                1.0,
                            );
                            arena.strikers[ei].interrupt_armed_moves();
                            let pinned_name = arena.strikers[ei].name.clone();
                            let pinned_pos = arena.strikers[ei].pos;
                            events.push(SimEvent {
                                step: step_num,
                                message: format!("{} is GRAPPLED!", pinned_name),
                                world_pos: Some(pinned_pos),
                                tag: EventTag::Info,
                            });
                            arena.strikers[caster_idx].add_guard(60.0);
                        }
                    }
                    arena.strikers[ei].pos
                } else {
                    caster_pos + cast_dir * range
                };
                arena.beams.push(BeamFlash {
                    from: caster_pos,
                    to: grapple_to,
                    width: 46.0,
                    team: side,
                    style: BeamStyle::MeleeSlash,
                    card_id: Some(card_id),
                    remaining: 0.28,
                    max_duration: 0.28,
                });
                let entered = arena.strikers[caster_idx].swap_weight_stance();
                events.push(SimEvent {
                    step: step_num,
                    message: if entered == StatusKind::OffenseStance {
                        "STANCE: OFFENSE".to_string()
                    } else {
                        "STANCE: DEFENSE".to_string()
                    },
                    world_pos: Some(caster_pos),
                    tag: EventTag::StanceSwitched {
                        team: side,
                        slot,
                        offense: entered == StatusKind::OffenseStance,
                    },
                });
            }
            CardEffect::StartBlazingTrail {
                duration,
                haste_potency,
                trail_radius,
                segment_lifetime,
                burn_stacks,
            } => {
                let s = &mut arena.strikers[caster_idx];
                s.add_status(StatusKind::Haste, duration, haste_potency);
                s.blazing_trail_remaining = duration;
                s.blazing_trail_radius = trail_radius;
                s.blazing_trail_seg_life = segment_lifetime;
                s.blazing_trail_burn = burn_stacks;
                s.last_trail_pos = caster_pos;
                let pid = arena.alloc_id();
                arena.fire_trails.push(FireTrailPatch {
                    id: pid,
                    owner_team: side,
                    owner_slot: slot,
                    pos: caster_pos,
                    radius: trail_radius,
                    remaining: segment_lifetime,
                    max_duration: segment_lifetime,
                    burn_stacks,
                });
            }
            CardEffect::SpawnIgnitionZone {
                max_cast_range,
                radius,
                fuse_delay,
                active_duration,
                damage,
                knockback,
                core_speed,
                burn_stacks,
            } => {
                let delta = pred_t - caster_pos;
                let raw_zone = if delta.length() > max_cast_range {
                    caster_pos + delta.normalize_or(Vec2::new(fwd, 0.0)) * max_cast_range
                } else {
                    pred_t
                };
                let center = Vec2::new(
                    raw_zone
                        .x
                        .clamp(-ARENA_HALF_W + 60.0, ARENA_HALF_W - 60.0),
                    raw_zone
                        .y
                        .clamp(-ARENA_HALF_H + 60.0, ARENA_HALF_H - 60.0),
                );
                let zid = arena.alloc_id();
                arena.ignition_zones.push(IgnitionZone {
                    id: zid,
                    owner_team: side,
                    owner_slot: slot,
                    center,
                    cast_dir: (center - caster_pos).normalize_or(Vec2::new(fwd, 0.0)),
                    radius,
                    fuse_remaining: fuse_delay,
                    fuse_duration: fuse_delay,
                    linger_remaining: active_duration,
                    linger_duration: active_duration,
                    ignited: false,
                    damage,
                    knockback,
                    core_speed,
                    burn_stacks,
                    hit_enemies: Vec::new(),
                });
            }
            CardEffect::SpawnFireWall {
                forward_offset,
                half_length,
                thickness,
                duration,
            } => {
                let normal = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                let tangent = Vec2::new(-normal.y, normal.x);
                let center = Vec2::new(
                    (caster_pos.x + normal.x * forward_offset)
                        .clamp(-ARENA_HALF_W + 36.0, ARENA_HALF_W - 36.0),
                    (caster_pos.y + normal.y * forward_offset)
                        .clamp(-ARENA_HALF_H + 36.0, ARENA_HALF_H - 36.0),
                );
                let id = arena.alloc_id();
                arena.fire_walls.push(FireWallLine {
                    id,
                    owner_team: side,
                    owner_slot: slot,
                    center,
                    normal,
                    p0: center - tangent * half_length,
                    p1: center + tangent * half_length,
                    thickness,
                    remaining: duration,
                    max_duration: duration,
                });
            }
            CardEffect::AerialSalvo {
                leap_duration,
                apex_height,
                bolt_speed,
                bolt_radius,
                bolt_lifetime,
                bolt_damage,
                bolt_knockback,
                core_speed,
            } => {
                let base_dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                arena.strikers[caster_idx].add_status(
                    StatusKind::Untargetable,
                    leap_duration,
                    1.0,
                );
                arena.strikers[caster_idx].active_leap = Some(LeapMotion {
                    card_id,
                    start_pos: caster_pos,
                    end_pos: caster_pos,
                    elapsed: 0.0,
                    duration: leap_duration,
                    apex_height,
                    radius: 0.0,
                    damage: 0.0,
                    knockback: 0.0,
                    core_speed: 0.0,
                    spawn_creation: false,
                    burn_aoe: 0.0,
                    ignite_core: false,
                    slam_on_land: false,
                    swap_stance_on_land: false,
                    track_target: None,
                });
                let lat = crate::cards::aerial_salvo_lateral_offset(
                    arena.strikers[caster_idx].derived().radius,
                    bolt_radius,
                );
                for (delay, lateral_offset) in [
                    (leap_duration * 0.36, lat),
                    (leap_duration * 0.50, -lat),
                ] {
                    arena.strikers[caster_idx]
                        .pending_burst_shots
                        .push(PendingBurstShot {
                            delay,
                            card_id,
                            target,
                            base_dir,
                            angle_offset: 0.0,
                            speed: bolt_speed,
                            radius: bolt_radius,
                            lifetime: bolt_lifetime,
                            damage: bolt_damage,
                            knockback: bolt_knockback,
                            core_speed,
                            pierce_players: false,
                            slow_on_hit: false,
                            burn_stacks: 0.0,
                            chill_stacks: 0.0,
                            apply_shrunk_hex: false,
                            homing_strength: 0.0,
                            ally_shield_on_pass: 0.0,
                            curve_spin: 0.0,
                            explode_radius: 0.0,
                            combust_on_hit: false,
                            lateral_offset,
                            ignore_airborne_cancel: true,
                            seeks_marked: false,
                            assigned_mark_target: None,
                            stun_duration: 0.0,
                            stop_core_dead: false,
                        });
                }
            }
            CardEffect::ShoutAllyPressure {
                radius,
                stacks,
                duration,
            } => {
                if card_id != CardId::KaiGetOff {
                    arena.beams.push(BeamFlash {
                        from: caster_pos,
                        to: caster_pos,
                        width: radius * 2.0,
                        team: side,
                        style: BeamStyle::ShockRing,
                        card_id: Some(card_id),
                        remaining: 0.24,
                        max_duration: 0.24,
                    });
                }
                let suppress_ally_pressure =
                    arena.strikers[caster_idx].has_status(StatusKind::KingsPlan);
                if !suppress_ally_pressure {
                    for ai_idx in 0..arena.strikers.len() {
                        if ai_idx == caster_idx
                            || arena.strikers[ai_idx].team != side
                            || arena.strikers[ai_idx].is_ko()
                            || arena.strikers[ai_idx].has_status(StatusKind::Breakdown)
                        {
                            continue;
                        }
                        let a_rad = arena.strikers[ai_idx].derived().radius;
                        if arena.strikers[ai_idx].pos.distance(caster_pos) <= radius + a_rad {
                            let ally_name = arena.strikers[ai_idx].name.clone();
                            let ally_slot = arena.strikers[ai_idx].role;
                            let ally_pos = arena.strikers[ai_idx].pos;
                            if arena.strikers[ai_idx].add_performance_pressure(stacks, duration) {
                                events.push(SimEvent {
                                    step: step_num,
                                    message: format!("{} CRACKED UNDER PRESSURE!", ally_name),
                                    world_pos: Some(ally_pos),
                                    tag: EventTag::PressureBreakdown {
                                        team: side,
                                        slot: ally_slot,
                                    },
                                });
                            }
                        }
                    }
                }
            }
            CardEffect::ActivateKingsPlan {
                duration,
                self_pressure_stacks,
            } => {
                arena.strikers[caster_idx]
                    .statuses
                    .retain(|st| st.kind != StatusKind::Breakdown);
                arena.strikers[caster_idx].add_status(StatusKind::KingsPlan, duration, 1.0);
                let _ = arena.strikers[caster_idx]
                    .add_performance_pressure(self_pressure_stacks, duration);
                arena.beams.push(BeamFlash {
                    from: caster_pos,
                    to: caster_pos,
                    width: 220.0,
                    team: side,
                    style: BeamStyle::ShockRing,
                    card_id: Some(card_id),
                    remaining: 0.24,
                    max_duration: 0.24,
                });
                events.push(SimEvent {
                    step: step_num,
                    message: "KING'S PLAN!".to_string(),
                    world_pos: Some(caster_pos),
                    tag: EventTag::KingsPlanActivated { team: side, slot },
                });
            }
            CardEffect::WarpChargedShot {
                warp_range,
                beam_range,
                beam_half_width,
                damage,
                knockback,
                core_speed,
                aim_windup,
            } => {
                let max_warp = warp_range * mob_mult;
                let nearest_threat = arena
                    .strikers
                    .iter()
                    .filter(|e| e.team != side && !e.is_ko() && !e.is_untargetable())
                    .map(|e| (e.pos, e.pos.distance(caster_pos)))
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                let desired_dest = if is_lab_call {
                    let delta = pred_t - caster_pos;
                    if delta.length() > 24.0 {
                        caster_pos + delta.normalize() * (max_warp * 0.78).min(delta.length() * 0.65)
                    } else {
                        caster_pos + Vec2::new(fwd * max_warp * 0.75, 0.0)
                    }
                } else if let Some((t_pos, _)) = nearest_threat.filter(|(_, d)| *d < 175.0) {
                    let away = (caster_pos - t_pos).normalize_or(Vec2::new(-fwd, 0.0));
                    caster_pos + (away * 0.75 + Vec2::new(-fwd * 0.25, 0.0)).normalize_or(away) * max_warp
                } else {
                    let to_t = (raw_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                    let flank_y = if caster_pos.y >= 0.0 { -1.0 } else { 1.0 };
                    let ideal = if raw_t.distance(caster_pos) < 340.0 {
                        caster_pos + Vec2::new(-to_t.x * 0.45, flank_y * 0.88).normalize() * (max_warp * 0.85)
                    } else {
                        caster_pos + (to_t * 0.72 + Vec2::new(0.0, flank_y * 0.68)).normalize() * (max_warp * 0.85)
                    };
                    let delta = ideal - caster_pos;
                    if delta.length() > max_warp {
                        caster_pos + delta.normalize() * max_warp
                    } else {
                        ideal
                    }
                };
                let dest = Vec2::new(
                    desired_dest.x.clamp(-ARENA_HALF_W + 44.0, ARENA_HALF_W - 44.0),
                    desired_dest.y.clamp(-ARENA_HALF_H + 44.0, ARENA_HALF_H - 44.0),
                );
                arena.beams.push(BeamFlash {
                    from: caster_pos,
                    to: dest,
                    width: 22.0,
                    team: side,
                    style: BeamStyle::BlinkTrace,
                    card_id: Some(card_id),
                    remaining: 0.28,
                    max_duration: 0.28,
                });
                arena.strikers[caster_idx].pos = dest;
                let bank_pt = if !is_lab_call {
                    find_prism_bank_aim(arena, side, dest, pred_t)
                } else {
                    None
                };
                let shoot_dir = (bank_pt.unwrap_or(pred_t) - dest).normalize_or(Vec2::new(fwd, 0.0));
                arena.strikers[caster_idx].facing = shoot_dir;
                arena.strikers[caster_idx].pending_landing_shot = Some(PendingLandingShot {
                    remaining_aim: aim_windup,
                    total_aim: aim_windup,
                    target,
                    aim_dir: shoot_dir,
                    range: beam_range,
                    half_width: beam_half_width,
                    damage,
                    knockback,
                    core_speed,
                    take_aim_charge: active_take_aim,
                });
            }
            CardEffect::SpawnReflectionPrism {
                max_cast_range,
                radius,
                duration,
            } => {
                let raw_dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                let dest_raw = if pred_t.distance(caster_pos) <= max_cast_range && pred_t.distance(caster_pos) >= 95.0 {
                    if is_lab_call {
                        pred_t
                    } else {
                        caster_pos.lerp(pred_t, 0.45)
                    }
                } else {
                    caster_pos + raw_dir * (max_cast_range * 0.58)
                };
                let dest = Vec2::new(
                    dest_raw.x.clamp(-ARENA_HALF_W + 70.0, ARENA_HALF_W - 70.0),
                    dest_raw.y.clamp(-ARENA_HALF_H + 65.0, ARENA_HALF_H - 65.0),
                );
                let u_in = (dest - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                let goal_pt = Vec2::new(fwd * (ARENA_HALF_W - 60.0), 0.0);
                let mut u_out = if !is_lab_call && raw_t.distance(dest) > 75.0 {
                    (raw_t - dest).normalize_or((goal_pt - dest).normalize_or(u_in))
                } else {
                    (goal_pt - dest).normalize_or(u_in)
                };
                if u_in.dot(u_out) > 0.92 {
                    let sign = if dest.y >= 0.0 { -1.0 } else { 1.0 };
                    let ang = u_in.y.atan2(u_in.x) + sign * 0.66;
                    u_out = Vec2::new(ang.cos(), ang.sin());
                }
                let facet_normal = (u_out - u_in).normalize_or(Vec2::new(-u_in.y, u_in.x));
                let friendly_prisms: Vec<u32> = arena
                    .reflection_prisms
                    .iter()
                    .filter(|p| p.owner_team == side)
                    .map(|p| p.id)
                    .collect();
                if friendly_prisms.len() >= 2 {
                    let drop_id = friendly_prisms[0];
                    arena.reflection_prisms.retain(|p| p.id != drop_id);
                }
                let pid = arena.alloc_id();
                arena.reflection_prisms.push(ReflectionPrism {
                    id: pid,
                    owner_team: side,
                    owner_slot: slot,
                    pos: dest,
                    facet_normal,
                    out_dir: u_out,
                    radius,
                    remaining: duration,
                    max_duration: duration,
                });
                arena.beams.push(BeamFlash {
                    from: dest,
                    to: dest,
                    width: radius * 2.2,
                    team: side,
                    style: BeamStyle::ShockRing,
                    card_id: Some(card_id),
                    remaining: 0.24,
                    max_duration: 0.24,
                });
            }
            CardEffect::SpawnStealthMine {
                max_cast_range,
                trigger_radius,
                blast_radius,
                stealth_fade_secs,
                duration,
                damage,
                knockback,
                core_speed,
            } => {
                let dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                let raw_dist = caster_pos.distance(pred_t);
                let dest_raw = if raw_dist <= max_cast_range {
                    pred_t
                } else {
                    caster_pos + dir * max_cast_range
                };
                let dest = Vec2::new(
                    dest_raw.x.clamp(-ARENA_HALF_W + 48.0, ARENA_HALF_W - 48.0),
                    dest_raw.y.clamp(-ARENA_HALF_H + 48.0, ARENA_HALF_H - 48.0),
                );
                let friendly_mines: Vec<u32> = arena
                    .stealth_mines
                    .iter()
                    .filter(|m| m.owner_team == side)
                    .map(|m| m.id)
                    .collect();
                if friendly_mines.len() >= 3 {
                    let drop_id = friendly_mines[0];
                    arena.stealth_mines.retain(|m| m.id != drop_id);
                }
                let mid = arena.alloc_id();
                arena.stealth_mines.push(StealthMine {
                    id: mid,
                    owner_team: side,
                    owner_slot: slot,
                    pos: dest,
                    trigger_radius,
                    blast_radius,
                    damage,
                    knockback,
                    core_speed,
                    elapsed: 0.0,
                    stealth_fade_secs,
                    remaining: duration,
                });
                arena.beams.push(BeamFlash {
                    from: dest,
                    to: dest,
                    width: trigger_radius * 2.0,
                    team: side,
                    style: BeamStyle::ShockRing,
                    card_id: Some(card_id),
                    remaining: 0.22,
                    max_duration: 0.22,
                });
            }
            CardEffect::IceDualWarp {
                warp_range,
                aoe_radius,
                damage,
                knockback,
                core_speed,
                chill_stacks,
            } => {
                let face_dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                physics::execute_melee_with_mod(
                    arena,
                    caster_idx,
                    face_dir,
                    aoe_radius,
                    aoe_radius,
                    damage,
                    knockback,
                    core_speed,
                    true,
                    StrikeMod {
                        chill_on_hit: chill_stacks,
                        ..Default::default()
                    },
                    step_num,
                    events,
                );
                arena.beams.push(BeamFlash {
                    from: caster_pos,
                    to: caster_pos,
                    width: aoe_radius * 2.0,
                    team: side,
                    style: BeamStyle::ShockRing,
                    card_id: Some(card_id),
                    remaining: 0.26,
                    max_duration: 0.26,
                });

                let max_warp = warp_range * mob_mult;
                let ideal = if target == MoveTarget::Core {
                    let shot_dir =
                        choose_best_core_shot_dir(arena, side, slot, arena.core.pos, own_goal);
                    raw_t - shot_dir * 85.0
                } else {
                    raw_t
                };
                let delta = ideal - caster_pos;
                let dest_raw = if delta.length() > max_warp {
                    caster_pos + delta.normalize_or(face_dir) * max_warp
                } else {
                    ideal
                };
                let dest = Vec2::new(
                    dest_raw.x.clamp(-ARENA_HALF_W + 44.0, ARENA_HALF_W - 44.0),
                    dest_raw.y.clamp(-ARENA_HALF_H + 44.0, ARENA_HALF_H - 44.0),
                );
                arena.beams.push(BeamFlash {
                    from: caster_pos,
                    to: dest,
                    width: 22.0,
                    team: side,
                    style: BeamStyle::BlinkTrace,
                    card_id: Some(card_id),
                    remaining: 0.26,
                    max_duration: 0.26,
                });
                arena.strikers[caster_idx].pos = dest;
                let land_dir = (dest - caster_pos).normalize_or(face_dir);
                physics::execute_melee_with_mod(
                    arena,
                    caster_idx,
                    land_dir,
                    aoe_radius,
                    aoe_radius,
                    damage,
                    knockback,
                    core_speed,
                    true,
                    StrikeMod {
                        chill_on_hit: chill_stacks,
                        ..Default::default()
                    },
                    step_num,
                    events,
                );
                arena.beams.push(BeamFlash {
                    from: dest,
                    to: dest,
                    width: aoe_radius * 2.0,
                    team: side,
                    style: BeamStyle::ShockRing,
                    card_id: Some(card_id),
                    remaining: 0.28,
                    max_duration: 0.28,
                });
            }
            CardEffect::FanOfIceVolley {
                waves,
                shards_per_wave,
                wave_interval,
                spread_rad,
                speed,
                radius,
                lifetime,
                damage,
                knockback,
                core_speed,
                chill_stacks,
            } => {
                let base_dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                let origin = caster_pos + base_dir * 32.0;
                let base_angle = base_dir.y.atan2(base_dir.x);
                let n = shards_per_wave.max(1);
                for w in 0..waves.max(1) {
                    for k in 0..n {
                        let offset = if n == 1 {
                            0.0
                        } else {
                            (k as f32 - (n - 1) as f32 * 0.5) * (spread_rad / (n - 1) as f32)
                        };
                        if w == 0 {
                            let ang = base_angle + offset;
                            let dir = Vec2::new(ang.cos(), ang.sin());
                            let id = arena.alloc_id();
                            arena.projectiles.push(Projectile {
                                id,
                                card_id,
                                owner_team: side,
                                owner_slot: slot,
                                pos: origin,
                                vel: dir * speed,
                                radius,
                                remaining: lifetime,
                                damage,
                                knockback,
                                core_speed,
                                pierce_players: false,
                                slow_on_hit: false,
                                spin_overcharge: false,
                                refund_stam_on_core: 0.0,
                                homing_strength: 0.0,
                                ally_shield_on_pass: 0.0,
                                chill_stacks,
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
                        } else {
                            arena.strikers[caster_idx]
                                .pending_burst_shots
                                .push(PendingBurstShot {
                                    delay: w as f32 * wave_interval,
                                    card_id,
                                    target,
                                    base_dir,
                                    angle_offset: offset,
                                    speed,
                                    radius,
                                    lifetime,
                                    damage,
                                    knockback,
                                    core_speed,
                                    pierce_players: false,
                                    slow_on_hit: false,
                                    burn_stacks: 0.0,
                                    chill_stacks,
                                    apply_shrunk_hex: false,
                                    homing_strength: 0.0,
                                    ally_shield_on_pass: 0.0,
                                    curve_spin: 0.0,
                                    explode_radius: 0.0,
                                    combust_on_hit: false,
                                    lateral_offset: 0.0,
                                    ignore_airborne_cancel: false,
                                    seeks_marked: false,
                                    assigned_mark_target: None,
                                    stun_duration: 0.0,
                                    stop_core_dead: false,
                                });
                        }
                    }
                }
            }
            CardEffect::FrostLanceStab {
                range,
                half_width,
                damage,
                knockback,
                frozen_knockback,
                core_speed,
            } => {
                let dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                physics::execute_frost_lance_stab(
                    arena,
                    caster_idx,
                    card_id,
                    dir,
                    range,
                    half_width,
                    damage,
                    knockback,
                    frozen_knockback,
                    core_speed,
                    step_num,
                    events,
                );
            }
            CardEffect::MarkingShot {
                speed,
                radius,
                lifetime,
                damage,
                knockback,
                core_speed,
                mark_duration,
            } => {
                let dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                let id = arena.alloc_id();
                arena.projectiles.push(Projectile {
                    id,
                    card_id,
                    owner_team: side,
                    owner_slot: slot,
                    pos: caster_pos + dir * 32.0,
                    vel: dir * speed,
                    radius,
                    remaining: lifetime,
                    damage,
                    knockback,
                    core_speed,
                    pierce_players: false,
                    slow_on_hit: false,
                    spin_overcharge: false,
                    refund_stam_on_core: 0.0,
                    homing_strength: 0.0,
                    ally_shield_on_pass: 0.0,
                    chill_stacks: 0.0,
                    apply_shrunk_hex: false,
                    burn_stacks: 0.0,
                    curve_spin: 0.0,
                    explode_radius: 0.0,
                    combust_on_hit: false,
                    empowered_snipe: false,
                    apply_mark_duration: mark_duration,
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
            CardEffect::MarkSeekingBolts {
                count,
                burst_interval,
                speed,
                radius,
                lifetime,
                damage,
                knockback,
                core_speed,
                stun_duration,
                stop_core_dead,
            } => {
                let marked = arena.marked_targets_for(side, caster_pos);
                let base_dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                let first_mt = marked.first().copied();
                let first_dir = if let Some((_, mt_pos)) = first_mt {
                    (mt_pos - caster_pos).normalize_or(base_dir)
                } else {
                    base_dir
                };
                arena.strikers[caster_idx].facing = first_dir;
                let id = arena.alloc_id();
                arena.projectiles.push(Projectile {
                    id,
                    card_id,
                    owner_team: side,
                    owner_slot: slot,
                    pos: caster_pos + first_dir * 30.0,
                    vel: first_dir * speed,
                    radius,
                    remaining: lifetime,
                    damage,
                    knockback,
                    core_speed,
                    pierce_players: false,
                    slow_on_hit: false,
                    spin_overcharge: false,
                    refund_stam_on_core: 0.0,
                    homing_strength: 11.0,
                    ally_shield_on_pass: 0.0,
                    chill_stacks: 0.0,
                    apply_shrunk_hex: false,
                    burn_stacks: 0.0,
                    curve_spin: 0.0,
                    explode_radius: 0.0,
                    combust_on_hit: false,
                    empowered_snipe: false,
                    apply_mark_duration: 0.0,
                    seeks_marked: true,
                    assigned_mark_target: first_mt.map(|(mt, _)| mt),
                    stun_duration,
                    stop_core_dead,
                    pierce_core: false,
                    hit_core: false,
                    split_wall_ids: Vec::new(),
                    buffed_allies: Vec::new(),
                    hit_enemies: Vec::new(),
                });
                for i in 1..count {
                    let assigned_mt = (!marked.is_empty()).then(|| marked[i as usize % marked.len()].0);
                    arena.strikers[caster_idx]
                        .pending_burst_shots
                        .push(PendingBurstShot {
                            delay: i as f32 * burst_interval.max(0.06),
                            card_id,
                            target,
                            base_dir,
                            angle_offset: 0.0,
                            speed,
                            radius,
                            lifetime,
                            damage,
                            knockback,
                            core_speed,
                            pierce_players: false,
                            slow_on_hit: false,
                            burn_stacks: 0.0,
                            chill_stacks: 0.0,
                            apply_shrunk_hex: false,
                            homing_strength: 11.0,
                            ally_shield_on_pass: 0.0,
                            curve_spin: 0.0,
                            explode_radius: 0.0,
                            combust_on_hit: false,
                            lateral_offset: 0.0,
                            ignore_airborne_cancel: false,
                            seeks_marked: true,
                            assigned_mark_target: assigned_mt,
                            stun_duration,
                            stop_core_dead,
                        });
                }
            }
            CardEffect::TrueShotVolley {
                speed,
                radius,
                lifetime,
                damage,
                knockback,
                core_speed,
            } => {
                let marked = arena.marked_targets_for(side, caster_pos);
                let base_dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                if marked.is_empty() {
                    let id = arena.alloc_id();
                    arena.projectiles.push(Projectile {
                        id,
                        card_id,
                        owner_team: side,
                        owner_slot: slot,
                        pos: caster_pos + base_dir * 34.0,
                        vel: base_dir * speed,
                        radius,
                        remaining: lifetime,
                        damage,
                        knockback,
                        core_speed,
                        pierce_players: true,
                        slow_on_hit: false,
                        spin_overcharge: false,
                        refund_stam_on_core: 0.0,
                        homing_strength: 11.0,
                        ally_shield_on_pass: 0.0,
                        chill_stacks: 0.0,
                        apply_shrunk_hex: false,
                        burn_stacks: 0.0,
                        curve_spin: 0.0,
                        explode_radius: 0.0,
                        combust_on_hit: false,
                        empowered_snipe: false,
                        apply_mark_duration: 0.0,
                        seeks_marked: true,
                        assigned_mark_target: None,
                        stun_duration: 0.0,
                        stop_core_dead: false,
                        pierce_core: true,
                        hit_core: false,
                        split_wall_ids: Vec::new(),
                        buffed_allies: Vec::new(),
                        hit_enemies: Vec::new(),
                    });
                } else {
                    for (mt_id, mt_pos) in marked {
                        let shot_dir = (mt_pos - caster_pos).normalize_or(base_dir);
                        let id = arena.alloc_id();
                        arena.projectiles.push(Projectile {
                            id,
                            card_id,
                            owner_team: side,
                            owner_slot: slot,
                            pos: caster_pos + shot_dir * 34.0,
                            vel: shot_dir * speed,
                            radius,
                            remaining: lifetime,
                            damage,
                            knockback,
                            core_speed,
                            pierce_players: true,
                            slow_on_hit: false,
                            spin_overcharge: false,
                            refund_stam_on_core: 0.0,
                            homing_strength: 11.0,
                            ally_shield_on_pass: 0.0,
                            chill_stacks: 0.0,
                            apply_shrunk_hex: false,
                            burn_stacks: 0.0,
                            curve_spin: 0.0,
                            explode_radius: 0.0,
                            combust_on_hit: false,
                            empowered_snipe: false,
                            apply_mark_duration: 0.0,
                            seeks_marked: true,
                            assigned_mark_target: Some(mt_id),
                            stun_duration: 0.0,
                            stop_core_dead: false,
                            pierce_core: true,
                            hit_core: false,
                            split_wall_ids: Vec::new(),
                            buffed_allies: Vec::new(),
                            hit_enemies: Vec::new(),
                        });
                    }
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
            CardEffect::Blueprint(bp) => {
                if bp.guard_gain > 0.0 {
                    arena.strikers[caster_idx].add_guard(bp.guard_gain);
                }
                if let Some((status, duration, potency)) = bp.self_status {
                    arena.strikers[caster_idx].add_status(status, duration, potency);
                }
                if let Some((status, duration, potency, all_allies)) = bp.ally_status {
                    if all_allies {
                        for idx in 0..arena.strikers.len() {
                            if arena.strikers[idx].team == side && !arena.strikers[idx].is_ko() {
                                arena.strikers[idx].add_status(status, duration, potency);
                            }
                        }
                    } else if let MoveTarget::Striker { team, slot: aslot } = target {
                        if team == side {
                            if let Some(ai_idx) = arena.striker_index(team, aslot) {
                                if !arena.strikers[ai_idx].is_ko() {
                                    arena.strikers[ai_idx].add_status(status, duration, potency);
                                }
                            }
                        }
                    } else {
                        arena.strikers[caster_idx].add_status(status, duration, potency);
                    }
                }
                if let Some(ref dash) = bp.dash {
                    let dir = (pred_t - caster_pos).normalize_or(cast_dir);
                    let last_uid = arena.strikers[caster_idx].last_played_card_uid;
                    if dash.shield_self {
                        arena.strikers[caster_idx].add_status(StatusKind::Shielded, 1.8, 1.0);
                    }
                    arena.strikers[caster_idx].active_dash = Some(DashMotion {
                        card_id,
                        card_uid: last_uid,
                        dir,
                        speed: dash.speed,
                        remaining_distance: dash.distance * mob_mult,
                        total_distance: dash.distance * mob_mult,
                        lateral_weave: 0.0,
                        vault_height: 0.0,
                        hits: 1,
                        damage: dash.damage * ta_dmg,
                        knockback: dash.knockback * ta_kb,
                        core_speed: dash.core_speed * ta_core,
                        burn_on_hit: 0.0,
                        ignite_core: false,
                        spin_core: false,
                        combo_payoff_min: 0,
                        phase_through: false,
                        stop_on_first_hit: false,
                        tempo_gain_on_hit: 0,
                        tempo_self_draw_req: 0,
                        swap_stance_after: false,
                        granted_tempo: false,
                        hit_enemies: Vec::new(),
                        hit_core: false,
                    });
                }
                if let Some(ref melee) = bp.melee {
                    let dir = (pred_t - caster_pos).normalize_or(cast_dir);
                    let _ = physics::execute_melee_with_mod(
                        arena,
                        caster_idx,
                        dir,
                        melee.range,
                        melee.half_width,
                        melee.damage * ta_dmg,
                        melee.knockback * ta_kb,
                        melee.core_speed * ta_core,
                        melee.is_radial,
                        StrikeMod {
                            burn_on_hit: melee.burn_stacks,
                            chill_on_hit: melee.chill_stacks,
                            ..Default::default()
                        },
                        step_num,
                        events,
                    );
                    arena.beams.push(BeamFlash {
                        from: caster_pos,
                        to: if melee.is_radial {
                            caster_pos
                        } else {
                            caster_pos + dir * melee.range
                        },
                        width: if melee.is_radial {
                            melee.range * 2.0
                        } else {
                            melee.half_width
                        },
                        team: side,
                        style: if melee.is_radial {
                            BeamStyle::ShockRing
                        } else {
                            BeamStyle::MeleeSlash
                        },
                        card_id: Some(card_id),
                        remaining: 0.24,
                        max_duration: 0.24,
                    });
                    let extra_swings = melee.swings.saturating_sub(1);
                    for s_i in 1..=extra_swings {
                        arena.strikers[caster_idx]
                            .pending_melee_swings
                            .push(crate::arena::PendingMeleeSwing {
                                delay: melee.swing_interval.max(0.06) * s_i as f32,
                                card_id,
                                dir,
                                range: melee.range,
                                half_width: melee.half_width,
                                damage: melee.damage * ta_dmg,
                                knockback: melee.knockback * ta_kb,
                                core_speed: melee.core_speed * ta_core,
                            });
                    }
                }
                if let Some(ref proj) = bp.projectile {
                    let base_dir = (pred_t - caster_pos).normalize_or(cast_dir);
                    let marked_targets = if proj.per_marked_target || proj.seek_marked {
                        arena.marked_targets_for(side, caster_pos)
                    } else {
                        Vec::new()
                    };
                    if proj.per_marked_target && !marked_targets.is_empty() {
                        for (mt_id, mt_pos) in marked_targets {
                            let dir = (mt_pos - caster_pos).normalize_or(base_dir);
                            let id = arena.alloc_id();
                            arena.projectiles.push(Projectile {
                                id,
                                card_id,
                                owner_team: side,
                                owner_slot: slot,
                                pos: caster_pos + dir * 32.0,
                                vel: dir * proj.speed,
                                radius: proj.radius,
                                remaining: proj.lifetime,
                                damage: proj.damage * ta_dmg,
                                knockback: proj.knockback * ta_kb,
                                core_speed: proj.core_speed * ta_core,
                                pierce_players: proj.pierce_players,
                                slow_on_hit: proj.slow_on_hit,
                                spin_overcharge: false,
                                refund_stam_on_core: 0.0,
                                homing_strength: 0.0,
                                ally_shield_on_pass: 0.0,
                                chill_stacks: proj.chill_stacks,
                                apply_shrunk_hex: false,
                                burn_stacks: proj.burn_stacks,
                                curve_spin: 0.0,
                                explode_radius: 0.0,
                                combust_on_hit: false,
                                empowered_snipe: ta_empowered,
                                apply_mark_duration: proj.apply_mark_secs,
                                seeks_marked: proj.seek_marked,
                                assigned_mark_target: Some(mt_id),
                                stun_duration: proj.stun_secs,
                                stop_core_dead: proj.stop_core_dead,
                                pierce_core: false,
                                hit_core: false,
                                split_wall_ids: Vec::new(),
                                buffed_allies: Vec::new(),
                                hit_enemies: Vec::new(),
                            });
                        }
                    } else {
                        let cnt = proj.count.max(1);
                        let base_ang = base_dir.y.atan2(base_dir.x);
                        let assigned = marked_targets.first().map(|(id, _)| *id);
                        for i in 0..cnt {
                            let angle_offset = if cnt == 1 || proj.burst_interval > 0.0 {
                                0.0
                            } else {
                                (i as f32 - (cnt - 1) as f32 * 0.5) * proj.spread_rad
                            };
                            if proj.burst_interval > 0.0 && i > 0 {
                                arena.strikers[caster_idx].pending_burst_shots.push(
                                    PendingBurstShot {
                                        delay: i as f32 * proj.burst_interval,
                                        card_id,
                                        target,
                                        base_dir,
                                        angle_offset,
                                        speed: proj.speed,
                                        radius: proj.radius,
                                        lifetime: proj.lifetime,
                                        damage: proj.damage * ta_dmg,
                                        knockback: proj.knockback * ta_kb,
                                        core_speed: proj.core_speed * ta_core,
                                        pierce_players: proj.pierce_players,
                                        slow_on_hit: proj.slow_on_hit,
                                        burn_stacks: proj.burn_stacks,
                                        chill_stacks: proj.chill_stacks,
                                        apply_shrunk_hex: false,
                                        homing_strength: 0.0,
                                        ally_shield_on_pass: 0.0,
                                        curve_spin: 0.0,
                                        explode_radius: 0.0,
                                        combust_on_hit: false,
                                        lateral_offset: 0.0,
                                        ignore_airborne_cancel: false,
                                        seeks_marked: proj.seek_marked,
                                        assigned_mark_target: assigned,
                                        stun_duration: proj.stun_secs,
                                        stop_core_dead: proj.stop_core_dead,
                                    },
                                );
                            } else {
                                let ang = base_ang + angle_offset;
                                let dir = Vec2::new(ang.cos(), ang.sin());
                                let id = arena.alloc_id();
                                arena.projectiles.push(Projectile {
                                    id,
                                    card_id,
                                    owner_team: side,
                                    owner_slot: slot,
                                    pos: caster_pos + dir * 32.0,
                                    vel: dir * proj.speed,
                                    radius: proj.radius,
                                    remaining: proj.lifetime,
                                    damage: proj.damage * ta_dmg,
                                    knockback: proj.knockback * ta_kb,
                                    core_speed: proj.core_speed * ta_core,
                                    pierce_players: proj.pierce_players,
                                    slow_on_hit: proj.slow_on_hit,
                                    spin_overcharge: false,
                                    refund_stam_on_core: 0.0,
                                    homing_strength: 0.0,
                                    ally_shield_on_pass: 0.0,
                                    chill_stacks: proj.chill_stacks,
                                    apply_shrunk_hex: false,
                                    burn_stacks: proj.burn_stacks,
                                    curve_spin: 0.0,
                                    explode_radius: 0.0,
                                    combust_on_hit: false,
                                    empowered_snipe: ta_empowered,
                                    apply_mark_duration: proj.apply_mark_secs,
                                    seeks_marked: proj.seek_marked,
                                    assigned_mark_target: assigned,
                                    stun_duration: proj.stun_secs,
                                    stop_core_dead: proj.stop_core_dead,
                                    pierce_core: false,
                                    hit_core: false,
                                    split_wall_ids: Vec::new(),
                                    buffed_allies: Vec::new(),
                                    hit_enemies: Vec::new(),
                                });
                            }
                        }
                    }
                }
                if let Some(ref spawn) = bp.spawn {
                    if let Some(kind) = spawn.soondubu_kind {
                        let target_pt = if aim_override.is_some()
                            || matches!(target, MoveTarget::Striker { team, .. } if team == side)
                        {
                            raw_t
                        } else {
                            caster_pos + Vec2::new(fwd * 140.0, 0.0)
                        };
                        let delta = target_pt - caster_pos;
                        let clamped = if delta.length() > spawn.range {
                            caster_pos + delta.normalize() * spawn.range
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
                            radius: spawn.radius,
                            remaining: spawn.duration,
                            heal_stagger: 0.0,
                            restore_stamina: 0.0,
                            grant_wildfire: false,
                            grant_supercharge: false,
                            soondubu_kind: Some(kind),
                            start_pos: caster_pos,
                            flight_elapsed: 0.0,
                            flight_duration: 0.20,
                        });
                    } else {
                        let dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                        let dist = (pred_t - caster_pos).length().clamp(85.0, spawn.range);
                        let raw_center = caster_pos + dir * dist;
                        let center = Vec2::new(
                            raw_center.x.clamp(-ARENA_HALF_W + 60.0, ARENA_HALF_W - 60.0),
                            raw_center.y.clamp(-ARENA_HALF_H + 60.0, ARENA_HALF_H - 60.0),
                        );
                        let perp = Vec2::new(-dir.y, dir.x);
                        let cnt = spawn.count.max(1);
                        for i in 0..cnt {
                            let off = (i as f32 - (cnt - 1) as f32 * 0.5) * spawn.line_spacing;
                            let bpos = center + perp * off;
                            let bpos = Vec2::new(
                                bpos.x.clamp(-ARENA_HALF_W + spawn.radius + 8.0, ARENA_HALF_W - spawn.radius - 8.0),
                                bpos.y.clamp(-ARENA_HALF_H + spawn.radius + 8.0, ARENA_HALF_H - spawn.radius - 8.0),
                            );
                            let id = arena.alloc_id();
                            arena.creations.push(Creation {
                                id,
                                owner_team: side,
                                owner_slot: slot,
                                pos: bpos,
                                radius: spawn.radius,
                                remaining: spawn.duration,
                                is_tofu_block: spawn.ally_eat_heal > 0.0,
                                edible_heal: spawn.ally_eat_heal,
                                age: 0.0,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }

    if has_kaleidoscope && cast_count % 2 == 0 {
        let dir = (pred_t - arena.strikers[caster_idx].pos).normalize_or(Vec2::new(fwd, 0.0));
        let id = arena.alloc_id();
        arena.projectiles.push(Projectile {
            id,
            card_id,
            owner_team: side,
            owner_slot: slot,
            pos: arena.strikers[caster_idx].pos + dir * 28.0,
            vel: dir * 620.0,
            radius: 13.0,
            remaining: 1.4,
            damage: 75.0,
            knockback: 230.0,
            core_speed: 740.0,
            pierce_players: false,
            slow_on_hit: true,
            spin_overcharge: false,
            refund_stam_on_core: 0.0,
            homing_strength: 5.0,
            ally_shield_on_pass: 35.0,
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

/// Opponent Coach Huddle AI: sets Focus Orders per Striker and picks up to 1 Coach card.
pub fn plan_opponent_huddle(arena: &mut ArenaState, huddle: &mut CoachHuddleState, side: TeamSide) {
    for r in RoleSlot::ALL {
        let s = arena.striker_mut(side, r);
        s.focus_order = match r {
            RoleSlot::Goalie => FocusOrder::Defensive,
            RoleSlot::Midfield => match s.id {
                StrikerId::X => FocusOrder::KoHunt,
                _ => FocusOrder::Combos,
            },
            RoleSlot::Striker => match s.id {
                StrikerId::X => FocusOrder::KoHunt,
                StrikerId::Juliette => {
                    let is_tempo_brawler = s
                        .personal_deck
                        .hand
                        .iter()
                        .chain(s.personal_deck.draw_pile.iter())
                        .chain(s.personal_deck.discard_pile.iter())
                        .any(|c| c.id == CardId::JulietteTempoPunch);
                    if is_tempo_brawler {
                        FocusOrder::Combos
                    } else {
                        FocusOrder::Balanced
                    }
                }
                _ => FocusOrder::Scoring,
            },
        };
    }

    if huddle.manager_plays_used >= huddle.manager_play_limit || huddle.queued_card.is_some() {
        return;
    }
    let mut best: Option<(u64, CardId, CardOwner, MoveTarget, usize, f32)> = None;
    for inst in &huddle.deck.hand {
        let def = inst.def();
        if def.owner != CardOwner::Manager {
            continue;
        }
        if let Some((target, score)) = choose_target_and_score_for_ai(arena, side, &def) {
            if score > best.as_ref().map(|c| c.5).unwrap_or(0.0) {
                best = Some((inst.uid, inst.id, inst.owner, target, def.draw_on_play, score));
            }
        }
    }
    if let Some((uid, card_id, owner, target, draw_on_play, _)) = best {
        huddle.manager_plays_used += 1;
        huddle.queued_card = Some(QueuedCard {
            card_uid: uid,
            card_id,
            owner,
            target,
            stamina_cost: 0.0,
            locked_draw: draw_on_play > 0,
        });
    }
}

fn would_blast_core_toward_own_goal(
    arena: &ArenaState,
    side: TeamSide,
    caster_pos: Vec2,
    def: &crate::cards::CardDef,
    target_pos: Vec2,
    target: MoveTarget,
) -> bool {
    if arena.lab_sandbox_mode {
        return false;
    }
    let fwd = side.forward_x();
    let core_pos = arena.core.pos;
    let Some(first_eff) = def.effects.first() else {
        return false;
    };
    match *first_eff {
        CardEffect::MeleeStrike {
            range,
            is_radial: true,
            ..
        } => {
            core_pos.distance(caster_pos) <= range + arena.core.radius + 24.0
                && (core_pos.x - caster_pos.x) * fwd < 4.0
        }
        CardEffect::SpawnFireRing { radius, .. } => {
            core_pos.distance(caster_pos) <= radius * 0.72 + arena.core.radius + 16.0
                && (core_pos.x - caster_pos.x) * fwd < 4.0
        }
        CardEffect::TempoFlurry {
            flurry_range,
            kick_radius,
            ..
        } if target != MoveTarget::Core => {
            let max_r = flurry_range.max(kick_radius);
            core_pos.distance(caster_pos) <= max_r + arena.core.radius + 22.0
                && (core_pos.x - caster_pos.x) * fwd < 4.0
        }
        CardEffect::LeapSlam { radius, .. } if target != MoveTarget::Core => {
            core_pos.distance(target_pos) <= radius + arena.core.radius + 24.0
                && (core_pos.x - target_pos.x) * fwd < 4.0
        }
        CardEffect::SpawnIgnitionZone {
            max_cast_range,
            radius,
            ..
        } if target != MoveTarget::Core => {
            let delta = target_pos - caster_pos;
            let zone_pos = if delta.length() > max_cast_range {
                caster_pos + delta.normalize_or(Vec2::new(fwd, 0.0)) * max_cast_range
            } else {
                target_pos
            };
            core_pos.distance(zone_pos) <= radius + arena.core.radius + 18.0
                && (core_pos.x - zone_pos.x) * fwd < 4.0
        }
        CardEffect::MeleeStrike {
            range,
            half_width,
            is_radial: false,
            ..
        }
        | CardEffect::InstantBeam {
            range, half_width, ..
        }
        | CardEffect::FrostLanceStab {
            range, half_width, ..
        }
        | CardEffect::TofuSmashDouble {
            range, half_width, ..
        } if target != MoveTarget::Core => {
            let dir = if target == MoveTarget::None {
                Vec2::new(fwd, 0.0)
            } else {
                (target_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
            };
            if dir.x * fwd >= -0.02 {
                return false;
            }
            let rel = core_pos - caster_pos;
            let along = rel.dot(dir);
            let perp = (rel - dir * along.clamp(0.0, range)).length();
            along >= -18.0 && along <= range + 28.0 && perp <= half_width + arena.core.radius + 18.0
        }
        CardEffect::DashHit { distance, .. } if target != MoveTarget::Core => {
            let dir = if target == MoveTarget::None {
                Vec2::new(fwd, 0.0)
            } else {
                (target_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
            };
            if dir.x * fwd >= -0.02 {
                return false;
            }
            let rel = core_pos - caster_pos;
            let along = rel.dot(dir);
            let perp = (rel - dir * along.clamp(0.0, distance * 1.3)).length();
            along >= -18.0 && along <= distance * 1.3 + 28.0 && perp <= 62.0
        }
        CardEffect::SpawnProjectile {
            speed,
            lifetime,
            explode_radius,
            ..
        } if target != MoveTarget::Core => {
            let dir = if target == MoveTarget::None {
                Vec2::new(fwd, 0.0)
            } else {
                (target_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
            };
            if dir.x * fwd >= -0.02 {
                return false;
            }
            let max_d = (speed * lifetime).min(620.0);
            let rel = core_pos - caster_pos;
            let along = rel.dot(dir);
            let perp = (rel - dir * along.clamp(0.0, max_d)).length();
            along >= -12.0 && along <= max_d && perp <= 68.0 + explode_radius
        }
        CardEffect::MarkingShot {
            speed, lifetime, ..
        }
        | CardEffect::TrueShotVolley {
            speed, lifetime, ..
        } if target != MoveTarget::Core => {
            let dir = if target == MoveTarget::None {
                Vec2::new(fwd, 0.0)
            } else {
                (target_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
            };
            if dir.x * fwd >= -0.02 {
                return false;
            }
            let max_d = (speed * lifetime).min(780.0);
            let rel = core_pos - caster_pos;
            let along = rel.dot(dir);
            let perp = (rel - dir * along.clamp(0.0, max_d)).length();
            along >= -12.0 && along <= max_d && perp <= 68.0
        }
        CardEffect::MarkSeekingBolts {
            speed,
            lifetime,
            stop_core_dead,
            ..
        } if target != MoveTarget::Core && !stop_core_dead => {
            let dir = if target == MoveTarget::None {
                Vec2::new(fwd, 0.0)
            } else {
                (target_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
            };
            if dir.x * fwd >= -0.02 {
                return false;
            }
            let max_d = (speed * lifetime).min(620.0);
            let rel = core_pos - caster_pos;
            let along = rel.dot(dir);
            let perp = (rel - dir * along.clamp(0.0, max_d)).length();
            along >= -12.0 && along <= max_d && perp <= 68.0
        }
        CardEffect::FanOfIceVolley {
            speed, lifetime, ..
        } if target != MoveTarget::Core => {
            let dir = if target == MoveTarget::None {
                Vec2::new(fwd, 0.0)
            } else {
                (target_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
            };
            if dir.x * fwd >= -0.02 {
                return false;
            }
            let max_d = (speed * lifetime).min(780.0);
            let rel = core_pos - caster_pos;
            let along = rel.dot(dir);
            let perp = (rel - dir * along.clamp(0.0, max_d)).length();
            along >= -12.0 && along <= max_d && perp <= 115.0
        }
        CardEffect::SpawnButterflies { .. } if target != MoveTarget::Core => {
            let dir = if target == MoveTarget::None {
                Vec2::new(fwd, 0.0)
            } else {
                (target_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
            };
            dir.x * fwd < -0.02 && core_pos.distance(caster_pos) < 340.0
        }
        CardEffect::AerialSalvo {
            bolt_speed,
            bolt_lifetime,
            ..
        } if target != MoveTarget::Core => {
            let dir = if target == MoveTarget::None {
                Vec2::new(fwd, 0.0)
            } else {
                (target_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
            };
            if dir.x * fwd >= -0.02 {
                return false;
            }
            let max_d = (bolt_speed * bolt_lifetime).min(720.0);
            let rel = core_pos - caster_pos;
            let along = rel.dot(dir);
            let perp = (rel - dir * along.clamp(0.0, max_d)).length();
            along >= -12.0 && along <= max_d && perp <= 82.0
        }
        _ => false,
    }
}

fn ally_pressure_context(
    arena: &ArenaState,
    side: TeamSide,
    caster_role: RoleSlot,
    caster_pos: Vec2,
    radius: f32,
) -> (usize, bool, bool, bool) {
    let mut in_range = 0usize;
    let mut any_under_two = false;
    let mut any_at_two = false;
    let mut goalie_at_two = false;
    for s in &arena.strikers {
        if s.team != side || s.role == caster_role || s.is_ko() || s.has_status(StatusKind::Breakdown) {
            continue;
        }
        let stacks = s.status_stacks(StatusKind::PerformancePressure);
        let rad = s.derived().radius;
        if s.pos.distance(caster_pos) <= radius + rad {
            in_range += 1;
            if stacks >= 2.0 {
                any_at_two = true;
                if s.role == RoleSlot::Goalie {
                    goalie_at_two = true;
                }
            } else {
                any_under_two = true;
            }
        }
    }
    (in_range, any_under_two, any_at_two, goalie_at_two)
}

fn shot_caller_shout_adjustment(
    arena: &ArenaState,
    caster: &crate::arena::StrikerEntity,
    radius: f32,
) -> f32 {
    if caster.has_status(StatusKind::KingsPlan) {
        return 0.0;
    }
    let (_, any_under_two, any_at_two, goalie_at_two) =
        ally_pressure_context(arena, caster.team, caster.role, caster.pos, radius);
    let mut delta = if any_under_two { 0.22 } else { 0.0 };
    if goalie_at_two {
        delta -= 2.60;
    } else if any_at_two {
        let holds_kings_plan = caster
            .personal_deck
            .hand
            .iter()
            .any(|c| c.id == CardId::KaiKingsPlan);
        delta -= if holds_kings_plan { 1.80 } else { 0.35 };
    }
    delta
}

/// Returns a friendly `ReflectionPrism` position if firing from `caster_pos` into that prism
/// refracts cleanly into `target_pos` (or unlocks a longer/unblocked angle).
pub fn find_prism_bank_aim(
    arena: &ArenaState,
    side: TeamSide,
    caster_pos: Vec2,
    target_pos: Vec2,
) -> Option<Vec2> {
    let direct_dist = caster_pos.distance(target_pos);
    let mut best: Option<(Vec2, f32)> = None;
    for p in &arena.reflection_prisms {
        if p.owner_team != side || p.remaining <= 0.0 {
            continue;
        }
        let d1 = caster_pos.distance(p.pos);
        if !(45.0..=920.0).contains(&d1) {
            continue;
        }
        let u_in = (p.pos - caster_pos) / d1;
        let bent = (u_in - 2.0 * u_in.dot(p.facet_normal) * p.facet_normal).normalize_or(p.out_dir);
        let rel = target_pos - p.pos;
        let d2 = rel.dot(bent);
        let leg2_cap = (1920.0 - d1).max(960.0);
        if d2 < 24.0 || d2 > leg2_cap {
            continue;
        }
        let perp = (rel - bent * d2).length();
        if perp <= 34.0 {
            let need_range = direct_dist > 910.0;
            let direct_screened = !ray_segment_clear_of_enemies(
                arena,
                side.opposite(),
                caster_pos,
                target_pos,
                10.0,
            );
            if need_range || direct_screened || perp <= 22.0 {
                if best.is_none_or(|b| perp < b.1) {
                    best = Some((p.pos, perp));
                }
            }
        }
    }
    best.map(|(pt, _)| pt)
}

fn has_aligned_fire_wall(
    arena: &ArenaState,
    side: TeamSide,
    caster_pos: Vec2,
    target_pos: Vec2,
) -> bool {
    let dir = (target_pos - caster_pos).normalize_or(Vec2::ZERO);
    if dir.length_squared() < 1e-4 {
        return false;
    }
    let target_dist = (target_pos - caster_pos).dot(dir);
    arena.fire_walls.iter().any(|w| {
        w.owner_team == side
            && w.remaining > 0.35
            && w.center.distance(caster_pos) < 340.0
            && dir.dot(w.normal) > 0.45
            && target_dist > (w.center - caster_pos).dot(dir)
    })
}

/// Selects the best legal target and composite score for an autonomous Striker card play.
/// Evaluates both `MoveTarget::Core` and valid enemy `MoveTarget::Striker` candidates,
/// applies the caster's `FocusOrder` strategy nudge, teammate combo synergy, and `ExploitOpening`
/// bonus before choosing the winning target.
pub fn choose_best_card_target_for_striker(
    arena: &ArenaState,
    striker_idx: usize,
    def: &crate::cards::CardDef,
) -> Option<(MoveTarget, f32)> {
    choose_best_card_target_for_striker_with_charge(arena, striker_idx, def, 0.0)
}

/// Same as `choose_best_card_target_for_striker`, passing the Sniper hand `TakeAim` charge (`0..=100`).
pub fn choose_best_card_target_for_striker_with_charge(
    arena: &ArenaState,
    striker_idx: usize,
    def: &crate::cards::CardDef,
    take_aim_charge: f32,
) -> Option<(MoveTarget, f32)> {
    let side = arena.strikers[striker_idx].team;
    choose_target_and_score_inner(arena, side, Some(striker_idx), def, true, take_aim_charge)
}

fn score_enemy_candidate_for_striker(
    arena: &ArenaState,
    caster: &crate::arena::StrikerEntity,
    def: &crate::cards::CardDef,
    e: &crate::arena::StrikerEntity,
    take_aim_charge: f32,
) -> Option<f32> {
    let enemy = e.team;
    if e.is_untargetable() {
        return None;
    }
    let dist_e = e.pos.distance(caster.pos);
    let wall_dist = nearest_ko_wall_dir(e.pos).1;
    let stag_pct = e.stagger / e.derived().max_stagger.max(1.0);
    let burn = e.status_stacks(StatusKind::Burn);
    let is_imm_ko = wall_dist < 130.0 || e.has_status(StatusKind::Staggered);
    let imm_ko_score = 10.85 + (1.0 - (wall_dist / 400.0).min(1.0)) * 0.15;

    if let Some(res) =
        crate::strikers::score_enemy_candidate_hook(arena, caster, def, e, take_aim_charge)
    {
        return res;
    }

    if caster.id == StrikerId::Juliette {
        match def.id {
            CardId::JulietteCombustionKick => {
                if dist_e > 365.0 {
                    return None;
                }
                if burn > 0.0 {
                    let burn_scale = burn.min(5.0) * 0.38;
                    let finish_bonus = (1.0 - stag_pct) * 0.50;
                    let wall_bonus = if wall_dist < 190.0 { 0.35 } else { 0.0 };
                    let combust_score = 10.15 + burn_scale + finish_bonus + wall_bonus;
                    return Some(if is_imm_ko {
                        combust_score.max(imm_ko_score + 0.25)
                    } else {
                        combust_score
                    });
                }
                let has_burn_builder = caster.personal_deck.hand.iter().any(|c| {
                    matches!(
                        c.id,
                        CardId::JulietteFirePunch
                            | CardId::JulietteFireSurge
                            | CardId::JulietteFirePrison
                    )
                });
                if has_burn_builder {
                    return None;
                }
                if is_imm_ko {
                    return Some(imm_ko_score);
                }
                if dist_e <= 260.0 && (wall_dist < 210.0 || stag_pct < 0.55) {
                    return Some(8.85 + (1.0 - stag_pct) * 0.25);
                }
                return if dist_e <= 260.0 { Some(8.25) } else { None };
            }
            CardId::JulietteFirePunch | CardId::JulietteFireSurge => {
                let (reach, pri_s) = if def.id == CardId::JulietteFirePunch {
                    (295.0, 8.85)
                } else {
                    (380.0, 8.95)
                };
                if dist_e > reach {
                    return None;
                }
                let has_combust_kick = caster
                    .personal_deck
                    .hand
                    .iter()
                    .any(|c| c.id == CardId::JulietteCombustionKick);
                let combo_setup = if has_combust_kick && burn < 2.0 { 0.55 } else { 0.0 };
                let base = if is_imm_ko {
                    imm_ko_score
                } else {
                    let stack_bonus = if burn >= 1.0 && burn < 5.0 {
                        0.24
                    } else if burn < 1.0 {
                        0.08
                    } else {
                        0.0
                    };
                    let finish_bonus = (1.0 - stag_pct) * 0.35;
                    let prox_bonus = (1.0 - (dist_e / reach).min(1.0)) * 0.06;
                    pri_s + stack_bonus + finish_bonus + prox_bonus + combo_setup
                };
                return Some(base);
            }
            CardId::JulietteFlurry => {
                let cur_tempo = caster.status_stacks(StatusKind::Tempo).round() as u32;
                if cur_tempo < 3 || dist_e > 385.0 {
                    return None;
                }
                let cluster = arena
                    .strikers
                    .iter()
                    .filter(|other| {
                        other.team == enemy && !other.is_ko() && other.pos.distance(e.pos) < 165.0
                    })
                    .count();
                let mut base = if is_imm_ko {
                    imm_ko_score.max(10.90)
                } else {
                    10.15
                };
                if cluster >= 2 {
                    base += 0.45;
                }
                return Some(base);
            }
            CardId::JulietteTempoPunch | CardId::JulietteTempoKick => {
                let reach = if def.id == CardId::JulietteTempoPunch {
                    215.0
                } else {
                    390.0
                };
                if dist_e > reach {
                    return None;
                }
                let base = if is_imm_ko {
                    imm_ko_score
                } else if def.id == CardId::JulietteTempoPunch {
                    // In melee range, 10-stamina Tempo Punch always outscores 25-stamina Tempo Kick
                    9.12 + (1.0 - (dist_e / reach).min(1.0)) * 0.10
                } else if dist_e > 195.0 {
                    // Out of punch range, Tempo Kick serves as gap-closer dash
                    8.98 + (1.0 - (dist_e / reach).min(1.0)) * 0.08
                } else {
                    8.82 + (1.0 - (dist_e / reach).min(1.0)) * 0.06
                };
                return Some(base);
            }
            CardId::JulietteForcePalm | CardId::JulietteDashKick | CardId::JulietteSlamDown => {
                let in_offense = caster.has_status(StatusKind::OffenseStance);
                if e.has_status(StatusKind::Grappled) && dist_e <= 250.0 {
                    let g_score = match def.id {
                        CardId::JulietteSlamDown => 9.85,
                        CardId::JulietteForcePalm => 9.75,
                        _ => 9.50,
                    };
                    return Some(g_score);
                }
                if def.id == CardId::JulietteForcePalm {
                    let reach = if in_offense { 285.0 } else { 240.0 };
                    if dist_e > reach {
                        return None;
                    }
                    if is_imm_ko {
                        return Some(imm_ko_score);
                    }
                    if in_offense {
                        let res_bonus = if !e.has_status(StatusKind::Resonance) {
                            0.20
                        } else {
                            0.0
                        };
                        return Some(8.88 + res_bonus);
                    }
                    let urgent = e.windup_card.is_some()
                        || e.active_dash.is_some()
                        || dist_e < 150.0;
                    return Some(if urgent { 9.20 } else { 8.68 });
                } else {
                    let reach = if def.id == CardId::JulietteDashKick {
                        380.0
                    } else {
                        420.0
                    };
                    if dist_e > reach {
                        return None;
                    }
                    if is_imm_ko {
                        return Some(imm_ko_score);
                    }
                    let base_s = if def.id == CardId::JulietteDashKick {
                        8.82
                    } else {
                        9.05
                    };
                    let self_low =
                        caster.stagger / caster.derived().max_stagger.max(1.0) < 0.45;
                    let tgt_low = stag_pct < 0.55;
                    let bonus = if (in_offense && self_low) || (!in_offense && tgt_low) {
                        0.32
                    } else {
                        0.0
                    };
                    return Some(base_s + bonus);
                }
            }
            _ => {}
        }
    }

    if caster.id == StrikerId::Estelle {
        let chill_stacks = e.status_stacks(StatusKind::Chill);
        let is_frozen = e.has_status(StatusKind::Frozen);
        match def.id {
            CardId::EstelleChargedShot => {
                let reach = if find_prism_bank_aim(arena, caster.team, caster.pos, e.pos).is_some()
                {
                    1750.0
                } else {
                    960.0
                };
                if dist_e > reach {
                    return None;
                }
                if is_imm_ko {
                    return Some(imm_ko_score);
                }
                if take_aim_charge < 55.0 {
                    return None;
                }
                let prism_banked =
                    find_prism_bank_aim(arena, caster.team, caster.pos, e.pos).is_some();
                if !prism_banked
                    && take_aim_charge < 99.5
                    && stag_pct > 0.48
                    && caster.stamina < caster.derived().max_stamina - 4.0
                {
                    return None;
                }
                let charge_bonus = if take_aim_charge >= 99.5 {
                    0.95
                } else {
                    (take_aim_charge / 100.0) * 0.45
                };
                let prism_bonus = if prism_banked { 0.55 } else { 0.0 };
                return Some(8.85 + charge_bonus + prism_bonus + (1.0 - stag_pct) * 0.30);
            }
            CardId::EstelleWarpShot => {
                if dist_e > 1250.0 {
                    return None;
                }
                if is_imm_ko {
                    return Some(imm_ko_score);
                }
                let threaten = arena.strikers.iter().any(|t| {
                    t.team == enemy
                        && !t.is_ko()
                        && !t.is_untargetable()
                        && t.pos.distance(caster.pos) < 200.0
                });
                let hold_thresh = if threaten { 50.0 } else { 72.0 };
                if take_aim_charge < hold_thresh && caster.stamina < caster.derived().max_stamina - 4.0 {
                    return None;
                }
                let charge_bonus = (take_aim_charge / 100.0) * 0.55;
                let peel_bonus = if threaten { 0.45 } else { 0.0 };
                return Some(8.92 + charge_bonus + peel_bonus + (1.0 - stag_pct) * 0.25);
            }
            CardId::EstelleReflectionPrism => {
                if dist_e > 1200.0 {
                    return None;
                }
                let has_prism_near = arena
                    .reflection_prisms
                    .iter()
                    .any(|p| p.owner_team == caster.team && p.remaining > 1.2);
                if has_prism_near {
                    return None;
                }
                let has_charged = caster.personal_deck.hand.iter().any(|c| {
                    matches!(c.id, CardId::EstelleChargedShot | CardId::EstelleWarpShot)
                });
                return Some(if has_charged { 9.28 } else { 8.70 });
            }
            CardId::EstelleMine => {
                if dist_e > 360.0 {
                    return None;
                }
                let mine_already_near = arena.stealth_mines.iter().any(|m| {
                    m.owner_team == caster.team && m.pos.distance(caster.pos) < 160.0
                });
                if mine_already_near {
                    return None;
                }
                let urgency = if dist_e < 210.0 { 0.45 } else { 0.0 };
                return Some(8.95 + urgency);
            }
            CardId::EstelleFrigidBeam => {
                if dist_e > 960.0 || is_frozen {
                    return None;
                }
                if is_imm_ko {
                    return Some(imm_ko_score);
                }
                let chill_bonus = chill_stacks.min(4.0) * 0.22;
                return Some(9.05 + chill_bonus + (1.0 - stag_pct) * 0.22);
            }
            CardId::EstelleIceWarp => {
                if dist_e > 460.0 {
                    return None;
                }
                if is_imm_ko {
                    return Some(imm_ko_score);
                }
                let close_threat = dist_e < 215.0;
                let chill_bonus = if !is_frozen { chill_stacks.min(4.0) * 0.20 } else { 0.0 };
                let bonus = if close_threat { 0.42 } else { 0.10 };
                return Some(9.02 + bonus + chill_bonus);
            }
            CardId::EstelleFanOfIce => {
                if dist_e > 1650.0 {
                    return None;
                }
                if is_imm_ko {
                    return Some(imm_ko_score);
                }
                let cluster = arena
                    .strikers
                    .iter()
                    .filter(|o| o.team == enemy && !o.is_ko() && o.pos.distance(e.pos) < 220.0)
                    .count();
                let chill_bonus = if !is_frozen && chill_stacks >= 1.0 { 0.35 } else { 0.0 };
                let cluster_bonus = if cluster >= 2 { 0.45 } else { 0.0 };
                return Some(9.20 + chill_bonus + cluster_bonus + (1.0 - stag_pct) * 0.25);
            }
            CardId::EstelleFrostLance => {
                if dist_e > 290.0 {
                    return None;
                }
                if is_frozen {
                    return Some(10.55 + if wall_dist < 220.0 { 0.45 } else { 0.0 });
                }
                if is_imm_ko {
                    return Some(imm_ko_score);
                }
                if dist_e <= 205.0 {
                    return Some(8.98 + if wall_dist < 180.0 { 0.28 } else { 0.0 });
                }
                return Some(7.40);
            }
            CardId::EstelleMarkingShot => {
                if dist_e > 640.0 {
                    return None;
                }
                if is_imm_ko {
                    return Some(imm_ko_score);
                }
                let is_marked = e.has_status(StatusKind::Marked);
                let has_mark_followup = caster.personal_deck.hand.iter().any(|c| {
                    matches!(
                        c.id,
                        CardId::EstelleKnockbackBolts
                            | CardId::EstelleStunBolts
                            | CardId::EstelleTrueShot
                    )
                });
                if !is_marked {
                    let bonus = if has_mark_followup { 0.55 } else { 0.15 };
                    return Some(9.20 + bonus);
                }
                return Some(8.10);
            }
            CardId::EstelleKnockbackBolts => {
                if dist_e > 640.0 {
                    return None;
                }
                if is_imm_ko {
                    return Some(imm_ko_score);
                }
                let is_marked = e.has_status(StatusKind::Marked);
                let wall_bonus = if wall_dist < 230.0 { 0.30 } else { 0.0 };
                if is_marked {
                    return Some(9.38 + wall_bonus + (1.0 - stag_pct) * 0.22);
                }
                return Some(8.72 + wall_bonus);
            }
            CardId::EstelleStunBolts => {
                if dist_e > 640.0 {
                    return None;
                }
                if is_imm_ko {
                    return Some(imm_ko_score);
                }
                let is_marked = e.has_status(StatusKind::Marked);
                let wall_bonus = if wall_dist < 230.0 { 0.30 } else { 0.0 };
                if is_marked {
                    return Some(9.58 + wall_bonus + (1.0 - stag_pct) * 0.25);
                }
                return Some(8.88 + wall_bonus);
            }
            CardId::EstelleTrueShot => {
                if dist_e > 1800.0 {
                    return None;
                }
                if is_imm_ko {
                    return Some(imm_ko_score);
                }
                let marked_cnt = arena.marked_targets_for(caster.team, caster.pos).len();
                let mark_bonus = 0.50 * (marked_cnt as f32).min(3.0);
                return Some(9.25 + mark_bonus + (1.0 - stag_pct) * 0.25);
            }
            _ => {}
        }
    }

    if caster.id == StrikerId::Dubu {
        match def.id {
            CardId::DubuTofuSmash => {
                if dist_e > 215.0 {
                    return None;
                }
                if is_imm_ko {
                    return Some(imm_ko_score);
                }
                let spicy_bonus = if caster.has_status(StatusKind::SpicyHeat) {
                    0.35
                } else {
                    0.0
                };
                let wall_bonus = if wall_dist < 220.0 { 0.25 } else { 0.0 };
                return Some(9.22 + spicy_bonus + wall_bonus + (1.0 - stag_pct) * 0.22);
            }
            CardId::DubuWallOfTofu => {
                if dist_e > 400.0 {
                    return None;
                }
                let existing_blocks = arena
                    .creations
                    .iter()
                    .any(|c| c.owner_team == caster.team && c.is_tofu_block && c.remaining > 1.0);
                if existing_blocks {
                    return None;
                }
                let fwd = caster.team.forward_x();
                if e.pos.x * fwd < -210.0 {
                    return Some(9.18 + (1.0 - stag_pct) * 0.15);
                }
                return None;
            }
            _ => {}
        }
    }

    if caster.id == StrikerId::Kai {
        match def.id {
            CardId::KaiInfernus => {
                if dist_e > 880.0 {
                    return None;
                }
                let e_burn_rem = e
                    .statuses
                    .iter()
                    .find(|st| st.kind == StatusKind::Burn && st.potency >= 0.9)
                    .map(|st| st.remaining)
                    .unwrap_or(0.0);
                let has_burn_builder = caster.personal_deck.hand.iter().any(|c| {
                    matches!(
                        c.id,
                        CardId::KaiFireBarrage
                            | CardId::KaiIgnitionZone
                            | CardId::KaiBlazingPace
                    )
                });
                if burn >= 0.9 && e_burn_rem >= (0.20 + dist_e / 1100.0) {
                    let burn_scale = burn.min(5.0) * 0.42;
                    let finish_bonus = (1.0 - stag_pct) * 0.45;
                    let wall_bonus = if wall_dist < 190.0 { 0.35 } else { 0.0 };
                    return Some(9.95 + burn_scale + finish_bonus + wall_bonus);
                }
                if burn >= 0.9
                    && e_burn_rem < 0.35 + dist_e / 1400.0
                    && caster
                        .personal_deck
                        .hand
                        .iter()
                        .any(|c| c.id == CardId::KaiFireBarrage)
                {
                    return None;
                }
                if is_imm_ko {
                    return Some(imm_ko_score);
                }
                if has_burn_builder {
                    return None;
                }
                if dist_e <= 720.0 && (wall_dist < 210.0 || stag_pct < 0.55) {
                    return Some(8.75 + (1.0 - stag_pct) * 0.25);
                }
                return if dist_e <= 720.0 { Some(8.20) } else { None };
            }
            CardId::KaiFireBarrage => {
                let reach = 500.0_f32;
                if dist_e > reach {
                    return None;
                }
                if is_imm_ko {
                    return Some(imm_ko_score);
                }
                let stack_bonus = if burn < 5.0 { 0.28 } else { 0.0 };
                let finish_bonus = (1.0 - stag_pct) * 0.35;
                let prox_bonus = (1.0 - (dist_e / reach).min(1.0)) * 0.08;
                return Some(8.92 + stack_bonus + finish_bonus + prox_bonus);
            }
            CardId::KaiIgnitionZone => {
                let reach = 510.0_f32;
                if dist_e > reach {
                    return None;
                }
                let zone_already_here = arena.ignition_zones.iter().any(|z| {
                    z.owner_team == caster.team && !z.ignited && z.center.distance(e.pos) < 95.0
                });
                if zone_already_here {
                    return None;
                }
                let cluster = arena
                    .strikers
                    .iter()
                    .filter(|other| {
                        other.team == enemy && !other.is_ko() && other.pos.distance(e.pos) < 130.0
                    })
                    .count();
                let stack_bonus = if burn < 5.0 { 0.24 } else { 0.0 };
                let cluster_bonus = if cluster >= 2 { 0.40 } else { 0.0 };
                return Some(9.04 + stack_bonus + cluster_bonus + (1.0 - stag_pct) * 0.25);
            }
            CardId::KaiFireWall => {
                let reach = 980.0_f32;
                if dist_e > reach {
                    return None;
                }
                let wall_already_near = arena.fire_walls.iter().any(|w| {
                    w.owner_team == caster.team
                        && w.remaining > 0.8
                        && w.center.distance(caster.pos) < 260.0
                });
                if wall_already_near {
                    return None;
                }
                let has_follow_up_shot = caster.personal_deck.hand.iter().any(|c| {
                    matches!(c.id, CardId::KaiMarksmanBolt | CardId::KaiSalvo)
                }) || caster.stamina >= 35.0;
                return Some(if has_follow_up_shot { 9.32 } else { 8.75 });
            }
            CardId::KaiMarksmanBolt => {
                let reach = 1180.0_f32;
                if dist_e > reach {
                    return None;
                }
                if is_imm_ko {
                    return Some(imm_ko_score);
                }
                let aligned_wall =
                    has_aligned_fire_wall(arena, caster.team, caster.pos, e.pos);
                let hold_threshold = if aligned_wall { 72.0 } else { 99.5 };
                if take_aim_charge < 58.0 {
                    return None;
                }
                if take_aim_charge < hold_threshold
                    && stag_pct > 0.45
                    && caster.stamina < caster.derived().max_stamina - 4.0
                {
                    return None;
                }
                let charge_bonus = if take_aim_charge >= 99.5 {
                    0.95
                } else {
                    (take_aim_charge / 100.0) * 0.45
                };
                let wall_bonus = if aligned_wall { 0.45 } else { 0.0 };
                return Some(8.65 + charge_bonus + wall_bonus + (1.0 - stag_pct) * 0.30);
            }
            CardId::KaiSalvo => {
                let reach = 1650.0_f32;
                if dist_e > reach {
                    return None;
                }
                if is_imm_ko {
                    return Some(imm_ko_score);
                }
                let aligned_wall =
                    has_aligned_fire_wall(arena, caster.team, caster.pos, e.pos);
                let wall_bonus = if aligned_wall { 0.50 } else { 0.0 };
                let evade_threat = arena.strikers.iter().any(|threat| {
                    threat.team == enemy
                        && !threat.is_ko()
                        && !threat.is_untargetable()
                        && threat.pos.distance(caster.pos) < 210.0
                });
                let evade_bonus = if evade_threat { 0.38 } else { 0.0 };
                let finish_bonus = if stag_pct < 0.55 { 0.30 } else { 0.0 };
                return Some((9.15_f32 + wall_bonus + evade_bonus + finish_bonus).min(9.85));
            }
            CardId::KaiCalledShot => {
                let reach = 540.0_f32;
                if dist_e > reach {
                    return None;
                }
                if is_imm_ko {
                    return Some(imm_ko_score);
                }
                let adj = shot_caller_shout_adjustment(arena, caster, 380.0);
                return Some(8.92 + (1.0 - stag_pct) * 0.28 + adj);
            }
            _ => {}
        }
    }

    if def.tags.contains(&MoveTag::Combust) && burn > 0.0 && dist_e < 290.0 {
        return Some(9.55 + (burn.min(4.0) * 0.40) + if is_imm_ko { 0.45 } else { 0.0 });
    }

    let is_brawl_card = def.tags.contains(&MoveTag::Berserker)
        || def.tags.contains(&MoveTag::Slayer)
        || def.tags.contains(&MoveTag::Nemesis)
        || matches!(
            def.id,
            CardId::BodyCheck
                | CardId::BellRinger
                | CardId::BullRush
                | CardId::JulietteCombustionKick
                | CardId::JulietteFlurry
                | CardId::JulietteSlamDown
        );

    if is_brawl_card {
        if dist_e > 420.0 {
            return None;
        }
        if is_imm_ko {
            return Some(imm_ko_score);
        }
        if stag_pct < 0.65 || wall_dist < 210.0 || dist_e < caster.pos.distance(arena.core.pos) * 0.85 {
            return Some(8.75 + (1.0 - stag_pct) * 0.25);
        }
        return Some(5.80 + (1.0 - (dist_e / 420.0).min(1.0)) * 0.12);
    }

    if matches!(
        def.category,
        CardCategory::StrikePlay
            | CardCategory::RushPlay
            | CardCategory::RangedPlay
            | CardCategory::TempoPlay
            | CardCategory::DefensePlay
    ) {
        if dist_e > 420.0 {
            return None;
        }
        if is_imm_ko {
            return Some(imm_ko_score);
        }
        if wall_dist < 190.0 || stag_pct < 0.50 {
            return Some(9.10);
        }
        let base = if matches!(def.category, CardCategory::DefensePlay) {
            5.20
        } else {
            6.55
        };
        return Some(base + (1.0 - (dist_e / 420.0).min(1.0)) * 0.08);
    }

    None
}

/// Evaluates Coach & Striker card suitability against live arena context for autonomous play.
fn choose_target_and_score_for_ai(
    arena: &ArenaState,
    side: TeamSide,
    def: &crate::cards::CardDef,
) -> Option<(MoveTarget, f32)> {
    choose_target_and_score_inner(arena, side, None, def, false, 0.0)
}

fn choose_target_and_score_inner(
    arena: &ArenaState,
    side: TeamSide,
    striker_idx_opt: Option<usize>,
    def: &crate::cards::CardDef,
    enforce_reach: bool,
    take_aim_charge: f32,
) -> Option<(MoveTarget, f32)> {
    let fwd = side.forward_x();
    let enemy = side.opposite();
    let open_goal = arena.is_goal_open(enemy)
        || (arena.are_barriers_down(enemy) && arena.goal_gate_open_ratio(enemy) >= 0.35);
    let core_in_offense = arena.core.pos.x * fwd > 120.0;
    let core_danger = arena.core.pos.x * fwd < -320.0;

    let score_candidate = |target: MoveTarget, base_score: f32| -> f32 {
        if let Some(s_idx) = striker_idx_opt {
            let s_focus = arena.strikers[s_idx].focus_order;
            let mut s = base_score + strategy_target_nudge(s_focus, def, target, side);
            s = score_teammate_combo_synergy(arena, s_idx, def, target, s);
            if arena
                .point_tactic(side)
                .is_some_and(|t| t.card_id == CardId::ExploitOpening && t.target == target)
            {
                s += 1.3;
            }
            s
        } else {
            base_score
        }
    };

    let check_reach = |slot: RoleSlot, target: MoveTarget| -> bool {
        !enforce_reach || is_target_in_cast_reach(arena, side, slot, def, target)
    };

    match def.target_rule {
        TargetRule::Untargeted => {
            if let Some(slot) = striker_idx_opt
                .map(|si| arena.strikers[si].role)
                .or(match def.owner {
                    CardOwner::Striker(s) => Some(s),
                    CardOwner::Manager => None,
                })
            {
                if slot == RoleSlot::Goalie && card_has_movement_effect(def) {
                    if !check_reach(slot, MoveTarget::None) {
                        return None;
                    }
                    return goalie_movement_intercept(arena, side, def)
                        .map(|_| (MoveTarget::None, score_candidate(MoveTarget::None, 9.6)));
                }
                if !check_reach(slot, MoveTarget::None) {
                    return None;
                }
                let caster = arena.striker(side, slot);
                let is_offensive_untargeted = match def.effects.first() {
                    Some(
                        CardEffect::MeleeStrike { .. }
                        | CardEffect::SpawnProjectile { .. }
                        | CardEffect::LeapSlam { .. }
                        | CardEffect::DashHit { .. }
                        | CardEffect::SpawnFireRing { .. },
                    ) => true,
                    Some(CardEffect::Blueprint(bp)) => {
                        bp.melee.is_some() || bp.dash.is_some() || bp.projectile.is_some()
                    }
                    _ => false,
                };
                if is_offensive_untargeted {
                    let near_core = caster.pos.distance(arena.core.pos) < 260.0
                        && !matches!(def.effects.first(), Some(CardEffect::SpawnFireRing { .. }));
                    let near_enemy = arena
                        .strikers
                        .iter()
                        .any(|e| e.team == enemy && !e.is_ko() && e.pos.distance(caster.pos) < 250.0);
                    if (!near_core && !near_enemy)
                        || would_blast_core_toward_own_goal(
                            arena,
                            side,
                            caster.pos,
                            def,
                            caster.pos + Vec2::new(fwd * 140.0, 0.0),
                            MoveTarget::None,
                        )
                    {
                        return None;
                    }
                }
                if def.id == CardId::JulietteFirePrison {
                    let enemies_inside = arena
                        .strikers
                        .iter()
                        .filter(|e| {
                            e.team == enemy && !e.is_ko() && e.pos.distance(caster.pos) < 162.0
                        })
                        .count();
                    let ring_already_here = arena.fire_rings.iter().any(|r| {
                        r.owner_team == side && r.center.distance(caster.pos) < 160.0
                    });
                    if enemies_inside == 0
                        || ring_already_here
                        || would_blast_core_toward_own_goal(
                            arena,
                            side,
                            caster.pos,
                            def,
                            caster.pos + Vec2::new(fwd * 140.0, 0.0),
                            MoveTarget::None,
                        )
                    {
                        return None;
                    }
                    let multi_enemies = arena
                        .strikers
                        .iter()
                        .filter(|e| {
                            e.team == enemy && !e.is_ko() && e.pos.distance(caster.pos) < 175.0
                        })
                        .count();
                    let base = if multi_enemies >= 2 { 9.35 } else { 9.05 };
                    return Some((MoveTarget::None, score_candidate(MoveTarget::None, base)));
                }
                if def.id == CardId::JulietteTempoCounter {
                    let cur_tempo = caster.status_stacks(StatusKind::Tempo).round() as u32;
                    if cur_tempo < 2 || caster.has_status(StatusKind::CounterStance) {
                        return None;
                    }
                    let threat_nearby = arena.strikers.iter().any(|e| {
                        e.team == enemy
                            && !e.is_ko()
                            && e.pos.distance(caster.pos) < 205.0
                            && (e.windup_card.is_some()
                                || e.active_dash.is_some()
                                || e.strike_cooldown < 0.35
                                || e.pos.distance(caster.pos) < 140.0)
                    });
                    if !threat_nearby {
                        return None;
                    }
                    return Some((MoveTarget::None, score_candidate(MoveTarget::None, 9.75)));
                }
                if def.id == CardId::KaiBlazingPace {
                    if caster.blazing_trail_remaining > 0.35 {
                        return None;
                    }
                    let near_enemy_420 = arena
                        .strikers
                        .iter()
                        .any(|e| e.team == enemy && !e.is_ko() && e.pos.distance(caster.pos) < 420.0);
                    let near_core = caster.pos.distance(arena.core.pos) < 420.0;
                    if !near_enemy_420 && !near_core {
                        return None;
                    }
                    let close_enemy = arena
                        .strikers
                        .iter()
                        .any(|e| e.team == enemy && !e.is_ko() && e.pos.distance(caster.pos) < 240.0);
                    let base = if close_enemy { 9.12 } else { 8.92 };
                    return Some((MoveTarget::None, score_candidate(MoveTarget::None, base)));
                }
                if def.id == CardId::KaiSprint {
                    if caster.has_status(StatusKind::Haste) {
                        return None;
                    }
                    let near_enemy_650 = arena.strikers.iter().any(|e| {
                        e.team == enemy
                            && !e.is_ko()
                            && !e.is_untargetable()
                            && e.pos.distance(caster.pos) < 650.0
                    });
                    let near_core = caster.pos.distance(arena.core.pos) < 650.0;
                    if !near_enemy_650 && !near_core {
                        return None;
                    }
                    let close_or_contested = caster.pos.distance(arena.core.pos) < 280.0
                        || arena.strikers.iter().any(|e| {
                            e.team == enemy
                                && !e.is_ko()
                                && !e.is_untargetable()
                                && e.pos.distance(caster.pos) < 280.0
                        });
                    let base = if close_or_contested { 9.10 } else { 8.85 };
                    return Some((MoveTarget::None, score_candidate(MoveTarget::None, base)));
                }
                if def.id == CardId::KaiKingsPlan {
                    if caster.has_status(StatusKind::KingsPlan) {
                        return None;
                    }
                    let near_enemy_or_core = caster.pos.distance(arena.core.pos) < 620.0
                        || arena.strikers.iter().any(|e| {
                            e.team == enemy
                                && !e.is_ko()
                                && !e.is_untargetable()
                                && e.pos.distance(caster.pos) < 620.0
                        });
                    if !near_enemy_or_core {
                        return None;
                    }
                    let (_, _, any_at_two, _) =
                        ally_pressure_context(arena, side, slot, caster.pos, 410.0);
                    let base = if any_at_two { 9.95 } else { 9.38 };
                    return Some((MoveTarget::None, score_candidate(MoveTarget::None, base)));
                }
                if def.id == CardId::KaiPickUpThePace {
                    let kings_plan = caster.has_status(StatusKind::KingsPlan);
                    let (in_range, _, _, _) =
                        ally_pressure_context(arena, side, slot, caster.pos, 410.0);
                    if caster.has_status(StatusKind::Haste) && (kings_plan || in_range == 0) {
                        return None;
                    }
                    let near_enemy_or_core = caster.pos.distance(arena.core.pos) < 520.0
                        || arena.strikers.iter().any(|e| {
                            e.team == enemy
                                && !e.is_ko()
                                && !e.is_untargetable()
                                && e.pos.distance(caster.pos) < 520.0
                        });
                    if in_range == 0 && !near_enemy_or_core {
                        return None;
                    }
                    let base = 9.12_f32 + shot_caller_shout_adjustment(arena, caster, 410.0);
                    return Some((MoveTarget::None, score_candidate(MoveTarget::None, base)));
                }
                if def.id == CardId::KaiGetOff {
                    let base = 9.20_f32 + shot_caller_shout_adjustment(arena, caster, 260.0);
                    return Some((MoveTarget::None, score_candidate(MoveTarget::None, base)));
                }
                if def.id == CardId::EstelleHyperAccel
                    && (caster.pos.distance(arena.core.pos) > 260.0
                        || caster.has_status(StatusKind::CoreDynamo))
                {
                    return None;
                }
            }
            let base = match def.id {
                CardId::CoachsOverdrive => 9.3,
                CardId::PowerPlay if open_goal || core_in_offense => 9.0,
                CardId::PowerPlay => 7.6,
                CardId::DefensiveFormation if core_danger => 8.7,
                CardId::DefensiveFormation => 7.1,
                CardId::TacticalPress => 8.1,
                CardId::FlutterFly => 8.2,
                CardId::EstelleHyperAccel | CardId::KaiFlameTempo => 7.5,
                CardId::KaiBlazingPace => 8.95,
                CardId::JulietteFirePrison => 8.5,
                CardId::Brace => {
                    if let Some(slot) = striker_idx_opt
                        .map(|si| arena.strikers[si].role)
                        .or(match def.owner {
                            CardOwner::Striker(s) => Some(s),
                            CardOwner::Manager => None,
                        })
                    {
                        let s = arena.striker(side, slot);
                        if s.stagger / s.derived().max_stagger < 0.65 {
                            8.2
                        } else {
                            4.5
                        }
                    } else {
                        5.0
                    }
                }
                _ => 6.2,
            };
            Some((MoveTarget::None, score_candidate(MoveTarget::None, base)))
        }
        TargetRule::AllyCharacter => {
            let caster_slot = striker_idx_opt
                .map(|si| arena.strikers[si].role)
                .or(match def.owner {
                    CardOwner::Striker(s) => Some(s),
                    CardOwner::Manager => None,
                });
            if matches!(
                def.id,
                CardId::DubuSpicySoondubu | CardId::DubuSoupySoondubu
            ) {
                let c_pos = caster_slot
                    .map(|cs| arena.striker(side, cs).pos)
                    .unwrap_or(Vec2::ZERO);
                let mut best: Option<(MoveTarget, f32)> = None;
                for r in RoleSlot::ALL {
                    let ally = arena.striker(side, r);
                    if ally.is_ko() || !ally.can_eat_food() {
                        continue;
                    }
                    let tgt = MoveTarget::Striker { team: side, slot: r };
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
                            if near_enemy_or_core {
                                9.45
                            } else {
                                9.15
                            }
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
                            if pressured {
                                9.42
                            } else {
                                9.08
                            }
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
                return best;
            }
            let slot = if def.id == CardId::SecondWind {
                RoleSlot::ALL
                    .into_iter()
                    .filter(|r| !arena.striker(side, *r).is_ko())
                    .filter(|r| {
                        caster_slot.is_none_or(|cs| {
                            check_reach(cs, MoveTarget::Striker { team: side, slot: *r })
                        })
                    })
                    .min_by(|a, b| {
                        let sa = arena.striker(side, *a);
                        let sb = arena.striker(side, *b);
                        (sa.stamina / sa.derived().max_stamina)
                            .partial_cmp(&(sb.stamina / sb.derived().max_stamina))
                            .unwrap()
                    })?
            } else {
                [RoleSlot::Striker, RoleSlot::Midfield, RoleSlot::Goalie]
                    .into_iter()
                    .find(|r| {
                        !arena.striker(side, *r).is_ko()
                            && caster_slot.is_none_or(|cs| {
                                check_reach(cs, MoveTarget::Striker { team: side, slot: *r })
                            })
                    })?
            };
            let s = arena.striker(side, slot);
            let base = if def.id == CardId::SecondWind {
                if s.stamina / s.derived().max_stamina < 0.60 {
                    9.0
                } else {
                    7.6
                }
            } else {
                6.5
            };
            let tgt = MoveTarget::Striker { team: side, slot };
            Some((tgt, score_candidate(tgt, base)))
        }
        TargetRule::EnemyCharacter => {
            let caster_slot = striker_idx_opt
                .map(|si| arena.strikers[si].role)
                .or(match def.owner {
                    CardOwner::Striker(s) => Some(s),
                    CardOwner::Manager => None,
                });
            if caster_slot == Some(RoleSlot::Goalie) && card_has_movement_effect(def) {
                return None;
            }
            let mut best: Option<(MoveTarget, f32)> = None;
            for r in RoleSlot::ALL {
                let target_e = arena.striker(enemy, r);
                if target_e.is_ko() || target_e.is_untargetable() {
                    continue;
                }
                let tgt = MoveTarget::Striker { team: enemy, slot: r };
                if let Some(c_slot) = caster_slot {
                    let c_pos = arena.striker(side, c_slot).pos;
                    if !check_reach(c_slot, tgt) {
                        continue;
                    }
                    if def.id == CardId::JulietteGrapple && c_pos.distance(target_e.pos) > 245.0 {
                        continue;
                    }
                    if would_blast_core_toward_own_goal(
                        arena,
                        side,
                        c_pos,
                        def,
                        target_e.pos,
                        tgt,
                    ) {
                        continue;
                    }
                }
                let stag_pct = target_e.stagger / target_e.derived().max_stagger.max(1.0);
                let base = if def.id == CardId::JulietteGrapple {
                    let in_offense = caster_slot.is_some_and(|c_slot| {
                        arena.striker(side, c_slot).has_status(StatusKind::OffenseStance)
                    });
                    if !in_offense {
                        9.15
                    } else if nearest_ko_wall_dir(target_e.pos).1 < 195.0 || stag_pct < 0.55 {
                        9.35
                    } else {
                        8.65
                    }
                } else if def.id == CardId::ExploitOpening {
                    8.4
                } else if stag_pct < 0.55 || target_e.has_status(StatusKind::Staggered) {
                    8.7
                } else {
                    7.2
                };
                let prox_tiebreak = caster_slot
                    .map(|c_slot| {
                        let d = arena.striker(side, c_slot).pos.distance(target_e.pos);
                        (1.0 - (d / 500.0).min(1.0)) * 0.05
                    })
                    .unwrap_or(0.0);
                let scored = score_candidate(tgt, base + prox_tiebreak);
                if best.is_none_or(|(_, b_s)| scored > b_s) {
                    best = Some((tgt, scored));
                }
            }
            best
        }
        TargetRule::CoreOrCharacter => {
            let slot = match striker_idx_opt
                .map(|si| arena.strikers[si].role)
                .or(match def.owner {
                    CardOwner::Striker(s) => Some(s),
                    CardOwner::Manager => None,
                }) {
                Some(s) => s,
                None => return Some((MoveTarget::Core, score_candidate(MoveTarget::Core, 5.0))),
            };

            if slot == RoleSlot::Goalie && card_has_movement_effect(def) {
                if !check_reach(slot, MoveTarget::Core) {
                    return None;
                }
                return goalie_movement_intercept(arena, side, def)
                    .map(|_| (MoveTarget::Core, score_candidate(MoveTarget::Core, 9.6)));
            }

            let caster = arena.striker(side, slot);
            if def.id == CardId::KaiFireWall
                && arena.fire_walls.iter().any(|w| {
                    w.owner_team == side && w.remaining > 0.8 && w.center.distance(caster.pos) < 260.0
                })
            {
                return None;
            }
            if def.id == CardId::EstelleReflectionPrism
                && arena.reflection_prisms.iter().any(|p| {
                    p.owner_team == side && p.remaining > 1.2 && p.pos.distance(caster.pos) < 320.0
                })
            {
                return None;
            }
            if def.id == CardId::EstelleMine
                && arena.stealth_mines.iter().any(|m| {
                    m.owner_team == side && m.pos.distance(caster.pos) < 160.0
                })
            {
                return None;
            }
            let dist_core = caster.pos.distance(arena.core.pos);
            let is_projectile_shot = (matches!(def.category, CardCategory::RangedPlay)
                || def.effects.iter().any(|e| {
                    matches!(
                        e,
                        CardEffect::SpawnProjectile { .. }
                            | CardEffect::MarkingShot { .. }
                            | CardEffect::MarkSeekingBolts { .. }
                            | CardEffect::TrueShotVolley { .. }
                            | CardEffect::AerialSalvo { .. }
                            | CardEffect::SpawnButterflies { .. }
                    )
                }))
                && !def
                    .effects
                    .iter()
                    .any(|e| matches!(e, CardEffect::BlinkAndShoot { .. }));
            let core_forward_shot_ok = if def.id == CardId::EstelleStunBolts
                && (core_danger || arena.core.vel.x * fwd < -160.0)
            {
                true
            } else if is_projectile_shot {
                let c_idx = striker_idx_opt
                    .or_else(|| arena.striker_index(side, slot))
                    .unwrap_or(0);
                let (_, windup) = card_windup_tier_and_secs(def, slot);
                let pred_c = predict_ability_aim_pos(arena, c_idx, def, MoveTarget::Core, windup);
                (arena.core.pos - caster.pos).normalize_or(Vec2::ZERO).x * fwd >= 0.10
                    && (pred_c - caster.pos).normalize_or(Vec2::ZERO).x * fwd >= 0.10
            } else {
                true
            };

            let mut candidates: Vec<(MoveTarget, f32)> = Vec::with_capacity(4);

            // 1. Evaluate MoveTarget::Core candidate
            let skip_core_for_combust = (def.id == CardId::JulietteCombustionKick
                && !open_goal
                && (caster.personal_deck.hand.iter().any(|c| {
                    matches!(
                        c.id,
                        CardId::JulietteFirePunch
                            | CardId::JulietteFireSurge
                            | CardId::JulietteFirePrison
                    )
                }) || (!core_danger
                    && arena.strikers.iter().any(|e| {
                        e.team == enemy
                            && !e.is_ko()
                            && e.status_stacks(StatusKind::Burn) > 0.0
                            && e.pos.distance(caster.pos) < 360.0
                    }))))
                || (def.id == CardId::KaiInfernus
                    && !open_goal
                    && !core_danger
                    && ((caster.personal_deck.hand.iter().any(|c| {
                        matches!(
                            c.id,
                            CardId::KaiFireBarrage
                                | CardId::KaiBlazingPace
                                | CardId::KaiIgnitionZone
                        )
                    }) && arena.strikers.iter().any(|e| {
                        e.team == enemy && !e.is_ko() && e.pos.distance(caster.pos) < 780.0
                    })) || arena.strikers.iter().any(|e| {
                        e.team == enemy
                            && !e.is_ko()
                            && e.status_stacks(StatusKind::Burn) >= 0.9
                            && e.pos.distance(caster.pos) <= 880.0
                    })));
            let aligned_wall_core =
                has_aligned_fire_wall(arena, side, caster.pos, arena.core.pos)
                    || (def.id == CardId::EstelleChargedShot
                        && find_prism_bank_aim(arena, side, caster.pos, arena.core.pos).is_some());
            let skip_core_for_take_aim = def.take_aim
                && !open_goal
                && !core_danger
                && (take_aim_charge < 58.0
                    || (!aligned_wall_core
                        && take_aim_charge < 99.5
                        && caster.stamina < caster.derived().max_stamina - 4.0
                        && !core_in_offense));
            if core_forward_shot_ok
                && !skip_core_for_combust
                && !skip_core_for_take_aim
                && check_reach(slot, MoveTarget::Core)
            {
                let mut core_base: f32 = if def.id == CardId::KaiFireWall {
                    let has_follow_up_shot = caster.personal_deck.hand.iter().any(|c| {
                        matches!(c.id, CardId::KaiMarksmanBolt | CardId::KaiSalvo)
                    }) || caster.stamina >= 24.0;
                    if dist_core < 980.0 && (has_follow_up_shot || core_in_offense || open_goal) {
                        9.32
                    } else if dist_core < 980.0 {
                        8.75
                    } else {
                        5.40
                    }
                } else if def.id == CardId::EstelleReflectionPrism {
                    let has_charged = caster.personal_deck.hand.iter().any(|c| {
                        matches!(c.id, CardId::EstelleChargedShot | CardId::EstelleWarpShot)
                    }) || caster.stamina >= 24.0;
                    if dist_core < 980.0 && (has_charged || core_in_offense || open_goal) {
                        9.26
                    } else if dist_core < 980.0 {
                        8.70
                    } else {
                        5.40
                    }
                } else if def.id == CardId::DubuWallOfTofu {
                    let has_tofu_wall = arena.creations.iter().any(|c| {
                        c.owner_team == side && c.is_tofu_block && c.remaining > 1.0
                    });
                    if has_tofu_wall {
                        4.50
                    } else if core_danger
                        && dist_core < 400.0
                        && (arena.core.pos.x - caster.pos.x) * fwd > -45.0
                    {
                        10.35
                    } else if dist_core < 400.0
                        && arena.core.pos.x * fwd < 120.0
                        && (arena.core.pos.x - caster.pos.x) * fwd > -35.0
                    {
                        9.55
                    } else {
                        5.20
                    }
                } else if def.id == CardId::EstelleMarkingShot {
                    let core_marked = arena.core.is_marked_for(side);
                    let has_followup = caster.personal_deck.hand.iter().any(|c| {
                        matches!(
                            c.id,
                            CardId::EstelleKnockbackBolts
                                | CardId::EstelleStunBolts
                                | CardId::EstelleTrueShot
                        )
                    });
                    if dist_core < 615.0 {
                        if !core_marked && has_followup {
                            9.35
                        } else if !core_marked {
                            8.95
                        } else {
                            8.25
                        }
                    } else {
                        5.80
                    }
                } else if def.id == CardId::EstelleStunBolts {
                    let core_marked = arena.core.is_marked_for(side);
                    let threat_core =
                        arena.core.vel.length() > 450.0 && arena.core.vel.x * fwd < -160.0;
                    if dist_core < 615.0 && (core_danger || threat_core) {
                        11.15
                    } else if dist_core < 615.0 && core_marked {
                        9.15
                    } else if dist_core < 615.0 {
                        8.40
                    } else {
                        5.80
                    }
                } else if def.id == CardId::EstelleTrueShot {
                    let marked_cnt = arena.marked_targets_for(side, caster.pos).len();
                    if dist_core < 1800.0 && marked_cnt >= 1 {
                        9.50 + 0.45 * (marked_cnt as f32).min(3.0)
                    } else if dist_core < 1800.0 {
                        8.75
                    } else {
                        5.80
                    }
                } else if def.id == CardId::DubuTofuSmash {
                    if dist_core < 215.0 {
                        if core_danger || open_goal {
                            11.55
                        } else {
                            9.35
                        }
                    } else {
                        6.10
                    }
                } else {
                    match def.category {
                        CardCategory::StrikePlay => {
                            if dist_core < 270.0 { 8.80 } else { 6.20 }
                        }
                        CardCategory::TempoPlay => {
                            if dist_core < 290.0 { 8.75 } else { 6.30 }
                        }
                        CardCategory::RushPlay => {
                            if dist_core < 420.0 { 8.55 } else { 6.60 }
                        }
                        CardCategory::RangedPlay => {
                            if dist_core < 680.0 { 8.40 } else { 6.10 }
                        }
                        CardCategory::DefensePlay => {
                            if arena.core.pos.x * fwd < 0.0 { 8.40 } else { 5.40 }
                        }
                        _ => 6.40,
                    }
                };
                if slot == RoleSlot::Goalie
                    && !core_danger
                    && caster.strike_cooldown <= 0.18
                    && matches!(
                        def.effects.first(),
                        Some(
                            CardEffect::SpawnProjectile { .. }
                                | CardEffect::MarkingShot { .. }
                                | CardEffect::MarkSeekingBolts {
                                    stop_core_dead: false,
                                    ..
                                }
                                | CardEffect::FanOfIceVolley { .. }
                                | CardEffect::InstantBeam { .. }
                                | CardEffect::DashHit { .. }
                                | CardEffect::FrostLanceStab { .. }
                        )
                    )
                {
                    let line_dir = (arena.core.pos - caster.pos).normalize_or(Vec2::new(fwd, 0.0));
                    if !ray_segment_clear_of_enemies(
                        arena,
                        enemy,
                        arena.core.pos,
                        arena.core.pos + line_dir * 420.0,
                        28.0,
                    ) {
                        core_base -= 2.40;
                    }
                }
                if (slot == RoleSlot::Goalie && core_danger)
                    || (core_danger && matches!(def.category, CardCategory::DefensePlay))
                {
                    core_base = core_base.max(11.60);
                }
                let max_shot_dist = match def.id {
                    CardId::KaiSalvo | CardId::EstelleFanOfIce | CardId::EstelleTrueShot => 1650.0,
                    CardId::KaiMarksmanBolt
                    | CardId::EstelleChargedShot
                    | CardId::EstelleFrigidBeam => 960.0,
                    CardId::EstelleWarpShot => 1220.0,
                    CardId::EstelleMarkingShot
                    | CardId::EstelleKnockbackBolts
                    | CardId::EstelleStunBolts => 615.0,
                    _ if matches!(def.category, CardCategory::RangedPlay) => 640.0,
                    _ if matches!(
                        def.effects.first(),
                        Some(CardEffect::MeleeStrike { .. } | CardEffect::FrostLanceStab { .. })
                    ) =>
                    {
                        210.0
                    }
                    _ => 440.0,
                };
                if open_goal
                    && matches!(
                        def.category,
                        CardCategory::RangedPlay
                            | CardCategory::StrikePlay
                            | CardCategory::RushPlay
                            | CardCategory::TempoPlay
                    )
                    && dist_core < max_shot_dist
                {
                    core_base = core_base.max(11.35);
                } else if core_in_offense
                    && caster.id != StrikerId::Juliette
                    && matches!(
                        def.category,
                        CardCategory::RangedPlay
                            | CardCategory::StrikePlay
                            | CardCategory::RushPlay
                            | CardCategory::TempoPlay
                    )
                    && dist_core < max_shot_dist
                {
                    core_base = core_base.max(9.50);
                } else if caster.id == StrikerId::Juliette
                    && dist_core < 215.0
                    && (core_in_offense || arena.core.pos.x * fwd < -190.0)
                    && matches!(
                        def.id,
                        CardId::JulietteFirePunch
                            | CardId::JulietteFireSurge
                            | CardId::JulietteTempoKick
                            | CardId::JulietteForcePalm
                            | CardId::JulietteDashKick
                    )
                {
                    core_base = core_base.max(9.40);
                } else if def.id == CardId::JulietteFlurry
                    && dist_core < 215.0
                    && core_in_offense
                    && caster.status_stacks(StatusKind::Tempo).round() as u32 >= 3
                {
                    core_base = core_base.max(9.85);
                }
                if def.take_aim {
                    core_base += if take_aim_charge >= 99.5 {
                        0.95
                    } else {
                        (take_aim_charge / 100.0) * 0.45
                    };
                }
                if aligned_wall_core
                    && matches!(def.id, CardId::KaiMarksmanBolt | CardId::KaiSalvo)
                {
                    core_base += if def.id == CardId::KaiSalvo { 0.50 } else { 0.45 };
                }
                if def.id == CardId::KaiCalledShot {
                    core_base += shot_caller_shout_adjustment(arena, caster, 380.0);
                }
                candidates.push((MoveTarget::Core, core_base));
            }

            // 2. Evaluate all valid enemy Striker candidates
            for e in &arena.strikers {
                if e.team != enemy || e.is_ko() || e.is_untargetable() {
                    continue;
                }
                let tgt = MoveTarget::Striker {
                    team: enemy,
                    slot: e.role,
                };
                if !check_reach(slot, tgt) {
                    continue;
                }
                if would_blast_core_toward_own_goal(arena, side, caster.pos, def, e.pos, tgt) {
                    continue;
                }
                if let Some(enemy_base) =
                    score_enemy_candidate_for_striker(arena, caster, def, e, take_aim_charge)
                {
                    candidates.push((tgt, enemy_base));
                }
            }

            candidates
                .into_iter()
                .map(|(t, base)| (t, score_candidate(t, base)))
                .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        }
    }
}
