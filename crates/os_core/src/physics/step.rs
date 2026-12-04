#[allow(unused_imports)]
use super::*;

/// Advances the continuous 2D physics simulation by `dt` seconds.
/// Returns `Some(scoring_team)` if a goal was scored during this tick.
pub fn step_physics(
    arena: &mut ArenaState,
    dt: f32,
    _step_elapsed: f32,
    _step_duration: f32,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) -> Option<TeamSide> {
    let phys = crate::data_db::physics_config();
    // 1. Update timers, status durations, KO respawns, and stagger recovery
    for b in &mut arena.barriers {
        b.hit_cooldown = (b.hit_cooldown - dt).max(0.0);
    }
    for team in [TeamSide::Player, TeamSide::Opponent] {
        let g_idx = ArenaState::team_gate_index(team);
        if !arena.are_barriers_down(team) {
            arena.goal_gate_open[g_idx] = 0.0;
            arena.goal_gate_unlock_delay[g_idx] = 0.0;
        } else {
            let was_open = arena.goal_gate_open[g_idx] >= 1.0 - 1e-4;
            let used_delay = dt.min(arena.goal_gate_unlock_delay[g_idx]);
            arena.goal_gate_unlock_delay[g_idx] -= used_delay;
            let rem_dt = dt - used_delay;
            if rem_dt > 0.0 && !was_open {
                arena.goal_gate_open[g_idx] =
                    (arena.goal_gate_open[g_idx] + rem_dt / GOAL_GATE_SLIDE_DURATION).min(1.0);
                if arena.goal_gate_open[g_idx] >= 1.0 - 1e-4 {
                    let side_label = if team == TeamSide::Player {
                        "Your Club"
                    } else {
                        "Rival"
                    };
                    let gx = if team == TeamSide::Player {
                        -ARENA_HALF_W
                    } else {
                        ARENA_HALF_W
                    };
                    events.push(SimEvent {
                        step: step_num,
                        message: format!("{} GOAL GATE OPEN!", side_label),
                        world_pos: Some(Vec2::new(gx, 0.0)),
                        tag: EventTag::Info,
                    });
                }
            }
        }
    }
    for orb in &mut arena.orbs {
        if !orb.active {
            orb.respawn_timer -= dt;
            if orb.respawn_timer <= 0.0 {
                orb.active = true;
                orb.respawn_timer = 0.0;
            }
        }
    }
    for beam in &mut arena.beams {
        beam.remaining -= dt;
    }
    arena.beams.retain(|b| b.remaining > 0.0);
    arena.core.tick_touch_timers(dt);
    arena.global_cast_gap_timer = (arena.global_cast_gap_timer - dt).max(0.0);
    for slot_tactic in [&mut arena.player_point_tactic, &mut arena.opponent_point_tactic] {
        if let Some(t) = slot_tactic.as_mut() {
            t.remaining -= dt;
            if t.remaining <= 0.0 {
                *slot_tactic = None;
            }
        }
    }
    for cd in &mut arena.bond_trigger_cooldowns {
        cd.3 -= dt;
    }
    arena.bond_trigger_cooldowns.retain(|cd| cd.3 > 0.0);

    for creation in &mut arena.creations {
        creation.remaining -= dt;
        creation.age += dt;
    }
    arena.creations.retain(|c| c.remaining > 0.0);

    for ring in &mut arena.fire_rings {
        ring.remaining -= dt;
        for cd in &mut ring.hit_cooldowns {
            cd.2 -= dt;
        }
        ring.hit_cooldowns.retain(|cd| cd.2 > 0.0);
    }
    arena.fire_rings.retain(|r| r.remaining > 0.0);

    for patch in &mut arena.fire_trails {
        patch.remaining -= dt;
    }
    arena.fire_trails.retain(|p| p.remaining > 0.0);

    for wall in &mut arena.fire_walls {
        wall.remaining -= dt;
    }
    arena.fire_walls.retain(|w| w.remaining > 0.0);

    for prism in &mut arena.reflection_prisms {
        prism.remaining -= dt;
    }
    arena.reflection_prisms.retain(|p| p.remaining > 0.0);

    // Estelle Mine: fades invisible to enemies, detonates on enemy walk-over
    let mut mines = std::mem::take(&mut arena.stealth_mines);
    for mine in &mut mines {
        mine.elapsed += dt;
        mine.remaining -= dt;
    }
    mines.retain(|mine| {
        if mine.remaining <= 0.0 {
            return false;
        }
        let triggered = arena.strikers.iter().any(|e| {
            e.team != mine.owner_team
                && !e.is_ko()
                && !e.is_untargetable()
                && e.airborne_height() <= 24.0
                && !e.has_status(StatusKind::Evading)
                && e.pos.distance(mine.pos) <= mine.trigger_radius + e.derived().radius
        });
        if !triggered {
            return true;
        }
        let owner_idx_opt = arena.striker_index(mine.owner_team, mine.owner_slot);
        let pow_mult = owner_idx_opt
            .map(|oi| arena.strikers[oi].derived().power_mult)
            .unwrap_or(1.0);
        for ei in 0..arena.strikers.len() {
            if arena.strikers[ei].team == mine.owner_team
                || arena.strikers[ei].is_ko()
                || arena.strikers[ei].is_untargetable()
                || arena.strikers[ei].airborne_height() > 28.0
            {
                continue;
            }
            let e_rad = arena.strikers[ei].derived().radius;
            let e_pos = arena.strikers[ei].pos;
            if e_pos.distance(mine.pos) <= mine.blast_radius + e_rad {
                let radial = (e_pos - mine.pos).normalize_or(Vec2::new(mine.owner_team.forward_x(), 0.0));
                let (wall_dir, wall_dist) = ai::nearest_ko_wall_dir(e_pos);
                let kb_dir = if wall_dist < 260.0 {
                    (radial * 0.72 + wall_dir * 0.28).normalize_or(radial)
                } else {
                    radial
                };
                apply_hit_to_striker(
                    arena,
                    ei,
                    Some((mine.owner_team, mine.owner_slot)),
                    mine.damage,
                    mine.knockback,
                    kb_dir,
                    false,
                    step_num,
                    events,
                );
            }
        }
        if arena.core.pos.distance(mine.pos) <= mine.blast_radius + arena.core.radius {
            if let Some(oi) = owner_idx_opt {
                let c_dir = if arena.core.pos.distance(mine.pos) > 4.0 {
                    (arena.core.pos - mine.pos).normalize()
                } else {
                    Vec2::new(mine.owner_team.forward_x(), 0.0)
                };
                let fwd = mine.owner_team.forward_x();
                let safe_dir = if c_dir.x * fwd < 0.05 {
                    Vec2::new(fwd, c_dir.y * 0.5).normalize_or(Vec2::new(fwd, 0.0))
                } else {
                    c_dir
                };
                strike_core_along_attack(
                    arena,
                    oi,
                    safe_dir,
                    mine.core_speed * pow_mult,
                    10.0,
                    step_num,
                    events,
                );
            }
        }
        arena.beams.push(BeamFlash {
            from: mine.pos,
            to: mine.pos,
            width: mine.blast_radius * 2.0,
            team: mine.owner_team,
            style: BeamStyle::ShockRing,
            card_id: Some(CardId::EstelleMine),
            remaining: 0.30,
            max_duration: 0.30,
        });
        events.push(SimEvent {
            step: step_num,
            message: "MINE DETONATED!".to_string(),
            world_pos: Some(mine.pos),
            tag: EventTag::HeavyHit,
        });
        false
    });
    arena.stealth_mines = mines;

    let wildfire_cat_teams = (
        arena
            .strikers
            .iter()
            .any(|s| s.team == TeamSide::Player && s.has_awakening(AwakeningId::WildfireCatalyst)),
        arena
            .strikers
            .iter()
            .any(|s| s.team == TeamSide::Opponent && s.has_awakening(AwakeningId::WildfireCatalyst)),
    );
    let player_tactic = arena.point_tactic(TeamSide::Player).map(|t| (t.card_id, t.target));
    let opponent_tactic = arena
        .point_tactic(TeamSide::Opponent)
        .map(|t| (t.card_id, t.target));
    let p_megaphone = arena.team_has_relic(TeamSide::Player, CoachRelicId::TouchlineMegaphone);
    let o_megaphone = arena.team_has_relic(TeamSide::Opponent, CoachRelicId::TouchlineMegaphone);
    let p_coach_pos = arena.player_sideline_coach.pos;
    let o_coach_pos = arena.opponent_sideline_coach.pos;
    let mut resonance_detonations: Vec<(usize, Vec2, Option<(TeamSide, RoleSlot)>)> = Vec::new();

    for idx in 0..arena.strikers.len() {
        let s = &mut arena.strikers[idx];
        s.prev_pos = s.pos;
        s.strike_cooldown = (s.strike_cooldown - dt).max(0.0);
        s.card_chain_cooldown = (s.card_chain_cooldown - dt).max(0.0);
        s.body_block_cooldown = (s.body_block_cooldown - dt).max(0.0);
        s.hitstun_timer = (s.hitstun_timer - dt).max(0.0);
        s.evade_cooldown = (s.evade_cooldown - dt).max(0.0);
        s.snap_audible_cd = (s.snap_audible_cd - dt).max(0.0);
        s.stamina_rest_timer = (s.stamina_rest_timer - dt).max(0.0);
        s.fire_trail_burn_cd = (s.fire_trail_burn_cd - dt).max(0.0);
        if s.blazing_trail_remaining > 0.0 {
            s.blazing_trail_remaining = (s.blazing_trail_remaining - dt).max(0.0);
        }
        s.time_since_damaged += dt;
        s.last_hit_age += dt;
        if let Some((_, _, ref mut age)) = s.prev_hit_by {
            *age += dt;
        }
        if s.combo_timer > 0.0 {
            s.combo_timer -= dt;
        }

        let mut just_recovered_stagger = false;
        let mut resonance_triggered = false;
        let mut kings_plan_expired = false;
        for st in &mut s.statuses {
            if matches!(
                st.kind,
                StatusKind::OffenseStance | StatusKind::DefenseStance | StatusKind::Swarm
            ) {
                st.remaining = 999.0;
                continue;
            }
            st.remaining -= dt;
            if st.kind == StatusKind::Tempo && st.remaining <= 0.0 && st.potency > 1.05 {
                st.potency -= 1.0;
                st.remaining = 4.1;
            }
            if st.kind == StatusKind::Curse && st.remaining <= 0.0 {
                if s.cursed_stat_mask.count_ones() > 1 {
                    s.cursed_stat_mask &= s.cursed_stat_mask.wrapping_sub(1);
                    st.potency = s.cursed_stat_mask.count_ones() as f32;
                    st.remaining = 1.0;
                } else {
                    s.cursed_stat_mask = 0;
                }
            }
            if st.kind == StatusKind::Staggered && st.remaining <= 0.0 {
                just_recovered_stagger = true;
            }
            if st.kind == StatusKind::Resonance && st.remaining <= 0.0 {
                resonance_triggered = true;
            }
            if st.kind == StatusKind::KingsPlan && st.remaining <= 0.0 {
                kings_plan_expired = true;
            }
        }
        s.statuses.retain(|st| st.remaining > 0.0);
        if !s.has_status(StatusKind::Curse) {
            s.cursed_stat_mask = 0;
        }
        if !s.fed_timers.is_empty() {
            for ft in &mut s.fed_timers {
                *ft -= dt;
            }
            s.fed_timers.retain(|&t| t > 0.0);
            if s.fed_timers.is_empty() {
                s.statuses.retain(|st| st.kind != StatusKind::Fed);
            } else {
                let max_rem = s.fed_timers.iter().copied().fold(0.0_f32, f32::max);
                let stacks = s.fed_timers.len() as f32;
                if let Some(existing) = s.statuses.iter_mut().find(|st| st.kind == StatusKind::Fed)
                {
                    existing.remaining = max_rem;
                    existing.potency = stacks;
                } else {
                    s.statuses.push(crate::stats::StatusEffect {
                        kind: StatusKind::Fed,
                        remaining: max_rem,
                        potency: stacks,
                    });
                }
            }
        }
        if kings_plan_expired
            && !s.has_status(StatusKind::KingsPlan)
            && s.status_stacks(StatusKind::PerformancePressure) >= 3.0
        {
            s.statuses
                .retain(|st| st.kind != StatusKind::PerformancePressure);
        }
        if resonance_triggered && !s.is_ko() {
            resonance_detonations.push((idx, s.pos, s.resonance_source.take()));
        }

        if just_recovered_stagger {
            let d = s.derived();
            s.stagger = (d.max_stagger * d.stagger_recovery_ratio).max(s.stagger);
        }

        if s.is_ko() {
            s.ko_timer -= dt;
            if s.ko_timer <= 0.0 {
                s.ko_timer = 0.0;
                let derived = s.derived();
                s.pos = ArenaState::spawn_position(s.team, s.role);
                s.prev_pos = s.pos;
                s.breakdown_corner = crate::arena::nearest_safe_corner(s.pos);
                s.vel = Vec2::ZERO;
                s.knockback_vel = Vec2::ZERO;
                s.stagger = derived.max_stagger;
                s.guard = 0.0;
                s.stamina = derived.max_stamina;
                s.combo_hits = 0;
                s.combo_timer = 0.0;
                s.card_chain_cooldown = 0.0;
                s.hitstun_timer = 0.0;
                s.evade_cooldown = 0.0;
                s.ai_cast_cooldown = 0.30;
                s.stamina_rest_timer = 0.0;
                s.hand_stall_timer = 0.0;
                s.armed_elapsed = 0.0;
                s.deck_draw_timer = derived.card_draw_interval;
                s.last_played_card_uid = None;
                s.resonance_source = None;
                s.personal_deck.hand_limit = 0;
                let mut rng_state = arena.rng_state;
                s.personal_deck.discard_hand();
                s.personal_deck.draw_lcg(4, &mut rng_state);
                arena.rng_state = rng_state;
                s.windup_card = None;
                s.windup_timer = 0.0;
                s.windup_duration = 0.0;
                s.pending_burst_shots.clear();
                s.pending_melee_swings.clear();
                s.fed_timers.clear();
                s.blazing_trail_remaining = 0.0;
                s.armed_cards.clear();
                s.last_hit_by = None;
                if s.has_weight_shift_kit() {
                    s.ensure_weight_stance();
                }
                events.push(SimEvent {
                    step: step_num,
                    message: format!("{} respawned!", s.name),
                    world_pos: Some(s.pos),
                    tag: EventTag::Info,
                });
            }
            continue;
        }

        if !arena.lab_sandbox_mode {
            let team_tactic = if s.team == TeamSide::Player {
                player_tactic
            } else {
                opponent_tactic
            };
            let draw_rate = if matches!(
                team_tactic,
                Some((crate::cards::CardId::CoachsOverdrive | crate::cards::CardId::CoachTempoSurge, _))
            ) {
                1.35
            } else {
                1.0
            };
            let draw_interval = s.derived().card_draw_interval;
            s.deck_draw_timer -= dt * draw_rate;
            if s.deck_draw_timer <= 0.0 {
                let mut rng_state = arena.rng_state;
                s.personal_deck.draw_lcg(1, &mut rng_state);
                arena.rng_state = rng_state;
                s.deck_draw_timer += draw_interval;
                if s.deck_draw_timer <= 0.0 {
                    s.deck_draw_timer = draw_interval;
                }
            }
        }

        // Take Aim: Sniper cards in hand gradually charge from 0 to 100 (Empowered at 100)
        let mut max_take_aim: Option<f32> = None;
        for card in &mut s.personal_deck.hand {
            if card.def().take_aim {
                card.take_aim_charge = (card.take_aim_charge + 28.0 * dt).min(100.0);
                max_take_aim = Some(max_take_aim.map_or(card.take_aim_charge, |m| m.max(card.take_aim_charge)));
            }
        }
        if let Some((wc, _)) = s.windup_card {
            if crate::cards::card_def(wc, crate::cards::CardOwner::Striker(s.role)).take_aim {
                let wc_ch = s.windup_take_aim_charge;
                max_take_aim = Some(max_take_aim.map_or(wc_ch, |m| m.max(wc_ch)));
            }
        }
        if let Some(ch) = max_take_aim {
            s.statuses.retain(|st| st.kind != StatusKind::TakeAim);
            s.statuses.push(crate::stats::StatusEffect {
                kind: StatusKind::TakeAim,
                remaining: 1.0,
                potency: ch,
            });
        } else {
            s.statuses.retain(|st| st.kind != StatusKind::TakeAim);
        }

        if s.combo_timer <= 0.0 || s.has_status(StatusKind::Staggered) {
            s.combo_hits = 0;
            s.combo_timer = 0.0;
        }

        s.giant_growth_timer = (s.giant_growth_timer - dt).max(0.0);
        s.headhunter_buff_timer = (s.headhunter_buff_timer - dt).max(0.0);
        if s.headhunter_buff_timer <= 0.0 {
            s.headhunter_buff_stacks = 0.0;
        }
        if !s.has_status(StatusKind::Curse) {
            s.cursed_stat_mask = 0;
        }
        if s.swarm_flight_timer > 0.0 {
            s.swarm_flight_timer = (s.swarm_flight_timer - dt).max(0.0);
            if s.swarm_flight_timer <= 0.0 {
                s.statuses.retain(|st| st.kind != StatusKind::Untargetable);
                s.add_swarm_stacks(1);
            }
        }
        let d = s.derived();
        let burn_stacks = s.status_stacks(StatusKind::Burn);
        if burn_stacks > 0.0 {
            s.time_since_damaged = 0.0;
            let was_stag = s.has_status(StatusKind::Staggered);
            let opp_catalyst = if s.team == TeamSide::Player {
                wildfire_cat_teams.1
            } else {
                wildfire_cat_teams.0
            };
            let dot_mult = if opp_catalyst { 1.4 } else { 1.0 };
            let dot =
                d.max_stagger * (phys.burn_max_hp_pct_per_stack * 0.01) * burn_stacks * dot_mult * dt;
            s.stagger = (s.stagger - dot).max(0.0);
            if s.stagger <= 0.0 && !was_stag {
                s.add_status(StatusKind::Staggered, phys.staggered_duration, 1.0);
                let s_name = s.name.clone();
                let s_pos = s.pos;
                events.push(SimEvent {
                    step: step_num,
                    message: format!("BURNED OUT! {} is STAGGERED!", s_name),
                    world_pos: Some(s_pos),
                    tag: EventTag::Info,
                });
                if s.interrupt_armed_moves() {
                    events.push(SimEvent {
                        step: step_num,
                        message: format!("INTERRUPTED! {}", s_name),
                        world_pos: Some(s_pos),
                        tag: EventTag::HeavyHit,
                    });
                }
            }
        }

        let s_team = s.team;
        let s_slot = s.role;
        let pt_card = if s_team == TeamSide::Player {
            player_tactic
        } else {
            opponent_tactic
        };
        let pt_second_wind = pt_card == Some((crate::cards::CardId::SecondWind, crate::cards::MoveTarget::Striker { team: s_team, slot: s_slot }));
        let mut regen_per_sec = d.stamina_regen_per_step / 1.32;
        if pt_second_wind {
            regen_per_sec *= 1.45;
        } else if matches!(pt_card, Some((crate::cards::CardId::CoachsOverdrive, _))) {
            regen_per_sec *= 1.25;
        } else if matches!(pt_card, Some((crate::cards::CardId::DuoFortressCounter, _))) {
            regen_per_sec *= 1.15;
        }
        let (has_mega, coach_pos) = if s_team == TeamSide::Player {
            (p_megaphone, p_coach_pos)
        } else {
            (o_megaphone, o_coach_pos)
        };
        if has_mega && s.pos.distance(coach_pos) <= 300.0 {
            regen_per_sec *= 1.20;
        }
        s.stamina = (s.stamina + regen_per_sec * dt).min(d.max_stamina);
        if matches!(
            pt_card,
            Some((crate::cards::CardId::DefensiveFormation | crate::cards::CardId::CoachEmergencyBarrier, _))
        ) && s.pos.x * s_team.forward_x() < 40.0
            && s.guard < 120.0
        {
            s.guard = (s.guard + 18.0 * dt).min(120.0);
        }
        if !s.has_status(StatusKind::Staggered) {
            let mut regen_rate = if s.time_since_damaged >= d.stagger_regen_delay {
                d.stagger_regen_per_sec
            } else {
                0.0
            };
            if burn_stacks > 0.0 {
                regen_rate *= phys.burn_regen_mult;
            }
            s.stagger = (s.stagger + regen_rate * dt).min(d.max_stagger);
        }
    }

    // 1b. Resolve expired Judoist Resonance AoE explosions
    for (host_idx, center, source) in resonance_detonations {
        let host_team = arena.strikers[host_idx].team;
        let host_slot = arena.strikers[host_idx].role;
        let aoe_radius = 165.0_f32;
        for ei in 0..arena.strikers.len() {
            if arena.strikers[ei].team != host_team || arena.strikers[ei].is_ko() {
                continue;
            }
            let e_rad = arena.strikers[ei].derived().radius;
            if arena.strikers[ei].pos.distance(center) <= aoe_radius + e_rad {
                let push_dir = (arena.strikers[ei].pos - center).normalize_or(Vec2::X);
                apply_hit_to_striker(
                    arena,
                    ei,
                    source,
                    108.0,
                    255.0,
                    push_dir,
                    false,
                    step_num,
                    events,
                );
            }
        }
        if arena.core.pos.distance(center) <= aoe_radius + arena.core.radius {
            if let Some((src_team, src_slot)) = source {
                if let Some(src_idx) = arena.striker_index(src_team, src_slot) {
                    let kick_dir = (arena.core.pos - center)
                        .normalize_or(Vec2::new(src_team.forward_x(), 0.0));
                    strike_core_along_attack(
                        arena,
                        src_idx,
                        kick_dir,
                        880.0,
                        8.0,
                        step_num,
                        events,
                    );
                }
            }
        }
        arena.beams.push(BeamFlash {
            from: center,
            to: center,
            width: aoe_radius * 2.0,
            team: host_team.opposite(),
            style: BeamStyle::ShockRing,
            card_id: Some(CardId::JulietteForcePalm),
            remaining: 0.28,
            max_duration: 0.28,
        });
        events.push(SimEvent {
            step: step_num,
            message: "RESONANCE BLAST!".to_string(),
            world_pos: Some(center),
            tag: EventTag::ResonanceDetonated {
                team: host_team,
                slot: host_slot,
            },
        });
    }

    // 1c. PairBond proximity synergy triggers (Lv 1: +45 Guard & +8 Stam; Lv 2: +Haste & +Empowered)
    if !arena.lab_sandbox_mode {
        for team in [TeamSide::Player, TeamSide::Opponent] {
            for (sa, sb) in [
                (RoleSlot::Goalie, RoleSlot::Midfield),
                (RoleSlot::Goalie, RoleSlot::Striker),
                (RoleSlot::Midfield, RoleSlot::Striker),
            ] {
                let pa = arena.striker(team, sa);
                let pb = arena.striker(team, sb);
                if !pa.is_ko() && !pb.is_ko() && pa.pos.distance(pb.pos) <= 250.0 {
                    try_trigger_pair_bond(arena, team, sa, sb, step_num, events);
                }
            }
        }
    }

    // 2. Real-time autonomous Striker deck picks + Armed card triggers + AI steering + Basic Strikes
    for idx in 0..arena.strikers.len() {
        if arena.strikers[idx].is_ko() {
            continue;
        }
        if !arena.lab_sandbox_mode {
            ai::tick_autonomous_striker_deck(arena, idx, dt, step_num, events);
        }
        ai::try_trigger_armed_cards(arena, idx, dt, step_num, events);

        // Fire queued post-warp landing Charged Shot (Estelle Warp Shot)
        if let Some(mut pls) = arena.strikers[idx].pending_landing_shot.take() {
            let interrupted = arena.strikers[idx].is_ko()
                || arena.strikers[idx].has_status(StatusKind::Staggered)
                || arena.strikers[idx].has_status(StatusKind::Frozen)
                || arena.strikers[idx].has_status(StatusKind::Breakdown);
            if !interrupted {
                let s_pos = arena.strikers[idx].pos;
                let s_team = arena.strikers[idx].team;
                let s_fwd = s_team.forward_x();
                let live_pt = match pls.target {
                    MoveTarget::Core => {
                        ai::find_prism_bank_aim(arena, s_team, s_pos, arena.core.pos)
                            .unwrap_or(arena.core.pos)
                    }
                    MoveTarget::Striker { team, slot } => arena
                        .striker_index(team, slot)
                        .filter(|&i| !arena.strikers[i].is_ko() && !arena.strikers[i].is_untargetable())
                        .map(|i| {
                            ai::find_prism_bank_aim(arena, s_team, s_pos, arena.strikers[i].pos)
                                .unwrap_or(arena.strikers[i].pos)
                        })
                        .unwrap_or(s_pos + pls.aim_dir * 320.0),
                    MoveTarget::None => s_pos + pls.aim_dir * 320.0,
                };
                let des_dir = (live_pt - s_pos).normalize_or(pls.aim_dir);
                if pls.target != MoveTarget::Core || des_dir.x * s_fwd >= 0.05 {
                    pls.aim_dir = pls
                        .aim_dir
                        .lerp(des_dir, (16.0 * dt).min(1.0))
                        .normalize_or(des_dir);
                }
                arena.strikers[idx].facing = pls.aim_dir;
                pls.remaining_aim -= dt;
                if pls.remaining_aim <= 0.0 {
                    let (ta_dmg, ta_kb, ta_core, _) = ai::take_aim_multipliers(pls.take_aim_charge);
                    let mut dummy_mod = crate::cards::StrikeMod::default();
                    let _ = &mut dummy_mod;
                    fire_charged_or_laser_beam(
                        arena,
                        idx,
                        CardId::EstelleChargedShot,
                        pls.aim_dir,
                        pls.range,
                        pls.half_width,
                        pls.damage * ta_dmg,
                        pls.knockback * ta_kb,
                        pls.core_speed * ta_core,
                        dummy_mod,
                        true,
                        step_num,
                        events,
                    );
                } else {
                    arena.strikers[idx].pending_landing_shot = Some(pls);
                }
            }
        }

        // Fire queued sequential burst projectiles (e.g. Kai Fire Barrage, Estelle Fan of Ice)
        if !arena.strikers[idx].pending_burst_shots.is_empty() {
            let interrupted = arena.strikers[idx].is_ko()
                || arena.strikers[idx].has_status(StatusKind::Staggered)
                || arena.strikers[idx].has_status(StatusKind::Frozen)
                || arena.strikers[idx].has_status(StatusKind::Breakdown);
            if interrupted {
                arena.strikers[idx].pending_burst_shots.clear();
            } else {
                let mut shots = std::mem::take(&mut arena.strikers[idx].pending_burst_shots);
                let mut ready = Vec::new();
                let mut remaining = Vec::new();
                for mut sh in shots.drain(..) {
                    sh.delay -= dt;
                    if sh.delay <= 0.0 {
                        ready.push(sh);
                    } else {
                        remaining.push(sh);
                    }
                }
                arena.strikers[idx].pending_burst_shots = remaining;
                let s_pos = arena.strikers[idx].pos;
                let s_team = arena.strikers[idx].team;
                let s_slot = arena.strikers[idx].role;
                let s_fwd = s_team.forward_x();
                for sh in ready {
                    let mut dir = sh.base_dir.normalize_or(Vec2::X);
                    let mut assigned_mt = sh.assigned_mark_target;
                    let mut homing_val = sh.homing_strength;
                    if let Some(dslot) = sh.direct_seek_slot {
                        if let Some(ei) = arena.striker_index(s_team.opposite(), dslot) {
                            if !arena.strikers[ei].is_ko() && !arena.strikers[ei].is_untargetable() {
                                dir = (arena.strikers[ei].pos - s_pos).normalize_or(dir);
                            }
                        }
                        homing_val = homing_val.max(18.0);
                    } else if sh.seeks_marked {
                        let resolved_mt = assigned_mt
                            .and_then(|mt| arena.resolve_marked_target_pos(s_team, mt).map(|p| (mt, p)))
                            .or_else(|| arena.marked_targets_for(s_team, s_pos).first().copied());
                        if let Some((mt_id, tp)) = resolved_mt {
                            dir = (tp - s_pos).normalize_or(dir);
                            assigned_mt = Some(mt_id);
                        } else {
                            // No targets are Marked: fire straight in front along base_dir without tracking
                            assigned_mt = None;
                        }
                        homing_val = homing_val.max(11.0);
                    } else if sh.card_id != crate::cards::CardId::KaiFireBarrage {
                        let live_target_pos = match sh.target {
                            MoveTarget::Core => {
                                let mut est = arena.core.pos;
                                for _ in 0..4 {
                                    let flight = ((s_pos.distance(est) - 30.0).max(0.0)
                                        / sh.speed.max(200.0))
                                    .clamp(0.0, 1.35);
                                    est = ai::predict_core_trajectory(arena, flight);
                                }
                                Some(est)
                            }
                            MoveTarget::Striker { team, slot } => arena
                                .striker_index(team, slot)
                                .filter(|&i| !arena.strikers[i].is_ko())
                                .map(|i| {
                                    let mut est = arena.strikers[i].pos;
                                    for _ in 0..4 {
                                        let flight = ((s_pos.distance(est) - 30.0).max(0.0)
                                            / sh.speed.max(200.0))
                                        .clamp(0.0, 1.35);
                                        est = ai::predict_striker_pos(arena, i, flight);
                                    }
                                    est
                                }),
                            MoveTarget::None => None,
                        };
                        if let Some(tp) = live_target_pos {
                            let desired = (tp - s_pos).normalize_or(dir);
                            let max_turn = 0.95;
                            if sh.target != MoveTarget::Core || desired.x * s_fwd >= 0.05 {
                                let base_ang = dir.y.atan2(dir.x);
                                let des_ang = desired.y.atan2(desired.x);
                                let mut diff = des_ang - base_ang;
                                while diff > std::f32::consts::PI {
                                    diff -= std::f32::consts::TAU;
                                }
                                while diff < -std::f32::consts::PI {
                                    diff += std::f32::consts::TAU;
                                }
                                let clamped =
                                    base_ang + diff.clamp(-max_turn, max_turn) + sh.angle_offset;
                                dir = Vec2::new(clamped.cos(), clamped.sin());
                            } else if sh.angle_offset.abs() > 1e-4 {
                                let ang = dir.y.atan2(dir.x) + sh.angle_offset;
                                dir = Vec2::new(ang.cos(), ang.sin());
                            }
                        } else if sh.angle_offset.abs() > 1e-4 {
                            let ang = dir.y.atan2(dir.x) + sh.angle_offset;
                            dir = Vec2::new(ang.cos(), ang.sin());
                        }
                    } else if sh.angle_offset.abs() > 1e-4 {
                        let ang = dir.y.atan2(dir.x) + sh.angle_offset;
                        dir = Vec2::new(ang.cos(), ang.sin());
                    }
                    arena.strikers[idx].facing = dir;
                    let perp = Vec2::new(-dir.y, dir.x);
                    let pid = arena.alloc_id();
                    arena.projectiles.push(Projectile {
                        id: pid,
                        card_id: sh.card_id,
                        owner_team: s_team,
                        owner_slot: s_slot,
                        pos: s_pos + dir * 30.0 + perp * sh.lateral_offset,
                        vel: dir * sh.speed,
                        radius: sh.radius,
                        remaining: sh.lifetime,
                        damage: sh.damage,
                        knockback: sh.knockback,
                        core_speed: sh.core_speed,
                        pierce_players: sh.pierce_players,
                        slow_on_hit: sh.slow_on_hit,
                        spin_overcharge: false,
                        refund_stam_on_core: 0.0,
                        homing_strength: homing_val,
                        ally_shield_on_pass: sh.ally_shield_on_pass,
                        chill_stacks: sh.chill_stacks,
                        apply_shrunk_hex: sh.apply_shrunk_hex,
                        burn_stacks: sh.burn_stacks,
                        curve_spin: sh.curve_spin,
                        explode_radius: sh.explode_radius,
                        combust_on_hit: sh.combust_on_hit,
                        empowered_snipe: false,
                        apply_mark_duration: 0.0,
                        seeks_marked: sh.seeks_marked,
                        assigned_mark_target: assigned_mt,
                        stun_duration: sh.stun_duration,
                        stop_core_dead: sh.stop_core_dead,
                        pierce_core: sh.card_id == crate::cards::CardId::EraSwarmRelease,
                        hit_core: false,
                        curse_on_hit: sh.curse_on_hit,
                        ally_empower_on_pass: sh.ally_empower_on_pass,
                        direct_seek_slot: sh.direct_seek_slot,
                        split_wall_ids: Vec::new(),
                        hit_enemies: Vec::new(),
                        buffed_allies: Vec::new(),
                    });
                }
            }
        }

        // Fire queued sequential follow-up melee swings (e.g. Dubu Tofu Smash back-and-forth)
        if !arena.strikers[idx].pending_melee_swings.is_empty() {
            let interrupted = arena.strikers[idx].is_ko()
                || arena.strikers[idx].has_status(StatusKind::Staggered)
                || arena.strikers[idx].has_status(StatusKind::Frozen)
                || arena.strikers[idx].has_status(StatusKind::Grappled)
                || arena.strikers[idx].has_status(StatusKind::Breakdown);
            if interrupted {
                arena.strikers[idx].pending_melee_swings.clear();
            } else {
                let mut swings = std::mem::take(&mut arena.strikers[idx].pending_melee_swings);
                let mut ready = Vec::new();
                let mut remaining = Vec::new();
                for mut sw in swings.drain(..) {
                    sw.delay -= dt;
                    if sw.delay <= 0.0 {
                        ready.push(sw);
                    } else {
                        remaining.push(sw);
                    }
                }
                arena.strikers[idx].pending_melee_swings = remaining;
                let _s_pos = arena.strikers[idx].pos;
                let s_team = arena.strikers[idx].team;
                for sw in ready {
                    if sw.step_forward > 0.0 {
                        let rad = arena.strikers[idx].derived().radius;
                        let fwd_x = arena.strikers[idx].team.forward_x();
                        let role = arena.strikers[idx].role;
                        let mut next_p = arena.strikers[idx].pos + sw.dir * sw.step_forward;
                        next_p.x = next_p
                            .x
                            .clamp(-ARENA_HALF_W + rad, ARENA_HALF_W - rad);
                        next_p.y = next_p
                            .y
                            .clamp(-ARENA_HALF_H + rad, ARENA_HALF_H - rad);
                        if role == RoleSlot::Goalie {
                            if fwd_x > 0.0 {
                                next_p.x = next_p.x.min(-185.0);
                            } else {
                                next_p.x = next_p.x.max(185.0);
                            }
                        }
                        arena.strikers[idx].pos = next_p;
                    }
                    let cur_pos = arena.strikers[idx].pos;
                    arena.strikers[idx].facing = sw.dir;
                    let perp = Vec2::new(-sw.dir.y, sw.dir.x);
                    let swing_origin = cur_pos + perp * sw.lateral_offset;
                    let hit = execute_melee_with_mod_at_origin(
                        arena,
                        idx,
                        swing_origin,
                        sw.dir,
                        sw.range,
                        sw.half_width,
                        sw.damage,
                        sw.knockback,
                        sw.core_speed,
                        sw.is_radial,
                        sw.strike_mod,
                        step_num,
                        events,
                    );
                    if hit && sw.tempo_on_hit > 0 {
                        if !sw.shared_flurry_punch_tempo
                            || !arena.strikers[idx].flurry_punch_tempo_paid
                        {
                            arena.strikers[idx].add_tempo(sw.tempo_on_hit);
                            if sw.shared_flurry_punch_tempo {
                                arena.strikers[idx].flurry_punch_tempo_paid = true;
                            }
                        }
                    }
                    arena.beams.push(BeamFlash {
                        from: swing_origin,
                        to: if sw.is_radial {
                            swing_origin
                        } else {
                            swing_origin + sw.dir * sw.range
                        },
                        width: if sw.is_radial {
                            sw.range * 2.0
                        } else {
                            sw.half_width
                        },
                        team: s_team,
                        style: sw.beam_style.unwrap_or(if sw.is_radial {
                            BeamStyle::ShockRing
                        } else {
                            BeamStyle::MeleeSlash
                        }),
                        card_id: Some(sw.card_id),
                        remaining: 0.24,
                        max_duration: 0.24,
                    });
                }
            }
        }

        if let Some(mut leap) = arena.strikers[idx].active_leap.take() {
            leap.elapsed += dt;
            let t = (leap.elapsed / leap.duration.max(0.05)).clamp(0.0, 1.0);
            if t < 0.78 {
                if let Some(tgt) = leap.track_target {
                    let tgt_pos = match tgt {
                        MoveTarget::Core => Some(arena.core.pos),
                        MoveTarget::Striker { team, slot } => arena
                            .striker_index(team, slot)
                            .filter(|&i| !arena.strikers[i].is_ko())
                            .map(|i| arena.strikers[i].pos),
                        MoveTarget::None => None,
                    };
                    if let Some(tp) = tgt_pos {
                        let diff = tp - leap.end_pos;
                        let max_step = 380.0 * dt;
                        if diff.length() > max_step {
                            leap.end_pos += diff.normalize() * max_step;
                        } else {
                            leap.end_pos = tp;
                        }
                        let from_start = leap.end_pos - leap.start_pos;
                        if from_start.length() > 340.0 {
                            leap.end_pos = leap.start_pos + from_start.normalize() * 340.0;
                        }
                        leap.end_pos.x = leap.end_pos.x.clamp(-ARENA_HALF_W + 45.0, ARENA_HALF_W - 45.0);
                        leap.end_pos.y = leap.end_pos.y.clamp(-ARENA_HALF_H + 45.0, ARENA_HALF_H - 45.0);
                    }
                }
            }
            let mut next_pos = leap.start_pos.lerp(leap.end_pos, t);
            if arena.strikers[idx].role == RoleSlot::Goalie {
                let fwd = arena.strikers[idx].team.forward_x();
                if fwd > 0.0 {
                    next_pos.x = next_pos.x.min(-185.0);
                } else {
                    next_pos.x = next_pos.x.max(185.0);
                }
            }
            arena.strikers[idx].pos = next_pos;
            arena.strikers[idx].vel = Vec2::ZERO;
            let early_core_intercept = leap.slam_on_land
                && t >= 0.72
                && arena.core.pos.distance(next_pos)
                    <= arena.strikers[idx].derived().radius + arena.core.radius + 32.0;
            if t < 1.0 && !early_core_intercept {
                arena.strikers[idx].active_leap = Some(leap);
            } else if leap.slam_on_land {
                let side = arena.strikers[idx].team;
                let slot = arena.strikers[idx].role;
                let fwd = side.forward_x();
                let dest = arena.strikers[idx].pos;
                let step_dir = (leap.end_pos - leap.start_pos).normalize_or(Vec2::new(fwd, 0.0));
                let targets_hit = execute_melee_counting_hits(
                    arena,
                    idx,
                    step_dir,
                    leap.radius,
                    leap.radius,
                    leap.damage,
                    leap.knockback,
                    leap.core_speed,
                    true,
                    crate::cards::StrikeMod {
                        stun_on_hit: leap.stun_secs,
                        ..Default::default()
                    },
                    step_num,
                    events,
                );
                if targets_hit > 0 && leap.tempo_per_hit > 0 {
                    let new_t = arena.strikers[idx].add_tempo(targets_hit * leap.tempo_per_hit);
                    if leap.tempo_self_draw_req > 0 && new_t >= leap.tempo_self_draw_req {
                        let excl = leap.card_uid.or(arena.strikers[idx].last_played_card_uid);
                        let mut rng_state = arena.rng_state;
                        arena.strikers[idx].personal_deck.draw_specific_card_lcg(
                            leap.card_id,
                            excl,
                            &mut rng_state,
                        );
                        arena.rng_state = rng_state;
                    }
                }
                if leap.burn_aoe > 0.0 {
                    trigger_burn_splash(
                        arena,
                        side,
                        slot,
                        dest,
                        leap.radius,
                        0.0,
                        leap.burn_aoe,
                        step_num,
                        events,
                    );
                }
                if leap.ignite_core {
                    arena.core.flame_charge_timer = arena.core.flame_charge_timer.max(4.0);
                }
                arena.beams.push(BeamFlash {
                    from: dest,
                    to: dest,
                    width: leap.radius * 2.0,
                    team: side,
                    style: BeamStyle::ShockRing,
                    card_id: Some(leap.card_id),
                    remaining: 0.30,
                    max_duration: 0.30,
                });
                if leap.spawn_creation {
                    let id = arena.alloc_id();
                    arena.creations.push(Creation {
                        id,
                        owner_team: side,
                        owner_slot: slot,
                        pos: dest,
                        radius: 46.0,
                        remaining: 3.5,
                        is_tofu_block: false,
                        is_rock_tofu: false,
                        edible_heal: 0.0,
                        age: 0.0,
                    });
                }
                let actor_name = arena.strikers[idx].name.clone();
                events.push(SimEvent {
                    step: step_num,
                    message: format!("LANDING SLAM! {}", actor_name),
                    world_pos: Some(dest),
                    tag: EventTag::LeapLanded {
                        card_id: leap.card_id,
                        team: side,
                        slot,
                    },
                });
                if leap.swap_stance_on_land {
                    let entered = arena.strikers[idx].swap_weight_stance();
                    events.push(SimEvent {
                        step: step_num,
                        message: if entered == StatusKind::OffenseStance {
                            "STANCE: OFFENSE".to_string()
                        } else {
                            "STANCE: DEFENSE".to_string()
                        },
                        world_pos: Some(dest),
                        tag: EventTag::StanceSwitched {
                            team: side,
                            slot,
                            offense: entered == StatusKind::OffenseStance,
                        },
                    });
                }
                let move_spd = arena.strikers[idx].derived().move_speed;
                arena.strikers[idx].vel = arena.strikers[idx].facing * (move_spd * 0.65);
            } else {
                let move_spd = arena.strikers[idx].derived().move_speed;
                let step_dir = (leap.end_pos - leap.start_pos).normalize_or(Vec2::ZERO);
                arena.strikers[idx].vel = step_dir * (move_spd * 0.85);
            }
        } else if let Some(mut dash) = arena.strikers[idx].active_dash.take() {
            let is_pinball = dash.pinball_bounces_remaining > 0 || dash.pinball_time_remaining > 0.0;
            if is_pinball {
                dash.pinball_time_remaining = (dash.pinball_time_remaining - dt).max(0.0);
                for cd in &mut dash.pinball_cooldowns {
                    cd.1 -= dt;
                }
                dash.pinball_cooldowns.retain(|cd| cd.1 > 0.0);
                if dash.pinball_time_remaining <= 0.0 {
                    dash.remaining_distance = 0.0;
                }
            }
            let step_dist = (dash.speed * dt).min(dash.remaining_distance);
            let total_d = dash.total_distance.max(dash.remaining_distance).max(1.0);
            let prev_t = (1.0 - (dash.remaining_distance / total_d)).clamp(0.0, 1.0);
            let next_t =
                (1.0 - ((dash.remaining_distance - step_dist) / total_d)).clamp(0.0, 1.0);
            let perp = Vec2::new(-dash.dir.y, dash.dir.x);
            let weave_delta = if dash.lateral_weave > 0.0 {
                let s0 = (prev_t * std::f32::consts::TAU).sin() * dash.lateral_weave;
                let s1 = (next_t * std::f32::consts::TAU).sin() * dash.lateral_weave;
                perp * (s1 - s0)
            } else {
                Vec2::ZERO
            };
            arena.strikers[idx].pos += dash.dir * step_dist + weave_delta;
            if is_pinball {
                let c_rad = arena.strikers[idx].derived().radius;
                if arena.strikers[idx].pos.x <= -ARENA_HALF_W + c_rad {
                    arena.strikers[idx].pos.x = -ARENA_HALF_W + c_rad;
                    dash.dir.x = dash.dir.x.abs();
                } else if arena.strikers[idx].pos.x >= ARENA_HALF_W - c_rad {
                    arena.strikers[idx].pos.x = ARENA_HALF_W - c_rad;
                    dash.dir.x = -dash.dir.x.abs();
                }
                if arena.strikers[idx].pos.y <= -ARENA_HALF_H + c_rad {
                    arena.strikers[idx].pos.y = -ARENA_HALF_H + c_rad;
                    dash.dir.y = dash.dir.y.abs();
                } else if arena.strikers[idx].pos.y >= ARENA_HALF_H - c_rad {
                    arena.strikers[idx].pos.y = ARENA_HALF_H - c_rad;
                    dash.dir.y = -dash.dir.y.abs();
                }
                if arena.strikers[idx].role == RoleSlot::Goalie {
                    let fwd = arena.strikers[idx].team.forward_x();
                    if fwd > 0.0 && arena.strikers[idx].pos.x > -235.0 {
                        arena.strikers[idx].pos.x = -235.0;
                        dash.dir.x = -dash.dir.x.abs();
                    } else if fwd < 0.0 && arena.strikers[idx].pos.x < 235.0 {
                        arena.strikers[idx].pos.x = 235.0;
                        dash.dir.x = dash.dir.x.abs();
                    }
                }
            } else if arena.strikers[idx].role == RoleSlot::Goalie {
                let fwd = arena.strikers[idx].team.forward_x();
                if fwd > 0.0 {
                    arena.strikers[idx].pos.x = arena.strikers[idx].pos.x.min(-185.0);
                } else {
                    arena.strikers[idx].pos.x = arena.strikers[idx].pos.x.max(185.0);
                }
            }
            arena.strikers[idx].facing = dash.dir;
            dash.remaining_distance -= step_dist;

            let caster_team = arena.strikers[idx].team;
            let caster_slot = arena.strikers[idx].role;
            let caster_pos = arena.strikers[idx].pos;
            let caster_rad = arena.strikers[idx].derived().radius;
            let pow_mult = arena.strikers[idx].derived().power_mult;
            let mut stopped_early = false;
            let mut pinball_bounced_this_tick = false;

            for enemy_idx in 0..arena.strikers.len() {
                if arena.strikers[enemy_idx].team == caster_team
                    || arena.strikers[enemy_idx].is_ko()
                {
                    continue;
                }
                let enemy_slot = arena.strikers[enemy_idx].role;
                if is_pinball {
                    if dash
                        .pinball_cooldowns
                        .iter()
                        .any(|(sl, _)| *sl == Some(enemy_slot))
                    {
                        continue;
                    }
                } else if dash.hit_enemies.contains(&enemy_slot) {
                    continue;
                }
                let enemy_rad = arena.strikers[enemy_idx].derived().radius;
                if arena.strikers[enemy_idx].pos.distance(caster_pos)
                    <= caster_rad + enemy_rad + 14.0
                {
                    if !is_pinball {
                        dash.hit_enemies.push(enemy_slot);
                    }
                    let hits = dash.hits.max(1);
                    let mut landed_any = false;
                    for h in 0..hits {
                        let kb = if h + 1 == hits {
                            dash.knockback
                        } else {
                            dash.knockback * 0.25
                        };
                        if apply_hit_to_striker(
                            arena,
                            enemy_idx,
                            Some((caster_team, caster_slot)),
                            dash.damage,
                            kb,
                            dash.dir,
                            false,
                            step_num,
                            events,
                        ) {
                            landed_any = true;
                        }
                    }
                    if landed_any && dash.drag_targets && !dash.dragged_enemies.iter().any(|(sl, _)| *sl == enemy_slot) {
                        let carry_kb = arena.strikers[enemy_idx]
                            .knockback_vel
                            .length()
                            .max(dash.knockback * 0.72);
                        dash.dragged_enemies.push((enemy_slot, carry_kb));
                    }
                    if landed_any && dash.burn_on_hit > 0.0 {
                        arena.strikers[enemy_idx].add_burn(dash.burn_on_hit, 5.0);
                    }
                    if landed_any
                        && dash.grapple_stun_secs > 0.0
                        && !arena.strikers[enemy_idx].has_status(StatusKind::StatusImmune)
                    {
                        arena.strikers[enemy_idx].add_status(
                            StatusKind::Grappled,
                            dash.grapple_stun_secs,
                            1.0,
                        );
                        arena.strikers[enemy_idx].hitstun_timer = arena.strikers[enemy_idx]
                            .hitstun_timer
                            .max(dash.grapple_stun_secs);
                        let _ = arena.strikers[enemy_idx].interrupt_armed_moves();
                        let v_name = arena.strikers[enemy_idx].name.clone();
                        let v_pos = arena.strikers[enemy_idx].pos;
                        events.push(SimEvent {
                            step: step_num,
                            message: format!("{} GRAPPLED! ({:.0}s)", v_name, dash.grapple_stun_secs),
                            world_pos: Some(v_pos),
                            tag: EventTag::HeavyHit,
                        });
                    }
                    if landed_any && (is_pinball || !dash.granted_tempo) && dash.tempo_gain_on_hit > 0 {
                        dash.granted_tempo = true;
                        let new_t = arena.strikers[idx].add_tempo(dash.tempo_gain_on_hit);
                        if dash.tempo_self_draw_req > 0 && new_t >= dash.tempo_self_draw_req {
                            let excl = dash.card_uid.or(arena.strikers[idx].last_played_card_uid);
                            let mut rng_state = arena.rng_state;
                            arena.strikers[idx]
                                .personal_deck
                                .draw_specific_card_lcg(dash.card_id, excl, &mut rng_state);
                            arena.rng_state = rng_state;
                        }
                    }
                    if is_pinball {
                        dash.pinball_cooldowns.push((Some(enemy_slot), 0.28));
                        dash.pinball_bounces_remaining =
                            dash.pinball_bounces_remaining.saturating_sub(1);
                        pinball_bounced_this_tick = true;
                        if dash.pinball_bounces_remaining == 0 {
                            stopped_early = true;
                            dash.remaining_distance = 0.0;
                        } else {
                            let fwd_x = caster_team.forward_x();
                            let is_goalie = caster_slot == RoleSlot::Goalie;
                            let next_enemy_or_core = arena
                                .strikers
                                .iter()
                                .filter(|other| {
                                    other.team != caster_team
                                        && !other.is_ko()
                                        && !dash
                                            .pinball_cooldowns
                                            .iter()
                                            .any(|(sl, _)| *sl == Some(other.role))
                                        && (!is_goalie || other.pos.x * fwd_x < -120.0)
                                })
                                .min_by(|a, b| {
                                    a.pos
                                        .distance_squared(caster_pos)
                                        .total_cmp(&b.pos.distance_squared(caster_pos))
                                })
                                .map(|other| (other.pos - caster_pos).normalize_or(-dash.dir))
                                .or_else(|| {
                                    (!dash.pinball_cooldowns.iter().any(|(sl, _)| sl.is_none())
                                        && (!is_goalie || arena.core.pos.x * fwd_x < -120.0))
                                        .then(|| {
                                            (arena.core.pos - caster_pos).normalize_or(-dash.dir)
                                        })
                                });
                            if let Some(next_dir) = next_enemy_or_core {
                                dash.dir = next_dir;
                                dash.remaining_distance = if is_goalie { 520.0 } else { 1400.0 };
                            } else if is_goalie {
                                let anchor = Vec2::new(
                                    -fwd_x * 610.0,
                                    (caster_pos.y * -0.45).clamp(-90.0, 90.0),
                                );
                                dash.dir = (anchor - caster_pos).normalize_or(-dash.dir);
                                dash.remaining_distance =
                                    caster_pos.distance(anchor).clamp(140.0, 520.0);
                            } else {
                                dash.dir =
                                    (-dash.dir + Vec2::new(0.0, 0.45)).normalize_or(-dash.dir);
                                dash.remaining_distance = 1400.0;
                            }
                        }
                        break;
                    } else if dash.stop_on_first_hit {
                        stopped_early = true;
                        dash.remaining_distance = 0.0;
                        break;
                    }
                }
            }

            let core_on_cd = is_pinball
                && dash.pinball_cooldowns.iter().any(|(sl, _)| sl.is_none());
            if dash.drag_targets {
                let opp_team = caster_team.opposite();
                for &(d_slot, saved_kb) in &dash.dragged_enemies {
                    if let Some(d_idx) = arena.striker_index(opp_team, d_slot) {
                        if !arena.strikers[d_idx].is_ko() {
                            let d_rad = arena.strikers[d_idx].derived().radius;
                            let drag_pos = caster_pos + dash.dir * (caster_rad + d_rad + 6.0);
                            arena.strikers[d_idx].pos = Vec2::new(
                                drag_pos.x.clamp(-ARENA_HALF_W + 4.0, ARENA_HALF_W - 4.0),
                                drag_pos.y.clamp(-ARENA_HALF_H + 4.0, ARENA_HALF_H - 4.0),
                            );
                            arena.strikers[d_idx].vel = Vec2::ZERO;
                            arena.strikers[d_idx].hitstun_timer =
                                arena.strikers[d_idx].hitstun_timer.max(0.14);
                            arena.strikers[d_idx].knockback_vel = dash.dir * saved_kb;
                        }
                    }
                }
            }
            if !stopped_early
                && !pinball_bounced_this_tick
                && !core_on_cd
                && (is_pinball || !dash.hit_core)
                && arena.core.pos.distance(caster_pos) <= caster_rad + arena.core.radius + 16.0
            {
                dash.hit_core = true;
                if dash.drag_targets && caster_slot == RoleSlot::Goalie {
                    let strike_dir = ai::choose_best_core_shot_dir(
                        arena,
                        caster_team,
                        caster_slot,
                        arena.core.pos,
                        Vec2::new(-caster_team.forward_x() * ARENA_HALF_W, 0.0),
                    );
                    strike_core_along_attack(
                        arena,
                        idx,
                        strike_dir,
                        dash.core_speed * pow_mult,
                        10.0,
                        step_num,
                        events,
                    );
                } else if dash.drag_targets {
                    dash.dragging_core = true;
                    arena.core.record_touch(caster_team, caster_slot, false);
                } else if dash.stop_core_dead {
                    arena.core.vel = Vec2::ZERO;
                    arena.core.spin_boost_timer = 0.0;
                    arena.core.flame_charge_timer = 0.0;
                    arena.core.accel_timer = 0.0;
                    arena.core.curve_spin = 0.0;
                    arena.core.overcharge_pierce = false;
                    arena.core.record_touch(caster_team, caster_slot, false);
                    events.push(SimEvent {
                        step: step_num,
                        message: "CORE STOPPED!".to_string(),
                        world_pos: Some(arena.core.pos),
                        tag: EventTag::HeavyHit,
                    });
                } else {
                    let strike_dir = if caster_slot == RoleSlot::Goalie
                        && arena.core.pos.x * caster_team.forward_x() < -120.0
                    {
                        ai::choose_best_core_shot_dir(
                            arena,
                            caster_team,
                            caster_slot,
                            arena.core.pos,
                            Vec2::new(-caster_team.forward_x() * ARENA_HALF_W, 0.0),
                        )
                    } else {
                        dash.dir
                    };
                    strike_core_along_attack(
                        arena,
                        idx,
                        strike_dir,
                        dash.core_speed * pow_mult,
                        10.0,
                        step_num,
                        events,
                    );
                }
                if dash.ignite_core {
                    arena.core.flame_charge_timer = arena.core.flame_charge_timer.max(4.0);
                }
                if dash.spin_core {
                    arena.core.spin_boost_timer = arena.core.spin_boost_timer.max(3.5);
                    arena.core.overcharge_pierce = true;
                }
                if (is_pinball || !dash.granted_tempo) && dash.tempo_gain_on_hit > 0 {
                    dash.granted_tempo = true;
                    let new_t = arena.strikers[idx].add_tempo(dash.tempo_gain_on_hit);
                    if dash.tempo_self_draw_req > 0 && new_t >= dash.tempo_self_draw_req {
                        let excl = dash.card_uid.or(arena.strikers[idx].last_played_card_uid);
                        let mut rng_state = arena.rng_state;
                        arena.strikers[idx]
                            .personal_deck
                            .draw_specific_card_lcg(dash.card_id, excl, &mut rng_state);
                        arena.rng_state = rng_state;
                    }
                }
                if is_pinball {
                    dash.pinball_cooldowns.push((None, 0.30));
                    dash.pinball_bounces_remaining =
                        dash.pinball_bounces_remaining.saturating_sub(1);
                    if dash.pinball_bounces_remaining == 0 {
                        stopped_early = true;
                        dash.remaining_distance = 0.0;
                    } else {
                        let fwd_x = caster_team.forward_x();
                        let is_goalie = caster_slot == RoleSlot::Goalie;
                        let next_enemy = arena
                            .strikers
                            .iter()
                            .filter(|other| {
                                other.team != caster_team
                                    && !other.is_ko()
                                    && (!is_goalie || other.pos.x * fwd_x < -120.0)
                            })
                            .min_by(|a, b| {
                                a.pos
                                    .distance_squared(caster_pos)
                                    .total_cmp(&b.pos.distance_squared(caster_pos))
                            })
                            .map(|other| (other.pos - caster_pos).normalize_or(-dash.dir));
                        if let Some(next_dir) = next_enemy {
                            dash.dir = next_dir;
                            dash.remaining_distance = if is_goalie { 520.0 } else { 1400.0 };
                        } else if is_goalie {
                            let anchor = Vec2::new(
                                -fwd_x * 610.0,
                                (caster_pos.y * -0.45).clamp(-90.0, 90.0),
                            );
                            dash.dir = (anchor - caster_pos).normalize_or(-dash.dir);
                            dash.remaining_distance =
                                caster_pos.distance(anchor).clamp(140.0, 520.0);
                        } else {
                            dash.dir =
                                (-dash.dir + Vec2::new(0.0, 0.45)).normalize_or(-dash.dir);
                            dash.remaining_distance = 1400.0;
                        }
                    }
                } else if dash.stop_on_first_hit {
                    stopped_early = true;
                    dash.remaining_distance = 0.0;
                }
            }
            if dash.drag_targets && dash.dragging_core {
                let c_rad = arena.core.radius;
                let carry_pos = caster_pos + dash.dir * (caster_rad + c_rad + 4.0);
                arena.core.pos = Vec2::new(
                    carry_pos.x.clamp(-ARENA_HALF_W + c_rad, ARENA_HALF_W - c_rad),
                    carry_pos.y.clamp(-ARENA_HALF_H + c_rad, ARENA_HALF_H - c_rad),
                );
                arena.core.vel = dash.dir * dash.core_speed;
            }

            if dash.remaining_distance > 1.0 && !stopped_early {
                arena.strikers[idx].active_dash = Some(dash);
            } else if dash.swap_stance_after {
                let entered = arena.strikers[idx].swap_weight_stance();
                events.push(SimEvent {
                    step: step_num,
                    message: if entered == StatusKind::OffenseStance {
                        "STANCE: OFFENSE".to_string()
                    } else {
                        "STANCE: DEFENSE".to_string()
                    },
                    world_pos: Some(caster_pos),
                    tag: EventTag::StanceSwitched {
                        team: caster_team,
                        slot: caster_slot,
                        offense: entered == StatusKind::OffenseStance,
                    },
                });
            }
        } else {
            let (raw_desired_vel, strike_dir) = if arena.strikers[idx].has_status(StatusKind::Grappled)
                || (arena.lab_sandbox_mode
                    && !arena.strikers[idx].has_status(StatusKind::Breakdown)
                    && arena.strikers[idx].armed_cards.is_empty()
                    && arena.strikers[idx].windup_card.is_none())
            {
                (Vec2::ZERO, None)
            } else {
                ai::compute_striker_ai(arena, idx)
            };
            let derived = arena.strikers[idx].derived();
            let pt_for_striker = arena
                .point_tactic(arena.strikers[idx].team)
                .map(|t| t.card_id);
            let mut desired_vel = match pt_for_striker {
                Some(crate::cards::CardId::TacticalPress) => raw_desired_vel * 1.14,
                Some(crate::cards::CardId::CoachTempoSurge) => raw_desired_vel * 1.12,
                Some(crate::cards::CardId::DuoTwinBlitz) => raw_desired_vel * 1.15,
                _ => raw_desired_vel,
            };
            let windup_slows_move = arena.strikers[idx]
                .windup_card
                .as_ref()
                .is_some_and(|(cid, _)| {
                    !matches!(
                        cid,
                        CardId::DubuSpicySoondubu | CardId::DubuSoupySoondubu
                    )
                });
            if windup_slows_move || arena.strikers[idx].pending_landing_shot.is_some() {
                desired_vel *= 0.04;
            } else if !arena.strikers[idx].pending_melee_swings.is_empty() {
                desired_vel *= 0.22;
            }
            let barriers_down = arena.are_barriers_down(arena.strikers[idx].team);
            let s = &mut arena.strikers[idx];
            let accel = if s.role == RoleSlot::Goalie && !barriers_down {
                derived.steering_accel * 0.37
            } else if s.role == RoleSlot::Goalie {
                derived.steering_accel * 0.50
            } else {
                derived.steering_accel
            };
            let kb_len = s.knockback_vel.length();
            let stunned = s.hitstun_timer > 0.0;
            if stunned {
                // Suppress forward AI steering during active hit-stun
                s.vel = s.vel.lerp(Vec2::ZERO, (14.0 * dt).min(1.0));
                if kb_len > 95.0 {
                    s.facing = -s.knockback_vel.normalize_or(Vec2::X);
                }
            } else {
                s.vel = s.vel.lerp(desired_vel, (accel * dt).min(1.0));
                if s.windup_card.is_none() && desired_vel.length_squared() > 25.0 {
                    s.facing = desired_vel.normalize();
                }
            }
            s.pos += (s.vel + s.knockback_vel) * dt;
            let base_drag = if s.has_status(StatusKind::Staggered) {
                phys.kb_drag_staggered
            } else {
                phys.kb_drag_normal
            };
            let kb_drag = if kb_len > 310.0 {
                base_drag * 0.90
            } else {
                base_drag * 1.12
            };
            s.knockback_vel *= (-kb_drag * dt).exp();
            if s.knockback_vel.length() < 8.0 {
                s.knockback_vel = Vec2::ZERO;
            }

            if kb_len <= 110.0 && !stunned {
                if let Some(dir) = strike_dir {
                    let mut cd_mult = if s.role == RoleSlot::Goalie {
                        phys.goalie_strike_cooldown_mult
                    } else {
                        1.0
                    };
                    if s.role == RoleSlot::Goalie
                        && matches!(
                            pt_for_striker,
                            Some(
                                crate::cards::CardId::DefensiveFormation
                                    | crate::cards::CardId::CoachEmergencyBarrier
                            )
                        )
                    {
                        cd_mult *= 0.75;
                    }
                    s.strike_cooldown = derived.strike_cooldown * cd_mult;
                    s.last_cast_upgraded = false;
                    strike_core(
                        arena,
                        idx,
                        dir,
                        derived.core_hit_speed,
                        12.0,
                        step_num,
                        events,
                    );
                }
            }
        }
        let s_team = arena.strikers[idx].team;
        let s_slot = arena.strikers[idx].role;
        if arena.strikers[idx].last_cast_upgraded
            && arena.strikers[idx].windup_card.is_none()
            && arena.strikers[idx].active_dash.is_none()
            && arena.strikers[idx].active_leap.is_none()
            && arena.strikers[idx].pending_burst_shots.is_empty()
            && arena.strikers[idx].pending_melee_swings.is_empty()
            && arena.strikers[idx].pending_landing_shot.is_none()
            && !arena
                .projectiles
                .iter()
                .any(|p| p.owner_team == s_team && p.owner_slot == s_slot)
        {
            arena.strikers[idx].last_cast_upgraded = false;
        }
    }

    // 3. Striker collisions with creations, other strikers, Clutch Evades, Wall Slams & Arena Edge KOs
    for idx in 0..arena.strikers.len() {
        if arena.strikers[idx].is_ko() {
            continue;
        }
        let rad = arena.strikers[idx].derived().radius;

        if arena.strikers[idx].airborne_height() <= 24.0 {
            let s_team = arena.strikers[idx].team;
            let max_stag = arena.strikers[idx].derived().max_stagger;
            let chef_mult = if arena
                .strikers
                .iter()
                .any(|st| st.team == s_team && st.has_awakening(AwakeningId::FiveStarChef))
            {
                1.4
            } else {
                1.0
            };
            for c_idx in 0..arena.creations.len() {
                if arena.creations[c_idx].remaining <= 0.0 {
                    continue;
                }
                let c_pos = arena.creations[c_idx].pos;
                let c_rad = arena.creations[c_idx].radius;
                let diff = arena.strikers[idx].pos - c_pos;
                let min_d = rad + c_rad;
                let d = diff.length();
                if arena.creations[c_idx].is_tofu_block
                    && !arena.creations[c_idx].is_rock_tofu
                    && arena.creations[c_idx].edible_heal > 0.0
                    && arena.creations[c_idx].age >= 0.15
                    && arena.creations[c_idx].owner_team == s_team
                    && d <= min_d + 4.0
                    && arena.strikers[idx].can_eat_food()
                    && arena.strikers[idx].stagger < max_stag - 0.5
                {
                    let heal = arena.creations[c_idx].edible_heal * chef_mult;
                    arena.creations[c_idx].remaining = 0.0;
                    let s = &mut arena.strikers[idx];
                    s.eat_one_food();
                    s.stagger = (s.stagger + heal).min(max_stag);
                    let s_name = s.name.clone();
                    events.push(SimEvent {
                        step: step_num,
                        message: format!("{} ate Tofu Block! +{:.0} HP", s_name, heal),
                        world_pos: Some(c_pos),
                        tag: EventTag::PowerOrb,
                    });
                    continue;
                }
                if d < min_d && d > 1e-4 {
                    arena.strikers[idx].pos += (diff / d) * (min_d - d);
                }
            }
        }
        arena.creations.retain(|c| c.remaining > 0.0);

        let pos = arena.strikers[idx].pos;
        let kb_speed = arena.strikers[idx].knockback_vel.length();
        let hit_x_edge = pos.x.abs() >= ARENA_HALF_W - rad - 6.0;
        let hit_y_edge = pos.y.abs() >= ARENA_HALF_H - rad - 6.0;
        let ko_thresh = if arena.strikers[idx].has_status(StatusKind::Staggered) {
            phys.staggered_ko_threshold
        } else {
            phys.ko_speed_threshold
        };
        if (hit_x_edge || hit_y_edge)
            && kb_speed >= ko_thresh
            && !arena.strikers[idx].has_status(StatusKind::Evading)
        {
            let victim_name = arena.strikers[idx].name.clone();
            let victim_id = arena.strikers[idx].id;
            let last_attacker = arena.strikers[idx].last_hit_by;
            let ko_assist = arena.strikers[idx].prev_hit_by;
            let victim = &mut arena.strikers[idx];
            victim.ko_timer = phys.ko_respawn_time;
            victim.vel = Vec2::ZERO;
            victim.knockback_vel = Vec2::ZERO;
            victim.guard = 0.0;
            victim.combo_hits = 0;
            victim.combo_timer = 0.0;
            victim.slayer_stacks = 0;
            victim.giant_growth_timer = 0.0;
            victim.headhunter_buff_timer = 0.0;
            victim.headhunter_buff_stacks = 0.0;
            victim.cursed_stat_mask = 0;
            victim.swarm_stacks = 0;
            victim.swarm_flight_timer = 0.0;
            victim.active_dash = None;
            victim.active_leap = None;
            victim.windup_card = None;
            victim.windup_timer = 0.0;
            victim.windup_duration = 0.0;
            victim.pending_burst_shots.clear();
            victim.pending_melee_swings.clear();
            victim.fed_timers.clear();
            victim.blazing_trail_remaining = 0.0;
            victim.armed_cards.clear();
            victim.statuses.clear();
            victim.last_hit_by = None;
            victim.last_hit_age = 0.0;
            victim.prev_hit_by = None;
            victim.pos.x = pos.x.clamp(-ARENA_HALF_W + rad, ARENA_HALF_W - rad);
            victim.pos.y = pos.y.clamp(-ARENA_HALF_H + rad, ARENA_HALF_H - rad);

            let mut msg = format!("KO! {} knocked out of the arena!", victim_name);
            let mut ko_info: Option<KoCelebrationInfo> = None;
            if let Some((atk_team, atk_slot)) = last_attacker {
                if let Some(atk_idx) = arena.striker_index(atk_team, atk_slot) {
                    let attacker_id = arena.strikers[atk_idx].id;
                    let attacker_name = arena.strikers[atk_idx].name.clone();
                    let atk = &mut arena.strikers[atk_idx];
                    atk.contribution.knockouts += 1;
                    atk.xp_in_match += 22;
                    let is_slayer =
                        atk.id == StrikerId::X || atk.has_awakening(AwakeningId::Headhunter);
                    if is_slayer {
                        atk.slayer_stacks += 1;
                        if atk.has_awakening(AwakeningId::Headhunter) {
                            let max_stag = atk.derived().max_stagger;
                            atk.stagger = (atk.stagger + max_stag * 0.35).min(max_stag);
                        }
                        msg = format!(
                            "KO! {} knocked out {}! (SLAYER x{})",
                            atk.name, victim_name, atk.slayer_stacks
                        );
                    } else {
                        msg = format!("KO! {} knocked out {}!", atk.name, victim_name);
                    }

                    let mut assister_id = None;
                    let mut assister_name = None;
                    if let Some((ast_team, ast_slot, age)) = ko_assist {
                        if ast_team == atk_team && ast_slot != atk_slot && age <= 6.5 {
                            if let Some(ast_idx) = arena.striker_index(ast_team, ast_slot) {
                                let ast = &mut arena.strikers[ast_idx];
                                ast.contribution.assists += 1;
                                ast.xp_in_match += 12;
                                assister_id = Some(ast.id);
                                assister_name = Some(ast.name.clone());
                            }
                        }
                    }

                    ko_info = Some(KoCelebrationInfo {
                        attacker_team: atk_team,
                        attacker_id,
                        attacker_slot: atk_slot,
                        attacker_name,
                        victim_id,
                        victim_name: victim_name.clone(),
                        assister_id,
                        assister_name,
                        ko_pos: pos,
                    });
                }
            }
            arena.last_ko_info = ko_info;
            apply_arena_hitstop(
                arena,
                phys.hitstop_ko_secs,
                true,
                phys.hitstop_cooldown_secs,
                phys.hitstop_heavy_secs,
            );
            events.push(SimEvent {
                step: step_num,
                message: msg,
                world_pos: Some(pos),
                tag: EventTag::Knockout,
            });
            continue;
        } else if (hit_x_edge || hit_y_edge)
            && kb_speed >= 70.0
            && !arena.strikers[idx].has_status(StatusKind::Evading)
        {
            // Sub-lethal wall impact bounces victim inward and deals Wall Slam Stagger damage
            let was_stag = arena.strikers[idx].has_status(StatusKind::Staggered);
            let s = &mut arena.strikers[idx];
            if hit_x_edge {
                s.knockback_vel.x = -s.knockback_vel.x * 0.42;
                s.pos.x = pos
                    .x
                    .clamp(-ARENA_HALF_W + rad + 4.0, ARENA_HALF_W - rad - 4.0);
            }
            if hit_y_edge {
                s.knockback_vel.y = -s.knockback_vel.y * 0.42;
                s.pos.y = pos
                    .y
                    .clamp(-ARENA_HALF_H + rad + 4.0, ARENA_HALF_H - rad - 4.0);
            }
            s.stagger = (s.stagger - 85.0).max(0.0);
            s.time_since_damaged = 0.0;
            let name = s.name.clone();
            events.push(SimEvent {
                step: step_num,
                message: format!("WALL SLAM! {}", name),
                world_pos: Some(pos),
                tag: EventTag::Info,
            });
            if s.stagger <= 0.0 && !was_stag {
                s.add_status(StatusKind::Staggered, STAGGERED_DURATION, 1.0);
                let s_pos = s.pos;
                events.push(SimEvent {
                    step: step_num,
                    message: format!("{} is STAGGERED!", name),
                    world_pos: Some(s_pos),
                    tag: EventTag::Info,
                });
                if s.interrupt_armed_moves() {
                    events.push(SimEvent {
                        step: step_num,
                        message: format!("INTERRUPTED! {}", name),
                        world_pos: Some(s_pos),
                        tag: EventTag::HeavyHit,
                    });
                }
            }
        }

        arena.strikers[idx].pos.x = arena.strikers[idx]
            .pos
            .x
            .clamp(-ARENA_HALF_W + rad, ARENA_HALF_W - rad);
        arena.strikers[idx].pos.y = arena.strikers[idx]
            .pos
            .y
            .clamp(-ARENA_HALF_H + rad, ARENA_HALF_H - rad);
    }

    for i in 0..arena.strikers.len() {
        if arena.strikers[i].is_ko() || arena.strikers[i].is_untargetable() {
            continue;
        }
        let i_phase = arena.strikers[i]
            .active_dash
            .as_ref()
            .is_some_and(|d| d.phase_through);
        for j in (i + 1)..arena.strikers.len() {
            if arena.strikers[j].is_ko() || arena.strikers[j].is_untargetable() {
                continue;
            }
            let j_phase = arena.strikers[j]
                .active_dash
                .as_ref()
                .is_some_and(|d| d.phase_through);
            if (i_phase || j_phase) && arena.strikers[i].team != arena.strikers[j].team {
                continue;
            }
            let r1 = arena.strikers[i].derived().radius;
            let r2 = arena.strikers[j].derived().radius;
            let diff = arena.strikers[j].pos - arena.strikers[i].pos;
            let d = diff.length();
            let min_d = r1 + r2;
            if d < min_d && d > 1e-4 {
                let push = (diff / d) * ((min_d - d) * 0.5);
                arena.strikers[i].pos -= push;
                arena.strikers[j].pos += push;
            }
        }
    }

    // 3b. Persistent Fire Ring zones (Fire Prison): apply Burn when enemy crosses/moves through the ring boundary
    let mut ring_burns: Vec<(usize, f32, Vec2)> = Vec::new();
    for ring in &mut arena.fire_rings {
        for idx in 0..arena.strikers.len() {
            let s = &arena.strikers[idx];
            if s.team == ring.owner_team
                || s.is_ko()
                || s.is_untargetable()
                || s.airborne_height() > 36.0
            {
                continue;
            }
            if ring
                .hit_cooldowns
                .iter()
                .any(|(t, r, _)| *t == s.team && *r == s.role)
            {
                continue;
            }
            let rad = s.derived().radius;
            let prev_d = s.prev_pos.distance(ring.center);
            let cur_d = s.pos.distance(ring.center);
            let crossed = (prev_d - ring.radius) * (cur_d - ring.radius) <= 0.0;
            let moving_in_band = (cur_d - ring.radius).abs() <= ring.thickness + rad * 0.65
                && s.pos.distance_squared(s.prev_pos) > 0.04;
            if crossed || moving_in_band {
                ring.hit_cooldowns.push((s.team, s.role, 0.40));
                ring_burns.push((idx, ring.burn_on_cross, s.pos));
            }
        }
    }
    for (idx, burn_amt, bpos) in ring_burns {
        if !arena.strikers[idx].has_status(StatusKind::Evading) {
            arena.strikers[idx].add_burn(burn_amt, 5.0);
            let v_name = arena.strikers[idx].name.clone();
            events.push(SimEvent {
                step: step_num,
                message: format!("{} seared by Fire Ring!", v_name),
                world_pos: Some(bpos),
                tag: EventTag::Info,
            });
        }
    }

    // 3c. Kai Blazing Pace sprint trail spawning & walker Burn collision
    for idx in 0..arena.strikers.len() {
        if arena.strikers[idx].is_ko() || arena.strikers[idx].blazing_trail_remaining <= 0.0 {
            continue;
        }
        let s_pos = arena.strikers[idx].pos;
        if s_pos.distance(arena.strikers[idx].last_trail_pos) >= 28.0 {
            arena.strikers[idx].last_trail_pos = s_pos;
            let owner_team = arena.strikers[idx].team;
            let owner_slot = arena.strikers[idx].role;
            let radius = arena.strikers[idx].blazing_trail_radius.max(24.0);
            let life = arena.strikers[idx].blazing_trail_seg_life.max(1.0);
            let burn_stacks = arena.strikers[idx].blazing_trail_burn.max(1.0);
            let pid = arena.alloc_id();
            arena.fire_trails.push(FireTrailPatch {
                id: pid,
                owner_team,
                owner_slot,
                pos: s_pos,
                radius,
                remaining: life,
                max_duration: life,
                burn_stacks,
            });
        }
    }

    let mut trail_burns: Vec<(usize, f32, Vec2)> = Vec::new();
    for idx in 0..arena.strikers.len() {
        let s = &arena.strikers[idx];
        if s.is_ko()
            || s.is_untargetable()
            || s.airborne_height() > 28.0
            || s.has_status(StatusKind::Evading)
            || s.fire_trail_burn_cd > 0.0
        {
            continue;
        }
        let rad = s.derived().radius;
        let moving = s.pos.distance_squared(s.prev_pos) > 1e-4;
        if let Some(patch) = arena.fire_trails.iter().find(|p| {
            p.owner_team != s.team
                && p.remaining > 0.0
                && s.pos.distance(p.pos) <= p.radius + rad * 0.65
                && (moving || p.remaining >= p.max_duration - dt * 1.5)
        }) {
            trail_burns.push((idx, patch.burn_stacks, s.pos));
        }
    }
    for (idx, burn_amt, bpos) in trail_burns {
        arena.strikers[idx].add_burn(burn_amt, 5.0);
        arena.strikers[idx].fire_trail_burn_cd = 0.55;
        let v_name = arena.strikers[idx].name.clone();
        events.push(SimEvent {
            step: step_num,
            message: format!("{} burned by Blazing Trail!", v_name),
            world_pos: Some(bpos),
            tag: EventTag::Info,
        });
    }

    // 3d. Kai Ignition Zone delayed fuse & ground eruption
    let mut zones = std::mem::take(&mut arena.ignition_zones);
    for zone in &mut zones {
        if !zone.ignited {
            zone.fuse_remaining -= dt;
            if zone.fuse_remaining <= 0.0 {
                zone.ignited = true;
                let owner_idx_opt = arena.striker_index(zone.owner_team, zone.owner_slot);
                let attacker_id = owner_idx_opt
                    .map(|oi| arena.strikers[oi].id)
                    .unwrap_or(StrikerId::Kai);
                let pow_mult = owner_idx_opt
                    .map(|oi| arena.strikers[oi].derived().power_mult)
                    .unwrap_or(1.0);
                events.push(SimEvent {
                    step: step_num,
                    message: "IGNITION ZONE ERUPTS!".to_string(),
                    world_pos: Some(zone.center),
                    tag: EventTag::IgnitionErupted {
                        radius_px: zone.radius.round().clamp(1.0, 2000.0) as u16,
                        attacker_id,
                    },
                });
                arena.beams.push(BeamFlash {
                    from: zone.center,
                    to: zone.center,
                    width: zone.radius * 2.0,
                    team: zone.owner_team,
                    style: BeamStyle::ShockRing,
                    card_id: Some(CardId::KaiIgnitionZone),
                    remaining: 0.28,
                    max_duration: 0.28,
                });
                for ei in 0..arena.strikers.len() {
                    if arena.strikers[ei].team == zone.owner_team
                        || arena.strikers[ei].is_ko()
                        || arena.strikers[ei].is_untargetable()
                        || arena.strikers[ei].airborne_height() > 36.0
                    {
                        continue;
                    }
                    let e_rad = arena.strikers[ei].derived().radius;
                    let e_pos = arena.strikers[ei].pos;
                    if e_pos.distance(zone.center) <= zone.radius + e_rad * 0.65 {
                        let e_slot = arena.strikers[ei].role;
                        zone.hit_enemies.push(e_slot);
                        let radial = (e_pos - zone.center).normalize_or(zone.cast_dir);
                        let kb_dir = (zone.cast_dir * 0.55 + radial * 0.45).normalize_or(zone.cast_dir);
                        if apply_hit_to_striker(
                            arena,
                            ei,
                            Some((zone.owner_team, zone.owner_slot)),
                            zone.damage,
                            zone.knockback,
                            kb_dir,
                            false,
                            step_num,
                            events,
                        ) {
                            arena.strikers[ei].add_burn(zone.burn_stacks, 5.0);
                        }
                    }
                }
                if arena.core.pos.distance(zone.center) <= zone.radius + arena.core.radius {
                    if let Some(oi) = owner_idx_opt {
                        let radial = (arena.core.pos - zone.center).normalize_or(zone.cast_dir);
                        let c_dir = (zone.cast_dir * 0.65 + radial * 0.35).normalize_or(zone.cast_dir);
                        strike_core_along_attack(
                            arena,
                            oi,
                            c_dir,
                            zone.core_speed * pow_mult,
                            10.0,
                            step_num,
                            events,
                        );
                    }
                }
            }
        } else {
            zone.linger_remaining -= dt;
            for ei in 0..arena.strikers.len() {
                if arena.strikers[ei].team == zone.owner_team
                    || arena.strikers[ei].is_ko()
                    || arena.strikers[ei].is_untargetable()
                    || arena.strikers[ei].airborne_height() > 36.0
                {
                    continue;
                }
                let e_slot = arena.strikers[ei].role;
                if zone.hit_enemies.contains(&e_slot) {
                    continue;
                }
                let e_rad = arena.strikers[ei].derived().radius;
                if arena.strikers[ei].pos.distance(zone.center) <= zone.radius + e_rad * 0.55 {
                    zone.hit_enemies.push(e_slot);
                    if !arena.strikers[ei].has_status(StatusKind::Evading) {
                        arena.strikers[ei].add_burn(zone.burn_stacks.min(1.5), 5.0);
                    }
                }
            }
        }
    }
    zones.retain(|z| !z.ignited || z.linger_remaining > 0.0);
    arena.ignition_zones = zones;


    super::projectiles::step_orbs_projectiles_and_core(arena, &phys, dt, step_num, events)
}
