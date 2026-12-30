use super::expansion::Kit;
use crate::blueprint::*;
use crate::cards::CardId::*;
use crate::roster::StrikerId;
use crate::stats::{RoleSlot, StatusKind};

pub(super) static KIT: Kit = Kit::new(
    StrikerId::Luna,
    "Luna",
    "The Rocket Rookie",
    "Rocket Artillery",
    RoleSlot::Midfield,
    [43.0, 74.0, 53.0, 61.0, 69.0, 23.0],
    [245, 156, 66],
    ["Launch Pad", "Rocket Ride", "Demolition"],
    [
        // Launch Pad
        (LunaBottleRocket, "Bottle Rocket", 10.0, "Fire a quick long-range rocket.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1770.0, lifetime: 0.45, radius: 16.0,
                damage: 92.0, knockback: 180.0, core_speed: 840.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (LunaRangeFinder, "Range Finder", 10.0, "Mark an enemy or the Core for 3s.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1630.0, lifetime: 0.48, radius: 17.0,
                damage: 68.0, knockback: 125.0, core_speed: 770.0,
                apply_mark_secs: 3.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (LunaGuidedFlight, "Guided Flight", 20.0, "Track a marked target.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1640.0, lifetime: 0.56, radius: 22.0,
                damage: 135.0, knockback: 275.0, core_speed: 925.0,
                seek_marked: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (LunaMoonShot, "Moon Shot", 30.0, "Punch a rocket through the defense.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 2100.0, lifetime: 0.64, radius: 28.0,
                damage: 215.0, knockback: 450.0, core_speed: 1170.0,
                pierce_players: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        // Rocket Ride
        (LunaKickStart, "Kick Start", 10.0, "Rocket forward a short distance.", || MoveBlueprint {
            dash: Some(BlueprintDashSpec {
                distance: 200.0, speed: 1050.0,
                damage: 75.0, knockback: 155.0, core_speed: 800.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (LunaAfterburner, "Afterburner", 10.0, "Boost running speed for 3.5s.", || MoveBlueprint {
            self_status: Some((StatusKind::Haste, 3.5, 1.0)),
            ..Default::default()
        }),
        (LunaBlastOff, "Blast Off", 20.0, "Fire a rocket ahead, then slam down behind it.", || MoveBlueprint {
            leap: Some(BlueprintLeapSpec {
                range: 310.0, radius: 124.0, apex_height: 125.0,
                damage: 98.0, knockback: 235.0, core_speed: 930.0,
                ..Default::default()
            }),
            projectile: Some(BlueprintProjectileSpec {
                speed: 1510.0, lifetime: 0.30, radius: 17.0,
                damage: 55.0, knockback: 85.0, core_speed: 775.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (LunaCrashLanding, "Crash Landing", 30.0, "Fly across the court and stun on impact.", || MoveBlueprint {
            leap: Some(BlueprintLeapSpec {
                range: 425.0, radius: 175.0, apex_height: 160.0,
                damage: 205.0, knockback: 415.0, core_speed: 1060.0,
                stun_secs: 0.43,
                ..Default::default()
            }),
            ..Default::default()
        }),
        // Demolition
        (LunaSparkPlug, "Spark Plug", 10.0, "Light a fuse for one Burn.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1520.0, lifetime: 0.45, radius: 20.0,
                damage: 76.0, knockback: 145.0, core_speed: 800.0,
                burn_stacks: 1.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (LunaFlashPowder, "Flash Powder", 10.0, "Ignite opponents at close range.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 160.0, half_width: 68.0,
                damage: 85.0, knockback: 220.0, core_speed: 780.0,
                is_radial: true,
                burn_stacks: 1.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (LunaClusterBomb, "Cluster Bomb", 20.0, "Fan three burning rockets.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1440.0, lifetime: 0.48, radius: 19.0,
                damage: 79.0, knockback: 140.0, core_speed: 855.0,
                count: 3,
                spread_rad: 0.21,
                burn_stacks: 1.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (LunaGroundZero, "Ground Zero", 30.0, "Detonate a wide blast with three Burn.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 275.0, half_width: 90.0,
                damage: 188.0, knockback: 440.0, core_speed: 1030.0,
                is_radial: true,
                burn_stacks: 3.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
    ],
);
