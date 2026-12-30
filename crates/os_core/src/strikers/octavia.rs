use super::expansion::Kit;
use crate::blueprint::*;
use crate::cards::CardId::*;
use crate::roster::StrikerId;
use crate::stats::{RoleSlot, StatusKind};

pub(super) static KIT: Kit = Kit::new(
    StrikerId::Octavia,
    "Octavia",
    "The Virtuoso",
    "Tempo Forward",
    RoleSlot::Striker,
    [43.0, 55.0, 64.0, 87.0, 61.0, 25.0],
    [78, 198, 251],
    ["Flow State", "On Repeat", "Subwoofer"],
    [
        // Flow State
        (OctaviaSoundWave, "Sound Wave", 10.0, "Slow every rival the wave passes through.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1480.0, lifetime: 0.43, radius: 21.0,
                damage: 64.0, knockback: 129.0, core_speed: 766.0,
                slow_on_hit: true, pierce_players: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (OctaviaFadeIn, "Fade In", 10.0, "Slip through traffic and gain Haste for 1.6s.", || MoveBlueprint {
            dash: Some(BlueprintDashSpec {
                distance: 183.0, speed: 1160.0,
                damage: 61.0, knockback: 146.0, core_speed: 746.0,
                ..Default::default()
            }),
            self_status: Some((StatusKind::Haste, 1.6, 1.0)),
            ..Default::default()
        }),
        (OctaviaFlowState, "Flow State", 20.0, "Speed up for 5s and draw a card.", || MoveBlueprint {
            self_status: Some((StatusKind::Haste, 5.0, 1.3)),
            draw_cards: 1,
            ..Default::default()
        }),
        (OctaviaLightsOut, "Lights Out", 30.0, "Evade hits during a long dash through rivals.", || MoveBlueprint {
            dash: Some(BlueprintDashSpec {
                distance: 387.0, speed: 1280.0,
                damage: 149.0, knockback: 355.0, core_speed: 1035.0,
                ..Default::default()
            }),
            self_status: Some((StatusKind::Evading, 0.46, 1.0)),
            ..Default::default()
        }),
        // On Repeat
        (OctaviaBeatSkip, "Beat Skip", 10.0, "Slide to first contact for 1 Tempo.", || MoveBlueprint {
            dash: Some(BlueprintDashSpec {
                distance: 196.0, speed: 1160.0,
                damage: 68.0, knockback: 141.0, core_speed: 767.0,
                stop_on_first_hit: true, tempo_gain_on_hit: 1,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (OctaviaTwoStep, "Two Step", 10.0, "Hit twice with a quick one-two step.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 152.0, half_width: 56.0,
                damage: 52.0, knockback: 124.0, core_speed: 752.0,
                swings: 2, swing_interval: 0.12,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (OctaviaLoopPedal, "Loop Pedal", 20.0, "Leap for 1 Tempo per hit. Redraw at 2 Tempo.", || MoveBlueprint {
            leap: Some(BlueprintLeapSpec {
                range: 246.0, radius: 102.0, apex_height: 69.0,
                damage: 103.0, knockback: 198.0, core_speed: 859.0,
                tempo_per_hit: 1, tempo_self_draw_req: 2,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (OctaviaEncore, "Encore", 30.0, "Send three pulses downfield and draw a card.", || MoveBlueprint {
            projectile: Some(BlueprintProjectileSpec {
                speed: 1560.0, lifetime: 0.51, radius: 26.0,
                damage: 75.0, knockback: 192.0, core_speed: 938.0,
                count: 3, burst_interval: 0.19,
                ..Default::default()
            }),
            draw_cards: 1,
            ..Default::default()
        }),
        // Subwoofer
        (OctaviaKickDrum, "Kick Drum", 10.0, "Kick harder at point-blank range.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 141.0, half_width: 58.0,
                damage: 82.0, knockback: 190.0, core_speed: 798.0,
                close_sweetspot_dist: 108.0, close_sweetspot_kb_mult: 1.45,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (OctaviaBassLine, "Bass Line", 10.0, "Cut a bass line through a short lane.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 247.0, half_width: 49.0,
                damage: 72.0, knockback: 152.0, core_speed: 785.0,
                is_beam: true,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (OctaviaCrossfade, "Crossfade", 20.0, "Release two pulses around you.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 182.0, half_width: 55.0,
                damage: 79.0, knockback: 166.0, core_speed: 851.0,
                is_radial: true, swings: 2, swing_interval: 0.21,
                ..Default::default()
            }),
            ..Default::default()
        }),
        (OctaviaBassDrop, "Bass Drop", 30.0, "Hold the floor with five radial bass pulses.", || MoveBlueprint {
            melee: Some(BlueprintMeleeSpec {
                range: 225.0, half_width: 66.0,
                damage: 49.0, knockback: 117.0, core_speed: 863.0,
                is_radial: true, swings: 5, swing_interval: 0.25,
                ..Default::default()
            }),
            channel_windup_secs: 0.19,
            ..Default::default()
        }),
    ],
);
