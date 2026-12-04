#[allow(unused_imports)]
use super::*;

#[test]
fn estelle_sniper_and_ice_queen_kits_execute_cleanly() {
    use os_core::{ReflectionPrism, StealthMine};

    // Part 1: Estelle Sniper — Charged Shot (+TakeAim), Warp Shot (warp + landing Charged Shot),
    // Reflection Prism (bend + 2x range), and Mine (stealth fade + walk-over knockback explosion)
    let mut m = MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Era, StrikerId::Estelle],
        [StrikerId::Kai, StrikerId::X, StrikerId::Juliette],
        1010,
        MatchConfig::default(),
    );
    prepare_deterministic_cast_arena(&mut m);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Goalie).pos = Vec2::new(-680.0, 320.0);
    m.arena.striker_mut(TeamSide::Player, RoleSlot::Midfield).pos = Vec2::new(-680.0, -320.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Goalie).pos = Vec2::new(690.0, 340.0);
    m.arena.striker_mut(TeamSide::Opponent, RoleSlot::Midfield).pos = Vec2::new(690.0, -340.0);
    m.arena.core.pos = Vec2::new(-650.0, -350.0);
    m.arena.core.vel = Vec2::ZERO;

    let rival_idx = m
        .arena
        .striker_index(TeamSide::Opponent, RoleSlot::Striker)
        .unwrap();
    let rival_target = MoveTarget::Striker {
        team: TeamSide::Opponent,
        slot: RoleSlot::Striker,
    };

    // 1a. Reflection Prism + Charged Shot bends off prism and hits target > 1250px away (doubling 960 -> 1920 range)
    {
        let est = m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker);
        est.pos = Vec2::new(-520.0, -240.0);
        est.facing = Vec2::X;
        est.stamina = 100.0;
        est.personal_deck.hand.clear();
    }
    let prism_pos = Vec2::new(-120.0, -240.0);
    let distant_enemy_pos = Vec2::new(640.0, 140.0); // 1221px direct distance (> 960px base range!), off-axis up-right
    {
        let riv = &mut m.arena.strikers[rival_idx];
        riv.pos = distant_enemy_pos;
        riv.vel = Vec2::ZERO;
        riv.knockback_vel = Vec2::ZERO;
        riv.hitstun_timer = 1.8;
        riv.stamina = 0.0;
        riv.statuses.clear();
        riv.stagger = riv.derived().max_stagger;
    }
    let u_in = (prism_pos - Vec2::new(-520.0, -240.0)).normalize();
    let u_out = (distant_enemy_pos - prism_pos).normalize();
    m.arena.reflection_prisms.push(ReflectionPrism {
        id: 777,
        owner_team: TeamSide::Player,
        owner_slot: RoleSlot::Striker,
        pos: prism_pos,
        facet_normal: (u_out - u_in).normalize(),
        out_dir: u_out,
        radius: 32.0,
        remaining: 8.0,
        max_duration: 9.0,
    });
    let riv_pre_prism = m.arena.strikers[rival_idx].stagger;
    let est_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Striker).unwrap();
    physics::fire_charged_or_laser_beam(
        &mut m.arena,
        est_idx,
        CardId::EstelleChargedShot,
        u_in,
        960.0,
        30.0,
        125.0,
        245.0,
        920.0,
        Default::default(),
        true,
        1,
        &mut m.events,
    );
    assert!(
        m.events.iter().any(|e| e.message.contains("PRISM REFRACT")),
        "Shooting Reflection Prism with Charged Shot must refract it"
    );
    assert!(
        m.arena.strikers[rival_idx].stagger < riv_pre_prism - 80.0,
        "Refracted Charged Shot must double range to hit distant target ({} -> {})",
        riv_pre_prism,
        m.arena.strikers[rival_idx].stagger
    );

    // 1b. Warp Shot warps toward area, enters pending_landing_shot aim, and fires Charged Shot upon landing
    m.arena.reflection_prisms.clear();
    {
        let riv = &mut m.arena.strikers[rival_idx];
        riv.pos = Vec2::new(220.0, 40.0);
        riv.vel = Vec2::ZERO;
        riv.knockback_vel = Vec2::ZERO;
        riv.hitstun_timer = 1.6;
        riv.stagger = riv.derived().max_stagger;
        riv.statuses.clear();
    }
    let riv_pre_warp = m.arena.strikers[rival_idx].stagger;
    let est_start = Vec2::new(-300.0, -60.0);
    {
        let est = m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker);
        est.pos = est_start;
        est.stamina = 100.0;
        est.queued_take_aim_charge = 100.0;
        est.armed_cards = vec![ArmedCard {
            card_id: CardId::EstelleWarpShot,
            target: rival_target,
        }];
    }
    m.simulate_seconds_headless(0.95);
    assert!(
        m.arena.striker(TeamSide::Player, RoleSlot::Striker).pos.distance(est_start) > 100.0,
        "Warp Shot must teleport Estelle from her origin"
    );
    assert!(
        m.arena.strikers[rival_idx].stagger < riv_pre_warp - 140.0,
        "Warp Shot must fire aCharged Shot upon landing ({} -> {})",
        riv_pre_warp,
        m.arena.strikers[rival_idx].stagger
    );

    // 1c. Mine places stealth floor mine that fades invisible and knocks back on walk-over
    m.arena.stealth_mines.push(StealthMine {
        id: 888,
        owner_team: TeamSide::Player,
        owner_slot: RoleSlot::Striker,
        pos: Vec2::new(100.0, 0.0),
        trigger_radius: 44.0,
        blast_radius: 128.0,
        damage: 145.0,
        knockback: 420.0,
        core_speed: 880.0,
        elapsed: 0.0,
        stealth_fade_secs: 0.65,
        remaining: 14.0,
    });
    {
        let riv = &mut m.arena.strikers[rival_idx];
        riv.pos = Vec2::new(260.0, 0.0);
        riv.vel = Vec2::ZERO;
        riv.knockback_vel = Vec2::ZERO;
        riv.hitstun_timer = 1.2;
    }
    m.simulate_seconds_headless(0.8);
    assert!(
        m.arena.stealth_mines[0].elapsed >= m.arena.stealth_mines[0].stealth_fade_secs,
        "Mine must transition to stealth within stealth_fade_secs"
    );
    {
        let riv = &mut m.arena.strikers[rival_idx];
        riv.pos = Vec2::new(105.0, 0.0);
        riv.knockback_vel = Vec2::ZERO;
        riv.stagger = riv.derived().max_stagger;
    }
    let pre_mine_stag = m.arena.strikers[rival_idx].stagger;
    m.simulate_seconds_headless(0.15);
    assert!(
        m.arena.stealth_mines.is_empty()
            && m.events.iter().any(|e| e.message.contains("MINE DETONATED"))
            && m.arena.strikers[rival_idx].stagger < pre_mine_stag
            && m.arena.strikers[rival_idx].knockback_vel.length() > 150.0,
        "Walking over a Stealth Mine must detonate it with damage and knockback"
    );

    // Part 2: Ice Queen — Chill (-10% move speed/stack), 5 stacks = 5.0s Frozen, cumulative damage break,
    // Frigid Beam (1 Chill), Ice Warp (origin + landing Chill AoE), Fan of Ice (2x6 shards), Frost Lance (first target + high KB vs Frozen, 0 Chill)
    m.arena.strikers[rival_idx].statuses.clear();
    let spd_0 = m.arena.strikers[rival_idx].derived().move_speed;
    assert!(!m.arena.strikers[rival_idx].add_chill(1.0, 6.0, 5.0));
    let spd_1 = m.arena.strikers[rival_idx].derived().move_speed;
    assert!((spd_1 / spd_0 - 0.90).abs() < 0.02, "1 Chill stack must reduce speed by 10% (ratio={})", spd_1 / spd_0);
    assert!(!m.arena.strikers[rival_idx].add_chill(3.0, 6.0, 5.0));
    let spd_4 = m.arena.strikers[rival_idx].derived().move_speed;
    assert!((spd_4 / spd_0 - 0.60).abs() < 0.02, "4 Chill stacks must reduce speed by 40% (ratio={})", spd_4 / spd_0);

    // 5th stack via Frigid Beam Freezes target for 5.0 seconds
    {
        let est = m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker);
        est.pos = Vec2::new(-220.0, 0.0);
        est.stamina = 100.0;
        est.armed_cards = vec![ArmedCard {
            card_id: CardId::EstelleFrigidBeam,
            target: rival_target,
        }];
    }
    {
        let riv = &mut m.arena.strikers[rival_idx];
        riv.pos = Vec2::new(60.0, 0.0);
        riv.vel = Vec2::ZERO;
        riv.knockback_vel = Vec2::ZERO;
        riv.hitstun_timer = 1.2;
        riv.stamina = 0.0;
        riv.stagger = riv.derived().max_stagger;
    }
    m.simulate_seconds_headless(0.55);
    assert!(
        m.arena.strikers[rival_idx].has_status(StatusKind::Frozen),
        "Reaching 5 Chill stacks must trigger Frozen"
    );
    let frz_rem = m
        .arena.strikers[rival_idx]
        .statuses
        .iter()
        .find(|s| s.kind == StatusKind::Frozen)
        .map(|s| s.remaining)
        .unwrap_or(0.0);
    assert!(frz_rem > 4.2, "Freeze duration must be ~5.0s (got {:.2})", frz_rem);

    // One ability hit (~135 dmg) must NOT break Freeze early, while 3 hits (> 360) break it early!
    m.arena.strikers[rival_idx].stagger = m.arena.strikers[rival_idx].derived().max_stagger;
    m.arena.strikers[rival_idx].statuses.retain(|s| s.kind == StatusKind::Frozen);
    m.arena.strikers[rival_idx].frozen_break_hp = 360.0;
    physics::apply_hit_to_striker(&mut m.arena, rival_idx, Some((TeamSide::Player, RoleSlot::Striker)), 125.0, 120.0, Vec2::X, false, 10, &mut m.events);
    assert!(
        m.arena.strikers[rival_idx].has_status(StatusKind::Frozen),
        "A single ability hit (125 dmg) must NOT break Freeze early"
    );
    physics::apply_hit_to_striker(&mut m.arena, rival_idx, Some((TeamSide::Player, RoleSlot::Striker)), 135.0, 120.0, Vec2::X, false, 11, &mut m.events);
    physics::apply_hit_to_striker(&mut m.arena, rival_idx, Some((TeamSide::Player, RoleSlot::Striker)), 135.0, 120.0, Vec2::X, false, 12, &mut m.events);
    assert!(
        !m.arena.strikers[rival_idx].has_status(StatusKind::Frozen),
        "Taking ~3 abilities worth of cumulative damage must break Freeze early"
    );

    // Frost Lance: narrow stab hits ONLY the first target, applies 0 Chill, and inflicts high KB on Frozen target
    let mid_idx = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Midfield).unwrap();
    {
        let est = m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker);
        est.pos = Vec2::new(-100.0, 0.0);
        est.stamina = 100.0;
    }
    {
        let riv = &mut m.arena.strikers[rival_idx];
        riv.pos = Vec2::new(-10.0, 0.0);
        riv.vel = Vec2::ZERO;
        riv.knockback_vel = Vec2::ZERO;
        riv.statuses.clear();
        riv.add_status(StatusKind::Frozen, 5.0, 1.0);
        riv.stagger = riv.derived().max_stagger;
    }
    {
        let behind = &mut m.arena.strikers[mid_idx];
        behind.pos = Vec2::new(60.0, 0.0); // directly behind first target inside 195px reach
        behind.vel = Vec2::ZERO;
        behind.knockback_vel = Vec2::ZERO;
        behind.statuses.clear();
        behind.stagger = behind.derived().max_stagger;
    }
    let behind_pre = m.arena.strikers[mid_idx].stagger;
    physics::execute_frost_lance_stab(
        &mut m.arena,
        est_idx,
        CardId::EstelleFrostLance,
        Vec2::X,
        195.0,
        24.0,
        145.0,
        310.0,
        660.0,
        910.0,
        20,
        &mut m.events,
    );
    assert!(
        m.arena.strikers[rival_idx].knockback_vel.length() > 600.0,
        "Frost Lance on Frozen target must inflict high knockback (got {:.1})",
        m.arena.strikers[rival_idx].knockback_vel.length()
    );
    assert_eq!(
        m.arena.strikers[rival_idx].status_stacks(StatusKind::Chill),
        0.0,
        "Frost Lance must not apply Chill"
    );
    assert!(
        (m.arena.strikers[mid_idx].stagger - behind_pre).abs() < 1.0,
        "Frost Lance must hit only the first target in the stab"
    );

    // Fan of Ice: fires 2 sequential waves of 6 ice shards across the map, each applying 1 Chill
    {
        let est = m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker);
        est.pos = Vec2::new(-500.0, 0.0);
        est.stamina = 100.0;
        est.pending_burst_shots.clear();
        est.armed_cards = vec![ArmedCard {
            card_id: CardId::EstelleFanOfIce,
            target: MoveTarget::Core,
        }];
    }
    m.arena.projectiles.clear();
    m.arena.core.pos = Vec2::new(500.0, 0.0);
    m.simulate_seconds_headless(0.55);
    let wave1_shards = m
        .arena
        .projectiles
        .iter()
        .filter(|p| p.card_id == CardId::EstelleFanOfIce)
        .count();
    let queued_wave2 = m
        .arena
        .striker(TeamSide::Player, RoleSlot::Striker)
        .pending_burst_shots
        .iter()
        .filter(|b| b.card_id == CardId::EstelleFanOfIce)
        .count();
    assert_eq!(wave1_shards, 6, "Fan of Ice wave 1 must fire 6 shards (got {})", wave1_shards);
    assert_eq!(queued_wave2, 6, "Fan of Ice must queue wave 2 with 6 shards (got {})", queued_wave2);
    m.simulate_seconds_headless(0.25);
    let total_shards = m
        .arena
        .projectiles
        .iter()
        .filter(|p| p.card_id == CardId::EstelleFanOfIce)
        .count();
    assert!(total_shards >= 10, "Both waves of Fan of Ice shards must cross the pitch (got {})", total_shards);

    // Ice Warp: blasts origin AoE (+1 Chill) AND landing AoE (+1 Chill)
    {
        let est = m.arena.striker_mut(TeamSide::Player, RoleSlot::Striker);
        est.pos = Vec2::new(-220.0, 0.0);
        est.stamina = 100.0;
        est.pending_burst_shots.clear();
        est.armed_cards = vec![ArmedCard {
            card_id: CardId::EstelleIceWarp,
            target: MoveTarget::Striker {
                team: TeamSide::Opponent,
                slot: RoleSlot::Midfield,
            },
        }];
    }
    {
        let riv = &mut m.arena.strikers[rival_idx]; // near origin (-220, 0)
        riv.pos = Vec2::new(-160.0, 10.0);
        riv.statuses.clear();
        riv.hitstun_timer = 1.2;
        riv.knockback_vel = Vec2::ZERO;
    }
    {
        let mid = &mut m.arena.strikers[mid_idx]; // at landing target (+60, 0)
        mid.pos = Vec2::new(60.0, 0.0);
        mid.statuses.clear();
        mid.hitstun_timer = 1.2;
        mid.knockback_vel = Vec2::ZERO;
    }
    m.simulate_seconds_headless(0.6);
    assert!(
        m.arena.strikers[rival_idx].status_stacks(StatusKind::Chill) >= 1.0
            && m.arena.strikers[mid_idx].status_stacks(StatusKind::Chill) >= 1.0,
        "Ice Warp must apply Chill AoE at both origin and landing points"
    );
}


#[test]
fn live_match_simulation_estelle_sniper_and_ice_queen_archetypes() {
    use os_core::build_archetype_preset_deck;

    // Verify Sniper Estelle casts ChargedShot, WarpShot, ReflectionPrism, and Mine in live matches
    let sniper_deck = build_archetype_preset_deck(StrikerId::Estelle, 0);
    let mut charged = 0usize;
    let mut warp = 0usize;
    let mut prism = 0usize;
    let mut mine = 0usize;
    let mut refracts = 0usize;
    for (mi, seed) in [8101_u64, 8102, 8103].into_iter().enumerate() {
        let p_ids = [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette];
        let o_ids = [StrikerId::Era, StrikerId::Kai, StrikerId::X];
        let p_decks: [Option<Vec<_>>; 3] = [
            Some(build_archetype_preset_deck(p_ids[0], mi % 3)),
            Some(sniper_deck.clone()),
            Some(build_archetype_preset_deck(p_ids[2], (mi + 1) % 3)),
        ];
        let mut m = MatchState::new_seeded_with_decks(
            p_ids,
            o_ids,
            &p_decks,
            seed,
            MatchConfig::default(),
        );
        let mut ev_cursor = 0usize;
        for _ in 0..8 {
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
            for ev in &m.events[ev_cursor..] {
                if ev.message.contains("PRISM REFRACT") {
                    refracts += 1;
                }
                if let EventTag::AbilityCast(cid) = ev.tag {
                    match cid {
                        CardId::EstelleChargedShot => charged += 1,
                        CardId::EstelleWarpShot => warp += 1,
                        CardId::EstelleReflectionPrism => prism += 1,
                        CardId::EstelleMine => mine += 1,
                        _ => {}
                    }
                }
            }
            ev_cursor = m.events.len();
        }
    }
    println!(
        "[LIVE SIM 3M] Estelle Sniper | Charged={} Warp={} Prism={} Mine={} Refracts={}",
        charged, warp, prism, mine, refracts
    );
    assert!(
        charged >= 6 && warp >= 2 && prism >= 2 && mine >= 1,
        "Estelle Sniper must cast all 4 kit abilities cleanly (Charged={}, Warp={}, Prism={}, Mine={})",
        charged, warp, prism, mine
    );

    // Verify Ice Queen Estelle casts FrigidBeam, IceWarp, FrostLance, and FanOfIce + Freezes in live matches
    let ice_deck = build_archetype_preset_deck(StrikerId::Estelle, 1);
    let mut frigid = 0usize;
    let mut ice_warp = 0usize;
    let mut lance = 0usize;
    let mut fan = 0usize;
    let mut freezes = 0usize;
    for (mi, seed) in [8201_u64, 8202, 8203].into_iter().enumerate() {
        let p_ids = [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette];
        let o_ids = [StrikerId::Era, StrikerId::Kai, StrikerId::X];
        let p_decks: [Option<Vec<_>>; 3] = [
            Some(build_archetype_preset_deck(p_ids[0], mi % 3)),
            Some(ice_deck.clone()),
            Some(build_archetype_preset_deck(p_ids[2], (mi + 1) % 3)),
        ];
        let mut m = MatchState::new_seeded_with_decks(
            p_ids,
            o_ids,
            &p_decks,
            seed,
            MatchConfig::default(),
        );
        let mut ev_cursor = 0usize;
        for _ in 0..8 {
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
            for ev in &m.events[ev_cursor..] {
                if ev.message.contains("FROZEN!") {
                    freezes += 1;
                }
                if let EventTag::AbilityCast(cid) = ev.tag {
                    match cid {
                        CardId::EstelleFrigidBeam => frigid += 1,
                        CardId::EstelleIceWarp => ice_warp += 1,
                        CardId::EstelleFrostLance => lance += 1,
                        CardId::EstelleFanOfIce => fan += 1,
                        _ => {}
                    }
                }
            }
            ev_cursor = m.events.len();
        }
    }
    println!(
        "[LIVE SIM 3M] Estelle Ice Queen | Frigid={} IceWarp={} Lance={} FanOfIce={} Freezes={}",
        frigid, ice_warp, lance, fan, freezes
    );
    assert!(
        frigid >= 4 && ice_warp >= 2 && lance >= 2 && fan >= 2,
        "Estelle Ice Queen must cast all 4 kit abilities cleanly (Frigid={}, IceWarp={}, Lance={}, FanOfIce={})",
        frigid, ice_warp, lance, fan
    );
}


#[test]
fn estelle_reign_archer_mark_bolts_stun_and_true_shot() {
    use os_core::{ai, is_signature_special, striker_archetype_names, CardEffect};

    assert_eq!(striker_archetype_names(StrikerId::Estelle)[2], "Reign Archer");
    assert!(is_signature_special(CardId::EstelleTrueShot));

    // 1. Verify Knockback Bolts and Stun Bolts share identical base projectile stats
    let kb_def = os_core::card_def(CardId::EstelleKnockbackBolts, os_core::CardOwner::Striker(RoleSlot::Midfield));
    let stun_def = os_core::card_def(CardId::EstelleStunBolts, os_core::CardOwner::Striker(RoleSlot::Midfield));
    let (kb_cnt, kb_dt, kb_spd, kb_rad, kb_life, _kb_dmg, kb_kb, kb_core) = match kb_def.effects[0] {
        CardEffect::MarkSeekingBolts {
            count,
            burst_interval,
            speed,
            radius,
            lifetime,
            damage,
            knockback,
            core_speed,
            stun_duration,
            stop_core_dead,
        } => {
            assert_eq!(stun_duration, 0.0);
            assert!(!stop_core_dead);
            (count, burst_interval, speed, radius, lifetime, damage, knockback, core_speed)
        }
        _ => panic!("Expected MarkSeekingBolts for Knockback Bolts"),
    };
    let (st_cnt, st_dt, st_spd, st_rad, st_life, _st_dmg, st_kb, st_core) = match stun_def.effects[0] {
        CardEffect::MarkSeekingBolts {
            count,
            burst_interval,
            speed,
            radius,
            lifetime,
            damage,
            knockback,
            core_speed,
            stun_duration,
            stop_core_dead,
        } => {
            assert!((1.1..=2.1).contains(&stun_duration));
            assert!(stop_core_dead);
            (count, burst_interval, speed, radius, lifetime, damage, knockback, core_speed)
        }
        _ => panic!("Expected MarkSeekingBolts for Stun Bolts"),
    };
    assert_eq!(kb_cnt, 2);
    assert_eq!(st_cnt, 2);
    assert!(kb_kb > st_kb);
    assert_eq!((kb_cnt, kb_dt, kb_spd, kb_rad, kb_life, kb_core), (st_cnt, st_dt, st_spd, st_rad, st_life, st_core));

    let mut m = MatchState::new_seeded(
        [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette],
        [StrikerId::Era, StrikerId::Kai, StrikerId::X],
        8301,
        MatchConfig::default(),
    );
    m.commit_huddle_and_kickoff();
    m.arena.lab_sandbox_mode = true;
    m.arena.infinite_stamina_sandbox = true;

    let est_idx = m.arena.striker_index(TeamSide::Player, RoleSlot::Midfield).unwrap();
    let opp_mid = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Midfield).unwrap();
    let opp_str = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Striker).unwrap();
    let opp_gk = m.arena.striker_index(TeamSide::Opponent, RoleSlot::Goalie).unwrap();

    // 2. Marking Shot applies Marked to both an enemy Striker AND the Core
    m.arena.strikers[est_idx].pos = Vec2::new(-160.0, 0.0);
    m.arena.strikers[opp_mid].pos = Vec2::new(100.0, 0.0);
    m.arena.strikers[opp_mid].evade_cooldown = 99.0;
    m.arena.strikers[opp_str].pos = Vec2::new(400.0, 320.0);
    m.arena.strikers[opp_gk].pos = Vec2::new(620.0, -320.0);
    m.arena.core.pos = Vec2::new(0.0, -360.0);

    let mut evs = Vec::new();
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        est_idx,
        CardId::EstelleMarkingShot,
        MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Midfield,
        },
        Some(Vec2::new(100.0, 0.0)),
        0,
        &mut evs,
    );
    for step in 0..30 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.2, 45.0, step, &mut evs);
    }
    assert!(
        m.arena.strikers[opp_mid].has_status(StatusKind::Marked),
        "Marking Shot must apply Marked to hit enemy player"
    );

    // Mark the Core too
    m.arena.projectiles.clear();
    m.arena.core.pos = Vec2::new(100.0, -140.0);
    m.arena.core.vel = Vec2::ZERO;
    let core_aim = m.arena.core.pos;
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        est_idx,
        CardId::EstelleMarkingShot,
        MoveTarget::Core,
        Some(core_aim),
        0,
        &mut evs,
    );
    for step in 30..65 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.2, 45.0, step, &mut evs);
    }
    assert!(
        m.arena.core.is_marked_for(TeamSide::Player),
        "Marking Shot must apply Marked to the Core"
    );

    // 3. Knockback Bolts with NO Marked targets: fires 3 sequential bolts straight in front
    for s in &mut m.arena.strikers {
        s.statuses.clear();
        s.pending_burst_shots.clear();
    }
    m.arena.core.marked_by_team = [0.0, 0.0];
    m.arena.projectiles.clear();
    m.arena.strikers[est_idx].pos = Vec2::new(-200.0, 0.0);
    m.arena.strikers[opp_mid].pos = Vec2::new(40.0, 180.0); // Off-axis unmarked enemy
    m.arena.core.pos = Vec2::new(60.0, -240.0);

    ai::execute_striker_card_in_lab(
        &mut m.arena,
        est_idx,
        CardId::EstelleKnockbackBolts,
        MoveTarget::None,
        Some(Vec2::new(200.0, 0.0)), // straight +X
        0,
        &mut evs,
    );
    assert_eq!(m.arena.projectiles.len(), 1);
    assert_eq!(m.arena.strikers[est_idx].pending_burst_shots.len(), (kb_cnt - 1) as usize);
    assert!(
        m.arena.projectiles[0].vel.y.abs() < 1e-3 && m.arena.projectiles[0].vel.x > 500.0,
        "Unmarked Knockback Bolt must fire straight in front (vel={:?})",
        m.arena.projectiles[0].vel
    );
    for step in 65..88 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.2, 45.0, step, &mut evs);
    }
    assert!(
        !m.arena.projectiles.is_empty()
            && m.arena.projectiles.iter().all(|p| p.vel.y.abs() < 1e-3),
        "All 3 sequential bolts must fly straight ahead when nothing is Marked (projs={:?})",
        m.arena.projectiles.iter().map(|p| p.vel).collect::<Vec<_>>()
    );

    // 3b. Knockback Bolts WITH Marked off-axis target: bolts curve/home to hit the Marked target
    m.arena.projectiles.clear();
    m.arena.strikers[est_idx].pending_burst_shots.clear();
    m.arena.strikers[opp_mid].pos = Vec2::new(50.0, 185.0);
    m.arena.strikers[opp_mid].add_status(StatusKind::Marked, 6.0, 1.0);
    let mid_stag_before = m.arena.strikers[opp_mid].stagger;
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        est_idx,
        CardId::EstelleKnockbackBolts,
        MoveTarget::None,
        Some(Vec2::new(200.0, 0.0)),
        0,
        &mut evs,
    );
    for step in 90..135 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.2, 45.0, step, &mut evs);
    }
    assert!(
        m.arena.strikers[opp_mid].stagger < mid_stag_before - 30.0,
        "Marked Knockback Bolts must seek & hit off-axis Marked enemy"
    );

    // 4. Stun Bolts: stuns hit enemy for 2.0s AND stops moving Core dead
    m.arena.projectiles.clear();
    m.arena.strikers[est_idx].pending_burst_shots.clear();
    m.arena.strikers[opp_mid].statuses.clear();
    m.arena.strikers[opp_mid].hitstun_timer = 0.0;
    m.arena.strikers[opp_mid].knockback_vel = Vec2::ZERO;
    m.arena.strikers[opp_mid].vel = Vec2::ZERO;
    m.arena.strikers[opp_mid].stagger = m.arena.strikers[opp_mid].derived().max_stagger;
    m.arena.strikers[opp_mid].evade_cooldown = 99.0;
    m.arena.strikers[opp_mid].pos = Vec2::new(-40.0, 0.0);
    m.arena.core.pos = Vec2::new(0.0, -340.0);
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        est_idx,
        CardId::EstelleStunBolts,
        MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Midfield,
        },
        Some(Vec2::new(-40.0, 0.0)),
        0,
        &mut evs,
    );
    for step in 135..150 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.2, 45.0, step, &mut evs);
    }
    assert!(
        m.arena.strikers[opp_mid].hitstun_timer >= 0.95,
        "Stun Bolts must stun hit enemy (hitstun={:.2})",
        m.arena.strikers[opp_mid].hitstun_timer
    );

    // Stun Bolts stops a fast-moving Core dead
    m.arena.projectiles.clear();
    m.arena.strikers[est_idx].pending_burst_shots.clear();
    m.arena.strikers[opp_mid].pos = Vec2::new(600.0, 320.0);
    m.arena.core.pos = Vec2::new(-70.0, 0.0);
    m.arena.core.vel = Vec2::new(-720.0, 180.0);
    m.arena.core.mark_for_team(TeamSide::Player, 6.0);
    let stop_core_aim = m.arena.core.pos;
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        est_idx,
        CardId::EstelleStunBolts,
        MoveTarget::Core,
        Some(stop_core_aim),
        0,
        &mut evs,
    );
    for step in 150..162 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.2, 45.0, step, &mut evs);
    }
    assert!(
        m.arena.core.vel.length() < 1e-2,
        "Stun Bolts must stop the Core dead when hitting it (vel={:?})",
        m.arena.core.vel
    );

    // 5. True Shot: launches 1 piercing shot per Marked target (3 Marked = 3 piercing shots) and 1 straight when 0 Marked
    m.arena.projectiles.clear();
    m.arena.strikers[est_idx].pending_burst_shots.clear();
    m.arena.core.marked_by_team = [0.0, 0.0];
    for s in &mut m.arena.strikers {
        s.statuses.clear();
    }
    ai::execute_striker_card_in_lab(
        &mut m.arena,
        est_idx,
        CardId::EstelleTrueShot,
        MoveTarget::None,
        Some(Vec2::new(200.0, 0.0)),
        0,
        &mut evs,
    );
    assert_eq!(
        m.arena.projectiles.len(),
        1,
        "True Shot with 0 Marked targets must launch 1 piercing projectile"
    );
    assert!(m.arena.projectiles[0].pierce_players && m.arena.projectiles[0].pierce_core);

    // Mark 2 enemies + Core = 3 Marked targets -> launches 3 piercing projectiles that pierce through!
    m.arena.projectiles.clear();
    m.arena.strikers[opp_mid].pos = Vec2::new(40.0, 150.0);
    m.arena.strikers[opp_str].pos = Vec2::new(80.0, -140.0);
    m.arena.strikers[opp_mid].add_status(StatusKind::Marked, 6.0, 1.0);
    m.arena.strikers[opp_str].add_status(StatusKind::Marked, 6.0, 1.0);
    m.arena.core.pos = Vec2::new(220.0, 0.0);
    m.arena.core.vel = Vec2::ZERO;
    m.arena.core.mark_for_team(TeamSide::Player, 6.0);

    ai::execute_striker_card_in_lab(
        &mut m.arena,
        est_idx,
        CardId::EstelleTrueShot,
        MoveTarget::None,
        Some(Vec2::new(200.0, 0.0)),
        0,
        &mut evs,
    );
    assert_eq!(
        m.arena.projectiles.len(),
        3,
        "True Shot with 2 Marked players + 1 Marked Core must launch 3 projectiles"
    );
    for step in 162..200 {
        physics::step_physics(&mut m.arena, 1.0 / 60.0, 0.2, 45.0, step, &mut evs);
    }
    assert!(
        m.arena.strikers[opp_mid].knockback_vel.length() > 200.0
            || m.arena.strikers[opp_mid].pos.distance(Vec2::new(40.0, 150.0)) > 20.0,
        "True Shot must hit & heavily knock back Marked enemy 1"
    );
    assert!(
        m.arena.core.vel.length() > 400.0,
        "True Shot must also pierce/propel Marked Core"
    );
    assert_eq!(
        m.arena.projectiles.len(),
        3,
        "True Shot projectiles must pierce targets without despawning"
    );
}


#[test]
fn live_match_simulation_estelle_reign_archer() {
    use os_core::{ai, build_archetype_preset_deck};

    let archer_deck = build_archetype_preset_deck(StrikerId::Estelle, 2);
    let mut mark_shot = 0usize;
    let mut kb_bolts = 0usize;
    let mut stun_bolts = 0usize;
    let mut true_shot = 0usize;

    for (mi, seed) in [8401_u64, 8402, 8403].into_iter().enumerate() {
        let p_ids = [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette];
        let o_ids = [StrikerId::Era, StrikerId::Kai, StrikerId::X];
        let p_decks: [Option<Vec<_>>; 3] = [
            Some(build_archetype_preset_deck(p_ids[0], mi % 3)),
            Some(archer_deck.clone()),
            Some(build_archetype_preset_deck(p_ids[2], (mi + 1) % 3)),
        ];
        let mut m = MatchState::new_seeded_with_decks(
            p_ids,
            o_ids,
            &p_decks,
            seed,
            MatchConfig::default(),
        );
        let mut ev_cursor = 0usize;
        for _ in 0..8 {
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
            for ev in &m.events[ev_cursor..] {
                if let EventTag::AbilityCast(cid) = ev.tag {
                    match cid {
                        CardId::EstelleMarkingShot => mark_shot += 1,
                        CardId::EstelleKnockbackBolts => kb_bolts += 1,
                        CardId::EstelleStunBolts => stun_bolts += 1,
                        CardId::EstelleTrueShot => true_shot += 1,
                        _ => {}
                    }
                }
            }
            ev_cursor = m.events.len();
        }
    }
    println!(
        "[LIVE SIM 3M] Estelle Reign Archer | MarkingShot={} KnockbackBolts={} StunBolts={} TrueShot={}",
        mark_shot, kb_bolts, stun_bolts, true_shot
    );
    assert!(
        mark_shot >= 4 && kb_bolts >= 4 && stun_bolts >= 2 && true_shot >= 2,
        "Estelle Reign Archer must cast all 4 kit abilities cleanly (Mark={}, KB={}, Stun={}, TrueShot={})",
        mark_shot, kb_bolts, stun_bolts, true_shot
    );
}

