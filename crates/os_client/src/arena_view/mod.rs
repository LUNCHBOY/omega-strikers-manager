pub mod cast_vfx;
pub mod lab_gizmos;
pub mod striker_sync;
pub mod telegraph_primitives;
pub mod telegraphs;
pub mod world_sync;

pub use striker_sync::{sync_arena_pucks_and_popups, sync_sideline_coaches};
pub use world_sync::sync_arena_world_and_gizmos;

#[allow(unused_imports)]
use {cast_vfx::*, lab_gizmos::*, telegraph_primitives::*, telegraphs::*};

#[allow(unused_imports)]
use std::f32::consts::TAU;

use bevy::prelude::*;
#[allow(unused_imports)]
use os_core::{
    card_def, read_db, BeamStyle, CardEffect, CardId, CardOwner, CoachCommandKind, CoachEmote,
    CoachGender, MatchPhase, MoveTarget, RoleSlot, StatusKind, StrikerId, TeamSide, ARENA_HALF_H,
    ARENA_HALF_W, CORE_RADIUS, GOAL_GATE_UNLOCK_DELAY, GOAL_HALF_H,
};

use crate::pixel_art::PixelArtAssets;
use crate::state::MatchResource;
use crate::theme::{
    UiFonts, ACCENT_CLUB, ACCENT_EMERALD, ACCENT_GOLD, ACCENT_RIVAL, ACCENT_VIOLET, INK_BLACK,
    PAPER_BG,
};
use crate::vfx;

#[derive(Resource, Clone, Copy)]
pub struct PitchViewport {
    pub center: Vec2,
    pub scale: f32,
}

/// Ratio of outer pixel-art stadium canvas (`576x324`) to inner playable court (`480x270`).
pub const STADIUM_PAD: f32 = 1.20;
/// Ratio of outer pixel-art rooftop deck (`768x432`) to inner playable court (`480x270`).
pub const OUTER_DECK_PAD: f32 = 1.60;
pub const HUD_BOTTOM_DOCK_H: f32 = 132.0;
pub const HUD_TOPBAR_H: f32 = 60.0;

impl Default for PitchViewport {
    fn default() -> Self {
        Self {
            center: Vec2::new(0.0, 82.0),
            scale: 0.52,
        }
    }
}

impl PitchViewport {
    pub fn to_world(self, arena_pos: Vec2) -> Vec2 {
        self.center + arena_pos * self.scale
    }

    pub fn to_arena(self, world_pos: Vec2) -> Vec2 {
        (world_pos - self.center) / self.scale.max(0.001)
    }
}

#[derive(Component)]
pub struct StadiumOuterDeck;

#[derive(Component)]
pub struct PitchBackdrop;

#[derive(Component)]
pub struct CoreMeshMarker;

#[derive(Component)]
pub struct StrikerPuck {
    pub team: TeamSide,
    pub role: RoleSlot,
}

#[derive(Component)]
pub struct StrikerAnimState {
    pub current_id: Option<StrikerId>,
    pub prev_strikes: u32,
    pub prev_casts: u32,
    pub prev_hitstun: f32,
    pub prev_kb_speed: f32,
    pub prev_last_hit_age: f32,
    pub basic_strike_timer: f32,
    pub ability_anim_timer: f32,
    pub ability_anim_duration: f32,
    pub active_ability_card: Option<os_core::CardId>,
    pub hit_flash_timer: f32,
    pub afterimage_timer: f32,
    pub anim_clock: f32,
}

impl Default for StrikerAnimState {
    fn default() -> Self {
        Self {
            current_id: None,
            prev_strikes: 0,
            prev_casts: 0,
            prev_hitstun: 0.0,
            prev_kb_speed: 0.0,
            prev_last_hit_age: 99.0,
            basic_strike_timer: 0.0,
            ability_anim_timer: 0.0,
            ability_anim_duration: 0.64,
            active_ability_card: None,
            hit_flash_timer: 0.0,
            afterimage_timer: 0.0,
            anim_clock: 0.0,
        }
    }
}

/// Returns `true` only when a Striker has actively lost steering/action control
/// (active hitstun, Frozen, or Grappled) and is not executing an active dash, leap,
/// or uncancellable windup.
pub fn has_lost_character_control(st: &os_core::StrikerEntity) -> bool {
    if st.is_ko()
        || st.active_leap.is_some()
        || st.active_dash.is_some()
        || (st.windup_card.is_some()
            && (st.has_status(StatusKind::Unstoppable) || st.is_uncancellable_force_palm()))
    {
        return false;
    }
    let cc_locked = !st.has_status(StatusKind::Unstoppable)
        && (st.has_status(StatusKind::Frozen) || st.has_status(StatusKind::Grappled));
    st.hitstun_timer > 0.0 || cc_locked
}

#[derive(Component)]
pub struct StrikerSprite;

#[derive(Component)]
pub struct SidelineCoachVisual {
    pub team: TeamSide,
}

#[derive(Component, Default)]
pub struct SidelineCoachAnimState {
    pub walk_clock: f32,
    pub cmd_clock: f32,
    pub emote_clock: f32,
    pub prev_cmd_kind: CoachCommandKind,
    pub prev_emote: Option<CoachEmote>,
    pub prev_gender: Option<CoachGender>,
}

#[derive(Component)]
pub struct SidelineCoachSprite;

#[derive(Component)]
pub struct SidelineCoachEmoteBubble;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum SidelineCoachGroundPart {
    Shadow,
    RingOuter,
    RingInner,
}

#[derive(Component)]
pub struct CoachMoveWaypoint;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum StrikerGroundPart {
    Shadow,
    RingOuter,
    RingInner,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum StrikerBarPart {
    Shadow,
    Rim,
    Bg,
    StaggerFill,
    GuardFill,
    StaminaFill,
}

const MAX_STATUS_SLOTS: usize = 6;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum StrikerStatusPart {
    SlotBg(usize),
    SlotIcon(usize),
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum StrikerStatusText {
    Shadow(usize),
    Count(usize),
}

#[derive(Component)]
pub struct BarrierVisual {
    pub index: usize,
}

#[derive(Component)]
pub struct OrbVisual {
    pub index: usize,
}

#[derive(Component)]
pub struct TransientArenaMesh;

#[derive(Component)]
pub struct TelegraphQuadSlot(pub usize);

const TELEGRAPH_POOL_CAP: usize = 192;

#[derive(Resource)]
#[allow(dead_code)]
pub struct ArenaAssets {
    pub unit_circle: Handle<Mesh>,
    pub unit_rect: Handle<Mesh>,
    pub ink_outline_mat: Handle<ColorMaterial>,
    pub white_core_mat: Handle<ColorMaterial>,
    pub shadow_ellipse_mat: Handle<ColorMaterial>,
    pub court_cutout_mat: Handle<ColorMaterial>,
    pub super_dim_mat: Handle<ColorMaterial>,
    pub ring_club_mat: Handle<ColorMaterial>,
    pub ring_rival_mat: Handle<ColorMaterial>,
    pub ring_gold_mat: Handle<ColorMaterial>,
    pub ring_ko_mat: Handle<ColorMaterial>,
    pub coach_waypoint_mat: Handle<ColorMaterial>,
    pub proj_player_mat: Handle<ColorMaterial>,
    pub proj_rival_mat: Handle<ColorMaterial>,
    pub fire_mat: Handle<ColorMaterial>,
    pub ice_mat: Handle<ColorMaterial>,
    pub butterfly_mat: Handle<ColorMaterial>,
    pub hex_mat: Handle<ColorMaterial>,
    pub dubu_jade_mat: Handle<ColorMaterial>,
    pub beam_white_core_mat: Handle<ColorMaterial>,
    pub core_yellow_mat: Handle<ColorMaterial>,
    pub core_orange_mat: Handle<ColorMaterial>,
    pub core_pink_mat: Handle<ColorMaterial>,
    pub core_cyan_mat: Handle<ColorMaterial>,
    pub tele_juliette_mat: Handle<ColorMaterial>,
    pub tele_dubu_mat: Handle<ColorMaterial>,
    pub tele_kai_mat: Handle<ColorMaterial>,
    pub tele_estelle_mat: Handle<ColorMaterial>,
    pub tele_era_mat: Handle<ColorMaterial>,
    pub tele_x_mat: Handle<ColorMaterial>,
    pub telegraph_pool: Vec<Handle<vfx::AnimeVfxMaterial>>,
    pub telegraph_transforms: Vec<Transform>,
    pub telegraph_cursor: usize,
    pub prev_windup: [Option<(CardId, MoveTarget, Vec2, Vec2)>; 6],
    pub cast_flash: [Option<(CardId, MoveTarget, Vec2, Vec2, f32)>; 6],
}

#[allow(dead_code)]
impl ArenaAssets {
    pub fn striker_telegraph_mat(&self, id: StrikerId) -> Handle<ColorMaterial> {
        match id {
            StrikerId::Juliette => self.tele_juliette_mat.clone(),
            StrikerId::Dubu => self.tele_dubu_mat.clone(),
            StrikerId::Kai => self.tele_kai_mat.clone(),
            StrikerId::Estelle => self.tele_estelle_mat.clone(),
            StrikerId::Era => self.tele_era_mat.clone(),
            StrikerId::X => self.tele_x_mat.clone(),
        }
    }
}

pub fn setup_arena_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut vfx_mats: ResMut<Assets<vfx::AnimeVfxMaterial>>,
    pixel_assets: Res<PixelArtAssets>,
    fonts: Res<UiFonts>,
    match_res: Res<MatchResource>,
) {
    commands.spawn((Camera2d, Msaa::Off));

    let shadow_ellipse_mat = materials.add(Color::srgba(0.02, 0.03, 0.05, 0.65));
    let court_cutout_mat = materials.add(Color::srgba(0.095, 0.118, 0.175, 0.94));
    let clear_cutout_mat = materials.add(Color::NONE);
    let ring_annulus = meshes.add(Annulus::new(0.84, 1.0));
    let super_dim_mat = materials.add(Color::srgba(0.02, 0.03, 0.07, 0.58));
    let ring_club_mat = materials.add(ACCENT_CLUB);
    let ring_rival_mat = materials.add(ACCENT_RIVAL);
    let ring_gold_mat = materials.add(ACCENT_GOLD);
    let ring_ko_mat = materials.add(Color::srgba(0.45, 0.48, 0.56, 0.35));
    let coach_waypoint_mat = materials.add(ACCENT_CLUB.with_alpha(0.85));

    let assets = ArenaAssets {
        unit_circle: meshes.add(Circle::new(1.0)),
        unit_rect: meshes.add(Rectangle::new(1.0, 1.0)),
        ink_outline_mat: materials.add(Color::srgba(0.027, 0.031, 0.051, 0.98)),
        white_core_mat: materials.add(Color::srgba(0.98, 0.97, 0.94, 0.98)),
        shadow_ellipse_mat: shadow_ellipse_mat.clone(),
        court_cutout_mat: court_cutout_mat.clone(),
        super_dim_mat,
        ring_club_mat: ring_club_mat.clone(),
        ring_rival_mat: ring_rival_mat.clone(),
        ring_gold_mat,
        ring_ko_mat,
        coach_waypoint_mat: coach_waypoint_mat.clone(),
        proj_player_mat: materials.add(Color::srgba(0.0, 0.847, 1.0, 0.98)),
        proj_rival_mat: materials.add(Color::srgba(1.0, 0.090, 0.294, 0.98)),
        fire_mat: materials.add(Color::srgba(1.0, 0.23, 0.09, 0.96)),
        ice_mat: materials.add(Color::srgba(0.24, 0.87, 1.0, 0.96)),
        butterfly_mat: materials.add(Color::srgba(0.93, 0.11, 0.43, 0.96)),
        hex_mat: materials.add(Color::srgba(0.61, 0.19, 1.0, 0.96)),
        dubu_jade_mat: materials.add(Color::srgba(0.11, 0.91, 0.71, 0.96)),
        beam_white_core_mat: materials.add(Color::srgba(0.98, 0.97, 0.94, 0.98)),
        core_yellow_mat: materials.add(Color::srgba(1.0, 0.88, 0.12, 0.94)),
        core_orange_mat: materials.add(Color::srgba(0.98, 0.44, 0.12, 0.94)),
        core_pink_mat: materials.add(Color::srgba(0.96, 0.20, 0.50, 0.94)),
        core_cyan_mat: materials.add(Color::srgba(0.0, 0.85, 1.0, 0.94)),
        tele_juliette_mat: materials.add(vfx::striker_visual_identity(StrikerId::Juliette).primary.with_alpha(0.26)),
        tele_dubu_mat: materials.add(vfx::striker_visual_identity(StrikerId::Dubu).primary.with_alpha(0.26)),
        tele_kai_mat: materials.add(vfx::striker_visual_identity(StrikerId::Kai).primary.with_alpha(0.26)),
        tele_estelle_mat: materials.add(vfx::striker_visual_identity(StrikerId::Estelle).primary.with_alpha(0.26)),
        tele_era_mat: materials.add(vfx::striker_visual_identity(StrikerId::Era).primary.with_alpha(0.26)),
        tele_x_mat: materials.add(vfx::striker_visual_identity(StrikerId::X).primary.with_alpha(0.26)),
        telegraph_pool: (0..TELEGRAPH_POOL_CAP)
            .map(|_| {
                vfx_mats.add(vfx::AnimeVfxMaterial {
                    params: Vec4::ZERO,
                    primary_color: LinearRgba::WHITE,
                    secondary_color: LinearRgba::WHITE,
                })
            })
            .collect(),
        telegraph_transforms: Vec::with_capacity(TELEGRAPH_POOL_CAP),
        telegraph_cursor: 0,
        prev_windup: [None; 6],
        cast_flash: [None; 6],
    };

    for (slot_idx, mat_handle) in assets.telegraph_pool.iter().enumerate() {
        commands.spawn((
            Mesh2d(assets.unit_rect.clone()),
            MeshMaterial2d(mat_handle.clone()),
            Transform::from_xyz(0.0, 0.0, 1.8),
            Visibility::Hidden,
            TelegraphQuadSlot(slot_idx),
        ));
    }

    // Seamless pixel-art Ahten rooftop outer apron behind PitchBackdrop
    let mut outer_sprite = Sprite::from_image(pixel_assets.ahten_outer_deck.clone());
    outer_sprite.custom_size = Some(Vec2::new(
        ARENA_HALF_W * 2.0 * OUTER_DECK_PAD,
        ARENA_HALF_H * 2.0 * OUTER_DECK_PAD,
    ));
    commands.spawn((
        outer_sprite,
        Transform::from_xyz(0.0, 0.0, -6.0),
        StadiumOuterDeck,
    ));

    // Pixel-art Ahten City Pitch backdrop (padded 1.20x for outer rooftop stadium apron)
    let mut pitch_sprite = Sprite::from_image(pixel_assets.ahten_pitch.clone());
    pitch_sprite.custom_size = Some(Vec2::new(
        ARENA_HALF_W * 2.0 * STADIUM_PAD,
        ARENA_HALF_H * 2.0 * STADIUM_PAD,
    ));
    commands.spawn((
        pitch_sprite,
        Transform::from_xyz(0.0, 0.0, -5.0),
        PitchBackdrop,
    ));
    let warmup_mat = vfx_mats.add(vfx::AnimeVfxMaterial {
        params: Vec4::new(0.5, 32.0, 16.0, 16.0),
        primary_color: LinearRgba::new(1.0, 0.5, 0.2, 0.02),
        secondary_color: LinearRgba::new(1.0, 0.9, 0.5, 1.0),
    });
    commands.spawn((
        Mesh2d(assets.unit_rect.clone()),
        MeshMaterial2d(warmup_mat),
        Transform::from_xyz(0.0, 0.0, -10.0),
        Visibility::Visible,
    ));

    // Pixel Barriers
    for idx in 0..4 {
        let sprite = Sprite::from_atlas_image(
            pixel_assets.barrier_sheet.clone(),
            TextureAtlas {
                layout: pixel_assets.barrier_layout.clone(),
                index: if idx < 2 { 0 } else { 1 },
            },
        );
        commands.spawn((
            sprite,
            Transform::from_xyz(0.0, 0.0, 2.0),
            BarrierVisual { index: idx },
        ));
    }

    // Pixel Power Orbs
    for idx in 0..3 {
        let sprite = Sprite::from_atlas_image(
            pixel_assets.orb_sheet.clone(),
            TextureAtlas {
                layout: pixel_assets.orb_layout.clone(),
                index: 0,
            },
        );
        commands.spawn((
            sprite,
            Transform::from_xyz(0.0, 0.0, 2.5),
            OrbVisual { index: idx },
        ));
    }

    // Pixel Core
    commands.spawn((
        Sprite::from_atlas_image(
            pixel_assets.core_sheet.clone(),
            TextureAtlas {
                layout: pixel_assets.core_layout.clone(),
                index: 0,
            },
        ),
        Transform::from_xyz(0.0, 0.0, 6.0),
        CoreMeshMarker,
    ));

    // 6 Animated Pixel Strikers (with behind-feet ground ellipse & Persona overhead status plate)
    for s in &match_res.match_state.arena.strikers {
        let fill_col = if s.team == TeamSide::Player {
            ACCENT_CLUB
        } else {
            ACCENT_RIVAL
        };
        let team_ring_mat = if s.team == TeamSide::Player {
            ring_club_mat.clone()
        } else {
            ring_rival_mat.clone()
        };
        commands
            .spawn((
                Transform::from_xyz(0.0, 0.0, 5.0),
                Visibility::Visible,
                StrikerPuck {
                    team: s.team,
                    role: s.role,
                },
                StrikerAnimState {
                    current_id: Some(s.id),
                    ..default()
                },
            ))
            .with_children(|p| {
                // Ground shadow & hurtbox ring strictly BEHIND character boots (world z ~ 1.2..1.4)
                p.spawn((
                    Mesh2d(assets.unit_circle.clone()),
                    MeshMaterial2d(shadow_ellipse_mat.clone()),
                    Transform::from_xyz(0.0, -4.0, -3.8).with_scale(Vec3::new(17.0, 8.0, 1.0)),
                    StrikerGroundPart::Shadow,
                ));
                p.spawn((
                    Mesh2d(ring_annulus.clone()),
                    MeshMaterial2d(team_ring_mat),
                    Transform::from_xyz(0.0, 0.0, -3.7).with_scale(Vec3::new(18.0, 18.0, 1.0)),
                    StrikerGroundPart::RingOuter,
                ));
                p.spawn((
                    Mesh2d(assets.unit_circle.clone()),
                    MeshMaterial2d(clear_cutout_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, -3.6).with_scale(Vec3::new(15.5, 15.5, 1.0)),
                    StrikerGroundPart::RingInner,
                ));

                // Pixel Striker Sprite (world z = 5.2)
                let mut sp = Sprite::from_atlas_image(
                    pixel_assets.striker_sheet(s.id),
                    TextureAtlas {
                        layout: pixel_assets.striker_layout.clone(),
                        index: 0,
                    },
                );
                sp.custom_size = Some(Vec2::splat(52.0));
                p.spawn((sp, Transform::from_xyz(0.0, 4.0, 0.2), StrikerSprite));

                // Overhead Omega Strikers x Persona Stagger/Stamina Status Plate (ABOVE head)
                p.spawn((
                    Sprite::from_color(INK_BLACK, Vec2::new(54.0, 11.0)),
                    Transform::from_xyz(2.0, 42.0, 2.0),
                    StrikerBarPart::Shadow,
                ));
                p.spawn((
                    Sprite::from_color(PAPER_BG, Vec2::new(54.0, 11.0)),
                    Transform::from_xyz(0.0, 44.0, 2.1),
                    StrikerBarPart::Rim,
                ));
                p.spawn((
                    Sprite::from_color(INK_BLACK, Vec2::new(50.0, 7.5)),
                    Transform::from_xyz(0.0, 44.0, 2.2),
                    StrikerBarPart::Bg,
                ));
                p.spawn((
                    Sprite::from_color(fill_col, Vec2::new(48.0, 4.0)),
                    Transform::from_xyz(0.0, 45.2, 2.3),
                    StrikerBarPart::StaggerFill,
                ));
                p.spawn((
                    Sprite::from_color(PAPER_BG, Vec2::new(0.0, 4.0)),
                    Transform::from_xyz(0.0, 45.2, 2.35),
                    StrikerBarPart::GuardFill,
                ));
                p.spawn((
                    Sprite::from_color(ACCENT_GOLD, Vec2::new(48.0, 1.8)),
                    Transform::from_xyz(0.0, 41.9, 2.3),
                    StrikerBarPart::StaminaFill,
                ));

                // Status effect icons + stack counters under the health bar
                for slot in 0..MAX_STATUS_SLOTS {
                    let mut bg = Sprite::from_image(pixel_assets.status_slot_bg.clone());
                    bg.custom_size = Some(Vec2::splat(14.0));
                    p.spawn((
                        bg,
                        Transform::from_xyz(0.0, 30.0, 2.40),
                        Visibility::Hidden,
                        StrikerStatusPart::SlotBg(slot),
                    ));
                    let mut ic = Sprite::from_image(pixel_assets.status_icon(StatusKind::Burn));
                    ic.custom_size = Some(Vec2::splat(11.5));
                    p.spawn((
                        ic,
                        Transform::from_xyz(0.0, 30.0, 2.45),
                        Visibility::Hidden,
                        StrikerStatusPart::SlotIcon(slot),
                    ));
                    p.spawn((
                        Text2d::new(""),
                        TextFont {
                            font: fonts.bold.clone(),
                            font_size: 9.5,
                            ..default()
                        },
                        TextColor(INK_BLACK),
                        Transform::from_xyz(0.0, 30.0, 2.50),
                        Visibility::Hidden,
                        StrikerStatusText::Shadow(slot),
                    ));
                    p.spawn((
                        Text2d::new(""),
                        TextFont {
                            font: fonts.bold.clone(),
                            font_size: 9.5,
                            ..default()
                        },
                        TextColor(PAPER_BG),
                        Transform::from_xyz(0.0, 30.0, 2.55),
                        Visibility::Hidden,
                        StrikerStatusText::Count(slot),
                    ));
                }
            });
    }

    // Sideline Coaches (Player & Rival) at z = 2.68 + subtle edge waypoint ring at z = 2.52
    let waypoint_ring = meshes.add(Annulus::new(0.76, 1.0));
    commands.spawn((
        Mesh2d(waypoint_ring),
        MeshMaterial2d(coach_waypoint_mat),
        Transform::from_xyz(0.0, 0.0, 2.52).with_scale(Vec3::splat(22.0)),
        Visibility::Hidden,
        CoachMoveWaypoint,
    ));

    let init_gender = match_res.match_state.arena.player_coach_gender;
    for coach_team in [TeamSide::Player, TeamSide::Opponent] {
        let team_ring_mat = if coach_team == TeamSide::Player {
            ring_club_mat.clone()
        } else {
            ring_rival_mat.clone()
        };
        commands
            .spawn((
                Transform::from_xyz(0.0, 0.0, 2.68),
                Visibility::Visible,
                SidelineCoachVisual { team: coach_team },
                SidelineCoachAnimState {
                    prev_gender: Some(init_gender),
                    ..default()
                },
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh2d(assets.unit_circle.clone()),
                    MeshMaterial2d(shadow_ellipse_mat.clone()),
                    Transform::from_xyz(0.0, -4.0, -0.18).with_scale(Vec3::new(14.0, 6.5, 1.0)),
                    SidelineCoachGroundPart::Shadow,
                ));
                p.spawn((
                    Mesh2d(ring_annulus.clone()),
                    MeshMaterial2d(team_ring_mat),
                    Transform::from_xyz(0.0, 0.0, -0.14).with_scale(Vec3::new(15.0, 15.0, 1.0)),
                    SidelineCoachGroundPart::RingOuter,
                ));
                p.spawn((
                    Mesh2d(assets.unit_circle.clone()),
                    MeshMaterial2d(clear_cutout_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, -0.10).with_scale(Vec3::new(12.8, 12.8, 1.0)),
                    SidelineCoachGroundPart::RingInner,
                ));

                let mut sp = Sprite::from_atlas_image(
                    pixel_assets.coach_sheet(coach_team, init_gender),
                    TextureAtlas {
                        layout: pixel_assets.coach_layout.clone(),
                        index: 0,
                    },
                );
                sp.custom_size = Some(Vec2::splat(48.0));
                p.spawn((sp, Transform::from_xyz(0.0, 10.0, 0.0), SidelineCoachSprite));

                let mut bubble = Sprite::from_atlas_image(
                    pixel_assets.coach_emote_bubbles.clone(),
                    TextureAtlas {
                        layout: pixel_assets.coach_emote_bubble_layout.clone(),
                        index: 0,
                    },
                );
                bubble.custom_size = Some(Vec2::splat(36.0));
                p.spawn((
                    bubble,
                    Transform::from_xyz(0.0, 32.0, 0.45),
                    Visibility::Hidden,
                    SidelineCoachEmoteBubble,
                ));
            });
    }

    commands.insert_resource(assets);
}

pub fn update_pitch_viewport(
    windows: Query<&Window>,
    editor: Res<crate::editor::EditorState>,
    _match_res: Res<MatchResource>,
    mut vp: ResMut<PitchViewport>,
    mut backdrop: Query<(&mut Transform, &mut Sprite), With<PitchBackdrop>>,
    mut outer_deck: Query<(&mut Transform, &mut Sprite), (With<StadiumOuterDeck>, Without<PitchBackdrop>)>,
) {
    let Ok(win) = windows.get_single() else {
        return;
    };
    let w = win.width().max(800.0);
    let h = win.height().max(600.0);

    let (top_ui, bottom_ui, left_ui, right_ui) = if editor.open {
        (44.0, 12.0, 296.0, 366.0)
    } else {
        (HUD_TOPBAR_H, HUD_BOTTOM_DOCK_H, 0.0, 0.0)
    };
    let margin = 0.0;

    let avail_w = (w - left_ui - right_ui - margin * 2.0).max(240.0);
    let avail_h = (h - top_ui - bottom_ui - margin * 2.0).max(160.0);

    let (scale_x, scale_y) = if editor.open {
        const SAFE_W: f32 = ARENA_HALF_W * 2.0 * 1.155;
        const SAFE_H: f32 = ARENA_HALF_H * 2.0 * 1.16;
        (avail_w / SAFE_W, avail_h / SAFE_H)
    } else {
        (
            (avail_w * 0.8225) / (ARENA_HALF_W * 2.0 * STADIUM_PAD),
            avail_h / (ARENA_HALF_H * 2.0 * 1.145),
        )
    };
    let scale = scale_x.min(scale_y);

    let center_ui_x = left_ui + (w - left_ui - right_ui) * 0.5;
    let center_ui_y = top_ui + (h - top_ui - bottom_ui) * 0.5;
    let world_cx = center_ui_x - w * 0.5;
    let world_cy = h * 0.5 - center_ui_y;

    vp.center = Vec2::new(world_cx, world_cy);
    vp.scale = scale;

    for (mut tf, mut sp) in &mut outer_deck {
        let base_w = ARENA_HALF_W * 2.0 * OUTER_DECK_PAD * scale;
        let base_h = ARENA_HALF_H * 2.0 * OUTER_DECK_PAD * scale;
        let cover = (w / base_w).max(avail_h / base_h).max(1.0);
        tf.translation = Vec3::new(vp.center.x, vp.center.y, -6.0);
        sp.custom_size = Some(Vec2::new(base_w * cover, base_h * cover));
    }

    for (mut tf, mut sp) in &mut backdrop {
        tf.translation = Vec3::new(vp.center.x, vp.center.y, -5.0);
        sp.custom_size = Some(Vec2::new(
            ARENA_HALF_W * 2.0 * STADIUM_PAD * scale,
            ARENA_HALF_H * 2.0 * STADIUM_PAD * scale,
        ));
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use os_core::{ArenaState, SAFE_CORNERS};

    fn sample_pitch_rgb(img: &image::RgbaImage, ax: f32, ay: f32) -> [u8; 3] {
        let (w, h) = img.dimensions();
        let half_w = ARENA_HALF_W * STADIUM_PAD;
        let half_h = ARENA_HALF_H * STADIUM_PAD;
        let u = ((ax + half_w) / (half_w * 2.0)).clamp(0.0, 0.9999);
        let v = ((half_h - ay) / (half_h * 2.0)).clamp(0.0, 0.9999);
        let px = (u * w as f32).floor() as u32;
        let py = (v * h as f32).floor() as u32;
        let p = img.get_pixel(px.min(w - 1), py.min(h - 1));
        [p[0], p[1], p[2]]
    }

    #[test]
    fn ahten_pitch_pixels_match_gameplay_space_landmarks() {
        let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let pitch_path = manifest
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace root")
            .join("assets")
            .join("arena")
            .join("ahten_pitch.png");
        let img = image::open(&pitch_path)
            .unwrap_or_else(|e| panic!("open {:?}: {}", pitch_path, e))
            .to_rgba8();
        assert_eq!(img.dimensions(), (2304, 1296));

        // 1. Goal pockets at (-830, 0) & (+830, 0) match Cyan & Crimson-Magenta
        let l_goal = sample_pitch_rgb(&img, -830.0, 0.0);
        assert!(
            l_goal[2] > 180 && l_goal[1] > 150 && l_goal[0] < 80,
            "Expected Cyan left goal pocket at (-830, 0), got {:?}",
            l_goal
        );
        let r_goal = sample_pitch_rgb(&img, 830.0, 0.0);
        assert!(
            r_goal[0] > 200 && r_goal[1] < 90,
            "Expected Crimson-Magenta right goal pocket at (+830, 0), got {:?}",
            r_goal
        );

        // 2. Non-goal side walls & top/bottom KO walls hit the Golden-Amber KO force-rail
        for (ax, ay) in [
            (-812.0_f32, 280.0_f32),
            (-812.0, -280.0),
            (812.0, 280.0),
            (812.0, -280.0),
            (0.0, 460.0),
            (0.0, -460.0),
        ] {
            let p = sample_pitch_rgb(&img, ax, ay);
            assert!(
                p[0] > 200 && p[1] > 110 && p[2] < 180,
                "Expected Golden-Amber KO force-rail at ({}, {}), got {:?}",
                ax,
                ay,
                p
            );
        }

        // 3. All 4 SAFE_CORNERS are open flat medium steel-slate court turf (zero corner bumpers)
        for corner in SAFE_CORNERS {
            let p = sample_pitch_rgb(&img, corner.x, corner.y);
            assert!(
                p[0] < 90 && p[1] < 110 && p[2] < 135 && p[2] > p[0],
                "Expected open steel-slate turf at Safe Corner {:?}, got {:?}",
                corner,
                p
            );
        }

        // 4. Center seam, Power Orb emitter pads & Curved Goalie Creases align 1:1
        let center_line = sample_pitch_rgb(&img, 0.0, 180.0);
        assert!(
            center_line == [48, 65, 88],
            "Expected clean center seam at (0, 180), got {:?}",
            center_line
        );
        let arena = ArenaState::new([StrikerId::Juliette; 3], [StrikerId::X; 3]);
        for orb in &arena.orbs {
            let gold_center = sample_pitch_rgb(&img, orb.pos.x, orb.pos.y);
            assert!(
                gold_center[0] > 200 && gold_center[1] > 160 && gold_center[2] < 100,
                "Expected gold Orb pad center at {:?}, got {:?}",
                orb.pos,
                gold_center
            );
        }
        let l_crease = sample_pitch_rgb(&img, -680.0, 0.0);
        let r_crease = sample_pitch_rgb(&img, 680.0, 0.0);
        assert!(
            l_crease[2] > l_crease[0] + 25 && r_crease[0] > r_crease[1],
            "Expected Cobalt left crease {:?} & Plum-Slate right crease {:?}",
            l_crease,
            r_crease
        );

        // 5. Exact pixel transitions across all 4 walls and STADIUM_PAD viewport mapping
        let wall_transitions = [
            ((-796.0_f32, 260.0_f32), (-806.0_f32, 260.0_f32), "left"),
            ((796.0, 260.0), (806.0, 260.0), "right"),
            ((0.0, 446.0), (0.0, 456.0), "top"),
            ((0.0, -446.0), (0.0, -456.0), "bottom"),
        ];
        let is_court_surface = |p: [u8; 3]| -> bool {
            let is_turf = p == [66, 87, 114]
                || p == [56, 75, 100]
                || p == [54, 72, 96]
                || p == [44, 60, 82];
            let is_left_crease = p[2] > p[0].saturating_add(20) && p[0] >= 40 && p[0] <= 80 && p[1] <= 95;
            let is_right_crease = p[0] > p[1] && p[2] > p[1] && p[0] >= 60 && p[0] <= 105;
            is_turf || is_left_crease || is_right_crease
        };
        for (inside_pt, outside_pt, label) in wall_transitions {
            let p_in = sample_pitch_rgb(&img, inside_pt.0, inside_pt.1);
            let p_out = sample_pitch_rgb(&img, outside_pt.0, outside_pt.1);
            assert!(
                is_court_surface(p_in),
                "Expected interior steel-slate turf/crease just inside {} wall at {:?}, got {:?}",
                label,
                inside_pt,
                p_in
            );
            assert!(
                !is_court_surface(p_out),
                "Expected wall/rail pixel just outside {} wall at {:?}, got {:?}",
                label,
                outside_pt,
                p_out
            );
        }

        let vp = PitchViewport {
            center: Vec2::new(12.0, -24.0),
            scale: 0.65,
        };
        let tex_w = img.width() as f32;
        let tex_h = img.height() as f32;
        let backdrop_w = ARENA_HALF_W * 2.0 * STADIUM_PAD * vp.scale;
        let backdrop_h = ARENA_HALF_H * 2.0 * STADIUM_PAD * vp.scale;
        let to_tex_xy = |arena_pt: Vec2| -> Vec2 {
            let wp = vp.to_world(arena_pt);
            let u = (wp.x - vp.center.x) / backdrop_w + 0.5;
            let v = 0.5 - (wp.y - vp.center.y) / backdrop_h;
            Vec2::new(u * tex_w, v * tex_h)
        };
        let tl_px = to_tex_xy(Vec2::new(-ARENA_HALF_W, ARENA_HALF_H));
        let br_px = to_tex_xy(Vec2::new(ARENA_HALF_W, -ARENA_HALF_H));
        assert!((tl_px.x - 192.0).abs() < 0.1 && (tl_px.y - 108.0).abs() < 0.1, "tl={:?}", tl_px);
        assert!((br_px.x - 2112.0).abs() < 0.1 && (br_px.y - 1188.0).abs() < 0.1, "br={:?}", br_px);
    }

    #[test]
    fn hit_react_only_triggers_during_true_loss_of_control() {
        let mut st = os_core::StrikerEntity::from_template(
            StrikerId::Juliette,
            TeamSide::Player,
            RoleSlot::Striker,
            Vec2::ZERO,
        );

        // Burn stacks and Staggered vulnerability alone still allow player movement steering -> no hit-react!
        st.add_burn(6.0, 5.0);
        st.add_status(StatusKind::Staggered, 2.4, 1.0);
        st.hitstun_timer = 0.0;
        st.knockback_vel = Vec2::ZERO;
        assert!(
            !has_lost_character_control(&st),
            "Burning or Staggered striker with movement control must not stay in hit-react"
        );

        // High residual knockback velocity alone once hitstun expires must NOT stay in hit-react
        st.hitstun_timer = 0.0;
        st.knockback_vel = Vec2::new(320.0, 0.0);
        assert!(
            !has_lost_character_control(&st),
            "Residual knockback without active stun must allow control & run/idle animation"
        );

        // Active hitstun -> hit-react
        st.knockback_vel = Vec2::ZERO;
        st.hitstun_timer = 0.20;
        assert!(has_lost_character_control(&st));

        // Active hitstun + knockback launch -> hit-react
        st.hitstun_timer = 0.25;
        st.knockback_vel = Vec2::new(140.0, 0.0);
        assert!(has_lost_character_control(&st));

        // Frozen or Grappled without Unstoppable -> hit-react
        st.hitstun_timer = 0.0;
        st.knockback_vel = Vec2::ZERO;
        st.add_status(StatusKind::Frozen, 1.5, 1.0);
        assert!(has_lost_character_control(&st));
        st.statuses.retain(|ef| ef.kind != StatusKind::Frozen);
        st.add_status(StatusKind::Grappled, 1.2, 1.0);
        assert!(has_lost_character_control(&st));

        // Unstoppable dash/clinch ignores CC & does not enter hit-react
        st.add_status(StatusKind::Unstoppable, 1.0, 1.0);
        assert!(!has_lost_character_control(&st));

        // Active Dash overrides hit-react
        st.statuses.clear();
        st.hitstun_timer = 0.15;
        st.active_dash = Some(os_core::DashMotion {
            card_id: CardId::QuickDash,
            card_uid: None,
            dir: Vec2::X,
            speed: 500.0,
            remaining_distance: 100.0,
            total_distance: 100.0,
            lateral_weave: 0.0,
            vault_height: 0.0,
            hits: 1,
            damage: 0.0,
            knockback: 0.0,
            core_speed: 0.0,
            burn_on_hit: 0.0,
            ignite_core: false,
            spin_core: false,
            combo_payoff_min: 0,
            phase_through: false,
            stop_on_first_hit: false,
            stop_core_dead: false,
            grapple_stun_secs: 0.0,
            tempo_gain_on_hit: 0,
            tempo_self_draw_req: 0,
            pinball_bounces_remaining: 0,
            pinball_time_remaining: 0.0,
            pinball_cooldowns: Vec::new(),
            swap_stance_after: false,
            granted_tempo: false,
            drag_targets: false,
            dragged_enemies: Vec::new(),
            dragging_core: false,
            hit_enemies: Vec::new(),
            hit_core: false,
        });
        assert!(!has_lost_character_control(&st));
    }

    #[test]
    fn tofu_creation_sprites_and_atlas_cells_are_opaque() {
        let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let sprites_dir = manifest
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace root")
            .join("assets")
            .join("sprites");

        let creation = image::open(sprites_dir.join("creation_sheet.png"))
            .expect("open creation_sheet.png")
            .to_rgba8();
        assert_eq!(creation.dimensions(), (1536, 256));
        for cell_idx in 0..6_u32 {
            let x0 = cell_idx * 256;
            let opaque = (0..256_u32)
                .flat_map(|y| (x0..(x0 + 256)).map(move |x| (x, y)))
                .filter(|&(x, y)| creation.get_pixel(x, y)[3] >= 128)
                .count();
            assert!(
                opaque >= 400,
                "creation_sheet.png cell {} has too few opaque pixels ({})",
                cell_idx,
                opaque
            );
        }

        for filename in [
            "dubu_tofu_block_player.png",
            "dubu_tofu_block_opponent.png",
            "dubu_rock_tofu_player.png",
            "dubu_rock_tofu_opponent.png",
        ] {
            let prop = image::open(sprites_dir.join("props").join(filename))
                .unwrap_or_else(|e| panic!("open props/{}: {}", filename, e))
                .to_rgba8();
            let opaque = prop.pixels().filter(|p| p[3] >= 128).count();
            assert!(
                opaque >= 400,
                "props/{} has too few opaque pixels ({})",
                filename,
                opaque
            );
        }
    }

    #[test]
    fn coach_sprite_sheets_and_bubbles_have_opaque_cells() {
        let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let sprites_dir = manifest
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace root")
            .join("assets")
            .join("sprites");

        for filename in [
            "coach_male_sheet.png",
            "coach_female_sheet.png",
            "coach_enemy_sheet.png",
        ] {
            let sheet = image::open(sprites_dir.join(filename))
                .unwrap_or_else(|e| panic!("open {}: {}", filename, e))
                .to_rgba8();
            assert_eq!(sheet.dimensions(), (512, 896), "{} dimensions", filename);
            for row in 0..7_u32 {
                for col in 0..4_u32 {
                    let x0 = col * 128;
                    let y0 = row * 128;
                    let opaque = (y0..(y0 + 128))
                        .flat_map(|y| (x0..(x0 + 128)).map(move |x| (x, y)))
                        .filter(|&(x, y)| sheet.get_pixel(x, y)[3] >= 128)
                        .count();
                    assert!(
                        opaque >= 300,
                        "{} cell ({},{}) has too few opaque pixels ({})",
                        filename,
                        row,
                        col,
                        opaque
                    );
                }
            }
        }

        let bubbles = image::open(sprites_dir.join("coach_emote_bubbles.png"))
            .expect("open coach_emote_bubbles.png")
            .to_rgba8();
        assert_eq!(bubbles.dimensions(), (512, 128));
        for col in 0..4_u32 {
            let x0 = col * 128;
            let opaque = (0..128_u32)
                .flat_map(|y| (x0..(x0 + 128)).map(move |x| (x, y)))
                .filter(|&(x, y)| bubbles.get_pixel(x, y)[3] >= 128)
                .count();
            assert!(
                opaque >= 250,
                "coach_emote_bubbles.png cell {} has too few opaque pixels ({})",
                col,
                opaque
            );
        }
    }
}
