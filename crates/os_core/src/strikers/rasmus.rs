use super::expansion::Kit;
use crate::blueprint::*;
use crate::cards::CardId::*;
use crate::roster::StrikerId;
use crate::stats::{RoleSlot, StatusKind};

pub(super) static KIT: Kit = Kit::new(
    StrikerId::Rasmus,
    "Rasmus",
    "The Opportunist",
    "Hook Forward",
    RoleSlot::Striker,
    [63.0, 73.0, 52.0, 58.0, 65.0, 30.0],
    [170, 212, 82],
    ["Hook Master", "Reaper", "Hostile Takeover"],
    [
        // Hook Master
        (RasmusHookSweep, "Hook Sweep", 10.0, "Sweep a hooked blade.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 200.0, half_width: 61.0,
                damage: 89.0, knockback: 195.0, core_speed: 815.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (RasmusReelIn, "Reel In", 10.0, "Pull the first target into striking reach.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 314.0, half_width: 28.0,
                damage: 60.0, knockback: 90.0, core_speed: 760.0,
                pull_first_target: true,
                stun_secs: 0.18,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (RasmusSickleTwist, "Sickle Twist", 20.0, "Deal extra damage at the edge of a spin.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 209.0, half_width: 76.0,
                damage: 126.0, knockback: 310.0, core_speed: 885.0,
                is_radial: true,
                edge_sweetspot_dmg_mult: 1.45,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (RasmusDeathGrip, "Death Grip", 30.0, "Reel in a distant target and stun rivals.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 485.0, half_width: 43.0,
                damage: 155.0, knockback: 155.0, core_speed: 900.0,
                pull_first_target: true,
                stun_secs: 0.53,
                ..Default::default()
            }),
            ..Default::default()
        }),
        // Reaper
        (RasmusSharpEnd, "Sharp End", 10.0, "Strike with the tip of the scythe.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 186.0, half_width: 49.0,
                damage: 97.0, knockback: 203.0, core_speed: 810.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (RasmusClosingTime, "Closing Time", 10.0, "Close on a vulnerable rival.", || MoveBlueprint {
            dash: Some(BlueprintDashSpec {
                distance: 175.0, speed: 970.0,
                damage: 77.0, knockback: 190.0, core_speed: 780.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (RasmusHarvest, "Harvest", 20.0, "Reap bonus edge damage.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 232.0, half_width: 71.0,
                damage: 128.0, knockback: 295.0, core_speed: 910.0,
                is_radial: true,
                edge_sweetspot_dmg_mult: 1.55,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (RasmusSeverance, "Severance", 30.0, "Deliver a crushing close-range finisher.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 264.0, half_width: 82.0,
                damage: 212.0, knockback: 465.0, core_speed: 1085.0,
                close_sweetspot_dist: 145.0,
                close_sweetspot_kb_mult: 1.43,
                ..Default::default()
            }),
            ..Default::default()
        }),
        // Hostile Takeover
        (RasmusFinePrint, "Fine Print", 10.0, "Mark an enemy or the Core for 4s.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1540.0, lifetime: 0.41, radius: 20.0,
                damage: 72.0, knockback: 140.0, core_speed: 760.0,
                apply_mark_secs: 4.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (RasmusFastTrack, "Fast Track", 10.0, "Gain speed for 3.5s.", || MoveBlueprint {
            self_status: Some((StatusKind::Haste, 3.5, 1.0)),
            ..Default::default()
        }),
        (RasmusLiquidate, "Liquidate", 20.0, "Rush into the first target.", || MoveBlueprint {
            dash: Some(BlueprintDashSpec {
                distance: 252.0, speed: 1120.0,
                damage: 140.0, knockback: 295.0, core_speed: 895.0,
                stop_on_first_hit: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (RasmusCollectionDay, "Collection Day", 30.0, "Stun a broad lane with the chain.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 310.0, half_width: 74.0,
                damage: 172.0, knockback: 395.0, core_speed: 1020.0,
                stun_secs: 0.62,
                ..Default::default()
            }),
            ..Default::default()
        }),
    ],
);
