//! Mirror every fixture without changing its seed or the deck each side uses.
//! Check signature use independently from the win distribution.
use os_core::{
    ai, all_strikers, archetype_cards_for_path, arena::EventTag, build_archetype_preset_deck,
    MatchConfig, MatchPhase, MatchState, RoleSlot, StrikerId::*, TeamSide, Venue,
};
use std::collections::HashSet;

#[test]
fn mirrored_paths_play_every_court() {
    // Exercise the same data overrides shipped with the Windows client.
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/data");
    os_core::load_or_init_data_dir(&data).expect("load the packaged kit definitions");
    let trios = [
        [Dubu, Estelle, Juliette],
        [Atlas, Juno, Zentaro],
        [Era, Kai, X],
        [Asher, Luna, Drekar],
        [Rune, AiMi, Rasmus],
        [Mako, Finii, Kazan],
        [Nao, Octavia, Vyce],
    ];
    let roster = all_strikers();
    assert_eq!(roster.len(), 21);
    assert_eq!(trios.iter().flatten().copied().collect::<HashSet<_>>(),
        roster.iter().copied().collect::<HashSet<_>>());
    let mut signatures = HashSet::new();
    for &id in &roster {
        for path in 0..3 {
            let moves = archetype_cards_for_path(id, path);
            let deck = build_archetype_preset_deck(id, path);
            assert_eq!(moves.len(), 4, "{id:?} path {path}");
            for &card in &moves {
                assert!(signatures.insert(card), "Repeated signature {card:?}");
            }
            assert_eq!(deck.len(), 10, "{id:?} path {path}");
            assert!(moves.iter().all(|cid| deck.contains(cid)), "{id:?} missing a move");
            assert!(deck.iter().all(|cid| moves.contains(cid)), "{id:?} mixed preset");
        }
    }
    assert_eq!(signatures.len(), 252);
    let mut played = vec![[0usize; 3]; roster.len()];
    let mut won = played.clone();
    let mut roles = vec![[[0usize; 3]; 3]; roster.len()];
    let mut casts = vec![[[0usize; 4]; 3]; roster.len()];
    let mut completed = 0;
    let mut home_wins = 0;
    for (court, venue) in Venue::ALL.into_iter().enumerate() {
        for path in 0..3 {
            for i in 0..trios.len() {
                // Change teammates with each venue so a build is not permanently
                // coupled to the same two partners in the win distribution.
                let team = |start: usize| std::array::from_fn::<_,3,_>(|role|
                    trios[(start + role * court) % trios.len()][role]
                );
                let mut a = team(i);
                let mut b = team((i + 1 + court % 2) % trios.len());
                // Four courts give each build one extra turn in a position.
                // Rotate that position by path to keep each striker balanced.
                a.rotate_left((court + path) % 3);
                b.rotate_left((court + path) % 3);
                assert!(a.iter().all(|id| !b.contains(id)), "Mirrored lineup collision");
                let seed = 83600 + (court * 100 + path * 10 + i) as u64;
                for (home, away) in [(a, b), (b, a)] {
                    let decks = home.map(|id| Some(build_archetype_preset_deck(id, path)));
                    let mut m = MatchState::new_seeded_with_decks(
                        home, away, &decks, seed, MatchConfig::default(),
                    );
                    m.arena.venue = venue;
                    m.auto_player_coach = true;
                    for (role, id) in RoleSlot::ALL.into_iter().zip(away) {
                        m.replace_striker_deck(
                            TeamSide::Opponent, role, &build_archetype_preset_deck(id, path),
                        );
                    }
                    for _ in 0..10 {
                        if matches!(m.phase, MatchPhase::MatchOver { .. }) { break; }
                        if matches!(m.phase, MatchPhase::CoachHuddle) {
                            ai::plan_opponent_huddle(&mut m.arena, &mut m.player_coach, TeamSide::Player);
                        }
                        m.simulate_point_headless();
                        assert!(m.arena.core.pos.is_finite());
                        for st in &m.arena.strikers {
                            assert!(st.pos.is_finite() && st.stamina.is_finite());
                        }
                    }
                    let MatchPhase::MatchOver { winner } = m.phase else {
                        panic!("Stalled game {seed} {venue:?} {home:?} vs {away:?}");
                    };
                    completed += 1;
                    home_wins += usize::from(winner == TeamSide::Player);
                    for (side, lineup) in [(TeamSide::Player, home), (TeamSide::Opponent, away)] {
                        for (slot, id) in lineup.into_iter().enumerate() {
                            let n = roster.iter().position(|p| *p == id).unwrap();
                            played[n][path] += 1;
                            roles[n][path][slot] += 1;
                            won[n][path] += usize::from(winner == side);
                            for (skill, card) in archetype_cards_for_path(id, path).into_iter().enumerate() {
                                casts[n][path][skill] += m.events.iter().filter(|event|
                                    event.tag == EventTag::AbilityCast(card)
                                ).count();
                            }
                        }
                    }
                }
            }
        }
    }
    let mut idle = vec![];
    println!("Completed {completed} games, player side won {home_wins}");
    for (i, id) in roster.into_iter().enumerate() {
        for slot in RoleSlot::ALL {
            let appearances = roles[i].iter().map(|r| r[slot.index()]).sum::<usize>();
            assert_eq!(appearances, 16, "{id:?} {slot:?}");
        }
        for path in 0..3 {
            let names = os_core::striker_archetype_names(id);
            println!("{id:?} {} {}/{} casts {:?}", names[path], won[i][path],
                played[i][path], casts[i][path]);
            assert_eq!(played[i][path], 16);
            assert!(roles[i][path].iter().all(|n| *n >= 4), "{id:?} path {path} missed a role");
            for (j, card) in archetype_cards_for_path(id, path).into_iter().enumerate() {
                if casts[i][path][j] == 0 { idle.push(card); }
            }
        }
    }
    assert_eq!(completed, 168);
    assert!(idle.is_empty(), "No casts recorded for {idle:?}");
    println!("All {} moves cast across {} builds.", signatures.len(), played.len() * 3);
}
