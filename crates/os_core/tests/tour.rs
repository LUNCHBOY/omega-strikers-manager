use os_core::{
    new_season_run, CardId::*, CoachGender, MatchConfig, MatchPhase, MatchState, RoleSlot,
    RunOutcome, StrikerId::*, Venue,
};

#[test]
fn expansion_bundles_round_trip_all_moves_by_slug() {
    use os_core::data_db::{sync_striker_data_file, StrikerDataBundle};
    use os_core::strikers::{striker_card_ids, striker_from_slug, striker_slug};
    use std::fs;
    let root = std::env::temp_dir().join(format!("club-kits-{}", std::process::id()));
    for id in os_core::all_strikers() {
        let slug = striker_slug(id);
        assert_eq!(striker_from_slug(slug), Some(id));
        sync_striker_data_file(&root, id).unwrap();
        let path = root.join("strikers").join(format!("{slug}.json"));
        let bundle: StrikerDataBundle = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(bundle.striker.id, id);
        assert_eq!(bundle.cards.len(), 12);
        for (card, expected) in bundle.cards.iter().zip(striker_card_ids(id)) {
            assert_eq!(&card.id, expected);
            assert_eq!(card.striker_hint, Some(id));
        }
        fs::remove_file(path).unwrap();
    }
    fs::remove_dir(root.join("strikers")).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn expansion_teams_can_play_every_path() {
    use os_core::{build_archetype_preset_deck, TeamSide};
    let teams = [
        [Atlas, Juno, Zentaro],
        [Asher, Luna, Drekar],
        [Rune, AiMi, Rasmus],
        [Mako, Finii, Kazan],
        [Nao, Octavia, Vyce],
    ];
    for (i, team) in teams.iter().enumerate() {
        for path in 0..3 {
            let decks = team.map(|sid| Some(build_archetype_preset_deck(sid, path)));
            let mut game = MatchState::new_seeded_with_decks(
                *team, teams[(i + 1) % teams.len()], &decks,
                5040 + (i * 3 + path) as u64, MatchConfig::default(),
            );
            game.auto_player_coach = true;
            game.simulate_point_headless();
            for slot in RoleSlot::ALL {
                let player = game.arena.striker(TeamSide::Player, slot);
                assert_eq!(player.id, team[slot.index()]);
                assert!(player.pos.is_finite() && player.stamina.is_finite());
            }
            assert!(game.arena.core.pos.is_finite());
        }
    }
}

/// A real seeded season with club events and a deterministic coaching policy.
/// Also catches stalls after barrier resets and AI/field prediction regressions.
#[test]
fn club_tour_simulates_to_a_terminal_result() {
    let seed = 720331;
    let (mut club, mut run) = new_season_run(
        "Home",
        [
            (Dubu, DubuIronStance),
            (Estelle, EstelleFrigidBeam),
            (Juliette, JulietteTempoPunch),
        ],
        CoachGender::Female,
        seed,
    );
    let mut seen = [false; 4];
    let mut rivals = std::collections::HashSet::new();
    for index in 0..11 {
        if index < 6 {
            assert!(rivals.insert(run.upcoming_rival.club_name.clone()));
        }
        for _ in 0..run.turns_total {
            let mut taken = false;
            for idx in 0..run.current_turn_offers.len() {
                let mode = run.current_turn_offers[idx].id.target_mode();
                let targets = match mode {
                    os_core::ClubEventTargetMode::Duo => vec![RoleSlot::Goalie, RoleSlot::Striker],
                    os_core::ClubEventTargetMode::RoleFixed(slot) => vec![slot],
                    _ => vec![RoleSlot::Midfield],
                };
                if run.choose_turn_event(&mut club, idx, &targets).is_ok() {
                    if run.pending_turn_draft.is_some() {
                        run.resolve_turn_bonus_draft(&mut club, Some(0)).unwrap();
                    }
                    taken = true;
                    break;
                }
            }
            if !taken {
                break;
            }
        }
        let mut m = MatchState::new_from_club_and_rival(
            &club,
            &run.upcoming_rival,
            seed + index,
            MatchConfig::default(),
        );
        m.arena.venue = Venue::for_round(seed, run.week, run.playoff_round);
        seen[m.arena.venue as usize] = true;
        m.auto_player_coach = true;
        for _ in 0..10 {
            if matches!(m.phase, MatchPhase::MatchOver { .. }) {
                break;
            }
            m.simulate_point_headless();
            assert!(m.arena.core.pos.is_finite());
        }
        assert!(
            matches!(m.phase, MatchPhase::MatchOver { .. }),
            "stalled on {:?}",
            m.arena.venue
        );
        println!(
            "Game {} at {:?} vs {}   {}-{}",
            index + 1,
            m.arena.venue,
            run.upcoming_rival.club_name,
            m.arena.player_score,
            m.arena.opponent_score
        );
        run.record_match_result_and_advance_week(&mut club, &m)
            .unwrap();
        if run.outcome != RunOutcome::InProgress {
            break;
        }
        for ps in &mut club.strikers {
            let picks = ps.guide_draft(os_core::roll_hybrid_draft_choices(ps, seed + index), index);
            ps.draft_card(picks[0]);
            assert!(ps.deck.len() <= 14);
        }
    }
    assert!(seen.into_iter().all(|x| x));
    assert_ne!(run.outcome, RunOutcome::InProgress);
    assert!((8..=11).contains(&(run.wins + run.losses)));
}

#[test]
fn card_destinations_match_the_real_draft_for_every_path() {
    for id in os_core::all_strikers() {
        let mut ps = os_core::PersistentStriker::from_starter(id, RoleSlot::Striker);
        ps.unlock_all_tiers();
        ps.deck = vec![BasicSmack, BasicBlock, BasicDash, BasicSmack, BasicBlock];
        let pool = ps.draftable_archetype_cards();
        for &picked in pool.iter().cycle().take(50) {
            let predicted = ps.draft_destination(picked);
            let active = ps.deck.clone();
            let reserve = ps.reserve.len();
            let replaced = ps.draft_card(picked);
            match predicted {
                Ok(expected) => {
                    assert_eq!(expected, replaced);
                    assert_eq!(ps.deck.len(), active.len() + usize::from(expected.is_none()));
                    assert_eq!(reserve, ps.reserve.len());
                }
                Err(_) => {
                    assert_eq!(active, ps.deck);
                    assert_eq!(reserve + 1, ps.reserve.len());
                    assert_eq!(ps.reserve.last(), Some(&(picked, false)));
                }
            }
        }
        assert_eq!(ps.deck.len(), 14);
        assert!(!ps.reserve.is_empty());
    }
}
