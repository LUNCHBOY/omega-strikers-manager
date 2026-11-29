---
name: vfx-rendering-and-screenshots
description: Guides VFX shaders, z-layering, 1:1 arena alignment, pitch ceremonies, and headless Bevy screenshot verification in omega_strikers_roguelite.
---

# VFX, Arena Alignment & Screenshot Verification (`omega_strikers_roguelite`)

Use this skill when editing `crates/os_client/src/vfx.rs`, `crates/os_client/src/arena_view/`, `assets/shaders/anime_vfx.wgsl`, telegraphs, pitch ceremonies, or capturing verification screenshots. For HUD panels, `persona_ui.wgsl`, `editor/` inspectors, or `campaign.rs`, use `ui-hud-and-editor`.

## Module Landmarks
- `crates/os_client/src/vfx.rs` & `assets/shaders/anime_vfx.wgsl` — custom VFX shader kinds, `TelegraphStyle`, telegraph pool (`TELEGRAPH_POOL_CAP = 192`), hitstop & ceremony timers.
- `crates/os_client/src/arena_view/{mod,world_sync,striker_sync,lab_gizmos,telegraph_primitives,telegraphs,cast_vfx}.rs` — `ahten_pitch.png` alignment, z-layers, Striker sprite rendering, status badges (`MAX_STATUS_SLOTS = 6`), Move Lab hitbox gizmos (`draw_lab_blueprint_and_hitboxes`), telegraph/cast VFX emitters.
- `crates/os_client/src/state.rs` & `main.rs` — `OS_UI_SHOWCASE` scenes, `OS_SCREENSHOT_PATH` capture loop, `resolve_assets_dir`.

## Visual, Shader & Arena Standards
1. **Reference Grounding**: Check *Omega Strikers* captures under `C:\Users\daxan\.gemini\antigravity\brain\4ed017a3-a7df-453f-b5b3-ef4ccd8096e6\scratch\refs\` (`steam_ss1..5.jpg`, `core_crop_ss1..5.png`, `*_ref.png`). Reject off-brand fantasy/RPG/scifi-planet motifs.
2. **Visuals Over Text — Zero Arena Text**: Never display floating arena text popups for ability names, status effects, or goal gates breaking. Communicate everything on the pitch through animations, styled hitbox geometry, hitbox-fitted VFX, under-bar status icons, and prop states.
3. **1:1 Arena Visual-to-Physics Alignment (`arena_view.rs`)**:
   - `ahten_pitch.png` (`576x324` pixel grid -> `2304x1296` `Nearest`) with `STADIUM_PAD = 1.20` in `update_pitch_viewport` aligns 1:1 with the simulation court (`[-800..+800] x [-450..+450]`), angled corner bumpers, amber KO force-rails, and goal pockets. Never desync visual walls from physics bounds.
4. **Linear Color Correctness**: Pass linear RGB colors into `anime_vfx.wgsl` without double-gamma adjustments like `pow(rgb, 0.65)`.
5. **Z-Layering Order**:
   - Warmup quad: `z = -10.0`
   - `PitchBackdrop`: `z = -5.0`
   - Lingering zones: `z = 2.82..2.90`
   - Cast VFX: `z = 3.60..3.68`
6. **Hitbox-Fitted Cast VFX & Clean Telegraphs**:
   - Do **not** trigger character-centered pixel bursts on ability cast — layer hitbox-fitting geometry VFX (`anime_vfx.wgsl` kinds `32..=38`, `40..=46`, `47`, `48..=51`) directly onto hitboxes at cast time (or linger in zones).
   - Keep telegraphs subtle (~50% opacity) and keep Shot Caller Kai `CommandAura` (`style_id == 5`) clean without noisy extra lines.
7. **Human-Paced Pitch Ceremonies**:
   - Scale hitstop dynamically by impact: brief on standard hits, pronounced on KOs and Goal Scores (never single-frame micro-bursts or uniformly huge pauses on light hits).
   - Goal Barrier breaks play VFX directly on the barrier/lock, then **Goal Gates slide open smoothly** (never vanish instantly).
   - On Goal Score, the **Core explodes** with goal-mouth VFX rather than hanging frozen on screen.

## Headless Screenshot Verification (PowerShell 5.1)
`crates/os_client/src/state.rs` supports env-driven showcase & PNG capture:
- `OS_UI_SHOWCASE` triggers at `rendered_frames >= 4 && elapsed > 0.25`:
  `"huddle"`, `"club_training"`, `"club_deck"`, `"club_matchup"`, `"draft"`, `"scoreboard"`, `"ko_banner"`, `"action_vfx"`, `"shotcaller_vfx"`.
- `OS_SCREENSHOT_PATH` writes the PNG and exits cleanly after `rendered_frames >= 30 && time.elapsed_secs() > 1.50`.

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
Stop-Process -Name os_client -Force -ErrorAction SilentlyContinue
Set-Location "C:\Users\daxan\.gemini\antigravity\scratch\omega_strikers_roguelite"
cargo build -p os_client; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$env:OS_UI_SHOWCASE = "action_vfx"
$env:OS_SCREENSHOT_PATH = "<artifact-dir>\scratch\verify_action_vfx.png"
.\target\debug\os_client.exe
Remove-Item Env:OS_UI_SHOWCASE, Env:OS_SCREENSHOT_PATH -ErrorAction SilentlyContinue
```

Inspect every saved screenshot directly with `read_file`, then rebuild release once verified:
```powershell
cargo build -p os_client --release
```
