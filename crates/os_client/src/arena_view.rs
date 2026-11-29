use std::f32::consts::TAU;

use bevy::prelude::*;
use os_core::{
    card_def, read_db, BeamStyle, CardEffect, CardId, CardOwner, MatchPhase, MoveTarget, RoleSlot,
    StatusKind, StrikerId, TeamSide, ARENA_HALF_H, ARENA_HALF_W, CORE_RADIUS,
    GOAL_GATE_UNLOCK_DELAY, GOAL_HALF_H,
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
    let super_dim_mat = materials.add(Color::srgba(0.02, 0.03, 0.07, 0.58));
    let ring_club_mat = materials.add(ACCENT_CLUB);
    let ring_rival_mat = materials.add(ACCENT_RIVAL);
    let ring_gold_mat = materials.add(ACCENT_GOLD);
    let ring_ko_mat = materials.add(Color::srgba(0.45, 0.48, 0.56, 0.35));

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
        let team_ring_mat = if s.team == TeamSide::Player {
            ring_club_mat.clone()
        } else {
            ring_rival_mat.clone()
        };
        let fill_col = if s.team == TeamSide::Player {
            ACCENT_CLUB
        } else {
            ACCENT_RIVAL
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
                // True 1:1 hurtbox ground ring & depth shadow strictly BEHIND character boots (world z ~ 1.2..1.4)
                p.spawn((
                    Mesh2d(assets.unit_circle.clone()),
                    MeshMaterial2d(shadow_ellipse_mat.clone()),
                    Transform::from_xyz(0.0, -4.0, -3.8).with_scale(Vec3::new(15.0, 7.0, 1.0)),
                    StrikerGroundPart::Shadow,
                ));
                p.spawn((
                    Mesh2d(assets.unit_circle.clone()),
                    MeshMaterial2d(team_ring_mat),
                    Transform::from_xyz(0.0, 0.0, -3.7).with_scale(Vec3::new(16.0, 16.0, 1.0)),
                    StrikerGroundPart::RingOuter,
                ));
                p.spawn((
                    Mesh2d(assets.unit_circle.clone()),
                    MeshMaterial2d(court_cutout_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, -3.65).with_scale(Vec3::new(13.8, 13.8, 1.0)),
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

    commands.insert_resource(assets);
}

pub fn update_pitch_viewport(
    windows: Query<&Window>,
    editor: Res<crate::editor::EditorState>,
    match_res: Res<MatchResource>,
    mut vp: ResMut<PitchViewport>,
    mut backdrop: Query<(&mut Transform, &mut Sprite), With<PitchBackdrop>>,
) {
    let Ok(win) = windows.get_single() else {
        return;
    };
    let w = win.width().max(800.0);
    let h = win.height().max(600.0);

    let huddle_visible = matches!(match_res.match_state.phase, MatchPhase::CoachHuddle)
        && !match_res.setup_open
        && !match_res.draft_open;
    let bottom_huddle = if huddle_visible { 176.0 } else { 18.0 };
    let (top_ui, bottom_ui, left_ui, right_ui) = if editor.open {
        (44.0, bottom_huddle, 296.0, 366.0)
    } else {
        (70.0, bottom_huddle, 16.0, 16.0)
    };
    let margin = 12.0;

    let avail_w = (w - left_ui - right_ui - margin * 2.0).max(240.0);
    let avail_h = (h - top_ui - bottom_ui - margin * 2.0).max(160.0);

    let scale_x = avail_w / (ARENA_HALF_W * 2.0 * STADIUM_PAD);
    let scale_y = avail_h / (ARENA_HALF_H * 2.0 * STADIUM_PAD);
    let scale = scale_x.min(scale_y);

    let center_ui_x = left_ui + (w - left_ui - right_ui) * 0.5;
    let center_ui_y = top_ui + (h - top_ui - bottom_ui) * 0.5;
    let world_cx = center_ui_x - w * 0.5;
    let world_cy = h * 0.5 - center_ui_y;

    vp.center = Vec2::new(world_cx, world_cy);
    vp.scale = scale;

    for (mut tf, mut sp) in &mut backdrop {
        tf.translation = Vec3::new(vp.center.x, vp.center.y, -5.0);
        sp.custom_size = Some(Vec2::new(
            ARENA_HALF_W * 2.0 * STADIUM_PAD * scale,
            ARENA_HALF_H * 2.0 * STADIUM_PAD * scale,
        ));
    }
}

pub fn sync_arena_world_and_gizmos(
    mut commands: Commands,
    time: Res<Time>,
    vp: Res<PitchViewport>,
    editor: Res<crate::editor::EditorState>,
    vfx_tracker: Res<vfx::VfxTracker>,
    match_res: Res<MatchResource>,
    mut assets: ResMut<ArenaAssets>,
    mut vfx_mats: ResMut<Assets<vfx::AnimeVfxMaterial>>,
    pixel_assets: Res<PixelArtAssets>,
    mut backdrop_q: Query<
        &mut Visibility,
        (
            With<PitchBackdrop>,
            Without<CoreMeshMarker>,
            Without<BarrierVisual>,
            Without<OrbVisual>,
            Without<TelegraphQuadSlot>,
        ),
    >,
    mut core_q: Query<
        (&mut Transform, &mut Sprite, &mut Visibility),
        (
            With<CoreMeshMarker>,
            Without<BarrierVisual>,
            Without<OrbVisual>,
            Without<PitchBackdrop>,
            Without<TelegraphQuadSlot>,
        ),
    >,
    mut barrier_q: Query<
        (&BarrierVisual, &mut Transform, &mut Sprite, &mut Visibility),
        (
            Without<CoreMeshMarker>,
            Without<OrbVisual>,
            Without<PitchBackdrop>,
            Without<TelegraphQuadSlot>,
        ),
    >,
    mut orb_q: Query<
        (&OrbVisual, &mut Transform, &mut Sprite, &mut Visibility),
        (
            Without<CoreMeshMarker>,
            Without<BarrierVisual>,
            Without<PitchBackdrop>,
            Without<TelegraphQuadSlot>,
        ),
    >,
    mut telegraph_quad_q: Query<
        (&TelegraphQuadSlot, &mut Transform, &mut Visibility),
        (
            Without<CoreMeshMarker>,
            Without<BarrierVisual>,
            Without<OrbVisual>,
            Without<PitchBackdrop>,
        ),
    >,
    transient_q: Query<Entity, With<TransientArenaMesh>>,
    mut gizmos: Gizmos,
) {
    let arena = &match_res.match_state.arena;
    let s = vp.scale;
    let dt = time.delta_secs().min(0.05);
    let elapsed = time.elapsed_secs();
    let in_lab = editor.open && editor.lab_mode;
    assets.telegraph_cursor = 0;
    assets.telegraph_transforms.clear();
    for slot_flash in &mut assets.cast_flash {
        if let Some((_, _, _, _, ref mut rem)) = slot_flash {
            *rem -= dt;
            if *rem <= 0.0 {
                *slot_flash = None;
            }
        }
    }

    for mut bvis in &mut backdrop_q {
        *bvis = if in_lab {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }

    if in_lab {
        // Dark crisp blueprint board + grid rulers + range rings + live Hitbox overlays
        commands.spawn((
            Mesh2d(assets.unit_rect.clone()),
            MeshMaterial2d(assets.court_cutout_mat.clone()),
            Transform::from_xyz(vp.center.x, vp.center.y, 0.2).with_scale(Vec3::new(
                ARENA_HALF_W * 2.0 * s,
                ARENA_HALF_H * 2.0 * s,
                1.0,
            )),
            TransientArenaMesh,
        ));
        draw_lab_blueprint_and_hitboxes(&vp, &editor, arena, elapsed, &mut gizmos);
    } else {
        // 1. Two-Leaf Sliding Goal Gates synchronized with arena barrier/unlock aperture
        for side in [TeamSide::Player, TeamSide::Opponent] {
            let alive_cnt = arena
                .barriers
                .iter()
                .filter(|b| b.team == side && b.alive)
                .count();
            let gx = if side == TeamSide::Player {
                -ARENA_HALF_W
            } else {
                ARENA_HALF_W
            };
            let base_col = if side == TeamSide::Player {
                ACCENT_CLUB
            } else {
                ACCENT_RIVAL
            };
            let beam_w = 14.0 * s.max(0.65);

            for anchor_y in [-GOAL_HALF_H, GOAL_HALF_H] {
                let ap = vp.to_world(Vec2::new(gx, anchor_y));
                let mut crest = Sprite::from_atlas_image(
                    pixel_assets.vfx_ceremony_sheet.clone(),
                    TextureAtlas {
                        layout: pixel_assets.vfx_grid4_layout.clone(),
                        index: 11,
                    },
                );
                crest.custom_size = Some(Vec2::splat(14.0 * s.max(0.6)));
                crest.color = ACCENT_GOLD.with_alpha(0.42);
                commands.spawn((
                    crest,
                    Transform::from_xyz(ap.x, ap.y, 2.25),
                    TransientArenaMesh,
                ));
            }

            let side_idx = os_core::ArenaState::team_gate_index(side);
            let open_half_h = arena.goal_gate_open_half_height(side);
            let leaf_h = (GOAL_HALF_H - open_half_h).max(0.0);
            let tuck_fade = (leaf_h / 18.0).clamp(0.0, 1.0);

            if leaf_h > 1.5 {
                let (outer_alpha, core_alpha) = if alive_cnt >= 2 {
                    (0.82, 0.90)
                } else if alive_cnt == 1 {
                    let pulse = (elapsed * 4.5).sin();
                    (0.62 + 0.14 * pulse, 0.65 + 0.16 * pulse)
                } else {
                    (0.82 * tuck_fade, 0.90 * tuck_fade)
                };
                for sign_y in [-1.0_f32, 1.0] {
                    let seg_cy = sign_y * (open_half_h + leaf_h * 0.5);
                    let seg_wp = vp.to_world(Vec2::new(gx, seg_cy));
                    let mut outer_sp = Sprite::from_atlas_image(
                        pixel_assets.vfx_ceremony_sheet.clone(),
                        TextureAtlas {
                            layout: pixel_assets.vfx_grid4_layout.clone(),
                            index: 15,
                        },
                    );
                    outer_sp.custom_size = Some(Vec2::new(beam_w, leaf_h * s));
                    outer_sp.color = base_col.with_alpha(outer_alpha);
                    commands.spawn((
                        outer_sp,
                        Transform::from_xyz(seg_wp.x, seg_wp.y, 2.2),
                        TransientArenaMesh,
                    ));
                    let mut core_sp = Sprite::from_atlas_image(
                        pixel_assets.vfx_ceremony_sheet.clone(),
                        TextureAtlas {
                            layout: pixel_assets.vfx_grid4_layout.clone(),
                            index: 15,
                        },
                    );
                    core_sp.custom_size = Some(Vec2::new(beam_w * 0.35, leaf_h * s));
                    core_sp.color = Color::srgba(1.0, 0.99, 0.97, core_alpha);
                    commands.spawn((
                        core_sp,
                        Transform::from_xyz(seg_wp.x, seg_wp.y, 2.25),
                        TransientArenaMesh,
                    ));
                }
            }

            if open_half_h <= 1.0 {
                let lock_wp = vp.to_world(Vec2::new(gx, 0.0));
                let delay_rem = arena.goal_gate_unlock_delay[side_idx];
                let mut seal_sp = Sprite::from_image(pixel_assets.barrier_hex_icon.clone());
                if alive_cnt == 0 && delay_rem > 0.0 {
                    let delay_prog =
                        1.0 - (delay_rem / GOAL_GATE_UNLOCK_DELAY).clamp(0.0, 1.0);
                    seal_sp.custom_size =
                        Some(Vec2::splat(15.0 * (1.0 + 0.32 * delay_prog) * s.max(0.65)));
                    seal_sp.color = ACCENT_GOLD.with_alpha(0.88 * (1.0 - delay_prog * 0.35));
                } else {
                    seal_sp.custom_size = Some(Vec2::splat(15.0 * s.max(0.65)));
                    seal_sp.color = base_col.with_alpha(0.72);
                }
                commands.spawn((
                    seal_sp,
                    Transform::from_xyz(lock_wp.x, lock_wp.y, 2.32),
                    TransientArenaMesh,
                ));
            } else if leaf_h > 2.0 {
                for sign_y in [-1.0_f32, 1.0] {
                    let tip_wp = vp.to_world(Vec2::new(gx, sign_y * open_half_h));
                    let mut tip_sp = Sprite::from_atlas_image(
                        pixel_assets.vfx_ceremony_sheet.clone(),
                        TextureAtlas {
                            layout: pixel_assets.vfx_grid4_layout.clone(),
                            index: 2,
                        },
                    );
                    tip_sp.custom_size = Some(Vec2::splat(13.5 * s.max(0.65)));
                    tip_sp.color = Color::WHITE.with_alpha(0.50 * tuck_fade);
                    commands.spawn((
                        tip_sp,
                        Transform::from_xyz(tip_wp.x, tip_wp.y, 2.35),
                        TransientArenaMesh,
                    ));
                }
            }
        }
    }

    // 2. Pixel Barriers (hidden in Lab mode) + Localized Gate Shatter Shards
    for (bv, mut tf, mut sp, mut bvis) in &mut barrier_q {
        if in_lab {
            *bvis = Visibility::Hidden;
            continue;
        }
        *bvis = Visibility::Visible;
        if let Some(b) = arena.barriers.get(bv.index) {
            let wp = vp.to_world(b.pos);
            tf.translation = Vec3::new(wp.x, wp.y, 2.0);
            let shatter_rem = vfx_tracker.barrier_shatter_timers.get(bv.index).copied().unwrap_or(0.0);
            let shatter_prog = (1.0 - (shatter_rem / 0.45)).clamp(0.0, 1.0);
            let pop_mult = if shatter_rem > 0.0 {
                1.0 + 0.16 * (shatter_prog * std::f32::consts::PI).sin()
            } else {
                1.0
            };
            let r = b.radius * s * pop_mult;
            sp.custom_size = Some(Vec2::splat(r * 2.25));
            if let Some(atlas) = sp.texture_atlas.as_mut() {
                atlas.index = if !b.alive {
                    2
                } else if b.team == TeamSide::Player {
                    0
                } else {
                    1
                };
            }
            sp.color = if shatter_rem > 0.0 {
                Color::srgba(1.2, 1.2, 1.25, 1.0 - shatter_prog * 0.55)
            } else if b.alive {
                Color::WHITE
            } else {
                Color::WHITE.with_alpha(0.38)
            };
            if shatter_rem > 0.0 {
                let shard_col = if b.team == TeamSide::Player {
                    ACCENT_CLUB
                } else {
                    ACCENT_RIVAL
                };
                for k in 0..4 {
                    let ang = (k as f32 / 4.0) * TAU + shatter_prog * 0.5;
                    let p_sh = wp + Vec2::new(ang.cos(), ang.sin()) * (r * (0.55 + shatter_prog * 0.85));
                    let mut sh_sp = Sprite::from_atlas_image(
                        pixel_assets.vfx_ceremony_sheet.clone(),
                        TextureAtlas {
                            layout: pixel_assets.vfx_grid4_layout.clone(),
                            index: 2,
                        },
                    );
                    sh_sp.custom_size = Some(Vec2::splat((18.0 * (1.0 - shatter_prog * 0.40)) * s.max(0.65)));
                    sh_sp.color = shard_col.with_alpha((1.0 - shatter_prog) * 0.60);
                    commands.spawn((
                        sh_sp,
                        Transform::from_xyz(p_sh.x, p_sh.y, 2.35)
                            .with_rotation(Quat::from_rotation_z(ang)),
                        TransientArenaMesh,
                    ));
                }
            }
        }
    }

    // 3. Pixel Power Orbs (hidden in Lab mode)
    for (ov, mut tf, mut sp, mut ovis) in &mut orb_q {
        if in_lab {
            *ovis = Visibility::Hidden;
            continue;
        }
        *ovis = Visibility::Visible;
        if let Some(orb) = arena.orbs.get(ov.index) {
            let wp = vp.to_world(orb.pos);
            tf.translation = Vec3::new(wp.x, wp.y, 2.5);
            let r = orb.radius * s;
            if orb.active {
                sp.custom_size = Some(Vec2::splat(r * 2.22));
                sp.color = Color::WHITE;
                if let Some(atlas) = sp.texture_atlas.as_mut() {
                    atlas.index = ((elapsed * 7.0) as usize) % 4;
                }
            } else {
                let pct = 1.0 - (orb.respawn_timer / orb.respawn_duration).clamp(0.0, 1.0);
                sp.custom_size = Some(Vec2::splat(r * 1.4));
                sp.color = Color::WHITE.with_alpha(0.25);
                if let Some(atlas) = sp.texture_atlas.as_mut() {
                    atlas.index = 0;
                }
                let mut ring_sp = Sprite::from_atlas_image(
                    pixel_assets.vfx_ceremony_sheet.clone(),
                    TextureAtlas {
                        layout: pixel_assets.vfx_grid4_layout.clone(),
                        index: 9,
                    },
                );
                ring_sp.custom_size = Some(Vec2::splat(r * 2.15 * (0.42 + 0.58 * pct)));
                ring_sp.color = Color::srgba(0.30, 0.90, 0.58, 0.35 + 0.50 * pct);
                commands.spawn((
                    ring_sp,
                    Transform::from_xyz(wp.x, wp.y, 2.4)
                        .with_rotation(Quat::from_rotation_z(elapsed * 1.4)),
                    TransientArenaMesh,
                ));
            }
        }
    }

    // 4. Pixel Core & velocity-driven Omega / Flame / Overdrive / Spin states
    let core_wp = vp.to_world(arena.core.pos);
    let core_speed = arena.core.vel.length();
    let core_row: usize = if arena.core.overcharge_pierce || core_speed >= 880.0 {
        2
    } else if arena.core.flame_charge_timer > 0.0 || core_speed >= 740.0 {
        1
    } else if arena.core.spin_boost_timer > 0.0
        || arena.core.curve_spin.abs() > 15.0
        || arena.core.accel_timer > 0.0
    {
        3
    } else {
        0
    };
    let spin_fps = (6.0 + core_speed * 0.016).clamp(6.0, 24.0);
    let goal_celebrating =
        !in_lab && matches!(match_res.match_state.phase, MatchPhase::GoalCelebration { .. });
    for (mut tf, mut sp, mut core_vis) in &mut core_q {
        if goal_celebrating {
            if let Some(ref cexp) = vfx_tracker.active_core_explosion {
                if cexp.elapsed < 0.08 {
                    let swell = 1.0 + (cexp.elapsed / 0.08) * 0.35;
                    *core_vis = Visibility::Visible;
                    tf.translation = Vec3::new(core_wp.x, core_wp.y, 6.0);
                    sp.custom_size = Some(Vec2::splat(CORE_RADIUS * s * 2.94 * swell));
                    sp.color = Color::WHITE;
                } else {
                    *core_vis = Visibility::Hidden;
                }
            } else {
                *core_vis = Visibility::Hidden;
            }
        } else {
            *core_vis = Visibility::Visible;
            sp.color = Color::WHITE;
            tf.translation = Vec3::new(core_wp.x, core_wp.y, 6.0);
            sp.custom_size = Some(Vec2::splat(CORE_RADIUS * s * 2.94));
            if let Some(atlas) = sp.texture_atlas.as_mut() {
                atlas.index = core_row * 4 + (((elapsed * spin_fps) as usize) % 4);
            }
        }
    }

    // 5. Recreate transient creations, Tofu dishes, owned Core ribbon, turf telegraphs, projectiles, beams & Goal/KO bursts
    for e in &transient_q {
        commands.entity(e).despawn_recursive();
    }

    // 5a. Clean Exploding Core Fragments on Goal
    if goal_celebrating {
        if let Some(ref cexp) = vfx_tracker.active_core_explosion {
            let p = (cexp.elapsed / cexp.duration.max(0.1)).clamp(0.0, 1.0);
            let team_col = if cexp.scoring_team == TeamSide::Player {
                ACCENT_CLUB
            } else {
                ACCENT_RIVAL
            };
            let pal = vfx::striker_visual_identity(cexp.scorer_id);
            let gp = vp.to_world(cexp.goal_pos);

            if cexp.elapsed >= 0.05 && p < 0.85 {
                let shard_t = ((cexp.elapsed - 0.05) / (cexp.duration * 0.80)).clamp(0.0, 1.0);
                let ease = 1.0 - (1.0 - shard_t).powf(2.4);
                let fade = (1.0 - shard_t * shard_t).clamp(0.0, 1.0);
                let in_ang = cexp.inward_dir.y.atan2(cexp.inward_dir.x);
                for k in 0..5 {
                    let frac = (k as f32 / 4.0) - 0.5;
                    let ang = in_ang + frac * 1.85;
                    let dir = Vec2::new(ang.cos(), ang.sin());
                    let dist = (40.0 + (k % 3) as f32 * 21.0) * ease * s;
                    let sp_pos = gp + dir * dist;
                    let mut wake_sp = Sprite::from_atlas_image(
                        pixel_assets.vfx_elements_sheet.clone(),
                        TextureAtlas {
                            layout: pixel_assets.vfx_grid4_layout.clone(),
                            index: 15,
                        },
                    );
                    wake_sp.custom_size = Some(Vec2::new(28.0 * s, (12.0 * (1.0 - shard_t * 0.45)) * s.max(0.7)));
                    wake_sp.color = team_col.with_alpha(fade * 0.42);
                    commands.spawn((
                        wake_sp,
                        Transform::from_xyz(sp_pos.x, sp_pos.y, 7.12)
                            .with_rotation(Quat::from_rotation_z(ang)),
                        TransientArenaMesh,
                    ));

                    let head = sp_pos + dir * (14.0 * s);
                    let mut sh = Sprite::from_atlas_image(
                        pixel_assets.vfx_ceremony_sheet.clone(),
                        TextureAtlas {
                            layout: pixel_assets.vfx_grid4_layout.clone(),
                            index: 2,
                        },
                    );
                    sh.custom_size = Some(Vec2::splat((20.0 * (1.0 - shard_t * 0.35)) * s.max(0.65)));
                    sh.color = if k % 2 == 0 { Color::WHITE } else { pal.primary }.with_alpha(fade * 0.72);
                    commands.spawn((
                        sh,
                        Transform::from_xyz(head.x, head.y, 7.16)
                            .with_rotation(Quat::from_rotation_z(ang + shard_t * 2.0)),
                        TransientArenaMesh,
                    ));
                }
            }
        }
    }

    // 5b. Localized KO Arena-Rail Fracture & Inward Ejection Sparks (hand-drawn sprites)
    if !in_lab {
        for kexp in &vfx_tracker.active_ko_explosions {
            let p = (kexp.elapsed / kexp.duration.max(0.1)).clamp(0.0, 1.0);
            let fade = (1.0 - p * p).clamp(0.0, 1.0);
            let kp = vp.to_world(kexp.ko_pos);
            let in_ang = kexp.wall_normal.y.atan2(kexp.wall_normal.x);

            let mut breach = Sprite::from_atlas_image(
                pixel_assets.vfx_ceremony_sheet.clone(),
                TextureAtlas {
                    layout: pixel_assets.vfx_grid4_layout.clone(),
                    index: 4,
                },
            );
            breach.custom_size = Some(Vec2::splat((88.0 + p * 16.0) * s));
            breach.color = Color::WHITE.with_alpha(fade * 0.65);
            commands.spawn((
                breach,
                Transform::from_xyz(kp.x, kp.y, 7.18).with_rotation(Quat::from_rotation_z(in_ang)),
                TransientArenaMesh,
            ));

            if p < 0.78 {
                let sp_t = (p / 0.78).clamp(0.0, 1.0);
                let ease = 1.0 - (1.0 - sp_t).powf(2.2);
                for k in 0..4 {
                    let frac = (k as f32 / 3.0) - 0.5;
                    let ang = in_ang + frac * 1.70;
                    let dir = Vec2::new(ang.cos(), ang.sin());
                    let dist = (28.0 + (k % 2) as f32 * 28.0) * ease * s;
                    let sp_pos = kp + dir * dist;
                    let mut bolt = Sprite::from_atlas_image(
                        pixel_assets.vfx_ceremony_sheet.clone(),
                        TextureAtlas {
                            layout: pixel_assets.vfx_grid4_layout.clone(),
                            index: 6,
                        },
                    );
                    bolt.custom_size = Some(Vec2::splat((22.0 - sp_t * 6.0) * s.max(0.65)));
                    bolt.color = Color::WHITE.with_alpha(fade * 0.70);
                    commands.spawn((
                        bolt,
                        Transform::from_xyz(sp_pos.x, sp_pos.y, 7.22)
                            .with_rotation(Quat::from_rotation_z(ang)),
                        TransientArenaMesh,
                    ));
                }
            }
        }
    }

    // Tier 2 Anime Super-Freeze backdrop dimming curtain
    if !in_lab && vfx_tracker.super_freeze_timer > 0.0 {
        commands.spawn((
            Mesh2d(assets.unit_rect.clone()),
            MeshMaterial2d(assets.super_dim_mat.clone()),
            Transform::from_xyz(vp.center.x, vp.center.y, 4.8).with_scale(Vec3::new(
                ARENA_HALF_W * 2.08 * s,
                ARENA_HALF_H * 2.08 * s,
                1.0,
            )),
            TransientArenaMesh,
        ));
    }

    // Diegetic Turf Hitbox Telegraphs during active pre-cast windup, active dashes, burst shots & Coach Huddle previews
    draw_windup_turf_telegraphs(
        &mut commands,
        &vp,
        &mut assets,
        &mut vfx_mats,
        &pixel_assets,
        &match_res,
        arena,
        elapsed,
        in_lab,
        &mut gizmos,
    );

    // KO Respawns & Coach Huddle Geometric Target Reticles
    if !in_lab {
        let ko_respawn_time = read_db(|db| db.physics.ko_respawn_time).max(0.5);
        for st in &arena.strikers {
            if st.is_ko() {
                if st.ko_timer < 900.0 {
                    let spawn_wp = vp.to_world(os_core::ArenaState::spawn_position(st.team, st.role));
                    let pct = (1.0 - (st.ko_timer / ko_respawn_time)).clamp(0.08, 1.0);
                    let col = if st.team == TeamSide::Player {
                        ACCENT_CLUB
                    } else {
                        ACCENT_RIVAL
                    };
                    let rad = st.derived().radius * s;
                    gizmos.circle_2d(
                        Isometry2d::from_translation(spawn_wp),
                        rad * (0.45 + 0.55 * pct),
                        col.with_alpha(0.75),
                    );
                }
            }
        }

        if matches!(match_res.match_state.phase, MatchPhase::CoachHuddle) {
            if let Some(uid) = match_res.pending_card_uid {
                if let Some(inst) = match_res
                    .match_state
                    .player_coach
                    .deck
                    .hand
                    .iter()
                    .find(|c| c.uid == uid)
                {
                    let def = inst.def();
                    let pulse = 1.0 + 0.14 * (elapsed * 6.0).sin();

                    if def.target_rule.is_valid_target(
                        TeamSide::Player,
                        def.owner,
                        MoveTarget::Core,
                        arena,
                    ) {
                        let cw = vp.to_world(arena.core.pos);
                        let r = (CORE_RADIUS * s * 1.35) * pulse;
                        gizmos.circle_2d(Isometry2d::from_translation(cw), r, ACCENT_GOLD);
                        draw_diamond_reticle(&mut gizmos, cw, r * 1.15, ACCENT_GOLD);
                    }
                    for st in &arena.strikers {
                        let tgt = MoveTarget::Striker {
                            team: st.team,
                            slot: st.role,
                        };
                        if def
                            .target_rule
                            .is_valid_target(TeamSide::Player, def.owner, tgt, arena)
                        {
                            let sw = vp.to_world(st.pos);
                            let r = (st.derived().radius * s * 1.35) * pulse;
                            gizmos.circle_2d(Isometry2d::from_translation(sw), r, ACCENT_EMERALD);
                            draw_diamond_reticle(&mut gizmos, sw, r * 1.15, ACCENT_EMERALD);
                        }
                    }
                }
            }
        }
    }

    // Core Marked reticle + floating Mark badge when Reign Archer has Marked the Core
    if !goal_celebrating
        && (arena.core.marked_by_team[0] > 0.0 || arena.core.marked_by_team[1] > 0.0)
    {
        let pulse = 1.0 + 0.14 * (elapsed * 7.0).sin();
        let mark_col = if arena.core.marked_by_team[0] > 0.0 && arena.core.marked_by_team[1] > 0.0
        {
            ACCENT_GOLD
        } else if arena.core.marked_by_team[0] > 0.0 {
            Color::srgb(0.98, 0.36, 0.72)
        } else {
            ACCENT_RIVAL
        };
        let r = CORE_RADIUS * s * 1.48 * pulse;
        gizmos.circle_2d(
            Isometry2d::from_translation(core_wp),
            r,
            mark_col.with_alpha(0.88),
        );
        draw_diamond_reticle(&mut gizmos, core_wp, r * 1.18, mark_col.with_alpha(0.92));
        let mut icon_sp = Sprite::from_image(pixel_assets.status_icon(StatusKind::Marked));
        let icon_sz = (18.0 * s).clamp(14.0, 26.0);
        icon_sp.custom_size = Some(Vec2::splat(icon_sz));
        commands.spawn((
            icon_sp,
            Transform::from_xyz(core_wp.x, core_wp.y + CORE_RADIUS * s * 1.72, 7.2),
            TransientArenaMesh,
        ));
    }

    if core_speed > 240.0 {
        let dir = arena.core.vel.normalize_or(Vec2::X);
        let ang = dir.y.atan2(dir.x);
        let r_w = CORE_RADIUS * s;
        let power_shot = core_speed >= 740.0
            || arena.core.flame_charge_timer > 0.0
            || arena.core.overcharge_pierce;
        let intensity = ((core_speed - 240.0) / 720.0).clamp(0.16, 1.0);
        let mult_len = if power_shot { 1.85 } else { 1.30 };
        let mult_thick = if power_shot { 1.20 } else { 0.80 };
        let tail_len = r_w * (1.15 + 1.45 * intensity) * mult_len;
        let tail_pos = core_wp - dir * (r_w * 0.24 + tail_len * 0.44);
        let ribbon_h = r_w * mult_thick;
        let (wake_idx, wake_tint, wake_alpha) =
            if arena.core.overcharge_pierce || core_speed >= 880.0 {
                (14, Color::WHITE, 0.85)
            } else if arena.core.flame_charge_timer > 0.0 || core_speed >= 740.0 {
                (12, Color::WHITE, 0.85)
            } else {
                (15, ACCENT_CLUB, 0.56)
            };
        let mut wake_sp = Sprite::from_atlas_image(
            pixel_assets.vfx_elements_sheet.clone(),
            TextureAtlas {
                layout: pixel_assets.vfx_grid4_layout.clone(),
                index: wake_idx,
            },
        );
        wake_sp.custom_size = Some(Vec2::new(tail_len, ribbon_h.max(12.0)));
        wake_sp.color = wake_tint.with_alpha(wake_alpha);
        commands.spawn((
            wake_sp,
            Transform::from_xyz(tail_pos.x, tail_pos.y, 5.75)
                .with_rotation(Quat::from_rotation_z(ang)),
            TransientArenaMesh,
        ));
    }
    for dish in &arena.tofu_dishes {
        let (draw_pos, arc_h) = if dish.flight_duration > 0.0 && dish.flight_elapsed < dish.flight_duration {
            let t = (dish.flight_elapsed / dish.flight_duration).clamp(0.0, 1.0);
            let arc = 4.0 * t * (1.0 - t) * 44.0;
            (dish.start_pos.lerp(dish.pos, t), arc)
        } else {
            (dish.pos, 0.0)
        };
        let wp = vp.to_world(draw_pos);
        let tex_idx = match dish.soondubu_kind {
            Some(os_core::SoondubuKind::Spicy) => 3,
            Some(os_core::SoondubuKind::Soupy) => 2,
            None => {
                if dish.grant_wildfire {
                    3
                } else {
                    2
                }
            }
        };
        let mut sp = Sprite::from_atlas_image(
            pixel_assets.creation_sheet.clone(),
            TextureAtlas {
                layout: pixel_assets.creation_layout.clone(),
                index: tex_idx,
            },
        );
        sp.custom_size = Some(Vec2::splat(dish.radius * 2.0 * s));
        commands.spawn((
            sp,
            Transform::from_xyz(wp.x, wp.y + arc_h * s, 3.2),
            TransientArenaMesh,
        ));
    }
    for c in &arena.creations {
        let wp = vp.to_world(c.pos);
        let tex_idx = if c.is_tofu_block {
            if c.owner_team == TeamSide::Player {
                4
            } else {
                5
            }
        } else if c.owner_team == TeamSide::Player {
            0
        } else {
            1
        };
        let mut sp = Sprite::from_atlas_image(
            pixel_assets.creation_sheet.clone(),
            TextureAtlas {
                layout: pixel_assets.creation_layout.clone(),
                index: tex_idx,
            },
        );
        let mult = if c.is_tofu_block { 2.05 } else { 1.85 };
        sp.custom_size = Some(Vec2::splat(c.radius * mult * s));
        commands.spawn((
            sp,
            Transform::from_xyz(wp.x, wp.y, 3.0),
            TransientArenaMesh,
        ));
    }
    // Persistent Fire Prison ring geometry matching exact hitbox + lingering flame VFX
    for ring in &arena.fire_rings {
        let fade = (ring.remaining / 0.40).clamp(0.0, 1.0);
        let (r_style, r_pri, r_sec) =
            vfx::telegraph_visual_for_card(CardId::JulietteFirePrison, Some(StrikerId::Juliette));
        spawn_ring_band_telegraph(
            &mut commands,
            &vp,
            &mut assets,
            &mut vfx_mats,
            ring.center,
            ring.radius,
            ring.thickness,
            r_style,
            r_pri,
            r_sec,
            ring.owner_team,
            -1.0,
            0.78 * fade,
            elapsed,
            1.62,
        );
        let c_wp = vp.to_world(ring.center);
        let outer_r = ring.radius + ring.thickness * 0.5;
        let diam_px = (outer_r * 2.0 * s).max(16.0);
        let ratio = (ring.thickness / outer_r.max(1.0)).clamp(0.08, 0.45);
        queue_telegraph_quad(
            &mut assets,
            &mut vfx_mats,
            48,
            -1.0,
            diam_px,
            ratio,
            r_pri,
            r_sec,
            ring.owner_team,
            0.94 * fade,
            elapsed,
            Transform::from_xyz(c_wp.x, c_wp.y, 2.86).with_scale(Vec3::new(diam_px, diam_px, 1.0)),
        );
    }
    // Kai Blazing Pace fire trail patches rendered with exact radius geometry + lingering embers VFX
    for patch in &arena.fire_trails {
        let fade = (patch.remaining / 0.45).clamp(0.0, 1.0);
        let (t_style, t_pri, t_sec) =
            vfx::telegraph_visual_for_card(CardId::KaiBlazingPace, Some(StrikerId::Kai));
        spawn_aoe_sweep(
            &mut commands,
            &vp,
            &mut assets,
            &mut vfx_mats,
            t_style,
            t_pri,
            t_sec,
            patch.owner_team,
            patch.pos,
            patch.radius,
            -1.0,
            0.68 * fade,
            t_pri,
            elapsed,
            in_lab,
            &mut gizmos,
            1.60,
        );
        let p_wp = vp.to_world(patch.pos);
        let diam_px = (patch.radius * 2.0 * s).max(12.0);
        queue_telegraph_quad(
            &mut assets,
            &mut vfx_mats,
            49,
            -1.0,
            diam_px,
            diam_px,
            t_pri,
            t_sec,
            patch.owner_team,
            0.90 * fade,
            elapsed,
            Transform::from_xyz(p_wp.x, p_wp.y, 2.82).with_scale(Vec3::new(diam_px, diam_px, 1.0)),
        );
    }
    // Kai Ignition Zone delayed fuse telegraph & eruption zone (exact geometry + simmering/erupting VFX)
    for zone in &arena.ignition_zones {
        let (z_style, z_pri, z_sec) =
            vfx::telegraph_visual_for_card(CardId::KaiIgnitionZone, Some(StrikerId::Kai));
        let z_wp = vp.to_world(zone.center);
        let diam_px = (zone.radius * 2.0 * s).max(14.0);
        if !zone.ignited {
            let fuse_prog = (1.0 - zone.fuse_remaining / zone.fuse_duration.max(0.05)).clamp(0.0, 1.0);
            spawn_aoe_sweep(
                &mut commands,
                &vp,
                &mut assets,
                &mut vfx_mats,
                z_style,
                z_pri,
                z_sec,
                zone.owner_team,
                zone.center,
                zone.radius,
                fuse_prog,
                0.86,
                z_pri,
                elapsed,
                in_lab,
                &mut gizmos,
                1.62,
            );
            queue_telegraph_quad(
                &mut assets,
                &mut vfx_mats,
                50,
                fuse_prog.min(0.98),
                diam_px,
                diam_px,
                z_pri,
                z_sec,
                zone.owner_team,
                0.88,
                elapsed,
                Transform::from_xyz(z_wp.x, z_wp.y, 2.88).with_scale(Vec3::new(diam_px, diam_px, 1.0)),
            );
        } else {
            let linger_fade = (zone.linger_remaining / zone.linger_duration.max(0.05)).clamp(0.0, 1.0);
            let erupt_prog = 1.0 + (1.0 - linger_fade);
            spawn_aoe_sweep(
                &mut commands,
                &vp,
                &mut assets,
                &mut vfx_mats,
                z_style,
                z_pri,
                z_sec,
                zone.owner_team,
                zone.center,
                zone.radius,
                erupt_prog,
                0.76 * linger_fade,
                z_pri,
                elapsed,
                in_lab,
                &mut gizmos,
                1.62,
            );
            queue_telegraph_quad(
                &mut assets,
                &mut vfx_mats,
                50,
                erupt_prog,
                diam_px,
                diam_px,
                z_pri,
                z_sec,
                zone.owner_team,
                0.96 * linger_fade,
                elapsed,
                Transform::from_xyz(z_wp.x, z_wp.y, 2.88).with_scale(Vec3::new(diam_px, diam_px, 1.0)),
            );
        }
    }
    // Persistent Kai Fire Wall barrier lines (styled corridor hitbox + blazing fire wall VFX + 3-way split ticks)
    for wall in &arena.fire_walls {
        let fade = (wall.remaining / 0.45).clamp(0.0, 1.0);
        let wall_vec = wall.p1 - wall.p0;
        let wall_len = wall_vec.length().max(24.0);
        let wall_dir = wall_vec / wall_len;
        let wall_ang = wall_dir.y.atan2(wall_dir.x);
        let (w_style, w_pri, w_sec) =
            vfx::telegraph_visual_for_card(CardId::KaiFireWall, Some(StrikerId::Kai));
        spawn_corridor_sweep_unclipped(
            &mut commands,
            &vp,
            &mut assets,
            &mut vfx_mats,
            w_style,
            w_pri,
            w_sec,
            wall.owner_team,
            wall.p0,
            wall_dir,
            wall_len,
            wall.thickness * 0.5,
            -1.0,
            0.84 * fade,
            w_pri,
            elapsed,
            in_lab,
            &mut gizmos,
            1.62,
        );
        let w_px = wall_len * s;
        let h_px = (wall.thickness * s).max(10.0);
        let mid_wp = vp.to_world(wall.p0 + wall_dir * (wall_len * 0.5));
        queue_telegraph_quad(
            &mut assets,
            &mut vfx_mats,
            51,
            -1.0,
            w_px,
            h_px,
            w_pri,
            w_sec,
            wall.owner_team,
            0.95 * fade,
            elapsed,
            Transform::from_xyz(mid_wp.x, mid_wp.y, 2.90)
                .with_rotation(Quat::from_rotation_z(wall_ang))
                .with_scale(Vec3::new(w_px, h_px, 1.0)),
        );
        // 3 mini split-angle guides (0°, +30°, -30°) showing projectile split directions
        let norm_ang = wall.normal.y.atan2(wall.normal.x);
        for offset in [0.0_f32, std::f32::consts::FRAC_PI_6, -std::f32::consts::FRAC_PI_6] {
            let ang = norm_ang + offset;
            let s_dir = Vec2::new(ang.cos(), ang.sin());
            spawn_corridor_sweep_unclipped(
                &mut commands,
                &vp,
                &mut assets,
                &mut vfx_mats,
                vfx::TelegraphStyle::Sniper,
                w_sec,
                w_pri,
                wall.owner_team,
                wall.center + wall.normal * (wall.thickness * 0.45),
                s_dir,
                58.0,
                5.5,
                -1.0,
                0.70 * fade,
                w_sec,
                elapsed,
                false,
                &mut gizmos,
                1.63,
            );
        }
    }
    // Estelle Reflection Prisms: diamond mirror crystal + facet mirror bar + bounce guide
    for prism in &arena.reflection_prisms {
        let fade = (prism.remaining / 0.55).clamp(0.0, 1.0);
        let (p_style, p_pri, p_sec) = vfx::telegraph_visual_for_card(
            CardId::EstelleReflectionPrism,
            Some(StrikerId::Estelle),
        );
        spawn_aoe_sweep(
            &mut commands,
            &vp,
            &mut assets,
            &mut vfx_mats,
            p_style,
            p_pri,
            p_sec,
            prism.owner_team,
            prism.pos,
            prism.radius,
            -1.0,
            0.74 * fade,
            p_pri,
            elapsed,
            in_lab,
            &mut gizmos,
            1.62,
        );
        let p_wp = vp.to_world(prism.pos);
        let diam_px = (prism.radius * 2.0 * s).max(16.0);
        queue_telegraph_quad(
            &mut assets,
            &mut vfx_mats,
            51,
            -1.0,
            diam_px,
            diam_px * 0.65,
            p_pri,
            p_sec,
            prism.owner_team,
            0.92 * fade,
            elapsed,
            Transform::from_xyz(p_wp.x, p_wp.y, 2.88)
                .with_rotation(Quat::from_rotation_z(
                    prism.facet_normal.y.atan2(prism.facet_normal.x) + std::f32::consts::FRAC_PI_2,
                ))
                .with_scale(Vec3::new(diam_px, diam_px * 0.65, 1.0)),
        );
        let tangent = Vec2::new(-prism.facet_normal.y, prism.facet_normal.x);
        gizmos.line_2d(
            vp.to_world(prism.pos - tangent * prism.radius * 0.95),
            vp.to_world(prism.pos + tangent * prism.radius * 0.95),
            p_sec.with_alpha(0.90 * fade),
        );
        gizmos.line_2d(
            p_wp,
            vp.to_world(prism.pos + prism.out_dir * 72.0),
            p_pri.with_alpha(0.60 * fade),
        );
    }
    // Estelle Stealth Mines: friendly team sees translucent marker; enemy mines fade invisible quickly
    for mine in &arena.stealth_mines {
        let fade_out = (mine.remaining / 0.50).clamp(0.0, 1.0);
        let stealth_alpha = if mine.owner_team == TeamSide::Player {
            if mine.elapsed >= mine.stealth_fade_secs {
                0.34 * fade_out
            } else {
                0.82 * fade_out
            }
        } else {
            (1.0 - mine.elapsed / mine.stealth_fade_secs.max(0.05)).clamp(0.0, 1.0) * 0.85 * fade_out
        };
        if stealth_alpha <= 0.01 {
            continue;
        }
        let (m_style, m_pri, m_sec) =
            vfx::telegraph_visual_for_card(CardId::EstelleMine, Some(StrikerId::Estelle));
        spawn_aoe_sweep(
            &mut commands,
            &vp,
            &mut assets,
            &mut vfx_mats,
            m_style,
            m_pri,
            m_sec,
            mine.owner_team,
            mine.pos,
            mine.trigger_radius,
            -1.0,
            stealth_alpha,
            m_pri,
            elapsed,
            in_lab,
            &mut gizmos,
            1.62,
        );
    }
    // Estelle Warp Shot post-warp landing aim telegraph
    for st in &arena.strikers {
        if let Some(ref pls) = st.pending_landing_shot {
            let (l_style, l_pri, l_sec) = vfx::telegraph_visual_for_card(
                CardId::EstelleWarpShot,
                Some(StrikerId::Estelle),
            );
            let prog = (1.0 - pls.remaining_aim / pls.total_aim.max(0.05)).clamp(0.0, 1.0);
            spawn_corridor_sweep(
                &mut commands,
                &vp,
                &mut assets,
                &mut vfx_mats,
                l_style,
                l_pri,
                l_sec,
                st.team,
                st.pos,
                pls.aim_dir,
                pls.range,
                pls.half_width,
                prog,
                0.86,
                l_pri,
                elapsed,
                in_lab,
                &mut gizmos,
                1.63,
            );
        }
    }
    for p in &arena.projectiles {
        let wp = vp.to_world(p.pos);
        let ang = p.vel.y.atan2(p.vel.x);
        let prof = vfx::ability_vfx_profile(p.card_id);
        let proj_rot = match prof.proj_base_idx {
            0 | 2 | 4 | 8 | 14 => ang,
            6 | 12 => ang + elapsed * 9.0,
            _ => 0.15 * (elapsed * 8.0).sin(),
        };
        let frame_idx = prof.proj_base_idx + (((elapsed * 10.0) as usize) % 2);
        let mut sp = Sprite::from_atlas_image(
            pixel_assets.projectiles_sheet.clone(),
            TextureAtlas {
                layout: pixel_assets.projectiles_layout.clone(),
                index: frame_idx.min(15),
            },
        );
        let proj_sz = if p.card_id == CardId::KaiFireBarrage {
            (p.radius * s * 3.05).max(26.0)
        } else if p.card_id == CardId::KaiInfernus || p.explode_radius > 0.0 {
            (p.radius * s * 3.75).max(64.0)
        } else if matches!(p.card_id, CardId::KaiMarksmanBolt | CardId::KaiSalvo) {
            (p.radius * s * 3.35).max(34.0)
        } else {
            (p.radius * s * 3.55).max(38.0)
        };
        if p.empowered_snipe {
            sp.color = Color::srgb(1.35, 1.15, 0.70);
        }
        sp.custom_size = Some(Vec2::splat(proj_sz));
        commands.spawn((
            sp,
            Transform::from_xyz(wp.x, wp.y, 5.55).with_rotation(Quat::from_rotation_z(proj_rot)),
            TransientArenaMesh,
        ));
    }
    for b in &arena.beams {
        let p1 = vp.to_world(b.from);
        let p2 = vp.to_world(b.to);
        let alpha = (b.remaining / b.max_duration.max(0.05)).clamp(0.0, 1.0);
        let cast_age = (1.0 - alpha).clamp(0.0, 1.0);
        let b_choreo = b.card_id.map(vfx::move_choreography);
        let b_pri = if let Some(ch) = b_choreo {
            ch.primary
        } else if b.team == TeamSide::Player {
            ACCENT_CLUB
        } else {
            ACCENT_RIVAL
        };

        match b.style {
            BeamStyle::CoreStrikeArc => {}
            BeamStyle::BlinkTrace => {
                gizmos.line_2d(p1, p2, b_pri.with_alpha(alpha * 0.65));
                draw_diamond_reticle(
                    &mut gizmos,
                    p2,
                    12.0 * s.max(0.75),
                    b_pri.with_alpha(alpha * 0.80),
                );
                let diff = b.to - b.from;
                let len = diff.length();
                if len > 4.0 {
                    let (style, pri, sec) = b
                        .card_id
                        .map(|cid| vfx::telegraph_visual_for_card(cid, None))
                        .unwrap_or((vfx::TelegraphStyle::TempoWind, b_pri, PAPER_BG));
                    spawn_corridor_cast_vfx(
                        &vp,
                        &mut assets,
                        &mut vfx_mats,
                        style,
                        pri,
                        sec,
                        b.team,
                        b.from,
                        diff / len,
                        len,
                        b.width.max(14.0),
                        cast_age,
                        0.92 * alpha.sqrt(),
                        elapsed,
                        false,
                        false,
                        3.62,
                    );
                }
            }
            BeamStyle::Laser => {
                let clipped_to = clip_segment_end_to_arena(b.from, b.to);
                let arena_diff = clipped_to - b.from;
                let arena_len = arena_diff.length();
                if arena_len > 2.0 {
                    let arena_dir = arena_diff / arena_len;
                    let (style, pri, sec) = b
                        .card_id
                        .map(|cid| vfx::telegraph_visual_for_card(cid, None))
                        .unwrap_or((vfx::TelegraphStyle::Sniper, b_pri, PAPER_BG));
                    spawn_corridor_sweep(
                        &mut commands,
                        &vp,
                        &mut assets,
                        &mut vfx_mats,
                        style,
                        pri,
                        sec,
                        b.team,
                        b.from,
                        arena_dir,
                        arena_len,
                        b.width.max(12.0),
                        1.0 + cast_age,
                        0.84 * alpha.sqrt(),
                        pri,
                        elapsed,
                        in_lab,
                        &mut gizmos,
                        1.63,
                    );
                    spawn_corridor_cast_vfx(
                        &vp,
                        &mut assets,
                        &mut vfx_mats,
                        style,
                        pri,
                        sec,
                        b.team,
                        b.from,
                        arena_dir,
                        arena_len,
                        b.width.max(12.0),
                        cast_age,
                        0.96,
                        elapsed,
                        false,
                        true,
                        3.68,
                    );
                }
            }
            BeamStyle::MeleeSlash => {
                let diff = b.to - b.from;
                let len = diff.length();
                if len > 2.0 {
                    let dir = diff / len;
                    let (style, pri, sec) = b
                        .card_id
                        .map(|cid| vfx::telegraph_visual_for_card(cid, None))
                        .unwrap_or((vfx::TelegraphStyle::HeavyBrawl, b_pri, PAPER_BG));
                    if b.card_id == Some(CardId::JulietteCombustionKick) {
                        let arc_rad = b.width.max(len).max(40.0);
                        spawn_front_arc_telegraph(
                            &vp,
                            &mut assets,
                            &mut vfx_mats,
                            pri,
                            sec,
                            b.team,
                            b.from,
                            dir,
                            arc_rad,
                            1.0 + cast_age,
                            0.86 * alpha.sqrt(),
                            elapsed,
                            in_lab,
                            &mut gizmos,
                            1.63,
                        );
                        spawn_aoe_cast_vfx(
                            &vp,
                            &mut assets,
                            &mut vfx_mats,
                            style,
                            pri,
                            sec,
                            b.team,
                            b.from,
                            arc_rad,
                            Some(dir),
                            cast_age,
                            0.96,
                            elapsed,
                            3.66,
                        );
                    } else {
                        spawn_corridor_sweep(
                            &mut commands,
                            &vp,
                            &mut assets,
                            &mut vfx_mats,
                            style,
                            pri,
                            sec,
                            b.team,
                            b.from,
                            dir,
                            len,
                            b.width.max(14.0),
                            1.0 + cast_age,
                            0.88 * alpha.sqrt(),
                            pri,
                            elapsed,
                            in_lab,
                            &mut gizmos,
                            1.63,
                        );
                        spawn_corridor_cast_vfx(
                            &vp,
                            &mut assets,
                            &mut vfx_mats,
                            style,
                            pri,
                            sec,
                            b.team,
                            b.from,
                            dir,
                            len,
                            b.width.max(14.0),
                            cast_age,
                            0.96,
                            elapsed,
                            false,
                            true,
                            3.66,
                        );
                    }
                }
            }
            BeamStyle::ShockRing => {
                let radius = (b.width * 0.5).max(18.0);
                let (style, pri, sec) = b
                    .card_id
                    .map(|cid| vfx::telegraph_visual_for_card(cid, None))
                    .unwrap_or((vfx::TelegraphStyle::HeavyBrawl, b_pri, PAPER_BG));
                let is_cmd = style == vfx::TelegraphStyle::CommandAura;
                let base_op = if is_cmd {
                    0.52 * alpha.sqrt()
                } else {
                    0.86 * alpha.sqrt()
                };
                let cast_op = if is_cmd {
                    if b.card_id == Some(CardId::KaiGetOff) { 0.78 } else { 0.58 }
                } else {
                    0.95
                };
                spawn_aoe_sweep(
                    &mut commands,
                    &vp,
                    &mut assets,
                    &mut vfx_mats,
                    style,
                    pri,
                    sec,
                    b.team,
                    b.from,
                    radius,
                    1.0 + cast_age,
                    base_op,
                    pri,
                    elapsed,
                    in_lab,
                    &mut gizmos,
                    1.63,
                );
                spawn_aoe_cast_vfx(
                    &vp,
                    &mut assets,
                    &mut vfx_mats,
                    style,
                    pri,
                    sec,
                    b.team,
                    b.from,
                    radius,
                    None,
                    cast_age,
                    cast_op,
                    elapsed,
                    3.64,
                );
            }
        }
    }

    let used_telegraphs = assets.telegraph_transforms.len();
    for (slot, mut t_tf, mut t_vis) in &mut telegraph_quad_q {
        if slot.0 < used_telegraphs {
            *t_tf = assets.telegraph_transforms[slot.0];
            *t_vis = Visibility::Visible;
        } else {
            *t_vis = Visibility::Hidden;
        }
    }
}

pub fn sync_arena_pucks_and_popups(
    _commands: Commands,
    time: Res<Time>,
    vp: Res<PitchViewport>,
    editor: Res<crate::editor::EditorState>,
    vfx_tracker: Res<vfx::VfxTracker>,
    mut match_res: ResMut<MatchResource>,
    pixel_assets: Res<PixelArtAssets>,
    assets: Res<ArenaAssets>,
    mut puck_q: Query<(&StrikerPuck, &mut StrikerAnimState, &mut Transform, &mut Visibility, &Children)>,
    mut ground_q: Query<
        (&StrikerGroundPart, &mut Transform, &mut MeshMaterial2d<ColorMaterial>, &mut Visibility),
        (
            Without<StrikerPuck>,
            Without<StrikerSprite>,
            Without<StrikerBarPart>,
            Without<StrikerStatusPart>,
            Without<StrikerStatusText>,
        ),
    >,
    mut sprite_q: Query<
        (&mut Transform, &mut Sprite),
        (
            With<StrikerSprite>,
            Without<StrikerPuck>,
            Without<StrikerGroundPart>,
            Without<StrikerBarPart>,
            Without<StrikerStatusPart>,
            Without<StrikerStatusText>,
        ),
    >,
    mut bar_q: Query<
        (&StrikerBarPart, &mut Transform, &mut Sprite, &mut Visibility),
        (
            Without<StrikerPuck>,
            Without<StrikerGroundPart>,
            Without<StrikerSprite>,
            Without<StrikerStatusPart>,
            Without<StrikerStatusText>,
        ),
    >,
    mut status_sprite_q: Query<
        (&StrikerStatusPart, &mut Transform, &mut Sprite, &mut Visibility),
        (
            Without<StrikerPuck>,
            Without<StrikerGroundPart>,
            Without<StrikerSprite>,
            Without<StrikerBarPart>,
            Without<StrikerStatusText>,
        ),
    >,
    mut status_text_q: Query<
        (&StrikerStatusText, &mut Transform, &mut Text2d, &mut Visibility),
        (
            Without<StrikerPuck>,
            Without<StrikerGroundPart>,
            Without<StrikerSprite>,
            Without<StrikerBarPart>,
            Without<StrikerStatusPart>,
        ),
    >,
) {
    let s = vp.scale;
    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();
    let hitstop_active = match_res.match_state.arena.hitstop_remaining > 0.0;
    let in_lab = editor.open && editor.lab_mode;

    // 6. Sync Animated Pixel Strikers & Visual-Only Status / Respawn Indicators (zero arena text)
    for (puck, mut anim, mut tf, mut vis, children) in &mut puck_q {
        let st = match_res.match_state.arena.striker(puck.team, puck.role);
        if st.ko_timer > 900.0 || (in_lab && puck.role != RoleSlot::Striker) {
            *vis = Visibility::Hidden;
            continue;
        }
        let wp = vp.to_world(st.pos);
        let derived = st.derived();
        let rad = derived.radius * s;

        let kb_speed = st.knockback_vel.length();
        let discrete_hit = st.hitstun_timer > anim.prev_hitstun + 0.005
            || kb_speed > anim.prev_kb_speed + 28.0
            || (st.last_hit_by.is_some()
                && st.last_hit_age < 0.05
                && anim.prev_last_hit_age >= 0.05
                && st.cards_cast_count == anim.prev_casts);
        if discrete_hit {
            anim.hit_flash_timer = anim.hit_flash_timer.max(0.11);
        }

        if st.cards_cast_count > anim.prev_casts {
            anim.active_ability_card = st.last_cast_card;
            let dur = st
                .last_cast_card
                .map(|c| vfx::move_choreography_for_caster(c, Some(st.id)).anim_duration)
                .unwrap_or(0.56);
            anim.ability_anim_duration = dur;
            anim.ability_anim_timer = dur;
        } else if st.contribution.core_strikes > anim.prev_strikes && anim.ability_anim_timer <= 0.0 {
            anim.basic_strike_timer = 0.32;
        }
        anim.prev_hitstun = st.hitstun_timer;
        anim.prev_kb_speed = kb_speed;
        anim.prev_last_hit_age = st.last_hit_age;
        anim.prev_strikes = st.contribution.core_strikes;
        anim.prev_casts = st.cards_cast_count;
        anim.basic_strike_timer = (anim.basic_strike_timer - dt).max(0.0);
        anim.ability_anim_timer = (anim.ability_anim_timer - dt).max(0.0);
        anim.hit_flash_timer = (anim.hit_flash_timer - dt).max(0.0);
        anim.afterimage_timer = (anim.afterimage_timer - dt).max(0.0);
        anim.anim_clock += dt;

        let lost_control = has_lost_character_control(st);
        if lost_control {
            anim.ability_anim_timer = 0.0;
            anim.basic_strike_timer = 0.0;
        }
        let sprite_size = (derived.radius * 3.85 * s).max(38.0);

        let facing_sign = if st.facing.x < -0.05 { -1.0_f32 } else { 1.0_f32 };
        let mut sprite_offset = Vec2::ZERO;
        let mut sprite_rot = 0.0_f32;
        let mut sprite_scale = Vec3::ONE;

        let is_goal_scorer_cel = !in_lab
            && matches!(match_res.match_state.phase, MatchPhase::GoalCelebration { .. })
            && match_res
                .match_state
                .arena
                .last_goal_info
                .as_ref()
                .is_some_and(|g| g.scoring_team == puck.team && g.scorer_slot == puck.role);
        let uncancellable_windup = st.windup_card.is_some()
            && (st.has_status(StatusKind::Unstoppable) || st.is_uncancellable_force_palm());
        let (row, frame_col): (usize, usize) = if st.is_ko() {
            (5, ((anim.anim_clock * 5.0) as usize) % 4)
        } else if is_goal_scorer_cel {
            sprite_offset.y = 8.0 * s * (elapsed * 7.0).sin().abs();
            (8, ((elapsed * 6.0) as usize) % 4)
        } else if let Some(leap) = &st.active_leap {
            let choreo = vfx::move_choreography_for_caster(leap.card_id, Some(st.id));
            let prog = (leap.elapsed / leap.duration.max(0.05)).clamp(0.0, 1.0);
            let k = ((prog * 4.0) as usize).min(3);
            sprite_rot = -facing_sign * 0.18 * (0.45 - prog);
            if prog < 0.18 || prog > 0.85 {
                sprite_scale = Vec3::new(1.12, 0.88, 1.0);
            }
            let (r, c) = choreo.frames[k];
            (r as usize, c as usize)
        } else if let Some(dash) = &st.active_dash {
            let ch = vfx::move_choreography_for_caster(dash.card_id, Some(st.id));
            let f = if ((anim.anim_clock * 14.0) as usize) % 2 == 0 {
                ch.frames[1]
            } else {
                ch.frames[2]
            };
            (f.0 as usize, f.1 as usize)
        } else if uncancellable_windup {
            sprite_scale = Vec3::new(1.12, 0.88, 1.0);
            let w_card = st.windup_card.expect("windup present").0;
            let f0 = vfx::move_choreography_for_caster(w_card, Some(st.id)).frames[0];
            (f0.0 as usize, f0.1 as usize)
        } else if lost_control {
            if st.has_status(StatusKind::Frozen) {
                (4, 1)
            } else if st.has_status(StatusKind::Grappled) {
                (4, ((anim.anim_clock * 6.0) as usize % 2) + 1)
            } else if st.hitstun_timer > 0.0 {
                let stun_prog = (1.0 - (st.hitstun_timer / 0.36).clamp(0.0, 1.0)).clamp(0.0, 0.99);
                (4, (stun_prog * 4.0) as usize)
            } else {
                (4, 2)
            }
        } else if anim.ability_anim_timer > 0.0 {
            let choreo = anim
                .active_ability_card
                .map(|c| vfx::move_choreography_for_caster(c, Some(st.id)));
            let prog = 1.0
                - (anim.ability_anim_timer / anim.ability_anim_duration.max(0.05)).clamp(0.0, 1.0);
            let k = ((prog * 4.0) as usize).min(3);
            let (mut target_row, mut col) = choreo
                .map(|ch| (ch.frames[k].0 as usize, ch.frames[k].1 as usize))
                .unwrap_or((6, k));
            if let Some(ch) = choreo {
                match ch.body_motion {
                    vfx::BodyMotion::HeavyLunge => {
                        let thrust = (prog * std::f32::consts::PI).sin();
                        sprite_offset.x = facing_sign * 14.0 * s * thrust;
                        sprite_rot = -facing_sign * 0.15 * thrust;
                        sprite_scale = Vec3::new(1.0 + 0.16 * thrust, 1.0 - 0.08 * thrust, 1.0);
                    }
                    vfx::BodyMotion::UppercutRise => {
                        let rise = (prog * std::f32::consts::PI).sin();
                        sprite_offset.y = 22.0 * s * rise;
                        sprite_scale = Vec3::new(0.92, 1.16 * (0.9 + 0.1 * rise), 1.0);
                    }
                    vfx::BodyMotion::LowSweep => {
                        let sweep = (prog * std::f32::consts::PI).sin();
                        sprite_offset.x = facing_sign * 10.0 * s * sweep;
                        sprite_offset.y = -5.0 * s * sweep;
                        sprite_rot = facing_sign * 0.18 * sweep;
                    }
                    vfx::BodyMotion::AerialDive => {
                        let arc = (prog * std::f32::consts::PI).sin();
                        sprite_offset.y = 24.0 * s * arc;
                        sprite_rot = -facing_sign * 0.14 * (0.5 - prog);
                        if prog > 0.78 {
                            sprite_scale = Vec3::new(1.18, 0.84, 1.0);
                        }
                    }
                    vfx::BodyMotion::SpinCyclone => {
                        sprite_offset.y = 10.0 * s * (prog * std::f32::consts::PI).sin();
                        sprite_rot = facing_sign * TAU * prog;
                    }
                    vfx::BodyMotion::RapidFlurry => {
                        let jab = (prog * std::f32::consts::PI * 7.0).sin();
                        sprite_offset.x = facing_sign * 6.0 * s * jab;
                        sprite_scale = Vec3::new(1.0 + 0.08 * jab.abs(), 0.96, 1.0);
                        let fk = if ((prog * 10.0) as usize) % 2 == 0 { 1 } else { 2 };
                        target_row = ch.frames[fk].0 as usize;
                        col = ch.frames[fk].1 as usize;
                    }
                    vfx::BodyMotion::RecoilShot => {
                        let kick = (1.0 - prog) * (prog * 3.5).min(1.0);
                        sprite_offset.x = -facing_sign * 10.0 * s * kick;
                    }
                    vfx::BodyMotion::SniperBrace => {
                        sprite_offset.x = -facing_sign * 5.0 * s * (prog * std::f32::consts::PI).sin();
                        sprite_scale = Vec3::new(1.06, 0.96, 1.0);
                    }
                    vfx::BodyMotion::CapeTwirl => {
                        sprite_rot = facing_sign * 0.24 * (prog * std::f32::consts::TAU).sin();
                        sprite_offset.y = 9.0 * s * (prog * std::f32::consts::PI).sin();
                    }
                    vfx::BodyMotion::GuardBrace => {
                        sprite_scale = Vec3::new(1.14, 0.88, 1.0);
                    }
                    vfx::BodyMotion::BellyCharge => {
                        let surge = (prog * std::f32::consts::PI).sin();
                        sprite_offset.x = facing_sign * 12.0 * s * surge;
                        sprite_scale = Vec3::new(1.18, 0.90, 1.0);
                    }
                    vfx::BodyMotion::ChainWhip => {
                        let snap = (prog * std::f32::consts::TAU).sin();
                        sprite_rot = -facing_sign * 0.18 * snap;
                        sprite_offset.x = facing_sign * 8.0 * s * snap.abs();
                    }
                    vfx::BodyMotion::RallyCommand => {
                        sprite_offset.y = 10.0 * s * (prog * std::f32::consts::PI).sin();
                        sprite_scale = Vec3::new(0.96, 1.12, 1.0);
                    }
                    vfx::BodyMotion::HexChannel => {
                        sprite_offset.y = 6.0 * s * (prog * 8.0).sin();
                    }
                    vfx::BodyMotion::ShadowGlide => {
                        sprite_offset.x = facing_sign * 9.0 * s * (prog * std::f32::consts::PI).sin();
                        sprite_scale = Vec3::new(1.12, 0.92, 1.0);
                    }
                    vfx::BodyMotion::GroundSlamFist => {
                        let slam = if prog < 0.45 {
                            -(prog / 0.45) * 14.0
                        } else {
                            let imp = ((prog - 0.45) / 0.55).clamp(0.0, 1.0);
                            14.0 * (1.0 - imp) - 6.0 * (imp * std::f32::consts::PI).sin()
                        };
                        sprite_offset.y = slam * s;
                        sprite_rot = -facing_sign * 0.14 * (prog * std::f32::consts::PI).sin();
                    }
                    vfx::BodyMotion::RoundhouseSweep => {
                        let swing = (prog * std::f32::consts::PI).sin();
                        sprite_offset.x = facing_sign * 11.0 * s * swing;
                        sprite_rot = -facing_sign * 0.28 * (prog * std::f32::consts::TAU).sin();
                    }
                    vfx::BodyMotion::BoxerCounterGuard => {
                        let brace = (prog * std::f32::consts::PI).sin();
                        sprite_offset.x = -facing_sign * 4.0 * s * brace;
                        sprite_scale = Vec3::new(1.06, 0.94, 1.0);
                    }
                    vfx::BodyMotion::PalmStrikeThrust => {
                        let strike = (prog * std::f32::consts::PI).sin();
                        sprite_offset.x = facing_sign * 13.0 * s * strike;
                        sprite_rot = -facing_sign * 0.12 * strike;
                    }
                    vfx::BodyMotion::GrappleClinch => {
                        let pull = (prog * std::f32::consts::TAU).sin();
                        sprite_offset.x = facing_sign * 9.0 * s * pull.abs();
                        sprite_rot = facing_sign * 0.16 * pull;
                    }
                }
            }
            (target_row.min(9), col.min(3))
        } else if anim.basic_strike_timer > 0.0 {
            let prog = 1.0 - (anim.basic_strike_timer / 0.32).clamp(0.0, 1.0);
            (3, ((prog * 4.0) as usize).min(3))
        } else if let Some((w_card, _)) = st.windup_card {
            sprite_scale = Vec3::new(1.12, 0.88, 1.0);
            let f0 = vfx::move_choreography_for_caster(w_card, Some(st.id)).frames[0];
            (f0.0 as usize, f0.1 as usize)
        } else if let Some(dash) = &st.active_dash {
            let ch = vfx::move_choreography_for_caster(dash.card_id, Some(st.id));
            let f = if ((anim.anim_clock * 14.0) as usize) % 2 == 0 {
                ch.frames[1]
            } else {
                ch.frames[2]
            };
            (f.0 as usize, f.1 as usize)
        } else if st.has_status(StatusKind::Evading) {
            (2, ((anim.anim_clock * 14.0) as usize) % 4)
        } else if st.vel.length() > 28.0 {
            (1, ((anim.anim_clock * 11.0) as usize) % 4)
        } else {
            (0, ((anim.anim_clock * 5.5) as usize) % 4)
        };
        let atlas_idx = row * 4 + frame_col;
        let flip_x = st.facing.x < -0.05;

        if lost_control && st.knockback_vel.length() > 165.0 {
            sprite_scale = Vec3::new(0.88, 1.15, 1.0);
        }

        let ko_respawn_time = read_db(|db| db.physics.ko_respawn_time).max(0.5);
        let ko_elapsed = if st.is_ko() {
            (ko_respawn_time - st.ko_timer).max(0.0)
        } else {
            0.0
        };
        let hide_ko_body = st.is_ko() && ko_elapsed > 0.55;

        let jitter_x = if lost_control && (hitstop_active || anim.hit_flash_timer > 0.02) {
            let intensity = (kb_speed / 360.0).clamp(0.4, 1.35);
            (elapsed * 75.0).sin() * 4.2 * intensity
        } else {
            0.0
        };
        let is_sf_caster = !in_lab
            && vfx_tracker.super_freeze_timer > 0.0
            && matches!(
                vfx_tracker.super_freeze_caster,
                Some((t, r, _, _)) if t == puck.team && r == puck.role
            );
        tf.translation = Vec3::new(
            wp.x + jitter_x,
            wp.y,
            if is_sf_caster {
                7.6
            } else if anim.ability_anim_timer > 0.18 || anim.basic_strike_timer > 0.16 || lost_control {
                5.6
            } else {
                5.0
            },
        );
        *vis = if hide_ko_body {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };

        let ko_alpha: f32 = if st.is_ko() {
            (1.0_f32 - ko_elapsed / 0.55).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let sprite_tint = if st.is_ko() {
            Color::srgba(0.95, 0.85, 0.90, ko_alpha)
        } else if lost_control && (hitstop_active || anim.hit_flash_timer > 0.02) {
            Color::srgb(2.3, 2.1, 1.9)
        } else if anim.hit_flash_timer > 0.0 {
            Color::srgb(1.85, 1.65, 1.5)
        } else if st.is_untargetable() {
            Color::srgba(0.68, 0.92, 1.30, 0.52)
        } else if st.has_status(StatusKind::Evading) {
            Color::srgb(0.65, 1.25, 1.45)
        } else if st.has_status(StatusKind::Breakdown) {
            Color::srgb(0.92, 0.62, 1.15)
        } else if st.has_status(StatusKind::Frozen) {
            Color::srgb(0.55, 0.92, 1.35)
        } else if st.has_status(StatusKind::Hexed) || st.has_status(StatusKind::Shrunk) {
            Color::srgb(0.98, 0.52, 1.18)
        } else if st.status_stacks(StatusKind::Burn) > 0.0 {
            Color::srgb(1.25, 0.72, 0.50)
        } else {
            Color::WHITE
        };

        let air_h = st.airborne_height();
        let air_y = air_h * s;
        let y_bar = sprite_size * 0.60 + air_y;
        let is_staggered = st.has_status(StatusKind::Staggered);
        let pulse = if ((elapsed * 10.0) as i32) % 2 == 0 {
            1.0
        } else {
            0.55
        };

        let stag_pct = (st.stagger / derived.max_stagger).clamp(0.0, 1.0);
        let guard_pct = (st.guard / derived.max_stagger).clamp(0.0, 1.0);
        let stam_pct = (st.stamina / derived.max_stamina).clamp(0.0, 1.0);
        let bar_max_w = 48.0_f32;
        let sh_shrink = 1.0 - (air_h / 240.0).clamp(0.0, 0.45);

        let mut active_statuses: Vec<(StatusKind, f32)> = Vec::with_capacity(MAX_STATUS_SLOTS);
        if !st.is_ko() {
            for sf in &st.statuses {
                if sf.remaining <= 0.0 || active_statuses.iter().any(|(k, _)| *k == sf.kind) {
                    continue;
                }
                let val = if sf.kind.is_stackable() {
                    st.status_stacks(sf.kind)
                } else {
                    sf.potency
                };
                active_statuses.push((sf.kind, val));
            }
            active_statuses.sort_by_key(|(k, _)| k.display_priority());
            active_statuses.truncate(MAX_STATUS_SLOTS);
        }
        let status_count = active_statuses.len();
        let status_y = y_bar - 13.5;
        let status_step = 15.0_f32;

        for &child in children.iter() {
            if let Ok((part, mut gtf, mut gmat, mut gvis)) = ground_q.get_mut(child) {
                *gvis = if st.is_ko() {
                    Visibility::Hidden
                } else {
                    Visibility::Visible
                };
                match part {
                    StrikerGroundPart::Shadow => {
                        gtf.translation = Vec3::new(0.0, -rad * 0.16, -3.8);
                        gtf.scale = Vec3::new(rad * 0.88 * sh_shrink, rad * 0.42 * sh_shrink, 1.0);
                    }
                    StrikerGroundPart::RingOuter => {
                        let ring_scale = if !st.is_ko() && st.windup_card.is_some() {
                            1.12
                        } else if !st.is_ko() && is_staggered {
                            1.06
                        } else {
                            1.00
                        };
                        gtf.translation = Vec3::new(0.0, 0.0, -3.7);
                        gtf.scale = Vec3::new(rad * ring_scale, rad * ring_scale, 1.0);
                        gmat.0 = if st.is_ko() {
                            assets.ring_ko_mat.clone()
                        } else if st.windup_card.is_some() {
                            assets.ring_gold_mat.clone()
                        } else if is_staggered && ((elapsed * 10.0) as i32) % 2 == 0 {
                            assets.ring_gold_mat.clone()
                        } else if st.team == TeamSide::Player {
                            assets.ring_club_mat.clone()
                        } else {
                            assets.ring_rival_mat.clone()
                        };
                    }
                    StrikerGroundPart::RingInner => {
                        gtf.translation = Vec3::new(0.0, 0.0, -3.65);
                        gtf.scale = Vec3::new(rad * 0.86, rad * 0.86, 1.0);
                    }
                }
            }
            if let Ok((mut stf, mut sp)) = sprite_q.get_mut(child) {
                if anim.current_id != Some(st.id) {
                    anim.current_id = Some(st.id);
                    sp.image = pixel_assets.striker_sheet(st.id);
                }
                if let Some(atlas) = sp.texture_atlas.as_mut() {
                    atlas.index = atlas_idx;
                }
                sp.flip_x = flip_x;
                sp.color = sprite_tint;
                sp.custom_size = Some(Vec2::splat(sprite_size));
                stf.translation = Vec3::new(
                    sprite_offset.x,
                    sprite_size * 0.20 + sprite_offset.y + air_y,
                    0.2 + if air_y > 2.0 { 1.4 } else { 0.0 },
                );
                stf.rotation = Quat::from_rotation_z(sprite_rot);
                stf.scale = sprite_scale;
            }
            if let Ok((bpart, mut btf, mut bsp, mut bvis)) = bar_q.get_mut(child) {
                if st.is_ko() {
                    *bvis = Visibility::Hidden;
                } else {
                    *bvis = Visibility::Visible;
                    match bpart {
                        StrikerBarPart::Shadow => {
                            btf.translation = Vec3::new(2.0, y_bar - 2.0, 2.0);
                        }
                        StrikerBarPart::Rim => {
                            btf.translation = Vec3::new(0.0, y_bar, 2.1);
                            bsp.color = if is_staggered && pulse > 0.8 {
                                ACCENT_GOLD
                            } else {
                                PAPER_BG
                            };
                        }
                        StrikerBarPart::Bg => {
                            btf.translation = Vec3::new(0.0, y_bar, 2.2);
                        }
                        StrikerBarPart::StaggerFill => {
                            let w = bar_max_w * stag_pct;
                            btf.translation = Vec3::new(-bar_max_w * 0.5 + w * 0.5, y_bar + 1.3, 2.3);
                            bsp.custom_size = Some(Vec2::new(w, 4.0));
                            bsp.color = if is_staggered {
                                ACCENT_GOLD
                            } else if st.team == TeamSide::Player {
                                ACCENT_CLUB
                            } else {
                                ACCENT_RIVAL
                            };
                        }
                        StrikerBarPart::GuardFill => {
                            if st.guard > 1.0 {
                                let w = bar_max_w * guard_pct;
                                btf.translation = Vec3::new(-bar_max_w * 0.5 + w * 0.5, y_bar + 1.3, 2.35);
                                bsp.custom_size = Some(Vec2::new(w, 4.0));
                            } else {
                                *bvis = Visibility::Hidden;
                            }
                        }
                        StrikerBarPart::StaminaFill => {
                            let w = bar_max_w * stam_pct;
                            btf.translation = Vec3::new(-bar_max_w * 0.5 + w * 0.5, y_bar - 2.1, 2.3);
                            bsp.custom_size = Some(Vec2::new(w, 1.8));
                        }
                    }
                }
            }
            if let Ok((spart, mut sttf, mut stsp, mut stvis)) = status_sprite_q.get_mut(child) {
                let slot = match spart {
                    StrikerStatusPart::SlotBg(idx) | StrikerStatusPart::SlotIcon(idx) => *idx,
                };
                if let Some(&(kind, _)) = active_statuses.get(slot) {
                    let x = (slot as f32 - (status_count as f32 - 1.0) * 0.5) * status_step;
                    *stvis = Visibility::Visible;
                    match spart {
                        StrikerStatusPart::SlotBg(_) => {
                            sttf.translation = Vec3::new(x, status_y, 2.40);
                        }
                        StrikerStatusPart::SlotIcon(_) => {
                            sttf.translation = Vec3::new(x, status_y, 2.45);
                            stsp.image = pixel_assets.status_icon(kind);
                        }
                    }
                } else {
                    *stvis = Visibility::Hidden;
                }
            }
            if let Ok((tpart, mut ttf, mut t2d, mut tvis)) = status_text_q.get_mut(child) {
                let slot = match tpart {
                    StrikerStatusText::Shadow(idx) | StrikerStatusText::Count(idx) => *idx,
                };
                if let Some(&(kind, val)) = active_statuses.get(slot) {
                    if kind.is_stackable() || val >= 1.5 {
                        let x = (slot as f32 - (status_count as f32 - 1.0) * 0.5) * status_step;
                        let stacks = if kind == StatusKind::TakeAim {
                            val.round().clamp(0.0, 100.0) as u32
                        } else {
                            val.round().max(1.0) as u32
                        };
                        t2d.0 = stacks.to_string();
                        *tvis = Visibility::Visible;
                        match tpart {
                            StrikerStatusText::Shadow(_) => {
                                ttf.translation = Vec3::new(x + 4.5, status_y - 4.2, 2.50);
                            }
                            StrikerStatusText::Count(_) => {
                                ttf.translation = Vec3::new(x + 3.8, status_y - 3.5, 2.55);
                            }
                        }
                    } else {
                        *tvis = Visibility::Hidden;
                    }
                } else {
                    *tvis = Visibility::Hidden;
                }
            }
        }
    }

    match_res.seen_event_count = match_res.match_state.events.len();
}

fn clip_segment_end_to_arena(start: Vec2, end: Vec2) -> Vec2 {
    let d = end - start;
    let mut t_max = 1.0_f32;
    if d.x.abs() > 1e-4 {
        let bx = if d.x > 0.0 { ARENA_HALF_W } else { -ARENA_HALF_W };
        let tx = (bx - start.x) / d.x;
        if tx >= 0.0 {
            t_max = t_max.min(tx);
        }
    }
    if d.y.abs() > 1e-4 {
        let by = if d.y > 0.0 { ARENA_HALF_H } else { -ARENA_HALF_H };
        let ty = (by - start.y) / d.y;
        if ty >= 0.0 {
            t_max = t_max.min(ty);
        }
    }
    start + d * t_max.clamp(0.0, 1.0)
}

fn draw_oriented_box_gizmo(
    gizmos: &mut Gizmos,
    vp: &PitchViewport,
    origin: Vec2,
    dir: Vec2,
    length: f32,
    half_width: f32,
    color: Color,
) {
    let d = dir.normalize_or_zero();
    let d = if d.length_squared() < 1e-4 { Vec2::X } else { d };
    let perp = Vec2::new(-d.y, d.x);
    let a = vp.to_world(origin + perp * half_width);
    let b = vp.to_world(origin + d * length + perp * half_width);
    let c = vp.to_world(origin + d * length - perp * half_width);
    let e = vp.to_world(origin - perp * half_width);
    gizmos.linestrip_2d([a, b, c, e, a], color);
}

fn draw_lab_blueprint_and_hitboxes(
    vp: &PitchViewport,
    editor: &crate::editor::EditorState,
    arena: &os_core::ArenaState,
    elapsed: f32,
    gizmos: &mut Gizmos,
) {
    let s = vp.scale;
    // Grid rulers every 100u
    let grid_col = Color::srgba(0.28, 0.42, 0.58, 0.30);
    let axis_col = Color::srgba(0.40, 0.58, 0.78, 0.50);
    for gx in (-7..=7).map(|k| k as f32 * 100.0) {
        if gx.abs() > ARENA_HALF_W {
            continue;
        }
        let col = if gx == 0.0 { axis_col } else { grid_col };
        gizmos.line_2d(
            vp.to_world(Vec2::new(gx, -ARENA_HALF_H)),
            vp.to_world(Vec2::new(gx, ARENA_HALF_H)),
            col,
        );
    }
    for gy in (-4..=4).map(|k| k as f32 * 100.0) {
        if gy.abs() > ARENA_HALF_H {
            continue;
        }
        let col = if gy == 0.0 { axis_col } else { grid_col };
        gizmos.line_2d(
            vp.to_world(Vec2::new(-ARENA_HALF_W, gy)),
            vp.to_world(Vec2::new(ARENA_HALF_W, gy)),
            col,
        );
    }

    // Crisp outer pitch & goal boundaries
    let tl = vp.to_world(Vec2::new(-ARENA_HALF_W, ARENA_HALF_H));
    let tr = vp.to_world(Vec2::new(ARENA_HALF_W, ARENA_HALF_H));
    let br = vp.to_world(Vec2::new(ARENA_HALF_W, -ARENA_HALF_H));
    let bl = vp.to_world(Vec2::new(-ARENA_HALF_W, -ARENA_HALF_H));
    gizmos.linestrip_2d([tl, tr, br, bl, tl], Color::srgba(0.60, 0.78, 0.96, 0.85));
    for side in [TeamSide::Player, TeamSide::Opponent] {
        let gx = if side == TeamSide::Player {
            -ARENA_HALF_W
        } else {
            ARENA_HALF_W
        };
        gizmos.line_2d(
            vp.to_world(Vec2::new(gx, -GOAL_HALF_H)),
            vp.to_world(Vec2::new(gx, GOAL_HALF_H)),
            ACCENT_GOLD.with_alpha(0.35),
        );
        let open_half_h = arena.goal_gate_open_half_height(side);
        let leaf_h = (GOAL_HALF_H - open_half_h).max(0.0);
        if leaf_h > 1.0 {
            let side_col = if side == TeamSide::Player {
                ACCENT_CLUB
            } else {
                ACCENT_RIVAL
            };
            for sign_y in [-1.0_f32, 1.0] {
                gizmos.line_2d(
                    vp.to_world(Vec2::new(gx, sign_y * open_half_h)),
                    vp.to_world(Vec2::new(gx, sign_y * GOAL_HALF_H)),
                    side_col,
                );
            }
        }
    }

    let caster = arena.striker(TeamSide::Player, RoleSlot::Striker);
    let dummy = arena.striker(TeamSide::Opponent, RoleSlot::Striker);
    let caster_wp = vp.to_world(caster.pos);
    let caster_rad = caster.derived().radius;

    // Hurtbox circles for Caster, Dummy, Core
    gizmos.circle_2d(
        Isometry2d::from_translation(caster_wp),
        caster_rad * s,
        ACCENT_CLUB,
    );
    if !dummy.is_ko() {
        gizmos.circle_2d(
            Isometry2d::from_translation(vp.to_world(dummy.pos)),
            dummy.derived().radius * s,
            ACCENT_RIVAL,
        );
    }
    gizmos.circle_2d(
        Isometry2d::from_translation(vp.to_world(arena.core.pos)),
        CORE_RADIUS * s,
        ACCENT_GOLD,
    );

    // Concentric range rings (100u .. 500u)
    if editor.show_range_rings {
        for r_u in [100.0_f32, 200.0, 300.0, 400.0, 500.0] {
            let alpha = if (r_u as i32) % 200 == 0 { 0.42 } else { 0.22 };
            gizmos.circle_2d(
                Isometry2d::from_translation(caster_wp),
                r_u * s,
                Color::srgba(0.45, 0.82, 1.0, alpha),
            );
        }
    }

    // Aim reticle + ray
    let aim_wp = vp.to_world(editor.lab_aim_pos);
    let raw_aim = editor.lab_aim_pos - caster.pos;
    let aim_dir = if raw_aim.length_squared() < 1e-4 {
        Vec2::X
    } else {
        raw_aim.normalize()
    };
    gizmos.line_2d(caster_wp, aim_wp, Color::srgba(0.95, 0.90, 0.40, 0.45));
    draw_diamond_reticle(gizmos, aim_wp, 8.5, ACCENT_GOLD);

    // Selected Move Live Hitbox Geometries
    if editor.show_hitboxes {
        if let Some(card) = read_db(|db| db.cards.iter().find(|c| c.id == editor.selected_card).cloned()) {
            let mob_mult = (caster.derived().move_speed / 230.0).clamp(0.75, 1.45);
            let prof = vfx::ability_vfx_profile(card.id);
            let hitbox_col = prof.primary.with_alpha(0.92);
            let sub_col = ACCENT_GOLD.with_alpha(0.78);

            for eff in &card.effects {
                match eff {
                    CardEffect::MeleeStrike {
                        range,
                        half_width,
                        is_radial,
                        strike_mod,
                        ..
                    } => {
                        if *is_radial {
                            gizmos.circle_2d(
                                Isometry2d::from_translation(caster_wp),
                                *range * s,
                                hitbox_col,
                            );
                        } else if strike_mod.front_arc_180 {
                            let base_ang = aim_dir.y.atan2(aim_dir.x);
                            let arc_segs = 20_usize;
                            let mut arc_pts = Vec::with_capacity(arc_segs + 2);
                            for i in 0..=arc_segs {
                                let t = -std::f32::consts::FRAC_PI_2
                                    + (i as f32 / arc_segs as f32) * std::f32::consts::PI;
                                let a = base_ang + t;
                                arc_pts.push(vp.to_world(
                                    caster.pos + Vec2::new(a.cos(), a.sin()) * (*range),
                                ));
                            }
                            arc_pts.push(arc_pts[0]);
                            gizmos.linestrip_2d(arc_pts, hitbox_col);
                        } else {
                            draw_oriented_box_gizmo(
                                gizmos,
                                vp,
                                caster.pos,
                                aim_dir,
                                *range,
                                *half_width,
                                hitbox_col,
                            );
                            gizmos.circle_2d(
                                Isometry2d::from_translation(vp.to_world(caster.pos + aim_dir * (*range))),
                                *half_width * s,
                                sub_col,
                            );
                        }
                    }
                    CardEffect::DashHit { distance, .. } => {
                        let d_dist = *distance * mob_mult;
                        let body_hw = caster_rad + 14.0;
                        draw_oriented_box_gizmo(
                            gizmos,
                            vp,
                            caster.pos,
                            aim_dir,
                            d_dist,
                            body_hw,
                            hitbox_col,
                        );
                        gizmos.circle_2d(
                            Isometry2d::from_translation(vp.to_world(caster.pos + aim_dir * d_dist)),
                            body_hw * s,
                            sub_col,
                        );
                    }
                    CardEffect::LeapSlam { radius, .. } => {
                        let max_jump = 340.0 * mob_mult;
                        let delta = editor.lab_aim_pos - caster.pos;
                        let land = if delta.length() > max_jump {
                            caster.pos + aim_dir * max_jump
                        } else {
                            editor.lab_aim_pos
                        };
                        gizmos.line_2d(caster_wp, vp.to_world(land), sub_col);
                        gizmos.circle_2d(
                            Isometry2d::from_translation(caster_wp),
                            max_jump * s,
                            Color::srgba(1.0, 0.72, 0.25, 0.35),
                        );
                        gizmos.circle_2d(
                            Isometry2d::from_translation(vp.to_world(land)),
                            *radius * s,
                            hitbox_col,
                        );
                    }
                    CardEffect::InstantBeam {
                        range, half_width, ..
                    } => {
                        draw_oriented_box_gizmo(
                            gizmos,
                            vp,
                            caster.pos,
                            aim_dir,
                            *range,
                            *half_width,
                            hitbox_col,
                        );
                    }
                    CardEffect::SpawnProjectile {
                        count,
                        spread_rad,
                        speed,
                        radius,
                        lifetime,
                        ..
                    } => {
                        let n = (*count).max(1);
                        let travel = *speed * *lifetime;
                        for k in 0..n {
                            let frac = if n == 1 {
                                0.0
                            } else {
                                k as f32 / (n - 1) as f32 - 0.5
                            };
                            let ang = aim_dir.y.atan2(aim_dir.x) + frac * *spread_rad;
                            let pdir = Vec2::new(ang.cos(), ang.sin());
                            draw_oriented_box_gizmo(
                                gizmos,
                                vp,
                                caster.pos + pdir * 16.0,
                                pdir,
                                travel,
                                *radius,
                                hitbox_col,
                            );
                            gizmos.circle_2d(
                                Isometry2d::from_translation(
                                    vp.to_world(caster.pos + pdir * (travel + 16.0)),
                                ),
                                *radius * s,
                                sub_col,
                            );
                        }
                    }
                    CardEffect::BlinkAndShoot { .. } => {
                        let max_warp = 340.0 * mob_mult;
                        let delta = editor.lab_aim_pos - caster.pos;
                        let warp_pt = if delta.length() > max_warp {
                            caster.pos + aim_dir * max_warp
                        } else {
                            editor.lab_aim_pos
                        };
                        gizmos.line_2d(caster_wp, vp.to_world(warp_pt), sub_col);
                        gizmos.circle_2d(
                            Isometry2d::from_translation(vp.to_world(warp_pt)),
                            caster_rad * s,
                            sub_col,
                        );
                        draw_oriented_box_gizmo(
                            gizmos,
                            vp,
                            warp_pt,
                            aim_dir,
                            645.0,
                            15.0,
                            hitbox_col,
                        );
                    }
                    CardEffect::SpawnCreation { radius, .. } => {
                        let delta = editor.lab_aim_pos - caster.pos;
                        let pt = if delta.length() > 360.0 {
                            caster.pos + aim_dir * 360.0
                        } else {
                            editor.lab_aim_pos
                        };
                        gizmos.circle_2d(
                            Isometry2d::from_translation(vp.to_world(pt)),
                            *radius * s,
                            hitbox_col,
                        );
                    }
                    CardEffect::SpawnTofuDish { .. } => {
                        let pt = caster.pos + aim_dir * raw_aim.length().min(280.0);
                        gizmos.circle_2d(
                            Isometry2d::from_translation(vp.to_world(pt)),
                            28.0 * s,
                            hitbox_col,
                        );
                    }
                    CardEffect::ThrowSoondubu {
                        range,
                        bowl_radius,
                        ..
                    } => {
                        let pt = caster.pos + aim_dir * raw_aim.length().min(*range);
                        gizmos.circle_2d(
                            Isometry2d::from_translation(vp.to_world(pt)),
                            *bowl_radius * s,
                            hitbox_col,
                        );
                    }
                    CardEffect::SpawnTofuWall {
                        range,
                        block_count,
                        block_radius,
                        spacing,
                        ..
                    } => {
                        let dist = raw_aim.length().clamp(85.0, *range);
                        let center = caster.pos + aim_dir * dist;
                        let perp = Vec2::new(-aim_dir.y, aim_dir.x);
                        let cnt = (*block_count).max(1);
                        for i in 0..cnt {
                            let off = (i as f32 - (cnt - 1) as f32 * 0.5) * *spacing;
                            let bpos = center + perp * off;
                            gizmos.circle_2d(
                                Isometry2d::from_translation(vp.to_world(bpos)),
                                *block_radius * s,
                                hitbox_col,
                            );
                        }
                    }
                    CardEffect::TofuSmashDouble {
                        range, half_width, ..
                    } => {
                        draw_oriented_box_gizmo(
                            gizmos,
                            vp,
                            caster.pos,
                            aim_dir,
                            *range,
                            *half_width,
                            hitbox_col,
                        );
                    }
                    CardEffect::Blueprint(bp) => {
                        if let Some(ref proj) = bp.projectile {
                            let travel = proj.speed * proj.lifetime;
                            let n = proj.count.max(1);
                            for k in 0..n {
                                let frac = if n == 1 {
                                    0.0
                                } else {
                                    k as f32 / (n - 1) as f32 - 0.5
                                };
                                let ang = aim_dir.y.atan2(aim_dir.x) + frac * proj.spread_rad;
                                let pdir = Vec2::new(ang.cos(), ang.sin());
                                draw_oriented_box_gizmo(
                                    gizmos,
                                    vp,
                                    caster.pos + pdir * 16.0,
                                    pdir,
                                    travel,
                                    proj.radius,
                                    hitbox_col,
                                );
                            }
                        }
                        if let Some(ref melee) = bp.melee {
                            if melee.is_radial {
                                gizmos.circle_2d(
                                    Isometry2d::from_translation(vp.to_world(caster.pos)),
                                    melee.range * s,
                                    hitbox_col,
                                );
                            } else {
                                draw_oriented_box_gizmo(
                                    gizmos,
                                    vp,
                                    caster.pos,
                                    aim_dir,
                                    melee.range,
                                    melee.half_width,
                                    hitbox_col,
                                );
                            }
                        }
                        if let Some(ref dash) = bp.dash {
                            draw_oriented_box_gizmo(
                                gizmos,
                                vp,
                                caster.pos,
                                aim_dir,
                                dash.distance,
                                32.0,
                                hitbox_col,
                            );
                        }
                        if let Some(ref spawn) = bp.spawn {
                            let pt = caster.pos + aim_dir * raw_aim.length().min(spawn.range);
                            gizmos.circle_2d(
                                Isometry2d::from_translation(vp.to_world(pt)),
                                spawn.radius.max(20.0) * s,
                                hitbox_col,
                            );
                        }
                    }
                    CardEffect::SpawnButterflies { count, .. } => {
                        let n = (*count).max(1);
                        let travel = 560.0 * 1.45;
                        for k in 0..n {
                            let frac = if n == 1 {
                                0.0
                            } else {
                                k as f32 / (n - 1) as f32 - 0.5
                            };
                            let ang = aim_dir.y.atan2(aim_dir.x) + frac * 0.65;
                            let pdir = Vec2::new(ang.cos(), ang.sin());
                            draw_oriented_box_gizmo(
                                gizmos,
                                vp,
                                caster.pos + pdir * 16.0,
                                pdir,
                                travel,
                                14.0,
                                hitbox_col,
                            );
                        }
                    }
                    CardEffect::SpawnFireRing { radius, .. } => {
                        gizmos.circle_2d(
                            Isometry2d::from_translation(caster_wp),
                            *radius * s,
                            hitbox_col,
                        );
                    }
                    CardEffect::SpawnIgnitionZone {
                        max_cast_range,
                        radius,
                        ..
                    } => {
                        let delta = editor.lab_aim_pos - caster.pos;
                        let zone_pt = if delta.length() > *max_cast_range {
                            caster.pos + aim_dir * *max_cast_range
                        } else {
                            editor.lab_aim_pos
                        };
                        gizmos.line_2d(caster_wp, vp.to_world(zone_pt), sub_col);
                        gizmos.circle_2d(
                            Isometry2d::from_translation(vp.to_world(zone_pt)),
                            *radius * s,
                            hitbox_col,
                        );
                    }
                    CardEffect::StartBlazingTrail { trail_radius, .. } => {
                        gizmos.circle_2d(
                            Isometry2d::from_translation(caster_wp),
                            *trail_radius * s,
                            hitbox_col,
                        );
                    }
                    CardEffect::SpawnFireWall {
                        forward_offset,
                        half_length,
                        thickness,
                        ..
                    } => {
                        let center = caster.pos + aim_dir * *forward_offset;
                        let tangent = Vec2::new(-aim_dir.y, aim_dir.x);
                        draw_oriented_box_gizmo(
                            gizmos,
                            vp,
                            center - tangent * *half_length,
                            tangent,
                            *half_length * 2.0,
                            *thickness * 0.5,
                            hitbox_col,
                        );
                    }
                    CardEffect::AerialSalvo {
                        bolt_speed,
                        bolt_radius,
                        bolt_lifetime,
                        ..
                    } => {
                        let travel = (*bolt_speed * *bolt_lifetime).min(1850.0);
                        let perp = Vec2::new(-aim_dir.y, aim_dir.x);
                        let lat_off = os_core::aerial_salvo_lateral_offset(caster_rad, *bolt_radius);
                        for lat in [lat_off, -lat_off] {
                            draw_oriented_box_gizmo(
                                gizmos,
                                vp,
                                caster.pos + aim_dir * 30.0 + perp * lat,
                                aim_dir,
                                travel,
                                *bolt_radius,
                                hitbox_col,
                            );
                        }
                    }
                    CardEffect::ShoutAllyPressure { radius, .. } => {
                        gizmos.circle_2d(
                            Isometry2d::from_translation(caster_wp),
                            *radius * s,
                            sub_col,
                        );
                    }
                    CardEffect::ActivateKingsPlan { .. } => {
                        gizmos.circle_2d(
                            Isometry2d::from_translation(caster_wp),
                            110.0 * s,
                            hitbox_col,
                        );
                    }
                    CardEffect::WarpChargedShot {
                        warp_range,
                        beam_range,
                        beam_half_width,
                        ..
                    } => {
                        let w_dist = (editor.lab_aim_pos - caster.pos).length().min(*warp_range * mob_mult);
                        let warp_pt = caster.pos + aim_dir * w_dist;
                        gizmos.line_2d(caster_wp, vp.to_world(warp_pt), sub_col);
                        draw_oriented_box_gizmo(
                            gizmos,
                            vp,
                            warp_pt,
                            aim_dir,
                            *beam_range,
                            *beam_half_width,
                            hitbox_col,
                        );
                    }
                    CardEffect::SpawnReflectionPrism {
                        max_cast_range,
                        radius,
                        ..
                    } => {
                        let delta = editor.lab_aim_pos - caster.pos;
                        let pt = if delta.length() > *max_cast_range {
                            caster.pos + aim_dir * *max_cast_range
                        } else {
                            editor.lab_aim_pos
                        };
                        gizmos.circle_2d(Isometry2d::from_translation(vp.to_world(pt)), *radius * s, hitbox_col);
                    }
                    CardEffect::SpawnStealthMine {
                        max_cast_range,
                        trigger_radius,
                        blast_radius,
                        ..
                    } => {
                        let delta = editor.lab_aim_pos - caster.pos;
                        let pt = if delta.length() > *max_cast_range {
                            caster.pos + aim_dir * *max_cast_range
                        } else {
                            editor.lab_aim_pos
                        };
                        gizmos.circle_2d(Isometry2d::from_translation(vp.to_world(pt)), *trigger_radius * s, hitbox_col);
                        gizmos.circle_2d(Isometry2d::from_translation(vp.to_world(pt)), *blast_radius * s, sub_col);
                    }
                    CardEffect::IceDualWarp {
                        warp_range,
                        aoe_radius,
                        ..
                    } => {
                        let w_dist = (editor.lab_aim_pos - caster.pos).length().min(*warp_range * mob_mult);
                        let warp_pt = caster.pos + aim_dir * w_dist;
                        gizmos.circle_2d(Isometry2d::from_translation(caster_wp), *aoe_radius * s, hitbox_col);
                        gizmos.line_2d(caster_wp, vp.to_world(warp_pt), sub_col);
                        gizmos.circle_2d(Isometry2d::from_translation(vp.to_world(warp_pt)), *aoe_radius * s, hitbox_col);
                    }
                    CardEffect::FanOfIceVolley {
                        shards_per_wave,
                        spread_rad,
                        speed,
                        radius,
                        lifetime,
                        ..
                    } => {
                        let n = (*shards_per_wave).max(1);
                        let travel = (*speed * *lifetime).min(1850.0);
                        for k in 0..n {
                            let frac = if n == 1 { 0.0 } else { k as f32 / (n - 1) as f32 - 0.5 };
                            let ang = aim_dir.y.atan2(aim_dir.x) + frac * *spread_rad;
                            let pdir = Vec2::new(ang.cos(), ang.sin());
                            draw_oriented_box_gizmo(
                                gizmos,
                                vp,
                                caster.pos + pdir * 32.0,
                                pdir,
                                travel,
                                *radius,
                                hitbox_col,
                            );
                        }
                    }
                    CardEffect::FrostLanceStab {
                        range, half_width, ..
                    } => {
                        draw_oriented_box_gizmo(
                            gizmos,
                            vp,
                            caster.pos,
                            aim_dir,
                            *range,
                            *half_width,
                            hitbox_col,
                        );
                    }
                    CardEffect::MarkingShot {
                        speed,
                        radius,
                        lifetime,
                        ..
                    }
                    | CardEffect::MarkSeekingBolts {
                        speed,
                        radius,
                        lifetime,
                        ..
                    } => {
                        let travel = (*speed * *lifetime).min(1250.0);
                        draw_oriented_box_gizmo(
                            gizmos,
                            vp,
                            caster.pos + aim_dir * 32.0,
                            aim_dir,
                            travel,
                            *radius,
                            hitbox_col,
                        );
                        if matches!(eff, CardEffect::MarkSeekingBolts { .. }) {
                            for (_, mt_pos) in arena.marked_targets_for(caster.team, caster.pos) {
                                gizmos.line_2d(caster_wp, vp.to_world(mt_pos), sub_col);
                            }
                        }
                    }
                    CardEffect::TrueShotVolley {
                        speed,
                        radius,
                        lifetime,
                        ..
                    } => {
                        let travel = (*speed * *lifetime).min(1950.0);
                        let marked = arena.marked_targets_for(caster.team, caster.pos);
                        if marked.is_empty() {
                            draw_oriented_box_gizmo(
                                gizmos,
                                vp,
                                caster.pos + aim_dir * 34.0,
                                aim_dir,
                                travel,
                                *radius,
                                hitbox_col,
                            );
                        } else {
                            for (_, mt_pos) in marked {
                                let tdir = (mt_pos - caster.pos).normalize_or(aim_dir);
                                draw_oriented_box_gizmo(
                                    gizmos,
                                    vp,
                                    caster.pos + tdir * 34.0,
                                    tdir,
                                    travel,
                                    *radius,
                                    hitbox_col,
                                );
                            }
                        }
                    }
                    CardEffect::TempoFlurry {
                        flurry_range,
                        flurry_half_width,
                        kick_radius,
                        ..
                    } => {
                        draw_oriented_box_gizmo(
                            gizmos,
                            vp,
                            caster.pos,
                            aim_dir,
                            *flurry_range,
                            *flurry_half_width,
                            sub_col,
                        );
                        gizmos.circle_2d(
                            Isometry2d::from_translation(caster_wp),
                            *kick_radius * s,
                            hitbox_col,
                        );
                    }
                    CardEffect::JudoGrapple { range, .. } => {
                        draw_oriented_box_gizmo(
                            gizmos,
                            vp,
                            caster.pos,
                            aim_dir,
                            *range,
                            46.0,
                            hitbox_col,
                        );
                    }
                    _ => {}
                }
            }
        }

        // Live projectile & creation collider outlines during test-fire
        for p in &arena.projectiles {
            gizmos.circle_2d(
                Isometry2d::from_translation(vp.to_world(p.pos)),
                p.radius * s,
                ACCENT_EMERALD,
            );
        }
        for c in &arena.creations {
            let pulse = 1.0 + 0.05 * (elapsed * 8.0).sin();
            gizmos.circle_2d(
                Isometry2d::from_translation(vp.to_world(c.pos)),
                c.radius * s * pulse,
                ACCENT_VIOLET,
            );
        }

        if let Some(ghost) = editor.last_fired_ghost {
            let alpha = (ghost.ttl / ghost.max_ttl.max(0.01)).clamp(0.0, 1.0);
            draw_diamond_reticle(
                gizmos,
                vp.to_world(ghost.origin + ghost.aim_dir * 42.0),
                12.0 * (1.4 - alpha * 0.4),
                PAPER_BG.with_alpha(alpha),
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn queue_telegraph_quad(
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    kind: u8,
    prog: f32,
    quad_w_px: f32,
    quad_h_px: f32,
    pri: Color,
    sec: Color,
    team: TeamSide,
    opacity: f32,
    elapsed: f32,
    transform: Transform,
) {
    let idx = assets.telegraph_cursor;
    if idx >= assets.telegraph_pool.len() {
        return;
    }
    assets.telegraph_cursor += 1;

    let mut pri_lin = pri.to_linear();
    pri_lin.alpha = opacity.clamp(0.0, 1.0);
    let sign = if team == TeamSide::Player { 1.0 } else { -1.0 };
    let mut sec_lin = sec.to_linear();
    sec_lin.alpha = sign * (1.0 + (elapsed % 600.0));
    let params = Vec4::new(prog, kind as f32, quad_w_px.max(4.0), quad_h_px);

    let handle = &assets.telegraph_pool[idx];
    if let Some(mat) = vfx_mats.get_mut(handle) {
        mat.params = params;
        mat.primary_color = pri_lin;
        mat.secondary_color = sec_lin;
    }
    assets.telegraph_transforms.push(transform);
}

fn draw_styled_corridor_gizmos(
    gizmos: &mut Gizmos,
    vp: &PitchViewport,
    style: vfx::TelegraphStyle,
    pri: Color,
    sec: Color,
    origin: Vec2,
    dir: Vec2,
    length: f32,
    half_width: f32,
    prog: f32,
    opacity: f32,
    elapsed: f32,
    in_lab: bool,
) {
    let s = vp.scale;
    let perp = Vec2::new(-dir.y, dir.x);
    let impact_fade = if prog > 1.005 {
        (1.0 - (prog - 1.0).clamp(0.0, 1.0) * 0.72).max(0.20)
    } else {
        1.0
    };
    let alpha_main = if in_lab {
        (0.94 * opacity * impact_fade).clamp(0.18, 0.98)
    } else {
        (0.43 * opacity * impact_fade).clamp(0.06, 0.52)
    };
    let alpha_sec = if in_lab {
        (0.88 * opacity * impact_fade).clamp(0.14, 0.94)
    } else {
        (0.38 * opacity * impact_fade).clamp(0.05, 0.44)
    };
    let col_main = pri.with_alpha(alpha_main);
    let col_sec = sec.with_alpha(alpha_sec);

    draw_oriented_box_gizmo(gizmos, vp, origin, dir, length, half_width, col_main);

    if prog >= 0.0 && prog <= 1.0 {
        let fill_len = (length * prog.clamp(0.04, 1.0)).max(6.0);
        let edge_pt = origin + dir * fill_len;
        gizmos.line_2d(
            vp.to_world(edge_pt - perp * half_width),
            vp.to_world(edge_pt + perp * half_width),
            PAPER_BG.with_alpha(alpha_main),
        );
    }

    match style {
        vfx::TelegraphStyle::Flame => {
            // Serrated flame teeth along both corridor flanks + bright tip flare
            let teeth = ((length / 58.0).round() as usize).clamp(3, 8);
            let tooth_h = (half_width * 0.28).max(4.5);
            for i in 0..teeth {
                let d0 = length * ((i as f32 + 0.35) / teeth as f32);
                let d1 = (d0 + 18.0).min(length - 2.0);
                for sign in [-1.0_f32, 1.0] {
                    let p0 = origin + dir * d0 + perp * (half_width * sign);
                    let tip = origin + dir * ((d0 + d1) * 0.5) + perp * ((half_width - tooth_h) * sign);
                    let p1 = origin + dir * d1 + perp * (half_width * sign);
                    gizmos.linestrip_2d([vp.to_world(p0), vp.to_world(tip), vp.to_world(p1)], col_sec);
                }
            }
        }
        vfx::TelegraphStyle::Sniper => {
            // Dashed center railgun sightline + periodic perpendicular range ticks + tip crosshair
            let segs = ((length / 54.0).round() as usize).clamp(3, 10);
            for i in 0..segs {
                let a0 = length * (i as f32 / segs as f32);
                let a1 = length * ((i as f32 + 0.58) / segs as f32);
                gizmos.line_2d(vp.to_world(origin + dir * a0), vp.to_world(origin + dir * a1), col_sec);
                let tick_w = (half_width * 0.45).max(4.0);
                let t_pt = origin + dir * a0;
                gizmos.line_2d(
                    vp.to_world(t_pt - perp * tick_w),
                    vp.to_world(t_pt + perp * tick_w),
                    col_sec,
                );
            }
            let tip_wp = vp.to_world(origin + dir * length);
            draw_diamond_reticle(gizmos, tip_wp, (half_width * 0.65 * s).clamp(7.0, 16.0), col_sec);
        }
        vfx::TelegraphStyle::Frost => {
            // Double crystalline inset frame + faceted diamond chevrons inside corridor
            if half_width > 9.0 && length > 24.0 {
                draw_oriented_box_gizmo(
                    gizmos,
                    vp,
                    origin + dir * 4.0,
                    dir,
                    (length - 8.0).max(8.0),
                    (half_width - 4.0).max(4.0),
                    col_sec,
                );
            }
            let facets = ((length / 64.0).round() as usize).clamp(2, 7);
            for i in 0..facets {
                let cx = origin + dir * (length * ((i as f32 + 0.5) / facets as f32));
                let span = (half_width * 0.72).max(5.0);
                let step = 12.0_f32.min(length * 0.14);
                gizmos.linestrip_2d(
                    [
                        vp.to_world(cx - dir * step),
                        vp.to_world(cx + perp * span),
                        vp.to_world(cx + dir * step),
                        vp.to_world(cx - perp * span),
                        vp.to_world(cx - dir * step),
                    ],
                    col_sec,
                );
            }
        }
        vfx::TelegraphStyle::TempoWind => {
            // Animated forward >>> kinetic chevrons
            let chevs = ((length / 48.0).round() as usize).clamp(2, 7);
            let phase = (elapsed * 2.4).fract();
            let wing = (half_width * 0.72).max(5.0);
            let depth = (wing * 0.75).min(24.0);
            for i in 0..chevs {
                let frac = ((i as f32 + phase) / chevs as f32).clamp(0.08, 0.94);
                let apex = origin + dir * (length * frac);
                let l_pt = apex - dir * depth + perp * wing;
                let r_pt = apex - dir * depth - perp * wing;
                gizmos.linestrip_2d([vp.to_world(l_pt), vp.to_world(apex), vp.to_world(r_pt)], col_sec);
            }
        }
        vfx::TelegraphStyle::HeavyBrawl => {
            // Bold inner impact frame + heavy L-brackets at corners
            let inset = (half_width * 0.18).clamp(3.0, 7.0);
            if half_width > inset + 3.0 && length > 20.0 {
                draw_oriented_box_gizmo(
                    gizmos,
                    vp,
                    origin + dir * 3.0,
                    dir,
                    (length - 6.0).max(8.0),
                    half_width - inset,
                    col_sec,
                );
            }
            let tip = origin + dir * length;
            let cross = (half_width * 0.55).max(8.0);
            gizmos.line_2d(vp.to_world(tip - perp * cross), vp.to_world(tip + perp * cross), col_sec);
        }
        vfx::TelegraphStyle::CommandAura => {}
        vfx::TelegraphStyle::ArcaneHex => {
            // Checkered diamond sigils down the lane
            let runes = ((length / 66.0).round() as usize).clamp(2, 6);
            for i in 0..runes {
                let c = origin + dir * (length * ((i as f32 + 0.5) / runes as f32));
                draw_diamond_reticle(gizmos, vp.to_world(c), (half_width * 0.55 * s).clamp(5.0, 14.0), col_sec);
            }
        }
    }
}

fn draw_styled_aoe_gizmos(
    gizmos: &mut Gizmos,
    vp: &PitchViewport,
    style: vfx::TelegraphStyle,
    pri: Color,
    sec: Color,
    center: Vec2,
    radius: f32,
    inner_radius: Option<f32>,
    prog: f32,
    opacity: f32,
    elapsed: f32,
    in_lab: bool,
) {
    let s = vp.scale;
    let c_wp = vp.to_world(center);
    let r_w = radius * s;
    let impact_fade = if prog > 1.005 {
        (1.0 - (prog - 1.0).clamp(0.0, 1.0) * 0.72).max(0.20)
    } else {
        1.0
    };
    let is_cmd_aura = style == vfx::TelegraphStyle::CommandAura;
    let alpha_main = if in_lab {
        (0.94 * opacity * impact_fade).clamp(0.18, 0.98)
    } else {
        let base = (0.43 * opacity * impact_fade).clamp(0.06, 0.52);
        if is_cmd_aura { base * 0.60 } else { base }
    };
    let alpha_sec = if in_lab {
        (0.88 * opacity * impact_fade).clamp(0.14, 0.94)
    } else {
        (0.38 * opacity * impact_fade).clamp(0.05, 0.44)
    };
    let col_main = pri.with_alpha(alpha_main);
    let col_sec = sec.with_alpha(alpha_sec);

    gizmos.circle_2d(Isometry2d::from_translation(c_wp), r_w, col_main);
    if let Some(ir) = inner_radius {
        gizmos.circle_2d(Isometry2d::from_translation(c_wp), (ir * s).max(4.0), col_sec);
    } else if !is_cmd_aura && prog >= 0.0 && prog <= 1.0 {
        let fill_r = (radius * prog.clamp(0.06, 1.0)).max(6.0);
        gizmos.circle_2d(
            Isometry2d::from_translation(c_wp),
            fill_r * s,
            PAPER_BG.with_alpha(alpha_main),
        );
    }

    match style {
        vfx::TelegraphStyle::Flame => {
            // Radial flame serration spikes around rim
            let spikes = 10_usize;
            for i in 0..spikes {
                let a = (i as f32 / spikes as f32) * TAU + elapsed * 1.6;
                let p0 = c_wp + Vec2::new(a.cos(), a.sin()) * (r_w * 0.84);
                let p1 = c_wp + Vec2::new(a.cos(), a.sin()) * (r_w * 1.06);
                gizmos.line_2d(p0, p1, col_sec);
            }
        }
        vfx::TelegraphStyle::Sniper => {
            // Precision crosshair axes + outer scope tick marks
            let r_in = r_w * 0.35;
            for (dx, dy) in [(1.0_f32, 0.0_f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                let d = Vec2::new(dx, dy);
                gizmos.line_2d(c_wp + d * r_in, c_wp + d * (r_w * 1.04), col_sec);
            }
            draw_diamond_reticle(gizmos, c_wp, (r_w * 0.24).clamp(5.0, 12.0), col_sec);
        }
        vfx::TelegraphStyle::Frost => {
            // Inscribed 6-point crystal hexagon + inner frost spokes
            let mut hex_pts = Vec::with_capacity(7);
            for i in 0..=6 {
                let a = (i as f32 / 6.0) * TAU + 0.5236;
                hex_pts.push(c_wp + Vec2::new(a.cos(), a.sin()) * (r_w * 0.90));
            }
            gizmos.linestrip_2d(hex_pts, col_sec);
            for i in 0..3 {
                let a = (i as f32 / 3.0) * std::f32::consts::PI + 0.5236;
                let v = Vec2::new(a.cos(), a.sin()) * (r_w * 0.52);
                gizmos.line_2d(c_wp - v, c_wp + v, col_sec);
            }
        }
        vfx::TelegraphStyle::TempoWind => {
            // 4 spinning curved wind-vane spokes
            for i in 0..4 {
                let a = (i as f32 / 4.0) * TAU + elapsed * 3.8;
                let a2 = a + 0.55;
                let p0 = c_wp + Vec2::new(a.cos(), a.sin()) * (r_w * 0.32);
                let p1 = c_wp + Vec2::new(a2.cos(), a2.sin()) * (r_w * 0.95);
                gizmos.line_2d(p0, p1, col_sec);
            }
        }
        vfx::TelegraphStyle::HeavyBrawl => {
            // Reinforced seismic inner ring + 4 heavy corner impact ticks
            gizmos.circle_2d(Isometry2d::from_translation(c_wp), r_w * 0.62, col_sec);
            for i in 0..4 {
                let a = (i as f32 / 4.0) * TAU + std::f32::consts::FRAC_PI_4;
                let d = Vec2::new(a.cos(), a.sin());
                gizmos.line_2d(c_wp + d * (r_w * 0.72), c_wp + d * (r_w * 1.06), col_sec);
            }
        }
        vfx::TelegraphStyle::CommandAura => {}
        vfx::TelegraphStyle::ArcaneHex => {
            // Inscribed octagon + rotating 4-point runic star
            let mut oct = Vec::with_capacity(9);
            for i in 0..=8 {
                let a = (i as f32 / 8.0) * TAU + elapsed * 0.8;
                oct.push(c_wp + Vec2::new(a.cos(), a.sin()) * (r_w * 0.88));
            }
            gizmos.linestrip_2d(oct, col_sec);
            draw_diamond_reticle(gizmos, c_wp, (r_w * 0.42).clamp(6.0, 22.0), col_sec);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_corridor_sweep_inner(
    _commands: &mut Commands,
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    style: vfx::TelegraphStyle,
    pri: Color,
    sec: Color,
    team: TeamSide,
    origin: Vec2,
    dir: Vec2,
    length: f32,
    half_width: f32,
    prog: f32,
    opacity: f32,
    _flash_col: Color,
    elapsed: f32,
    in_lab: bool,
    clip_to_bounds: bool,
    gizmos: &mut Gizmos,
    z_layer: f32,
) {
    let s = vp.scale;
    let d = dir.normalize_or(Vec2::X);
    let ang = d.y.atan2(d.x);
    let effective_len = if clip_to_bounds {
        let clipped_end = clip_segment_end_to_arena(origin, origin + d * length);
        (clipped_end - origin).length().max(8.0)
    } else {
        length.max(8.0)
    };
    let w_px = effective_len * s;
    let h_px = (half_width * 2.0 * s).max(8.0);
    let mid = vp.to_world(origin + d * (effective_len * 0.5));
    queue_telegraph_quad(
        assets,
        vfx_mats,
        15 + style.id(),
        prog,
        w_px,
        h_px,
        pri,
        sec,
        team,
        opacity,
        elapsed,
        Transform::from_xyz(mid.x, mid.y, z_layer)
            .with_rotation(Quat::from_rotation_z(ang))
            .with_scale(Vec3::new(w_px, h_px, 1.0)),
    );

    draw_styled_corridor_gizmos(
        gizmos,
        vp,
        style,
        pri,
        sec,
        origin,
        d,
        effective_len,
        half_width,
        prog,
        opacity,
        elapsed,
        in_lab,
    );
}

#[allow(clippy::too_many_arguments)]
fn spawn_corridor_sweep(
    commands: &mut Commands,
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    style: vfx::TelegraphStyle,
    pri: Color,
    sec: Color,
    team: TeamSide,
    origin: Vec2,
    dir: Vec2,
    length: f32,
    half_width: f32,
    prog: f32,
    opacity: f32,
    flash_col: Color,
    elapsed: f32,
    in_lab: bool,
    gizmos: &mut Gizmos,
    z_layer: f32,
) {
    spawn_corridor_sweep_inner(
        commands,
        vp,
        assets,
        vfx_mats,
        style,
        pri,
        sec,
        team,
        origin,
        dir,
        length,
        half_width,
        prog,
        opacity,
        flash_col,
        elapsed,
        in_lab,
        true,
        gizmos,
        z_layer,
    );
}

#[allow(clippy::too_many_arguments)]
fn spawn_corridor_sweep_unclipped(
    commands: &mut Commands,
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    style: vfx::TelegraphStyle,
    pri: Color,
    sec: Color,
    team: TeamSide,
    origin: Vec2,
    dir: Vec2,
    length: f32,
    half_width: f32,
    prog: f32,
    opacity: f32,
    flash_col: Color,
    elapsed: f32,
    in_lab: bool,
    gizmos: &mut Gizmos,
    z_layer: f32,
) {
    spawn_corridor_sweep_inner(
        commands,
        vp,
        assets,
        vfx_mats,
        style,
        pri,
        sec,
        team,
        origin,
        dir,
        length,
        half_width,
        prog,
        opacity,
        flash_col,
        elapsed,
        in_lab,
        false,
        gizmos,
        z_layer,
    );
}

#[allow(clippy::too_many_arguments)]
fn spawn_aoe_sweep(
    _commands: &mut Commands,
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    style: vfx::TelegraphStyle,
    pri: Color,
    sec: Color,
    team: TeamSide,
    center: Vec2,
    radius: f32,
    prog: f32,
    opacity: f32,
    _border_col: Color,
    elapsed: f32,
    in_lab: bool,
    gizmos: &mut Gizmos,
    z_layer: f32,
) {
    let s = vp.scale;
    let c_wp = vp.to_world(center);
    let diam_px = (radius * 2.0 * s).max(10.0);
    queue_telegraph_quad(
        assets,
        vfx_mats,
        23 + style.id(),
        prog,
        diam_px,
        diam_px,
        pri,
        sec,
        team,
        opacity,
        elapsed,
        Transform::from_xyz(c_wp.x, c_wp.y, z_layer).with_scale(Vec3::new(diam_px, diam_px, 1.0)),
    );

    draw_styled_aoe_gizmos(
        gizmos,
        vp,
        style,
        pri,
        sec,
        center,
        radius,
        None,
        prog,
        opacity,
        elapsed,
        in_lab,
    );
}

#[allow(clippy::too_many_arguments)]
fn spawn_ring_band_telegraph(
    _commands: &mut Commands,
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    center: Vec2,
    radius: f32,
    thickness: f32,
    style: vfx::TelegraphStyle,
    pri: Color,
    sec: Color,
    team: TeamSide,
    prog: f32,
    opacity: f32,
    elapsed: f32,
    z_layer: f32,
) {
    let s = vp.scale;
    let c_wp = vp.to_world(center);
    let outer_r = radius + thickness * 0.5;
    let diam_px = (outer_r * 2.0 * s).max(16.0);
    let ratio = (thickness / outer_r.max(1.0)).clamp(0.08, 0.45);
    queue_telegraph_quad(
        assets,
        vfx_mats,
        30,
        prog,
        diam_px,
        ratio,
        pri,
        sec,
        team,
        opacity,
        elapsed,
        Transform::from_xyz(c_wp.x, c_wp.y, z_layer).with_scale(Vec3::new(diam_px, diam_px, 1.0)),
    );
    let _ = style;
}

#[allow(clippy::too_many_arguments)]
fn draw_styled_front_arc_gizmos(
    gizmos: &mut Gizmos,
    vp: &PitchViewport,
    pri: Color,
    sec: Color,
    origin: Vec2,
    dir: Vec2,
    radius: f32,
    prog: f32,
    opacity: f32,
    in_lab: bool,
) {
    let d = dir.normalize_or(Vec2::X);
    let base_ang = d.y.atan2(d.x);
    let impact_fade = if prog > 1.005 {
        (1.0 - (prog - 1.0).clamp(0.0, 1.0) * 0.72).max(0.20)
    } else {
        1.0
    };
    let alpha_main = if in_lab {
        (0.94 * opacity * impact_fade).clamp(0.18, 0.98)
    } else {
        (0.43 * opacity * impact_fade).clamp(0.06, 0.52)
    };
    let alpha_sec = if in_lab {
        (0.88 * opacity * impact_fade).clamp(0.14, 0.94)
    } else {
        (0.38 * opacity * impact_fade).clamp(0.05, 0.44)
    };
    let col_main = pri.with_alpha(alpha_main);
    let col_sec = sec.with_alpha(alpha_sec);

    let segs = 20_usize;
    let mut pts = Vec::with_capacity(segs + 2);
    for i in 0..=segs {
        let off = -std::f32::consts::FRAC_PI_2
            + (i as f32 / segs as f32) * std::f32::consts::PI;
        let a = base_ang + off;
        pts.push(vp.to_world(origin + Vec2::new(a.cos(), a.sin()) * radius));
    }
    pts.push(pts[0]);
    gizmos.linestrip_2d(pts, col_main);

    for spoke in [-std::f32::consts::FRAC_PI_4, 0.0_f32, std::f32::consts::FRAC_PI_4] {
        let a = base_ang + spoke;
        let sd = Vec2::new(a.cos(), a.sin());
        gizmos.line_2d(
            vp.to_world(origin + sd * (radius * 0.35)),
            vp.to_world(origin + sd * radius),
            col_sec,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_front_arc_telegraph(
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    pri: Color,
    sec: Color,
    team: TeamSide,
    origin: Vec2,
    dir: Vec2,
    radius: f32,
    prog: f32,
    opacity: f32,
    elapsed: f32,
    in_lab: bool,
    gizmos: &mut Gizmos,
    z_layer: f32,
) {
    let s = vp.scale;
    let d = dir.normalize_or(Vec2::X);
    let ang = d.y.atan2(d.x);
    let c_wp = vp.to_world(origin);
    let diam_px = (radius * 2.0 * s).max(12.0);
    queue_telegraph_quad(
        assets,
        vfx_mats,
        47,
        prog,
        diam_px,
        diam_px,
        pri,
        sec,
        team,
        opacity,
        elapsed,
        Transform::from_xyz(c_wp.x, c_wp.y, z_layer)
            .with_rotation(Quat::from_rotation_z(ang))
            .with_scale(Vec3::new(diam_px, diam_px, 1.0)),
    );
    draw_styled_front_arc_gizmos(gizmos, vp, pri, sec, origin, d, radius, prog, opacity, in_lab);
}

#[allow(clippy::too_many_arguments)]
fn spawn_corridor_cast_vfx(
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    style: vfx::TelegraphStyle,
    pri: Color,
    sec: Color,
    team: TeamSide,
    origin: Vec2,
    dir: Vec2,
    length: f32,
    half_width: f32,
    cast_age: f32,
    opacity: f32,
    elapsed: f32,
    muzzle_taper: bool,
    clip_to_bounds: bool,
    z_layer: f32,
) {
    let s = vp.scale;
    let d = dir.normalize_or(Vec2::X);
    let ang = d.y.atan2(d.x);
    let effective_len = if clip_to_bounds {
        let clipped_end = clip_segment_end_to_arena(origin, origin + d * length);
        (clipped_end - origin).length().max(8.0)
    } else {
        length.max(8.0)
    };
    let w_px = effective_len * s;
    let h_px = (half_width * 2.0 * s).max(8.0);
    let mid = vp.to_world(origin + d * (effective_len * 0.5));
    queue_telegraph_quad(
        assets,
        vfx_mats,
        32 + style.id(),
        cast_age.clamp(0.0, 1.0),
        w_px,
        if muzzle_taper { -h_px } else { h_px },
        pri,
        sec,
        team,
        opacity,
        elapsed,
        Transform::from_xyz(mid.x, mid.y, z_layer)
            .with_rotation(Quat::from_rotation_z(ang))
            .with_scale(Vec3::new(w_px, h_px, 1.0)),
    );
}

#[allow(clippy::too_many_arguments)]
fn spawn_aoe_cast_vfx(
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    style: vfx::TelegraphStyle,
    pri: Color,
    sec: Color,
    team: TeamSide,
    center: Vec2,
    radius: f32,
    front_arc_dir: Option<Vec2>,
    cast_age: f32,
    opacity: f32,
    elapsed: f32,
    z_layer: f32,
) {
    let s = vp.scale;
    let c_wp = vp.to_world(center);
    let diam_px = (radius * 2.0 * s).max(12.0);
    let rot_ang = front_arc_dir
        .map(|d| {
            let nd = d.normalize_or(Vec2::X);
            nd.y.atan2(nd.x)
        })
        .unwrap_or(0.0);
    let h_param = if front_arc_dir.is_some() {
        -diam_px
    } else {
        diam_px
    };
    queue_telegraph_quad(
        assets,
        vfx_mats,
        40 + style.id(),
        cast_age.clamp(0.0, 1.0),
        diam_px,
        h_param,
        pri,
        sec,
        team,
        opacity,
        elapsed,
        Transform::from_xyz(c_wp.x, c_wp.y, z_layer)
            .with_rotation(Quat::from_rotation_z(rot_ang))
            .with_scale(Vec3::new(diam_px, diam_px, 1.0)),
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_card_effects_telegraphs(
    commands: &mut Commands,
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    _pixel_assets: &PixelArtAssets,
    st: &os_core::StrikerEntity,
    card: &os_core::CardDef,
    aim_pos: Vec2,
    target: MoveTarget,
    arena: &os_core::ArenaState,
    prog: f32,
    opacity: f32,
    elapsed: f32,
    in_lab: bool,
    gizmos: &mut Gizmos,
    z_layer: f32,
) {
    let s = vp.scale;
    let raw_delta = aim_pos - st.pos;
    let aim_dir = raw_delta.normalize_or(st.facing.normalize_or(Vec2::X));
    let mob_mult = (st.derived().move_speed / 230.0).clamp(0.75, 1.45);
    let st_rad = st.derived().radius;
    let (style, mut pri, mut sec) = vfx::telegraph_visual_for_card(card.id, Some(st.id));
    if card.take_aim
        && (st.windup_take_aim_charge >= 99.5 || st.status_stacks(StatusKind::TakeAim) >= 99.5)
    {
        sec = ACCENT_GOLD;
        pri = pri.mix(&ACCENT_GOLD, 0.25);
    }
    let flash_col = if prog > 0.80 { PAPER_BG } else { pri };

    for eff in &card.effects {
        match eff {
            CardEffect::MeleeStrike {
                range,
                half_width,
                is_radial,
                strike_mod,
                ..
            } => {
                if *is_radial {
                    spawn_aoe_sweep(
                        commands, vp, assets, vfx_mats, style, pri, sec, st.team, st.pos, *range,
                        prog, opacity, flash_col, elapsed, in_lab, gizmos, z_layer,
                    );
                } else if strike_mod.front_arc_180 {
                    spawn_front_arc_telegraph(
                        vp, assets, vfx_mats, pri, sec, st.team, st.pos, aim_dir, *range, prog,
                        opacity, elapsed, in_lab, gizmos, z_layer,
                    );
                } else {
                    spawn_corridor_sweep(
                        commands, vp, assets, vfx_mats, style, pri, sec, st.team, st.pos, aim_dir,
                        *range, *half_width, prog, opacity, flash_col, elapsed, in_lab, gizmos,
                        z_layer,
                    );
                }
            }
            CardEffect::DashHit { distance, .. } => {
                let d_dist = *distance * mob_mult;
                spawn_corridor_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    aim_dir,
                    d_dist,
                    st_rad + 14.0,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::LeapSlam { radius, .. } => {
                let max_jump = 340.0 * mob_mult;
                let land = if raw_delta.length() > max_jump {
                    st.pos + aim_dir * max_jump
                } else {
                    aim_pos
                };
                let p0 = vp.to_world(st.pos);
                let p1 = vp.to_world(land);
                if in_lab {
                    gizmos.line_2d(p0, p1, sec);
                } else if (land - st.pos).length() > 16.0 {
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        sec,
                        pri,
                        st.team,
                        st.pos,
                        (land - st.pos).normalize_or(aim_dir),
                        (land - st.pos).length(),
                        10.0,
                        prog,
                        opacity * 0.65,
                        flash_col,
                        elapsed,
                        false,
                        gizmos,
                        z_layer - 0.01,
                    );
                }
                spawn_aoe_sweep(
                    commands, vp, assets, vfx_mats, style, pri, sec, st.team, land, *radius, prog,
                    opacity, flash_col, elapsed, in_lab, gizmos, z_layer,
                );
            }
            CardEffect::InstantBeam {
                range, half_width, ..
            } => {
                spawn_corridor_sweep(
                    commands, vp, assets, vfx_mats, style, pri, sec, st.team, st.pos, aim_dir,
                    *range, *half_width, prog, opacity, flash_col, elapsed, in_lab, gizmos,
                    z_layer,
                );
            }
            CardEffect::SpawnProjectile {
                count,
                spread_rad,
                burst_interval,
                speed,
                radius,
                lifetime,
                ..
            } => {
                let n = if *burst_interval > 0.0 && *spread_rad <= 0.01 {
                    1
                } else {
                    (*count).max(1)
                };
                let travel = (*speed * *lifetime).min(1650.0);
                for k in 0..n {
                    let frac = if n == 1 {
                        0.0
                    } else {
                        k as f32 / (n - 1) as f32 - 0.5
                    };
                    let ang = aim_dir.y.atan2(aim_dir.x) + frac * *spread_rad;
                    let pdir = Vec2::new(ang.cos(), ang.sin());
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + pdir * 16.0,
                        pdir,
                        travel,
                        *radius,
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
            }
            CardEffect::BlinkAndShoot { .. } => {
                let max_warp = 340.0 * mob_mult;
                let warp_pt = if raw_delta.length() > max_warp {
                    st.pos + aim_dir * max_warp
                } else {
                    aim_pos
                };
                let warp_wp = vp.to_world(warp_pt);
                gizmos.line_2d(
                    vp.to_world(st.pos),
                    warp_wp,
                    sec.with_alpha(if in_lab { 1.0 } else { 0.55 * opacity }),
                );
                draw_diamond_reticle(
                    gizmos,
                    warp_wp,
                    (st_rad * 0.85) * s,
                    sec.with_alpha(if in_lab { 1.0 } else { 0.75 * opacity }),
                );
                spawn_corridor_sweep(
                    commands, vp, assets, vfx_mats, style, pri, sec, st.team, warp_pt, aim_dir,
                    645.0, 15.0, prog, opacity, flash_col, elapsed, in_lab, gizmos, z_layer,
                );
            }
            CardEffect::SpawnCreation { radius, .. } => {
                let pt = if raw_delta.length() > 360.0 {
                    st.pos + aim_dir * 360.0
                } else {
                    aim_pos
                };
                spawn_aoe_sweep(
                    commands, vp, assets, vfx_mats, style, pri, sec, st.team, pt, *radius, prog,
                    opacity, flash_col, elapsed, in_lab, gizmos, z_layer,
                );
            }
            CardEffect::SpawnTofuDish { .. } => {
                let pt = st.pos + aim_dir * raw_delta.length().min(280.0);
                spawn_aoe_sweep(
                    commands, vp, assets, vfx_mats, style, pri, sec, st.team, pt, 28.0, prog,
                    opacity, flash_col, elapsed, in_lab, gizmos, z_layer,
                );
            }
            CardEffect::ThrowSoondubu {
                range,
                bowl_radius,
                ..
            } => {
                let pt = st.pos + aim_dir * raw_delta.length().min(*range);
                spawn_aoe_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    pt,
                    *bowl_radius,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::SpawnTofuWall {
                range,
                block_count,
                block_radius,
                spacing,
                ..
            } => {
                let dist = raw_delta.length().clamp(85.0, *range);
                let center = st.pos + aim_dir * dist;
                let perp = Vec2::new(-aim_dir.y, aim_dir.x);
                let cnt = (*block_count).max(1);
                for i in 0..cnt {
                    let off = (i as f32 - (cnt - 1) as f32 * 0.5) * *spacing;
                    let bpos = center + perp * off;
                    spawn_aoe_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        bpos,
                        *block_radius,
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
            }
            CardEffect::TofuSmashDouble {
                range, half_width, ..
            } => {
                spawn_corridor_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    aim_dir,
                    *range,
                    *half_width,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::Blueprint(bp) => {
                if let Some(ref melee) = bp.melee {
                    if melee.is_radial {
                        spawn_aoe_sweep(
                            commands,
                            vp,
                            assets,
                            vfx_mats,
                            style,
                            pri,
                            sec,
                            st.team,
                            st.pos,
                            melee.range,
                            prog,
                            opacity,
                            flash_col,
                            elapsed,
                            in_lab,
                            gizmos,
                            z_layer,
                        );
                    } else {
                        spawn_corridor_sweep(
                            commands,
                            vp,
                            assets,
                            vfx_mats,
                            style,
                            pri,
                            sec,
                            st.team,
                            st.pos,
                            aim_dir,
                            melee.range,
                            melee.half_width,
                            prog,
                            opacity,
                            flash_col,
                            elapsed,
                            in_lab,
                            gizmos,
                            z_layer,
                        );
                    }
                }
                if let Some(ref proj) = bp.projectile {
                    let travel = proj.speed * proj.lifetime;
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos,
                        aim_dir,
                        travel,
                        proj.radius.max(20.0),
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
                if let Some(ref dash) = bp.dash {
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos,
                        aim_dir,
                        dash.distance,
                        32.0,
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
                if let Some(ref spawn) = bp.spawn {
                    let center = st.pos + aim_dir * raw_delta.length().min(spawn.range);
                    spawn_aoe_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        center,
                        spawn.radius.max(24.0),
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
            }
            CardEffect::SpawnButterflies { count, .. } => {
                let n = (*count).max(1);
                let travel = 560.0 * 1.45;
                for k in 0..n {
                    let frac = if n == 1 {
                        0.0
                    } else {
                        k as f32 / (n - 1) as f32 - 0.5
                    };
                    let ang = aim_dir.y.atan2(aim_dir.x) + frac * 0.65;
                    let pdir = Vec2::new(ang.cos(), ang.sin());
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + pdir * 16.0,
                        pdir,
                        travel,
                        14.0,
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
            }
            CardEffect::SpawnFireRing {
                radius, thickness, ..
            } => {
                spawn_aoe_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    *radius * 0.72,
                    prog,
                    opacity * 0.85,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
                spawn_ring_band_telegraph(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    st.pos,
                    *radius,
                    *thickness,
                    style,
                    pri,
                    sec,
                    st.team,
                    prog,
                    opacity,
                    elapsed,
                    z_layer + 0.01,
                );
            }
            CardEffect::StartBlazingTrail { trail_radius, .. } => {
                spawn_aoe_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    *trail_radius,
                    prog,
                    opacity * 0.85,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::StepBackFromEnemies(dist) => {
                let away = -aim_dir;
                spawn_corridor_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    away,
                    *dist * mob_mult,
                    st_rad * 0.75,
                    prog,
                    opacity * 0.78,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::SpawnIgnitionZone {
                max_cast_range,
                radius,
                ..
            } => {
                let zone_pt = if raw_delta.length() > *max_cast_range {
                    st.pos + aim_dir * *max_cast_range
                } else {
                    aim_pos
                };
                spawn_aoe_sweep(
                    commands, vp, assets, vfx_mats, style, pri, sec, st.team, zone_pt, *radius,
                    prog, opacity, flash_col, elapsed, in_lab, gizmos, z_layer,
                );
            }
            CardEffect::SpawnFireWall {
                forward_offset,
                half_length,
                thickness,
                ..
            } => {
                let center = st.pos + aim_dir * *forward_offset;
                let tangent = Vec2::new(-aim_dir.y, aim_dir.x);
                spawn_corridor_sweep_unclipped(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    center - tangent * *half_length,
                    tangent,
                    *half_length * 2.0,
                    *thickness * 0.5,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
                let norm_ang = aim_dir.y.atan2(aim_dir.x);
                for offset in [0.0_f32, std::f32::consts::FRAC_PI_6, -std::f32::consts::FRAC_PI_6] {
                    let ang = norm_ang + offset;
                    let s_dir = Vec2::new(ang.cos(), ang.sin());
                    spawn_corridor_sweep_unclipped(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        vfx::TelegraphStyle::Sniper,
                        sec,
                        pri,
                        st.team,
                        center + aim_dir * (*thickness * 0.45),
                        s_dir,
                        56.0,
                        5.5,
                        prog,
                        opacity * 0.75,
                        sec,
                        elapsed,
                        false,
                        gizmos,
                        z_layer + 0.01,
                    );
                }
            }
            CardEffect::AerialSalvo {
                bolt_speed,
                bolt_radius,
                bolt_lifetime,
                ..
            } => {
                let travel = (*bolt_speed * *bolt_lifetime).min(1850.0);
                let perp = Vec2::new(-aim_dir.y, aim_dir.x);
                let lat_off = os_core::aerial_salvo_lateral_offset(st_rad, *bolt_radius);
                for lat in [lat_off, -lat_off] {
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + aim_dir * 30.0 + perp * lat,
                        aim_dir,
                        travel,
                        *bolt_radius,
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
            }
            CardEffect::ShoutAllyPressure { radius, .. } => {
                let has_radial_strike = card
                    .effects
                    .iter()
                    .any(|e| matches!(e, CardEffect::MeleeStrike { is_radial: true, .. }));
                if prog <= 1.005 && !has_radial_strike {
                    spawn_aoe_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos,
                        *radius,
                        prog,
                        opacity * 0.52,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
            }
            CardEffect::ActivateKingsPlan { .. } => {
                spawn_aoe_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    110.0,
                    prog,
                    opacity * 0.62,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::WarpChargedShot {
                warp_range,
                beam_range,
                beam_half_width,
                ..
            } => {
                let w_dist = raw_delta.length().min(*warp_range * mob_mult);
                let warp_pt = st.pos + aim_dir * w_dist;
                spawn_corridor_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    warp_pt,
                    aim_dir,
                    *beam_range,
                    *beam_half_width,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::SpawnReflectionPrism {
                max_cast_range,
                radius,
                ..
            } => {
                let pt = if raw_delta.length() > *max_cast_range {
                    st.pos + aim_dir * *max_cast_range
                } else {
                    aim_pos
                };
                spawn_aoe_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    pt,
                    *radius,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::SpawnStealthMine {
                max_cast_range,
                trigger_radius,
                ..
            } => {
                let pt = if raw_delta.length() > *max_cast_range {
                    st.pos + aim_dir * *max_cast_range
                } else {
                    aim_pos
                };
                spawn_aoe_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    pt,
                    *trigger_radius,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::IceDualWarp {
                warp_range,
                aoe_radius,
                ..
            } => {
                let w_dist = raw_delta.length().min(*warp_range * mob_mult);
                let warp_pt = st.pos + aim_dir * w_dist;
                spawn_aoe_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    *aoe_radius,
                    prog,
                    opacity * 0.78,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
                spawn_aoe_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    warp_pt,
                    *aoe_radius,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer + 0.01,
                );
            }
            CardEffect::FanOfIceVolley {
                shards_per_wave,
                spread_rad,
                speed,
                radius,
                lifetime,
                ..
            } => {
                let n = (*shards_per_wave).max(1);
                let travel = (*speed * *lifetime).min(1850.0);
                for k in 0..n {
                    let frac = if n == 1 {
                        0.0
                    } else {
                        k as f32 / (n - 1) as f32 - 0.5
                    };
                    let ang = aim_dir.y.atan2(aim_dir.x) + frac * *spread_rad;
                    let pdir = Vec2::new(ang.cos(), ang.sin());
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + pdir * 32.0,
                        pdir,
                        travel,
                        *radius,
                        prog,
                        opacity * 0.85,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
            }
            CardEffect::FrostLanceStab {
                range, half_width, ..
            } => {
                spawn_corridor_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    aim_dir,
                    *range,
                    *half_width,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::MarkingShot {
                speed,
                radius,
                lifetime,
                ..
            } => {
                let travel = (*speed * *lifetime).min(780.0);
                spawn_corridor_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos + aim_dir * 32.0,
                    aim_dir,
                    travel,
                    *radius,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::MarkSeekingBolts {
                speed,
                radius,
                lifetime,
                ..
            } => {
                let travel = (*speed * *lifetime).min(680.0);
                let marked = arena.marked_targets_for(st.team, st.pos);
                if marked.is_empty() {
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + aim_dir * 30.0,
                        aim_dir,
                        travel,
                        *radius,
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                } else {
                    for (_, mt_pos) in marked {
                        let mdir = (mt_pos - st.pos).normalize_or(aim_dir);
                        let mdist = st.pos.distance(mt_pos).clamp(90.0, travel);
                        spawn_corridor_sweep(
                            commands,
                            vp,
                            assets,
                            vfx_mats,
                            style,
                            pri,
                            sec,
                            st.team,
                            st.pos + mdir * 30.0,
                            mdir,
                            mdist,
                            *radius,
                            prog,
                            opacity * 0.85,
                            flash_col,
                            elapsed,
                            in_lab,
                            gizmos,
                            z_layer,
                        );
                    }
                }
            }
            CardEffect::TrueShotVolley {
                speed,
                radius,
                lifetime,
                ..
            } => {
                let travel = (*speed * *lifetime).min(1850.0);
                let marked = arena.marked_targets_for(st.team, st.pos);
                if marked.is_empty() {
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + aim_dir * 34.0,
                        aim_dir,
                        travel,
                        *radius,
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                } else {
                    for (_, mt_pos) in marked {
                        let mdir = (mt_pos - st.pos).normalize_or(aim_dir);
                        spawn_corridor_sweep(
                            commands,
                            vp,
                            assets,
                            vfx_mats,
                            style,
                            pri,
                            sec,
                            st.team,
                            st.pos + mdir * 34.0,
                            mdir,
                            travel,
                            *radius,
                            prog,
                            opacity * 0.90,
                            flash_col,
                            elapsed,
                            in_lab,
                            gizmos,
                            z_layer,
                        );
                    }
                }
            }
            CardEffect::TempoFlurry {
                flurry_range,
                flurry_half_width,
                kick_radius,
                ..
            } => {
                spawn_corridor_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    aim_dir,
                    *flurry_range,
                    *flurry_half_width,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer + 0.01,
                );
                spawn_aoe_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    *kick_radius,
                    prog,
                    opacity * 0.85,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::JudoGrapple { range, .. } => {
                spawn_corridor_sweep(
                    commands, vp, assets, vfx_mats, style, pri, sec, st.team, st.pos, aim_dir,
                    *range, 46.0, prog, opacity, flash_col, elapsed, in_lab, gizmos, z_layer,
                );
            }
            _ => {}
        }
    }

    // Targeted Ally/Enemy tether & seal lock (Era buffs / X Call Out / etc.)
    if let MoveTarget::Striker { team, slot } = target {
        let tgt = arena.striker(team, slot);
        if !tgt.is_ko() {
            let s_wp = vp.to_world(st.pos);
            let t_wp = vp.to_world(tgt.pos);
            let lock_r = (tgt.derived().radius + 10.0) * s * (0.9 + 0.15 * prog.clamp(0.0, 1.0));
            if in_lab {
                gizmos.line_2d(s_wp, t_wp, pri);
                draw_diamond_reticle(gizmos, t_wp, lock_r, flash_col);
            } else {
                let d = tgt.pos - st.pos;
                let len = d.length().max(1.0);
                spawn_corridor_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    d / len,
                    len,
                    6.0,
                    prog,
                    opacity * 0.55,
                    flash_col,
                    elapsed,
                    false,
                    gizmos,
                    z_layer - 0.01,
                );
                draw_diamond_reticle(gizmos, t_wp, lock_r, flash_col.with_alpha(0.65 * opacity));
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_card_cast_vfx_layer(
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    st: &os_core::StrikerEntity,
    arena: &os_core::ArenaState,
    card: &os_core::CardDef,
    aim_pos: Vec2,
    cast_age: f32,
    opacity: f32,
    elapsed: f32,
    z_layer: f32,
) {
    let raw_delta = aim_pos - st.pos;
    let aim_dir = raw_delta.normalize_or(st.facing.normalize_or(Vec2::X));
    let mob_mult = (st.derived().move_speed / 230.0).clamp(0.75, 1.45);
    let st_rad = st.derived().radius;
    let (style, mut pri, mut sec) = vfx::telegraph_visual_for_card(card.id, Some(st.id));
    if card.take_aim
        && (st.windup_take_aim_charge >= 99.5 || st.status_stacks(StatusKind::TakeAim) >= 99.5)
    {
        sec = ACCENT_GOLD;
        pri = pri.mix(&ACCENT_GOLD, 0.25);
    }

    for eff in &card.effects {
        match eff {
            CardEffect::DashHit { distance, .. } => {
                let d_dist = *distance * mob_mult;
                spawn_corridor_cast_vfx(
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    aim_dir,
                    d_dist,
                    st_rad + 14.0,
                    cast_age,
                    opacity,
                    elapsed,
                    false,
                    true,
                    z_layer,
                );
            }
            CardEffect::SpawnProjectile {
                count,
                spread_rad,
                burst_interval,
                speed,
                radius,
                lifetime,
                ..
            } => {
                let n = if *burst_interval > 0.0 && *spread_rad <= 0.01 {
                    1
                } else {
                    (*count).max(1)
                };
                let travel = (*speed * *lifetime).min(1650.0);
                for k in 0..n {
                    let frac = if n == 1 {
                        0.0
                    } else {
                        k as f32 / (n - 1) as f32 - 0.5
                    };
                    let ang = aim_dir.y.atan2(aim_dir.x) + frac * *spread_rad;
                    let pdir = Vec2::new(ang.cos(), ang.sin());
                    spawn_corridor_cast_vfx(
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + pdir * 16.0,
                        pdir,
                        travel.min(340.0),
                        (*radius).max(14.0),
                        cast_age,
                        opacity,
                        elapsed,
                        true,
                        true,
                        z_layer,
                    );
                }
            }
            CardEffect::AerialSalvo {
                bolt_speed,
                bolt_radius,
                bolt_lifetime,
                ..
            } => {
                let travel = (*bolt_speed * *bolt_lifetime).min(380.0);
                let perp = Vec2::new(-aim_dir.y, aim_dir.x);
                let lat_off = os_core::aerial_salvo_lateral_offset(st_rad, *bolt_radius);
                for lat in [lat_off, -lat_off] {
                    spawn_corridor_cast_vfx(
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + aim_dir * 30.0 + perp * lat,
                        aim_dir,
                        travel,
                        (*bolt_radius).max(14.0),
                        cast_age,
                        opacity,
                        elapsed,
                        true,
                        true,
                        z_layer,
                    );
                }
            }
            CardEffect::SpawnCreation { radius, .. } => {
                let pt = if raw_delta.length() > 360.0 {
                    st.pos + aim_dir * 360.0
                } else {
                    aim_pos
                };
                spawn_aoe_cast_vfx(
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    pt,
                    *radius,
                    None,
                    cast_age,
                    opacity,
                    elapsed,
                    z_layer,
                );
            }
            CardEffect::SpawnTofuDish { .. } => {
                let pt = st.pos + aim_dir * raw_delta.length().min(280.0);
                spawn_aoe_cast_vfx(
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    pt,
                    32.0,
                    None,
                    cast_age,
                    opacity,
                    elapsed,
                    z_layer,
                );
            }
            CardEffect::ThrowSoondubu {
                range,
                bowl_radius,
                ..
            } => {
                let pt = st.pos + aim_dir * raw_delta.length().min(*range);
                spawn_aoe_cast_vfx(
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    pt,
                    *bowl_radius,
                    None,
                    cast_age,
                    opacity,
                    elapsed,
                    z_layer,
                );
            }
            CardEffect::SpawnTofuWall {
                range,
                block_count,
                block_radius,
                spacing,
                ..
            } => {
                let dist = raw_delta.length().clamp(85.0, *range);
                let center = st.pos + aim_dir * dist;
                let perp = Vec2::new(-aim_dir.y, aim_dir.x);
                let cnt = (*block_count).max(1);
                for i in 0..cnt {
                    let off = (i as f32 - (cnt - 1) as f32 * 0.5) * *spacing;
                    let bpos = center + perp * off;
                    spawn_aoe_cast_vfx(
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        bpos,
                        *block_radius,
                        None,
                        cast_age,
                        opacity,
                        elapsed,
                        z_layer,
                    );
                }
            }
            CardEffect::TofuSmashDouble {
                range, half_width, ..
            } => {
                spawn_corridor_cast_vfx(
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    aim_dir,
                    *range,
                    *half_width,
                    cast_age,
                    opacity,
                    elapsed,
                    false,
                    false,
                    z_layer,
                );
            }
            CardEffect::Blueprint(bp) => {
                if let Some(ref melee) = bp.melee {
                    if melee.is_radial {
                        spawn_aoe_cast_vfx(
                            vp,
                            assets,
                            vfx_mats,
                            style,
                            pri,
                            sec,
                            st.team,
                            st.pos,
                            melee.range,
                            None,
                            cast_age,
                            opacity,
                            elapsed,
                            z_layer,
                        );
                    } else {
                        spawn_corridor_cast_vfx(
                            vp,
                            assets,
                            vfx_mats,
                            style,
                            pri,
                            sec,
                            st.team,
                            st.pos,
                            aim_dir,
                            melee.range,
                            melee.half_width,
                            cast_age,
                            opacity,
                            elapsed,
                            false,
                            false,
                            z_layer,
                        );
                    }
                }
                if let Some(ref proj) = bp.projectile {
                    let travel = proj.speed * proj.lifetime;
                    spawn_corridor_cast_vfx(
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos,
                        aim_dir,
                        travel,
                        proj.radius.max(20.0),
                        cast_age,
                        opacity,
                        elapsed,
                        false,
                        false,
                        z_layer,
                    );
                }
                if let Some(ref dash) = bp.dash {
                    spawn_corridor_cast_vfx(
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos,
                        aim_dir,
                        dash.distance,
                        32.0,
                        cast_age,
                        opacity,
                        elapsed,
                        false,
                        false,
                        z_layer,
                    );
                }
                if let Some(ref spawn) = bp.spawn {
                    let center = st.pos + aim_dir * raw_delta.length().min(spawn.range);
                    spawn_aoe_cast_vfx(
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        center,
                        spawn.radius.max(24.0),
                        None,
                        cast_age,
                        opacity,
                        elapsed,
                        z_layer,
                    );
                }
            }
            CardEffect::SpawnButterflies { count, .. } => {
                let n = (*count).max(1);
                for k in 0..n {
                    let frac = if n == 1 {
                        0.0
                    } else {
                        k as f32 / (n - 1) as f32 - 0.5
                    };
                    let ang = aim_dir.y.atan2(aim_dir.x) + frac * 0.65;
                    let pdir = Vec2::new(ang.cos(), ang.sin());
                    spawn_corridor_cast_vfx(
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + pdir * 16.0,
                        pdir,
                        310.0,
                        16.0,
                        cast_age,
                        opacity,
                        elapsed,
                        true,
                        true,
                        z_layer,
                    );
                }
            }
            CardEffect::StartBlazingTrail { trail_radius, .. } => {
                spawn_aoe_cast_vfx(
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    *trail_radius,
                    None,
                    cast_age,
                    opacity,
                    elapsed,
                    z_layer,
                );
            }
            CardEffect::FanOfIceVolley {
                shards_per_wave,
                spread_rad,
                speed,
                radius,
                lifetime,
                ..
            } => {
                let n = (*shards_per_wave).max(1);
                let travel = (*speed * *lifetime).min(380.0);
                for k in 0..n {
                    let frac = if n == 1 {
                        0.0
                    } else {
                        k as f32 / (n - 1) as f32 - 0.5
                    };
                    let ang = aim_dir.y.atan2(aim_dir.x) + frac * *spread_rad;
                    let pdir = Vec2::new(ang.cos(), ang.sin());
                    spawn_corridor_cast_vfx(
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + pdir * 32.0,
                        pdir,
                        travel,
                        (*radius).max(13.0),
                        cast_age,
                        opacity * 0.85,
                        elapsed,
                        true,
                        true,
                        z_layer,
                    );
                }
            }
            CardEffect::FrostLanceStab {
                range, half_width, ..
            } => {
                spawn_corridor_cast_vfx(
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    aim_dir,
                    *range,
                    (*half_width).max(14.0),
                    cast_age,
                    opacity,
                    elapsed,
                    false,
                    true,
                    z_layer,
                );
            }
            CardEffect::MarkingShot {
                speed,
                radius,
                lifetime,
                ..
            } => {
                let travel = (*speed * *lifetime).min(420.0);
                spawn_corridor_cast_vfx(
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos + aim_dir * 32.0,
                    aim_dir,
                    travel,
                    (*radius).max(14.0),
                    cast_age,
                    opacity,
                    elapsed,
                    true,
                    true,
                    z_layer,
                );
            }
            CardEffect::MarkSeekingBolts {
                speed,
                radius,
                lifetime,
                ..
            } => {
                let travel = (*speed * *lifetime).min(360.0);
                spawn_corridor_cast_vfx(
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos + aim_dir * 30.0,
                    aim_dir,
                    travel,
                    (*radius).max(13.0),
                    cast_age,
                    opacity,
                    elapsed,
                    true,
                    true,
                    z_layer,
                );
            }
            CardEffect::TrueShotVolley {
                speed,
                radius,
                lifetime,
                ..
            } => {
                let travel = (*speed * *lifetime).min(760.0);
                let marked = arena.marked_targets_for(st.team, st.pos);
                if marked.is_empty() {
                    spawn_corridor_cast_vfx(
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + aim_dir * 34.0,
                        aim_dir,
                        travel,
                        (*radius).max(16.0),
                        cast_age,
                        opacity,
                        elapsed,
                        true,
                        true,
                        z_layer,
                    );
                } else {
                    for (_, mt_pos) in marked {
                        let mdir = (mt_pos - st.pos).normalize_or(aim_dir);
                        spawn_corridor_cast_vfx(
                            vp,
                            assets,
                            vfx_mats,
                            style,
                            pri,
                            sec,
                            st.team,
                            st.pos + mdir * 34.0,
                            mdir,
                            travel,
                            (*radius).max(16.0),
                            cast_age,
                            opacity * 0.90,
                            elapsed,
                            true,
                            true,
                            z_layer,
                        );
                    }
                }
            }
            CardEffect::StepBackFromEnemies(dist) => {
                spawn_corridor_cast_vfx(
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    -aim_dir,
                    (*dist * mob_mult).max(40.0),
                    st_rad * 0.85,
                    cast_age,
                    opacity * 0.90,
                    elapsed,
                    true,
                    true,
                    z_layer,
                );
            }
            CardEffect::ApplySelfStatus { .. } | CardEffect::ApplyAllyStatus { .. } => {
                spawn_aoe_cast_vfx(
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    st_rad * 2.1,
                    None,
                    cast_age,
                    opacity * 0.85,
                    elapsed,
                    z_layer,
                );
            }
            _ => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_windup_turf_telegraphs(
    commands: &mut Commands,
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    pixel_assets: &PixelArtAssets,
    match_res: &MatchResource,
    arena: &os_core::ArenaState,
    elapsed: f32,
    in_lab: bool,
    gizmos: &mut Gizmos,
) {
    read_db(|db| {
        for (si, st) in arena.strikers.iter().enumerate() {
            if st.is_ko() {
                if si < 6 {
                    assets.prev_windup[si] = None;
                }
                continue;
            }
            if !in_lab {
                if let Some(leap) = &st.active_leap {
                    if leap.slam_on_land && leap.radius > 1.0 {
                        let (style, pri, sec) =
                            vfx::telegraph_visual_for_card(leap.card_id, Some(st.id));
                        let prog = (leap.elapsed / leap.duration.max(0.05)).clamp(0.05, 1.0);
                        spawn_aoe_sweep(
                            commands,
                            vp,
                            assets,
                            vfx_mats,
                            style,
                            pri,
                            sec,
                            st.team,
                            leap.end_pos,
                            leap.radius,
                            prog,
                            0.90,
                            pri,
                            elapsed,
                            false,
                            gizmos,
                            1.64,
                        );
                    }
                }
                if let Some(dash) = &st.active_dash {
                    let traversed = (dash.total_distance - dash.remaining_distance).max(0.0);
                    let (style, pri, sec) =
                        vfx::telegraph_visual_for_card(dash.card_id, Some(st.id));
                    let dash_prog =
                        (traversed / dash.total_distance.max(1.0)).clamp(0.05, 1.0);
                    let wake_len = traversed.min(170.0) + st.derived().radius + 18.0;
                    spawn_corridor_cast_vfx(
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos - dash.dir * traversed.min(170.0),
                        dash.dir,
                        wake_len,
                        st.derived().radius + 14.0,
                        (dash_prog * 0.65).clamp(0.05, 0.85),
                        0.92,
                        elapsed,
                        false,
                        true,
                        3.60,
                    );
                    if dash.remaining_distance > 4.0 {
                        spawn_corridor_sweep(
                            commands,
                            vp,
                            assets,
                            vfx_mats,
                            style,
                            pri,
                            sec,
                            st.team,
                            st.pos,
                            dash.dir,
                            dash.remaining_distance,
                            st.derived().radius + 14.0,
                            dash_prog,
                            0.85,
                            pri,
                            elapsed,
                            false,
                            gizmos,
                            1.64,
                        );
                    }
                }
                for sh in &st.pending_burst_shots {
                    let mut dir = sh.base_dir.normalize_or(st.facing.normalize_or(Vec2::X));
                    if sh.card_id != CardId::KaiFireBarrage {
                        let target_pt = match sh.target {
                            MoveTarget::Core => Some(arena.core.pos),
                            MoveTarget::Striker { team, slot } => {
                                let tgt = arena.striker(team, slot);
                                (!tgt.is_ko()).then_some(tgt.pos)
                            }
                            MoveTarget::None => None,
                        };
                        if let Some(tp) = target_pt {
                            let desired = (tp - st.pos).normalize_or(dir);
                            let base_ang = dir.y.atan2(dir.x);
                            let des_ang = desired.y.atan2(desired.x);
                            let mut diff = des_ang - base_ang;
                            while diff > std::f32::consts::PI {
                                diff -= std::f32::consts::TAU;
                            }
                            while diff < -std::f32::consts::PI {
                                diff += std::f32::consts::TAU;
                            }
                            let clamped = base_ang + diff.clamp(-0.28, 0.28) + sh.angle_offset;
                            dir = Vec2::new(clamped.cos(), clamped.sin());
                        } else if sh.angle_offset.abs() > 1e-4 {
                            let ang = dir.y.atan2(dir.x) + sh.angle_offset;
                            dir = Vec2::new(ang.cos(), ang.sin());
                        }
                    } else if sh.angle_offset.abs() > 1e-4 {
                        let ang = dir.y.atan2(dir.x) + sh.angle_offset;
                        dir = Vec2::new(ang.cos(), ang.sin());
                    }
                    let perp = Vec2::new(-dir.y, dir.x);
                    let (style, pri, sec) =
                        vfx::telegraph_visual_for_card(sh.card_id, Some(st.id));
                    let total_wait = 0.28_f32;
                    let prog = (1.0 - (sh.delay / total_wait)).clamp(0.10, 0.98);
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + dir * 30.0 + perp * sh.lateral_offset,
                        dir,
                        (sh.speed * sh.lifetime).min(1850.0),
                        sh.radius,
                        prog,
                        0.82,
                        pri,
                        elapsed,
                        false,
                        gizmos,
                        1.65,
                    );
                }
            }

            if let Some((w_card, w_target)) = st.windup_card {
                let Some(card) = db.cards.iter().find(|c| c.id == w_card) else {
                    continue;
                };
                let dur = st.windup_duration.max(0.05);
                let prog = (1.0 - (st.windup_timer / dur)).clamp(0.02, 1.0);
                let aim_pos = if st.windup_aim_pos.length_squared() > 1.0 {
                    st.windup_aim_pos
                } else {
                    st.pos + st.facing.normalize_or(Vec2::X) * 180.0
                };
                if si < 6 {
                    assets.prev_windup[si] = Some((w_card, w_target, st.pos, aim_pos));
                }
                draw_card_effects_telegraphs(
                    commands, vp, assets, vfx_mats, pixel_assets, st, card, aim_pos, w_target, arena,
                    prog, 0.94, elapsed, in_lab, gizmos, 1.66,
                );
            } else if si < 6 {
                if let Some((prev_cid, prev_tgt, prev_pos, prev_aim)) = assets.prev_windup[si].take() {
                    let interrupted = st.has_status(StatusKind::Staggered)
                        || st.has_status(StatusKind::Frozen)
                        || st.has_status(StatusKind::Grappled)
                        || st.has_status(StatusKind::Breakdown);
                    if !interrupted {
                        assets.cast_flash[si] = Some((prev_cid, prev_tgt, prev_pos, prev_aim, 0.32));
                    }
                }
                if !in_lab {
                    if let Some((f_cid, f_tgt, f_pos, f_aim, rem)) = assets.cast_flash[si] {
                        if let Some(f_card) = db.cards.iter().find(|c| c.id == f_cid) {
                            let emits_beam = f_card.effects.iter().any(|e| {
                                matches!(
                                    e,
                                    CardEffect::MeleeStrike { .. }
                                        | CardEffect::InstantBeam { .. }
                                        | CardEffect::TempoFlurry { .. }
                                        | CardEffect::JudoGrapple { .. }
                                        | CardEffect::ActivateKingsPlan { .. }
                                        | CardEffect::SpawnFireRing { .. }
                                )
                            });
                            if !emits_beam {
                                let cast_age = (1.0 - (rem / 0.32).clamp(0.0, 1.0)).clamp(0.0, 1.0);
                                let impact_prog = 1.01 + cast_age * 0.98;
                                let mut flash_st = st.clone();
                                flash_st.pos = f_pos;
                                draw_card_effects_telegraphs(
                                    commands,
                                    vp,
                                    assets,
                                    vfx_mats,
                                    pixel_assets,
                                    &flash_st,
                                    f_card,
                                    f_aim,
                                    f_tgt,
                                    arena,
                                    impact_prog,
                                    0.86,
                                    elapsed,
                                    false,
                                    gizmos,
                                    1.62,
                                );
                                draw_card_cast_vfx_layer(
                                    vp,
                                    assets,
                                    vfx_mats,
                                    &flash_st,
                                    arena,
                                    f_card,
                                    f_aim,
                                    cast_age,
                                    0.94,
                                    elapsed,
                                    3.62,
                                );
                            }
                        }
                    } else if st.active_dash.is_none()
                        && st.active_leap.is_none()
                        && st.armed_elapsed < 1.1
                    {
                        if let Some(armed) = st.armed_cards.first() {
                            if let Some(acard) = db.cards.iter().find(|c| c.id == armed.card_id) {
                                let tgt_pos = match armed.target {
                                    MoveTarget::Core => arena.core.pos,
                                    MoveTarget::Striker { team, slot } => arena.striker(team, slot).pos,
                                    MoveTarget::None => st.pos + st.facing.normalize_or(Vec2::X) * 200.0,
                                };
                                if st.pos.distance(tgt_pos) <= 460.0 {
                                    draw_card_effects_telegraphs(
                                        commands,
                                        vp,
                                        assets,
                                        vfx_mats,
                                        pixel_assets,
                                        st,
                                        acard,
                                        tgt_pos,
                                        armed.target,
                                        arena,
                                        -1.0,
                                        0.42,
                                        elapsed,
                                        false,
                                        gizmos,
                                        1.56,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }

        // Coach Huddle planning previews for queued / hovered Striker plays
        if !in_lab && matches!(match_res.match_state.phase, MatchPhase::CoachHuddle) {
            let preview_aim = |st: &os_core::StrikerEntity, tgt: MoveTarget| -> Vec2 {
                match tgt {
                    MoveTarget::Core => arena.core.pos,
                    MoveTarget::Striker { team, slot } => arena.striker(team, slot).pos,
                    MoveTarget::None => {
                        let fwd = st.team.forward_x();
                        if arena.core.pos.distance(st.pos) < 520.0 {
                            arena.core.pos
                        } else {
                            st.pos + Vec2::new(fwd * 220.0, 0.0)
                        }
                    }
                }
            };
            if let Some(ref qc) = match_res.match_state.player_coach.queued_card {
                if let CardOwner::Striker(slot) = qc.owner {
                    let st = arena.striker(TeamSide::Player, slot);
                    if !st.is_ko() {
                        let qdef = db
                            .cards
                            .iter()
                            .find(|c| c.id == qc.card_id)
                            .cloned()
                            .unwrap_or_else(|| card_def(qc.card_id, CardOwner::Striker(slot)));
                        draw_card_effects_telegraphs(
                            commands,
                            vp,
                            assets,
                            vfx_mats,
                            pixel_assets,
                            st,
                            &qdef,
                            preview_aim(st, qc.target),
                            qc.target,
                            arena,
                            -1.0,
                            0.36,
                            elapsed,
                            false,
                            gizmos,
                            1.60,
                        );
                    }
                }
            }
            if let Some(uid) = match_res.pending_card_uid {
                if let Some(inst) = match_res
                    .match_state
                    .player_coach
                    .deck
                    .hand
                    .iter()
                    .find(|c| c.uid == uid)
                {
                    let def = inst.def();
                    if let CardOwner::Striker(slot) = def.owner {
                        let st = arena.striker(TeamSide::Player, slot);
                        if !st.is_ko() {
                            let default_tgt = if def.target_rule.is_valid_target(
                                TeamSide::Player,
                                def.owner,
                                MoveTarget::Core,
                                arena,
                            ) {
                                MoveTarget::Core
                            } else {
                                MoveTarget::None
                            };
                            draw_card_effects_telegraphs(
                                commands,
                                vp,
                                assets,
                                vfx_mats,
                                pixel_assets,
                                st,
                                &def,
                                preview_aim(st, default_tgt),
                                default_tgt,
                                arena,
                                -1.0,
                                0.54,
                                elapsed,
                                false,
                                gizmos,
                                1.61,
                            );
                        }
                    }
                }
            }
        }
    });
}

fn draw_diamond_reticle(gizmos: &mut Gizmos, center: Vec2, radius: f32, color: Color) {
    let top = center + Vec2::Y * radius;
    let right = center + Vec2::X * radius;
    let bot = center - Vec2::Y * radius;
    let left = center - Vec2::X * radius;
    gizmos.line_2d(top, right, color);
    gizmos.line_2d(right, bot, color);
    gizmos.line_2d(bot, left, color);
    gizmos.line_2d(left, top, color);
    let tick = (radius * 0.22).max(3.0);
    gizmos.line_2d(top, top + Vec2::Y * tick, color);
    gizmos.line_2d(bot, bot - Vec2::Y * tick, color);
    gizmos.line_2d(left, left - Vec2::X * tick, color);
    gizmos.line_2d(right, right + Vec2::X * tick, color);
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

        // 2. Non-goal side walls & top/bottom KO walls hit the Amber KO force-rail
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
                p[0] > 200 && p[1] > 90 && p[2] < 140,
                "Expected Amber KO force-rail at ({}, {}), got {:?}",
                ax,
                ay,
                p
            );
        }

        // 3. All 4 SAFE_CORNERS are open flat dark slate court turf (zero corner bumpers)
        for corner in SAFE_CORNERS {
            let p = sample_pitch_rgb(&img, corner.x, corner.y);
            assert!(
                p[0] < 65 && p[1] < 75 && p[2] < 105,
                "Expected open dark turf at Safe Corner {:?}, got {:?}",
                corner,
                p
            );
        }

        // 4. Center line, Power Orb emitter pads & Goalie Creases align 1:1
        let center_line = sample_pitch_rgb(&img, 0.0, 180.0);
        assert!(
            center_line[0] > 170 && center_line[1] > 190 && center_line[2] > 210,
            "Expected pale center line at (0, 180), got {:?}",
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
            l_crease[2] > l_crease[0] + 35 && r_crease[0] > r_crease[2],
            "Expected Cobalt left crease {:?} & Burgundy right crease {:?}",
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
        for (inside_pt, outside_pt, label) in wall_transitions {
            let p_in = sample_pitch_rgb(&img, inside_pt.0, inside_pt.1);
            let p_out = sample_pitch_rgb(&img, outside_pt.0, outside_pt.1);
            assert!(
                p_in == [26, 33, 50] || p_in == [35, 45, 66] || p_in == [62, 74, 102],
                "Expected interior dark turf just inside {} wall at {:?}, got {:?}",
                label,
                inside_pt,
                p_in
            );
            assert!(
                p_out != [26, 33, 50] && p_out != [35, 45, 66],
                "Expected wall/bezel pixel just outside {} wall at {:?}, got {:?}",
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
            tempo_gain_on_hit: 0,
            tempo_self_draw_req: 0,
            swap_stance_after: false,
            granted_tempo: false,
            hit_enemies: Vec::new(),
            hit_core: false,
        });
        assert!(!has_lost_character_control(&st));
    }
}
