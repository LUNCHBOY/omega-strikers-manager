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
        // === X (16 Champion Brawler & Wrecking-Ball Moves) ===
        CardId::BellRinger => choreo(
            [(6, 2), (6, 3), (6, 3), (6, 0)],
            0.60,
            HeavyLunge,
            vfx_spec(Emblems, 9, 1, DirectionalFront, 1.14, false, false),
            None,
            10,
            12,
            9,
            xid.primary,
            xid.secondary,
        ),
        CardId::BullRush => choreo(
            [(7, 2), (8, 0), (8, 1), (8, 3)],
            0.60,
            BellyCharge,
            vfx_spec(Emblems, 9, 1, DirectionalFront, 1.12, false, false),
            None,
            10,
            12,
            8,
            xid.primary,
            xid.secondary,
        ),
        CardId::XMaximus => choreo(
            [(9, 3), (7, 3), (6, 2), (7, 3)],
            0.68,
            RallyCommand,
            vfx_spec(Emblems, 8, 1, GroundNova, 1.24, false, false),
            Some(vfx_spec(SlashesImpacts, 14, 1, GroundNova, 1.10, true, false)),
            10,
            12,
            9,
            xid.primary,
            xid.secondary,
        ),
        CardId::XBloodlustChop => choreo(
            [(6, 0), (6, 2), (7, 1), (6, 3)],
            0.54,
            HeavyLunge,
            vfx_spec(Emblems, 8, 1, DirectionalFront, 1.08, false, false),
            None,
            10,
            12,
            8,
            xid.primary,
            xid.secondary,
        ),
        CardId::XSiphonSlam => choreo(
            [(8, 0), (8, 2), (8, 3), (7, 0)],
            0.60,
            AerialDive,
            vfx_spec(ElementsBeams, 2, 2, GroundNova, 1.18, false, false),
            Some(vfx_spec(Emblems, 10, 1, GroundNova, 1.00, false, false)),
            10,
            12,
            9,
            xid.primary,
            xid.secondary,
        ),
        CardId::XRecklessRush => choreo(
            [(7, 0), (7, 2), (9, 2), (7, 1)],
            0.52,
            BellyCharge,
            vfx_spec(SlashesImpacts, 0, 4, DashTrail, 1.08, true, true),
            None,
            10,
            12,
            8,
            xid.primary,
            xid.secondary,
        ),
        CardId::XUndyingRage => choreo(
            [(6, 0), (7, 3), (9, 3), (7, 3)],
            0.58,
            GuardBrace,
            vfx_spec(Emblems, 8, 1, DirectionalFront, 1.20, false, false),
            Some(vfx_spec(SlashesImpacts, 14, 1, GroundNova, 1.08, true, false)),
            10,
            12,
            9,
            xid.primary,
            xid.secondary,
        ),
        CardId::XTrophyCheck => choreo(
            [(7, 0), (7, 1), (6, 3), (9, 3)],
            0.54,
            HeavyLunge,
            vfx_spec(Emblems, 10, 1, DirectionalFront, 1.08, false, false),
            None,
            10,
            12,
            8,
            xid.primary,
            xid.secondary,
        ),
        CardId::XCrowdFlex => choreo(
            [(9, 0), (7, 3), (9, 3), (7, 3)],
            0.56,
            RallyCommand,
            vfx_spec(Emblems, 11, 1, OverheadCrest, 1.04, true, false),
            None,
            10,
            12,
            9,
            xid.secondary,
            xid.primary,
        ),
        CardId::XExecutionLariat => choreo(
            [(6, 0), (6, 1), (6, 3), (6, 1)],
            0.58,
            SpinCyclone,
            vfx_spec(SlashesImpacts, 8, 4, DirectionalFront, 1.12, true, false),
            None,
            10,
            12,
            10,
            xid.primary,
            xid.secondary,
        ),
        CardId::XApexSlayer => choreo(
            [(6, 2), (8, 2), (6, 3), (8, 3)],
            0.62,
            UppercutRise,
            vfx_spec(Emblems, 9, 1, DirectionalFront, 1.24, false, false),
            Some(vfx_spec(ElementsBeams, 2, 2, GroundNova, 1.08, false, false)),
            10,
            12,
            9,
            xid.primary,
            xid.secondary,
        ),
        CardId::XCallOut => choreo(
            [(9, 3), (9, 0), (9, 0), (7, 0)],
            0.50,
            RallyCommand,
            vfx_spec(CeremonyTelegraphs, 11, 1, OverheadCrest, 1.00, true, false),
            None,
            10,
            14,
            11,
            xid.primary,
            xid.secondary,
        ),
        CardId::XGrudgeHook => choreo(
            [(7, 0), (9, 1), (9, 1), (6, 0)],
            0.54,
            ChainWhip,
            vfx_spec(Emblems, 8, 1, MuzzleShot, 1.08, false, false),
            None,
            10,
            14,
            8,
            xid.primary,
            xid.secondary,
        ),
        CardId::XRelentlessPursuit => choreo(
            [(9, 2), (7, 2), (9, 2), (7, 1)],
            0.52,
            BellyCharge,
            vfx_spec(SlashesImpacts, 4, 4, DashTrail, 1.12, true, true),
            None,
            10,
            12,
            8,
            xid.primary,
            xid.secondary,
        ),
        CardId::XVendettaDriver => choreo(
            [(8, 0), (8, 1), (8, 2), (8, 3)],
            0.64,
            AerialDive,
            vfx_spec(ElementsBeams, 2, 2, GroundNova, 1.26, false, false),
            Some(vfx_spec(Emblems, 8, 1, GroundNova, 1.08, false, false)),
            10,
            12,
            9,
            xid.primary,
            xid.secondary,
        ),

        _ => return None,
    })
}

pub fn telegraph_style(card_id: CardId) -> Option<TelegraphStyle> {
    match card_id {
        CardId::BellRinger | CardId::BullRush | CardId::XMaximus | CardId::XBloodlustChop | CardId::XSiphonSlam | CardId::XRecklessRush | CardId::XUndyingRage | CardId::XTrophyCheck | CardId::XExecutionLariat | CardId::XApexSlayer | CardId::XGrudgeHook | CardId::XRelentlessPursuit | CardId::XVendettaDriver => Some(TelegraphStyle::HeavyBrawl),
        CardId::XCrowdFlex => Some(TelegraphStyle::CommandAura),
        CardId::XCallOut => Some(TelegraphStyle::ArcaneHex),
        _ => None,
    }
}
