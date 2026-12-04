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
        // === KAI (Burn Archetype + Showman Firepower & Berserker Moves — Magenta/Crimson Hellfire) ===
        CardId::KaiFireBarrage => choreo(
            [(6, 0), (3, 1), (6, 2), (3, 2)],
            0.52,
            RapidFlurry,
            vfx_spec(ElementsBeams, 11, 1, MuzzleShot, 1.02, false, false),
            None,
            2,
            14,
            8,
            kai_burn_pri,
            kai_burn_sec,
        ),
        CardId::KaiBlazingPace => choreo(
            [(6, 3), (8, 2), (8, 3), (2, 2)],
            0.50,
            ShadowGlide,
            vfx_spec(ElementsBeams, 14, 1, DashTrail, 1.08, false, true),
            Some(vfx_spec(ElementsBeams, 0, 2, GroundNova, 0.92, false, false)),
            2,
            14,
            11,
            kai_burn_pri,
            kai_burn_sec,
        ),
        CardId::KaiIgnitionZone => choreo(
            [(8, 0), (6, 3), (7, 3), (8, 0)],
            0.54,
            RallyCommand,
            vfx_spec(CeremonyTelegraphs, 9, 1, OverheadCrest, 1.04, false, false),
            Some(vfx_spec(ElementsBeams, 11, 1, MuzzleShot, 0.96, false, false)),
            2,
            14,
            9,
            kai_burn_pri,
            kai_burn_sec,
        ),
        CardId::KaiInfernus => choreo(
            [(7, 0), (7, 2), (7, 1), (3, 3)],
            0.64,
            RecoilShot,
            vfx_spec(Emblems, 4, 1, MuzzleShot, 1.28, false, false),
            Some(vfx_spec(ElementsBeams, 11, 1, DirectionalFront, 1.14, false, false)),
            2,
            14,
            8,
            kai_burn_pri,
            kai_burn_sec,
        ),
        // === KAI (Sniper Archetype — Solar Gold & Crimson-Violet Precision) ===
        CardId::KaiMarksmanBolt => choreo(
            [(6, 3), (3, 0), (6, 1), (3, 3)],
            0.50,
            RecoilShot,
            vfx_spec(ElementsBeams, 11, 1, MuzzleShot, 1.06, false, false),
            None,
            2,
            14,
            8,
            kai_sniper_pri,
            kai_sniper_sec,
        ),
        CardId::KaiFireWall => choreo(
            [(8, 0), (7, 2), (7, 3), (8, 1)],
            0.52,
            RallyCommand,
            vfx_spec(CeremonyTelegraphs, 9, 1, OverheadCrest, 1.04, false, false),
            Some(vfx_spec(ElementsBeams, 14, 1, DirectionalFront, 1.02, false, false)),
            2,
            14,
            11,
            kai_sniper_pri,
            kai_sniper_sec,
        ),
        CardId::KaiSprint => choreo(
            [(8, 2), (2, 0), (2, 1), (8, 3)],
            0.48,
            ShadowGlide,
            vfx_spec(ElementsBeams, 14, 1, DashTrail, 1.10, false, true),
            None,
            2,
            14,
            11,
            kai_sniper_pri,
            kai_sniper_sec,
        ),
        CardId::KaiSalvo => choreo(
            [(9, 2), (2, 3), (6, 2), (7, 1)],
            0.68,
            AerialDive,
            vfx_spec(Emblems, 4, 1, MuzzleShot, 1.26, false, false),
            Some(vfx_spec(ElementsBeams, 11, 1, DirectionalFront, 1.18, false, false)),
            2,
            14,
            8,
            kai_sniper_pri,
            kai_sniper_sec,
        ),
        // === KAI (Shot Caller Archetype — Royal Violet & Electric Cyan Spotlight Commands) ===
        CardId::KaiCalledShot => choreo(
            [(8, 0), (3, 1), (6, 1), (8, 2)],
            0.48,
            RecoilShot,
            vfx_spec(ElementsBeams, 11, 1, MuzzleShot, 1.08, false, false),
            Some(vfx_spec(CeremonyTelegraphs, 9, 1, OverheadCrest, 0.92, false, false)),
            2,
            14,
            8,
            kai_caller_pri,
            kai_caller_sec,
        ),
        CardId::KaiPickUpThePace => choreo(
            [(8, 1), (2, 1), (8, 3), (2, 0)],
            0.48,
            RallyCommand,
            vfx_spec(CeremonyTelegraphs, 9, 1, OverheadCrest, 1.08, false, false),
            Some(vfx_spec(ElementsBeams, 14, 1, DashTrail, 1.00, false, true)),
            2,
            14,
            11,
            kai_caller_pri,
            kai_caller_sec,
        ),
        CardId::KaiGetOff => choreo(
            [(9, 3), (7, 0), (7, 3), (9, 0)],
            0.54,
            SpinCyclone,
            vfx_spec(ElementsBeams, 2, 2, GroundNova, 1.16, false, false),
            Some(vfx_spec(SlashesImpacts, 14, 1, GroundNova, 1.02, false, false)),
            2,
            14,
            9,
            kai_caller_pri,
            kai_caller_sec,
        ),
        CardId::KaiKingsPlan => choreo(
            [(8, 0), (9, 3), (8, 1), (8, 0)],
            0.56,
            CapeTwirl,
            vfx_spec(Emblems, 11, 1, OverheadCrest, 1.24, false, false),
            Some(vfx_spec(CeremonyTelegraphs, 9, 1, GroundNova, 1.10, false, false)),
            2,
            14,
            11,
            gold,
            kai_caller_pri,
        ),
        _ => return None,
    })
}

pub fn telegraph_style(card_id: CardId) -> Option<TelegraphStyle> {
    match card_id {
        CardId::KaiFireBarrage
        | CardId::KaiBlazingPace
        | CardId::KaiIgnitionZone
        | CardId::KaiInfernus
        | CardId::KaiFireWall => Some(TelegraphStyle::Flame),
        CardId::KaiMarksmanBolt | CardId::KaiSalvo => Some(TelegraphStyle::Sniper),
        CardId::KaiSprint => Some(TelegraphStyle::TempoWind),
        CardId::KaiCalledShot
        | CardId::KaiPickUpThePace
        | CardId::KaiGetOff
        | CardId::KaiKingsPlan => Some(TelegraphStyle::CommandAura),
        _ => None,
    }
}
