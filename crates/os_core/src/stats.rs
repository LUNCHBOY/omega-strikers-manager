use serde::{Deserialize, Serialize};

use crate::awakenings::AwakeningId;

/// Which side of the arena a team defends and attacks from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TeamSide {
    /// Defends left goal (`x = -ARENA_HALF_W`), attacks right (`+x`).
    Player,
    /// Defends right goal (`x = +ARENA_HALF_W`), attacks left (`-x`).
    Opponent,
}

impl TeamSide {
    pub fn opposite(self) -> Self {
        match self {
            TeamSide::Player => TeamSide::Opponent,
            TeamSide::Opponent => TeamSide::Player,
        }
    }

    /// Forward attack direction on the X axis (`+1.0` for Player, `-1.0` for Opponent).
    pub fn forward_x(self) -> f32 {
        match self {
            TeamSide::Player => 1.0,
            TeamSide::Opponent => -1.0,
        }
    }
}

/// Tactical slot on the 3-player field roster.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RoleSlot {
    Goalie,
    Midfield,
    Striker,
}

impl RoleSlot {
    pub const ALL: [RoleSlot; 3] = [RoleSlot::Goalie, RoleSlot::Midfield, RoleSlot::Striker];

    pub fn index(self) -> usize {
        match self {
            RoleSlot::Goalie => 0,
            RoleSlot::Midfield => 1,
            RoleSlot::Striker => 2,
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            RoleSlot::Goalie => "G",
            RoleSlot::Midfield => "M",
            RoleSlot::Striker => "S",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            RoleSlot::Goalie => "Goalie",
            RoleSlot::Midfield => "Midfield",
            RoleSlot::Striker => "Striker",
        }
    }

    pub fn display_role_name(self) -> &'static str {
        match self {
            RoleSlot::Goalie => "Goalie",
            RoleSlot::Midfield => "Midfield",
            RoleSlot::Striker => "Forward",
        }
    }

    pub fn short_role_badge(self) -> &'static str {
        match self {
            RoleSlot::Goalie => "GOALIE",
            RoleSlot::Midfield => "MID",
            RoleSlot::Striker => "FWD",
        }
    }
}

/// Between-points tactical directive controlling a Striker's real-time card & positioning priority.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum FocusOrder {
    #[default]
    Balanced,
    Scoring,
    KoHunt,
    Defensive,
    Combos,
}

impl FocusOrder {
    pub const ALL: [FocusOrder; 5] = [
        FocusOrder::Balanced,
        FocusOrder::Scoring,
        FocusOrder::KoHunt,
        FocusOrder::Defensive,
        FocusOrder::Combos,
    ];

    pub fn label(self) -> &'static str {
        match self {
            FocusOrder::Balanced => "Balanced",
            FocusOrder::Scoring => "Scoring",
            FocusOrder::KoHunt => "KO Hunt",
            FocusOrder::Defensive => "Defend",
            FocusOrder::Combos => "Combos",
        }
    }

    pub fn short_badge(self) -> &'static str {
        match self {
            FocusOrder::Balanced => "BAL",
            FocusOrder::Scoring => "GOAL",
            FocusOrder::KoHunt => "KO",
            FocusOrder::Defensive => "DEF",
            FocusOrder::Combos => "CMB",
        }
    }

    pub fn default_for_role(role: RoleSlot) -> Self {
        match role {
            RoleSlot::Goalie => FocusOrder::Defensive,
            RoleSlot::Midfield => FocusOrder::Combos,
            RoleSlot::Striker => FocusOrder::Scoring,
        }
    }
}

/// Core 5 character stats scaled by training, level, traits, and in-match buffs.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BaseStats {
    /// Health (max stagger), continuous/post-hit stagger regen, & Knockback Poise.
    pub resilience: f32,
    /// Strength of hits (player stagger damage, knockback force, Core strike speed).
    pub power: f32,
    /// Stamina pool & resting stamina regeneration per step.
    pub endurance: f32,
    /// Field move speed & movement ability distance coverage.
    pub speed: f32,
    /// Move optimization (Core trajectory prediction, steering cut responsiveness, shot angling).
    pub wit: f32,
    /// Physical body radius on the pitch (e.g. Dubu/X larger than Estelle/Era).
    pub radius: f32,
}

/// Post-modifier character stat totals for UI display and tactical inspection.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct EffectiveStats {
    pub resilience: f32,
    pub power: f32,
    pub endurance: f32,
    pub speed: f32,
    pub wit: f32,
}

/// Derived combat, stamina, mobility & AI optimization values computed from `BaseStats` + modifiers.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DerivedStats {
    pub max_stagger: f32,
    pub stagger_regen_per_sec: f32,
    pub stagger_regen_delay: f32,
    pub stagger_recovery_ratio: f32,
    pub knockback_resist: f32,
    pub power_mult: f32,
    pub core_hit_speed: f32,
    pub max_stamina: f32,
    pub stamina_regen_per_step: f32,
    pub move_speed: f32,
    pub mobility_range_mult: f32,
    pub wit_factor: f32,
    pub lead_prediction_secs: f32,
    pub steering_accel: f32,
    pub strike_cooldown: f32,
    pub card_draw_interval: f32,
    pub radius: f32,
}

impl BaseStats {
    /// Computes post-modifier effective stats (before percentage status buffs).
    pub fn effective(&self, mods: &[StatModifier]) -> EffectiveStats {
        let mut res = self.resilience;
        let mut pow = self.power;
        let mut end = self.endurance;
        let mut spd = self.speed;
        let mut wit = self.wit;

        for m in mods {
            res += m.resilience_delta;
            pow += m.power_delta;
            end += m.endurance_delta;
            spd += m.speed_delta;
            wit += m.wit_delta;
        }

        EffectiveStats {
            resilience: res.max(10.0),
            power: pow.max(10.0),
            endurance: end.max(0.0),
            speed: spd.max(10.0),
            wit: wit.max(10.0),
        }
    }

    /// Computes post-modifier effective stats including active status multipliers (e.g. Performance Pressure).
    pub fn effective_with_statuses(
        &self,
        mods: &[StatModifier],
        statuses: &[StatusEffect],
    ) -> EffectiveStats {
        let mut eff = self.effective(mods);
        let pressure_stacks = statuses
            .iter()
            .filter(|s| s.kind == StatusKind::PerformancePressure && s.remaining > 0.0)
            .map(|s| s.potency)
            .fold(0.0_f32, f32::max);
        if pressure_stacks > 0.0 {
            let mult = 1.0 + 0.075 * pressure_stacks.clamp(0.0, 3.0);
            eff.resilience *= mult;
            eff.power *= mult;
            eff.endurance *= mult;
            eff.speed *= mult;
            eff.wit *= mult;
        }
        eff
    }

    pub fn derive(
        &self,
        mods: &[StatModifier],
        statuses: &[StatusEffect],
        awakenings: &[AwakeningId],
    ) -> DerivedStats {
        let eff = self.effective_with_statuses(mods, statuses);
        let mut radius_mult = 1.0_f32;
        let mut move_mult = 1.0_f32;
        let mut power_bonus_mult = 1.0_f32;
        let mut mob_bonus_mult = 1.0_f32;
        let mut extra_kb_resist = 0.0_f32;
        let mut extra_core_speed_mult = 1.0_f32;

        for m in mods {
            radius_mult += m.size_mult_delta;
        }

        for a in awakenings {
            match a {
                AwakeningId::ImmovableObject => {
                    extra_kb_resist += 0.65;
                    radius_mult += 0.18;
                }
                AwakeningId::MirageDrive => {
                    mob_bonus_mult += 0.15;
                    move_mult += 0.06;
                }
                AwakeningId::CoreOverclock => {
                    extra_core_speed_mult += 0.15;
                }
                _ => {}
            }
        }

        let unstoppable = statuses
            .iter()
            .any(|s| s.kind == StatusKind::Unstoppable && s.remaining > 0.0);

        for s in statuses {
            if s.remaining <= 0.0 {
                continue;
            }
            match s.kind {
                StatusKind::Haste => move_mult += 0.28 * s.potency,
                StatusKind::Slowed if !unstoppable => move_mult -= (0.28 * s.potency).min(0.55),
                StatusKind::Chill if !unstoppable => move_mult -= (0.10 * s.potency).min(0.50),
                StatusKind::Frozen if !unstoppable => move_mult = 0.0,
                StatusKind::Empowered => power_bonus_mult += 0.25 * s.potency,
                StatusKind::Supercharged => {
                    power_bonus_mult += 0.30 * s.potency;
                    radius_mult += 0.28 * s.potency;
                    move_mult += 0.14 * s.potency;
                }
                StatusKind::Shrunk => {
                    radius_mult -= 0.24;
                    power_bonus_mult -= 0.25;
                }
                StatusKind::TreasuredEmpower => {
                    if s.potency >= 1.0 {
                        radius_mult += 0.18;
                        power_bonus_mult += 0.08 * s.potency;
                    }
                    if s.potency >= 2.0 {
                        move_mult += 0.22;
                    }
                }
                StatusKind::Unstoppable => {
                    extra_kb_resist += 0.75;
                    radius_mult += 0.16;
                    extra_core_speed_mult += 0.20;
                }
                StatusKind::RollMomentum => {
                    move_mult += 0.08 * s.potency;
                    power_bonus_mult += 0.08 * s.potency;
                }
                _ => {}
            }
        }

        let res = eff.resilience;
        let pow = eff.power;
        let end = eff.endurance;
        let spd = eff.speed;
        let wit = eff.wit;
        let wit_factor = ((wit - 15.0) / 75.0).clamp(0.0, 1.0);
        let speed_factor = if statuses
            .iter()
            .any(|s| s.kind == StatusKind::Frozen && s.remaining > 0.0)
            && !unstoppable
        {
            0.0
        } else {
            move_mult.max(0.35)
        };

        let phys = crate::data_db::physics_config();
        DerivedStats {
            max_stagger: 280.0 + res * 20.0,
            stagger_regen_per_sec: 8.0 + res * 0.95,
            stagger_regen_delay: (2.05 - res * 0.008).clamp(1.10, 2.05),
            stagger_recovery_ratio: (0.40 + res * 0.0035).clamp(0.40, 0.75),
            knockback_resist: (res * phys.kb_resist_per_resilience * 1.12 + extra_kb_resist)
                .clamp(0.0, 0.90),
            power_mult: (0.34 + pow * 0.017) * power_bonus_mult.max(0.45),
            core_hit_speed: (395.0 + pow * 8.0) * power_bonus_mult.max(0.45) * extra_core_speed_mult,
            max_stamina: phys.stamina_base_pool + end * phys.stamina_per_endurance,
            stamina_regen_per_step: phys.stamina_regen_base + end * phys.stamina_regen_per_endurance,
            move_speed: (128.0 + spd * 3.85) * speed_factor,
            mobility_range_mult: ((0.52 + spd * 0.0125) * move_mult.max(0.70) * mob_bonus_mult)
                .clamp(0.55, 2.45),
            wit_factor,
            lead_prediction_secs: 0.54,
            steering_accel: 11.5 + wit * 0.19,
            strike_cooldown: (1.30 - wit * 0.0060 - spd * 0.0025).clamp(0.42, 1.30),
            card_draw_interval: (6.40 - wit * 0.023).clamp(2.80, 6.50),
            radius: (self.radius * radius_mult).clamp(18.0, 62.0),
        }
    }
}

/// Maps a numeric stat (`10..115+`) to a crisp anime broadcast rank badge (`D`..`SS`).
pub fn stat_grade(val: f32) -> &'static str {
    if val < 45.0 {
        "D"
    } else if val < 58.0 {
        "C"
    } else if val < 72.0 {
        "B"
    } else if val < 86.0 {
        "A"
    } else if val < 100.0 {
        "S"
    } else {
        "SS"
    }
}

/// Active status effect types in match simulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StatusKind {
    /// Depleted stagger: incoming knockback multiplied by 2.35x until recovery.
    Staggered,
    /// Immune to stagger damage and knockback.
    Evading,
    /// Increased movement speed & ability coverage.
    Haste,
    /// Reduced movement speed.
    Slowed,
    /// Reduced stagger damage and knockback taken.
    Shielded,
    /// Takes +35% stagger damage and knockback.
    Marked,
    /// Increased power and core strike velocity.
    Empowered,
    /// Larger body size, power, and speed (e.g. X Maximus).
    Supercharged,
    /// Stackable stagger DOT (`potency` = stack count) that cuts passive stagger regen.
    Burn,
    /// Hits and Core strikes trigger AoE Burn Splash (`potency` = splash Burn stacks).
    WildfireAura,
    /// Stackable evasion (`potency` = charges): negates an incoming hit, sidesteps, & +1 Combo.
    DodgeCharges,
    /// Empowers next Core strike with +28% speed, sharp corner placement, SpinBoost, and Overcharge pierce.
    CoreDynamo,
    /// Stackable Chill (`potency` = stacks 1..=4): slows move speed and Freezes at threshold.
    Chill,
    /// Frozen solid: immobilizes movement & Basic Strikes; heavy hits Shatter for bonus dmg.
    Frozen,
    /// Shrunk by Era Dark Magicks: -24% size, -25% power, +25% knockback taken.
    Shrunk,
    /// Hexed by Era Dark Magicks: +25% stagger damage taken & drains Stamina on hit.
    Hexed,
    /// Isolated as X's Nemesis target (+35% dmg/KB from X, deals -25% dmg to X).
    NemesisMarked,
    /// Dubu Iron Wall state: massive Knockback Poise, +size, immune to Slow/Chill/Frozen.
    Unstoppable,
    /// Stackable Dubu Roll Momentum (`potency` = stacks): boosts Dash impact & cuts [Mobility] Stam cost.
    RollMomentum,
    /// Stackable Juliette Tempo Brawler rhythm stacks (decays 1 stack over time, -1 on hit; reduces card Stamina costs).
    Tempo,
    /// Juliette Tempo Counter raised boxer guard: negates hit and teleports behind attacker.
    CounterStance,
    /// Juliette Judoist Offense Weight Shift: deals and receives increased knockback.
    OffenseStance,
    /// Juliette Judoist Defense Weight Shift: deals and receives reduced knockback.
    DefenseStance,
    /// Planted by Offense-stance Force Palm: detonates in an AoE after a short delay.
    Resonance,
    /// Held/pinned by Defense-stance Grapple until escape.
    Grappled,
    /// Kai Sniper Take Aim charge (0..=100) accumulated while holding Sniper cards in hand; Empowered at 100.
    TakeAim,
    /// Kai Salvo airborne untargetable state: immune to targeting and incoming hits while leaping high.
    Untargetable,
    /// Kai Shot Caller Performance Pressure (`potency` = stacks 1..=3): +14% all stats per stack; Breakdown at 3.
    PerformancePressure,
    /// Cracked under 3 stacks of Performance Pressure: runs to a safe corner and stays there until calm.
    Breakdown,
    /// Kai King's Plan: holds 3 stacks of Performance Pressure with Breakdown immunity; shouts pause ally pressure.
    KingsPlan,
    /// Dubu Master Chef: stackable fullness (`potency` = stacks). At 3 stacks, non-Dubu characters cannot eat food.
    Fed,
    /// Dubu Spicy Soondubu buff: all attacks inflict +1 additional stack of Burn for 5s.
    SpicyHeat,
    /// Dubu Soupy Soondubu buff: halves reactive Evade stamina cost for 5s.
    SoupyBroth,
    /// Dubu Iron Wall stack: each stack negates 1 incoming attack (max 3).
    Unbreakable,
    /// Immune to negative status effects (e.g. from Dubu Rolly Poly Unstoppable).
    StatusImmune,
    /// Era Dark Magicks: stacks 1..=5, each stack reduces a unique core stat by 10%; 5 stacks blocks buffs.
    Curse,
    /// Era Treasured Ally: stacks 1..=3 (+size at 1, +speed at 2, full Stamina refresh at 3).
    TreasuredEmpower,
    /// Era Butterfly Master: stackable Swarm resource powering Swarm Release, Flight & Destruction.
    Swarm,
}

impl StatusKind {
    pub const ALL: [StatusKind; 38] = [
        StatusKind::Staggered,
        StatusKind::Evading,
        StatusKind::Haste,
        StatusKind::Slowed,
        StatusKind::Shielded,
        StatusKind::Marked,
        StatusKind::Empowered,
        StatusKind::Supercharged,
        StatusKind::Burn,
        StatusKind::WildfireAura,
        StatusKind::DodgeCharges,
        StatusKind::CoreDynamo,
        StatusKind::Chill,
        StatusKind::Frozen,
        StatusKind::Shrunk,
        StatusKind::Hexed,
        StatusKind::NemesisMarked,
        StatusKind::Unstoppable,
        StatusKind::RollMomentum,
        StatusKind::Tempo,
        StatusKind::CounterStance,
        StatusKind::OffenseStance,
        StatusKind::DefenseStance,
        StatusKind::Resonance,
        StatusKind::Grappled,
        StatusKind::TakeAim,
        StatusKind::Untargetable,
        StatusKind::PerformancePressure,
        StatusKind::Breakdown,
        StatusKind::KingsPlan,
        StatusKind::Fed,
        StatusKind::SpicyHeat,
        StatusKind::SoupyBroth,
        StatusKind::Unbreakable,
        StatusKind::StatusImmune,
        StatusKind::Curse,
        StatusKind::TreasuredEmpower,
        StatusKind::Swarm,
    ];

    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|&k| k == self)
            .expect("StatusKind missing from StatusKind::ALL")
    }

    pub fn icon_slug(self) -> &'static str {
        match self {
            StatusKind::Staggered => "staggered",
            StatusKind::Evading => "evading",
            StatusKind::Haste => "haste",
            StatusKind::Slowed => "slowed",
            StatusKind::Shielded => "shielded",
            StatusKind::Marked => "marked",
            StatusKind::Empowered => "empowered",
            StatusKind::Supercharged => "supercharged",
            StatusKind::Burn => "burn",
            StatusKind::WildfireAura => "wildfire_aura",
            StatusKind::DodgeCharges => "dodge_charges",
            StatusKind::CoreDynamo => "core_dynamo",
            StatusKind::Chill => "chill",
            StatusKind::Frozen => "frozen",
            StatusKind::Shrunk => "shrunk",
            StatusKind::Hexed => "hexed",
            StatusKind::NemesisMarked => "nemesis_marked",
            StatusKind::Unstoppable => "unstoppable",
            StatusKind::RollMomentum => "roll_momentum",
            StatusKind::Tempo => "tempo",
            StatusKind::CounterStance => "counter_stance",
            StatusKind::OffenseStance => "offense_stance",
            StatusKind::DefenseStance => "defense_stance",
            StatusKind::Resonance => "resonance",
            StatusKind::Grappled => "grappled",
            StatusKind::TakeAim => "take_aim",
            StatusKind::Untargetable => "untargetable",
            StatusKind::PerformancePressure => "performance_pressure",
            StatusKind::Breakdown => "breakdown",
            StatusKind::KingsPlan => "kings_plan",
            StatusKind::Fed => "fed",
            StatusKind::SpicyHeat => "spicy_heat",
            StatusKind::SoupyBroth => "soupy_broth",
            StatusKind::Unbreakable => "unbreakable",
            StatusKind::StatusImmune => "status_immune",
            StatusKind::Curse => "curse",
            StatusKind::TreasuredEmpower => "treasured_empower",
            StatusKind::Swarm => "swarm",
        }
    }

    pub fn is_negative_status(self) -> bool {
        matches!(
            self,
            StatusKind::Staggered
                | StatusKind::Slowed
                | StatusKind::Marked
                | StatusKind::Burn
                | StatusKind::Chill
                | StatusKind::Frozen
                | StatusKind::Shrunk
                | StatusKind::Hexed
                | StatusKind::NemesisMarked
                | StatusKind::Grappled
                | StatusKind::PerformancePressure
                | StatusKind::Breakdown
                | StatusKind::Curse
        )
    }

    pub fn is_buff_status(self) -> bool {
        matches!(
            self,
            StatusKind::Haste
                | StatusKind::Shielded
                | StatusKind::Empowered
                | StatusKind::Supercharged
                | StatusKind::WildfireAura
                | StatusKind::DodgeCharges
                | StatusKind::CoreDynamo
                | StatusKind::Unstoppable
                | StatusKind::RollMomentum
                | StatusKind::Tempo
                | StatusKind::CounterStance
                | StatusKind::KingsPlan
                | StatusKind::SpicyHeat
                | StatusKind::SoupyBroth
                | StatusKind::Unbreakable
                | StatusKind::StatusImmune
                | StatusKind::TreasuredEmpower
        )
    }

    pub fn is_stackable(self) -> bool {
        matches!(
            self,
            StatusKind::Burn
                | StatusKind::Tempo
                | StatusKind::Chill
                | StatusKind::DodgeCharges
                | StatusKind::RollMomentum
                | StatusKind::WildfireAura
                | StatusKind::TakeAim
                | StatusKind::PerformancePressure
                | StatusKind::Fed
                | StatusKind::Unbreakable
                | StatusKind::Curse
                | StatusKind::TreasuredEmpower
                | StatusKind::Swarm
        )
    }

    pub fn display_priority(self) -> u8 {
        match self {
            StatusKind::Staggered => 0,
            StatusKind::Frozen => 1,
            StatusKind::Breakdown => 2,
            StatusKind::Grappled => 3,
            StatusKind::StatusImmune => 4,
            StatusKind::Unbreakable => 5,
            StatusKind::Untargetable => 6,
            StatusKind::CounterStance => 7,
            StatusKind::KingsPlan => 8,
            StatusKind::PerformancePressure => 9,
            StatusKind::Burn => 10,
            StatusKind::SpicyHeat => 11,
            StatusKind::SoupyBroth => 12,
            StatusKind::Fed => 13,
            StatusKind::TakeAim => 14,
            StatusKind::Tempo | StatusKind::Swarm => 15,
            StatusKind::Resonance => 16,
            StatusKind::OffenseStance => 17,
            StatusKind::DefenseStance => 18,
            StatusKind::Chill => 19,
            StatusKind::DodgeCharges => 20,
            StatusKind::Unstoppable => 21,
            StatusKind::Supercharged | StatusKind::TreasuredEmpower => 22,
            StatusKind::Shielded => 23,
            StatusKind::Empowered => 24,
            StatusKind::CoreDynamo => 25,
            StatusKind::WildfireAura => 26,
            StatusKind::RollMomentum => 27,
            StatusKind::Marked => 28,
            StatusKind::NemesisMarked => 29,
            StatusKind::Hexed | StatusKind::Curse => 30,
            StatusKind::Shrunk => 31,
            StatusKind::Haste => 32,
            StatusKind::Slowed => 33,
            StatusKind::Evading => 34,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StatusEffect {
    pub kind: StatusKind,
    pub remaining: f32,
    pub potency: f32,
}

/// Traits earned from training events, match milestones, or awakenings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TraitId {
    BuiltDifferent,
    HeavyHitter,
    QuickFeet,
    IronWill,
    SecondWindMastery,
    ClutchStriker,
    TacticalGenius,
}

impl TraitId {
    pub fn name(self) -> &'static str {
        match self {
            TraitId::BuiltDifferent => "Built Different",
            TraitId::HeavyHitter => "Heavy Hitter",
            TraitId::QuickFeet => "Quick Feet",
            TraitId::IronWill => "Iron Will",
            TraitId::SecondWindMastery => "Second Wind",
            TraitId::ClutchStriker => "Clutch Striker",
            TraitId::TacticalGenius => "Tactical Genius",
        }
    }

    pub fn to_modifier(self) -> StatModifier {
        match self {
            TraitId::BuiltDifferent => StatModifier {
                label: "Built Different".to_string(),
                resilience_delta: 15.0,
                power_delta: 8.0,
                endurance_delta: 0.0,
                speed_delta: -4.0,
                wit_delta: 0.0,
                size_mult_delta: 0.22,
            },
            TraitId::HeavyHitter => StatModifier {
                label: "Heavy Hitter".to_string(),
                resilience_delta: 0.0,
                power_delta: 18.0,
                endurance_delta: 0.0,
                speed_delta: 0.0,
                wit_delta: 0.0,
                size_mult_delta: 0.0,
            },
            TraitId::QuickFeet => StatModifier {
                label: "Quick Feet".to_string(),
                resilience_delta: 0.0,
                power_delta: 0.0,
                endurance_delta: 0.0,
                speed_delta: 18.0,
                wit_delta: 0.0,
                size_mult_delta: 0.0,
            },
            TraitId::IronWill => StatModifier {
                label: "Iron Will".to_string(),
                resilience_delta: 22.0,
                power_delta: 0.0,
                endurance_delta: 8.0,
                speed_delta: 0.0,
                wit_delta: 0.0,
                size_mult_delta: 0.0,
            },
            TraitId::SecondWindMastery => StatModifier {
                label: "Second Wind".to_string(),
                resilience_delta: 0.0,
                power_delta: 0.0,
                endurance_delta: 24.0,
                speed_delta: 4.0,
                wit_delta: 0.0,
                size_mult_delta: 0.0,
            },
            TraitId::ClutchStriker => StatModifier {
                label: "Clutch Striker".to_string(),
                resilience_delta: 0.0,
                power_delta: 10.0,
                endurance_delta: 6.0,
                speed_delta: 8.0,
                wit_delta: 8.0,
                size_mult_delta: 0.0,
            },
            TraitId::TacticalGenius => StatModifier {
                label: "Tactical Genius".to_string(),
                resilience_delta: 0.0,
                power_delta: 0.0,
                endurance_delta: 6.0,
                speed_delta: 0.0,
                wit_delta: 18.0,
                size_mult_delta: 0.0,
            },
        }
    }
}

/// Additive stat modifier applied by traits, training, or manager tactics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatModifier {
    pub label: String,
    pub resilience_delta: f32,
    pub power_delta: f32,
    pub endurance_delta: f32,
    pub speed_delta: f32,
    pub wit_delta: f32,
    pub size_mult_delta: f32,
}

/// Per-character match statistics and XP telemetry.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MatchContribution {
    pub goals: u32,
    pub assists: u32,
    pub saves: u32,
    pub barriers_broken: u32,
    pub knockouts: u32,
    #[serde(default)]
    pub player_hits: u32,
    pub damage_dealt: f32,
    pub core_strikes: u32,
    pub orbs_collected: u32,
    pub cards_played: u32,
    pub xp_earned: u32,
}

impl MatchContribution {
    pub fn compute_match_xp(&self, team_won: bool) -> u32 {
        let base = if team_won { 45 } else { 25 };
        base + self.goals * 30
            + self.assists * 15
            + self.saves * 15
            + self.barriers_broken * 12
            + self.knockouts * 25
            + self.orbs_collected * 8
            + self.core_strikes * 3
            + (self.damage_dealt / 150.0) as u32
    }
}
