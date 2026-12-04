#[allow(unused_imports)]
use super::*;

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
                                CardEffect::ThrowSoondubu { .. }
                                    | CardEffect::SpawnTofuWall { .. }
                            )
                        )
                        && !def.effects.first().is_some_and(|e| {
                            matches!(e, CardEffect::Blueprint(bp) if bp.spawn.is_some())
                        }) =>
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
    let mut desired_vel = if to_target.length() > 10.0 {
        to_target.normalize() * (derived.move_speed * speed_mult)
    } else {
        Vec2::ZERO
    };
    if desired_vel.length_squared() > 1.0 && !arena.creations.is_empty() {
        let dir = desired_vel.normalize();
        let mut slide = Vec2::ZERO;
        for c in &arena.creations {
            if c.remaining <= 0.0 {
                continue;
            }
            if c.is_tofu_block && !c.is_rock_tofu && c.edible_heal > 0.0 && c.owner_team == s.team {
                continue;
            }
            let to_c = c.pos - s.pos;
            let dist = to_c.length();
            let avoid_r = derived.radius + c.radius + 16.0;
            if dist < avoid_r + 44.0 && dist > 1e-3 {
                let away = -to_c / dist;
                if dir.dot(to_c / dist) > 0.15 {
                    let perp = Vec2::new(-away.y, away.x);
                    let side_sign = if (target_pos - c.pos).dot(perp) >= 0.0 {
                        1.0
                    } else {
                        -1.0
                    };
                    let weight = ((avoid_r + 44.0 - dist) / 44.0).clamp(0.0, 1.0);
                    slide += (perp * side_sign * 0.85 + away * 0.35) * weight;
                }
            }
        }
        if slide.length_squared() > 1e-4 {
            desired_vel = (dir + slide).normalize_or(dir) * (derived.move_speed * speed_mult);
        }
    }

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

pub(crate) fn default_role_target(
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
                    && !(d.pos.distance(s.pos) < 95.0
                        && core.pos.x * fwd > 60.0
                        && core.vel.x * fwd >= -60.0)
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
    if s.role != RoleSlot::Goalie && low_vitality {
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
                        || (s.stagger < s.derived().max_stagger * 0.40
                            && core.pos.x * fwd > 140.0
                            && c.pos.distance(s.pos) < 90.0))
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
                let react_lead = 0.20;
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
                let react_lead = 0.25;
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
    let should_flank = prefers_ko_flank_for_striker(s)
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
                    && (prefers_ko_flank_for_striker(s)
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

        let kai_has_proj = s.has_status(StatusKind::TakeAim)
            || s.windup_card.is_some()
            || s.personal_deck.hand.iter().any(|c| {
                matches!(
                    c.id,
                    CardId::KaiMarksmanBolt | CardId::KaiSalvo | CardId::KaiFireBarrage
                )
            });

        if let Some(orb) = nearby_orb {
            orb.pos
        } else if !core_danger
            && derived.wit_factor >= 0.42
            && s.id == StrikerId::Kai
            && kai_has_proj
            && arena.fire_walls.iter().any(|w| {
                w.owner_team == s.team
                    && w.remaining > 0.6
                    && w.center.distance(s.pos) < 420.0
                    && (core.pos.x - w.center.x) * fwd > -60.0
            })
        {
            let w = arena
                .fire_walls
                .iter()
                .filter(|w| {
                    w.owner_team == s.team
                        && w.remaining > 0.6
                        && w.center.distance(s.pos) < 420.0
                        && (core.pos.x - w.center.x) * fwd > -60.0
                })
                .min_by(|a, b| {
                    a.center
                        .distance_squared(s.pos)
                        .total_cmp(&b.center.distance_squared(s.pos))
                })
                .unwrap();
            let mut fire_axis = (core.pos - w.center).normalize_or(Vec2::new(fwd, 0.0));
            if fire_axis.x * fwd < -0.15 {
                fire_axis = w.normal;
            }
            w.center - fire_axis * 155.0
        } else if !core_danger
            && derived.wit_factor >= 0.42
            && s.id == StrikerId::Estelle
            && arena.reflection_prisms.iter().any(|p| {
                p.owner_team == s.team
                    && p.remaining > 0.8
                    && p.pos.distance(s.pos) < 520.0
                    && (core.pos.x - p.pos.x) * fwd > -80.0
            })
        {
            let p = arena
                .reflection_prisms
                .iter()
                .filter(|p| {
                    p.owner_team == s.team
                        && p.remaining > 0.8
                        && p.pos.distance(s.pos) < 520.0
                        && (core.pos.x - p.pos.x) * fwd > -80.0
                })
                .min_by(|a, b| {
                    a.pos
                        .distance_squared(s.pos)
                        .total_cmp(&b.pos.distance_squared(s.pos))
                })
                .unwrap();
            let r_target = ((core.pos - p.pos).normalize_or(p.out_dir) * 0.50 + p.out_dir * 0.50)
                .normalize_or(p.out_dir);
            let i_ideal = (r_target - 2.0 * r_target.dot(p.facet_normal) * p.facet_normal)
                .normalize_or(Vec2::new(fwd, 0.0));
            p.pos - i_ideal * 220.0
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
pub(crate) fn wrap_behind_core_pocket(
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

pub(crate) fn ray_segment_clear_of_enemies(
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

pub(crate) fn evaluate_tactical_pass_dir(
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
        let ally_recv = predict_striker_pos(arena, ally_idx, t_pass);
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

pub(crate) fn trace_clear_lane_clearance(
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

pub(crate) fn choose_goalie_clear_or_pass_dir(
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
        let ally_recv = predict_striker_pos(arena, ally_idx, t_pass);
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
            let dot_origin = if incoming_origin_dir.length_squared() > 0.1 {
                p_dir.dot(incoming_origin_dir)
            } else {
                0.0
            };
            if margin >= 18.0 && dot_shooter < 0.52 && dot_origin < 0.58 {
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
    let nearest_enemy_y = arena
        .strikers
        .iter()
        .filter(|e| e.team == enemy && !e.is_ko())
        .min_by(|a, b| {
            a.pos
                .distance_squared(core_pos)
                .total_cmp(&b.pos.distance_squared(core_pos))
        })
        .map(|e| e.pos.y)
        .unwrap_or(0.0);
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
            6.2 * ((cand_dir.dot(to_last_enemy_touch) - 0.25) / 0.75).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let origin_pen = if incoming_origin_dir.length_squared() > 0.1 {
            4.5 * ((cand_dir.dot(incoming_origin_dir) - 0.30) / 0.70).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let cross_wing_bonus = if nearest_enemy_y.abs() > 35.0
            && cand_dir.y * nearest_enemy_y < -0.05
        {
            0.95 * (0.45 + 0.55 * wit_factor)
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
        let tact_w = 0.45 + 0.55 * wit_factor;
        let sc = (min_margin.clamp(-220.0, 220.0) * 0.024
            + ((end_pos.x - core_pos.x) * fwd) * 0.0045
            - if min_margin < 0.0 { 4.5 } else { 0.0 }
            - shooter_pen
            - origin_pen
            + cross_wing_bonus
            + ally_space_bonus)
            * tact_w;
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
            let p = g.pos + g.vel * t_shot;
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

