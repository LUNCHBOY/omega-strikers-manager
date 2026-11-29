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
        // === DUBU (Master Chef, Bastion & Rolling Hamster Moves) ===
        CardId::DubuSpicySoondubu => choreo(
            [(6, 3), (6, 1), (6, 2), (9, 0)],
            0.52,
            RecoilShot,
            vfx_spec(ElementsBeams, 0, 2, DirectionalFront, 1.04, true, false),
            None,
            12,
            15,
            9,
            dub.secondary,
            dub.accent,
        ),
        CardId::DubuSoupySoondubu => choreo(
            [(6, 3), (6, 2), (6, 1), (9, 3)],
            0.52,
            RallyCommand,
            vfx_spec(ElementsBeams, 10, 1, DirectionalFront, 1.04, true, false),
            None,
            12,
            15,
            10,
            dub.accent,
            Color::srgb(0.28, 0.88, 1.0),
        ),
        CardId::DubuWallOfTofu => choreo(
            [(8, 0), (8, 2), (8, 3), (6, 3)],
            0.60,
            GroundSlamFist,
            vfx_spec(Emblems, 3, 1, GroundNova, 1.24, false, false),
            Some(vfx_spec(SlashesImpacts, 14, 1, GroundNova, 1.08, true, false)),
            12,
            15,
            9,
            dub.primary,
            dub.accent,
        ),
        CardId::DubuTofuSmash => choreo(
            [(8, 0), (8, 1), (8, 2), (8, 1)],
            0.54,
            ChainWhip,
            vfx_spec(SlashesImpacts, 0, 4, DirectionalFront, 1.12, true, true),
            None,
            12,
            15,
            8,
            dub.secondary,
            dub.accent,
        ),
        CardId::Bamboozle => choreo(
            [(7, 0), (7, 2), (7, 3), (8, 3)],
            0.60,
            AerialDive,
            vfx_spec(Emblems, 3, 1, GroundNova, 1.12, false, false),
            None,
            12,
            15,
            9,
            dub.primary,
            dub.secondary,
        ),
        CardId::Slipperiest => choreo(
            [(7, 0), (9, 1), (9, 0), (9, 3)],
            0.54,
            GuardBrace,
            vfx_spec(ElementsBeams, 15, 1, DashTrail, 1.02, true, true),
            None,
            12,
            15,
            9,
            dub.primary,
            dub.accent,
        ),
        CardId::Somersault => choreo(
            [(7, 0), (7, 1), (7, 2), (7, 1)],
            0.58,
            SpinCyclone,
            vfx_spec(SlashesImpacts, 8, 4, GroundNova, 1.16, true, false),
            Some(vfx_spec(SlashesImpacts, 15, 1, DashTrail, 0.98, false, false)),
            12,
            15,
            8,
            dub.primary,
            dub.secondary,
        ),
        CardId::DubuTofuToss => choreo(
            [(6, 0), (6, 1), (6, 0), (9, 3)],
            0.50,
            RecoilShot,
            vfx_spec(ElementsBeams, 10, 1, MuzzleShot, 1.00, false, false),
            None,
            12,
            15,
            9,
            dub.secondary,
            dub.accent,
        ),
        CardId::DubuSpicyRamen => choreo(
            [(6, 3), (6, 0), (6, 2), (6, 3)],
            0.56,
            RallyCommand,
            vfx_spec(ElementsBeams, 10, 1, DirectionalFront, 1.04, true, false),
            None,
            12,
            15,
            10,
            dub.secondary,
            dub.accent,
        ),
        CardId::DubuDoublePortion => choreo(
            [(6, 1), (6, 0), (6, 1), (9, 3)],
            0.54,
            RapidFlurry,
            vfx_spec(ElementsBeams, 10, 1, MuzzleShot, 1.08, false, false),
            None,
            12,
            15,
            9,
            dub.secondary,
            dub.accent,
        ),
        CardId::DubuAromaSteam => choreo(
            [(6, 3), (9, 0), (6, 2), (9, 0)],
            0.58,
            GuardBrace,
            vfx_spec(ElementsBeams, 10, 1, GroundNova, 1.16, false, false),
            None,
            12,
            15,
            9,
            dub.primary,
            dub.accent,
        ),
        CardId::DubuHeartyFeast => choreo(
            [(6, 3), (8, 0), (9, 3), (6, 3)],
            0.60,
            RallyCommand,
            vfx_spec(ElementsBeams, 10, 1, GroundNova, 1.26, false, false),
            Some(vfx_spec(Emblems, 11, 1, GroundNova, 1.08, false, false)),
            12,
            15,
            11,
            dub.accent,
            dub.primary,
        ),
        CardId::DubuFortress => choreo(
            [(8, 3), (9, 2), (8, 3), (9, 2)],
            0.56,
            GuardBrace,
            vfx_spec(Emblems, 11, 1, OverheadCrest, 1.04, true, false),
            None,
            12,
            15,
            9,
            dub.primary,
            dub.accent,
        ),
        CardId::DubuHeavyLadle => choreo(
            [(8, 0), (8, 1), (8, 2), (8, 3)],
            0.58,
            HeavyLunge,
            vfx_spec(SlashesImpacts, 0, 4, DirectionalFront, 1.08, true, true),
            None,
            12,
            15,
            8,
            dub.secondary,
            dub.primary,
        ),
        CardId::DubuGreatWall => choreo(
            [(8, 1), (8, 2), (9, 2), (8, 3)],
            0.62,
            GuardBrace,
            vfx_spec(Emblems, 3, 1, GroundNova, 1.20, false, false),
            Some(vfx_spec(SlashesImpacts, 14, 1, GroundNova, 1.06, true, false)),
            12,
            15,
            9,
            dub.primary,
            dub.accent,
        ),
        CardId::DubuUnbreakable => choreo(
            [(9, 2), (8, 3), (8, 0), (9, 2)],
            0.56,
            GuardBrace,
            vfx_spec(Emblems, 11, 1, GroundNova, 1.22, false, false),
            Some(vfx_spec(SlashesImpacts, 14, 1, OverheadCrest, 1.06, true, false)),
            12,
            15,
            11,
            dub.primary,
            dub.accent,
        ),
        CardId::DubuQuickRoll => choreo(
            [(7, 0), (7, 1), (9, 1), (8, 0)],
            0.48,
            BellyCharge,
            vfx_spec(SlashesImpacts, 15, 1, DashTrail, 1.00, false, false),
            None,
            12,
            15,
            8,
            dub.primary,
            dub.secondary,
        ),
        CardId::DubuBounceRoll => choreo(
            [(7, 1), (7, 2), (7, 1), (9, 1)],
            0.54,
            SpinCyclone,
            vfx_spec(SlashesImpacts, 8, 4, DashTrail, 1.06, true, false),
            None,
            12,
            15,
            8,
            dub.primary,
            dub.secondary,
        ),
        CardId::DubuDoubleTumble => choreo(
            [(7, 0), (7, 2), (7, 1), (7, 3)],
            0.58,
            AerialDive,
            vfx_spec(SlashesImpacts, 8, 4, DashTrail, 1.12, true, false),
            None,
            12,
            15,
            9,
            dub.primary,
            dub.secondary,
        ),
        CardId::DubuBowlingBall => choreo(
            [(8, 3), (9, 1), (7, 1), (7, 3)],
            0.62,
            BellyCharge,
            vfx_spec(SlashesImpacts, 8, 4, DirectionalFront, 1.22, true, false),
            Some(vfx_spec(SlashesImpacts, 12, 2, DirectionalFront, 1.04, true, false)),
            12,
            15,
            8,
            dub.secondary,
            dub.primary,
        ),

        _ => return None,
    })
}

pub fn telegraph_style(card_id: CardId) -> Option<TelegraphStyle> {
    match card_id {
        CardId::DubuSpicySoondubu | CardId::DubuSpicyRamen => Some(TelegraphStyle::Flame),
        CardId::DubuSoupySoondubu | CardId::DubuTofuToss | CardId::DubuDoublePortion | CardId::DubuAromaSteam | CardId::DubuHeartyFeast => Some(TelegraphStyle::CommandAura),
        CardId::DubuWallOfTofu | CardId::DubuTofuSmash | CardId::Bamboozle | CardId::Somersault | CardId::DubuFortress | CardId::DubuHeavyLadle | CardId::DubuGreatWall | CardId::DubuUnbreakable => Some(TelegraphStyle::HeavyBrawl),
        CardId::Slipperiest | CardId::DubuQuickRoll | CardId::DubuBounceRoll | CardId::DubuDoubleTumble | CardId::DubuBowlingBall => Some(TelegraphStyle::TempoWind),
        _ => None,
    }
}
