use super::expansion::Kit;
use crate::blueprint::*;
use crate::cards::CardId::*;
use crate::roster::StrikerId;
use crate::stats::{RoleSlot, StatusKind};

pub(super) static KIT: Kit = Kit::new(
    StrikerId::Drekar,
    "Drek'ar",
    "The Intimidating Invader",
    "Ambush Forward",
    RoleSlot::Striker,
    [67.0, 69.0, 56.0, 65.0, 51.0, 30.0],
    [83, 166, 142],
    ["Scattergun", "Ambush", "Tracker"],
    [
        // Scattergun
        (DrekarSlugRound, "Slug Round", 10.0, "Fire a short heavy slug.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1800.0, lifetime: 0.2, radius: 22.0,
                damage: 96.0, knockback: 210.0, core_speed: 805.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (DrekarMuzzleCheck, "Muzzle Check", 10.0, "Interrupt at point blank.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 145.0, half_width: 53.0,
                damage: 85.0, knockback: 195.0, core_speed: 770.0,
                stun_secs: 0.2,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (DrekarBuckshot, "Buckshot", 20.0, "Spread three pellets at close range.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1510.0, lifetime: 0.26, radius: 17.0,
                damage: 68.0, knockback: 125.0, core_speed: 840.0,
                count: 3,
                spread_rad: 0.24,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (DrekarFullChoke, "Full Choke", 30.0, "Fire four tightly grouped pellets.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1820.0, lifetime: 0.29, radius: 19.0,
                damage: 74.0, knockback: 155.0, core_speed: 995.0,
                count: 4,
                spread_rad: 0.14,
                ..Default::default()
            }),
            ..Default::default()
        }),
        // Ambush
        (DrekarCloakShift, "Cloak Shift", 10.0, "Evade incoming hits for 0.65s.", || MoveBlueprint {
            self_status: Some((StatusKind::Evading, 0.65, 1.0)),
            ..Default::default()
        }),
        (DrekarFlankRush, "Flank Rush", 10.0, "Close the distance quickly.", || MoveBlueprint {
            dash: Some(BlueprintDashSpec {
                distance: 195.0, speed: 1100.0,
                damage: 84.0, knockback: 175.0, core_speed: 805.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (DrekarBlindSide, "Blind Side", 20.0, "Deal 50% more knockback up close.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 186.0, half_width: 60.0,
                damage: 145.0, knockback: 300.0, core_speed: 910.0,
                close_sweetspot_dist: 110.0,
                close_sweetspot_kb_mult: 1.5,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (DrekarPredatorDive, "Predator Dive", 30.0, "Pounce onto a target and stun it.", || MoveBlueprint {
            leap: Some(BlueprintLeapSpec {
                range: 345.0, radius: 145.0, apex_height: 95.0,
                damage: 200.0, knockback: 420.0, core_speed: 1020.0,
                stun_secs: 0.52,
                ..Default::default()
            }),
            ..Default::default()
        }),
        // Tracker
        (DrekarScentTrail, "Scent Trail", 10.0, "Mark the Core or an opponent for 4s.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1450.0, lifetime: 0.48, radius: 17.0,
                damage: 70.0, knockback: 140.0, core_speed: 760.0,
                apply_mark_secs: 4.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (DrekarTarShot, "Tar Shot", 10.0, "Slow a fleeing target.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1320.0, lifetime: 0.44, radius: 22.0,
                damage: 78.0, knockback: 160.0, core_speed: 780.0,
                slow_on_hit: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (DrekarBloodhound, "Bloodhound", 20.0, "Send a seeker after a marked target.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1520.0, lifetime: 0.53, radius: 21.0,
                damage: 132.0, knockback: 260.0, core_speed: 900.0,
                seek_marked: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (DrekarPackHunt, "Pack Hunt", 30.0, "Fire a seeker at each marked target.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1700.0, lifetime: 0.59, radius: 24.0,
                damage: 170.0, knockback: 355.0, core_speed: 1020.0,
                seek_marked: true,
                per_marked_target: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
    ],
);
