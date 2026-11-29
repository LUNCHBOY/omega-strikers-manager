use serde::{Deserialize, Serialize};

use crate::cards::SoondubuKind;
use crate::stats::StatusKind;

/// Composable projectile payload for data-driven `CardEffect::Blueprint` abilities.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BlueprintProjectileSpec {
    pub count: u32,
    pub burst_interval: f32,
    pub spread_rad: f32,
    pub speed: f32,
    pub radius: f32,
    pub lifetime: f32,
    pub damage: f32,
    pub knockback: f32,
    pub core_speed: f32,
    pub pierce_players: bool,
    pub slow_on_hit: bool,
    pub burn_stacks: f32,
    pub chill_stacks: f32,
    pub apply_mark_secs: f32,
    pub stun_secs: f32,
    pub seek_marked: bool,
    pub per_marked_target: bool,
    pub stop_core_dead: bool,
    pub charge_windup_bonus: f32,
}

impl Default for BlueprintProjectileSpec {
    fn default() -> Self {
        Self {
            count: 1,
            burst_interval: 0.0,
            spread_rad: 0.0,
            speed: 900.0,
            radius: 15.0,
            lifetime: 0.9,
            damage: 120.0,
            knockback: 240.0,
            core_speed: 860.0,
            pierce_players: false,
            slow_on_hit: false,
            burn_stacks: 0.0,
            chill_stacks: 0.0,
            apply_mark_secs: 0.0,
            stun_secs: 0.0,
            seek_marked: false,
            per_marked_target: false,
            stop_core_dead: false,
            charge_windup_bonus: 0.0,
        }
    }
}

/// Composable melee swing payload for data-driven `CardEffect::Blueprint` abilities.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BlueprintMeleeSpec {
    pub swings: u32,
    pub swing_interval: f32,
    pub range: f32,
    pub half_width: f32,
    pub damage: f32,
    pub knockback: f32,
    pub core_speed: f32,
    pub is_radial: bool,
    pub burn_stacks: f32,
    pub chill_stacks: f32,
    pub stun_secs: f32,
    pub apply_mark_secs: f32,
}

impl Default for BlueprintMeleeSpec {
    fn default() -> Self {
        Self {
            swings: 1,
            swing_interval: 0.16,
            range: 160.0,
            half_width: 65.0,
            damage: 130.0,
            knockback: 290.0,
            core_speed: 860.0,
            is_radial: false,
            burn_stacks: 0.0,
            chill_stacks: 0.0,
            stun_secs: 0.0,
            apply_mark_secs: 0.0,
        }
    }
}

/// Composable dash payload for data-driven `CardEffect::Blueprint` abilities.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BlueprintDashSpec {
    pub distance: f32,
    pub speed: f32,
    pub damage: f32,
    pub knockback: f32,
    pub core_speed: f32,
    pub shield_self: bool,
    pub wall_bounce: bool,
}

impl Default for BlueprintDashSpec {
    fn default() -> Self {
        Self {
            distance: 250.0,
            speed: 820.0,
            damage: 135.0,
            knockback: 310.0,
            core_speed: 860.0,
            shield_self: false,
            wall_bounce: false,
        }
    }
}

/// Composable arena entity spawn payload (barriers, walls, or food bowls).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BlueprintSpawnSpec {
    pub range: f32,
    pub count: u32,
    pub line_spacing: f32,
    pub radius: f32,
    pub duration: f32,
    pub blocks_players: bool,
    pub blocks_core: bool,
    pub ally_eat_heal: f32,
    pub soondubu_kind: Option<SoondubuKind>,
}

impl Default for BlueprintSpawnSpec {
    fn default() -> Self {
        Self {
            range: 360.0,
            count: 1,
            line_spacing: 54.0,
            radius: 36.0,
            duration: 6.0,
            blocks_players: true,
            blocks_core: true,
            ally_eat_heal: 0.0,
            soondubu_kind: None,
        }
    }
}

/// Data-oriented, composable ability blueprint for authoring Striker moves without new `CardEffect` variants.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct MoveBlueprint {
    pub projectile: Option<BlueprintProjectileSpec>,
    pub melee: Option<BlueprintMeleeSpec>,
    pub dash: Option<BlueprintDashSpec>,
    pub spawn: Option<BlueprintSpawnSpec>,
    pub self_status: Option<(StatusKind, f32, f32)>,
    pub ally_status: Option<(StatusKind, f32, f32, bool)>,
    pub guard_gain: f32,
}

impl MoveBlueprint {
    pub fn has_movement_effect(&self) -> bool {
        self.dash.is_some()
    }

    pub fn is_telegraphed_area(&self) -> bool {
        self.projectile.is_some()
            || self.melee.is_some()
            || self.dash.is_some()
            || self.spawn.is_some()
    }

    pub fn effective_reach(&self, mob_mult: f32, t_rad: f32) -> f32 {
        if let Some(ref dash) = self.dash {
            return dash.distance * mob_mult + t_rad + 110.0;
        }
        if let Some(ref melee) = self.melee {
            return melee.range * 1.35 + t_rad + 75.0;
        }
        if let Some(ref proj) = self.projectile {
            return (proj.speed * proj.lifetime * 0.90).min(1450.0) + t_rad;
        }
        if let Some(ref spawn) = self.spawn {
            return spawn.range + 60.0 + t_rad;
        }
        420.0
    }
}
