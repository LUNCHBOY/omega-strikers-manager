use super::expansion::Kit;
use crate::blueprint::*;
use crate::cards::CardId::*;
use crate::roster::StrikerId;
use crate::stats::{RoleSlot, StatusKind};

pub(super) static KIT: Kit = Kit::new(
    StrikerId::Rune,
    "Rune",
    "The Haunted Shadow",
    "Shadow Controller",
    RoleSlot::Midfield,
    [55.0, 60.0, 57.0, 64.0, 72.0, 28.0],
    [118, 99, 214],
    ["Voidwalker", "Nightfall", "Twin Shadows"],
    [
        // Voidwalker
        (RuneShadowStep, "Shadow Step", 10.0, "Slip forward with a shadow trail.", || MoveBlueprint {
            dash: Some(BlueprintDashSpec {
                distance: 210.0, speed: 1120.0,
                damage: 76.0, knockback: 175.0, core_speed: 810.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (RuneDuskVeil, "Dusk Veil", 10.0, "Evade hits for 0.72s.", || MoveBlueprint {
            self_status: Some((StatusKind::Evading, 0.72, 1.0)),
            ..Default::default()
        }),
        (RuneVoidLeap, "Void Leap", 20.0, "Leap into the fray and stun.", || MoveBlueprint {
            leap: Some(BlueprintLeapSpec {
                range: 295.0, radius: 132.0, apex_height: 96.0,
                damage: 134.0, knockback: 270.0, core_speed: 850.0,
                stun_secs: 0.29,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (RuneEclipse, "Eclipse", 30.0, "Shrink nearby rivals for 2.5s.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 245.0, half_width: 70.0,
                damage: 168.0, knockback: 395.0, core_speed: 995.0,
                is_radial: true,
                shrink_secs: 2.5,
                ..Default::default()
            }),
            ..Default::default()
        }),
        // Nightfall
        (RuneDarkThread, "Dark Thread", 10.0, "Shrink enemies along a thin beam.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 340.0, half_width: 29.0,
                damage: 75.0, knockback: 150.0, core_speed: 765.0,
                is_beam: true,
                shrink_secs: 2.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (RuneGloom, "Gloom", 10.0, "Slow a target in the dark.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1340.0, lifetime: 0.47, radius: 22.0,
                damage: 74.0, knockback: 145.0, core_speed: 780.0,
                slow_on_hit: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (RuneMidnightBell, "Midnight Bell", 20.0, "Shrink the surrounding pack for 3s.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 206.0, half_width: 70.0,
                damage: 125.0, knockback: 265.0, core_speed: 870.0,
                is_radial: true,
                shrink_secs: 3.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (RuneBlackout, "Blackout", 30.0, "Stun and shrink an entire lane.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 495.0, half_width: 58.0,
                damage: 160.0, knockback: 355.0, core_speed: 990.0,
                is_beam: true,
                shrink_secs: 4.0,
                stun_secs: 0.42,
                ..Default::default()
            }),
            ..Default::default()
        }),
        // Twin Shadows
        (RuneShadeBolt, "Shade Bolt", 10.0, "Mark a target for 3.2s.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1560.0, lifetime: 0.46, radius: 16.0,
                damage: 72.0, knockback: 150.0, core_speed: 780.0,
                apply_mark_secs: 3.2,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (RuneSplitImage, "Split Image", 10.0, "Fork a shadow in two.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1480.0, lifetime: 0.45, radius: 15.0,
                damage: 54.0, knockback: 110.0, core_speed: 755.0,
                count: 2,
                spread_rad: 0.19,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (RuneSecondSelf, "Second Self", 20.0, "Echo a shot after a short delay.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1650.0, lifetime: 0.5, radius: 19.0,
                damage: 82.0, knockback: 160.0, core_speed: 860.0,
                count: 2,
                burst_interval: 0.27,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (RuneShadowChorus, "Shadow Chorus", 30.0, "Three shadows echo toward the nearest mark.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1770.0, lifetime: 0.55, radius: 22.0,
                damage: 79.0, knockback: 155.0, core_speed: 925.0,
                seek_marked: true,
                count: 3,
                burst_interval: 0.28,
                ..Default::default()
            }),
            ..Default::default()
        }),
    ],
);
