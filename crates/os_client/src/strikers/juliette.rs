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
        // === JULIETTE (12 Moves Across Fire Fist, Tempo Brawler & Judoist Archetypes) ===
        // Fire Fist (blazing vermilion / solar-gold flame bursts & fiery strikes)
        CardId::JulietteFirePunch => choreo(
            [(6, 0), (6, 1), (6, 2), (7, 0)],
            0.50,
            HeavyLunge,
            vfx_spec(ElementsBeams, 0, 2, DirectionalFront, 1.04, false, false),
            Some(vfx_spec(SlashesImpacts, 4, 3, DirectionalFront, 0.96, true, true)),
            0,
            12,
            8,
            fire_pri,
            fire_sec,
        ),
        CardId::JulietteFireSurge => choreo(
            [(2, 1), (8, 0), (6, 1), (8, 2)],
            0.54,
            HeavyLunge,
            vfx_spec(ElementsBeams, 0, 3, DashTrail, 1.12, false, false),
            Some(vfx_spec(SlashesImpacts, 0, 4, DirectionalFront, 1.06, true, true)),
            0,
            12,
            8,
            fire_pri,
            fire_sec,
        ),
        CardId::JulietteFirePrison => choreo(
            [(9, 2), (8, 0), (8, 3), (6, 3)],
            0.62,
            GroundSlamFist,
            vfx_spec(ElementsBeams, 2, 2, GroundNova, 1.24, false, false),
            Some(vfx_spec(ElementsBeams, 0, 2, GroundNova, 1.10, false, false)),
            0,
            12,
            9,
            fire_pri,
            fire_sec,
        ),
        CardId::JulietteCombustionKick => choreo(
            [(7, 3), (9, 1), (8, 2), (6, 3)],
            0.60,
            RoundhouseSweep,
            vfx_spec(Emblems, 1, 1, DirectionalFront, 1.24, false, false),
            Some(vfx_spec(ElementsBeams, 0, 3, DirectionalFront, 1.12, false, false)),
            0,
            12,
            9,
            fire_pri,
            fire_sec,
        ),
        // Tempo Brawler (electric sky-cyan / gold kinetic wind & boxer rhythm streaks)
        CardId::JulietteTempoPunch => choreo(
            [(7, 0), (7, 1), (7, 2), (6, 2)],
            0.46,
            HeavyLunge,
            vfx_spec(SlashesImpacts, 4, 4, DirectionalFront, 1.00, true, true),
            None,
            0,
            13,
            8,
            tempo_pri,
            tempo_sec,
        ),
        CardId::JulietteTempoKick => choreo(
            [(2, 0), (8, 1), (9, 0), (8, 1)],
            0.52,
            LowSweep,
            vfx_spec(SlashesImpacts, 0, 4, DashTrail, 1.08, true, true),
            Some(vfx_spec(SlashesImpacts, 12, 2, DirectionalFront, 0.96, true, false)),
            0,
            13,
            8,
            tempo_pri,
            tempo_sec,
        ),
        CardId::JulietteFlurry => choreo(
            [(7, 0), (7, 1), (7, 2), (9, 1)],
            0.78,
            RapidFlurry,
            vfx_spec(SlashesImpacts, 4, 4, DirectionalFront, 1.16, true, true),
            Some(vfx_spec(SlashesImpacts, 8, 4, GroundNova, 1.18, true, false)),
            0,
            13,
            10,
            tempo_pri,
            tempo_sec,
        ),
        CardId::JulietteTempoCounter => choreo(
            [(7, 3), (7, 0), (7, 3), (7, 2)],
            0.54,
            BoxerCounterGuard,
            vfx_spec(SlashesImpacts, 14, 1, OverheadCrest, 1.04, true, false),
            None,
            0,
            13,
            11,
            tempo_pri,
            tempo_sec,
        ),
        // Judoist (jade-teal & terracotta stance / shockwave martial bursts)
        CardId::JulietteForcePalm => choreo(
            [(6, 0), (6, 2), (9, 2), (6, 3)],
            0.52,
            PalmStrikeThrust,
            vfx_spec(SlashesImpacts, 12, 3, DirectionalFront, 1.06, true, false),
            None,
            0,
            15,
            8,
            judo_pri,
            judo_sec,
        ),
        CardId::JulietteDashKick => choreo(
            [(2, 2), (8, 1), (8, 2), (7, 3)],
            0.52,
            LowSweep,
            vfx_spec(SlashesImpacts, 0, 4, DashTrail, 1.06, true, true),
            None,
            0,
            15,
            8,
            judo_pri,
            judo_sec,
        ),
        CardId::JulietteGrapple => choreo(
            [(7, 2), (6, 1), (9, 2), (7, 3)],
            0.58,
            GrappleClinch,
            vfx_spec(CeremonyTelegraphs, 8, 3, DirectionalFront, 1.06, true, false),
            None,
            0,
            15,
            9,
            judo_pri,
            judo_sec,
        ),
        CardId::JulietteSlamDown => choreo(
            [(9, 3), (8, 0), (8, 3), (9, 3)],
            0.62,
            AerialDive,
            vfx_spec(SlashesImpacts, 8, 4, GroundNova, 1.24, true, false),
            Some(vfx_spec(SlashesImpacts, 12, 3, GroundNova, 1.08, true, false)),
            0,
            15,
            9,
            judo_pri,
            judo_sec,
        ),

        _ => return None,
    })
}

pub fn telegraph_style(card_id: CardId) -> Option<TelegraphStyle> {
    match card_id {
        CardId::JulietteFirePunch | CardId::JulietteFireSurge | CardId::JulietteFirePrison | CardId::JulietteCombustionKick => Some(TelegraphStyle::Flame),
        CardId::JulietteTempoPunch | CardId::JulietteTempoKick | CardId::JulietteFlurry | CardId::JulietteTempoCounter => Some(TelegraphStyle::TempoWind),
        CardId::JulietteForcePalm | CardId::JulietteDashKick | CardId::JulietteGrapple | CardId::JulietteSlamDown => Some(TelegraphStyle::HeavyBrawl),
        _ => None,
    }
}
