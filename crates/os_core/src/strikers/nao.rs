use super::expansion::Kit;
use crate::blueprint::*;
use crate::cards::CardId::*;
use crate::roster::StrikerId;
use crate::stats::{RoleSlot, StatusKind};

pub(super) static KIT: Kit = Kit::new(
    StrikerId::Nao,
    "Nao",
    "The Strategist",
    "Drone Goalie",
    RoleSlot::Goalie,
    [59.0, 50.0, 71.0, 57.0, 85.0, 26.0],
    [75, 219, 164],
    ["Air Traffic", "Rapid Response", "Grid Control"],
    [
        // Air Traffic
        (NaoDronePatrol, "Drone Patrol", 10.0, "Sweep a fast drone through the lane.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1640.0, lifetime: 0.48, radius: 18.0,
                damage: 76.0, knockback: 159.0, core_speed: 825.0,
                pierce_players: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (NaoLockOn, "Lock On", 10.0, "Tag the first target for 4.5s.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1480.0, lifetime: 0.44, radius: 24.0,
                damage: 51.0, knockback: 115.0, core_speed: 751.0,
                apply_mark_secs: 4.5,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (NaoIntercept, "Intercept", 20.0, "Send a slowing interceptor after a mark.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1760.0, lifetime: 0.52, radius: 26.0,
                damage: 121.0, knockback: 231.0, core_speed: 855.0,
                seek_marked: true, slow_on_hit: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (NaoHostileBid, "Hostile Bid", 30.0, "Dispatch two guided drones in sequence.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1700.0, lifetime: 0.58, radius: 28.0,
                damage: 100.0, knockback: 258.0, core_speed: 1015.0,
                seek_marked: true, count: 2, burst_interval: 0.18,
                ..Default::default()
            }),
            ..Default::default()
        }),
        // Rapid Response
        (NaoFirstAid, "First Aid", 10.0, "Shield one ally for 2.8s.", || MoveBlueprint {
            ally_status: Some((StatusKind::Shielded, 2.8, 1.0, false)),
            ..Default::default()
        }),
        (NaoReinforcement, "Reinforcement", 10.0, "Fire two defensive drones and gain 50 Guard.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1350.0, lifetime: 0.38, radius: 20.0,
                damage: 41.0, knockback: 112.0, core_speed: 782.0,
                count: 2, spread_rad: 0.19,
                ..Default::default()
            }),
            guard_gain: 50.0,
            ..Default::default()
        }),
        (NaoFieldClinic, "Field Clinic", 20.0, "Shield the entire team for 2.5s.", || MoveBlueprint {
            ally_status: Some((StatusKind::Shielded, 2.5, 1.0, true)),
            ..Default::default()
        }),
        (NaoEmergencyLift, "Emergency Lift", 30.0, "Leap to clear danger. Grant team Haste for 2.5s.", || MoveBlueprint {
            leap: Some(BlueprintLeapSpec {
                range: 302.0, radius: 134.0, apex_height: 91.0,
                damage: 133.0, knockback: 320.0, core_speed: 991.0,
                stun_secs: 0.21,
                ..Default::default()
            }),
            ally_status: Some((StatusKind::Haste, 2.5, 1.0, true)),
            ..Default::default()
        }),
        // Grid Control
        (NaoCutPower, "Cut Power", 10.0, "Slow rivals along a drone flight path.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1320.0, lifetime: 0.47, radius: 20.0,
                damage: 61.0, knockback: 126.0, core_speed: 755.0,
                slow_on_hit: true, pierce_players: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (NaoRedTape, "Red Tape", 10.0, "Catch a charging rival in a short stun beam.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 256.0, half_width: 40.0,
                damage: 70.0, knockback: 149.0, core_speed: 750.0,
                is_beam: true, stun_secs: 0.29,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (NaoPowerGrid, "Power Grid", 20.0, "Launch three drones in a widening fan.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1410.0, lifetime: 0.53, radius: 22.0,
                damage: 67.0, knockback: 157.0, core_speed: 860.0,
                count: 3, spread_rad: 0.28,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (NaoShutdownOrder, "Shutdown Order", 30.0, "Charge a wide beam that stuns for 0.5s.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 485.0, half_width: 82.0,
                damage: 159.0, knockback: 360.0, core_speed: 1070.0,
                is_beam: true, stun_secs: 0.5,
                ..Default::default()
            }),
            channel_windup_secs: 0.36,
            ..Default::default()
        }),
    ],
);
