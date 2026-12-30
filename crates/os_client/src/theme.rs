use std::path::PathBuf;

use bevy::prelude::*;
use bevy::ui::widget::NodeImageMode;

#[derive(Resource, Clone)]
pub struct UiFonts {
    pub display: Handle<Font>,
    pub regular: Handle<Font>,
    pub bold: Handle<Font>,
    pub pixel_bold: Handle<Font>,
}

fn resolve_fonts_dir() -> PathBuf {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            candidates.push(exe_dir.join("assets").join("fonts"));
            if let Some(workspace_root) = exe_dir.parent().and_then(|p| p.parent()) {
                candidates.push(workspace_root.join("assets").join("fonts"));
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("assets").join("fonts"));
    }
    if let Some(manifest_fonts) = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(|p| p.join("assets").join("fonts"))
    {
        candidates.push(manifest_fonts);
    }
    for dir in candidates {
        if dir.join("Kanit-BlackItalic.ttf").exists() {
            return dir;
        }
    }
    PathBuf::from("assets").join("fonts")
}

pub fn load_ui_fonts(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let fonts_dir = resolve_fonts_dir();
    let display = load_font_file(&mut fonts, &fonts_dir.join("Kanit-BlackItalic.ttf"))
        .or_else(|| load_font_path(&mut fonts, r"C:\Windows\Fonts\segoeuiz.ttf"));
    let bold = load_font_file(&mut fonts, &fonts_dir.join("BarlowSemiCondensed-Bold.ttf"))
        .or_else(|| load_font_path(&mut fonts, r"C:\Windows\Fonts\segoeuib.ttf"));
    let regular = load_font_file(
        &mut fonts,
        &fonts_dir.join("BarlowSemiCondensed-SemiBold.ttf"),
    )
    .or_else(|| load_font_path(&mut fonts, r"C:\Windows\Fonts\segoeui.ttf"));
    let pixel_bold = bold.clone().or_else(|| regular.clone());

    commands.insert_resource(UiFonts {
        display: display.unwrap_or_default(),
        regular: regular.unwrap_or_default(),
        bold: bold.unwrap_or_default(),
        pixel_bold: pixel_bold.unwrap_or_default(),
    });
}

#[allow(dead_code)]
pub fn nine_slice_mode() -> NodeImageMode {
    NodeImageMode::Sliced(TextureSlicer {
        border: BorderRect::square(12.0),
        center_scale_mode: SliceScaleMode::Stretch,
        sides_scale_mode: SliceScaleMode::Stretch,
        max_corner_scale: 1.0,
    })
}

fn load_font_file(fonts: &mut Assets<Font>, path: &std::path::Path) -> Option<Handle<Font>> {
    let bytes = std::fs::read(path).ok()?;
    let font = Font::try_from_bytes(bytes).ok()?;
    Some(fonts.add(font))
}

fn load_font_path(fonts: &mut Assets<Font>, path: &str) -> Option<Handle<Font>> {
    load_font_file(fonts, std::path::Path::new(path))
}

pub fn txt(font: &Handle<Font>, size: f32) -> TextFont {
    TextFont {
        font: font.clone(),
        font_size: size,
        ..default()
    }
}

// Night-Stadium Obsidian & Carbon-Glass Anime Broadcast Palette
pub const BG_DARK: Color = Color::srgb(0.024, 0.031, 0.055); // #06080E Deep stadium arena backdrop
pub const INK_BLACK: Color = Color::srgb(0.031, 0.043, 0.078); // #080B14 Crisp dark ink outline
pub const PAPER_BG: Color = Color::srgb(0.961, 0.976, 1.0); // #F5F9FF High-contrast ice highlight
pub const PAPER_HOVER: Color = Color::srgb(1.0, 1.0, 1.0);
pub const PAPER_DISABLED: Color = Color::srgba(0.32, 0.37, 0.48, 0.65);
pub const PAPER_QUEUED: Color = Color::srgb(0.09, 0.24, 0.20);

pub const SURFACE_CARD: Color = Color::srgb(0.098, 0.137, 0.235);
pub const SURFACE_CARD_DISABLED: Color = PAPER_DISABLED;
pub const SURFACE_CARD_QUEUED: Color = PAPER_QUEUED;

// Dark Night-Stadium Broadcast Tokens
pub const AHTEN_SHELL: Color = Color::srgb(0.084,0.095,0.235);
pub const AHTEN_SURFACE: Color = Color::srgb(0.103,0.13,0.278);
pub const AHTEN_CARD: Color = Color::srgb(0.166,0.212,0.396);
pub const AHTEN_CARD_HOVER: Color = Color::srgb(0.267,0.33,0.60);
pub const AHTEN_TRACK: Color = Color::srgb(0.031, 0.047, 0.082); // #080C15 Deep gauge track
pub const AHTEN_BORDER: Color = Color::srgb(0.173, 0.235, 0.376); // #2C3C60 Specular steel border
pub const AHTEN_INK: Color = Color::srgb(0.949, 0.969, 1.0); // #F2F7FF Crisp ice-white primary text
pub const AHTEN_INK_SOFT: Color = Color::srgb(0.735,0.795,0.93);

// Strict 2-Team + Gold/Mint Accents
pub const ACCENT_CLUB: Color = Color::srgb(0.24,0.814,1.0);
pub const ACCENT_RIVAL: Color = Color::srgb(0.96,0.075,0.36);
pub const ACCENT_GOLD: Color = Color::srgb(1.0,0.805,0.205);
pub const ACCENT_EMERALD: Color = Color::srgb(0.133, 0.898, 0.604); // #22E59A Stamina Mint
pub const ACCENT_VIOLET: Color = Color::srgb(0.557, 0.369, 1.0); // #8E5EFF Arcane Violet

pub const CTA_BG: Color = ACCENT_RIVAL;
pub const CTA_TEXT: Color = PAPER_BG;

pub const TEXT_INK: Color = AHTEN_INK;
pub const TEXT_INK_MUTED: Color = AHTEN_INK_SOFT;
pub const TEXT_PRIMARY: Color = PAPER_BG;
pub const BAR_BG: Color = AHTEN_TRACK;

// Mapped aliases keeping shader/HUD compilation smooth on dark night-stadium tokens
pub const OS_MODAL_BG: Color = AHTEN_SHELL;
pub const OS_PANEL_SLATE: Color = AHTEN_SURFACE;
pub const OS_CARD_DARK: Color = AHTEN_CARD;
pub const OS_CARD_ELEVATED: Color = Color::srgb(0.125, 0.173, 0.294);
pub const OS_CARD_HOVER: Color = AHTEN_CARD_HOVER;
pub const OS_RIM_SUBTLE: Color = AHTEN_BORDER;
pub const OS_TEXT_ICE: Color = AHTEN_INK;
pub const OS_TEXT_MUTED: Color = AHTEN_INK_SOFT;

pub const COL_PWR: Color = Color::srgb(1.0, 0.36, 0.22);
pub const COL_SPD: Color = ACCENT_CLUB;
pub const COL_RES: Color = ACCENT_GOLD;
pub const COL_END: Color = ACCENT_EMERALD;
pub const COL_WIT: Color = ACCENT_VIOLET;
