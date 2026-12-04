---
name: combat-cards-and-balance
description: Guides changes to combat physics, projectiles, stamina economy, Wit card draw, stats, AI archetypes, new Striker kits, and JSON-backed card or striker stats in omega_strikers_roguelite.
---

# Combat, Cards & Balance (`omega_strikers_roguelite`)

Use this skill when editing `crates/os_core/`, `assets/data/*.json`, AI decision-making, or adding Striker ability kits. Search with `rg -n` and read targeted 80–150 line ranges first (`ai/`, `physics/`, `cards.rs`).

## Module Landmarks (`crates/os_core/src/`)
- `blueprint.rs`, `strikers/{mod,juliette,dubu,kai,estelle,era,x}.rs` — `MoveBlueprint` composable mechanics and per-Striker vertical card/status/choreography/test registrations.
- `cards.rs` & `archetype_cards.rs` — `CardId`, `CardEffect`, `MoveTag`, `10` / `20` / `30` stamina tiers, Striker archetype paths & unlock tiers.
- `stats.rs` & `roster.rs` — 5 base stats (`Resilience`, `Power`, `Endurance`, `Speed`, `Wit`), `FocusOrder`, `StatusKind`, `DerivedStats`, canonical rosters (`Dubu`, `Estelle`, `Juliette` vs `Era`, `Kai`, `X`), 10-card starter/archetype decks.
- `physics/{mod,combat,strikes,projectiles,step}.rs`, `arena.rs`, `match_sim.rs` — fixed-step simulation, Core phasing, projectile swept-segment collision, barriers/creations, KO & goal timers.
- `ai/{mod,prediction,steering,windup,execution,scoring,juliette,dubu,kai,estelle,era,x}.rs` — Striker decision logic, multi-step Wit prediction/passing/combos, projectile ballistic intercept (`1.0x`), Focus Order nudging, and per-Striker AI modules.
- `data_db.rs` — `load_or_init_data_dir(dir)` runtime loader/sync for `assets/data/`.

## Data Sync Checklist (Critical)
`os_core::data_db::load_or_init_data_dir` reads `assets/data/cards.json`, `assets/data/strikers.json`, and `assets/data/physics.json` at startup and **only** auto-syncs checked physics fields (`stamina_base_pool`, `stamina_per_endurance`, `stamina_regen_base`, `stamina_regen_per_endurance`, `goalie_strike_cooldown_mult`).
- Whenever you modify Rust card definitions or striker presets, either edit `assets/data/*.json` to match or regenerate `cards.json` & `strikers.json` from Rust builtins with:
  `cargo run -p os_client --bin bake_pixel_assets -- --sync-data-json`

## Core Game Design & Settled Combat Invariants
1. **Real-Time Striker Decks & Between-Point Coach Huddle**:
   - Strikers select and cast moves autonomously in real time from Slay-the-Spire-style multi-copy personal decks (10-card starter/archetype decks, up to 4 copies per move, 14-card max in Deck Builder).
   - Between points (Huddle), the manager plays 1 Coach tactic card (`hand_limit = 3`) and sets a team `FocusOrder`. Focus Orders **nudge** AI target scoring rather than hard-locking targets.
2. **Five Core Stats (`stats.rs`)**:
   - `Resilience`: max stagger/health and out-of-burn passive health regen (**Burn disables passive health regen**).
   - `Power`: ability damage, knockback force, and Core strike speed.
   - `Endurance`: stamina pool above the level-0 floor and continuous stamina regen rate.
   - `Speed`: movement speed and movement-ability distance coverage.
   - `Wit`: constant card draw rate plus AI multi-step prediction, passes, and ability combos.
3. **Stamina Tiers, Floor & Zero Regen Delay**:
   - Card stamina costs must be strictly `10` (Low), `20` (Medium), or `30` (High).
   - Level-0 baseline (`0` Endurance) stamina pool floor is `50.0`, scaled above `50.0` by `Endurance` (so a level-0 Striker can cast high-cost cards with reserve margin).
   - Stamina regenerates continuously every tick — **never** add a post-cast regeneration delay.
4. **Card Draw & Hand Limit**:
   - Draw rate is a constant `Wit`-driven cadence (~`1 card / 5s` baseline via `DerivedStats::card_draw_interval`) independent of hand size.
   - Striker personal decks use `hand_limit = 0` (no hand cap, no empty-hand refill or stall loop). Only Manager Huddle keeps `hand_limit = 3`.
5. **Targeting, Core Phasing, Projectiles & KOs**:
   - Offensive abilities must be able to target **both** enemy Strikers and `MoveTarget::Core` (unless pure self/ally utility).
   - Attacks **always** propel the Core along the attack's direction vector (never hardcode Core hits to auto-aim at the opponent goal).
   - The Core phases cleanly through Striker bodies (no body-blocking or corner pinning). Only Strikes, Abilities, Creations, Barriers, and Arena Walls collide with the Core.
   - Projectiles aim with `1.0x` ballistic intercept and resolve via swept segment collision.
   - KOs last **`20.0` seconds** (`ko_respawn_time`). AI looks to drive staggered opponents into arena walls/KO rails; Goalies defend their goal locks and Goal Mouth while staying in their defending third (`Out-of-Third Rate ~0%`) and minimizing backward passes (`Backward Strike Rate < 2%`).

## Shared Archetype Mechanics & 6-Striker Kit Map
- **`Burn` + `Combust`**: Burn drains health over time and suppresses passive regen; `combust_on_hit: true` / `MoveTag::Combust` consumes all Burn stacks to deal remaining tick damage instantly *before* knockback.
- **`Sniper` / `Take Aim`**: `take_aim: true` / `MoveTag::Sniper` starts at `0` charge on draw/discard, builds `0..=100` in hand synced to `StatusKind::TakeAim`, scaling damage/knockback/Core speed up to `Empowered` at `100`. AI holds Sniper cards to charge outside emergencies.
- **`Tempo`**: `StatusKind::Tempo` decays over time and loses `1` stack when hit; Tempo moves self-tutor a copy via `draw_specific_card_lcg` when `Tempo >= threshold`.
- **`Weight Shift`**: toggles `OffenseStance` / `DefenseStance` (higher knockback dealt & taken vs lower knockback dealt & taken) + `Resonance` delayed AoE + `Grappled`.
- **`Performance Pressure`**: `+16%` all 5 stats per stack (`1..=2`, or `3` with `KingsPlan`); hitting `3` stacks unprotected triggers `Breakdown` panic sprint to `SAFE_CORNERS` (`(±705, ±365)`).
- **Roster Kit Roadmap**:
  - `Juliette` (*Complete*): `Fire Fist`, `Tempo Brawler`, `Judoist`
  - `Kai` (*Complete*): `Burn` (`Fire Barrage` = 3 sequential center-aim bolts), `Sniper` (`Salvo` = twin bolts from outer capsule edges), `Shot Caller` (no `Berserker`)
  - `Estelle` (*Planned*): `Sniper`, `Freeze`, `Core Master`
  - `Dubu` (*Planned*): `Master Chef`, `Iron Wall`, `Rolly`
  - `Era` (*Planned*): `Buffer`, `Swarm Master`, `Dark Magicks`
  - `X` (*Planned*): `Berserker`, `Slayer`, `Nemesis`

## New Kit Checklist & Verification (PowerShell 5.1)
When adding a new Striker kit: prefer `MoveBlueprint` + `crates/os_core/src/strikers/<slug>.rs`, `crates/os_core/src/ai/<slug>.rs`, `crates/os_core/tests/match_suites/<slug>.rs`, and `crates/os_client/src/strikers/<slug>.rs`, plus any new `StatusKind` (`stats.rs`) / custom mechanics (`arena.rs`, `physics/`), Move Lab custom wiring (`editor/`, `arena_view/lab_gizmos.rs`), props (`assets/sprites/props/<slug>.png` via `bin/bake_pixel_assets/`), and `--sync-striker <slug>` (`--sync-data-json` on merge); load `striker-animations-and-pixel-art` and `vfx-rendering-and-screenshots`.

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
Set-Location "C:\Users\daxan\.gemini\antigravity\scratch\omega_strikers_roguelite"
cargo test -p os_core --test match_tests
cargo test -p os_core --test sim_telemetry -- --nocapture
cargo test --release -p os_core --test balance_sweep -- --nocapture
```
Verify every archetype build executes live combos reliably and stays balanced without degenerate winrate outliers.
