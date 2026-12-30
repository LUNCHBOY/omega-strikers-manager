use super::expansion::Kit;
use crate::blueprint::*;
use crate::cards::CardId::*;
use crate::roster::StrikerId;
use crate::stats::{RoleSlot, StatusKind};

pub(super) static KIT: Kit = Kit::new(
    StrikerId::Juno,
    "Juno",
    "The Curious Explorer",
    "Slime Playmaker",
    RoleSlot::Midfield,
    [58.0, 49.0, 66.0, 62.0, 72.0, 27.0],
    [68, 223, 231],
    ["Blob Buddies", "Jelly Bounce", "Cool Colony"],
    [
        // Blob Buddies
        (JunoBuddyToss, "Buddy Toss", 10.0, "Sticky blob slows rivals.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1280.0, lifetime: 0.51, radius: 25.0,
                damage: 78.0, knockback: 145.0, core_speed: 790.0,
                slow_on_hit: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (JunoBubbleWrap, "Bubble Wrap", 10.0, "Shield a teammate for 3s.", || MoveBlueprint {
            ally_status: Some((StatusKind::Shielded, 3.0, 1.0, false)),
            ..Default::default()
        }),
        (JunoDoubleScoop, "Double Scoop", 20.0, "Send two blobs down one lane.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1400.0, lifetime: 0.50, radius: 21.0,
                damage: 80.0, knockback: 155.0, core_speed: 805.0,
                count: 2,
                burst_interval: 0.2,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (JunoFamilyPicnic, "Family Picnic", 30.0, "Spread three slowing blobs across the court.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1320.0, lifetime: 0.58, radius: 28.0,
                damage: 96.0, knockback: 195.0, core_speed: 930.0,
                count: 3,
                spread_rad: 0.23,
                slow_on_hit: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        // Jelly Bounce
        (JunoPuddleSkip, "Puddle Skip", 10.0, "Hop onto a loose Core.", || MoveBlueprint {
            leap: Some(BlueprintLeapSpec {
                range: 205.0, radius: 92.0, apex_height: 78.0,
                damage: 75.0, knockback: 160.0, core_speed: 765.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (JunoSquishStep, "Squish Step", 10.0, "Slide forward under a soft shield.", || MoveBlueprint {
            dash: Some(BlueprintDashSpec {
                distance: 180.0, speed: 930.0,
                damage: 80.0, knockback: 145.0, core_speed: 790.0,
                shield_self: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (JunoSplashBack, "Splash Back", 20.0, "Spin outwards for bonus edge damage.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 185.0, half_width: 64.0,
                damage: 132.0, knockback: 285.0, core_speed: 865.0,
                is_radial: true,
                edge_sweetspot_dmg_mult: 1.35,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (JunoTrampoline, "Trampoline", 30.0, "Bounce high and stun on landing.", || MoveBlueprint {
            leap: Some(BlueprintLeapSpec {
                range: 370.0, radius: 175.0, apex_height: 132.0,
                damage: 180.0, knockback: 410.0, core_speed: 1060.0,
                stun_secs: 0.4,
                ..Default::default()
            }),
            ..Default::default()
        }),
        // Cool Colony
        (JunoSnowCone, "Snow Cone", 10.0, "Toss a blob that adds one Chill.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1470.0, lifetime: 0.43, radius: 19.0,
                damage: 76.0, knockback: 160.0, core_speed: 775.0,
                chill_stacks: 1.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (JunoIcePop, "Ice Pop", 10.0, "Swipe with a frosty tendril.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 176.0, half_width: 60.0,
                damage: 85.0, knockback: 190.0, core_speed: 805.0,
                chill_stacks: 1.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (JunoColdSnap, "Cold Snap", 20.0, "Pack two stacks of Chill into one shot.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1510.0, lifetime: 0.49, radius: 22.0,
                damage: 114.0, knockback: 210.0, core_speed: 875.0,
                chill_stacks: 2.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (JunoPolarPlunge, "Polar Plunge", 30.0, "Dive into a group for a heavy clear.", || MoveBlueprint {
            leap: Some(BlueprintLeapSpec {
                range: 305.0, radius: 185.0, apex_height: 110.0,
                damage: 195.0, knockback: 420.0, core_speed: 1005.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
    ],
);
