use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::cards::SoondubuKind;
use crate::stats::StatusKind;

/// Computes the 7 `[`-shaped Tofu Fortress block world coordinates in front of Dubu,
/// offset forward so Dubu stands cleanly behind the `[` bracket without trapping himself.
pub fn tofu_fortress_bracket_positions(origin: Vec2, dir: Vec2) -> [Vec2; 7] {
    let f = dir.normalize_or(Vec2::X);
    let s = Vec2::new(-f.y, f.x);
    let base = origin + f * 115.0;
    [
        // Front wall (3 blocks perpendicular to facing)
        base + f * 20.0 - s * 82.0,
        base + f * 20.0,
        base + f * 20.0 + s * 82.0,
        // Top & bottom side arms flanking Dubu with generous lateral clearance (±142px)
        base - f * 30.0 - s * 142.0,
        base - f * 30.0 + s * 142.0,
        base - f * 80.0 - s * 142.0,
        base - f * 80.0 + s * 142.0,
    ]
}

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
    pub pierce_core: bool,
    pub curse_stacks_on_hit: u32,
    pub ally_empower_on_pass: u32,
    pub scale_radius_per_swarm: f32,
    pub scale_dmg_pct_per_swarm: f32,
    pub consume_all_swarm: bool,
}

impl Default for BlueprintProjectileSpec {
    fn default() -> Self {
        Self {
            count: 1,
            burst_interval: 0.0,
            spread_rad: 0.0,
            speed: 1600.0,
            radius: 15.0,
            lifetime: 0.65,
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
            pierce_core: false,
            curse_stacks_on_hit: 0,
            ally_empower_on_pass: 0,
            scale_radius_per_swarm: 0.0,
            scale_dmg_pct_per_swarm: 0.0,
            consume_all_swarm: false,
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
    pub is_beam: bool,
    pub shrink_secs: f32,
    pub curse_stacks_on_hit: u32,
    pub ally_empower_on_hit: u32,
    pub burn_stacks: f32,
    pub chill_stacks: f32,
    pub stun_secs: f32,
    pub apply_mark_secs: f32,
    /// Optional extra windup charge window (secs) that scales hit power up to max charge.
    pub windup_charge_max: f32,
    pub max_charge_dmg_mult: f32,
    pub max_charge_kb_mult: f32,
    pub max_charge_core_mult: f32,
    pub blood_rage_lifesteal_max: f32,
    pub blood_rage_kb_mult: f32,
    pub edge_sweetspot_dmg_mult: f32,
    pub alternating_lateral_offset: f32,
    pub headhunter_range_per_ko: f32,
    pub headhunter_windup_speed_per_ko: f32,
    pub pull_first_target: bool,
    pub unbreakable_on_any_hit: u32,
    pub close_sweetspot_dist: f32,
    pub close_sweetspot_kb_mult: f32,
    pub unbreakable_on_close_sweetspot: u32,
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
            is_beam: false,
            shrink_secs: 0.0,
            curse_stacks_on_hit: 0,
            ally_empower_on_hit: 0,
            burn_stacks: 0.0,
            chill_stacks: 0.0,
            stun_secs: 0.0,
            apply_mark_secs: 0.0,
            windup_charge_max: 0.0,
            max_charge_dmg_mult: 1.0,
            max_charge_kb_mult: 1.0,
            max_charge_core_mult: 1.0,
            blood_rage_lifesteal_max: 0.0,
            blood_rage_kb_mult: 0.0,
            edge_sweetspot_dmg_mult: 1.0,
            alternating_lateral_offset: 0.0,
            headhunter_range_per_ko: 0.0,
            headhunter_windup_speed_per_ko: 0.0,
            pull_first_target: false,
            unbreakable_on_any_hit: 0,
            close_sweetspot_dist: 0.0,
            close_sweetspot_kb_mult: 1.0,
            unbreakable_on_close_sweetspot: 0,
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
    pub stop_on_first_hit: bool,
    pub stop_core_dead: bool,
    pub grapple_stun_secs: f32,
    pub tempo_gain_on_hit: u32,
    pub tempo_self_draw_req: u32,
    pub pinball_max_bounces: u8,
    pub pinball_duration: f32,
    pub drag_targets: bool,
    pub blood_rage_range_mult: f32,
    pub headhunter_speed_per_ko: f32,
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
            stop_on_first_hit: false,
            stop_core_dead: false,
            grapple_stun_secs: 0.0,
            tempo_gain_on_hit: 0,
            tempo_self_draw_req: 0,
            pinball_max_bounces: 0,
            pinball_duration: 0.0,
            drag_targets: false,
            blood_rage_range_mult: 0.0,
            headhunter_speed_per_ko: 0.0,
        }
    }
}

/// Composable aerial leap + AoE landing payload for data-driven `CardEffect::Blueprint` abilities.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BlueprintLeapSpec {
    pub range: f32,
    pub radius: f32,
    pub apex_height: f32,
    pub damage: f32,
    pub knockback: f32,
    pub core_speed: f32,
    pub tempo_per_hit: u32,
    pub tempo_self_draw_req: u32,
    pub stun_secs: f32,
}

impl Default for BlueprintLeapSpec {
    fn default() -> Self {
        Self {
            range: 330.0,
            radius: 135.0,
            apex_height: 76.0,
            damage: 145.0,
            knockback: 340.0,
            core_speed: 930.0,
            tempo_per_hit: 0,
            tempo_self_draw_req: 0,
            stun_secs: 0.0,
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
    pub bracket_fortress: bool,
    pub rock_hard: bool,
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
            bracket_fortress: false,
            rock_hard: false,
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
    pub leap: Option<BlueprintLeapSpec>,
    pub spawn: Option<BlueprintSpawnSpec>,
    pub self_status: Option<(StatusKind, f32, f32)>,
    pub ally_status: Option<(StatusKind, f32, f32, bool)>,
    pub guard_gain: f32,
    pub unbreakable_stacks: u32,
    pub cleanse_status_immune_secs: f32,
    pub refill_stamina: bool,
    pub requires_ko_ally: bool,
    pub self_hp_drain_max_pct: f32,
    pub draw_cards: u32,
    pub headhunter_stat_buff_secs: f32,
    pub giant_growth_secs: f32,
    pub channel_windup_secs: f32,
    pub stop_core_on_cast: bool,
    pub curse_all_enemies: u32,
    pub empower_all_allies: u32,
    pub add_self_swarm: u32,
    pub swarm_release_aoe_radius: f32,
    pub swarm_release_damage: f32,
    pub swarm_release_knockback: f32,
    pub swarm_release_core_speed: f32,
    pub swarm_flight_base_secs: f32,
    pub swarm_flight_per_stack_secs: f32,
}

impl MoveBlueprint {
    pub fn has_movement_effect(&self) -> bool {
        self.dash.is_some() || self.leap.is_some()
    }

    pub fn is_telegraphed_area(&self) -> bool {
        self.projectile.is_some()
            || self.melee.is_some()
            || self.dash.is_some()
            || self.leap.is_some()
            || self.spawn.is_some()
            || self.swarm_release_aoe_radius > 0.0
            || self.stop_core_on_cast
    }

    pub fn effective_reach(&self, mob_mult: f32, t_rad: f32) -> f32 {
        if let Some(ref leap) = self.leap {
            return leap.range * mob_mult + leap.radius * 0.75 + t_rad;
        }
        if let Some(ref dash) = self.dash {
            return dash.distance * mob_mult + t_rad + 110.0;
        }
        if let Some(ref melee) = self.melee {
            if melee.is_beam {
                return melee.range * 1.02 + t_rad;
            }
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

    pub fn effective_reach_for_striker(&self, st: &crate::arena::StrikerEntity, t_rad: f32) -> f32 {
        let d = st.derived();
        let mob_mult = d.mobility_range_mult;
        let missing_hp = (1.0 - (st.stagger / d.max_stagger.max(1.0)).clamp(0.0, 1.0)).max(0.0);
        let ko_stacks = (st.slayer_stacks.min(5)) as f32;
        if let Some(ref dash) = self.dash {
            let eff_d = dash.distance * (1.0 + dash.blood_rage_range_mult * missing_hp);
            return eff_d * mob_mult + t_rad + 110.0;
        }
        if let Some(ref melee) = self.melee {
            let eff_r = melee.range + melee.headhunter_range_per_ko * ko_stacks;
            return eff_r * 1.35 + t_rad + 75.0;
        }
        self.effective_reach(mob_mult, t_rad)
    }
}
