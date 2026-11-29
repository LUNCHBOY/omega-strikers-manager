#[allow(unused_imports)]
use super::*;

#[test]
fn personal_decks_coach_huddle_and_autonomous_casting() {
    let mut m = default_match();
    assert!(matches!(m.phase, MatchPhase::CoachHuddle));

    // Each Striker carries an independent personal deck (10 Slay-the-Spire multi-copy Signature moves, 4 drawn in hand)
    let jul = m.arena.striker(TeamSide::Player, RoleSlot::Striker);
    let jul_total =
        jul.personal_deck.hand.len() + jul.personal_deck.draw_pile.len() + jul.personal_deck.discard_pile.len();
    assert_eq!(jul_total, 10);
    assert_eq!(jul.personal_deck.hand.len(), 4);
    let sig_count = jul
        .personal_deck
        .hand
        .iter()
        .chain(jul.personal_deck.draw_pile.iter())
        .filter(|c| c.def().origin == CardOrigin::Signature)
        .count();
    let gen_count = jul
        .personal_deck
        .hand
        .iter()
        .chain(jul.personal_deck.draw_pile.iter())
        .filter(|c| c.def().origin == CardOrigin::Generic)
        .count();
    assert_eq!(sig_count, 10);
    assert_eq!(gen_count, 0);

    // Coach deck holds 6 tactical cards, 3 drawn per Coach Huddle
    let coach_total = m.player_coach.deck.hand.len()
        + m.player_coach.deck.draw_pile.len()
        + m.player_coach.deck.discard_pile.len();
    assert_eq!(coach_total, 6);
    assert_eq!(m.player_coach.deck.hand.len(), 3);
    assert_eq!(m.player_coach.manager_plays_used, 0);
    assert_eq!(m.player_coach.manager_play_limit, 1);

    // Per-character Focus Orders can be configured independently in the Huddle
    m.set_focus_order(TeamSide::Player, RoleSlot::Striker, FocusOrder::KoHunt);
    m.set_focus_order(TeamSide::Player, RoleSlot::Midfield, FocusOrder::Combos);
    assert_eq!(
        m.arena.striker(TeamSide::Player, RoleSlot::Striker).focus_order,
        FocusOrder::KoHunt
    );

    m.player_coach.deck.hand = vec![
        CardInstance::new(902, CardId::CoachsOverdrive, CardOwner::Manager),
        CardInstance::new(903, CardId::PowerPlay, CardOwner::Manager),
        CardInstance::new(904, CardId::ExploitOpening, CardOwner::Manager),
    ];

    //Targeted Coach card rejects MoveTarget::None and ally targets
    assert!(m
        .play_coach_card(TeamSide::Player, 904, MoveTarget::None)
        .is_err());

    let dubu_start_stam = m.arena.striker(TeamSide::Player, RoleSlot::Goalie).stamina;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Goalie).stamina = dubu_start_stam - 20.0;

    // Coach queues 1 Tactic in Huddle, enforces 1/point limit, and supports toggle/undo
    assert_eq!(
        m.play_coach_card(TeamSide::Player, 903, MoveTarget::None)
            .unwrap(),
        CardPlayOutcome::Queued
    );
    assert!(m.play_coach_card(TeamSide::Player, 902, MoveTarget::None).is_err());
    assert!(m.unqueue_coach_card(TeamSide::Player));
    assert_eq!(
        m.play_coach_card(TeamSide::Player, 902, MoveTarget::None)
            .unwrap(),
        CardPlayOutcome::Queued
    );

    m.commit_huddle_and_kickoff();
    assert!(matches!(m.phase, MatchPhase::LivePoint { .. }));
    assert_eq!(
        m.arena.point_tactic(TeamSide::Player).map(|t| t.card_id),
        Some(CardId::CoachsOverdrive),
        "Coach's Overdrive must remain active as Player's Whole-Point Gameplan"
    );
    assert_eq!(
        m.arena.striker(TeamSide::Player, RoleSlot::Goalie).personal_deck.hand_limit,
        0,
        "Striker personal decks must have no hand limit (0)"
    );
    assert_eq!(
        m.arena.striker(TeamSide::Player, RoleSlot::Goalie).personal_deck.hand.len(),
        5,
        "Overdrive Tempo must draw +1 extra card at kickoff"
    );

    // Let Strikers autonomously draw and cast from personal decks in real time
    m.simulate_seconds_headless(4.0);
    let total_cards_cast: u32 = m
        .arena
        .strikers
        .iter()
        .map(|s| s.contribution.cards_played)
        .sum();
    assert!(
        total_cards_cast >= 2,
        "Strikers must autonomously pick and cast moves from personal decks in LivePoint (cast {})",
        total_cards_cast
    );
}



#[test]
fn whole_point_coach_tactics_persist_all_point_and_reset_on_kickoff() {
    let mut m = default_match();
    m.player_coach.deck.hand = vec![CardInstance::new(
        910,
        CardId::DefensiveFormation,
        CardOwner::Manager,
    )];
    m.play_coach_card(TeamSide::Player, 910, MoveTarget::None)
        .unwrap();
    m.commit_huddle_and_kickoff();

    assert_eq!(
        m.arena.point_tactic(TeamSide::Player).map(|t| t.card_id),
        Some(CardId::DefensiveFormation)
    );
    assert!(
        m.arena.striker(TeamSide::Player, RoleSlot::Striker).guard >= 120.0,
        "Defensive Formation / Ironclad Box must grant +120 kickoff Guard"
    );

    m.simulate_seconds_headless(4.0);
    if matches!(m.phase, MatchPhase::LivePoint { .. }) {
        assert_eq!(
            m.arena.point_tactic(TeamSide::Player).map(|t| t.card_id),
            Some(CardId::DefensiveFormation),
            "Point tactic must stay active all point until a goal is scored"
        );
    }

    // Check SecondWind stamina discount
    m.arena.set_point_tactic(
        TeamSide::Player,
        Some(os_core::ActivePointTactic {
            card_id: CardId::SecondWind,
            target: MoveTarget::Striker {
                team: TeamSide::Player,
                slot: RoleSlot::Striker,
            },
        }),
    );
    let fiery = card_def(CardId::JulietteFirePunch, CardOwner::Striker(RoleSlot::Striker));
    let discounted = os_core::match_sim::effective_stamina_cost(&m.arena, TeamSide::Player, &fiery);
    assert!(
        discounted < fiery.stamina_cost,
        "SecondWind must apply -20% stamina discount to targeted striker ({} < {})",
        discounted,
        fiery.stamina_cost
    );

    m.arena.reset_for_kickoff();
    assert!(m.arena.point_tactic(TeamSide::Player).is_none());
    assert!(m.arena.point_tactic(TeamSide::Opponent).is_none());
    assert_eq!(
        m.arena.striker(TeamSide::Player, RoleSlot::Striker).personal_deck.hand_limit,
        0
    );
}



#[test]
fn barriers_protect_goal_until_both_broken_then_goal_scores() {
    let mut m = default_match();
    assert!(!m.arena.is_goal_open(TeamSide::Opponent));
    assert_eq!(m.arena.alive_barriers_count(TeamSide::Opponent), 2);

    m.arena.core.pos = Vec2::new(ARENA_HALF_W - 25.0, 0.0);
    m.arena.core.vel = Vec2::new(900.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Goalie).pos = Vec2::new(400.0, 350.0);

    let mut events = Vec::new();
    let scorer = physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.0, 1.8, 1, &mut events);
    assert_eq!(scorer, None);
    assert!(m.arena.core.vel.x < 0.0, "locked goal gate must bounce core back");

    for b_pos in [Vec2::new(615.0, -155.0), Vec2::new(615.0, 155.0)] {
        m.arena.core.pos = b_pos - Vec2::new(50.0, 0.0);
        m.arena.core.vel = Vec2::new(900.0, 0.0);
        for _ in 0..10 {
            physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.0, 1.8, 1, &mut events);
        }
    }

    assert_eq!(m.arena.alive_barriers_count(TeamSide::Opponent), 0);
    assert!(
        !m.arena.is_goal_open(TeamSide::Opponent)
            && m.arena.goal_gate_open_ratio(TeamSide::Opponent) == 0.0,
        "Goal gate must NOT open instantaneously the moment both barriers break"
    );

    // Shooting immediately at center right after final barrier breaks bounces off the still-locked gate
    m.arena.core.pos = Vec2::new(ARENA_HALF_W - 24.0, 0.0);
    m.arena.core.vel = Vec2::new(900.0, 0.0);
    let scorer = physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.0, 1.8, 2, &mut events);
    assert_eq!(scorer, None);
    assert!(
        m.arena.core.vel.x < 0.0,
        "goal gate must stay shut during unlatch delay before sliding open"
    );

    // Advance 45 ticks (0.75s: past 0.35s unlock delay and mid-slide) -> gate partially open, outer corner still blocked
    m.arena.core.pos = Vec2::ZERO;
    m.arena.core.vel = Vec2::ZERO;
    for s in 0..45 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, (s + 1) as f32 / 60.0, 0.0, 3 + s, &mut events);
    }
    let mid_ratio = m.arena.goal_gate_open_ratio(TeamSide::Opponent);
    assert!(
        (0.15..=0.85).contains(&mid_ratio),
        "At 0.75s after barrier break, goal gate must be mid-slide (got ratio={:.3})",
        mid_ratio
    );
    m.arena.core.pos = Vec2::new(ARENA_HALF_W - 24.0, 145.0);
    m.arena.core.vel = Vec2::new(900.0, 0.0);
    let scorer_corner = physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.80, 0.0, 50, &mut events);
    assert_eq!(
        scorer_corner, None,
        "Corner shot must bounce off partially slid top gate leaf"
    );
    assert!(m.arena.core.vel.x < 0.0);

    // Move core away and advance another 45 ticks (0.75s) -> gate finishes sliding open
    m.arena.core.pos = Vec2::ZERO;
    m.arena.core.vel = Vec2::ZERO;
    for s in 0..45 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.82 + s as f32 / 60.0, 0.0, 51 + s, &mut events);
    }
    assert!(m.arena.is_goal_open(TeamSide::Opponent));

    m.arena.core.pos = Vec2::new(ARENA_HALF_W - 24.0, 130.0);
    m.arena.core.vel = Vec2::new(900.0, 0.0);
    let scorer = physics::step_physics(&mut m.arena, 1.0 / 60.0, 1.60, 0.0, 100, &mut events);
    assert_eq!(scorer, Some(TeamSide::Player));
}



#[test]
fn stagger_depletion_amplifies_knockback_into_arena_edge_ko_and_stamina_evade() {
    let mut m = default_match();
    let victim_idx = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Striker).unwrap();
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(100.0, 390.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).stagger = 80.0;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).stamina = 0.0;

    let mut events = Vec::new();
    physics::apply_hit_to_striker(
        &mut m.arena,
        victim_idx,
        Some((TeamSide::Player, RoleSlot::Striker)),
        200.0,
        450.0,
        Vec2::Y,
        false,
        1,
        &mut events,
    );

    assert!(m.arena.strikers[victim_idx].has_status(StatusKind::Staggered));
    for _ in 0..20 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.1, 1.8, 1, &mut events);
    }

    assert!(m.arena.strikers[victim_idx].is_ko());
    assert!(
        (19.0..=20.0).contains(&m.arena.strikers[victim_idx].ko_timer),
        "KO respawn timer must default to 20s (got {})",
        m.arena.strikers[victim_idx].ko_timer
    );
    assert_eq!(
        m.arena
            .striker(TeamSide::Player, RoleSlot::Striker)
            .contribution
            .knockouts,
        1
    );

    // Incoming dangerous attack near KO wall triggers reactive Stamina Evade, spending Stamina and starting cooldown
    let mid_idx = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Midfield).unwrap();
    m.arena.strikers[mid_idx].pos = Vec2::new(100.0, 360.0);
    m.arena.strikers[mid_idx].stamina = 35.0;
    m.arena.strikers[mid_idx].evade_cooldown = 0.0;
    let landed_first = physics::apply_hit_to_striker(
        &mut m.arena,
        mid_idx,
        Some((TeamSide::Player, RoleSlot::Striker)),
        150.0,
        560.0,
        Vec2::Y,
        false,
        1,
        &mut events,
    );
    assert!(!landed_first, "Dangerous incoming move must trigger reactive Stamina Evade");
    assert!(m.arena.strikers[mid_idx].has_status(StatusKind::Evading));
    assert!((m.arena.strikers[mid_idx].stamina - 10.0).abs() < 1e-3);
    assert!(m.arena.strikers[mid_idx].evade_cooldown > 1.0);

    // Once Evading expires while evade_cooldown is still active (and stamina < cost), follow-up hits connect
    m.arena.strikers[mid_idx].statuses.clear();
    let landed_second = physics::apply_hit_to_striker(
        &mut m.arena,
        mid_idx,
        Some((TeamSide::Player, RoleSlot::Striker)),
        150.0,
        420.0,
        Vec2::Y,
        false,
        1,
        &mut events,
    );
    assert!(landed_second, "Follow-up hit during evade cooldown must land");
}



#[test]
fn core_flip_removed_and_wall_does_not_auto_evade() {
    let mut m = default_match();
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(0.0, 0.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).energy = 100.0;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).strike_cooldown = 1.0;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield).pos = Vec2::new(90.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield).strike_cooldown = 1.0;
    m.arena.core.pos = Vec2::new(60.0, 20.0);
    m.arena.core.vel = Vec2::ZERO;

    let mut events = Vec::new();
    physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.0, 1.8, 1, &mut events);

    assert_eq!(m.arena.core.vel, Vec2::ZERO, "Removed Core Flip must not launch nearby Core");
    assert_eq!(
        m.arena
            .striker(TeamSide::Opponent, RoleSlot::Midfield)
            .knockback_vel,
        Vec2::ZERO,
        "Removed Core Flip must not knock back nearby enemy"
    );

    let mid_idx = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Midfield).unwrap();
    m.arena.strikers[mid_idx].pos = Vec2::new(100.0, 415.0);
    m.arena.strikers[mid_idx].knockback_vel = Vec2::new(0.0, 420.0);
    m.arena.strikers[mid_idx].stamina = 50.0;
    m.arena.strikers[mid_idx].energy = 100.0;
    physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.2, 1.8, 1, &mut events);
    assert!(m.arena.strikers[mid_idx].is_ko(), "Wall impact without dodging an active move must KO instead of auto-evading");
}



#[test]
fn headless_point_match_sim_runs_cleanly_and_awards_campaign_rewards() {
    let mut m = default_match();
    let mut roster = ClubRoster::new(
        "Ahten City Rookies",
        [StrikerId::Dubu, StrikerId::Kai, StrikerId::Juliette],
    );
    let init_tp = roster.training_points;
    let init_picks = roster.draft_picks_available;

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
    }

    assert!(
        matches!(m.phase, MatchPhase::MatchOver { .. }) && m.step_number >= 3,
        "Real-time autonomous match should play to 3 goals across >= 3 points"
    );
    let total_strikes: u32 = m
        .arena
        .strikers
        .iter()
        .map(|s| s.contribution.core_strikes)
        .sum();
    assert!(total_strikes > 0, "strikers should autonomously strike the core");

    apply_match_xp_and_growth(&mut roster, &m);
    let total_xp: u32 = roster.strikers.iter().map(|s| s.career_xp + (s.level - 1) * 100).sum();
    assert!(total_xp > 0, "campaign roster should earn post-match XP");
    assert!(roster.training_points >= init_tp + 3);
    assert_eq!(roster.draft_picks_available, init_picks + 2);
}



#[test]
fn club_training_focus_orders_and_personal_deck_editing() {
    let mut club = ClubRoster::new(
        "Team SSR",
        [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette],
    );
    let base_power = club.strikers[2].stats.power;
    let base_res = club.strikers[0].stats.resilience;

    apply_striker_training(&mut club.strikers[2], TrainingActivity::PowerTraining);
    assert!(club.strikers[2].stats.power > base_power);

    apply_team_bonding(&mut club);
    assert!(club.strikers[0].stats.resilience > base_res);

    let custom_deck = vec![
        CardId::JulietteFirePunch,
        CardId::JulietteCombustionKick,
        CardId::JulietteFirePrison,
        CardId::PowerStrike,
        CardId::BodyCheck,
    ];
    club.strikers[2].deck = custom_deck.clone();

    let mut m = MatchState::new_from_club(
        &club,
        [StrikerId::Era, StrikerId::Kai, StrikerId::X],
        4242,
        MatchConfig::default(),
    );
    m.set_focus_order(TeamSide::Player, RoleSlot::Striker, FocusOrder::KoHunt);
    m.set_focus_order(TeamSide::Player, RoleSlot::Goalie, FocusOrder::Defensive);
    m.sync_from_club(&club);

    let jul = m.arena.striker(TeamSide::Player, RoleSlot::Striker);
    assert!((jul.base_stats.power - club.strikers[2].stats.power).abs() < 1e-4);
    assert_eq!(jul.focus_order, FocusOrder::KoHunt);
    assert_eq!(
        jul.personal_deck.hand.len() + jul.personal_deck.draw_pile.len(),
        custom_deck.len()
    );
}



#[test]
fn five_stats_drive_resilience_poise_power_speed_and_wit_meaningfully() {
    use os_core::{ai, StatModifier};

    let mut m_low = default_match();
    let mut m_high = default_match();
    m_low.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).base_stats.resilience = 25.0;
    m_high.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).base_stats.resilience = 90.0;

    let d_low = m_low.arena.striker(TeamSide::Player, RoleSlot::Striker).derived();
    let d_high = m_high.arena.striker(TeamSide::Player, RoleSlot::Striker).derived();
    assert!(d_high.max_stagger > d_low.max_stagger * 2.0);
    assert!(d_high.knockback_resist > d_low.knockback_resist + 0.20);

    let mut ev = Vec::new();
    let low_idx = m_low.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    let high_idx = m_high.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    physics::apply_hit_to_striker(&mut m_low.arena, low_idx, None, 100.0, 400.0, Vec2::X, false, 1, &mut ev);
    physics::apply_hit_to_striker(&mut m_high.arena, high_idx, None, 100.0, 400.0, Vec2::X, false, 1, &mut ev);
    assert!(
        m_high.arena.strikers[high_idx].knockback_vel.x
            < m_low.arena.strikers[low_idx].knockback_vel.x * 0.80,
        "high Resilience must grant Knockback Poise resist when not staggered"
    );

    let mut s_slow = default_match();
    let mut s_fast = default_match();
    s_slow.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).base_stats.speed = 25.0;
    s_fast.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).base_stats.speed = 95.0;
    for m in [&mut s_slow, &mut s_fast] {
        for s in &mut m.arena.strikers {
            if !(s.team == TeamSide::Player && s.role == RoleSlot::Striker) {
                s.pos = Vec2::new(-680.0, 340.0);
                s.strike_cooldown = 5.0;
            }
        }
        m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(-350.0, 0.0);
        m.arena.core.pos = Vec2::new(150.0, 0.0);
        m.arena
            .striker_mut(TeamSide::Player, RoleSlot::Striker)
            .armed_cards
            .push(ArmedCard {
                card_id: CardId::JulietteFireSurge,
                target: MoveTarget::Core,
            });
        for i in 0..48 {
            let t = i as f32 / 60.0;
            physics::step_physics(&mut m.arena, 1.0 / 60.0, t, 1.8, 1, &mut ev);
        }
    }
    assert!(
        s_fast.arena.striker(TeamSide::Player, RoleSlot::Striker).pos.x
            > s_slow.arena.striker(TeamSide::Player, RoleSlot::Striker).pos.x + 120.0,
        "high Speed must noticeably expand dash distance coverage"
    );

    let mut w = default_match();
    w.arena.unlock_goal_immediately(TeamSide::Opponent);
    w.arena.striker_mut(TeamSide::Opponent, RoleSlot::Goalie).pos = Vec2::new(680.0, 120.0);
    w.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).base_stats.wit = 15.0;
    let shot_dumb = ai::choose_best_core_shot_dir(
        &w.arena,
        TeamSide::Player,
        RoleSlot::Striker,
        Vec2::new(200.0, 0.0),
        Vec2::new(-ARENA_HALF_W, 0.0),
    );
    w.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).modifiers.push(StatModifier {
        label: "Wit Boost".to_string(),
        resilience_delta: 0.0,
        power_delta: 0.0,
        endurance_delta: 0.0,
        speed_delta: 0.0,
        wit_delta: 75.0,
        size_mult_delta: 0.0,
    });
    let shot_smart = ai::choose_best_core_shot_dir(
        &w.arena,
        TeamSide::Player,
        RoleSlot::Striker,
        Vec2::new(200.0, 0.0),
        Vec2::new(-ARENA_HALF_W, 0.0),
    );
    assert!(
        shot_smart.y < shot_dumb.y - 0.12,
        "higher Wit must angle shots into the open bottom corner away from the top-side Goalie"
    );
}



#[test]
fn level_up_progression_unlocks_archetype_tiers_and_awakenings_apply_in_match() {
    let mut club = ClubRoster::new(
        "Progression FC",
        [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette],
    );
    assert_eq!(club.strikers[2].level, 1);
    assert_eq!(club.strikers[2].draftable_archetype_cards().len(), 6);

    club.strikers[0].awakenings.push(AwakeningId::FiveStarChef);
    club.strikers[1].awakenings.push(AwakeningId::ImmovableObject);
    club.strikers[2].awakenings.push(AwakeningId::MirageDrive);

    let mut m = MatchState::new_from_club(
        &club,
        [StrikerId::Era, StrikerId::Kai, StrikerId::X],
        777,
        MatchConfig::default(),
    );

    assert!(
        m.arena
            .striker(TeamSide::Player, RoleSlot::Striker)
            .status_stacks(StatusKind::DodgeCharges)
            >= 1.0,
        "MirageDrive Awakening must grant step-start Dodge charge"
    );
    assert!(
        m.arena
            .striker(TeamSide::Player, RoleSlot::Midfield)
            .guard
            >= 100.0,
        "ImmovableObject Awakening must grant Guard"
    );
    assert!(
        m.arena
            .tofu_dishes
            .iter()
            .any(|d| d.team == TeamSide::Player),
        "FiveStarChef Awakening must spawn a kickoff TofuDish"
    );

    m.arena.player_score = 3;
    m.arena.opponent_score = 0;
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).xp_in_match = 250;
    let leveled = apply_match_xp_and_growth(&mut club, &m);
    assert!(!leveled.is_empty());
    assert!(
        club.strikers[2].level >= 3,
        "Match XP growth should advance Juliette to Lv3+"
    );
    assert_eq!(
        club.strikers[2].draftable_archetype_cards().len(),
        12,
        "Level 3 Juliette must unlock all 12 archetype cards across 3 paths"
    );
}



#[test]
fn hitstun_pauses_on_player_hits_delays_queued_moves_and_cc_cancels_them() {
    let mut m = MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Era, StrikerId::Juliette],
        [StrikerId::Kai, StrikerId::X, StrikerId::Estelle],
        777,
        MatchConfig::default(),
    );
    m.arena.hitstop_enabled = true;
    prepare_deterministic_cast_arena(&mut m);

    // 1. Striking the Core alone must NOT pause the simulation
    let jul_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    let mut ev = Vec::new();
    physics::strike_core(&mut m.arena, jul_idx, Vec2::X, 950.0, 0.0, 1, &mut ev);
    assert_eq!(m.arena.hitstop_remaining, 0.0, "Core hits must not freeze the simulation");

    // 2. Player-on-player hit triggers hitstop_remaining + victim hitstun_timer, delaying victim's queued move
    let est_idx = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Striker).unwrap();
    m.arena.strikers[jul_idx].pos = Vec2::new(-30.0, 0.0);
    m.arena.strikers[est_idx].pos = Vec2::new(35.0, 0.0);
    m.arena.strikers[est_idx].stamina = 0.0; // cannot Stamina Evade
    m.arena.strikers[est_idx].armed_cards.push(ArmedCard {
        card_id: CardId::PiercingShot,
        target: MoveTarget::Striker {
            team: TeamSide::Player,
            slot: RoleSlot::Striker,
        },
    });
    m.step_real_time(1.0 / 60.0);

    let landed = physics::apply_hit_to_striker(
        &mut m.arena,
        est_idx,
        Some((TeamSide::Player, RoleSlot::Striker)),
        150.0,
        320.0,
        Vec2::X,
        false,
        1,
        &mut ev,
    );
    assert!(landed);
    assert!(m.arena.hitstop_remaining > 0.05, "Heavy player hit must trigger impact hitstop");
    assert!(m.arena.strikers[est_idx].hitstun_timer > 0.15, "Victim must enter hitstun");

    let frozen_est_pos = m.arena.strikers[est_idx].pos;
    m.step_real_time(0.03);
    assert_eq!(
        m.arena.strikers[est_idx].pos, frozen_est_pos,
        "Positions must freeze briefly during impact hitstop"
    );

    // Let hitstop expire + advance 1 physics tick during hitstun -> Estelle's armed move is delayed
    m.step_real_time(0.15);
    assert_eq!(
        m.arena.strikers[est_idx].cards_cast_count, 0,
        "Hitstun must delay victim's queued move until footing recovers"
    );

    // 3. Stagger-break / Freeze cancels queued armed_cards outright
    m.arena.strikers[est_idx].armed_cards.clear();
    m.arena.strikers[est_idx].armed_cards.push(ArmedCard {
        card_id: CardId::PiercingShot,
        target: MoveTarget::Core,
    });
    m.arena.strikers[est_idx].hitstun_timer = 0.0;
    m.arena.strikers[est_idx].knockback_vel = Vec2::ZERO;
    m.arena.strikers[est_idx].stagger = 40.0;
    m.arena.strikers[est_idx].stamina = 0.0;
    let mut break_ev = Vec::new();
    physics::apply_hit_to_striker(
        &mut m.arena,
        est_idx,
        Some((TeamSide::Player, RoleSlot::Striker)),
        150.0,
        240.0,
        Vec2::X,
        false,
        1,
        &mut break_ev,
    );
    assert!(m.arena.strikers[est_idx].has_status(StatusKind::Staggered));
    assert!(
        m.arena.strikers[est_idx].armed_cards.is_empty(),
        "Stagger-break must cancel pending armed moves"
    );
    assert!(break_ev.iter().any(|e| e.message.contains("INTERRUPTED!")));
}



#[test]
fn dynamic_hitstop_scales_from_light_poke_to_heavy_smash_to_ko_and_throttles_spam() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    prepare_deterministic_cast_arena(&mut m);
    m.arena.hitstop_enabled = true;

    let jul_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    let vic_idx = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Striker).unwrap();
    m.arena.strikers[jul_idx].pos = Vec2::new(0.0, 0.0);
    m.arena.strikers[vic_idx].pos = Vec2::new(60.0, 0.0);

    let max_stag = m.arena.strikers[vic_idx].derived().max_stagger;
    let reset_victim = |arena: &mut os_core::ArenaState| {
        arena.hitstop_remaining = 0.0;
        arena.hitstop_cooldown = 0.0;
        arena.strikers[jul_idx].combo_hits = 0;
        arena.strikers[jul_idx].combo_timer = 0.0;
        let v = &mut arena.strikers[vic_idx];
        v.ko_timer = 0.0;
        v.hitstun_timer = 0.0;
        v.knockback_vel = Vec2::ZERO;
        v.stagger = max_stag;
        v.stamina = 0.0;
        v.statuses.clear();
        v.pos = Vec2::new(60.0, 0.0);
    };

    let mut ev = Vec::new();

    // 1. Light poke: brief local hitstun, zero global arena hitstop
    reset_victim(&mut m.arena);
    assert!(physics::apply_hit_to_striker(
        &mut m.arena,
        vic_idx,
        Some((TeamSide::Player, RoleSlot::Striker)),
        65.0,
        125.0,
        Vec2::X,
        false,
        1,
        &mut ev,
    ));
    assert_eq!(m.arena.hitstop_remaining, 0.0, "Light pokes must not freeze the simulation");
    let light_stun = m.arena.strikers[vic_idx].hitstun_timer;
    assert!(
        light_stun >= 0.26 && light_stun < 0.34,
        "Light poke must deal brief local hitstun (got {})",
        light_stun
    );

    // 2. Medium strike: short crisp hitstop, sets hitstop_cooldown
    reset_victim(&mut m.arena);
    assert!(physics::apply_hit_to_striker(
        &mut m.arena,
        vic_idx,
        Some((TeamSide::Player, RoleSlot::Striker)),
        125.0,
        255.0,
        Vec2::X,
        false,
        2,
        &mut ev,
    ));
    let medium_stop = m.arena.hitstop_remaining;
    assert!(
        medium_stop > 0.02 && medium_stop < 0.07,
        "Medium hitstop should be brief (got {})",
        medium_stop
    );
    assert!(m.arena.hitstop_cooldown > 0.10, "Hitstop cooldown must arm after hitstop");

    // 3. Rapid repeat medium strike while cooldown is active -> suppressed (no stutter spam)
    m.arena.hitstop_remaining = 0.0;
    m.arena.strikers[jul_idx].combo_hits = 0;
    m.arena.strikers[vic_idx].stagger = max_stag;
    assert!(physics::apply_hit_to_striker(
        &mut m.arena,
        vic_idx,
        Some((TeamSide::Player, RoleSlot::Striker)),
        125.0,
        255.0,
        Vec2::X,
        false,
        3,
        &mut ev,
    ));
    assert_eq!(
        m.arena.hitstop_remaining, 0.0,
        "Rapid follow-up hit during hitstop_cooldown must be suppressed"
    );

    // 4. Heavy smash (cooldown expired) -> noticeably longer than medium, still quick (< 0.14s)
    reset_victim(&mut m.arena);
    assert!(physics::apply_hit_to_striker(
        &mut m.arena,
        vic_idx,
        Some((TeamSide::Player, RoleSlot::Striker)),
        195.0,
        410.0,
        Vec2::X,
        false,
        4,
        &mut ev,
    ));
    let heavy_stop = m.arena.hitstop_remaining;
    assert!(
        heavy_stop > medium_stop + 0.02 && heavy_stop < 0.14,
        "Heavy hitstop ({}) must exceed medium ({}) while staying snappier than KO",
        heavy_stop,
        medium_stop
    );
    assert!(
        m.arena.strikers[vic_idx].hitstun_timer > light_stun + 0.10,
        "Heavy smash hitstun ({}) must exceed light poke hitstun ({})",
        m.arena.strikers[vic_idx].hitstun_timer,
        light_stun
    );

    // 5. Fresh Stagger-break -> stronger hitstop than ordinary heavy hit
    reset_victim(&mut m.arena);
    m.arena.strikers[vic_idx].stagger = 25.0;
    assert!(physics::apply_hit_to_striker(
        &mut m.arena,
        vic_idx,
        Some((TeamSide::Player, RoleSlot::Striker)),
        195.0,
        410.0,
        Vec2::X,
        false,
        5,
        &mut ev,
    ));
    assert!(m.arena.strikers[vic_idx].has_status(StatusKind::Staggered));
    assert!(
        m.arena.hitstop_remaining > heavy_stop,
        "Fresh stagger-break hitstop ({}) must beat ordinary heavy hitstop ({})",
        m.arena.hitstop_remaining,
        heavy_stop
    );

    // 6. Arena-edge Knockout bypasses hitstop_cooldown and delivers pronounced ~0.58s dramatic KO freeze
    reset_victim(&mut m.arena);
    m.arena.hitstop_cooldown = 0.25;
    let rad = m.arena.strikers[vic_idx].derived().radius;
    m.arena.strikers[vic_idx].pos = Vec2::new(ARENA_HALF_W - rad - 1.0, 0.0);
    m.arena.strikers[vic_idx].knockback_vel = Vec2::new(420.0, 0.0);
    physics::step_physics(&mut m.arena, 1.0 / 60.0, 5.0, 45.0, 6, &mut ev);
    assert!(m.arena.strikers[vic_idx].is_ko(), "Victim must be KO'd on arena boundary slam");
    assert!(
        m.arena.hitstop_remaining >= 0.54,
        "KO must trigger full ~0.58s dramatic freeze even on cooldown (got {})",
        m.arena.hitstop_remaining
    );
    assert!(
        m.arena.hitstop_remaining >= heavy_stop * 4.5,
        "KO hitstop ({}) should be dramatically longer than ordinary heavy hitstop ({})",
        m.arena.hitstop_remaining,
        heavy_stop
    );
}



#[test]
fn assists_credit_correctly_across_body_control_enemy_deflections_and_ko_setups() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    prepare_deterministic_cast_arena(&mut m);

    // Open rival goal & move players out of accidental collisions
    m.arena.unlock_goal_immediately(TeamSide::Player);
    m.arena.unlock_goal_immediately(TeamSide::Opponent);
    for s in &mut m.arena.strikers {
        s.pos = Vec2::new(-500.0, -320.0);
        s.strike_cooldown = 3.0;
    }

    let est_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Midfield).unwrap();
    let jul_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    let era_idx = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Goalie).unwrap();

    // Estelle passes to Juliette
    let mut ev = Vec::new();
    m.arena.core.pos = Vec2::new(100.0, 0.0);
    m.arena.strikers[est_idx].pos = Vec2::new(70.0, 0.0);
    physics::strike_core(&mut m.arena, est_idx, Vec2::X, 600.0, 8.0, 1, &mut ev);

    // Juliette body-controls Core before shooting into open net past enemy Goalie deflection
    m.arena.strikers[jul_idx].pos = Vec2::new(420.0, 0.0);
    m.arena.core.pos = Vec2::new(420.0, 0.0);
    m.arena.core.vel = Vec2::new(-100.0, 0.0);
    m.arena.core.record_touch(TeamSide::Player, RoleSlot::Striker, false);
    // Simulate enemy goalie touch deflection inside crease before crossing goal line
    m.arena.strikers[era_idx].pos = Vec2::new(760.0, 60.0);
    m.arena.core.record_touch(TeamSide::Opponent, RoleSlot::Goalie, false);
    m.arena.core.pos = Vec2::new(ARENA_HALF_W + 4.0, 0.0);
    m.arena.core.vel = Vec2::new(900.0, 0.0);

    // Step simulation so Goal triggers
    m.step_real_time(1.0 / 60.0);

    assert_eq!(m.arena.player_score, 1, "Goal must score for Player team");
    assert_eq!(
        m.arena.striker(TeamSide::Player, RoleSlot::Striker).contribution.goals,
        1,
        "Juliette must be credited the Goal despite enemy goalie graze"
    );
    assert_eq!(
        m.arena.striker(TeamSide::Player, RoleSlot::Midfield).contribution.assists,
        1,
        "Estelle must be credited the Assist even after Juliette body-controlled and enemy goalie deflected"
    );
    assert_eq!(
        m.arena.last_goal_info.as_ref().and_then(|g| g.assister_name.as_deref()),
        Some("Estelle")
    );

    // Part 2: KO Assist credit when Kai softens Estelle and X knocks Estelle out within 6.5s
    m.phase = MatchPhase::LivePoint { elapsed: 10.0 };
    let kai_idx = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Midfield).unwrap();
    let x_idx = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Striker).unwrap();
    m.arena.strikers[est_idx].stamina = 0.0;
    m.arena.strikers[est_idx].ko_timer = 0.0;
    m.arena.strikers[est_idx].pos = Vec2::new(ARENA_HALF_W - 45.0, 200.0);
    m.arena.strikers[kai_idx].pos = Vec2::new(ARENA_HALF_W - 95.0, 200.0);
    m.arena.strikers[x_idx].pos = Vec2::new(ARENA_HALF_W - 85.0, 200.0);

    assert!(physics::apply_hit_to_striker(
        &mut m.arena,
        est_idx,
        Some((TeamSide::Opponent, RoleSlot::Midfield)),
        120.0,
        110.0,
        Vec2::X,
        false,
        2,
        &mut ev,
    ));
    m.step_real_time(0.5);
    m.arena.strikers[est_idx].ko_timer = 0.0;
    m.arena.strikers[est_idx].hitstun_timer = 0.0;
    m.arena.strikers[est_idx].stamina = 0.0;
    let rad = m.arena.strikers[est_idx].derived().radius;
    m.arena.strikers[est_idx].pos = Vec2::new(ARENA_HALF_W - rad - 1.0, 220.0);
    assert!(physics::apply_hit_to_striker(
        &mut m.arena,
        est_idx,
        Some((TeamSide::Opponent, RoleSlot::Striker)),
        220.0,
        460.0,
        Vec2::X,
        false,
        3,
        &mut ev,
    ));
    physics::step_physics(&mut m.arena, 1.0 / 60.0, 11.0, 45.0, 3, &mut ev);
    assert!(m.arena.strikers[est_idx].is_ko());
    assert_eq!(
        m.arena.striker(TeamSide::Opponent, RoleSlot::Striker).contribution.knockouts,
        1
    );
    assert_eq!(
        m.arena.striker(TeamSide::Opponent, RoleSlot::Midfield).contribution.assists,
        1,
        "Kai must receive KO Assist credit for softening Estelle before X landed the finishing blow"
    );
    assert_eq!(
        m.arena.last_ko_info.as_ref().and_then(|k| k.assister_name.as_deref()),
        Some("Kai")
    );
}



#[test]
fn every_striker_has_three_archetypes_of_authentic_moves_and_core_resets_on_goal() {
    use os_core::{all_strikers, archetype_cards_for_path, striker_template, CardEffect};
    use std::collections::HashSet;

    for id in all_strikers() {
        let tpl = striker_template(id);
        assert_eq!(
            tpl.starter_cards.len(),
            10,
            "{:?} starter deck must contain 10 Slay-the-Spire style cards",
            id
        );
        let mut expected_total = 0usize;
        let mut seen = HashSet::new();
        for path in 0..3 {
            let expected_per_path = if matches!(
                id,
                StrikerId::Juliette | StrikerId::Kai | StrikerId::Estelle | StrikerId::Dubu
            ) {
                4
            } else {
                5
            };
            expected_total += expected_per_path;
            let path_cards = archetype_cards_for_path(id, path);
            assert_eq!(path_cards.len(), expected_per_path);
            assert_eq!(tpl.archetype_decks[path].len(), 10);
            for cid in path_cards {
                assert!(
                    seen.insert(cid),
                    "{:?} has duplicate move {:?} across archetypes",
                    id,
                    cid
                );
                let def = card_def(cid, CardOwner::Striker(tpl.preferred_role));
                assert_eq!(def.origin, CardOrigin::Signature);
                if id == StrikerId::Juliette {
                    assert!(
                        !def.effects
                            .iter()
                            .any(|e| matches!(e, CardEffect::BlinkAndShoot { .. })),
                        "Martial fighter Juliette must never cast BlinkAndShoot teleport in {:?}",
                        cid
                    );
                }
                if id == StrikerId::Era {
                    assert!(
                        !def.effects
                            .iter()
                            .any(|e| matches!(e, CardEffect::MeleeStrike { .. })),
                        "Ranged enchanter Era must not have melee strikes in {:?}",
                        cid
                    );
                }
            }
        }
        assert_eq!(seen.len(), expected_total, "{:?} must have {} unique moves", id, expected_total);
    }

    // Core detonation stops its velocity on GoalCelebration instead of hanging in drift
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    m.arena.unlock_goal_immediately(TeamSide::Player);
    m.arena.unlock_goal_immediately(TeamSide::Opponent);
    m.arena.core.pos = Vec2::new(ARENA_HALF_W - 6.0, 20.0);
    m.arena.core.vel = Vec2::new(980.0, 120.0);
    m.arena.core.record_touch(TeamSide::Player, RoleSlot::Striker, true);
    m.step_real_time(1.0 / 60.0);

    assert!(matches!(m.phase, MatchPhase::GoalCelebration { .. }));
    assert_eq!(
        m.arena.core.vel,
        Vec2::ZERO,
        "Core velocity must zero cleanly at detonation point when goal scores"
    );
    assert!(
        (m.arena.core.pos.x - ARENA_HALF_W).abs() < 1e-3,
        "Core position must lock to goal mouth explosion origin"
    );
}



#[test]
fn data_db_sync_preserves_lab_edits_and_appends_missing_cards() {
    let dir = std::env::temp_dir().join("os_test_data_db_preserve_lab");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp data dir");

    os_core::reset_db_to_defaults();
    os_core::load_or_init_data_dir(&dir).expect("init data dir");

    // Simulate user Lab edits saved to disk: edit a built-in card, striker title, physics, and a custom card
    let custom_id = CardId::Custom(42);
    os_core::write_db(|db| {
        if let Some(c) = db.cards.iter_mut().find(|c| c.id == CardId::SnapPass) {
            c.stamina_cost = 15.0;
            if let Some(os_core::CardEffect::SpawnProjectile { damage, .. }) = c.effects.first_mut() {
                *damage = 777.0;
            }
        }
        if let Some(s) = db.strikers.iter_mut().find(|s| s.id == StrikerId::Estelle) {
            s.title = "Custom Lab Archer".to_string();
        }
        db.physics.wildfire_splash_damage = 42.0;
        let mut custom = os_core::builtin_card_def(CardId::KaiFireBarrage, CardOwner::Striker(RoleSlot::Midfield));
        custom.id = custom_id;
        custom.name = "User Custom Bolt".to_string();
        db.cards.push(custom);
    });
    os_core::save_data_dir(&dir).expect("save lab edits");

    // Reload from disk twice: saved Lab edits must NOT be clobbered by builtin_defaults
    os_core::reset_db_to_defaults();
    os_core::load_or_init_data_dir(&dir).expect("reload data dir 1");
    os_core::load_or_init_data_dir(&dir).expect("reload data dir 2");

    let snap = os_core::card_def(CardId::SnapPass, CardOwner::Striker(RoleSlot::Striker));
    assert_eq!(snap.stamina_cost, 15.0, "Lab-edited built-in stamina_cost must survive reload");
    match snap.effects[0] {
        os_core::CardEffect::SpawnProjectile { damage, .. } => {
            assert_eq!(damage, 777.0, "Lab-edited built-in damage must survive reload");
        }
        _ => panic!("Expected SpawnProjectile on SnapPass"),
    }
    assert_eq!(
        os_core::striker_template(StrikerId::Estelle).title,
        "Custom Lab Archer",
        "Lab-edited striker template must survive reload"
    );
    assert_eq!(
        os_core::physics_config().wildfire_splash_damage,
        42.0,
        "Lab-edited physics value must survive reload"
    );
    assert!(
        os_core::read_db(|db| db.cards.iter().any(|c| c.id == custom_id)),
        "Custom user cards must be preserved across reload"
    );

    // Removing a newly-added built-in card from cards.json + estelle.json appends it without overwriting SnapPass
    let cards_raw = std::fs::read_to_string(dir.join("cards.json")).unwrap();
    let mut cards_vec: Vec<os_core::CardDef> = serde_json::from_str(&cards_raw).unwrap();
    cards_vec.retain(|c| c.id != CardId::EstelleTrueShot);
    std::fs::write(dir.join("cards.json"), serde_json::to_string_pretty(&cards_vec).unwrap()).unwrap();
    let est_bundle_path = dir.join("strikers").join("estelle.json");
    if est_bundle_path.exists() {
        let mut bundle: os_core::StrikerDataBundle =
            serde_json::from_str(&std::fs::read_to_string(&est_bundle_path).unwrap()).unwrap();
        bundle.cards.retain(|c| c.id != CardId::EstelleTrueShot);
        std::fs::write(&est_bundle_path, serde_json::to_string_pretty(&bundle).unwrap()).unwrap();
    }

    os_core::load_or_init_data_dir(&dir).expect("append missing builtin");
    assert!(
        os_core::read_db(|db| db.cards.iter().any(|c| c.id == CardId::EstelleTrueShot)),
        "Missing newly added built-in card must be appended"
    );
    let snap_after = os_core::card_def(CardId::SnapPass, CardOwner::Striker(RoleSlot::Striker));
    assert_eq!(snap_after.stamina_cost, 15.0, "Appending missing card must not overwrite other Lab edits");

    os_core::reset_db_to_defaults();
    let _ = std::fs::remove_dir_all(&dir);
}



#[test]
fn all_moves_use_10_25_50_stamina_tiers_and_strikers_afford_high_cost() {
    use os_core::cards::CardOrigin;

    os_core::reset_db_to_defaults();

    // Verify all 24 user-specified moves across Juliette and Kai match 10 / 25 / 50 exactly
    let expected_user_tiers: &[(CardId, f32)] = &[
        // Juliette Fire Fist
        (CardId::JulietteFirePunch, 10.0),
        (CardId::JulietteFireSurge, 25.0),
        (CardId::JulietteFirePrison, 50.0),
        (CardId::JulietteCombustionKick, 50.0),
        // Juliette Tempo Brawler
        (CardId::JulietteTempoPunch, 10.0),
        (CardId::JulietteTempoKick, 25.0),
        (CardId::JulietteTempoCounter, 25.0),
        (CardId::JulietteFlurry, 50.0),
        // Juliette Judoist
        (CardId::JulietteForcePalm, 10.0),
        (CardId::JulietteDashKick, 25.0),
        (CardId::JulietteGrapple, 25.0),
        (CardId::JulietteSlamDown, 50.0),
        // Kai Burn
        (CardId::KaiFireBarrage, 10.0),
        (CardId::KaiBlazingPace, 25.0),
        (CardId::KaiIgnitionZone, 25.0),
        (CardId::KaiInfernus, 50.0),
        // Kai Sniper
        (CardId::KaiMarksmanBolt, 10.0),
        (CardId::KaiFireWall, 25.0),
        (CardId::KaiSprint, 25.0),
        (CardId::KaiSalvo, 50.0),
        // Kai Shot Caller
        (CardId::KaiCalledShot, 10.0),
        (CardId::KaiPickUpThePace, 25.0),
        (CardId::KaiGetOff, 25.0),
        (CardId::KaiKingsPlan, 25.0),
    ];

    for &(cid, expected) in expected_user_tiers {
        let def = card_def(cid, CardOwner::Striker(RoleSlot::Striker));
        assert!(
            (def.stamina_cost - expected).abs() < 1e-4,
            "Card {:?} ({}) must cost {} stamina, got {}",
            cid,
            def.name,
            expected,
            def.stamina_cost
        );
    }

    // Verify no non-Manager built-in card is underpriced or off the 10 / 25 / 50 tier scale
    for &cid in CardId::ALL_BUILTINS {
        let def = card_def(cid, CardOwner::Striker(RoleSlot::Striker));
        if def.origin == CardOrigin::Coach {
            assert_eq!(def.stamina_cost, 0.0, "Coach card {:?} must remain free", cid);
        } else {
            let valid_tier = (def.stamina_cost - 10.0).abs() < 1e-4
                || (def.stamina_cost - 25.0).abs() < 1e-4
                || (def.stamina_cost - 50.0).abs() < 1e-4;
            assert!(
                valid_tier,
                "Built-in striker card {:?} ({}) must cost 10, 25, or 50 stamina, got {}",
                cid,
                def.name,
                def.stamina_cost
            );
        }
    }

    // Verify Level 0 / 0-Endurance floor is 50.0 stamina, and stats scale above it cleanly
    let zero_floor = os_core::BaseStats {
        resilience: 0.0,
        power: 0.0,
        endurance: 0.0,
        speed: 0.0,
        wit: 0.0,
        radius: 28.0,
    };
    let floor_derived = zero_floor.derive(&[], &[], &[]);
    assert!(
        (floor_derived.max_stamina - 50.0).abs() < 1e-4,
        "Level 0 / 0-Endurance floor must be exactly 50.0 stamina (got {:.2})",
        floor_derived.max_stamina
    );

    // Verify every starter Striker scales above the 50.0 floor via Endurance and Endurance training grows it further
    let end_boost = [os_core::StatModifier {
        label: "Endurance Drill".to_string(),
        resilience_delta: 0.0,
        power_delta: 0.0,
        endurance_delta: 20.0,
        speed_delta: 0.0,
        wit_delta: 0.0,
        size_mult_delta: 0.0,
    }];
    for sid in os_core::all_strikers() {
        let tmpl = os_core::striker_template(sid);
        let derived = tmpl.base_stats.derive(&[], &[], &[]);
        let boosted = tmpl.base_stats.derive(&end_boost, &[], &[]);
        assert!(
            derived.max_stamina > 50.0 && derived.max_stamina < 75.0,
            "Striker {:?} max_stamina ({:.1}) must sit just above the 50.0 floor cleanly",
            sid,
            derived.max_stamina
        );
        assert!(
            boosted.max_stamina > derived.max_stamina + 4.0,
            "Endurance modifiers must grow max_stamina above starter ({:.1} -> {:.1})",
            derived.max_stamina,
            boosted.max_stamina
        );
    }

    // Verify constant Wit-driven card draw (~1 card / 5s), no hand limit, no empty-hand refill, and zero regen delay
    let mut d_match = default_match();
    d_match.commit_huddle_and_kickoff();
    let idx_p = d_match.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    let idx_o = d_match.arena.striker_index(TeamSide::Opponent, RoleSlot::Midfield).unwrap();
    d_match.arena.strikers[idx_p].personal_deck.discard_hand();
    d_match.arena.strikers[idx_p].deck_draw_timer =
        d_match.arena.strikers[idx_p].derived().card_draw_interval;
    d_match.arena.strikers[idx_o].base_stats.wit = 95.0;
    let hi_wit_interval = d_match.arena.strikers[idx_o].derived().card_draw_interval;
    let jul_interval = d_match.arena.strikers[idx_p].derived().card_draw_interval;
    assert!(
        jul_interval > 4.5 && jul_interval < 5.5,
        "Baseline Wit draw interval must be ~5s (got {:.2}s)",
        jul_interval
    );
    assert!(
        hi_wit_interval < jul_interval - 0.5,
        "Higher Wit must draw noticeably faster ({:.2}s < {:.2}s)",
        hi_wit_interval,
        jul_interval
    );
    // Freeze score/goal interference and run 3.0s: 0-card hand must NOT burst-refill to 4!
    d_match.arena.strikers[idx_p].ai_cast_cooldown = 999.0;
    d_match.arena.strikers[idx_o].ai_cast_cooldown = 999.0;
    let mut ev = Vec::new();
    for step in 0..180 {
        physics::step_physics(&mut d_match.arena, 1.0 / 60.0, step as f32 / 60.0, 1.8, step, &mut ev);
        d_match.arena.core.vel = Vec2::ZERO;
        d_match.arena.core.pos = Vec2::ZERO;
    }
    assert_eq!(
        d_match.arena.strikers[idx_p].personal_deck.hand.len(),
        0,
        "Empty hand must wait for the ~5s Wit timer instead of refilling early"
    );
    // Advance another 3.0s (total 6.0s > ~4.97s interval): draws +1 card (not 4!)
    for step in 180..360 {
        physics::step_physics(&mut d_match.arena, 1.0 / 60.0, step as f32 / 60.0, 1.8, step, &mut ev);
        d_match.arena.core.vel = Vec2::ZERO;
        d_match.arena.core.pos = Vec2::ZERO;
    }
    assert_eq!(
        d_match.arena.strikers[idx_p].personal_deck.hand.len(),
        1,
        "First Wit draw from 0 cards must draw 1 card, not refill to 4"
    );
    // Holding 4 cards and running another 16s draws above 4 with no hand limit, while higher Wit draws faster
    d_match.arena.strikers[idx_p].base_stats.wit = 20.0;
    d_match.arena.strikers[idx_p].deck_draw_timer = 1.0;
    d_match.arena.strikers[idx_o].deck_draw_timer = 1.0;
    d_match.arena.strikers[idx_p].personal_deck.discard_hand();
    d_match.arena.strikers[idx_o].personal_deck.discard_hand();
    let mut rng_tmp = 42_u64;
    d_match.arena.strikers[idx_p].personal_deck.draw_lcg(4, &mut rng_tmp);
    d_match.arena.strikers[idx_o].personal_deck.draw_lcg(4, &mut rng_tmp);
    for step in 0..960 {
        physics::step_physics(&mut d_match.arena, 1.0 / 60.0, step as f32 / 60.0, 1.8, step, &mut ev);
        d_match.arena.core.vel = Vec2::ZERO;
        d_match.arena.core.pos = Vec2::ZERO;
    }
    let low_wit_hand = d_match.arena.strikers[idx_p].personal_deck.hand.len();
    let hi_wit_hand = d_match.arena.strikers[idx_o].personal_deck.hand.len();
    assert!(
        low_wit_hand > 4,
        "Hand must continue drawing past 4 with no hand limit (got {})",
        low_wit_hand
    );
    assert!(
        hi_wit_hand > low_wit_hand,
        "High Wit (95) must draw more cards than Low Wit (20): {} > {}",
        hi_wit_hand,
        low_wit_hand
    );

    // Verify zero post-cast stamina regen delay
    let mut r_match = default_match();
    prepare_deterministic_cast_arena(&mut r_match);
    let r_idx = r_match.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    let j_pos = r_match.arena.strikers[r_idx].pos;
    r_match.arena.core.pos = j_pos + Vec2::X * 50.0;
    r_match.arena.core.vel = Vec2::ZERO;
    r_match.arena.strikers[r_idx].stamina = 30.0;
    r_match.arena.strikers[r_idx].personal_deck.hand = vec![CardInstance::new(
        9001,
        CardId::JulietteFirePunch,
        CardOwner::Striker(RoleSlot::Striker),
    )];
    r_match.arena.strikers[r_idx].ai_cast_cooldown = 0.0;
    r_match.arena.global_cast_gap_timer = 0.0;
    ai::tick_autonomous_striker_deck(&mut r_match.arena, r_idx, 1.0 / 60.0, 1, &mut ev);
    let post_cast_stam = r_match.arena.strikers[r_idx].stamina;
    assert!((post_cast_stam - 20.0).abs() < 0.5, "Cast must spend 10 stamina (got {})", post_cast_stam);
    physics::step_physics(&mut r_match.arena, 1.0 / 60.0, 0.1, 1.8, 2, &mut ev);
    assert!(
        r_match.arena.strikers[r_idx].stamina > post_cast_stam,
        "Stamina must begin regenerating immediately on the next tick after casting ({:.4} -> {:.4})",
        post_cast_stam,
        r_match.arena.strikers[r_idx].stamina
    );
}



#[test]
fn equivalent_character_base_abilities_share_identical_base_damage_and_knockback() {
    use os_core::CardEffect;

    let extract_melee = |cid: CardId| match card_def(cid, CardOwner::Striker(RoleSlot::Striker)).effects[0] {
        CardEffect::MeleeStrike { damage, knockback, core_speed, .. } => (damage, knockback, core_speed),
        _ => panic!("Expected MeleeStrike on {:?}", cid),
    };
    let extract_dash = |cid: CardId| match card_def(cid, CardOwner::Striker(RoleSlot::Striker)).effects[0] {
        CardEffect::DashHit { damage, knockback, core_speed, .. } => (damage, knockback, core_speed),
        _ => panic!("Expected DashHit on {:?}", cid),
    };
    let extract_beam = |cid: CardId| match card_def(cid, CardOwner::Striker(RoleSlot::Striker)).effects[0] {
        CardEffect::InstantBeam { range, half_width, damage, knockback, core_speed, .. } => {
            (range, half_width, damage, knockback, core_speed)
        }
        _ => panic!("Expected InstantBeam on {:?}", cid),
    };

    // Juliette 10-stam punches & 25-stam dashes
    assert_eq!(extract_melee(CardId::JulietteFirePunch), extract_melee(CardId::JulietteTempoPunch));
    assert_eq!(extract_melee(CardId::JulietteFirePunch), extract_melee(CardId::JulietteForcePalm));
    assert_eq!(extract_dash(CardId::JulietteFireSurge), extract_dash(CardId::JulietteTempoKick));
    assert_eq!(extract_dash(CardId::JulietteFireSurge), extract_dash(CardId::JulietteDashKick));

    // Estelle Charged Shot & Frigid Beam share identical baseline
    assert_eq!(extract_beam(CardId::EstelleChargedShot), extract_beam(CardId::EstelleFrigidBeam));

    // Kai 10-stam bolts
    let kai_bolt_stats = |cid: CardId| match card_def(cid, CardOwner::Striker(RoleSlot::Midfield)).effects[0] {
        CardEffect::SpawnProjectile { count, damage, knockback, .. } => (count, damage, knockback),
        _ => panic!("Expected SpawnProjectile on {:?}", cid),
    };
    assert_eq!(kai_bolt_stats(CardId::KaiMarksmanBolt).1, kai_bolt_stats(CardId::KaiCalledShot).1);
    assert_eq!(kai_bolt_stats(CardId::KaiMarksmanBolt).2, kai_bolt_stats(CardId::KaiCalledShot).2);
}



#[test]
fn burn_drains_percent_max_hp_across_squishy_and_tank_and_combust_matches() {
    os_core::reset_db_to_defaults();
    let mut m = MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette],
        [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Kai],
        9901,
        MatchConfig::default(),
    );
    m.commit_huddle_and_kickoff();
    m.arena.lab_sandbox_mode = true;

    let opp_dubu = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Goalie).unwrap();
    let opp_est = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Midfield).unwrap();
    let est_max = m.arena.strikers[opp_est].derived().max_stagger;
    let dubu_max = m.arena.strikers[opp_dubu].derived().max_stagger;
    assert!(dubu_max > est_max * 1.4, "Dubu max_stagger ({}) must far exceed Estelle ({})", dubu_max, est_max);

    // Apply 2 stacks of Burn for 2.0s to both Estelle and Dubu; step 2.0s of DOT ticks
    m.arena.strikers[opp_est].stagger = est_max;
    m.arena.strikers[opp_dubu].stagger = dubu_max;
    m.arena.strikers[opp_est].add_burn(2.0, 5.0);
    m.arena.strikers[opp_dubu].add_burn(2.0, 5.0);

    let mut evs = Vec::new();
    for step in 0..120 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, step as f32 / 60.0, 45.0, step, &mut evs);
    }

    let est_pct_lost = (est_max - m.arena.strikers[opp_est].stagger) / est_max;
    let dubu_pct_lost = (dubu_max - m.arena.strikers[opp_dubu].stagger) / dubu_max;
    let expected_pct = 2.0 * (os_core::physics_config().burn_max_hp_pct_per_stack * 0.01) * 2.0; // ~0.10
    assert!(
        (est_pct_lost - expected_pct).abs() < 0.01 && (dubu_pct_lost - expected_pct).abs() < 0.01,
        "Burn must drain equal % max HP across squishy Estelle ({:.3}) and tank Dubu ({:.3}), expected {:.3}",
        est_pct_lost,
        dubu_pct_lost,
        expected_pct
    );

    // Also verify Combust deals remaining Burn as % max HP upfront
    let rem_est = m.arena.strikers[opp_est].statuses.iter().find(|s| s.kind == StatusKind::Burn).unwrap().remaining;
    let expected_combust = est_max * (os_core::physics_config().burn_max_hp_pct_per_stack * 0.01) * 2.0 * rem_est;
    let before_stag = m.arena.strikers[opp_est].stagger;
    m.arena.strikers[opp_est].evade_cooldown = 99.0;
    let landed = physics::apply_hit_to_striker_ext(
        &mut m.arena,
        opp_est,
        None,
        0.0,
        0.0,
        Vec2::X,
        false,
        true,
        200,
        &mut evs,
    );
    assert!(landed);
    let dealt = before_stag - m.arena.strikers[opp_est].stagger;
    assert!(
        (dealt - expected_combust).abs() < 2.0,
        "Combust damage ({:.1}) must match remaining % max HP Burn ({:.1})",
        dealt,
        expected_combust
    );
}
