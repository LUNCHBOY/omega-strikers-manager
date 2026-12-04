#[allow(unused_imports)]
use super::*;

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
pub(crate) fn execute_striker_card_targeted(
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

pub(crate) fn execute_striker_card_inner(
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
    let is_upgraded = arena.strikers[caster_idx].windup_card_upgraded
        || arena.strikers[caster_idx].queued_card_upgraded
        || (is_lab_call && arena.strikers[caster_idx].last_cast_upgraded);
    arena.strikers[caster_idx].windup_card_upgraded = false;
    arena.strikers[caster_idx].queued_card_upgraded = false;
    arena.strikers[caster_idx].last_cast_upgraded = is_upgraded;
    let upg_guard_mult = if is_upgraded { 1.20 } else { 1.0 };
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

    let is_charged_bp_melee = def.effects.iter().any(|e| {
        matches!(
            e,
            CardEffect::Blueprint(bp) if bp.melee.as_ref().is_some_and(|m| m.windup_charge_max > 0.0)
        )
    });
    let active_take_aim = if def.take_aim || is_charged_bp_melee {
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
            && target == MoveTarget::Core
            && card_has_movement_effect(&def)
            && arena.core.vel.x * fwd < -115.0
        {
            raw_t = aim_pt;
            t_rad = arena.core.radius;
        }
        aim_pt
    } else if slot == RoleSlot::Goalie
        && target == MoveTarget::Core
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
    let mut cast_dir = if target == MoveTarget::None && aim_override.is_none() {
        Vec2::new(fwd, 0.0)
    } else {
        (pred_t - caster_pos).normalize_or(arena.strikers[caster_idx].facing)
    };
    if !is_lab_call && aim_override.is_none() {
        let is_melee_core_clear = slot == RoleSlot::Goalie
            && target == MoveTarget::Core
            && !card_has_movement_effect(&def)
            && caster_pos.distance(arena.core.pos) <= 225.0
            && def.effects.iter().any(|e| {
                matches!(
                    e,
                    CardEffect::MeleeStrike { .. }
                        | CardEffect::TofuSmashDouble { .. }
                        | CardEffect::FrostLanceStab { .. }
                ) || matches!(e, CardEffect::Blueprint(bp) if bp.melee.is_some())
            });
        if is_melee_core_clear {
            let safe_clear = super::steering::choose_best_core_shot_dir(
                arena,
                side,
                RoleSlot::Goalie,
                arena.core.pos,
                own_goal,
            );
            cast_dir = cast_dir
                .lerp(safe_clear, 0.45 + 0.55 * wit_factor)
                .normalize_or(safe_clear);
        }
    }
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

    let exec_ctx = CastExecCtx {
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
        radius: derived.radius,
    };
    for effect in def.effects {
        let Some(effect) = execute_striker_card_effect(arena, &exec_ctx, effect, events) else {
            continue;
        };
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
                let gain = (base + per_combo * (s.combo_hits as f32)) * upg_guard_mult;
                s.add_guard(gain);
                if per_combo > 0.0 && s.combo_hits > 0 {
                    s.combo_timer = s.combo_timer.max(4.5);
                }
            }
            CardEffect::GainDodge { charges, duration } => {
                arena.strikers[caster_idx].add_dodge_charges(charges, duration);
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
                    s.add_guard(110.0 * upg_guard_mult);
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
                    vault_height: 0.0,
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
                    stop_core_dead: false,
                    grapple_stun_secs: 0.0,
                    tempo_gain_on_hit: dash_mod.tempo_gain_on_hit,
                    tempo_self_draw_req: dash_mod.tempo_self_draw_req,
                    pinball_bounces_remaining: 0,
                    pinball_time_remaining: 0.0,
                    pinball_cooldowns: Vec::new(),
                    swap_stance_after: dash_mod.swap_stance_after,
                    granted_tempo: false,
                    drag_targets: false,
                    dragged_enemies: Vec::new(),
                    dragging_core: false,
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
                                card_uid: None,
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
                                tempo_per_hit: 0,
                                tempo_self_draw_req: 0,
                                stun_secs: 0.0,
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
                } else if slot == RoleSlot::Goalie && target == MoveTarget::Core {
                    cast_dir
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
                let (bank_pt, ignore_reflector) =
                    beam_refract_aim_for_striker(arena, &exec_ctx, beam_aim);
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
                    ignore_reflector,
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
                        curse_on_hit: 0,
                        ally_empower_on_pass: 0,
                        direct_seek_slot: None,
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
                                curse_on_hit: 0,
                                ally_empower_on_pass: 0,
                                direct_seek_slot: None,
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
                            curse_on_hit: 0,
                            ally_empower_on_pass: 0,
                            direct_seek_slot: None,
                            split_wall_ids: Vec::new(),
                            buffed_allies: Vec::new(),
                            hit_enemies: Vec::new(),
                        });
                    }
                }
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
                let apex_height = leap_apex_height_for_striker(card_id);
                if leap_dist > 4.0 {
                    arena.strikers[caster_idx].facing = (dest - caster_pos).normalize();
                }
                arena.strikers[caster_idx].vel = Vec2::ZERO;
                arena.strikers[caster_idx].active_leap = Some(LeapMotion {
                    card_id,
                    card_uid: None,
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
                    tempo_per_hit: 0,
                    tempo_self_draw_req: 0,
                    stun_secs: 0.0,
                });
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
                        s.add_guard(team_guard * upg_guard_mult);
                    }
                }
                if self_supercharge_if_two && buffed_allies >= 2 {
                    arena.strikers[caster_idx].add_status(StatusKind::Supercharged, 4.0, 1.0);
                }
            }
            CardEffect::Blueprint(bp) => {
                if bp.self_hp_drain_max_pct > 0.0 {
                    let max_stag = arena.strikers[caster_idx].derived().max_stagger;
                    let s = &mut arena.strikers[caster_idx];
                    s.stagger = (s.stagger - max_stag * bp.self_hp_drain_max_pct).max(1.0);
                }
                if bp.guard_gain > 0.0 {
                    arena.strikers[caster_idx].add_guard(bp.guard_gain * upg_guard_mult);
                }
                if bp.unbreakable_stacks > 0 {
                    let unbrk_dur = if bp.giant_growth_secs > 0.0 {
                        bp.giant_growth_secs
                    } else {
                        12.0
                    };
                    arena.strikers[caster_idx].add_unbreakable(bp.unbreakable_stacks, unbrk_dur);
                }
                if bp.giant_growth_secs > 0.0 && !arena.strikers[caster_idx].curse_blocks_buffs() {
                    arena.strikers[caster_idx].giant_growth_timer =
                        arena.strikers[caster_idx].giant_growth_timer.max(bp.giant_growth_secs);
                }
                if bp.headhunter_stat_buff_secs > 0.0
                    && !arena.strikers[caster_idx].curse_blocks_buffs()
                {
                    let ko = arena.strikers[caster_idx].slayer_stacks as f32;
                    arena.strikers[caster_idx].headhunter_buff_stacks = ko;
                    arena.strikers[caster_idx].headhunter_buff_timer =
                        arena.strikers[caster_idx].headhunter_buff_timer.max(bp.headhunter_stat_buff_secs);
                    arena.strikers[caster_idx].add_status(
                        StatusKind::Empowered,
                        bp.headhunter_stat_buff_secs,
                        0.01,
                    );
                }
                if bp.stop_core_on_cast {
                    let prev_vel = arena.core.vel;
                    arena.core.vel = Vec2::ZERO;
                    arena.core.spin_boost_timer = 0.0;
                    arena.core.flame_charge_timer = 0.0;
                    arena.core.accel_timer = 0.0;
                    arena.core.curve_spin = 0.0;
                    arena.core.overcharge_pierce = false;
                    arena.core.record_touch(side, slot, false);
                    if prev_vel.x * fwd < -90.0 && arena.core.pos.x * fwd < -320.0 {
                        arena.strikers[caster_idx].contribution.saves += 1;
                    }
                    let cpos = arena.core.pos;
                    arena.beams.push(BeamFlash {
                        from: cpos,
                        to: cpos,
                        width: 145.0,
                        team: side,
                        style: BeamStyle::ShockRing,
                        card_id: Some(card_id),
                        remaining: 0.34,
                        max_duration: 0.34,
                    });
                    events.push(SimEvent {
                        step: step_num,
                        message: "POTENTS STOPPED CORE!".to_string(),
                        world_pos: Some(cpos),
                        tag: EventTag::HeavyHit,
                    });
                }
                if bp.curse_all_enemies > 0 {
                    let dur = if has_cursed_ground { 5.5 } else { 3.95 };
                    let mut rng = arena.rng_state;
                    for ei in 0..arena.strikers.len() {
                        if arena.strikers[ei].team != side
                            && !arena.strikers[ei].is_ko()
                            && !arena.strikers[ei].is_untargetable()
                        {
                            arena.strikers[ei].add_curse(bp.curse_all_enemies, dur, &mut rng);
                        }
                    }
                    arena.rng_state = rng;
                }
                if bp.empower_all_allies > 0 {
                    let mut buffed_any_teammate = false;
                    for ai in 0..arena.strikers.len() {
                        if arena.strikers[ai].team == side && !arena.strikers[ai].is_ko() {
                            arena.strikers[ai].add_treasured_empower(bp.empower_all_allies, 8.0);
                            if has_fae && ai != caster_idx {
                                arena.strikers[ai].add_guard(55.0);
                                let ms = arena.strikers[ai].derived().max_stamina;
                                arena.strikers[ai].stamina =
                                    (arena.strikers[ai].stamina + 8.0).min(ms);
                                buffed_any_teammate = true;
                            }
                        }
                    }
                    if buffed_any_teammate {
                        arena.strikers[caster_idx].add_guard(55.0);
                        let cm = arena.strikers[caster_idx].derived().max_stamina;
                        arena.strikers[caster_idx].stamina =
                            (arena.strikers[caster_idx].stamina + 8.0).min(cm);
                    }
                }
                if bp.add_self_swarm > 0 {
                    arena.strikers[caster_idx].add_swarm_stacks(bp.add_self_swarm);
                }
                if bp.swarm_release_aoe_radius > 0.0 {
                    let sw = arena.strikers[caster_idx].take_swarm_stacks();
                    let total = 1 + sw;
                    let mut in_aoe: Vec<(RoleSlot, Vec2, f32)> = arena
                        .strikers
                        .iter()
                        .filter(|e| e.team != side && !e.is_ko() && !e.is_untargetable())
                        .filter_map(|e| {
                            let d = e.pos.distance(caster_pos);
                            (d <= bp.swarm_release_aoe_radius + e.derived().radius)
                                .then_some((e.role, e.pos, d))
                        })
                        .collect();
                    in_aoe.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal));
                    for i in 0..total {
                        let dslot = (!in_aoe.is_empty()).then(|| in_aoe[i as usize % in_aoe.len()].0);
                        let aim_pt = if !in_aoe.is_empty() {
                            in_aoe[i as usize % in_aoe.len()].1
                        } else if caster_pos.distance(arena.core.pos)
                            <= bp.swarm_release_aoe_radius + 80.0
                        {
                            let lead =
                                (caster_pos.distance(arena.core.pos) / 1180.0).clamp(0.0, 0.42);
                            predict_core_pos_bouncing(&arena.core, lead)
                        } else {
                            caster_pos + Vec2::new(fwd * 240.0, 0.0)
                        };
                        let shot_dir = (aim_pt - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                        if i == 0 {
                            let pid = arena.alloc_id();
                            arena.projectiles.push(Projectile {
                                id: pid,
                                card_id,
                                owner_team: side,
                                owner_slot: slot,
                                pos: caster_pos + shot_dir * 28.0,
                                vel: shot_dir * 1180.0,
                                radius: 22.0,
                                remaining: 0.75,
                                damage: bp.swarm_release_damage * ta_dmg,
                                knockback: bp.swarm_release_knockback * ta_kb,
                                core_speed: bp.swarm_release_core_speed * ta_core,
                                pierce_players: false,
                                slow_on_hit: false,
                                spin_overcharge: false,
                                refund_stam_on_core: 0.0,
                                homing_strength: if dslot.is_some() { 18.0 } else { 0.0 },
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
                                pierce_core: true,
                                hit_core: false,
                                curse_on_hit: 0,
                                ally_empower_on_pass: 0,
                                direct_seek_slot: dslot,
                                split_wall_ids: Vec::new(),
                                buffed_allies: Vec::new(),
                                hit_enemies: Vec::new(),
                            });
                        } else {
                            arena.strikers[caster_idx]
                                .pending_burst_shots
                                .push(PendingBurstShot {
                                    delay: i as f32 * 0.11,
                                    card_id,
                                    target,
                                    base_dir: shot_dir,
                                    angle_offset: 0.0,
                                    speed: 1180.0,
                                    radius: 22.0,
                                    lifetime: 0.75,
                                    damage: bp.swarm_release_damage * ta_dmg,
                                    knockback: bp.swarm_release_knockback * ta_kb,
                                    core_speed: bp.swarm_release_core_speed * ta_core,
                                    pierce_players: false,
                                    slow_on_hit: false,
                                    burn_stacks: 0.0,
                                    chill_stacks: 0.0,
                                    apply_shrunk_hex: false,
                                    homing_strength: if dslot.is_some() { 18.0 } else { 0.0 },
                                    ally_shield_on_pass: 0.0,
                                    curve_spin: 0.0,
                                    explode_radius: 0.0,
                                    combust_on_hit: false,
                                    lateral_offset: 0.0,
                                    ignore_airborne_cancel: true,
                                    seeks_marked: false,
                                    assigned_mark_target: None,
                                    stun_duration: 0.0,
                                    stop_core_dead: false,
                                    curse_on_hit: 0,
                                    ally_empower_on_pass: 0,
                                    direct_seek_slot: dslot,
                                });
                        }
                    }
                }
                if bp.swarm_flight_base_secs > 0.0 {
                    let dur = bp.swarm_flight_base_secs
                        + bp.swarm_flight_per_stack_secs
                            * (arena.strikers[caster_idx].swarm_stacks as f32);
                    arena.strikers[caster_idx].swarm_flight_timer =
                        arena.strikers[caster_idx].swarm_flight_timer.max(dur);
                    arena.strikers[caster_idx].add_status(StatusKind::Untargetable, dur, 1.0);
                }
                if bp.cleanse_status_immune_secs > 0.0 {
                    arena.strikers[caster_idx]
                        .activate_status_immunity_and_cleanse(bp.cleanse_status_immune_secs);
                }
                if bp.refill_stamina {
                    let max_stam = arena.strikers[caster_idx].derived().max_stamina;
                    arena.strikers[caster_idx].stamina = max_stam;
                    arena.strikers[caster_idx].ai_cast_cooldown =
                        arena.strikers[caster_idx].ai_cast_cooldown.min(0.42);
                }
                if bp.draw_cards > 0 {
                    let mut rng = arena.rng_state;
                    arena.strikers[caster_idx]
                        .personal_deck
                        .draw_lcg(bp.draw_cards as usize, &mut rng);
                    arena.rng_state = rng;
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
                if let Some(ref leap) = bp.leap {
                    let delta = pred_t - caster_pos;
                    let max_d = leap.range * mob_mult;
                    let dest = if delta.length() > max_d {
                        caster_pos + delta.normalize_or(cast_dir) * max_d
                    } else {
                        pred_t
                    };
                    let dest = Vec2::new(
                        dest.x.clamp(-ARENA_HALF_W + derived.radius, ARENA_HALF_W - derived.radius),
                        dest.y.clamp(-ARENA_HALF_H + derived.radius, ARENA_HALF_H - derived.radius),
                    );
                    let leap_dist = caster_pos.distance(dest);
                    let duration = (leap_dist / 900.0).clamp(0.22, 0.34);
                    if leap_dist > 4.0 {
                        arena.strikers[caster_idx].facing = (dest - caster_pos).normalize();
                    }
                    let last_uid = arena.strikers[caster_idx].last_played_card_uid;
                    arena.strikers[caster_idx].vel = Vec2::ZERO;
                    arena.strikers[caster_idx].active_leap = Some(LeapMotion {
                        card_id,
                        card_uid: last_uid,
                        start_pos: caster_pos,
                        end_pos: dest,
                        elapsed: 0.0,
                        duration,
                        apex_height: leap.apex_height,
                        radius: leap.radius,
                        damage: leap.damage * ta_dmg,
                        knockback: leap.knockback * ta_kb,
                        core_speed: leap.core_speed * ta_core,
                        spawn_creation: false,
                        burn_aoe: 0.0,
                        ignite_core: false,
                        slam_on_land: true,
                        swap_stance_on_land: false,
                        track_target: if target != MoveTarget::None && target != MoveTarget::Core {
                            Some(target)
                        } else {
                            None
                        },
                        tempo_per_hit: leap.tempo_per_hit,
                        tempo_self_draw_req: leap.tempo_self_draw_req,
                        stun_secs: leap.stun_secs,
                    });
                }
                if let Some(ref dash) = bp.dash {
                    let dir = (pred_t - caster_pos).normalize_or(cast_dir);
                    let last_uid = arena.strikers[caster_idx].last_played_card_uid;
                    let d_cur = arena.strikers[caster_idx].derived();
                    let missing_hp = (1.0
                        - (arena.strikers[caster_idx].stagger / d_cur.max_stagger.max(1.0))
                            .clamp(0.0, 1.0))
                        .max(0.0);
                    let ko_stacks = (arena.strikers[caster_idx].slayer_stacks.min(5)) as f32;
                    let eff_dist =
                        dash.distance * (1.0 + dash.blood_rage_range_mult * missing_hp) * mob_mult;
                    let eff_speed = dash.speed + dash.headhunter_speed_per_ko * ko_stacks;
                    if dash.shield_self {
                        arena.strikers[caster_idx].add_status(StatusKind::Shielded, 1.8, 1.0);
                    }
                    arena.strikers[caster_idx].active_dash = Some(DashMotion {
                        card_id,
                        card_uid: last_uid,
                        dir,
                        speed: eff_speed,
                        remaining_distance: eff_dist,
                        total_distance: eff_dist,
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
                        stop_on_first_hit: dash.stop_on_first_hit,
                        stop_core_dead: dash.stop_core_dead,
                        grapple_stun_secs: dash.grapple_stun_secs,
                        tempo_gain_on_hit: dash.tempo_gain_on_hit,
                        tempo_self_draw_req: dash.tempo_self_draw_req,
                        pinball_bounces_remaining: dash.pinball_max_bounces,
                        pinball_time_remaining: dash.pinball_duration,
                        pinball_cooldowns: Vec::new(),
                        swap_stance_after: false,
                        granted_tempo: false,
                        drag_targets: dash.drag_targets,
                        dragged_enemies: Vec::new(),
                        dragging_core: false,
                        hit_enemies: Vec::new(),
                        hit_core: false,
                    });
                }
                if let Some(ref melee) = bp.melee {
                    let dir = if slot == RoleSlot::Goalie && target == MoveTarget::Core {
                        cast_dir
                    } else {
                        (pred_t - caster_pos).normalize_or(cast_dir)
                    };
                    let ko_stacks = (arena.strikers[caster_idx].slayer_stacks.min(5)) as f32;
                    let eff_range = melee.range + melee.headhunter_range_per_ko * ko_stacks;
                    let (c_dmg, c_kb, c_core) = if melee.windup_charge_max > 0.0 {
                        let t = (active_take_aim / 100.0).clamp(0.0, 1.0);
                        (
                            1.0 + (melee.max_charge_dmg_mult - 1.0) * t,
                            1.0 + (melee.max_charge_kb_mult - 1.0) * t,
                            1.0 + (melee.max_charge_core_mult - 1.0) * t,
                        )
                    } else {
                        (1.0, 1.0, 1.0)
                    };
                    let swing_dmg = melee.damage * ta_dmg * c_dmg;
                    let swing_kb = melee.knockback * ta_kb * c_kb;
                    let swing_core = melee.core_speed * ta_core * c_core;
                    let beam_style = if melee.is_beam {
                        BeamStyle::Laser
                    } else if melee.is_radial {
                        BeamStyle::ShockRing
                    } else {
                        BeamStyle::MeleeSlash
                    };
                    if melee.pull_first_target {
                        let seg_end = caster_pos + dir * eff_range;
                        let c_rad = derived.radius;
                        let mut best_enemy: Option<(usize, f32)> = None;
                        for ei in 0..arena.strikers.len() {
                            if arena.strikers[ei].team == side || arena.strikers[ei].is_ko() {
                                continue;
                            }
                            let e_pos = arena.strikers[ei].pos;
                            let e_rad = arena.strikers[ei].derived().radius;
                            let (sd, _) =
                                physics::distance_point_to_segment(e_pos, caster_pos, seg_end);
                            if sd <= melee.half_width + e_rad {
                                let d = caster_pos.distance(e_pos);
                                if best_enemy.is_none_or(|(_, bd)| d < bd) {
                                    best_enemy = Some((ei, d));
                                }
                            }
                        }
                        let (c_sd, _) =
                            physics::distance_point_to_segment(arena.core.pos, caster_pos, seg_end);
                        let core_dist = if c_sd <= melee.half_width + arena.core.radius + 6.0 {
                            Some(caster_pos.distance(arena.core.pos))
                        } else {
                            None
                        };
                        let mut hit_pull = false;
                        let pull_enemy_first = match (best_enemy, core_dist) {
                            (Some((_, ed)), Some(cd)) => ed <= cd,
                            (Some(_), None) => true,
                            _ => false,
                        };
                        if pull_enemy_first {
                            if let Some((ei, _)) = best_enemy {
                                let landed = physics::apply_hit_to_striker(
                                    arena,
                                    ei,
                                    Some((side, slot)),
                                    swing_dmg,
                                    swing_kb,
                                    -dir,
                                    false,
                                    step_num,
                                    events,
                                );
                                if landed {
                                    hit_pull = true;
                                    let e_rad = arena.strikers[ei].derived().radius;
                                    let pull_pt = caster_pos + dir * (c_rad + e_rad + 10.0);
                                    arena.strikers[ei].pos = Vec2::new(
                                        pull_pt.x.clamp(-ARENA_HALF_W + e_rad, ARENA_HALF_W - e_rad),
                                        pull_pt.y.clamp(-ARENA_HALF_H + e_rad, ARENA_HALF_H - e_rad),
                                    );
                                    arena.strikers[ei].vel = Vec2::ZERO;
                                    arena.strikers[ei].knockback_vel = Vec2::ZERO;
                                    if melee.stun_secs > 0.0
                                        && !arena.strikers[ei].has_status(StatusKind::StatusImmune)
                                        && !arena.strikers[ei].has_status(StatusKind::Unstoppable)
                                    {
                                        arena.strikers[ei].hitstun_timer =
                                            arena.strikers[ei].hitstun_timer.max(melee.stun_secs);
                                        let _ = arena.strikers[ei].interrupt_armed_moves();
                                    }
                                }
                            }
                        } else if core_dist.is_some() {
                            hit_pull = true;
                            let cr = arena.core.radius;
                            let pull_pt = caster_pos + dir * (c_rad + cr + 6.0);
                            arena.core.pos = Vec2::new(
                                pull_pt.x.clamp(-ARENA_HALF_W + cr, ARENA_HALF_W - cr),
                                pull_pt.y.clamp(-ARENA_HALF_H + cr, ARENA_HALF_H - cr),
                            );
                            arena.core.vel = Vec2::ZERO;
                            arena.core.spin_boost_timer = 0.0;
                            arena.core.flame_charge_timer = 0.0;
                            arena.core.accel_timer = 0.0;
                            arena.core.curve_spin = 0.0;
                            arena.core.overcharge_pierce = false;
                            arena.core.record_touch(side, slot, false);
                            events.push(SimEvent {
                                step: step_num,
                                message: "CORE PULLED!".to_string(),
                                world_pos: Some(arena.core.pos),
                                tag: EventTag::HeavyHit,
                            });
                        }
                        if hit_pull && melee.unbreakable_on_any_hit > 0 {
                            arena.strikers[caster_idx]
                                .add_unbreakable(melee.unbreakable_on_any_hit, 12.0);
                        }
                        arena.beams.push(BeamFlash {
                            from: caster_pos,
                            to: seg_end,
                            width: melee.half_width,
                            team: side,
                            style: BeamStyle::Laser,
                            card_id: Some(card_id),
                            remaining: 0.24,
                            max_duration: 0.24,
                        });
                    } else {
                        let s_mod = StrikeMod {
                            burn_on_hit: melee.burn_stacks,
                            chill_on_hit: melee.chill_stacks,
                            stun_on_hit: melee.stun_secs,
                            blood_rage_lifesteal_max: melee.blood_rage_lifesteal_max,
                            blood_rage_kb_mult: melee.blood_rage_kb_mult,
                            edge_sweetspot_dmg_mult: melee.edge_sweetspot_dmg_mult,
                            close_sweetspot_dist: melee.close_sweetspot_dist,
                            close_sweetspot_kb_mult: melee.close_sweetspot_kb_mult,
                            unbreakable_on_close_sweetspot: melee.unbreakable_on_close_sweetspot,
                            shrink_secs: melee.shrink_secs,
                            curse_on_hit: melee.curse_stacks_on_hit,
                            ally_empower_on_hit: melee.ally_empower_on_hit,
                            ..Default::default()
                        };
                        let perp = Vec2::new(-dir.y, dir.x);
                        let first_lat = melee.alternating_lateral_offset;
                        let origin0 = caster_pos + perp * first_lat;
                        let _ = physics::execute_melee_with_mod_at_origin(
                            arena,
                            caster_idx,
                            origin0,
                            dir,
                            eff_range,
                            melee.half_width,
                            swing_dmg,
                            swing_kb,
                            swing_core,
                            melee.is_radial,
                            s_mod,
                            step_num,
                            events,
                        );
                        arena.beams.push(BeamFlash {
                            from: origin0,
                            to: if melee.is_radial {
                                origin0
                            } else {
                                origin0 + dir * eff_range
                            },
                            width: if melee.is_radial {
                                eff_range * 2.0
                            } else {
                                melee.half_width
                            },
                            team: side,
                            style: beam_style,
                            card_id: Some(card_id),
                            remaining: 0.24,
                            max_duration: 0.24,
                        });
                        let extra_swings = melee.swings.saturating_sub(1);
                        for s_i in 1..=extra_swings {
                            let lat = if s_i % 2 == 1 {
                                -first_lat
                            } else {
                                first_lat
                            };
                            arena.strikers[caster_idx]
                                .pending_melee_swings
                                .push(crate::arena::PendingMeleeSwing {
                                    delay: melee.swing_interval.max(0.06) * s_i as f32,
                                    card_id,
                                    dir,
                                    range: eff_range,
                                    half_width: melee.half_width,
                                    damage: swing_dmg,
                                    knockback: swing_kb,
                                    core_speed: swing_core,
                                    is_radial: melee.is_radial,
                                    step_forward: 0.0,
                                    beam_style: Some(beam_style),
                                    tempo_on_hit: 0,
                                    shared_flurry_punch_tempo: false,
                                    lateral_offset: lat,
                                    strike_mod: s_mod,
                                });
                        }
                    }
                }
                if let Some(ref proj) = bp.projectile {
                    let base_dir = (pred_t - caster_pos).normalize_or(cast_dir);
                    let sw_consume = if proj.consume_all_swarm {
                        arena.strikers[caster_idx].take_swarm_stacks() as f32
                    } else {
                        0.0
                    };
                    let eff_radius = proj.radius + proj.scale_radius_per_swarm * sw_consume;
                    let eff_dmg_mult = 1.0 + proj.scale_dmg_pct_per_swarm * sw_consume;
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
                                radius: eff_radius,
                                remaining: proj.lifetime,
                                damage: proj.damage * ta_dmg * eff_dmg_mult,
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
                                pierce_core: proj.pierce_core,
                                hit_core: false,
                                curse_on_hit: proj.curse_stacks_on_hit,
                                ally_empower_on_pass: proj.ally_empower_on_pass,
                                direct_seek_slot: None,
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
                                        radius: eff_radius,
                                        lifetime: proj.lifetime,
                                        damage: proj.damage * ta_dmg * eff_dmg_mult,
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
                                        curse_on_hit: proj.curse_stacks_on_hit,
                                        ally_empower_on_pass: proj.ally_empower_on_pass,
                                        direct_seek_slot: None,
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
                                    radius: eff_radius,
                                    remaining: proj.lifetime,
                                    damage: proj.damage * ta_dmg * eff_dmg_mult,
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
                                    pierce_core: proj.pierce_core,
                                    hit_core: false,
                                    curse_on_hit: proj.curse_stacks_on_hit,
                                    ally_empower_on_pass: proj.ally_empower_on_pass,
                                    direct_seek_slot: None,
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
                            pred_t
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
                    } else if spawn.bracket_fortress {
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
                        for raw_bpos in
                            crate::blueprint::tofu_fortress_bracket_positions(caster_pos, dir)
                        {
                            let bpos = Vec2::new(
                                raw_bpos.x.clamp(
                                    -ARENA_HALF_W + spawn.radius + 8.0,
                                    ARENA_HALF_W - spawn.radius - 8.0,
                                ),
                                raw_bpos.y.clamp(
                                    -ARENA_HALF_H + spawn.radius + 8.0,
                                    ARENA_HALF_H - spawn.radius - 8.0,
                                ),
                            );
                            let id = arena.alloc_id();
                            arena.creations.push(Creation {
                                id,
                                owner_team: side,
                                owner_slot: slot,
                                pos: bpos,
                                radius: spawn.radius,
                                remaining: spawn.duration,
                                is_tofu_block: true,
                                is_rock_tofu: spawn.rock_hard,
                                edible_heal: if spawn.rock_hard { 0.0 } else { spawn.ally_eat_heal },
                                age: 0.0,
                            });
                        }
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
                                is_rock_tofu: spawn.rock_hard,
                                edible_heal: if spawn.rock_hard { 0.0 } else { spawn.ally_eat_heal },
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
            curse_on_hit: 0,
            ally_empower_on_pass: 0,
            direct_seek_slot: None,
            split_wall_ids: Vec::new(),
            buffed_allies: Vec::new(),
            hit_enemies: Vec::new(),
        });
    }
}

