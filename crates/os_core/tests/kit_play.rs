//! Resolve real casts in a quiet arena. Keep the ball and other bodies out of
//! the strike lane unless a test explicitly puts them there.
use glam::Vec2;
use os_core::{ai, ArenaState, AwakeningId, CardId::*, CardOwner, MarkedTargetId,
    MoveTarget, RoleSlot::*, StatusKind, StrikerId::*, TeamSide::*, *};

fn court(id: StrikerId) -> ArenaState {
    let mut a = ArenaState::new([Dubu, id, Juliette], [Era, Kai, X]);
    a.core.pos = Vec2::new(220.0, 275.0);
    a.striker_mut(Player, Midfield).pos = Vec2::ZERO;
    a.striker_mut(Opponent, Midfield).pos = Vec2::new(225.0, 0.0);
    a.striker_mut(Opponent, Midfield).evade_cooldown = 3.0;
    a
}

fn cast(a: &mut ArenaState, id: CardId) {
    let i = a.striker_index(Player, Midfield).unwrap();
    let target = MoveTarget::Striker { team: Opponent, slot: Midfield };
    let pos = a.striker(Opponent, Midfield).pos;
    execute_striker_card_in_lab(a, i, id, target, Some(pos), 1, &mut vec![]);
}

#[test]
fn juno_fan_and_aimi_stream_occupy_space_and_time_differently() {
    let mut a = court(Juno);
    cast(&mut a, JunoFamilyPicnic);
    assert_eq!(a.projectiles.len(), 3);
    assert!(a.projectiles.iter().all(|p| p.slow_on_hit));
    assert!(a.projectiles[0].vel.y < 0.0 && a.projectiles[2].vel.y > 0.0);

    let mut a = court(AiMi);
    cast(&mut a, AiMiAutoRepeat);
    assert_eq!(a.projectiles.len(), 1);
    let shots = &a.striker(Player, Midfield).pending_burst_shots;
    assert_eq!(shots.len(), 4);
    assert!(shots.windows(2).all(|w| w[0].delay < w[1].delay));
}

#[test]
fn atlas_support_triggers_both_ally_awakenings() {
    let mut a = court(Atlas);
    let i = a.striker_index(Player, Midfield).unwrap();
    a.strikers[i].awakenings = vec![AwakeningId::CaptainPresence, AwakeningId::FaeBlessing];
    let before = a.striker(Player, Striker).guard;
    execute_striker_card_in_lab(&mut a, i, AtlasCelestialCover,
        MoveTarget::Striker { team: Player, slot: Striker }, None, 1, &mut vec![]);
    let ally = a.striker(Player, Striker);
    let shield = ally.statuses.iter().find(|s| s.kind == StatusKind::Shielded).unwrap();
    assert!((shield.remaining - 5.4).abs() < 0.001);
    assert!((ally.guard - before - 55.0).abs() < 0.001);
    assert!(a.strikers[i].guard >= 155.0);
}

#[test]
fn drekar_splits_a_marked_volley_while_rune_echoes_one_mark() {
    for id in [Drekar, Rune] {
        let mut a = court(id);
        a.core.mark_for_team(Player, 4.0);
        a.striker_mut(Opponent, Midfield).add_status(StatusKind::Marked, 4.0, 1.0);
        if id == Drekar {
            cast(&mut a, DrekarPackHunt);
            assert_eq!(a.projectiles.len(), 2);
            assert!(a.projectiles.iter().any(|p| p.assigned_mark_target == Some(MarkedTargetId::Core)));
        } else {
            cast(&mut a, RuneShadowChorus);
            assert_eq!(a.projectiles.len(), 1);
            let echoes = &a.striker(Player, Midfield).pending_burst_shots;
            assert_eq!(echoes.len(), 2);
            assert!(echoes.iter().all(|p| p.assigned_mark_target == Some(MarkedTargetId::EnemyStriker(Midfield))));
        }
    }
}

#[test]
fn luna_fires_during_takeoff_and_zentaro_chains_melee_swings() {
    let mut a = court(Luna);
    cast(&mut a, LunaBlastOff);
    let leap = a.striker(Player, Midfield).active_leap.as_ref().unwrap();
    assert!(leap.end_pos.x > 100.0);
    assert_eq!(a.projectiles.len(), 1);
    assert!(a.projectiles[0].vel.x * leap.duration > leap.end_pos.x);

    let mut a = court(Zentaro);
    cast(&mut a, ZentaroThousandPetals);
    assert_eq!(a.striker(Player, Midfield).pending_melee_swings.len(), 3);
}

#[test]
fn asher_holds_guard_until_contested_and_does_not_refresh_it_early() {
    let mut a = court(Asher);
    let i = a.striker_index(Player, Midfield).unwrap();
    let guard = card_def(AsherHoldFast, CardOwner::Striker(Midfield));
    assert!(ai::choose_best_card_target_for_striker(&a, i, &guard).is_some());
    execute_striker_card_in_lab(&mut a, i, guard.id, MoveTarget::None, None, 1, &mut vec![]);
    assert!(a.strikers[i].has_status(StatusKind::Shielded));
    assert!(ai::choose_best_card_target_for_striker(&a, i, &guard).is_none());
}

#[test]
fn rasmus_hook_sets_up_a_follow_up_at_close_range() {
    let mut a = court(Rasmus);
    cast(&mut a, RasmusReelIn);
    let victim = a.striker(Opponent, Midfield);
    assert!(victim.pos.x > 0.0 && victim.pos.x < 110.0);
    assert!(victim.hitstun_timer > 0.0);
}

#[test]
fn finii_marks_before_seeking_then_follows_up_on_the_core() {
    let mut a = court(Finii);
    let i = a.striker_index(Player, Midfield).unwrap();
    let owner = CardOwner::Striker(Midfield);
    a.strikers[i].personal_deck.hand = vec![
        CardInstance::new(401, FiniiBadLuck, owner),
        CardInstance::new(402, FiniiLoadedDice, owner),
    ];
    a.core.pos = Vec2::new(112.0, 0.0);
    for slot in RoleSlot::ALL {
        a.striker_mut(Opponent, slot).ko_timer = 5.0;
    }
    let scores = |a: &ArenaState| [FiniiBadLuck, FiniiLoadedDice].map(|id| {
        let (target, score) = ai::choose_best_card_target_for_striker(a, i, &card_def(id, owner)).unwrap();
        assert_eq!(target, MoveTarget::Core);
        score
    });
    let [mark, seek] = scores(&a);
    assert!(mark > seek);
    a.core.mark_for_team(Player, 3.0);
    let [mark, seek] = scores(&a);
    assert!(mark < seek);
    execute_striker_card_in_lab(&mut a, i, FiniiLoadedDice, MoveTarget::Core, None, 1, &mut vec![]);
    assert_eq!(a.projectiles[0].assigned_mark_target, Some(MarkedTargetId::Core));
    let delayed = &a.strikers[i].pending_burst_shots;
    assert_eq!(delayed.len(), 1);
    assert_eq!(delayed[0].assigned_mark_target, Some(MarkedTargetId::Core));
}

#[test]
fn kazan_switches_from_hook_to_close_umbrella_thrust() {
    let mut a = court(Kazan);
    let i = a.striker_index(Player, Midfield).unwrap();
    a.core.pos = Vec2::new(560.0, 260.0);
    a.striker_mut(Opponent, Goalie).ko_timer = 5.0;
    a.striker_mut(Opponent, Striker).ko_timer = 5.0;
    let hook = card_def(KazanHookHandle, CardOwner::Striker(Midfield));
    assert!(ai::choose_best_card_target_for_striker(&a, i, &hook).is_some());
    cast(&mut a, KazanHookHandle);
    let victim = a.striker(Opponent, Midfield);
    assert!(victim.pos.x < 145.0 && victim.hitstun_timer > 0.0);
    assert!(ai::choose_best_card_target_for_striker(&a, i, &hook).is_none());
    let before = victim.stagger;
    cast(&mut a, KazanCloudburst);
    assert!(a.striker(Opponent, Midfield).stagger < before);
}

#[test]
fn mako_marching_band_hastes_living_teammates_and_guards_the_drummer() {
    let mut a = court(Mako);
    let i = a.striker_index(Player, Midfield).unwrap();
    a.striker_mut(Player, Goalie).ko_timer = 7.0;
    let before = a.strikers[i].guard;
    cast(&mut a, MakoMarchingBand);
    assert!(a.strikers[i].has_status(StatusKind::Haste));
    assert!((a.strikers[i].guard - before - 66.0).abs() < 0.01);
    assert!(a.striker(Player, Striker).has_status(StatusKind::Haste));
    assert!(!a.striker(Player, Goalie).has_status(StatusKind::Haste));
    assert!(!a.striker(Opponent, Midfield).has_status(StatusKind::Haste));
}

#[test]
fn nao_shields_a_threatened_ally_without_refreshing_the_same_shield() {
    let mut a = court(Nao);
    let i = a.striker_index(Player, Midfield).unwrap();
    let aid = card_def(NaoFirstAid, CardOwner::Striker(Midfield));
    let target = MoveTarget::Striker { team: Player, slot: Striker };
    a.striker_mut(Player, Striker).pos = Vec2::new(120.0, 80.0);
    a.striker_mut(Player, Striker).stagger = 180.0;
    assert_eq!(ai::choose_best_card_target_for_striker(&a, i, &aid).unwrap().0, target);
    execute_striker_card_in_lab(&mut a, i, aid.id, target, None, 1, &mut vec![]);
    assert!(a.striker(Player, Striker).has_status(StatusKind::Shielded));
    assert!(!a.strikers[i].has_status(StatusKind::Shielded));
    assert_ne!(ai::choose_best_card_target_for_striker(&a, i, &aid).unwrap().0, target);
}

#[test]
fn octavia_flow_state_draws_a_card_and_bass_drop_queues_four_follow_ups() {
    let mut a = court(Octavia);
    let i = a.striker_index(Player, Midfield).unwrap();
    let deck = &mut a.strikers[i].personal_deck;
    deck.hand.clear();
    deck.draw_pile.push(CardInstance::new(501, OctaviaBassDrop, CardOwner::Striker(Midfield)));
    cast(&mut a, OctaviaFlowState);
    assert_eq!(a.strikers[i].personal_deck.hand.len(), 1);
    assert!(a.strikers[i].has_status(StatusKind::Haste));
    cast(&mut a, OctaviaBassDrop);
    let pulses = &a.strikers[i].pending_melee_swings;
    assert_eq!(pulses.len(), 4);
    assert!(pulses.iter().all(|p| p.is_radial));
    assert!(pulses.windows(2).all(|p| p[0].delay < p[1].delay));
}

#[test]
fn vyce_supernova_cleanses_on_release_and_keeps_overdrive() {
    let mut a = court(Vyce);
    let i = a.striker_index(Player, Midfield).unwrap();
    cast(&mut a, VyceOverdrive);
    a.strikers[i].add_status(StatusKind::Slowed, 4.0, 1.0);
    assert!(a.strikers[i].has_status(StatusKind::Slowed));
    cast(&mut a, VyceSupernova);
    assert!(!a.strikers[i].has_status(StatusKind::Slowed));
    assert!(a.strikers[i].has_status(StatusKind::StatusImmune));
    assert!(a.strikers[i].has_status(StatusKind::Empowered));
    a.strikers[i].add_status(StatusKind::Burn, 3.0, 2.0);
    assert!(!a.strikers[i].has_status(StatusKind::Burn));
}
