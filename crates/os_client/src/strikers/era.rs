use super::super::vfx::{MoveChoreography, TelegraphStyle};
use os_core::CardId;

pub fn move_choreography(card_id: CardId) -> Option<MoveChoreography> {
    use super::super::theme::{ACCENT_GOLD, PAPER_BG};
    use super::super::vfx::{
        choreo, striker_visual_identity, vfx_spec, BodyMotion::*, CeremonyPlacement::*,
        VfxAtlasKind::*,
    };
    use bevy::prelude::*;
    use os_core::{CardId, StrikerId};

    #[allow(unused_variables)]
    let jul = striker_visual_identity(StrikerId::Juliette);
    #[allow(unused_variables)]
    let dub = striker_visual_identity(StrikerId::Dubu);
    #[allow(unused_variables)]
    let kai = striker_visual_identity(StrikerId::Kai);
    #[allow(unused_variables)]
    let est = striker_visual_identity(StrikerId::Estelle);
    #[allow(unused_variables)]
    let era = striker_visual_identity(StrikerId::Era);
    #[allow(unused_variables)]
    let xid = striker_visual_identity(StrikerId::X);
    #[allow(unused_variables)]
    let gold = ACCENT_GOLD;
    #[allow(unused_variables)]
    let prism = PAPER_BG;
    #[allow(unused_variables)]
    let sky = Color::srgb(0.28, 0.78, 1.0);
    #[allow(unused_variables)]
    let emerald = Color::srgb(0.22, 0.86, 0.56);

    #[allow(unused_variables)]
    let fire_pri = Color::srgb(1.0, 0.36, 0.14);
    #[allow(unused_variables)]
    let fire_sec = Color::srgb(1.0, 0.82, 0.24);
    #[allow(unused_variables)]
    let tempo_pri = Color::srgb(0.20, 0.88, 1.0);
    #[allow(unused_variables)]
    let tempo_sec = Color::srgb(1.0, 0.84, 0.28);
    #[allow(unused_variables)]
    let judo_pri = Color::srgb(0.18, 0.86, 0.72);
    #[allow(unused_variables)]
    let judo_sec = Color::srgb(0.96, 0.56, 0.28);
    #[allow(unused_variables)]
    let kai_burn_pri = Color::srgb(1.0, 0.20, 0.68);
    #[allow(unused_variables)]
    let kai_burn_sec = Color::srgb(1.0, 0.68, 0.24);
    #[allow(unused_variables)]
    let kai_sniper_pri = Color::srgb(1.0, 0.86, 0.30);
    #[allow(unused_variables)]
    let kai_sniper_sec = Color::srgb(0.95, 0.24, 0.48);
    #[allow(unused_variables)]
    let kai_caller_pri = Color::srgb(0.58, 0.34, 1.0);
    #[allow(unused_variables)]
    let kai_caller_sec = Color::srgb(0.28, 0.94, 0.92);

    Some(match card_id {
        // === ERA (16 Coven Amethyst & Monarch Moves) ===
        CardId::BewitchingBeam => choreo(
            [(8, 2), (8, 3), (8, 3), (9, 0)],
            0.58,
            SniperBrace,
            vfx_spec(ElementsBeams, 8, 1, MuzzleShot, 1.08, false, false),
            None,
            8,
            14,
            8,
            era.primary,
            era.secondary,
        ),
        CardId::FlutterFly => choreo(
            [(6, 1), (7, 0), (8, 0), (6, 3)],
            0.52,
            CapeTwirl,
            vfx_spec(Emblems, 7, 1, OverheadCrest, 1.04, false, false),
            None,
            8,
            15,
            11,
            era.primary,
            era.accent,
        ),
        CardId::MagicMaelstrom => choreo(
            [(9, 3), (7, 3), (9, 3), (8, 1)],
            0.66,
            SpinCyclone,
            vfx_spec(ElementsBeams, 9, 1, GroundNova, 1.28, false, false),
            Some(vfx_spec(SlashesImpacts, 8, 4, GroundNova, 1.10, true, false)),
            6,
            14,
            9,
            era.primary,
            era.secondary,
        ),
        CardId::EraPixieDust => choreo(
            [(6, 0), (7, 0), (6, 0), (6, 2)],
            0.48,
            RallyCommand,
            vfx_spec(ElementsBeams, 6, 2, OverheadCrest, 1.00, true, false),
            None,
            8,
            15,
            11,
            era.primary,
            era.accent,
        ),
        CardId::EraGiantGrowth => choreo(
            [(8, 2), (6, 2), (6, 3), (8, 2)],
            0.56,
            UppercutRise,
            vfx_spec(ElementsBeams, 8, 1, GroundNova, 1.10, false, false),
            None,
            8,
            14,
            11,
            era.primary,
            era.accent,
        ),
        CardId::EraCovenLink => choreo(
            [(6, 0), (8, 2), (9, 0), (8, 0)],
            0.52,
            HexChannel,
            vfx_spec(Emblems, 7, 1, GroundNova, 1.10, false, false),
            None,
            8,
            14,
            11,
            era.primary,
            era.accent,
        ),
        CardId::EraAscension => choreo(
            [(6, 3), (6, 2), (6, 3), (6, 1)],
            0.58,
            UppercutRise,
            vfx_spec(Emblems, 7, 1, GroundNova, 1.22, false, false),
            Some(vfx_spec(ElementsBeams, 8, 1, OverheadCrest, 1.04, false, false)),
            8,
            15,
            11,
            era.primary,
            gold,
        ),
        CardId::EraFlutterBolts => choreo(
            [(7, 0), (8, 1), (7, 0), (8, 1)],
            0.50,
            RapidFlurry,
            vfx_spec(Emblems, 7, 1, MuzzleShot, 1.04, false, false),
            None,
            8,
            14,
            10,
            era.primary,
            era.secondary,
        ),
        CardId::EraSilkCocoon => choreo(
            [(7, 1), (8, 2), (7, 1), (6, 3)],
            0.52,
            GuardBrace,
            vfx_spec(SlashesImpacts, 14, 1, OverheadCrest, 1.02, true, false),
            None,
            8,
            15,
            11,
            era.secondary,
            era.accent,
        ),
        CardId::EraPollenMend => choreo(
            [(6, 0), (7, 2), (8, 0), (7, 2)],
            0.54,
            CapeTwirl,
            vfx_spec(ElementsBeams, 6, 2, OverheadCrest, 1.02, true, false),
            None,
            8,
            15,
            10,
            era.secondary,
            era.accent,
        ),
        CardId::EraSwarmCloud => choreo(
            [(8, 1), (7, 3), (8, 1), (9, 1)],
            0.58,
            SpinCyclone,
            vfx_spec(ElementsBeams, 9, 1, GroundNova, 1.14, false, false),
            None,
            6,
            14,
            9,
            era.primary,
            era.secondary,
        ),
        CardId::EraMonarchStorm => choreo(
            [(8, 0), (8, 1), (7, 3), (9, 3)],
            0.62,
            SpinCyclone,
            vfx_spec(ElementsBeams, 9, 1, GroundNova, 1.24, false, false),
            Some(vfx_spec(Emblems, 7, 1, GroundNova, 1.06, false, false)),
            6,
            14,
            9,
            era.primary,
            era.secondary,
        ),
        CardId::EraShrinkHex => choreo(
            [(8, 2), (9, 0), (8, 3), (9, 0)],
            0.52,
            HexChannel,
            vfx_spec(ElementsBeams, 8, 1, MuzzleShot, 1.04, false, false),
            None,
            8,
            14,
            11,
            era.secondary,
            era.primary,
        ),
        CardId::EraWickedCurse => choreo(
            [(9, 0), (9, 1), (8, 3), (9, 0)],
            0.54,
            HexChannel,
            vfx_spec(Emblems, 7, 1, DirectionalFront, 1.04, false, false),
            None,
            8,
            14,
            11,
            era.secondary,
            era.primary,
        ),
        CardId::EraSoulDrain => choreo(
            [(9, 2), (8, 3), (9, 1), (8, 2)],
            0.54,
            ShadowGlide,
            vfx_spec(SlashesImpacts, 0, 4, DirectionalFront, 1.08, true, true),
            None,
            8,
            14,
            8,
            era.primary,
            era.secondary,
        ),
        CardId::EraAbyssalVortex => choreo(
            [(7, 1), (9, 3), (7, 3), (9, 1)],
            0.64,
            SpinCyclone,
            vfx_spec(ElementsBeams, 9, 1, GroundNova, 1.22, false, false),
            None,
            6,
            14,
            9,
            era.primary,
            era.secondary,
        ),

        _ => return None,
    })
}

pub fn telegraph_style(card_id: CardId) -> Option<TelegraphStyle> {
    match card_id {
        CardId::BewitchingBeam | CardId::FlutterFly | CardId::MagicMaelstrom | CardId::EraCovenLink | CardId::EraFlutterBolts | CardId::EraSwarmCloud | CardId::EraMonarchStorm | CardId::EraShrinkHex | CardId::EraWickedCurse | CardId::EraSoulDrain | CardId::EraAbyssalVortex => Some(TelegraphStyle::ArcaneHex),
        CardId::EraPixieDust | CardId::EraGiantGrowth | CardId::EraAscension | CardId::EraSilkCocoon | CardId::EraPollenMend => Some(TelegraphStyle::CommandAura),
        _ => None,
    }
}
