#[allow(unused_imports)]
use super::*;

#[test]
fn dubu_master_chef_iron_wall_and_rolly_paths() {
    let mut m = MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Era, StrikerId::Juliette],
        [StrikerId::Kai, StrikerId::X, StrikerId::Estelle],
        1111,
        MatchConfig::default(),
    );
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Goalie).pos = Vec2::new(-300.0, 150.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Goalie).stamina = 100.0;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Midfield).pos = Vec2::new(-400.0, -220.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(-80.0, -40.0);
    let j_max = m
        .arena
        .striker(TeamSide::Player, RoleSlot::Striker)
        .derived()
        .max_stagger;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).stagger = j_max * 0.50;
    m.arena.core.pos = Vec2::new(-180.0, 150.0);
    m.arena.core.vel = Vec2::ZERO;
    prepare_deterministic_cast_arena(&mut m);

    m.arena
        .striker_mut(TeamSide::Player, RoleSlot::Goalie)
        .armed_cards = vec![
        ArmedCard {
            card_id: CardId::DubuSpicyRamen,
            target: MoveTarget::Striker {
                team: TeamSide::Player,
                slot: RoleSlot::Striker,
            },
        },
        ArmedCard {
            card_id: CardId::DubuFortress,
            target: MoveTarget::None,
        },
        ArmedCard {
            card_id: CardId::DubuQuickRoll,
            target: MoveTarget::Core,
        },
    ];
    m.simulate_seconds_headless(1.8);

    assert!(
        m.arena
            .striker(TeamSide::Player, RoleSlot::Striker)
            .has_status(StatusKind::WildfireAura),
        "Juliette picking up Dubu's Spicy Ramen TofuDish must gain WildfireAura"
    );
    let dubu = m.arena.striker(TeamSide::Player, RoleSlot::Goalie);
    assert!(
        dubu.has_status(StatusKind::Unstoppable) && dubu.guard > 65.0,
        "Dubu Fortress must grant Unstoppable poise and high Guard"
    );
    assert!(
        dubu.status_stacks(StatusKind::RollMomentum) >= 1.0,
        "Dubu Quick Roll must grant RollMomentum"
    );
    let bounce_def = card_def(
        CardId::DubuBounceRoll,
        CardOwner::Striker(RoleSlot::Goalie),
    );
    let discounted = effective_stamina_cost(&m.arena, TeamSide::Player, &bounce_def);
    assert!(
        discounted < bounce_def.stamina_cost,
        "RollMomentum must discount subsequent [Mobility] card Stamina cost"
    );
}

