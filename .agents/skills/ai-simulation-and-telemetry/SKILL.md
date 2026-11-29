---
name: ai-simulation-and-telemetry
description: Maps the modular crates/os_core/src/ai/{mod,juliette,dubu,kai,estelle,era,x}.rs decision engine, projectile intercept math, Goalie crease/barrier defense, per-Striker combo pacing, and pass/fail thresholds for sim_telemetry and balance_sweep.
---

# AI Decision Engine & Telemetry (`omega_strikers_roguelite`)

`crates/os_core/src/ai/` is split into a modular shared tactical engine (`mod.rs`, `prediction.rs`, `steering.rs`, `windup.rs`, `execution.rs`, `scoring.rs`) and 6 isolated per-Striker AI modules (`juliette.rs`, `dubu.rs`, `kai.rs`, `estelle.rs`, `era.rs`, `x.rs`). Edit character-specific combo pacing, stamina reservation, target scoring, focus orders, signature ultimates, and custom `CardEffect` execution directly in `crates/os_core/src/ai/<slug>.rs`. Jump directly to the module and symbol below instead of reading across every file.

## Module & Section Map (`crates/os_core/src/ai/`)
- **Per-Striker AI Modules (`ai/{juliette,dubu,kai,estelle,era,x}.rs`)**:
  - Combo stamina & window reservation (`should_hold_for_combo`)
  - `score_untargeted`, `score_ally_target`, `score_enemy_only_target`, `score_core_candidate`, `score_enemy_candidate`
  - `default_focus_order`, `is_signature_special`, `prefers_ko_flank`, `on_windup_started`, `execute_custom_effect`
- **Shared Engine (`crates/os_core/src/ai/{mod,prediction,steering,windup,execution,scoring}.rs`)**:
  - `mod.rs`: Shared types, `predict_core_pos`, Focus Order defaults & per-Striker dispatch helpers
  - `prediction.rs`: Trajectory Prediction & Ballistic Intercepts (`predict_core_pos_bouncing`, `predict_core_trajectory`, `predict_striker_pos`, `predict_ability_aim_pos` (`1.0x` lead), `solve_arena_core_intercept`, `card_has_movement_effect`, `goalie_movement_intercept`, `is_target_in_cast_reach`, `resolve_move_target`, `nearest_ko_wall_dir`)
  - `steering.rs`: Steering, Role Positioning, Passing & Core Shots (`compute_striker_ai`, `default_role_target`, `wrap_behind_core_pocket`, `ray_segment_clear_of_enemies`, `evaluate_tactical_pass_dir`, `choose_best_core_shot_dir`)
  - `windup.rs`: Autonomous Deck Tick, Focus Orders & Teammate Combos (`tick_autonomous_striker_deck`, `strategy_target_nudge`, `score_teammate_combo_synergy`, `is_signature_special`, `card_windup_tier_and_secs`)
  - `execution.rs`: Armed Windup Execution & Generic Card Effects (`try_trigger_armed_cards`, `flush_remaining_armed_cards`, `execute_striker_card_in_lab`, `take_aim_multipliers`, `execute_striker_card_inner`)
  - `scoring.rs`: Coach Huddle AI, Own-Goal Guards & Candidate Scoring (`plan_opponent_huddle`, `would_blast_core_toward_own_goal`, `choose_best_card_target_for_striker_with_charge`, `score_enemy_candidate_for_striker`, `choose_target_and_score_inner`)

## AI Behavioral Invariants & Common Pitfalls
1. **Combo Sequencing**: Never score stack-consuming finishers (`Combust`, `Flurry`) high on `0`-stack targets, and avoid long dash moves overshooting targets out of melee follow-up range.
2. **Hold-to-Charge (`Take Aim`)**: Keep `take_aim` Sniper cards in hand to build charge (`>= 58` standard cast threshold, holding toward `100` `Empowered` when safe) unless an emergency defensive save demands an immediate cast.
3. **Universal Targeting & Soft `FocusOrder` Nudges**: Score **both** `MoveTarget::Core` and enemy Strikers; apply `strategy_target_nudge` as a scoring multiplier rather than a hard target lock.
4. **Own-Goal Safety & Ballistic Lead**: Guard Core-hitting actions with `would_blast_core_toward_own_goal` and aim projectiles using `predict_ability_aim_pos` (`1.0x` ballistic lead) rather than stale current positions.
5. **Goalie Crease & Lock Discipline**: Keep Goalies anchored in their defensive third (`pos.x * team.forward_x() <= -180.0`), actively defend Goal Locks/Barriers as well as the open Goal Mouth, and route movement abilities via `goalie_movement_intercept` so Goalies intercept rather than dive past incoming shots.
6. **High-`Wit` Lookahead & Wall KOs**: Scale multi-step pass evaluation (`evaluate_tactical_pass_dir`) and teammate combo setup (`score_teammate_combo_synergy`) with `Wit`, and steer brawler flanks along `nearest_ko_wall_dir`.

## Telemetry & Balance Sweep Suites (`crates/os_core/tests/`)
- **`sim_telemetry.rs` (`run_24_match_telemetry_suite`) Hard Assertions**:
  - `backward_rate <= 2.0%` (Core strikes aimed toward own goal)
  - `completed >= 22/24` matches reaching 3 goals within 115 windows
  - `avg_align >= 0.42` (KO wall-flanking alignment mean dot product)
  - `exhaust_pct >= 18.0%` (real stamina pressure `< 18.0`)
  - `goalie_oob_pct <= 8.0%` (Goalies staying inside defensive third)
- **`balance_sweep.rs` (`run_108_match_balance_sweep`) Hard Assertions**:
  - All 6 Strikers overall winrates within `32.0%..=68.0%`
  - `saves_per_match >= 2.0`
  - Prints per-archetype Win%, Goals, KOs, Saves, and Damage/Match across all 18 Striker builds (`juliette_burn_wr` in `33.0%..=67.0%`).

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
Set-Location "C:\Users\daxan\.gemini\antigravity\scratch\omega_strikers_roguelite"
cargo test -p os_core --test sim_telemetry -- --nocapture
cargo test --release -p os_core --test balance_sweep -- --nocapture
```
