use serde::{Deserialize, Serialize};

use crate::awakenings::{awakening_def, awakening_pool_for_striker, AwakeningId};
use crate::campaign::{grant_xp_and_level_up, ClubRoster, CoachGender, PersistentStriker};
use crate::cards::{card_def, lcg_next_u64, CardId, CardOrigin, CardOwner, MoveTag};
use crate::match_sim::MatchState;
use crate::roster::{all_strikers, StrikerId};
use crate::stats::{RoleSlot, TeamSide};

/// Slay-the-Spire style Sideline Coach relics/badges unlocked across a Roguelite Season Run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CoachRelicId {
    TouchlineMegaphone,
    TrashTalkMic,
    ChronoWhistle,
    LaminatedPlaybook,
    TacticalHeadset,
    SnapAudible,
    ExtraPracticeKeys,
    GoldSponsorship,
    MascotCharm,
    AnalystLens,
    ConditioningShaker,
    ClutchStopwatch,
}

impl CoachRelicId {
    pub const ALL: [CoachRelicId; 12] = [
        CoachRelicId::TouchlineMegaphone,
        CoachRelicId::TrashTalkMic,
        CoachRelicId::ChronoWhistle,
        CoachRelicId::LaminatedPlaybook,
        CoachRelicId::TacticalHeadset,
        CoachRelicId::SnapAudible,
        CoachRelicId::ExtraPracticeKeys,
        CoachRelicId::GoldSponsorship,
        CoachRelicId::MascotCharm,
        CoachRelicId::AnalystLens,
        CoachRelicId::ConditioningShaker,
        CoachRelicId::ClutchStopwatch,
    ];

    pub fn name(self) -> &'static str {
        match self {
            CoachRelicId::TouchlineMegaphone => "Touchline Megaphone",
            CoachRelicId::TrashTalkMic => "Trash-Talk Mic",
            CoachRelicId::ChronoWhistle => "Chrono Whistle",
            CoachRelicId::LaminatedPlaybook => "Laminated Playbook",
            CoachRelicId::TacticalHeadset => "Tactical Headset",
            CoachRelicId::SnapAudible => "Snap Audible",
            CoachRelicId::ExtraPracticeKeys => "Extra Practice Keys",
            CoachRelicId::GoldSponsorship => "Credit Sponsorship",
            CoachRelicId::MascotCharm => "Mascot Charm",
            CoachRelicId::AnalystLens => "Analyst Lens",
            CoachRelicId::ConditioningShaker => "Conditioning Shaker",
            CoachRelicId::ClutchStopwatch => "Clutch Stopwatch",
        }
    }

    pub fn short_desc(self) -> &'static str {
        match self {
            CoachRelicId::TouchlineMegaphone => {
                "Allies within 300px of Sideline Coach gain +20% Stamina Regen & +12% KB Resist."
            }
            CoachRelicId::TrashTalkMic => {
                "Coach Emote shaves 2.0s off Coach Tactic cooldown (8.0s internal cooldown)."
            }
            CoachRelicId::ChronoWhistle => {
                "Coach Call interval cooldown -3.0s (12.0s -> 9.0s)."
            }
            CoachRelicId::LaminatedPlaybook => {
                "Active Coach Tactics last +3.0s (8.0s -> 11.0s)."
            }
            CoachRelicId::TacticalHeadset => "+1 Coach Hand Size (3 -> 4).",
            CoachRelicId::SnapAudible => {
                "Changing a Striker's Focus Order in LivePoint grants +50 Guard & 1.8s Haste (6.0s CD)."
            }
            CoachRelicId::ExtraPracticeKeys => {
                "+25% Stat & XP gains on Club Turn Trainings & +1 Event Reroll per week."
            }
            CoachRelicId::GoldSponsorship => "+25 CR extra Credits after every match.",
            CoachRelicId::MascotCharm => {
                "+50% Pairwise Bond XP from Club Events & match assists."
            }
            CoachRelicId::AnalystLens => {
                "+30% Striker Match XP & +1 extra draft reroll per match."
            }
            CoachRelicId::ConditioningShaker => {
                "All allies gain +65 Guard at every kickoff."
            }
            CoachRelicId::ClutchStopwatch => {
                "Breaking an enemy Goal Barrier restores +20 Stamina to all allies."
            }
        }
    }

    pub fn shop_price(self) -> u32 {
        match self {
            CoachRelicId::GoldSponsorship => 80,
            CoachRelicId::TrashTalkMic
            | CoachRelicId::MascotCharm
            | CoachRelicId::ConditioningShaker => 85,
            CoachRelicId::TouchlineMegaphone
            | CoachRelicId::LaminatedPlaybook
            | CoachRelicId::ClutchStopwatch => 90,
            CoachRelicId::ChronoWhistle
            | CoachRelicId::SnapAudible
            | CoachRelicId::AnalystLens => 95,
            CoachRelicId::TacticalHeadset => 100,
            CoachRelicId::ExtraPracticeKeys => 105,
        }
    }
}

pub const PAIR_BOND_LV1_XP: u32 = 60;
pub const PAIR_BOND_LV2_XP: u32 = 140;
pub const PAIR_BOND_LV3_XP: u32 = 240;

pub const DUO_COMBO_CARDS: [CardId; 3] = [
    CardId::DuoTwinBlitz,
    CardId::DuoCrossfireVolley,
    CardId::DuoFortressCounter,
];

/// Pairwise relationship bond between two Strikers on the club roster.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairBond {
    pub a: StrikerId,
    pub b: StrikerId,
    pub xp: u32,
    pub level: u8,
    pub duo_card: CardId,
}

impl PairBond {
    pub fn matches(&self, x: StrikerId, y: StrikerId) -> bool {
        (self.a == x && self.b == y) || (self.a == y && self.b == x)
    }
}

pub fn bond_level_for_xp(xp: u32) -> u8 {
    if xp >= PAIR_BOND_LV3_XP {
        3
    } else if xp >= PAIR_BOND_LV2_XP {
        2
    } else if xp >= PAIR_BOND_LV1_XP {
        1
    } else {
        0
    }
}

fn striker_order_idx(id: StrikerId) -> usize {
    match id {
        StrikerId::Juliette => 0,
        StrikerId::Dubu => 1,
        StrikerId::Kai => 2,
        StrikerId::Estelle => 3,
        StrikerId::Era => 4,
        StrikerId::X => 5,
        StrikerId::Juno => 6,
        StrikerId::Asher => 7,
        StrikerId::Atlas => 8,
        StrikerId::Luna => 9,
        StrikerId::Drekar => 10,
        StrikerId::AiMi => 11,
        StrikerId::Rune => 12,
        StrikerId::Zentaro => 13,
        StrikerId::Rasmus => 14,
        StrikerId::Finii => 15,
        StrikerId::Kazan => 16,
        StrikerId::Mako => 17,
        StrikerId::Nao => 18,
        StrikerId::Octavia => 19,
        StrikerId::Vyce => 20,
    }
}

pub fn canonical_striker_pair(a: StrikerId, b: StrikerId) -> (StrikerId, StrikerId) {
    if striker_order_idx(a) <= striker_order_idx(b) {
        (a, b)
    } else {
        (b, a)
    }
}

/// Deterministically maps any unordered `(StrikerId, StrikerId)` pair to one of the 3 Duo Combo cards.
pub fn duo_card_for_pair(a: StrikerId, b: StrikerId) -> CardId {
    let (x, y) = canonical_striker_pair(a, b);
    let ix = striker_order_idx(x);
    let iy = striker_order_idx(y);
    match (ix, iy) {
        // Canonical Team SSR (Dubu=1, Estelle=3, Juliette=0) -> 3 distinct Duo cards
        (0, 1) => CardId::DuoTwinBlitz,
        (0, 3) => CardId::DuoCrossfireVolley,
        (1, 3) => CardId::DuoFortressCounter,
        // Canonical Rival Squad (Era=4, Kai=2, X=5) -> 3 distinct Duo cards
        (2, 5) => CardId::DuoTwinBlitz,
        (2, 4) => CardId::DuoCrossfireVolley,
        (4, 5) => CardId::DuoFortressCounter,
        _ => DUO_COMBO_CARDS[(ix * 5 + iy * 3) % 3],
    }
}

/// Initializes the 3 pairwise bonds for a 3-Striker lineup, guaranteeing all 3 pairs receive distinct Duo Combo cards.
pub fn init_squad_bonds(lineup: [StrikerId; 3]) -> Vec<PairBond> {
    let raw_pairs = [
        canonical_striker_pair(lineup[0], lineup[1]),
        canonical_striker_pair(lineup[0], lineup[2]),
        canonical_striker_pair(lineup[1], lineup[2]),
    ];
    let mut used = [false; 3];
    let mut bonds = Vec::with_capacity(3);
    for (a, b) in raw_pairs {
        let preferred = duo_card_for_pair(a, b);
        let pref_idx = DUO_COMBO_CARDS
            .iter()
            .position(|&c| c == preferred)
            .unwrap_or(0);
        let chosen_idx = if !used[pref_idx] {
            pref_idx
        } else {
            (0..3).find(|&i| !used[i]).unwrap_or(pref_idx)
        };
        used[chosen_idx] = true;
        bonds.push(PairBond {
            a,
            b,
            xp: 0,
            level: 0,
            duo_card: DUO_COMBO_CARDS[chosen_idx],
        });
    }
    bonds
}

/// Keeps `bonds` aligned with `lineup`, preserving existing XP/levels for pairs that remain together.
pub fn sync_bonds_for_lineup(existing: &[PairBond], lineup: [StrikerId; 3]) -> Vec<PairBond> {
    let mut fresh = init_squad_bonds(lineup);
    for b in &mut fresh {
        if let Some(prev) = existing.iter().find(|p| p.matches(b.a, b.b)) {
            b.xp = prev.xp;
            b.level = bond_level_for_xp(prev.xp);
        }
    }
    fresh
}

/// Awards pairwise Bond XP (applying `MascotCharm` +50%), updates level, and adds `duo_card` to `manager_deck` at Lv 3.
/// Returns `Some((new_level, unlocked_duo_card))` if the bond leveled up.
pub fn award_pair_bond_xp(
    bonds: &mut [PairBond],
    a: StrikerId,
    b: StrikerId,
    raw_xp: u32,
    relics: &[CoachRelicId],
    manager_deck: &mut Vec<CardId>,
) -> Option<(u8, Option<CardId>)> {
    if a == b || raw_xp == 0 {
        return None;
    }
    let gained = if relics.contains(&CoachRelicId::MascotCharm) {
        (raw_xp * 3 + 1) / 2
    } else {
        raw_xp
    };
    let bond = bonds.iter_mut().find(|p| p.matches(a, b))?;
    let prev_lvl = bond.level;
    bond.xp += gained;
    bond.level = bond_level_for_xp(bond.xp);
    if bond.level > prev_lvl {
        let mut unlocked_card = None;
        if bond.level >= 3 && !manager_deck.contains(&bond.duo_card) {
            manager_deck.push(bond.duo_card);
            unlocked_card = Some(bond.duo_card);
        }
        Some((bond.level, unlocked_card))
    } else {
        None
    }
}

pub const REGULAR_SEASON_TURNS: u32 = 5;
pub const POSTSEASON_TURNS: u32 = 3;

pub fn turns_for_stage(playoff_round: Option<u32>) -> u32 {
    if playoff_round.is_some() {
        POSTSEASON_TURNS
    } else {
        REGULAR_SEASON_TURNS
    }
}

/// Visual & thematic bucket for Pick-3 Club Turn events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ClubEventCategory {
    StatTraining,
    Relationship,
    Credits,
    StrikerCards,
    CoachPlaybook,
    StoryChain,
}

impl ClubEventCategory {
    pub fn label(self) -> &'static str {
        match self {
            ClubEventCategory::StatTraining => "TRAINING",
            ClubEventCategory::Relationship => "BOND",
            ClubEventCategory::Credits => "CREDITS",
            ClubEventCategory::StrikerCards => "CARDS",
            ClubEventCategory::CoachPlaybook => "COACH",
            ClubEventCategory::StoryChain => "CHAIN",
        }
    }
}

/// Targeting scope for a Club Turn event option.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ClubEventTargetMode {
    Solo,
    Duo,
    Team,
    Coach,
    RoleFixed(RoleSlot),
}

impl ClubEventTargetMode {
    pub fn label(self) -> &'static str {
        match self {
            ClubEventTargetMode::Solo => "SOLO",
            ClubEventTargetMode::Duo => "DUO",
            ClubEventTargetMode::Team => "SQUAD",
            ClubEventTargetMode::Coach => "COACH",
            ClubEventTargetMode::RoleFixed(RoleSlot::Goalie) => "GOALIE",
            ClubEventTargetMode::RoleFixed(RoleSlot::Midfield) => "MIDFIELD",
            ClubEventTargetMode::RoleFixed(RoleSlot::Striker) => "FORWARD",
        }
    }
}

/// Pending 3-card reward pick triggered immediately after choosing a card-drafting Club Event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TurnBonusDraft {
    StrikerCard {
        slot: RoleSlot,
        choices: [CardId; 3],
        upgraded: bool,
    },
    CoachCard {
        choices: [CardId; 3],
    },
}

/// 47 Club Turn Events spanning Stat Drills, Pair Bonds, Credits, Striker Cards, Coach Playbook,
/// Sequential Story Chains, and Conditional Events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ClubEventId {
    // A. Stat Building (11)
    IronBodyDrill,
    HeavyHitClinic,
    CardioCircuit,
    SprintFootwork,
    TapeStudyLab,
    GravityChamber,
    CryoReflexPod,
    GoalieCreaseClinic,
    MidfieldTempoLab,
    StrikerFinishingCamp,
    FullSquadConditioning,
    // B. Relationship Building (7)
    DuoWallSparring,
    DuoPassAndMove,
    DuoBobaHangout,
    DuoArcadeRivalry,
    TeamHotpotNight,
    LockerRoomIcebreaker,
    SynchronizedComboLab,
    // C. Credits & Economy (6)
    AhtenSponsorShoot,
    ClarionTechShowcase,
    StreetShowmatchPurse,
    MerchAutographSigning,
    BoostersFundraiserGala,
    EquipmentLiquidation,
    // D. Striker Cards & Deck Forge (6)
    AcademyGuestMentor,
    SecretScrollArchive,
    SignatureAnvilSession,
    PrecisionDeckTrim,
    MirrorImageDrill,
    CrossKitBreakthrough,
    // E. Coach Cards & Sideline Mastery (5)
    ChalkboardSymposium,
    VeteranCoachClinic,
    RivalTapeIntercept,
    LeagueEquipmentGrant,
    TouchlineAudibleDrill,
    // F. Sequential 3-Step Story Chains & Situational Conditionals (12)
    ClarionChain1Invite,
    ClarionChain2Calibration,
    ClarionChain3Breakthrough,
    StreetChain1Qualifier,
    StreetChain2Showdown,
    StreetChain3Champion,
    DocuChain1Pilot,
    DocuChain2Spotlight,
    DocuChain3Premiere,
    ComebackFilmSession,
    UndefeatedMediaFrenzy,
    PlayoffChampionshipCamp,
}

impl ClubEventId {
    pub const ALL: [ClubEventId; 47] = [
        ClubEventId::IronBodyDrill,
        ClubEventId::HeavyHitClinic,
        ClubEventId::CardioCircuit,
        ClubEventId::SprintFootwork,
        ClubEventId::TapeStudyLab,
        ClubEventId::GravityChamber,
        ClubEventId::CryoReflexPod,
        ClubEventId::GoalieCreaseClinic,
        ClubEventId::MidfieldTempoLab,
        ClubEventId::StrikerFinishingCamp,
        ClubEventId::FullSquadConditioning,
        ClubEventId::DuoWallSparring,
        ClubEventId::DuoPassAndMove,
        ClubEventId::DuoBobaHangout,
        ClubEventId::DuoArcadeRivalry,
        ClubEventId::TeamHotpotNight,
        ClubEventId::LockerRoomIcebreaker,
        ClubEventId::SynchronizedComboLab,
        ClubEventId::AhtenSponsorShoot,
        ClubEventId::ClarionTechShowcase,
        ClubEventId::StreetShowmatchPurse,
        ClubEventId::MerchAutographSigning,
        ClubEventId::BoostersFundraiserGala,
        ClubEventId::EquipmentLiquidation,
        ClubEventId::AcademyGuestMentor,
        ClubEventId::SecretScrollArchive,
        ClubEventId::SignatureAnvilSession,
        ClubEventId::PrecisionDeckTrim,
        ClubEventId::MirrorImageDrill,
        ClubEventId::CrossKitBreakthrough,
        ClubEventId::ChalkboardSymposium,
        ClubEventId::VeteranCoachClinic,
        ClubEventId::RivalTapeIntercept,
        ClubEventId::LeagueEquipmentGrant,
        ClubEventId::TouchlineAudibleDrill,
        ClubEventId::ClarionChain1Invite,
        ClubEventId::ClarionChain2Calibration,
        ClubEventId::ClarionChain3Breakthrough,
        ClubEventId::StreetChain1Qualifier,
        ClubEventId::StreetChain2Showdown,
        ClubEventId::StreetChain3Champion,
        ClubEventId::DocuChain1Pilot,
        ClubEventId::DocuChain2Spotlight,
        ClubEventId::DocuChain3Premiere,
        ClubEventId::ComebackFilmSession,
        ClubEventId::UndefeatedMediaFrenzy,
        ClubEventId::PlayoffChampionshipCamp,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ClubEventId::IronBodyDrill => "Iron Body Drill",
            ClubEventId::HeavyHitClinic => "Heavy Hit Clinic",
            ClubEventId::CardioCircuit => "Cardio Circuit",
            ClubEventId::SprintFootwork => "Sprint Footwork",
            ClubEventId::TapeStudyLab => "Tape Study Lab",
            ClubEventId::GravityChamber => "Gravity Chamber",
            ClubEventId::CryoReflexPod => "Cryo Reflex Pod",
            ClubEventId::GoalieCreaseClinic => "Crease Guard Clinic",
            ClubEventId::MidfieldTempoLab => "Midfield Tempo Lab",
            ClubEventId::StrikerFinishingCamp => "Finisher Camp",
            ClubEventId::FullSquadConditioning => "Squad Conditioning",
            ClubEventId::DuoWallSparring => "Duo Wall Sparring",
            ClubEventId::DuoPassAndMove => "Pass & Move Drill",
            ClubEventId::DuoBobaHangout => "Ahten Cafe Hangout",
            ClubEventId::DuoArcadeRivalry => "Arcade Rivalry",
            ClubEventId::TeamHotpotNight => "Team Hotpot Night",
            ClubEventId::LockerRoomIcebreaker => "Locker Icebreaker",
            ClubEventId::SynchronizedComboLab => "Sync Combo Lab",
            ClubEventId::AhtenSponsorShoot => "Ahten Sponsor Shoot",
            ClubEventId::ClarionTechShowcase => "Clarion Tech Demo",
            ClubEventId::StreetShowmatchPurse => "Street Showmatch",
            ClubEventId::MerchAutographSigning => "Merch Signing Tour",
            ClubEventId::BoostersFundraiserGala => "Booster Fundraiser",
            ClubEventId::EquipmentLiquidation => "Gear Liquidation",
            ClubEventId::AcademyGuestMentor => "Pro Mentor Session",
            ClubEventId::SecretScrollArchive => "Playbook Vault",
            ClubEventId::SignatureAnvilSession => "Gear Calibration (+)",
            ClubEventId::PrecisionDeckTrim => "Precision Deck Trim",
            ClubEventId::MirrorImageDrill => "Signature Echo Drill",
            ClubEventId::CrossKitBreakthrough => "Scrimmage Breakthrough",
            ClubEventId::ChalkboardSymposium => "Tactical Symposium",
            ClubEventId::VeteranCoachClinic => "Veteran Coach Clinic",
            ClubEventId::RivalTapeIntercept => "Scouting Intercept",
            ClubEventId::LeagueEquipmentGrant => "League Relic Grant",
            ClubEventId::TouchlineAudibleDrill => "Audible Cadence",
            ClubEventId::ClarionChain1Invite => "Clarion Invite",
            ClubEventId::ClarionChain2Calibration => "Core Calibration",
            ClubEventId::ClarionChain3Breakthrough => "Apex Awakening",
            ClubEventId::StreetChain1Qualifier => "Alley Qualifier",
            ClubEventId::StreetChain2Showdown => "Underground Rivals",
            ClubEventId::StreetChain3Champion => "Street Crown",
            ClubEventId::DocuChain1Pilot => "Docuseries Pilot",
            ClubEventId::DocuChain2Spotlight => "Prime-Time Feature",
            ClubEventId::DocuChain3Premiere => "Arena Premiere",
            ClubEventId::ComebackFilmSession => "Bounce-Back Film",
            ClubEventId::UndefeatedMediaFrenzy => "Win Streak Hype",
            ClubEventId::PlayoffChampionshipCamp => "Finals Lockdown",
        }
    }

    pub fn category(self) -> ClubEventCategory {
        match self {
            ClubEventId::IronBodyDrill
            | ClubEventId::HeavyHitClinic
            | ClubEventId::CardioCircuit
            | ClubEventId::SprintFootwork
            | ClubEventId::TapeStudyLab
            | ClubEventId::GravityChamber
            | ClubEventId::CryoReflexPod
            | ClubEventId::GoalieCreaseClinic
            | ClubEventId::MidfieldTempoLab
            | ClubEventId::StrikerFinishingCamp
            | ClubEventId::FullSquadConditioning
            | ClubEventId::ComebackFilmSession
            | ClubEventId::PlayoffChampionshipCamp => ClubEventCategory::StatTraining,
            ClubEventId::DuoWallSparring
            | ClubEventId::DuoPassAndMove
            | ClubEventId::DuoBobaHangout
            | ClubEventId::DuoArcadeRivalry
            | ClubEventId::TeamHotpotNight
            | ClubEventId::LockerRoomIcebreaker
            | ClubEventId::SynchronizedComboLab => ClubEventCategory::Relationship,
            ClubEventId::AhtenSponsorShoot
            | ClubEventId::ClarionTechShowcase
            | ClubEventId::StreetShowmatchPurse
            | ClubEventId::MerchAutographSigning
            | ClubEventId::BoostersFundraiserGala
            | ClubEventId::EquipmentLiquidation
            | ClubEventId::UndefeatedMediaFrenzy => ClubEventCategory::Credits,
            ClubEventId::AcademyGuestMentor
            | ClubEventId::SecretScrollArchive
            | ClubEventId::SignatureAnvilSession
            | ClubEventId::PrecisionDeckTrim
            | ClubEventId::MirrorImageDrill
            | ClubEventId::CrossKitBreakthrough => ClubEventCategory::StrikerCards,
            ClubEventId::ChalkboardSymposium
            | ClubEventId::VeteranCoachClinic
            | ClubEventId::RivalTapeIntercept
            | ClubEventId::LeagueEquipmentGrant
            | ClubEventId::TouchlineAudibleDrill => ClubEventCategory::CoachPlaybook,
            ClubEventId::ClarionChain1Invite
            | ClubEventId::ClarionChain2Calibration
            | ClubEventId::ClarionChain3Breakthrough
            | ClubEventId::StreetChain1Qualifier
            | ClubEventId::StreetChain2Showdown
            | ClubEventId::StreetChain3Champion
            | ClubEventId::DocuChain1Pilot
            | ClubEventId::DocuChain2Spotlight
            | ClubEventId::DocuChain3Premiere => ClubEventCategory::StoryChain,
        }
    }

    pub fn target_mode(self) -> ClubEventTargetMode {
        match self {
            ClubEventId::IronBodyDrill
            | ClubEventId::HeavyHitClinic
            | ClubEventId::CardioCircuit
            | ClubEventId::SprintFootwork
            | ClubEventId::TapeStudyLab
            | ClubEventId::GravityChamber
            | ClubEventId::CryoReflexPod
            | ClubEventId::ClarionTechShowcase
            | ClubEventId::EquipmentLiquidation
            | ClubEventId::AcademyGuestMentor
            | ClubEventId::SecretScrollArchive
            | ClubEventId::SignatureAnvilSession
            | ClubEventId::PrecisionDeckTrim
            | ClubEventId::MirrorImageDrill
            | ClubEventId::ClarionChain1Invite
            | ClubEventId::ClarionChain2Calibration
            | ClubEventId::ClarionChain3Breakthrough
            | ClubEventId::StreetChain2Showdown
            | ClubEventId::DocuChain2Spotlight => ClubEventTargetMode::Solo,
            ClubEventId::GoalieCreaseClinic => ClubEventTargetMode::RoleFixed(RoleSlot::Goalie),
            ClubEventId::MidfieldTempoLab => ClubEventTargetMode::RoleFixed(RoleSlot::Midfield),
            ClubEventId::StrikerFinishingCamp | ClubEventId::StreetShowmatchPurse => {
                ClubEventTargetMode::RoleFixed(RoleSlot::Striker)
            }
            ClubEventId::DuoWallSparring
            | ClubEventId::DuoPassAndMove
            | ClubEventId::DuoBobaHangout
            | ClubEventId::DuoArcadeRivalry
            | ClubEventId::DocuChain1Pilot => ClubEventTargetMode::Duo,
            ClubEventId::ChalkboardSymposium
            | ClubEventId::VeteranCoachClinic
            | ClubEventId::RivalTapeIntercept
            | ClubEventId::LeagueEquipmentGrant
            | ClubEventId::StreetChain3Champion
            | ClubEventId::UndefeatedMediaFrenzy => ClubEventTargetMode::Coach,
            ClubEventId::FullSquadConditioning
            | ClubEventId::TeamHotpotNight
            | ClubEventId::LockerRoomIcebreaker
            | ClubEventId::SynchronizedComboLab
            | ClubEventId::AhtenSponsorShoot
            | ClubEventId::MerchAutographSigning
            | ClubEventId::BoostersFundraiserGala
            | ClubEventId::CrossKitBreakthrough
            | ClubEventId::TouchlineAudibleDrill
            | ClubEventId::StreetChain1Qualifier
            | ClubEventId::DocuChain3Premiere
            | ClubEventId::ComebackFilmSession
            | ClubEventId::PlayoffChampionshipCamp => ClubEventTargetMode::Team,
        }
    }

    pub fn credit_cost(self) -> u32 {
        match self {
            ClubEventId::GravityChamber | ClubEventId::CryoReflexPod => 20,
            ClubEventId::SecretScrollArchive => 35,
            ClubEventId::LeagueEquipmentGrant => 55,
            _ => 0,
        }
    }

    pub fn badge_tag(self) -> Option<&'static str> {
        match self {
            ClubEventId::ClarionChain1Invite
            | ClubEventId::StreetChain1Qualifier
            | ClubEventId::DocuChain1Pilot => Some("CHAIN 1/3"),
            ClubEventId::ClarionChain2Calibration
            | ClubEventId::StreetChain2Showdown
            | ClubEventId::DocuChain2Spotlight => Some("CHAIN 2/3"),
            ClubEventId::ClarionChain3Breakthrough
            | ClubEventId::StreetChain3Champion
            | ClubEventId::DocuChain3Premiere => Some("FINALE 3/3"),
            ClubEventId::GravityChamber
            | ClubEventId::CryoReflexPod
            | ClubEventId::LockerRoomIcebreaker
            | ClubEventId::SynchronizedComboLab
            | ClubEventId::MerchAutographSigning
            | ClubEventId::BoostersFundraiserGala
            | ClubEventId::EquipmentLiquidation
            | ClubEventId::SecretScrollArchive
            | ClubEventId::PrecisionDeckTrim
            | ClubEventId::MirrorImageDrill
            | ClubEventId::LeagueEquipmentGrant
            | ClubEventId::TouchlineAudibleDrill
            | ClubEventId::ComebackFilmSession
            | ClubEventId::UndefeatedMediaFrenzy
            | ClubEventId::PlayoffChampionshipCamp => Some("CONDITIONAL"),
            _ => None,
        }
    }

    pub fn uses_target_a_upgrade_focus(self) -> bool {
        matches!(
            self,
            ClubEventId::CrossKitBreakthrough | ClubEventId::PlayoffChampionshipCamp
        )
    }
}

/// Rolled Pick-3 Event offer stored on `SeasonRunState::current_turn_offers`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClubEventOffer {
    pub id: ClubEventId,
    pub bonus_card: Option<CardId>,
    pub bonus_relic: Option<CoachRelicId>,
}

impl ClubEventOffer {
    pub fn summary(&self, club: &ClubRoster, run: &SeasonRunState) -> String {
        let boosted = club.relics.contains(&CoachRelicId::ExtraPracticeKeys)
            && self.id.category() == ClubEventCategory::StatTraining;
        let st_i = |v: u32| -> u32 {
            if boosted {
                ((v as f32) * 1.25).round() as u32
            } else {
                v
            }
        };
        match self.id {
            ClubEventId::IronBodyDrill => format!(
                "+{} RES, +{} PWR, +{} XP",
                st_i(6),
                st_i(2),
                st_i(30)
            ),
            ClubEventId::HeavyHitClinic => format!(
                "+{} PWR, +{} RES, +{} XP",
                st_i(6),
                st_i(2),
                st_i(30)
            ),
            ClubEventId::CardioCircuit => format!(
                "+{} END, +{} SPD, +{} XP",
                st_i(6),
                st_i(2),
                st_i(30)
            ),
            ClubEventId::SprintFootwork => format!(
                "+{} SPD, +{} END, +{} XP",
                st_i(6),
                st_i(2),
                st_i(30)
            ),
            ClubEventId::TapeStudyLab => format!(
                "+{} WIT, +{} SPD, +{} XP",
                st_i(6),
                st_i(2),
                st_i(30)
            ),
            ClubEventId::GravityChamber => format!(
                "+{} PWR, +{} END, +{} XP",
                st_i(10),
                st_i(6),
                st_i(35)
            ),
            ClubEventId::CryoReflexPod => format!(
                "+{} SPD, +{} WIT, +{} XP",
                st_i(10),
                st_i(6),
                st_i(35)
            ),
            ClubEventId::GoalieCreaseClinic => format!(
                "+{} RES, +{} WIT, +{} XP",
                st_i(8),
                st_i(5),
                st_i(40)
            ),
            ClubEventId::MidfieldTempoLab => format!(
                "+{} WIT, +{} SPD, +{} XP",
                st_i(7),
                st_i(6),
                st_i(40)
            ),
            ClubEventId::StrikerFinishingCamp => format!(
                "+{} PWR, +{} SPD, +{} XP",
                st_i(8),
                st_i(5),
                st_i(40)
            ),
            ClubEventId::FullSquadConditioning => format!("+{} ALL STATS", st_i(3)),
            ClubEventId::DuoWallSparring => "+4 RES, +4 PWR · +25 XP · +45 Bond XP".to_string(),
            ClubEventId::DuoPassAndMove => "+4 SPD, +4 WIT · +25 XP · +45 Bond XP".to_string(),
            ClubEventId::DuoBobaHangout => "+3 END, +3 WIT · +70 Bond XP".to_string(),
            ClubEventId::DuoArcadeRivalry => "+5 PWR, +3 SPD · +55 Bond XP".to_string(),
            ClubEventId::TeamHotpotNight => "+35 Bond XP all · +3 END all".to_string(),
            ClubEventId::LockerRoomIcebreaker => "Lowest Pair: +80 Bond XP & +35 XP".to_string(),
            ClubEventId::SynchronizedComboLab => "Bonded Pair (Lv1+): +75 Bond XP & +5 WIT".to_string(),
            ClubEventId::AhtenSponsorShoot => "+60 CR & +15 Bond XP all".to_string(),
            ClubEventId::ClarionTechShowcase => "+75 CR & +4 WIT".to_string(),
            ClubEventId::StreetShowmatchPurse => "+80 CR & +4 PWR".to_string(),
            ClubEventId::MerchAutographSigning => format!("+{} CR", 65 + run.wins * 12),
            ClubEventId::BoostersFundraiserGala => "+100 CR & +20 Bond XP all".to_string(),
            ClubEventId::EquipmentLiquidation => "Cut 1 Basic & +60 CR".to_string(),
            ClubEventId::AcademyGuestMentor => "Draft 1 Card & +35 XP".to_string(),
            ClubEventId::SecretScrollArchive => "Draft 1 Card (+)".to_string(),
            ClubEventId::SignatureAnvilSession => "Upgrade (+) 1 Card & +35 XP".to_string(),
            ClubEventId::PrecisionDeckTrim => "Cut 1 Basic & +5 SPD".to_string(),
            ClubEventId::MirrorImageDrill => "Duplicate 1 Signature Card".to_string(),
            ClubEventId::CrossKitBreakthrough => "+55 XP all & Upgrade (+) 1 Card".to_string(),
            ClubEventId::ChalkboardSymposium => "Draft 1 Coach Tactic".to_string(),
            ClubEventId::VeteranCoachClinic => "Draft 1 Coach Tactic & +30 CR".to_string(),
            ClubEventId::RivalTapeIntercept => {
                let cname = self
                    .bonus_card
                    .map(|c| card_def(c, CardOwner::Manager).name)
                    .unwrap_or_else(|| "Coach Tactic".to_string());
                format!("[{}] & +3 WIT all", cname)
            }
            ClubEventId::LeagueEquipmentGrant => {
                let rname = self
                    .bonus_relic
                    .map(|r| r.name())
                    .unwrap_or("Coach Relic");
                format!("Relic [{}]", rname)
            }
            ClubEventId::TouchlineAudibleDrill => "+5 SPD & +5 WIT all & +45 CR".to_string(),
            ClubEventId::ClarionChain1Invite => "+50 CR & +5 WIT".to_string(),
            ClubEventId::ClarionChain2Calibration => "+8 SPD, +8 END & Upgrade (+) 1 Card".to_string(),
            ClubEventId::ClarionChain3Breakthrough => "1 Awakening (or +10 All) & +65 CR".to_string(),
            ClubEventId::StreetChain1Qualifier => "+3 PWR, +3 SPD all & +40 CR".to_string(),
            ClubEventId::StreetChain2Showdown => "+40 Bond XP all & Draft 1 Card".to_string(),
            ClubEventId::StreetChain3Champion => "+120 CR, +5 PWR all & Draft 1 Tactic".to_string(),
            ClubEventId::DocuChain1Pilot => "+45 CR & +45 Bond XP".to_string(),
            ClubEventId::DocuChain2Spotlight => "+75 CR, +7 WIT & Upgrade (+) 1 Card".to_string(),
            ClubEventId::DocuChain3Premiere => {
                let rname = self
                    .bonus_relic
                    .map(|r| r.name())
                    .unwrap_or("Coach Relic");
                format!("+85 Bond XP all & Relic [{}]", rname)
            }
            ClubEventId::ComebackFilmSession => format!(
                "+{} RES/WIT, +{} XP & +30 Bond XP",
                st_i(5),
                st_i(50)
            ),
            ClubEventId::UndefeatedMediaFrenzy => "+110 CR & Draft 1 Tactic".to_string(),
            ClubEventId::PlayoffChampionshipCamp => {
                format!("+{} ALL STATS & Upgrade (+) 1 Card", st_i(6))
            }
        }
    }
}

/// Weekly rotating Club Shop inventory and scaling Basic-card cut service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeeklyShopState {
    pub relics: Vec<(CoachRelicId, u32, bool /* sold */)>,
    pub coach_cards: Vec<(CardId, u32, bool /* sold */)>,
    pub upgrade_price: u32,
    pub upgrade_used: bool,
    pub cut_base_price: u32,
    pub cuts_used: u32,
}

/// Canonical Rival Club generated for a regular-season week or playoff round.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RivalClubSpec {
    pub club_name: String,
    pub lineup: [StrikerId; 3],
    pub custom_decks: [Option<Vec<CardId>>; 3],
    pub stat_bonus_all: f32,
    pub awakenings: [Vec<AwakeningId>; 3],
    pub upgraded_copies: [Vec<(CardId, usize)>; 3],
    pub relics: Vec<CoachRelicId>,
}

struct CanonicalClubTemplate {
    name: &'static str,
    lineup: [StrikerId; 3],
    archetype_paths: [usize; 3],
}

const CANONICAL_CLUB_TEMPLATES: [CanonicalClubTemplate; 6] = [
    CanonicalClubTemplate {
        name: "Clarion Corp",
        lineup: [StrikerId::Era, StrikerId::Estelle, StrikerId::Kai],
        archetype_paths: [0, 0, 1],
    },
    CanonicalClubTemplate {
        name: "Ember Syndicate",
        lineup: [StrikerId::Dubu, StrikerId::Kai, StrikerId::Juliette],
        archetype_paths: [0, 0, 0],
    },
    CanonicalClubTemplate {
        name: "Frostfire AC",
        lineup: [StrikerId::Dubu, StrikerId::Estelle, StrikerId::X],
        archetype_paths: [1, 1, 0],
    },
    CanonicalClubTemplate {
        name: "Skyline Athletic",
        lineup: [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette],
        archetype_paths: [2, 2, 1],
    },
    CanonicalClubTemplate {
        name: "Iron Curtain",
        lineup: [StrikerId::Dubu, StrikerId::Era, StrikerId::X],
        archetype_paths: [1, 1, 2],
    },
    CanonicalClubTemplate {
        name: "Apex Strikers",
        lineup: [StrikerId::Era, StrikerId::Kai, StrikerId::X],
        archetype_paths: [2, 2, 1],
    },
];

fn rival_lineup(
    player: [StrikerId; 3],
    template: [StrikerId; 3],
    mut draw: u64,
) -> [StrikerId; 3] {
    let mut available: Vec<_> = all_strikers()
        .into_iter()
        .filter(|id| !player.contains(id))
        .map(|id| (id, crate::roster::striker_template(id).preferred_role))
        .collect();
    // Break ties per fixture without consuming the playoff relic draw.
    for i in (1..available.len()).rev() {
        let j = (lcg_next_u64(&mut draw) >> 32) as usize % (i + 1);
        available.swap(i, j);
    }
    // Fill every natural role before using a substitute out of position.
    // Otherwise a missing keeper can take the only available midfielder.
    let mut slots = [None; 3];
    for role in RoleSlot::ALL {
        let i = role.index();
        let best = available
            .iter()
            .enumerate()
            .filter(|(_, (_, preferred))| *preferred == role)
            .max_by_key(|(_, (id, _))| *id == template[i]);
        if let Some((index, _)) = best {
            slots[i] = Some(available.remove(index).0);
        }
    }
    for (slot, preferred) in slots.iter_mut().zip(template) {
        if slot.is_none() {
            let index = available.iter().position(|&(id, _)| id == preferred).unwrap_or(0);
            *slot = Some(available.remove(index).0);
        }
    }
    slots.map(Option::unwrap)
}

/// In each Striker's path order. Later picks complement the first as the season progresses.
fn rival_awakening_order(id: StrikerId, path: usize) -> [AwakeningId; 3] {
    use AwakeningId::*;
    let paths = match id {
        StrikerId::Juliette => [
            [SparkOfIgnition, WildfireCatalyst, CloseQuartersFury],
            [RelentlessTempo, IronFootwork, CloseQuartersFury],
            [IronFootwork, CloseQuartersFury, MirageDrive],
        ],
        StrikerId::Dubu => [
            [FiveStarChef, ImmovableObject, CoreOverclock],
            [ImmovableObject, CoreOverclock, IronFootwork],
            [PerpetualRoll, IronFootwork, ImmovableObject],
        ],
        StrikerId::Kai => [
            [SparkOfIgnition, WildfireCatalyst, CoreOverclock],
            [CoreOverclock, MirageDrive, CloseQuartersFury],
            [CaptainPresence, CoreOverclock, MirageDrive],
        ],
        StrikerId::Estelle => [
            [DeadeyeScope, CoreOverclock, CurvedTrajectory],
            [AbsoluteZero, DeadeyeScope, CoreOverclock],
            [CurvedTrajectory, CoreOverclock, DeadeyeScope],
        ],
        StrikerId::Era => [
            [CursedGround, CurvedTrajectory, KaleidoscopeSwarm],
            [FaeBlessing, CaptainPresence, CurvedTrajectory],
            [KaleidoscopeSwarm, CurvedTrajectory, CaptainPresence],
        ],
        StrikerId::X => [
            [DeathlessRage, CloseQuartersFury, Headhunter],
            [Headhunter, CloseQuartersFury, DeathlessRage],
            [ImmovableObject, CloseQuartersFury, DeathlessRage],
        ],
        _ => {
            let pool = awakening_pool_for_striker(id);
            return [pool[path], pool[3 + path], pool[3 + (path + 1) % 3]];
        }
    };
    paths[path]
}

/// Generates a non-overlapping canonical rival club scaled to `week_idx` (1..=8) or `playoff_round` (0..=2).
pub fn generate_canonical_rival(
    player_ids: [StrikerId; 3],
    week_idx: u32,
    playoff_round: Option<u32>,
    seed: u64,
) -> RivalClubSpec {
    let mut rng = seed
        ^ ((week_idx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
        ^ (playoff_round.unwrap_or(99) as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9);

    // Deal a schedule once per seed. The last two weeks are return fixtures,
    // and each playoff round faces a different club from the remaining four.
    let mut order = std::array::from_fn::<_, { CANONICAL_CLUB_TEMPLATES.len() }, _>(|i| i);
    let mut draw = seed;
    for i in (1..order.len()).rev() {
        let j = (lcg_next_u64(&mut draw) >> 32) as usize % (i + 1);
        order.swap(i, j);
    }
    let fixture = playoff_round.map_or(week_idx.saturating_sub(1) as usize, |p| 8 + p as usize);
    let tpl = &CANONICAL_CLUB_TEMPLATES[order[fixture % order.len()]];

    let lineup = rival_lineup(player_ids, tpl.lineup, rng);

    let stat_bonus_all = match playoff_round {
        Some(0) => 17.0,
        Some(1) => 20.0,
        Some(_) => 24.0,
        None => (week_idx.clamp(1, 8) - 1) as f32 * 2.0,
    };

    let mut custom_decks: [Option<Vec<CardId>>; 3] = [None, None, None];
    let mut awakenings: [Vec<AwakeningId>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    let mut upgraded_copies: [Vec<(CardId, usize)>; 3] = [Vec::new(), Vec::new(), Vec::new()];

    let awk_count = match playoff_round {
        Some(0) => 2,
        Some(_) => 3,
        None if week_idx >= 7 => 2,
        None if week_idx >= 4 => 1,
        None => 0,
    };
    let upgrade_target_total = match playoff_round {
        Some(0) => 3,
        Some(1) => 4,
        Some(_) => 5,
        None if week_idx >= 7 => 3,
        None if week_idx >= 5 => 1,
        None => 0,
    };

    for i in 0..3 {
        let sid = lineup[i];
        let path_idx = (tpl.archetype_paths[i] + fixture / order.len() + playoff_round.unwrap_or(0) as usize) % 3;
        let full_archetype = crate::archetype_cards::build_archetype_preset_deck(sid, path_idx);
        let deck: Vec<CardId> = if playoff_round.is_none() && week_idx <= 1 {
            // Week 1 rookie opponents mix basics + 4 tier-1 signatures
            let sigs: Vec<CardId> = crate::archetype_cards::striker_path_unlock_tiers(sid, path_idx)
                .iter()
                .filter(|(lvl, _)| *lvl <= 1)
                .map(|(_, c)| *c)
                .take(2)
                .collect();
            let s0 = sigs.first().copied().unwrap_or(full_archetype[0]);
            let s1 = sigs.get(1).copied().unwrap_or(s0);
            vec![
                CardId::BasicSmack,
                CardId::BasicSmack,
                CardId::BasicDash,
                CardId::BasicDash,
                CardId::BasicBlock,
                CardId::BasicBlock,
                s0,
                s0,
                s1,
                s1,
            ]
        } else if playoff_round.is_none() && week_idx == 2 {
            // Week 2 rivals mix 4 basics + 6 archetype cards
            vec![
                CardId::BasicSmack,
                CardId::BasicDash,
                CardId::BasicDash,
                CardId::BasicBlock,
                full_archetype[0],
                full_archetype[0],
                full_archetype[1],
                full_archetype[1],
                full_archetype[2 % full_archetype.len()],
                full_archetype[3 % full_archetype.len()],
            ]
        } else {
            full_archetype
        };

        awakenings[i] = rival_awakening_order(sid, path_idx)[..awk_count].to_vec();

        if upgrade_target_total > 0 {
            let mut upg: Vec<(CardId, usize)> = Vec::new();
            let mut rem = upgrade_target_total;
            for &cid in &deck {
                if rem == 0 {
                    break;
                }
                if cid.is_starter_default() {
                    continue;
                }
                let total_in_deck = deck.iter().filter(|&&c| c == cid).count();
                if let Some(entry) = upg.iter_mut().find(|(c, _)| *c == cid) {
                    if entry.1 < total_in_deck {
                        entry.1 += 1;
                        rem -= 1;
                    }
                } else {
                    upg.push((cid, 1));
                    rem -= 1;
                }
            }
            upgraded_copies[i] = upg;
        }

        custom_decks[i] = Some(deck);
    }

    let mut relics = Vec::new();
    if let Some(pr) = playoff_round {
        let count = if pr >= 1 { 2 } else { 1 };
        let combat_relics = [
            CoachRelicId::ConditioningShaker,
            CoachRelicId::ChronoWhistle,
            CoachRelicId::LaminatedPlaybook,
            CoachRelicId::TouchlineMegaphone,
            CoachRelicId::ClutchStopwatch,
            CoachRelicId::TacticalHeadset,
        ];
        let start = ((lcg_next_u64(&mut rng) >> 32) as usize) % combat_relics.len();
        for k in 0..count {
            relics.push(combat_relics[(start + k) % combat_relics.len()]);
        }
    }

    RivalClubSpec {
        club_name: tpl.name.to_string(),
        lineup,
        custom_decks,
        stat_bonus_all,
        awakenings,
        upgraded_copies,
        relics,
    }
}

#[cfg(test)]
mod rival_tests {
    use super::*;

    #[test]
    fn every_club_fields_available_specialists_without_duplicates_or_overlap() {
        let ids = all_strikers();
        let role = |id| crate::roster::striker_template(id).preferred_role;
        for a in 0..ids.len() {
            for b in a + 1..ids.len() {
                for c in b + 1..ids.len() {
                    let player = [ids[a], ids[b], ids[c]];
                    for club in &CANONICAL_CLUB_TEMPLATES {
                        let lineup = rival_lineup(player, club.lineup, 720331);
                        for slot in RoleSlot::ALL {
                            let i = slot.index();
                            let picked = lineup[i];
                            assert!(!player.contains(&picked));
                            assert!(!lineup[..i].contains(&picked));
                            if ids.iter().any(|&id| !player.contains(&id) && role(id) == slot) {
                                assert_eq!(role(picked), slot, "{player:?} vs {lineup:?}");
                            }
                            let original = club.lineup[i];
                            if !player.contains(&original) && role(original) == slot {
                                assert_eq!(picked, original);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn substitutions_vary_by_fixture_and_replay_from_the_same_seed() {
        use StrikerId::*;
        let player = [Dubu, Estelle, Juliette];
        let mut lineups = std::collections::HashSet::new();
        for seed in 0..16 {
            let lineup = rival_lineup(player, player, seed);
            assert_eq!(lineup, rival_lineup(player, player, seed));
            lineups.insert(lineup);
        }
        assert!(lineups.len() > 1);
    }

    #[test]
    fn rival_awakenings_are_legal_and_follow_the_active_deck() {
        use StrikerId::*;
        for id in all_strikers() {
            let mut leads = std::collections::HashSet::new();
            for path in 0..3 {
                let picks = rival_awakening_order(id, path);
                assert!(leads.insert(picks[0]));
                for (i, pick) in picks.iter().enumerate() {
                    assert!(awakening_pool_for_striker(id).contains(pick));
                    assert!(!picks[..i].contains(pick));
                }
            }
        }

        for player in [[Dubu, Estelle, Juliette], [Era, Kai, X]] {
            for (round, bonus, count) in [(0, 17.0, 2), (1, 20.0, 3), (2, 24.0, 3)] {
                let rival = generate_canonical_rival(player, 8, Some(round), 720331);
                assert_eq!(rival.stat_bonus_all, bonus);
                for (i, id) in rival.lineup.into_iter().enumerate() {
                    let deck = rival.custom_decks[i].as_ref().unwrap();
                    let presets = crate::roster::striker_template(id).archetype_decks;
                    let path = presets.iter().position(|preset| preset == deck).unwrap();
                    let choices = rival_awakening_order(id, path);
                    assert_eq!(rival.awakenings[i].as_slice(), &choices[..count]);
                }
            }
        }
    }
}

#[cfg(test)]
mod progression_tests {
    use super::*;

    fn season() -> (ClubRoster, SeasonRunState) {
        new_season_run(
            "Test",
            [
                (StrikerId::Dubu, CardId::DubuIronStance),
                (StrikerId::Estelle, CardId::EstelleFrigidBeam),
                (StrikerId::Juliette, CardId::JulietteFirePunch),
            ],
            CoachGender::Male,
            720331,
        )
    }

    #[test]
    fn path_guidance_and_weighted_draws_respect_unlocks_and_copy_caps() {
        for id in all_strikers() {
            let mut ps = PersistentStriker::from_starter(id, RoleSlot::Striker);
            for level in 1..=3 {
                ps.level = level;
                ps.sync_level_unlocks();
                let unlocked = ps.draftable_archetype_cards();
                for path in 0..3 {
                    ps.path = path;
                    let preferred = crate::archetype_cards_for_path(id, path);
                    for seed in 0..16 {
                        let rolled = roll_hybrid_draft_choices(&ps, seed);
                        let guided = ps.guide_draft(rolled, seed);
                        assert!(preferred.contains(&guided[0]));
                        for choices in [rolled, guided] {
                            for (i, card) in choices.iter().enumerate() {
                                assert!(unlocked.contains(card), "{id:?} level {level}: {card:?}");
                                assert!(!choices[..i].contains(card));
                            }
                        }
                    }
                }
            }
        }

        // Cap both starter signatures in the preferred path and a third move.
        let mut ps = PersistentStriker::from_starter(StrikerId::Juliette, RoleSlot::Striker);
        let pool = ps.draftable_archetype_cards();
        ps.deck = pool[..3].iter().flat_map(|&id| [id; 4]).collect();
        let picks = ps.guide_draft(roll_hybrid_draft_choices(&ps, 19), 19);
        assert!(pool[3..].iter().all(|id| picks.contains(id)));
    }

    #[test]
    fn invalid_choice_preserves_pending_reward_and_full_deck_receives_upgraded_reserve() {
        let (mut club, mut run) = season();
        let slot = RoleSlot::Striker;
        let ps = club.striker_mut(slot);
        let choices = roll_hybrid_draft_choices(ps, 9);
        for &id in &[choices[0], choices[1]] {
            ps.receive_copy(id, false);
            ps.receive_copy(id, false);
        }
        assert_eq!(ps.deck.len(), 14);
        run.pending_turn_draft = Some(TurnBonusDraft::StrikerCard { slot, choices, upgraded: true });
        let before = (run.clone(), club.clone());
        assert!(run.resolve_turn_bonus_draft(&mut club, Some(3)).is_err());
        assert_eq!(run, before.0);
        assert_eq!(club, before.1);
        let result = run.resolve_turn_bonus_draft(&mut club, Some(2)).unwrap();
        assert!(result.contains("reserve"));
        assert_eq!(club.striker(slot).reserve, vec![(choices[2], true)]);
        assert_eq!(run.turns_remaining, before.0.turns_remaining - 1);
        assert!(run.pending_turn_draft.is_none());
    }

    #[test]
    fn week_eight_and_knockout_stages_use_separate_replayable_streams() {
        let (club, mut run) = season();
        run.week = 8;
        let mut seeds = std::collections::HashSet::new();
        let mut rerolls = std::collections::HashSet::new();
        for round in [None, Some(0), Some(1), Some(2)] {
            run.playoff_round = round;
            assert!(seeds.insert(run.turn_roll_seed(73)));
            let draw = |mut stage: SeasonRunState| {
                (0..8).map(|salt| {
                    stage.draft_rerolls_remaining = 1;
                    stage.reroll_hybrid_draft_choices(club.striker(RoleSlot::Goalie), salt).unwrap()
                }).collect::<Vec<_>>()
            };
            let choices = draw(run.clone());
            let checkpoint = serde_json::to_vec(&run).unwrap();
            assert_eq!(choices, draw(serde_json::from_slice(&checkpoint).unwrap()));
            assert!(rerolls.insert(choices));
        }
    }
}

/// Terminal or active state of a 8-week + Playoff Roguelite Season Run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RunOutcome {
    InProgress,
    MissedPlayoffs,
    EliminatedPlayoffs { round: u32 },
    Champion,
}

/// Full Slay-the-Spire style 8-Week (5 Pick-3 Turns/week) + 3-Round Playoff (3 Pick-3 Turns/round) Run State.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeasonRunState {
    pub week: u32,
    pub wins: u32,
    pub losses: u32,
    pub playoff_round: Option<u32>,
    pub outcome: RunOutcome,
    pub turns_remaining: u32,
    pub turns_total: u32,
    pub turn_rerolls_remaining: u32,
    pub current_turn_offers: Vec<ClubEventOffer>,
    pub pending_turn_draft: Option<TurnBonusDraft>,
    pub chain_progress: [u8; 3],
    pub last_match_won: bool,
    pub recent_events: Vec<ClubEventId>,
    pub shop: WeeklyShopState,
    pub upcoming_rival: RivalClubSpec,
    pub draft_rerolls_remaining: u32,
    pub run_seed: u64,
    pub total_goals_scored: u32,
    pub total_kos: u32,
}

pub fn max_turn_rerolls_for_club(club: &ClubRoster) -> u32 {
    1 + if club.relics.contains(&CoachRelicId::ExtraPracticeKeys) {
        1
    } else {
        0
    }
}

fn shop_coach_card_pool() -> &'static [CardId] {
    &[
        CardId::CoachEmergencyBarrier,
        CardId::CoachTempoSurge,
        CardId::CoachShutdownHex,
        CardId::CoachBreakaway,
        CardId::TacticalPress,
        CardId::SecondWind,
        CardId::CoachsOverdrive,
        CardId::ExploitOpening,
        CardId::DefensiveFormation,
        CardId::PowerPlay,
    ]
}

fn find_cuttable_basic(ps: &PersistentStriker) -> Option<CardId> {
    if ps.deck.len() <= 6 {
        return None;
    }
    [CardId::BasicSmack, CardId::BasicDash, CardId::BasicBlock]
        .into_iter()
        .find(|cid| ps.deck.contains(cid))
}

fn find_duplicatable_sig(ps: &PersistentStriker) -> Option<CardId> {
    ps.deck
        .iter()
        .copied()
        .find(|&cid| !cid.is_starter_default() && ps.deck.iter().filter(|&&c| c == cid).count() < 4)
}

fn pick_target_slot_or_fallback<F>(
    club: &ClubRoster,
    preferred: RoleSlot,
    pred: F,
) -> Option<RoleSlot>
where
    F: Fn(&PersistentStriker) -> bool,
{
    if pred(club.striker(preferred)) {
        return Some(preferred);
    }
    RoleSlot::ALL
        .into_iter()
        .find(|&slot| pred(club.striker(slot)))
}

fn upgrade_striker_card_preferred(club: &mut ClubRoster, preferred_slot: RoleSlot) -> Option<(RoleSlot, CardId)> {
    let slot_order = [
        preferred_slot,
        RoleSlot::ALL[(preferred_slot.index() + 1) % 3],
        RoleSlot::ALL[(preferred_slot.index() + 2) % 3],
    ];
    for prefer_sig in [true, false] {
        for &sl in &slot_order {
            if let Some(cid) = find_first_upgradable_card(club.striker(sl), prefer_sig) {
                if club.striker_mut(sl).upgrade_card(cid) {
                    return Some((sl, cid));
                }
            }
        }
    }
    None
}

fn pick_coach_card_for_event(club: &ClubRoster, seed: &mut u64) -> CardId {
    let pool = shop_coach_card_pool();
    let unowned: Vec<CardId> = pool
        .iter()
        .copied()
        .filter(|c| !club.manager_deck.contains(c))
        .collect();
    let src = if unowned.is_empty() { pool } else { unowned.as_slice() };
    let idx = ((lcg_next_u64(seed) >> 32) as usize) % src.len();
    src[idx]
}

fn pick_unowned_relic_for_event(club: &ClubRoster, seed: &mut u64) -> Option<CoachRelicId> {
    let unowned: Vec<CoachRelicId> = CoachRelicId::ALL
        .into_iter()
        .filter(|r| !club.relics.contains(r))
        .collect();
    if unowned.is_empty() {
        return None;
    }
    let idx = ((lcg_next_u64(seed) >> 32) as usize) % unowned.len();
    Some(unowned[idx])
}

fn is_event_eligible(id: ClubEventId, club: &ClubRoster, run: &SeasonRunState) -> bool {
    match id {
        ClubEventId::GravityChamber | ClubEventId::CryoReflexPod => club.club_funds >= 20,
        ClubEventId::SecretScrollArchive => club.club_funds >= 35,
        ClubEventId::LeagueEquipmentGrant => {
            club.club_funds >= 55
                && CoachRelicId::ALL.iter().any(|r| !club.relics.contains(r))
        }
        ClubEventId::LockerRoomIcebreaker => club.bonds.iter().any(|b| b.level == 0),
        ClubEventId::SynchronizedComboLab => club
            .bonds
            .iter()
            .any(|b| b.xp >= PAIR_BOND_LV1_XP && b.level < 3),
        ClubEventId::MerchAutographSigning => run.wins >= 2,
        ClubEventId::BoostersFundraiserGala => club.club_funds < 60,
        ClubEventId::EquipmentLiquidation | ClubEventId::PrecisionDeckTrim => {
            club.strikers.iter().any(|ps| find_cuttable_basic(ps).is_some())
        }
        ClubEventId::MirrorImageDrill => {
            club.strikers.iter().any(|ps| find_duplicatable_sig(ps).is_some())
        }
        ClubEventId::TouchlineAudibleDrill => club.manager_deck.len() >= 4,
        ClubEventId::ClarionChain1Invite => run.chain_progress[0] == 0,
        ClubEventId::ClarionChain2Calibration => run.chain_progress[0] == 1,
        ClubEventId::ClarionChain3Breakthrough => run.chain_progress[0] == 2,
        ClubEventId::StreetChain1Qualifier => run.chain_progress[1] == 0,
        ClubEventId::StreetChain2Showdown => run.chain_progress[1] == 1,
        ClubEventId::StreetChain3Champion => run.chain_progress[1] == 2,
        ClubEventId::DocuChain1Pilot => run.chain_progress[2] == 0,
        ClubEventId::DocuChain2Spotlight => run.chain_progress[2] == 1,
        ClubEventId::DocuChain3Premiere => {
            run.chain_progress[2] == 2
                && CoachRelicId::ALL.iter().any(|r| !club.relics.contains(r))
        }
        ClubEventId::ComebackFilmSession => run.losses >= 1 && !run.last_match_won,
        ClubEventId::UndefeatedMediaFrenzy => run.wins >= 3 && run.losses == 0,
        ClubEventId::PlayoffChampionshipCamp => run.playoff_round.is_some(),
        _ => true,
    }
}

fn event_weight(id: ClubEventId, used_categories: &[ClubEventCategory]) -> u32 {
    let base = match id {
        ClubEventId::ClarionChain2Calibration
        | ClubEventId::StreetChain2Showdown
        | ClubEventId::DocuChain2Spotlight
        | ClubEventId::ComebackFilmSession
        | ClubEventId::UndefeatedMediaFrenzy
        | ClubEventId::PlayoffChampionshipCamp => 3,
        ClubEventId::ClarionChain3Breakthrough
        | ClubEventId::StreetChain3Champion
        | ClubEventId::DocuChain3Premiere => 4,
        ClubEventId::BoostersFundraiserGala
        | ClubEventId::LockerRoomIcebreaker
        | ClubEventId::SynchronizedComboLab
        | ClubEventId::MerchAutographSigning
        | ClubEventId::TouchlineAudibleDrill => 2,
        _ => 1,
    };
    if used_categories.contains(&id.category()) {
        base
    } else {
        base * 3
    }
}

fn roll_turn_event_offers_internal(
    club: &ClubRoster,
    run: &SeasonRunState,
    seed: &mut u64,
) -> Vec<ClubEventOffer> {
    let mut eligible_fresh: Vec<ClubEventId> = ClubEventId::ALL
        .into_iter()
        .filter(|&id| is_event_eligible(id, club, run) && !run.recent_events.contains(&id))
        .collect();

    if eligible_fresh.len() < 3 {
        eligible_fresh = ClubEventId::ALL
            .into_iter()
            .filter(|&id| is_event_eligible(id, club, run))
            .collect();
    }

    let mut chosen: Vec<ClubEventId> = Vec::with_capacity(3);
    let mut used_cats: Vec<ClubEventCategory> = Vec::with_capacity(3);

    for _ in 0..3 {
        if eligible_fresh.is_empty() {
            break;
        }
        let weights: Vec<u32> = eligible_fresh
            .iter()
            .map(|&id| event_weight(id, &used_cats))
            .collect();
        let total: u32 = weights.iter().sum::<u32>().max(1);
        let roll = ((lcg_next_u64(seed) >> 32) as u32) % total;
        let mut acc = 0_u32;
        let mut pick_idx = 0;
        for (idx, &w) in weights.iter().enumerate() {
            acc += w;
            if roll < acc {
                pick_idx = idx;
                break;
            }
        }
        let id = eligible_fresh.remove(pick_idx);
        if !used_cats.contains(&id.category()) {
            used_cats.push(id.category());
        }
        chosen.push(id);
    }

    chosen
        .into_iter()
        .map(|id| ClubEventOffer {
            id,
            bonus_card: (id == ClubEventId::RivalTapeIntercept)
                .then(|| pick_coach_card_for_event(club, seed)),
            bonus_relic: matches!(
                id,
                ClubEventId::LeagueEquipmentGrant | ClubEventId::DocuChain3Premiere
            )
            .then(|| pick_unowned_relic_for_event(club, seed))
            .flatten(),
        })
        .collect()
}

fn roll_weekly_shop(
    club: &ClubRoster,
    prev_cuts_used: u32,
    seed: &mut u64,
) -> WeeklyShopState {
    let mut unowned_relics: Vec<CoachRelicId> = CoachRelicId::ALL
        .into_iter()
        .filter(|r| !club.relics.contains(r))
        .collect();
    for i in (1..unowned_relics.len()).rev() {
        let j = ((lcg_next_u64(seed) >> 32) as usize) % (i + 1);
        unowned_relics.swap(i, j);
    }
    let relics = unowned_relics
        .into_iter()
        .take(2)
        .map(|r| (r, r.shop_price(), false))
        .collect();

    let mut unowned_coach: Vec<CardId> = shop_coach_card_pool()
        .iter()
        .copied()
        .filter(|c| !club.manager_deck.contains(c))
        .collect();
    if unowned_coach.len() < 2 {
        for &c in shop_coach_card_pool() {
            if !unowned_coach.contains(&c) {
                unowned_coach.push(c);
            }
        }
    }
    for i in (1..unowned_coach.len()).rev() {
        let j = ((lcg_next_u64(seed) >> 32) as usize) % (i + 1);
        unowned_coach.swap(i, j);
    }
    let coach_cards = unowned_coach
        .into_iter()
        .take(2)
        .map(|c| {
            let price = 45 + ((lcg_next_u64(seed) >> 32) as u32 % 11); // 45..=55 CR
            (c, price, false)
        })
        .collect();

    WeeklyShopState {
        relics,
        coach_cards,
        upgrade_price: 45,
        upgrade_used: false,
        cut_base_price: 35 + 15 * prev_cuts_used,
        cuts_used: prev_cuts_used,
    }
}

/// Creates a fresh Level-1 Roguelite Season Run with `8 Basic + 2 Starter` decks, `100 CR`,
/// `5` Regular Season Pick-3 Turns, rolled Week 1 Shop, initial `PairBond`s, and Week 1 rival.
pub fn new_season_run(
    club_name: impl Into<String>,
    starters: [(StrikerId, CardId); 3],
    coach_gender: CoachGender,
    seed: u64,
) -> (ClubRoster, SeasonRunState) {
    let lineup_ids = [starters[0].0, starters[1].0, starters[2].0];
    let mut club = ClubRoster::new(club_name, lineup_ids);
    club.manager_deck = vec![CardId::TacticalPress, CardId::DefensiveFormation];
    club.coach_gender = coach_gender;
    club.club_funds = 100;
    club.relics.clear();
    club.bonds = init_squad_bonds(lineup_ids);

    for (i, (sid, starter_card)) in starters.into_iter().enumerate() {
        let slot = RoleSlot::ALL[i];
        let mut ps = PersistentStriker::from_starter(sid, slot);
        ps.choose_starter_path(starter_card);
        ps.deck = vec![
            CardId::BasicSmack,
            CardId::BasicSmack,
            CardId::BasicSmack,
            CardId::BasicDash,
            CardId::BasicDash,
            CardId::BasicDash,
            CardId::BasicBlock,
            CardId::BasicBlock,
            starter_card,
            starter_card,
        ];
        if !ps.unlocked_cards.contains(&starter_card) {
            ps.unlocked_cards.push(starter_card);
        }
        ps.upgraded_copies.clear();
        club.strikers[i] = ps;
    }

    let mut rng = seed ^ 0xA5A5_5A5A_1234_5678;
    let shop = roll_weekly_shop(&club, 0, &mut rng);
    let upcoming_rival = generate_canonical_rival(lineup_ids, 1, None, seed);
    let turns_total = turns_for_stage(None);

    let mut run = SeasonRunState {
        week: 1,
        wins: 0,
        losses: 0,
        playoff_round: None,
        outcome: RunOutcome::InProgress,
        turns_remaining: turns_total,
        turns_total,
        turn_rerolls_remaining: max_turn_rerolls_for_club(&club),
        current_turn_offers: Vec::new(),
        pending_turn_draft: None,
        chain_progress: [0, 0, 0],
        last_match_won: true,
        recent_events: Vec::new(),
        shop,
        upcoming_rival,
        draft_rerolls_remaining: 1,
        run_seed: seed,
        total_goals_scored: 0,
        total_kos: 0,
    };
    run.current_turn_offers = roll_turn_event_offers_internal(&club, &run, &mut rng);
    (club, run)
}

fn pick_weighted_distinct_cards(
    mut candidates: Vec<(CardId, u32)>,
    fallback_pool: &[CardId],
    mut rng: u64,
) -> [CardId; 3] {
    let mut picked: Vec<CardId> = Vec::with_capacity(3);
    for _ in 0..3 {
        if candidates.is_empty() {
            break;
        }
        let total_w: u32 = candidates.iter().map(|(_, w)| *w).sum();
        let roll = ((lcg_next_u64(&mut rng) >> 32) as u32) % total_w.max(1);
        let mut acc = 0_u32;
        let mut chosen_idx = 0;
        for (idx, &(_, w)) in candidates.iter().enumerate() {
            acc += w;
            if roll < acc {
                chosen_idx = idx;
                break;
            }
        }
        let (cid, _) = candidates.remove(chosen_idx);
        picked.push(cid);
    }

    for &fallback in fallback_pool {
        if picked.len() == 3 {
            break;
        }
        if !picked.contains(&fallback) {
            picked.push(fallback);
        }
    }

    [picked[0], picked[1], picked[2]]
}

/// Draws 3 distinct non-Duo Coach Tactic cards, weighted 4x toward cards not yet in `club.manager_deck`.
pub fn roll_coach_draft_choices(club: &ClubRoster, seed: u64) -> [CardId; 3] {
    let pool = shop_coach_card_pool();
    let candidates: Vec<(CardId, u32)> = pool
        .iter()
        .copied()
        .map(|cid| {
            let weight = if club.manager_deck.contains(&cid) { 1 } else { 4 };
            (cid, weight)
        })
        .collect();
    pick_weighted_distinct_cards(candidates, pool, seed ^ 0x9E37_79B9_7F4A_7C15)
}

/// Draws 3 distinct signature cards for `ps`, weighted 3x toward `MoveTag`s already present in `ps.deck`.
pub fn roll_hybrid_draft_choices(ps: &PersistentStriker, seed: u64) -> [CardId; 3] {
    let eligible = ps.eligible_signature_picks();
    let mut active_tags: Vec<MoveTag> = Vec::new();
    for &cid in &ps.deck {
        let def = card_def(cid, CardOwner::Striker(ps.role));
        if def.origin == CardOrigin::Signature {
            for tag in def.tags {
                if !active_tags.contains(&tag) {
                    active_tags.push(tag);
                }
            }
        }
    }

    let candidates: Vec<(CardId, u32)> = eligible
        .iter()
        .copied()
        .map(|cid| {
            let def = card_def(cid, CardOwner::Striker(ps.role));
            let matches_tag = def.tags.iter().any(|t| active_tags.contains(t));
            let weight = if matches_tag { 3 } else { 1 };
            (cid, weight)
        })
        .collect();

    let rng = seed ^ ((ps.role.index() as u64 + 1).wrapping_mul(0x517C_C1B7_2722_0A95));
    // A legal 14-card deck can cap at most three of six level-one moves.
    // Preserve the level gate even with an oversized legacy deck.
    pick_weighted_distinct_cards(candidates, &ps.draftable_archetype_cards(), rng)
}

fn find_first_upgradable_card(ps: &PersistentStriker, prefer_signature: bool) -> Option<CardId> {
    for &cid in &ps.deck {
        if prefer_signature && cid.is_starter_default() {
            continue;
        }
        let total = ps.deck.iter().filter(|&&c| c == cid).count();
        if ps.upgraded_count(cid) < total {
            return Some(cid);
        }
    }
    None
}

impl SeasonRunState {
    // Week remains 8 for the entire postseason. Reserve zero for regular play
    // so the zero-based quarterfinal doesn't replay Week 8's random streams.
    fn playoff_seed_offset(&self) -> u64 {
        self.playoff_round.map_or(0, |round| u64::from(round) + 1)
    }

    fn turn_roll_seed(&self, salt: u64) -> u64 {
        self.run_seed
            .wrapping_add((self.week as u64 + 1) * 0x9E37_79B9)
            .wrapping_add((self.playoff_seed_offset() + 1) * 0xBF58_476D)
            .wrapping_add((self.turns_remaining as u64 + 1) * 0x517C_C1B7)
            .wrapping_add((self.recent_events.len() as u64 + 1) * 7919)
            .wrapping_add(salt)
    }

    pub fn roll_turn_event_offers(&self, club: &ClubRoster, salt: u64) -> Vec<ClubEventOffer> {
        let mut seed = self.turn_roll_seed(salt);
        roll_turn_event_offers_internal(club, self, &mut seed)
    }

    fn finish_one_turn_and_roll_next(&mut self, club: &ClubRoster) {
        self.turns_remaining = self.turns_remaining.saturating_sub(1);
        if self.turns_remaining > 0 {
            let mut seed = self.turn_roll_seed(self.turns_remaining as u64 * 104729);
            self.current_turn_offers = roll_turn_event_offers_internal(club, self, &mut seed);
        } else {
            self.current_turn_offers.clear();
        }
    }

    pub fn reroll_turn_offers(&mut self, club: &ClubRoster, salt: u64) -> Result<(), &'static str> {
        if self.outcome != RunOutcome::InProgress {
            return Err("Season run is already finished");
        }
        if self.pending_turn_draft.is_some() {
            return Err("Pick or skip your pending bonus card first");
        }
        if self.turns_remaining == 0 {
            return Err("No club turns remaining before Match Day");
        }
        if self.turn_rerolls_remaining == 0 {
            return Err("No event rerolls remaining this week");
        }
        self.turn_rerolls_remaining -= 1;
        let mut seed = self.turn_roll_seed(salt ^ ((self.turn_rerolls_remaining as u64 + 1) * 65537));
        self.current_turn_offers = roll_turn_event_offers_internal(club, self, &mut seed);
        Ok(())
    }

    pub fn resolve_turn_bonus_draft(
        &mut self,
        club: &mut ClubRoster,
        choice_idx: Option<usize>,
    ) -> Result<String, &'static str> {
        if choice_idx.is_some_and(|idx| idx >= 3) {
            return Err("Bonus card choice index out of range");
        }
        let Some(draft) = self.pending_turn_draft.take() else {
            return Err("No pending turn bonus card draft");
        };
        let summary = match (draft, choice_idx) {
            (TurnBonusDraft::StrikerCard { slot, choices, upgraded }, Some(idx)) => {
                let cid = choices[idx];
                let ps = club.striker_mut(slot);
                let prev_reserve = ps.reserve.len();
                ps.receive_copy(cid, upgraded);
                let destination = if ps.reserve.len() > prev_reserve { "reserve" } else { "deck" };
                let cname = card_def(cid, CardOwner::Striker(slot)).name;
                let plus = if upgraded { "+" } else { "" };
                format!(
                    "Drafted {}{} into {}'s {destination}",
                    cname,
                    plus,
                    slot.display_role_name()
                )
            }
            (TurnBonusDraft::StrikerCard { slot, .. }, None) => {
                format!("Skipped bonus card for {}", slot.display_role_name())
            }
            (TurnBonusDraft::CoachCard { choices }, Some(idx)) => {
                let cid = choices[idx];
                club.manager_deck.push(cid);
                let cname = card_def(cid, CardOwner::Manager).name;
                format!("Added {} to Coach Playbook", cname)
            }
            (TurnBonusDraft::CoachCard { .. }, None) => "Skipped Coach Tactic draft".to_string(),
        };
        self.finish_one_turn_and_roll_next(club);
        Ok(summary)
    }

    pub fn choose_turn_event(
        &mut self,
        club: &mut ClubRoster,
        offer_idx: usize,
        targets: &[RoleSlot],
    ) -> Result<String, &'static str> {
        if self.outcome != RunOutcome::InProgress {
            return Err("Season run is already finished");
        }
        if self.pending_turn_draft.is_some() {
            return Err("Resolve pending bonus card choice first");
        }
        if self.turns_remaining == 0 {
            return Err("All club turns complete — advance to Match Day");
        }
        let Some(offer) = self.current_turn_offers.get(offer_idx).cloned() else {
            return Err("Turn event offer index out of range");
        };
        let cost = offer.id.credit_cost();
        if club.club_funds < cost {
            return Err("Not enough Credits");
        }

        let target_a = targets.first().copied().unwrap_or(RoleSlot::Goalie);
        match offer.id.target_mode() {
            ClubEventTargetMode::Solo => {
                if targets.is_empty() {
                    return Err("Solo event requires 1 Striker target");
                }
            }
            ClubEventTargetMode::Duo => {
                if targets.len() < 2 || targets[0] == targets[1] {
                    return Err("Duo event requires 2 distinct Striker targets");
                }
            }
            ClubEventTargetMode::Team
            | ClubEventTargetMode::Coach
            | ClubEventTargetMode::RoleFixed(_) => {}
        }

        if cost > 0 {
            club.club_funds -= cost;
        }

        let boosted = club.relics.contains(&CoachRelicId::ExtraPracticeKeys)
            && offer.id.category() == ClubEventCategory::StatTraining;
        let st = |v: f32| -> f32 {
            if boosted {
                (v * 1.25).round()
            } else {
                v
            }
        };
        let xp_amt = |v: u32| -> u32 {
            if boosted {
                ((v as f32) * 1.25).round() as u32
            } else {
                v
            }
        };

        let draft_seed = self.turn_roll_seed((offer_idx as u64 + 1) * 3571);
        let summary = match offer.id {
            // --- A. Stat Building ---
            ClubEventId::IronBodyDrill
            | ClubEventId::HeavyHitClinic
            | ClubEventId::CardioCircuit
            | ClubEventId::SprintFootwork
            | ClubEventId::TapeStudyLab
            | ClubEventId::GravityChamber
            | ClubEventId::CryoReflexPod => {
                let ps = club.striker_mut(target_a);
                let gained_xp = match offer.id {
                    ClubEventId::IronBodyDrill => {
                        ps.stats.resilience += st(6.0);
                        ps.stats.power += st(2.0);
                        xp_amt(30)
                    }
                    ClubEventId::HeavyHitClinic => {
                        ps.stats.power += st(6.0);
                        ps.stats.resilience += st(2.0);
                        xp_amt(30)
                    }
                    ClubEventId::CardioCircuit => {
                        ps.stats.endurance += st(6.0);
                        ps.stats.speed += st(2.0);
                        xp_amt(30)
                    }
                    ClubEventId::SprintFootwork => {
                        ps.stats.speed += st(6.0);
                        ps.stats.endurance += st(2.0);
                        xp_amt(30)
                    }
                    ClubEventId::TapeStudyLab => {
                        ps.stats.wit += st(6.0);
                        ps.stats.speed += st(2.0);
                        xp_amt(30)
                    }
                    ClubEventId::GravityChamber => {
                        ps.stats.power += st(10.0);
                        ps.stats.endurance += st(6.0);
                        xp_amt(35)
                    }
                    ClubEventId::CryoReflexPod => {
                        ps.stats.speed += st(10.0);
                        ps.stats.wit += st(6.0);
                        xp_amt(35)
                    }
                    _ => 30,
                };
                let unlocked = grant_xp_and_level_up(ps, gained_xp);
                format!(
                    "{}: {} (+{} XP{})",
                    offer.id.name(),
                    target_a.display_role_name(),
                    gained_xp,
                    if unlocked.is_empty() {
                        "".to_string()
                    } else {
                        format!(", unlocked {} card(s)", unlocked.len())
                    }
                )
            }
            ClubEventId::GoalieCreaseClinic => {
                let ps = club.striker_mut(RoleSlot::Goalie);
                ps.stats.resilience += st(8.0);
                ps.stats.wit += st(5.0);
                let _ = grant_xp_and_level_up(ps, xp_amt(40));
                format!(
                    "{}: Goalie +{:.0} RES, +{:.0} WIT",
                    offer.id.name(),
                    st(8.0),
                    st(5.0)
                )
            }
            ClubEventId::MidfieldTempoLab => {
                let ps = club.striker_mut(RoleSlot::Midfield);
                ps.stats.wit += st(7.0);
                ps.stats.speed += st(6.0);
                let _ = grant_xp_and_level_up(ps, xp_amt(40));
                format!(
                    "{}: Midfield +{:.0} WIT, +{:.0} SPD",
                    offer.id.name(),
                    st(7.0),
                    st(6.0)
                )
            }
            ClubEventId::StrikerFinishingCamp => {
                let ps = club.striker_mut(RoleSlot::Striker);
                ps.stats.power += st(8.0);
                ps.stats.speed += st(5.0);
                let _ = grant_xp_and_level_up(ps, xp_amt(40));
                format!(
                    "{}: Forward +{:.0} PWR, +{:.0} SPD",
                    offer.id.name(),
                    st(8.0),
                    st(5.0)
                )
            }
            ClubEventId::FullSquadConditioning => {
                let bump = st(3.0);
                for ps in &mut club.strikers {
                    ps.stats.resilience += bump;
                    ps.stats.power += bump;
                    ps.stats.endurance += bump;
                    ps.stats.speed += bump;
                    ps.stats.wit += bump;
                }
                format!("{}: Squad +{:.0} ALL STATS", offer.id.name(), bump)
            }

            // --- B. Relationship Building ---
            ClubEventId::DuoWallSparring
            | ClubEventId::DuoPassAndMove
            | ClubEventId::DuoBobaHangout
            | ClubEventId::DuoArcadeRivalry => {
                let s0 = targets[0];
                let s1 = targets[1];
                let id_a = club.striker(s0).id;
                let id_b = club.striker(s1).id;
                for slot in [s0, s1] {
                    let ps = club.striker_mut(slot);
                    match offer.id {
                        ClubEventId::DuoWallSparring => {
                            ps.stats.resilience += 4.0;
                            ps.stats.power += 4.0;
                            let _ = grant_xp_and_level_up(ps, 25);
                        }
                        ClubEventId::DuoPassAndMove => {
                            ps.stats.speed += 4.0;
                            ps.stats.wit += 4.0;
                            let _ = grant_xp_and_level_up(ps, 25);
                        }
                        ClubEventId::DuoBobaHangout => {
                            ps.stats.endurance += 3.0;
                            ps.stats.wit += 3.0;
                        }
                        ClubEventId::DuoArcadeRivalry => {
                            ps.stats.power += 5.0;
                            ps.stats.speed += 3.0;
                        }
                        _ => {}
                    }
                }
                let bond_xp = match offer.id {
                    ClubEventId::DuoBobaHangout => 70,
                    ClubEventId::DuoArcadeRivalry => 55,
                    _ => 45,
                };
                match award_pair_bond_xp(
                    &mut club.bonds,
                    id_a,
                    id_b,
                    bond_xp,
                    &club.relics,
                    &mut club.manager_deck,
                ) {
                    Some((lvl, Some(duo_cid))) => format!(
                        "{}: {} & {} -> Bond Lv {} (Unlocked {:?}!)",
                        offer.id.name(),
                        s0.display_role_name(),
                        s1.display_role_name(),
                        lvl,
                        duo_cid
                    ),
                    Some((lvl, None)) => format!(
                        "{}: {} & {} -> Bond Lv {}",
                        offer.id.name(),
                        s0.display_role_name(),
                        s1.display_role_name(),
                        lvl
                    ),
                    None => format!(
                        "{}: {} & {} (+{} Bond XP)",
                        offer.id.name(),
                        s0.display_role_name(),
                        s1.display_role_name(),
                        bond_xp
                    ),
                }
            }
            ClubEventId::TeamHotpotNight => {
                for ps in &mut club.strikers {
                    ps.stats.endurance += 3.0;
                }
                let ids = club.lineup_ids();
                for (a, b) in [(ids[0], ids[1]), (ids[0], ids[2]), (ids[1], ids[2])] {
                    let _ = award_pair_bond_xp(
                        &mut club.bonds,
                        a,
                        b,
                        35,
                        &club.relics,
                        &mut club.manager_deck,
                    );
                }
                format!("{}: +35 Bond XP all pairs & +3 END all", offer.id.name())
            }
            ClubEventId::LockerRoomIcebreaker => {
                let (id_a, id_b) = club
                    .bonds
                    .iter()
                    .filter(|b| b.level == 0)
                    .min_by_key(|b| b.xp)
                    .map(|b| (b.a, b.b))
                    .unwrap_or_else(|| {
                        let ids = club.lineup_ids();
                        (ids[0], ids[1])
                    });
                for ps in &mut club.strikers {
                    if ps.id == id_a || ps.id == id_b {
                        let _ = grant_xp_and_level_up(ps, 35);
                    }
                }
                let res = award_pair_bond_xp(
                    &mut club.bonds,
                    id_a,
                    id_b,
                    80,
                    &club.relics,
                    &mut club.manager_deck,
                );
                format!(
                    "{}: +80 Bond XP & +35 XP to lowest pair{}",
                    offer.id.name(),
                    res.map(|(l, _)| format!(" (Bond Lv {})", l)).unwrap_or_default()
                )
            }
            ClubEventId::SynchronizedComboLab => {
                let (id_a, id_b) = club
                    .bonds
                    .iter()
                    .filter(|b| b.level < 3)
                    .max_by_key(|b| b.xp)
                    .map(|b| (b.a, b.b))
                    .unwrap_or_else(|| {
                        let ids = club.lineup_ids();
                        (ids[0], ids[1])
                    });
                for ps in &mut club.strikers {
                    if ps.id == id_a || ps.id == id_b {
                        ps.stats.wit += 5.0;
                    }
                }
                let res = award_pair_bond_xp(
                    &mut club.bonds,
                    id_a,
                    id_b,
                    75,
                    &club.relics,
                    &mut club.manager_deck,
                );
                format!(
                    "{}: +75 Bond XP & +5 WIT{}",
                    offer.id.name(),
                    res.map(|(l, _)| format!(" (Bond Lv {})", l)).unwrap_or_default()
                )
            }

            // --- C. Credits & Club Economy ---
            ClubEventId::AhtenSponsorShoot => {
                club.club_funds += 60;
                let ids = club.lineup_ids();
                for (a, b) in [(ids[0], ids[1]), (ids[0], ids[2]), (ids[1], ids[2])] {
                    let _ = award_pair_bond_xp(
                        &mut club.bonds,
                        a,
                        b,
                        15,
                        &club.relics,
                        &mut club.manager_deck,
                    );
                }
                format!("{}: +60 CR & +15 Bond XP all pairs", offer.id.name())
            }
            ClubEventId::ClarionTechShowcase => {
                club.club_funds += 75;
                club.striker_mut(target_a).stats.wit += 4.0;
                format!(
                    "{}: +75 CR & {} +4 WIT",
                    offer.id.name(),
                    target_a.display_role_name()
                )
            }
            ClubEventId::StreetShowmatchPurse => {
                club.club_funds += 80;
                club.striker_mut(RoleSlot::Striker).stats.power += 4.0;
                format!("{}: +80 CR & Forward +4 PWR", offer.id.name())
            }
            ClubEventId::MerchAutographSigning => {
                let gained = 65 + self.wins * 12;
                club.club_funds += gained;
                format!("{}: +{} CR", offer.id.name(), gained)
            }
            ClubEventId::BoostersFundraiserGala => {
                club.club_funds += 100;
                let ids = club.lineup_ids();
                for (a, b) in [(ids[0], ids[1]), (ids[0], ids[2]), (ids[1], ids[2])] {
                    let _ = award_pair_bond_xp(
                        &mut club.bonds,
                        a,
                        b,
                        20,
                        &club.relics,
                        &mut club.manager_deck,
                    );
                }
                format!("{}: +100 CR & +20 Bond XP all pairs", offer.id.name())
            }
            ClubEventId::EquipmentLiquidation => {
                let slot = pick_target_slot_or_fallback(club, target_a, |ps| {
                    find_cuttable_basic(ps).is_some()
                })
                .unwrap_or(target_a);
                let cut_msg = if let Some(cid) = find_cuttable_basic(club.striker(slot)) {
                    let ps = club.striker_mut(slot);
                    if let Some(pos) = ps.deck.iter().position(|&c| c == cid) {
                        ps.deck.remove(pos);
                        ps.clamp_upgraded_copies();
                    }
                    let cname = card_def(cid, CardOwner::Striker(slot)).name;
                    format!("Cut {} from {}", cname, slot.display_role_name())
                } else {
                    "No Basic card cut".to_string()
                };
                club.club_funds += 60;
                format!("{}: {} & +60 CR", offer.id.name(), cut_msg)
            }

            // --- D. Striker Cards & Deck Forge ---
            ClubEventId::AcademyGuestMentor => {
                let ps = club.striker_mut(target_a);
                let _ = grant_xp_and_level_up(ps, 35);
                let choices = roll_hybrid_draft_choices(club.striker(target_a), draft_seed);
                self.pending_turn_draft = Some(TurnBonusDraft::StrikerCard {
                    slot: target_a,
                    choices,
                    upgraded: false,
                });
                format!(
                    "{}: {} gained +35 XP — choose 1 of 3 Signature Cards",
                    offer.id.name(),
                    target_a.display_role_name()
                )
            }
            ClubEventId::SecretScrollArchive => {
                let choices = roll_hybrid_draft_choices(club.striker(target_a), draft_seed);
                self.pending_turn_draft = Some(TurnBonusDraft::StrikerCard {
                    slot: target_a,
                    choices,
                    upgraded: true,
                });
                format!(
                    "{}: Choose 1 of 3 UPGRADED (+) cards for {}",
                    offer.id.name(),
                    target_a.display_role_name()
                )
            }
            ClubEventId::SignatureAnvilSession => {
                let _ = grant_xp_and_level_up(club.striker_mut(target_a), 35);
                let upg = upgrade_striker_card_preferred(club, target_a)
                    .map(|(sl, cid)| {
                        format!(
                            "upgraded {}+ on {}",
                            card_def(cid, CardOwner::Striker(sl)).name,
                            sl.display_role_name()
                        )
                    })
                    .unwrap_or_else(|| "deck already max upgraded".to_string());
                format!("{}: +35 XP & {}", offer.id.name(), upg)
            }
            ClubEventId::PrecisionDeckTrim => {
                let slot = pick_target_slot_or_fallback(club, target_a, |ps| {
                    find_cuttable_basic(ps).is_some()
                })
                .unwrap_or(target_a);
                let cut_msg = if let Some(cid) = find_cuttable_basic(club.striker(slot)) {
                    let ps = club.striker_mut(slot);
                    if let Some(pos) = ps.deck.iter().position(|&c| c == cid) {
                        ps.deck.remove(pos);
                        ps.clamp_upgraded_copies();
                    }
                    format!("Cut {}", card_def(cid, CardOwner::Striker(slot)).name)
                } else {
                    "No Basic card cut".to_string()
                };
                club.striker_mut(slot).stats.speed += 5.0;
                format!(
                    "{}: {} & {} +5 SPD",
                    offer.id.name(),
                    cut_msg,
                    slot.display_role_name()
                )
            }
            ClubEventId::MirrorImageDrill => {
                let slot = pick_target_slot_or_fallback(club, target_a, |ps| {
                    find_duplicatable_sig(ps).is_some()
                })
                .unwrap_or(target_a);
                if let Some(cid) = find_duplicatable_sig(club.striker(slot)) {
                    club.striker_mut(slot).receive_copy(cid,false);
                    let cname = card_def(cid, CardOwner::Striker(slot)).name;
                    format!(
                        "{}: Duplicated {} for {}",
                        offer.id.name(),
                        cname,
                        slot.display_role_name()
                    )
                } else {
                    format!("{}: No duplicatable signature card", offer.id.name())
                }
            }
            ClubEventId::CrossKitBreakthrough => {
                for ps in &mut club.strikers {
                    let _ = grant_xp_and_level_up(ps, 55);
                }
                let upg = upgrade_striker_card_preferred(club, target_a)
                    .map(|(sl, cid)| {
                        format!(
                            "upgraded {}+ on {}",
                            card_def(cid, CardOwner::Striker(sl)).name,
                            sl.display_role_name()
                        )
                    })
                    .unwrap_or_else(|| "no unupgraded cards left".to_string());
                format!("{}: +55 XP all Strikers & {}", offer.id.name(), upg)
            }

            // --- E. Coach Cards & Sideline Mastery ---
            ClubEventId::ChalkboardSymposium => {
                let choices = roll_coach_draft_choices(club, draft_seed);
                self.pending_turn_draft = Some(TurnBonusDraft::CoachCard { choices });
                format!("{}: Choose 1 of 3 Coach Playbook Tactics", offer.id.name())
            }
            ClubEventId::VeteranCoachClinic => {
                club.club_funds += 30;
                let choices = roll_coach_draft_choices(club, draft_seed);
                self.pending_turn_draft = Some(TurnBonusDraft::CoachCard { choices });
                format!(
                    "{}: +30 CR — choose 1 of 3 Coach Tactics",
                    offer.id.name()
                )
            }
            ClubEventId::RivalTapeIntercept => {
                let mut seed = draft_seed;
                let cid = offer
                    .bonus_card
                    .unwrap_or_else(|| pick_coach_card_for_event(club, &mut seed));
                club.manager_deck.push(cid);
                for ps in &mut club.strikers {
                    ps.stats.wit += 3.0;
                }
                let cname = card_def(cid, CardOwner::Manager).name;
                format!(
                    "{}: Added {} to Playbook & +3 WIT all",
                    offer.id.name(),
                    cname
                )
            }
            ClubEventId::LeagueEquipmentGrant => {
                let mut seed = draft_seed;
                let relic_opt = offer
                    .bonus_relic
                    .filter(|r| !club.relics.contains(r))
                    .or_else(|| pick_unowned_relic_for_event(club, &mut seed));
                if let Some(relic) = relic_opt {
                    club.relics.push(relic);
                    if relic == CoachRelicId::ExtraPracticeKeys {
                        self.turn_rerolls_remaining += 1;
                    }
                    format!("{}: Unlocked Relic [{}]", offer.id.name(), relic.name())
                } else {
                    club.club_funds += 55;
                    format!("{}: All relics owned (refunded 55 CR)", offer.id.name())
                }
            }
            ClubEventId::TouchlineAudibleDrill => {
                club.club_funds += 45;
                for ps in &mut club.strikers {
                    ps.stats.speed += 5.0;
                    ps.stats.wit += 5.0;
                }
                format!("{}: +5 SPD & +5 WIT all & +45 CR", offer.id.name())
            }

            // --- F. Sequential Story Chains & Situational Conditionals ---
            ClubEventId::ClarionChain1Invite => {
                self.chain_progress[0] = self.chain_progress[0].max(1);
                club.club_funds += 50;
                club.striker_mut(target_a).stats.wit += 5.0;
                format!(
                    "{} (1/3): +50 CR & {} +5 WIT",
                    offer.id.name(),
                    target_a.display_role_name()
                )
            }
            ClubEventId::ClarionChain2Calibration => {
                self.chain_progress[0] = self.chain_progress[0].max(2);
                {
                    let ps = club.striker_mut(target_a);
                    ps.stats.speed += 8.0;
                    ps.stats.endurance += 8.0;
                }
                let upg = upgrade_striker_card_preferred(club, target_a)
                    .map(|(sl, cid)| {
                        format!(
                            "upgraded {}+ on {}",
                            card_def(cid, CardOwner::Striker(sl)).name,
                            sl.display_role_name()
                        )
                    })
                    .unwrap_or_else(|| "deck upgraded".to_string());
                format!(
                    "{} (2/3): {} +8 SPD/+8 END & {}",
                    offer.id.name(),
                    target_a.display_role_name(),
                    upg
                )
            }
            ClubEventId::ClarionChain3Breakthrough => {
                self.chain_progress[0] = 3;
                club.club_funds += 65;
                let ps = club.striker_mut(target_a);
                let pool = awakening_pool_for_striker(ps.id);
                if let Some(&awk) = pool.iter().find(|a| !ps.awakenings.contains(a)) {
                    ps.awakenings.push(awk);
                    format!(
                        "{} (3/3): {} unlocked Awakening [{}] & +65 CR!",
                        offer.id.name(),
                        target_a.display_role_name(),
                        awakening_def(awk).name
                    )
                } else {
                    ps.stats.power += 10.0;
                    ps.stats.speed += 10.0;
                    ps.stats.resilience += 10.0;
                    ps.stats.endurance += 10.0;
                    ps.stats.wit += 10.0;
                    format!(
                        "{} (3/3): {} +10 ALL STATS & +65 CR!",
                        offer.id.name(),
                        target_a.display_role_name()
                    )
                }
            }
            ClubEventId::StreetChain1Qualifier => {
                self.chain_progress[1] = self.chain_progress[1].max(1);
                club.club_funds += 40;
                for ps in &mut club.strikers {
                    ps.stats.power += 3.0;
                    ps.stats.speed += 3.0;
                }
                format!("{} (1/3): +3 PWR/+3 SPD all & +40 CR", offer.id.name())
            }
            ClubEventId::StreetChain2Showdown => {
                self.chain_progress[1] = self.chain_progress[1].max(2);
                let ids = club.lineup_ids();
                for (a, b) in [(ids[0], ids[1]), (ids[0], ids[2]), (ids[1], ids[2])] {
                    let _ = award_pair_bond_xp(
                        &mut club.bonds,
                        a,
                        b,
                        40,
                        &club.relics,
                        &mut club.manager_deck,
                    );
                }
                let choices = roll_hybrid_draft_choices(club.striker(target_a), draft_seed);
                self.pending_turn_draft = Some(TurnBonusDraft::StrikerCard {
                    slot: target_a,
                    choices,
                    upgraded: false,
                });
                format!(
                    "{} (2/3): +40 Bond XP all — draft 1 Signature Card for {}",
                    offer.id.name(),
                    target_a.display_role_name()
                )
            }
            ClubEventId::StreetChain3Champion => {
                self.chain_progress[1] = 3;
                club.club_funds += 120;
                for ps in &mut club.strikers {
                    ps.stats.power += 5.0;
                }
                let choices = roll_coach_draft_choices(club, draft_seed);
                self.pending_turn_draft = Some(TurnBonusDraft::CoachCard { choices });
                format!(
                    "{} (3/3): +120 CR, +5 PWR all — draft 1 Coach Tactic!",
                    offer.id.name()
                )
            }
            ClubEventId::DocuChain1Pilot => {
                self.chain_progress[2] = self.chain_progress[2].max(1);
                club.club_funds += 45;
                let id_a = club.striker(targets[0]).id;
                let id_b = club.striker(targets[1]).id;
                let _ = award_pair_bond_xp(
                    &mut club.bonds,
                    id_a,
                    id_b,
                    45,
                    &club.relics,
                    &mut club.manager_deck,
                );
                format!(
                    "{} (1/3): +45 CR & {} + {} +45 Bond XP",
                    offer.id.name(),
                    targets[0].display_role_name(),
                    targets[1].display_role_name()
                )
            }
            ClubEventId::DocuChain2Spotlight => {
                self.chain_progress[2] = self.chain_progress[2].max(2);
                club.club_funds += 75;
                club.striker_mut(target_a).stats.wit += 7.0;
                let upg = upgrade_striker_card_preferred(club, target_a)
                    .map(|(sl, cid)| {
                        format!(
                            "upgraded {}+ on {}",
                            card_def(cid, CardOwner::Striker(sl)).name,
                            sl.display_role_name()
                        )
                    })
                    .unwrap_or_else(|| "deck upgraded".to_string());
                format!(
                    "{} (2/3): +75 CR, {} +7 WIT & {}",
                    offer.id.name(),
                    target_a.display_role_name(),
                    upg
                )
            }
            ClubEventId::DocuChain3Premiere => {
                self.chain_progress[2] = 3;
                let ids = club.lineup_ids();
                for (a, b) in [(ids[0], ids[1]), (ids[0], ids[2]), (ids[1], ids[2])] {
                    let _ = award_pair_bond_xp(
                        &mut club.bonds,
                        a,
                        b,
                        85,
                        &club.relics,
                        &mut club.manager_deck,
                    );
                }
                let mut seed = draft_seed;
                let relic_opt = offer
                    .bonus_relic
                    .filter(|r| !club.relics.contains(r))
                    .or_else(|| pick_unowned_relic_for_event(club, &mut seed));
                if let Some(relic) = relic_opt {
                    club.relics.push(relic);
                    if relic == CoachRelicId::ExtraPracticeKeys {
                        self.turn_rerolls_remaining += 1;
                    }
                    format!(
                        "{} (3/3): +85 Bond XP all & unlocked Relic [{}]!",
                        offer.id.name(),
                        relic.name()
                    )
                } else {
                    club.club_funds += 90;
                    format!(
                        "{} (3/3): +85 Bond XP all & +90 CR!",
                        offer.id.name()
                    )
                }
            }
            ClubEventId::ComebackFilmSession => {
                let ids = club.lineup_ids();
                for (a, b) in [(ids[0], ids[1]), (ids[0], ids[2]), (ids[1], ids[2])] {
                    let _ = award_pair_bond_xp(
                        &mut club.bonds,
                        a,
                        b,
                        30,
                        &club.relics,
                        &mut club.manager_deck,
                    );
                }
                let res_gain = st(5.0);
                let wit_gain = st(5.0);
                let xp_gain = xp_amt(50);
                for ps in &mut club.strikers {
                    ps.stats.resilience += res_gain;
                    ps.stats.wit += wit_gain;
                    let _ = grant_xp_and_level_up(ps, xp_gain);
                }
                format!(
                    "{}: +{:.0} RES/WIT, +{} XP & +30 Bond XP all",
                    offer.id.name(),
                    res_gain,
                    xp_gain
                )
            }
            ClubEventId::UndefeatedMediaFrenzy => {
                club.club_funds += 110;
                let choices = roll_coach_draft_choices(club, draft_seed);
                self.pending_turn_draft = Some(TurnBonusDraft::CoachCard { choices });
                format!(
                    "{}: +110 CR — draft 1 Coach Playbook Tactic!",
                    offer.id.name()
                )
            }
            ClubEventId::PlayoffChampionshipCamp => {
                let bump = st(6.0);
                for ps in &mut club.strikers {
                    ps.stats.resilience += bump;
                    ps.stats.power += bump;
                    ps.stats.endurance += bump;
                    ps.stats.speed += bump;
                    ps.stats.wit += bump;
                }
                let upg = upgrade_striker_card_preferred(club, target_a)
                    .map(|(sl, cid)| {
                        format!(
                            "upgraded {}+ on {}",
                            card_def(cid, CardOwner::Striker(sl)).name,
                            sl.display_role_name()
                        )
                    })
                    .unwrap_or_else(|| "deck upgraded".to_string());
                format!(
                    "{}: +{:.0} ALL STATS squad & {}",
                    offer.id.name(),
                    bump,
                    upg
                )
            }
        };

        self.recent_events.push(offer.id);
        if self.recent_events.len() > 6 {
            let drain = self.recent_events.len() - 6;
            self.recent_events.drain(0..drain);
        }

        if self.pending_turn_draft.is_none() {
            self.finish_one_turn_and_roll_next(club);
        }

        Ok(summary)
    }

    pub fn buy_shop_relic(
        &mut self,
        club: &mut ClubRoster,
        offer_idx: usize,
    ) -> Result<String, &'static str> {
        let Some(&(relic, price, sold)) = self.shop.relics.get(offer_idx) else {
            return Err("Relic offer index out of range");
        };
        if sold {
            return Err("Relic offer already sold");
        }
        if club.relics.contains(&relic) {
            return Err("Relic already owned");
        }
        if club.club_funds < price {
            return Err("Not enough Credits");
        }
        club.club_funds -= price;
        self.shop.relics[offer_idx].2 = true;
        club.relics.push(relic);
        if relic == CoachRelicId::ExtraPracticeKeys {
            self.turn_rerolls_remaining += 1;
        }
        Ok(format!(
            "Purchased Relic: {} (-{} CR)",
            relic.name(),
            price
        ))
    }

    pub fn buy_shop_coach_card(
        &mut self,
        club: &mut ClubRoster,
        offer_idx: usize,
    ) -> Result<String, &'static str> {
        let Some(&(cid, price, sold)) = self.shop.coach_cards.get(offer_idx) else {
            return Err("Coach card offer index out of range");
        };
        if sold {
            return Err("Coach card offer already sold");
        }
        if club.club_funds < price {
            return Err("Not enough Credits");
        }
        club.club_funds -= price;
        self.shop.coach_cards[offer_idx].2 = true;
        club.manager_deck.push(cid);
        let name = card_def(cid, CardOwner::Manager).name;
        Ok(format!("Added Coach Tactic: {} (-{} CR)", name, price))
    }

    pub fn buy_shop_card_upgrade(
        &mut self,
        club: &mut ClubRoster,
        slot: RoleSlot,
        card_id: CardId,
    ) -> Result<String, &'static str> {
        if self.shop.upgrade_used {
            return Err("Weekly card upgrade already used");
        }
        if club.club_funds < self.shop.upgrade_price {
            return Err("Not enough Credits");
        }
        if !club.striker_mut(slot).upgrade_card(card_id) {
            return Err("No unupgraded copy of that card in deck");
        }
        club.club_funds -= self.shop.upgrade_price;
        self.shop.upgrade_used = true;
        let name = card_def(card_id, CardOwner::Striker(slot)).name;
        Ok(format!(
            "Upgraded {}+ on {} (-{} CR)",
            name,
            slot.display_role_name(),
            self.shop.upgrade_price
        ))
    }

    pub fn buy_shop_cut_basic(
        &mut self,
        club: &mut ClubRoster,
        slot: RoleSlot,
        card_id: CardId,
    ) -> Result<String, &'static str> {
        if !card_id.is_starter_default() {
            return Err("Only Basic starter cards can be cut");
        }
        let price = self.shop.cut_base_price;
        if club.club_funds < price {
            return Err("Not enough Credits");
        }
        let ps = club.striker_mut(slot);
        if ps.deck.len() <= 6 {
            return Err("Minimum deck size is 6 cards");
        }
        let Some(pos) = ps.deck.iter().position(|&c| c == card_id) else {
            return Err("Card not present in Striker deck");
        };
        ps.deck.remove(pos);
        ps.clamp_upgraded_copies();
        club.club_funds -= price;
        self.shop.cuts_used += 1;
        self.shop.cut_base_price = 35 + 15 * self.shop.cuts_used;
        let name = card_def(card_id, CardOwner::Striker(slot)).name;
        Ok(format!(
            "Cut {} from {} (-{} CR)",
            name,
            slot.display_role_name(),
            price
        ))
    }

    /// Consumes 1 draft reroll and returns fresh hybrid-weighted choices for `ps`.
    pub fn reroll_hybrid_draft_choices(
        &mut self,
        ps: &PersistentStriker,
        salt: u64,
    ) -> Result<[CardId; 3], &'static str> {
        if self.draft_rerolls_remaining == 0 {
            return Err("No draft rerolls remaining");
        }
        self.draft_rerolls_remaining -= 1;
        let seed = self
            .run_seed
            .wrapping_add((self.week as u64) * 7919)
            .wrapping_add(self.playoff_seed_offset() * 0xBF58_476D)
            .wrapping_add((self.draft_rerolls_remaining as u64 + 1) * 104729)
            .wrapping_add(salt);
        Ok(roll_hybrid_draft_choices(ps, seed))
    }

    /// Applies match rewards (Credits, Striker XP + AnalystLens, Assist Bond XP + MascotCharm,
    /// Week 4/8/Playoff milestones), resolves Week 8 cut & Playoff bracket, and rolls next Pick-3 stage.
    pub fn record_match_result_and_advance_week(
        &mut self,
        club: &mut ClubRoster,
        match_state: &MatchState,
    ) -> Result<Vec<String>, &'static str> {
        if self.outcome != RunOutcome::InProgress {
            return Err("Season run is already finished");
        }

        if self.pending_turn_draft.is_some() {
            return Err("Resolve pending bonus card choice first");
        }

        let player_won = match_state.arena.player_score > match_state.arena.opponent_score;
        self.last_match_won = player_won;
        let mut logs = Vec::new();
        self.total_goals_scored += match_state.arena.player_score;
        self.total_kos += RoleSlot::ALL
            .into_iter()
            .map(|r| match_state.arena.striker(TeamSide::Player, r).contribution.knockouts)
            .sum::<u32>();

        // 1. Credits reward (+55 CR win / +35 CR loss + Credit Sponsorship +25 CR)
        let base_credits = if player_won { 55 } else { 35 };
        let sponsor_credits = if club.relics.contains(&CoachRelicId::GoldSponsorship) {
            25
        } else {
            0
        };
        club.club_funds += base_credits + sponsor_credits;
        club.draft_picks_available += 1;
        logs.push(format!(
            "{}! +{} CR Credits",
            if player_won { "Match Win" } else { "Match Loss" },
            base_credits + sponsor_credits
        ));

        // 2. Striker XP (+30% AnalystLens) & level-ups
        let has_analyst = club.relics.contains(&CoachRelicId::AnalystLens);
        for ps in &mut club.strikers {
            let entity = match_state.arena.striker(TeamSide::Player, ps.role);
            let raw_xp = entity.contribution.compute_match_xp(player_won) + entity.xp_in_match;
            let earned = if has_analyst {
                ((raw_xp as f32) * 1.30).round() as u32
            } else {
                raw_xp
            };
            let prev_lvl = ps.level;
            let unlocked = grant_xp_and_level_up(ps, earned);
            if ps.level > prev_lvl {
                logs.push(format!(
                    "{} reached Lv {}! (+{} cards unlocked)",
                    entity.name,
                    ps.level,
                    unlocked.len()
                ));
            }
        }

        // 3. Pairwise Assist Bond XP (+18 per assist cleanly, +50% with MascotCharm)
        if !match_state.arena.pair_assists.is_empty() {
            for &(scorer_id, assister_id) in &match_state.arena.pair_assists {
                if let Some((lvl, duo_opt)) = award_pair_bond_xp(
                    &mut club.bonds,
                    scorer_id,
                    assister_id,
                    18,
                    &club.relics,
                    &mut club.manager_deck,
                ) {
                    if let Some(duo_cid) = duo_opt {
                        logs.push(format!(
                            "Assist Bond Lv {}! Unlocked Duo Combo {:?}",
                            lvl, duo_cid
                        ));
                    } else {
                        logs.push(format!("Assist Bond reached Lv {}!", lvl));
                    }
                }
            }
        } else {
            for slot in RoleSlot::ALL {
                let ent = match_state.arena.striker(TeamSide::Player, slot);
                if ent.contribution.assists > 0 {
                    let partner_slot = RoleSlot::ALL[(slot.index() + 2) % 3];
                    let partner_id = club.striker(partner_slot).id;
                    let xp = ent.contribution.assists * 18;
                    if let Some((lvl, duo_opt)) = award_pair_bond_xp(
                        &mut club.bonds,
                        ent.id,
                        partner_id,
                        xp,
                        &club.relics,
                        &mut club.manager_deck,
                    ) {
                        if let Some(duo_cid) = duo_opt {
                            logs.push(format!(
                                "Assist Bond Lv {}! Unlocked Duo Combo {:?}",
                                lvl, duo_cid
                            ));
                        }
                    }
                }
            }
        }

        // 4. Milestone Awakening / Boss Coach Relic on Week 4, Week 8, and Playoff wins
        let is_milestone = self.playoff_round.is_some()
            || (self.playoff_round.is_none() && (self.week == 4 || self.week == 8));
        if is_milestone {
            let mut rng = self
                .run_seed
                .wrapping_add((self.week as u64) * 3571)
                .wrapping_add((self.playoff_seed_offset() + 1) * 9973);

            // The client queues an interactive Awakening draft for these milestones.
            if self.playoff_round.is_none() || player_won {
                let unowned: Vec<CoachRelicId> = CoachRelicId::ALL
                    .into_iter()
                    .filter(|r| !club.relics.contains(r))
                    .collect();
                if !unowned.is_empty() {
                    let idx = ((lcg_next_u64(&mut rng) >> 32) as usize) % unowned.len();
                    let relic = unowned[idx];
                    club.relics.push(relic);
                    logs.push(format!("Milestone Relic unlocked: {}", relic.name()));
                }
            }
        }

        // 5. Advance Week / Playoff Bracket
        if let Some(round) = self.playoff_round {
            if player_won {
                self.wins += 1;
                if round >= 2 {
                    self.outcome = RunOutcome::Champion;
                    self.turns_remaining = 0;
                    self.current_turn_offers.clear();
                    logs.push("CHAMPION! Your club won the Omega Strikers Finals!".to_string());
                    return Ok(logs);
                } else {
                    self.playoff_round = Some(round + 1);
                    logs.push(format!("Advanced to Playoff Round {}!", round + 2));
                }
            } else {
                self.losses += 1;
                self.outcome = RunOutcome::EliminatedPlayoffs { round };
                self.turns_remaining = 0;
                self.current_turn_offers.clear();
                logs.push(format!("Eliminated in Playoff Round {}.", round + 1));
                return Ok(logs);
            }
        } else {
            if player_won {
                self.wins += 1;
            } else {
                self.losses += 1;
            }
            if self.week < 8 {
                self.week += 1;
            } else if self.wins >= 5 {
                self.playoff_round = Some(0);
                if self.wins >= 6 {
                    club.club_funds += 40;
                    logs.push("Top-Seed Playoff Bonus: +40 CR!".to_string());
                }
                logs.push("Playoffs Qualified! Quarterfinals next.".to_string());
            } else {
                self.outcome = RunOutcome::MissedPlayoffs;
                self.turns_remaining = 0;
                self.current_turn_offers.clear();
                logs.push(format!(
                    "Season ended ({}-{}): Missed 5-win Playoff cut.",
                    self.wins, self.losses
                ));
                return Ok(logs);
            }
        }

        // 6. Reset 5 (Regular Season) or 3 (Post-Season) Pick-3 Turns, reroll Shop & Rival
        self.turns_total = turns_for_stage(self.playoff_round);
        self.turns_remaining = self.turns_total;
        self.turn_rerolls_remaining = max_turn_rerolls_for_club(club);
        self.pending_turn_draft = None;
        self.draft_rerolls_remaining = 1
            + if club.relics.contains(&CoachRelicId::AnalystLens) {
                1
            } else {
                0
            };

        let mut next_rng = self
            .run_seed
            .wrapping_add((self.week as u64) * 0x9E37_79B9)
            .wrapping_add((self.playoff_seed_offset() + 1) * 0xBF58_476D);
        self.current_turn_offers = roll_turn_event_offers_internal(club, self, &mut next_rng);
        self.shop = roll_weekly_shop(club, self.shop.cuts_used, &mut next_rng);
        self.upcoming_rival = generate_canonical_rival(
            club.lineup_ids(),
            self.week,
            self.playoff_round,
            self.run_seed,
        );

        Ok(logs)
    }
}
