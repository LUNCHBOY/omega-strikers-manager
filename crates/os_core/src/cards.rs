use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::arena::{ArenaState, StrikerEntity};
use crate::roster::striker_template;
use crate::stats::{RoleSlot, StatusKind, TeamSide};
use crate::StrikerId;

/// Unique identifier for every Striker ability card, Generic move card, and Coach card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CardId {
    // Juliette Archetype Moves (Fire Fist / Tempo Brawler / Judoist)
    JulietteFirePunch,
    JulietteFireSurge,
    JulietteFirePrison,
    JulietteCombustionKick,
    JulietteTempoPunch,
    JulietteTempoKick,
    JulietteFlurry,
    JulietteTempoCounter,
    JulietteForcePalm,
    JulietteDashKick,
    JulietteGrapple,
    JulietteSlamDown,
    // Kai Burn Archetype Moves (Fire Barrage / Blazing Pace / Ignition Zone / Infernus)
    KaiFireBarrage,
    KaiBlazingPace,
    KaiIgnitionZone,
    KaiInfernus,
    // Kai Sniper Archetype Moves (Marksman Bolt / Fire Wall / Sprint / Salvo)
    KaiMarksmanBolt,
    KaiFireWall,
    KaiSprint,
    KaiSalvo,
    // Kai Shot Caller
    KaiCalledShot,
    KaiPickUpThePace,
    KaiGetOff,
    KaiKingsPlan,
    // Era Archetype Pool (Dark Magicks / Treasured Ally / Butterfly Master)
    BewitchingBeam,
    EraBewitchingPulse,
    EraDarkPotents,
    EraEvilVortex,
    EraEnchantingBeam,
    EraEnchantingPulse,
    EraBrightPotents,
    EraSacredVortex,
    EraButterfly,
    EraSwarmRelease,
    EraSwarmFlight,
    EraSwarmDestruction,
    // X Archetype Pool (Berserker / Slayer / Iron Brawler)
    XFuriousPunch,
    BellRinger,
    XBullLunge,
    XBloodGod,
    XChainWhip,
    XDeathringer,
    XDeathcharge,
    XSlayer,
    XPull,
    XPound,
    XLeap,
    XIronWall,
    // Estelle Archetype Pool (Sniper / Ice Queen / Reign Archer)
    EstelleChargedShot,
    EstelleWarpShot,
    EstelleReflectionPrism,
    EstelleMine,
    EstelleFrigidBeam,
    EstelleIceWarp,
    EstelleFanOfIce,
    EstelleFrostLance,
    EstelleMarkingShot,
    EstelleKnockbackBolts,
    EstelleStunBolts,
    EstelleTrueShot,
    // Dubu Archetype Pool (Master Chef / Iron Wall / Rolly Poly)
    DubuSpicySoondubu,
    DubuSoupySoondubu,
    DubuWallOfTofu,
    DubuTofuSmash,
    DubuIronStance,
    DubuGrapple,
    DubuHomerun,
    DubuTofuFortress,
    DubuRoll,
    DubuButtBounce,
    DubuRollyUnstoppable,
    DubuPinball,
    // Generic Striker Moves
    PowerStrike,
    QuickDash,
    BodyCheck,
    Brace,
    SnapPass,
    FocusUp,
    // Pre-Draft Starter Default Cards (Smack / Dash / Block)
    BasicSmack,
    BasicDash,
    BasicBlock,
    // Manager / Coach cards
    TacticalPress,
    SecondWind,
    CoachsOverdrive,
    ExploitOpening,
    DefensiveFormation,
    PowerPlay,
    CoachEmergencyBarrier,
    CoachTempoSurge,
    CoachShutdownHex,
    CoachBreakaway,
    DuoTwinBlitz,
    DuoCrossfireVolley,
    DuoFortressCounter,
    JunoBuddyToss,
    JunoBubbleWrap,
    JunoDoubleScoop,
    JunoFamilyPicnic,
    JunoPuddleSkip,
    JunoSquishStep,
    JunoSplashBack,
    JunoTrampoline,
    JunoSnowCone,
    JunoIcePop,
    JunoColdSnap,
    JunoPolarPlunge,
    AsherShieldTap,
    AsherHoldFast,
    AsherGatekeeper,
    AsherIronHorizon,
    AsherShoulderGuard,
    AsherEscort,
    AsherBatteringRam,
    AsherBreakthrough,
    AsherHotRivet,
    AsherBrandingIron,
    AsherFurnaceDoor,
    AsherSolarFlare,
    AtlasMassShift,
    AtlasOrbitBrake,
    AtlasPressureRing,
    AtlasEventHorizon,
    AtlasGuidingLight,
    AtlasStarlight,
    AtlasCelestialCover,
    AtlasConstellation,
    AtlasLaunchWindow,
    AtlasCometTail,
    AtlasSatellitePair,
    AtlasSlingshot,
    LunaBottleRocket,
    LunaRangeFinder,
    LunaGuidedFlight,
    LunaMoonShot,
    LunaKickStart,
    LunaAfterburner,
    LunaBlastOff,
    LunaCrashLanding,
    LunaSparkPlug,
    LunaFlashPowder,
    LunaClusterBomb,
    LunaGroundZero,
    DrekarSlugRound,
    DrekarMuzzleCheck,
    DrekarBuckshot,
    DrekarFullChoke,
    DrekarCloakShift,
    DrekarFlankRush,
    DrekarBlindSide,
    DrekarPredatorDive,
    DrekarScentTrail,
    DrekarTarShot,
    DrekarBloodhound,
    DrekarPackHunt,
    AiMiPing,
    AiMiDoubleClick,
    AiMiPacketBurst,
    AiMiAutoRepeat,
    AiMiCursorHop,
    AiMiLagSpike,
    AiMiSkipFrame,
    AiMiHardReset,
    AiMiSpeedPatch,
    AiMiDataCut,
    AiMiHotFix,
    AiMiSystemUpdate,
    RuneShadowStep,
    RuneDuskVeil,
    RuneVoidLeap,
    RuneEclipse,
    RuneDarkThread,
    RuneGloom,
    RuneMidnightBell,
    RuneBlackout,
    RuneShadeBolt,
    RuneSplitImage,
    RuneSecondSelf,
    RuneShadowChorus,
    ZentaroFlashCut,
    ZentaroBladeGuard,
    ZentaroPassingBlade,
    ZentaroFinalDraw,
    ZentaroSteelArc,
    ZentaroFootwork,
    ZentaroCrossCut,
    ZentaroThousandPetals,
    ZentaroWindArc,
    ZentaroRisingGust,
    ZentaroTwinGale,
    ZentaroTyphoon,
    RasmusHookSweep,
    RasmusReelIn,
    RasmusSickleTwist,
    RasmusDeathGrip,
    RasmusSharpEnd,
    RasmusClosingTime,
    RasmusHarvest,
    RasmusSeverance,
    RasmusFinePrint,
    RasmusFastTrack,
    RasmusLiquidate,
    RasmusCollectionDay,
    FiniiCardFlick,
    FiniiDoubleDeal,
    FiniiFalseShuffle,
    FiniiRoyalFlush,
    FiniiBadLuck,
    FiniiPocketTrick,
    FiniiMarkedDeck,
    FiniiLoadedDice,
    FiniiSilkPull,
    FiniiTrapDoor,
    FiniiCenterStage,
    FiniiGrandReveal,
    KazanFerrule,
    KazanRainCheck,
    KazanHookHandle,
    KazanCloudburst,
    KazanCanopy,
    KazanRainDance,
    KazanParasolGlide,
    KazanEyeWall,
    KazanQuickRelease,
    KazanSwitchback,
    KazanDoubleTake,
    KazanSuddenSquall,
    MakoRimShot,
    MakoDrumRoll,
    MakoBackBeat,
    MakoThunderDrum,
    MakoCountIn,
    MakoSyncopation,
    MakoMarchingBand,
    MakoFestivalRush,
    MakoLowTom,
    MakoSoundCheck,
    MakoBreakBeat,
    MakoDrumCircle,
    NaoDronePatrol,
    NaoLockOn,
    NaoIntercept,
    NaoHostileBid,
    NaoFirstAid,
    NaoReinforcement,
    NaoFieldClinic,
    NaoEmergencyLift,
    NaoCutPower,
    NaoRedTape,
    NaoPowerGrid,
    NaoShutdownOrder,
    OctaviaSoundWave,
    OctaviaFadeIn,
    OctaviaFlowState,
    OctaviaLightsOut,
    OctaviaBeatSkip,
    OctaviaTwoStep,
    OctaviaLoopPedal,
    OctaviaEncore,
    OctaviaKickDrum,
    OctaviaBassLine,
    OctaviaCrossfade,
    OctaviaBassDrop,
    VyceLiveWire,
    VycePowerChord,
    VyceTwinAmps,
    VyceChainReaction,
    VyceStageDive,
    VyceStaticCling,
    VyceFlashStep,
    VyceLightningStrike,
    VyceSoundTest,
    VyceFeedback,
    VyceOverdrive,
    VyceSupernova,
    /// User-created or duplicated custom move stored in `assets/data/cards.json`.
    Custom(u32),
}

impl CardId {
    pub const ALL_BUILTINS: &'static [CardId] = &[
        CardId::JulietteFirePunch,
        CardId::JulietteFireSurge,
        CardId::JulietteFirePrison,
        CardId::JulietteCombustionKick,
        CardId::JulietteTempoPunch,
        CardId::JulietteTempoKick,
        CardId::JulietteFlurry,
        CardId::JulietteTempoCounter,
        CardId::JulietteForcePalm,
        CardId::JulietteDashKick,
        CardId::JulietteGrapple,
        CardId::JulietteSlamDown,
        CardId::KaiFireBarrage,
        CardId::KaiBlazingPace,
        CardId::KaiIgnitionZone,
        CardId::KaiInfernus,
        CardId::KaiMarksmanBolt,
        CardId::KaiFireWall,
        CardId::KaiSprint,
        CardId::KaiSalvo,
        CardId::KaiCalledShot,
        CardId::KaiPickUpThePace,
        CardId::KaiGetOff,
        CardId::KaiKingsPlan,
        CardId::BewitchingBeam,
        CardId::EraBewitchingPulse,
        CardId::EraDarkPotents,
        CardId::EraEvilVortex,
        CardId::EraEnchantingBeam,
        CardId::EraEnchantingPulse,
        CardId::EraBrightPotents,
        CardId::EraSacredVortex,
        CardId::EraButterfly,
        CardId::EraSwarmRelease,
        CardId::EraSwarmFlight,
        CardId::EraSwarmDestruction,
        CardId::BellRinger,
        CardId::XFuriousPunch,
        CardId::XBullLunge,
        CardId::XBloodGod,
        CardId::XChainWhip,
        CardId::XDeathringer,
        CardId::XDeathcharge,
        CardId::XSlayer,
        CardId::XPull,
        CardId::XPound,
        CardId::XLeap,
        CardId::XIronWall,
        CardId::EstelleChargedShot,
        CardId::EstelleWarpShot,
        CardId::EstelleReflectionPrism,
        CardId::EstelleMine,
        CardId::EstelleFrigidBeam,
        CardId::EstelleIceWarp,
        CardId::EstelleFanOfIce,
        CardId::EstelleFrostLance,
        CardId::EstelleMarkingShot,
        CardId::EstelleKnockbackBolts,
        CardId::EstelleStunBolts,
        CardId::EstelleTrueShot,
        CardId::DubuSpicySoondubu,
        CardId::DubuSoupySoondubu,
        CardId::DubuWallOfTofu,
        CardId::DubuTofuSmash,
        CardId::DubuIronStance,
        CardId::DubuGrapple,
        CardId::DubuHomerun,
        CardId::DubuTofuFortress,
        CardId::DubuRoll,
        CardId::DubuButtBounce,
        CardId::DubuRollyUnstoppable,
        CardId::DubuPinball,
        CardId::PowerStrike,
        CardId::QuickDash,
        CardId::BodyCheck,
        CardId::Brace,
        CardId::SnapPass,
        CardId::FocusUp,
        CardId::BasicSmack,
        CardId::BasicDash,
        CardId::BasicBlock,
        CardId::TacticalPress,
        CardId::SecondWind,
        CardId::CoachsOverdrive,
        CardId::ExploitOpening,
        CardId::DefensiveFormation,
        CardId::PowerPlay,
        CardId::CoachEmergencyBarrier,
        CardId::CoachTempoSurge,
        CardId::CoachShutdownHex,
        CardId::CoachBreakaway,
        CardId::DuoTwinBlitz,
        CardId::DuoCrossfireVolley,
        CardId::DuoFortressCounter,
        CardId::JunoBuddyToss,
        CardId::JunoBubbleWrap,
        CardId::JunoDoubleScoop,
        CardId::JunoFamilyPicnic,
        CardId::JunoPuddleSkip,
        CardId::JunoSquishStep,
        CardId::JunoSplashBack,
        CardId::JunoTrampoline,
        CardId::JunoSnowCone,
        CardId::JunoIcePop,
        CardId::JunoColdSnap,
        CardId::JunoPolarPlunge,
        CardId::AsherShieldTap,
        CardId::AsherHoldFast,
        CardId::AsherGatekeeper,
        CardId::AsherIronHorizon,
        CardId::AsherShoulderGuard,
        CardId::AsherEscort,
        CardId::AsherBatteringRam,
        CardId::AsherBreakthrough,
        CardId::AsherHotRivet,
        CardId::AsherBrandingIron,
        CardId::AsherFurnaceDoor,
        CardId::AsherSolarFlare,
        CardId::AtlasMassShift,
        CardId::AtlasOrbitBrake,
        CardId::AtlasPressureRing,
        CardId::AtlasEventHorizon,
        CardId::AtlasGuidingLight,
        CardId::AtlasStarlight,
        CardId::AtlasCelestialCover,
        CardId::AtlasConstellation,
        CardId::AtlasLaunchWindow,
        CardId::AtlasCometTail,
        CardId::AtlasSatellitePair,
        CardId::AtlasSlingshot,
        CardId::LunaBottleRocket,
        CardId::LunaRangeFinder,
        CardId::LunaGuidedFlight,
        CardId::LunaMoonShot,
        CardId::LunaKickStart,
        CardId::LunaAfterburner,
        CardId::LunaBlastOff,
        CardId::LunaCrashLanding,
        CardId::LunaSparkPlug,
        CardId::LunaFlashPowder,
        CardId::LunaClusterBomb,
        CardId::LunaGroundZero,
        CardId::DrekarSlugRound,
        CardId::DrekarMuzzleCheck,
        CardId::DrekarBuckshot,
        CardId::DrekarFullChoke,
        CardId::DrekarCloakShift,
        CardId::DrekarFlankRush,
        CardId::DrekarBlindSide,
        CardId::DrekarPredatorDive,
        CardId::DrekarScentTrail,
        CardId::DrekarTarShot,
        CardId::DrekarBloodhound,
        CardId::DrekarPackHunt,
        CardId::AiMiPing,
        CardId::AiMiDoubleClick,
        CardId::AiMiPacketBurst,
        CardId::AiMiAutoRepeat,
        CardId::AiMiCursorHop,
        CardId::AiMiLagSpike,
        CardId::AiMiSkipFrame,
        CardId::AiMiHardReset,
        CardId::AiMiSpeedPatch,
        CardId::AiMiDataCut,
        CardId::AiMiHotFix,
        CardId::AiMiSystemUpdate,
        CardId::RuneShadowStep,
        CardId::RuneDuskVeil,
        CardId::RuneVoidLeap,
        CardId::RuneEclipse,
        CardId::RuneDarkThread,
        CardId::RuneGloom,
        CardId::RuneMidnightBell,
        CardId::RuneBlackout,
        CardId::RuneShadeBolt,
        CardId::RuneSplitImage,
        CardId::RuneSecondSelf,
        CardId::RuneShadowChorus,
        CardId::ZentaroFlashCut,
        CardId::ZentaroBladeGuard,
        CardId::ZentaroPassingBlade,
        CardId::ZentaroFinalDraw,
        CardId::ZentaroSteelArc,
        CardId::ZentaroFootwork,
        CardId::ZentaroCrossCut,
        CardId::ZentaroThousandPetals,
        CardId::ZentaroWindArc,
        CardId::ZentaroRisingGust,
        CardId::ZentaroTwinGale,
        CardId::ZentaroTyphoon,
        CardId::RasmusHookSweep,
        CardId::RasmusReelIn,
        CardId::RasmusSickleTwist,
        CardId::RasmusDeathGrip,
        CardId::RasmusSharpEnd,
        CardId::RasmusClosingTime,
        CardId::RasmusHarvest,
        CardId::RasmusSeverance,
        CardId::RasmusFinePrint,
        CardId::RasmusFastTrack,
        CardId::RasmusLiquidate,
        CardId::RasmusCollectionDay,
        CardId::FiniiCardFlick,
        CardId::FiniiDoubleDeal,
        CardId::FiniiFalseShuffle,
        CardId::FiniiRoyalFlush,
        CardId::FiniiBadLuck,
        CardId::FiniiPocketTrick,
        CardId::FiniiMarkedDeck,
        CardId::FiniiLoadedDice,
        CardId::FiniiSilkPull,
        CardId::FiniiTrapDoor,
        CardId::FiniiCenterStage,
        CardId::FiniiGrandReveal,
        CardId::KazanFerrule,
        CardId::KazanRainCheck,
        CardId::KazanHookHandle,
        CardId::KazanCloudburst,
        CardId::KazanCanopy,
        CardId::KazanRainDance,
        CardId::KazanParasolGlide,
        CardId::KazanEyeWall,
        CardId::KazanQuickRelease,
        CardId::KazanSwitchback,
        CardId::KazanDoubleTake,
        CardId::KazanSuddenSquall,
        CardId::MakoRimShot,
        CardId::MakoDrumRoll,
        CardId::MakoBackBeat,
        CardId::MakoThunderDrum,
        CardId::MakoCountIn,
        CardId::MakoSyncopation,
        CardId::MakoMarchingBand,
        CardId::MakoFestivalRush,
        CardId::MakoLowTom,
        CardId::MakoSoundCheck,
        CardId::MakoBreakBeat,
        CardId::MakoDrumCircle,
        CardId::NaoDronePatrol,
        CardId::NaoLockOn,
        CardId::NaoIntercept,
        CardId::NaoHostileBid,
        CardId::NaoFirstAid,
        CardId::NaoReinforcement,
        CardId::NaoFieldClinic,
        CardId::NaoEmergencyLift,
        CardId::NaoCutPower,
        CardId::NaoRedTape,
        CardId::NaoPowerGrid,
        CardId::NaoShutdownOrder,
        CardId::OctaviaSoundWave,
        CardId::OctaviaFadeIn,
        CardId::OctaviaFlowState,
        CardId::OctaviaLightsOut,
        CardId::OctaviaBeatSkip,
        CardId::OctaviaTwoStep,
        CardId::OctaviaLoopPedal,
        CardId::OctaviaEncore,
        CardId::OctaviaKickDrum,
        CardId::OctaviaBassLine,
        CardId::OctaviaCrossfade,
        CardId::OctaviaBassDrop,
        CardId::VyceLiveWire,
        CardId::VycePowerChord,
        CardId::VyceTwinAmps,
        CardId::VyceChainReaction,
        CardId::VyceStageDive,
        CardId::VyceStaticCling,
        CardId::VyceFlashStep,
        CardId::VyceLightningStrike,
        CardId::VyceSoundTest,
        CardId::VyceFeedback,
        CardId::VyceOverdrive,
        CardId::VyceSupernova,
    ];

    pub fn is_starter_default(self) -> bool {
        matches!(
            self,
            CardId::BasicSmack | CardId::BasicDash | CardId::BasicBlock
        )
    }

    pub fn is_duo_combo(self) -> bool {
        matches!(
            self,
            CardId::DuoTwinBlitz | CardId::DuoCrossfireVolley | CardId::DuoFortressCounter
        )
    }

    pub fn is_coach_card(self) -> bool {
        matches!(
            self,
            CardId::TacticalPress
                | CardId::SecondWind
                | CardId::CoachsOverdrive
                | CardId::ExploitOpening
                | CardId::DefensiveFormation
                | CardId::PowerPlay
                | CardId::CoachEmergencyBarrier
                | CardId::CoachTempoSurge
                | CardId::CoachShutdownHex
                | CardId::CoachBreakaway
                | CardId::DuoTwinBlitz
                | CardId::DuoCrossfireVolley
                | CardId::DuoFortressCounter
        )
    }
}

pub const STARTER_DEFAULT_CARDS: [CardId; 3] = [
    CardId::BasicSmack,
    CardId::BasicDash,
    CardId::BasicBlock,
];

/// Default 10-card rookie deck before a player drafts or customizes a Striker's deck.
pub fn default_pre_draft_deck() -> Vec<CardId> {
    vec![
        CardId::BasicSmack,
        CardId::BasicSmack,
        CardId::BasicSmack,
        CardId::BasicSmack,
        CardId::BasicDash,
        CardId::BasicDash,
        CardId::BasicDash,
        CardId::BasicBlock,
        CardId::BasicBlock,
        CardId::BasicBlock,
    ]
}

/// Who owns and pays Stamina for a card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CardOwner {
    Striker(RoleSlot),
    Manager,
}

/// Entity target chosen by the player or AI for a card play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MoveTarget {
    None,
    Core,
    Striker { team: TeamSide, slot: RoleSlot },
}

/// Which targets are valid for a card during Planning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TargetRule {
    Untargeted,
    CoreOrCharacter,
    AllyCharacter,
    EnemyCharacter,
}

impl TargetRule {
    pub fn is_valid_target(
        self,
        caster_side: TeamSide,
        owner: CardOwner,
        target: MoveTarget,
        arena: &ArenaState,
    ) -> bool {
        match self {
            TargetRule::Untargeted => target == MoveTarget::None,
            TargetRule::CoreOrCharacter => match target {
                MoveTarget::None => false,
                MoveTarget::Core => true,
                MoveTarget::Striker { team, slot } => {
                    let s = arena.striker(team, slot);
                    if s.is_ko() || (team != caster_side && s.is_untargetable()) {
                        return false;
                    }
                    !(team == caster_side && owner == CardOwner::Striker(slot))
                }
            },
            TargetRule::AllyCharacter => match target {
                MoveTarget::Striker { team, slot } => {
                    team == caster_side && !arena.striker(team, slot).is_ko()
                }
                _ => false,
            },
            TargetRule::EnemyCharacter => match target {
                MoveTarget::Striker { team, slot } => {
                    let s = arena.striker(team, slot);
                    team == caster_side.opposite() && !s.is_ko() && !s.is_untargetable()
                }
                _ => false,
            },
        }
    }
}

/// Distinguishes character Signature abilities, Generic striker moves, and Coach tactics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CardOrigin {
    Signature,
    Generic,
    Coach,
}

impl CardOrigin {
    pub fn badge(self) -> &'static str {
        match self {
            CardOrigin::Signature => "SIGNATURE",
            CardOrigin::Generic => "GENERIC",
            CardOrigin::Coach => "COACH",
        }
    }
}

/// Archetype & tactical tags used across all 6 Strikers' 3-path deck archetypes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MoveTag {
    Burn,
    Combust,
    Tempo,
    WeightShift,
    Combo,
    Mobility,
    Strike,
    Defense,
    Support,
    Berserker,
    Slayer,
    Nemesis,
    Sniper,
    Freeze,
    CoreCtrl,
    Chef,
    Wall,
    Swarm,
    Hex,
    ShotCaller,
    Marked,
}

impl MoveTag {
    pub fn label(self) -> &'static str {
        match self {
            MoveTag::Burn => "BURN",
            MoveTag::Combust => "COMBUST",
            MoveTag::Tempo => "TEMPO",
            MoveTag::WeightShift => "WEIGHT SHIFT",
            MoveTag::Combo => "COMBO",
            MoveTag::Mobility => "MOBILITY",
            MoveTag::Strike => "STRIKE",
            MoveTag::Defense => "GUARD",
            MoveTag::Support => "SUPPORT",
            MoveTag::Berserker => "BERSERKER",
            MoveTag::Slayer => "SLAYER",
            MoveTag::Nemesis => "NEMESIS",
            MoveTag::Sniper => "SNIPER",
            MoveTag::Freeze => "FREEZE",
            MoveTag::CoreCtrl => "CORE",
            MoveTag::Chef => "CHEF",
            MoveTag::Wall => "WALL",
            MoveTag::Swarm => "SWARM",
            MoveTag::Hex => "HEX",
            MoveTag::ShotCaller => "SHOT CALLER",
            MoveTag::Marked => "MARKED",
        }
    }
}

/// High-level tactical category communicating how the Striker AI executes the play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CardCategory {
    StrikePlay,
    RushPlay,
    RangedPlay,
    DefensePlay,
    TempoPlay,
    CoachTactic,
}

impl CardCategory {
    pub fn label(self) -> &'static str {
        match self {
            CardCategory::StrikePlay => "Close Strike",
            CardCategory::RushPlay => "Gap Closer",
            CardCategory::RangedPlay => "Ranged Shot",
            CardCategory::DefensePlay => "Zone Defense",
            CardCategory::TempoPlay => "Tempo Buff",
            CardCategory::CoachTactic => "Coach Tactic",
        }
    }
}

/// Optional Burn / Combo / Archetype scaling & payoff modifiers for `MeleeStrike`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StrikeMod {
    pub hits: u32,
    pub burn_on_hit: f32,
    pub bonus_dmg_per_burn: f32,
    pub bonus_kb_per_burn: f32,
    pub splash_burn_radius: f32,
    pub splash_burn_stacks: f32,
    pub refund_stam_if_burned: f32,
    pub draw_next_if_burned: usize,
    pub bonus_dmg_per_combo: f32,
    pub guard_on_hit: f32,
    pub post_combo_threshold: u32,
    pub post_guard: f32,
    pub post_draw_next: usize,
    pub close_range_mult: f32,
    pub missing_hp_mult: f32,
    pub lifesteal: f32,
    pub per_slayer_dmg: f32,
    pub per_slayer_kb: f32,
    pub grant_extra_slayer_on_ko: bool,
    pub per_buffed_ally_dmg: f32,
    pub guard_dmg_scale: f32,
    pub drain_enemy_stamina: f32,
    pub long_range_mult: f32,
    pub chill_on_hit: f32,
    #[serde(default)]
    pub front_arc_180: bool,
    #[serde(default)]
    pub combust_on_hit: bool,
    #[serde(default)]
    pub tempo_gain_on_hit: u32,
    #[serde(default)]
    pub tempo_self_draw_req: u32,
    #[serde(default)]
    pub resonance_in_offense: bool,
    #[serde(default)]
    pub uncancellable_in_defense: bool,
    #[serde(default)]
    pub blood_rage_lifesteal_max: f32,
    #[serde(default)]
    pub blood_rage_kb_mult: f32,
    #[serde(default)]
    pub edge_sweetspot_dmg_mult: f32,
    #[serde(default)]
    pub close_sweetspot_dist: f32,
    #[serde(default)]
    pub close_sweetspot_kb_mult: f32,
    #[serde(default)]
    pub unbreakable_on_close_sweetspot: u32,
    #[serde(default)]
    pub stun_on_hit: f32,
    #[serde(default)]
    pub shrink_secs: f32,
    #[serde(default)]
    pub curse_on_hit: u32,
    #[serde(default)]
    pub ally_empower_on_hit: u32,
}

impl Default for StrikeMod {
    fn default() -> Self {
        Self {
            hits: 1,
            burn_on_hit: 0.0,
            bonus_dmg_per_burn: 0.0,
            bonus_kb_per_burn: 0.0,
            splash_burn_radius: 0.0,
            splash_burn_stacks: 0.0,
            refund_stam_if_burned: 0.0,
            draw_next_if_burned: 0,
            bonus_dmg_per_combo: 0.0,
            guard_on_hit: 0.0,
            post_combo_threshold: 0,
            post_guard: 0.0,
            post_draw_next: 0,
            close_range_mult: 0.0,
            missing_hp_mult: 0.0,
            lifesteal: 0.0,
            per_slayer_dmg: 0.0,
            per_slayer_kb: 0.0,
            grant_extra_slayer_on_ko: false,
            per_buffed_ally_dmg: 0.0,
            guard_dmg_scale: 0.0,
            drain_enemy_stamina: 0.0,
            long_range_mult: 0.0,
            chill_on_hit: 0.0,
            front_arc_180: false,
            combust_on_hit: false,
            tempo_gain_on_hit: 0,
            tempo_self_draw_req: 0,
            resonance_in_offense: false,
            uncancellable_in_defense: false,
            blood_rage_lifesteal_max: 0.0,
            blood_rage_kb_mult: 0.0,
            edge_sweetspot_dmg_mult: 1.0,
            close_sweetspot_dist: 0.0,
            close_sweetspot_kb_mult: 1.0,
            unbreakable_on_close_sweetspot: 0,
            stun_on_hit: 0.0,
            shrink_secs: 0.0,
            curse_on_hit: 0,
            ally_empower_on_hit: 0,
        }
    }
}

/// Optional multi-hit, Burn, Core & Combo modifiers for `DashHit`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DashMod {
    pub hits: u32,
    pub burn_on_hit: f32,
    pub ignite_core: bool,
    pub spin_core: bool,
    pub combo_payoff_min: u32,
    #[serde(default)]
    pub phase_through: bool,
    #[serde(default)]
    pub stop_on_first_hit: bool,
    #[serde(default)]
    pub tempo_gain_on_hit: u32,
    #[serde(default)]
    pub tempo_self_draw_req: u32,
    #[serde(default)]
    pub swap_stance_after: bool,
}

impl Default for DashMod {
    fn default() -> Self {
        Self {
            hits: 1,
            burn_on_hit: 0.0,
            ignite_core: false,
            spin_core: false,
            combo_payoff_min: 0,
            phase_through: false,
            stop_on_first_hit: false,
            tempo_gain_on_hit: 0,
            tempo_self_draw_req: 0,
            swap_stance_after: false,
        }
    }
}

/// Atomic gameplay effects executed when a card triggers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CardEffect {
    DashHit {
        distance: f32,
        speed: f32,
        damage: f32,
        knockback: f32,
        core_speed: f32,
        shield_self: bool,
        dash_mod: DashMod,
    },
    MeleeStrike {
        range: f32,
        half_width: f32,
        damage: f32,
        knockback: f32,
        core_speed: f32,
        is_radial: bool,
        strike_mod: StrikeMod,
    },
    SpawnProjectile {
        count: u32,
        spread_rad: f32,
        #[serde(default)]
        burst_interval: f32,
        speed: f32,
        radius: f32,
        lifetime: f32,
        damage: f32,
        knockback: f32,
        core_speed: f32,
        pierce_players: bool,
        slow_on_hit: bool,
        burn_stacks: f32,
        chill_stacks: f32,
        apply_shrunk_hex: bool,
        homing_strength: f32,
        ally_shield_on_pass: f32,
        curve_spin: f32,
        #[serde(default)]
        explode_radius: f32,
        #[serde(default)]
        combust_on_hit: bool,
    },
    InstantBeam {
        range: f32,
        half_width: f32,
        damage: f32,
        knockback: f32,
        core_speed: f32,
        long_range_mult: f32,
        chill_stacks: f32,
        #[serde(default)]
        lifesteal: f32,
        #[serde(default)]
        drain_enemy_stamina: f32,
        #[serde(default)]
        per_buffed_ally_dmg: f32,
    },
    LeapSlam {
        radius: f32,
        damage: f32,
        knockback: f32,
        core_speed: f32,
        spawn_creation: bool,
        burn_aoe: f32,
        ignite_core: bool,
    },
    HealSelfStagger {
        base: f32,
        resilience_mult: f32,
    },
    GainSelfEnergy(f32),
    GainGuard {
        base: f32,
        per_combo: f32,
    },
    GainDodge {
        charges: u32,
        duration: f32,
    },
    ApplySelfStatus {
        status: StatusKind,
        duration: f32,
        potency: f32,
    },
    ApplyAllyStatus {
        status: StatusKind,
        duration: f32,
        potency: f32,
        all_allies: bool,
    },
    ApplyEnemyStatus {
        status: StatusKind,
        duration: f32,
        potency: f32,
    },
    RestoreAllyStamina {
        amount: f32,
        restore_stagger: f32,
    },
    RestoreTeamStamina(f32),
    MarkNemesis {
        duration: f32,
    },
    SpawnButterflies {
        count: u32,
        damage: f32,
        core_speed: f32,
        slow_on_hit: bool,
        ally_shield: f32,
    },
    AmplifyTeamBuffs {
        extra_duration: f32,
        team_guard: f32,
        self_supercharge_if_two: bool,
    },
    SelfSacrificeStaggerPct(f32),
    /// Juliette Fire Prison: slam ground to summon a persistent ring of fire applying Burn to passers.
    SpawnFireRing {
        radius: f32,
        thickness: f32,
        duration: f32,
        slam_damage: f32,
        slam_knockback: f32,
        burn_on_cross: f32,
    },
    /// Juliette Flurry: forward multi-punch flurry (+1 Tempo if hit) followed by 360° roundhouse kick (+1 Tempo if hit).
    TempoFlurry {
        flurry_range: f32,
        flurry_half_width: f32,
        flurry_hits: u32,
        flurry_damage: f32,
        flurry_knockback: f32,
        kick_radius: f32,
        kick_damage: f32,
        kick_knockback: f32,
        core_speed: f32,
    },
    /// Juliette Judo Grapple: Offense throws rival in a KO direction; Defense holds rival in a prolonged clinch; swaps stance after.
    JudoGrapple {
        range: f32,
        throw_damage: f32,
        throw_knockback: f32,
        hold_damage: f32,
        hold_duration: f32,
    },
    /// Kai Blazing Pace: start sprinting with Haste and drop persistent fire trail segments that burn walkers.
    StartBlazingTrail {
        duration: f32,
        haste_potency: f32,
        trail_radius: f32,
        segment_lifetime: f32,
        burn_stacks: f32,
    },
    /// Kai Ignition Zone: deploy a ground zone that erupts after a brief fuse delay, applying Burn inside.
    SpawnIgnitionZone {
        max_cast_range: f32,
        radius: f32,
        fuse_delay: f32,
        active_duration: f32,
        damage: f32,
        knockback: f32,
        core_speed: f32,
        burn_stacks: f32,
    },
    /// Kai Fire Wall: lays a flame barrier line in front of Kai that splits passing friendly shots into 3 (0°, ±30°).
    SpawnFireWall {
        forward_offset: f32,
        half_length: f32,
        thickness: f32,
        duration: f32,
    },
    /// Kai Salvo: leaps high in the air (Untargetable) and blasts twin full-map bolts from both hands.
    AerialSalvo {
        leap_duration: f32,
        apex_height: f32,
        bolt_speed: f32,
        bolt_radius: f32,
        bolt_lifetime: f32,
        bolt_damage: f32,
        bolt_knockback: f32,
        core_speed: f32,
    },
    /// Kai Shot Caller: shouts at nearby allies to apply Performance Pressure stacks (suppressed during King's Plan).
    ShoutAllyPressure {
        radius: f32,
        stacks: f32,
        duration: f32,
    },
    /// Kai King's Plan: grants Kai max Performance Pressure + Breakdown immunity, while pausing ally pressure.
    ActivateKingsPlan {
        duration: f32,
        self_pressure_stacks: f32,
    },
    /// Estelle Warp Shot: warps up to `warp_range` and upon landing takes aim with a Charged Shot beam.
    WarpChargedShot {
        warp_range: f32,
        beam_range: f32,
        beam_half_width: f32,
        damage: f32,
        knockback: f32,
        core_speed: f32,
        aim_windup: f32,
    },
    /// Estelle Reflection Prism: places a crystal prism that bends Charged Shots and doubles their range.
    SpawnReflectionPrism {
        max_cast_range: f32,
        radius: f32,
        duration: f32,
    },
    /// Estelle Mine: places a mine on the floor that fades invisible to enemies and detonates on walk-over.
    SpawnStealthMine {
        max_cast_range: f32,
        trigger_radius: f32,
        blast_radius: f32,
        stealth_fade_secs: f32,
        duration: f32,
        damage: f32,
        knockback: f32,
        core_speed: f32,
    },
    /// Estelle Ice Warp: warps up to `warp_range`, blasting light Chill AoEs at both origin and landing points.
    IceDualWarp {
        warp_range: f32,
        aoe_radius: f32,
        damage: f32,
        knockback: f32,
        core_speed: f32,
        chill_stacks: f32,
    },
    /// Estelle Fan of Ice: fires 2 sequential cross-map fans of 6 ice shards applying 1 Chill per hit.
    FanOfIceVolley {
        waves: u32,
        shards_per_wave: u32,
        wave_interval: f32,
        spread_rad: f32,
        speed: f32,
        radius: f32,
        lifetime: f32,
        damage: f32,
        knockback: f32,
        core_speed: f32,
        chill_stacks: f32,
    },
    /// Estelle Frost Lance: narrow melee stab hitting the first target only, dealing high knockback to Frozen targets without adding Chill.
    FrostLanceStab {
        range: f32,
        half_width: f32,
        damage: f32,
        knockback: f32,
        frozen_knockback: f32,
        core_speed: f32,
    },
    /// Estelle Reign Archer — Marking Shot: projectile that applies `Marked` to a hit player or Core.
    MarkingShot {
        speed: f32,
        radius: f32,
        lifetime: f32,
        damage: f32,
        knockback: f32,
        core_speed: f32,
        mark_duration: f32,
    },
    /// Estelle Reign Archer — Knockback Bolts / Stun Bolts: 3 sequential bolts that home to Marked targets (or fire straight ahead).
    MarkSeekingBolts {
        count: u32,
        burst_interval: f32,
        speed: f32,
        radius: f32,
        lifetime: f32,
        damage: f32,
        knockback: f32,
        core_speed: f32,
        stun_duration: f32,
        stop_core_dead: bool,
    },
    /// Estelle Reign Archer — True Shot: full-map piercing heavy-knockback shot launched per Marked target (or 1 straight ahead).
    TrueShotVolley {
        speed: f32,
        radius: f32,
        lifetime: f32,
        damage: f32,
        knockback: f32,
        core_speed: f32,
    },
    /// Dubu Master Chef: cooks a bowl of Soondubu and throws it to a target location.
    ThrowSoondubu {
        range: f32,
        bowl_radius: f32,
        duration: f32,
        kind: SoondubuKind,
    },
    /// Dubu Master Chef: drops a perpendicular wall of adjacent giant tofu blocks blocking movement and the Core, edible by allies.
    SpawnTofuWall {
        range: f32,
        block_count: u32,
        block_radius: f32,
        spacing: f32,
        duration: f32,
        heal_amount: f32,
    },
    /// Dubu Master Chef: whacks back and forth in front of Dubu 2 times with his tofu smashing tool.
    TofuSmashDouble {
        range: f32,
        half_width: f32,
        first_damage: f32,
        first_knockback: f32,
        second_damage: f32,
        second_knockback: f32,
        second_delay: f32,
        core_speed: f32,
    },
    /// Data-oriented composable move blueprint for authoring Striker moves without adding bespoke variants.
    Blueprint(crate::blueprint::MoveBlueprint),
}

/// Flavor of Dubu's Master Chef Soondubu bowl.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SoondubuKind {
    Spicy,
    Soupy,
}

/// Lateral offset from caster center for each twin `AerialSalvo` bolt so shots fire from the far capsule edges.
pub fn aerial_salvo_lateral_offset(caster_radius: f32, bolt_radius: f32) -> f32 {
    caster_radius + bolt_radius * 0.625
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CardDef {
    pub id: CardId,
    pub name: String,
    pub owner: CardOwner,
    #[serde(default)]
    pub striker_hint: Option<StrikerId>,
    pub origin: CardOrigin,
    pub category: CardCategory,
    pub tags: Vec<MoveTag>,
    pub target_rule: TargetRule,
    pub stamina_cost: f32,
    #[serde(default)]
    pub take_aim: bool,
    #[serde(default)]
    pub min_tempo_to_cast: u32,
    pub draw_on_play: usize,
    pub effects: Vec<CardEffect>,
    pub exhausts: bool,
    pub summary: String,
}

impl CardDef {
    /// Returns true if casting this ability requires at least one allied Striker to currently be KO'd.
    pub fn requires_ko_ally(&self) -> bool {
        self.effects
            .iter()
            .any(|e| matches!(e, CardEffect::Blueprint(bp) if bp.requires_ko_ally))
    }

    /// Returns a concise, plain-English rule summary for UI cards.
    pub fn dynamic_summary(&self, striker: Option<&StrikerEntity>) -> String {
        let Some(st) = striker else {
            return self.summary.to_string();
        };
        let d = st.derived();
        if !self.tags.is_empty() {
            return self.summary.to_string();
        }
        match self.effects.first() {
            Some(CardEffect::MeleeStrike { damage, .. }) => {
                let dmg = damage * d.power_mult;
                format!("Strike target ({:.0} dmg).", dmg)
            }
            Some(CardEffect::InstantBeam { damage, .. }) => {
                let dmg = damage * d.power_mult;
                format!("Fire long beam ({:.0} dmg).", dmg)
            }
            Some(CardEffect::SpawnProjectile { count, damage, .. }) => {
                let dmg = damage * d.power_mult;
                if *count > 1 {
                    format!("Fire {} shots ({:.0} dmg each).", count, dmg)
                } else {
                    format!("Fire shot at target ({:.0} dmg).", dmg)
                }
            }
            Some(CardEffect::DashHit { damage, .. }) => {
                let dmg = damage * d.power_mult;
                format!("Dash through target ({:.0} dmg).", dmg)
            }
            Some(CardEffect::LeapSlam { damage, .. }) => {
                let dmg = damage * d.power_mult;
                format!("Leap on target ({:.0} AoE dmg).", dmg)
            }
            _ => match self.id {
                CardId::Brace => {
                    let heal = 110.0 + 3.2 * st.effective_stats().resilience;
                    format!("Gain Guard, Shielded, and heal {:.0} Stagger.", heal)
                }
                _ => self.summary.to_string(),
            },
        }
    }
}

pub fn juliette_draft_pool() -> &'static [CardId] {
    &[
        CardId::JulietteFirePunch,
        CardId::JulietteFireSurge,
        CardId::JulietteFirePrison,
        CardId::JulietteCombustionKick,
        CardId::JulietteTempoPunch,
        CardId::JulietteTempoKick,
        CardId::JulietteFlurry,
        CardId::JulietteTempoCounter,
        CardId::JulietteForcePalm,
        CardId::JulietteDashKick,
        CardId::JulietteGrapple,
        CardId::JulietteSlamDown,
    ]
}

/// Looks up a card definition from the active `GameDatabase` (applying live editor/JSON overrides).
pub fn card_def(id: CardId, owner: CardOwner) -> CardDef {
    crate::data_db::lookup_card_def(id, owner)
}

/// Returns the compiled baseline card definition before any JSON or editor edits.
pub fn builtin_card_def(id: CardId, owner: CardOwner) -> CardDef {
    if let Some(def) = crate::strikers::builtin_card_def(id, owner) {
        return def;
    }
    match id {
        CardId::PowerStrike => CardDef {
            id,
            name: "Power Strike".to_string(),
            owner: owner,
            striker_hint: None,
            origin: CardOrigin::Generic,
            category: CardCategory::StrikePlay,
            tags: vec![MoveTag::Strike],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![
                CardEffect::MeleeStrike { range: 165.0, half_width: 60.0, damage: 175.0, knockback: 360.0, core_speed: 810.0, is_radial: false, strike_mod: StrikeMod::default() }
            ],
            exhausts: false,
            summary: "Close-range strike.".to_string(),
        },
        CardId::QuickDash => CardDef {
            id,
            name: "Quick Dash".to_string(),
            owner: owner,
            striker_hint: None,
            origin: CardOrigin::Generic,
            category: CardCategory::RushPlay,
            tags: vec![MoveTag::Mobility],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![
                CardEffect::DashHit { distance: 245.0, speed: 740.0, damage: 110.0, knockback: 230.0, core_speed: 770.0, shield_self: false, dash_mod: DashMod::default() }
            ],
            exhausts: false,
            summary: "Fast dash toward target.".to_string(),
        },
        CardId::BodyCheck => CardDef {
            id,
            name: "Body Check".to_string(),
            owner: owner,
            striker_hint: None,
            origin: CardOrigin::Generic,
            category: CardCategory::StrikePlay,
            tags: vec![MoveTag::Strike],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![
                CardEffect::MeleeStrike { range: 150.0, half_width: 75.0, damage: 235.0, knockback: 500.0, core_speed: 720.0, is_radial: false, strike_mod: StrikeMod::default() }
            ],
            exhausts: false,
            summary: "Close-range shove with heavy KO knockback.".to_string(),
        },
        CardId::Brace => CardDef {
            id,
            name: "Brace".to_string(),
            owner: owner,
            striker_hint: None,
            origin: CardOrigin::Generic,
            category: CardCategory::DefensePlay,
            tags: vec![MoveTag::Defense],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![
                CardEffect::GainGuard { base: 140.0, per_combo: 0.0 },
                CardEffect::ApplySelfStatus { status: StatusKind::Shielded, duration: 2.2, potency: 1.0 },
                CardEffect::HealSelfStagger { base: 110.0, resilience_mult: 3.2 }
            ],
            exhausts: false,
            summary: "Gain Guard, Shielded, and heal Stagger.".to_string(),
        },
        CardId::SnapPass => CardDef {
            id,
            name: "Snap Shot".to_string(),
            owner: owner,
            striker_hint: None,
            origin: CardOrigin::Generic,
            category: CardCategory::RangedPlay,
            tags: vec![],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 10.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![
                CardEffect::SpawnProjectile { count: 1, spread_rad: 0.0, burst_interval: 0.0, speed: 1600.0, radius: 15.0, lifetime: 0.55, damage: 115.0, knockback: 200.0, core_speed: 860.0, pierce_players: false, slow_on_hit: false, burn_stacks: 0.0, chill_stacks: 0.0, apply_shrunk_hex: false, homing_strength: 0.0, ally_shield_on_pass: 0.0, curve_spin: 0.0, explode_radius: 0.0, combust_on_hit: false }
            ],
            exhausts: false,
            summary: "Fire a fast shot at target.".to_string(),
        },
        CardId::FocusUp => CardDef {
            id,
            name: "Focus Up".to_string(),
            owner: owner,
            striker_hint: None,
            origin: CardOrigin::Generic,
            category: CardCategory::TempoPlay,
            tags: vec![MoveTag::Combo],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 10.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![
                CardEffect::ApplySelfStatus { status: StatusKind::Empowered, duration: 2.2, potency: 1.0 },
                CardEffect::GainGuard { base: 45.0, per_combo: 0.0 }
            ],
            exhausts: false,
            summary: "Gain Empowered and 45 Guard.".to_string(),
        },
        CardId::BasicSmack => CardDef {
            id,
            name: "Smack".to_string(),
            owner,
            striker_hint: None,
            origin: CardOrigin::Generic,
            category: CardCategory::StrikePlay,
            tags: vec![MoveTag::Strike],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 10.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::MeleeStrike {
                range: 120.0,
                half_width: 52.0,
                damage: 90.0,
                knockback: 185.0,
                core_speed: 780.0,
                is_radial: false,
                strike_mod: StrikeMod::default(),
            }],
            exhausts: false,
            summary: "Basic low-range melee bump.".to_string(),
        },
        CardId::BasicDash => CardDef {
            id,
            name: "Dash".to_string(),
            owner,
            striker_hint: None,
            origin: CardOrigin::Generic,
            category: CardCategory::RushPlay,
            tags: vec![MoveTag::Mobility],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::DashHit {
                distance: 195.0,
                speed: 780.0,
                damage: 85.0,
                knockback: 175.0,
                core_speed: 780.0,
                shield_self: false,
                dash_mod: DashMod::default(),
            }],
            exhausts: false,
            summary: "Simple short-range dash.".to_string(),
        },
        CardId::BasicBlock => CardDef {
            id,
            name: "Block".to_string(),
            owner,
            striker_hint: None,
            origin: CardOrigin::Generic,
            category: CardCategory::DefensePlay,
            tags: vec![MoveTag::Defense],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 10.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::GainGuard {
                base: 110.0,
                per_combo: 0.0,
            }],
            exhausts: false,
            summary: "Simple block that adds 110 Guard.".to_string(),
        },
        CardId::TacticalPress => CardDef {
            id,
            name: "Full-Court Press".to_string(),
            owner: CardOwner::Manager,
            striker_hint: None,
            origin: CardOrigin::Coach,
            category: CardCategory::CoachTactic,
            tags: vec![],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 0.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![
                
            ],
            exhausts: false,
            summary: "8s Tactic: Squad +14% Move Speed, upfield press & +10% Strike Speed.".to_string(),
        },
        CardId::SecondWind => CardDef {
            id,
            name: "Conditioning Regimen".to_string(),
            owner: CardOwner::Manager,
            striker_hint: None,
            origin: CardOrigin::Coach,
            category: CardCategory::CoachTactic,
            tags: vec![],
            target_rule: TargetRule::AllyCharacter,
            stamina_cost: 0.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![
                
            ],
            exhausts: false,
            summary: "8s Tactic: Ally gets +45% Stamina Regen & -20% Move Stamina Cost.".to_string(),
        },
        CardId::CoachsOverdrive => CardDef {
            id,
            name: "Overdrive Tempo".to_string(),
            owner: CardOwner::Manager,
            striker_hint: None,
            origin: CardOrigin::Coach,
            category: CardCategory::CoachTactic,
            tags: vec![],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 0.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![
                
            ],
            exhausts: true,
            summary: "8s Tactic: Squad +1 Card Draw, -25% Cast Cooldowns & +25% Stam Regen. Exhaust.".to_string(),
        },
        CardId::ExploitOpening => CardDef {
            id,
            name: "Target Man-Mark".to_string(),
            owner: CardOwner::Manager,
            striker_hint: None,
            origin: CardOrigin::Coach,
            category: CardCategory::CoachTactic,
            tags: vec![],
            target_rule: TargetRule::EnemyCharacter,
            stamina_cost: 0.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![
                
            ],
            exhausts: false,
            summary: "8s Tactic: Mark a rival (+25% Damage & Knockback taken, AI priority).".to_string(),
        },
        CardId::DefensiveFormation => CardDef {
            id,
            name: "Ironclad Box".to_string(),
            owner: CardOwner::Manager,
            striker_hint: None,
            origin: CardOrigin::Coach,
            category: CardCategory::CoachTactic,
            tags: vec![],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 0.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![
                
            ],
            exhausts: false,
            summary: "8s Tactic: Squad +120 regen Guard, +20% KO Resist & faster Goalie saves.".to_string(),
        },
        CardId::PowerPlay => CardDef {
            id,
            name: "All-Out Blitz".to_string(),
            owner: CardOwner::Manager,
            striker_hint: None,
            origin: CardOrigin::Coach,
            category: CardCategory::CoachTactic,
            tags: vec![],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 0.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![],
            exhausts: false,
            summary: "8s Tactic: Squad +20% Hit Power, +10% Shot Speed & +18 Stam on Barrier break.".to_string(),
        },
        CardId::CoachEmergencyBarrier => CardDef {
            id,
            name: "Goal Lock Surge".to_string(),
            owner: CardOwner::Manager,
            striker_hint: None,
            origin: CardOrigin::Coach,
            category: CardCategory::CoachTactic,
            tags: vec![],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 0.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![],
            exhausts: false,
            summary: "8s Tactic: Goalie +220 Guard & Unstoppable; Squad +90 Guard, +20% KB Resist & faster saves.".to_string(),
        },
        CardId::CoachTempoSurge => CardDef {
            id,
            name: "Blitz Draw".to_string(),
            owner: CardOwner::Manager,
            striker_hint: None,
            origin: CardOrigin::Coach,
            category: CardCategory::CoachTactic,
            tags: vec![],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 0.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![],
            exhausts: false,
            summary: "8s Tactic: Squad draws 2 cards, +15 Stamina, +35% Draw Rate & +12% Move Speed.".to_string(),
        },
        CardId::CoachShutdownHex => CardDef {
            id,
            name: "Rival Shutdown".to_string(),
            owner: CardOwner::Manager,
            striker_hint: None,
            origin: CardOrigin::Coach,
            category: CardCategory::CoachTactic,
            tags: vec![],
            target_rule: TargetRule::EnemyCharacter,
            stamina_cost: 0.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![],
            exhausts: false,
            summary: "8s Tactic: Shrunk & Hex target rival (4.5s) +20% Damage/KB taken & -25% Power.".to_string(),
        },
        CardId::CoachBreakaway => CardDef {
            id,
            name: "Breakaway Spin".to_string(),
            owner: CardOwner::Manager,
            striker_hint: None,
            origin: CardOrigin::Coach,
            category: CardCategory::CoachTactic,
            tags: vec![],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 0.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![],
            exhausts: false,
            summary: "8s Tactic: Spin-boost Core forward; Midfield & Forward gain Haste, CoreDynamo & +14% Shot Speed.".to_string(),
        },
        CardId::DuoTwinBlitz => CardDef {
            id,
            name: "Duo: Twin Blitz".to_string(),
            owner: CardOwner::Manager,
            striker_hint: None,
            origin: CardOrigin::Coach,
            category: CardCategory::CoachTactic,
            tags: vec![],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 0.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![],
            exhausts: false,
            summary: "Duo Combo: Bonded attackers gain Haste, Empowered, +15 Stam, twin blitz bolts & +18% Hit Power.".to_string(),
        },
        CardId::DuoCrossfireVolley => CardDef {
            id,
            name: "Duo: Crossfire Volley".to_string(),
            owner: CardOwner::Manager,
            striker_hint: None,
            origin: CardOrigin::Coach,
            category: CardCategory::CoachTactic,
            tags: vec![],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 0.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![],
            exhausts: false,
            summary: "Duo Combo: Two allies fire converging crossfire shots at Core/rival & +15% Core Speed.".to_string(),
        },
        CardId::DuoFortressCounter => CardDef {
            id,
            name: "Duo: Iron Counter".to_string(),
            owner: CardOwner::Manager,
            striker_hint: None,
            origin: CardOrigin::Coach,
            category: CardCategory::CoachTactic,
            tags: vec![],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 0.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![],
            exhausts: false,
            summary: "Duo Combo: Squad +160 Guard, Shielded, +1 Dodge, shockwave clear & +25% KB Resist.".to_string(),
        },
        _ => CardDef {
            id,
            name: "Power Strike".to_string(),
            owner,
            striker_hint: None,
            origin: CardOrigin::Generic,
            category: CardCategory::StrikePlay,
            tags: vec![MoveTag::Strike],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::MeleeStrike {
                range: 145.0,
                half_width: 60.0,
                damage: 135.0,
                knockback: 310.0,
                core_speed: 820.0,
                is_radial: false,
                strike_mod: StrikeMod::default(),
            }],
            exhausts: false,
            summary: "Hard strike on Core or rival.".to_string(),
        },
    }
}

/// An instance of a card inside a team's deck, hand, or discard pile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CardInstance {
    pub uid: u64,
    pub id: CardId,
    pub owner: CardOwner,
    /// Take Aim sniper charge (`0.0..=100.0`) built while held in hand; Empowered at `100.0`.
    #[serde(default)]
    pub take_aim_charge: f32,
    /// Upgraded (`+`) copy: `-2` stamina cost (min `6.0`), `1.20x` damage/guard, `1.10x` knockback/core speed.
    #[serde(default)]
    pub upgraded: bool,
}

impl CardInstance {
    pub fn new(uid: u64, id: CardId, owner: CardOwner) -> Self {
        Self {
            uid,
            id,
            owner,
            take_aim_charge: 0.0,
            upgraded: false,
        }
    }

    pub fn new_upgraded(uid: u64, id: CardId, owner: CardOwner, upgraded: bool) -> Self {
        Self {
            uid,
            id,
            owner,
            take_aim_charge: 0.0,
            upgraded,
        }
    }

    pub fn def(&self) -> CardDef {
        card_def(self.id, self.owner)
    }
}

/// Combined team deck (3 strikers + Coach cards).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeckState {
    pub draw_pile: Vec<CardInstance>,
    pub hand: Vec<CardInstance>,
    pub discard_pile: Vec<CardInstance>,
    pub exhaust_pile: Vec<CardInstance>,
    pub hand_limit: usize,
    pub next_uid: u64,
}

pub fn lcg_next_u64(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state
}

pub fn shuffle_cards_lcg(cards: &mut [CardInstance], rng_state: &mut u64) {
    for i in (1..cards.len()).rev() {
        let j = ((lcg_next_u64(rng_state) >> 32) as usize) % (i + 1);
        cards.swap(i, j);
    }
}

impl DeckState {
    pub fn draw(&mut self, count: usize, rng: &mut ChaCha8Rng) {
        for _ in 0..count {
            if self.hand_limit > 0 && self.hand.len() >= self.hand_limit {
                break;
            }
            if self.draw_pile.is_empty() {
                if self.discard_pile.is_empty() {
                    break;
                }
                self.draw_pile.append(&mut self.discard_pile);
                self.draw_pile.shuffle(rng);
            }
            if let Some(mut card) = self.draw_pile.pop() {
                card.take_aim_charge = 0.0;
                self.hand.push(card);
            }
        }
    }

    pub fn draw_to_limit(&mut self, rng: &mut ChaCha8Rng) {
        let needed = self.hand_limit.saturating_sub(self.hand.len());
        self.draw(needed, rng);
    }

    pub fn draw_lcg(&mut self, count: usize, rng_state: &mut u64) {
        for _ in 0..count {
            if self.hand_limit > 0 && self.hand.len() >= self.hand_limit {
                break;
            }
            if self.draw_pile.is_empty() {
                if self.discard_pile.is_empty() {
                    break;
                }
                self.draw_pile.append(&mut self.discard_pile);
                shuffle_cards_lcg(&mut self.draw_pile, rng_state);
            }
            if let Some(mut card) = self.draw_pile.pop() {
                card.take_aim_charge = 0.0;
                self.hand.push(card);
            }
        }
    }

    pub fn draw_to_limit_lcg(&mut self, rng_state: &mut u64) {
        let needed = self.hand_limit.saturating_sub(self.hand.len());
        self.draw_lcg(needed, rng_state);
    }

    /// Tutors a copy of `card_id` from `draw_pile` (or reshuffles `discard_pile` if needed), excluding `exclude_uid`.
    pub fn draw_specific_card_lcg(
        &mut self,
        card_id: CardId,
        exclude_uid: Option<u64>,
        rng_state: &mut u64,
    ) -> bool {
        if self.hand_limit > 0 && self.hand.len() >= self.hand_limit {
            return false;
        }
        if let Some(pos) = self
            .draw_pile
            .iter()
            .rposition(|c| c.id == card_id && Some(c.uid) != exclude_uid)
        {
            let mut card = self.draw_pile.remove(pos);
            card.take_aim_charge = 0.0;
            self.hand.push(card);
            return true;
        }
        if self
            .discard_pile
            .iter()
            .any(|c| c.id == card_id && Some(c.uid) != exclude_uid)
        {
            let held_back: Vec<CardInstance> = if let Some(ex) = exclude_uid {
                let mut kept = Vec::new();
                self.discard_pile.retain(|c| {
                    if c.uid == ex {
                        kept.push(c.clone());
                        false
                    } else {
                        true
                    }
                });
                kept
            } else {
                Vec::new()
            };
            self.draw_pile.append(&mut self.discard_pile);
            for k in held_back {
                self.discard_pile.push(k);
            }
            shuffle_cards_lcg(&mut self.draw_pile, rng_state);
            if let Some(pos) = self
                .draw_pile
                .iter()
                .rposition(|c| c.id == card_id && Some(c.uid) != exclude_uid)
            {
                let mut card = self.draw_pile.remove(pos);
                card.take_aim_charge = 0.0;
                self.hand.push(card);
                return true;
            }
        }
        false
    }

    pub fn discard_hand(&mut self) {
        for card in &mut self.hand {
            card.take_aim_charge = 0.0;
        }
        self.discard_pile.append(&mut self.hand);
    }
}

/// Builds a Striker's behind-the-scenes personal move deck (`hand_limit = 0`, unlimited hand size).
pub fn build_striker_personal_deck(
    striker_id: StrikerId,
    slot: RoleSlot,
    custom_cards: Option<&[CardId]>,
    seed_state: &mut u64,
) -> DeckState {
    build_striker_personal_deck_with_upgrades(striker_id, slot, custom_cards, &[], seed_state)
}

/// Builds a Striker's personal move deck preserving upgraded (`+`) copy counts per `CardId`.
pub fn build_striker_personal_deck_with_upgrades(
    striker_id: StrikerId,
    slot: RoleSlot,
    custom_cards: Option<&[CardId]>,
    upgraded_copies: &[(CardId, usize)],
    seed_state: &mut u64,
) -> DeckState {
    let source: Vec<CardId> = match custom_cards {
        Some(c) if !c.is_empty() => c.to_vec(),
        _ => striker_template(striker_id).starter_cards,
    };
    let mut remaining_upgrades: Vec<(CardId, usize)> = upgraded_copies.to_vec();
    let mut cards = Vec::with_capacity(source.len());
    let mut uid = 1_u64 + (slot.index() as u64) * 1000;
    for card_id in source {
        let mut upgraded = false;
        if let Some((_, rem)) = remaining_upgrades.iter_mut().find(|(cid, _)| *cid == card_id) {
            if *rem > 0 {
                *rem -= 1;
                upgraded = true;
            }
        }
        cards.push(CardInstance::new_upgraded(
            uid,
            card_id,
            CardOwner::Striker(slot),
            upgraded,
        ));
        uid += 1;
    }
    shuffle_cards_lcg(&mut cards, seed_state);
    let mut deck = DeckState {
        draw_pile: cards,
        hand: Vec::new(),
        discard_pile: Vec::new(),
        exhaust_pile: Vec::new(),
        hand_limit: 0,
        next_uid: uid,
    };
    deck.draw_lcg(4, seed_state);
    deck
}

/// Builds a Coach tactics deck (`hand_limit = 3`) for between-points Coach Huddles.
pub fn build_coach_deck(manager_cards: &[CardId], rng: &mut ChaCha8Rng) -> DeckState {
    let source: Vec<CardId> = if manager_cards.is_empty() {
        vec![
            CardId::TacticalPress,
            CardId::SecondWind,
            CardId::CoachsOverdrive,
            CardId::ExploitOpening,
            CardId::DefensiveFormation,
            CardId::PowerPlay,
        ]
    } else {
        manager_cards.to_vec()
    };
    let mut cards = Vec::with_capacity(source.len());
    let mut uid = 1_u64;
    for card_id in source {
        cards.push(CardInstance::new(uid, card_id, CardOwner::Manager));
        uid += 1;
    }
    cards.shuffle(rng);
    let mut deck = DeckState {
        draw_pile: cards,
        hand: Vec::new(),
        discard_pile: Vec::new(),
        exhaust_pile: Vec::new(),
        hand_limit: 3,
        next_uid: uid,
    };
    deck.draw_to_limit(rng);
    deck
}

/// Builds the combined team deck from 3 drafted strikers + 6 Coach cards.
pub fn build_team_deck_with_overrides(
    lineup: [StrikerId; 3],
    custom_decks: &[Option<Vec<CardId>>; 3],
    rng: &mut ChaCha8Rng,
) -> DeckState {
    let mut cards = Vec::with_capacity(40);
    let mut uid = 1_u64;
    for (idx, striker_id) in lineup.iter().enumerate() {
        let slot = RoleSlot::ALL[idx];
        if let Some(custom) = &custom_decks[idx] {
            for &card_id in custom {
                cards.push(CardInstance::new(uid, card_id, CardOwner::Striker(slot)));
                uid += 1;
            }
        } else {
            let tpl = striker_template(*striker_id);
            for &card_id in &tpl.starter_cards {
                cards.push(CardInstance::new(uid, card_id, CardOwner::Striker(slot)));
                uid += 1;
            }
        }
    }
    let manager_cards = [
        CardId::TacticalPress,
        CardId::SecondWind,
        CardId::CoachsOverdrive,
        CardId::ExploitOpening,
        CardId::DefensiveFormation,
        CardId::PowerPlay,
    ];
    for card_id in manager_cards {
        cards.push(CardInstance::new(uid, card_id, CardOwner::Manager));
        uid += 1;
    }
    cards.shuffle(rng);
    DeckState {
        draw_pile: cards,
        hand: Vec::new(),
        discard_pile: Vec::new(),
        exhaust_pile: Vec::new(),
        hand_limit: 5,
        next_uid: uid,
    }
}

/// Builds the default team deck from 3 drafted strikers + 6 Coach cards.
pub fn build_team_deck(lineup: [StrikerId; 3], rng: &mut ChaCha8Rng) -> DeckState {
    build_team_deck_with_overrides(lineup, &[None, None, None], rng)
}
