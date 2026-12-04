mod arena_and_props;
mod quantize;
mod status_icons;
mod strikers_and_ui;

#[allow(unused_imports)]
use {arena_and_props::*, quantize::*, status_icons::*, strikers_and_ui::*};

use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};

use image::{Rgba, RgbaImage};

const OUTLINE: Rgba<u8> = Rgba([20, 18, 34, 255]);
const WHITE: Rgba<u8> = Rgba([248, 250, 255, 255]);
const TRANSPARENT: Rgba<u8> = Rgba([0, 0, 0, 0]);
const REFS_DIR: &str =
    r"C:\Users\daxan\.gemini\antigravity\brain\4ed017a3-a7df-453f-b5b3-ef4ccd8096e6\scratch\refs";

#[derive(Clone, Copy)]
struct StrikerSpec {
    key: &'static str,
    accent: Rgba<u8>,
    secondary: Rgba<u8>,
    hair: Rgba<u8>,
    skin: Rgba<u8>,
}

const STRIKERS: [StrikerSpec; 6] = [
    StrikerSpec {
        key: "juliette",
        accent: Rgba([238, 72, 58, 255]),
        secondary: Rgba([242, 245, 252, 255]),
        hair: Rgba([92, 42, 34, 255]),
        skin: Rgba([162, 114, 92, 255]),
    },
    StrikerSpec {
        key: "dubu",
        accent: Rgba([245, 138, 44, 255]),
        secondary: Rgba([248, 224, 152, 255]),
        hair: Rgba([246, 206, 98, 255]),
        skin: Rgba([248, 226, 178, 255]),
    },
    StrikerSpec {
        key: "kai",
        accent: Rgba([232, 58, 148, 255]),
        secondary: Rgba([44, 48, 92, 255]),
        hair: Rgba([34, 28, 38, 255]),
        skin: Rgba([244, 224, 218, 255]),
    },
    StrikerSpec {
        key: "estelle",
        accent: Rgba([82, 192, 250, 255]),
        secondary: Rgba([240, 246, 255, 255]),
        hair: Rgba([102, 168, 246, 255]),
        skin: Rgba([244, 216, 204, 255]),
    },
    StrikerSpec {
        key: "era",
        accent: Rgba([196, 78, 236, 255]),
        secondary: Rgba([242, 46, 138, 255]),
        hair: Rgba([168, 148, 228, 255]),
        skin: Rgba([246, 226, 224, 255]),
    },
    StrikerSpec {
        key: "x",
        accent: Rgba([228, 38, 108, 255]),
        secondary: Rgba([38, 34, 44, 255]),
        hair: Rgba([224, 28, 112, 255]),
        skin: Rgba([206, 152, 130, 255]),
    },
];

#[derive(Clone, Copy)]
enum PoseKind {
    Standing,
    Attack,
    Dash { compact_roll: bool, airborne: bool },
    Ko,
}

fn root_dir() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .and_then(|p| p.parent())
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}


fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--overwrite-data-json") {
        os_core::reset_db_to_defaults();
        os_core::save_data_dir(&root_dir().join("assets").join("data"))
            .expect("overwrite data json");
        println!("Overwrote assets/data JSON files cleanly from Rust builtins!");
        return;
    }
    if let Some(pos) = args.iter().position(|a| a == "--sync-striker") {
        let slug = args
            .get(pos + 1)
            .expect("--sync-striker requires <striker_slug>");
        let id = os_core::strikers::striker_from_slug(slug)
            .unwrap_or_else(|| panic!("unknown striker slug: {}", slug));
        let data_dir = root_dir().join("assets").join("data");
        os_core::data_db::sync_striker_data_file(&data_dir, id)
            .expect("sync per-striker data json");
        println!(
            "Synced assets/data/strikers/{}.json!",
            os_core::strikers::striker_slug(id)
        );
        return;
    }
    if let Some(pos) = args.iter().position(|a| a == "--bake-era-icons") {
        let raw_arg = args
            .get(pos + 1)
            .expect("--bake-era-icons requires <raw_image_path>");
        let out_dir = root_dir().join("assets");
        bake_era_status_icons(&out_dir, std::path::Path::new(raw_arg));
        println!("Baked status_curse.png, status_treasured_empower.png & status_swarm.png!");
        return;
    }
    if std::env::args().any(|a| a == "--bake-dubu-kit-assets") {
        let out_dir = root_dir().join("assets");
        bake_dubu_kit_assets(&out_dir);
        println!("Baked status_unbreakable.png, status_status_immune.png, and dubu_rock_tofu_{{player,opponent}}.png!");
        return;
    }
    if let Some(pos) = args.iter().position(|a| a == "--bake-dubu-icons") {
        let raw_arg = args
            .get(pos + 1)
            .expect("--bake-dubu-icons requires <raw_image_path>");
        let out_dir = root_dir().join("assets");
        bake_dubu_status_icons(&out_dir, std::path::Path::new(raw_arg));
        println!("Baked status_fed.png, status_spicy_heat.png & status_soupy_broth.png!");
        return;
    }
    if std::env::args().any(|a| a == "--emit-arena-guide") {
        emit_arena_layout_guide();
        return;
    }
    if std::env::args().any(|a| a == "--bake-arena-only") {
        let out_dir = root_dir().join("assets");
        bake_pixel_arena_stadium(&out_dir);
        build_barrier_sheet(&out_dir);
        println!("Baked matched ahten_pitch.png & barrier_sheet.png!");
        return;
    }
    if let Some(pos) = args.iter().position(|a| a == "--bake-shot-caller-icons") {
        let raw_arg = args
            .get(pos + 1)
            .expect("--bake-shot-caller-icons requires <raw_image_path>");
        let out_dir = root_dir().join("assets");
        bake_shot_caller_status_icons(&out_dir, std::path::Path::new(raw_arg));
        println!("Baked status_performance_pressure.png, status_breakdown.png & status_kings_plan.png!");
        return;
    }
    if let Some(pos) = args.iter().position(|a| a == "--bake-sniper-icons") {
        let raw_arg = args.get(pos + 1).expect("--bake-sniper-icons requires <raw_image_path>");
        let out_dir = root_dir().join("assets");
        bake_sniper_status_icons(&out_dir, std::path::Path::new(raw_arg));
        println!("Baked status_take_aim.png & status_untargetable.png!");
        return;
    }
    if std::env::args().any(|a| a == "--bake-pixel-vfx-and-env") {
        let out_dir = root_dir().join("assets");
        bake_pixel_vfx_and_env(&out_dir);
        println!("Baked authentic pixel-art Ahten stadium, VFX/projectile/creation/orb sheets, and 25 status icons!");
        return;
    }
    if std::env::args().any(|a| a == "--prep-refs") {
        prep_clean_refs();
        return;
    }
    if std::env::args().any(|a| a == "--bake-coaches") {
        let out_dir = root_dir().join("assets");
        bake_coaches(&out_dir);
        println!("Baked coach_male/female/enemy sprite sheets & HD busts!");
        return;
    }
    if std::env::args().any(|a| a == "--bake-anime-ui") {
        let out_dir = root_dir().join("assets");
        bake_anime_ui_assets(&out_dir);
        println!("Baked HD anime portraits, SDF stat icons, and category emblems!");
        return;
    }
    if std::env::args().any(|a| a == "--omega-props-sync") {
        let bake_status = std::env::args().any(|a| a == "--bake-status-icons");
    let sync_json = std::env::args().any(|a| a == "--sync-data-json");
    if bake_status || sync_json {
        let out_dir = root_dir().join("assets");
        if bake_status {
            bake_status_icons(&out_dir.join("ui").join("icons"));
            println!("Baked status_slot_bg + all 25 StatusKind icons!");
        }
        if sync_json {
            let data_dir = out_dir.join("data");
            os_core::data_db::load_or_init_data_dir(&data_dir).expect("sync data json");
            println!("Synced assets/data/cards.json & strikers.json!");
        }
        return;
    }

    let root = root_dir();
        let out_dir = root.join("assets");
        fs::create_dir_all(out_dir.join("sprites")).expect("create sprites subdir");
        build_core_sheet(&out_dir);
        build_barrier_sheet(&out_dir);
        build_omega_orb_sheet(&out_dir);
        patch_omega_creations(&out_dir);
        println!("Synced Omega Strikers core, barriers, orbs, and creations!");
        return;
    }
    if std::env::args().any(|a| a == "--core-and-barriers-only") {
        let bake_status = std::env::args().any(|a| a == "--bake-status-icons");
    let sync_json = std::env::args().any(|a| a == "--sync-data-json");
    if bake_status || sync_json {
        let out_dir = root_dir().join("assets");
        if bake_status {
            bake_status_icons(&out_dir.join("ui").join("icons"));
            println!("Baked status_slot_bg + all 25 StatusKind icons!");
        }
        if sync_json {
            let data_dir = out_dir.join("data");
            os_core::data_db::load_or_init_data_dir(&data_dir).expect("sync data json");
            println!("Synced assets/data/cards.json & strikers.json!");
        }
        return;
    }

    let root = root_dir();
        let out_dir = root.join("assets");
        fs::create_dir_all(out_dir.join("sprites")).expect("create sprites subdir");
        build_core_sheet(&out_dir);
        build_barrier_sheet(&out_dir);
        println!("Restored canonical core_sheet.png and barrier_sheet.png!");
        return;
    }

    let bake_status = std::env::args().any(|a| a == "--bake-status-icons");
    let sync_json = std::env::args().any(|a| a == "--sync-data-json");
    if bake_status || sync_json {
        let out_dir = root_dir().join("assets");
        if bake_status {
            bake_status_icons(&out_dir.join("ui").join("icons"));
            println!("Baked status_slot_bg + all 25 StatusKind icons!");
        }
        if sync_json {
            let data_dir = out_dir.join("data");
            os_core::data_db::load_or_init_data_dir(&data_dir).expect("sync data json");
            println!("Synced assets/data/cards.json & strikers.json!");
        }
        return;
    }

    let root = root_dir();
    let raw_dir = root.join("assets_raw");
    let out_dir = root.join("assets");

    for sub in ["sprites", "portraits", "arena", "ui", "shaders"] {
        fs::create_dir_all(out_dir.join(sub)).expect("create assets subdir");
    }

    println!("Baking 128x128 multi-pose sprites & portraits from {:?} -> {:?}", raw_dir, out_dir);
    for spec in STRIKERS {
        build_striker_sheet(&raw_dir, &out_dir, spec);
        build_portrait(&raw_dir, &out_dir, spec);
    }
    build_ahten_pitch(&raw_dir, &out_dir);
    build_prop_and_ui_sheets(&out_dir);
    println!("Pixel art bake complete!");
}
