use super::expansion::Kit;
use crate::blueprint::*;
use crate::cards::CardId::*;
use crate::roster::StrikerId;
use crate::stats::{RoleSlot, StatusKind};

pub(super) static KIT: Kit = Kit::new(
    StrikerId::AiMi,
    "Ai.Mi",
    "The Girl Who Glitched",
    "Digital Playmaker",
    RoleSlot::Midfield,
    [45.0, 58.0, 60.0, 75.0, 77.0, 24.0],
    [238, 97, 165],
    ["Rapid Fire", "Glitch Step", "Patch Notes"],
    [
        // Rapid Fire
        (AiMiPing, "Ping", 10.0, "Flick a fast pixel bolt.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1810.0, lifetime: 0.4, radius: 14.0,
                damage: 80.0, knockback: 160.0, core_speed: 810.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (AiMiDoubleClick, "Double Click", 10.0, "Send two quick pulses.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1550.0, lifetime: 0.38, radius: 15.0,
                damage: 55.0, knockback: 110.0, core_speed: 760.0,
                count: 2,
                burst_interval: 0.17,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (AiMiPacketBurst, "Packet Burst", 20.0, "Stream three pulses down one lane.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1610.0, lifetime: 0.44, radius: 17.0,
                damage: 65.0, knockback: 125.0, core_speed: 855.0,
                count: 3,
                burst_interval: 0.16,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (AiMiAutoRepeat, "Auto Repeat", 30.0, "Hold a lane with five rapid pulses.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1660.0, lifetime: 0.5, radius: 18.0,
                damage: 70.0, knockback: 145.0, core_speed: 920.0,
                count: 5,
                burst_interval: 0.19,
                ..Default::default()
            }),
            ..Default::default()
        }),
        // Glitch Step
        (AiMiCursorHop, "Cursor Hop", 10.0, "Hop to a nearby intercept.", || MoveBlueprint {
            leap: Some(BlueprintLeapSpec {
                range: 210.0, radius: 90.0, apex_height: 65.0,
                damage: 78.0, knockback: 160.0, core_speed: 770.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (AiMiLagSpike, "Lag Spike", 10.0, "Slow the first rival hit.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1450.0, lifetime: 0.39, radius: 18.0,
                damage: 75.0, knockback: 145.0, core_speed: 790.0,
                slow_on_hit: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (AiMiSkipFrame, "Skip Frame", 20.0, "Evade for 0.4s during a fast dash.", || MoveBlueprint {
            dash: Some(BlueprintDashSpec {
                distance: 298.0, speed: 1480.0,
                damage: 122.0, knockback: 265.0, core_speed: 895.0,
                ..Default::default()
            }),
            self_status: Some((StatusKind::Evading, 0.4, 1.0)),
            ..Default::default()
        }),
        (AiMiHardReset, "Hard Reset", 30.0, "Clear nearby rivals and cleanse for 2s.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 255.0, half_width: 85.0,
                damage: 170.0, knockback: 420.0, core_speed: 1040.0,
                is_radial: true,
                ..Default::default()
            }),
            cleanse_status_immune_secs: 2.0,
            ..Default::default()
        }),
        // Patch Notes
        (AiMiSpeedPatch, "Speed Patch", 10.0, "Boost one ally for 3.2s.", || MoveBlueprint {
            ally_status: Some((StatusKind::Haste, 3.2, 1.0, false)),
            ..Default::default()
        }),
        (AiMiDataCut, "Data Cut", 10.0, "Cut a narrow lane with a pixel ribbon.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 295.0, half_width: 36.0,
                damage: 81.0, knockback: 165.0, core_speed: 820.0,
                is_beam: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (AiMiHotFix, "Hot Fix", 20.0, "Charge an ally’s next strike and gain 80 Guard.", || MoveBlueprint {
            ally_status: Some((StatusKind::CoreDynamo, 4.5, 1.0, false)),
            guard_gain: 80.0,
            ..Default::default()
        }),
        (AiMiSystemUpdate, "System Update", 30.0, "Pierce defenders and hasten the team for 2s.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1620.0, lifetime: 0.54, radius: 26.0,
                damage: 155.0, knockback: 305.0, core_speed: 1020.0,
                pierce_players: true,
                ..Default::default()
            }),
            ally_status: Some((StatusKind::Haste, 2.0, 1.0, true)),
            ..Default::default()
        }),
    ],
);
