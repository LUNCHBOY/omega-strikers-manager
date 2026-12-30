use super::expansion::Kit;
use crate::blueprint::*;
use crate::cards::CardId::*;
use crate::roster::StrikerId;
use crate::stats::{RoleSlot, StatusKind};

pub(super) static KIT: Kit = Kit::new(
    StrikerId::Mako,
    "Mako",
    "The Percussion Perfectionist",
    "Rhythm Goalie",
    RoleSlot::Goalie,
    [71.0, 56.0, 67.0, 51.0, 76.0, 29.0],
    [234, 101, 64],
    ["Driving Beat", "Drum Major", "Bass Trap"],
    [
        // Driving Beat
        (MakoRimShot, "Rim Shot", 10.0, "Crack a drumstick across a wide arc.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 177.0, half_width: 73.0,
                damage: 76.0, knockback: 202.0, core_speed: 839.0,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (MakoDrumRoll, "Drum Roll", 10.0, "Fire two beats down one lane.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1370.0, lifetime: 0.43, radius: 17.0,
                damage: 51.0, knockback: 106.0, core_speed: 757.0,
                count: 2, burst_interval: 0.15,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (MakoBackBeat, "Back Beat", 20.0, "Stun rivals with an offbeat swing.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 200.0, half_width: 78.0,
                damage: 122.0, knockback: 286.0, core_speed: 880.0,
                stun_secs: 0.38,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (MakoThunderDrum, "Thunder Drum", 30.0, "Smash a giant drum through a crowded lane.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1330.0, lifetime: 0.75, radius: 54.0,
                damage: 175.0, knockback: 390.0, core_speed: 1120.0,
                pierce_players: true,
                ..Default::default()
            }),
            channel_windup_secs: 0.29,
            ..Default::default()
        }),
        // Drum Major
        (MakoCountIn, "Count In", 10.0, "Give one teammate 3.5s of Haste.", || MoveBlueprint {
            ally_status: Some((StatusKind::Haste, 3.5, 1.0, false)),
            ..Default::default()
        }),
        (MakoSyncopation, "Syncopation", 10.0, "Clear the Core and gain 40 Guard.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 150.0, half_width: 81.0,
                damage: 65.0, knockback: 215.0, core_speed: 870.0,
                ..Default::default()
            }),
            guard_gain: 40.0,
            ..Default::default()
        }),
        (MakoMarchingBand, "Marching Band", 20.0, "Drum up 3s of team Haste and gain 66 Guard.", || MoveBlueprint {
            ally_status: Some((StatusKind::Haste, 3.0, 1.0, true)),
            guard_gain: 66.0,
            ..Default::default()
        }),
        (MakoFestivalRush, "Festival Rush", 30.0, "Push rivals away and empower the team for 3s.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 216.0, half_width: 71.0,
                damage: 137.0, knockback: 362.0, core_speed: 962.0,
                is_radial: true,
                ..Default::default()
            }),
            ally_status: Some((StatusKind::Empowered, 3.0, 1.0, true)),
            ..Default::default()
        }),
        // Bass Trap
        (MakoLowTom, "Low Tom", 10.0, "Roll a slowing drum into the approach.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1110.0, lifetime: 0.52, radius: 32.0,
                damage: 69.0, knockback: 145.0, core_speed: 765.0,
                slow_on_hit: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (MakoSoundCheck, "Sound Check", 10.0, "Brace for the next hit and gain 52 Guard.", || MoveBlueprint {
            unbreakable_stacks: 1,
            guard_gain: 52.0,
            ..Default::default()
        }),
        (MakoBreakBeat, "Break Beat", 20.0, "Halt the Core or stun a rival with a heavy beat.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1520.0, lifetime: 0.45, radius: 27.0,
                damage: 109.0, knockback: 171.0, core_speed: 788.0,
                stop_core_dead: true, stun_secs: 0.51,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (MakoDrumCircle, "Drum Circle", 30.0, "Trap rivals in three stunning drum pulses.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 223.0, half_width: 66.0,
                damage: 63.0, knockback: 115.0, core_speed: 830.0,
                is_radial: true, swings: 3, swing_interval: 0.27, stun_secs: 0.18,
                ..Default::default()
            }),
            ..Default::default()
        }),
    ],
);
