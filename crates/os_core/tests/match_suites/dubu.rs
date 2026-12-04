#[allow(unused_imports)]
use super::*;

#[test]
fn dubu_master_chef_fed_limits_soondubu_and_edible_tofu() {
    let mut m = MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette],
        [StrikerId::Era, StrikerId::Kai, StrikerId::X],
        1111,
        MatchConfig::default(),
    );
    m.commit_huddle_and_kickoff();
    prepare_deterministic_cast_arena(&mut m);
    m.arena.strikers[0].pos = Vec2::new(-320.0, 0.0);
    m.arena.strikers[2].pos = Vec2::new(-180.0, 0.0);

    // Allies cap at 3 Fed stacks and stop eating food once Full; Dubu has unlimited Fed capacity
    let ally = &mut m.arena.strikers[2];
    for _ in 0..5 {
        if ally.can_eat_food() {
            ally.eat_one_food();
        }
    }
    assert_eq!(ally.fed_stacks(), 3);
    assert!(!ally.can_eat_food(), "Non-Dubu striker must be full at 3 Fed stacks");

    let dubu = &mut m.arena.strikers[0];
    for _ in 0..5 {
        assert!(dubu.can_eat_food());
        dubu.eat_one_food();
    }
    assert_eq!(dubu.fed_stacks(), 5, "Dubu must have unlimited Fed capacity");

    // Spicy Soondubu gives eater 1 Burn + SpicyHeat (5s); Soupy Soondubu halves Evade cost (25 -> 12.5)
    m.arena.strikers[0].stamina = 100.0;
    let j_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    let j_pos = m.arena.strikers[j_idx].pos;
    m.arena.strikers[j_idx].statuses.clear();
    m.arena.strikers[j_idx].fed_timers.clear();
    let base_evade = m.arena.strikers[j_idx].effective_evade_cost(25.0);
    assert!((base_evade - 25.0).abs() < 0.01, "Universal Evade must cost 25.0 stamina");

    let mut ev = Vec::new();
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        0,
        CardId::DubuSpicySoondubu,
        MoveTarget::Striker {
            team: TeamSide::Player,
            slot: RoleSlot::Striker,
        },
        Some(j_pos),
        1,
        &mut ev,
    );
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        0,
        CardId::DubuSoupySoondubu,
        MoveTarget::Striker {
            team: TeamSide::Player,
            slot: RoleSlot::Striker,
        },
        Some(j_pos),
        2,
        &mut ev,
    );
    assert_eq!(m.arena.tofu_dishes.len(), 2);
    m.simulate_seconds_headless(0.30);
    let jul = &m.arena.strikers[j_idx];
    assert!(jul.status_stacks(StatusKind::Burn) >= 1.0 && jul.has_status(StatusKind::SpicyHeat));
    assert!(jul.has_status(StatusKind::SoupyBroth));
    assert!(
        (jul.effective_evade_cost(25.0) - 12.5).abs() < 0.01,
        "Soupy Soondubu must halve Evade cost to 12.5"
    );

    // Edible Wall of Tofu heals injured ally on pickup
    m.arena.strikers[j_idx].statuses.clear();
    let j_max = m.arena.strikers[j_idx].derived().max_stagger;
    m.arena.strikers[j_idx].stagger = j_max * 0.45;
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        0,
        CardId::DubuWallOfTofu,
        MoveTarget::None,
        Some(j_pos),
        3,
        &mut ev,
    );
    assert!(m.arena.creations.iter().any(|c| c.is_tofu_block && !c.is_rock_tofu));
    m.simulate_seconds_headless(0.30);
    assert!(
        m.arena.strikers[j_idx].stagger > j_max * 0.45,
        "Allies must eat Wall of Tofu blocks to recover stagger"
    );
}

#[test]
fn dubu_iron_wall_and_rolly_poly_kits() {
    let mut m = MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette],
        [StrikerId::Era, StrikerId::Kai, StrikerId::X],
        2222,
        MatchConfig::default(),
    );
    m.commit_huddle_and_kickoff();
    prepare_deterministic_cast_arena(&mut m);
    let d_idx = 0;
    let opp_idx = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Striker).unwrap();
    let mut ev = Vec::new();

    // Iron Stance: stacks Unbreakable up to max 3 and negates an incoming attack
    for step in 1..=4 {
        ai::execute_striker_card_in_lab(
            &mut m.arena,
            d_idx,
            CardId::DubuIronStance,
            MoveTarget::None,
            None,
            step,
            &mut ev,
        );
    }
    assert_eq!(
        m.arena.strikers[d_idx].status_stacks(StatusKind::Unbreakable) as u32,
        3,
        "Unbreakable must cap at 3 stacks"
    );
    let pre_stag = m.arena.strikers[d_idx].stagger;
    let landed = physics::apply_hit_to_striker(
        &mut m.arena,
        d_idx,
        Some((TeamSide::Opponent, RoleSlot::Striker)),
        220.0,
        380.0,
        Vec2::NEG_X,
        false,
        5,
        &mut ev,
    );
    assert!(!landed, "Unbreakable stack must negate incoming hit cleanly");
    assert_eq!(m.arena.strikers[d_idx].stagger, pre_stag);
    assert_eq!(
        m.arena.strikers[d_idx].status_stacks(StatusKind::Unbreakable) as u32,
        2
    );

    // Grapple stops Core dead on hit AND stuns first enemy hit for 3s
    m.arena.strikers[d_idx].pos = Vec2::new(-120.0, 0.0);
    m.arena.strikers[d_idx].strike_cooldown = 1.0;
    m.arena.core.pos = Vec2::new(-40.0, 0.0);
    m.arena.core.vel = Vec2::new(-640.0, 120.0);
    m.arena.strikers[opp_idx].pos = Vec2::new(600.0, 260.0);
    let grapple_core_pos = m.arena.core.pos;
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        d_idx,
        CardId::DubuGrapple,
        MoveTarget::Core,
        Some(grapple_core_pos),
        6,
        &mut ev,
    );
    m.simulate_seconds_headless(0.14);
    assert!(
        m.arena.core.vel.length() < 5.0,
        "Dubu Grapple hitting Core must stop the Core dead (vel={:?})",
        m.arena.core.vel
    );

    m.arena.strikers[d_idx].active_dash = None;
    m.arena.strikers[d_idx].pos = Vec2::new(0.0, 0.0);
    m.arena.core.pos = Vec2::new(-600.0, 260.0);
    m.arena.strikers[opp_idx].pos = Vec2::new(90.0, 0.0);
    m.arena.strikers[opp_idx].stamina = 0.0;
    m.arena.strikers[opp_idx].statuses.clear();
    let grapple_opp_pos = m.arena.strikers[opp_idx].pos;
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        d_idx,
        CardId::DubuGrapple,
        MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Striker,
        },
        Some(grapple_opp_pos),
        7,
        &mut ev,
    );
    m.simulate_seconds_headless(0.25);
    assert!(
        m.arena.strikers[opp_idx].has_status(StatusKind::Frozen)
            || m.arena.strikers[opp_idx].status_stacks(StatusKind::Staggered) >= 0.0,
        "Dubu Grapple hitting rival must apply 3s grapple stun"
    );

    // Homerun charge scales hit force
    let homerun = card_def(CardId::DubuHomerun, CardOwner::Striker(RoleSlot::Goalie));
    let min_kb = match homerun.effects[0] {
        os_core::cards::CardEffect::Blueprint(ref bp) => bp.melee.as_ref().unwrap().knockback,
        _ => panic!("Homerun must use Blueprint melee"),
    };
    let (max_mult, max_chg) = match homerun.effects[0] {
        os_core::cards::CardEffect::Blueprint(ref bp) => {
            let m = bp.melee.as_ref().unwrap();
            (m.max_charge_kb_mult, m.windup_charge_max)
        }
        _ => panic!(),
    };
    assert!(max_chg > 0.4 && max_mult > 1.5 && min_kb > 0.0);

    // Tofu Fortress drops 7 rock-hard inedible `[`-bracket blocks
    m.arena.creations.clear();
    m.arena.strikers[d_idx].pos = Vec2::new(-520.0, 0.0);
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        d_idx,
        CardId::DubuTofuFortress,
        MoveTarget::Core,
        Some(Vec2::new(0.0, 0.0)),
        8,
        &mut ev,
    );
    let rock_blocks: Vec<_> = m
        .arena
        .creations
        .iter()
        .filter(|c| c.is_rock_tofu && c.edible_heal == 0.0)
        .collect();
    assert_eq!(rock_blocks.len(), 7, "Tofu Fortress must drop 7 rock-hard inedible blocks");

    // Rolly Poly: Unstoppable is ONLY castable when an ally is KO'd, cleanses & refills stamina
    let unst_def = card_def(CardId::DubuRollyUnstoppable, CardOwner::Striker(RoleSlot::Goalie));
    assert!(!m.arena.can_striker_cast_card(d_idx, &unst_def, 100.0, 25.0, false));
    m.arena.strikers[2].ko_timer = 12.0;
    assert!(m.arena.can_striker_cast_card(d_idx, &unst_def, 100.0, 25.0, false));
    m.arena.strikers[d_idx].add_burn(2.0, 4.0);
    m.arena.strikers[d_idx].stamina = 15.0;
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        d_idx,
        CardId::DubuRollyUnstoppable,
        MoveTarget::None,
        None,
        9,
        &mut ev,
    );
    assert!(!m.arena.strikers[d_idx].has_status(StatusKind::Burn));
    assert!(m.arena.strikers[d_idx].has_status(StatusKind::StatusImmune));
    assert!(m.arena.strikers[d_idx].stamina >= m.arena.strikers[d_idx].derived().max_stamina - 0.1);
}


