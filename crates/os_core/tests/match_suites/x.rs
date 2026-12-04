#[allow(unused_imports)]
use super::*;

#[test]
fn x_berserker_slayer_and_iron_brawler_mechanics_execute_accurately() {
    let _db_guard = DB_TEST_LOCK.read().unwrap_or_else(|e| e.into_inner());

    // 1. Berserker: Furious Punch Blood Rage lifesteal, Bell Ringer outer-edge damage & low-HP KB,
    // Bull Lunge target drag & Blood Rage range, and Blood God 80% max HP drain + full Stam + draw 4.
    let mut m = MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Era, StrikerId::X],
        [StrikerId::Juliette, StrikerId::Kai, StrikerId::Estelle],
        999,
        MatchConfig::default(),
    );
    prepare_deterministic_cast_arena(&mut m);
    let x_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    let x_max = m.arena.strikers[x_idx].derived().max_stagger;
    m.arena.strikers[x_idx].pos = Vec2::new(0.0, 0.0);
    m.arena.strikers[x_idx].stagger = x_max * 0.35;
    m.arena.strikers[x_idx].stamina = 100.0;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(72.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).vel = Vec2::ZERO;

    let rival_striker = MoveTarget::Striker {
        team: TeamSide::Opponent,
        slot: RoleSlot::Striker,
    };
    m.arena.strikers[x_idx].armed_cards = vec![ArmedCard {
        card_id: CardId::XFuriousPunch,
        target: rival_striker,
    }];
    m.simulate_seconds_headless(0.8);
    assert!(
        m.arena.strikers[x_idx].stagger > x_max * 0.35,
        "XFuriousPunch Blood Rage must heal X via scaling lifesteal when damaged"
    );

    // Bell Ringer: edge sweetspot deals more damage than center hit; Blood Rage scales knockback at low HP
    let test_bell = |enemy_dist: f32, x_hp_ratio: f32| -> (f32, f32) {
        let mut mb = MatchState::new_seeded(
            [StrikerId::Dubu, StrikerId::Era, StrikerId::X],
            [StrikerId::Juliette, StrikerId::Kai, StrikerId::Estelle],
            999,
            MatchConfig::default(),
        );
        prepare_deterministic_cast_arena(&mut mb);
        let xi = mb.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
        let ei = mb.arena.striker_index(TeamSide::Opponent, RoleSlot::Striker).unwrap();
        let max_s = mb.arena.strikers[xi].derived().max_stagger;
        mb.arena.strikers[xi].pos = Vec2::new(0.0, 0.0);
        mb.arena.strikers[xi].stagger = max_s * x_hp_ratio;
        mb.arena.strikers[ei].pos = Vec2::new(enemy_dist, 0.0);
        mb.arena.strikers[ei].vel = Vec2::ZERO;
        mb.arena.strikers[ei].evade_cooldown = 99.0;
        let before_e = mb.arena.strikers[ei].stagger;
        let mut ev = Vec::new();
        os_core::execute_striker_card_in_lab(&mut mb.arena, xi, CardId::BellRinger, rival_striker, None, 0, &mut ev);
        (before_e - mb.arena.strikers[ei].stagger, mb.arena.strikers[ei].knockback_vel.length())
    };
    let (dmg_center_full, kb_edge_full) = (test_bell(30.0, 1.0).0, test_bell(120.0, 1.0).1);
    let (dmg_edge_full, kb_edge_low) = (test_bell(120.0, 1.0).0, test_bell(120.0, 0.20).1);
    assert!(
        dmg_edge_full > dmg_center_full + 40.0,
        "Bell Ringer outer edge ({:.1}) must deal substantially more damage than center ({:.1})",
        dmg_edge_full,
        dmg_center_full
    );
    assert!(
        kb_edge_low > kb_edge_full * 1.35,
        "Bell Ringer Blood Rage knockback at 20% HP ({:.1}) must beat full-HP knockback ({:.1})",
        kb_edge_low,
        kb_edge_full
    );

    // Bull Lunge: drags hit target forward & travels further at low HP
    let run_lunge = |hp_ratio: f32| -> (Vec2, Vec2) {
        let mut ml = MatchState::new_seeded(
            [StrikerId::Dubu, StrikerId::Era, StrikerId::X],
            [StrikerId::Juliette, StrikerId::Kai, StrikerId::Estelle],
            999,
            MatchConfig::default(),
        );
        prepare_deterministic_cast_arena(&mut ml);
        let xi = ml.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
        let ei = ml.arena.striker_index(TeamSide::Opponent, RoleSlot::Striker).unwrap();
        let max_s = ml.arena.strikers[xi].derived().max_stagger;
        ml.arena.strikers[xi].pos = Vec2::new(-100.0, 0.0);
        ml.arena.strikers[xi].stagger = max_s * hp_ratio;
        ml.arena.strikers[ei].pos = Vec2::new(-10.0, 0.0);
        ml.arena.strikers[ei].vel = Vec2::ZERO;
        ml.arena.strikers[ei].evade_cooldown = 99.0;
        let mut ev = Vec::new();
        os_core::execute_striker_card_in_lab(&mut ml.arena, xi, CardId::XBullLunge, rival_striker, None, 0, &mut ev);
        ml.simulate_seconds_headless(0.5);
        (ml.arena.strikers[xi].pos, ml.arena.strikers[ei].pos)
    };
    let (x_pos_full, e_pos_full) = run_lunge(1.0);
    let (x_pos_low, _) = run_lunge(0.15);
    assert!(
        e_pos_full.x > x_pos_full.x - 10.0 && e_pos_full.x > 60.0,
        "Bull Lunge must drag enemy forward with X (x={:?}, e={:?})",
        x_pos_full,
        e_pos_full
    );
    assert!(
        x_pos_low.x > x_pos_full.x + 60.0,
        "Bull Lunge Blood Rage must add dash range at low HP (low={:.1}, full={:.1})",
        x_pos_low.x,
        x_pos_full.x
    );

    // Blood God: drains 80% max HP (clamped to 1 HP), refills stamina to full, and draws 4 cards
    let mut mbg = MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Era, StrikerId::X],
        [StrikerId::Juliette, StrikerId::Kai, StrikerId::Estelle],
        999,
        MatchConfig::default(),
    );
    prepare_deterministic_cast_arena(&mut mbg);
    seed_personal_draw_pile(&mut mbg, TeamSide::Player, RoleSlot::Striker, 6);
    let xi_bg = mbg.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    let max_stag = mbg.arena.strikers[xi_bg].derived().max_stagger;
    let max_stam = mbg.arena.strikers[xi_bg].derived().max_stamina;
    mbg.arena.strikers[xi_bg].stagger = max_stag;
    mbg.arena.strikers[xi_bg].stamina = 35.0;
    mbg.arena.strikers[xi_bg].personal_deck.hand.clear();
    let mut ev_bg = Vec::new();
    os_core::execute_striker_card_in_lab(&mut mbg.arena, xi_bg, CardId::XBloodGod, MoveTarget::None, None, 0, &mut ev_bg);
    assert!(
        (mbg.arena.strikers[xi_bg].stagger - max_stag * 0.20).abs() < 2.0,
        "Blood God from full HP must drain 80% max HP to 20%"
    );
    assert_eq!(mbg.arena.strikers[xi_bg].stamina, max_stam, "Blood God must refill stamina to full");
    assert_eq!(mbg.arena.strikers[xi_bg].personal_deck.hand.len(), 4, "Blood God must draw 4 cards");

    // Blood God clamp to 1 HP when starting below 80% HP
    mbg.arena.strikers[xi_bg].stagger = 200.0;
    os_core::execute_striker_card_in_lab(&mut mbg.arena, xi_bg, CardId::XBloodGod, MoveTarget::None, None, 0, &mut ev_bg);
    assert!(
        (mbg.arena.strikers[xi_bg].stagger - 1.0).abs() < 0.05,
        "Blood God when <80% HP must clamp to 1.0 HP instead of self-staggering (got {:.2})",
        mbg.arena.strikers[xi_bg].stagger
    );

    // 2. Slayer: Chain Whip twin offset swings + Headhunter KO range, Deathringer cast speed,
    // Deathcharge speed, Slayer temp stats, and KO reset
    let mut msl = MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Era, StrikerId::X],
        [StrikerId::Juliette, StrikerId::Kai, StrikerId::Estelle],
        999,
        MatchConfig::default(),
    );
    prepare_deterministic_cast_arena(&mut msl);
    let xsi = msl.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    let dr_def = card_def(CardId::XDeathringer, CardOwner::Striker(RoleSlot::Striker));
    msl.arena.strikers[xsi].slayer_stacks = 0;
    let w_0 = ai::windup::card_windup_tier_and_secs_for_striker(&msl.arena.strikers[xsi], &dr_def).1;
    let base_pow_no_buff = msl.arena.strikers[xsi].effective_stats().power;
    msl.arena.strikers[xsi].slayer_stacks = 3;
    let w_3 = ai::windup::card_windup_tier_and_secs_for_striker(&msl.arena.strikers[xsi], &dr_def).1;
    assert!(
        w_3 < w_0 * 0.60,
        "Deathringer cast windup must speed up with KOs (0KO={:.3}s, 3KO={:.3}s)",
        w_0,
        w_3
    );
    assert_eq!(
        msl.arena.strikers[xsi].effective_stats().power,
        base_pow_no_buff,
        "Slayer KO stacks must not grant passive stat inflation without casting Slayer"
    );

    let mut ev_sl = Vec::new();
    os_core::execute_striker_card_in_lab(&mut msl.arena, xsi, CardId::XSlayer, MoveTarget::None, None, 0, &mut ev_sl);
    assert!(
        msl.arena.strikers[xsi].effective_stats().power >= base_pow_no_buff + 35.0,
        "Casting XSlayer at 3 KOs must grant scaled temporary stat boosts"
    );
    assert!(
        msl.arena.strikers[xsi].headhunter_buff_timer >= 14.9,
        "XSlayer buff must last 15s"
    );
    os_core::execute_striker_card_in_lab(&mut msl.arena, xsi, CardId::XDeathcharge, rival_striker, None, 0, &mut ev_sl);
    assert!(
        msl.arena.strikers[xsi].active_dash.as_ref().unwrap().speed >= 840.0 + 3.0 * 165.0 - 1.0,
        "Deathcharge speed must scale with Headhunter KO stacks"
    );

    // Chain Whip at 3 KOs hits far target sequentially twice (2 damage ticks)
    let ei_sl = msl.arena.striker_index(TeamSide::Opponent, RoleSlot::Striker).unwrap();
    msl.arena.strikers[xsi].active_dash = None;
    msl.arena.strikers[xsi].pos = Vec2::new(-100.0, 0.0);
    msl.arena.strikers[ei_sl].pos = Vec2::new(220.0, 0.0); // dist = 320 (only in range with KOs!)
    msl.arena.strikers[ei_sl].vel = Vec2::ZERO;
    msl.arena.strikers[ei_sl].evade_cooldown = 99.0;
    let before_cw = msl.arena.strikers[ei_sl].stagger;
    os_core::execute_striker_card_in_lab(&mut msl.arena, xsi, CardId::XChainWhip, rival_striker, None, 0, &mut ev_sl);
    msl.simulate_seconds_headless(0.35);
    assert!(
        msl.arena.strikers[ei_sl].stagger < before_cw - 140.0,
        "Chain Whip at 3 KOs must extend reach cleanly and land both sequential chain snaps"
    );

    // 3. Iron Brawler: Pull (first target + stops Core dead + 1 Unstoppable),
    // Pound (close sweetspot KB + 1 Unstoppable), Leap (stuns enemies on land), Iron Wall (+3 stacks, +size, +Guard)
    let mut mib = MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Era, StrikerId::X],
        [StrikerId::Juliette, StrikerId::Kai, StrikerId::Estelle],
        999,
        MatchConfig::default(),
    );
    prepare_deterministic_cast_arena(&mut mib);
    let xib = mib.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    let eib = mib.arena.striker_index(TeamSide::Opponent, RoleSlot::Striker).unwrap();
    mib.arena.strikers[xib].pos = Vec2::new(-100.0, 0.0);
    mib.arena.core.pos = Vec2::new(80.0, 0.0);
    mib.arena.core.vel = Vec2::new(-650.0, 0.0);
    mib.arena.strikers[eib].pos = Vec2::new(400.0, 260.0);
    let mut ev_ib = Vec::new();
    os_core::execute_striker_card_in_lab(&mut mib.arena, xib, CardId::XPull, MoveTarget::Core, None, 0, &mut ev_ib);
    assert!(
        mib.arena.core.pos.x < 0.0 && mib.arena.core.vel.length() < 1e-3,
        "Pull hitting the Core must bring it to X and stop it dead (pos={:?}, vel={:?})",
        mib.arena.core.pos,
        mib.arena.core.vel
    );
    assert_eq!(
        mib.arena.strikers[xib].status_stacks(StatusKind::Unbreakable) as u32,
        1,
        "Pull landing a hit must grant 1 Unstoppable (Unbreakable) stack"
    );

    // Pound close sweetspot grants +1 Unbreakable & extra KB
    mib.arena.strikers[eib].pos = Vec2::new(-25.0, 0.0); // dist = 75 <= 118 sweetspot
    mib.arena.strikers[eib].vel = Vec2::ZERO;
    mib.arena.strikers[eib].evade_cooldown = 99.0;
    os_core::execute_striker_card_in_lab(&mut mib.arena, xib, CardId::XPound, rival_striker, None, 0, &mut ev_ib);
    assert_eq!(
        mib.arena.strikers[xib].status_stacks(StatusKind::Unbreakable) as u32,
        2,
        "Pound landing in close sweetspot must grant +1 Unstoppable stack"
    );

    // Leap stuns enemies hit on landing
    mib.arena.strikers[xib].pos = Vec2::new(0.0, 0.0);
    mib.arena.strikers[eib].pos = Vec2::new(160.0, 0.0);
    mib.arena.strikers[eib].vel = Vec2::ZERO;
    mib.arena.strikers[eib].knockback_vel = Vec2::ZERO;
    mib.arena.strikers[eib].hitstun_timer = 0.0;
    os_core::execute_striker_card_in_lab(&mut mib.arena, xib, CardId::XLeap, rival_striker, None, 0, &mut ev_ib);
    mib.simulate_seconds_headless(0.45);
    assert!(
        mib.arena.strikers[eib].hitstun_timer > 0.35,
        "XLeap landing must stun hit enemies"
    );

    // Iron Wall grants 3 Unbreakable stacks, grows X's radius, and grants large Guard
    let base_rad = mib.arena.strikers[xib].derived().radius;
    mib.arena.strikers[xib].guard = 0.0;
    os_core::execute_striker_card_in_lab(&mut mib.arena, xib, CardId::XIronWall, MoveTarget::None, None, 0, &mut ev_ib);
    assert_eq!(mib.arena.strikers[xib].status_stacks(StatusKind::Unbreakable) as u32, 3);
    assert!(mib.arena.strikers[xib].guard >= 220.0);
    assert!(mib.arena.strikers[xib].derived().radius >= base_rad * 1.25);
    assert!(
        mib.arena.strikers[xib].giant_growth_timer >= 14.9,
        "XIronWall giant growth must last 15s"
    );
    assert!(
        mib.arena.strikers[xib]
            .statuses
            .iter()
            .any(|s| s.kind == StatusKind::Unbreakable && s.remaining >= 14.9),
        "XIronWall Unbreakable stacks must last 15s"
    );

    // Knockout resets slayer_stacks to 0
    mib.arena.strikers[xib].slayer_stacks = 3;
    mib.arena.strikers[xib].energy = 0.0;
    mib.arena.strikers[xib].statuses.clear();
    mib.arena.strikers[xib].pos = Vec2::new(-ARENA_HALF_W + 4.0, 0.0);
    mib.arena.strikers[xib].knockback_vel = Vec2::new(-1800.0, 0.0);
    physics::step_physics(&mut mib.arena, 1.0 / 60.0, 0.1, 1.8, 3, &mut ev_ib);
    assert_eq!(mib.arena.strikers[xib].slayer_stacks, 0);
}

#[test]
fn x_all_three_archetypes_cast_cleanly_in_live_simulation() {
    use os_core::build_archetype_preset_deck;

    for (path, label) in [(0usize, "Berserker"), (1, "Slayer"), (2, "Iron Brawler")] {
        let mut counts = std::collections::HashMap::<CardId, u32>::new();
        for mi in 0..3 {
            let p_decks: [Option<Vec<_>>; 3] = [
                Some(build_archetype_preset_deck(StrikerId::Dubu, mi % 3)),
                Some(build_archetype_preset_deck(StrikerId::Estelle, (mi + 1) % 3)),
                Some(build_archetype_preset_deck(StrikerId::X, path)),
            ];
            let mut m = MatchState::new_seeded_with_decks(
                [StrikerId::Dubu, StrikerId::Estelle, StrikerId::X],
                [StrikerId::Era, StrikerId::Kai, StrikerId::Juliette],
                &p_decks,
                8200 + (path as u64) * 100 + mi as u64,
                MatchConfig::default(),
            );
            m.replace_striker_deck(
                TeamSide::Opponent,
                RoleSlot::Striker,
                &build_archetype_preset_deck(StrikerId::Juliette, mi % 3),
            );
            let mut ev_cursor = 0usize;
            for _ in 0..7 {
                if matches!(m.phase, MatchPhase::MatchOver { .. }) {
                    break;
                }
                if matches!(m.phase, MatchPhase::CoachHuddle) {
                    m.commit_huddle_and_kickoff();
                }
                m.simulate_point_headless();
                for ev in &m.events[ev_cursor..] {
                    if let EventTag::AbilityCast(cid) = ev.tag {
                        if os_core::archetype_cards_for_path(StrikerId::X, path).contains(&cid) {
                            *counts.entry(cid).or_default() += 1;
                        }
                    }
                }
                ev_cursor = m.events.len();
            }
        }
        let expected_cards = os_core::archetype_cards_for_path(StrikerId::X, path);
        println!("[X LIVE SIM {}] counts={:?}", label, counts);
        for cid in expected_cards {
            assert!(
                counts.get(&cid).copied().unwrap_or(0) >= 1,
                "X {} path must autonomously cast {:?} at least once across 3 matches (counts={:?})",
                label,
                cid,
                counts
            );
        }
    }
}
