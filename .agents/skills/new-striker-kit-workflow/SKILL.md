---
name: new-striker-kit-workflow
description: End-to-end 10-step playbook for implementing a Striker's 3 archetypes and 4 moves per archetype across cards, statuses, physics, AI combos, reference-locked 4x10 animations, styled hitbox VFX, Move Lab editor, JSON sync, and balance/telemetry sweeps.
---

# New Striker Kit Playbook (`omega_strikers_roguelite`)

Use this skill whenever implementing or replacing a Striker's archetype kits (e.g., *"Here are the kits for \<Striker\>..."*). Follow the steps in order and also load `ai-simulation-and-telemetry`, `striker-animations-and-pixel-art`, and `vfx-rendering-and-screenshots` for module-specific details.

## 10-Step Execution Checklist

### Step 1: Spec Audit & Cost Tiers (`crates/os_core/src/strikers/<slug>.rs`, `cards.rs`, `blueprint.rs`)
- Apply exact stamina tiers: Low -> `10.0`, Medium -> `25.0`, High -> `50.0`.
- Reuse `CardEffect::Blueprint(MoveBlueprint)` (`crates/os_core/src/blueprint.rs`) and existing shared mechanics when referenced (`Burn` + `combust_on_hit` / `MoveTag::Combust`, `take_aim: true` / `MoveTag::Sniper`, `StatusKind::Tempo`, `Weight Shift` stances, `PerformancePressure`) so common abilities don't require editing `cards.rs`, `ai.rs`, `arena_view.rs`, or `editor.rs`.
- Allow offensive abilities to target **both** enemy Strikers and `MoveTarget::Core` unless the ability is purely self/ally utility.
- Never invent unrequested mechanics or off-identity teleports/weapons (e.g., Juliette stays a grounded martial fighter; Estelle casts crystal magic with zero firearms).

### Step 2: Archetype Paths & 10-Card Multi-Copy Decks (`crates/os_core/src/strikers/<slug>.rs`)
- Update `ARCHETYPE_NAMES`, `UNLOCK_TIERS`, `path_unlock_tiers`, `CARD_IDS`, `builtin_template`, and `builtin_card_def` inside your Striker's own module (`crates/os_core/src/strikers/<slug>.rs`) — `archetype_cards.rs` and `roster.rs` dispatch there automatically.
- Ensure all 3 archetype paths produce balanced 10-card Slay-the-Spire multi-copy preset decks (`build_ten_card_from_path`) and remove obsolete placeholder paths once complete.

### Step 3: Statuses & Pixel Status Icons (`stats.rs`, `pixel_art.rs`, `bin/bake_pixel_assets/`)
If the kit adds any new `StatusKind`:
1. Add the variant, metadata, `icon_slug()`, and `StatusKind::ALL` entry in `crates/os_core/src/stats.rs` (`pixel_art.rs::status_icons` and `editor/effect_inspector.rs::status_combo` consume `StatusKind::ALL` dynamically — no fixed array lengths or duplicate lists to update!).
2. Generate pixel-art icon(s) with `image-generator` and quantize via `crates/os_client/src/bin/bake_pixel_assets/status_icons.rs` (`32x32` grid -> `96x96` `FilterType::Nearest`, `>= 60` opaque px) into `assets/ui/icons/status_<slug>.png`.

### Step 4: Arena Entities & Stepped Physics (`crates/os_core/src/arena.rs`, `physics/`)
- Implement custom ground zones, creations (prisms, mines, barriers, rings), dashes/leaps, or burst shots (`PendingBurstShot`) only when `MoveBlueprint` cannot express them (`physics/{combat,strikes,projectiles,step}.rs`).
- Preserve core invariants: Core phases through Striker bodies (no player body-blocking), projectile swept-segment collision, Core impulse strictly along the attack's direction vector, Burn disabling passive health regen, and `Combust` resolving remaining Burn tick damage *before* knockback.

### Step 5: Autonomous AI Scoring & Combo Sequencing (`crates/os_core/src/ai/<slug>.rs`)
- `CardEffect::Blueprint(MoveBlueprint)` handles standard reach, windup, targeting, and execution in `crates/os_core/src/ai/{prediction,windup,execution,scoring}.rs` automatically.
- Author ALL per-Striker AI behavior in your character's isolated AI module (`crates/os_core/src/ai/<slug>.rs`), leaving shared `ai/{mod,prediction,steering,windup,execution,scoring}.rs` free of Striker-specific `CardId` branches:
  - `should_hold_for_combo` (combo stamina & burn/tempo window reservation)
  - `score_untargeted`, `score_ally_target`, `score_enemy_only_target`, `score_core_candidate`, `score_enemy_candidate`
  - `default_focus_order`, `is_signature_special`, `execute_custom_effect` (if custom `CardEffect`s exist beyond `MoveBlueprint`)
- Gate finishers (e.g. `Combust`, `Flurry`) on required stacks, hold `take_aim` cards for charge outside emergencies, guard Core hits via `would_blast_core_toward_own_goal`, and respect `FocusOrder` soft nudging (`strategy_target_nudge`). Load `ai-simulation-and-telemetry` if modifying shared steering or intercept math in `ai/`.

### Step 6: Reference-Locked `4x10` Animations & Pixel Props (`striker-animations-and-pixel-art`)
- Generate `Rows 6..9` (`4x4` `#00FF00` sheet) using `image-generator` with **both** `refs/<striker>_ref_clean.png` and pixel crops of `Rows 0..5` as visual inputs.
- Stitch with one uniform median standing-height scale (`StitchStrikerSheetV2` pattern) while keeping `Rows 0..5` untouched pixel-for-pixel.
- Save custom creations/props under `assets/sprites/props/<slug>.png` (auto-loaded into `PixelArtAssets::prop_sprites`) as quantized `64x64 -> 256x256 Nearest` pixel sprites (zero primitive shapes).

### Step 7: Unique `MoveChoreography` & Hitbox-Fitted VFX (`crates/os_client/src/strikers/<slug>.rs`, `vfx.rs`, `arena_view/`)
- Add every new `CardId` to `move_choreography` and `telegraph_style` in `crates/os_client/src/strikers/<slug>.rs` with a unique 4-frame `frames` sequence (`r < 10, c < 4`), `BodyMotion`, `beam_idx`, `telegraph_idx`, and archetype-consistent palette.
- Add styled ~50% opacity floor telegraphs and hitbox-fitted shader VFX (`anime_vfx.wgsl`, `arena_view/{telegraphs,cast_vfx,telegraph_primitives}.rs`) directly on cast hitboxes or lingering zones — zero character-centered pixel bursts and zero floating arena text.

### Step 8: Move Lab & Inspector Wiring (`crates/os_client/src/editor/`, `arena_view/lab_gizmos.rs`)
- `CardEffect::Blueprint` and `StatusKind::ALL` already wire cleanly into `editor/{mod,panels,effect_inspector}.rs` (`Move Lab`) and `arena_view/lab_gizmos.rs` (`draw_lab_blueprint_and_hitboxes` / windups). Only edit `editor/` / `arena_view/` if you added a bespoke `CardEffect` variant.

### Step 9: Runtime JSON Sync (`assets/data/strikers/<slug>.json`)
Stop running `os_client`, then sync your Striker's isolated JSON file from Rust builtins (using `$env:CARGO_TARGET_DIR = "target_<slug>"` if another Striker session is building concurrently):
```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
$env:CARGO_TARGET_DIR = "target_<slug>"
Set-Location "C:\Users\daxan\.gemini\antigravity\scratch\omega_strikers_roguelite"
cargo run -p os_client --bin bake_pixel_assets -- --sync-striker <slug>
```
Run `cargo run -p os_client --bin bake_pixel_assets -- --sync-data-json` as well when finalizing across multiple Strikers.

### Step 10: Full Verification Suite (PowerShell 5.1)
1. Add unit + 3-match live combo simulation tests in `crates/os_core/tests/match_suites/<slug>.rs` (wired via `crates/os_core/tests/match_tests.rs`) verifying every move fires cleanly.
2. Run core & client checks, rebuild both debug and release `os_client`, and inspect `OS_UI_SHOWCASE` + `OS_SCREENSHOT_PATH` screenshots via `read_file`:
```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
Stop-Process -Name os_client -Force -ErrorAction SilentlyContinue
Set-Location "C:\Users\daxan\.gemini\antigravity\scratch\omega_strikers_roguelite"
cargo test -p os_core --test match_tests
cargo test -p os_client --bin os_client
cargo test -p os_core --test sim_telemetry -- --nocapture
cargo test --release -p os_core --test balance_sweep -- --nocapture
cargo build -p os_client; cargo build -p os_client --release
```
