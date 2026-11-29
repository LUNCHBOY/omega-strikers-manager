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
        // === ESTELLE (Sniper, Ice Queen, Reign Archer + Legacy Moves) ===
        CardId::EstelleMarkingShot => choreo(
            [(6, 0), (6, 3), (6, 2), (9, 2)],
            0.50,
            SniperBrace,
            vfx_spec(ElementsBeams, 4, 2, MuzzleShot, 1.06, false, true),
            None,
            4,
            13,
            8,
            prism,
            est.primary,
        ),
        CardId::EstelleKnockbackBolts => choreo(
            [(6, 1), (7, 0), (6, 2), (9, 0)],
            0.52,
            RecoilShot,
            vfx_spec(ElementsBeams, 5, 2, MuzzleShot, 1.04, false, true),
            None,
            4,
            13,
            8,
            est.primary,
            prism,
        ),
        CardId::EstelleStunBolts => choreo(
            [(7, 2), (8, 1), (7, 3), (9, 1)],
            0.54,
            RecoilShot,
            vfx_spec(Emblems, 6, 1, MuzzleShot, 1.12, false, true),
            None,
            4,
            15,
            9,
            Color::srgb(0.95, 0.78, 0.25),
            est.primary,
        ),
        CardId::EstelleTrueShot => choreo(
            [(8, 0), (9, 3), (9, 1), (6, 2)],
            0.62,
            SniperBrace,
            vfx_spec(ElementsBeams, 4, 2, MuzzleShot, 1.28, false, true),
            Some(vfx_spec(Emblems, 5, 1, GroundNova, 1.15, false, false)),
            4,
            15,
            11,
            prism,
            Color::srgb(1.0, 0.85, 0.35),
        ),
        CardId::EstelleChargedShot => choreo(
            [(6, 0), (6, 2), (6, 1), (9, 3)],
            0.56,
            SniperBrace,
            vfx_spec(ElementsBeams, 4, 2, MuzzleShot, 1.12, false, true),
            None,
            4,
            13,
            8,
            est.primary,
            prism,
        ),
        CardId::EstelleWarpShot => choreo(
            [(9, 3), (8, 0), (9, 2), (8, 1)],
            0.54,
            CapeTwirl,
            vfx_spec(ElementsBeams, 4, 2, MuzzleShot, 1.12, false, true),
            Some(vfx_spec(Emblems, 6, 1, OverheadCrest, 1.04, false, false)),
            4,
            13,
            9,
            est.primary,
            prism,
        ),
        CardId::EstelleReflectionPrism => choreo(
            [(7, 0), (8, 2), (6, 3), (9, 1)],
            0.52,
            CapeTwirl,
            vfx_spec(Emblems, 5, 1, GroundNova, 1.10, false, false),
            None,
            4,
            15,
            8,
            est.primary,
            prism,
        ),
        CardId::EstelleMine => choreo(
            [(7, 2), (8, 1), (9, 0), (8, 3)],
            0.50,
            AerialDive,
            vfx_spec(CeremonyTelegraphs, 2, 2, GroundNova, 1.06, false, false),
            None,
            4,
            13,
            10,
            est.secondary,
            est.primary,
        ),
        CardId::EstelleFrigidBeam => choreo(
            [(6, 0), (7, 1), (7, 2), (8, 3)],
            0.54,
            SniperBrace,
            vfx_spec(ElementsBeams, 5, 2, DirectionalFront, 1.10, false, false),
            None,
            4,
            13,
            9,
            est.primary,
            est.secondary,
        ),
        CardId::EstelleIceWarp => choreo(
            [(8, 3), (7, 1), (7, 2), (7, 0)],
            0.52,
            CapeTwirl,
            vfx_spec(ElementsBeams, 4, 2, GroundNova, 1.14, false, false),
            None,
            4,
            13,
            9,
            est.primary,
            est.secondary,
        ),
        CardId::EstelleFrostLance => choreo(
            [(6, 1), (7, 3), (6, 2), (8, 0)],
            0.50,
            HeavyLunge,
            vfx_spec(SlashesImpacts, 12, 2, DirectionalFront, 1.12, true, false),
            None,
            4,
            13,
            8,
            est.primary,
            est.secondary,
        ),
        CardId::EstelleFanOfIce => choreo(
            [(7, 1), (8, 3), (7, 0), (9, 0)],
            0.60,
            RecoilShot,
            vfx_spec(ElementsBeams, 4, 2, MuzzleShot, 1.16, false, true),
            Some(vfx_spec(Emblems, 6, 1, GroundNova, 1.04, false, false)),
            4,
            13,
            10,
            est.primary,
            est.secondary,
        ),
        CardId::PiercingShot => choreo(
            [(6, 0), (6, 2), (6, 1), (9, 3)],
            0.56,
            SniperBrace,
            vfx_spec(ElementsBeams, 4, 2, MuzzleShot, 1.12, false, true),
            None,
            4,
            13,
            8,
            est.primary,
            prism,
        ),
        CardId::RoseWarp => choreo(
            [(9, 3), (8, 0), (9, 2), (8, 1)],
            0.52,
            CapeTwirl,
            vfx_spec(Emblems, 6, 1, OverheadCrest, 1.08, false, false),
            None,
            4,
            13,
            9,
            est.secondary,
            est.primary,
        ),
        CardId::CrystalThorns => choreo(
            [(7, 1), (8, 3), (7, 0), (9, 0)],
            0.62,
            RecoilShot,
            vfx_spec(ElementsBeams, 4, 2, GroundNova, 1.18, false, false),
            Some(vfx_spec(Emblems, 6, 1, GroundNova, 1.04, false, false)),
            4,
            13,
            10,
            est.primary,
            est.secondary,
        ),
        CardId::EstelleLongshot => choreo(
            [(9, 3), (6, 2), (6, 3), (6, 2)],
            0.58,
            SniperBrace,
            vfx_spec(ElementsBeams, 4, 2, MuzzleShot, 1.14, false, true),
            None,
            4,
            13,
            8,
            est.primary,
            prism,
        ),
        CardId::EstellePinningShard => choreo(
            [(6, 0), (6, 1), (7, 3), (8, 1)],
            0.50,
            HeavyLunge,
            vfx_spec(ElementsBeams, 5, 2, MuzzleShot, 1.04, false, true),
            None,
            4,
            13,
            8,
            est.primary,
            prism,
        ),
        CardId::EstelleOverwatch => choreo(
            [(9, 3), (8, 3), (6, 2), (6, 0)],
            0.54,
            RallyCommand,
            vfx_spec(ElementsBeams, 6, 2, OverheadCrest, 1.08, false, false),
            None,
            4,
            13,
            11,
            est.primary,
            gold,
        ),
        CardId::EstelleHorizonLance => choreo(
            [(7, 3), (6, 2), (7, 3), (6, 1)],
            0.58,
            HeavyLunge,
            vfx_spec(Emblems, 5, 1, MuzzleShot, 1.24, false, false),
            Some(vfx_spec(ElementsBeams, 4, 2, DirectionalFront, 1.10, false, true)),
            4,
            13,
            8,
            est.primary,
            prism,
        ),
        CardId::EstelleFrostNeedles => choreo(
            [(7, 1), (9, 0), (7, 0), (9, 1)],
            0.50,
            RapidFlurry,
            vfx_spec(ElementsBeams, 4, 2, MuzzleShot, 1.06, false, true),
            None,
            4,
            13,
            10,
            est.primary,
            est.secondary,
        ),
        CardId::EstelleGlacialSnap => choreo(
            [(6, 0), (7, 1), (7, 2), (8, 3)],
            0.52,
            CapeTwirl,
            vfx_spec(ElementsBeams, 5, 2, DirectionalFront, 1.08, false, false),
            None,
            4,
            13,
            9,
            est.primary,
            est.secondary,
        ),
        CardId::EstelleFlashFreeze => choreo(
            [(8, 3), (7, 1), (7, 2), (7, 0)],
            0.54,
            UppercutRise,
            vfx_spec(ElementsBeams, 4, 2, GroundNova, 1.16, false, false),
            Some(vfx_spec(ElementsBeams, 6, 2, OverheadCrest, 1.02, false, false)),
            4,
            13,
            9,
            est.primary,
            est.secondary,
        ),
        CardId::EstelleShatterLance => choreo(
            [(6, 2), (6, 3), (7, 3), (9, 3)],
            0.58,
            SniperBrace,
            vfx_spec(CeremonyTelegraphs, 2, 2, DirectionalFront, 1.20, false, false),
            Some(vfx_spec(ElementsBeams, 4, 2, MuzzleShot, 1.08, false, true)),
            4,
            13,
            8,
            est.primary,
            est.secondary,
        ),
        CardId::EstelleCurveShot => choreo(
            [(8, 1), (8, 2), (7, 2), (6, 1)],
            0.52,
            CapeTwirl,
            vfx_spec(ElementsBeams, 6, 2, MuzzleShot, 1.06, false, false),
            None,
            4,
            13,
            10,
            est.primary,
            prism,
        ),
        CardId::EstelleHyperAccel => choreo(
            [(9, 3), (9, 2), (8, 0), (9, 2)],
            0.48,
            ShadowGlide,
            vfx_spec(ElementsBeams, 6, 2, DashTrail, 1.04, false, false),
            None,
            4,
            15,
            8,
            est.secondary,
            est.primary,
        ),
        CardId::EstellePrismWarp => choreo(
            [(8, 0), (9, 2), (8, 2), (9, 0)],
            0.50,
            CapeTwirl,
            vfx_spec(Emblems, 5, 1, OverheadCrest, 1.14, false, false),
            Some(vfx_spec(ElementsBeams, 6, 2, DashTrail, 1.02, false, false)),
            4,
            15,
            9,
            est.secondary,
            est.primary,
        ),
        CardId::EstelleStarlightDrive => choreo(
            [(9, 2), (6, 3), (8, 3), (7, 3)],
            0.58,
            AerialDive,
            vfx_spec(Emblems, 5, 1, DirectionalFront, 1.24, false, false),
            Some(vfx_spec(SlashesImpacts, 12, 2, MuzzleShot, 1.06, true, false)),
            4,
            15,
            8,
            est.primary,
            gold,
        ),

        _ => return None,
    })
}

pub fn telegraph_style(card_id: CardId) -> Option<TelegraphStyle> {
    match card_id {
        CardId::EstelleMarkingShot | CardId::EstelleKnockbackBolts | CardId::EstelleStunBolts | CardId::EstelleTrueShot | CardId::EstelleChargedShot | CardId::EstelleWarpShot | CardId::EstelleReflectionPrism | CardId::EstelleMine | CardId::PiercingShot | CardId::EstelleLongshot | CardId::EstellePinningShard | CardId::EstelleHorizonLance | CardId::EstelleCurveShot | CardId::EstellePrismWarp | CardId::EstelleStarlightDrive => Some(TelegraphStyle::Sniper),
        CardId::EstelleFrigidBeam | CardId::EstelleIceWarp | CardId::EstelleFrostLance | CardId::EstelleFanOfIce | CardId::RoseWarp | CardId::CrystalThorns | CardId::EstelleOverwatch | CardId::EstelleFrostNeedles | CardId::EstelleGlacialSnap | CardId::EstelleFlashFreeze | CardId::EstelleShatterLance | CardId::EstelleHyperAccel => Some(TelegraphStyle::Frost),
        _ => None,
    }
}
