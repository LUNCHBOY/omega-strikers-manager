#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod arena_view;
mod career;
mod editor;
mod flavor;
mod hud;
mod interactions;
mod pixel_art;
mod roguelite_ui;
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

fn parse_window_size() -> (f32, f32) {
    if let Ok(raw) = std::env::var("OS_WINDOW_SIZE") {
        if let Some((w_str, h_str)) = raw.split_once('x').or_else(|| raw.split_once('X')) {
            if let (Ok(w), Ok(h)) = (w_str.trim().parse::<f32>(), h_str.trim().parse::<f32>()) {
                if w >= 640.0 && h >= 480.0 {
                    return (w, h);
                }
            }
        }
    }
    (1600.0, 900.0)
}

fn main() {
    let assets_dir = resolve_assets_dir();
    let data_dir = PathBuf::from(&assets_dir).join("data");
    if let Err(err) = os_core::load_or_init_data_dir(&data_dir) {
        eprintln!("Failed to load assets/data JSON: {}", err);
    }

    let mut initial_match_res = MatchResource::new();
    if std::env::var_os("OS_OPEN_EDITOR_TEST").is_some()
        || std::env::var_os("OS_AUTOCOMMIT_TEST").is_some()
        || std::env::var_os("OS_CEREMONY_TEST").is_some()
        || std::env::var_os("OS_OPEN_CLUB_HUB_TEST").is_some()
    {
        initial_match_res.app_screen = state::AppScreen::LiveMatch;
    }

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.38, 0.64, 0.91)))
        .insert_resource(PitchViewport::default())
        .insert_resource(editor::DataDirResource(data_dir))
        .insert_resource(editor::EditorState::new())
        .insert_resource(initial_match_res)
        .insert_resource(career::Career::load())
        .add_systems(Update, career::adapt_ui.after(state::advance_match_system))
        .add_systems(Update, career::checkpoint.after(state::advance_match_system).before(hud::sync_hud_feed_and_hand).before(roguelite_ui::sync_roguelite_screen))
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: assets_dir,
                    ..default()
                })
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    close_when_requested: false,
                    primary_window: Some(Window {
                        title: "Omega Strikers: Club Manager".to_string(),
                        resolution: parse_window_size().into(),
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
                arena_view::setup_fields,
                hud::setup_hud,
                roguelite_ui::setup_roguelite_ui,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                (
                    roguelite_ui::desk::handle,
                    roguelite_ui::decks_and_shop::handle_deck,
                    roguelite_ui::handle_nav_and_title_actions,
                    roguelite_ui::handle_clubhouse_and_shop_actions,
                    roguelite_ui::handle_matchflow_and_draft_actions,
                )
                    .chain()
                    .before(state::advance_match_system),
                roguelite_ui::sync_roguelite_screen.after(state::advance_match_system),
            ),
        )
        .add_systems(
            Update,
            (
                interactions::handle_keyboard_shortcuts,
                interactions::handle_target_selection_inputs,
                interactions::handle_modal_interactions,
                interactions::handle_club_and_huddle_interactions,
                interactions::handle_season_interactions,
                interactions::handle_ui_interactions,
                interactions::sync_button_hover_visuals,
                interactions::sync_drill_hover_previews,
                editor::lab_input_system,
                state::advance_match_system,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                arena_view::update_pitch_viewport,
                arena_view::sync_fields,
                arena_view::sync_arena_world_and_gizmos,
                arena_view::sync_arena_pucks_and_popups,
                arena_view::sync_sideline_coaches,
                vfx::spawn_and_tick_vfx,
                hud::sync_hud_topbar,
            )
                .chain()
                .after(state::advance_match_system),
        )
        .add_systems(
            Update,
            (
                hud::sync_ceremony_overlays,
                hud::sync_hud_roster,
                hud::sync_hud_feed_and_hand,
                hud::sync_setup_modal,
                hud::sync_draft_modal,
                hud::sync_scoreboard_modal,
                editor::editor_ui_system,
            )
                .chain()
                .after(hud::sync_hud_topbar),
        )
        .run();
}
