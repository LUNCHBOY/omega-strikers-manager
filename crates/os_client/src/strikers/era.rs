use super::super::vfx::{MoveChoreography, TelegraphStyle};
use os_core::CardId;

pub fn move_choreography(card_id: CardId) -> Option<MoveChoreography> {
    use super::super::theme::ACCENT_GOLD;
    use super::super::vfx::{
        choreo, striker_visual_identity, vfx_spec, BodyMotion::*, CeremonyPlacement::*,
        VfxAtlasKind::*,
    };
    use os_core::StrikerId;

    let era = striker_visual_identity(StrikerId::Era);
    let gold = ACCENT_GOLD;

    Some(match card_id {
        // === DARK MAGICKS (4 Curse Hex Moves) ===
        CardId::BewitchingBeam => choreo(
            [(8, 2), (8, 3), (8, 3), (9, 0)],
            0.54,
            SniperBrace,
            vfx_spec(ElementsBeams, 8, 1, MuzzleShot, 1.06, false, false),
            None,
            8,
            14,
            8,
            era.primary,
            era.secondary,
        ),
        CardId::EraBewitchingPulse => choreo(
            [(6, 2), (7, 3), (9, 2), (8, 0)],
            0.56,
            HexChannel,
            vfx_spec(Emblems, 7, 1, GroundNova, 1.14, false, false),
            Some(vfx_spec(SlashesImpacts, 0, 4, GroundNova, 1.04, true, false)),
            8,
            14,
            11,
            era.secondary,
            era.primary,
        ),
        CardId::EraDarkPotents => choreo(
            [(6, 0), (8, 2), (9, 0), (8, 0)],
            0.60,
            HexChannel,
            vfx_spec(Emblems, 7, 1, OverheadCrest, 1.12, false, false),
            Some(vfx_spec(ElementsBeams, 8, 1, GroundNova, 1.06, false, false)),
            8,
            14,
            11,
            era.primary,
            era.secondary,
        ),
        CardId::EraEvilVortex => choreo(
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
        // === TREASURED ALLY (4 Empower Moves) ===
        CardId::EraEnchantingBeam => choreo(
            [(8, 2), (9, 0), (8, 3), (9, 0)],
            0.54,
            SniperBrace,
            vfx_spec(ElementsBeams, 6, 2, MuzzleShot, 1.06, false, false),
            None,
            8,
            15,
            10,
            era.accent,
            gold,
        ),
        CardId::EraEnchantingPulse => choreo(
            [(6, 1), (7, 0), (8, 0), (6, 3)],
            0.56,
            CapeTwirl,
            vfx_spec(Emblems, 7, 1, GroundNova, 1.14, false, false),
            None,
            8,
            15,
            11,
            era.accent,
            era.primary,
        ),
        CardId::EraBrightPotents => choreo(
            [(6, 3), (6, 2), (6, 3), (6, 1)],
            0.60,
            RallyCommand,
            vfx_spec(Emblems, 7, 1, OverheadCrest, 1.16, false, false),
            Some(vfx_spec(ElementsBeams, 8, 1, OverheadCrest, 1.04, false, false)),
            8,
            15,
            11,
            gold,
            era.accent,
        ),
        CardId::EraSacredVortex => choreo(
            [(7, 1), (9, 3), (7, 3), (9, 1)],
            0.66,
            SpinCyclone,
            vfx_spec(ElementsBeams, 9, 1, GroundNova, 1.26, false, false),
            Some(vfx_spec(Emblems, 7, 1, GroundNova, 1.10, false, false)),
            6,
            15,
            9,
            era.accent,
            gold,
        ),
        // === BUTTERFLY MASTER (4 Swarm Moves) ===
        CardId::EraButterfly => choreo(
            [(7, 0), (8, 1), (7, 0), (8, 1)],
            0.48,
            CapeTwirl,
            vfx_spec(Emblems, 7, 1, GroundNova, 1.04, false, false),
            None,
            8,
            14,
            10,
            era.primary,
            era.accent,
        ),
        CardId::EraSwarmRelease => choreo(
            [(6, 0), (7, 2), (8, 1), (9, 1)],
            0.56,
            RapidFlurry,
            vfx_spec(Emblems, 7, 1, GroundNova, 1.18, false, false),
            None,
            8,
            14,
            10,
            era.secondary,
            era.primary,
        ),
        CardId::EraSwarmFlight => choreo(
            [(7, 1), (7, 2), (9, 3), (7, 1)],
            0.58,
            UppercutRise,
            vfx_spec(ElementsBeams, 8, 1, OverheadCrest, 1.12, false, false),
            None,
            8,
            14,
            11,
            era.accent,
            era.secondary,
        ),
        CardId::EraSwarmDestruction => choreo(
            [(8, 0), (8, 1), (7, 3), (9, 3)],
            0.66,
            SpinCyclone,
            vfx_spec(ElementsBeams, 9, 1, GroundNova, 1.30, false, false),
            Some(vfx_spec(Emblems, 7, 1, GroundNova, 1.12, false, false)),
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
        CardId::BewitchingBeam
        | CardId::EraBewitchingPulse
        | CardId::EraDarkPotents
        | CardId::EraEvilVortex
        | CardId::EraButterfly
        | CardId::EraSwarmRelease
        | CardId::EraSwarmFlight
        | CardId::EraSwarmDestruction => Some(TelegraphStyle::ArcaneHex),
        CardId::EraEnchantingBeam
        | CardId::EraEnchantingPulse
        | CardId::EraBrightPotents
        | CardId::EraSacredVortex => Some(TelegraphStyle::CommandAura),
        _ => None,
    }
}
