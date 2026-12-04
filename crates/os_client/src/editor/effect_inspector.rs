#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum EffectKind {
    MeleeStrike,
    DashHit,
    SpawnProjectile,
    InstantBeam,
    LeapSlam,
    HealSelfStagger,
    GainSelfEnergy,
    GainGuard,
    GainDodge,
    ApplySelfStatus,
    ApplyAllyStatus,
    ApplyEnemyStatus,
    RestoreAllyStamina,
    RestoreTeamStamina,
    MarkNemesis,
    SpawnButterflies,
    AmplifyTeamBuffs,
    SelfSacrificeStaggerPct,
    SpawnFireRing,
    TempoFlurry,
    JudoGrapple,
    StartBlazingTrail,
    SpawnIgnitionZone,
    SpawnFireWall,
    AerialSalvo,
    ShoutAllyPressure,
    ActivateKingsPlan,
    WarpChargedShot,
    SpawnReflectionPrism,
    SpawnStealthMine,
    IceDualWarp,
    FanOfIceVolley,
    FrostLanceStab,
    ThrowSoondubu,
    SpawnTofuWall,
    TofuSmashDouble,
    MarkingShot,
    MarkSeekingBolts,
    TrueShotVolley,
    Blueprint,
}

impl EffectKind {
    pub(super) const ALL: [EffectKind; 40] = [
        EffectKind::MeleeStrike,
        EffectKind::DashHit,
        EffectKind::SpawnProjectile,
        EffectKind::InstantBeam,
        EffectKind::LeapSlam,
        EffectKind::HealSelfStagger,
        EffectKind::GainSelfEnergy,
        EffectKind::GainGuard,
        EffectKind::GainDodge,
        EffectKind::ApplySelfStatus,
        EffectKind::ApplyAllyStatus,
        EffectKind::ApplyEnemyStatus,
        EffectKind::RestoreAllyStamina,
        EffectKind::RestoreTeamStamina,
        EffectKind::MarkNemesis,
        EffectKind::SpawnButterflies,
        EffectKind::AmplifyTeamBuffs,
        EffectKind::SelfSacrificeStaggerPct,
        EffectKind::SpawnFireRing,
        EffectKind::TempoFlurry,
        EffectKind::JudoGrapple,
        EffectKind::StartBlazingTrail,
        EffectKind::SpawnIgnitionZone,
        EffectKind::SpawnFireWall,
        EffectKind::AerialSalvo,
        EffectKind::ShoutAllyPressure,
        EffectKind::ActivateKingsPlan,
        EffectKind::WarpChargedShot,
        EffectKind::SpawnReflectionPrism,
        EffectKind::SpawnStealthMine,
        EffectKind::IceDualWarp,
        EffectKind::FanOfIceVolley,
        EffectKind::FrostLanceStab,
        EffectKind::ThrowSoondubu,
        EffectKind::SpawnTofuWall,
        EffectKind::TofuSmashDouble,
        EffectKind::MarkingShot,
        EffectKind::MarkSeekingBolts,
        EffectKind::TrueShotVolley,
        EffectKind::Blueprint,
    ];

    pub(super) fn label(self) -> &'static str {
        match self {
            EffectKind::MeleeStrike => "Melee Strike",
            EffectKind::DashHit => "Dash Hit",
            EffectKind::SpawnProjectile => "Spawn Projectiles",
            EffectKind::InstantBeam => "Instant Beam",
            EffectKind::LeapSlam => "Leap Slam",
            EffectKind::HealSelfStagger => "Heal Self Stagger",
            EffectKind::GainSelfEnergy => "Gain Energy",
            EffectKind::GainGuard => "Gain Guard",
            EffectKind::GainDodge => "Gain Dodge",
            EffectKind::ApplySelfStatus => "Apply Self Status",
            EffectKind::ApplyAllyStatus => "Apply Ally Status",
            EffectKind::ApplyEnemyStatus => "Apply Enemy Status",
            EffectKind::RestoreAllyStamina => "Restore Ally Stamina",
            EffectKind::RestoreTeamStamina => "Restore Team Stamina",
            EffectKind::MarkNemesis => "Mark Nemesis",
            EffectKind::SpawnButterflies => "Spawn Butterflies",
            EffectKind::AmplifyTeamBuffs => "Amplify Team Buffs",
            EffectKind::SelfSacrificeStaggerPct => "Self Sacrifice Stagger%",
            EffectKind::SpawnFireRing => "Spawn Fire Ring",
            EffectKind::TempoFlurry => "Tempo Flurry",
            EffectKind::JudoGrapple => "Judo Grapple",
            EffectKind::StartBlazingTrail => "Start Blazing Trail",
            EffectKind::SpawnIgnitionZone => "Spawn Ignition Zone",
            EffectKind::SpawnFireWall => "Spawn Fire Wall",
            EffectKind::AerialSalvo => "Aerial Salvo",
            EffectKind::ShoutAllyPressure => "Shout Ally Pressure",
            EffectKind::ActivateKingsPlan => "Activate King's Plan",
            EffectKind::WarpChargedShot => "Warp Charged Shot",
            EffectKind::SpawnReflectionPrism => "Reflection Prism",
            EffectKind::SpawnStealthMine => "Stealth Mine",
            EffectKind::IceDualWarp => "Ice Dual Warp",
            EffectKind::FanOfIceVolley => "Fan of Ice",
            EffectKind::FrostLanceStab => "Frost Lance",
            EffectKind::ThrowSoondubu => "Throw Soondubu",
            EffectKind::SpawnTofuWall => "Spawn Tofu Wall",
            EffectKind::TofuSmashDouble => "Tofu Smash (2-Hit)",
            EffectKind::MarkingShot => "Marking Shot",
            EffectKind::MarkSeekingBolts => "Mark-Seeking Bolts",
            EffectKind::TrueShotVolley => "True Shot Volley",
            EffectKind::Blueprint => "Data Blueprint",
        }
    }

    pub(super) fn default_effect(self) -> CardEffect {
        match self {
            EffectKind::MeleeStrike => CardEffect::MeleeStrike {
                range: 170.0,
                half_width: 65.0,
                damage: 140.0,
                knockback: 320.0,
                core_speed: 840.0,
                is_radial: false,
                strike_mod: StrikeMod::default(),
            },
            EffectKind::DashHit => CardEffect::DashHit {
                distance: 260.0,
                speed: 780.0,
                damage: 120.0,
                knockback: 300.0,
                core_speed: 820.0,
                shield_self: false,
                dash_mod: DashMod::default(),
            },
            EffectKind::SpawnProjectile => CardEffect::SpawnProjectile {
                count: 1,
                spread_rad: 0.0,
                burst_interval: 0.0,
                speed: 1600.0,
                radius: 15.0,
                lifetime: 0.65,
                damage: 130.0,
                knockback: 260.0,
                core_speed: 860.0,
                pierce_players: false,
                slow_on_hit: false,
                burn_stacks: 0.0,
                chill_stacks: 0.0,
                apply_shrunk_hex: false,
                homing_strength: 0.0,
                ally_shield_on_pass: 0.0,
                curve_spin: 0.0,
                explode_radius: 0.0,
                combust_on_hit: false,
            },
            EffectKind::InstantBeam => CardEffect::InstantBeam {
                range: 720.0,
                half_width: 30.0,
                damage: 150.0,
                knockback: 300.0,
                core_speed: 900.0,
                long_range_mult: 0.0,
                chill_stacks: 0.0,
                lifesteal: 0.0,
                drain_enemy_stamina: 0.0,
                per_buffed_ally_dmg: 0.0,
            },
            EffectKind::LeapSlam => CardEffect::LeapSlam {
                radius: 115.0,
                damage: 165.0,
                knockback: 380.0,
                core_speed: 860.0,
                spawn_creation: false,
                burn_aoe: 0.0,
                ignite_core: false,
            },
            EffectKind::HealSelfStagger => CardEffect::HealSelfStagger {
                base: 120.0,
                resilience_mult: 2.5,
            },
            EffectKind::GainSelfEnergy => CardEffect::GainSelfEnergy(25.0),
            EffectKind::GainGuard => CardEffect::GainGuard {
                base: 110.0,
                per_combo: 0.0,
            },
            EffectKind::GainDodge => CardEffect::GainDodge {
                charges: 1,
                duration: 3.5,
            },
            EffectKind::ApplySelfStatus => CardEffect::ApplySelfStatus {
                status: StatusKind::Haste,
                duration: 2.5,
                potency: 1.0,
            },
            EffectKind::ApplyAllyStatus => CardEffect::ApplyAllyStatus {
                status: StatusKind::Empowered,
                duration: 2.5,
                potency: 1.0,
                all_allies: false,
            },
            EffectKind::ApplyEnemyStatus => CardEffect::ApplyEnemyStatus {
                status: StatusKind::Marked,
                duration: 3.0,
                potency: 1.0,
            },
            EffectKind::RestoreAllyStamina => CardEffect::RestoreAllyStamina {
                amount: 25.0,
                restore_stagger: 160.0,
            },
            EffectKind::RestoreTeamStamina => CardEffect::RestoreTeamStamina(18.0),
            EffectKind::MarkNemesis => CardEffect::MarkNemesis { duration: 4.5 },
            EffectKind::SpawnButterflies => CardEffect::SpawnButterflies {
                count: 3,
                damage: 70.0,
                core_speed: 800.0,
                slow_on_hit: false,
                ally_shield: 50.0,
            },
            EffectKind::AmplifyTeamBuffs => CardEffect::AmplifyTeamBuffs {
                extra_duration: 1.5,
                team_guard: 60.0,
                self_supercharge_if_two: true,
            },
            EffectKind::SelfSacrificeStaggerPct => CardEffect::SelfSacrificeStaggerPct(0.15),
            EffectKind::SpawnFireRing => CardEffect::SpawnFireRing {
                radius: 175.0,
                thickness: 26.0,
                duration: 4.5,
                slam_damage: 135.0,
                slam_knockback: 310.0,
                burn_on_cross: 1.0,
            },
            EffectKind::TempoFlurry => CardEffect::TempoFlurry {
                flurry_range: 135.0,
                flurry_half_width: 56.0,
                flurry_hits: 3,
                flurry_damage: 45.0,
                flurry_knockback: 140.0,
                kick_radius: 155.0,
                kick_damage: 120.0,
                kick_knockback: 340.0,
                core_speed: 960.0,
            },
            EffectKind::JudoGrapple => CardEffect::JudoGrapple {
                range: 145.0,
                throw_damage: 125.0,
                throw_knockback: 420.0,
                hold_damage: 105.0,
                hold_duration: 1.8,
            },
            EffectKind::StartBlazingTrail => CardEffect::StartBlazingTrail {
                duration: 3.0,
                haste_potency: 1.32,
                trail_radius: 34.0,
                segment_lifetime: 2.4,
                burn_stacks: 1.0,
            },
            EffectKind::SpawnIgnitionZone => CardEffect::SpawnIgnitionZone {
                max_cast_range: 460.0,
                radius: 112.0,
                fuse_delay: 0.50,
                active_duration: 0.38,
                damage: 92.0,
                knockback: 165.0,
                core_speed: 785.0,
                burn_stacks: 2.0,
            },
            EffectKind::SpawnFireWall => CardEffect::SpawnFireWall {
                forward_offset: 88.0,
                half_length: 118.0,
                thickness: 24.0,
                duration: 5.5,
            },
            EffectKind::AerialSalvo => CardEffect::AerialSalvo {
                leap_duration: 0.58,
                apex_height: 96.0,
                bolt_speed: 1280.0,
                bolt_radius: 17.0,
                bolt_lifetime: 1.60,
                bolt_damage: 140.0,
                bolt_knockback: 360.0,
                core_speed: 980.0,
            },
            EffectKind::ShoutAllyPressure => CardEffect::ShoutAllyPressure {
                radius: 380.0,
                stacks: 1.0,
                duration: 7.5,
            },
            EffectKind::ActivateKingsPlan => CardEffect::ActivateKingsPlan {
                duration: 6.0,
                self_pressure_stacks: 3.0,
            },
            EffectKind::WarpChargedShot => CardEffect::WarpChargedShot {
                warp_range: 320.0,
                beam_range: 960.0,
                beam_half_width: 30.0,
                damage: 125.0,
                knockback: 245.0,
                core_speed: 920.0,
                aim_windup: 0.18,
            },
            EffectKind::SpawnReflectionPrism => CardEffect::SpawnReflectionPrism {
                max_cast_range: 440.0,
                radius: 32.0,
                duration: 9.0,
            },
            EffectKind::SpawnStealthMine => CardEffect::SpawnStealthMine {
                max_cast_range: 155.0,
                trigger_radius: 44.0,
                blast_radius: 128.0,
                stealth_fade_secs: 0.65,
                duration: 14.0,
                damage: 145.0,
                knockback: 420.0,
                core_speed: 880.0,
            },
            EffectKind::IceDualWarp => CardEffect::IceDualWarp {
                warp_range: 320.0,
                aoe_radius: 135.0,
                damage: 75.0,
                knockback: 165.0,
                core_speed: 860.0,
                chill_stacks: 1.0,
            },
            EffectKind::FanOfIceVolley => CardEffect::FanOfIceVolley {
                waves: 2,
                shards_per_wave: 6,
                wave_interval: 0.22,
                spread_rad: 0.58,
                speed: 1120.0,
                radius: 13.0,
                lifetime: 1.55,
                damage: 38.0,
                knockback: 110.0,
                core_speed: 860.0,
                chill_stacks: 1.0,
            },
            EffectKind::FrostLanceStab => CardEffect::FrostLanceStab {
                range: 195.0,
                half_width: 24.0,
                damage: 145.0,
                knockback: 310.0,
                frozen_knockback: 660.0,
                core_speed: 910.0,
            },
            EffectKind::ThrowSoondubu => CardEffect::ThrowSoondubu {
                range: 420.0,
                bowl_radius: 30.0,
                duration: 9.0,
                kind: os_core::SoondubuKind::Spicy,
            },
            EffectKind::SpawnTofuWall => CardEffect::SpawnTofuWall {
                range: 380.0,
                block_count: 5,
                block_radius: 32.0,
                spacing: 54.0,
                duration: 8.5,
                heal_amount: 185.0,
            },
            EffectKind::TofuSmashDouble => CardEffect::TofuSmashDouble {
                range: 162.0,
                half_width: 68.0,
                first_damage: 95.0,
                first_knockback: 265.0,
                second_damage: 110.0,
                second_knockback: 365.0,
                second_delay: 0.18,
                core_speed: 890.0,
            },
            EffectKind::MarkingShot => CardEffect::MarkingShot {
                speed: 960.0,
                radius: 15.0,
                lifetime: 0.64,
                damage: 114.0,
                knockback: 225.0,
                core_speed: 880.0,
                mark_duration: 6.5,
            },
            EffectKind::MarkSeekingBolts => CardEffect::MarkSeekingBolts {
                count: 3,
                burst_interval: 0.11,
                speed: 960.0,
                radius: 13.0,
                lifetime: 0.64,
                damage: 38.0,
                knockback: 225.0,
                core_speed: 860.0,
                stun_duration: 0.0,
                stop_core_dead: false,
            },
            EffectKind::TrueShotVolley => CardEffect::TrueShotVolley {
                speed: 1340.0,
                radius: 18.0,
                lifetime: 1.55,
                damage: 195.0,
                knockback: 560.0,
                core_speed: 1080.0,
            },
            EffectKind::Blueprint => CardEffect::Blueprint(os_core::MoveBlueprint::default()),
        }
    }
}

pub(super) fn effect_kind(e: &CardEffect) -> EffectKind {
    match e {
        CardEffect::MeleeStrike { .. } => EffectKind::MeleeStrike,
        CardEffect::DashHit { .. } => EffectKind::DashHit,
        CardEffect::SpawnProjectile { .. } => EffectKind::SpawnProjectile,
        CardEffect::InstantBeam { .. } => EffectKind::InstantBeam,
        CardEffect::LeapSlam { .. } => EffectKind::LeapSlam,
        CardEffect::HealSelfStagger { .. } => EffectKind::HealSelfStagger,
        CardEffect::GainSelfEnergy(_) => EffectKind::GainSelfEnergy,
        CardEffect::GainGuard { .. } => EffectKind::GainGuard,
        CardEffect::GainDodge { .. } => EffectKind::GainDodge,
        CardEffect::ApplySelfStatus { .. } => EffectKind::ApplySelfStatus,
        CardEffect::ApplyAllyStatus { .. } => EffectKind::ApplyAllyStatus,
        CardEffect::ApplyEnemyStatus { .. } => EffectKind::ApplyEnemyStatus,
        CardEffect::RestoreAllyStamina { .. } => EffectKind::RestoreAllyStamina,
        CardEffect::RestoreTeamStamina(_) => EffectKind::RestoreTeamStamina,
        CardEffect::MarkNemesis { .. } => EffectKind::MarkNemesis,
        CardEffect::SpawnButterflies { .. } => EffectKind::SpawnButterflies,
        CardEffect::AmplifyTeamBuffs { .. } => EffectKind::AmplifyTeamBuffs,
        CardEffect::SelfSacrificeStaggerPct(_) => EffectKind::SelfSacrificeStaggerPct,
        CardEffect::SpawnFireRing { .. } => EffectKind::SpawnFireRing,
        CardEffect::TempoFlurry { .. } => EffectKind::TempoFlurry,
        CardEffect::JudoGrapple { .. } => EffectKind::JudoGrapple,
        CardEffect::StartBlazingTrail { .. } => EffectKind::StartBlazingTrail,
        CardEffect::SpawnIgnitionZone { .. } => EffectKind::SpawnIgnitionZone,
        CardEffect::SpawnFireWall { .. } => EffectKind::SpawnFireWall,
        CardEffect::AerialSalvo { .. } => EffectKind::AerialSalvo,
        CardEffect::ShoutAllyPressure { .. } => EffectKind::ShoutAllyPressure,
        CardEffect::ActivateKingsPlan { .. } => EffectKind::ActivateKingsPlan,
        CardEffect::WarpChargedShot { .. } => EffectKind::WarpChargedShot,
        CardEffect::SpawnReflectionPrism { .. } => EffectKind::SpawnReflectionPrism,
        CardEffect::SpawnStealthMine { .. } => EffectKind::SpawnStealthMine,
        CardEffect::IceDualWarp { .. } => EffectKind::IceDualWarp,
        CardEffect::FanOfIceVolley { .. } => EffectKind::FanOfIceVolley,
        CardEffect::FrostLanceStab { .. } => EffectKind::FrostLanceStab,
        CardEffect::ThrowSoondubu { .. } => EffectKind::ThrowSoondubu,
        CardEffect::SpawnTofuWall { .. } => EffectKind::SpawnTofuWall,
        CardEffect::TofuSmashDouble { .. } => EffectKind::TofuSmashDouble,
        CardEffect::MarkingShot { .. } => EffectKind::MarkingShot,
        CardEffect::MarkSeekingBolts { .. } => EffectKind::MarkSeekingBolts,
        CardEffect::TrueShotVolley { .. } => EffectKind::TrueShotVolley,
        CardEffect::Blueprint(_) => EffectKind::Blueprint,
    }
}

pub(super) fn status_combo(ui: &mut egui::Ui, id_salt: (&str, usize), status: &mut StatusKind) {
    egui::ComboBox::from_id_salt(id_salt)
        .selected_text(format!("{:?}", status))
        .show_ui(ui, |ui| {
            for s in os_core::StatusKind::ALL {
                ui.selectable_value(status, s, format!("{:?}", s));
            }
        });
}

pub(super) fn draw_effect_fields(ui: &mut egui::Ui, eff: &mut CardEffect, idx: usize) {
    match eff {
        CardEffect::MeleeStrike {
            range,
            half_width,
            damage,
            knockback,
            core_speed,
            is_radial,
            strike_mod,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(5.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(range).prefix("Rng: ").speed(2.0));
                ui.add(egui::DragValue::new(half_width).prefix("HalfW: ").speed(2.0));
                ui.checkbox(is_radial, "Radial");
            });
            ui.push_id(("smod", idx), |ui| {
                ui.collapsing("Strike Modifiers", |ui| {
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut strike_mod.hits).prefix("Hits: ").range(1..=6));
                        ui.add(egui::DragValue::new(&mut strike_mod.burn_on_hit).prefix("Burn: ").speed(0.5));
                        ui.add(egui::DragValue::new(&mut strike_mod.chill_on_hit).prefix("Chill: ").speed(0.5));
                    });
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut strike_mod.bonus_dmg_per_burn).prefix("+Dmg/Burn: "));
                        ui.add(egui::DragValue::new(&mut strike_mod.bonus_kb_per_burn).prefix("+KB/Burn: "));
                    });
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut strike_mod.bonus_dmg_per_combo).prefix("+Dmg/Combo: "));
                        ui.add(egui::DragValue::new(&mut strike_mod.guard_on_hit).prefix("Guard: "));
                    });
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut strike_mod.lifesteal).prefix("Lifesteal: ").speed(0.05));
                        ui.add(egui::DragValue::new(&mut strike_mod.close_range_mult).prefix("Close+: ").speed(0.05));
                        ui.add(egui::DragValue::new(&mut strike_mod.long_range_mult).prefix("Long+: ").speed(0.05));
                    });
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut strike_mod.refund_stam_if_burned).prefix("StamIfBurn: "));
                        ui.add(egui::DragValue::new(&mut strike_mod.draw_next_if_burned).prefix("DrawIfBurn: "));
                    });
                });
            });
        }
        CardEffect::DashHit {
            distance,
            speed,
            damage,
            knockback,
            core_speed,
            shield_self,
            dash_mod,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(5.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(distance).prefix("Dist: ").speed(2.0));
                ui.add(egui::DragValue::new(speed).prefix("Spd: ").speed(5.0));
                ui.checkbox(shield_self, "Shield Self");
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut dash_mod.hits).prefix("Hits: ").range(1..=5));
                ui.add(egui::DragValue::new(&mut dash_mod.burn_on_hit).prefix("Burn: ").speed(0.5));
                ui.checkbox(&mut dash_mod.ignite_core, "Ignite Core");
                ui.checkbox(&mut dash_mod.spin_core, "Spin Core");
            });
        }
        CardEffect::SpawnProjectile {
            count,
            spread_rad,
            burst_interval,
            speed,
            radius,
            lifetime,
            damage,
            knockback,
            core_speed,
            pierce_players,
            slow_on_hit,
            burn_stacks,
            chill_stacks,
            apply_shrunk_hex,
            homing_strength,
            ally_shield_on_pass,
            curve_spin,
            explode_radius,
            combust_on_hit,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(count).prefix("Count: ").range(1..=10));
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(5.0));
                ui.add(egui::DragValue::new(speed).prefix("Spd: ").speed(5.0));
                ui.add(egui::DragValue::new(radius).prefix("Rad: ").speed(0.5));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(lifetime).prefix("Life: ").speed(0.05));
                ui.add(egui::DragValue::new(spread_rad).prefix("Spread: ").speed(0.02));
                ui.add(egui::DragValue::new(burst_interval).prefix("BurstDt: ").speed(0.01));
                ui.add(egui::DragValue::new(homing_strength).prefix("Home: ").speed(0.1));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(burn_stacks).prefix("Burn: ").speed(0.5));
                ui.add(egui::DragValue::new(chill_stacks).prefix("Chill: ").speed(0.5));
                ui.add(egui::DragValue::new(explode_radius).prefix("ExplodeR: ").speed(2.0));
                ui.add(egui::DragValue::new(ally_shield_on_pass).prefix("AllyGrd: ").speed(2.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(curve_spin).prefix("Curve: ").speed(10.0));
                ui.checkbox(combust_on_hit, "Combust");
                ui.checkbox(pierce_players, "Pierce");
                ui.checkbox(slow_on_hit, "Slow");
                ui.checkbox(apply_shrunk_hex, "Hex");
            });
        }
        CardEffect::InstantBeam {
            range,
            half_width,
            damage,
            knockback,
            core_speed,
            long_range_mult,
            chill_stacks,
            ..
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(5.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(range).prefix("Rng: ").speed(5.0));
                ui.add(egui::DragValue::new(half_width).prefix("HalfW: ").speed(1.0));
                ui.add(egui::DragValue::new(long_range_mult).prefix("Long+: ").speed(0.05));
                ui.add(egui::DragValue::new(chill_stacks).prefix("Chill: ").speed(0.5));
            });
        }
        CardEffect::LeapSlam {
            radius,
            damage,
            knockback,
            core_speed,
            spawn_creation,
            burn_aoe,
            ignite_core,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(5.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(radius).prefix("Rad: ").speed(2.0));
                ui.add(egui::DragValue::new(burn_aoe).prefix("BurnAoE: ").speed(0.5));
                ui.checkbox(spawn_creation, "SpawnTofu");
                ui.checkbox(ignite_core, "Ignite");
            });
        }
        CardEffect::HealSelfStagger { base, resilience_mult } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(base).prefix("BaseHeal: ").speed(5.0));
                ui.add(egui::DragValue::new(resilience_mult).prefix("ResMult: ").speed(0.1));
            });
        }
        CardEffect::GainSelfEnergy(e)
        | CardEffect::RestoreTeamStamina(e)
        | CardEffect::SelfSacrificeStaggerPct(e) => {
            ui.add(egui::DragValue::new(e).prefix("Value: ").speed(1.0));
        }
        CardEffect::GainGuard { base, per_combo } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(base).prefix("Guard: ").speed(5.0));
                ui.add(egui::DragValue::new(per_combo).prefix("/Combo: ").speed(2.0));
            });
        }
        CardEffect::GainDodge { charges, duration } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(charges).prefix("Charges: ").range(1..=5));
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
            });
        }
        CardEffect::ApplySelfStatus { status, duration, potency }
        | CardEffect::ApplyEnemyStatus { status, duration, potency } => {
            ui.horizontal(|ui| {
                status_combo(ui, ("stat", idx), status);
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
                ui.add(egui::DragValue::new(potency).prefix("Pot: ").speed(0.1));
            });
        }
        CardEffect::ApplyAllyStatus { status, duration, potency, all_allies } => {
            ui.horizontal(|ui| {
                status_combo(ui, ("allystat", idx), status);
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
                ui.add(egui::DragValue::new(potency).prefix("Pot: ").speed(0.1));
                ui.checkbox(all_allies, "Squad");
            });
        }
        CardEffect::RestoreAllyStamina { amount, restore_stagger } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(amount).prefix("Stam: ").speed(1.0));
                ui.add(egui::DragValue::new(restore_stagger).prefix("Heal: ").speed(5.0));
            });
        }
        CardEffect::MarkNemesis { duration } => {
            ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
        }
        CardEffect::SpawnButterflies {
            count,
            damage,
            core_speed,
            slow_on_hit,
            ally_shield,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(count).prefix("Count: ").range(1..=10));
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(5.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(ally_shield).prefix("AllyGrd: ").speed(2.0));
                ui.checkbox(slow_on_hit, "Slow");
            });
        }
        CardEffect::AmplifyTeamBuffs {
            extra_duration,
            team_guard,
            self_supercharge_if_two,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(extra_duration).prefix("+Dur: ").speed(0.2));
                ui.add(egui::DragValue::new(team_guard).prefix("TeamGrd: ").speed(5.0));
                ui.checkbox(self_supercharge_if_two, "SelfSuper2+");
            });
        }
        CardEffect::SpawnFireRing {
            radius,
            thickness,
            duration,
            slam_damage,
            slam_knockback,
            burn_on_cross,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(radius).prefix("Rad: ").speed(2.0));
                ui.add(egui::DragValue::new(thickness).prefix("Thick: ").speed(1.0));
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(slam_damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(slam_knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(burn_on_cross).prefix("Burn: ").speed(0.5));
            });
        }
        CardEffect::TempoFlurry {
            flurry_range,
            flurry_half_width,
            flurry_hits,
            flurry_damage,
            flurry_knockback,
            kick_radius,
            kick_damage,
            kick_knockback,
            core_speed,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(flurry_range).prefix("Rng: ").speed(2.0));
                ui.add(egui::DragValue::new(flurry_half_width).prefix("HalfW: ").speed(1.0));
                ui.add(egui::DragValue::new(flurry_hits).prefix("Hits: ").range(1..=6));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(flurry_damage).prefix("FDmg: ").speed(2.0));
                ui.add(egui::DragValue::new(flurry_knockback).prefix("FKB: ").speed(5.0));
                ui.add(egui::DragValue::new(kick_radius).prefix("KRad: ").speed(2.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(kick_damage).prefix("KDmg: ").speed(2.0));
                ui.add(egui::DragValue::new(kick_knockback).prefix("KKB: ").speed(5.0));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(5.0));
            });
        }
        CardEffect::JudoGrapple {
            range,
            throw_damage,
            throw_knockback,
            hold_damage,
            hold_duration,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(range).prefix("Rng: ").speed(2.0));
                ui.add(egui::DragValue::new(throw_damage).prefix("ThrowDmg: ").speed(2.0));
                ui.add(egui::DragValue::new(throw_knockback).prefix("ThrowKB: ").speed(5.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(hold_damage).prefix("HoldDmg: ").speed(2.0));
                ui.add(egui::DragValue::new(hold_duration).prefix("HoldDur: ").speed(0.1));
            });
        }
        CardEffect::StartBlazingTrail {
            duration,
            haste_potency,
            trail_radius,
            segment_lifetime,
            burn_stacks,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.1));
                ui.add(egui::DragValue::new(haste_potency).prefix("Haste: ").speed(0.05));
                ui.add(egui::DragValue::new(trail_radius).prefix("Rad: ").speed(1.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(segment_lifetime).prefix("SegLife: ").speed(0.1));
                ui.add(egui::DragValue::new(burn_stacks).prefix("Burn: ").speed(0.5));
            });
        }
        CardEffect::SpawnIgnitionZone {
            max_cast_range,
            radius,
            fuse_delay,
            active_duration,
            damage,
            knockback,
            core_speed,
            burn_stacks,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(max_cast_range).prefix("Rng: ").speed(5.0));
                ui.add(egui::DragValue::new(radius).prefix("Rad: ").speed(2.0));
                ui.add(egui::DragValue::new(fuse_delay).prefix("Fuse: ").speed(0.05));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(active_duration).prefix("Linger: ").speed(0.05));
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(5.0));
                ui.add(egui::DragValue::new(burn_stacks).prefix("Burn: ").speed(0.5));
            });
        }
        CardEffect::SpawnFireWall {
            forward_offset,
            half_length,
            thickness,
            duration,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(forward_offset).prefix("FwdOff: ").speed(2.0));
                ui.add(egui::DragValue::new(half_length).prefix("HalfLen: ").speed(2.0));
                ui.add(egui::DragValue::new(thickness).prefix("Thick: ").speed(1.0));
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
            });
        }
        CardEffect::AerialSalvo {
            leap_duration,
            apex_height,
            bolt_speed,
            bolt_radius,
            bolt_lifetime,
            bolt_damage,
            bolt_knockback,
            core_speed,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(leap_duration).prefix("LeapDur: ").speed(0.05));
                ui.add(egui::DragValue::new(apex_height).prefix("Apex: ").speed(2.0));
                ui.add(egui::DragValue::new(bolt_speed).prefix("Spd: ").speed(15.0));
                ui.add(egui::DragValue::new(bolt_radius).prefix("Rad: ").speed(1.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(bolt_lifetime).prefix("Life: ").speed(0.05));
                ui.add(egui::DragValue::new(bolt_damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(bolt_knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(10.0));
            });
        }
        CardEffect::ShoutAllyPressure {
            radius,
            stacks,
            duration,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(radius).prefix("Rad: ").speed(5.0));
                ui.add(egui::DragValue::new(stacks).prefix("Stacks: ").speed(0.5));
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
            });
        }
        CardEffect::ActivateKingsPlan {
            duration,
            self_pressure_stacks,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
                ui.add(egui::DragValue::new(self_pressure_stacks).prefix("SelfStacks: ").speed(0.5));
            });
        }
        CardEffect::WarpChargedShot {
            warp_range,
            beam_range,
            damage,
            knockback,
            ..
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(warp_range).prefix("Warp: ").speed(5.0));
                ui.add(egui::DragValue::new(beam_range).prefix("Range: ").speed(10.0));
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
            });
        }
        CardEffect::SpawnReflectionPrism {
            max_cast_range,
            radius,
            duration,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(max_cast_range).prefix("CastR: ").speed(5.0));
                ui.add(egui::DragValue::new(radius).prefix("Rad: ").speed(1.0));
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
            });
        }
        CardEffect::SpawnStealthMine {
            max_cast_range,
            trigger_radius,
            blast_radius,
            damage,
            knockback,
            ..
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(max_cast_range).prefix("CastR: ").speed(5.0));
                ui.add(egui::DragValue::new(trigger_radius).prefix("TrigR: ").speed(1.0));
                ui.add(egui::DragValue::new(blast_radius).prefix("BlastR: ").speed(2.0));
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
            });
        }
        CardEffect::IceDualWarp {
            warp_range,
            aoe_radius,
            damage,
            knockback,
            chill_stacks,
            ..
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(warp_range).prefix("Warp: ").speed(5.0));
                ui.add(egui::DragValue::new(aoe_radius).prefix("AoER: ").speed(2.0));
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(chill_stacks).prefix("Chill: ").speed(0.5));
            });
        }
        CardEffect::FanOfIceVolley {
            waves,
            shards_per_wave,
            damage,
            chill_stacks,
            ..
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(waves).prefix("Waves: ").speed(1.0));
                ui.add(egui::DragValue::new(shards_per_wave).prefix("Shards: ").speed(1.0));
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(chill_stacks).prefix("Chill: ").speed(0.5));
            });
        }
        CardEffect::FrostLanceStab {
            range,
            damage,
            knockback,
            frozen_knockback,
            ..
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(range).prefix("Range: ").speed(5.0));
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(frozen_knockback).prefix("FrzKB: ").speed(10.0));
            });
        }
        CardEffect::ThrowSoondubu {
            range,
            bowl_radius,
            duration,
            kind,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(range).prefix("Rng: ").speed(5.0));
                ui.add(egui::DragValue::new(bowl_radius).prefix("Rad: ").speed(1.0));
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
                if ui
                    .button(match kind {
                        os_core::SoondubuKind::Spicy => "Spicy",
                        os_core::SoondubuKind::Soupy => "Soupy",
                    })
                    .clicked()
                {
                    *kind = match kind {
                        os_core::SoondubuKind::Spicy => os_core::SoondubuKind::Soupy,
                        os_core::SoondubuKind::Soupy => os_core::SoondubuKind::Spicy,
                    };
                }
            });
        }
        CardEffect::SpawnTofuWall {
            range,
            block_count,
            block_radius,
            spacing,
            duration,
            heal_amount,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(range).prefix("Rng: ").speed(5.0));
                ui.add(egui::DragValue::new(block_count).prefix("Blocks: ").speed(1.0));
                ui.add(egui::DragValue::new(block_radius).prefix("Rad: ").speed(1.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(spacing).prefix("Spacing: ").speed(1.0));
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
                ui.add(egui::DragValue::new(heal_amount).prefix("Heal: ").speed(5.0));
            });
        }
        CardEffect::TofuSmashDouble {
            range,
            half_width,
            first_damage,
            first_knockback,
            second_damage,
            second_knockback,
            second_delay,
            core_speed,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(range).prefix("Rng: ").speed(2.0));
                ui.add(egui::DragValue::new(half_width).prefix("HalfW: ").speed(2.0));
                ui.add(egui::DragValue::new(second_delay).prefix("Delay2: ").speed(0.02));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(10.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(first_damage).prefix("Dmg1: ").speed(2.0));
                ui.add(egui::DragValue::new(first_knockback).prefix("KB1: ").speed(5.0));
                ui.add(egui::DragValue::new(second_damage).prefix("Dmg2: ").speed(2.0));
                ui.add(egui::DragValue::new(second_knockback).prefix("KB2: ").speed(5.0));
            });
        }
        CardEffect::MarkingShot {
            speed,
            radius,
            lifetime,
            damage,
            knockback,
            core_speed,
            mark_duration,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(10.0));
                ui.add(egui::DragValue::new(mark_duration).prefix("MarkDur: ").speed(0.2));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(speed).prefix("Spd: ").speed(10.0));
                ui.add(egui::DragValue::new(radius).prefix("Rad: ").speed(0.5));
                ui.add(egui::DragValue::new(lifetime).prefix("Life: ").speed(0.05));
            });
        }
        CardEffect::MarkSeekingBolts {
            count,
            burst_interval,
            speed,
            radius,
            lifetime,
            damage,
            knockback,
            core_speed,
            stun_duration,
            stop_core_dead,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(count).prefix("Count: ").range(1..=6));
                ui.add(egui::DragValue::new(burst_interval).prefix("Int: ").speed(0.02));
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(speed).prefix("Spd: ").speed(10.0));
                ui.add(egui::DragValue::new(radius).prefix("Rad: ").speed(0.5));
                ui.add(egui::DragValue::new(lifetime).prefix("Life: ").speed(0.05));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(10.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(stun_duration).prefix("Stun: ").speed(0.1));
                ui.checkbox(stop_core_dead, "Stop Core");
            });
        }
        CardEffect::TrueShotVolley {
            speed,
            radius,
            lifetime,
            damage,
            knockback,
            core_speed,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(10.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(speed).prefix("Spd: ").speed(10.0));
                ui.add(egui::DragValue::new(radius).prefix("Rad: ").speed(0.5));
                ui.add(egui::DragValue::new(lifetime).prefix("Life: ").speed(0.05));
            });
        }
        CardEffect::Blueprint(bp) => {
            ui.label("Composable Data Blueprint:");
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::DragValue::new(&mut bp.guard_gain).prefix("Guard: ").speed(4.0));
                ui.add(
                    egui::DragValue::new(&mut bp.unbreakable_stacks)
                        .prefix("Unbrk: ")
                        .range(0..=3),
                );
                ui.add(
                    egui::DragValue::new(&mut bp.cleanse_status_immune_secs)
                        .prefix("Immune: ")
                        .speed(0.2),
                );
                ui.add(
                    egui::DragValue::new(&mut bp.channel_windup_secs)
                        .prefix("ChWind: ")
                        .speed(0.02),
                );
                ui.checkbox(&mut bp.stop_core_on_cast, "StopCoreCast");
                ui.add(egui::DragValue::new(&mut bp.curse_all_enemies).prefix("CurseAll: ").range(0..=5));
                ui.add(egui::DragValue::new(&mut bp.empower_all_allies).prefix("EmpAll: ").range(0..=3));
                ui.add(egui::DragValue::new(&mut bp.add_self_swarm).prefix("AddSwarm: ").range(0..=5));
                ui.add(egui::DragValue::new(&mut bp.swarm_release_aoe_radius).prefix("SwRelR: ").speed(4.0));
                ui.add(egui::DragValue::new(&mut bp.swarm_release_damage).prefix("SwRelDmg: ").speed(2.0));
                ui.add(egui::DragValue::new(&mut bp.swarm_release_knockback).prefix("SwRelKB: ").speed(5.0));
                ui.add(egui::DragValue::new(&mut bp.swarm_release_core_speed).prefix("SwRelCore: ").speed(10.0));
                ui.add(egui::DragValue::new(&mut bp.swarm_flight_base_secs).prefix("SwFlyBase: ").speed(0.05));
                ui.add(egui::DragValue::new(&mut bp.swarm_flight_per_stack_secs).prefix("SwFly/Stk: ").speed(0.05));
                ui.checkbox(&mut bp.refill_stamina, "RefillStam");
                ui.checkbox(&mut bp.requires_ko_ally, "ReqKOAlly");
                ui.add(egui::DragValue::new(&mut bp.draw_cards).prefix("Draw: ").range(0..=6));
                ui.add(
                    egui::DragValue::new(&mut bp.self_hp_drain_max_pct)
                        .prefix("DrainHP%: ")
                        .speed(0.05)
                        .range(0.0..=0.95),
                );
                ui.add(
                    egui::DragValue::new(&mut bp.giant_growth_secs)
                        .prefix("Grow: ")
                        .speed(0.2),
                );
                ui.add(
                    egui::DragValue::new(&mut bp.headhunter_stat_buff_secs)
                        .prefix("HHBuff: ")
                        .speed(0.2),
                );
            });
            if let Some(proj) = bp.projectile.as_mut() {
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::DragValue::new(&mut proj.count).prefix("ProjCnt: ").range(1..=12));
                    ui.add(egui::DragValue::new(&mut proj.speed).prefix("Spd: ").speed(10.0));
                    ui.add(egui::DragValue::new(&mut proj.radius).prefix("Rad: ").speed(1.0));
                    ui.add(egui::DragValue::new(&mut proj.lifetime).prefix("Life: ").speed(0.05));
                    ui.add(egui::DragValue::new(&mut proj.damage).prefix("Dmg: ").speed(2.0));
                    ui.add(egui::DragValue::new(&mut proj.knockback).prefix("KB: ").speed(5.0));
                    ui.add(egui::DragValue::new(&mut proj.core_speed).prefix("Core: ").speed(10.0));
                    ui.checkbox(&mut proj.pierce_players, "PiercePl");
                    ui.checkbox(&mut proj.pierce_core, "PierceCore");
                    ui.add(egui::DragValue::new(&mut proj.curse_stacks_on_hit).prefix("CurseHit: ").range(0..=5));
                    ui.add(egui::DragValue::new(&mut proj.ally_empower_on_pass).prefix("EmpPass: ").range(0..=3));
                    ui.add(egui::DragValue::new(&mut proj.scale_radius_per_swarm).prefix("SwRad+: ").speed(1.0));
                    ui.add(egui::DragValue::new(&mut proj.scale_dmg_pct_per_swarm).prefix("SwDmg%: ").speed(0.02));
                    ui.checkbox(&mut proj.consume_all_swarm, "ClearSwarm");
                });
            }
            if let Some(melee) = bp.melee.as_mut() {
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::DragValue::new(&mut melee.swings).prefix("Swings: ").range(1..=6));
                    ui.add(egui::DragValue::new(&mut melee.swing_interval).prefix("Int: ").speed(0.02));
                    ui.add(egui::DragValue::new(&mut melee.range).prefix("Rng: ").speed(4.0));
                    ui.add(egui::DragValue::new(&mut melee.half_width).prefix("HalfW: ").speed(2.0));
                    ui.add(egui::DragValue::new(&mut melee.damage).prefix("Dmg: ").speed(2.0));
                    ui.add(egui::DragValue::new(&mut melee.knockback).prefix("KB: ").speed(5.0));
                    ui.add(egui::DragValue::new(&mut melee.core_speed).prefix("Core: ").speed(10.0));
                    ui.checkbox(&mut melee.is_radial, "Radial");
                    ui.checkbox(&mut melee.is_beam, "Beam");
                    ui.add(egui::DragValue::new(&mut melee.shrink_secs).prefix("Shrink: ").speed(0.1));
                    ui.add(egui::DragValue::new(&mut melee.curse_stacks_on_hit).prefix("CurseHit: ").range(0..=5));
                    ui.add(egui::DragValue::new(&mut melee.ally_empower_on_hit).prefix("EmpHit: ").range(0..=3));
                    ui.add(egui::DragValue::new(&mut melee.stun_secs).prefix("Stun: ").speed(0.05));
                    ui.add(
                        egui::DragValue::new(&mut melee.windup_charge_max)
                            .prefix("ChgMax: ")
                            .speed(0.05),
                    );
                    ui.add(
                        egui::DragValue::new(&mut melee.blood_rage_lifesteal_max)
                            .prefix("BRHeal: ")
                            .speed(0.05),
                    );
                    ui.add(
                        egui::DragValue::new(&mut melee.blood_rage_kb_mult)
                            .prefix("BRKb: ")
                            .speed(0.05),
                    );
                    ui.add(
                        egui::DragValue::new(&mut melee.edge_sweetspot_dmg_mult)
                            .prefix("EdgeDmg: ")
                            .speed(0.05),
                    );
                    ui.add(egui::DragValue::new(&mut melee.headhunter_range_per_ko).prefix("HHRng: ").speed(2.0));
                    ui.add(egui::DragValue::new(&mut melee.headhunter_windup_speed_per_ko).prefix("HHSpd: ").speed(0.02));
                    ui.checkbox(&mut melee.pull_first_target, "PullFirst");
                    ui.add(egui::DragValue::new(&mut melee.unbreakable_on_any_hit).prefix("UnbrkHit: ").range(0..=3));
                    ui.add(egui::DragValue::new(&mut melee.close_sweetspot_dist).prefix("SweetD: ").speed(2.0));
                    ui.add(egui::DragValue::new(&mut melee.close_sweetspot_kb_mult).prefix("SweetKB: ").speed(0.05));
                    ui.add(egui::DragValue::new(&mut melee.unbreakable_on_close_sweetspot).prefix("SweetUnbrk: ").range(0..=3));
                });
            }
            if let Some(dash) = bp.dash.as_mut() {
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::DragValue::new(&mut dash.distance).prefix("Dist: ").speed(5.0));
                    ui.add(egui::DragValue::new(&mut dash.speed).prefix("Spd: ").speed(10.0));
                    ui.add(egui::DragValue::new(&mut dash.damage).prefix("Dmg: ").speed(2.0));
                    ui.add(egui::DragValue::new(&mut dash.knockback).prefix("KB: ").speed(5.0));
                    ui.add(egui::DragValue::new(&mut dash.core_speed).prefix("Core: ").speed(10.0));
                    ui.add(
                        egui::DragValue::new(&mut dash.grapple_stun_secs)
                            .prefix("Stun: ")
                            .speed(0.1),
                    );
                    ui.add(
                        egui::DragValue::new(&mut dash.pinball_max_bounces)
                            .prefix("Bounces: ")
                            .range(0..=6),
                    );
                    ui.checkbox(&mut dash.stop_on_first_hit, "StopHit");
                    ui.checkbox(&mut dash.stop_core_dead, "StopCore");
                    ui.checkbox(&mut dash.drag_targets, "Drag");
                    ui.add(
                        egui::DragValue::new(&mut dash.blood_rage_range_mult)
                            .prefix("BRRng: ")
                            .speed(0.05),
                    );
                    ui.add(
                        egui::DragValue::new(&mut dash.headhunter_speed_per_ko)
                            .prefix("HHSpd: ")
                            .speed(10.0),
                    );
                });
            }
            if let Some(leap) = bp.leap.as_mut() {
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::DragValue::new(&mut leap.range).prefix("LeapRng: ").speed(5.0));
                    ui.add(egui::DragValue::new(&mut leap.radius).prefix("AoER: ").speed(2.0));
                    ui.add(egui::DragValue::new(&mut leap.damage).prefix("Dmg: ").speed(2.0));
                    ui.add(egui::DragValue::new(&mut leap.knockback).prefix("KB: ").speed(5.0));
                    ui.add(egui::DragValue::new(&mut leap.core_speed).prefix("Core: ").speed(10.0));
                    ui.add(egui::DragValue::new(&mut leap.stun_secs).prefix("Stun: ").speed(0.05));
                    ui.add(
                        egui::DragValue::new(&mut leap.tempo_per_hit)
                            .prefix("TempoHit: ")
                            .range(0..=3),
                    );
                });
            }
            if let Some(spawn) = bp.spawn.as_mut() {
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut spawn.range).prefix("Rng: ").speed(4.0));
                    ui.add(egui::DragValue::new(&mut spawn.radius).prefix("SpawnR: ").speed(2.0));
                    ui.add(egui::DragValue::new(&mut spawn.duration).prefix("Dur: ").speed(0.2));
                    ui.checkbox(&mut spawn.bracket_fortress, "Bracket");
                    ui.checkbox(&mut spawn.rock_hard, "RockHard");
                });
            }
        }
    }
}
