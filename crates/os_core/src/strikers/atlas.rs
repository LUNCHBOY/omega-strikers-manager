use super::expansion::Kit;
use crate::blueprint::*;
use crate::cards::CardId::*;
use crate::roster::StrikerId;
use crate::stats::{RoleSlot, StatusKind};

pub(super) static KIT: Kit = Kit::new(
    StrikerId::Atlas,
    "Atlas",
    "The Steadfast Protector",
    "Gravity Goalie",
    RoleSlot::Goalie,
    [74.0, 54.0, 70.0, 49.0, 79.0, 31.0],
    [237, 188, 92],
    ["Gravity Well", "Astral Guard", "Orbital Drive"],
    [
        // Gravity Well
        (AtlasMassShift, "Mass Shift", 10.0, "Repel an attacker with a gravity wave.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 185.0, half_width: 59.0,
                damage: 76.0, knockback: 245.0, core_speed: 790.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (AtlasOrbitBrake, "Orbit Brake", 10.0, "Slow a rival with a dense orb.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1300.0, lifetime: 0.49, radius: 24.0,
                damage: 71.0, knockback: 140.0, core_speed: 760.0,
                slow_on_hit: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (AtlasPressureRing, "Pressure Ring", 20.0, "Pulse outward and briefly stun.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 208.0, half_width: 62.0,
                damage: 123.0, knockback: 355.0, core_speed: 875.0,
                is_radial: true,
                stun_secs: 0.28,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (AtlasEventHorizon, "Event Horizon", 30.0, "Stun everyone in a broad gravity lane.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 332.0, half_width: 91.0,
                damage: 175.0, knockback: 435.0, core_speed: 1040.0,
                is_beam: true,
                stun_secs: 0.52,
                ..Default::default()
            }),
            ..Default::default()
        }),
        // Astral Guard
        (AtlasGuidingLight, "Guiding Light", 10.0, "Hasten one ally for 3.5s.", || MoveBlueprint {
            ally_status: Some((StatusKind::Haste, 3.5, 1.0, false)),
            ..Default::default()
        }),
        (AtlasStarlight, "Starlight", 10.0, "Send a star forward and gain 45 Guard.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1450.0, lifetime: 0.45, radius: 19.0,
                damage: 78.0, knockback: 180.0, core_speed: 820.0,
                ..Default::default()
            }),
            guard_gain: 45.0,
            ..Default::default()
        }),
        (AtlasCelestialCover, "Celestial Cover", 20.0, "Shield an ally for 4s and gain 100 Guard.", || MoveBlueprint {
            ally_status: Some((StatusKind::Shielded, 4.0, 1.0, false)),
            guard_gain: 100.0,
            ..Default::default()
        }),
        (AtlasConstellation, "Constellation", 30.0, "Repel a rush and shield the team for 2s.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 238.0, half_width: 79.0,
                damage: 155.0, knockback: 365.0, core_speed: 980.0,
                ..Default::default()
            }),
            ally_status: Some((StatusKind::Shielded, 2.0, 1.0, true)),
            ..Default::default()
        }),
        // Orbital Drive
        (AtlasLaunchWindow, "Launch Window", 10.0, "Charge the next Core strike for 4s.", || MoveBlueprint {
            self_status: Some((StatusKind::CoreDynamo, 4.0, 1.0)),
            ..Default::default()
        }),
        (AtlasCometTail, "Comet Tail", 10.0, "Slice through a narrow lane.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 255.0, half_width: 39.0,
                damage: 80.0, knockback: 170.0, core_speed: 815.0,
                is_beam: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (AtlasSatellitePair, "Satellite Pair", 20.0, "Fire two diverging satellites.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1590.0, lifetime: 0.48, radius: 20.0,
                damage: 92.0, knockback: 175.0, core_speed: 885.0,
                count: 2,
                spread_rad: 0.18,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (AtlasSlingshot, "Slingshot", 30.0, "Pierce an occupied lane for a long clear.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1900.0, lifetime: 0.58, radius: 30.0,
                damage: 185.0, knockback: 365.0, core_speed: 1160.0,
                pierce_players: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
    ],
);
