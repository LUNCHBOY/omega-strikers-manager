#[allow(unused_imports)]
use super::*;

#[test]
fn juliette_fire_fist_burn_surge_prison_and_combustion_kick() {
    let mut m = default_match();
    prepare_deterministic_cast_arena(&mut m);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(-180.0, 0.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).stamina = 100.0;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(-95.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).base_stats.resilience = 140.0;
    let max_stag = m.arena.striker(TeamSide::Opponent, RoleSlot::Striker).derived().max_stagger;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).stagger = max_stag;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield).pos = Vec2::new(-10.0, 0.0);
    m.arena.core.pos = Vec2::new(400.0, 300.0);

    let rival_striker = MoveTarget::Striker {
        team: TeamSide::Opponent,
        slot: RoleSlot::Striker,
    };

    // 1. Fire Punch applies a stack of Burn
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).armed_cards = vec![ArmedCard {
        card_id: CardId::JulietteFirePunch,
        target: rival_striker,
    }];
    m.simulate_seconds_headless(0.5);
    let b1 = m.arena.striker(TeamSide::Opponent, RoleSlot::Striker).status_stacks(StatusKind::Burn);
    assert!(b1 >= 1.0, "Fire Punch must apply Burn (got {})", b1);

    // 1b. Burn must disable passive health regen and visibly tick stagger down even out of combat
    let stag_before_dot = {
        let opp_s = m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker);
        opp_s.time_since_damaged = 10.0;
        opp_s.hitstun_timer = 1.6;
        opp_s.knockback_vel = Vec2::ZERO;
        opp_s.pos = Vec2::new(500.0, -300.0);
        opp_s.stagger
    };
    m.simulate_seconds_headless(1.5);
    let stag_after_dot = m.arena.striker(TeamSide::Opponent, RoleSlot::Striker).stagger;
    assert!(
        stag_after_dot < stag_before_dot - 12.0,
        "Burn must disable passive regen and drain stagger over time ({} -> {})",
        stag_before_dot,
        stag_after_dot
    );

    // 2. Fire Surge phases through both opponents and adds Burn to each
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(-180.0, 0.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).stamina = 100.0;
    {
        let opp_s = m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker);
        opp_s.pos = Vec2::new(-110.0, 0.0);
        opp_s.vel = Vec2::ZERO;
        opp_s.knockback_vel = Vec2::ZERO;
        opp_s.hitstun_timer = 0.5;
    }
    {
        let opp_m = m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield);
        opp_m.pos = Vec2::new(-40.0, 0.0);
        opp_m.vel = Vec2::ZERO;
        opp_m.knockback_vel = Vec2::ZERO;
        opp_m.hitstun_timer = 0.5;
        opp_m.statuses.clear();
    }
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).armed_cards = vec![ArmedCard {
        card_id: CardId::JulietteFireSurge,
        target: rival_striker,
    }];
    m.simulate_seconds_headless(0.65);
    assert!(
        m.arena.striker(TeamSide::Player, RoleSlot::Striker).pos.x > -20.0,
        "Fire Surge must phase through targets rather than stopping on first hit"
    );
    assert!(
        m.arena.striker(TeamSide::Opponent, RoleSlot::Midfield).status_stacks(StatusKind::Burn) >= 1.0,
        "Fire Surge must apply Burn to second target passed through"
    );

    // 3. Fire Prison summons persistent ring of fire applying Burn on perimeter crossing
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(0.0, 0.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).stamina = 100.0;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).armed_cards = vec![ArmedCard {
        card_id: CardId::JulietteFirePrison,
        target: MoveTarget::None,
    }];
    m.simulate_seconds_headless(0.65);
    assert!(
        !m.arena.fire_rings.is_empty(),
        "Fire Prison must create a persistent FireRingZone"
    );
    m.arena.fire_rings[0].hit_cooldowns.clear();
    let ring_center = m.arena.fire_rings[0].center;
    let ring_r = m.arena.fire_rings[0].radius;
    {
        let opp_m = m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield);
        opp_m.statuses.clear();
        opp_m.ko_timer = 0.0;
        opp_m.stagger = opp_m.derived().max_stagger;
        opp_m.hitstun_timer = 0.0;
        opp_m.pos = ring_center + Vec2::new(ring_r - 4.0, 0.0);
        opp_m.knockback_vel = Vec2::new(360.0, 0.0);
    }
    m.simulate_seconds_headless(0.15);
    assert!(
        m.arena.striker(TeamSide::Opponent, RoleSlot::Midfield).status_stacks(StatusKind::Burn) >= 1.0,
        "Moving across Fire Prison ring must apply Burn"
    );

    // 4. Combustion Kick hits in 180-deg front arc and consumes all Burn stacks BEFORE knockback
    m.arena.fire_rings.clear();
    let est_max = m.arena.striker(TeamSide::Opponent, RoleSlot::Striker).derived().max_stagger;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(0.0, 0.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).facing = Vec2::X;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).stamina = 100.0;
    {
        let est = m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker);
        est.pos = Vec2::new(90.0, 0.0); // in front
        est.vel = Vec2::ZERO;
        est.knockback_vel = Vec2::ZERO;
        est.hitstun_timer = 0.65;
        est.stagger = est_max;
        est.statuses.clear();
        est.add_burn(5.0, 4.0);
    }
    {
        let opp_m = m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield);
        opp_m.pos = Vec2::new(-85.0, 0.0); // behind
        opp_m.vel = Vec2::ZERO;
        opp_m.knockback_vel = Vec2::ZERO;
        opp_m.hitstun_timer = 0.65;
        opp_m.statuses.clear();
    }
    let behind_stag = m.arena.striker(TeamSide::Opponent, RoleSlot::Midfield).stagger;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).armed_cards = vec![ArmedCard {
        card_id: CardId::JulietteCombustionKick,
        target: rival_striker,
    }];
    m.simulate_seconds_headless(0.55);
    let est_after = m.arena.striker(TeamSide::Opponent, RoleSlot::Striker);
    assert_eq!(
        est_after.status_stacks(StatusKind::Burn),
        0.0,
        "Combustion Kick must consume all Burn stacks immediately"
    );
    assert!(
        est_after.stagger < est_max - 220.0 || est_after.is_ko(),
        "Combustion Kick must deal remaining Burn tick damage instantly before KB"
    );
    assert!(
        (m.arena.striker(TeamSide::Opponent, RoleSlot::Midfield).stagger - behind_stag).abs() < 15.0,
        "Combustion Kick 180-deg front arc must not strike enemies standing behind Juliette"
    );
}


#[test]
fn juliette_tempo_brawler_stacks_self_draws_flurry_and_counter() {
    let mut m = default_match();
    prepare_deterministic_cast_arena(&mut m);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(0.0, 0.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).facing = Vec2::X;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).stamina = 100.0;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(82.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).knockback_vel = Vec2::ZERO;
    m.arena.core.pos = Vec2::new(-350.0, -350.0);

    // Seed another copy of Tempo Punch & Tempo Kick in Juliette's draw pile for self-copy tutor checks
    {
        let jul = m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker);
        jul.personal_deck.hand.clear();
        jul.personal_deck.draw_pile = vec![
            CardInstance::new(9901, CardId::JulietteTempoPunch, CardOwner::Striker(RoleSlot::Striker)),
            CardInstance::new(9902, CardId::JulietteTempoKick, CardOwner::Striker(RoleSlot::Striker)),
            CardInstance::new(9903, CardId::JulietteTempoKick, CardOwner::Striker(RoleSlot::Striker)),
        ];
    }

    // 1. Flurry cannot be cast below Tempo 3
    let flurry_def = card_def(CardId::JulietteFlurry, CardOwner::Striker(RoleSlot::Striker));
    assert!(
        !m.arena
            .striker(TeamSide::Player, RoleSlot::Striker)
            .can_cast_card(&flurry_def, 100.0, flurry_def.stamina_cost, false),
        "Flurry requires Tempo >= 3"
    );

    // 2. Tempo Punch hits -> +1 Tempo (Tempo = 1) -> self-draws Tempo Punch copy (Tempo 1)!
    let rival_striker = MoveTarget::Striker {
        team: TeamSide::Opponent,
        slot: RoleSlot::Striker,
    };
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).armed_cards = vec![ArmedCard {
        card_id: CardId::JulietteTempoPunch,
        target: rival_striker,
    }];
    m.simulate_seconds_headless(0.5);
    let jul = m.arena.striker(TeamSide::Player, RoleSlot::Striker);
    assert!(jul.status_stacks(StatusKind::Tempo) >= 1.0, "Tempo Punch must grant Tempo");
    assert!(
        jul.personal_deck.hand.iter().any(|c| c.id == CardId::JulietteTempoPunch),
        "Tempo Punch at >= 1 Tempo must immediately draw a copy of itself"
    );

    // 3. Tempo Kick at Tempo 1 hits -> stops on first hit, reaches Tempo 2 -> self-draws Tempo Kick copy!
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(-90.0, 0.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).stamina = 100.0;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(-10.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).knockback_vel = Vec2::ZERO;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).armed_cards = vec![ArmedCard {
        card_id: CardId::JulietteTempoKick,
        target: rival_striker,
    }];
    m.simulate_seconds_headless(0.55);
    let jul = m.arena.striker(TeamSide::Player, RoleSlot::Striker);
    assert!(jul.status_stacks(StatusKind::Tempo) >= 2.0, "Tempo Kick must raise Tempo to >= 2");
    assert!(
        jul.personal_deck.hand.iter().any(|c| c.id == CardId::JulietteTempoKick),
        "Tempo Kick reaching >= 2 Tempo must immediately draw a copy of itself"
    );

    // 4. Flurry at Tempo 3 hits front target + 360 roundhouse nearby -> gains +1 + +1 = +2 Tempo independently
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(0.0, 0.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).facing = Vec2::X;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).stamina = 100.0;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).add_tempo(1);
    let before_flurry_tempo = m.arena.striker(TeamSide::Player, RoleSlot::Striker).status_stacks(StatusKind::Tempo);
    assert!(before_flurry_tempo >= 3.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(82.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).knockback_vel = Vec2::ZERO;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).stamina = 0.0;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).armed_cards = vec![ArmedCard {
        card_id: CardId::JulietteFlurry,
        target: rival_striker,
    }];
    // Punches land sequentially while target stays in front; kick executes strictly after punches complete
    m.simulate_seconds_headless(0.55);
    let mid_flurry_tempo = m.arena.striker(TeamSide::Player, RoleSlot::Striker).status_stacks(StatusKind::Tempo);
    assert!(
        mid_flurry_tempo >= before_flurry_tempo + 1.0 && !m.arena.striker(TeamSide::Player, RoleSlot::Striker).pending_melee_swings.is_empty(),
        "Flurry punches must land sequentially before delayed roundhouse finisher"
    );
    m.simulate_seconds_headless(0.45);
    let after_flurry_tempo = m.arena.striker(TeamSide::Player, RoleSlot::Striker).status_stacks(StatusKind::Tempo);
    assert!(
        after_flurry_tempo >= before_flurry_tempo + 2.0,
        "Flurry landing punches and delayed 360 roundhouse must add +2 Tempo ({} -> {})",
        before_flurry_tempo,
        after_flurry_tempo
    );

    // 5. Tempo Counter enters boxer guard (0 Tempo added), negates incoming hit & teleports behind attacker
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(0.0, 0.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).stamina = 100.0;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).armed_cards = vec![ArmedCard {
        card_id: CardId::JulietteTempoCounter,
        target: MoveTarget::None,
    }];
    m.simulate_seconds_headless(0.45);
    assert!(
        m.arena.striker(TeamSide::Player, RoleSlot::Striker).has_status(StatusKind::CounterStance),
        "Tempo Counter must grant CounterStance"
    );
    let jul_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    let stag_pre = m.arena.strikers[jul_idx].stagger;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield).pos = Vec2::new(120.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield).facing = Vec2::NEG_X;
    let mut ev = Vec::new();
    let landed = physics::apply_hit_to_striker(
        &mut m.arena,
        jul_idx,
        Some((TeamSide::Opponent, RoleSlot::Midfield)),
        200.0,
        500.0,
        Vec2::NEG_X,
        false,
        1,
        &mut ev,
    );
    assert!(!landed, "CounterStance must negate incoming attack");
    assert_eq!(m.arena.strikers[jul_idx].stagger, stag_pre);
    assert!(
        m.arena.strikers[jul_idx].pos.x > 130.0,
        "CounterStance must teleport Juliette behind attacker at x=120 (pos={:?})",
        m.arena.strikers[jul_idx].pos
    );

    // 6. Wait out counter Evading window, then taking a normal hit removes 1 Tempo
    m.simulate_seconds_headless(0.26);
    let t_before_hit = m.arena.strikers[jul_idx].status_stacks(StatusKind::Tempo);
    let landed2 = physics::apply_hit_to_striker(
        &mut m.arena,
        jul_idx,
        Some((TeamSide::Opponent, RoleSlot::Midfield)),
        50.0,
        200.0,
        Vec2::X,
        false,
        1,
        &mut ev,
    );
    assert!(landed2);
    assert!(
        (m.arena.strikers[jul_idx].status_stacks(StatusKind::Tempo) - (t_before_hit - 1.0)).abs() < 0.01,
        "Being hit must remove 1 Tempo stack"
    );
}

#[test]
fn tempo_reduces_stamina_costs_of_cards_in_hand() {
    let mut m = default_match();
    let punch_def = card_def(CardId::JulietteTempoPunch, CardOwner::Striker(RoleSlot::Striker));
    let kick_def = card_def(CardId::JulietteTempoKick, CardOwner::Striker(RoleSlot::Striker));
    let flurry_def = card_def(CardId::JulietteFlurry, CardOwner::Striker(RoleSlot::Striker));
    let surge_def = card_def(CardId::JulietteFireSurge, CardOwner::Striker(RoleSlot::Striker));

    // At Tempo = 0, costs equal base card costs.
    assert!((effective_stamina_cost(&m.arena, TeamSide::Player, &punch_def) - 10.0).abs() < 1e-4);
    assert!((effective_stamina_cost(&m.arena, TeamSide::Player, &kick_def) - 20.0).abs() < 1e-4);
    assert!((effective_stamina_cost(&m.arena, TeamSide::Player, &flurry_def) - 30.0).abs() < 1e-4);
    assert!((effective_stamina_cost(&m.arena, TeamSide::Player, &surge_def) - 20.0).abs() < 1e-4);

    // At Tempo = 1 (10% off).
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).add_tempo(1);
    assert!((effective_stamina_cost(&m.arena, TeamSide::Player, &punch_def) - 9.0).abs() < 1e-4);
    assert!((effective_stamina_cost(&m.arena, TeamSide::Player, &kick_def) - 18.0).abs() < 1e-4);
    assert!((effective_stamina_cost(&m.arena, TeamSide::Player, &flurry_def) - 27.0).abs() < 1e-4);
    assert!((effective_stamina_cost(&m.arena, TeamSide::Player, &surge_def) - 18.0).abs() < 1e-4);

    // At Tempo = 3 (30% off): Flurry drops from 30 to 21.0, so 24 stamina is enough to cast it.
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).add_tempo(2);
    let eff_flurry_3 = effective_stamina_cost(&m.arena, TeamSide::Player, &flurry_def);
    assert!((eff_flurry_3 - 21.0).abs() < 1e-4);
    assert!((effective_stamina_cost(&m.arena, TeamSide::Player, &kick_def) - 14.0).abs() < 1e-4);
    assert!((effective_stamina_cost(&m.arena, TeamSide::Player, &surge_def) - 14.0).abs() < 1e-4);
    assert!(
        m.arena
            .striker(TeamSide::Player, RoleSlot::Striker)
            .can_cast_card(&flurry_def, 24.0, eff_flurry_3, false),
        "Tempo 3 discount must let Juliette cast Flurry at 24 stamina (discounted cost={})",
        eff_flurry_3
    );

    // At Tempo = 5 (50% off).
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).add_tempo(2);
    assert!((effective_stamina_cost(&m.arena, TeamSide::Player, &flurry_def) - 15.0).abs() < 1e-4);
    assert!((effective_stamina_cost(&m.arena, TeamSide::Player, &kick_def) - 10.0).abs() < 1e-4);
    assert!((effective_stamina_cost(&m.arena, TeamSide::Player, &punch_def) - 5.0).abs() < 1e-4);

    // At Tempo = 8 (capped at 60% off), and costs never drop below the 4.0 stamina floor.
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).add_tempo(3);
    assert!((effective_stamina_cost(&m.arena, TeamSide::Player, &flurry_def) - 12.0).abs() < 1e-4);
    assert!((effective_stamina_cost(&m.arena, TeamSide::Player, &kick_def) - 8.0).abs() < 1e-4);
    assert!((effective_stamina_cost(&m.arena, TeamSide::Player, &punch_def) - 4.0).abs() < 1e-4);
}


#[test]
fn juliette_mobility_path_dodges_attacks_weaves_and_empowers_core() {
    let mut m = default_match();
    let jul_idx = m
        .arena
        .striker_index(TeamSide::Player, RoleSlot::Striker)
        .unwrap();
    m.arena.strikers[jul_idx].pos = Vec2::new(0.0, 0.0);
    m.arena.strikers[jul_idx].stamina = 40.0;
    m.arena.strikers[jul_idx].add_dodge_charges(2, 4.0);
    m.arena.strikers[jul_idx].add_status(StatusKind::CoreDynamo, 4.0, 1.0);

    let jul_start_stagger = m.arena.strikers[jul_idx].stagger;
    let jul_start_stam = m.arena.strikers[jul_idx].stamina;
    let mut ev = Vec::new();

    // Enemy attack hits Juliette -> Dodge Charge negates damage/knockback cleanly without free stamina refund!
    let landed = physics::apply_hit_to_striker(
        &mut m.arena,
        jul_idx,
        Some((TeamSide::Opponent, RoleSlot::Midfield)),
        250.0,
        600.0,
        Vec2::X,
        false,
        1,
        &mut ev,
    );
    assert!(!landed, "Dodge charge must negate enemy attack");
    assert_eq!(m.arena.strikers[jul_idx].stagger, jul_start_stagger);
    assert_eq!(m.arena.strikers[jul_idx].knockback_vel, Vec2::ZERO);
    assert!((m.arena.strikers[jul_idx].stamina - jul_start_stam).abs() < 1e-4);
    assert_eq!(m.arena.strikers[jul_idx].combo_hits, 1);

    // Now Juliette hits Core with CoreDynamo -> SpinBoost + Overcharge Pierce shatters Barrier 1 and redirects toward Barrier 2!
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Goalie).pos = Vec2::new(200.0, 350.0);
    m.arena.core.pos = Vec2::new(500.0, -155.0);
    physics::strike_core(&mut m.arena, jul_idx, Vec2::X, 820.0, 10.0, 1, &mut ev);
    assert!(m.arena.core.spin_boost_timer > 0.0);
    assert!(m.arena.core.overcharge_pierce);

    for _ in 0..8 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.2, 1.8, 1, &mut ev);
    }
    assert_eq!(
        m.arena.alive_barriers_count(TeamSide::Opponent),
        1,
        "Overcharge Core must shatter the first rival barrier"
    );
    assert!(
        m.arena.core.vel.y > 400.0,
        "Overcharge Pierce must redirect upward toward remaining rival barrier instead of bouncing backward"
    );
    for _ in 0..24 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.35, 1.8, 1, &mut ev);
    }
    assert_eq!(
        m.arena.alive_barriers_count(TeamSide::Opponent),
        0,
        "Overcharge ricochet must continue through and shatter the second rival barrier"
    );
}


#[test]
fn juliette_inferno_dive_arcs_airborne_then_slams_on_landing() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    let jul_idx = m
        .arena
        .striker_index(TeamSide::Player, RoleSlot::Striker)
        .unwrap();
    let kai_idx = m
        .arena
        .striker_index(TeamSide::Opponent, RoleSlot::Midfield)
        .unwrap();

    let start_pos = Vec2::new(-80.0, 0.0);
    let target_pos = Vec2::new(140.0, 0.0);
    m.arena.strikers[jul_idx].pos = start_pos;
    m.arena.strikers[jul_idx].vel = Vec2::ZERO;
    m.arena.strikers[kai_idx].pos = target_pos;
    m.arena.strikers[kai_idx].vel = Vec2::ZERO;
    let initial_kai_stag = m.arena.strikers[kai_idx].stagger;

    // Cast SlamDown via armed windup completion
    m.arena.strikers[jul_idx].armed_cards.clear();
    m.arena.strikers[jul_idx].windup_card = Some((
        CardId::JulietteSlamDown,
        MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Midfield,
        },
    ));
    m.arena.strikers[jul_idx].windup_timer = 0.01;
    m.arena.strikers[jul_idx].windup_duration = 0.25;
    m.events.clear();
    m.step_real_time(1.0 / 60.0);
    assert!(
        m.arena.strikers[jul_idx].active_leap.is_some(),
        "SlamDown must initiate a parabolic LeapMotion instead of 1-frame teleporting (events: {:?})",
        m.events.iter().map(|e| &e.tag).collect::<Vec<_>>()
    );
    assert!(
        m.arena.strikers[jul_idx].pos.distance(start_pos) < 35.0,
        "Juliette must not snap instantly to the landing target on launch tick (pos={:?})",
        m.arena.strikers[jul_idx].pos
    );

    let mut max_airborne = 0.0_f32;
    let mut saw_landing_event = false;
    for _ in 0..45 {
        let ev_start = m.events.len();
        m.step_real_time(1.0 / 60.0);
        max_airborne = max_airborne.max(m.arena.strikers[jul_idx].airborne_height());
        if m.events[ev_start..]
            .iter()
            .any(|e| matches!(e.tag, EventTag::LeapLanded { card_id: CardId::JulietteSlamDown, .. }))
        {
            saw_landing_event = true;
        }
    }

    assert!(
        max_airborne > 50.0,
        "Juliette SlamDown must visibly rise into the air mid-flight (max_airborne={:.1})",
        max_airborne
    );
    assert!(
        saw_landing_event && m.arena.strikers[jul_idx].active_leap.is_none(),
        "SlamDown must land and emit EventTag::LeapLanded"
    );
    assert!(
        m.arena.strikers[kai_idx].stagger < initial_kai_stag,
        "SlamDown landing slam must damage enemy at destination"
    );
}


#[test]
fn juliette_judoist_weight_shift_resonance_grapple_and_slam() {
    use os_core::{archetype_cards_for_path, build_archetype_preset_deck};

    let judo_deck = build_archetype_preset_deck(StrikerId::Juliette, 2);
    assert_eq!(judo_deck.len(), 10);
    for cid in archetype_cards_for_path(StrikerId::Juliette, 2) {
        assert!(judo_deck.contains(&cid));
    }

    let mut m = default_match();
    prepare_deterministic_cast_arena(&mut m);
    m.replace_striker_deck(TeamSide::Player, RoleSlot::Striker, &judo_deck);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).ensure_weight_stance();
    let jul_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    assert!(
        m.arena.strikers[jul_idx].has_status(StatusKind::OffenseStance),
        "Judoist Juliette must initialize in OffenseStance"
    );

    // 1. Offense vs Defense Weight Shift knockback scaling
    m.arena.strikers[jul_idx].knockback_vel = Vec2::ZERO;
    let mut ev = Vec::new();
    physics::apply_hit_to_striker(
        &mut m.arena,
        jul_idx,
        Some((TeamSide::Opponent, RoleSlot::Striker)),
        40.0,
        350.0,
        Vec2::X,
        false,
        1,
        &mut ev,
    );
    let off_kb_taken = m.arena.strikers[jul_idx].knockback_vel.length();

    m.arena.strikers[jul_idx].swap_weight_stance();
    assert!(m.arena.strikers[jul_idx].has_status(StatusKind::DefenseStance));
    m.arena.strikers[jul_idx].knockback_vel = Vec2::ZERO;
    m.arena.strikers[jul_idx].stagger = m.arena.strikers[jul_idx].derived().max_stagger;
    physics::apply_hit_to_striker(
        &mut m.arena,
        jul_idx,
        Some((TeamSide::Opponent, RoleSlot::Striker)),
        40.0,
        350.0,
        Vec2::X,
        false,
        2,
        &mut ev,
    );
    let def_kb_taken = m.arena.strikers[jul_idx].knockback_vel.length();
    assert!(
        off_kb_taken > def_kb_taken * 1.25,
        "OffenseStance must take substantially more knockback than DefenseStance ({} vs {})",
        off_kb_taken,
        def_kb_taken
    );

    // 2. Force Palm in DefenseStance is uncancellable under incoming hits
    m.arena.strikers[jul_idx].pos = Vec2::new(0.0, 0.0);
    m.arena.strikers[jul_idx].windup_card = Some((CardId::JulietteForcePalm, MoveTarget::Core));
    m.arena.strikers[jul_idx].windup_timer = 0.25;
    m.arena.strikers[jul_idx].windup_duration = 0.30;
    physics::apply_hit_to_striker(
        &mut m.arena,
        jul_idx,
        Some((TeamSide::Opponent, RoleSlot::Striker)),
        90.0,
        250.0,
        Vec2::X,
        false,
        3,
        &mut ev,
    );
    assert!(
        m.arena.strikers[jul_idx].windup_card.is_some(),
        "DefenseStance Force Palm windup must be uncancellable when struck"
    );

    // 3. Dash Kick swaps stance back to OffenseStance
    m.arena.strikers[jul_idx].windup_card = None;
    m.arena.strikers[jul_idx].stamina = 100.0;
    m.arena.strikers[jul_idx].knockback_vel = Vec2::ZERO;
    m.arena.strikers[jul_idx].hitstun_timer = 0.0;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(110.0, 0.0);
    m.arena.strikers[jul_idx].armed_cards = vec![ArmedCard {
        card_id: CardId::JulietteDashKick,
        target: MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Striker,
        },
    }];
    m.simulate_seconds_headless(0.55);
    assert!(
        m.arena.strikers[jul_idx].has_status(StatusKind::OffenseStance),
        "Dash Kick must swap stance from Defense back to Offense"
    );

    // 4. Force Palm in OffenseStance plants Resonance which detonates in an AoE
    m.arena.strikers[jul_idx].pos = Vec2::new(0.0, 0.0);
    m.arena.strikers[jul_idx].stamina = 100.0;
    m.arena.strikers[jul_idx].knockback_vel = Vec2::ZERO;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(82.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield).pos = Vec2::new(125.0, 20.0);
    m.arena.strikers[jul_idx].armed_cards = vec![ArmedCard {
        card_id: CardId::JulietteForcePalm,
        target: MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Striker,
        },
    }];
    m.simulate_seconds_headless(0.5);
    assert!(
        m.arena.striker(TeamSide::Opponent, RoleSlot::Striker).has_status(StatusKind::Resonance),
        "OffenseStance Force Palm must plant Resonance on target"
    );
    // Keep nearby teammate within Resonance AoE radius while fuse ticks down (~2.0s)
    {
        let res_pos = m.arena.striker(TeamSide::Opponent, RoleSlot::Striker).pos;
        let opp_s = m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker);
        opp_s.knockback_vel = Vec2::ZERO;
        opp_s.hitstun_timer = 2.3;
        let opp_m = m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield);
        opp_m.pos = res_pos + Vec2::new(40.0, 0.0);
        opp_m.knockback_vel = Vec2::ZERO;
        opp_m.hitstun_timer = 2.3;
    }
    let mid_stag_before = m.arena.striker(TeamSide::Opponent, RoleSlot::Midfield).stagger;
    // Wait for Resonance delayed AoE explosion (~2.0s)
    m.simulate_seconds_headless(2.2);
    assert!(
        !m.arena.striker(TeamSide::Opponent, RoleSlot::Striker).has_status(StatusKind::Resonance),
        "Resonance must expire & detonate"
    );
    assert!(
        m.arena.striker(TeamSide::Opponent, RoleSlot::Midfield).stagger < mid_stag_before,
        "Resonance AoE explosion must damage nearby enemies"
    );

    // 5. Grapple in Offense tosses rival & swaps to Defense; Grapple in Defense holds rival in Grappled clinch & swaps back
    m.arena.strikers[jul_idx].pos = Vec2::new(0.0, 0.0);
    m.arena.strikers[jul_idx].stamina = 100.0;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(80.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).knockback_vel = Vec2::ZERO;
    m.arena.strikers[jul_idx].armed_cards = vec![ArmedCard {
        card_id: CardId::JulietteGrapple,
        target: MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Striker,
        },
    }];
    m.simulate_seconds_headless(0.45);
    assert!(
        m.arena.striker(TeamSide::Opponent, RoleSlot::Striker).knockback_vel.length() > 150.0,
        "Offense Grapple must toss the opponent"
    );
    assert!(
        m.arena.strikers[jul_idx].has_status(StatusKind::DefenseStance),
        "Grapple must swap OffenseStance -> DefenseStance"
    );

    m.arena.strikers[jul_idx].pos = Vec2::new(0.0, 0.0);
    m.arena.strikers[jul_idx].stamina = 100.0;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(80.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).knockback_vel = Vec2::ZERO;
    m.arena.strikers[jul_idx].armed_cards = vec![ArmedCard {
        card_id: CardId::JulietteGrapple,
        target: MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Striker,
        },
    }];
    m.simulate_seconds_headless(0.45);
    assert!(
        m.arena.striker(TeamSide::Opponent, RoleSlot::Striker).has_status(StatusKind::Grappled),
        "Defense Grapple must hold the opponent in Grappled clinch"
    );
    assert!(
        m.arena.strikers[jul_idx].has_status(StatusKind::OffenseStance),
        "Grapple must swap DefenseStance -> OffenseStance"
    );
}


#[test]
fn juliette_all_three_builds_produce_reliable_live_combos() {
    use os_core::{ai, build_archetype_preset_deck};

    let matchups = [
        ([StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette], [StrikerId::Era, StrikerId::Kai, StrikerId::X]),
        ([StrikerId::Dubu, StrikerId::Kai, StrikerId::Juliette], [StrikerId::Era, StrikerId::Estelle, StrikerId::X]),
        ([StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette], [StrikerId::Era, StrikerId::X, StrikerId::Kai]),
    ];

    for (path, arch_name) in [(0usize, "Fire Fist"), (1, "Tempo Brawler"), (2, "Judoist")] {
        let mut wins = 0u32;
        let mut goals = 0u32;
        let mut kos = 0u32;
        let mut total_dmg = 0.0f32;
        let mut punch_or_palm_casts = 0u32;
        let mut surge_or_kick_casts = 0u32;
        let mut prison_or_flurry_or_grapple = 0u32;
        let mut finisher_or_counter = 0u32;
        let mut combust_count = 0u32;
        let mut counter_count = 0u32;
        let mut stance_swaps = 0u32;
        let mut resonance_blasts = 0u32;
        let mut slam_lands = 0u32;
        let mut grappled_procs = 0u32;

        for (mi, &(p_ids, o_ids)) in matchups.iter().enumerate() {
            let p_decks: [Option<Vec<_>>; 3] = [
                Some(build_archetype_preset_deck(p_ids[0], mi % 3)),
                Some(build_archetype_preset_deck(p_ids[1], (mi + 1) % 3)),
                Some(build_archetype_preset_deck(StrikerId::Juliette, path)),
            ];
            let mut m = MatchState::new_seeded_with_decks(
                p_ids,
                o_ids,
                &p_decks,
                7100 + (path as u64) * 100 + mi as u64,
                MatchConfig::default(),
            );
            for i in 0..3 {
                m.replace_striker_deck(
                    TeamSide::Opponent,
                    RoleSlot::ALL[i],
                    &build_archetype_preset_deck(o_ids[i], (mi + i) % 3),
                );
            }

            let mut ev_cursor = 0usize;
            for _ in 0..8 {
                if matches!(m.phase, MatchPhase::MatchOver { .. }) {
                    break;
                }
                if matches!(m.phase, MatchPhase::CoachHuddle) {
                    let mut tmp = m.player_coach.clone();
                    ai::plan_opponent_huddle(&mut m.arena, &mut tmp, TeamSide::Player);
                    m.player_coach = tmp;
                    m.commit_huddle_and_kickoff();
                }
                m.simulate_point_headless();
                for ev in &m.events[ev_cursor..] {
                    if ev.message.contains("is GRAPPLED!") {
                        grappled_procs += 1;
                    }
                    match ev.tag {
                        EventTag::AbilityCast(CardId::JulietteFirePunch)
                        | EventTag::AbilityCast(CardId::JulietteTempoPunch)
                        | EventTag::AbilityCast(CardId::JulietteForcePalm) => {
                            punch_or_palm_casts += 1;
                        }
                        EventTag::AbilityCast(CardId::JulietteFireSurge)
                        | EventTag::AbilityCast(CardId::JulietteTempoKick)
                        | EventTag::AbilityCast(CardId::JulietteDashKick) => {
                            surge_or_kick_casts += 1;
                        }
                        EventTag::AbilityCast(CardId::JulietteFirePrison)
                        | EventTag::AbilityCast(CardId::JulietteFlurry)
                        | EventTag::AbilityCast(CardId::JulietteGrapple) => {
                            prison_or_flurry_or_grapple += 1;
                        }
                        EventTag::AbilityCast(CardId::JulietteCombustionKick)
                        | EventTag::AbilityCast(CardId::JulietteTempoCounter)
                        | EventTag::AbilityCast(CardId::JulietteSlamDown) => {
                            finisher_or_counter += 1;
                        }
                        EventTag::BurnCombust { .. } => combust_count += 1,
                        EventTag::CounterTriggered { team: TeamSide::Player, slot: RoleSlot::Striker, .. } => {
                            counter_count += 1;
                        }
                        EventTag::StanceSwitched { team: TeamSide::Player, slot: RoleSlot::Striker, .. } => {
                            stance_swaps += 1;
                        }
                        EventTag::ResonanceDetonated { .. } => resonance_blasts += 1,
                        EventTag::LeapLanded { card_id: CardId::JulietteSlamDown, team: TeamSide::Player, .. } => {
                            slam_lands += 1;
                        }
                        _ => {}
                    }
                }
                ev_cursor = m.events.len();
            }

            if m.arena.player_score > m.arena.opponent_score {
                wins += 1;
            }
            let jul = m.arena.striker(TeamSide::Player, RoleSlot::Striker);
            goals += jul.contribution.goals;
            kos += jul.contribution.knockouts;
            total_dmg += jul.contribution.damage_dealt;
        }

        println!(
            "[LIVE SIM 3M] {:<14} | W={} G={} KO={} Dmg={:.0} | M1={} M2={} M3={} M4={} | Combust={} Counter={} Swaps={} ResBlast={} Slams={} GrappleHold={}",
            arch_name,
            wins,
            goals,
            kos,
            total_dmg,
            punch_or_palm_casts,
            surge_or_kick_casts,
            prison_or_flurry_or_grapple,
            finisher_or_counter,
            combust_count,
            counter_count,
            stance_swaps,
            resonance_blasts,
            slam_lands,
            grappled_procs,
        );

        match path {
            0 => {
                assert!(punch_or_palm_casts >= 6, "Fire Fist must actively cast Fire Punch");
                assert!(surge_or_kick_casts >= 3, "Fire Fist must actively cast Fire Surge");
                assert!(prison_or_flurry_or_grapple >= 1, "Fire Fist must actively cast Fire Prison");
                assert!(combust_count >= 3, "Fire Fist must detonate stacked Burn via Combust >= 3 times (got {})", combust_count);
            }
            1 => {
                assert!(punch_or_palm_casts >= 6, "Tempo Brawler must actively cast Tempo Punch");
                assert!(surge_or_kick_casts >= 4, "Tempo Brawler must actively cast Tempo Kick");
                assert!(prison_or_flurry_or_grapple >= 2, "Tempo Brawler must unlock & cast Flurry (Tempo >= 3) >= 2 times (got {})", prison_or_flurry_or_grapple);
                assert!(counter_count >= 1, "Tempo Brawler must trigger Tempo Counter negate+behind teleport >= 1 time (got {})", counter_count);
            }
            _ => {
                assert!(stance_swaps >= 6, "Judoist must cycle Weight Shift stances >= 6 times (got {})", stance_swaps);
                assert!(resonance_blasts >= 2, "Judoist Offense Force Palm must detonate Resonance >= 2 times (got {})", resonance_blasts);
                assert!(slam_lands >= 2, "Judoist must land Slam Down >= 2 times (got {})", slam_lands);
                assert!(grappled_procs >= 1 || prison_or_flurry_or_grapple >= 2, "Judoist must execute Grapple in matches");
            }
        }
    }
}

