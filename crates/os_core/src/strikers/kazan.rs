use super::expansion::Kit;
use crate::blueprint::*;
use crate::cards::CardId::*;
use crate::roster::StrikerId;
use crate::stats::{RoleSlot, StatusKind};

pub(super) static KIT: Kit = Kit::new(
    StrikerId::Kazan,
    "Kazan",
    "The Loose Cannon",
    "Umbrella Duelist",
    RoleSlot::Striker,
    [59.0, 72.0, 57.0, 74.0, 54.0, 28.0],
    [206, 52, 82],
    ["Closed Point", "Open Canopy", "Quick Change"],
    [
        // Closed Point
        (KazanFerrule, "Ferrule", 10.0, "Jab with the umbrella tip for extra edge damage.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 201.0, half_width: 36.0,
                damage: 83.0, knockback: 174.0, core_speed: 810.0,
                edge_sweetspot_dmg_mult: 1.5,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (KazanRainCheck, "Rain Check", 10.0, "Rush the first target and stop on contact.", || MoveBlueprint {
            dash: Some(BlueprintDashSpec {
                distance: 191.0, speed: 1150.0,
                damage: 75.0, knockback: 188.0, core_speed: 792.0,
                stop_on_first_hit: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (KazanHookHandle, "Hook Handle", 20.0, "Hook a distant rival and briefly stun them.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 355.0, half_width: 35.0,
                damage: 99.0, knockback: 120.0, core_speed: 779.0,
                pull_first_target: true, stun_secs: 0.33,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (KazanCloudburst, "Cloudburst", 30.0, "Deal 55% more knockback at close range.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 249.0, half_width: 54.0,
                damage: 194.0, knockback: 400.0, core_speed: 1090.0,
                close_sweetspot_dist: 145.0, close_sweetspot_kb_mult: 1.55,
                ..Default::default()
            }),
            ..Default::default()
        }),
        // Open Canopy
        (KazanCanopy, "Canopy", 10.0, "Open the umbrella for 82 Guard and a 1.5s shield.", || MoveBlueprint {
            guard_gain: 82.0,
            self_status: Some((StatusKind::Shielded, 1.5, 1.0)),
            ..Default::default()
        }),
        (KazanRainDance, "Rain Dance", 10.0, "Spin the canopy through a tight circle.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 157.0, half_width: 56.0,
                damage: 75.0, knockback: 218.0, core_speed: 787.0,
                is_radial: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (KazanParasolGlide, "Parasol Glide", 20.0, "Glide into a crowd and stun rivals on landing.", || MoveBlueprint {
            leap: Some(BlueprintLeapSpec {
                range: 300.0, radius: 132.0, apex_height: 118.0,
                damage: 119.0, knockback: 267.0, core_speed: 887.0,
                stun_secs: 0.23,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (KazanEyeWall, "Eye Wall", 30.0, "Spin three times and cleanse debuffs.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 227.0, half_width: 63.0,
                damage: 72.0, knockback: 189.0, core_speed: 945.0,
                is_radial: true, swings: 3, swing_interval: 0.21,
                ..Default::default()
            }),
            cleanse_status_immune_secs: 1.0,
            ..Default::default()
        }),
        // Quick Change
        (KazanQuickRelease, "Quick Release", 10.0, "Pop the canopy open and gain 38 Guard.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 144.0, half_width: 85.0,
                damage: 73.0, knockback: 187.0, core_speed: 810.0,
                ..Default::default()
            }),
            guard_gain: 38.0,
            ..Default::default()
        }),
        (KazanSwitchback, "Switchback", 10.0, "Snap shut and rush forward. Gain Haste for 1.5s.", || MoveBlueprint {
            dash: Some(BlueprintDashSpec {
                distance: 168.0, speed: 1020.0,
                damage: 62.0, knockback: 149.0, core_speed: 754.0,
                ..Default::default()
            }),
            self_status: Some((StatusKind::Haste, 1.5, 0.85)),
            ..Default::default()
        }),
        (KazanDoubleTake, "Double Take", 20.0, "Jab twice from opposite sides.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 207.0, half_width: 51.0,
                damage: 79.0, knockback: 178.0, core_speed: 859.0,
                swings: 2, swing_interval: 0.14, alternating_lateral_offset: 31.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (KazanSuddenSquall, "Sudden Squall", 30.0, "Leap into a slam with 75 Guard.", || MoveBlueprint {
            leap: Some(BlueprintLeapSpec {
                range: 336.0, radius: 146.0, apex_height: 132.0,
                damage: 169.0, knockback: 356.0, core_speed: 1060.0,
                stun_secs: 0.37,
                ..Default::default()
            }),
            guard_gain: 75.0,
            ..Default::default()
        }),
    ],
);
