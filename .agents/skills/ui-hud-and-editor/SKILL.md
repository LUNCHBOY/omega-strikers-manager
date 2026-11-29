---
name: ui-hud-and-editor
description: Maps the modular hud/ broadcast UI, persona_ui.wgsl styling rules, editor/ Move Lab & inspectors, and campaign.rs Club Hub training and season progression.
---

# Broadcast UI, Club Hub, Campaign & Move Lab Editor (`omega_strikers_roguelite`)

Use this skill when editing HUD screens, modals, `persona_ui.wgsl`, the built-in Move Lab / Inspectors, or campaign/training/season progression. Always use `rg -n` and targeted line reads on `crates/os_client/src/hud/` and `crates/os_client/src/editor/`.

## 1. HUD & Modal Section Map (`crates/os_client/src/hud/`)
- `mod.rs` — UI component markers (`HandCardBtn`, `FocusOrderBtn`, `CutInOverlayRoot`, `KoSplashRoot`, `GoalSplashRoot`, `SlotCastIcon`, etc.) & shared HUD helpers
- `layout.rs` — `setup_hud` & `spawn_striker_chip`
- `match_hud.rs` — `sync_hud_topbar`, `sync_ceremony_overlays`, `sync_hud_roster` & `sync_hud_feed_and_hand` (Huddle coach card hand, `hand_limit = 3`, Focus Orders)
- `club_hub.rs` — `sync_setup_modal` (Club Hub: Training, 4-copy / 14-card Deck Builder, Archetype selector, Matchup)
- `modals.rs` — `sync_draft_modal`, `mvp_score` & `sync_scoreboard_modal` (`TAB` live Stat Sheet: hits, assists, goals, saves, KOs, damage)

## 2. Anti-"AI Slop" Broadcast UI Rules (`theme.rs`, `ui_style.rs`, `assets/shaders/persona_ui.wgsl`)
- **Typography**: `Kanit-BlackItalic.ttf` (display headers/numerals) and `BarlowSemiCondensed-Bold/SemiBold.ttf`.
- **Surfaces (`persona_ui.wgsl`)**: Clean matte dark obsidian chamfered blades — **never** add procedural diagonal hazard stripes, halftone grids, rainbow neon glows, blank white boxes, or web-dashboard nested `BorderColor` rectangles.
- **Playspace-First Broadcast Silhouettes**:
  - Floating center `scorebug_os.png` + `14px`-skewed team wing blades with vertically frame-breaking `512x512` transparent HD busts (`assets/ui/busts_hd/*.png`, loaded in `pixel_art.rs`).
  - Unboxed diagonal `slash_cyan.png` / `slash_crimson.png` stingers for KO & Goal announcements with visual KO kill-feed emblems (`20.0s` KO timer).
  - Visuals over text: avoid multi-sentence card/banner clutter; pace stingers and timers for human reading speed (never single-frame micro-bursts).

## 3. Built-In Engine Editor & Move Lab (`crates/os_client/src/editor/`)
- Open via the HUD `LAB` button or `$env:OS_OPEN_EDITOR_TEST = "1"`.
- **Module Map**:
  - `mod.rs` — Lab arena lifecycle (`reset_lab_positions`, `setup_lab_arena`, `exit_lab_arena`, `fire_lab_move`, `lab_input_system`) & shared editor state
  - `panels.rs` — Main editor UI & browsers (`editor_ui_system`, `draw_moves_browser`, `draw_characters_browser`, `draw_physics_editor`, `run_quick_balance_check`, `draw_move_inspector`, `draw_character_inspector`)
  - `effect_inspector.rs` — Card effect & status editing (`EffectKind`, `effect_kind`, `status_combo`, `draw_effect_fields`)
- Whenever adding a new `CardEffect`, `MoveTag`, or `StatusKind` in `os_core`, wire it into `editor/effect_inspector.rs` and `arena_view/lab_gizmos.rs::draw_lab_blueprint_and_hitboxes` so designers can inspect hitboxes and test-fire projectiles in Lab mode.
- Headless flow test env toggles (`state.rs`): `OS_OPEN_EDITOR_TEST`, `OS_OPEN_CLUB_HUB_TEST`, `OS_AUTOCOMMIT_TEST`, `OS_CEREMONY_TEST`.

## 4. Campaign, Training & Season Loop (`crates/os_core/src/campaign.rs`, `322` lines, `awakenings.rs`)
- Core types: `PersistentStriker`, `ClubRoster`, `TrainingActivity` (worker-placement style training decisions), `SeasonPhase` (Pre-Season -> Main Season -> `PlayoffBracket` knockout).
- Core progression functions: `apply_striker_training`, `apply_team_bonding`, `apply_match_xp_and_growth` (XP and card unlocks across runs).
