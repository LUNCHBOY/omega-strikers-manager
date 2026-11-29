use glam::Vec2;
use os_core::ai;
use os_core::cards::{card_def, CardId, CardInstance, CardOrigin, CardOwner};
use os_core::match_sim::effective_stamina_cost;
use os_core::physics;
use os_core::{
    apply_match_xp_and_growth, apply_striker_training, apply_team_bonding, ArmedCard, AwakeningId,
    CardPlayOutcome, ClubRoster, EventTag, FocusOrder, MatchConfig, MatchPhase, MatchState,
    MoveTarget, RoleSlot, StatusKind, StrikerId, TeamSide, TrainingActivity, ARENA_HALF_W,
};

fn default_match() -> MatchState {
    MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette],
        [StrikerId::Era, StrikerId::Kai, StrikerId::X],
        1337,
        MatchConfig::default(),
    )
}

fn prepare_deterministic_cast_arena(m: &mut MatchState) {
    m.player_coach.deck.hand.clear();
    m.opponent_coach.deck.hand.clear();
    m.player_coach.queued_card = None;
    m.opponent_coach.queued_card = None;
    for s in &mut m.arena.strikers {
        s.personal_deck.hand.clear();
        s.personal_deck.draw_pile.clear();
        s.personal_deck.discard_pile.clear();
        s.ai_cast_cooldown = 30.0;
    }
    m.phase = MatchPhase::LivePoint { elapsed: 0.0 };
}

#[allow(dead_code)]
fn seed_personal_draw_pile(m: &mut MatchState, team: TeamSide, slot: RoleSlot, count: usize) {
    let deck = &mut m.arena.striker_mut(team, slot).personal_deck;
    for _ in 0..count {
        let uid = deck.next_uid;
        deck.next_uid += 1;
        deck.draw_pile.push(CardInstance::new(
            uid,
            CardId::PowerStrike,
            CardOwner::Striker(slot),
        ));
    }
}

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
fn goalie_reach_gating_and_primary_chaser_positioning() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();

    // Put Core and enemies deep in Opponent half; Goalie must NOT cast MeleeStrike across midfield
    m.arena.core.pos = Vec2::new(360.0, 40.0);
    m.arena.core.vel = Vec2::ZERO;
    for r in RoleSlot::ALL {
        let e = m.arena.striker_mut(TeamSide::Opponent, r);
        if !e.is_ko() {
            e.pos = Vec2::new(420.0, 0.0);
        }
    }
    let goalie = m.arena.striker_mut(TeamSide::Player, RoleSlot::Goalie);
    goalie.pos = Vec2::new(-530.0, 0.0);
    goalie.stamina = 100.0;
    goalie.ai_cast_cooldown = 0.0;
    goalie.armed_cards.clear();
    goalie.personal_deck.hand = vec![CardInstance::new(
        801,
        CardId::BodyCheck,
        CardOwner::Striker(RoleSlot::Goalie),
    )];
    let goalie_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Goalie).unwrap();
    let mut events = Vec::new();
    ai::tick_autonomous_striker_deck(&mut m.arena, goalie_idx, 1.0 / 60.0, 1, &mut events);
    assert!(
        m.arena.strikers[goalie_idx].armed_cards.is_empty(),
        "Goalie must not arm melee cards for targets past midfield"
    );

    // Primary field chaser approaches Core cleanly without Scoring bias_x overshoot
    let striker_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    m.arena.strikers[striker_idx].pos = Vec2::new(-80.0, 0.0);
    m.arena.strikers[striker_idx].focus_order = FocusOrder::Scoring;
    m.arena.strikers[striker_idx].armed_cards.clear();
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Midfield).pos = Vec2::new(-400.0, 220.0);
    m.arena.core.pos = Vec2::new(20.0, 0.0);
    m.arena.core.vel = Vec2::ZERO;

    let (desired_vel, _) = ai::compute_striker_ai(&m.arena, striker_idx);
    assert!(
        desired_vel.x > 0.0,
        "Primary Core chaser behind Core must move toward behind-Core pocket without overshooting past it"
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
    assert!((m.arena.strikers[mid_idx].stamina - 17.0).abs() < 1e-3);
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
fn targeted_move_positions_toward_chosen_target_or_fires_as_close_as_possible() {
    // Case A: Juliette targets Rival Striker (Estelle) 280px away even though Core is nearby ->
    // Juliette sprints toward Estelle, gets into Fiery Fist reach, and damages Estelle!
    let mut m_a = default_match();
    prepare_deterministic_cast_arena(&mut m_a);
    m_a.arena.core.pos = Vec2::new(-100.0, -300.0);
    m_a.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(0.0, 0.0);
    m_a.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(280.0, 0.0);
    let estelle_start_stag = m_a.arena.striker(TeamSide::Opponent, RoleSlot::Striker).stagger;

    m_a.arena
        .striker_mut(TeamSide::Player, RoleSlot::Striker)
        .armed_cards
        .push(ArmedCard {
            card_id: CardId::JulietteFirePunch,
            target: MoveTarget::Striker {
                team: TeamSide::Opponent,
                slot: RoleSlot::Striker,
            },
        });

    let mut ev = Vec::new();
    for i in 0..108 {
        let elapsed = i as f32 / 60.0;
        physics::step_physics(&mut m_a.arena, 1.0 / 60.0, elapsed, 1.8, 1, &mut ev);
    }

    assert!(
        m_a.arena.striker(TeamSide::Player, RoleSlot::Striker).armed_cards.is_empty(),
        "armed Fire Punch should have fired once in range"
    );
    assert!(
        m_a.arena.striker(TeamSide::Opponent, RoleSlot::Striker).stagger < estelle_start_stag,
        "chosen Rival Striker must take stagger damage from targeted Fire Punch"
    );

    // Case B: Unreachable target across arena (1100px away) -> slow Striker spends step moving
    // as close as possible toward Core, then fires Fire Punch near the end of the step!
    let mut m_b = default_match();
    prepare_deterministic_cast_arena(&mut m_b);
    m_b.arena.striker_mut(TeamSide::Player, RoleSlot::Goalie).pos = Vec2::new(-640.0, 180.0);
    for r in RoleSlot::ALL {
        let opp = m_b.arena.striker_mut(TeamSide::Opponent, r);
        opp.pos = Vec2::new(700.0, 200.0);
        opp.strike_cooldown = 3.0;
    }
    m_b.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).base_stats.speed = 25.0;
    m_b.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(-550.0, 0.0);
    m_b.arena.core.pos = Vec2::new(550.0, 0.0);
    m_b.arena.core.vel = Vec2::ZERO;
    m_b.arena
        .striker_mut(TeamSide::Player, RoleSlot::Striker)
        .armed_cards
        .push(ArmedCard {
            card_id: CardId::JulietteFirePunch,
            target: MoveTarget::Core,
        });

    for i in 0..108 {
        let elapsed = i as f32 / 60.0;
        physics::step_physics(&mut m_b.arena, 1.0 / 60.0, elapsed, 1.8, 1, &mut ev);
    }

    assert!(
        m_b.arena.striker(TeamSide::Player, RoleSlot::Striker).pos.x > -250.0,
        "striker must sprint closer toward distant target"
    );
    assert!(
        m_b.arena.striker(TeamSide::Player, RoleSlot::Striker).armed_cards.is_empty(),
        "striker must still fire as close as they got before step ends"
    );
}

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
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).armed_cards = vec![ArmedCard {
        card_id: CardId::JulietteFlurry,
        target: rival_striker,
    }];
    m.simulate_seconds_headless(0.6);
    let after_flurry_tempo = m.arena.striker(TeamSide::Player, RoleSlot::Striker).status_stacks(StatusKind::Tempo);
    assert!(
        after_flurry_tempo >= before_flurry_tempo + 2.0,
        "Flurry landing both punches and 360 roundhouse must add +2 Tempo ({} -> {})",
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
            card_id: CardId::KaiCallThePlay,
            target: ally_target,
        },
        ArmedCard {
            card_id: CardId::KaiSpotlightRally,
            target: MoveTarget::None,
        },
        ArmedCard {
            card_id: CardId::KaiGrandFinale,
            target: enemy_target,
        },
    ];
    m.simulate_seconds_headless(1.8);

    assert!(
        m.arena
            .striker(TeamSide::Player, RoleSlot::Midfield)
            .has_status(StatusKind::Haste),
        "Kai Call The Play must Haste targeted ally"
    );
    let rival_after_finale = m.arena.striker(TeamSide::Opponent, RoleSlot::Striker).stagger;
    let rival_max = m
        .arena
        .striker(TeamSide::Opponent, RoleSlot::Striker)
        .derived()
        .max_stagger;
    assert!(
        rival_after_finale < rival_max - 220.0,
        "Grand Finale buffed-ally scaling must deal heavy stagger damage"
    );

    // 2. Burn & Close-Range Berserker follow-up
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(0.0, 0.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).stamina = 100.0;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(75.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).stagger = rival_max;
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).ko_timer = 0.0;
    m.arena
        .striker_mut(TeamSide::Player, RoleSlot::Striker)
        .armed_cards = vec![
        ArmedCard {
            card_id: CardId::KaiScorchingBolt,
            target: enemy_target,
        },
        ArmedCard {
            card_id: CardId::KaiBackstepBurst,
            target: enemy_target,
        },
    ];
    m.simulate_seconds_headless(1.8);

    let rival = m.arena.striker(TeamSide::Opponent, RoleSlot::Striker);
    assert!(
        rival.status_stacks(StatusKind::Burn) > 0.0,
        "Kai Scorching Bolt must apply Burn stacks"
    );
}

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

#[test]
fn estelle_sniper_and_ice_queen_kits_execute_cleanly() {
    use os_core::{ReflectionPrism, StealthMine};

    // Part 1: Estelle Sniper — Charged Shot (+TakeAim), Warp Shot (warp + landing Charged Shot),
    // Reflection Prism (bend + 2x range), and Mine (stealth fade + walk-over knockback explosion)
    let mut m = MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Era, StrikerId::Estelle],
        [StrikerId::Kai, StrikerId::X, StrikerId::Juliette],
        1010,
        MatchConfig::default(),
    );
    prepare_deterministic_cast_arena(&mut m);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Goalie).pos = Vec2::new(-680.0, 320.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Midfield).pos = Vec2::new(-680.0, -320.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Goalie).pos = Vec2::new(690.0, 340.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield).pos = Vec2::new(690.0, -340.0);
    m.arena.core.pos = Vec2::new(-650.0, -350.0);
    m.arena.core.vel = Vec2::ZERO;

    let rival_idx = m
        .arena
        .striker_index(TeamSide::Opponent, RoleSlot::Striker)
        .unwrap();
    let rival_target = MoveTarget::Striker {
        team: TeamSide::Opponent,
        slot: RoleSlot::Striker,
    };

    // 1a. Reflection Prism + Charged Shot bends off prism and hits target > 1250px away (doubling 960 -> 1920 range)
    {
        let est = m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker);
        est.pos = Vec2::new(-520.0, -240.0);
        est.facing = Vec2::X;
        est.stamina = 100.0;
        est.personal_deck.hand.clear();
    }
    let prism_pos = Vec2::new(-120.0, -240.0);
    let distant_enemy_pos = Vec2::new(640.0, 140.0); // 1221px direct distance (> 960px base range!), off-axis up-right
    {
        let riv = &mut m.arena.strikers[rival_idx];
        riv.pos = distant_enemy_pos;
        riv.vel = Vec2::ZERO;
        riv.knockback_vel = Vec2::ZERO;
        riv.hitstun_timer = 1.8;
        riv.stamina = 0.0;
        riv.statuses.clear();
        riv.stagger = riv.derived().max_stagger;
    }
    let u_in = (prism_pos - Vec2::new(-520.0, -240.0)).normalize();
    let u_out = (distant_enemy_pos - prism_pos).normalize();
    m.arena.reflection_prisms.push(ReflectionPrism {
        id: 777,
        owner_team: TeamSide::Player,
        owner_slot: RoleSlot::Striker,
        pos: prism_pos,
        facet_normal: (u_out - u_in).normalize(),
        out_dir: u_out,
        radius: 32.0,
        remaining: 8.0,
        max_duration: 9.0,
    });
    let riv_pre_prism = m.arena.strikers[rival_idx].stagger;
    let est_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    physics::fire_charged_or_laser_beam(
        &mut m.arena,
        est_idx,
        CardId::EstelleChargedShot,
        u_in,
        960.0,
        30.0,
        125.0,
        245.0,
        920.0,
        Default::default(),
        true,
        1,
        &mut m.events,
    );
    assert!(
        m.events.iter().any(|e| e.message.contains("PRISM REFRACT")),
        "Shooting Reflection Prism with Charged Shot must refract it"
    );
    assert!(
        m.arena.strikers[rival_idx].stagger < riv_pre_prism - 80.0,
        "Refracted Charged Shot must double range to hit distant target ({} -> {})",
        riv_pre_prism,
        m.arena.strikers[rival_idx].stagger
    );

    // 1b. Warp Shot warps toward area, enters pending_landing_shot aim, and fires Charged Shot upon landing
    m.arena.reflection_prisms.clear();
    {
        let riv = &mut m.arena.strikers[rival_idx];
        riv.pos = Vec2::new(220.0, 40.0);
        riv.vel = Vec2::ZERO;
        riv.knockback_vel = Vec2::ZERO;
        riv.hitstun_timer = 1.6;
        riv.stagger = riv.derived().max_stagger;
        riv.statuses.clear();
    }
    let riv_pre_warp = m.arena.strikers[rival_idx].stagger;
    let est_start = Vec2::new(-300.0, -60.0);
    {
        let est = m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker);
        est.pos = est_start;
        est.stamina = 100.0;
        est.queued_take_aim_charge = 100.0;
        est.armed_cards = vec![ArmedCard {
            card_id: CardId::EstelleWarpShot,
            target: rival_target,
        }];
    }
    m.simulate_seconds_headless(0.95);
    assert!(
        m.arena.striker(TeamSide::Player, RoleSlot::Striker).pos.distance(est_start) > 100.0,
        "Warp Shot must teleport Estelle from her origin"
    );
    assert!(
        m.arena.strikers[rival_idx].stagger < riv_pre_warp - 140.0,
        "Warp Shot must fire aCharged Shot upon landing ({} -> {})",
        riv_pre_warp,
        m.arena.strikers[rival_idx].stagger
    );

    // 1c. Mine places stealth floor mine that fades invisible and knocks back on walk-over
    m.arena.stealth_mines.push(StealthMine {
        id: 888,
        owner_team: TeamSide::Player,
        owner_slot: RoleSlot::Striker,
        pos: Vec2::new(100.0, 0.0),
        trigger_radius: 44.0,
        blast_radius: 128.0,
        damage: 145.0,
        knockback: 420.0,
        core_speed: 880.0,
        elapsed: 0.0,
        stealth_fade_secs: 0.65,
        remaining: 14.0,
    });
    {
        let riv = &mut m.arena.strikers[rival_idx];
        riv.pos = Vec2::new(260.0, 0.0);
        riv.vel = Vec2::ZERO;
        riv.knockback_vel = Vec2::ZERO;
        riv.hitstun_timer = 1.2;
    }
    m.simulate_seconds_headless(0.8);
    assert!(
        m.arena.stealth_mines[0].elapsed >= m.arena.stealth_mines[0].stealth_fade_secs,
        "Mine must transition to stealth within stealth_fade_secs"
    );
    {
        let riv = &mut m.arena.strikers[rival_idx];
        riv.pos = Vec2::new(105.0, 0.0);
        riv.knockback_vel = Vec2::ZERO;
        riv.stagger = riv.derived().max_stagger;
    }
    let pre_mine_stag = m.arena.strikers[rival_idx].stagger;
    m.simulate_seconds_headless(0.15);
    assert!(
        m.arena.stealth_mines.is_empty()
            && m.events.iter().any(|e| e.message.contains("MINE DETONATED"))
            && m.arena.strikers[rival_idx].stagger < pre_mine_stag
            && m.arena.strikers[rival_idx].knockback_vel.length() > 150.0,
        "Walking over a Stealth Mine must detonate it with damage and knockback"
    );

    // Part 2: Ice Queen — Chill (-10% move speed/stack), 5 stacks = 5.0s Frozen, cumulative damage break,
    // Frigid Beam (1 Chill), Ice Warp (origin + landing Chill AoE), Fan of Ice (2x6 shards), Frost Lance (first target + high KB vs Frozen, 0 Chill)
    m.arena.strikers[rival_idx].statuses.clear();
    let spd_0 = m.arena.strikers[rival_idx].derived().move_speed;
    assert!(!m.arena.strikers[rival_idx].add_chill(1.0, 6.0, 5.0));
    let spd_1 = m.arena.strikers[rival_idx].derived().move_speed;
    assert!((spd_1 / spd_0 - 0.90).abs() < 0.02, "1 Chill stack must reduce speed by 10% (ratio={})", spd_1 / spd_0);
    assert!(!m.arena.strikers[rival_idx].add_chill(3.0, 6.0, 5.0));
    let spd_4 = m.arena.strikers[rival_idx].derived().move_speed;
    assert!((spd_4 / spd_0 - 0.60).abs() < 0.02, "4 Chill stacks must reduce speed by 40% (ratio={})", spd_4 / spd_0);

    // 5th stack via Frigid Beam Freezes target for 5.0 seconds
    {
        let est = m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker);
        est.pos = Vec2::new(-220.0, 0.0);
        est.stamina = 100.0;
        est.armed_cards = vec![ArmedCard {
            card_id: CardId::EstelleFrigidBeam,
            target: rival_target,
        }];
    }
    {
        let riv = &mut m.arena.strikers[rival_idx];
        riv.pos = Vec2::new(60.0, 0.0);
        riv.vel = Vec2::ZERO;
        riv.knockback_vel = Vec2::ZERO;
        riv.hitstun_timer = 1.2;
        riv.stamina = 0.0;
        riv.stagger = riv.derived().max_stagger;
    }
    m.simulate_seconds_headless(0.55);
    assert!(
        m.arena.strikers[rival_idx].has_status(StatusKind::Frozen),
        "Reaching 5 Chill stacks must trigger Frozen"
    );
    let frz_rem = m
        .arena.strikers[rival_idx]
        .statuses
        .iter()
        .find(|s| s.kind == StatusKind::Frozen)
        .map(|s| s.remaining)
        .unwrap_or(0.0);
    assert!(frz_rem > 4.2, "Freeze duration must be ~5.0s (got {:.2})", frz_rem);

    // One ability hit (~135 dmg) must NOT break Freeze early, while 3 hits (> 360) break it early!
    m.arena.strikers[rival_idx].stagger = m.arena.strikers[rival_idx].derived().max_stagger;
    m.arena.strikers[rival_idx].statuses.retain(|s| s.kind == StatusKind::Frozen);
    m.arena.strikers[rival_idx].frozen_break_hp = 360.0;
    physics::apply_hit_to_striker(&mut m.arena, rival_idx, Some((TeamSide::Player, RoleSlot::Striker)), 125.0, 120.0, Vec2::X, false, 10, &mut m.events);
    assert!(
        m.arena.strikers[rival_idx].has_status(StatusKind::Frozen),
        "A single ability hit (125 dmg) must NOT break Freeze early"
    );
    physics::apply_hit_to_striker(&mut m.arena, rival_idx, Some((TeamSide::Player, RoleSlot::Striker)), 135.0, 120.0, Vec2::X, false, 11, &mut m.events);
    physics::apply_hit_to_striker(&mut m.arena, rival_idx, Some((TeamSide::Player, RoleSlot::Striker)), 135.0, 120.0, Vec2::X, false, 12, &mut m.events);
    assert!(
        !m.arena.strikers[rival_idx].has_status(StatusKind::Frozen),
        "Taking ~3 abilities worth of cumulative damage must break Freeze early"
    );

    // Frost Lance: narrow stab hits ONLY the first target, applies 0 Chill, and inflicts high KB on Frozen target
    let mid_idx = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Midfield).unwrap();
    {
        let est = m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker);
        est.pos = Vec2::new(-100.0, 0.0);
        est.stamina = 100.0;
    }
    {
        let riv = &mut m.arena.strikers[rival_idx];
        riv.pos = Vec2::new(-10.0, 0.0);
        riv.vel = Vec2::ZERO;
        riv.knockback_vel = Vec2::ZERO;
        riv.statuses.clear();
        riv.add_status(StatusKind::Frozen, 5.0, 1.0);
        riv.stagger = riv.derived().max_stagger;
    }
    {
        let behind = &mut m.arena.strikers[mid_idx];
        behind.pos = Vec2::new(60.0, 0.0); // directly behind first target inside 195px reach
        behind.vel = Vec2::ZERO;
        behind.knockback_vel = Vec2::ZERO;
        behind.statuses.clear();
        behind.stagger = behind.derived().max_stagger;
    }
    let behind_pre = m.arena.strikers[mid_idx].stagger;
    physics::execute_frost_lance_stab(
        &mut m.arena,
        est_idx,
        CardId::EstelleFrostLance,
        Vec2::X,
        195.0,
        24.0,
        145.0,
        310.0,
        660.0,
        910.0,
        20,
        &mut m.events,
    );
    assert!(
        m.arena.strikers[rival_idx].knockback_vel.length() > 600.0,
        "Frost Lance on Frozen target must inflict high knockback (got {:.1})",
        m.arena.strikers[rival_idx].knockback_vel.length()
    );
    assert_eq!(
        m.arena.strikers[rival_idx].status_stacks(StatusKind::Chill),
        0.0,
        "Frost Lance must not apply Chill"
    );
    assert!(
        (m.arena.strikers[mid_idx].stagger - behind_pre).abs() < 1.0,
        "Frost Lance must hit only the first target in the stab"
    );

    // Fan of Ice: fires 2 sequential waves of 6 ice shards across the map, each applying 1 Chill
    {
        let est = m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker);
        est.pos = Vec2::new(-500.0, 0.0);
        est.stamina = 100.0;
        est.pending_burst_shots.clear();
        est.armed_cards = vec![ArmedCard {
            card_id: CardId::EstelleFanOfIce,
            target: MoveTarget::Core,
        }];
    }
    m.arena.projectiles.clear();
    m.arena.core.pos = Vec2::new(500.0, 0.0);
    m.simulate_seconds_headless(0.55);
    let wave1_shards = m
        .arena
        .projectiles
        .iter()
        .filter(|p| p.card_id == CardId::EstelleFanOfIce)
        .count();
    let queued_wave2 = m
        .arena
        .striker(TeamSide::Player, RoleSlot::Striker)
        .pending_burst_shots
        .iter()
        .filter(|b| b.card_id == CardId::EstelleFanOfIce)
        .count();
    assert_eq!(wave1_shards, 6, "Fan of Ice wave 1 must fire 6 shards (got {})", wave1_shards);
    assert_eq!(queued_wave2, 6, "Fan of Ice must queue wave 2 with 6 shards (got {})", queued_wave2);
    m.simulate_seconds_headless(0.25);
    let total_shards = m
        .arena
        .projectiles
        .iter()
        .filter(|p| p.card_id == CardId::EstelleFanOfIce)
        .count();
    assert!(total_shards >= 10, "Both waves of Fan of Ice shards must cross the pitch (got {})", total_shards);

    // Ice Warp: blasts origin AoE (+1 Chill) AND landing AoE (+1 Chill)
    {
        let est = m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker);
        est.pos = Vec2::new(-220.0, 0.0);
        est.stamina = 100.0;
        est.pending_burst_shots.clear();
        est.armed_cards = vec![ArmedCard {
            card_id: CardId::EstelleIceWarp,
            target: MoveTarget::Striker {
                team: TeamSide::Opponent,
                slot: RoleSlot::Midfield,
            },
        }];
    }
    {
        let riv = &mut m.arena.strikers[rival_idx]; // near origin (-220, 0)
        riv.pos = Vec2::new(-160.0, 10.0);
        riv.statuses.clear();
        riv.hitstun_timer = 1.2;
        riv.knockback_vel = Vec2::ZERO;
    }
    {
        let mid = &mut m.arena.strikers[mid_idx]; // at landing target (+60, 0)
        mid.pos = Vec2::new(60.0, 0.0);
        mid.statuses.clear();
        mid.hitstun_timer = 1.2;
        mid.knockback_vel = Vec2::ZERO;
    }
    m.simulate_seconds_headless(0.6);
    assert!(
        m.arena.strikers[rival_idx].status_stacks(StatusKind::Chill) >= 1.0
            && m.arena.strikers[mid_idx].status_stacks(StatusKind::Chill) >= 1.0,
        "Ice Warp must apply Chill AoE at both origin and landing points"
    );
}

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
fn goalie_blocks_and_saves_fast_core_shots_without_tunneling() {
    // 1. Active Basic Strike (strike_cooldown = 0.0): 1280 px/s shot at Goalie Dubu must NEVER tunnel past active Strike
    {
        let mut m = MatchState::new_seeded(
            [StrikerId::Dubu, StrikerId::Era, StrikerId::Juliette],
            [StrikerId::Dubu, StrikerId::X, StrikerId::Estelle],
            404,
            MatchConfig::default(),
        );
        m.arena.unlock_goal_immediately(TeamSide::Player);
        m.arena.striker_mut(TeamSide::Player, RoleSlot::Goalie).pos = Vec2::new(-680.0, 0.0);
        m.arena
            .striker_mut(TeamSide::Player, RoleSlot::Goalie)
            .strike_cooldown = 0.0;
        m.arena.core.pos = Vec2::new(-480.0, 0.0);
        m.arena.core.vel = Vec2::new(-1280.0, 0.0);
        m.arena.core.last_touched_by = Some((TeamSide::Opponent, RoleSlot::Striker));
        prepare_deterministic_cast_arena(&mut m);

        m.simulate_seconds_headless(1.8);

        assert_eq!(
            m.arena.opponent_score, 0,
            "1280 px/s shot directly at Goalie Dubu (cd=0.0) must NEVER tunnel into goal"
        );
        assert!(
            m.arena
                .striker(TeamSide::Player, RoleSlot::Goalie)
                .contribution
                .saves
                >= 1,
            "Goalie Dubu (cd=0.0) must register a Save event when striking the shot"
        );
    }

    // 2. Omega Strikers body phasing: when Strike is on cooldown, Core passes cleanly through player bodies
    //    and cannot be body-blocked or pinned in a corner by a player standing over it.
    {
        let mut m = MatchState::new_seeded(
            [StrikerId::Dubu, StrikerId::Era, StrikerId::Juliette],
            [StrikerId::Dubu, StrikerId::X, StrikerId::Estelle],
            405,
            MatchConfig::default(),
        );
        m.arena.unlock_goal_immediately(TeamSide::Player);
        prepare_deterministic_cast_arena(&mut m);
        for s in &mut m.arena.strikers {
            s.pos = Vec2::new(400.0, 300.0);
            s.strike_cooldown = 3.0;
        }
        let g_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Goalie).unwrap();
        m.arena.strikers[g_idx].pos = Vec2::new(-520.0, 0.0);
        m.arena.core.pos = Vec2::new(-460.0, 0.0);
        m.arena.core.vel = Vec2::new(-1200.0, 0.0);

        let mut ev = Vec::new();
        for i in 0..8 {
            physics::step_physics(&mut m.arena, 1.0 / 60.0, i as f32 / 60.0, 5.0, i + 1, &mut ev);
        }
        assert!(
            m.arena.core.pos.x < -545.0 && m.arena.core.vel.x < -900.0,
            "Core must phase cleanly through player body on Strike cooldown (pos={:?}, vel={:?})",
            m.arena.core.pos,
            m.arena.core.vel
        );

        // Corner pinning check: player standing right on corner Core must not trap or stop its wall rebound
        let corner_pos = Vec2::new(ARENA_HALF_W - 28.0, os_core::ARENA_HALF_H - 28.0);
        m.arena.strikers[g_idx].pos = corner_pos;
        m.arena.strikers[g_idx].vel = Vec2::ZERO;
        m.arena.core.pos = corner_pos;
        m.arena.core.vel = Vec2::new(420.0, 380.0);
        for i in 0..12 {
            physics::step_physics(&mut m.arena, 1.0 / 60.0, i as f32 / 60.0, 5.0, 20 + i, &mut ev);
        }
        assert!(
            m.arena.core.vel.x < -200.0 && m.arena.core.vel.y < -200.0 && m.arena.core.pos.x < ARENA_HALF_W - 60.0,
            "Corner Core overlapped by a player must rebound cleanly instead of getting pinned (pos={:?}, vel={:?})",
            m.arena.core.pos,
            m.arena.core.vel
        );
    }
}

#[test]
fn goalie_defends_alive_goal_gates_then_drops_to_goal_line_when_unlocked() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    let goalie_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Goalie).unwrap();

    // Stage A (2 gates alive): Goalie guards in front of x = -615 barriers
    m.arena.core.pos = Vec2::new(-180.0, 120.0);
    m.arena.core.vel = Vec2::new(-420.0, 40.0);
    let (vel_a, _) = ai::compute_striker_ai(&m.arena, goalie_idx);
    let _ = vel_a;
    for _ in 0..45 {
        m.step_real_time(1.0 / 60.0);
    }
    let gx_stage_a = m.arena.strikers[goalie_idx].pos.x;
    assert!(
        gx_stage_a > -595.0,
        "With Goal Gates alive, Goalie must guard in front of barriers (got x={:.1})",
        gx_stage_a
    );

    // Stage A (1 gate alive): Break top gate (y = -155), keep bottom gate (y = +155)
    for b in &mut m.arena.barriers {
        if b.team == TeamSide::Player && b.pos.y < 0.0 {
            b.alive = false;
        }
    }
    m.arena.core.pos = Vec2::new(100.0, 0.0);
    m.arena.core.vel = Vec2::ZERO;
    for _ in 0..60 {
        m.step_real_time(1.0 / 60.0);
    }
    assert!(
        m.arena.strikers[goalie_idx].pos.y > 40.0,
        "When only one Goal Gate remains alive at +155, Goalie must shift to defend it (got y={:.1})",
        m.arena.strikers[goalie_idx].pos.y
    );

    // Stage B (0 gates alive): Unlock goal -> Goalie drops back toward goal line crease
    for b in &mut m.arena.barriers {
        if b.team == TeamSide::Player {
            b.alive = false;
        }
    }
    for _ in 0..75 {
        m.step_real_time(1.0 / 60.0);
    }
    let gx_stage_b = m.arena.strikers[goalie_idx].pos.x;
    assert!(
        gx_stage_b < -675.0,
        "Once both Goal Gates break, Goalie must drop back to the goal line crease (got x={:.1})",
        gx_stage_b
    );
}

#[test]
fn strikers_never_pass_or_deflect_core_backward_toward_own_goal() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    let own_goal = Vec2::new(-ARENA_HALF_W, 0.0);

    // 1. Core behind enemy Goal Barriers (x = 700 > 615): shot vector must NEVER point -X toward own goal
    m.arena.core.pos = Vec2::new(700.0, -40.0);
    let shot_behind_barrier = ai::choose_best_core_shot_dir(
        &m.arena,
        TeamSide::Player,
        RoleSlot::Striker,
        m.arena.core.pos,
        own_goal,
    );
    assert!(
        shot_behind_barrier.x >= 0.25,
        "Shot when Core is behind enemy barrier must stay forward (got {:?})",
        shot_behind_barrier
    );

    // 2. Field player on strike_cooldown running backward from upfield hits front of Core -> no own-goal kick!
    let s_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    m.arena.strikers[s_idx].strike_cooldown = 1.0;
    m.arena.strikers[s_idx].pos = Vec2::new(100.0, 0.0);
    m.arena.strikers[s_idx].vel = Vec2::new(-400.0, 0.0);
    m.arena.core.pos = Vec2::new(62.0, 2.0);
    m.arena.core.vel = Vec2::new(260.0, 0.0);
    let mut ev = Vec::new();
    physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.5, 1.8, 1, &mut ev);
    assert!(
        m.arena.core.vel.x >= -10.0,
        "Field player running back past Core must never deflect Core toward own goal (vel={:?})",
        m.arena.core.vel
    );

    // 3. Upfield Striker with armed Core-targeted ability wraps goal-side before casting instead of shooting backward
    m.arena.core.pos = Vec2::new(40.0, 0.0);
    m.arena.core.vel = Vec2::ZERO;
    m.arena.strikers[s_idx].pos = Vec2::new(145.0, 0.0);
    m.arena.strikers[s_idx].vel = Vec2::ZERO;
    m.arena.strikers[s_idx].stamina = 100.0;
    m.arena.strikers[s_idx].windup_card = None;
    m.arena.strikers[s_idx].armed_cards = vec![ArmedCard {
        card_id: CardId::JulietteFirePunch,
        target: MoveTarget::Core,
    }];
    let (steer_vel, _) = ai::compute_striker_ai(&m.arena, s_idx);
    assert!(
        steer_vel.x < 0.0,
        "Upfield Striker armed with Core attack must wrap back behind Core first (steer_vel={:?})",
        steer_vel
    );
    ai::try_trigger_armed_cards(&mut m.arena, s_idx, 1.0 / 60.0, 2, &mut ev);
    assert!(
        m.arena.strikers[s_idx].windup_card.is_none(),
        "Upfield Striker must not trigger a Core-targeted attack backward toward own goal"
    );
}

#[test]
fn attacks_always_move_core_along_attack_direction() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    prepare_deterministic_cast_arena(&mut m);
    for s in &mut m.arena.strikers {
        s.pos = Vec2::new(-640.0, -340.0);
        s.strike_cooldown = 5.0;
    }

    let s_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    let mut ev = Vec::new();

    // 1. SpawnProjectile hitting Core at angled, -Y, and -X vectors moves Core along proj.vel
    for raw_dir in [
        Vec2::new(0.6, -0.8),
        Vec2::NEG_Y,
        Vec2::new(-0.8, 0.6),
    ] {
        let dir = raw_dir.normalize();
        m.arena.core.pos = Vec2::new(100.0, 0.0);
        m.arena.core.vel = Vec2::ZERO;
        m.arena.strikers[s_idx].pos = Vec2::new(-600.0, -340.0);
        m.arena.projectiles.clear();
        let pid = m.arena.alloc_id();
        m.arena.projectiles.push(os_core::Projectile {
            id: pid,
            card_id: CardId::PiercingShot,
            owner_team: TeamSide::Player,
            owner_slot: RoleSlot::Striker,
            pos: m.arena.core.pos - dir * 10.0,
            vel: dir * 900.0,
            radius: 18.0,
            remaining: 0.5,
            damage: 120.0,
            knockback: 260.0,
            core_speed: 880.0,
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
            split_wall_ids: Vec::new(),
            buffed_allies: Vec::new(),
            hit_enemies: Vec::new(),
        });
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.2, 45.0, 1, &mut ev);
        let out_dir = m.arena.core.vel.normalize_or_zero();
        assert!(
            out_dir.dot(dir) > 0.99,
            "Projectile hitting Core along {:?} must move Core in same direction (got {:?})",
            dir,
            m.arena.core.vel
        );
    }

    // 2. Directional MeleeStrike & InstantBeam move Core strictly along cast_dir (even backward/downward)
    let melee_dir = Vec2::new(-0.6, -0.8).normalize();
    m.arena.strikers[s_idx].pos = Vec2::new(120.0, 80.0);
    m.arena.core.pos = m.arena.strikers[s_idx].pos + melee_dir * 45.0;
    m.arena.core.vel = Vec2::ZERO;
    physics::execute_melee_with_mod(
        &mut m.arena,
        s_idx,
        melee_dir,
        120.0,
        45.0,
        100.0,
        240.0,
        820.0,
        false,
        Default::default(),
        2,
        &mut ev,
    );
    assert!(
        m.arena.core.vel.normalize_or_zero().dot(melee_dir) > 0.99,
        "Directional MeleeStrike along {:?} must drive Core along cast dir (got {:?})",
        melee_dir,
        m.arena.core.vel
    );

    let est_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Midfield).unwrap();
    let beam_aim = Vec2::new(-40.0, -160.0);
    m.arena.strikers[est_idx].pos = Vec2::new(140.0, 90.0);
    let beam_dir = (beam_aim - m.arena.strikers[est_idx].pos).normalize();
    m.arena.core.pos = m.arena.strikers[est_idx].pos + beam_dir * 160.0;
    m.arena.core.vel = Vec2::ZERO;
    os_core::execute_striker_card_in_lab(
        &mut m.arena,
        est_idx,
        CardId::PiercingShot,
        MoveTarget::Core,
        Some(beam_aim),
        3,
        &mut ev,
    );
    assert!(
        m.arena.core.vel.normalize_or_zero().dot(beam_dir) > 0.99,
        "InstantBeam aimed along {:?} must drive Core down beam line (got {:?})",
        beam_dir,
        m.arena.core.vel
    );

    // 3. DashHit moves Core strictly along dash.dir
    let dash_dir = Vec2::new(-0.35, 0.9367).normalize();
    m.arena.strikers[s_idx].pos = Vec2::new(60.0, -40.0);
    m.arena.core.pos = m.arena.strikers[s_idx].pos + dash_dir * 12.0;
    m.arena.core.vel = Vec2::ZERO;
    m.arena.strikers[s_idx].active_dash = Some(os_core::DashMotion {
        card_id: CardId::DubuQuickRoll,
        card_uid: None,
        dir: dash_dir,
        speed: 900.0,
        remaining_distance: 160.0,
        total_distance: 160.0,
        lateral_weave: 0.0,
        vault_height: 0.0,
        hits: 1,
        damage: 80.0,
        knockback: 220.0,
        core_speed: 860.0,
        burn_on_hit: 0.0,
        ignite_core: false,
        spin_core: false,
        combo_payoff_min: 0,
        phase_through: false,
        stop_on_first_hit: false,
        tempo_gain_on_hit: 0,
        tempo_self_draw_req: 0,
        swap_stance_after: false,
        granted_tempo: false,
        hit_enemies: Vec::new(),
        hit_core: false,
    });
    physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.3, 45.0, 4, &mut ev);
    assert!(
        m.arena.core.vel.normalize_or_zero().dot(dash_dir) > 0.99,
        "DashHit moving along {:?} must launch Core along dash.dir (got {:?})",
        dash_dir,
        m.arena.core.vel
    );

    // 4. Radial MeleeStrike / LeapSlam moves Core radially away from blast center
    m.arena.strikers[s_idx].active_dash = None;
    m.arena.strikers[s_idx].pos = Vec2::new(80.0, 50.0);
    m.arena.core.pos = Vec2::new(20.0, -10.0);
    m.arena.core.vel = Vec2::ZERO;
    let expected_radial = (m.arena.core.pos - m.arena.strikers[s_idx].pos).normalize();
    physics::execute_melee_with_mod(
        &mut m.arena,
        s_idx,
        Vec2::X,
        140.0,
        140.0,
        140.0,
        320.0,
        880.0,
        true,
        Default::default(),
        5,
        &mut ev,
    );
    assert!(
        m.arena.core.vel.normalize_or_zero().dot(expected_radial) > 0.99,
        "Radial slam must push Core radially along {:?} (got {:?})",
        expected_radial,
        m.arena.core.vel
    );
}

#[test]
fn goalie_movement_ability_anticipates_fast_angled_core_shot_instead_of_whiffing() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    prepare_deterministic_cast_arena(&mut m);

    // Goal is open (both barriers broken); Goalie sits at center (-708, 0) while a fast angled shot flies toward (-708, -140)
    m.arena.unlock_goal_immediately(TeamSide::Player);
    let g_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Goalie).unwrap();
    m.arena.strikers[g_idx].pos = Vec2::new(-708.0, 20.0);
    m.arena.strikers[g_idx].stamina = 100.0;
    m.arena.strikers[g_idx].strike_cooldown = 0.0;

    // Move field strikers away so Goalie makes an isolated save
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Midfield).pos = Vec2::new(200.0, 300.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(250.0, -300.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(400.0, 300.0);

    // Fast incoming shot from (-250, -35) toward lower corner (-708, -155)
    m.arena.core.pos = Vec2::new(-250.0, -35.0);
    m.arena.core.vel = Vec2::new(-820.0, -215.0);

    // Goalie receives a movement card (DubuQuickRoll) — must anticipate & intercept at (-708, -155) and NOT let it score
    let q_def = card_def(CardId::DubuQuickRoll, CardOwner::Striker(RoleSlot::Goalie));
    assert!(
        ai::goalie_movement_intercept(&m.arena, TeamSide::Player, &q_def).is_some(),
        "Goalie movement intercept must engage for fast angled open-goal shot"
    );
    m.arena.strikers[g_idx].armed_cards.push(ArmedCard {
        card_id: CardId::DubuQuickRoll,
        target: MoveTarget::Core,
    });

    m.simulate_seconds_headless(1.2);
    assert_eq!(
        m.arena.opponent_score, 0,
        "Predictive Goalie movement save must intercept fast angled shot instead of whiffing into goal"
    );
    assert!(
        m.arena.strikers[g_idx].contribution.saves >= 1 || m.arena.core.vel.x > 0.0,
        "Goalie must redirect Core out of own net (saves={}, core.vel={:?})",
        m.arena.strikers[g_idx].contribution.saves,
        m.arena.core.vel
    );
}

#[test]
fn ai_leads_moving_core_and_moving_enemies_across_windup_and_projectile_flight() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    prepare_deterministic_cast_arena(&mut m);

    for s in &mut m.arena.strikers {
        s.pos = Vec2::new(620.0, 320.0);
        s.strike_cooldown = 3.0;
    }
    let e_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Midfield).unwrap();
    m.arena.strikers[e_idx].pos = Vec2::new(-180.0, -220.0);
    m.arena.strikers[e_idx].stamina = 100.0;
    m.arena.core.pos = Vec2::new(140.0, -160.0);
    m.arena.core.vel = Vec2::new(0.0, 440.0);

    m.arena.strikers[e_idx].armed_cards.push(ArmedCard {
        card_id: CardId::PiercingShot,
        target: MoveTarget::Core,
    });

    m.step_real_time(1.0 / 60.0);
    assert!(
        m.arena.strikers[e_idx].windup_card.is_some(),
        "Estelle should begin winding up PiercingShot immediately"
    );
    assert!(
        m.arena.strikers[e_idx].windup_aim_pos.y > -75.0,
        "Windup aim must predictively lead moving Core upward ahead of y=-160 (got {:?})",
        m.arena.strikers[e_idx].windup_aim_pos
    );

    m.simulate_seconds_headless(1.3);
    assert!(
        m.arena.strikers[e_idx].contribution.core_strikes >= 1 || m.arena.core.vel.x > 300.0,
        "Predictive projectile lead across windup + flight must strike the moving Core (vel={:?})",
        m.arena.core.vel
    );

    // Part 2: Moving enemy Striker (even at moderate Wit) must be led and hit cleanly by projectiles
    m.arena.core.pos = Vec2::new(-600.0, 320.0);
    m.arena.core.vel = Vec2::ZERO;
    m.arena.strikers[e_idx].pos = Vec2::new(-160.0, 0.0);
    m.arena.strikers[e_idx].base_stats.wit = 35.0;
    m.arena.strikers[e_idx].windup_card = None;
    m.arena.strikers[e_idx].armed_cards.clear();
    m.arena.projectiles.clear();
    let opp_idx = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Midfield).unwrap();
    m.arena.strikers[opp_idx].pos = Vec2::new(260.0, -240.0);
    m.arena.strikers[opp_idx].vel = Vec2::new(0.0, 300.0);
    m.arena.strikers[opp_idx].evade_cooldown = 99.0;
    let opp_max_stag = m.arena.strikers[opp_idx].derived().max_stagger;
    m.arena.strikers[opp_idx].stagger = opp_max_stag;
    m.arena.strikers[e_idx].armed_cards.push(ArmedCard {
        card_id: CardId::PiercingShot,
        target: MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Midfield,
        },
    });
    for _ in 0..70 {
        m.arena.strikers[opp_idx].vel = Vec2::new(0.0, 300.0);
        m.step_real_time(1.0 / 60.0);
    }
    assert!(
        m.arena.strikers[opp_idx].stagger < opp_max_stag - 100.0,
        "Predictive projectile lead must accurately hit laterally moving rival Striker (stagger {}/{})",
        m.arena.strikers[opp_idx].stagger,
        opp_max_stag
    );

    // Part 3: Swept projectile segment check prevents 1350 px/s bolt tunneling across fast Core
    m.arena.projectiles.clear();
    m.arena.core.pos = Vec2::new(0.0, 12.0);
    m.arena.core.vel = Vec2::new(0.0, -1440.0);
    let pid = m.arena.alloc_id();
    m.arena.projectiles.push(os_core::Projectile {
        id: pid,
        card_id: CardId::KaiMarksmanBolt,
        owner_team: TeamSide::Player,
        owner_slot: RoleSlot::Striker,
        pos: Vec2::new(-18.0, 0.0),
        vel: Vec2::new(1350.0, 0.0),
        radius: 10.0,
        remaining: 0.4,
        damage: 140.0,
        knockback: 260.0,
        core_speed: 900.0,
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
        split_wall_ids: Vec::new(),
        buffed_allies: Vec::new(),
        hit_enemies: Vec::new(),
    });
    let mut ev = Vec::new();
    physics::step_physics(&mut m.arena, 1.0 / 60.0, 1.0, 5.0, 99, &mut ev);
    assert!(
        m.arena.core.vel.x > 650.0,
        "Swept segment collision must prevent fast 1350 px/s bolt from tunneling past Core (vel={:?})",
        m.arena.core.vel
    );
}

#[test]
fn ai_anticipates_approaching_core_with_early_melee_windup() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    prepare_deterministic_cast_arena(&mut m);

    for s in &mut m.arena.strikers {
        s.pos = Vec2::new(-640.0, -320.0);
    }
    let j_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    m.arena.strikers[j_idx].pos = Vec2::new(-60.0, 0.0);
    m.arena.strikers[j_idx].stamina = 100.0;
    m.arena.strikers[j_idx].strike_cooldown = 3.0;

    // Place Core outside stationary Fire Punch melee range (~108px), approaching at -500 px/s
    m.arena.core.pos = Vec2::new(185.0, 0.0);
    m.arena.core.vel = Vec2::new(-500.0, 0.0);
    m.arena.strikers[j_idx].armed_cards.push(ArmedCard {
        card_id: CardId::JulietteFirePunch,
        target: MoveTarget::Core,
    });

    m.step_real_time(1.0 / 60.0);
    assert!(
        m.arena.strikers[j_idx].windup_card.is_some(),
        "Striker must anticipate approaching Core and begin melee windup before it arrives"
    );
    assert!(
        m.arena.core.pos.x > 160.0,
        "Core was still >160px away when anticipatory windup began"
    );

    m.simulate_seconds_headless(0.75);
    assert!(
        m.arena.core.vel.x > 200.0,
        "Early melee windup must intercept the arriving Core and drive it forward (vel={:?})",
        m.arena.core.vel
    );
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
fn high_wit_striker_coordinates_cross_lane_pass_around_blocker_unlike_low_wit() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    prepare_deterministic_cast_arena(&mut m);

    m.arena.unlock_goal_immediately(TeamSide::Player);
    m.arena.unlock_goal_immediately(TeamSide::Opponent);

    let jul_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    let est_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Midfield).unwrap();
    let kai_idx = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Midfield).unwrap();
    let x_idx = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Striker).unwrap();
    let era_idx = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Goalie).unwrap();

    // Place Core at midfield, straight shot toward open net blocked by X, open teammate Estelle on top wing
    let core_pos = Vec2::new(-80.0, 0.0);
    m.arena.core.pos = core_pos;
    m.arena.strikers[jul_idx].pos = Vec2::new(-110.0, 0.0);
    m.arena.strikers[est_idx].pos = Vec2::new(220.0, 260.0);
    m.arena.strikers[est_idx].vel = Vec2::ZERO;
    m.arena.strikers[era_idx].pos = Vec2::new(710.0, -40.0);
    m.arena.strikers[x_idx].pos = Vec2::new(65.0, 12.0);
    m.arena.strikers[kai_idx].pos = Vec2::new(50.0, -240.0);

    m.arena.strikers[jul_idx].base_stats.wit = 90.0;
    let hi_wit_dir = ai::choose_best_core_shot_dir(
        &m.arena,
        TeamSide::Player,
        RoleSlot::Striker,
        core_pos,
        Vec2::new(-ARENA_HALF_W, 0.0),
    );
    assert!(
        hi_wit_dir.y > 0.35 && hi_wit_dir.x > 0.2,
        "High-WIT striker must pass forward-up toward open weak-side Estelle around blocker (got {:?})",
        hi_wit_dir
    );

    m.arena.strikers[jul_idx].base_stats.wit = 18.0;
    let low_wit_dir = ai::choose_best_core_shot_dir(
        &m.arena,
        TeamSide::Player,
        RoleSlot::Striker,
        core_pos,
        Vec2::new(-ARENA_HALF_W, 0.0),
    );
    assert!(
        low_wit_dir.y < 0.25,
        "Low-WIT striker should take predictable front-lane shot rather than cross-court pass (got {:?})",
        low_wit_dir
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
            let expected_per_path =
                if matches!(id, StrikerId::Juliette | StrikerId::Kai | StrikerId::Estelle) {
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

#[test]
fn strategy_focus_order_nudges_target_selection_without_overriding_extremes() {
    let mut m = default_match();
    prepare_deterministic_cast_arena(&mut m);
    for s in &mut m.arena.strikers {
        s.pos = if s.team == TeamSide::Player {
            Vec2::new(-520.0, 260.0)
        } else {
            Vec2::new(520.0, -260.0)
        };
        s.vel = Vec2::ZERO;
    }

    let j_idx = m
        .arena
        .striker_index(TeamSide::Player, RoleSlot::Striker)
        .unwrap();
    let enemy_target = MoveTarget::Striker {
        team: TeamSide::Opponent,
        slot: RoleSlot::Striker,
    };
    let fire_punch = card_def(CardId::JulietteFirePunch, CardOwner::Striker(RoleSlot::Striker));
    let combust_kick = card_def(
        CardId::JulietteCombustionKick,
        CardOwner::Striker(RoleSlot::Striker),
    );

    // Position Juliette, Core, and a healthy Rival Striker together in neutral mid-arena (barriers intact)
    {
        let j = &mut m.arena.strikers[j_idx];
        j.pos = Vec2::new(0.0, 0.0);
        j.stagger = j.derived().max_stagger;
    }
    {
        let e = m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker);
        e.pos = Vec2::new(65.0, 75.0);
        e.stagger = e.derived().max_stagger;
    }
    m.arena.core.pos = Vec2::new(65.0, 0.0);
    m.arena.core.vel = Vec2::ZERO;

    // 1. Neutral skirmish: FocusOrder nudges between Core and Enemy Striker
    m.arena.strikers[j_idx].focus_order = FocusOrder::Scoring;
    let pick_scoring = ai::choose_best_card_target_for_striker(&m.arena, j_idx, &fire_punch);
    assert_eq!(
        pick_scoring.map(|(t, _)| t),
        Some(MoveTarget::Core),
        "FocusOrder::Scoring should nudge neutral targeting toward Core (got {:?})",
        pick_scoring
    );

    m.arena.strikers[j_idx].focus_order = FocusOrder::KoHunt;
    let pick_ko = ai::choose_best_card_target_for_striker(&m.arena, j_idx, &fire_punch);
    assert_eq!(
        pick_ko.map(|(t, _)| t),
        Some(enemy_target),
        "FocusOrder::KoHunt should nudge neutral targeting toward enemy Striker (got {:?})",
        pick_ko
    );

    m.arena.strikers[j_idx].focus_order = FocusOrder::Combos;
    let pick_combos = ai::choose_best_card_target_for_striker(&m.arena, j_idx, &fire_punch);
    assert_eq!(
        pick_combos.map(|(t, _)| t),
        Some(enemy_target),
        "FocusOrder::Combos should nudge combo-builder targeting toward enemy Striker (got {:?})",
        pick_combos
    );

    // 2. Clear Scoring extreme (open enemy goal + forward shot) overrides KoHunt
    m.arena.unlock_goal_immediately(TeamSide::Opponent);
    assert!(m.arena.is_goal_open(TeamSide::Opponent));
    m.arena.core.pos = Vec2::new(65.0, 0.0);
    m.arena.core.vel = Vec2::ZERO;
    m.arena.strikers[j_idx].pos = Vec2::new(0.0, 0.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(65.0, 75.0);
    m.arena.strikers[j_idx].focus_order = FocusOrder::KoHunt;
    let pick_open_goal = ai::choose_best_card_target_for_striker(&m.arena, j_idx, &fire_punch);
    assert_eq!(
        pick_open_goal.map(|(t, _)| t),
        Some(MoveTarget::Core),
        "Open goal extreme must override KoHunt and still target Core (got {:?})",
        pick_open_goal
    );

    // 3. Clear KO/Combust extreme (3 Burn stacks on enemy + CombustionKick) overrides Scoring when goal is closed
    let mut m_closed = default_match();
    prepare_deterministic_cast_arena(&mut m_closed);
    for s in &mut m_closed.arena.strikers {
        s.pos = if s.team == TeamSide::Player {
            Vec2::new(-520.0, 260.0)
        } else {
            Vec2::new(520.0, -260.0)
        };
        s.vel = Vec2::ZERO;
    }
    let jc = m_closed
        .arena
        .striker_index(TeamSide::Player, RoleSlot::Striker)
        .unwrap();
    m_closed.arena.strikers[jc].pos = Vec2::new(0.0, 0.0);
    m_closed.arena.strikers[jc].focus_order = FocusOrder::Scoring;
    {
        let e = m_closed.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker);
        e.pos = Vec2::new(65.0, 75.0);
        e.add_burn(5.0, 3.0);
    }
    m_closed.arena.core.pos = Vec2::new(65.0, 0.0);
    m_closed.arena.core.vel = Vec2::ZERO;
    let pick_combust_extreme =
        ai::choose_best_card_target_for_striker(&m_closed.arena, jc, &combust_kick);
    assert_eq!(
        pick_combust_extreme.map(|(t, _)| t),
        Some(enemy_target),
        "3-Burn Combust extreme must override Scoring nudge and target burned enemy (got {:?})",
        pick_combust_extreme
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
    for i in 0..30 {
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
        card_id: CardId::PiercingShot,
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
    assert!(p1_eff.resilience > base_eff.resilience * 1.12);
    assert!(p1_eff.power > base_eff.power * 1.12);
    assert!(p1_eff.endurance > base_eff.endurance * 1.12);
    assert!(p1_eff.speed > base_eff.speed * 1.12);
    assert!(p1_eff.wit > base_eff.wit * 1.12);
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
    assert!(p2_eff.power > p1_eff.power * 1.10);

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
        kai_kp_eff.power > kai_base_eff.power * 1.40,
        "3 stacks during King's Plan must give +42% all stats"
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

#[test]
fn data_db_sync_updates_stale_kai_archetypes_and_preserves_custom_cards() {
    let dir = std::env::temp_dir().join("os_test_data_db_sync_kai");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp data dir");

    // Seed stale strikers.json with legacy Kai "Berserker" archetype and Barrage deck
    let mut stale_strikers = os_core::GameDatabase::builtin_defaults().strikers;
    let kai = stale_strikers
        .iter_mut()
        .find(|s| s.id == StrikerId::Kai)
        .expect("Kai template");
    kai.archetype_names = [
        "Burn".to_string(),
        "Shot Caller".to_string(),
        "Berserker".to_string(),
    ];
    kai.archetype_decks[0][0] = CardId::Barrage;
    std::fs::write(
        dir.join("strikers.json"),
        serde_json::to_string_pretty(&stale_strikers).unwrap(),
    )
    .unwrap();

    // Seed cards.json with a user custom card alongside built-ins
    let custom_id = CardId::Custom(42);
    let mut custom_card = os_core::builtin_card_def(CardId::KaiFireBarrage, CardOwner::Striker(RoleSlot::Midfield));
    custom_card.id = custom_id;
    custom_card.name = "User Custom Bolt".to_string();
    std::fs::write(
        dir.join("cards.json"),
        serde_json::to_string_pretty(&vec![custom_card]).unwrap(),
    )
    .unwrap();

    os_core::load_or_init_data_dir(&dir).expect("sync data dir");

    let names = os_core::striker_archetype_names(StrikerId::Kai);
    assert_eq!(names, ["Burn", "Sniper", "Shot Caller"]);
    let burn_deck = os_core::build_archetype_preset_deck(StrikerId::Kai, 0);
    assert!(
        burn_deck.contains(&CardId::KaiFireBarrage) && !burn_deck.contains(&CardId::Barrage),
        "Synced Kai Burn deck must use KaiFireBarrage, got {:?}",
        burn_deck
    );
    let persisted_strikers = std::fs::read_to_string(dir.join("strikers.json")).unwrap();
    let parsed_strikers: Vec<os_core::StrikerTemplate> =
        serde_json::from_str(&persisted_strikers).unwrap();
    let parsed_kai = parsed_strikers
        .iter()
        .find(|s| s.id == StrikerId::Kai)
        .unwrap();
    assert_eq!(parsed_kai.archetype_names, ["Burn", "Sniper", "Shot Caller"]);

    let has_custom = os_core::read_db(|db| db.cards.iter().any(|c| c.id == custom_id));
    assert!(has_custom, "Custom user cards must be preserved across sync");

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
fn goalie_clears_to_open_lane_or_open_ally_instead_of_returning_to_shooter() {
    let mut m = default_match();
    m.commit_huddle_and_kickoff();
    m.arena.core.pos = Vec2::new(-560.0, 0.0);
    m.arena.core.vel = Vec2::new(-680.0, 0.0);
    m.arena.core.last_touched_by = Some((TeamSide::Opponent, RoleSlot::Striker));
    // Shooter stands right in the return lane; ally midfield stands wide open on the bottom wing
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Striker).pos = Vec2::new(-280.0, 15.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield).pos = Vec2::new(-260.0, 220.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Midfield).pos = Vec2::new(-180.0, -290.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker).pos = Vec2::new(140.0, -280.0);

    let shooter_dir = (m.arena.striker(TeamSide::Opponent, RoleSlot::Striker).pos - m.arena.core.pos).normalize();
    let clear_dir = ai::choose_best_core_shot_dir(
        &m.arena,
        TeamSide::Player,
        RoleSlot::Goalie,
        m.arena.core.pos,
        Vec2::new(-ARENA_HALF_W, 0.0),
    );
    assert!(
        clear_dir.x > 0.25 && clear_dir.dot(shooter_dir) < 0.78 && clear_dir.y < -0.45,
        "Goalie must clear/pass toward open bottom wing/ally instead of back to shooter (clear={:?}, dot_shooter={:.2})",
        clear_dir,
        clear_dir.dot(shooter_dir)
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
fn live_match_simulation_estelle_sniper_and_ice_queen_archetypes() {
    use os_core::build_archetype_preset_deck;

    // Verify Sniper Estelle casts ChargedShot, WarpShot, ReflectionPrism, and Mine in live matches
    let sniper_deck = build_archetype_preset_deck(StrikerId::Estelle, 0);
    let mut charged = 0usize;
    let mut warp = 0usize;
    let mut prism = 0usize;
    let mut mine = 0usize;
    let mut refracts = 0usize;
    for (mi, seed) in [8101_u64, 8102, 8103].into_iter().enumerate() {
        let p_ids = [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette];
        let o_ids = [StrikerId::Era, StrikerId::Kai, StrikerId::X];
        let p_decks: [Option<Vec<_>>; 3] = [
            Some(build_archetype_preset_deck(p_ids[0], mi % 3)),
            Some(sniper_deck.clone()),
            Some(build_archetype_preset_deck(p_ids[2], (mi + 1) % 3)),
        ];
        let mut m = MatchState::new_seeded_with_decks(
            p_ids,
            o_ids,
            &p_decks,
            seed,
            MatchConfig::default(),
        );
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
                if ev.message.contains("PRISM REFRACT") {
                    refracts += 1;
                }
                if let EventTag::AbilityCast(cid) = ev.tag {
                    match cid {
                        CardId::EstelleChargedShot => charged += 1,
                        CardId::EstelleWarpShot => warp += 1,
                        CardId::EstelleReflectionPrism => prism += 1,
                        CardId::EstelleMine => mine += 1,
                        _ => {}
                    }
                }
            }
            ev_cursor = m.events.len();
        }
    }
    println!(
        "[LIVE SIM 3M] Estelle Sniper | Charged={} Warp={} Prism={} Mine={} Refracts={}",
        charged, warp, prism, mine, refracts
    );
    assert!(
        charged >= 6 && warp >= 2 && prism >= 2 && mine >= 1,
        "Estelle Sniper must cast all 4 kit abilities cleanly (Charged={}, Warp={}, Prism={}, Mine={})",
        charged, warp, prism, mine
    );

    // Verify Ice Queen Estelle casts FrigidBeam, IceWarp, FrostLance, and FanOfIce + Freezes in live matches
    let ice_deck = build_archetype_preset_deck(StrikerId::Estelle, 1);
    let mut frigid = 0usize;
    let mut ice_warp = 0usize;
    let mut lance = 0usize;
    let mut fan = 0usize;
    let mut freezes = 0usize;
    for (mi, seed) in [8201_u64, 8202, 8203].into_iter().enumerate() {
        let p_ids = [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette];
        let o_ids = [StrikerId::Era, StrikerId::Kai, StrikerId::X];
        let p_decks: [Option<Vec<_>>; 3] = [
            Some(build_archetype_preset_deck(p_ids[0], mi % 3)),
            Some(ice_deck.clone()),
            Some(build_archetype_preset_deck(p_ids[2], (mi + 1) % 3)),
        ];
        let mut m = MatchState::new_seeded_with_decks(
            p_ids,
            o_ids,
            &p_decks,
            seed,
            MatchConfig::default(),
        );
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
                if ev.message.contains("FROZEN!") {
                    freezes += 1;
                }
                if let EventTag::AbilityCast(cid) = ev.tag {
                    match cid {
                        CardId::EstelleFrigidBeam => frigid += 1,
                        CardId::EstelleIceWarp => ice_warp += 1,
                        CardId::EstelleFrostLance => lance += 1,
                        CardId::EstelleFanOfIce => fan += 1,
                        _ => {}
                    }
                }
            }
            ev_cursor = m.events.len();
        }
    }
    println!(
        "[LIVE SIM 3M] Estelle Ice Queen | Frigid={} IceWarp={} Lance={} FanOfIce={} Freezes={}",
        frigid, ice_warp, lance, fan, freezes
    );
    assert!(
        frigid >= 4 && ice_warp >= 2 && lance >= 2 && fan >= 2,
        "Estelle Ice Queen must cast all 4 kit abilities cleanly (Frigid={}, IceWarp={}, Lance={}, FanOfIce={})",
        frigid, ice_warp, lance, fan
    );
}

#[test]
fn estelle_reign_archer_mark_bolts_stun_and_true_shot() {
    use os_core::{ai, is_signature_special, striker_archetype_names, CardEffect};

    assert_eq!(striker_archetype_names(StrikerId::Estelle)[2], "Reign Archer");
    assert!(is_signature_special(CardId::EstelleTrueShot));

    // 1. Verify Knockback Bolts and Stun Bolts share identical base projectile stats
    let kb_def = os_core::card_def(CardId::EstelleKnockbackBolts, os_core::CardOwner::Striker(RoleSlot::Midfield));
    let stun_def = os_core::card_def(CardId::EstelleStunBolts, os_core::CardOwner::Striker(RoleSlot::Midfield));
    let (kb_cnt, kb_dt, kb_spd, kb_rad, kb_life, kb_dmg, kb_kb, kb_core) = match kb_def.effects[0] {
        CardEffect::MarkSeekingBolts {
            count,
            burst_interval,
            speed,
            radius,
            lifetime,
            damage,
            knockback,
            core_speed,
            stun_duration,
            stop_core_dead,
        } => {
            assert_eq!(stun_duration, 0.0);
            assert!(!stop_core_dead);
            (count, burst_interval, speed, radius, lifetime, damage, knockback, core_speed)
        }
        _ => panic!("Expected MarkSeekingBolts for Knockback Bolts"),
    };
    let (st_cnt, st_dt, st_spd, st_rad, st_life, st_dmg, st_kb, st_core) = match stun_def.effects[0] {
        CardEffect::MarkSeekingBolts {
            count,
            burst_interval,
            speed,
            radius,
            lifetime,
            damage,
            knockback,
            core_speed,
            stun_duration,
            stop_core_dead,
        } => {
            assert!((stun_duration - 2.0).abs() < 1e-4);
            assert!(stop_core_dead);
            (count, burst_interval, speed, radius, lifetime, damage, knockback, core_speed)
        }
        _ => panic!("Expected MarkSeekingBolts for Stun Bolts"),
    };
    assert_eq!(kb_cnt, 3);
    assert_eq!((kb_cnt, kb_dt, kb_spd, kb_rad, kb_life, kb_dmg, kb_kb, kb_core), (st_cnt, st_dt, st_spd, st_rad, st_life, st_dmg, st_kb, st_core));

    let mut m = MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette],
        [StrikerId::Era, StrikerId::Kai, StrikerId::X],
        8301,
        MatchConfig::default(),
    );
    m.commit_huddle_and_kickoff();
    m.arena.lab_sandbox_mode = true;
    m.arena.infinite_stamina_sandbox = true;

    let est_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Midfield).unwrap();
    let opp_mid = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Midfield).unwrap();
    let opp_str = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Striker).unwrap();
    let opp_gk = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Goalie).unwrap();

    // 2. Marking Shot applies Marked to both an enemy Striker AND the Core
    m.arena.strikers[est_idx].pos = Vec2::new(-160.0, 0.0);
    m.arena.strikers[opp_mid].pos = Vec2::new(100.0, 0.0);
    m.arena.strikers[opp_mid].evade_cooldown = 99.0;
    m.arena.strikers[opp_str].pos = Vec2::new(400.0, 320.0);
    m.arena.strikers[opp_gk].pos = Vec2::new(620.0, -320.0);
    m.arena.core.pos = Vec2::new(0.0, -360.0);

    let mut evs = Vec::new();
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        est_idx,
        CardId::EstelleMarkingShot,
        MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Midfield,
        },
        Some(Vec2::new(100.0, 0.0)),
        0,
        &mut evs,
    );
    for step in 0..30 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.2, 45.0, step, &mut evs);
    }
    assert!(
        m.arena.strikers[opp_mid].has_status(StatusKind::Marked),
        "Marking Shot must apply Marked to hit enemy player"
    );

    // Mark the Core too
    m.arena.projectiles.clear();
    m.arena.core.pos = Vec2::new(100.0, -140.0);
    m.arena.core.vel = Vec2::ZERO;
    let core_aim = m.arena.core.pos;
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        est_idx,
        CardId::EstelleMarkingShot,
        MoveTarget::Core,
        Some(core_aim),
        0,
        &mut evs,
    );
    for step in 30..65 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.2, 45.0, step, &mut evs);
    }
    assert!(
        m.arena.core.is_marked_for(TeamSide::Player),
        "Marking Shot must apply Marked to the Core"
    );

    // 3. Knockback Bolts with NO Marked targets: fires 3 sequential bolts straight in front
    for s in &mut m.arena.strikers {
        s.statuses.clear();
        s.pending_burst_shots.clear();
    }
    m.arena.core.marked_by_team = [0.0, 0.0];
    m.arena.projectiles.clear();
    m.arena.strikers[est_idx].pos = Vec2::new(-200.0, 0.0);
    m.arena.strikers[opp_mid].pos = Vec2::new(40.0, 180.0); // Off-axis unmarked enemy
    m.arena.core.pos = Vec2::new(60.0, -240.0);

    ai::execute_striker_card_in_lab(
        &mut m.arena,
        est_idx,
        CardId::EstelleKnockbackBolts,
        MoveTarget::None,
        Some(Vec2::new(200.0, 0.0)), // straight +X
        0,
        &mut evs,
    );
    assert_eq!(m.arena.projectiles.len(), 1);
    assert_eq!(m.arena.strikers[est_idx].pending_burst_shots.len(), 2);
    assert!(
        m.arena.projectiles[0].vel.y.abs() < 1e-3 && m.arena.projectiles[0].vel.x > 500.0,
        "Unmarked Knockback Bolt must fire straight in front (vel={:?})",
        m.arena.projectiles[0].vel
    );
    for step in 65..88 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.2, 45.0, step, &mut evs);
    }
    assert!(
        !m.arena.projectiles.is_empty()
            && m.arena.projectiles.iter().all(|p| p.vel.y.abs() < 1e-3),
        "All 3 sequential bolts must fly straight ahead when nothing is Marked (projs={:?})",
        m.arena.projectiles.iter().map(|p| p.vel).collect::<Vec<_>>()
    );

    // 3b. Knockback Bolts WITH Marked off-axis target: bolts curve/home to hit the Marked target
    m.arena.projectiles.clear();
    m.arena.strikers[est_idx].pending_burst_shots.clear();
    m.arena.strikers[opp_mid].pos = Vec2::new(50.0, 185.0);
    m.arena.strikers[opp_mid].add_status(StatusKind::Marked, 6.0, 1.0);
    let mid_stag_before = m.arena.strikers[opp_mid].stagger;
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        est_idx,
        CardId::EstelleKnockbackBolts,
        MoveTarget::None,
        Some(Vec2::new(200.0, 0.0)),
        0,
        &mut evs,
    );
    for step in 90..135 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.2, 45.0, step, &mut evs);
    }
    assert!(
        m.arena.strikers[opp_mid].stagger < mid_stag_before - 30.0,
        "Marked Knockback Bolts must seek & hit off-axis Marked enemy"
    );

    // 4. Stun Bolts: stuns hit enemy for 2.0s AND stops moving Core dead
    m.arena.projectiles.clear();
    m.arena.strikers[est_idx].pending_burst_shots.clear();
    m.arena.strikers[opp_mid].statuses.clear();
    m.arena.strikers[opp_mid].hitstun_timer = 0.0;
    m.arena.strikers[opp_mid].knockback_vel = Vec2::ZERO;
    m.arena.strikers[opp_mid].vel = Vec2::ZERO;
    m.arena.strikers[opp_mid].stagger = m.arena.strikers[opp_mid].derived().max_stagger;
    m.arena.strikers[opp_mid].evade_cooldown = 99.0;
    m.arena.strikers[opp_mid].pos = Vec2::new(-40.0, 0.0);
    m.arena.core.pos = Vec2::new(0.0, -340.0);
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        est_idx,
        CardId::EstelleStunBolts,
        MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Midfield,
        },
        Some(Vec2::new(-40.0, 0.0)),
        0,
        &mut evs,
    );
    for step in 135..150 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.2, 45.0, step, &mut evs);
    }
    assert!(
        m.arena.strikers[opp_mid].hitstun_timer >= 1.75,
        "Stun Bolts must stun hit enemy for 2.0s (hitstun={:.2})",
        m.arena.strikers[opp_mid].hitstun_timer
    );

    // Stun Bolts stops a fast-moving Core dead
    m.arena.projectiles.clear();
    m.arena.strikers[est_idx].pending_burst_shots.clear();
    m.arena.strikers[opp_mid].pos = Vec2::new(600.0, 320.0);
    m.arena.core.pos = Vec2::new(-70.0, 0.0);
    m.arena.core.vel = Vec2::new(-720.0, 180.0);
    m.arena.core.mark_for_team(TeamSide::Player, 6.0);
    let stop_core_aim = m.arena.core.pos;
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        est_idx,
        CardId::EstelleStunBolts,
        MoveTarget::Core,
        Some(stop_core_aim),
        0,
        &mut evs,
    );
    for step in 150..162 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.2, 45.0, step, &mut evs);
    }
    assert!(
        m.arena.core.vel.length() < 1e-2,
        "Stun Bolts must stop the Core dead when hitting it (vel={:?})",
        m.arena.core.vel
    );

    // 5. True Shot: launches 1 piercing shot per Marked target (3 Marked = 3 piercing shots) and 1 straight when 0 Marked
    m.arena.projectiles.clear();
    m.arena.strikers[est_idx].pending_burst_shots.clear();
    m.arena.core.marked_by_team = [0.0, 0.0];
    for s in &mut m.arena.strikers {
        s.statuses.clear();
    }
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        est_idx,
        CardId::EstelleTrueShot,
        MoveTarget::None,
        Some(Vec2::new(200.0, 0.0)),
        0,
        &mut evs,
    );
    assert_eq!(
        m.arena.projectiles.len(),
        1,
        "True Shot with 0 Marked targets must launch 1 piercing projectile"
    );
    assert!(m.arena.projectiles[0].pierce_players && m.arena.projectiles[0].pierce_core);

    // Mark 2 enemies + Core = 3 Marked targets -> launches 3 piercing projectiles that pierce through!
    m.arena.projectiles.clear();
    m.arena.strikers[opp_mid].pos = Vec2::new(40.0, 150.0);
    m.arena.strikers[opp_str].pos = Vec2::new(80.0, -140.0);
    m.arena.strikers[opp_mid].add_status(StatusKind::Marked, 6.0, 1.0);
    m.arena.strikers[opp_str].add_status(StatusKind::Marked, 6.0, 1.0);
    m.arena.core.pos = Vec2::new(220.0, 0.0);
    m.arena.core.vel = Vec2::ZERO;
    m.arena.core.mark_for_team(TeamSide::Player, 6.0);

    ai::execute_striker_card_in_lab(
        &mut m.arena,
        est_idx,
        CardId::EstelleTrueShot,
        MoveTarget::None,
        Some(Vec2::new(200.0, 0.0)),
        0,
        &mut evs,
    );
    assert_eq!(
        m.arena.projectiles.len(),
        3,
        "True Shot with 2 Marked players + 1 Marked Core must launch 3 projectiles"
    );
    for step in 162..200 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.2, 45.0, step, &mut evs);
    }
    assert!(
        m.arena.strikers[opp_mid].knockback_vel.length() > 200.0
            || m.arena.strikers[opp_mid].pos.distance(Vec2::new(40.0, 150.0)) > 20.0,
        "True Shot must hit & heavily knock back Marked enemy 1"
    );
    assert!(
        m.arena.core.vel.length() > 400.0,
        "True Shot must also pierce/propel Marked Core"
    );
    assert_eq!(
        m.arena.projectiles.len(),
        3,
        "True Shot projectiles must pierce targets without despawning"
    );
}

#[test]
fn live_match_simulation_estelle_reign_archer() {
    use os_core::{ai, build_archetype_preset_deck};

    let archer_deck = build_archetype_preset_deck(StrikerId::Estelle, 2);
    let mut mark_shot = 0usize;
    let mut kb_bolts = 0usize;
    let mut stun_bolts = 0usize;
    let mut true_shot = 0usize;

    for (mi, seed) in [8401_u64, 8402, 8403].into_iter().enumerate() {
        let p_ids = [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette];
        let o_ids = [StrikerId::Era, StrikerId::Kai, StrikerId::X];
        let p_decks: [Option<Vec<_>>; 3] = [
            Some(build_archetype_preset_deck(p_ids[0], mi % 3)),
            Some(archer_deck.clone()),
            Some(build_archetype_preset_deck(p_ids[2], (mi + 1) % 3)),
        ];
        let mut m = MatchState::new_seeded_with_decks(
            p_ids,
            o_ids,
            &p_decks,
            seed,
            MatchConfig::default(),
        );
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
                if let EventTag::AbilityCast(cid) = ev.tag {
                    match cid {
                        CardId::EstelleMarkingShot => mark_shot += 1,
                        CardId::EstelleKnockbackBolts => kb_bolts += 1,
                        CardId::EstelleStunBolts => stun_bolts += 1,
                        CardId::EstelleTrueShot => true_shot += 1,
                        _ => {}
                    }
                }
            }
            ev_cursor = m.events.len();
        }
    }
    println!(
        "[LIVE SIM 3M] Estelle Reign Archer | MarkingShot={} KnockbackBolts={} StunBolts={} TrueShot={}",
        mark_shot, kb_bolts, stun_bolts, true_shot
    );
    assert!(
        mark_shot >= 4 && kb_bolts >= 4 && stun_bolts >= 2 && true_shot >= 2,
        "Estelle Reign Archer must cast all 4 kit abilities cleanly (Mark={}, KB={}, Stun={}, TrueShot={})",
        mark_shot, kb_bolts, stun_bolts, true_shot
    );
}
