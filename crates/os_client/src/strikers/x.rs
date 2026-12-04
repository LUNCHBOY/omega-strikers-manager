use super::super::vfx::{MoveChoreography, TelegraphStyle};
use os_core::CardId;

pub fn move_choreography(card_id: CardId) -> Option<MoveChoreography> {
    use super::super::vfx::{
        choreo, striker_visual_identity, vfx_spec, BodyMotion::*, CeremonyPlacement::*,
        VfxAtlasKind::*,
    };
    use bevy::prelude::*;
    use os_core::StrikerId;

    let xid = striker_visual_identity(StrikerId::X);
    let iron_pri = Color::srgb(0.28, 0.82, 0.98);
    let iron_sec = Color::srgb(1.0, 0.84, 0.30);
    let slayer_pri = Color::srgb(0.96, 0.22, 0.62);
    let slayer_sec = Color::srgb(1.0, 0.78, 0.24);

    Some(match card_id {
        // === Berserker (Blood Rage: crimson / ember) ===
        CardId::XFuriousPunch => choreo(
            [(6, 0), (6, 2), (7, 1), (6, 3)],
            0.52,
            HeavyLunge,
            vfx_spec(Emblems, 8, 1, DirectionalFront, 1.08, false, false),
            None,
            10,
            12,
            8,
            xid.primary,
            xid.secondary,
        ),
        CardId::BellRinger => choreo(
            [(6, 2), (6, 3), (7, 1), (6, 0)],
            0.60,
            SpinCyclone,
            vfx_spec(Emblems, 9, 1, GroundNova, 1.18, false, false),
            None,
            10,
            12,
            9,
            xid.primary,
            xid.secondary,
        ),
        CardId::XBullLunge => choreo(
            [(7, 2), (8, 0), (8, 1), (8, 3)],
            0.56,
            BellyCharge,
            vfx_spec(SlashesImpacts, 0, 4, DashTrail, 1.12, true, true),
            None,
            10,
            12,
            8,
            xid.primary,
            xid.secondary,
        ),
        CardId::XBloodGod => choreo(
            [(9, 3), (7, 3), (6, 2), (9, 0)],
            0.66,
            RallyCommand,
            vfx_spec(Emblems, 8, 1, GroundNova, 1.26, false, false),
            Some(vfx_spec(SlashesImpacts, 14, 1, OverheadCrest, 1.12, true, false)),
            10,
            12,
            9,
            xid.primary,
            xid.secondary,
        ),
        // === Slayer (Headhunter: neon-magenta / gold) ===
        CardId::XChainWhip => choreo(
            [(7, 0), (9, 1), (6, 3), (9, 1)],
            0.54,
            ChainWhip,
            vfx_spec(Emblems, 10, 1, DirectionalFront, 1.10, false, false),
            None,
            10,
            14,
            8,
            slayer_pri,
            slayer_sec,
        ),
        CardId::XDeathringer => choreo(
            [(6, 1), (6, 3), (8, 2), (6, 0)],
            0.56,
            SpinCyclone,
            vfx_spec(Emblems, 9, 1, GroundNova, 1.20, false, false),
            None,
            10,
            14,
            9,
            slayer_pri,
            slayer_sec,
        ),
        CardId::XDeathcharge => choreo(
            [(7, 0), (7, 2), (9, 2), (7, 1)],
            0.52,
            BellyCharge,
            vfx_spec(SlashesImpacts, 4, 4, DashTrail, 1.14, true, true),
            None,
            10,
            14,
            8,
            slayer_pri,
            slayer_sec,
        ),
        CardId::XSlayer => choreo(
            [(9, 0), (7, 3), (9, 3), (7, 3)],
            0.62,
            RallyCommand,
            vfx_spec(Emblems, 11, 1, OverheadCrest, 1.22, true, false),
            Some(vfx_spec(ElementsBeams, 2, 2, GroundNova, 1.08, false, false)),
            10,
            14,
            9,
            slayer_pri,
            slayer_sec,
        ),
        // === Iron Brawler (Unstoppable: steel-cyan / gold) ===
        CardId::XPull => choreo(
            [(9, 3), (9, 1), (7, 0), (6, 0)],
            0.54,
            ChainWhip,
            vfx_spec(Emblems, 8, 1, MuzzleShot, 1.08, false, false),
            None,
            10,
            14,
            10,
            iron_pri,
            iron_sec,
        ),
        CardId::XPound => choreo(
            [(6, 0), (7, 1), (6, 3), (8, 3)],
            0.58,
            HeavyLunge,
            vfx_spec(Emblems, 10, 1, DirectionalFront, 1.18, false, false),
            None,
            10,
            12,
            8,
            iron_pri,
            iron_sec,
        ),
        CardId::XLeap => choreo(
            [(8, 0), (8, 1), (8, 2), (8, 3)],
            0.62,
            AerialDive,
            vfx_spec(ElementsBeams, 2, 2, GroundNova, 1.24, false, false),
            Some(vfx_spec(Emblems, 9, 1, GroundNova, 1.06, false, false)),
            10,
            12,
            9,
            iron_pri,
            iron_sec,
        ),
        CardId::XIronWall => choreo(
            [(6, 0), (7, 3), (9, 3), (7, 3)],
            0.60,
            GuardBrace,
            vfx_spec(Emblems, 8, 1, GroundNova, 1.22, false, false),
            Some(vfx_spec(SlashesImpacts, 14, 1, OverheadCrest, 1.10, true, false)),
            10,
            12,
            9,
            iron_pri,
            iron_sec,
        ),
        _ => return None,
    })
}

pub fn telegraph_style(card_id: CardId) -> Option<TelegraphStyle> {
    match card_id {
        CardId::XFuriousPunch
        | CardId::BellRinger
        | CardId::XBullLunge
        | CardId::XDeathringer
        | CardId::XDeathcharge
        | CardId::XPound
        | CardId::XLeap
        | CardId::XIronWall => Some(TelegraphStyle::HeavyBrawl),
        CardId::XChainWhip | CardId::XPull => Some(TelegraphStyle::Sniper),
        CardId::XBloodGod | CardId::XSlayer => Some(TelegraphStyle::CommandAura),
        _ => None,
    }
}
