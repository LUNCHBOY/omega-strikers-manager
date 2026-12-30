use super::expansion::Kit;
use crate::blueprint::*;
use crate::cards::CardId::*;
use crate::roster::StrikerId;
use crate::stats::{RoleSlot, StatusKind};

pub(super) static KIT: Kit = Kit::new(
    StrikerId::Asher,
    "Asher",
    "The Unbreakable Wall",
    "Shield Goalie",
    RoleSlot::Goalie,
    [86.0, 68.0, 62.0, 45.0, 65.0, 35.0],
    [245, 118, 68],
    ["Shieldbearer", "Vanguard", "Sun Forge"],
    [
        // Shieldbearer
        (AsherShieldTap, "Shield Tap", 10.0, "Block the lane and gain 55 Guard.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 174.0, half_width: 78.0,
                damage: 84.0, knockback: 220.0, core_speed: 820.0,
                ..Default::default()
            }),
            guard_gain: 55.0,
            ..Default::default()
        }),
        (AsherHoldFast, "Hold Fast", 10.0, "Gain 95 Guard and Shielded for 3s.", || MoveBlueprint {
            self_status: Some((StatusKind::Shielded, 3.0, 1.0)),
            guard_gain: 95.0,
            ..Default::default()
        }),
        (AsherGatekeeper, "Gatekeeper", 20.0, "Close hits shove harder and block the next hit.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 225.0, half_width: 85.0,
                damage: 140.0, knockback: 295.0, core_speed: 880.0,
                close_sweetspot_dist: 130.0,
                close_sweetspot_kb_mult: 1.45,
                unbreakable_on_close_sweetspot: 1,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (AsherIronHorizon, "Iron Horizon", 30.0, "Clear a wide lane and cancel one incoming hit.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 315.0, half_width: 115.0,
                damage: 185.0, knockback: 475.0, core_speed: 1110.0,
                ..Default::default()
            }),
            unbreakable_stacks: 1,
            ..Default::default()
        }),
        // Vanguard
        (AsherShoulderGuard, "Shoulder Guard", 10.0, "Drive forward behind a shield.", || MoveBlueprint {
            dash: Some(BlueprintDashSpec {
                distance: 155.0, speed: 880.0,
                damage: 90.0, knockback: 195.0, core_speed: 780.0,
                shield_self: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (AsherEscort, "Escort", 10.0, "Protect one ally for 3.6s.", || MoveBlueprint {
            ally_status: Some((StatusKind::Shielded, 3.6, 1.0, false)),
            ..Default::default()
        }),
        (AsherBatteringRam, "Battering Ram", 20.0, "Gain 90 Guard and stop at first contact.", || MoveBlueprint {
            dash: Some(BlueprintDashSpec {
                distance: 265.0, speed: 1010.0,
                damage: 130.0, knockback: 320.0, core_speed: 910.0,
                stop_on_first_hit: true,
                ..Default::default()
            }),
            guard_gain: 90.0,
            ..Default::default()
        }),
        (AsherBreakthrough, "Breakthrough", 30.0, "Shield up, block one hit and drive through the lane.", || MoveBlueprint {
            dash: Some(BlueprintDashSpec {
                distance: 335.0, speed: 1190.0,
                damage: 195.0, knockback: 470.0, core_speed: 1080.0,
                shield_self: true,
                ..Default::default()
            }),
            unbreakable_stacks: 1,
            ..Default::default()
        }),
        // Sun Forge
        (AsherHotRivet, "Hot Rivet", 10.0, "Launch a burning rivet.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1500.0, lifetime: 0.4, radius: 21.0,
                damage: 80.0, knockback: 175.0, core_speed: 795.0,
                burn_stacks: 1.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (AsherBrandingIron, "Branding Iron", 10.0, "Brand a nearby opponent with Burn.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 154.0, half_width: 70.0,
                damage: 90.0, knockback: 185.0, core_speed: 820.0,
                burn_stacks: 1.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (AsherFurnaceDoor, "Furnace Door", 20.0, "Gain 60 Guard and apply two Burn.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 216.0, half_width: 90.0,
                damage: 140.0, knockback: 315.0, core_speed: 915.0,
                burn_stacks: 2.0,
                ..Default::default()
            }),
            guard_gain: 60.0,
            ..Default::default()
        }),
        (AsherSolarFlare, "Solar Flare", 30.0, "Sweep a burning circle around the crease.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 264.0, half_width: 85.0,
                damage: 172.0, knockback: 390.0, core_speed: 1010.0,
                is_radial: true,
                burn_stacks: 2.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
    ],
);
