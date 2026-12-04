use glam::Vec2;
use os_core::ai;
use os_core::cards::CardId;
use os_core::{
    build_archetype_preset_deck, EventTag, MatchConfig, MatchPhase, MatchState, RoleSlot,
    StrikerId, TeamSide, ARENA_HALF_H, ARENA_HALF_W, GOAL_HALF_H,
};

fn baseline_wall_outward_dir(pos: Vec2) -> (Vec2, f32) {
    let d_top = ARENA_HALF_H - pos.y;
    let d_bot = ARENA_HALF_H + pos.y;
    let goal_pen = if pos.y.abs() < GOAL_HALF_H { 90.0 } else { 0.0 };
    let d_right = (ARENA_HALF_W - pos.x) + goal_pen;
    let d_left = (ARENA_HALF_W + pos.x) + goal_pen;

    let mut best = (Vec2::Y, d_top);
    if d_bot < best.1 {
        best = (Vec2::NEG_Y, d_bot);
    }
    if d_right < best.1 {
        best = (Vec2::X, d_right);
    }
    if d_left < best.1 {
        best = (Vec2::NEG_X, d_left);
    }
    best
}

#[test]
fn run_24_match_telemetry_suite() {
    let data_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/data");
    os_core::load_or_init_data_dir(&data_dir).expect("load assets/data");

    let lineups = [
        (
            [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette],
            [StrikerId::Era, StrikerId::Kai, StrikerId::X],
        ),
        (
            [StrikerId::Dubu, StrikerId::Kai, StrikerId::X],
            [StrikerId::Era, StrikerId::Estelle, StrikerId::Juliette],
        ),
        (
            [StrikerId::Era, StrikerId::Kai, StrikerId::Estelle],
            [StrikerId::Dubu, StrikerId::X, StrikerId::Juliette],
        ),
        (
            [StrikerId::Era, StrikerId::Kai, StrikerId::X],
            [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette],
        ),
    ];

    let num_matches = 24_usize;
    let mut completed = 0_usize;
    let mut total_windows = 0_usize;
    let mut total_goals = 0_usize;
    let mut total_kos = 0_usize;
    let mut total_wall_slams = 0_usize;
    let mut total_clutch_evades = 0_usize;
    let mut total_saves = 0_usize;
    let mut total_barriers = 0_usize;

    let mut total_cards_played = 0_usize;
    let mut total_stamina_pct_samples = 0.0_f64;
    let mut stamina_sample_count = 0_usize;
    let mut exhausted_striker_steps = 0_usize;
    let mut total_striker_steps = 0_usize;
    let mut goalie_oob_steps = 0_usize;
    let mut total_goalie_steps = 0_usize;

    let mut align_sum = 0.0_f64;
    let mut align_samples = 0_usize;
    let mut positive_wall_hits = 0_usize;
    let mut negative_wall_hits = 0_usize;
    let mut backward_core_strikes = 0_usize;
    let mut tracked_core_strikes = 0_usize;

    for m_idx in 0..num_matches {
        let (p_ids, o_ids) = lineups[m_idx % lineups.len()];
        let seed = 1000 + (m_idx as u64) * 77;
        let p_decks: [Option<Vec<CardId>>; 3] = [
            Some(build_archetype_preset_deck(p_ids[0], m_idx % 3)),
            Some(build_archetype_preset_deck(p_ids[1], (m_idx + 1) % 3)),
            Some(build_archetype_preset_deck(p_ids[2], (m_idx + 2) % 3)),
        ];
        let mut m = MatchState::new_seeded_with_decks(
            p_ids,
            o_ids,
            &p_decks,
            seed,
            MatchConfig::default(),
        );
        m.auto_player_coach = true;
        m.arena.hitstop_enabled = false;
        for (slot_i, &sid) in o_ids.iter().enumerate() {
            m.replace_striker_deck(
                TeamSide::Opponent,
                RoleSlot::ALL[slot_i],
                &build_archetype_preset_deck(sid, (m_idx + slot_i) % 3),
            );
        }

        let mut prev_kb = [0.0_f32; 6];

        // Sample 1.8s live windows across points until MatchOver (max 115 windows = 207s for two-stage gate + crease defense)
        for _win in 0..115 {
            if matches!(m.phase, MatchPhase::MatchOver { .. }) {
                break;
            }
            if matches!(m.phase, MatchPhase::CoachHuddle) {
                let mut tmp = m.player_coach.clone();
                ai::plan_opponent_huddle(&mut m.arena, &mut tmp, TeamSide::Player);
                m.player_coach = tmp;
                m.commit_huddle_and_kickoff();
            }

            total_windows += 1;
            let ticks = 108;
            for _ in 0..ticks {
                match m.phase {
                    MatchPhase::CoachHuddle | MatchPhase::MatchOver { .. } => break,
                    MatchPhase::GoalCelebration { .. } => {
                        m.step_real_time(3.0);
                        break;
                    }
                    MatchPhase::LivePoint { .. } => {
                        let prev_strikes: u32 = m.arena.strikers.iter().map(|s| s.contribution.core_strikes).sum();
                        m.step_real_time(m.config.fixed_dt);
                        let new_strikes: u32 = m.arena.strikers.iter().map(|s| s.contribution.core_strikes).sum();
                        if new_strikes > prev_strikes {
                            if let Some((strike_team, strike_dir)) = m.arena.core.last_strike_by {
                                tracked_core_strikes += 1;
                                if strike_dir.x * strike_team.forward_x() < -0.02 {
                                    backward_core_strikes += 1;
                                }
                            }
                        }
                        for (i, s) in m.arena.strikers.iter().enumerate() {
                            let cur_kb = s.knockback_vel.length();
                            if !s.is_ko() && cur_kb > prev_kb[i] + 65.0 && cur_kb > 120.0 {
                                let (wdir, wdist) = baseline_wall_outward_dir(s.pos);
                                if wdist < 320.0 {
                                    let dot = s.knockback_vel.normalize().dot(wdir);
                                    align_sum += dot as f64;
                                    align_samples += 1;
                                    if dot >= 0.25 {
                                        positive_wall_hits += 1;
                                    } else if dot <= -0.25 {
                                        negative_wall_hits += 1;
                                    }
                                }
                            }
                            prev_kb[i] = cur_kb;
                        }
                    }
                }
            }

            for s in &m.arena.strikers {
                total_striker_steps += 1;
                if !s.is_ko() {
                    let max_stam = s.derived().max_stamina.max(1.0);
                    total_stamina_pct_samples += (s.stamina / max_stam) as f64;
                    stamina_sample_count += 1;
                    if s.stamina < 18.0 {
                        exhausted_striker_steps += 1;
                    }
                    if s.role == RoleSlot::Goalie {
                        total_goalie_steps += 1;
                        if s.pos.x * s.team.forward_x() > -180.0 {
                            goalie_oob_steps += 1;
                        }
                    }
                }
            }
        }

        if matches!(m.phase, MatchPhase::MatchOver { .. }) {
            completed += 1;
        }
        total_goals += (m.arena.player_score + m.arena.opponent_score) as usize;
        for s in &m.arena.strikers {
            total_kos += s.contribution.knockouts as usize;
            total_saves += s.contribution.saves as usize;
            total_barriers += s.contribution.barriers_broken as usize;
            total_cards_played += s.contribution.cards_played as usize;
        }
        for ev in &m.events {
            if ev.tag == EventTag::Info && ev.message.contains("WALL SLAM") {
                total_wall_slams += 1;
            } else if ev.tag == EventTag::ClutchEvade {
                total_clutch_evades += 1;
            }
        }
    }

    let m_f = num_matches as f64;
    let avg_align = if align_samples > 0 {
        align_sum / align_samples as f64
    } else {
        0.0
    };
    let avg_stam_pct = if stamina_sample_count > 0 {
        (total_stamina_pct_samples / stamina_sample_count as f64) * 100.0
    } else {
        0.0
    };
    let exhaust_pct = if total_striker_steps > 0 {
        (exhausted_striker_steps as f64 / total_striker_steps as f64) * 100.0
    } else {
        0.0
    };
    let goalie_oob_pct = if total_goalie_steps > 0 {
        (goalie_oob_steps as f64 / total_goalie_steps as f64) * 100.0
    } else {
        0.0
    };

    println!("\n=== 24-MATCH REAL-TIME TELEMETRY ===");
    println!("Matches Completed (to 3 goals): {}/{}", completed, num_matches);
    println!("Avg 1.8s Windows / Match:      {:.2}", total_windows as f64 / m_f);
    println!("Avg Goals / Match:             {:.2}", total_goals as f64 / m_f);
    println!("Avg Barriers Broken / Match:   {:.2}", total_barriers as f64 / m_f);
    println!("Avg Saves / Match:             {:.2}", total_saves as f64 / m_f);
    println!("Avg KOs / Match:               {:.2}", total_kos as f64 / m_f);
    println!("Avg Wall Slams / Match:        {:.2}", total_wall_slams as f64 / m_f);
    println!("Avg Evades / Match:            {:.2}", total_clutch_evades as f64 / m_f);
    println!("Auto Cards Cast / 1.8s (both): {:.2}", total_cards_played as f64 / total_windows.max(1) as f64);
    println!("Avg Live Stamina:              {:.1}%", avg_stam_pct);
    println!("Exhausted Striker (<18):       {:.1}%", exhaust_pct);
    println!("Goalie Out-of-Third Rate:      {:.1}%", goalie_oob_pct);
    println!(
        "KO Wall Alignment (mean dot):  {:.3} (n={}, +wall={}, -center={})",
        avg_align, align_samples, positive_wall_hits, negative_wall_hits
    );
    let backward_rate = if tracked_core_strikes > 0 {
        (backward_core_strikes as f64 / tracked_core_strikes as f64) * 100.0
    } else {
        0.0
    };
    println!(
        "Backward Strike Rate:          {:.2}% ({}/{})",
        backward_rate, backward_core_strikes, tracked_core_strikes
    );
    println!("====================================\n");

    assert!(
        backward_rate <= 2.0,
        "Backward Core strikes toward own goal must be <= 2.0% (got {:.2}%)",
        backward_rate
    );
    assert!(
        completed >= 22,
        "at least 22/24 matches must reach 3 goals within 115 windows (got {})",
        completed
    );
    assert!(
        avg_align >= 0.42,
        "KO wall-flanking alignment must average >= 0.42 (got {:.3})",
        avg_align
    );
    assert!(
        exhaust_pct >= 18.0,
        "Stamina economy must create real exhaustion pressure (got {:.1}%)",
        exhaust_pct
    );
    assert!(
        goalie_oob_pct <= 8.0,
        "Goalies must stay anchored in their defensive third (got {:.1}%)",
        goalie_oob_pct
    );
}
