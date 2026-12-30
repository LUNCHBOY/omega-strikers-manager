#[allow(unused_imports)]
use super::*;

/// Evaluates each Striker's behind-the-scenes personal deck in real time and arms the best affordable move.
/// Computes `(ceremony_tier, windup_secs)` for an ability card:
/// - `Tier 1 (0.11s)` for Goalie reactive movement intercepts so fast angled saves connect.
/// - `Tier 1 (0.20s)` for snappy untargeted stances/self-buffs.
/// - `Tier 1 (0.34s)` for standard targeted/offensive moves with floor telegraphs.
/// - `Tier 2 (0.46s)` for heavy signature moves (`stamina_cost >= 28`) triggering anime Super-Freeze.
pub fn is_signature_special(id: CardId) -> bool {
    juliette::is_signature_special(id)
        || dubu::is_signature_special(id)
        || kai::is_signature_special(id)
        || estelle::is_signature_special(id)
        || era::is_signature_special(id)
        || x::is_signature_special(id)
        || crate::strikers::expansion::card_index(id).is_some_and(|(_, index)| index % 4 == 3)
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
    if def.id == CardId::DubuTofuFortress {
        return (1, 0.28);
    }
    if matches!(def.id, CardId::EraDarkPotents | CardId::EraBrightPotents) {
        return (1, 0.86);
    }
    if matches!(
        def.id,
        CardId::EraEvilVortex | CardId::EraSacredVortex | CardId::EraSwarmDestruction
    ) {
        return (2, 0.80);
    }
    if let Some(CardEffect::Blueprint(bp)) = def.effects.first() {
        if bp.channel_windup_secs > 0.0 {
            return (
                if is_signature_special(def.id) { 2 } else { 1 },
                bp.channel_windup_secs,
            );
        }
        if let Some(ref melee) = bp.melee {
            if melee.windup_charge_max > 0.0 {
                let charge_secs = if role == RoleSlot::Goalie {
                    0.16 + melee.windup_charge_max * 0.24
                } else {
                    0.24 + melee.windup_charge_max
                };
                return (2, charge_secs);
            }
        }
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

/// Computes `(ceremony_tier, windup_secs)` adjusted for Striker scaling (e.g. Headhunter KO speed).
pub fn card_windup_tier_and_secs_for_striker(
    st: &crate::arena::StrikerEntity,
    def: &crate::cards::CardDef,
) -> (u8, f32) {
    let (tier, mut secs) = card_windup_tier_and_secs(def, st.role);
    if let Some(CardEffect::Blueprint(bp)) = def.effects.first() {
        if let Some(ref melee) = bp.melee {
            if melee.headhunter_windup_speed_per_ko > 0.0 && st.slayer_stacks > 0 {
                let ko = (st.slayer_stacks.min(5)) as f32;
                secs = (secs / (1.0 + melee.headhunter_windup_speed_per_ko * ko)).max(0.10);
            }
        }
    }
    (tier, secs)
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
                    Some(CardEffect::ThrowSoondubu { .. } | CardEffect::SpawnTofuWall { .. })
                )
                && !w_def.effects.first().is_some_and(|e| {
                    matches!(e, CardEffect::Blueprint(bp) if bp.spawn.is_some())
                })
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
        let mut early_charge_release = false;
        if let Some(CardEffect::Blueprint(bp)) = w_def.effects.first() {
            if let Some(ref melee) = bp.melee {
                if melee.windup_charge_max > 0.0 {
                    let elapsed = (arena.strikers[striker_idx].windup_duration
                        - arena.strikers[striker_idx].windup_timer)
                        .max(0.0);
                    let charge_t = ((elapsed - 0.16).max(0.0) / melee.windup_charge_max).clamp(0.0, 1.0);
                    arena.strikers[striker_idx].windup_take_aim_charge = charge_t * 100.0;
                    if elapsed >= 0.24 {
                        let (raw_t, _, t_rad) = resolve_move_target(arena, striker_idx, w_target);
                        let s_pos = arena.strikers[striker_idx].pos;
                        let dist_now = s_pos.distance(raw_t);
                        let urgent_save = role == RoleSlot::Goalie
                            && arena.core.vel.x * fwd < -160.0
                            && arena.core.pos.x * fwd < -280.0;
                        if urgent_save || dist_now >= melee.range * 0.90 + t_rad {
                            early_charge_release = true;
                        }
                    }
                }
            }
        }
        if arena.strikers[striker_idx].windup_timer > 0.0 && !early_charge_release {
            return;
        }
        let mut final_aim = predict_ability_aim_pos(arena, striker_idx, &w_def, w_target, 0.0);
        let s_pos = arena.strikers[striker_idx].pos;
        if w_target == MoveTarget::Core
            && !is_goalie_intercept
            && !matches!(
                w_def.effects.first(),
                Some(
                    CardEffect::WarpChargedShot { .. }
                        | CardEffect::IceDualWarp { .. }
                        | CardEffect::SpawnReflectionPrism { .. }
                        | CardEffect::SpawnStealthMine { .. }
                        | CardEffect::ThrowSoondubu { .. }
                        | CardEffect::SpawnTofuWall { .. }
                )
            )
            && !w_def.effects.first().is_some_and(|e| {
                matches!(e, CardEffect::Blueprint(bp) if bp.spawn.is_some())
            })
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
    let (tier, windup) =
        card_windup_tier_and_secs_for_striker(&arena.strikers[striker_idx], &def);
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
        Some(CardEffect::Blueprint(bp)) => {
            if let Some(ref leap) = bp.leap {
                (
                    armed_elapsed >= min_telegraph
                        && dist_reach <= leap.range * mob_mult + t_rad * 0.5,
                    1.30,
                )
            } else if let Some(ref dash) = bp.dash {
                let cap = if dash.pinball_max_bounces > 0 {
                    1500.0
                } else {
                    let st_ref = &arena.strikers[striker_idx];
                    let d_ref = st_ref.derived();
                    let missing =
                        (1.0 - (st_ref.stagger / d_ref.max_stagger.max(1.0)).clamp(0.0, 1.0))
                            .max(0.0);
                    dash.distance * (1.0 + dash.blood_rage_range_mult * missing) * mob_mult + t_rad
                };
                (armed_elapsed >= min_telegraph && dist_reach <= cap, 1.25)
            } else if armed.target == MoveTarget::None
                && (bp.add_self_swarm > 0 || bp.melee.as_ref().is_some_and(|m| m.is_radial))
            {
                (armed_elapsed >= min_telegraph, min_telegraph)
            } else if let Some(ref melee) = bp.melee {
                let ko = (arena.strikers[striker_idx].slayer_stacks.min(5)) as f32;
                let eff_range = melee.range + melee.headhunter_range_per_ko * ko;
                (
                    armed_elapsed >= min_telegraph
                        && dist_at_impact <= eff_range * 0.96 + t_rad + 22.0 * mob_mult,
                    1.45,
                )
            } else if let Some(ref spawn) = bp.spawn {
                let cap = if spawn.bracket_fortress {
                    260.0
                } else {
                    spawn.range + t_rad + 40.0
                };
                (armed_elapsed >= min_telegraph && dist_reach <= cap, 0.95)
            } else {
                (armed_elapsed >= min_telegraph, min_telegraph)
            }
        }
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
            Some(CardEffect::ThrowSoondubu { .. } | CardEffect::SpawnTofuWall { .. })
        )
        && !def.effects.first().is_some_and(|e| {
            matches!(e, CardEffect::Blueprint(bp) if bp.spawn.is_some())
        });
    let core_forward_ok = !needs_goal_side_core
        || (pred_impact_pos - pos)
            .normalize_or(Vec2::new(fwd, 0.0))
            .x
            * fwd
            >= 0.08;
    let core_safe = core_forward_ok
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
        arena.strikers[striker_idx].windup_card_upgraded =
            arena.strikers[striker_idx].queued_card_upgraded;
        arena.strikers[striker_idx].queued_card_upgraded = false;
        on_windup_started_for_striker(&mut arena.strikers[striker_idx], armed.card_id, windup);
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
            arena.strikers[idx].windup_card_upgraded = false;
            arena.strikers[idx].queued_card_upgraded = false;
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
            let skip_back_core = (wt == MoveTarget::Core
                && (arena.core.pos.x - s_pos.x) * s_fwd < 0.0
                && !matches!(
                    w_def.effects.first(),
                    Some(CardEffect::ThrowSoondubu { .. } | CardEffect::SpawnTofuWall { .. })
                )
                && !w_def.effects.first().is_some_and(|e| {
                    matches!(e, CardEffect::Blueprint(bp) if bp.spawn.is_some())
                }))
                || would_blast_core_toward_own_goal(arena, s_team, s_pos, &w_def, w_tgt_pos, wt);
            if !skip_back_core {
                execute_striker_card_targeted(arena, idx, wc, wt, step_num, events);
            }
        }
        let pending = std::mem::take(&mut arena.strikers[idx].armed_cards);
        for armed in pending {
            let a_def = card_def(armed.card_id, CardOwner::Striker(s_role));
            let a_tgt_pos = resolve_move_target(arena, idx, armed.target).0;
            let skip_back_core = (armed.target == MoveTarget::Core
                && (arena.core.pos.x - s_pos.x) * s_fwd < 0.0
                && !matches!(
                    a_def.effects.first(),
                    Some(CardEffect::ThrowSoondubu { .. } | CardEffect::SpawnTofuWall { .. })
                )
                && !a_def.effects.first().is_some_and(|e| {
                    matches!(e, CardEffect::Blueprint(bp) if bp.spawn.is_some())
                }))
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

