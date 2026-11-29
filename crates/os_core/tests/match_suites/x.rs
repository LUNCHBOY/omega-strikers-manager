#[allow(unused_imports)]
use super::*;

#[test]
fn x_berserker_lifesteal_slayer_ko_snowball_and_nemesis_paths() {
    let mut m = MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Era, StrikerId::X],
        [StrikerId::Juliette, StrikerId::Kai, StrikerId::Estelle],
        999,
        MatchConfig::default(),
    );
    let x_max = m
        .arena
        .striker(TeamSide::Player, RoleSlot::Striker)
        .derived()
        .max_stagger;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(0.0, 0.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).stagger = x_max * 0.40;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).stamina = 100.0;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(68.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield).pos =
        Vec2::new(ARENA_HALF_W - 14.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield).stagger = 60.0;
    prepare_deterministic_cast_arena(&mut m);

    let rival_striker = MoveTarget::Striker {
        team: TeamSide::Opponent,
        slot: RoleSlot::Striker,
    };
    let rival_mid = MoveTarget::Striker {
        team: TeamSide::Opponent,
        slot: RoleSlot::Midfield,
    };

    m.arena
        .striker_mut(TeamSide::Player, RoleSlot::Striker)
        .armed_cards = vec![
        ArmedCard {
            card_id: CardId::XSiphonSlam,
            target: rival_striker,
        },
        ArmedCard {
            card_id: CardId::XCallOut,
            target: rival_mid,
        },
    ];
    m.simulate_seconds_headless(1.8);

    assert!(
        m.arena.striker(TeamSide::Player, RoleSlot::Striker).stagger > x_max * 0.40,
        "XSiphonSlam must lifesteal Stagger when X is at low health"
    );
    assert!(
        m.arena
            .striker(TeamSide::Opponent, RoleSlot::Midfield)
            .has_status(StatusKind::NemesisMarked),
        "XCallOut must apply NemesisMarked onto target rival"
    );

    // Slayer KO snowball + reset on self KO
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos =
        Vec2::new(ARENA_HALF_W - 85.0, 0.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).stamina = 100.0;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield).pos =
        Vec2::new(ARENA_HALF_W - 12.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield).stagger = 10.0;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield).stamina = 0.0;
    m.arena
        .striker_mut(TeamSide::Player, RoleSlot::Striker)
        .armed_cards = vec![ArmedCard {
        card_id: CardId::XTrophyCheck,
        target: rival_mid,
    }];
    m.simulate_seconds_headless(1.8);

    assert!(
        m.arena
            .striker(TeamSide::Player, RoleSlot::Striker)
            .slayer_stacks
            >= 1,
        "Knocking out an enemy must increment X's slayer_stacks"
    );

    let x_idx = m
        .arena
        .striker_index(TeamSide::Player, RoleSlot::Striker)
        .unwrap();
    let mut ev = Vec::new();
    m.arena.strikers[x_idx].energy = 0.0;
    m.arena.strikers[x_idx].statuses.clear();
    m.arena.strikers[x_idx].pos = Vec2::new(-ARENA_HALF_W + 4.0, 0.0);
    m.arena.strikers[x_idx].knockback_vel = Vec2::new(-1800.0, 0.0);
    physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.1, 1.8, 3, &mut ev);
    assert_eq!(
        m.arena.striker(TeamSide::Player, RoleSlot::Striker).slayer_stacks,
        0,
        "X getting KO'd must reset slayer_stacks to 0"
    );
}

