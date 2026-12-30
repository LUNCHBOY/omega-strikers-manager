use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderRef};
use bevy::sprite::{AlphaMode2d, Material2d};
use os_core::{
    card_def, CardId, CardOwner, EventTag, MatchPhase, MoveTag, RoleSlot, StrikerId, TeamSide,
    ARENA_HALF_H, ARENA_HALF_W,
};

use crate::arena_view::PitchViewport;
use crate::editor::EditorState;
use crate::pixel_art::PixelArtAssets;
use crate::state::{MatchResource, SimSpeed};
use crate::theme::{ACCENT_CLUB, ACCENT_GOLD, ACCENT_RIVAL, PAPER_BG};

#[derive(Clone, Copy, Debug)]
pub struct CharacterVisualIdentity {
    pub primary: Color,
    pub secondary: Color,
    pub accent: Color,
    pub beam_variant: u8,
}

/// Canonical Sakuga anime palette & beam identity locked to each Striker's portrait & kit.
pub fn striker_visual_identity(id: StrikerId) -> CharacterVisualIdentity {
    match id {
        StrikerId::Juliette => CharacterVisualIdentity {
            primary: Color::srgb(1.0, 0.23, 0.09),   // Solar Vermilion
            secondary: Color::srgb(1.0, 0.72, 0.15), // Amber Flame
            accent: PAPER_BG,
            beam_variant: 0,
        },
        StrikerId::Dubu => CharacterVisualIdentity {
            primary: Color::srgb(0.11, 0.91, 0.71),  // Jade Kinetic
            secondary: Color::srgb(1.0, 0.48, 0.09), // Tangerine Mitt
            accent: Color::srgb(1.0, 0.83, 0.28),    // Tofu Gold
            beam_variant: 5,
        },
        StrikerId::Kai => CharacterVisualIdentity {
            primary: Color::srgb(1.0, 0.14, 0.78),   // Neon Hellfire Magenta
            secondary: Color::srgb(0.60, 0.15, 1.0), // Royal Violet
            accent: Color::srgb(1.0, 0.83, 0.15),    // Showman Gold
            beam_variant: 2,
        },
        StrikerId::Estelle => CharacterVisualIdentity {
            primary: Color::srgb(0.24, 0.87, 1.0),   // Glacial Diamond
            secondary: Color::srgb(1.0, 0.31, 0.64), // Velvet Rose
            accent: PAPER_BG,
            beam_variant: 1,
        },
        StrikerId::Era => CharacterVisualIdentity {
            primary: Color::srgb(0.61, 0.19, 1.0),   // Coven Amethyst
            secondary: Color::srgb(0.93, 0.11, 0.43), // Monarch Crimson-Pink
            accent: Color::srgb(1.0, 0.85, 0.30),    // Coven Gold
            beam_variant: 2,
        },
        StrikerId::X => CharacterVisualIdentity {
            primary: Color::srgb(1.0, 0.07, 0.35),   // Champion Crimson-Pink
            secondary: Color::srgb(1.0, 0.83, 0.15), // Arena Gold
            accent: PAPER_BG,
            beam_variant: 3,
        },
        _ => {
            let [r, g, b] = os_core::striker_template(id).color_rgb;
            let (secondary, beam_variant) = match id {
                StrikerId::Juno => (Color::srgb(0.94, 0.55, 0.90), 1),
                StrikerId::Asher => (Color::srgb(1.0, 0.82, 0.21), 0),
                StrikerId::Atlas => (Color::srgb(0.33, 0.94, 0.96), 5),
                StrikerId::Luna => (Color::srgb(1.0, 0.39, 0.13), 0),
                StrikerId::Drekar => (Color::srgb(0.75, 1.0, 0.23), 3),
                StrikerId::AiMi => (Color::srgb(0.17, 0.97, 0.95), 2),
                StrikerId::Rune => (Color::srgb(0.92, 0.31, 0.80), 2),
                StrikerId::Zentaro => (Color::srgb(1.0, 0.61, 0.22), 3),
                StrikerId::Finii => (Color::srgb(1.0, 0.80, 0.23), 2),
                StrikerId::Kazan => (Color::srgb(1.0, 0.52, 0.42), 3),
                StrikerId::Mako => (Color::srgb(0.14, 0.96, 0.87), 5),
                StrikerId::Nao => (Color::srgb(0.66, 1.0, 0.42), 1),
                StrikerId::Octavia => (Color::srgb(0.92, 0.38, 1.0), 1),
                StrikerId::Vyce => (Color::srgb(1.0, 0.22, 0.58), 2),
                _ => (Color::srgb(0.89, 0.90, 0.36), 5),
            };
            CharacterVisualIdentity {
                primary: Color::srgb_u8(r, g, b),
                secondary,
                accent: PAPER_BG,
                beam_variant,
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbilityAnimMotion {
    HeavyLunge,
    LeapSlam,
    SpinCyclone,
    RapidFlurry,
    RangedRecoil,
    BlinkWarp,
    PowerStance,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyMotion {
    HeavyLunge,
    UppercutRise,
    LowSweep,
    RapidFlurry,
    SpinCyclone,
    AerialDive,
    RecoilShot,
    SniperBrace,
    CapeTwirl,
    GuardBrace,
    BellyCharge,
    ChainWhip,
    RallyCommand,
    HexChannel,
    ShadowGlide,
    GroundSlamFist,
    RoundhouseSweep,
    BoxerCounterGuard,
    PalmStrikeThrust,
    GrappleClinch,
}

impl BodyMotion {
    pub fn to_legacy(self) -> AbilityAnimMotion {
        match self {
            BodyMotion::HeavyLunge
            | BodyMotion::BellyCharge
            | BodyMotion::ChainWhip
            | BodyMotion::PalmStrikeThrust
            | BodyMotion::GrappleClinch => AbilityAnimMotion::HeavyLunge,
            BodyMotion::AerialDive | BodyMotion::GroundSlamFist => AbilityAnimMotion::LeapSlam,
            BodyMotion::SpinCyclone | BodyMotion::LowSweep | BodyMotion::RoundhouseSweep => {
                AbilityAnimMotion::SpinCyclone
            }
            BodyMotion::RapidFlurry => AbilityAnimMotion::RapidFlurry,
            BodyMotion::RecoilShot | BodyMotion::SniperBrace => AbilityAnimMotion::RangedRecoil,
            BodyMotion::CapeTwirl | BodyMotion::ShadowGlide => AbilityAnimMotion::BlinkWarp,
            BodyMotion::UppercutRise
            | BodyMotion::GuardBrace
            | BodyMotion::RallyCommand
            | BodyMotion::HexChannel
            | BodyMotion::BoxerCounterGuard => AbilityAnimMotion::PowerStance,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CeremonyPlacement {
    DirectionalFront,
    GroundNova,
    DashTrail,
    MuzzleShot,
    OverheadCrest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VfxAtlasKind {
    SlashesImpacts,
    ElementsBeams,
    CeremonyTelegraphs,
    Emblems,
}

#[derive(Clone, Copy, Debug)]
pub struct VfxBurstSpec {
    pub atlas: VfxAtlasKind,
    pub start_frame: u8,
    pub frame_count: u8,
    pub placement: CeremonyPlacement,
    pub size_mult: f32,
    pub tinted: bool,
    pub directional: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct MoveChoreography {
    pub frames: [(u8, u8); 4],
    pub anim_duration: f32,
    pub body_motion: BodyMotion,
    pub primary_vfx: VfxBurstSpec,
    pub accent_vfx: Option<VfxBurstSpec>,
    pub proj_base_idx: usize,
    pub beam_idx: u8,
    pub telegraph_idx: u8,
    pub primary: Color,
    pub secondary: Color,
}

#[derive(Clone, Copy, Debug)]
pub struct AbilityVfxProfile {
    pub emblem_idx: usize,
    pub proj_base_idx: usize,
    pub shader_kind: f32,
    pub beam_style_variant: u8,
    pub anim_row: usize,
    pub anim_motion: AbilityAnimMotion,
    pub placement: CeremonyPlacement,
    pub primary: Color,
    pub secondary: Color,
    pub size_mult: f32,
    pub directional_emblem: bool,
}

pub(crate) const fn vfx_spec(
    atlas: VfxAtlasKind,
    start_frame: u8,
    frame_count: u8,
    placement: CeremonyPlacement,
    size_mult: f32,
    tinted: bool,
    directional: bool,
) -> VfxBurstSpec {
    VfxBurstSpec {
        atlas,
        start_frame,
        frame_count,
        placement,
        size_mult,
        tinted,
        directional,
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn choreo(
    frames: [(u8, u8); 4],
    anim_duration: f32,
    body_motion: BodyMotion,
    primary_vfx: VfxBurstSpec,
    accent_vfx: Option<VfxBurstSpec>,
    proj_base_idx: usize,
    beam_idx: u8,
    telegraph_idx: u8,
    primary: Color,
    secondary: Color,
) -> MoveChoreography {
    MoveChoreography {
        frames,
        anim_duration,
        body_motion,
        primary_vfx,
        accent_vfx,
        proj_base_idx,
        beam_idx,
        telegraph_idx,
        primary,
        secondary,
    }
}

pub fn move_choreography_for_caster(
    card_id: CardId,
    caster: Option<StrikerId>,
) -> MoveChoreography {
    let mut c = move_choreography(card_id);
    if let Some(id) = caster {
        if matches!(
            card_id,
            CardId::PowerStrike
                | CardId::QuickDash
                | CardId::BodyCheck
                | CardId::Brace
                | CardId::SnapPass
                | CardId::FocusUp
                | CardId::BasicSmack
                | CardId::BasicDash
                | CardId::BasicBlock
                | CardId::Custom(_)
        ) {
            let pal = striker_visual_identity(id);
            c.primary = pal.primary;
            c.secondary = pal.secondary;
            c.beam_idx = match id {
                StrikerId::Estelle => 13,
                StrikerId::Kai | StrikerId::Era => 14,
                StrikerId::Dubu => 15,
                _ => 12,
            };
        }
    }
    c
}

pub fn move_choreography(card_id: CardId) -> MoveChoreography {
    if let Some(ch) = crate::strikers::move_choreography(card_id) {
        return ch;
    }

    use BodyMotion::*;
    use CeremonyPlacement::*;
    use VfxAtlasKind::*;

    let jul = striker_visual_identity(StrikerId::Juliette);
    let gold = ACCENT_GOLD;
    let prism = PAPER_BG;
    let sky = Color::srgb(0.28, 0.78, 1.0);
    let emerald = Color::srgb(0.22, 0.86, 0.56);

    match card_id {
        // === Generic & Coach Tactics ===
        CardId::PowerStrike => choreo(
            [(3, 0), (3, 1), (3, 2), (3, 3)],
            0.46,
            HeavyLunge,
            vfx_spec(SlashesImpacts, 12, 2, DirectionalFront, 0.86, true, false),
            None,
            14,
            15,
            8,
            ACCENT_CLUB,
            prism,
        ),
        CardId::QuickDash => choreo(
            [(2, 0), (2, 1), (2, 2), (2, 3)],
            0.44,
            ShadowGlide,
            vfx_spec(SlashesImpacts, 15, 1, DashTrail, 0.82, false, false),
            None,
            14,
            15,
            8,
            sky,
            prism,
        ),
        CardId::BodyCheck => choreo(
            [(3, 0), (2, 1), (3, 2), (3, 3)],
            0.48,
            BellyCharge,
            vfx_spec(SlashesImpacts, 12, 2, DirectionalFront, 0.90, true, false),
            None,
            14,
            15,
            8,
            jul.secondary,
            gold,
        ),
        CardId::Brace => choreo(
            [(2, 0), (2, 1), (2, 2), (2, 3)],
            0.46,
            GuardBrace,
            vfx_spec(SlashesImpacts, 14, 1, OverheadCrest, 0.84, true, false),
            None,
            14,
            15,
            11,
            emerald,
            prism,
        ),
        CardId::SnapPass => choreo(
            [(3, 0), (3, 1), (3, 2), (0, 0)],
            0.42,
            RecoilShot,
            vfx_spec(SlashesImpacts, 0, 3, MuzzleShot, 0.82, true, true),
            None,
            14,
            15,
            8,
            gold,
            sky,
        ),
        CardId::FocusUp => choreo(
            [(8, 0), (8, 1), (0, 2), (8, 3)],
            0.46,
            RallyCommand,
            vfx_spec(Emblems, 11, 1, OverheadCrest, 0.86, true, false),
            None,
            14,
            15,
            11,
            gold,
            emerald,
        ),
        CardId::BasicSmack => choreo(
            [(3, 0), (3, 1), (0, 2), (0, 0)],
            0.34,
            HeavyLunge,
            vfx_spec(SlashesImpacts, 12, 1, DirectionalFront, 0.68, true, false),
            None,
            14,
            15,
            8,
            ACCENT_CLUB,
            prism,
        ),
        CardId::BasicDash => choreo(
            [(2, 0), (2, 1), (2, 2), (0, 1)],
            0.38,
            ShadowGlide,
            vfx_spec(SlashesImpacts, 15, 1, DashTrail, 0.68, false, false),
            None,
            14,
            15,
            8,
            sky,
            prism,
        ),
        CardId::BasicBlock => choreo(
            [(2, 0), (2, 1), (0, 2), (0, 3)],
            0.36,
            GuardBrace,
            vfx_spec(SlashesImpacts, 14, 1, OverheadCrest, 0.72, true, false),
            None,
            14,
            15,
            11,
            emerald,
            prism,
        ),
        CardId::TacticalPress => choreo(
            [(8, 0), (8, 1), (8, 2), (8, 3)],
            0.50,
            RallyCommand,
            vfx_spec(SlashesImpacts, 14, 1, OverheadCrest, 0.86, true, false),
            None,
            14,
            15,
            11,
            sky,
            gold,
        ),
        CardId::SecondWind => choreo(
            [(8, 0), (8, 2), (8, 1), (8, 3)],
            0.50,
            GuardBrace,
            vfx_spec(SlashesImpacts, 14, 1, OverheadCrest, 0.86, true, false),
            None,
            14,
            15,
            11,
            emerald,
            gold,
        ),
        CardId::CoachsOverdrive => choreo(
            [(8, 0), (8, 3), (8, 1), (8, 2)],
            0.52,
            UppercutRise,
            vfx_spec(Emblems, 11, 1, OverheadCrest, 0.88, true, false),
            None,
            14,
            12,
            11,
            gold,
            prism,
        ),
        CardId::ExploitOpening => choreo(
            [(8, 0), (8, 1), (8, 3), (8, 2)],
            0.52,
            RallyCommand,
            vfx_spec(CeremonyTelegraphs, 11, 1, OverheadCrest, 0.88, true, false),
            None,
            14,
            12,
            11,
            ACCENT_RIVAL,
            gold,
        ),
        CardId::DefensiveFormation => choreo(
            [(8, 3), (8, 0), (8, 2), (8, 1)],
            0.52,
            GuardBrace,
            vfx_spec(SlashesImpacts, 14, 1, OverheadCrest, 0.88, true, false),
            None,
            14,
            15,
            11,
            emerald,
            ACCENT_CLUB,
        ),
        CardId::PowerPlay => choreo(
            [(8, 1), (8, 3), (8, 0), (8, 2)],
            0.54,
            UppercutRise,
            vfx_spec(SlashesImpacts, 12, 3, OverheadCrest, 0.90, true, false),
            None,
            14,
            12,
            11,
            ACCENT_RIVAL,
            gold,
        ),
        CardId::CoachEmergencyBarrier => choreo(
            [(8, 2), (8, 0), (8, 3), (8, 1)],
            0.52,
            GuardBrace,
            vfx_spec(SlashesImpacts, 14, 2, OverheadCrest, 0.92, true, false),
            None,
            14,
            15,
            11,
            emerald,
            sky,
        ),
        CardId::CoachTempoSurge => choreo(
            [(8, 1), (8, 0), (8, 2), (8, 3)],
            0.50,
            RallyCommand,
            vfx_spec(SlashesImpacts, 15, 2, OverheadCrest, 0.88, true, false),
            None,
            14,
            15,
            11,
            sky,
            emerald,
        ),
        CardId::CoachShutdownHex => choreo(
            [(8, 2), (8, 3), (8, 0), (8, 1)],
            0.52,
            RallyCommand,
            vfx_spec(CeremonyTelegraphs, 11, 1, OverheadCrest, 0.90, true, false),
            None,
            14,
            12,
            11,
            ACCENT_RIVAL,
            Color::srgb(0.62, 0.38, 1.0),
        ),
        CardId::CoachBreakaway => choreo(
            [(8, 0), (8, 2), (8, 3), (8, 1)],
            0.50,
            UppercutRise,
            vfx_spec(SlashesImpacts, 12, 2, OverheadCrest, 0.90, true, false),
            None,
            14,
            15,
            11,
            ACCENT_CLUB,
            gold,
        ),
        CardId::DuoTwinBlitz => choreo(
            [(8, 1), (8, 2), (8, 3), (8, 0)],
            0.54,
            UppercutRise,
            vfx_spec(Emblems, 11, 1, OverheadCrest, 0.94, true, false),
            None,
            14,
            12,
            11,
            gold,
            ACCENT_CLUB,
        ),
        CardId::DuoCrossfireVolley => choreo(
            [(8, 3), (8, 1), (8, 0), (8, 2)],
            0.54,
            RallyCommand,
            vfx_spec(Emblems, 11, 1, OverheadCrest, 0.94, true, false),
            None,
            14,
            12,
            11,
            sky,
            gold,
        ),
        CardId::DuoFortressCounter => choreo(
            [(8, 3), (8, 2), (8, 1), (8, 0)],
            0.54,
            GuardBrace,
            vfx_spec(SlashesImpacts, 14, 3, OverheadCrest, 0.94, true, false),
            None,
            14,
            15,
            11,
            emerald,
            gold,
        ),
        CardId::Custom(_) => choreo(
            [(6, 0), (6, 1), (6, 2), (6, 3)],
            0.52,
            HeavyLunge,
            vfx_spec(SlashesImpacts, 12, 2, DirectionalFront, 0.88, true, false),
            None,
            14,
            15,
            8,
            gold,
            prism,
        ),
        _ => unreachable!("unhandled striker card choreography: {:?}", card_id),
    }
}

pub fn ability_vfx_profile_for_caster(
    card_id: CardId,
    caster: Option<StrikerId>,
) -> AbilityVfxProfile {
    let ch = move_choreography_for_caster(card_id, caster);
    AbilityVfxProfile {
        emblem_idx: ch.primary_vfx.start_frame.min(11) as usize,
        proj_base_idx: ch.proj_base_idx,
        shader_kind: 0.0,
        beam_style_variant: ch.beam_idx,
        anim_row: ch.frames[1].0 as usize,
        anim_motion: ch.body_motion.to_legacy(),
        placement: ch.primary_vfx.placement,
        primary: ch.primary,
        secondary: ch.secondary,
        size_mult: ch.primary_vfx.size_mult,
        directional_emblem: ch.primary_vfx.directional,
    }
}

pub fn ability_vfx_profile(card_id: CardId) -> AbilityVfxProfile {
    ability_vfx_profile_for_caster(card_id, None)
}

/// Visual motif rendered on the pitch turf for an ability's hitbox & windup/impact box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TelegraphStyle {
    Flame = 0,
    Sniper = 1,
    Frost = 2,
    TempoWind = 3,
    HeavyBrawl = 4,
    CommandAura = 5,
    ArcaneHex = 6,
}

impl TelegraphStyle {
    pub const fn id(self) -> u8 {
        self as u8
    }
}

pub fn telegraph_style_for_card(card_id: CardId) -> TelegraphStyle {
    if let Some(style) = crate::strikers::telegraph_style(card_id) {
        return style;
    }

    match card_id {
        CardId::SnapPass | CardId::DuoCrossfireVolley => TelegraphStyle::Sniper,
        CardId::QuickDash
        | CardId::BasicDash
        | CardId::TacticalPress
        | CardId::CoachTempoSurge
        | CardId::CoachBreakaway => TelegraphStyle::TempoWind,
        CardId::PowerStrike
        | CardId::BodyCheck
        | CardId::Brace
        | CardId::BasicSmack
        | CardId::BasicBlock => TelegraphStyle::HeavyBrawl,
        CardId::FocusUp
        | CardId::SecondWind
        | CardId::CoachsOverdrive
        | CardId::DefensiveFormation
        | CardId::PowerPlay
        | CardId::CoachEmergencyBarrier
        | CardId::DuoTwinBlitz
        | CardId::DuoFortressCounter => TelegraphStyle::CommandAura,
        CardId::ExploitOpening | CardId::CoachShutdownHex => TelegraphStyle::ArcaneHex,
        CardId::Custom(_) => {
            let def = card_def(card_id, CardOwner::Striker(RoleSlot::Striker));
            if def.take_aim || def.tags.contains(&MoveTag::Sniper) {
                TelegraphStyle::Sniper
            } else if def.tags.contains(&MoveTag::Burn) || def.tags.contains(&MoveTag::Combust) {
                TelegraphStyle::Flame
            } else if def.tags.contains(&MoveTag::Freeze) {
                TelegraphStyle::Frost
            } else if def.tags.contains(&MoveTag::Tempo) || def.tags.contains(&MoveTag::Mobility) {
                TelegraphStyle::TempoWind
            } else if def.tags.contains(&MoveTag::ShotCaller)
                || def.tags.contains(&MoveTag::Chef)
                || def.tags.contains(&MoveTag::Support)
            {
                TelegraphStyle::CommandAura
            } else if def.tags.contains(&MoveTag::Hex) || def.tags.contains(&MoveTag::Swarm) {
                TelegraphStyle::ArcaneHex
            } else {
                TelegraphStyle::HeavyBrawl
            }
        }
        _ => unreachable!("unhandled striker telegraph style: {:?}", card_id),
    }
}

pub fn telegraph_visual_for_card(
    card_id: CardId,
    caster: Option<StrikerId>,
) -> (TelegraphStyle, Color, Color) {
    let ch = move_choreography_for_caster(card_id, caster);
    (telegraph_style_for_card(card_id), ch.primary, ch.secondary)
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct AnimeVfxMaterial {
    #[uniform(0)]
    pub params: Vec4, // x: progress (0..1), y: kind (0..10), z: pixel_res, w: angle_rad
    #[uniform(1)]
    pub primary_color: LinearRgba,
    #[uniform(2)]
    pub secondary_color: LinearRgba,
}

impl Material2d for AnimeVfxMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/anime_vfx.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

#[derive(Clone, Debug)]
pub struct ActiveCutInBanner {
    pub team: TeamSide,
    pub striker_id: StrikerId,
    pub is_coach: bool,
    pub category: os_core::CardCategory,
    pub striker_name: String,
    pub move_name: String,
    pub subtitle: &'static str,
    pub elapsed: f32,
    pub duration: f32,
}

#[derive(Clone, Debug)]
pub struct ActiveCeremonyBanner {
    pub title: String,
    pub subtitle: String,
    pub accent: Color,
    pub elapsed: f32,
    pub duration: f32,
}

#[derive(Clone, Debug)]
pub struct ActiveKoBanner {
    pub info: os_core::KoCelebrationInfo,
    pub elapsed: f32,
    pub duration: f32,
}

#[derive(Clone, Debug)]
pub struct ActiveCoreExplosion {
    pub goal_pos: Vec2,
    pub inward_dir: Vec2,
    pub scoring_team: TeamSide,
    pub scorer_id: StrikerId,
    pub elapsed: f32,
    pub duration: f32,
}

#[derive(Clone, Debug)]
pub struct ActiveKoExplosion {
    pub ko_pos: Vec2,
    pub wall_normal: Vec2,
    pub attacker_team: TeamSide,
    pub attacker_id: StrikerId,
    pub elapsed: f32,
    pub duration: f32,
}

#[derive(Resource)]
pub struct VfxTracker {
    pub seen_events: usize,
    pub unit_quad: Handle<Mesh>,
    pub shake_trauma: f32,
    pub cam_offset: Vec2,
    pub cam_vel: Vec2,
    pub super_freeze_timer: f32,
    pub super_freeze_max: f32,
    pub super_freeze_cooldown: f32,
    pub super_freeze_caster: Option<(TeamSide, RoleSlot, StrikerId, CardId)>,
    pub impact_freeze_timer: f32,
    pub ceremony_slow_timer: f32,
    pub micro_slow_timer: f32,
    pub focus_world_pos: Option<Vec2>,
    pub focus_timer: f32,
    pub focus_zoom: f32,
    pub current_zoom: f32,
    pub current_pan: Vec2,
    pub active_cut_in: Option<ActiveCutInBanner>,
    pub active_ceremony_banner: Option<ActiveCeremonyBanner>,
    pub active_ko_banner: Option<ActiveKoBanner>,
    pub active_core_explosion: Option<ActiveCoreExplosion>,
    pub active_ko_explosions: Vec<ActiveKoExplosion>,
    pub barrier_shatter_timers: [f32; 4],
}

#[derive(Component)]
pub struct ActiveVfxQuad {
    pub arena_pos: Vec2,
    pub base_size: f32,
    pub elapsed: f32,
    pub duration: f32,
    pub z_layer: f32,
    pub y_squash: f32,
    pub ignore_hitstop: bool,
    pub mat_handle: Handle<AnimeVfxMaterial>,
}

#[derive(Component)]
pub struct ActiveVfxSprite {
    pub arena_pos: Vec2,
    pub base_size: f32,
    pub elapsed: f32,
    pub duration: f32,
    pub z_layer: f32,
    pub angle: f32,
    pub spin_vel: f32,
    pub flip_x: bool,
    pub base_alpha: f32,
    pub tint: Color,
    pub start_frame: usize,
    pub frame_count: usize,
    pub max_frame_idx: usize,
    pub ignore_hitstop: bool,
}

#[derive(Component)]
pub struct AfterimageGhost {
    pub arena_pos: Vec2,
    pub world_size: f32,
    pub flip_x: bool,
    pub elapsed: f32,
    pub duration: f32,
    pub base_color: Color,
}

pub fn setup_vfx_resources(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    match_res: Res<MatchResource>,
) {
    commands.insert_resource(VfxTracker {
        seen_events: match_res.match_state.events.len(),
        unit_quad: meshes.add(Rectangle::new(1.0, 1.0)),
        shake_trauma: 0.0,
        cam_offset: Vec2::ZERO,
        cam_vel: Vec2::ZERO,
        super_freeze_timer: 0.0,
        super_freeze_max: 0.78,
        super_freeze_cooldown: 0.0,
        super_freeze_caster: None,
        impact_freeze_timer: 0.0,
        ceremony_slow_timer: 0.0,
        micro_slow_timer: 0.0,
        focus_world_pos: None,
        focus_timer: 0.0,
        focus_zoom: 1.0,
        current_zoom: 1.0,
        current_pan: Vec2::ZERO,
        active_cut_in: None,
        active_ceremony_banner: None,
        active_ko_banner: None,
        active_core_explosion: None,
        active_ko_explosions: Vec::new(),
        barrier_shatter_timers: [0.0; 4],
    });
}

fn atlas_image_and_layout(
    assets: &PixelArtAssets,
    kind: VfxAtlasKind,
) -> (Handle<Image>, Handle<TextureAtlasLayout>, usize) {
    match kind {
        VfxAtlasKind::SlashesImpacts => (
            assets.vfx_slashes_sheet.clone(),
            assets.vfx_grid4_layout.clone(),
            15,
        ),
        VfxAtlasKind::ElementsBeams => (
            assets.vfx_elements_sheet.clone(),
            assets.vfx_grid4_layout.clone(),
            15,
        ),
        VfxAtlasKind::CeremonyTelegraphs => (
            assets.vfx_ceremony_sheet.clone(),
            assets.vfx_grid4_layout.clone(),
            15,
        ),
        VfxAtlasKind::Emblems => (assets.vfx_sheet.clone(), assets.vfx_layout.clone(), 11),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_animated_vfx_sprite(
    commands: &mut Commands,
    pixel_assets: &PixelArtAssets,
    vp: &PitchViewport,
    kind: VfxAtlasKind,
    start_frame: usize,
    frame_count: usize,
    arena_pos: Vec2,
    base_size: f32,
    duration: f32,
    angle: f32,
    spin_vel: f32,
    flip_x: bool,
    z_layer: f32,
    base_alpha: f32,
    tint: Color,
    ignore_hitstop: bool,
) {
    let (img, layout, max_idx) = atlas_image_and_layout(pixel_assets, kind);
    let clamped_start = start_frame.min(max_idx);
    let wp = vp.to_world(arena_pos);
    let mut sp = Sprite::from_atlas_image(
        img,
        TextureAtlas {
            layout,
            index: clamped_start,
        },
    );
    sp.flip_x = flip_x;
    sp.custom_size = Some(Vec2::splat(base_size * vp.scale));
    sp.color = tint.with_alpha(base_alpha);
    commands.spawn((
        sp,
        Transform::from_xyz(wp.x, wp.y, z_layer).with_rotation(Quat::from_rotation_z(angle)),
        ActiveVfxSprite {
            arena_pos,
            base_size,
            elapsed: 0.0,
            duration: duration.max(0.05),
            z_layer,
            angle,
            spin_vel,
            flip_x,
            base_alpha,
            tint,
            start_frame: clamped_start,
            frame_count: frame_count.max(1),
            max_frame_idx: max_idx,
            ignore_hitstop,
        },
    ));
}

pub fn spawn_skid_puff(
    commands: &mut Commands,
    pixel_assets: &PixelArtAssets,
    vp: &PitchViewport,
    arena_pos: Vec2,
    tint: Color,
) {
    spawn_animated_vfx_sprite(
        commands,
        pixel_assets,
        vp,
        VfxAtlasKind::SlashesImpacts,
        15,
        1,
        arena_pos,
        34.0,
        0.18,
        0.0,
        0.6,
        false,
        3.8,
        0.50,
        tint,
        false,
    );
}

pub fn spawn_afterimage(
    commands: &mut Commands,
    assets: &PixelArtAssets,
    vp: &PitchViewport,
    striker_id: StrikerId,
    atlas_index: usize,
    arena_pos: Vec2,
    world_size: f32,
    flip_x: bool,
    tint: Color,
) {
    let wp = vp.to_world(arena_pos);
    let mut sprite = Sprite::from_atlas_image(
        assets.striker_sheet(striker_id),
        TextureAtlas {
            layout: assets.striker_layout.clone(),
            index: atlas_index,
        },
    );
    sprite.flip_x = flip_x;
    sprite.color = tint.with_alpha(0.28);
    sprite.custom_size = Some(Vec2::splat(world_size));
    commands.spawn((
        sprite,
        Transform::from_xyz(wp.x, wp.y, 4.6),
        AfterimageGhost {
            arena_pos,
            world_size,
            flip_x,
            elapsed: 0.0,
            duration: 0.14,
            base_color: tint,
        },
    ));
}

pub fn spawn_and_tick_vfx(
    mut commands: Commands,
    time: Res<Time>,
    vp: Res<PitchViewport>,
    editor: Res<EditorState>,
    pixel_assets: Res<PixelArtAssets>,
    match_res: Res<MatchResource>,
    mut tracker: ResMut<VfxTracker>,
    mut _vfx_mats: ResMut<Assets<AnimeVfxMaterial>>,
    mut vfx_q: Query<
        (Entity, &mut ActiveVfxQuad, &mut Transform),
        (
            Without<AfterimageGhost>,
            Without<ActiveVfxSprite>,
            Without<Camera2d>,
        ),
    >,
    mut vfx_sprite_q: Query<
        (Entity, &mut ActiveVfxSprite, &mut Transform, &mut Sprite),
        (
            Without<ActiveVfxQuad>,
            Without<AfterimageGhost>,
            Without<Camera2d>,
        ),
    >,
    mut ghost_q: Query<
        (Entity, &mut AfterimageGhost, &mut Transform, &mut Sprite),
        (
            Without<ActiveVfxQuad>,
            Without<ActiveVfxSprite>,
            Without<Camera2d>,
        ),
    >,
    mut cam_q: Query<
        (&mut Transform, &mut Projection),
        (
            With<Camera2d>,
            Without<ActiveVfxQuad>,
            Without<ActiveVfxSprite>,
            Without<AfterimageGhost>,
        ),
    >,
) {
    if match_res.app_screen != crate::state::AppScreen::LiveMatch {
        for (ent, _, _) in &vfx_q {
            commands.entity(ent).despawn_recursive();
        }
        for (ent, _, _, _) in &vfx_sprite_q {
            commands.entity(ent).despawn_recursive();
        }
        for (ent, _, _, _) in &ghost_q {
            commands.entity(ent).despawn_recursive();
        }
        tracker.seen_events = match_res.match_state.events.len();
        return;
    }

    let dt = time.delta_secs();
    if tracker.super_freeze_cooldown > 0.0 {
        tracker.super_freeze_cooldown = (tracker.super_freeze_cooldown - dt).max(0.0);
    }
    if tracker.super_freeze_timer > 0.0 {
        tracker.super_freeze_timer = (tracker.super_freeze_timer - dt).max(0.0);
        if tracker.super_freeze_timer <= 0.0 {
            tracker.super_freeze_caster = None;
        }
    }
    if tracker.impact_freeze_timer > 0.0 {
        tracker.impact_freeze_timer = (tracker.impact_freeze_timer - dt).max(0.0);
    }
    if tracker.ceremony_slow_timer > 0.0 {
        tracker.ceremony_slow_timer = (tracker.ceremony_slow_timer - dt).max(0.0);
    }
    if tracker.micro_slow_timer > 0.0 {
        tracker.micro_slow_timer = (tracker.micro_slow_timer - dt).max(0.0);
    }
    if tracker.focus_timer > 0.0 {
        tracker.focus_timer = (tracker.focus_timer - dt).max(0.0);
        if tracker.focus_timer <= 0.0 {
            tracker.focus_world_pos = None;
            tracker.focus_zoom = 1.0;
        }
    }
    if let Some(ref mut cut) = tracker.active_cut_in {
        cut.elapsed += dt;
        if cut.elapsed >= cut.duration {
            tracker.active_cut_in = None;
        }
    }
    if let Some(ref mut ban) = tracker.active_ceremony_banner {
        ban.elapsed += dt;
        if ban.elapsed >= ban.duration {
            tracker.active_ceremony_banner = None;
        }
    }
    if let Some(ref mut ko_ban) = tracker.active_ko_banner {
        ko_ban.elapsed += dt;
        if ko_ban.elapsed >= ko_ban.duration {
            tracker.active_ko_banner = None;
        }
    }
    if !matches!(match_res.match_state.phase, MatchPhase::GoalCelebration { .. }) {
        tracker.active_core_explosion = None;
    } else if let Some(ref mut cexp) = tracker.active_core_explosion {
        cexp.elapsed += dt;
        if cexp.elapsed >= cexp.duration {
            tracker.active_core_explosion = None;
        }
    }
    tracker.active_ko_explosions.retain_mut(|kexp| {
        kexp.elapsed += dt;
        kexp.elapsed < kexp.duration
    });
    for t in &mut tracker.barrier_shatter_timers {
        *t = (*t - dt).max(0.0);
    }

    let ms = &match_res.match_state;
    let total = ms.events.len();
    if total > tracker.seen_events {
        for ev in &ms.events[tracker.seen_events..] {
            let pos = ev.world_pos.unwrap_or(ms.arena.core.pos);
            match ev.tag {
                EventTag::WindupStarted {
                    card_id,
                    team,
                    slot,
                    tier,
                } => {
                    let caster_st = ms.arena.striker(team, slot);
                    let is_true_ultimate = matches!(
                        card_id,
                        CardId::JulietteCombustionKick
                            | CardId::JulietteFlurry
                            | CardId::JulietteFirePrison
                            | CardId::JulietteSlamDown
                            | CardId::KaiInfernus
                            | CardId::KaiSalvo
                            | CardId::KaiKingsPlan
                            | CardId::DubuWallOfTofu
                            | CardId::DubuTofuFortress
                            | CardId::DubuPinball
                            | CardId::EstelleFanOfIce
                            | CardId::EstelleTrueShot
                            | CardId::EraEvilVortex
                            | CardId::EraSacredVortex
                            | CardId::EraSwarmDestruction
                            | CardId::XBloodGod
                            | CardId::XSlayer
                            | CardId::XIronWall
                    );
                    if tier >= 2 {
                        let move_def = card_def(card_id, CardOwner::Striker(slot));
                        let subtitle = if is_true_ultimate {
                            "SIGNATURE SPECIAL"
                        } else {
                            "SIGNATURE MOVE"
                        };
                        if is_true_ultimate && tracker.super_freeze_cooldown <= 0.0 {
                            tracker.super_freeze_timer = 0.28;
                            tracker.super_freeze_max = 0.28;
                            tracker.super_freeze_cooldown = 7.5;
                            tracker.super_freeze_caster =
                                Some((team, slot, caster_st.id, card_id));
                            tracker.focus_world_pos = Some(vp.to_world(pos));
                            tracker.focus_timer = 0.36;
                            tracker.focus_zoom = 0.91;
                            tracker.active_cut_in = Some(ActiveCutInBanner {
                                team,
                                striker_id: caster_st.id,
                                is_coach: false,
                                category: move_def.category,
                                striker_name: caster_st.name.clone().to_uppercase(),
                                move_name: move_def.name.to_uppercase(),
                                subtitle,
                                elapsed: 0.0,
                                duration: 1.45,
                            });
                        } else if tracker.active_cut_in.is_none() {
                            tracker.active_cut_in = Some(ActiveCutInBanner {
                                team,
                                striker_id: caster_st.id,
                                is_coach: false,
                                category: move_def.category,
                                striker_name: caster_st.name.clone().to_uppercase(),
                                move_name: move_def.name.to_uppercase(),
                                subtitle,
                                elapsed: 0.0,
                                duration: 1.15,
                            });
                        }
                    }
                }
                EventTag::LeapLanded { .. } => {
                    tracker.shake_trauma = (tracker.shake_trauma + 0.38).min(1.0);
                }
                EventTag::ImpactVector {
                    dir_x_mill,
                    dir_y_mill,
                    power,
                    attacker_id: _,
                } => {
                    let dir = Vec2::new(dir_x_mill as f32 / 1000.0, dir_y_mill as f32 / 1000.0)
                        .normalize_or(Vec2::X);
                    let p_f = power as f32;
                    let kick = (p_f / 440.0).clamp(0.18, 1.25) * 95.0;
                    tracker.cam_vel += -dir * kick;
                    if p_f >= 480.0 {
                        tracker.focus_world_pos = Some(vp.to_world(pos));
                        tracker.focus_timer = tracker.focus_timer.max(0.22);
                        tracker.focus_zoom = tracker.focus_zoom.min(0.95);
                    }
                }
                EventTag::Goal => {
                    tracker.shake_trauma = 0.45;
                    tracker.impact_freeze_timer = 0.36;
                    tracker.ceremony_slow_timer = tracker.ceremony_slow_timer.max(0.32);
                    let goal_pos = ms
                        .arena
                        .last_goal_info
                        .as_ref()
                        .map(|g| g.goal_pos)
                        .unwrap_or(pos);
                    let inward_dir = Vec2::new(if goal_pos.x < 0.0 { 1.0 } else { -1.0 }, 0.0);
                    let (scoring_team, scorer_id) = ms
                        .arena
                        .last_goal_info
                        .as_ref()
                        .map(|g| (g.scoring_team, g.scorer_id))
                        .unwrap_or((TeamSide::Player, StrikerId::Juliette));
                    let scoring_col = if scoring_team == TeamSide::Player {
                        ACCENT_CLUB
                    } else {
                        ACCENT_RIVAL
                    };
                    tracker.active_core_explosion = Some(ActiveCoreExplosion {
                        goal_pos,
                        inward_dir,
                        scoring_team,
                        scorer_id,
                        elapsed: 0.0,
                        duration: 1.15,
                    });
                    tracker.focus_world_pos = Some(vp.to_world(goal_pos));
                    tracker.focus_timer = tracker.focus_timer.max(0.90);
                    tracker.focus_zoom = tracker.focus_zoom.min(0.91);
                    tracker.active_ceremony_banner = None;
                    tracker.active_ko_banner = None;
                    spawn_animated_vfx_sprite(
                        &mut commands,
                        &pixel_assets,
                        &vp,
                        VfxAtlasKind::CeremonyTelegraphs,
                        0,
                        4,
                        goal_pos,
                        118.0,
                        0.55,
                        0.0,
                        0.0,
                        false,
                        7.08,
                        0.80,
                        Color::WHITE,
                        true,
                    );
                    spawn_animated_vfx_sprite(
                        &mut commands,
                        &pixel_assets,
                        &vp,
                        VfxAtlasKind::SlashesImpacts,
                        14,
                        1,
                        goal_pos,
                        104.0,
                        0.44,
                        0.0,
                        0.0,
                        false,
                        7.04,
                        0.62,
                        scoring_col,
                        true,
                    );
                }
                EventTag::Knockout => {
                    tracker.shake_trauma = 0.48;
                    tracker.ceremony_slow_timer = tracker.ceremony_slow_timer.max(0.30);
                    let raw_ko = ms
                        .arena
                        .last_ko_info
                        .as_ref()
                        .map(|k| k.ko_pos)
                        .unwrap_or(pos);
                    let d_left = (raw_ko.x + ARENA_HALF_W).abs();
                    let d_right = (ARENA_HALF_W - raw_ko.x).abs();
                    let d_bot = (raw_ko.y + ARENA_HALF_H).abs();
                    let d_top = (ARENA_HALF_H - raw_ko.y).abs();
                    let (rail_pos, wall_normal) =
                        if d_left <= d_right && d_left <= d_bot && d_left <= d_top {
                            (
                                Vec2::new(-ARENA_HALF_W, raw_ko.y.clamp(-ARENA_HALF_H, ARENA_HALF_H)),
                                Vec2::X,
                            )
                        } else if d_right <= d_bot && d_right <= d_top {
                            (
                                Vec2::new(ARENA_HALF_W, raw_ko.y.clamp(-ARENA_HALF_H, ARENA_HALF_H)),
                                Vec2::NEG_X,
                            )
                        } else if d_bot <= d_top {
                            (
                                Vec2::new(raw_ko.x.clamp(-ARENA_HALF_W, ARENA_HALF_W), -ARENA_HALF_H),
                                Vec2::Y,
                            )
                        } else {
                            (
                                Vec2::new(raw_ko.x.clamp(-ARENA_HALF_W, ARENA_HALF_W), ARENA_HALF_H),
                                Vec2::NEG_Y,
                            )
                        };
                    let (attacker_team, attacker_id) = ms
                        .arena
                        .last_ko_info
                        .as_ref()
                        .map(|k| (k.attacker_team, k.attacker_id))
                        .unwrap_or((TeamSide::Player, StrikerId::Juliette));
                    tracker.active_ko_explosions.push(ActiveKoExplosion {
                        ko_pos: rail_pos,
                        wall_normal,
                        attacker_team,
                        attacker_id,
                        elapsed: 0.0,
                        duration: 0.90,
                    });
                    tracker.focus_world_pos = Some(vp.to_world(rail_pos));
                    tracker.focus_timer = tracker.focus_timer.max(0.75);
                    tracker.focus_zoom = tracker.focus_zoom.min(0.92);
                    if let Some(info) = ms.arena.last_ko_info.clone() {
                        tracker.active_ko_banner = Some(ActiveKoBanner {
                            info,
                            elapsed: 0.0,
                            duration: 2.25,
                        });
                    }
                    let in_ang = wall_normal.y.atan2(wall_normal.x);
                    spawn_animated_vfx_sprite(
                        &mut commands,
                        &pixel_assets,
                        &vp,
                        VfxAtlasKind::CeremonyTelegraphs,
                        4,
                        4,
                        rail_pos + wall_normal * 12.0,
                        112.0,
                        0.52,
                        in_ang,
                        0.0,
                        false,
                        7.18,
                        0.78,
                        Color::WHITE,
                        true,
                    );
                }
                EventTag::EnergyBurst => {
                    tracker.shake_trauma = (tracker.shake_trauma + 0.45).min(1.0);
                }
                EventTag::BarrierBroken => {
                    let broken_team = if pos.x < 0.0 {
                        TeamSide::Player
                    } else {
                        TeamSide::Opponent
                    };
                    let team_col = if broken_team == TeamSide::Player {
                        ACCENT_CLUB
                    } else {
                        ACCENT_RIVAL
                    };
                    let barriers_down = ms.arena.are_barriers_down(broken_team);

                    if let Some((b_idx, _)) = ms
                        .arena
                        .barriers
                        .iter()
                        .enumerate()
                        .min_by(|(_, a), (_, b)| {
                            a.pos
                                .distance_squared(pos)
                                .partial_cmp(&b.pos.distance_squared(pos))
                                .unwrap_or(std::cmp::Ordering::Equal)
                        })
                    {
                        if b_idx < tracker.barrier_shatter_timers.len() {
                            tracker.barrier_shatter_timers[b_idx] = 0.45;
                        }
                    }

                    if barriers_down {
                        tracker.impact_freeze_timer = tracker.impact_freeze_timer.max(0.10);
                        tracker.ceremony_slow_timer = tracker.ceremony_slow_timer.max(0.10);
                        tracker.shake_trauma = (tracker.shake_trauma + 0.28).min(1.0);
                        spawn_animated_vfx_sprite(
                            &mut commands,
                            &pixel_assets,
                            &vp,
                            VfxAtlasKind::CeremonyTelegraphs,
                            1,
                            2,
                            pos,
                            86.0,
                            0.38,
                            0.0,
                            0.0,
                            false,
                            6.6,
                            0.72,
                            team_col,
                            false,
                        );
                    } else {
                        tracker.impact_freeze_timer = tracker.impact_freeze_timer.max(0.04);
                        tracker.shake_trauma = (tracker.shake_trauma + 0.15).min(1.0);
                        spawn_animated_vfx_sprite(
                            &mut commands,
                            &pixel_assets,
                            &vp,
                            VfxAtlasKind::CeremonyTelegraphs,
                            1,
                            2,
                            pos,
                            72.0,
                            0.32,
                            0.0,
                            0.1,
                            false,
                            6.6,
                            0.68,
                            team_col,
                            false,
                        );
                    }
                }
                EventTag::CoreStrike => {
                    if ev.message.contains("SAVE") {
                        tracker.shake_trauma = (tracker.shake_trauma + 0.18).min(1.0);
                    }
                }
                EventTag::HeavyHit => {
                    let is_big = ev.message.contains("SMASH") || ev.message.contains("INTERRUPTED");
                    tracker.shake_trauma =
                        (tracker.shake_trauma + if is_big { 0.34 } else { 0.12 }).min(1.0);
                }
                EventTag::ClutchEvade => {
                    spawn_animated_vfx_sprite(
                        &mut commands,
                        &pixel_assets,
                        &vp,
                        VfxAtlasKind::CeremonyTelegraphs,
                        9,
                        1,
                        pos,
                        74.0,
                        0.28,
                        0.0,
                        3.5,
                        false,
                        6.5,
                        0.78,
                        Color::srgb(0.42, 0.92, 1.0),
                        false,
                    );
                }
                EventTag::Info => {
                    if ev.message.contains("ICE SHATTER") {
                        tracker.shake_trauma = (tracker.shake_trauma + 0.38).min(1.0);
                    } else if ev.message.contains("STAGGERED") || ev.message.contains("WALL SLAM") {
                        tracker.shake_trauma = (tracker.shake_trauma + 0.32).min(1.0);
                    }
                }
                EventTag::FireExplosion { .. } => {
                    tracker.shake_trauma = (tracker.shake_trauma + 0.26).min(1.0);
                }
                EventTag::IgnitionErupted { .. } => {
                    tracker.shake_trauma = (tracker.shake_trauma + 0.14).min(1.0);
                }
                EventTag::ProjectileSplit { .. } => {}
                EventTag::PressureBreakdown { .. } => {
                    tracker.shake_trauma = (tracker.shake_trauma + 0.14).min(1.0);
                }
                EventTag::KingsPlanActivated { .. } => {}
                EventTag::Card => {
                    let parsed = ev
                        .message
                        .strip_prefix("[You] Coach plays ")
                        .map(|rest| (TeamSide::Player, rest))
                        .or_else(|| {
                            ev.message
                                .strip_prefix("[Rival] Coach plays ")
                                .map(|rest| (TeamSide::Opponent, rest))
                        });
                    if let Some((team, rest)) = parsed {
                        let move_name = rest.split(" -> ").next().unwrap_or(rest).trim();
                        let can_show = tracker
                            .active_cut_in
                            .as_ref()
                            .is_none_or(|c| c.subtitle != "SIGNATURE SPECIAL");
                        if can_show && !move_name.is_empty() {
                            tracker.active_cut_in = Some(ActiveCutInBanner {
                                team,
                                striker_id: StrikerId::Juliette,
                                is_coach: true,
                                category: os_core::CardCategory::CoachTactic,
                                striker_name: if team == TeamSide::Player {
                                    "CLUB COACH"
                                } else {
                                    "RIVAL COACH"
                                }
                                .to_string(),
                                move_name: move_name.to_uppercase(),
                                subtitle: "COACH TACTIC",
                                elapsed: 0.0,
                                duration: 1.35,
                            });
                        }
                    }
                }
                EventTag::AbilityCast(_) => {}
                EventTag::PowerOrb => {}
                EventTag::BurnCombust { .. } => {
                    tracker.shake_trauma = (tracker.shake_trauma + 0.24).min(1.0);
                }
                EventTag::CounterTriggered { .. } => {}
                EventTag::StanceSwitched { .. } => {}
                EventTag::ResonanceDetonated { .. } => {
                    tracker.shake_trauma = (tracker.shake_trauma + 0.28).min(1.0);
                }
            }
        }
        tracker.seen_events = total;
    }

    // Hold VFX & starbursts on-screen during hitstop / impact-freeze so humans can actually read the hit
    let vfx_dt = if ms.arena.hitstop_remaining > 0.0 || tracker.impact_freeze_timer > 0.0 {
        dt * 0.16
    } else if tracker.super_freeze_timer > 0.0 {
        dt * 0.35
    } else {
        dt
    };

    for (ent, vfx, _tf) in &mut vfx_q {
        let _ = vfx;
        commands.entity(ent).despawn();
    }

    for (ent, mut vs, mut tf, mut sp) in &mut vfx_sprite_q {
        vs.elapsed += if vs.ignore_hitstop { dt } else { vfx_dt };
        if vs.elapsed >= vs.duration {
            commands.entity(ent).despawn();
            continue;
        }
        let prog = (vs.elapsed / vs.duration).clamp(0.0, 1.0);
        if vs.frame_count > 1 {
            let step = ((prog * vs.frame_count as f32) as usize).min(vs.frame_count - 1);
            if let Some(atlas) = sp.texture_atlas.as_mut() {
                atlas.index = (vs.start_frame + step).min(vs.max_frame_idx);
            }
        }
        let pop_scale = if prog < 0.20 {
            0.78 + (prog / 0.20) * 0.30
        } else {
            1.08 - ((prog - 0.20) / 0.80) * 0.08
        };
        let fade = if prog > 0.66 {
            1.0 - (prog - 0.66) / 0.34
        } else {
            1.0
        };
        let wp = vp.to_world(vs.arena_pos);
        tf.translation = Vec3::new(wp.x, wp.y, vs.z_layer);
        tf.rotation = Quat::from_rotation_z(vs.angle + vs.spin_vel * vs.elapsed);
        sp.flip_x = vs.flip_x;
        sp.custom_size = Some(Vec2::splat(vs.base_size * vp.scale * pop_scale));
        sp.color = vs.tint.with_alpha((vs.base_alpha * fade).clamp(0.0, 1.0));
    }

    for (ent, mut g, mut tf, mut sp) in &mut ghost_q {
        g.elapsed += vfx_dt;
        if g.elapsed >= g.duration {
            commands.entity(ent).despawn();
            continue;
        }
        let alpha = (1.0 - g.elapsed / g.duration).clamp(0.0, 1.0) * 0.50;
        let wp = vp.to_world(g.arena_pos);
        tf.translation = Vec3::new(wp.x, wp.y, 4.6);
        sp.flip_x = g.flip_x;
        sp.custom_size = Some(Vec2::splat(g.world_size));
        sp.color = g.base_color.with_alpha(alpha);
    }

    // Dynamic broadcast camera focus & zoom (snaps cleanly back to 1.0 in Huddle/Editor/Modals)
    let in_menu_or_lab = editor.open
        || matches!(ms.phase, MatchPhase::CoachHuddle)
        || match_res.setup_open
        || match_res.draft_open
        || match_res.sim_speed == SimSpeed::Instant;
    let (target_zoom, target_pan) = if in_menu_or_lab {
        (1.0, Vec2::ZERO)
    } else if matches!(ms.phase, MatchPhase::GoalCelebration { .. }) {
        if let Some(ref ginfo) = ms.arena.last_goal_info {
            let scorer_pos = ms.arena.striker(ginfo.scoring_team, ginfo.scorer_slot).pos;
            let focus_arena = ginfo.goal_pos.lerp(scorer_pos, 0.42);
            let focus_w = vp.to_world(focus_arena) - vp.center;
            (0.85, (focus_w * 0.45).clamp_length_max(180.0))
        } else {
            (0.88, Vec2::ZERO)
        }
    } else if tracker.focus_timer > 0.0 {
        let z = tracker.focus_zoom.clamp(0.84, 1.0);
        let p = tracker
            .focus_world_pos
            .map(|w| ((w - vp.center) * (1.0 - z).max(0.18) * 1.35).clamp_length_max(165.0))
            .unwrap_or(Vec2::ZERO);
        (z, p)
    } else {
        (1.0, Vec2::ZERO)
    };
    let lerp_t = (dt * if in_menu_or_lab { 14.0 } else { 7.5 }).clamp(0.0, 1.0);
    tracker.current_zoom += (target_zoom - tracker.current_zoom) * lerp_t;
    let cur_pan = tracker.current_pan;
    tracker.current_pan += (target_pan - cur_pan) * lerp_t;

    if tracker.shake_trauma > 0.0 {
        tracker.shake_trauma = (tracker.shake_trauma - dt * 2.2).max(0.0);
    }
    // Critically-damped directional camera kick spring
    let spring_force = -280.0 * tracker.cam_offset - 22.0 * tracker.cam_vel;
    let c_vel = tracker.cam_vel + spring_force * dt;
    let c_off = (tracker.cam_offset + c_vel * dt).clamp_length_max(14.0);
    tracker.cam_vel = c_vel;
    tracker.cam_offset = c_off;

    let t = time.elapsed_secs();
    let shake_px = tracker.shake_trauma * tracker.shake_trauma * 8.5;
    for (mut cam_tf, mut proj) in &mut cam_q {
        if let Projection::Orthographic(ref mut ortho) = *proj {
            ortho.scale = tracker.current_zoom;
        }
        let jx = if shake_px > 0.1 {
            (t * 53.0).sin() * shake_px
        } else {
            0.0
        };
        let jy = if shake_px > 0.1 {
            (t * 67.0).cos() * shake_px
        } else {
            0.0
        };
        cam_tf.translation.x = tracker.current_pan.x + tracker.cam_offset.x + jx;
        cam_tf.translation.y = tracker.current_pan.y + tracker.cam_offset.y + jy;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use os_core::{all_strikers, archetype_cards_for_path};
    use std::collections::HashSet;

    #[test]
    fn every_striker_move_has_unique_valid_choreography() {
        for striker in all_strikers() {
            let mut seen_frames = HashSet::new();
            let mut move_count = 0usize;
            for path in 0..3 {
                for cid in archetype_cards_for_path(striker, path) {
                    let ch = move_choreography_for_caster(cid, Some(striker));
                    for (r, c) in ch.frames {
                        assert!(
                            r < 10 && c < 4,
                            "{:?} move {:?} has out-of-range sprite cell ({}, {})",
                            striker,
                            cid,
                            r,
                            c
                        );
                    }
                    assert!(
                        (12..=15).contains(&ch.beam_idx),
                        "{:?} move {:?} has invalid beam_idx {}",
                        striker,
                        cid,
                        ch.beam_idx
                    );
                    assert!(
                        (8..=11).contains(&ch.telegraph_idx),
                        "{:?} move {:?} has invalid telegraph_idx {}",
                        striker,
                        cid,
                        ch.telegraph_idx
                    );
                    assert!(
                        seen_frames.insert(ch.frames),
                        "{:?} reuses identical keyframe sequence {:?} on move {:?}",
                        striker,
                        ch.frames,
                        cid
                    );
                    move_count += 1;
                }
            }
            let expected_count: usize = (0..3)
                .map(|path| archetype_cards_for_path(striker, path).len())
                .sum();
            assert!(
                (12..=15).contains(&expected_count),
                "{:?} has unexpected archetype move count {}",
                striker,
                expected_count
            );
            assert_eq!(
                move_count, expected_count,
                "{:?} must check all {} archetype moves",
                striker, expected_count
            );
        }
    }

    #[test]
    fn every_card_resolves_distinct_styled_telegraph() {
        let mut used_styles = HashSet::new();
        for &cid in CardId::ALL_BUILTINS {
            let (style, pri, sec) = telegraph_visual_for_card(cid, None);
            used_styles.insert(style.id());
            let p = pri.to_srgba();
            let s = sec.to_srgba();
            assert!(
                p.red + p.green + p.blue > 0.05 && s.red + s.green + s.blue > 0.05,
                "Card {:?} returned near-black telegraph palette",
                cid
            );
        }
        assert_eq!(
            used_styles.len(),
            7,
            "All 7 TelegraphStyle motifs must be represented across CardId::ALL_BUILTINS"
        );
    }
}
