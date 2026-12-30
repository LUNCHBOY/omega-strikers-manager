# Project Rules — Omega Strikers: Club Manager

## Director review
Follow [docs/DIRECTOR.md](docs/DIRECTOR.md) for the current visual brief and release gates. It supersedes the legacy menu treatment below. Sprite production is assigned externally. Keep it outside this workstream.

## Core Workflow Standards
- **Apply requests literally**: Never invent unrequested mechanics (e.g., cast regen delays, artificial hand limits, extra telegraph lines/chrome, or generic teleports on grounded martial fighters). Present concise tradeoffs when tuning options are requested.
- **Targeted reads only**: Large files (`arena.rs`, `cards.rs`, `vfx.rs`, etc.) span ~1,000–1,750 lines; monolithic subsystems are split into focused module directories (`ai/`, `physics/`, `match_suites/`, `arena_view/`, `hud/`, `editor/`, `bin/bake_pixel_assets/`). Search with `rg -n` first and read 80–150 line ranges around symbols.
- **Synced JSON overrides & parallel Striker isolation**:
  - `os_core::data_db::load_or_init_data_dir` reads/syncs `assets/data/strikers/<slug>.json`, `assets/data/common_cards.json`, and compatibility mirrors `strikers.json` / `cards.json`.
  - Author Striker kits cleanly in per-Striker vertical files (`crates/os_core/src/strikers/<slug>.rs`, `crates/os_core/src/ai/<slug>.rs`, `crates/os_core/tests/match_suites/<slug>.rs`, `crates/os_client/src/strikers/<slug>.rs`, `assets/data/strikers/<slug>.json`) and prefer composable `CardEffect::Blueprint(MoveBlueprint)` (`crates/os_core/src/blueprint.rs`) + dynamic `StatusKind::ALL` / `assets/sprites/props/<slug>.png` so concurrent Striker sessions do not collide on `cards.rs`, `archetype_cards.rs`, `roster.rs`, `ai/`, `physics/`, `vfx.rs`, `pixel_art.rs`, `arena_view/`, or `editor/`.
  - When running parallel builds across Striker sessions, set a Striker-scoped target dir (`$env:CARGO_TARGET_DIR = "target_<slug>"`) and sync only your Striker JSON (`cargo run -p os_client --bin bake_pixel_assets -- --sync-striker <slug>`); run `--sync-data-json` when merging.
- **Workspace skills**:
  - `.agents/skills/new-striker-kit-workflow/SKILL.md` — 10-step end-to-end playbook when adding a Striker's 3-archetype kit
  - `.agents/skills/combat-cards-and-balance/SKILL.md` — combat, stats, cards, physics, JSON sync, Striker mechanics
  - `.agents/skills/ai-simulation-and-telemetry/SKILL.md` — `ai.rs` section map, intercept/Goalie/Wit rules, `sim_telemetry` & `balance_sweep`
  - `.agents/skills/striker-animations-and-pixel-art/SKILL.md` — reference-locked `4x10` animations, `MoveChoreography`, quantized pixel-art assets, status icons
  - `.agents/skills/vfx-rendering-and-screenshots/SKILL.md` — VFX shaders, arena alignment, pitch ceremonies, headless screenshots
  - `.agents/skills/ui-hud-and-editor/SKILL.md` — `hud.rs` broadcast UI, `persona_ui.wgsl`, `editor.rs` Move Lab, `campaign.rs` progression

## Crate & File Map
- **`crates/os_core/src/`**: `blueprint.rs`, `strikers/{mod,juliette,dubu,kai,estelle,era,x}.rs`, `ai/{mod,prediction,steering,windup,execution,scoring,juliette,dubu,kai,estelle,era,x}.rs`, `physics/{mod,combat,strikes,projectiles,step}.rs`, `cards.rs`, `archetype_cards.rs`, `stats.rs`, `roster.rs`, `awakenings.rs`, `arena.rs`, `match_sim.rs`, `campaign.rs`, `data_db.rs`, `lib.rs`
- **`crates/os_core/tests/`**: `match_tests.rs`, `match_suites/{core_sim,core_ai_goalie,juliette,dubu,kai,estelle,era,x}.rs`, `sim_telemetry.rs`, `balance_sweep.rs`
- **`crates/os_client/src/`**: `main.rs`, `state.rs`, `interactions.rs`, `arena_view/{mod,world_sync,striker_sync,lab_gizmos,telegraph_primitives,telegraphs,cast_vfx}.rs`, `vfx.rs`, `strikers/{mod,juliette,dubu,kai,estelle,era,x}.rs`, `hud/{mod,layout,match_hud,club_hub,modals}.rs`, `editor/{mod,panels,effect_inspector}.rs`, `pixel_art.rs`, `theme.rs`, `ui_style.rs`, `bin/bake_pixel_assets/{main,quantize,strikers_and_ui,status_icons,arena_and_props}.rs`
- **`assets/`**: `arena/ahten_pitch.png`, `data/{cards,common_cards,physics,strikers}.json`, `data/strikers/<slug>.json`, `shaders/{anime_vfx,persona_ui}.wgsl`, `sprites/*.png`, `sprites/props/*.png`, `ui/{busts_hd,plates,icons}/*.png`, `fonts/`

## Visual Reference & Canonical Rosters
1. **Primary Visual Reference — Omega Strikers**:
   - Ground all arena props, UI styling, Core states, Goal Gates/Locks, Goal Mouth forcefields, Power Orbs, Striker creations, projectiles, and VFX in *Omega Strikers* and `C:\Users\daxan\.gemini\antigravity\brain\4ed017a3-a7df-453f-b5b3-ef4ccd8096e6\scratch\refs\steam_ss1..5.jpg`, `core_crop_ss1..5.png`, and `*_ref.png`.
   - Zero off-brand fantasy/RPG/scifi motifs and zero primitive placeholder shapes for creations, props, projectiles, or icons.
2. **Canonical Team Rosters (`[RoleSlot::Goalie, RoleSlot::Midfield, RoleSlot::Striker]`)**:
   - **Team SSR (Player Default)**: `Dubu` (Goalie), `Estelle` (Midfield), `Juliette` (Forward / `RoleSlot::Striker`).
   - **Rival Squad (Opponent Default)**: `Era` (Goalie), `Kai` (Midfield), `X` (Forward / `RoleSlot::Striker`).

## Settled Design, Combat, Animation & UI Invariants
- **Real-Time Autonomous Play & Huddle**: Strikers play Slay-the-Spire multi-copy decks autonomously in real time; between points (Huddle), the manager plays 1 Coach card (`hand_limit = 3`) and sets a `FocusOrder` (soft AI nudge). Offensive abilities target both enemies and the Core; attacks always propel the Core along the attack's direction vector.
- **Stats & Economy**: `Resilience` (max stagger & passive regen; Burn disables passive regen), `Power` (hit force & Core speed), `Endurance` (stamina above `50.0` level-0 floor + continuous tick regen with zero cast delay), `Speed` (move speed & dash range), `Wit` (constant ~`1 card / 5s` card draw rate + AI prediction/combos). Card costs are strictly `10` (Low) / `20` (Medium) / `30` (High). Striker personal decks have `hand_limit = 0`.
- **Core, Projectiles & KOs**: Core phases through character bodies (no player body-blocking). Projectiles use `1.0x` ballistic intercept + swept segment collision. KOs last `20.0s`. Kai's 3 paths are `Burn`, `Sniper`, `Shot Caller` (no `Berserker`); `Fire Barrage` = 3 sequential center-aim bolts; `Salvo` = twin outer-capsule bolts.
- **Animations & Reference Locks**: Generate ability sheets (`Rows 6..9`) using **both** `<striker>_ref_clean.png` and `Rows 0..5` pixel crops as visual input (Estelle casts crystal magic with zero firearms; Juliette is a grounded martial fighter; Kai uses hot-magenta/violet flames; Era keeps tall witch silhouette). Stitch with one uniform standing-height scale (`StitchStrikerSheetV2`) and unique `vfx::move_choreography` keyframes per move. Hit-react row (`Row 4`) plays only when `hitstun_timer > 0.0 || Frozen || Grappled`.
- **VFX, Arena, UI & Editor**: Visuals over text (zero floating arena text popups). Layer hitbox-fitted shader VFX (`anime_vfx.wgsl`) without character-centered pixel bursts, keep telegraphs ~50% opacity, keep Shot Caller `CommandAura` (`style_id == 5`) clean, and keep `ahten_pitch.png` (`STADIUM_PAD = 1.20`) 1:1 with physics bounds. Scale hitstop dynamically by impact; slide Goal Gates open after barrier breaks; explode the Core on Goal Scores; keep matte dark broadcast UI free of hazard stripes/nested borders (`TAB` Stat Sheet, `LAB` Move Editor).

## Windows PowerShell 5.1 Build & Test Commands
- Prepend `$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"`; never use `&&` (check `; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }`).
- Stop running client before building/testing: `Stop-Process -Name os_client -Force -ErrorAction SilentlyContinue`.
- Verification commands (rebuild **both** debug and release `os_client.exe`):
  - `cargo test -p os_core --test match_tests`
  - `cargo test -p os_core --test sim_telemetry -- --nocapture`
  - `cargo test --release -p os_core --test balance_sweep -- --nocapture`
  - `cargo test -p os_client --bin os_client`
  - `cargo build -p os_client; cargo build -p os_client --release`
