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
    let data_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/data");
    os_core::load_or_init_data_dir(&data_dir).expect("load assets/data");

    // 3 distinct trios × 2 mirrored sides (6 symmetric rows: Dubu 3× Player + 3× Opponent; Era 3× Opponent + 3× Player)
    let matchups: [([StrikerId; 3], [StrikerId; 3]); 6] = [
        ([StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette], [StrikerId::Era, StrikerId::Kai, StrikerId::X]),
        ([StrikerId::Era, StrikerId::Kai, StrikerId::X], [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette]),
        ([StrikerId::Dubu, StrikerId::Kai, StrikerId::X], [StrikerId::Era, StrikerId::Estelle, StrikerId::Juliette]),
        ([StrikerId::Era, StrikerId::Estelle, StrikerId::Juliette], [StrikerId::Dubu, StrikerId::Kai, StrikerId::X]),
        ([StrikerId::Dubu, StrikerId::X, StrikerId::Estelle], [StrikerId::Era, StrikerId::Juliette, StrikerId::Kai]),
        ([StrikerId::Era, StrikerId::Juliette, StrikerId::Kai], [StrikerId::Dubu, StrikerId::X, StrikerId::Estelle]),
    ];

    // Keep the original 108 seeded fixtures and their per-kit sample sizes.
    let participants: Vec<_> = all_strikers().into_iter().filter(|id| {
        matchups.iter().any(|(a, b)| a.contains(id) || b.contains(id))
    }).collect();
    let mut striker_stats = vec![StatAccum::default(); participants.len()];
    let mut arch_stats = vec![vec![StatAccum::default(); 3]; participants.len()];
    let mut role_stats = vec![vec![StatAccum::default(); 3]; participants.len()];
    let mut total_matches = 0_usize;
    let mut total_saves = 0_usize;
    let mut total_kos = 0_usize;

    for (t_idx, &(p_raw, o_raw)) in matchups.iter().enumerate() {
        let p_base = assign_roles(p_raw);
        let o_base = assign_roles(o_raw);
        for arch_shift in 0..3 {
            for seed_rep in 0..6 {
                total_matches += 1;
                let seed = 5000 + (t_idx as u64) * 100 + (arch_shift as u64) * 17 + seed_rep as u64;
                let p_arches_base = [
                    arch_shift % 3,
                    (arch_shift + seed_rep) % 3,
                    (arch_shift + seed_rep * 2 + (seed_rep / 3)) % 3,
                ];
                let o_arches_base = [
                    (arch_shift + 1 + (seed_rep % 3)) % 3,
                    (arch_shift + 2 + seed_rep) % 3,
                    (arch_shift + seed_rep * 2 + 1 + (seed_rep / 3)) % 3,
                ];
                let role_shift = seed_rep / 2;
                let mut p_ids = [StrikerId::Dubu; 3];
                let mut p_arches = [0_usize; 3];
                let mut o_ids = [StrikerId::Era; 3];
                let mut o_arches = [0_usize; 3];
                for r in 0..3 {
                    let src = (r + role_shift) % 3;
                    p_ids[r] = p_base[src];
                    p_arches[r] = p_arches_base[src];
                    o_ids[r] = o_base[src];
                    o_arches[r] = o_arches_base[src];
                }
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
                m.auto_player_coach = true;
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

                let all = &participants;
                let record_side = |s_idx: usize,
                                   arch_i: usize,
                                   role_i: usize,
                                   won: bool,
                                   ent: &os_core::StrikerEntity,
                                   s_stats: &mut Vec<StatAccum>,
                                   a_stats: &mut Vec<Vec<StatAccum>>,
                                   r_stats: &mut Vec<Vec<StatAccum>>| {
                    let add_into = |acc: &mut StatAccum| {
                        acc.matches += 1;
                        if won {
                            acc.wins += 1;
                        }
                        acc.goals += ent.contribution.goals as usize;
                        acc.kos += ent.contribution.knockouts as usize;
                        acc.saves += ent.contribution.saves as usize;
                        acc.damage += ent.contribution.damage_dealt as f64;
                    };
                    add_into(&mut s_stats[s_idx]);
                    add_into(&mut a_stats[s_idx][arch_i]);
                    add_into(&mut r_stats[s_idx][role_i]);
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
                        i,
                        winner == Some(TeamSide::Player),
                        ent,
                        &mut striker_stats,
                        &mut arch_stats,
                        &mut role_stats,
                    );

                    let osid = o_ids[i];
                    let osi = all.iter().position(|x| *x == osid).unwrap();
                    let oent = m.arena.striker(TeamSide::Opponent, RoleSlot::ALL[i]);
                    total_saves += oent.contribution.saves as usize;
                    total_kos += oent.contribution.knockouts as usize;
                    record_side(
                        osi,
                        o_arches[i],
                        i,
                        winner == Some(TeamSide::Opponent),
                        oent,
                        &mut striker_stats,
                        &mut arch_stats,
                        &mut role_stats,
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
    let mut arch_failures = Vec::new();
    for (si, &sid) in participants.iter().enumerate() {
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
            assert_eq!(
                ast.matches, 36,
                "{:?} {} expected 36 matches, got {}",
                sid, names[ai], ast.matches
            );
            let frac = ast.wins as f64 / ast.matches.max(1) as f64;
            let awr = frac * 100.0;
            if sid == StrikerId::Juliette && ai == 0 {
                juliette_burn_wr = awr;
            }
            println!(
                "   - Kit {:<13}: N={:<2} Win%={:5.1}% | G/M={:.2} | KO/M={:.2} | Sav/M={:.2} | Dmg/M={:5.1}",
                names[ai],
                ast.matches,
                awr,
                ast.goals as f64 / ast.matches.max(1) as f64,
                ast.kos as f64 / ast.matches.max(1) as f64,
                ast.saves as f64 / ast.matches.max(1) as f64,
                ast.damage / ast.matches.max(1) as f64,
            );
            if !(0.35..=0.65).contains(&frac) {
                arch_failures.push(format!("{:?} {} {:.1}%", sid, names[ai], awr));
            }
        }
        for ri in 0..3 {
            let rst = &role_stats[si][ri];
            let role = RoleSlot::ALL[ri];
            assert_eq!(
                rst.matches, 36,
                "{:?} {:?} expected 36 matches, got {}",
                sid, role, rst.matches
            );
            let rwr = (rst.wins as f64 / rst.matches.max(1) as f64) * 100.0;
            println!(
                "   - Role {:<12}: N={:<2} Win%={:5.1}% | G/M={:.2} | KO/M={:.2} | Sav/M={:.2}",
                role.display_role_name(),
                rst.matches,
                rwr,
                rst.goals as f64 / rst.matches.max(1) as f64,
                rst.kos as f64 / rst.matches.max(1) as f64,
                rst.saves as f64 / rst.matches.max(1) as f64,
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
    assert!(
        arch_failures.is_empty(),
        "Archetype winrates out of balanced range (35%..=65%): {}",
        arch_failures.join(", ")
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
