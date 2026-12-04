#[allow(unused_imports)]
use super::*;

#[test]
fn goalie_reach_gating_and_primary_chaser_positioning() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();

    // Put Core and enemies deep in Opponent half; Goalie must NOT cast MeleeStrike across midfield
    m.arena.core.pos = Vec2::new(360.0, 40.0);
    m.arena.core.vel = Vec2::ZERO;
    for r in RoleSlot::ALL {
        let e = m.arena.striker_mut(TeamSide::Opponent, r);
        if !e.is_ko() {
            e.pos = Vec2::new(420.0, 0.0);
        }
    }
    let goalie = m.arena.striker_mut(TeamSide::Player, RoleSlot::Goalie);
    goalie.pos = Vec2::new(-530.0, 0.0);
    goalie.stamina = 100.0;
    goalie.ai_cast_cooldown = 0.0;
    goalie.armed_cards.clear();
    goalie.personal_deck.hand = vec![CardInstance::new(
        801,
        CardId::BodyCheck,
        CardOwner::Striker(RoleSlot::Goalie),
    )];
    let goalie_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Goalie).unwrap();
    let mut events = Vec::new();
    ai::tick_autonomous_striker_deck(&mut m.arena, goalie_idx, 1.0 / 60.0, 1, &mut events);
    assert!(
        m.arena.strikers[goalie_idx].armed_cards.is_empty(),
        "Goalie must not arm melee cards for targets past midfield"
    );

    // Primary field chaser approaches Core cleanly without Scoring bias_x overshoot
    let striker_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    m.arena.strikers[striker_idx].pos = Vec2::new(-80.0, 0.0);
    m.arena.strikers[striker_idx].focus_order = FocusOrder::Scoring;
    m.arena.strikers[striker_idx].armed_cards.clear();
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Midfield).pos = Vec2::new(-400.0, 220.0);
    m.arena.core.pos = Vec2::new(20.0, 0.0);
    m.arena.core.vel = Vec2::ZERO;

    let (desired_vel, _) = ai::compute_striker_ai(&m.arena, striker_idx);
    assert!(
        desired_vel.x > 0.0,
        "Primary Core chaser behind Core must move toward behind-Core pocket without overshooting past it"
    );
}



#[test]
fn targeted_move_positions_toward_chosen_target_or_fires_as_close_as_possible() {
    // Case A: Juliette targets Rival Striker (Estelle) 280px away even though Core is nearby ->
    // Juliette sprints toward Estelle, gets into Fiery Fist reach, and damages Estelle!
    let mut m_a = default_match();
    prepare_deterministic_cast_arena(&mut m_a);
    m_a.arena.core.pos = Vec2::new(-100.0, -300.0);
    m_a.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(0.0, 0.0);
    m_a.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(280.0, 0.0);
    let estelle_start_stag = m_a.arena.striker(TeamSide::Opponent, RoleSlot::Striker).stagger;

    m_a.arena
        .striker_mut(TeamSide::Player, RoleSlot::Striker)
        .armed_cards
        .push(ArmedCard {
            card_id: CardId::JulietteFirePunch,
            target: MoveTarget::Striker {
                team: TeamSide::Opponent,
                slot: RoleSlot::Striker,
            },
        });

    let mut ev = Vec::new();
    for i in 0..108 {
        let elapsed = i as f32 / 60.0;
        physics::step_physics(&mut m_a.arena, 1.0 / 60.0, elapsed, 1.8, 1, &mut ev);
    }

    assert!(
        m_a.arena.striker(TeamSide::Player, RoleSlot::Striker).armed_cards.is_empty(),
        "armed Fire Punch should have fired once in range"
    );
    assert!(
        m_a.arena.striker(TeamSide::Opponent, RoleSlot::Striker).stagger < estelle_start_stag,
        "chosen Rival Striker must take stagger damage from targeted Fire Punch"
    );

    // Case B: Unreachable target across arena (1100px away) -> slow Striker spends step moving
    // as close as possible toward Core, then fires Fire Punch near the end of the step!
    let mut m_b = default_match();
    prepare_deterministic_cast_arena(&mut m_b);
    m_b.arena.striker_mut(TeamSide::Player, RoleSlot::Goalie).pos = Vec2::new(-640.0, 180.0);
    for r in RoleSlot::ALL {
        let opp = m_b.arena.striker_mut(TeamSide::Opponent, r);
        opp.pos = Vec2::new(700.0, 200.0);
        opp.strike_cooldown = 3.0;
    }
    m_b.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).base_stats.speed = 25.0;
    m_b.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(-550.0, 0.0);
    m_b.arena.core.pos = Vec2::new(550.0, 0.0);
    m_b.arena.core.vel = Vec2::ZERO;
    m_b.arena
        .striker_mut(TeamSide::Player, RoleSlot::Striker)
        .armed_cards
        .push(ArmedCard {
            card_id: CardId::JulietteFirePunch,
            target: MoveTarget::Core,
        });

    for i in 0..108 {
        let elapsed = i as f32 / 60.0;
        physics::step_physics(&mut m_b.arena, 1.0 / 60.0, elapsed, 1.8, 1, &mut ev);
    }

    assert!(
        m_b.arena.striker(TeamSide::Player, RoleSlot::Striker).pos.x > -250.0,
        "striker must sprint closer toward distant target"
    );
    assert!(
        m_b.arena.striker(TeamSide::Player, RoleSlot::Striker).armed_cards.is_empty(),
        "striker must still fire as close as they got before step ends"
    );
}



#[test]
fn goalie_blocks_and_saves_fast_core_shots_without_tunneling() {
    // 1. Active Basic Strike (strike_cooldown = 0.0): 1280 px/s shot at Goalie Dubu must NEVER tunnel past active Strike
    {
        let mut m = MatchState::new_seeded(
            [StrikerId::Dubu, StrikerId::Era, StrikerId::Juliette],
            [StrikerId::Dubu, StrikerId::X, StrikerId::Estelle],
            404,
            MatchConfig::default(),
        );
        m.arena.unlock_goal_immediately(TeamSide::Player);
        m.arena.striker_mut(TeamSide::Player, RoleSlot::Goalie).pos = Vec2::new(-680.0, 0.0);
        m.arena
            .striker_mut(TeamSide::Player, RoleSlot::Goalie)
            .strike_cooldown = 0.0;
        m.arena.core.pos = Vec2::new(-480.0, 0.0);
        m.arena.core.vel = Vec2::new(-1280.0, 0.0);
        m.arena.core.last_touched_by = Some((TeamSide::Opponent, RoleSlot::Striker));
        prepare_deterministic_cast_arena(&mut m);

        m.simulate_seconds_headless(1.8);

        assert_eq!(
            m.arena.opponent_score, 0,
            "1280 px/s shot directly at Goalie Dubu (cd=0.0) must NEVER tunnel into goal"
        );
        assert!(
            m.arena
                .striker(TeamSide::Player, RoleSlot::Goalie)
                .contribution
                .saves
                >= 1,
            "Goalie Dubu (cd=0.0) must register a Save event when striking the shot"
        );
    }

    // 2. Omega Strikers body phasing: when Strike is on cooldown, Core passes cleanly through player bodies
    //    and cannot be body-blocked or pinned in a corner by a player standing over it.
    {
        let mut m = MatchState::new_seeded(
            [StrikerId::Dubu, StrikerId::Era, StrikerId::Juliette],
            [StrikerId::Dubu, StrikerId::X, StrikerId::Estelle],
            405,
            MatchConfig::default(),
        );
        m.arena.unlock_goal_immediately(TeamSide::Player);
        prepare_deterministic_cast_arena(&mut m);
        for s in &mut m.arena.strikers {
            s.pos = Vec2::new(400.0, 300.0);
            s.strike_cooldown = 3.0;
        }
        let g_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Goalie).unwrap();
        m.arena.strikers[g_idx].pos = Vec2::new(-520.0, 0.0);
        m.arena.core.pos = Vec2::new(-460.0, 0.0);
        m.arena.core.vel = Vec2::new(-1200.0, 0.0);

        let mut ev = Vec::new();
        for i in 0..8 {
            physics::step_physics(&mut m.arena, 1.0 / 60.0, i as f32 / 60.0, 5.0, i + 1, &mut ev);
        }
        assert!(
            m.arena.core.pos.x < -545.0 && m.arena.core.vel.x < -900.0,
            "Core must phase cleanly through player body on Strike cooldown (pos={:?}, vel={:?})",
            m.arena.core.pos,
            m.arena.core.vel
        );

        // Corner pinning check: player standing right on corner Core must not trap or stop its wall rebound
        let corner_pos = Vec2::new(ARENA_HALF_W - 28.0, os_core::ARENA_HALF_H - 28.0);
        m.arena.strikers[g_idx].pos = corner_pos;
        m.arena.strikers[g_idx].vel = Vec2::ZERO;
        m.arena.core.pos = corner_pos;
        m.arena.core.vel = Vec2::new(420.0, 380.0);
        for i in 0..12 {
            physics::step_physics(&mut m.arena, 1.0 / 60.0, i as f32 / 60.0, 5.0, 20 + i, &mut ev);
        }
        assert!(
            m.arena.core.vel.x < -200.0 && m.arena.core.vel.y < -200.0 && m.arena.core.pos.x < ARENA_HALF_W - 60.0,
            "Corner Core overlapped by a player must rebound cleanly instead of getting pinned (pos={:?}, vel={:?})",
            m.arena.core.pos,
            m.arena.core.vel
        );
    }
}



#[test]
fn goalie_defends_alive_goal_gates_then_drops_to_goal_line_when_unlocked() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    let goalie_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Goalie).unwrap();

    // Stage A (2 gates alive): Goalie guards in front of x = -615 barriers
    m.arena.core.pos = Vec2::new(-180.0, 120.0);
    m.arena.core.vel = Vec2::new(-420.0, 40.0);
    let (vel_a, _) = ai::compute_striker_ai(&m.arena, goalie_idx);
    let _ = vel_a;
    for _ in 0..45 {
        m.step_real_time(1.0 / 60.0);
    }
    let gx_stage_a = m.arena.strikers[goalie_idx].pos.x;
    assert!(
        gx_stage_a > -595.0,
        "With Goal Gates alive, Goalie must guard in front of barriers (got x={:.1})",
        gx_stage_a
    );

    // Stage A (1 gate alive): Break top gate (y = -155), keep bottom gate (y = +155)
    for b in &mut m.arena.barriers {
        if b.team == TeamSide::Player && b.pos.y < 0.0 {
            b.alive = false;
        }
    }
    m.arena.core.pos = Vec2::new(100.0, 0.0);
    m.arena.core.vel = Vec2::ZERO;
    for _ in 0..60 {
        m.step_real_time(1.0 / 60.0);
    }
    assert!(
        m.arena.strikers[goalie_idx].pos.y > 40.0,
        "When only one Goal Gate remains alive at +155, Goalie must shift to defend it (got y={:.1})",
        m.arena.strikers[goalie_idx].pos.y
    );

    // Stage B (0 gates alive): Unlock goal -> Goalie drops back toward goal line crease
    for b in &mut m.arena.barriers {
        if b.team == TeamSide::Player {
            b.alive = false;
        }
    }
    for _ in 0..75 {
        m.step_real_time(1.0 / 60.0);
    }
    let gx_stage_b = m.arena.strikers[goalie_idx].pos.x;
    assert!(
        gx_stage_b < -675.0,
        "Once both Goal Gates break, Goalie must drop back to the goal line crease (got x={:.1})",
        gx_stage_b
    );
}



#[test]
fn strikers_never_pass_or_deflect_core_backward_toward_own_goal() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    let own_goal = Vec2::new(-ARENA_HALF_W, 0.0);

    // 1. Core behind enemy Goal Barriers (x = 700 > 615): shot vector must NEVER point -X toward own goal
    m.arena.core.pos = Vec2::new(700.0, -40.0);
    let shot_behind_barrier = ai::choose_best_core_shot_dir(
        &m.arena,
        TeamSide::Player,
        RoleSlot::Striker,
        m.arena.core.pos,
        own_goal,
    );
    assert!(
        shot_behind_barrier.x >= 0.25,
        "Shot when Core is behind enemy barrier must stay forward (got {:?})",
        shot_behind_barrier
    );

    // 2. Field player on strike_cooldown running backward from upfield hits front of Core -> no own-goal kick!
    let s_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    m.arena.strikers[s_idx].strike_cooldown = 1.0;
    m.arena.strikers[s_idx].pos = Vec2::new(100.0, 0.0);
    m.arena.strikers[s_idx].vel = Vec2::new(-400.0, 0.0);
    m.arena.core.pos = Vec2::new(62.0, 2.0);
    m.arena.core.vel = Vec2::new(260.0, 0.0);
    let mut ev = Vec::new();
    physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.5, 1.8, 1, &mut ev);
    assert!(
        m.arena.core.vel.x >= -10.0,
        "Field player running back past Core must never deflect Core toward own goal (vel={:?})",
        m.arena.core.vel
    );

    // 3. Upfield Striker with armed Core-targeted ability wraps goal-side before casting instead of shooting backward
    m.arena.core.pos = Vec2::new(40.0, 0.0);
    m.arena.core.vel = Vec2::ZERO;
    m.arena.strikers[s_idx].pos = Vec2::new(145.0, 0.0);
    m.arena.strikers[s_idx].vel = Vec2::ZERO;
    m.arena.strikers[s_idx].stamina = 100.0;
    m.arena.strikers[s_idx].windup_card = None;
    m.arena.strikers[s_idx].armed_cards = vec![ArmedCard {
        card_id: CardId::JulietteFirePunch,
        target: MoveTarget::Core,
    }];
    let (steer_vel, _) = ai::compute_striker_ai(&m.arena, s_idx);
    assert!(
        steer_vel.x < 0.0,
        "Upfield Striker armed with Core attack must wrap back behind Core first (steer_vel={:?})",
        steer_vel
    );
    ai::try_trigger_armed_cards(&mut m.arena, s_idx, 1.0 / 60.0, 2, &mut ev);
    assert!(
        m.arena.strikers[s_idx].windup_card.is_none(),
        "Upfield Striker must not trigger a Core-targeted attack backward toward own goal"
    );
}



#[test]
fn attacks_always_move_core_along_attack_direction() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    prepare_deterministic_cast_arena(&mut m);
    for s in &mut m.arena.strikers {
        s.pos = Vec2::new(-640.0, -340.0);
        s.strike_cooldown = 5.0;
    }

    let s_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    let mut ev = Vec::new();

    // 1. SpawnProjectile hitting Core at angled, -Y, and -X vectors moves Core along proj.vel
    for raw_dir in [
        Vec2::new(0.6, -0.8),
        Vec2::NEG_Y,
        Vec2::new(-0.8, 0.6),
    ] {
        let dir = raw_dir.normalize();
        m.arena.core.pos = Vec2::new(100.0, 0.0);
        m.arena.core.vel = Vec2::ZERO;
        m.arena.strikers[s_idx].pos = Vec2::new(-600.0, -340.0);
        m.arena.projectiles.clear();
        let pid = m.arena.alloc_id();
        m.arena.projectiles.push(os_core::Projectile {
            id: pid,
            card_id: CardId::EstelleChargedShot,
            owner_team: TeamSide::Player,
            owner_slot: RoleSlot::Striker,
            pos: m.arena.core.pos - dir * 10.0,
            vel: dir * 900.0,
            radius: 18.0,
            remaining: 0.5,
            damage: 120.0,
            knockback: 260.0,
            core_speed: 880.0,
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
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.2, 45.0, 1, &mut ev);
        let out_dir = m.arena.core.vel.normalize_or_zero();
        assert!(
            out_dir.dot(dir) > 0.99,
            "Projectile hitting Core along {:?} must move Core in same direction (got {:?})",
            dir,
            m.arena.core.vel
        );
    }

    // 2. Directional MeleeStrike & InstantBeam move Core strictly along cast_dir (even backward/downward)
    let melee_dir = Vec2::new(-0.6, -0.8).normalize();
    m.arena.strikers[s_idx].pos = Vec2::new(120.0, 80.0);
    m.arena.core.pos = m.arena.strikers[s_idx].pos + melee_dir * 45.0;
    m.arena.core.vel = Vec2::ZERO;
    physics::execute_melee_with_mod(
        &mut m.arena,
        s_idx,
        melee_dir,
        120.0,
        45.0,
        100.0,
        240.0,
        820.0,
        false,
        Default::default(),
        2,
        &mut ev,
    );
    assert!(
        m.arena.core.vel.normalize_or_zero().dot(melee_dir) > 0.99,
        "Directional MeleeStrike along {:?} must drive Core along cast dir (got {:?})",
        melee_dir,
        m.arena.core.vel
    );

    let est_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Midfield).unwrap();
    let beam_aim = Vec2::new(-40.0, -160.0);
    m.arena.strikers[est_idx].pos = Vec2::new(140.0, 90.0);
    let beam_dir = (beam_aim - m.arena.strikers[est_idx].pos).normalize();
    m.arena.core.pos = m.arena.strikers[est_idx].pos + beam_dir * 160.0;
    m.arena.core.vel = Vec2::ZERO;
    os_core::execute_striker_card_in_lab(
        &mut m.arena,
        est_idx,
        CardId::EstelleChargedShot,
        MoveTarget::Core,
        Some(beam_aim),
        3,
        &mut ev,
    );
    assert!(
        m.arena.core.vel.normalize_or_zero().dot(beam_dir) > 0.99,
        "InstantBeam aimed along {:?} must drive Core down beam line (got {:?})",
        beam_dir,
        m.arena.core.vel
    );

    // 3. DashHit moves Core strictly along dash.dir
    let dash_dir = Vec2::new(-0.35, 0.9367).normalize();
    m.arena.strikers[s_idx].pos = Vec2::new(60.0, -40.0);
    m.arena.core.pos = m.arena.strikers[s_idx].pos + dash_dir * 12.0;
    m.arena.core.vel = Vec2::ZERO;
    m.arena.strikers[s_idx].active_dash = Some(os_core::DashMotion {
        card_id: CardId::DubuRoll,
        card_uid: None,
        dir: dash_dir,
        speed: 900.0,
        remaining_distance: 160.0,
        total_distance: 160.0,
        lateral_weave: 0.0,
        vault_height: 0.0,
        hits: 1,
        damage: 80.0,
        knockback: 220.0,
        core_speed: 860.0,
        burn_on_hit: 0.0,
        ignite_core: false,
        spin_core: false,
        combo_payoff_min: 0,
        phase_through: false,
        stop_on_first_hit: false,
        stop_core_dead: false,
        grapple_stun_secs: 0.0,
        tempo_gain_on_hit: 0,
        tempo_self_draw_req: 0,
        pinball_bounces_remaining: 0,
        pinball_time_remaining: 0.0,
        pinball_cooldowns: Vec::new(),
        swap_stance_after: false,
        granted_tempo: false,
        drag_targets: false,
        dragged_enemies: Vec::new(),
        dragging_core: false,
        hit_enemies: Vec::new(),
        hit_core: false,
    });
    physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.3, 45.0, 4, &mut ev);
    assert!(
        m.arena.core.vel.normalize_or_zero().dot(dash_dir) > 0.99,
        "DashHit moving along {:?} must launch Core along dash.dir (got {:?})",
        dash_dir,
        m.arena.core.vel
    );

    // 4. Radial MeleeStrike / LeapSlam moves Core radially away from blast center
    m.arena.strikers[s_idx].active_dash = None;
    m.arena.strikers[s_idx].pos = Vec2::new(80.0, 50.0);
    m.arena.core.pos = Vec2::new(20.0, -10.0);
    m.arena.core.vel = Vec2::ZERO;
    let expected_radial = (m.arena.core.pos - m.arena.strikers[s_idx].pos).normalize();
    physics::execute_melee_with_mod(
        &mut m.arena,
        s_idx,
        Vec2::X,
        140.0,
        140.0,
        140.0,
        320.0,
        880.0,
        true,
        Default::default(),
        5,
        &mut ev,
    );
    assert!(
        m.arena.core.vel.normalize_or_zero().dot(expected_radial) > 0.99,
        "Radial slam must push Core radially along {:?} (got {:?})",
        expected_radial,
        m.arena.core.vel
    );
}



#[test]
fn goalie_movement_ability_anticipates_fast_angled_core_shot_instead_of_whiffing() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    prepare_deterministic_cast_arena(&mut m);

    // Goal is open (both barriers broken); Goalie sits at center (-708, 0) while a fast angled shot flies toward (-708, -140)
    m.arena.unlock_goal_immediately(TeamSide::Player);
    let g_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Goalie).unwrap();
    m.arena.strikers[g_idx].pos = Vec2::new(-708.0, 20.0);
    m.arena.strikers[g_idx].stamina = 100.0;
    m.arena.strikers[g_idx].strike_cooldown = 0.0;

    // Move field strikers away so Goalie makes an isolated save
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Midfield).pos = Vec2::new(200.0, 300.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(250.0, -300.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(400.0, 300.0);

    // Fast incoming shot from (-250, -35) toward lower corner (-708, -155)
    m.arena.core.pos = Vec2::new(-250.0, -35.0);
    m.arena.core.vel = Vec2::new(-820.0, -215.0);

    // Goalie receives a movement card (DubuRoll) — must anticipate & intercept at (-708, -155) and NOT let it score
    let q_def = card_def(CardId::DubuRoll, CardOwner::Striker(RoleSlot::Goalie));
    assert!(
        ai::goalie_movement_intercept(&m.arena, TeamSide::Player, &q_def).is_some(),
        "Goalie movement intercept must engage for fast angled open-goal shot"
    );
    m.arena.strikers[g_idx].armed_cards.push(ArmedCard {
        card_id: CardId::DubuRoll,
        target: MoveTarget::Core,
    });

    m.simulate_seconds_headless(1.2);
    assert_eq!(
        m.arena.opponent_score, 0,
        "Predictive Goalie movement save must intercept fast angled shot instead of whiffing into goal"
    );
    assert!(
        m.arena.strikers[g_idx].contribution.saves >= 1 || m.arena.core.vel.x > 0.0,
        "Goalie must redirect Core out of own net (saves={}, core.vel={:?})",
        m.arena.strikers[g_idx].contribution.saves,
        m.arena.core.vel
    );
}



#[test]
fn ai_leads_moving_core_and_moving_enemies_across_windup_and_projectile_flight() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    prepare_deterministic_cast_arena(&mut m);

    for s in &mut m.arena.strikers {
        s.pos = Vec2::new(620.0, 320.0);
        s.strike_cooldown = 3.0;
    }
    let e_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Midfield).unwrap();
    m.arena.strikers[e_idx].pos = Vec2::new(-180.0, -220.0);
    m.arena.strikers[e_idx].stamina = 100.0;
    m.arena.core.pos = Vec2::new(140.0, -160.0);
    m.arena.core.vel = Vec2::new(0.0, 440.0);

    m.arena.strikers[e_idx].armed_cards.push(ArmedCard {
        card_id: CardId::EstelleChargedShot,
        target: MoveTarget::Core,
    });

    m.step_real_time(1.0 / 60.0);
    assert!(
        m.arena.strikers[e_idx].windup_card.is_some(),
        "Estelle should begin winding up EstelleChargedShot immediately"
    );
    assert!(
        m.arena.strikers[e_idx].windup_aim_pos.y > -75.0,
        "Windup aim must predictively lead moving Core upward ahead of y=-160 (got {:?})",
        m.arena.strikers[e_idx].windup_aim_pos
    );

    m.simulate_seconds_headless(1.3);
    assert!(
        m.arena.strikers[e_idx].contribution.core_strikes >= 1 || m.arena.core.vel.x > 300.0,
        "Predictive projectile lead across windup + flight must strike the moving Core (vel={:?})",
        m.arena.core.vel
    );

    // Part 2: Moving enemy Striker (even at moderate Wit) must be led and hit cleanly by projectiles
    m.arena.core.pos = Vec2::new(-600.0, 320.0);
    m.arena.core.vel = Vec2::ZERO;
    m.arena.strikers[e_idx].pos = Vec2::new(-160.0, 0.0);
    m.arena.strikers[e_idx].base_stats.wit = 35.0;
    m.arena.strikers[e_idx].windup_card = None;
    m.arena.strikers[e_idx].armed_cards.clear();
    m.arena.projectiles.clear();
    let opp_idx = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Midfield).unwrap();
    m.arena.strikers[opp_idx].pos = Vec2::new(260.0, -240.0);
    m.arena.strikers[opp_idx].vel = Vec2::new(0.0, 300.0);
    m.arena.strikers[opp_idx].evade_cooldown = 99.0;
    let opp_max_stag = m.arena.strikers[opp_idx].derived().max_stagger;
    m.arena.strikers[opp_idx].stagger = opp_max_stag;
    m.arena.strikers[e_idx].armed_cards.push(ArmedCard {
        card_id: CardId::EstelleChargedShot,
        target: MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Midfield,
        },
    });
    for _ in 0..70 {
        m.arena.strikers[opp_idx].vel = Vec2::new(0.0, 300.0);
        m.step_real_time(1.0 / 60.0);
    }
    assert!(
        m.arena.strikers[opp_idx].stagger < opp_max_stag - 100.0,
        "Predictive projectile lead must accurately hit laterally moving rival Striker (stagger {}/{})",
        m.arena.strikers[opp_idx].stagger,
        opp_max_stag
    );

    // Part 3: Swept projectile segment check prevents 1350 px/s bolt tunneling across fast Core
    m.arena.projectiles.clear();
    m.arena.core.pos = Vec2::new(0.0, 12.0);
    m.arena.core.vel = Vec2::new(0.0, -1440.0);
    let pid = m.arena.alloc_id();
    m.arena.projectiles.push(os_core::Projectile {
        id: pid,
        card_id: CardId::KaiMarksmanBolt,
        owner_team: TeamSide::Player,
        owner_slot: RoleSlot::Striker,
        pos: Vec2::new(-18.0, 0.0),
        vel: Vec2::new(1350.0, 0.0),
        radius: 10.0,
        remaining: 0.4,
        damage: 140.0,
        knockback: 260.0,
        core_speed: 900.0,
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
    let mut ev = Vec::new();
    physics::step_physics(&mut m.arena, 1.0 / 60.0, 1.0, 5.0, 99, &mut ev);
    assert!(
        m.arena.core.vel.x > 650.0,
        "Swept segment collision must prevent fast 1350 px/s bolt from tunneling past Core (vel={:?})",
        m.arena.core.vel
    );
}



#[test]
fn ai_anticipates_approaching_core_with_early_melee_windup() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    prepare_deterministic_cast_arena(&mut m);

    for s in &mut m.arena.strikers {
        s.pos = Vec2::new(-640.0, -320.0);
    }
    let j_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    m.arena.strikers[j_idx].pos = Vec2::new(-60.0, 0.0);
    m.arena.strikers[j_idx].stamina = 100.0;
    m.arena.strikers[j_idx].strike_cooldown = 3.0;

    // Place Core outside stationary Fire Punch melee range (~108px), approaching at -500 px/s
    m.arena.core.pos = Vec2::new(185.0, 0.0);
    m.arena.core.vel = Vec2::new(-500.0, 0.0);
    m.arena.strikers[j_idx].armed_cards.push(ArmedCard {
        card_id: CardId::JulietteFirePunch,
        target: MoveTarget::Core,
    });

    m.step_real_time(1.0 / 60.0);
    assert!(
        m.arena.strikers[j_idx].windup_card.is_some(),
        "Striker must anticipate approaching Core and begin melee windup before it arrives"
    );
    assert!(
        m.arena.core.pos.x > 160.0,
        "Core was still >160px away when anticipatory windup began"
    );

    m.simulate_seconds_headless(0.75);
    assert!(
        m.arena.core.vel.x > 200.0,
        "Early melee windup must intercept the arriving Core and drive it forward (vel={:?})",
        m.arena.core.vel
    );
}



#[test]
fn high_wit_striker_coordinates_cross_lane_pass_around_blocker_unlike_low_wit() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    prepare_deterministic_cast_arena(&mut m);

    m.arena.unlock_goal_immediately(TeamSide::Player);
    m.arena.unlock_goal_immediately(TeamSide::Opponent);

    let jul_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    let est_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Midfield).unwrap();
    let kai_idx = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Midfield).unwrap();
    let x_idx = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Striker).unwrap();
    let era_idx = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Goalie).unwrap();

    // Place Core at midfield, straight shot toward open net blocked by X, open teammate Estelle on top wing
    let core_pos = Vec2::new(-80.0, 0.0);
    m.arena.core.pos = core_pos;
    m.arena.strikers[jul_idx].pos = Vec2::new(-110.0, 0.0);
    m.arena.strikers[est_idx].pos = Vec2::new(220.0, 260.0);
    m.arena.strikers[est_idx].vel = Vec2::ZERO;
    m.arena.strikers[era_idx].pos = Vec2::new(710.0, -40.0);
    m.arena.strikers[x_idx].pos = Vec2::new(65.0, 12.0);
    m.arena.strikers[kai_idx].pos = Vec2::new(50.0, -240.0);

    m.arena.strikers[jul_idx].base_stats.wit = 90.0;
    let hi_wit_dir = ai::choose_best_core_shot_dir(
        &m.arena,
        TeamSide::Player,
        RoleSlot::Striker,
        core_pos,
        Vec2::new(-ARENA_HALF_W, 0.0),
    );
    assert!(
        hi_wit_dir.y > 0.35 && hi_wit_dir.x > 0.2,
        "High-WIT striker must pass forward-up toward open weak-side Estelle around blocker (got {:?})",
        hi_wit_dir
    );

    m.arena.strikers[jul_idx].base_stats.wit = 18.0;
    let low_wit_dir = ai::choose_best_core_shot_dir(
        &m.arena,
        TeamSide::Player,
        RoleSlot::Striker,
        core_pos,
        Vec2::new(-ARENA_HALF_W, 0.0),
    );
    assert!(
        low_wit_dir.y < 0.25,
        "Low-WIT striker should take predictable front-lane shot rather than cross-court pass (got {:?})",
        low_wit_dir
    );
}



#[test]
fn strategy_focus_order_nudges_target_selection_without_overriding_extremes() {
    let mut m = default_match();
    prepare_deterministic_cast_arena(&mut m);
    for s in &mut m.arena.strikers {
        s.pos = if s.team == TeamSide::Player {
            Vec2::new(-520.0, 260.0)
        } else {
            Vec2::new(520.0, -260.0)
        };
        s.vel = Vec2::ZERO;
    }

    let j_idx = m
        .arena
        .striker_index(TeamSide::Player, RoleSlot::Striker)
        .unwrap();
    let enemy_target = MoveTarget::Striker {
        team: TeamSide::Opponent,
        slot: RoleSlot::Striker,
    };
    let fire_punch = card_def(CardId::JulietteFirePunch, CardOwner::Striker(RoleSlot::Striker));
    let combust_kick = card_def(
        CardId::JulietteCombustionKick,
        CardOwner::Striker(RoleSlot::Striker),
    );

    // Position Juliette, Core, and a healthy Rival Striker together in neutral mid-arena (barriers intact)
    {
        let j = &mut m.arena.strikers[j_idx];
        j.pos = Vec2::new(0.0, 0.0);
        j.stagger = j.derived().max_stagger;
    }
    {
        let e = m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker);
        e.pos = Vec2::new(65.0, 75.0);
        e.stagger = e.derived().max_stagger;
    }
    m.arena.core.pos = Vec2::new(65.0, 0.0);
    m.arena.core.vel = Vec2::ZERO;

    // 1. Neutral skirmish: FocusOrder nudges between Core and Enemy Striker
    m.arena.strikers[j_idx].focus_order = FocusOrder::Scoring;
    let pick_scoring = ai::choose_best_card_target_for_striker(&m.arena, j_idx, &fire_punch);
    assert_eq!(
        pick_scoring.map(|(t, _)| t),
        Some(MoveTarget::Core),
        "FocusOrder::Scoring should nudge neutral targeting toward Core (got {:?})",
        pick_scoring
    );

    m.arena.strikers[j_idx].focus_order = FocusOrder::KoHunt;
    let pick_ko = ai::choose_best_card_target_for_striker(&m.arena, j_idx, &fire_punch);
    assert_eq!(
        pick_ko.map(|(t, _)| t),
        Some(enemy_target),
        "FocusOrder::KoHunt should nudge neutral targeting toward enemy Striker (got {:?})",
        pick_ko
    );

    m.arena.strikers[j_idx].focus_order = FocusOrder::Combos;
    let pick_combos = ai::choose_best_card_target_for_striker(&m.arena, j_idx, &fire_punch);
    assert_eq!(
        pick_combos.map(|(t, _)| t),
        Some(enemy_target),
        "FocusOrder::Combos should nudge combo-builder targeting toward enemy Striker (got {:?})",
        pick_combos
    );

    // 2. Clear Scoring extreme (open enemy goal + forward shot) overrides KoHunt
    m.arena.unlock_goal_immediately(TeamSide::Opponent);
    assert!(m.arena.is_goal_open(TeamSide::Opponent));
    m.arena.core.pos = Vec2::new(65.0, 0.0);
    m.arena.core.vel = Vec2::ZERO;
    m.arena.strikers[j_idx].pos = Vec2::new(0.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(65.0, 75.0);
    m.arena.strikers[j_idx].focus_order = FocusOrder::KoHunt;
    let pick_open_goal = ai::choose_best_card_target_for_striker(&m.arena, j_idx, &fire_punch);
    assert_eq!(
        pick_open_goal.map(|(t, _)| t),
        Some(MoveTarget::Core),
        "Open goal extreme must override KoHunt and still target Core (got {:?})",
        pick_open_goal
    );

    // 3. Clear KO/Combust extreme (3 Burn stacks on enemy + CombustionKick) overrides Scoring when goal is closed
    let mut m_closed = default_match();
    prepare_deterministic_cast_arena(&mut m_closed);
    for s in &mut m_closed.arena.strikers {
        s.pos = if s.team == TeamSide::Player {
            Vec2::new(-520.0, 260.0)
        } else {
            Vec2::new(520.0, -260.0)
        };
        s.vel = Vec2::ZERO;
    }
    let jc = m_closed
        .arena
        .striker_index(TeamSide::Player, RoleSlot::Striker)
        .unwrap();
    m_closed.arena.strikers[jc].pos = Vec2::new(0.0, 0.0);
    m_closed.arena.strikers[jc].focus_order = FocusOrder::Scoring;
    {
        let e = m_closed.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker);
        e.pos = Vec2::new(65.0, 75.0);
        e.add_burn(5.0, 3.0);
    }
    m_closed.arena.core.pos = Vec2::new(65.0, 0.0);
    m_closed.arena.core.vel = Vec2::ZERO;
    let pick_combust_extreme =
        ai::choose_best_card_target_for_striker(&m_closed.arena, jc, &combust_kick);
    assert_eq!(
        pick_combust_extreme.map(|(t, _)| t),
        Some(enemy_target),
        "3-Burn Combust extreme must override Scoring nudge and target burned enemy (got {:?})",
        pick_combust_extreme
    );
}



#[test]
fn goalie_clears_to_open_lane_or_open_ally_instead_of_returning_to_shooter() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    m.arena.core.pos = Vec2::new(-560.0, 0.0);
    m.arena.core.vel = Vec2::new(-680.0, 0.0);
    m.arena.core.last_touched_by = Some((TeamSide::Opponent, RoleSlot::Striker));
    // Shooter stands right in the return lane; ally midfield stands wide open on the bottom wing
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(-280.0, 15.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield).pos = Vec2::new(-260.0, 220.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Midfield).pos = Vec2::new(-180.0, -290.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(140.0, -280.0);

    let shooter_dir = (m.arena.striker(TeamSide::Opponent, RoleSlot::Striker).pos - m.arena.core.pos).normalize();
    let clear_dir = ai::choose_best_core_shot_dir(
        &m.arena,
        TeamSide::Player,
        RoleSlot::Goalie,
        m.arena.core.pos,
        Vec2::new(-ARENA_HALF_W, 0.0),
    );
    assert!(
        clear_dir.x > 0.25 && clear_dir.dot(shooter_dir) < 0.78 && clear_dir.y < -0.45,
        "Goalie must clear/pass toward open bottom wing/ally instead of back to shooter (clear={:?}, dot_shooter={:.2})",
        clear_dir,
        clear_dir.dot(shooter_dir)
    );
}

#[test]
fn wit_does_not_degrade_mechanical_aim_while_shaping_strategic_choices() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    prepare_deterministic_cast_arena(&mut m);
    for s in &mut m.arena.strikers {
        s.pos = if s.team == TeamSide::Player {
            Vec2::new(-520.0, 260.0)
        } else {
            Vec2::new(520.0, -260.0)
        };
        s.vel = Vec2::ZERO;
    }

    let est_idx = m
        .arena
        .striker_index(TeamSide::Player, RoleSlot::Midfield)
        .unwrap();
    let enemy_idx = m
        .arena
        .striker_index(TeamSide::Opponent, RoleSlot::Striker)
        .unwrap();
    let enemy_target = MoveTarget::Striker {
        team: TeamSide::Opponent,
        slot: RoleSlot::Striker,
    };
    let bolt = card_def(
        CardId::EstelleMarkingShot,
        CardOwner::Striker(RoleSlot::Midfield),
    );

    m.arena.strikers[est_idx].pos = Vec2::new(-180.0, 0.0);
    m.arena.strikers[est_idx].vel = Vec2::ZERO;
    m.arena.strikers[enemy_idx].pos = Vec2::new(220.0, 0.0);
    m.arena.strikers[enemy_idx].vel = Vec2::new(0.0, 220.0);
    m.arena.core.pos = Vec2::new(160.0, 0.0);
    m.arena.core.vel = Vec2::new(0.0, -260.0);

    // 1. Low Wit and High Wit must compute identical 1.0x ballistic lead for both Strikers and the Core
    m.arena.strikers[est_idx].base_stats.wit = 15.0;
    let aim_enemy_low = ai::predict_ability_aim_pos(&m.arena, est_idx, &bolt, enemy_target, 0.14);
    let aim_core_low = ai::predict_ability_aim_pos(&m.arena, est_idx, &bolt, MoveTarget::Core, 0.14);

    m.arena.strikers[est_idx].base_stats.wit = 95.0;
    let aim_enemy_high = ai::predict_ability_aim_pos(&m.arena, est_idx, &bolt, enemy_target, 0.14);
    let aim_core_high = ai::predict_ability_aim_pos(&m.arena, est_idx, &bolt, MoveTarget::Core, 0.14);

    assert!(
        (aim_enemy_low - aim_enemy_high).length() < 1e-4,
        "Wit must not change enemy ballistic lead (low={:?}, high={:?})",
        aim_enemy_low,
        aim_enemy_high
    );
    assert!(
        (aim_core_low - aim_core_high).length() < 1e-4,
        "Wit must not change Core ballistic lead (low={:?}, high={:?})",
        aim_core_low,
        aim_core_high
    );
    assert!(
        aim_enemy_low.y > 25.0 && aim_core_low.y < -25.0,
        "1.0x ballistic intercept must lead moving targets cleanly (enemy={:?}, core={:?})",
        aim_enemy_low,
        aim_core_low
    );

    // 2. Non-lab cast execution at low Wit must have zero random angular jitter across RNG seeds
    let mut dirs = Vec::new();
    for seed in [0x1111_2222_3333_4444_u64, 0xAAAA_BBBB_CCCC_DDDD_u64] {
        let mut mc = default_match();
        mc.commit_huddle_and_kickoff();
        prepare_deterministic_cast_arena(&mut mc);
        let ci = mc
            .arena
            .striker_index(TeamSide::Player, RoleSlot::Midfield)
            .unwrap();
        let ei = mc
            .arena
            .striker_index(TeamSide::Opponent, RoleSlot::Striker)
            .unwrap();
        mc.arena.rng_state = seed;
        mc.arena.strikers[ci].base_stats.wit = 15.0;
        mc.arena.strikers[ci].pos = Vec2::new(-180.0, 0.0);
        mc.arena.strikers[ci].stamina = 100.0;
        mc.arena.strikers[ci].personal_deck.hand.clear();
        mc.arena.strikers[ci].windup_card = Some((CardId::EstelleMarkingShot, enemy_target));
        mc.arena.strikers[ci].windup_timer = 0.0;
        mc.arena.strikers[ei].pos = Vec2::new(220.0, 0.0);
        mc.arena.strikers[ei].vel = Vec2::new(0.0, 220.0);
        let mut events = Vec::new();
        ai::flush_remaining_armed_cards(&mut mc.arena, 42, &mut events);
        dirs.push(mc.arena.strikers[ci].last_cast_dir);
    }
    assert!(
        (dirs[0] - dirs[1]).length() < 1e-4,
        "Low-Wit cast direction must be deterministic with zero angular jitter (dirs={:?})",
        dirs
    );

    // 3. Strategic decision-making: High Wit identifies a low-stagger enemy near the KO wall over a
    // slightly closer full-health brawler, whereas Low Wit tunnel-visions on the closer brawler.
    let mut ms = default_match();
    ms.commit_huddle_and_kickoff();
    prepare_deterministic_cast_arena(&mut ms);
    for s in &mut ms.arena.strikers {
        s.pos = if s.team == TeamSide::Player {
            Vec2::new(-520.0, -260.0)
        } else {
            Vec2::new(560.0, -260.0)
        };
        s.vel = Vec2::ZERO;
    }
    let j_idx = ms
        .arena
        .striker_index(TeamSide::Player, RoleSlot::Striker)
        .unwrap();
    let near_enemy_idx = ms
        .arena
        .striker_index(TeamSide::Opponent, RoleSlot::Striker)
        .unwrap();
    let vuln_enemy_idx = ms
        .arena
        .striker_index(TeamSide::Opponent, RoleSlot::Midfield)
        .unwrap();
    let fire_punch = card_def(CardId::JulietteFirePunch, CardOwner::Striker(RoleSlot::Striker));

    ms.arena.core.pos = Vec2::new(-480.0, -240.0);
    ms.arena.core.vel = Vec2::ZERO;
    ms.arena.strikers[j_idx].pos = Vec2::new(100.0, 140.0);
    ms.arena.strikers[j_idx].focus_order = FocusOrder::KoHunt;
    // Healthy rival right next to Juliette (dist = 80)
    ms.arena.strikers[near_enemy_idx].pos = Vec2::new(100.0, 60.0);
    ms.arena.strikers[near_enemy_idx].stagger = ms.arena.strikers[near_enemy_idx].derived().max_stagger;
    // Vulnerable rival near top KO rail (wall_dist = 145, stag_pct = 0.66, dist = 209)
    ms.arena.strikers[vuln_enemy_idx].pos = Vec2::new(260.0, 275.0);
    let vuln_max_stag = ms.arena.strikers[vuln_enemy_idx].derived().max_stagger;
    ms.arena.strikers[vuln_enemy_idx].stagger = vuln_max_stag * 0.66;

    ms.arena.strikers[j_idx].base_stats.wit = 95.0;
    let hi_pick = ai::choose_best_card_target_for_striker(&ms.arena, j_idx, &fire_punch);
    ms.arena.strikers[j_idx].base_stats.wit = 15.0;
    let lo_pick = ai::choose_best_card_target_for_striker(&ms.arena, j_idx, &fire_punch);

    assert_eq!(
        hi_pick.map(|(t, _)| t),
        Some(MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Midfield,
        }),
        "High Wit must prioritize the low-stagger enemy pinned near the KO wall (got {:?})",
        hi_pick
    );
    assert_eq!(
        lo_pick.map(|(t, _)| t),
        Some(MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Striker,
        }),
        "Low Wit should tunnel-vision on the immediate close brawler (got {:?})",
        lo_pick
    );
}


