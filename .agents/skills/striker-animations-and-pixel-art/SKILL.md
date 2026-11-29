---
name: striker-animations-and-pixel-art
description: Guides creating 100% reference-accurate Omega Strikers 4x10 pixel-art character animations, unique MoveChoreography sequences, BodyMotion curves, quantized pixel-art props/creations/projectiles/VFX, and status effect icons in omega_strikers_roguelite.
---

# Striker Animations & Pixel Art (`omega_strikers_roguelite`)

Use this skill whenever adding or modifying character animations, Striker sprite sheets, quantized pixel-art props/creations/projectiles/VFX, or status icons.

## 1. 100% *Omega Strikers* Reference-Locked Generation (Never Text-Only)
Previously, generating ability sheets from text prompts alone morphed character outfits, hairstyles, proportions, and magic palettes mid-match (e.g., Estelle swapping to teal vector hair with a sniper rifle; Kai switching to orange flames; Era shrinking into a chibi skirt; X losing his vest).

Always stage and pass **both**:
1. Clean canonical *Omega Strikers* reference: `C:\Users\daxan\.gemini\antigravity\brain\4ed017a3-a7df-453f-b5b3-ef4ccd8096e6\scratch\refs\<striker>_ref_clean.png`
2. Pixel-art reference strips/closeups extracted from `Rows 0..5` of `assets/sprites/<striker>_sheet.png` (`[0,0]`, `[1,0]`, `[2,0]`, `[3,1]` upscaled `4x` `NearestNeighbor` onto `#222636` dark canvas, matching `build_striker_refs.ps1`).

Pass both as visual inputs to the `image-generator` subagent. Keep each Striker's canonical design locked across all 40 frames:
- **Juliette**: dark-brown/crimson high ponytail, white headband, cropped white hoodie, navy shorts, oversized white/crimson gauntlets (martial fighter — punches, kicks, palms, clinch, leap-slam; **no arbitrary teleports**, except boxer counter behind attacker).
- **Estelle**: periwinkle wavy hair, white rose pauldrons, white/magenta cape, dark fitted bodysuit and dark boots, casting cyan crystal magic directly from her hands (**zero firearms / sniper rifles**).
- **Kai**: tall `1:7.5` proportions, shoulder-draped fur-collar coat, maroon pants, **hot-magenta/violet** flames.
- **Dubu**: small golden head atop wide armored vest, orange scarf, oversized mitts, tofu/bamboo steamer/pot/hamster-ball roll.
- **Era**: tall slender witch silhouette, fitted dark corset and boots, twin lavender braids, pink-horned hat (no chibi bell-skirt swap).
- **X**: magenta pompadour, cropped dark vest, white forearm wraps + crimson spiked gloves, dark charcoal pants with crimson trim.

## 2. `4x10` Striker Atlas Layout (`assets/sprites/<striker>_sheet.png`)
Loaded in `crates/os_client/src/pixel_art.rs` as a `4x10` grid of `128x128` cells (`512x1280` total):
- **`Rows 0..5` (`512x768`, 24 core cells — preserve pixel-for-pixel when stitching `Rows 6..9`)**:
  - Row `0`: Idle (4-frame breathing bounce)
  - Row `1`: Run (`run1` / `run2` sprint strides)
  - Row `2`: Dash (dash/roll pose + accent echo)
  - Row `3`: Basic Core Strike (windup -> full attack + crescent slash -> impact star -> recover)
  - Row `4`: Hit / Stagger / CC recoil — gated strictly by `arena_view::has_lost_character_control` (`hitstun_timer > 0.0 || Frozen || Grappled`; false while KO, leaping, dashing, or in unstoppable/uncancellable windup)
  - Row `5`: KO (grounded defeated pose; fades out over `0.55s` during the `20.0s` KO timer)
- **`Rows 6..9` (`512x512`, 16 ability cells `(6..=9, 0..=3)`)**: custom ability poses generated on a `4x4` pure `#00FF00` chroma-green sheet.

## 3. Uniform Body-Scale Slicing & Stitching (`StitchStrikerSheetV2` Pattern)
1. Measure `[0,0]` standing height (`alpha >= 140`) and `targetFootY` (`110..=116`, baseline `114`) on existing `Rows 0..5`.
2. Compute **one single median standing-height scale factor** (`uniformScale`) from standing reference cells on the new `4x4` sheet. **Never** auto-scale each cell independently by its own bounding box (that blows up crouched bodies and shrinks raised-arm poses).
3. Flood-key edge `#00FF00` and interior enclosed chroma green holes, run a 2-pass green edge-spill suppression pass, and snap cell alpha cleanly (`alpha < 88 -> 0`, else `255`).
4. Anchor grounded poses to `targetFootY` with a subtle ground ellipse shadow; vertically center airborne poses (`airborneCells`) with no ground shadow.
5. **No runtime size swells**: never apply `action_pop` `sprite_size` scaling in `arena_view.rs` on ability cast.

## 4. Unique Per-Move Choreography & `BodyMotion` (`vfx.rs`, `strikers/*.rs`, `arena_view/`)
Every Striker move across all 3 archetypes must have a unique entry in `vfx::move_choreography` (`crates/os_client/src/strikers/<slug>.rs` or `vfx.rs`), driven by `StrikerAnimState` in `arena_view/striker_sync.rs::sync_arena_pucks_and_popups`:
- `frames: [(u8, u8); 4]` — unique 4-frame sequence per Striker (`r < 10`, `c < 4`)
- `anim_duration: f32`
- `body_motion: BodyMotion` (`HeavyLunge`, `UppercutRise`, `LowSweep`, `RapidFlurry`, `SpinCyclone`, `AerialDive`, `RecoilShot`, `SniperBrace`, `CapeTwirl`, `GuardBrace`, `BellyCharge`, `ChainWhip`, `RallyCommand`, `HexChannel`, `ShadowGlide`, `GroundSlamFist`, `RoundhouseSweep`, `BoxerCounterGuard`, `PalmStrikeThrust`, `GrappleClinch`)
- `beam_idx: u8` (`12..=15`) and `telegraph_idx: u8` (`8..=11`)

Verify uniqueness and valid atlas bounds/indices with:
```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
Set-Location "C:\Users\daxan\.gemini\antigravity\scratch\omega_strikers_roguelite"
cargo test -p os_client --bin os_client -- --nocapture
```
This runs `every_striker_move_has_unique_valid_choreography` and `every_card_resolves_distinct_styled_telegraph`.

## 5. Quantized Pixel Props, Creations, Projectiles, VFX & Status Icons (`bin/bake_pixel_assets/`)
- **Zero primitive placeholder shapes**: never use flat geometric primitives for creations (e.g., Dubu tofu/soup, Estelle prisms/mines), projectiles, power orbs, or icons. Generate true pixel art via `image-generator`, strip backgrounds (`strip_cell_chroma_green`, `strip_cell_perimeter_white`, `strip_enclosed_paper_white`), and quantize with `quantize_cell_to_grid` (`#141222` dark outline) in `crates/os_client/src/bin/bake_pixel_assets/`:
  - **64×64 -> 256×256 `Nearest`**: `creation_sheet.png`, `orb_sheet.png`, `projectiles_sheet.png`, `vfx_slashes_impacts.png`, `vfx_elements_beams.png`, `vfx_ceremony_telegraphs.png`, `vfx_sheet.png`, plus per-Striker `assets/sprites/props/<slug>.png`.
  - **32×32 -> 96×96 `Nearest`**: `assets/ui/icons/status_<slug>.png` (`>= 60` opaque pixels assertion).
- **Checklist for adding a new `StatusKind`**:
  1. Add variant + metadata + `icon_slug()` + `StatusKind::ALL` entry in `crates/os_core/src/stats.rs` (`pixel_art.rs::status_icons` and `editor/effect_inspector.rs::status_combo` discover all `StatusKind::ALL` variants dynamically).
  2. Bake `status_<slug>.png` via `crates/os_client/src/bin/bake_pixel_assets/status_icons.rs`.
- **Available `bake_pixel_assets` CLI flags**:
  - `--sync-striker <slug>` (regenerates `assets/data/strikers/<slug>.json` only)
  - `cargo run -p os_client --bin bake_pixel_assets -- --sync-data-json` (regenerates all Striker & common JSONs + compatibility mirrors)
  - `--bake-pixel-vfx-and-env`, `--bake-arena-only`, `--bake-anime-ui`, `--prep-refs`
