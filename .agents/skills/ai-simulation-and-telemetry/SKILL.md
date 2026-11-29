---
name: ai-simulation-and-telemetry
description: Maps the 5,300-line crates/os_core/src/ai.rs decision engine, projectile intercept math, Goalie crease/barrier defense, Wit combo coordination, and pass/fail thresholds for sim_telemetry and balance_sweep.
---

# AI Decision Engine & Telemetry (`omega_strikers_roguelite`)

Use this skill before editing `crates/os_core/src/ai.rs` (`5,322` lines) or diagnosing winrate imbalances, missed projectiles, backward passes, or Goalie positioning bugs. Jump directly to the line ranges below instead of reading the whole file.

## Section Map (`crates/os_core/src/ai.rs`)
- **`L19–L380` — Trajectory Prediction & Ballistic Intercepts**:
  - `predict_core_pos` (`L19`), `predict_core_pos_bouncing` (`L36`), `predict_core_trajectory` (`L60`)
  - `predict_striker_pos` (`L179`), `predict_ability_aim_pos` (`L211` — `1.0x` ballistic intercept lead)
  - `solve_arena_core_intercept` (`L292`), `card_has_movement_effect` (`L321`), `goalie_movement_intercept` (`L335`)
- **`L401–L525` — Cast Reach, Target Resolution & Wall KOs**:
  - `is_target_in_cast_reach` (`L401`), `resolve_move_target` (`L469`), `nearest_ko_wall_dir` (`L508`)
- **`L529–L1355` — Steering, Role Positioning, Passing & Core Shots**:
  - `compute_striker_ai` (`L529`), `default_role_target` (`L697`), `wrap_behind_core_pocket` (`L965`)
  - `ray_segment_clear_of_enemies` (`L993`), `evaluate_tactical_pass_dir` (`L1022`), `choose_best_core_shot_dir` (`L1124`)
- **`L1359–L1940` — Autonomous Deck Tick, Focus Orders & Teammate Combos**:
  - `tick_autonomous_striker_deck` (`L1359`), `strategy_target_nudge` (`L1661`), `score_teammate_combo_synergy` (`L1775`)
  - `is_signature_special` (`L1875`), `card_windup_tier_and_secs` (`L1905`)
- **`L1942–L3980` — Armed Windup Execution & Card Effects**:
  - `try_trigger_armed_cards` (`L1942`), `flush_remaining_armed_cards` (`L2315`)
  - `execute_striker_card_in_lab` (`L2400`), `take_aim_multipliers` (`L2434`), `execute_striker_card_inner` (`L2444`)
- **`L3982–L5322` — Coach Huddle AI, Own-Goal Guards & Candidate Scoring**:
  - `plan_opponent_huddle` (`L3982`), `would_blast_core_toward_own_goal` (`L4040`)
  - `ally_pressure_context` (`L4183`), `shot_caller_shout_adjustment` (`L4215`), `has_aligned_fire_wall` (`L4239`)
  - `choose_best_card_target_for_striker_with_charge` (`L4272`), `score_enemy_candidate_for_striker` (`L4282`), `choose_target_and_score_inner` (`L4704`)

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
