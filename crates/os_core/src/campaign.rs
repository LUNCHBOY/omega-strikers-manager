use serde::{Deserialize, Serialize};

use crate::archetype_cards::striker_unlock_tiers;
use crate::awakenings::AwakeningId;
use crate::cards::CardId;
use crate::match_sim::MatchState;
use crate::roster::{striker_template, StrikerId};
use crate::stats::{BaseStats, RoleSlot, StatModifier, TeamSide, TraitId};

/// Persistent character progression across pre-season, main season, and runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PersistentStriker {
    pub id: StrikerId,
    pub role: RoleSlot,
    pub level: u32,
    pub career_xp: u32,
    pub stats: BaseStats,
    pub traits: Vec<TraitId>,
    pub awakenings: Vec<AwakeningId>,
    pub permanent_modifiers: Vec<StatModifier>,
    pub deck: Vec<CardId>,
    pub unlocked_cards: Vec<CardId>,
}

impl PersistentStriker {
    pub fn from_starter(id: StrikerId, role: RoleSlot) -> Self {
        let tpl = striker_template(id);
        let mut unlocked_cards = Vec::new();
        for &cid in &tpl.starter_cards {
            if !unlocked_cards.contains(&cid) {
                unlocked_cards.push(cid);
            }
        }
        for &(req_lvl, cid) in striker_unlock_tiers(id) {
            if req_lvl <= 1 && !unlocked_cards.contains(&cid) {
                unlocked_cards.push(cid);
            }
        }
        Self {
            id,
            role,
            level: 1,
            career_xp: 0,
            stats: tpl.base_stats,
            traits: Vec::new(),
            awakenings: Vec::new(),
            permanent_modifiers: Vec::new(),
            deck: tpl.starter_cards.to_vec(),
            unlocked_cards,
        }
    }

    pub fn xp_for_next_level(&self) -> u32 {
        100 + (self.level - 1) * 75
    }

    /// Unlocks any archetype tier cards gated up to `self.level`, returning newly unlocked cards.
    pub fn sync_level_unlocks(&mut self) -> Vec<CardId> {
        let mut newly = Vec::new();
        for &(req_lvl, cid) in striker_unlock_tiers(self.id) {
            if req_lvl <= self.level && !self.unlocked_cards.contains(&cid) {
                self.unlocked_cards.push(cid);
                newly.push(cid);
            }
        }
        newly
    }

    /// Returns all currently unlocked draftable archetype cards for this Striker.
    pub fn draftable_archetype_cards(&self) -> Vec<CardId> {
        striker_unlock_tiers(self.id)
            .iter()
            .filter(|(req_lvl, cid)| *req_lvl <= self.level || self.unlocked_cards.contains(cid))
            .map(|(_, cid)| *cid)
            .collect()
    }

    /// Advances character to at least Level 3 so all archetype tiers are unlocked for testing.
    pub fn unlock_all_tiers(&mut self) {
        self.level = self.level.max(3);
        self.sync_level_unlocks();
    }

    /// Returns every unlocked character-authentic move this Striker can include in their personal deck.
    pub fn all_available_deck_cards(&self) -> Vec<CardId> {
        let mut pool = Vec::new();
        for cid in striker_template(self.id).starter_cards {
            if !pool.contains(&cid) {
                pool.push(cid);
            }
        }
        for cid in self.draftable_archetype_cards() {
            if !pool.contains(&cid) {
                pool.push(cid);
            }
        }
        pool
    }
}

/// The player's drafted 3-striker club and manager deck progression.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClubRoster {
    pub club_name: String,
    pub strikers: [PersistentStriker; 3],
    pub manager_deck: Vec<CardId>,
    pub club_funds: u32,
    pub training_points: u32,
    pub draft_picks_available: u32,
}

impl ClubRoster {
    pub fn new(club_name: impl Into<String>, drafted: [StrikerId; 3]) -> Self {
        Self {
            club_name: club_name.into(),
            strikers: [
                PersistentStriker::from_starter(drafted[0], RoleSlot::Goalie),
                PersistentStriker::from_starter(drafted[1], RoleSlot::Midfield),
                PersistentStriker::from_starter(drafted[2], RoleSlot::Striker),
            ],
            manager_deck: vec![
                CardId::TacticalPress,
                CardId::SecondWind,
                CardId::CoachsOverdrive,
                CardId::ExploitOpening,
                CardId::DefensiveFormation,
                CardId::PowerPlay,
            ],
            club_funds: 100,
            training_points: 2,
            draft_picks_available: 1,
        }
    }
}

/// Worker-placement style training activities between matches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TrainingActivity {
    ResilienceConditioning,
    PowerTraining,
    EnduranceDrills,
    SpeedWork,
    WitFilmStudy,
    TeamBonding,
}

impl TrainingActivity {
    pub const INDIVIDUAL: [TrainingActivity; 5] = [
        TrainingActivity::ResilienceConditioning,
        TrainingActivity::PowerTraining,
        TrainingActivity::EnduranceDrills,
        TrainingActivity::SpeedWork,
        TrainingActivity::WitFilmStudy,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TrainingActivity::ResilienceConditioning => "Resilience",
            TrainingActivity::PowerTraining => "Power",
            TrainingActivity::EnduranceDrills => "Endurance",
            TrainingActivity::SpeedWork => "Speed",
            TrainingActivity::WitFilmStudy => "Wit",
            TrainingActivity::TeamBonding => "Team Bonding",
        }
    }

    pub fn short_stat_label(self) -> &'static str {
        match self {
            TrainingActivity::ResilienceConditioning => "+8 RES · +2 PWR · +45 XP",
            TrainingActivity::PowerTraining => "+8 PWR · +2 RES · +45 XP",
            TrainingActivity::EnduranceDrills => "+8 END · +2 SPD · +45 XP",
            TrainingActivity::SpeedWork => "+8 SPD · +2 END · +45 XP",
            TrainingActivity::WitFilmStudy => "+8 WIT · +2 SPD · +45 XP",
            TrainingActivity::TeamBonding => "+3 ALL STATS · +35 XP",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SeasonPhase {
    PreSeason {
        games_played: u32,
        wins: u32,
        required_wins_to_advance: u32,
        total_preseason_games: u32,
    },
    MainSeason {
        week: u32,
        wins: u32,
        losses: u32,
        total_weeks: u32,
    },
    Playoffs(PlayoffBracket),
    SeasonComplete {
        champion: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayoffBracket {
    pub round: u32,
    pub total_rounds: u32,
    pub eliminated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeasonState {
    pub phase: SeasonPhase,
    pub seed: u64,
}

impl Default for SeasonState {
    fn default() -> Self {
        Self {
            phase: SeasonPhase::PreSeason {
                games_played: 0,
                wins: 0,
                required_wins_to_advance: 2,
                total_preseason_games: 3,
            },
            seed: 1,
        }
    }
}

/// Applies one individual training drill to `ps` and resolves any level-ups/unlocks.
pub fn apply_striker_training(
    ps: &mut PersistentStriker,
    activity: TrainingActivity,
) -> Vec<CardId> {
    match activity {
        TrainingActivity::ResilienceConditioning => {
            ps.stats.resilience += 8.0;
            ps.stats.power += 2.0;
        }
        TrainingActivity::PowerTraining => {
            ps.stats.power += 8.0;
            ps.stats.resilience += 2.0;
        }
        TrainingActivity::EnduranceDrills => {
            ps.stats.endurance += 8.0;
            ps.stats.speed += 2.0;
        }
        TrainingActivity::SpeedWork => {
            ps.stats.speed += 8.0;
            ps.stats.endurance += 2.0;
        }
        TrainingActivity::WitFilmStudy => {
            ps.stats.wit += 8.0;
            ps.stats.speed += 2.0;
        }
        TrainingActivity::TeamBonding => {
            ps.stats.resilience += 3.0;
            ps.stats.power += 3.0;
            ps.stats.endurance += 3.0;
            ps.stats.speed += 3.0;
            ps.stats.wit += 3.0;
        }
    }
    ps.career_xp += if activity == TrainingActivity::TeamBonding {
        35
    } else {
        45
    };
    let mut unlocked = Vec::new();
    while ps.career_xp >= ps.xp_for_next_level() {
        let cost = ps.xp_for_next_level();
        ps.career_xp -= cost;
        ps.level += 1;
        ps.stats.resilience += 2.0;
        ps.stats.power += 2.0;
        ps.stats.endurance += 2.0;
        ps.stats.speed += 2.0;
        ps.stats.wit += 2.0;
        unlocked.extend(ps.sync_level_unlocks());
    }
    unlocked
}

/// Applies Team Bonding across all 3 Club Strikers (+2 all stats & +25 XP each).
pub fn apply_team_bonding(roster: &mut ClubRoster) -> Vec<CardId> {
    let mut unlocked = Vec::new();
    for ps in &mut roster.strikers {
        unlocked.extend(apply_striker_training(ps, TrainingActivity::TeamBonding));
    }
    unlocked
}

/// Transfers match XP, level-up stat growth, newly unlocked tier cards, and coaching sessions into `ClubRoster`.
/// Returns `(StrikerId, new_level, newly_unlocked_cards)` for every Striker who leveled up.
pub fn apply_match_xp_and_growth(
    roster: &mut ClubRoster,
    match_state: &MatchState,
) -> Vec<(StrikerId, u32, Vec<CardId>)> {
    let player_won = match_state.arena.player_score > match_state.arena.opponent_score;
    roster.training_points += if player_won { 4 } else { 3 };
    roster.draft_picks_available += 2;
    let mut leveled = Vec::new();
    for persistent in &mut roster.strikers {
        let entity = match_state.arena.striker(TeamSide::Player, persistent.role);
        let earned = entity.contribution.compute_match_xp(player_won) + entity.xp_in_match;
        persistent.career_xp += earned;

        let start_lvl = persistent.level;
        let mut unlocked_now = Vec::new();
        while persistent.career_xp >= persistent.xp_for_next_level() {
            let cost = persistent.xp_for_next_level();
            persistent.career_xp -= cost;
            persistent.level += 1;
            persistent.stats.resilience += 2.0;
            persistent.stats.power += 2.0;
            persistent.stats.endurance += 2.0;
            persistent.stats.speed += 2.0;
            persistent.stats.wit += 2.0;
            unlocked_now.extend(persistent.sync_level_unlocks());
        }
        if persistent.level > start_lvl {
            leveled.push((persistent.id, persistent.level, unlocked_now));
        }
    }
    leveled
}
