#[allow(unused_imports)]
use super::*;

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
        && target == MoveTarget::Core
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
        Some(CardEffect::SpawnButterflies { .. }) => (1320.0, 30.0),
        Some(CardEffect::DashHit { speed, .. }) => ((*speed * mob_mult).max(200.0), 0.0),
        Some(CardEffect::IceDualWarp { .. }) => (1150.0, 26.0),
        Some(CardEffect::LeapSlam { .. }) => (960.0, 0.0),
        Some(CardEffect::Blueprint(bp)) => {
            if let Some(ref p) = bp.projectile {
                (p.speed, 32.0)
            } else if let Some(ref d) = bp.dash {
                ((d.speed * mob_mult).max(200.0), 0.0)
            } else if bp.leap.is_some() {
                (900.0, 0.0)
            } else {
                (f32::INFINITY, 0.0)
            }
        }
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
    _wit_factor: f32,
) -> Vec2 {
    if arena.core.vel.length_squared() < 1.0 {
        return arena.core.pos;
    }
    let spd = move_speed.max(120.0);
    let mut best = predict_core_trajectory(arena, 0.16);
    let mut best_margin = f32::MAX;
    for t in [0.08_f32, 0.18, 0.30, 0.44, 0.60] {
        let h = t;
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
        | CardEffect::WarpChargedShot { .. }
        | CardEffect::IceDualWarp { .. } => true,
        CardEffect::Blueprint(bp) => bp.has_movement_effect(),
        _ => false,
    })
}

/// Computes the Goalie's defensive-plane crossing point (`guard_x`, wall-bounced `y`) for
/// threatening incoming shots, returning `None` if no movement ability is needed.
pub fn goalie_movement_intercept(
    arena: &ArenaState,
    side: TeamSide,
    _def: &crate::cards::CardDef,
) -> Option<Vec2> {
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
pub(crate) fn primary_core_chaser_role(arena: &ArenaState, team: TeamSide) -> Option<RoleSlot> {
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
pub(crate) fn is_target_in_cast_reach(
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
        let max_goalie_reach_x: f32 = if arena.is_goal_open(side) { -480.0 } else { -310.0 };
        let allowed_ranged_or_util = match def.effects.first() {
            Some(
                CardEffect::InstantBeam { .. }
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
                | CardEffect::ThrowSoondubu { .. }
                | CardEffect::SpawnTofuWall { .. }
                | CardEffect::ApplyAllyStatus { .. },
            ) => true,
            Some(CardEffect::Blueprint(bp)) => {
                bp.projectile.is_some()
                    || bp.ally_status.is_some()
                    || bp.spawn.is_some()
            }
            _ => false,
        };
        if raw_t.x * fwd > max_goalie_reach_x && !allowed_ranged_or_util {
            return false;
        }
        if matches!(
            def.id,
            crate::cards::CardId::DubuRoll
                | crate::cards::CardId::DubuButtBounce
                | crate::cards::CardId::DubuPinball
                | crate::cards::CardId::XLeap
                | crate::cards::CardId::XBullLunge
                | crate::cards::CardId::XDeathcharge
                | crate::cards::CardId::JulietteFireSurge
                | crate::cards::CardId::JulietteTempoKick
                | crate::cards::CardId::JulietteDashKick
                | crate::cards::CardId::JulietteSlamDown
                | crate::cards::CardId::BasicDash
                | crate::cards::CardId::QuickDash
                | crate::cards::CardId::BodyCheck
        ) {
            if matches!(target, MoveTarget::Striker { .. }) && raw_t.x * fwd > -220.0 {
                return false;
            }
            if target == MoveTarget::Core
                && !(arena.core.pos.x * fwd < -225.0
                    || goalie_movement_intercept(arena, side, def).is_some())
            {
                return false;
            }
        }
    }

    match def.effects.first() {
        Some(CardEffect::MeleeStrike { range, .. }) => dist <= range * 1.35 + t_rad + 75.0,
        Some(CardEffect::FrostLanceStab { range, .. }) => dist <= range * 1.35 + t_rad + 75.0,
        Some(CardEffect::DashHit { distance, .. }) => dist <= distance * mob_mult + t_rad + 110.0,
        Some(CardEffect::LeapSlam { radius, .. }) => dist <= 320.0 * mob_mult + radius * 0.6,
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
        Some(CardEffect::InstantBeam { range, .. }) => {
            if def.id == crate::cards::CardId::EstelleChargedShot
                && super::estelle::find_prism_bank_aim(arena, side, caster.pos, raw_t).is_some()
            {
                dist <= 1780.0 + t_rad
            } else {
                dist <= range * 1.05 + t_rad
            }
        }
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
        Some(CardEffect::ThrowSoondubu { range, .. }) => dist <= range + t_rad + 60.0,
        Some(CardEffect::SpawnTofuWall { range, .. }) => dist <= range + t_rad + 80.0,
        Some(CardEffect::TofuSmashDouble { range, .. }) => dist <= range * 1.35 + t_rad + 75.0,
        Some(CardEffect::TempoFlurry { kick_radius, .. }) => dist <= kick_radius * 1.65 + t_rad + 100.0,
        Some(CardEffect::JudoGrapple { range, .. }) => dist <= range * 1.30 + t_rad + 65.0,
        Some(CardEffect::Blueprint(bp)) => dist <= bp.effective_reach_for_striker(caster, t_rad),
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

