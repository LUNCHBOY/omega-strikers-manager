#[allow(unused_imports)]
use super::*;

/// Launches the Core in `dir` with `speed` (for aimed Basic Strikes), preventing accidental own-goal shots.
pub fn strike_core(
    arena: &mut ArenaState,
    striker_idx: usize,
    dir: Vec2,
    speed: f32,
    energy_gain: f32,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) {
    strike_core_raw(arena, striker_idx, dir, speed, energy_gain, true, step_num, events);
}

/// Launches the Core strictly along `dir` (the attack's true physical vector) without forward clamping.
pub fn strike_core_along_attack(
    arena: &mut ArenaState,
    striker_idx: usize,
    dir: Vec2,
    speed: f32,
    energy_gain: f32,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) {
    strike_core_raw(arena, striker_idx, dir, speed, energy_gain, false, step_num, events);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn strike_core_raw(
    arena: &mut ArenaState,
    striker_idx: usize,
    dir: Vec2,
    speed: f32,
    energy_gain: f32,
    clamp_forward: bool,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) {
    let striker_team = arena.strikers[striker_idx].team;
    let striker_role = arena.strikers[striker_idx].role;
    let striker_name = arena.strikers[striker_idx].name.clone();
    let striker_pos = arena.strikers[striker_idx].pos;

    if arena.core.flame_charge_timer > 0.0 {
        if let Some((flame_team, flame_slot)) = arena.core.last_touched_by {
            if flame_team != striker_team {
                arena.core.flame_charge_timer = 0.0;
                trigger_burn_splash(
                    arena,
                    flame_team,
                    flame_slot,
                    arena.core.pos,
                    130.0,
                    45.0,
                    1.5,
                    step_num,
                    events,
                );
            }
        }
    }

    let has_wildfire = arena.strikers[striker_idx].status_stacks(StatusKind::WildfireAura) > 0.0;
    let has_dynamo = arena.strikers[striker_idx].has_status(StatusKind::CoreDynamo);
    let has_overclock = arena.strikers[striker_idx].has_awakening(AwakeningId::CoreOverclock);
    let has_curve = arena.strikers[striker_idx].has_awakening(AwakeningId::CurvedTrajectory);
    let mut effective_speed = speed;
    if arena.strikers[striker_idx].last_cast_upgraded {
        effective_speed *= 1.10;
    }
    if let Some(pt) = arena.point_tactic(striker_team) {
        match pt.card_id {
            crate::cards::CardId::TacticalPress | crate::cards::CardId::PowerPlay => {
                effective_speed *= 1.10;
            }
            crate::cards::CardId::CoachBreakaway => {
                effective_speed *= 1.14;
            }
            crate::cards::CardId::DuoTwinBlitz | crate::cards::CardId::DuoCrossfireVolley => {
                effective_speed *= 1.15;
            }
            _ => {}
        }
    }

    if has_wildfire {
        arena.core.flame_charge_timer = arena.core.flame_charge_timer.max(4.0);
    }
    if has_overclock {
        effective_speed *= 1.15;
        arena.core.spin_boost_timer = arena.core.spin_boost_timer.max(2.0);
    }
    if !clamp_forward && speed >= 960.0 {
        arena.core.accel_timer = arena.core.accel_timer.max(1.5);
    }
    if has_curve {
        let enemy_goalie_y = arena
            .striker_index(striker_team.opposite(), RoleSlot::Goalie)
            .map(|i| arena.strikers[i].pos.y)
            .unwrap_or(0.0);
        let sign = if enemy_goalie_y >= 0.0 { -1.0 } else { 1.0 };
        arena.core.curve_spin = sign * striker_team.forward_x() * 480.0;
        arena.core.accel_timer = arena.core.accel_timer.max(1.5);
    }
    if has_dynamo {
        arena.strikers[striker_idx]
            .statuses
            .retain(|st| st.kind != StatusKind::CoreDynamo);
        effective_speed *= 1.28;
        arena.core.spin_boost_timer = arena.core.spin_boost_timer.max(3.5);
        arena.core.overcharge_pierce = true;
        events.push(SimEvent {
            step: step_num,
            message: format!("{} unleashes CORE DYNAMO! (+Spin & Pierce)", striker_name),
            world_pos: Some(arena.core.pos),
            tag: EventTag::Info,
        });
    }

    let mut norm_dir = if dir.length_squared() > 1e-5 {
        dir.normalize()
    } else {
        Vec2::new(striker_team.forward_x(), 0.0)
    };
    let fwd_x = striker_team.forward_x();
    if clamp_forward && norm_dir.x * fwd_x < 0.05 {
        let sign_y = if norm_dir.y >= 0.0 { 1.0 } else { -1.0 };
        norm_dir = Vec2::new(fwd_x * 0.09, sign_y * 0.9959).normalize();
    }

    let phys = crate::data_db::physics_config();
    let inward_x = -striker_team.forward_x();
    let is_defensive_zone = striker_pos.x * striker_team.forward_x() < -320.0;
    let core_was_threatening = arena.core.vel.x * inward_x > 160.0;
    let redirecting_out = norm_dir.x * striker_team.forward_x() > 0.2;
    let is_save = striker_role == RoleSlot::Goalie
        && is_defensive_zone
        && core_was_threatening
        && redirecting_out;
    if is_save {
        arena.strikers[striker_idx].contribution.saves += 1;
        arena.strikers[striker_idx].xp_in_match += 12;
        events.push(SimEvent {
            step: step_num,
            message: format!("SAVE by {}!", striker_name),
            world_pos: Some(striker_pos),
            tag: EventTag::CoreStrike,
        });
    }

    let cleared_possession =
        norm_dir.x * striker_team.forward_x() > 0.22 && effective_speed >= 250.0;
    let prev_ally_slot = arena
        .core
        .last_touched_by
        .filter(|&(t, sl)| t == striker_team && sl != striker_role)
        .map(|(_, sl)| sl);
    arena
        .core
        .record_touch(striker_team, striker_role, cleared_possession);
    if let Some(prev_slot) = prev_ally_slot {
        try_trigger_pair_bond(arena, striker_team, striker_role, prev_slot, step_num, events);
    }

    let clamped_speed = (effective_speed * if arena.overtime_active { 1.22 } else { 1.0 })
        .min(phys.max_core_speed);
    arena.core.last_strike_by = Some((striker_team, norm_dir));
    arena.core.vel = norm_dir * clamped_speed;

    let core_pos = arena.core.pos;
    arena.beams.push(BeamFlash {
        from: striker_pos,
        to: core_pos + norm_dir * 54.0,
        width: 38.0,
        team: striker_team,
        style: BeamStyle::CoreStrikeArc,
        card_id: None,
        remaining: 0.20,
        max_duration: 0.20,
    });

    let s = &mut arena.strikers[striker_idx];
    s.facing = norm_dir;
    s.contribution.core_strikes += 1;
    s.energy = (s.energy + energy_gain).min(100.0);
}

pub(crate) fn distance_point_to_segment(p: Vec2, a: Vec2, b: Vec2) -> (f32, Vec2) {
    let ab = b - a;
    let len_sq = ab.length_squared();
    if len_sq < 1e-5 {
        return (p.distance(a), a);
    }
    let t = ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0);
    let closest = a + ab * t;
    (p.distance(closest), closest)
}

pub fn apply_beam_or_cone(
    arena: &mut ArenaState,
    caster_idx: usize,
    dir: Vec2,
    range: f32,
    half_width: f32,
    damage: f32,
    knockback: f32,
    core_speed: f32,
    is_radial: bool,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) -> bool {
    execute_melee_with_mod(
        arena,
        caster_idx,
        dir,
        range,
        half_width,
        damage,
        knockback,
        core_speed,
        is_radial,
        StrikeMod::default(),
        step_num,
        events,
    )
}

pub fn execute_melee_with_mod(
    arena: &mut ArenaState,
    caster_idx: usize,
    dir: Vec2,
    range: f32,
    half_width: f32,
    damage: f32,
    knockback: f32,
    core_speed: f32,
    is_radial: bool,
    strike_mod: StrikeMod,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) -> bool {
    let origin = arena.strikers[caster_idx].pos;
    let mut hit_enemies = [false; 12];
    let mut hit_core = false;
    execute_melee_with_mod_from_origin(
        arena,
        caster_idx,
        origin,
        dir,
        range,
        half_width,
        damage,
        knockback,
        core_speed,
        is_radial,
        strike_mod,
        &mut hit_enemies,
        &mut hit_core,
        step_num,
        events,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn execute_melee_with_mod_at_origin(
    arena: &mut ArenaState,
    caster_idx: usize,
    origin: Vec2,
    dir: Vec2,
    range: f32,
    half_width: f32,
    damage: f32,
    knockback: f32,
    core_speed: f32,
    is_radial: bool,
    strike_mod: StrikeMod,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) -> bool {
    let mut hit_enemies = [false; 12];
    let mut hit_core = false;
    execute_melee_with_mod_from_origin(
        arena,
        caster_idx,
        origin,
        dir,
        range,
        half_width,
        damage,
        knockback,
        core_speed,
        is_radial,
        strike_mod,
        &mut hit_enemies,
        &mut hit_core,
        step_num,
        events,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn execute_melee_counting_hits(
    arena: &mut ArenaState,
    caster_idx: usize,
    dir: Vec2,
    range: f32,
    half_width: f32,
    damage: f32,
    knockback: f32,
    core_speed: f32,
    is_radial: bool,
    strike_mod: StrikeMod,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) -> u32 {
    let origin = arena.strikers[caster_idx].pos;
    let mut hit_enemies = [false; 12];
    let mut hit_core = false;
    let _ = execute_melee_with_mod_from_origin(
        arena,
        caster_idx,
        origin,
        dir,
        range,
        half_width,
        damage,
        knockback,
        core_speed,
        is_radial,
        strike_mod,
        &mut hit_enemies,
        &mut hit_core,
        step_num,
        events,
    );
    hit_enemies.iter().filter(|&&h| h).count() as u32 + if hit_core { 1 } else { 0 }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn execute_melee_with_mod_from_origin(
    arena: &mut ArenaState,
    caster_idx: usize,
    origin: Vec2,
    dir: Vec2,
    range: f32,
    half_width: f32,
    damage: f32,
    knockback: f32,
    core_speed: f32,
    is_radial: bool,
    strike_mod: StrikeMod,
    already_hit_enemies: &mut [bool; 12],
    already_hit_core: &mut bool,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) -> bool {
    let caster_team = arena.strikers[caster_idx].team;
    let caster_slot = arena.strikers[caster_idx].role;
    let caster_pos = origin;
    let caster_d = arena.strikers[caster_idx].derived();
    let pow_mult = caster_d.power_mult;
    let caster_missing = (1.0 - (arena.strikers[caster_idx].stagger / caster_d.max_stagger).clamp(0.0, 1.0)).max(0.0);
    let caster_slayer = arena.strikers[caster_idx].slayer_stacks as f32;
    let caster_guard = arena.strikers[caster_idx].guard;
    let chill_thresh = if arena.strikers[caster_idx].has_awakening(AwakeningId::AbsoluteZero) {
        4.0
    } else {
        5.0
    };
    let buffed_allies = arena
        .strikers
        .iter()
        .filter(|ally| {
            ally.team == caster_team
                && ally.role != caster_slot
                && !ally.is_ko()
                && (ally.has_status(StatusKind::Haste)
                    || ally.has_status(StatusKind::Empowered)
                    || ally.has_status(StatusKind::Supercharged)
                    || ally.has_status(StatusKind::Shielded)
                    || ally.has_status(StatusKind::WildfireAura))
        })
        .count() as f32;

    let norm_dir = if dir.length_squared() > 1e-5 {
        dir.normalize()
    } else {
        Vec2::new(caster_team.forward_x(), 0.0)
    };
    let end = caster_pos + norm_dir * range;
    let hits = strike_mod.hits.max(1);
    let mut any_enemy_hit = false;
    let mut hit_burned_enemy = false;
    let mut sweetspot_hit = false;
    let eff_lifesteal = strike_mod.lifesteal + strike_mod.blood_rage_lifesteal_max * caster_missing;

    for i in 0..arena.strikers.len() {
        if arena.strikers[i].team == caster_team
            || arena.strikers[i].is_ko()
            || arena.strikers[i].is_untargetable()
            || arena.strikers[i].airborne_height() > 24.0
            || (i < already_hit_enemies.len() && already_hit_enemies[i])
        {
            continue;
        }
        let enemy_pos = arena.strikers[i].pos;
        let enemy_rad = arena.strikers[i].derived().radius;
        let in_zone = if is_radial {
            enemy_pos.distance(caster_pos) <= range + enemy_rad
        } else if strike_mod.front_arc_180 {
            let rel = enemy_pos - caster_pos;
            rel.length() <= range + enemy_rad
                && rel.normalize_or(norm_dir).dot(norm_dir) >= -0.05
        } else {
            let (dist, _) = distance_point_to_segment(enemy_pos, caster_pos, end);
            dist <= half_width + enemy_rad
        };
        if !in_zone {
            continue;
        }
        if i < already_hit_enemies.len() {
            already_hit_enemies[i] = true;
        }

        let kb_dir = if is_radial {
            let d = enemy_pos - caster_pos;
            if d.length_squared() > 1e-4 {
                d.normalize()
            } else {
                norm_dir
            }
        } else {
            let phys = (enemy_pos - caster_pos).normalize_or(norm_dir);
            (phys * 0.65 + norm_dir * 0.35).normalize_or(norm_dir)
        };

        let dist_to_enemy = caster_pos.distance(enemy_pos);
        let mut mod_mult = 1.0_f32;
        if strike_mod.close_range_mult > 0.0 && dist_to_enemy <= 230.0 {
            mod_mult += strike_mod.close_range_mult;
        }
        if strike_mod.long_range_mult > 0.0 && dist_to_enemy >= 340.0 {
            mod_mult += strike_mod.long_range_mult;
        }
        if strike_mod.missing_hp_mult > 0.0 {
            mod_mult += strike_mod.missing_hp_mult * caster_missing;
        }

        let mut dmg_mult = mod_mult;
        if is_radial && strike_mod.edge_sweetspot_dmg_mult > 1.0 && dist_to_enemy >= range * 0.56 {
            dmg_mult *= strike_mod.edge_sweetspot_dmg_mult;
        }
        let mut kb_mult = mod_mult;
        if strike_mod.blood_rage_kb_mult > 0.0 {
            kb_mult *= 1.0 + strike_mod.blood_rage_kb_mult * caster_missing;
        }
        let in_close_sweetspot =
            strike_mod.close_sweetspot_dist > 0.0 && dist_to_enemy <= strike_mod.close_sweetspot_dist;
        if in_close_sweetspot && strike_mod.close_sweetspot_kb_mult > 1.0 {
            kb_mult *= strike_mod.close_sweetspot_kb_mult;
        }

        let target_burn = arena.strikers[i].status_stacks(StatusKind::Burn);
        let mut landed_this_enemy = false;
        let mut total_enemy_dmg = 0.0_f32;
        for h in 0..hits {
            let caster_combo = arena.strikers[caster_idx].combo_hits as f32;
            let hit_dmg = damage * dmg_mult
                + if h == 0 {
                    target_burn * strike_mod.bonus_dmg_per_burn
                        + caster_slayer * strike_mod.per_slayer_dmg
                        + buffed_allies * strike_mod.per_buffed_ally_dmg
                        + caster_guard * strike_mod.guard_dmg_scale
                } else {
                    0.0
                }
                + caster_combo * strike_mod.bonus_dmg_per_combo;
            let hit_kb = if h + 1 == hits {
                knockback * kb_mult
                    + target_burn * strike_mod.bonus_kb_per_burn
                    + caster_slayer * strike_mod.per_slayer_kb
                    + caster_guard * (strike_mod.guard_dmg_scale * 0.8)
            } else {
                knockback * 0.22
            };
            if apply_hit_to_striker_ext(
                arena,
                i,
                Some((caster_team, caster_slot)),
                hit_dmg,
                hit_kb,
                kb_dir,
                false,
                strike_mod.combust_on_hit && h == 0,
                step_num,
                events,
            ) {
                landed_this_enemy = true;
                any_enemy_hit = true;
                if in_close_sweetspot {
                    sweetspot_hit = true;
                }
                total_enemy_dmg += hit_dmg * pow_mult;
                if strike_mod.burn_on_hit > 0.0 {
                    arena.strikers[i].add_burn(strike_mod.burn_on_hit, 5.0);
                }
                if strike_mod.chill_on_hit > 0.0 {
                    if arena.strikers[i].add_chill(strike_mod.chill_on_hit, 6.0, chill_thresh) {
                        events.push(SimEvent {
                            step: step_num,
                            message: format!("{} FROZEN!", arena.strikers[i].name),
                            world_pos: Some(enemy_pos),
                            tag: EventTag::Info,
                        });
                    }
                }
            }
        }

        if landed_this_enemy {
            if strike_mod.resonance_in_offense
                && arena.strikers[caster_idx].has_status(StatusKind::OffenseStance)
            {
                arena.strikers[i].add_status(StatusKind::Resonance, 2.2, 1.0);
                arena.strikers[i].resonance_source = Some((caster_team, caster_slot));
                let v_name = arena.strikers[i].name.clone();
                events.push(SimEvent {
                    step: step_num,
                    message: format!("RESONANCE on {}!", v_name),
                    world_pos: Some(enemy_pos),
                    tag: EventTag::Info,
                });
            }
            if strike_mod.drain_enemy_stamina > 0.0 {
                let d = strike_mod.drain_enemy_stamina;
                arena.strikers[i].stamina = (arena.strikers[i].stamina - d).max(0.0);
                let max_stam = arena.strikers[caster_idx].derived().max_stamina;
                arena.strikers[caster_idx].stamina =
                    (arena.strikers[caster_idx].stamina + d * 0.6).min(max_stam);
            }
            if eff_lifesteal > 0.0 {
                let heal = total_enemy_dmg * eff_lifesteal;
                let max_stag = arena.strikers[caster_idx].derived().max_stagger;
                arena.strikers[caster_idx].stagger =
                    (arena.strikers[caster_idx].stagger + heal).min(max_stag);
            }
            if strike_mod.stun_on_hit > 0.0
                && !arena.strikers[i].has_status(StatusKind::StatusImmune)
                && !arena.strikers[i].has_status(StatusKind::Unstoppable)
            {
                arena.strikers[i].hitstun_timer =
                    arena.strikers[i].hitstun_timer.max(strike_mod.stun_on_hit);
                let _ = arena.strikers[i].interrupt_armed_moves();
            }
            if strike_mod.shrink_secs > 0.0 {
                let dur = if arena.strikers[caster_idx].has_awakening(AwakeningId::CursedGround) {
                    strike_mod.shrink_secs * 1.4
                } else {
                    strike_mod.shrink_secs
                };
                arena.strikers[i].add_status(StatusKind::Shrunk, dur, 1.0);
            }
            if strike_mod.curse_on_hit > 0 {
                let dur = if arena.strikers[caster_idx].has_awakening(AwakeningId::CursedGround) {
                    5.5
                } else {
                    3.95
                };
                let mut rng = arena.rng_state;
                arena.strikers[i].add_curse(strike_mod.curse_on_hit, dur, &mut rng);
                arena.rng_state = rng;
            }
            if strike_mod.grant_extra_slayer_on_ko
                && arena.strikers[i].has_status(StatusKind::Staggered)
            {
                arena.strikers[caster_idx].slayer_stacks += 1;
            }
            if target_burn > 0.0 {
                hit_burned_enemy = true;
                if strike_mod.splash_burn_radius > 0.0 {
                    trigger_burn_splash(
                        arena,
                        caster_team,
                        caster_slot,
                        enemy_pos,
                        strike_mod.splash_burn_radius,
                        70.0,
                        strike_mod.splash_burn_stacks,
                        step_num,
                        events,
                    );
                }
            }
        }
    }

    let caster_upg_guard = if arena.strikers[caster_idx].last_cast_upgraded {
        1.20
    } else {
        1.0
    };
    if any_enemy_hit && strike_mod.guard_on_hit > 0.0 {
        arena.strikers[caster_idx].add_guard(strike_mod.guard_on_hit * caster_upg_guard);
    }
    if strike_mod.ally_empower_on_hit > 0 {
        let has_fae = arena.strikers[caster_idx].has_awakening(AwakeningId::FaeBlessing);
        for a_idx in 0..arena.strikers.len() {
            if arena.strikers[a_idx].team != caster_team || arena.strikers[a_idx].is_ko() {
                continue;
            }
            if !is_radial && a_idx == caster_idx {
                continue;
            }
            let a_pos = arena.strikers[a_idx].pos;
            let a_rad = arena.strikers[a_idx].derived().radius;
            let hit_ally = if is_radial {
                a_pos.distance(caster_pos) <= range + a_rad
            } else {
                distance_point_to_segment(a_pos, caster_pos, end).0 <= half_width + a_rad
            };
            if hit_ally {
                arena.strikers[a_idx].add_treasured_empower(strike_mod.ally_empower_on_hit, 4.9);
                if has_fae && a_idx != caster_idx {
                    arena.strikers[a_idx].add_guard(55.0);
                    let ms = arena.strikers[a_idx].derived().max_stamina;
                    arena.strikers[a_idx].stamina = (arena.strikers[a_idx].stamina + 8.0).min(ms);
                    arena.strikers[caster_idx].add_guard(55.0);
                    let cm = arena.strikers[caster_idx].derived().max_stamina;
                    arena.strikers[caster_idx].stamina =
                        (arena.strikers[caster_idx].stamina + 8.0).min(cm);
                }
            }
        }
    }
    if hit_burned_enemy {
        if strike_mod.refund_stam_if_burned > 0.0 {
            let max_stam = arena.strikers[caster_idx].derived().max_stamina;
            arena.strikers[caster_idx].stamina =
                (arena.strikers[caster_idx].stamina + strike_mod.refund_stam_if_burned).min(max_stam);
        }
        if strike_mod.draw_next_if_burned > 0 {
            let mut rng_state = arena.rng_state;
            arena.strikers[caster_idx]
                .personal_deck
                .draw_lcg(strike_mod.draw_next_if_burned, &mut rng_state);
            arena.rng_state = rng_state;
        }
    }
    if strike_mod.post_combo_threshold > 0
        && arena.strikers[caster_idx].combo_hits >= strike_mod.post_combo_threshold
    {
        if strike_mod.post_guard > 0.0 {
            arena.strikers[caster_idx].add_guard(strike_mod.post_guard * caster_upg_guard);
        }
        if strike_mod.post_draw_next > 0 {
            let mut rng_state = arena.rng_state;
            arena.strikers[caster_idx]
                .personal_deck
                .draw_lcg(strike_mod.post_draw_next, &mut rng_state);
            arena.rng_state = rng_state;
        }
    }

    let core_hit = !*already_hit_core
        && if is_radial {
            arena.core.pos.distance(caster_pos) <= range + arena.core.radius + 10.0
        } else if strike_mod.front_arc_180 {
            let rel = arena.core.pos - caster_pos;
            rel.length() <= range + arena.core.radius + 8.0
                && rel.normalize_or(norm_dir).dot(norm_dir) >= -0.05
        } else {
            let (dist, _) = distance_point_to_segment(arena.core.pos, caster_pos, end);
            dist <= half_width + arena.core.radius + 6.0
        };
    if core_hit {
        *already_hit_core = true;
        let base_strike_dir = if is_radial || strike_mod.front_arc_180 {
            let d = arena.core.pos - caster_pos;
            if d.length_squared() > 1e-4 {
                if strike_mod.front_arc_180 {
                    (d.normalize() * 0.45 + norm_dir * 0.55).normalize_or(norm_dir)
                } else {
                    d.normalize()
                }
            } else {
                norm_dir
            }
        } else {
            norm_dir
        };
        let strike_dir = if caster_slot == RoleSlot::Goalie
            && arena.core.pos.x * caster_team.forward_x() < -120.0
        {
            let goalie_clear = ai::choose_best_core_shot_dir(
                arena,
                caster_team,
                caster_slot,
                arena.core.pos,
                Vec2::new(-caster_team.forward_x() * ARENA_HALF_W, 0.0),
            );
            if is_radial {
                goalie_clear
            } else {
                let b_ang = norm_dir.y.atan2(norm_dir.x);
                let g_ang = goalie_clear.y.atan2(goalie_clear.x);
                let mut diff = g_ang - b_ang;
                while diff > std::f32::consts::PI {
                    diff -= std::f32::consts::TAU;
                }
                while diff < -std::f32::consts::PI {
                    diff += std::f32::consts::TAU;
                }
                let ang = b_ang + diff.clamp(-0.85, 0.85);
                Vec2::new(ang.cos(), ang.sin())
            }
        } else {
            base_strike_dir
        };
        let eff_core_speed = if strike_mod.close_sweetspot_dist > 0.0
            && caster_pos.distance(arena.core.pos) <= strike_mod.close_sweetspot_dist
        {
            sweetspot_hit = true;
            core_speed * (1.0 + (strike_mod.close_sweetspot_kb_mult - 1.0).max(0.0) * 0.35)
        } else {
            core_speed
        };
        strike_core_along_attack(
            arena,
            caster_idx,
            strike_dir,
            eff_core_speed * pow_mult,
            10.0,
            step_num,
            events,
        );
    }

    if sweetspot_hit && strike_mod.unbreakable_on_close_sweetspot > 0 {
        arena.strikers[caster_idx].add_unbreakable(strike_mod.unbreakable_on_close_sweetspot, 12.0);
    }

    let hit_anything = any_enemy_hit || core_hit;
    if hit_anything && strike_mod.tempo_gain_on_hit > 0 {
        let new_tempo = arena.strikers[caster_idx].add_tempo(strike_mod.tempo_gain_on_hit);
        if strike_mod.tempo_self_draw_req > 0 && new_tempo >= strike_mod.tempo_self_draw_req {
            if let Some(cid) = arena.strikers[caster_idx].last_cast_card {
                let excl = arena.strikers[caster_idx].last_played_card_uid;
                let mut rng_state = arena.rng_state;
                arena.strikers[caster_idx]
                    .personal_deck
                    .draw_specific_card_lcg(cid, excl, &mut rng_state);
                arena.rng_state = rng_state;
            }
        }
    }
    hit_anything
}

/// Executes a Charged Shot or Instant Beam, refracting off the first friendly `ReflectionPrism`
/// when `can_refract_prism` is enabled (bending its path and doubling total beam range).
#[allow(clippy::too_many_arguments)]
pub fn fire_charged_or_laser_beam(
    arena: &mut ArenaState,
    caster_idx: usize,
    card_id: CardId,
    dir: Vec2,
    range: f32,
    half_width: f32,
    damage: f32,
    knockback: f32,
    core_speed: f32,
    strike_mod: StrikeMod,
    can_refract_prism: bool,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) -> bool {
    let side = arena.strikers[caster_idx].team;
    let caster_pos = arena.strikers[caster_idx].pos;
    let norm_dir = dir.normalize_or(Vec2::new(side.forward_x(), 0.0));
    let mut hit_enemies = [false; 12];
    let mut hit_core = false;

    let hit_prism = if can_refract_prism {
        arena
            .reflection_prisms
            .iter()
            .filter(|p| p.owner_team == side && p.remaining > 0.0)
            .filter_map(|p| {
                let rel = p.pos - caster_pos;
                let proj = rel.dot(norm_dir);
                if proj < 16.0 || proj > range {
                    return None;
                }
                let perp = (rel - norm_dir * proj).length();
                if perp <= p.radius + half_width * 0.65 {
                    Some((proj, p.pos, p.facet_normal, p.out_dir, p.radius))
                } else {
                    None
                }
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
    } else {
        None
    };

    if let Some((leg1_len, prism_pos, facet_normal, fallback_out, prism_rad)) = hit_prism {
        let reflected = norm_dir - 2.0 * norm_dir.dot(facet_normal) * facet_normal;
        let bent_dir = if reflected.length_squared() > 1e-4 {
            reflected.normalize()
        } else {
            fallback_out.normalize_or(norm_dir)
        };
        let total_range = range * 2.0;
        let leg2_len = (total_range - leg1_len).max(range);

        let h1 = execute_melee_with_mod_from_origin(
            arena,
            caster_idx,
            caster_pos,
            norm_dir,
            leg1_len,
            half_width,
            damage,
            knockback,
            core_speed,
            false,
            strike_mod,
            &mut hit_enemies,
            &mut hit_core,
            step_num,
            events,
        );
        let h2 = execute_melee_with_mod_from_origin(
            arena,
            caster_idx,
            prism_pos,
            bent_dir,
            leg2_len,
            half_width,
            damage,
            knockback,
            core_speed,
            false,
            strike_mod,
            &mut hit_enemies,
            &mut hit_core,
            step_num,
            events,
        );
        arena.beams.push(BeamFlash {
            from: caster_pos,
            to: prism_pos,
            width: half_width,
            team: side,
            style: BeamStyle::Laser,
            card_id: Some(card_id),
            remaining: 0.34,
            max_duration: 0.34,
        });
        arena.beams.push(BeamFlash {
            from: prism_pos,
            to: prism_pos + bent_dir * leg2_len,
            width: half_width,
            team: side,
            style: BeamStyle::Laser,
            card_id: Some(card_id),
            remaining: 0.34,
            max_duration: 0.34,
        });
        arena.beams.push(BeamFlash {
            from: prism_pos,
            to: prism_pos,
            width: prism_rad * 2.4,
            team: side,
            style: BeamStyle::ShockRing,
            card_id: Some(CardId::EstelleReflectionPrism),
            remaining: 0.28,
            max_duration: 0.28,
        });
        events.push(SimEvent {
            step: step_num,
            message: "PRISM REFRACT! (2x Range)".to_string(),
            world_pos: Some(prism_pos),
            tag: EventTag::Info,
        });
        h1 || h2
    } else {
        let hit = execute_melee_with_mod_from_origin(
            arena,
            caster_idx,
            caster_pos,
            norm_dir,
            range,
            half_width,
            damage,
            knockback,
            core_speed,
            false,
            strike_mod,
            &mut hit_enemies,
            &mut hit_core,
            step_num,
            events,
        );
        arena.beams.push(BeamFlash {
            from: caster_pos,
            to: caster_pos + norm_dir * range,
            width: half_width,
            team: side,
            style: BeamStyle::Laser,
            card_id: Some(card_id),
            remaining: 0.30,
            max_duration: 0.30,
        });
        hit
    }
}

/// Executes Estelle's narrow Frost Lance stab: hits ONLY the single closest target (enemy or Core),
/// dealing high knockback to Frozen targets and applying zero Chill stacks.
#[allow(clippy::too_many_arguments)]
pub fn execute_frost_lance_stab(
    arena: &mut ArenaState,
    caster_idx: usize,
    card_id: CardId,
    dir: Vec2,
    range: f32,
    half_width: f32,
    damage: f32,
    knockback: f32,
    frozen_knockback: f32,
    core_speed: f32,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) -> bool {
    let caster_team = arena.strikers[caster_idx].team;
    let caster_slot = arena.strikers[caster_idx].role;
    let caster_pos = arena.strikers[caster_idx].pos;
    let pow_mult = arena.strikers[caster_idx].derived().power_mult;
    let norm_dir = dir.normalize_or(Vec2::new(caster_team.forward_x(), 0.0));
    let end = caster_pos + norm_dir * range;

    enum FirstHit {
        Striker(usize, f32),
        Core(f32),
    }

    let mut closest: Option<FirstHit> = None;
    for i in 0..arena.strikers.len() {
        if arena.strikers[i].team == caster_team
            || arena.strikers[i].is_ko()
            || arena.strikers[i].is_untargetable()
        {
            continue;
        }
        let ep = arena.strikers[i].pos;
        let er = arena.strikers[i].derived().radius;
        let proj = (ep - caster_pos).dot(norm_dir);
        if proj < -10.0 || proj > range + er {
            continue;
        }
        let (dist, _) = distance_point_to_segment(ep, caster_pos, end);
        if dist <= half_width + er {
            let better = match closest {
                None => true,
                Some(FirstHit::Striker(_, best_p)) | Some(FirstHit::Core(best_p)) => proj < best_p,
            };
            if better {
                closest = Some(FirstHit::Striker(i, proj));
            }
        }
    }

    let core_proj = (arena.core.pos - caster_pos).dot(norm_dir);
    if core_proj >= -8.0 && core_proj <= range + arena.core.radius + 6.0 {
        let (cdist, _) = distance_point_to_segment(arena.core.pos, caster_pos, end);
        if cdist <= half_width + arena.core.radius + 4.0 {
            let better = match closest {
                None => true,
                Some(FirstHit::Striker(_, best_p)) | Some(FirstHit::Core(best_p)) => {
                    core_proj < best_p
                }
            };
            if better {
                closest = Some(FirstHit::Core(core_proj));
            }
        }
    }

    let mut visual_end = end;
    let hit = match closest {
        Some(FirstHit::Striker(ei, proj)) => {
            visual_end = caster_pos + norm_dir * proj.clamp(36.0, range);
            let is_frozen = arena.strikers[ei].has_status(StatusKind::Frozen);
            let kb = if is_frozen { frozen_knockback } else { knockback };
            let ep = arena.strikers[ei].pos;
            let kb_dir = ((ep - caster_pos).normalize_or(norm_dir) * 0.45 + norm_dir * 0.55)
                .normalize_or(norm_dir);
            let hit_ok = apply_hit_to_striker_ext(
                arena,
                ei,
                Some((caster_team, caster_slot)),
                damage,
                kb,
                kb_dir,
                false,
                false,
                step_num,
                events,
            );
            if hit_ok && is_frozen {
                let v_name = arena.strikers[ei].name.clone();
                events.push(SimEvent {
                    step: step_num,
                    message: format!("FROST LANCE LAUNCH on {}!", v_name),
                    world_pos: Some(ep),
                    tag: EventTag::HeavyHit,
                });
            }
            hit_ok
        }
        Some(FirstHit::Core(proj)) => {
            visual_end = caster_pos + norm_dir * proj.clamp(36.0, range);
            strike_core_along_attack(
                arena,
                caster_idx,
                norm_dir,
                core_speed * pow_mult,
                10.0,
                step_num,
                events,
            );
            true
        }
        None => false,
    };

    arena.beams.push(BeamFlash {
        from: caster_pos,
        to: visual_end,
        width: half_width,
        team: caster_team,
        style: BeamStyle::Laser,
        card_id: Some(card_id),
        remaining: 0.24,
        max_duration: 0.24,
    });
    hit
}

