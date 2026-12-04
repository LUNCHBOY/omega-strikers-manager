#[allow(unused_imports)]
use super::*;

#[test]
fn era_dark_magicks_treasured_ally_and_butterfly_master_mechanics() {
    let _db_guard = DB_TEST_LOCK.read().unwrap_or_else(|e| e.into_inner());

    // 1. Dark Magicks: Curse 1..=5 distinct -10% random stats, refresh set on add, block buffs at 5,
    // Bewitching Beam shrink+curse, Bewitching Pulse 2-hit curse, Dark Potents core-stop+global curse, Evil Vortex cross-map knockback+curse.
    let mut m = MatchState::new_seeded(
        [StrikerId::Era, StrikerId::Estelle, StrikerId::Juliette],
        [StrikerId::Dubu, StrikerId::Kai, StrikerId::X],
        1337,
        MatchConfig::default(),
    );
    prepare_deterministic_cast_arena(&mut m);
    let era_i = m.arena.striker_index(TeamSide::Player, RoleSlot::Goalie).unwrap();
    let kai_i = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Midfield).unwrap();
    let x_i = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Striker).unwrap();
    let dubu_i = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Goalie).unwrap();

    m.arena.striker_mut(TeamSide::Player, RoleSlot::Midfield).pos = Vec2::new(-680.0, 320.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(-680.0, -320.0);
    m.arena.strikers[era_i].pos = Vec2::new(-180.0, 0.0);
    m.arena.strikers[x_i].pos = Vec2::new(120.0, 0.0);
    m.arena.strikers[x_i].vel = Vec2::ZERO;
    m.arena.strikers[x_i].evade_cooldown = 99.0;
    let base_rad_x = m.arena.strikers[x_i].derived().radius;

    let mut ev = Vec::new();
    let tgt_x = MoveTarget::Striker {
        team: TeamSide::Opponent,
        slot: RoleSlot::Striker,
    };
    os_core::execute_striker_card_in_lab(&mut m.arena, era_i, CardId::BewitchingBeam, tgt_x, None, 0, &mut ev);
    assert!(m.arena.strikers[x_i].has_status(StatusKind::Shrunk), "Bewitching Beam must Shrink target");
    assert_eq!(m.arena.strikers[x_i].cursed_stat_mask.count_ones(), 1, "Bewitching Beam must add 1 Curse stack");
    assert!(m.arena.strikers[x_i].derived().radius < base_rad_x * 0.85, "Shrunk target must shrink");

    // Bewitching Pulse hits twice sequentially and adds 2 more unique Curse stacks (total 3)
    m.arena.strikers[x_i].pos = Vec2::new(-80.0, 0.0);
    m.arena.strikers[x_i].vel = Vec2::ZERO;
    m.arena.strikers[x_i].evade_cooldown = 99.0;
    os_core::execute_striker_card_in_lab(&mut m.arena, era_i, CardId::EraBewitchingPulse, MoveTarget::None, None, 0, &mut ev);
    m.simulate_seconds_headless(0.32);
    assert_eq!(
        m.arena.strikers[x_i].cursed_stat_mask.count_ones(),
        3,
        "2 pulses of Bewitching Pulse after Beam must yield 3 distinct Curse stat reductions"
    );

    // Decay timer partially, then Dark Potents stops Core dead & adds 1 Curse to ALL enemies, refreshing set timer
    m.simulate_seconds_headless(2.5);
    let rem_before_refresh = m.arena.strikers[x_i]
        .statuses
        .iter()
        .find(|s| s.kind == StatusKind::Curse)
        .unwrap()
        .remaining;
    m.arena.core.pos = Vec2::new(60.0, 20.0);
    m.arena.core.vel = Vec2::new(-800.0, 120.0);
    os_core::execute_striker_card_in_lab(&mut m.arena, era_i, CardId::EraDarkPotents, MoveTarget::None, None, 0, &mut ev);
    assert!(m.arena.core.vel.length() < 1e-3, "Dark Potents must stop the Core dead");
    assert_eq!(m.arena.strikers[x_i].cursed_stat_mask.count_ones(), 4);
    assert_eq!(m.arena.strikers[kai_i].cursed_stat_mask.count_ones(), 1);
    assert_eq!(m.arena.strikers[dubu_i].cursed_stat_mask.count_ones(), 1);
    let rem_after_refresh = m.arena.strikers[x_i]
        .statuses
        .iter()
        .find(|s| s.kind == StatusKind::Curse)
        .unwrap()
        .remaining;
    assert!(rem_after_refresh > rem_before_refresh + 1.5, "Adding Curse stack must refresh set timer");

    // Evil Vortex crosses map, hits Kai/X -> pushes X to 5 Curse stacks -> -10% ALL 5 stats,
    // clears all existing buffs on hitting 5, blocks new buffs at 5, then decays 5->4->0 over time!
    m.arena.strikers[era_i].pos = Vec2::new(-320.0, 0.0);
    m.arena.strikers[x_i].pos = Vec2::new(-80.0, 0.0);
    m.arena.strikers[x_i].vel = Vec2::ZERO;
    m.arena.strikers[x_i].evade_cooldown = 99.0;
    m.arena.strikers[x_i].add_status(StatusKind::Haste, 15.0, 1.0);
    m.arena.strikers[x_i].add_status(StatusKind::Empowered, 15.0, 1.0);
    m.arena.strikers[x_i].add_treasured_empower(2, 15.0);
    m.arena.strikers[x_i].add_tempo(2);
    assert!(m.arena.strikers[x_i].has_status(StatusKind::Haste), "4 Curse stacks must allow existing buffs before 5th");
    let pre_cursed_mask_check = {
        let mut s = m.arena.strikers[x_i].clone();
        s.statuses.clear();
        s.cursed_stat_mask = 0;
        s.effective_stats()
    };
    os_core::execute_striker_card_in_lab(&mut m.arena, era_i, CardId::EraEvilVortex, tgt_x, None, 0, &mut ev);
    m.simulate_seconds_headless(0.38);
    assert_eq!(m.arena.strikers[x_i].cursed_stat_mask, 0b1_1111, "5 Curse stacks must curse all 5 unique stats");
    assert!(!m.arena.strikers[x_i].has_status(StatusKind::Haste), "Reaching 5 Curse stacks must clear existing Haste");
    assert!(!m.arena.strikers[x_i].has_status(StatusKind::Empowered), "Reaching 5 Curse stacks must clear existing Empowered");
    assert_eq!(m.arena.strikers[x_i].status_stacks(StatusKind::TreasuredEmpower), 0.0, "Reaching 5 Curse stacks must clear existing TreasuredEmpower");
    assert_eq!(m.arena.strikers[x_i].status_stacks(StatusKind::Tempo), 0.0, "Reaching 5 Curse stacks must clear existing Tempo");
    let eff5 = m.arena.strikers[x_i].effective_stats();
    assert!((eff5.resilience - pre_cursed_mask_check.resilience * 0.9).abs() < 0.5);
    assert!((eff5.power - pre_cursed_mask_check.power * 0.9).abs() < 0.5);
    assert!((eff5.speed - pre_cursed_mask_check.speed * 0.9).abs() < 0.5);
    m.arena.strikers[x_i].add_status(StatusKind::Haste, 4.0, 1.0);
    m.arena.strikers[x_i].add_unbreakable(2, 5.0);
    m.arena.strikers[x_i].add_treasured_empower(2, 5.0);
    m.arena.strikers[x_i].add_tempo(2);
    assert!(!m.arena.strikers[x_i].has_status(StatusKind::Haste), "5 Curse stacks must block Haste buff");
    assert_eq!(m.arena.strikers[x_i].status_stacks(StatusKind::Unbreakable), 0.0, "5 Curse stacks must block Unbreakable");
    assert_eq!(m.arena.strikers[x_i].status_stacks(StatusKind::TreasuredEmpower), 0.0, "5 Curse stacks must block TreasuredEmpower");
    assert_eq!(m.arena.strikers[x_i].status_stacks(StatusKind::Tempo), 0.0, "5 Curse stacks must block Tempo");

    // Simulate decay from 5 -> 4 stacks; once under 5, buffs can be received again, and remaining stacks finish expiring
    m.arena.strikers[x_i].stagger = m.arena.strikers[x_i].derived().max_stagger;
    m.arena.strikers[x_i].pos = Vec2::new(120.0, 0.0);
    m.arena.strikers[x_i].knockback_vel = Vec2::ZERO;
    m.arena.core.pos = Vec2::new(0.0, -320.0);
    m.arena.core.vel = Vec2::ZERO;
    m.simulate_seconds_headless(4.7);
    assert_eq!(m.arena.strikers[x_i].cursed_stat_mask.count_ones(), 4, "Curse must decay from 5 -> 4 stacks over time");
    m.arena.strikers[x_i].add_status(StatusKind::Haste, 4.0, 1.0);
    assert!(m.arena.strikers[x_i].has_status(StatusKind::Haste), "Under 5 Curse stacks, buffs must be allowed again");
    m.simulate_seconds_headless(6.0);
    assert_eq!(m.arena.strikers[x_i].cursed_stat_mask, 0, "Remaining Curse stacks must expire completely");
    assert!(!m.arena.strikers[x_i].has_status(StatusKind::Curse));

    // 2. Treasured Ally: Stack 1 = +size, Stack 2 = +speed, Stack 3 = refill Stamina, >3 refreshes stacks,
    // Pulse & Bright Potents also buff Era herself.
    let mut mt = MatchState::new_seeded(
        [StrikerId::Era, StrikerId::Estelle, StrikerId::Juliette],
        [StrikerId::Dubu, StrikerId::Kai, StrikerId::X],
        2020,
        MatchConfig::default(),
    );
    prepare_deterministic_cast_arena(&mut mt);
    let t_era = mt.arena.striker_index(TeamSide::Player, RoleSlot::Goalie).unwrap();
    let t_jul = mt.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    let base_rad_j = mt.arena.strikers[t_jul].derived().radius;
    let base_spd_j = mt.arena.strikers[t_jul].derived().move_speed;
    let max_stam_j = mt.arena.strikers[t_jul].derived().max_stamina;
    mt.arena.strikers[t_era].pos = Vec2::new(-220.0, 0.0);
    mt.arena.strikers[t_jul].pos = Vec2::new(-90.0, 0.0);
    mt.arena.strikers[t_jul].stamina = 15.0;

    let mut evt = Vec::new();
    os_core::execute_striker_card_in_lab(
        &mut mt.arena,
        t_era,
        CardId::EraEnchantingBeam,
        MoveTarget::Striker { team: TeamSide::Player, slot: RoleSlot::Striker },
        None,
        0,
        &mut evt,
    );
    assert_eq!(mt.arena.strikers[t_jul].status_stacks(StatusKind::TreasuredEmpower) as u32, 1);
    assert!(mt.arena.strikers[t_jul].derived().radius > base_rad_j * 1.15, "Stack 1 must increase size");

    mt.arena.strikers[t_jul].stamina = 18.0;
    os_core::execute_striker_card_in_lab(&mut mt.arena, t_era, CardId::EraEnchantingPulse, MoveTarget::None, None, 0, &mut evt);
    mt.simulate_seconds_headless(0.32);
    assert_eq!(mt.arena.strikers[t_era].status_stacks(StatusKind::TreasuredEmpower) as u32, 2, "Enchanting Pulse 2 hits must also buff Era herself");
    assert_eq!(mt.arena.strikers[t_jul].status_stacks(StatusKind::TreasuredEmpower) as u32, 3, "Stack 3 must trigger on Juliette");
    assert!(mt.arena.strikers[t_jul].derived().move_speed > base_spd_j * 1.18, "Stack 2+ must increase speed");
    assert!(mt.arena.strikers[t_jul].stamina >= max_stam_j - 2.0, "Stack 3 must refill Stamina to full");

    // Decay timer then Bright Potents stops core & refreshes stacks > 3 (and lifts Era to 3)
    mt.simulate_seconds_headless(3.0);
    mt.arena.core.vel = Vec2::new(600.0, 0.0);
    mt.arena.strikers[t_era].stamina = 22.0;
    os_core::execute_striker_card_in_lab(&mut mt.arena, t_era, CardId::EraBrightPotents, MoveTarget::None, None, 0, &mut evt);
    assert!(mt.arena.core.vel.length() < 1e-3, "Bright Potents must stop the Core");
    assert_eq!(mt.arena.strikers[t_era].status_stacks(StatusKind::TreasuredEmpower) as u32, 3);
    let jul_rem = mt.arena.strikers[t_jul].statuses.iter().find(|s| s.kind == StatusKind::TreasuredEmpower).unwrap().remaining;
    assert!(jul_rem >= 7.8, "Adding stacks beyond 3 must refresh Empowered duration (got {:.2})", jul_rem);

    // 3. Butterfly Master: Butterfly +1 Swarm + light AoE KB, Swarm Release (1 + swarm) sequential hits & clear,
    // Swarm Flight airborne untargetable + can cast + duration scales + +1 Swarm on land, Swarm Destruction scales & clears.
    let mut mb = MatchState::new_seeded(
        [StrikerId::Era, StrikerId::Estelle, StrikerId::Juliette],
        [StrikerId::Dubu, StrikerId::Kai, StrikerId::X],
        3030,
        MatchConfig::default(),
    );
    prepare_deterministic_cast_arena(&mut mb);
    let b_era = mb.arena.striker_index(TeamSide::Player, RoleSlot::Goalie).unwrap();
    let b_x = mb.arena.striker_index(TeamSide::Opponent, RoleSlot::Striker).unwrap();
    let mut evb = Vec::new();
    mb.arena.strikers[b_era].pos = Vec2::new(-140.0, 0.0);
    mb.arena.strikers[b_x].pos = Vec2::new(-45.0, 0.0);
    mb.arena.strikers[b_x].evade_cooldown = 99.0;

    os_core::execute_striker_card_in_lab(&mut mb.arena, b_era, CardId::EraButterfly, MoveTarget::None, None, 0, &mut evb);
    os_core::execute_striker_card_in_lab(&mut mb.arena, b_era, CardId::EraButterfly, MoveTarget::None, None, 0, &mut evb);
    assert_eq!(mb.arena.strikers[b_era].swarm_stacks, 2);

    // Swarm persists indefinitely without expiring and caps strictly at 5 stacks
    mb.arena.strikers[b_era].pos = Vec2::new(-584.0, 0.0);
    mb.arena.core.pos = Vec2::new(0.0, -320.0);
    mb.arena.core.vel = Vec2::ZERO;
    mb.simulate_seconds_headless(12.0);
    assert_eq!(mb.arena.strikers[b_era].swarm_stacks, 2, "Swarm stacks must persist until cleared");
    mb.arena.strikers[b_era].add_swarm_stacks(4);
    assert_eq!(mb.arena.strikers[b_era].swarm_stacks, 5, "Swarm must cap strictly at 5 stacks");
    os_core::execute_striker_card_in_lab(&mut mb.arena, b_era, CardId::EraButterfly, MoveTarget::None, None, 0, &mut evb);
    assert_eq!(mb.arena.strikers[b_era].swarm_stacks, 5, "Adding Swarm beyond 5 must do nothing");

    // Swarm Release at 5 Swarm sends 6 butterflies sequentially and clears Swarm
    mb.arena.strikers[b_era].pos = Vec2::new(-140.0, 0.0);
    mb.arena.strikers[b_era].vel = Vec2::ZERO;
    mb.arena.strikers[b_x].pos = Vec2::new(110.0, 0.0);
    mb.arena.strikers[b_x].vel = Vec2::ZERO;
    mb.arena.strikers[b_x].evade_cooldown = 99.0;
    let pre_hp = mb.arena.strikers[b_x].stagger;
    os_core::execute_striker_card_in_lab(&mut mb.arena, b_era, CardId::EraSwarmRelease, MoveTarget::None, None, 0, &mut evb);
    assert_eq!(mb.arena.strikers[b_era].swarm_stacks, 0, "Swarm Release must clear Swarm on cast");
    mb.simulate_seconds_headless(0.55);
    assert!(
        mb.arena.strikers[b_x].stagger < pre_hp - 150.0,
        "Swarm Release (1+2=3 butterflies) must land sequential damage hits (pre={:.1}, post={:.1})",
        pre_hp,
        mb.arena.strikers[b_x].stagger
    );

    // Swarm Flight extends duration per Swarm stack, allows casting while airborne & adds +1 Swarm on landing
    mb.arena.strikers[b_era].add_swarm_stacks(2);
    os_core::execute_striker_card_in_lab(&mut mb.arena, b_era, CardId::EraSwarmFlight, MoveTarget::None, None, 0, &mut evb);
    assert!(mb.arena.strikers[b_era].is_untargetable() && mb.arena.strikers[b_era].airborne_height() > 40.0);
    assert!(mb.arena.strikers[b_era].swarm_flight_timer > 2.3, "Swarm Flight duration must scale with Swarm stacks");
    // Cast Swarm Destruction while still airborne in Swarm Flight!
    let base_dest_dmg = mb.arena.strikers[b_x].stagger;
    mb.arena.strikers[b_x].pos = Vec2::new(60.0, 0.0);
    os_core::execute_striker_card_in_lab(
        &mut mb.arena,
        b_era,
        CardId::EraSwarmDestruction,
        MoveTarget::Striker { team: TeamSide::Opponent, slot: RoleSlot::Striker },
        None,
        0,
        &mut evb,
    );
    assert_eq!(mb.arena.strikers[b_era].swarm_stacks, 0, "Swarm Destruction must consume Swarm");
    assert!(mb.arena.projectiles.last().unwrap().radius > 80.0, "Swarm Destruction radius must scale with Swarm stacks");
    mb.simulate_seconds_headless(2.7);
    assert!(mb.arena.strikers[b_x].stagger < base_dest_dmg - 150.0, "Swarm Destruction cast during flight must hit enemy");
    assert!(!mb.arena.strikers[b_era].is_untargetable(), "Swarm Flight must end after duration");
    assert_eq!(mb.arena.strikers[b_era].swarm_stacks, 1, "Landing from Swarm Flight must grant +1 Swarm");
}

#[test]
fn era_all_three_archetypes_cast_cleanly_in_live_simulation() {
    use os_core::build_archetype_preset_deck;

    let _db_guard = DB_TEST_LOCK.read().unwrap_or_else(|e| e.into_inner());

    for arch_idx in 0..3 {
        let deck = build_archetype_preset_deck(StrikerId::Era, arch_idx);
        let p_decks = [Some(deck), None, None];
        let mut m = MatchState::new_seeded_with_decks(
            [StrikerId::Era, StrikerId::Estelle, StrikerId::Juliette],
            [StrikerId::Dubu, StrikerId::Kai, StrikerId::X],
            &p_decks,
            7100 + arch_idx as u64 * 23,
            MatchConfig::default(),
        );
        m.replace_striker_deck(TeamSide::Player, RoleSlot::Goalie, &p_decks[0].clone().unwrap());
        m.commit_huddle_and_kickoff();
        for _ in 0..1800 {
            if matches!(m.phase, MatchPhase::CoachHuddle) {
                m.commit_huddle_and_kickoff();
            }
            m.step_real_time(1.0 / 60.0);
        }
        let cards_played = m.arena.striker(TeamSide::Player, RoleSlot::Goalie).contribution.cards_played;
        assert!(
            cards_played >= 5,
            "Era archetype {} must actively cast moves in live play (played={})",
            arch_idx,
            cards_played
        );
    }
}
