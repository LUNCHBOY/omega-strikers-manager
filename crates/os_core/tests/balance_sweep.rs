use os_core::ai;
use os_core::{
    all_strikers, build_archetype_preset_deck, striker_archetype_names, striker_template,
    MatchConfig, MatchPhase, MatchState, RoleSlot, StrikerId, TeamSide,
};

#[derive(Default, Clone)]
struct StatAccum {
    matches: usize,
    wins: usize,
    goals: usize,
    kos: usize,
    saves: usize,
    damage: f64,
}

fn assign_roles(ids: [StrikerId; 3]) -> [StrikerId; 3] {
    // Explicit Goalie, Midfield, Striker order passed in trios keeps tanks/utilities in Goalie instead of putting glass cannons in net
    ids
}

#[test]
fn run_108_match_balance_sweep() {
    // 6 balanced matchups in [Goalie, Midfield, Striker] order rotating all forwards/midfielders against both Goalies
    let matchups: [([StrikerId; 3], [StrikerId; 3]); 6] = [
        ([StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette], [StrikerId::Era, StrikerId::Kai, StrikerId::X]),
        ([StrikerId::Dubu, StrikerId::Kai, StrikerId::Estelle], [StrikerId::Era, StrikerId::X, StrikerId::Juliette]),
        ([StrikerId::Dubu, StrikerId::Kai, StrikerId::X], [StrikerId::Era, StrikerId::Estelle, StrikerId::Juliette]),
        ([StrikerId::Dubu, StrikerId::Estelle, StrikerId::X], [StrikerId::Era, StrikerId::Kai, StrikerId::Juliette]),
        ([StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette], [StrikerId::Era, StrikerId::Kai, StrikerId::X]),
        ([StrikerId::Dubu, StrikerId::Kai, StrikerId::Juliette], [StrikerId::Era, StrikerId::Estelle, StrikerId::X]),
    ];

    let mut striker_stats = vec![StatAccum::default(); 6];
    let mut arch_stats = vec![vec![StatAccum::default(); 3]; 6];
    let mut total_matches = 0_usize;
    let mut total_saves = 0_usize;
    let mut total_kos = 0_usize;

    for (t_idx, &(p_raw, o_raw)) in matchups.iter().enumerate() {
        let p_ids = assign_roles(p_raw);
        let o_ids = assign_roles(o_raw);
        for arch_shift in 0..3 {
            for seed_rep in 0..6 {
                total_matches += 1;
                let seed = 5000 + (t_idx as u64) * 100 + (arch_shift as u64) * 17 + seed_rep as u64;
                let p_arches = [
                    arch_shift % 3,
                    (arch_shift + 1) % 3,
                    (arch_shift + 2) % 3,
                ];
                let o_arches = [
                    (arch_shift + 1) % 3,
                    (arch_shift + 2) % 3,
                    arch_shift % 3,
                ];
                let p_decks: [Option<Vec<_>>; 3] = [
                    Some(build_archetype_preset_deck(p_ids[0], p_arches[0])),
                    Some(build_archetype_preset_deck(p_ids[1], p_arches[1])),
                    Some(build_archetype_preset_deck(p_ids[2], p_arches[2])),
                ];
                let mut m = MatchState::new_seeded_with_decks(
                    p_ids,
                    o_ids,
                    &p_decks,
                    seed,
                    MatchConfig::default(),
                );
                for i in 0..3 {
                    m.replace_striker_deck(
                        TeamSide::Opponent,
                        RoleSlot::ALL[i],
                        &build_archetype_preset_deck(o_ids[i], o_arches[i]),
                    );
                }

                for _ in 0..10 {
                    if matches!(m.phase, MatchPhase::MatchOver { .. }) {
                        break;
                    }
                    if matches!(m.phase, MatchPhase::CoachHuddle) {
                        let mut tmp = m.player_coach.clone();
                        ai::plan_opponent_huddle(&mut m.arena, &mut tmp, TeamSide::Player);
                        m.player_coach = tmp;
                        m.commit_huddle_and_kickoff();
                    }
                    m.simulate_point_headless();
                }

                let winner = match m.phase {
                    MatchPhase::MatchOver { winner } => Some(winner),
                    _ => {
                        if m.arena.player_score > m.arena.opponent_score {
                            Some(TeamSide::Player)
                        } else if m.arena.opponent_score > m.arena.player_score {
                            Some(TeamSide::Opponent)
                        } else {
                            None
                        }
                    }
                };

                let all = all_strikers();
                let record_side = |s_idx: usize,
                                   arch_i: usize,
                                   won: bool,
                                   ent: &os_core::StrikerEntity,
                                   s_stats: &mut Vec<StatAccum>,
                                   a_stats: &mut Vec<Vec<StatAccum>>| {
                    let st = &mut s_stats[s_idx];
                    st.matches += 1;
                    if won {
                        st.wins += 1;
                    }
                    st.goals += ent.contribution.goals as usize;
                    st.kos += ent.contribution.knockouts as usize;
                    st.saves += ent.contribution.saves as usize;
                    st.damage += ent.contribution.damage_dealt as f64;

                    let ast = &mut a_stats[s_idx][arch_i];
                    ast.matches += 1;
                    if won {
                        ast.wins += 1;
                    }
                    ast.goals += ent.contribution.goals as usize;
                    ast.kos += ent.contribution.knockouts as usize;
                    ast.saves += ent.contribution.saves as usize;
                    ast.damage += ent.contribution.damage_dealt as f64;
                };

                for i in 0..3 {
                    let sid = p_ids[i];
                    let si = all.iter().position(|x| *x == sid).unwrap();
                    let ent = m.arena.striker(TeamSide::Player, RoleSlot::ALL[i]);
                    total_saves += ent.contribution.saves as usize;
                    total_kos += ent.contribution.knockouts as usize;
                    record_side(
                        si,
                        p_arches[i],
                        winner == Some(TeamSide::Player),
                        ent,
                        &mut striker_stats,
                        &mut arch_stats,
                    );

                    let osid = o_ids[i];
                    let osi = all.iter().position(|x| *x == osid).unwrap();
                    let oent = m.arena.striker(TeamSide::Opponent, RoleSlot::ALL[i]);
                    total_saves += oent.contribution.saves as usize;
                    total_kos += oent.contribution.knockouts as usize;
                    record_side(
                        osi,
                        o_arches[i],
                        winner == Some(TeamSide::Opponent),
                        oent,
                        &mut striker_stats,
                        &mut arch_stats,
                    );
                }
            }
        }
    }

    println!("\n=== 108-MATCH WIN-SEEKING BALANCE SWEEP ===");
    println!("Matches: {} | Saves/Match: {:.2} | KOs/Match: {:.2}",
        total_matches,
        total_saves as f64 / total_matches as f64,
        total_kos as f64 / total_matches as f64,
    );
    let mut juliette_burn_wr = 0.0_f64;
    let mut failures = Vec::new();
    for (si, &sid) in all_strikers().iter().enumerate() {
        let st = &striker_stats[si];
        let wr = (st.wins as f64 / st.matches.max(1) as f64) * 100.0;
        println!(
            "{:<9} | N={:<3} | Win%={:5.1}% | G/M={:.2} | KO/M={:.2} | Sav/M={:.2} | Dmg/M={:6.1}",
            striker_template(sid).name,
            st.matches,
            wr,
            st.goals as f64 / st.matches.max(1) as f64,
            st.kos as f64 / st.matches.max(1) as f64,
            st.saves as f64 / st.matches.max(1) as f64,
            st.damage / st.matches.max(1) as f64,
        );
        let names = striker_archetype_names(sid);
        for ai in 0..3 {
            let ast = &arch_stats[si][ai];
            let awr = (ast.wins as f64 / ast.matches.max(1) as f64) * 100.0;
            if sid == StrikerId::Juliette && ai == 0 {
                juliette_burn_wr = awr;
            }
            println!(
                "   - {:<13}: N={:<2} Win%={:5.1}% | Dmg/M={:5.1} | KO/M={:.2}",
                names[ai],
                ast.matches,
                awr,
                ast.damage / ast.matches.max(1) as f64,
                ast.kos as f64 / ast.matches.max(1) as f64,
            );
        }
        if !(32.0..=68.0).contains(&wr) {
            failures.push(format!("{:?} winrate {:.1}%", sid, wr));
        }
    }
    println!("=============================================\n");
    assert!(
        failures.is_empty(),
        "Striker winrates out of balanced range: {}",
        failures.join(", ")
    );

    let saves_per_match = total_saves as f64 / total_matches as f64;
    assert!(
        saves_per_match >= 2.0,
        "Goalies must actively block & save shots (>= 2.0 saves/match, got {:.2})",
        saves_per_match
    );
    assert!(
        (33.0..=67.0).contains(&juliette_burn_wr),
        "Juliette Burn winrate must sit within balanced bounds (got {:.1}%)",
        juliette_burn_wr
    );
}
