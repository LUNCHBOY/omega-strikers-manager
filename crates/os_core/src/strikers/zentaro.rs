use super::expansion::Kit;
use crate::blueprint::*;
use crate::cards::CardId::*;
use crate::roster::StrikerId;
use crate::stats::{RoleSlot, StatusKind};

pub(super) static KIT: Kit = Kit::new(
    StrikerId::Zentaro,
    "Zentaro",
    "The Wandering Blade",
    "Sword Forward",
    RoleSlot::Striker,
    [49.0, 66.0, 60.0, 81.0, 51.0, 26.0],
    [104, 204, 189],
    ["Quickdraw", "Flowing Steel", "Wind Cutter"],
    [
        // Quickdraw
        (ZentaroFlashCut, "Flash Cut", 10.0, "Draw and dash through a target.", || MoveBlueprint {
            dash: Some(BlueprintDashSpec {
                distance: 192.0, speed: 1320.0,
                damage: 85.0, knockback: 172.0, core_speed: 815.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (ZentaroBladeGuard, "Blade Guard", 10.0, "Raise a guard for 2.2s.", || MoveBlueprint {
            self_status: Some((StatusKind::Shielded, 2.2, 1.0)),
            guard_gain: 65.0,
            ..Default::default()
        }),
        (ZentaroPassingBlade, "Passing Blade", 20.0, "Rush past a rival with protection.", || MoveBlueprint {
            dash: Some(BlueprintDashSpec {
                distance: 275.0, speed: 1450.0,
                damage: 136.0, knockback: 265.0, core_speed: 905.0,
                shield_self: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (ZentaroFinalDraw, "Final Draw", 30.0, "Cut through a lane while evading for 0.4s.", || MoveBlueprint {
            dash: Some(BlueprintDashSpec {
                distance: 370.0, speed: 1650.0,
                damage: 193.0, knockback: 430.0, core_speed: 1060.0,
                ..Default::default()
            }),
            self_status: Some((StatusKind::Evading, 0.4, 1.0)),
            ..Default::default()
        }),
        // Flowing Steel
        (ZentaroSteelArc, "Steel Arc", 10.0, "Swing a long blade.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 195.0, half_width: 48.0,
                damage: 95.0, knockback: 195.0, core_speed: 825.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (ZentaroFootwork, "Footwork", 10.0, "Gain speed for 3s.", || MoveBlueprint {
            self_status: Some((StatusKind::Haste, 3.0, 1.0)),
            ..Default::default()
        }),
        (ZentaroCrossCut, "Cross Cut", 20.0, "Slash twice from opposite sides.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 207.0, half_width: 55.0,
                damage: 88.0, knockback: 170.0, core_speed: 855.0,
                swings: 2,
                swing_interval: 0.15,
                alternating_lateral_offset: 28.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (ZentaroThousandPetals, "Thousand Petals", 30.0, "Unleash four circular cuts.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 222.0, half_width: 72.0,
                damage: 62.0, knockback: 116.0, core_speed: 885.0,
                swings: 4,
                swing_interval: 0.13,
                is_radial: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        // Wind Cutter
        (ZentaroWindArc, "Wind Arc", 10.0, "Launch a blade of wind.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1780.0, lifetime: 0.39, radius: 18.0,
                damage: 82.0, knockback: 160.0, core_speed: 800.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (ZentaroRisingGust, "Rising Gust", 10.0, "Stun with a rising cut.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 176.0, half_width: 60.0,
                damage: 88.0, knockback: 205.0, core_speed: 795.0,
                stun_secs: 0.21,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (ZentaroTwinGale, "Twin Gale", 20.0, "Send two diverging gusts.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1670.0, lifetime: 0.47, radius: 21.0,
                damage: 93.0, knockback: 155.0, core_speed: 900.0,
                count: 2,
                spread_rad: 0.17,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (ZentaroTyphoon, "Typhoon", 30.0, "Slice through a full lane.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 544.0, half_width: 68.0,
                damage: 180.0, knockback: 400.0, core_speed: 1110.0,
                is_beam: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
    ],
);
