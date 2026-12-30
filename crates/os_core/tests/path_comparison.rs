//! Compare each suspect build against the same striker's other paths.
//! Across a block of six matches, only field direction and the studied
//! player's build can change. Win rates are diagnostics, not pass criteria.
use os_core::{
    ai, build_archetype_preset_deck, striker_archetype_names, MatchConfig, MatchPhase,
    MatchState, RoleSlot, StrikerId::*, TeamSide, Venue,
};

#[test]
fn controlled_path_comparison() {
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/data");
    os_core::load_or_init_data_dir(&data).expect("load the packaged kit definitions");
    for (subject, slot) in [(Rune, 1usize), (Asher, 0)] {
        let mut wins = [0; 3];
        let mut goals = [0; 3];
        let mut conceded = [0; 3];
        for sample in 0..16 {
            let mut team = [
                [Dubu, Atlas, Era][sample % 3],
                [Juno, Estelle, AiMi][(sample / 2) % 3],
                [Juliette, Drekar, Rasmus, X][(sample / 3) % 4],
            ];
            team[slot] = subject;
            let opp = [
                if team[0] == Era { Dubu } else { Era },
                if sample % 2 == 0 { Luna } else { Kai },
                if team[2] == X { Zentaro } else { X },
            ];
            let seed = 449000 + sample as u64;
            let venue = Venue::ALL[sample % 4];
            let foe_paths = [sample % 3, (sample + 2) % 3, (sample / 3) % 3];
            for path in 0..3 {
                let mut paths = [(sample + 1) % 3, (sample / 2) % 3, (sample + 2) % 3];
                paths[slot] = path;
                for mirrored in [false, true] {
                    let (home, away, hp, ap) = if mirrored {
                        (opp, team, foe_paths, paths)
                    } else {
                        (team, opp, paths, foe_paths)
                    };
                    let decks = std::array::from_fn(|i|
                        Some(build_archetype_preset_deck(home[i], hp[i])));
                    let mut m = MatchState::new_seeded_with_decks(
                        home, away, &decks, seed, MatchConfig::default(),
                    );
                    m.arena.venue = venue;
                    m.auto_player_coach = true;
                    for (i, role) in RoleSlot::ALL.into_iter().enumerate() {
                        m.replace_striker_deck(TeamSide::Opponent, role,
                            &build_archetype_preset_deck(away[i], ap[i]));
                    }
                    for _ in 0..10 {
                        if matches!(m.phase, MatchPhase::MatchOver { .. }) { break; }
                        if matches!(m.phase, MatchPhase::CoachHuddle) {
                            ai::plan_opponent_huddle(&mut m.arena, &mut m.player_coach, TeamSide::Player);
                        }
                        m.simulate_point_headless();
                    }
                    assert!(matches!(m.phase, MatchPhase::MatchOver { .. }), "stalled seed {seed}");
                    let (a,b) = (m.arena.player_score, m.arena.opponent_score);
                    let (us, them) = if mirrored { (b,a) } else { (a,b) };
                    wins[path] += u32::from(us > them);
                    goals[path] += us;
                    conceded[path] += them;
                }
            }
        }
        for (path, name) in striker_archetype_names(subject).iter().enumerate() {
            println!("{subject:?} {name}: {} of 32, goals {}-{}",
                wins[path], goals[path], conceded[path]);
        }
    }
}
