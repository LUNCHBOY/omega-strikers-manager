use serde::{Deserialize, Serialize};

use crate::archetype_cards::striker_unlock_tiers;
use crate::awakenings::AwakeningId;
use crate::cards::{
    card_def, default_pre_draft_deck, CardCategory, CardId, CardOwner, MoveTag,
    STARTER_DEFAULT_CARDS,
};
use crate::match_sim::MatchState;
use crate::roguelite::{init_squad_bonds, sync_bonds_for_lineup, CoachRelicId, PairBond};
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
    /// Drafted copies outside the active deck, with their individual upgrade flag.
    #[serde(default)]
    pub reserve: Vec<(CardId, bool)>,
    #[serde(default)]
    pub path: usize,
    pub unlocked_cards: Vec<CardId>,
    #[serde(default)]
    pub upgraded_copies: Vec<(CardId, usize)>,
}

impl PersistentStriker {
    pub fn from_starter(id: StrikerId, role: RoleSlot) -> Self {
        let tpl = striker_template(id);
        let mut unlocked_cards: Vec<CardId> = STARTER_DEFAULT_CARDS.to_vec();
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
            deck: default_pre_draft_deck(),
            reserve: Vec::new(),
            path: 0,
            unlocked_cards,
            upgraded_copies: Vec::new(),
        }
    }

    pub fn upgraded_count(&self, card_id: CardId) -> usize {
        let in_deck = self.deck.iter().filter(|&&c| c == card_id).count();
        self.upgraded_copies
            .iter()
            .find(|(cid, _)| *cid == card_id)
            .map(|(_, count)| (*count).min(in_deck))
            .unwrap_or(0)
    }

    pub fn is_copy_upgraded(&self, card_id: CardId, copy_idx: usize) -> bool {
        copy_idx < self.upgraded_count(card_id)
    }

    /// Upgrades one unupgraded copy of `card_id` in `self.deck`, returning `true` if successful.
    pub fn upgrade_card(&mut self, card_id: CardId) -> bool {
        let in_deck = self.deck.iter().filter(|&&c| c == card_id).count();
        if in_deck == 0 {
            return false;
        }
        if let Some((_, count)) = self.upgraded_copies.iter_mut().find(|(cid, _)| *cid == card_id) {
            if *count < in_deck {
                *count += 1;
                return true;
            }
            return false;
        }
        self.upgraded_copies.push((card_id, 1));
        true
    }

    /// Ensures `upgraded_copies` counts never exceed remaining copies in `self.deck`.
    pub fn clamp_upgraded_copies(&mut self) {
        let deck = &self.deck;
        self.upgraded_copies.retain_mut(|(cid, count)| {
            let in_deck = deck.iter().filter(|&&c| c == *cid).count();
            *count = (*count).min(in_deck);
            *count > 0
        });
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

    fn below_copy_limit(&self, id: CardId) -> bool {
        self.deck.iter().filter(|&&card| card == id).count() < 4
    }

    /// Reserve copies can be swapped in later. Only active copies limit a new offer.
    pub(crate) fn eligible_signature_picks(&self) -> Vec<CardId> {
        self.draftable_archetype_cards()
            .into_iter()
            .filter(|&id| self.below_copy_limit(id))
            .collect()
    }

    /// Advances character to at least Level 3 so all archetype tiers are unlocked for testing.
    pub fn unlock_all_tiers(&mut self) {
        self.level = self.level.max(3);
        self.sync_level_unlocks();
    }

    fn basic_to_replace(&self, picked: CardId) -> Option<usize> {
        let def = card_def(picked, CardOwner::Striker(self.role));
        let preferred_default = if matches!(def.category, CardCategory::DefensePlay)
            || def.tags.iter().any(|t| matches!(t, MoveTag::Defense | MoveTag::Support))
        {
            CardId::BasicBlock
        } else if matches!(def.category, CardCategory::RushPlay)
            || def.tags.contains(&MoveTag::Mobility)
        {
            CardId::BasicDash
        } else {
            CardId::BasicSmack
        };
        self
            .deck
            .iter()
            .position(|&c| c == preferred_default)
            .or_else(|| self.deck.iter().position(|c| c.is_starter_default()))
    }

    /// Predict the same destination as draft_card, including saved offers at the copy cap.
    pub fn draft_destination(&self, picked: CardId) -> Result<Option<CardId>, &'static str> {
        if !self.below_copy_limit(picked) {
            return Err("FOUR COPIES");
        }
        if let Some(i) = self.basic_to_replace(picked) {
            return Ok(Some(self.deck[i]));
        }
        if self.deck.len() >= 14 { return Err("DECK FULL"); }
        Ok(None)
    }

    /// Drafts `picked` into this Striker's personal deck, gradually replacing pre-draft default cards.
    /// Returns the replaced basic, or `None` when appending or storing a reserve copy.
    pub fn draft_card(&mut self, picked: CardId) -> Option<CardId> {
        if !self.unlocked_cards.contains(&picked) {
            self.unlocked_cards.push(picked);
        }
        if !self.below_copy_limit(picked) {
            // A saved pick may have been dealt before the fourth copy was fielded.
            self.reserve.push((picked, false));
            return None;
        }
        let replace_idx = self.basic_to_replace(picked);
        if let Some(idx) = replace_idx {
            let old = self.deck[idx];
            self.deck[idx] = picked;
            self.clamp_upgraded_copies();
            return Some(old);
        }
        self.receive_copy(picked, false);
        None
    }

    pub fn receive_copy(&mut self, id: CardId, upgraded: bool) {
        if !self.unlocked_cards.contains(&id) {
            self.unlocked_cards.push(id);
        }
        if self.deck.len() >= 14 || !self.below_copy_limit(id) {
            self.reserve.push((id, upgraded));
        } else {
            self.deck.push(id);
            if upgraded {
                self.upgrade_card(id);
            }
        }
    }

    pub fn bench(&mut self, id: CardId, upgraded: bool) -> bool {
        if self.deck.len() <= 5 || id.is_starter_default() {
            return false;
        }
        // Upgrades are assigned to the first N occurrences, including when the
        // copies are separated by other moves in the shuffled deck's source.
        let count = self.upgraded_count(id);
        let copy = if upgraded { 0 } else { count };
        let Some((pos, _)) = self.deck.iter().enumerate().filter(|&(_, &c)| c == id).nth(copy)
        else {
            return false;
        };
        if upgraded {
            let Some((_, n)) = self.upgraded_copies.iter_mut().find(|(cid, n)| *cid == id && *n > 0)
            else {
                return false;
            };
            *n -= 1;
        }
        self.deck.remove(pos);
        self.clamp_upgraded_copies();
        self.reserve.push((id, upgraded));
        true
    }

    pub fn field_copy(&mut self, index: usize) -> bool {
        let Some(&(id, upgraded)) = self.reserve.get(index) else {
            return false;
        };
        if self.deck.len() >= 14 || !self.below_copy_limit(id) {
            return false;
        }
        self.reserve.remove(index);
        self.receive_copy(id, upgraded);
        true
    }

    pub fn choose_starter_path(&mut self, card: CardId) {
        self.path=(0..3).find(|&i|crate::archetype_cards_for_path(self.id,i).contains(&card)).unwrap_or(0);
    }

    /// Prefer the selected path in the first slot if it still has an eligible move.
    pub fn guide_draft(&self, mut picks: [CardId; 3], salt: u64) -> [CardId; 3] {
        let path = crate::archetype_cards_for_path(self.id, self.path);
        let mut allowed = self.eligible_signature_picks();
        allowed.retain(|id| path.contains(id));
        if let Some(i) = picks.iter().position(|id| allowed.contains(id)) {
            picks.swap(0, i);
        } else if !allowed.is_empty() {
            picks[0] = allowed[salt as usize % allowed.len()];
        }
        picks
    }

    /// Returns every unlocked move this Striker can include in their personal deck (archetype + defaults).
    pub fn all_available_deck_cards(&self) -> Vec<CardId> {
        let mut pool = Vec::new();
        for cid in self.draftable_archetype_cards() {
            if !pool.contains(&cid) {
                pool.push(cid);
            }
        }
        for cid in STARTER_DEFAULT_CARDS {
            if !pool.contains(&cid) {
                pool.push(cid);
            }
        }
        pool
    }
}

#[cfg(test)]
mod reserve_tests {
    use super::*;

    #[test]
    fn mixed_copies_keep_their_upgrade_and_order_across_benching() {
        use CardId::*;
        let mut ps = PersistentStriker::from_starter(StrikerId::Juliette, RoleSlot::Striker);
        ps.deck = vec![
            JulietteFirePunch, BasicSmack, JulietteFirePunch, BasicDash, BasicDash, BasicBlock,
        ];
        assert!(ps.upgrade_card(JulietteFirePunch));
        assert!(ps.bench(JulietteFirePunch, false));
        assert_eq!(ps.deck[0], JulietteFirePunch);
        assert_eq!(ps.upgraded_count(JulietteFirePunch), 1);
        assert!(!ps.bench(JulietteFirePunch, true));
        assert!(ps.field_copy(0));
        assert!(ps.bench(JulietteFirePunch, true));
        assert_eq!(ps.upgraded_count(JulietteFirePunch), 0);
        assert_eq!(ps.reserve, vec![(JulietteFirePunch, true)]);
        assert!(ps.field_copy(0));
        assert_eq!(ps.upgraded_count(JulietteFirePunch), 1);
        assert!(ps.reserve.is_empty());
    }

    #[test]
    fn capped_reward_is_preserved_until_a_slot_opens() {
        let mut ps = PersistentStriker::from_starter(StrikerId::Juliette, RoleSlot::Striker);
        let id = CardId::JulietteFirePunch;
        for _ in 0..4 {
            assert!(ps.draft_card(id).is_some());
        }
        let original = ps.deck.clone();
        assert_eq!(ps.draft_card(id), None);
        assert!(!ps.field_copy(0));
        assert_eq!(ps.deck, original);
        assert_eq!(ps.reserve, vec![(id, false)]);
        assert!(ps.bench(id, false));
        assert!(ps.field_copy(0));
        assert_eq!(ps.deck.iter().filter(|&&c| c == id).count(), 4);
        assert_eq!(ps.reserve.len(), 1);
    }
}

/// Selectable sideline coach persona/gender for the player's club.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum CoachGender {
    #[default]
    Male,
    Female,
}

impl CoachGender {
    pub fn toggle(self) -> Self {
        match self {
            CoachGender::Male => CoachGender::Female,
            CoachGender::Female => CoachGender::Male,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CoachGender::Male => "Male",
            CoachGender::Female => "Female",
        }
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
    #[serde(default)]
    pub coach_gender: CoachGender,
    #[serde(default)]
    pub relics: Vec<CoachRelicId>,
    #[serde(default)]
    pub bonds: Vec<PairBond>,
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
            coach_gender: CoachGender::Male,
            relics: Vec::new(),
            bonds: init_squad_bonds(drafted),
        }
    }

    pub fn striker(&self, slot: RoleSlot) -> &PersistentStriker {
        &self.strikers[slot.index()]
    }

    pub fn striker_mut(&mut self, slot: RoleSlot) -> &mut PersistentStriker {
        &mut self.strikers[slot.index()]
    }

    pub fn lineup_ids(&self) -> [StrikerId; 3] {
        [
            self.strikers[0].id,
            self.strikers[1].id,
            self.strikers[2].id,
        ]
    }

    pub fn swap_roles(&mut self, slot_a: RoleSlot, slot_b: RoleSlot) {
        if slot_a == slot_b {
            self.strikers[slot_a.index()].role = slot_a;
            return;
        }
        self.strikers.swap(slot_a.index(), slot_b.index());
        self.strikers[slot_a.index()].role = slot_a;
        self.strikers[slot_b.index()].role = slot_b;
    }

    pub fn assign_striker_to_slot(&mut self, slot: RoleSlot, id: StrikerId) {
        if let Some(other_slot) = RoleSlot::ALL
            .into_iter()
            .find(|&r| self.strikers[r.index()].id == id)
        {
            if other_slot != slot {
                self.swap_roles(slot, other_slot);
            }
            return;
        }
        self.strikers[slot.index()] = PersistentStriker::from_starter(id, slot);
        let lineup = self.lineup_ids();
        self.bonds = sync_bonds_for_lineup(&self.bonds, lineup);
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

/// Grants `xp` to `ps`, resolving level-ups (`+2` all stats/level) and newly unlocked tier cards.
pub fn grant_xp_and_level_up(ps: &mut PersistentStriker, xp: u32) -> Vec<CardId> {
    ps.career_xp += xp;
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
    let xp = if activity == TrainingActivity::TeamBonding {
        35
    } else {
        45
    };
    grant_xp_and_level_up(ps, xp)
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
    let has_analyst = roster.relics.contains(&CoachRelicId::AnalystLens);
    roster.training_points += if player_won { 4 } else { 3 };
    roster.draft_picks_available += 2;
    let mut leveled = Vec::new();
    for persistent in &mut roster.strikers {
        let entity = match_state.arena.striker(TeamSide::Player, persistent.role);
        let raw_xp = entity.contribution.compute_match_xp(player_won) + entity.xp_in_match;
        let earned = if has_analyst {
            ((raw_xp as f32) * 1.30).round() as u32
        } else {
            raw_xp
        };
        let start_lvl = persistent.level;
        let unlocked_now = grant_xp_and_level_up(persistent, earned);
        if persistent.level > start_lvl {
            leveled.push((persistent.id, persistent.level, unlocked_now));
        }
    }
    leveled
}
