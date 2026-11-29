#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod arena_view;
mod editor;
mod hud;
mod interactions;
mod pixel_art;
mod state;
mod strikers;
mod theme;
mod ui_style;
mod vfx;

use std::path::PathBuf;

use bevy::prelude::*;
use bevy::sprite::Material2dPlugin;

use arena_view::PitchViewport;
use state::MatchResource;
use theme::BG_DARK;

fn clean_abs_path(path: PathBuf) -> String {
    let abs = std::fs::canonicalize(&path).unwrap_or(path);
    let s = abs.to_string_lossy();
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
}

fn resolve_assets_dir() -> String {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            candidates.push(exe_dir.join("assets"));
            if let Some(workspace_root) = exe_dir.parent().and_then(|p| p.parent()) {
                candidates.push(workspace_root.join("assets"));
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("assets"));
    }
    if let Some(manifest_assets) = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(|p| p.join("assets"))
    {
        candidates.push(manifest_assets);
    }
    for dir in candidates {
        if dir.join("sprites").join("core_sheet.png").exists() {
            return clean_abs_path(dir);
        }
    }
    "assets".to_string()
}

fn main() {
    let assets_dir = resolve_assets_dir();
    let data_dir = PathBuf::from(&assets_dir).join("data");
    let _ = os_core::load_or_init_data_dir(&data_dir);

    App::new()
        .insert_resource(ClearColor(BG_DARK))
        .insert_resource(PitchViewport::default())
        .insert_resource(editor::DataDirResource(data_dir))
        .insert_resource(editor::EditorState::new())
        .insert_resource(MatchResource::new())
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: assets_dir,
                    ..default()
                })
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Omega Strikers: Club Manager".to_string(),
                        resolution: (1440.0_f32, 900.0_f32).into(),
                        resizable: true,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins(Material2dPlugin::<vfx::AnimeVfxMaterial>::default())
        .add_plugins(UiMaterialPlugin::<ui_style::PersonaUiMaterial>::default())
        .add_plugins(bevy_egui::EguiPlugin)
        .add_systems(
            Startup,
            (
                theme::load_ui_fonts,
                pixel_art::load_pixel_art_assets,
                vfx::setup_vfx_resources,
                arena_view::setup_arena_scene,
                hud::setup_hud,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                (
                    interactions::handle_keyboard_shortcuts,
                    interactions::handle_target_selection_inputs,
                    interactions::handle_modal_interactions,
                    interactions::handle_club_and_huddle_interactions,
                    interactions::handle_ui_interactions,
                    interactions::sync_button_hover_visuals,
                    interactions::sync_drill_hover_previews,
                    editor::lab_input_system,
                    state::advance_match_system,
                ),
                (
                    arena_view::update_pitch_viewport,
                    arena_view::sync_arena_world_and_gizmos,
                    arena_view::sync_arena_pucks_and_popups,
                    vfx::spawn_and_tick_vfx,
                    hud::sync_hud_topbar,
                    hud::sync_ceremony_overlays,
                    hud::sync_hud_roster,
                    hud::sync_hud_feed_and_hand,
                    hud::sync_setup_modal,
                    hud::sync_draft_modal,
                    hud::sync_scoreboard_modal,
                    editor::editor_ui_system,
                ),
            )
                .chain(),
        )
        .run();
}
