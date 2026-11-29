#[allow(unused_imports)]
use super::*;

#[test]
fn era_enchanter_kit_hastes_squad_supercharges_ally_and_casts_maelstrom() {
    let mut m = MatchState::new_seeded(
        [StrikerId::Era, StrikerId::Kai, StrikerId::X],
        [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette],
        1337,
        MatchConfig::default(),
    );
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Goalie).pos = Vec2::new(-100.0, 0.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Goalie).stamina = 76.0;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Midfield).pos = Vec2::new(-520.0, 280.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Midfield).strike_cooldown = 3.0;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(-200.0, 240.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).strike_cooldown = 3.0;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield).pos = Vec2::new(520.0, 280.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(560.0, -280.0);
    m.arena.core.pos = Vec2::new(40.0, 0.0);
    m.arena.core.vel = Vec2::ZERO;
    prepare_deterministic_cast_arena(&mut m);

    m.arena
        .striker_mut(TeamSide::Player, RoleSlot::Goalie)
        .armed_cards = vec![
        ArmedCard {
            card_id: CardId::FlutterFly,
            target: MoveTarget::None,
        },
        ArmedCard {
            card_id: CardId::BewitchingBeam,
            target: MoveTarget::Striker {
                team: TeamSide::Player,
                slot: RoleSlot::Striker,
            },
        },
        ArmedCard {
            card_id: CardId::MagicMaelstrom,
            target: MoveTarget::Core,
        },
    ];

    let mut max_core_speed = 0.0_f32;
    let prev_hitstop = m.arena.hitstop_enabled;
    m.arena.hitstop_enabled = false;
    for _ in 0..150 {
        m.step_real_time(1.0 / 60.0);
        max_core_speed = max_core_speed.max(m.arena.core.vel.length());
    }
    m.arena.hitstop_enabled = prev_hitstop;

    let era = m.arena.striker(TeamSide::Player, RoleSlot::Goalie);
    let x = m.arena.striker(TeamSide::Player, RoleSlot::Striker);
    assert!(era.guard > 0.0, "Flutter Fly must grant Era Guard");
    assert!(
        era.has_status(StatusKind::Haste) && x.has_status(StatusKind::Haste),
        "Flutter Fly must Haste the squad"
    );
    assert!(
        x.has_status(StatusKind::Supercharged),
        "Bewitching Beam targeting ally must Supercharge X"
    );
    assert!(
        max_core_speed > 350.0,
        "Magic Maelstrom targeted at Core must launch the Core (max_core_speed={:.1}, core_pos={:?}, core_vel={:?})",
        max_core_speed,
        m.arena.core.pos,
        m.arena.core.vel
    );
}


#[test]
fn era_buffer_swarm_master_and_dark_magicks_paths() {
    let mut m = MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Era, StrikerId::Juliette],
        [StrikerId::Kai, StrikerId::X, StrikerId::Estelle],
        1212,
        MatchConfig::default(),
    );
    m.arena
        .striker_mut(TeamSide::Player, RoleSlot::Midfield)
        .awakenings
        .push(AwakeningId::FaeBlessing);
    m.arena
        .striker_mut(TeamSide::Player, RoleSlot::Midfield)
        .awakenings
        .push(AwakeningId::KaleidoscopeSwarm);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Midfield).pos = Vec2::new(-80.0, 0.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Midfield).stamina = 100.0;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(10.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Goalie).pos = Vec2::new(160.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Goalie).stamina = 60.0;
    prepare_deterministic_cast_arena(&mut m);

    m.arena
        .striker_mut(TeamSide::Player, RoleSlot::Midfield)
        .armed_cards = vec![
        ArmedCard {
            card_id: CardId::EraPixieDust,
            target: MoveTarget::Striker {
                team: TeamSide::Player,
                slot: RoleSlot::Striker,
            },
        },
        ArmedCard {
            card_id: CardId::EraFlutterBolts,
            target: MoveTarget::Core,
        },
        ArmedCard {
            card_id: CardId::EraShrinkHex,
            target: MoveTarget::Striker {
                team: TeamSide::Opponent,
                slot: RoleSlot::Goalie,
            },
        },
    ];
    m.simulate_seconds_headless(1.8);

    let juliette = m.arena.striker(TeamSide::Player, RoleSlot::Striker);
    assert!(
        juliette.has_status(StatusKind::Haste) && juliette.guard >= 55.0,
        "Era PixieDust + FaeBlessing must Haste and Guard Juliette"
    );
    let kai = m.arena.striker(TeamSide::Opponent, RoleSlot::Goalie);
    assert!(
        kai.has_status(StatusKind::Shrunk) && kai.has_status(StatusKind::Hexed),
        "Era ShrinkHex must apply Shrunk and Hexed onto target opponent"
    );
    assert!(
        kai.derived().radius < 26.0,
        "Shrunk enemy must have smaller collision radius"
    );
}

