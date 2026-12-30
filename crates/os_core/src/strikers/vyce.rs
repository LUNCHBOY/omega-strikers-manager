use super::expansion::Kit;
use crate::blueprint::*;
use crate::cards::CardId::*;
use crate::roster::StrikerId;
use crate::stats::{RoleSlot, StatusKind};

pub(super) static KIT: Kit = Kit::new(
    StrikerId::Vyce,
    "Vyce",
    "The Rock Star",
    "Electric Midfielder",
    RoleSlot::Midfield,
    [52.0, 80.0, 55.0, 61.0, 68.0, 28.0],
    [182, 88, 241],
    ["High Voltage", "Stage Dive", "Amp Stack"],
    [
        // High Voltage
        (VyceLiveWire, "Live Wire", 10.0, "Fire a bolt that arcs through rivals.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1690.0, lifetime: 0.49, radius: 17.0,
                damage: 73.0, knockback: 157.0, core_speed: 796.0,
                pierce_players: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (VycePowerChord, "Power Chord", 10.0, "Slam the guitar and briefly stun a rival.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 164.0, half_width: 69.0,
                damage: 85.0, knockback: 191.0, core_speed: 778.0,
                stun_secs: 0.16,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (VyceTwinAmps, "Twin Amps", 20.0, "Split a chord into two stunning bolts.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1530.0, lifetime: 0.52, radius: 21.0,
                damage: 81.0, knockback: 192.0, core_speed: 884.0,
                count: 2, spread_rad: 0.2, stun_secs: 0.17,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (VyceChainReaction, "Chain Reaction", 30.0, "Pierce the line with a slowing bolt, then a second.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1700.0, lifetime: 0.55, radius: 24.0,
                damage: 99.0, knockback: 219.0, core_speed: 975.0,
                count: 2, burst_interval: 0.17, pierce_players: true, slow_on_hit: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        // Stage Dive
        (VyceStageDive, "Stage Dive", 10.0, "Hop over the front line and strike on landing.", || MoveBlueprint {
            leap: Some(BlueprintLeapSpec {
                range: 205.0, radius: 85.0, apex_height: 84.0,
                damage: 72.0, knockback: 171.0, core_speed: 777.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (VyceStaticCling, "Static Cling", 10.0, "Mark a target with static for 3.5s.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1660.0, lifetime: 0.38, radius: 21.0,
                damage: 56.0, knockback: 103.0, core_speed: 761.0,
                apply_mark_secs: 3.5,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (VyceFlashStep, "Flash Step", 20.0, "Dash to first contact and stun for 0.3s.", || MoveBlueprint {
            dash: Some(BlueprintDashSpec {
                distance: 266.0, speed: 1460.0,
                damage: 105.0, knockback: 255.0, core_speed: 899.0,
                stop_on_first_hit: true, grapple_stun_secs: 0.3,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (VyceLightningStrike, "Lightning Strike", 30.0, "Crash down in a bolt that stuns for 0.47s.", || MoveBlueprint {
            leap: Some(BlueprintLeapSpec {
                range: 356.0, radius: 139.0, apex_height: 117.0,
                damage: 175.0, knockback: 361.0, core_speed: 1004.0,
                stun_secs: 0.47,
                ..Default::default()
            }),
            ..Default::default()
        }),
        // Amp Stack
        (VyceSoundTest, "Sound Test", 10.0, "Slow an approaching rival with a low note.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1180.0, lifetime: 0.48, radius: 24.0,
                damage: 66.0, knockback: 125.0, core_speed: 752.0,
                slow_on_hit: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (VyceFeedback, "Feedback", 10.0, "Knock back everyone close to the amp.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 166.0, half_width: 52.0,
                damage: 65.0, knockback: 261.0, core_speed: 828.0,
                is_radial: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (VyceOverdrive, "Overdrive", 20.0, "Gain 99 Guard and 3.5s of increased power.", || MoveBlueprint {
            self_status: Some((StatusKind::Empowered, 3.5, 1.0)),
            guard_gain: 99.0,
            ..Default::default()
        }),
        (VyceSupernova, "Supernova", 30.0, "Charge a shockwave. Cleanse on release.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 281.0, half_width: 86.0,
                damage: 190.0, knockback: 464.0, core_speed: 1120.0,
                is_radial: true,
                ..Default::default()
            }),
            channel_windup_secs: 0.48,
            cleanse_status_immune_secs: 1.0,
            ..Default::default()
        }),
    ],
);
