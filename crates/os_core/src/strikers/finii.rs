use super::expansion::Kit;
use crate::blueprint::*;
use crate::cards::CardId::*;
use crate::roster::StrikerId;
use crate::stats::{RoleSlot, StatusKind};

pub(super) static KIT: Kit = Kit::new(
    StrikerId::Finii,
    "Finii",
    "The Tenacious Trickster",
    "Card Magician",
    RoleSlot::Midfield,
    [43.0, 63.0, 58.0, 68.0, 81.0, 24.0],
    [196, 104, 232],
    ["Sleight of Hand", "Bad Omen", "Big Finish"],
    [
        // Sleight of Hand
        (FiniiCardFlick, "Card Flick", 10.0, "Flick a fast, narrow card downfield.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1810.0, lifetime: 0.42, radius: 15.0,
                damage: 79.0, knockback: 155.0, core_speed: 825.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (FiniiDoubleDeal, "Double Deal", 10.0, "Throw a pair of cards that slow on hit.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1350.0, lifetime: 0.4, radius: 15.0,
                damage: 48.0, knockback: 98.0, core_speed: 740.0,
                count: 2, spread_rad: 0.16, slow_on_hit: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (FiniiFalseShuffle, "False Shuffle", 20.0, "Deal three cards in the same lane.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1520.0, lifetime: 0.46, radius: 17.0,
                damage: 58.0, knockback: 140.0, core_speed: 820.0,
                count: 3, burst_interval: 0.13,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (FiniiRoyalFlush, "Royal Flush", 30.0, "Fan out five piercing cards.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1540.0, lifetime: 0.51, radius: 19.0,
                damage: 67.0, knockback: 168.0, core_speed: 956.0,
                count: 5, spread_rad: 0.17, pierce_players: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        // Bad Omen
        (FiniiBadLuck, "Bad Luck", 10.0, "Mark the first target for 4s.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1500.0, lifetime: 0.46, radius: 20.0,
                damage: 55.0, knockback: 120.0, core_speed: 745.0,
                apply_mark_secs: 4.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (FiniiPocketTrick, "Pocket Trick", 10.0, "Shrink nearby rivals for 2s.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 151.0, half_width: 56.0,
                damage: 63.0, knockback: 145.0, core_speed: 761.0,
                is_radial: true, shrink_secs: 2.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (FiniiMarkedDeck, "Marked Deck", 20.0, "Seek a marked target and stun it.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1580.0, lifetime: 0.5, radius: 22.0,
                damage: 116.0, knockback: 222.0, core_speed: 875.0,
                seek_marked: true, stun_secs: 0.28,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (FiniiLoadedDice, "Loaded Dice", 30.0, "Send two heavy shots after a mark.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1410.0, lifetime: 0.64, radius: 28.0,
                damage: 106.0, knockback: 264.0, core_speed: 949.0,
                count: 2, burst_interval: 0.24, seek_marked: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        // Big Finish
        (FiniiSilkPull, "Silk Pull", 10.0, "Pull the first target into the act.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 302.0, half_width: 29.0,
                damage: 56.0, knockback: 105.0, core_speed: 765.0,
                pull_first_target: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (FiniiTrapDoor, "Trap Door", 10.0, "Vault over traffic and evade hits for 0.45s.", || MoveBlueprint {
            leap: Some(BlueprintLeapSpec {
                range: 192.0, radius: 78.0, apex_height: 60.0,
                damage: 62.0, knockback: 139.0, core_speed: 732.0,
                ..Default::default()
            }),
            self_status: Some((StatusKind::Evading, 0.45, 1.0)),
            ..Default::default()
        }),
        (FiniiCenterStage, "Center Stage", 20.0, "Stun rivals caught inside the ring.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 190.0, half_width: 65.0,
                damage: 99.0, knockback: 183.0, core_speed: 810.0,
                is_radial: true, stun_secs: 0.51,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (FiniiGrandReveal, "Grand Reveal", 30.0, "Charge briefly, then fling nearby targets away.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 266.0, half_width: 83.0,
                damage: 171.0, knockback: 425.0, core_speed: 1040.0,
                is_radial: true, close_sweetspot_dist: 150.0, close_sweetspot_kb_mult: 1.3,
                ..Default::default()
            }),
            channel_windup_secs: 0.32,
            ..Default::default()
        }),
    ],
);
