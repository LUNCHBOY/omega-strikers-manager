#[allow(unused_imports)]
use super::*;

#[test]
fn kai_burn_shotcaller_and_close_berserker_paths_execute_cleanly() {
    let mut m = MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Era, StrikerId::Kai],
        [StrikerId::Juliette, StrikerId::X, StrikerId::Estelle],
        888,
        MatchConfig::default(),
    );
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Goalie).pos = Vec2::new(-320.0, 0.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Midfield).pos = Vec2::new(-90.0, 0.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(0.0, 0.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).stamina = 100.0;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(72.0, 0.0);
    prepare_deterministic_cast_arena(&mut m);

    let enemy_target = MoveTarget::Striker {
        team: TeamSide::Opponent,
        slot: RoleSlot::Striker,
    };
    let ally_target = MoveTarget::Striker {
        team: TeamSide::Player,
        slot: RoleSlot::Midfield,
    };
    m.arena
        .striker_mut(TeamSide::Player, RoleSlot::Striker)
        .armed_cards = vec![
        ArmedCard {
            card_id: CardId::KaiPickUpThePace,
            target: ally_target,
        },
        ArmedCard {
            card_id: CardId::KaiKingsPlan,
            target: MoveTarget::None,
        },
        ArmedCard {
            card_id: CardId::KaiCalledShot,
            target: enemy_target,
        },
    ];
    m.simulate_seconds_headless(1.8);

    assert!(
        m.arena
            .striker(TeamSide::Player, RoleSlot::Midfield)
            .has_status(StatusKind::Haste)
            || m.arena
                .striker(TeamSide::Player, RoleSlot::Striker)
                .has_status(StatusKind::KingsPlan),
        "Kai Pick Up The Pace / King's Plan must haste allies or activate King's Plan"
    );
    let rival_after = m.arena.striker(TeamSide::Opponent, RoleSlot::Striker).stagger;
    let rival_max = m
        .arena
        .striker(TeamSide::Opponent, RoleSlot::Striker)
        .derived()
        .max_stagger;
    assert!(
        rival_after < rival_max - 80.0,
        "Kai Called Shot must damage targeted rival"
    );

    // 2. Burn IgnitionZone + FireBarrage follow-up
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(0.0, 0.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).stamina = 100.0;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(140.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).stagger = rival_max;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).ko_timer = 0.0;
    m.arena
        .striker_mut(TeamSide::Player, RoleSlot::Striker)
        .armed_cards = vec![
        ArmedCard {
            card_id: CardId::KaiFireBarrage,
            target: enemy_target,
        },
        ArmedCard {
            card_id: CardId::KaiBlazingPace,
            target: enemy_target,
        },
    ];
    m.simulate_seconds_headless(1.8);

    let rival = m.arena.striker(TeamSide::Opponent, RoleSlot::Striker);
    assert!(
        rival.status_stacks(StatusKind::Burn) > 0.0,
        "Kai Fire Barrage must apply Burn stacks"
    );
}


#[test]
fn kai_burn_barrage_blazing_pace_ignition_zone_and_infernus_combust() {
    use os_core::execute_striker_card_in_lab;

    let mut m = MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Kai, StrikerId::Juliette],
        [StrikerId::Era, StrikerId::Estelle, StrikerId::X],
        9191,
        MatchConfig::default(),
    );
    prepare_deterministic_cast_arena(&mut m);
    m.arena.lab_sandbox_mode = true;
    m.arena.infinite_stamina_sandbox = true;
    for s in &mut m.arena.strikers {
        s.pos = if s.team == TeamSide::Player {
            Vec2::new(-560.0, 290.0)
        } else {
            Vec2::new(560.0, -290.0)
        };
        s.vel = Vec2::ZERO;
    }

    let kai_idx = m
        .arena
        .striker_index(TeamSide::Player, RoleSlot::Midfield)
        .unwrap();
    let rival_idx = m
        .arena
        .striker_index(TeamSide::Opponent, RoleSlot::Striker)
        .unwrap();
    let rival2_idx = m
        .arena
        .striker_index(TeamSide::Opponent, RoleSlot::Midfield)
        .unwrap();
    let enemy_target = MoveTarget::Striker {
        team: TeamSide::Opponent,
        slot: RoleSlot::Striker,
    };
    let mut ev = Vec::new();

    // 1. Fire Barrage: 3 small fireballs, each adds 1 Burn with low knockback
    m.arena.strikers[kai_idx].pos = Vec2::new(-80.0, 0.0);
    m.arena.strikers[rival_idx].pos = Vec2::new(140.0, 0.0);
    m.arena.strikers[rival_idx].vel = Vec2::ZERO;
    m.arena.strikers[rival_idx].statuses.clear();
    m.arena.core.pos = Vec2::new(-300.0, -300.0);

    let aim_r = m.arena.strikers[rival_idx].pos;
    execute_striker_card_in_lab(
        &mut m.arena,
        kai_idx,
        CardId::KaiFireBarrage,
        enemy_target,
        Some(aim_r),
        1,
        &mut ev,
    );
    let mut max_kb = 0.0_f32;
    let mut bolt_dirs: Vec<Vec2> = Vec::new();
    for i in 0..40 {
        for p in &m.arena.projectiles {
            if p.card_id == CardId::KaiFireBarrage {
                let d = p.vel.normalize_or_zero();
                if bolt_dirs.iter().all(|prev| prev.distance(d) > 1e-4) {
                    bolt_dirs.push(d);
                }
            }
        }
        physics::step_physics(&mut m.arena, 1.0 / 60.0, i as f32 / 60.0, 5.0, 1, &mut ev);
        // Pin rival velocity down lightly between checks so all 3 fireballs connect
        max_kb = max_kb.max(m.arena.strikers[rival_idx].knockback_vel.length());
        m.arena.strikers[rival_idx].pos = Vec2::new(140.0, 0.0);
        m.arena.strikers[rival_idx].knockback_vel = Vec2::ZERO;
    }
    assert_eq!(
        bolt_dirs.len(),
        1,
        "Fire Barrage 3 sequential fireballs must travel straight down center aim, not fanned (dirs={:?})",
        bolt_dirs
    );
    let burn_after_barrage = m.arena.strikers[rival_idx].status_stacks(StatusKind::Burn);
    assert!(
        burn_after_barrage >= 2.9,
        "Fire Barrage 3 small fireballs must stack 3 Burn when all hit (got {:.2})",
        burn_after_barrage
    );
    assert!(
        max_kb < 240.0,
        "Fire Barrage must deal low knockback per fireball (got {:.1})",
        max_kb
    );

    // Fire Barrage can also target and push the Core along attack direction
    m.arena.projectiles.clear();
    m.arena.strikers[kai_idx].pos = Vec2::new(-80.0, -140.0);
    m.arena.strikers[rival_idx].pos = Vec2::new(560.0, -290.0);
    m.arena.core.pos = Vec2::new(100.0, -140.0);
    m.arena.core.vel = Vec2::ZERO;
    let aim_c = m.arena.core.pos;
    execute_striker_card_in_lab(
        &mut m.arena,
        kai_idx,
        CardId::KaiFireBarrage,
        MoveTarget::Core,
        Some(aim_c),
        2,
        &mut ev,
    );
    for i in 0..12 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, i as f32 / 60.0, 5.0, 2, &mut ev);
    }
    assert!(
        m.arena.core.vel.x > 400.0,
        "Fire Barrage targeting Core must drive the Core forward (got {:?})",
        m.arena.core.vel
    );

    // 2. Blazing Pace: sprints with Haste and drops fire trail that burns walkers & blocks regen
    m.arena.fire_trails.clear();
    m.arena.core.pos = Vec2::new(-400.0, -320.0);
    m.arena.strikers[kai_idx].pos = Vec2::new(-180.0, 120.0);
    m.arena.strikers[rival_idx].statuses.clear();
    m.arena.strikers[rival_idx].pos = Vec2::new(560.0, -290.0);
    execute_striker_card_in_lab(
        &mut m.arena,
        kai_idx,
        CardId::KaiBlazingPace,
        MoveTarget::None,
        None,
        3,
        &mut ev,
    );
    assert!(
        m.arena.strikers[kai_idx].has_status(StatusKind::Haste),
        "KaiBlazingPace must grant Haste"
    );
    for i in 0..24 {
        m.arena.strikers[kai_idx].pos.x += 12.0;
        physics::step_physics(&mut m.arena, 1.0 / 60.0, i as f32 / 60.0, 5.0, 3, &mut ev);
    }
    assert!(
        m.arena.fire_trails.len() >= 3,
        "Sprinting Kai must leave multiple fire trail patches (got {})",
        m.arena.fire_trails.len()
    );
    // Rival walks across a trail patch under live velocity
    let trail_pt = m.arena.fire_trails[1].pos;
    m.arena.strikers[rival_idx].pos = trail_pt - Vec2::new(6.0, 0.0);
    m.arena.strikers[rival_idx].vel = Vec2::new(220.0, 0.0);
    m.arena.strikers[rival_idx].fire_trail_burn_cd = 0.0;
    m.arena.strikers[rival_idx].time_since_damaged = 10.0;
    m.arena.strikers[rival_idx].stagger = m.arena.strikers[rival_idx].derived().max_stagger * 0.7;
    let stag_before_trail = m.arena.strikers[rival_idx].stagger;
    for i in 0..10 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, i as f32 / 60.0, 5.0, 4, &mut ev);
    }
    assert!(
        m.arena.strikers[rival_idx].status_stacks(StatusKind::Burn) >= 1.0,
        "Walking through Kai's fire trail must apply Burn"
    );
    assert!(
        m.arena.strikers[rival_idx].stagger < stag_before_trail,
        "Burn applied by fire trail must drain Stagger and suppress passive regen"
    );

    // 3. Ignition Zone: delayed ground zone erupts after fuse delay and applies Burn
    m.arena.fire_trails.clear();
    m.arena.ignition_zones.clear();
    m.arena.strikers[kai_idx].blazing_trail_remaining = 0.0;
    m.arena.strikers[kai_idx].pos = Vec2::new(-140.0, 0.0);
    m.arena.strikers[rival_idx].statuses.clear();
    m.arena.strikers[rival_idx].pos = Vec2::new(140.0, 0.0);
    m.arena.strikers[rival_idx].knockback_vel = Vec2::ZERO;
    let aim_z = m.arena.strikers[rival_idx].pos;
    execute_striker_card_in_lab(
        &mut m.arena,
        kai_idx,
        CardId::KaiIgnitionZone,
        enemy_target,
        Some(aim_z),
        5,
        &mut ev,
    );
    assert_eq!(m.arena.ignition_zones.len(), 1);
    for i in 0..12 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, i as f32 / 60.0, 5.0, 5, &mut ev);
    }
    assert!(
        !m.arena.ignition_zones[0].ignited,
        "Ignition Zone must wait out fuse delay before erupting"
    );
    assert_eq!(
        m.arena.strikers[rival_idx].status_stacks(StatusKind::Burn),
        0.0,
        "Ignition Zone must not apply Burn before fuse completes"
    );
    for i in 0..25 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, i as f32 / 60.0, 5.0, 6, &mut ev);
    }
    assert!(
        ev.iter().any(|e| matches!(e.tag, EventTag::IgnitionErupted { .. })),
        "Ignition Zone must emit EventTag::IgnitionErupted after fuse completes"
    );
    assert!(
        m.arena.strikers[rival_idx].status_stacks(StatusKind::Burn) >= 1.9,
        "Ignition Zone eruption must apply Burn to targets inside"
    );

    // 4. Infernus: long-range fast giant fireball -> AoE explosion on impact + pre-KB Combust
    m.arena.ignition_zones.clear();
    m.arena.projectiles.clear();
    ev.clear();
    m.arena.strikers[kai_idx].pos = Vec2::new(-320.0, 0.0);
    m.arena.strikers[rival_idx].pos = Vec2::new(180.0, 0.0);
    m.arena.strikers[rival_idx].knockback_vel = Vec2::ZERO;
    let r1_max = m.arena.strikers[rival_idx].derived().max_stagger;
    m.arena.strikers[rival_idx].stagger = r1_max;
    m.arena.strikers[rival_idx].statuses.clear();
    m.arena.strikers[rival_idx].add_burn(3.0, 4.0);

    // Second enemy standing inside AoE blast radius (85px away from primary target)
    m.arena.strikers[rival2_idx].pos = Vec2::new(180.0, 85.0);
    m.arena.strikers[rival2_idx].knockback_vel = Vec2::ZERO;
    let r2_max = m.arena.strikers[rival2_idx].derived().max_stagger;
    m.arena.strikers[rival2_idx].stagger = r2_max;
    m.arena.strikers[rival2_idx].statuses.clear();

    let aim_inf = m.arena.strikers[rival_idx].pos;
    execute_striker_card_in_lab(
        &mut m.arena,
        kai_idx,
        CardId::KaiInfernus,
        enemy_target,
        Some(aim_inf),
        7,
        &mut ev,
    );
    assert_eq!(m.arena.projectiles.len(), 1);
    assert!(
        m.arena.projectiles[0].vel.length() > 1050.0,
        "Infernus must be a fast long-range projectile"
    );
    for i in 0..45 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, i as f32 / 60.0, 5.0, 7, &mut ev);
    }
    assert!(
        ev.iter().any(|e| matches!(e.tag, EventTag::FireExplosion { .. })),
        "Infernus impact must trigger EventTag::FireExplosion AoE"
    );
    assert!(
        ev.iter().any(|e| matches!(e.tag, EventTag::BurnCombust { .. })),
        "Infernus impact on burned enemy must trigger EventTag::BurnCombust"
    );
    assert_eq!(
        m.arena.strikers[rival_idx].status_stacks(StatusKind::Burn),
        0.0,
        "Infernus Combust must consume all Burn stacks immediately"
    );
    let r1_dmg_taken = r1_max - m.arena.strikers[rival_idx].stagger;
    let r2_dmg_taken = r2_max - m.arena.strikers[rival2_idx].stagger;
    assert!(
        r2_dmg_taken > 100.0,
        "Infernus AoE explosion must damage secondary nearby target (got {:.1})",
        r2_dmg_taken
    );
    assert!(
        r1_dmg_taken > r2_dmg_taken + 120.0,
        "Infernus Combust must deal massive extra remaining-Burn damage to burned target (r1={:.1}, r2={:.1})",
        r1_dmg_taken,
        r2_dmg_taken
    );
}


#[test]
fn live_match_simulation_kai_burn_archetype_executes_combos() {
    use os_core::build_archetype_preset_deck;

    let matchups: [([StrikerId; 3], [StrikerId; 3]); 3] = [
        ([StrikerId::Dubu, StrikerId::Kai, StrikerId::Juliette], [StrikerId::Era, StrikerId::Estelle, StrikerId::X]),
        ([StrikerId::Dubu, StrikerId::Kai, StrikerId::Estelle], [StrikerId::Dubu, StrikerId::Juliette, StrikerId::X]),
        ([StrikerId::Dubu, StrikerId::Kai, StrikerId::Era], [StrikerId::Dubu, StrikerId::Kai, StrikerId::Juliette]),
    ];

    let mut wins = 0usize;
    let mut barrage_casts = 0usize;
    let mut pace_casts = 0usize;
    let mut zone_casts = 0usize;
    let mut infernus_casts = 0usize;
    let mut combust_count = 0usize;
    let mut inferno_explosions = 0usize;
    let mut total_dmg = 0.0_f32;

    for (mi, &(p_ids, o_ids)) in matchups.iter().enumerate() {
        let p_decks: [Option<Vec<_>>; 3] = [
            Some(build_archetype_preset_deck(p_ids[0], mi % 3)),
            Some(build_archetype_preset_deck(StrikerId::Kai, 0)),
            Some(build_archetype_preset_deck(p_ids[2], (mi + 1) % 3)),
        ];
        let mut m = MatchState::new_seeded_with_decks(
            p_ids,
            o_ids,
            &p_decks,
            8200 + mi as u64,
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
                match ev.tag {
                    EventTag::AbilityCast(CardId::KaiFireBarrage) => barrage_casts += 1,
                    EventTag::AbilityCast(CardId::KaiBlazingPace) => pace_casts += 1,
                    EventTag::AbilityCast(CardId::KaiIgnitionZone) => zone_casts += 1,
                    EventTag::AbilityCast(CardId::KaiInfernus) => infernus_casts += 1,
                    EventTag::BurnCombust { .. } => combust_count += 1,
                    EventTag::FireExplosion {
                        attacker_id: StrikerId::Kai,
                        ..
                    } => inferno_explosions += 1,
                    _ => {}
                }
            }
            ev_cursor = m.events.len();
        }
        if m.arena.player_score > m.arena.opponent_score {
            wins += 1;
        }
        total_dmg += m
            .arena
            .striker(TeamSide::Player, RoleSlot::Midfield)
            .contribution
            .damage_dealt;
    }

    println!(
        "[LIVE SIM 3M] Kai Burn | W={} Dmg={:.0} | Barrage={} Pace={} Zone={} Infernus={} | Combust={} Explosions={}",
        wins, total_dmg, barrage_casts, pace_casts, zone_casts, infernus_casts, combust_count, inferno_explosions
    );

    assert!(barrage_casts >= 6, "Kai Burn must actively cast Fire Barrage (got {})", barrage_casts);
    assert!(pace_casts >= 2, "Kai Burn must actively cast Blazing Pace (got {})", pace_casts);
    assert!(zone_casts >= 3, "Kai Burn must actively cast Ignition Zone (got {})", zone_casts);
    assert!(infernus_casts >= 2, "Kai Burn must actively cast Infernus (got {})", infernus_casts);
    assert!(combust_count >= 2, "Kai Burn must trigger Burn Combust combos >= 2 times (got {})", combust_count);
}


#[test]
fn kai_sniper_take_aim_marksman_bolt_firewall_split_sprint_and_salvo() {
    use os_core::{ai, CardInstance, Creation, TargetRule};

    // 1. Take Aim hand charging (0 -> ~28 -> 100) + monotonic Empowered scaling + first-collider stop
    let mut m = MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Kai, StrikerId::Juliette],
        [StrikerId::Dubu, StrikerId::Estelle, StrikerId::X],
        9101,
        MatchConfig::default(),
    );
    m.commit_huddle_and_kickoff();
    m.arena.lab_sandbox_mode = true;
    m.arena.infinite_stamina_sandbox = true;

    let kai_idx = m
        .arena
        .striker_index(TeamSide::Player, RoleSlot::Midfield)
        .unwrap();
    let opp_idx = m
        .arena
        .striker_index(TeamSide::Opponent, RoleSlot::Midfield)
        .unwrap();

    let sniper_inst = CardInstance::new(999, CardId::KaiMarksmanBolt, CardOwner::Striker(RoleSlot::Midfield));
    assert_eq!(sniper_inst.take_aim_charge, 0.0);
    m.arena.strikers[kai_idx].personal_deck.hand = vec![sniper_inst];

    // Charge for 1.0s (~28.0 charge) then 3.0s more (capped at 100.0)
    for _ in 0..60 {
        m.step_real_time(1.0 / 60.0);
    }
    let charge_1s = m.arena.strikers[kai_idx].personal_deck.hand[0].take_aim_charge;
    assert!(
        charge_1s > 24.0 && charge_1s < 34.0,
        "Take Aim must charge ~28/sec in hand (got {})",
        charge_1s
    );
    assert!(
        (m.arena.strikers[kai_idx].status_stacks(StatusKind::TakeAim) - charge_1s).abs() < 1.5,
        "StatusKind::TakeAim must sync hand charge under health bar"
    );
    for _ in 0..180 {
        m.step_real_time(1.0 / 60.0);
    }
    let charge_4s = m.arena.strikers[kai_idx].personal_deck.hand[0].take_aim_charge;
    assert!(
        (charge_4s - 100.0).abs() < 1e-3,
        "Take Aim must cap at 100.0 Empowered (got {})",
        charge_4s
    );
    m.arena.strikers[kai_idx].personal_deck.hand.clear();
    for orb in &mut m.arena.orbs {
        orb.active = false;
        orb.respawn_timer = 999.0;
    }

    // Measure actual hit damage at charges 0, 50, and 100
    let mut dmgs = Vec::new();
    for charge in [0.0_f32, 50.0, 100.0] {
        m.arena.projectiles.clear();
        m.arena.creations.clear();
        m.arena.core.pos = Vec2::new(500.0, 0.0);
        m.arena.strikers[kai_idx].pos = Vec2::new(-240.0, 0.0);
        m.arena.strikers[kai_idx].vel = Vec2::ZERO;
        m.arena.strikers[kai_idx].combo_hits = 0;
        m.arena.strikers[kai_idx].statuses.clear();
        m.arena.strikers[kai_idx].queued_take_aim_charge = charge;
        m.arena.strikers[kai_idx].add_status(StatusKind::TakeAim, 1.0, charge);
        m.arena.strikers[opp_idx].pos = Vec2::new(-150.0, 0.0);
        m.arena.strikers[opp_idx].vel = Vec2::ZERO;
        m.arena.strikers[opp_idx].knockback_vel = Vec2::ZERO;
        m.arena.strikers[opp_idx].guard = 0.0;
        m.arena.strikers[opp_idx].statuses.clear();
        let max_s = m.arena.strikers[opp_idx].derived().max_stagger;
        m.arena.strikers[opp_idx].stagger = max_s;
        m.arena.strikers[opp_idx].hitstun_timer = 0.0;
        m.arena.strikers[opp_idx].evade_cooldown = 99.0;

        let mut evs = Vec::new();
        ai::execute_striker_card_in_lab(
            &mut m.arena,
            kai_idx,
            CardId::KaiMarksmanBolt,
            MoveTarget::Striker {
                team: TeamSide::Opponent,
                slot: RoleSlot::Midfield,
            },
            Some(Vec2::new(-150.0, 0.0)),
            0,
            &mut evs,
        );
        assert_eq!(m.arena.projectiles.len(), 1);
        assert_eq!(
            m.arena.projectiles[0].empowered_snipe,
            charge >= 100.0,
            "empowered_snipe must match 100 Take Aim charge"
        );
        if charge >= 100.0 {
            assert!(
                m.arena.strikers[kai_idx].has_status(StatusKind::Empowered),
                "100 Take Aim cast must apply StatusKind::Empowered"
            );
        }
        for _ in 0..24 {
            m.step_real_time(1.0 / 60.0);
        }
        let dealt = max_s - m.arena.strikers[opp_idx].stagger;
        dmgs.push(dealt);
    }
    assert!(
        dmgs[0] > 40.0 && dmgs[1] > dmgs[0] * 1.25 && dmgs[2] > dmgs[1] * 1.30,
        "Take Aim must monotonically scale Marksman Bolt damage (0 < 50 < 100), got {:?}",
        dmgs
    );

    // Marksman Bolt stops cleanly on the FIRST Creation collider without hitting the Striker behind it
    m.arena.projectiles.clear();
    m.arena.creations.clear();
    m.arena.strikers[kai_idx].pos = Vec2::new(-260.0, 0.0);
    m.arena.strikers[opp_idx].pos = Vec2::new(140.0, 0.0);
    m.arena.strikers[opp_idx].knockback_vel = Vec2::ZERO;
    let max_s = m.arena.strikers[opp_idx].derived().max_stagger;
    m.arena.strikers[opp_idx].stagger = max_s;
    let cid = m.arena.alloc_id();
    m.arena.creations.push(Creation {
        id: cid,
        owner_team: TeamSide::Opponent,
        owner_slot: RoleSlot::Goalie,
        pos: Vec2::new(-80.0, 0.0),
        radius: 36.0,
        remaining: 4.0,
        is_tofu_block: false,
        is_rock_tofu: false,
        edible_heal: 0.0,
        age: 0.0,
    });
    let mut evs = Vec::new();
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        kai_idx,
        CardId::KaiMarksmanBolt,
        MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Midfield,
        },
        Some(Vec2::new(140.0, 0.0)),
        0,
        &mut evs,
    );
    for _ in 0..45 {
        m.step_real_time(1.0 / 60.0);
    }
    assert!(
        (m.arena.strikers[opp_idx].stagger - max_s).abs() < 1e-3,
        "Marksman Bolt must stop on the first Creation collider"
    );

    // 2. Fire Wall splits passing friendly projectiles into 3 (0 deg, +30 deg, -30 deg) without re-splitting
    m.arena.projectiles.clear();
    m.arena.creations.clear();
    m.arena.fire_walls.clear();
    m.arena.core.pos = Vec2::new(0.0, -340.0);
    m.arena.strikers[opp_idx].pos = Vec2::new(620.0, 320.0);
    m.arena.strikers[kai_idx].pos = Vec2::new(-320.0, 0.0);
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        kai_idx,
        CardId::KaiFireWall,
        MoveTarget::Core,
        Some(Vec2::new(0.0, 0.0)),
        0,
        &mut evs,
    );
    assert_eq!(m.arena.fire_walls.len(), 1, "KaiFireWall must spawn 1 FireWallLine");
    let ev_start = m.events.len();
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        kai_idx,
        CardId::KaiMarksmanBolt,
        MoveTarget::Core,
        Some(Vec2::new(400.0, 0.0)),
        0,
        &mut evs,
    );
    for _ in 0..16 {
        m.step_real_time(1.0 / 60.0);
    }
    let split_events = m.events[ev_start..]
        .iter()
        .filter(|e| matches!(e.tag, EventTag::ProjectileSplit { count: 3 }))
        .count();
    assert_eq!(
        split_events, 1,
        "Passing through FireWall must split exactly once into 3 (got {} split events)",
        split_events
    );
    assert_eq!(
        m.arena.projectiles.len(),
        3,
        "FireWall split must produce 3 live bolts (0, +30, -30 deg)"
    );
    let mut angles: Vec<f32> = m
        .arena
        .projectiles
        .iter()
        .map(|p| p.vel.y.atan2(p.vel.x))
        .collect();
    angles.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let deg30 = std::f32::consts::FRAC_PI_6;
    assert!((angles[0] + deg30).abs() < 0.05, "Expected -30 deg branch, got {:?}", angles);
    assert!(angles[1].abs() < 0.05, "Expected 0 deg center branch, got {:?}", angles);
    assert!((angles[2] - deg30).abs() < 0.05, "Expected +30 deg branch, got {:?}", angles);

    // 3. Sprint grants longer-than-standard Haste (> 5.0s)
    m.arena.strikers[kai_idx].statuses.clear();
    let sprint_aim = m.arena.strikers[kai_idx].pos + Vec2::X * 100.0;
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        kai_idx,
        CardId::KaiSprint,
        MoveTarget::None,
        Some(sprint_aim),
        0,
        &mut evs,
    );
    let haste_rem = m.arena.strikers[kai_idx]
        .statuses
        .iter()
        .find(|s| s.kind == StatusKind::Haste)
        .map(|s| s.remaining)
        .unwrap_or(0.0);
    assert!(
        haste_rem >= 5.0,
        "KaiSprint Haste duration must exceed 5.0s (got {:.2}s)",
        haste_rem
    );

    // 4. Salvo leaps airborne + becomes Untargetable + fires twin bolts across full map
    m.arena.projectiles.clear();
    m.arena.fire_walls.clear();
    m.arena.core.pos = Vec2::new(780.0, 0.0);
    m.arena.core.vel = Vec2::ZERO;
    for (si, st) in m.arena.strikers.iter_mut().enumerate() {
        if si != kai_idx && si != opp_idx {
            st.pos = Vec2::new(0.0, 310.0);
            st.vel = Vec2::ZERO;
        }
    }
    m.arena.strikers[kai_idx].pos = Vec2::new(-600.0, 0.0);
    m.arena.strikers[kai_idx].vel = Vec2::ZERO;
    m.arena.strikers[kai_idx].statuses.clear();
    m.arena.strikers[opp_idx].pos = Vec2::new(720.0, 0.0);
    m.arena.strikers[opp_idx].vel = Vec2::ZERO;
    m.arena.strikers[opp_idx].stagger = max_s;
    m.arena.strikers[opp_idx].guard = 0.0;
    m.arena.strikers[opp_idx].knockback_vel = Vec2::ZERO;
    m.arena.strikers[opp_idx].hitstun_timer = 0.0;
    m.arena.strikers[opp_idx].evade_cooldown = 99.0;

    ai::execute_striker_card_in_lab(
        &mut m.arena,
        kai_idx,
        CardId::KaiSalvo,
        MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Midfield,
        },
        Some(Vec2::new(720.0, 0.0)),
        0,
        &mut evs,
    );
    assert!(
        m.arena.strikers[kai_idx].is_untargetable(),
        "Salvo cast must make Kai Untargetable"
    );
    let salvo_shots: Vec<_> = m.arena.strikers[kai_idx]
        .pending_burst_shots
        .iter()
        .filter(|s| s.card_id == CardId::KaiSalvo)
        .collect();
    assert_eq!(salvo_shots.len(), 2, "Salvo must queue twin bolts");
    assert!(
        salvo_shots[0].lateral_offset * salvo_shots[1].lateral_offset < 0.0
            && (salvo_shots[0].lateral_offset - salvo_shots[1].lateral_offset).abs() >= 68.0,
        "Salvo twin bolts must launch from far outer edges of Kai's capsule (got {}, {})",
        salvo_shots[0].lateral_offset,
        salvo_shots[1].lateral_offset
    );
    assert!(
        !TargetRule::EnemyCharacter.is_valid_target(
            TeamSide::Opponent,
            CardOwner::Striker(RoleSlot::Midfield),
            MoveTarget::Striker {
                team: TeamSide::Player,
                slot: RoleSlot::Midfield,
            },
            &m.arena,
        ),
        "Untargetable Kai must not be targetable by enemy abilities"
    );

    // Enemy projectile thrown at airborne Kai must do zero damage
    let kai_stag_before = m.arena.strikers[kai_idx].stagger;
    let eid = m.arena.alloc_id();
    m.arena.projectiles.push(os_core::Projectile {
        id: eid,
        card_id: CardId::KaiMarksmanBolt,
        owner_team: TeamSide::Opponent,
        owner_slot: RoleSlot::Midfield,
        pos: Vec2::new(-575.0, 0.0),
        vel: Vec2::new(-700.0, 0.0),
        radius: 22.0,
        remaining: 0.4,
        damage: 250.0,
        knockback: 400.0,
        core_speed: 800.0,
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
    for _ in 0..12 {
        m.step_real_time(1.0 / 60.0);
    }
    assert!(
        m.arena.strikers[kai_idx].airborne_height() > 10.0,
        "Salvo must vault Kai high into the air"
    );
    assert!(
        (m.arena.strikers[kai_idx].stagger - kai_stag_before).abs() < 1e-3,
        "Untargetable airborne Kai must ignore enemy projectiles"
    );

    // Wait for twin full-map Salvo bolts to travel ~1320px and hit far enemy
    for _ in 0..95 {
        m.step_real_time(1.0 / 60.0);
    }
    let salvo_dmg_far = max_s - m.arena.strikers[opp_idx].stagger;
    assert!(
        salvo_dmg_far > 100.0,
        "Salvo twin bolts must travel full map (>1320px) and damage distant enemies (got {:.1})",
        salvo_dmg_far
    );
}


#[test]
fn live_match_simulation_kai_sniper_archetype_executes_combos() {
    use os_core::build_archetype_preset_deck;

    let matchups: [([StrikerId; 3], [StrikerId; 3]); 3] = [
        ([StrikerId::Dubu, StrikerId::Kai, StrikerId::Juliette], [StrikerId::Era, StrikerId::Estelle, StrikerId::X]),
        ([StrikerId::Dubu, StrikerId::Kai, StrikerId::Estelle], [StrikerId::Dubu, StrikerId::Juliette, StrikerId::X]),
        ([StrikerId::Dubu, StrikerId::Kai, StrikerId::Era], [StrikerId::Dubu, StrikerId::Kai, StrikerId::Juliette]),
    ];

    let mut wins = 0usize;
    let mut bolt_casts = 0usize;
    let mut firewall_casts = 0usize;
    let mut sprint_casts = 0usize;
    let mut salvo_casts = 0usize;
    let mut split_events = 0usize;
    let mut total_dmg = 0.0_f32;

    for (mi, &(p_ids, o_ids)) in matchups.iter().enumerate() {
        let p_decks: [Option<Vec<_>>; 3] = [
            Some(build_archetype_preset_deck(p_ids[0], mi % 3)),
            Some(build_archetype_preset_deck(StrikerId::Kai, 1)),
            Some(build_archetype_preset_deck(p_ids[2], (mi + 1) % 3)),
        ];
        let mut m = MatchState::new_seeded_with_decks(
            p_ids,
            o_ids,
            &p_decks,
            9200 + mi as u64,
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
                match ev.tag {
                    EventTag::AbilityCast(CardId::KaiMarksmanBolt) => bolt_casts += 1,
                    EventTag::AbilityCast(CardId::KaiFireWall) => firewall_casts += 1,
                    EventTag::AbilityCast(CardId::KaiSprint) => sprint_casts += 1,
                    EventTag::AbilityCast(CardId::KaiSalvo) => salvo_casts += 1,
                    EventTag::ProjectileSplit { .. } => split_events += 1,
                    _ => {}
                }
            }
            ev_cursor = m.events.len();
        }
        if m.arena.player_score > m.arena.opponent_score {
            wins += 1;
        }
        total_dmg += m
            .arena
            .striker(TeamSide::Player, RoleSlot::Midfield)
            .contribution
            .damage_dealt;
    }

    println!(
        "[LIVE SIM 3M] Kai Sniper | W={} Dmg={:.0} | Bolt={} FireWall={} Sprint={} Salvo={} | Splits={}",
        wins, total_dmg, bolt_casts, firewall_casts, sprint_casts, salvo_casts, split_events
    );

    assert!(bolt_casts >= 6, "Kai Sniper must actively cast Marksman Bolt (got {})", bolt_casts);
    assert!(firewall_casts >= 2, "Kai Sniper must actively cast Fire Wall (got {})", firewall_casts);
    assert!(sprint_casts >= 2, "Kai Sniper must actively cast Sprint (got {})", sprint_casts);
    assert!(salvo_casts >= 2, "Kai Sniper must actively cast Salvo (got {})", salvo_casts);
    assert!(split_events >= 1, "Kai Sniper must split projectiles through Fire Wall >= 1 time (got {})", split_events);
}


#[test]
fn kai_shot_caller_pressure_stats_breakdown_corner_and_kings_plan() {
    use os_core::{ai, nearest_safe_corner};

    let mut m = MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Kai, StrikerId::Juliette],
        [StrikerId::Dubu, StrikerId::Estelle, StrikerId::X],
        9401,
        MatchConfig::default(),
    );
    m.commit_huddle_and_kickoff();
    m.arena.lab_sandbox_mode = true;
    m.arena.infinite_stamina_sandbox = true;

    let kai_idx = m
        .arena
        .striker_index(TeamSide::Player, RoleSlot::Midfield)
        .unwrap();
    let ally_idx = m
        .arena
        .striker_index(TeamSide::Player, RoleSlot::Striker)
        .unwrap();
    let goalie_idx = m
        .arena
        .striker_index(TeamSide::Player, RoleSlot::Goalie)
        .unwrap();
    let opp_idx = m
        .arena
        .striker_index(TeamSide::Opponent, RoleSlot::Midfield)
        .unwrap();

    // Put Goalie out of shout range so we isolate ally_idx cleanly
    m.arena.strikers[goalie_idx].pos = Vec2::new(-700.0, 280.0);
    m.arena.strikers[kai_idx].pos = Vec2::new(-180.0, 40.0);
    m.arena.strikers[ally_idx].pos = Vec2::new(60.0, 60.0);
    m.arena.strikers[opp_idx].pos = Vec2::new(220.0, 0.0);

    // 1. Check baseline vs 1 stack vs 2 stacks of PerformancePressure scale ALL 5 stats
    let base_eff = m.arena.strikers[ally_idx].effective_stats();
    let base_der = m.arena.strikers[ally_idx].derived();

    let mut evs = Vec::new();
    // Cast Called Shot -> fires 1 bolt + adds 1 Performance Pressure to nearby ally
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        kai_idx,
        CardId::KaiCalledShot,
        MoveTarget::Core,
        Some(Vec2::new(220.0, 0.0)),
        0,
        &mut evs,
    );
    assert_eq!(m.arena.projectiles.len(), 1, "Called Shot must spawn 1 projectile");
    assert_eq!(
        m.arena.strikers[ally_idx].status_stacks(StatusKind::PerformancePressure),
        1.0,
        "Called Shot must apply 1 Performance Pressure stack to nearby ally"
    );
    let p1_eff = m.arena.strikers[ally_idx].effective_stats();
    let p1_der = m.arena.strikers[ally_idx].derived();
    assert!(p1_eff.resilience > base_eff.resilience * 1.06);
    assert!(p1_eff.power > base_eff.power * 1.06);
    assert!(p1_eff.endurance > base_eff.endurance * 1.06);
    assert!(p1_eff.speed > base_eff.speed * 1.06);
    assert!(p1_eff.wit > base_eff.wit * 1.06);
    assert!(p1_der.max_stagger > base_der.max_stagger);
    assert!(p1_der.power_mult > base_der.power_mult);
    assert!(p1_der.max_stamina > base_der.max_stamina);
    assert!(p1_der.move_speed > base_der.move_speed);
    assert!(p1_der.wit_factor > base_der.wit_factor);

    // Cast Pick Up the Pace -> Haste on Kai + 2nd stack of Performance Pressure on ally
    m.arena.projectiles.clear();
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        kai_idx,
        CardId::KaiPickUpThePace,
        MoveTarget::None,
        Some(Vec2::new(0.0, 0.0)),
        0,
        &mut evs,
    );
    assert!(
        m.arena.strikers[kai_idx].has_status(StatusKind::Haste),
        "Pick Up the Pace must grant Kai Haste"
    );
    assert_eq!(
        m.arena.strikers[ally_idx].status_stacks(StatusKind::PerformancePressure),
        2.0,
        "Pick Up the Pace must bring nearby ally to 2 stacks"
    );
    let p2_eff = m.arena.strikers[ally_idx].effective_stats();
    assert!(p2_eff.power > p1_eff.power * 1.055);

    // Cast Get Off -> radial light knockback on nearby enemy + 3rd stack on ally -> Breakdown!
    m.arena.strikers[ally_idx].pos = Vec2::new(-30.0, 90.0);
    m.arena.strikers[opp_idx].pos = Vec2::new(-20.0, 40.0);
    m.arena.strikers[opp_idx].knockback_vel = Vec2::ZERO;
    m.arena.strikers[opp_idx].evade_cooldown = 99.0;
    let opp_max = m.arena.strikers[opp_idx].derived().max_stagger;
    m.arena.strikers[opp_idx].stagger = opp_max;

    ai::execute_striker_card_in_lab(
        &mut m.arena,
        kai_idx,
        CardId::KaiGetOff,
        MoveTarget::None,
        Some(Vec2::new(0.0, 0.0)),
        0,
        &mut evs,
    );
    assert!(
        m.arena.strikers[opp_idx].stagger < opp_max - 40.0,
        "Get Off must damage nearby enemies"
    );
    assert!(
        m.arena.strikers[opp_idx].knockback_vel.length() > 80.0,
        "Get Off must lightly knock back nearby enemies"
    );
    assert!(
        m.arena.strikers[ally_idx].has_status(StatusKind::Breakdown),
        "3rd stack of Performance Pressure must trigger Breakdown"
    );
    assert_eq!(
        m.arena.strikers[ally_idx].status_stacks(StatusKind::PerformancePressure),
        0.0,
        "Breakdown must clear Performance Pressure stacks"
    );

    // Move Core near ally and step -> Breakdown striker ignores Core and runs into nearest safe corner
    let expected_corner = nearest_safe_corner(m.arena.strikers[ally_idx].pos);
    assert_eq!(m.arena.strikers[ally_idx].breakdown_corner, expected_corner);
    m.arena.core.pos = Vec2::ZERO;
    for _ in 0..95 {
        m.step_real_time(1.0 / 60.0);
    }
    let ally_pos_during_bd = m.arena.strikers[ally_idx].pos;
    assert!(
        ally_pos_during_bd.distance(expected_corner) < 42.0,
        "Breakdown striker must run to safe corner {:?} and stay there (pos={:?})",
        expected_corner,
        ally_pos_during_bd
    );

    // 2. King's Plan grants 3 stacks + immunity, AND suppresses ally pressure from Kai's shouts
    for _ in 0..140 {
        m.step_real_time(1.0 / 60.0);
    }
    assert!(
        !m.arena.strikers[ally_idx].has_status(StatusKind::Breakdown),
        "Breakdown must expire cleanly after cooldown"
    );
    m.arena.strikers[kai_idx].statuses.clear();
    m.arena.strikers[kai_idx].pos = Vec2::new(-180.0, 0.0);
    m.arena.strikers[ally_idx].statuses.clear();
    m.arena.strikers[ally_idx].pos = Vec2::new(-40.0, 0.0);

    let kai_base_eff = m.arena.strikers[kai_idx].effective_stats();
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        kai_idx,
        CardId::KaiKingsPlan,
        MoveTarget::None,
        Some(Vec2::ZERO),
        0,
        &mut evs,
    );
    assert!(m.arena.strikers[kai_idx].has_status(StatusKind::KingsPlan));
    assert!(!m.arena.strikers[kai_idx].has_status(StatusKind::Breakdown));
    assert_eq!(
        m.arena.strikers[kai_idx].status_stacks(StatusKind::PerformancePressure),
        3.0,
        "King's Plan must grant Kai 3 stacks of Performance Pressure without Breakdown"
    );
    let kai_kp_eff = m.arena.strikers[kai_idx].effective_stats();
    assert!(
        kai_kp_eff.power > kai_base_eff.power * 1.18,
        "3 stacks during King's Plan must give +19.5% all stats"
    );

    // While King's Plan is active, Called Shot & Pick Up the Pace & Get Off must NOT pressure allies
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        kai_idx,
        CardId::KaiCalledShot,
        MoveTarget::Core,
        Some(Vec2::new(220.0, 0.0)),
        0,
        &mut evs,
    );
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        kai_idx,
        CardId::KaiPickUpThePace,
        MoveTarget::None,
        Some(Vec2::ZERO),
        0,
        &mut evs,
    );
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        kai_idx,
        CardId::KaiGetOff,
        MoveTarget::None,
        Some(Vec2::ZERO),
        0,
        &mut evs,
    );
    assert_eq!(
        m.arena.strikers[ally_idx].status_stacks(StatusKind::PerformancePressure),
        0.0,
        "While King's Plan is active, Kai's abilities must not apply Performance Pressure to allies"
    );
}


#[test]
fn live_match_simulation_kai_shot_caller_archetype_executes_combos() {
    use os_core::build_archetype_preset_deck;

    let matchups: [([StrikerId; 3], [StrikerId; 3]); 3] = [
        ([StrikerId::Dubu, StrikerId::Kai, StrikerId::Juliette], [StrikerId::Era, StrikerId::Estelle, StrikerId::X]),
        ([StrikerId::Dubu, StrikerId::Kai, StrikerId::Estelle], [StrikerId::Dubu, StrikerId::Juliette, StrikerId::X]),
        ([StrikerId::Dubu, StrikerId::Kai, StrikerId::Era], [StrikerId::Dubu, StrikerId::Kai, StrikerId::Juliette]),
    ];

    let mut wins = 0usize;
    let mut called_casts = 0usize;
    let mut pace_casts = 0usize;
    let mut get_off_casts = 0usize;
    let mut kings_plan_casts = 0usize;
    let mut kings_plan_events = 0usize;
    let mut breakdowns = 0usize;
    let mut total_dmg = 0.0_f32;

    for (mi, &(p_ids, o_ids)) in matchups.iter().enumerate() {
        let p_decks: [Option<Vec<_>>; 3] = [
            Some(build_archetype_preset_deck(p_ids[0], mi % 3)),
            Some(build_archetype_preset_deck(StrikerId::Kai, 2)),
            Some(build_archetype_preset_deck(p_ids[2], (mi + 1) % 3)),
        ];
        let mut m = MatchState::new_seeded_with_decks(
            p_ids,
            o_ids,
            &p_decks,
            9500 + mi as u64,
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
                match ev.tag {
                    EventTag::AbilityCast(CardId::KaiCalledShot) => called_casts += 1,
                    EventTag::AbilityCast(CardId::KaiPickUpThePace) => pace_casts += 1,
                    EventTag::AbilityCast(CardId::KaiGetOff) => get_off_casts += 1,
                    EventTag::AbilityCast(CardId::KaiKingsPlan) => kings_plan_casts += 1,
                    EventTag::KingsPlanActivated { .. } => kings_plan_events += 1,
                    EventTag::PressureBreakdown { .. } => breakdowns += 1,
                    _ => {}
                }
            }
            ev_cursor = m.events.len();
        }
        if m.arena.player_score > m.arena.opponent_score {
            wins += 1;
        }
        total_dmg += m
            .arena
            .striker(TeamSide::Player, RoleSlot::Midfield)
            .contribution
            .damage_dealt;
    }

    println!(
        "[LIVE SIM 3M] Kai Shot Caller | W={} Dmg={:.0} | Called={} Pace={} GetOff={} KingsPlan={} | KP={} Breakdowns={}",
        wins, total_dmg, called_casts, pace_casts, get_off_casts, kings_plan_casts, kings_plan_events, breakdowns
    );

    assert!(called_casts >= 6, "Kai Shot Caller must actively cast Called Shot (got {})", called_casts);
    assert!(pace_casts >= 4, "Kai Shot Caller must actively cast Pick Up the Pace (got {})", pace_casts);
    assert!(get_off_casts >= 2, "Kai Shot Caller must actively cast Get Off (got {})", get_off_casts);
    assert!(kings_plan_casts >= 3, "Kai Shot Caller must actively cast King's Plan (got {})", kings_plan_casts);
    assert!(kings_plan_events >= 3, "King's Plan activation events must fire (got {})", kings_plan_events);
}

