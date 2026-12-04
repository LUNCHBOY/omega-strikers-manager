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

static DB_TEST_LOCK: std::sync::RwLock<()> = std::sync::RwLock::new(());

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


#[path = "match_suites/core_sim.rs"]
mod core_sim;
#[path = "match_suites/core_ai_goalie.rs"]
mod core_ai_goalie;
#[path = "match_suites/juliette.rs"]
mod juliette;
#[path = "match_suites/dubu.rs"]
mod dubu;
#[path = "match_suites/kai.rs"]
mod kai;
#[path = "match_suites/estelle.rs"]
mod estelle;
#[path = "match_suites/era.rs"]
mod era;
#[path = "match_suites/x.rs"]
mod x;
