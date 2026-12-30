use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::awakenings::AwakeningId;
use crate::campaign::CoachGender;
use crate::cards::{build_striker_personal_deck, CardDef, CardId, CardOwner, DeckState, MoveTag, MoveTarget};
use crate::roguelite::{CoachRelicId, PairBond};
use crate::roster::{striker_template, StrikerId};
use crate::stats::{
    BaseStats, DerivedStats, EffectiveStats, FocusOrder, MatchContribution, RoleSlot, StatModifier,
    StatusEffect, StatusKind, TeamSide, TraitId,
};

pub const ARENA_HALF_W: f32 = 800.0;
pub const ARENA_HALF_H: f32 = 450.0;
pub const GOAL_HALF_H: f32 = 175.0;
pub const CORE_RADIUS: f32 = 22.0;
pub const GOAL_GATE_UNLOCK_DELAY: f32 = 0.35;
pub const GOAL_GATE_SLIDE_DURATION: f32 = 0.95;
pub const COACH_TACTIC_DURATION_SECS: f32 = 8.0;
pub const COACH_CARD_INTERVAL_SECS: f32 = 12.0;
pub const COACH_OPENING_INTERVAL_SECS: f32 = 4.0;

const COACH_RAIL_X: f32 = 895.0;
const COACH_RAIL_TOP_Y: f32 = 496.0;
const COACH_RAIL_BOT_Y: f32 = -380.0;
const COACH_RAIL_SIDE_LEN: f32 = COACH_RAIL_TOP_Y - COACH_RAIL_BOT_Y; // 876.0
const COACH_RAIL_TOP_LEN: f32 = COACH_RAIL_X * 2.0; // 1790.0
const COACH_RAIL_TOTAL_LEN: f32 = COACH_RAIL_SIDE_LEN * 2.0 + COACH_RAIL_TOP_LEN; // 3542.0

/// Maps arc-length parameter `s` along the 3-edge Player Coach perimeter U-rail to world coordinates.
pub fn player_coach_rail_point(s: f32) -> Vec2 {
    let s = s.clamp(0.0, COACH_RAIL_TOTAL_LEN);
    if s <= COACH_RAIL_SIDE_LEN {
        Vec2::new(-COACH_RAIL_X, COACH_RAIL_BOT_Y + s)
    } else if s <= COACH_RAIL_SIDE_LEN + COACH_RAIL_TOP_LEN {
        let dx = s - COACH_RAIL_SIDE_LEN;
        Vec2::new(-COACH_RAIL_X + dx, COACH_RAIL_TOP_Y)
    } else {
        let dy = s - (COACH_RAIL_SIDE_LEN + COACH_RAIL_TOP_LEN);
        Vec2::new(COACH_RAIL_X, COACH_RAIL_TOP_Y - dy)
    }
}

/// Projects an edge click in arena coordinates onto the Player Coach 3-edge perimeter U-rail.
/// Returns `Some((rail_s, target_pos))` when the point lies on the stadium edge apron; `None` inside the pitch.
pub fn project_player_coach_rail(arena_pt: Vec2) -> Option<(f32, Vec2)> {
    let on_edge = (arena_pt.x.abs() >= ARENA_HALF_W - 55.0
        || arena_pt.y.abs() >= ARENA_HALF_H - 55.0)
        && arena_pt.x.abs() <= 980.0
        && arena_pt.y.abs() <= 580.0;
    if !on_edge {
        return None;
    }

    if arena_pt.y < COACH_RAIL_BOT_Y {
        if arena_pt.x <= -745.0 {
            return Some((0.0, Vec2::new(-COACH_RAIL_X, COACH_RAIL_BOT_Y)));
        }
        if arena_pt.x >= 745.0 {
            return Some((
                COACH_RAIL_TOTAL_LEN,
                Vec2::new(COACH_RAIL_X, COACH_RAIL_BOT_Y),
            ));
        }
        let px = arena_pt.x.clamp(-880.0, 880.0);
        let s = COACH_RAIL_SIDE_LEN + (px + COACH_RAIL_X);
        return Some((s, Vec2::new(px, COACH_RAIL_TOP_Y)));
    }

    let left_y = arena_pt.y.clamp(COACH_RAIL_BOT_Y, COACH_RAIL_TOP_Y);
    let left_pt = Vec2::new(-COACH_RAIL_X, left_y);
    let left_s = left_y - COACH_RAIL_BOT_Y;

    let top_x = arena_pt.x.clamp(-COACH_RAIL_X, COACH_RAIL_X);
    let top_pt = Vec2::new(top_x, COACH_RAIL_TOP_Y);
    let top_s = COACH_RAIL_SIDE_LEN + (top_x + COACH_RAIL_X);

    let right_y = arena_pt.y.clamp(COACH_RAIL_BOT_Y, COACH_RAIL_TOP_Y);
    let right_pt = Vec2::new(COACH_RAIL_X, right_y);
    let right_s = COACH_RAIL_SIDE_LEN + COACH_RAIL_TOP_LEN + (COACH_RAIL_TOP_Y - right_y);

    let candidates = [(left_s, left_pt), (top_s, top_pt), (right_s, right_pt)];
    candidates
        .into_iter()
        .min_by(|a, b| {
            a.1.distance_squared(arena_pt)
                .partial_cmp(&b.1.distance_squared(arena_pt))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
}

/// Four safe arena corners clear of the KO walls and goal mouths, used during Breakdown.
pub const SAFE_CORNERS: [Vec2; 4] = [
    Vec2::new(-ARENA_HALF_W + 95.0, ARENA_HALF_H - 85.0),
    Vec2::new(-ARENA_HALF_W + 95.0, -ARENA_HALF_H + 85.0),
    Vec2::new(ARENA_HALF_W - 95.0, ARENA_HALF_H - 85.0),
    Vec2::new(ARENA_HALF_W - 95.0, -ARENA_HALF_H + 85.0),
];

/// Returns the closest `SAFE_CORNERS` position to `pos`.
pub fn nearest_safe_corner(pos: Vec2) -> Vec2 {
    SAFE_CORNERS
        .into_iter()
        .min_by(|a, b| {
            a.distance_squared(pos)
                .partial_cmp(&b.distance_squared(pos))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or(SAFE_CORNERS[0])
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CoreState {
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub last_touched_by: Option<(TeamSide, RoleSlot)>,
    pub previous_ally_touch: Option<(TeamSide, RoleSlot)>,
    #[serde(default)]
    pub team_last_touch: [Option<(RoleSlot, f32)>; 2],
    #[serde(default)]
    pub team_assist_touch: [Option<(RoleSlot, f32)>; 2],
    /// Low-drag high-velocity spin timer applied by Mobility Core moves.
    pub spin_boost_timer: f32,
    /// Ignited Core timer: splashes AoE Burn on enemy interception or enemy Goal Barrier impact.
    pub flame_charge_timer: f32,
    /// Shatters a Goal Barrier and ricochets toward remaining barriers / open goal at 95% speed.
    pub overcharge_pierce: bool,
    /// Lateral curve spin magnitude (positive = curve left/top relative to travel).
    pub curve_spin: f32,
    /// Hyper-acceleration timer boosting Core speed every sub-step.
    pub accel_timer: f32,
    /// Team and unit direction vector of the most recent active Core strike/ability hit.
    #[serde(default)]
    pub last_strike_by: Option<(TeamSide, Vec2)>,
    /// Remaining Reign Archer `Marked` duration on the Core per team (`[Player, Opponent]`).
    #[serde(default)]
    pub marked_by_team: [f32; 2],
}

impl Default for CoreState {
    fn default() -> Self {
        Self {
            pos: Vec2::ZERO,
            vel: Vec2::ZERO,
            radius: CORE_RADIUS,
            last_touched_by: None,
            previous_ally_touch: None,
            team_last_touch: [None, None],
            team_assist_touch: [None, None],
            spin_boost_timer: 0.0,
            flame_charge_timer: 0.0,
            overcharge_pierce: false,
            curve_spin: 0.0,
            accel_timer: 0.0,
            last_strike_by: None,
            marked_by_team: [0.0, 0.0],
        }
    }
}

impl CoreState {
    pub fn team_idx(team: TeamSide) -> usize {
        match team {
            TeamSide::Player => 0,
            TeamSide::Opponent => 1,
        }
    }

    pub fn mark_for_team(&mut self, team: TeamSide, duration: f32) {
        if duration <= 0.0 {
            return;
        }
        let idx = Self::team_idx(team);
        self.marked_by_team[idx] = self.marked_by_team[idx].max(duration);
    }

    pub fn is_marked_for(&self, team: TeamSide) -> bool {
        self.marked_by_team[Self::team_idx(team)] > 0.0
    }

    pub fn record_touch(&mut self, team: TeamSide, role: RoleSlot, cleared_possession: bool) {
        let t_idx = if team == TeamSide::Player { 0 } else { 1 };
        let opp_idx = 1 - t_idx;
        if let Some((prev_role, prev_age)) = self.team_last_touch[t_idx] {
            if prev_role != role && prev_age <= 9.5 {
                self.team_assist_touch[t_idx] = Some((prev_role, prev_age));
                self.previous_ally_touch = Some((team, prev_role));
            }
        }
        self.team_last_touch[t_idx] = Some((role, 0.0));
        self.last_touched_by = Some((team, role));

        if cleared_possession {
            self.team_assist_touch[opp_idx] = None;
            if self.previous_ally_touch.is_some_and(|(pt, _)| pt != team) {
                self.previous_ally_touch = None;
            }
        }
    }

    pub fn tick_touch_timers(&mut self, dt: f32) {
        for slot in &mut self.team_last_touch {
            if let Some((_, ref mut age)) = slot {
                *age += dt;
                if *age > 11.0 {
                    *slot = None;
                }
            }
        }
        for slot in &mut self.team_assist_touch {
            if let Some((_, ref mut age)) = slot {
                *age += dt;
                if *age > 11.0 {
                    *slot = None;
                }
            }
        }
        for m in &mut self.marked_by_team {
            *m = (*m - dt).max(0.0);
        }
    }
}

/// Pickup Tofu Dish deployed by Dubu Master Chef builds to buff & heal allies.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TofuDish {
    pub id: u32,
    pub team: TeamSide,
    pub pos: Vec2,
    pub radius: f32,
    pub remaining: f32,
    pub heal_stagger: f32,
    pub restore_stamina: f32,
    pub grant_wildfire: bool,
    pub grant_supercharge: bool,
    #[serde(default)]
    pub soondubu_kind: Option<crate::cards::SoondubuKind>,
    #[serde(default)]
    pub start_pos: Vec2,
    #[serde(default)]
    pub flight_elapsed: f32,
    #[serde(default)]
    pub flight_duration: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GoalBarrier {
    pub id: u32,
    pub team: TeamSide,
    pub pos: Vec2,
    pub radius: f32,
    pub alive: bool,
    pub hit_cooldown: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PowerOrb {
    pub id: u32,
    pub pos: Vec2,
    pub radius: f32,
    pub active: bool,
    pub respawn_timer: f32,
    pub respawn_duration: f32,
}

/// Identifies a Marked target for Reign Archer homing projectiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MarkedTargetId {
    EnemyStriker(RoleSlot),
    Core,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Projectile {
    pub id: u32,
    pub card_id: CardId,
    pub owner_team: TeamSide,
    pub owner_slot: RoleSlot,
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub remaining: f32,
    pub damage: f32,
    pub knockback: f32,
    pub core_speed: f32,
    pub pierce_players: bool,
    pub slow_on_hit: bool,
    pub spin_overcharge: bool,
    pub refund_stam_on_core: f32,
    pub homing_strength: f32,
    pub ally_shield_on_pass: f32,
    pub chill_stacks: f32,
    pub apply_shrunk_hex: bool,
    pub burn_stacks: f32,
    pub curve_spin: f32,
    #[serde(default)]
    pub explode_radius: f32,
    #[serde(default)]
    pub combust_on_hit: bool,
    #[serde(default)]
    pub empowered_snipe: bool,
    #[serde(default)]
    pub apply_mark_duration: f32,
    #[serde(default)]
    pub seeks_marked: bool,
    #[serde(default)]
    pub assigned_mark_target: Option<MarkedTargetId>,
    #[serde(default)]
    pub stun_duration: f32,
    #[serde(default)]
    pub stop_core_dead: bool,
    #[serde(default)]
    pub pierce_core: bool,
    #[serde(default)]
    pub hit_core: bool,
    #[serde(default)]
    pub curse_on_hit: u32,
    #[serde(default)]
    pub ally_empower_on_pass: u32,
    #[serde(default)]
    pub direct_seek_slot: Option<RoleSlot>,
    #[serde(default)]
    pub split_wall_ids: Vec<u32>,
    pub hit_enemies: Vec<RoleSlot>,
    pub buffed_allies: Vec<RoleSlot>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Creation {
    pub id: u32,
    pub owner_team: TeamSide,
    pub owner_slot: RoleSlot,
    pub pos: Vec2,
    pub radius: f32,
    pub remaining: f32,
    #[serde(default)]
    pub is_tofu_block: bool,
    #[serde(default)]
    pub is_rock_tofu: bool,
    #[serde(default)]
    pub edible_heal: f32,
    #[serde(default)]
    pub age: f32,
}

/// Visual style of a short-lived telegraph/slash/beam effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BeamStyle {
    Laser,
    BlinkTrace,
    MeleeSlash,
    ShockRing,
    CoreStrikeArc,
}

/// Short-lived visual telegraph/beam line for rendering instant abilities.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BeamFlash {
    pub from: Vec2,
    pub to: Vec2,
    pub width: f32,
    pub team: TeamSide,
    pub style: BeamStyle,
    #[serde(default)]
    pub card_id: Option<CardId>,
    pub remaining: f32,
    pub max_duration: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QueuedCard {
    pub card_uid: u64,
    pub card_id: CardId,
    pub owner: CardOwner,
    pub target: MoveTarget,
    pub stamina_cost: f32,
    /// True if playing this card immediately drew cards in Planning (cannot be undone).
    pub locked_draw: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArmedCard {
    pub card_id: CardId,
    pub target: MoveTarget,
}

/// Persistent ring of fire created by Juliette's Fire Prison; enemies crossing its perimeter gain Burn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FireRingZone {
    pub id: u32,
    pub owner_team: TeamSide,
    pub owner_slot: RoleSlot,
    pub center: Vec2,
    pub radius: f32,
    pub thickness: f32,
    pub remaining: f32,
    pub max_duration: f32,
    pub burn_on_cross: f32,
    pub hit_cooldowns: Vec<(TeamSide, RoleSlot, f32)>,
}

/// Queued follow-up shot in a sequential burst volley (e.g. Kai's 3-fireball Fire Barrage).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingBurstShot {
    pub delay: f32,
    pub card_id: CardId,
    pub target: MoveTarget,
    pub base_dir: Vec2,
    pub angle_offset: f32,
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
    pub apply_shrunk_hex: bool,
    pub homing_strength: f32,
    pub ally_shield_on_pass: f32,
    pub curve_spin: f32,
    pub explode_radius: f32,
    pub combust_on_hit: bool,
    #[serde(default)]
    pub lateral_offset: f32,
    #[serde(default)]
    pub ignore_airborne_cancel: bool,
    #[serde(default)]
    pub seeks_marked: bool,
    #[serde(default)]
    pub assigned_mark_target: Option<MarkedTargetId>,
    #[serde(default)]
    pub stun_duration: f32,
    #[serde(default)]
    pub stop_core_dead: bool,
    #[serde(default)]
    pub curse_on_hit: u32,
    #[serde(default)]
    pub ally_empower_on_pass: u32,
    #[serde(default)]
    pub direct_seek_slot: Option<RoleSlot>,
}

/// Persistent flame barrier line created by Kai's Fire Wall; splits friendly projectiles into 3 (0°, ±30°).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FireWallLine {
    pub id: u32,
    pub owner_team: TeamSide,
    pub owner_slot: RoleSlot,
    pub center: Vec2,
    pub normal: Vec2,
    pub p0: Vec2,
    pub p1: Vec2,
    pub thickness: f32,
    pub remaining: f32,
    pub max_duration: f32,
}

/// Persistent ground fire patch left along Kai's Blazing Pace sprint path.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FireTrailPatch {
    pub id: u32,
    pub owner_team: TeamSide,
    pub owner_slot: RoleSlot,
    pub pos: Vec2,
    pub radius: f32,
    pub remaining: f32,
    pub max_duration: f32,
    pub burn_stacks: f32,
}

/// Delayed ground zone deployed by Kai's Ignition Zone; charges over fuse_duration then erupts to apply Burn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IgnitionZone {
    pub id: u32,
    pub owner_team: TeamSide,
    pub owner_slot: RoleSlot,
    pub center: Vec2,
    pub cast_dir: Vec2,
    pub radius: f32,
    pub fuse_remaining: f32,
    pub fuse_duration: f32,
    pub linger_remaining: f32,
    pub linger_duration: f32,
    pub ignited: bool,
    pub damage: f32,
    pub knockback: f32,
    pub core_speed: f32,
    pub burn_stacks: f32,
    pub hit_enemies: Vec<RoleSlot>,
}

/// Persistent crystal prism placed by Estelle (Sniper) that bends Charged Shots and doubles their range.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReflectionPrism {
    pub id: u32,
    pub owner_team: TeamSide,
    pub owner_slot: RoleSlot,
    pub pos: Vec2,
    pub facet_normal: Vec2,
    pub out_dir: Vec2,
    pub radius: f32,
    pub remaining: f32,
    pub max_duration: f32,
}

/// Stealth floor mine placed by Estelle (Sniper) that fades from enemy view and knocks back intruders.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StealthMine {
    pub id: u32,
    pub owner_team: TeamSide,
    pub owner_slot: RoleSlot,
    pub pos: Vec2,
    pub trigger_radius: f32,
    pub blast_radius: f32,
    pub damage: f32,
    pub knockback: f32,
    pub core_speed: f32,
    pub elapsed: f32,
    pub stealth_fade_secs: f32,
    pub remaining: f32,
}

/// Queued follow-up melee swing for multi-whack abilities like Dubu's Tofu Smash.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingMeleeSwing {
    pub delay: f32,
    pub card_id: CardId,
    pub dir: Vec2,
    pub range: f32,
    pub half_width: f32,
    pub damage: f32,
    pub knockback: f32,
    pub core_speed: f32,
    #[serde(default)]
    pub is_radial: bool,
    #[serde(default)]
    pub step_forward: f32,
    #[serde(default)]
    pub beam_style: Option<BeamStyle>,
    #[serde(default)]
    pub tempo_on_hit: u32,
    #[serde(default)]
    pub shared_flurry_punch_tempo: bool,
    #[serde(default)]
    pub lateral_offset: f32,
    #[serde(default)]
    pub strike_mod: crate::cards::StrikeMod,
}

/// Brief post-warp aim hold before Estelle fires Warp Shot's Charged Shot upon landing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingLandingShot {
    pub remaining_aim: f32,
    pub total_aim: f32,
    pub target: MoveTarget,
    pub aim_dir: Vec2,
    pub range: f32,
    pub half_width: f32,
    pub damage: f32,
    pub knockback: f32,
    pub core_speed: f32,
    pub take_aim_charge: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DashMotion {
    pub card_id: CardId,
    #[serde(default)]
    pub card_uid: Option<u64>,
    pub dir: Vec2,
    pub speed: f32,
    pub remaining_distance: f32,
    #[serde(default)]
    pub total_distance: f32,
    #[serde(default)]
    pub lateral_weave: f32,
    #[serde(default)]
    pub vault_height: f32,
    pub hits: u32,
    pub damage: f32,
    pub knockback: f32,
    pub core_speed: f32,
    pub burn_on_hit: f32,
    pub ignite_core: bool,
    pub spin_core: bool,
    pub combo_payoff_min: u32,
    #[serde(default)]
    pub phase_through: bool,
    #[serde(default)]
    pub stop_on_first_hit: bool,
    #[serde(default)]
    pub stop_core_dead: bool,
    #[serde(default)]
    pub grapple_stun_secs: f32,
    #[serde(default)]
    pub pinball_bounces_remaining: u8,
    #[serde(default)]
    pub pinball_time_remaining: f32,
    #[serde(default)]
    pub pinball_cooldowns: Vec<(Option<RoleSlot>, f32)>,
    #[serde(default)]
    pub tempo_gain_on_hit: u32,
    #[serde(default)]
    pub tempo_self_draw_req: u32,
    #[serde(default)]
    pub swap_stance_after: bool,
    #[serde(default)]
    pub granted_tempo: bool,
    #[serde(default)]
    pub drag_targets: bool,
    #[serde(default)]
    pub dragged_enemies: Vec<(RoleSlot, f32)>,
    #[serde(default)]
    pub dragging_core: bool,
    pub hit_enemies: Vec<RoleSlot>,
    pub hit_core: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LeapMotion {
    pub card_id: CardId,
    #[serde(default)]
    pub card_uid: Option<u64>,
    pub start_pos: Vec2,
    pub end_pos: Vec2,
    pub elapsed: f32,
    pub duration: f32,
    pub apex_height: f32,
    pub radius: f32,
    pub damage: f32,
    pub knockback: f32,
    pub core_speed: f32,
    pub spawn_creation: bool,
    pub burn_aoe: f32,
    pub ignite_core: bool,
    pub slam_on_land: bool,
    #[serde(default)]
    pub swap_stance_on_land: bool,
    #[serde(default)]
    pub track_target: Option<MoveTarget>,
    #[serde(default)]
    pub tempo_per_hit: u32,
    #[serde(default)]
    pub tempo_self_draw_req: u32,
    #[serde(default)]
    pub stun_secs: f32,
}

/// Active entity representing one Striker on the arena.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StrikerEntity {
    pub id: StrikerId,
    pub name: String,
    pub team: TeamSide,
    pub role: RoleSlot,
    pub color_rgb: [u8; 3],
    pub base_stats: BaseStats,
    pub traits: Vec<TraitId>,
    pub awakenings: Vec<AwakeningId>,
    pub modifiers: Vec<StatModifier>,
    pub statuses: Vec<StatusEffect>,
    pub pos: Vec2,
    #[serde(default)]
    pub prev_pos: Vec2,
    pub vel: Vec2,
    pub knockback_vel: Vec2,
    pub facing: Vec2,
    pub stagger: f32,
    /// Numeric Stagger Guard/Block absorbing incoming damage first & halving knockback.
    pub guard: f32,
    pub stamina: f32,
    pub energy: f32,
    pub xp_in_match: u32,
    pub strike_cooldown: f32,
    pub time_since_damaged: f32,
    pub ko_timer: f32,
    /// Consecutive hits landed on opponents (or dodged) within `combo_timer`.
    pub combo_hits: u32,
    pub combo_timer: f32,
    /// Slayer KO snowball stacks (lost if this Striker gets KO'd).
    pub slayer_stacks: u32,
    /// Total cards cast this match (for KaleidoscopeSwarm).
    pub cards_cast_count: u32,
    /// Brief delay between back-to-back armed card triggers on the same Striker.
    pub card_chain_cooldown: f32,
    /// Brief throttle preventing duplicate physical block-save events in back-to-back sub-steps.
    pub body_block_cooldown: f32,
    /// Hit-stun timer from taking an opponent hit: delays queued moves until footing recovers.
    pub hitstun_timer: f32,
    /// Internal cooldown before reactive Stamina Evade can trigger again.
    pub evade_cooldown: f32,
    /// Between-points Focus Order directing this Striker's real-time deck choices & positioning.
    pub focus_order: FocusOrder,
    /// Personal Striker card deck drawn & played autonomously in real time.
    pub personal_deck: DeckState,
    /// Delay before this Striker can pick/cast their next personal deck card.
    pub ai_cast_cooldown: f32,
    /// Rest pause (1.8s) after casting a move before continuous resting stamina regen resumes.
    pub stamina_rest_timer: f32,
    /// Accumulates while no hand card can be cast so a stale hand cycles smoothly.
    pub hand_stall_timer: f32,
    /// Seconds spent steering into position for the head `armed_cards` move.
    pub armed_elapsed: f32,
    /// Slay-the-Spire style cadence timer driving periodic/hand-empty draws.
    #[serde(default)]
    pub deck_draw_timer: f32,
    /// UID of the most recently played personal card (excluded from Tempo self-copy Tutor draw).
    #[serde(default)]
    pub last_played_card_uid: Option<u64>,
    /// Attacker that planted `StatusKind::Resonance` for AoE explosion damage/KO credit.
    #[serde(default)]
    pub resonance_source: Option<(TeamSide, RoleSlot)>,
    pub active_dash: Option<DashMotion>,
    #[serde(default)]
    pub active_leap: Option<LeapMotion>,
    #[serde(default)]
    pub last_cast_card: Option<CardId>,
    #[serde(default)]
    pub last_cast_dir: Vec2,
    #[serde(default)]
    pub windup_card: Option<(CardId, MoveTarget)>,
    #[serde(default)]
    pub windup_timer: f32,
    #[serde(default)]
    pub windup_duration: f32,
    #[serde(default)]
    pub windup_aim_pos: Vec2,
    #[serde(default)]
    pub last_hit_dir: Vec2,
    pub armed_cards: Vec<ArmedCard>,
    pub played_card_this_turn: bool,
    pub last_hit_by: Option<(TeamSide, RoleSlot)>,
    #[serde(default)]
    pub last_hit_age: f32,
    #[serde(default)]
    pub prev_hit_by: Option<(TeamSide, RoleSlot, f32)>,
    #[serde(default)]
    pub pending_burst_shots: Vec<PendingBurstShot>,
    #[serde(default)]
    pub blazing_trail_remaining: f32,
    #[serde(default)]
    pub blazing_trail_radius: f32,
    #[serde(default)]
    pub blazing_trail_seg_life: f32,
    #[serde(default)]
    pub blazing_trail_burn: f32,
    #[serde(default)]
    pub last_trail_pos: Vec2,
    #[serde(default)]
    pub fire_trail_burn_cd: f32,
    #[serde(default)]
    pub queued_take_aim_charge: f32,
    #[serde(default)]
    pub windup_take_aim_charge: f32,
    #[serde(default)]
    pub breakdown_corner: Vec2,
    #[serde(default)]
    pub frozen_break_hp: f32,
    #[serde(default)]
    pub pending_landing_shot: Option<PendingLandingShot>,
    #[serde(default)]
    pub pending_melee_swings: Vec<PendingMeleeSwing>,
    /// Independent 10s timers for each `StatusKind::Fed` stack currently active on this Striker.
    #[serde(default)]
    pub fed_timers: Vec<f32>,
    #[serde(default)]
    pub flurry_punch_tempo_paid: bool,
    #[serde(default)]
    pub giant_growth_timer: f32,
    #[serde(default)]
    pub headhunter_buff_timer: f32,
    #[serde(default)]
    pub headhunter_buff_stacks: f32,
    #[serde(default)]
    pub cursed_stat_mask: u8,
    #[serde(default)]
    pub swarm_stacks: u32,
    #[serde(default)]
    pub swarm_flight_timer: f32,
    #[serde(default)]
    pub last_cast_upgraded: bool,
    #[serde(default)]
    pub queued_card_upgraded: bool,
    #[serde(default)]
    pub windup_card_upgraded: bool,
    #[serde(default)]
    pub snap_audible_cd: f32,
    pub contribution: MatchContribution,
}

impl StrikerEntity {
    pub fn from_template(id: StrikerId, team: TeamSide, role: RoleSlot, pos: Vec2) -> Self {
        let tpl = striker_template(id);
        let derived = tpl.base_stats.derive(&[], &[], &[]);
        let mut init_seed =
            0x517C_C1B7_2722_0A95_u64 ^ ((role.index() as u64 + 1) * 97) ^ ((team == TeamSide::Opponent) as u64 * 503);
        let personal_deck = build_striker_personal_deck(id, role, None, &mut init_seed);
        let mut entity = Self {
            id,
            name: tpl.name.to_string(),
            team,
            role,
            color_rgb: tpl.color_rgb,
            base_stats: tpl.base_stats,
            traits: Vec::new(),
            awakenings: Vec::new(),
            modifiers: Vec::new(),
            statuses: Vec::new(),
            pos,
            prev_pos: pos,
            vel: Vec2::ZERO,
            knockback_vel: Vec2::ZERO,
            facing: Vec2::new(team.forward_x(), 0.0),
            stagger: derived.max_stagger,
            guard: 0.0,
            stamina: derived.max_stamina,
            energy: 20.0,
            xp_in_match: 0,
            strike_cooldown: 0.0,
            time_since_damaged: 10.0,
            ko_timer: 0.0,
            combo_hits: 0,
            combo_timer: 0.0,
            slayer_stacks: 0,
            cards_cast_count: 0,
            card_chain_cooldown: 0.0,
            body_block_cooldown: 0.0,
            hitstun_timer: 0.0,
            evade_cooldown: 0.0,
            focus_order: FocusOrder::default_for_role(role),
            personal_deck,
            ai_cast_cooldown: 0.35 + role.index() as f32 * 0.22,
            stamina_rest_timer: 0.0,
            hand_stall_timer: 0.0,
            armed_elapsed: 0.0,
            deck_draw_timer: derived.card_draw_interval,
            last_played_card_uid: None,
            resonance_source: None,
            active_dash: None,
            active_leap: None,
            last_cast_card: None,
            last_cast_dir: Vec2::new(team.forward_x(), 0.0),
            windup_card: None,
            windup_timer: 0.0,
            windup_duration: 0.0,
            windup_aim_pos: Vec2::ZERO,
            last_hit_dir: Vec2::ZERO,
            armed_cards: Vec::new(),
            played_card_this_turn: false,
            last_hit_by: None,
            last_hit_age: 0.0,
            prev_hit_by: None,
            pending_burst_shots: Vec::new(),
            blazing_trail_remaining: 0.0,
            blazing_trail_radius: 0.0,
            blazing_trail_seg_life: 0.0,
            blazing_trail_burn: 0.0,
            last_trail_pos: pos,
            fire_trail_burn_cd: 0.0,
            queued_take_aim_charge: 0.0,
            windup_take_aim_charge: 0.0,
            breakdown_corner: nearest_safe_corner(pos),
            frozen_break_hp: 0.0,
            pending_landing_shot: None,
            pending_melee_swings: Vec::new(),
            fed_timers: Vec::new(),
            flurry_punch_tempo_paid: false,
            giant_growth_timer: 0.0,
            headhunter_buff_timer: 0.0,
            headhunter_buff_stacks: 0.0,
            cursed_stat_mask: 0,
            swarm_stacks: 0,
            swarm_flight_timer: 0.0,
            last_cast_upgraded: false,
            queued_card_upgraded: false,
            windup_card_upgraded: false,
            snap_audible_cd: 0.0,
            contribution: MatchContribution::default(),
        };
        if entity.has_weight_shift_kit() {
            entity.ensure_weight_stance();
        }
        entity
    }

    pub fn has_awakening(&self, id: AwakeningId) -> bool {
        self.awakenings.contains(&id)
    }

    pub fn is_ko(&self) -> bool {
        self.ko_timer > 0.0
    }

    pub fn is_untargetable(&self) -> bool {
        self.has_status(StatusKind::Untargetable)
    }

    /// Effective reactive Evade stamina cost (halved while holding Soupy Soondubu's buff).
    pub fn effective_evade_cost(&self, base_cost: f32) -> f32 {
        if self.has_status(StatusKind::SoupyBroth) {
            base_cost * 0.5
        } else {
            base_cost
        }
    }

    /// Current stack count of `StatusKind::Fed`.
    pub fn fed_stacks(&self) -> u32 {
        let timer_cnt = self.fed_timers.len();
        let status_cnt = self.status_stacks(StatusKind::Fed).round().max(0.0) as usize;
        timer_cnt.max(status_cnt) as u32
    }

    /// Returns true if this Striker can eat another food item (Dubu has no feed limit; others cap at 3 Fed stacks).
    pub fn can_eat_food(&self) -> bool {
        !self.is_ko() && (self.id == StrikerId::Dubu || self.fed_stacks() < 3)
    }

    /// Consumes one food item, adding a 10-second `Fed` stack and syncing `StatusKind::Fed`.
    pub fn eat_one_food(&mut self) {
        self.fed_timers.push(10.0);
        let stacks = self.fed_timers.len() as f32;
        if let Some(existing) = self.statuses.iter_mut().find(|s| s.kind == StatusKind::Fed) {
            existing.potency = stacks;
            existing.remaining = 10.0;
        } else {
            self.statuses.push(StatusEffect {
                kind: StatusKind::Fed,
                remaining: 10.0,
                potency: stacks,
            });
        }
    }

    pub fn take_active_take_aim_charge(&mut self) -> f32 {
        let ch = if self.windup_take_aim_charge > 0.0 {
            self.windup_take_aim_charge
        } else if self.queued_take_aim_charge > 0.0 {
            self.queued_take_aim_charge
        } else {
            self.status_stacks(StatusKind::TakeAim)
        };
        self.windup_take_aim_charge = 0.0;
        self.queued_take_aim_charge = 0.0;
        ch.clamp(0.0, 100.0)
    }

    pub fn has_status(&self, kind: StatusKind) -> bool {
        self.statuses.iter().any(|s| s.kind == kind && s.remaining > 0.0)
    }

    /// Instantaneous visual/clearance height above the turf during an aerial Leap, Vault, or Swarm Flight.
    pub fn airborne_height(&self) -> f32 {
        if self.swarm_flight_timer > 0.0 {
            return 58.0;
        }
        if let Some(ref leap) = self.active_leap {
            let t = (leap.elapsed / leap.duration.max(0.05)).clamp(0.0, 1.0);
            return 4.0 * t * (1.0 - t) * leap.apex_height;
        }
        if let Some(ref dash) = self.active_dash {
            if dash.vault_height > 0.0 && dash.total_distance > 1.0 {
                let t = (1.0 - (dash.remaining_distance / dash.total_distance)).clamp(0.0, 1.0);
                return 4.0 * t * (1.0 - t) * dash.vault_height;
            }
        }
        0.0
    }

    pub fn status_stacks(&self, kind: StatusKind) -> f32 {
        self.statuses
            .iter()
            .filter(|s| s.kind == kind && s.remaining > 0.0)
            .map(|s| s.potency)
            .fold(0.0_f32, f32::max)
    }

    pub fn curse_blocks_buffs(&self) -> bool {
        self.has_status(StatusKind::Curse) && self.cursed_stat_mask.count_ones() >= 5
    }

    pub fn add_status(&mut self, kind: StatusKind, duration: f32, potency: f32) {
        if kind.is_negative_status() && self.has_status(StatusKind::StatusImmune) {
            return;
        }
        if kind.is_buff_status() && self.curse_blocks_buffs() {
            return;
        }
        if kind == StatusKind::PerformancePressure {
            let _ = self.add_performance_pressure(potency, duration);
            return;
        }
        if kind == StatusKind::Frozen {
            self.frozen_break_hp = 360.0;
        }
        if let Some(existing) = self.statuses.iter_mut().find(|s| s.kind == kind) {
            existing.remaining = existing.remaining.max(duration);
            existing.potency = existing.potency.max(potency);
        } else {
            self.statuses.push(StatusEffect {
                kind,
                remaining: duration,
                potency,
            });
        }
    }

    /// Adds stacks of Performance Pressure (+14% all stats per stack up to 3).
    /// At 3 stacks without `KingsPlan`, triggers `Breakdown`, clears queued moves, and assigns the nearest safe corner.
    /// Returns `true` if a Breakdown was triggered.
    pub fn add_performance_pressure(&mut self, stacks: f32, duration: f32) -> bool {
        if stacks <= 0.0
            || self.is_ko()
            || self.has_status(StatusKind::Breakdown)
            || self.has_status(StatusKind::StatusImmune)
            || self.curse_blocks_buffs()
        {
            return false;
        }
        let old_max = self.derived().max_stagger.max(1.0);
        let stag_ratio = (self.stagger / old_max).clamp(0.0, 1.0);
        let new_stacks = if let Some(existing) = self
            .statuses
            .iter_mut()
            .find(|s| s.kind == StatusKind::PerformancePressure)
        {
            existing.potency = (existing.potency + stacks).min(3.0);
            existing.remaining = existing.remaining.max(duration);
            existing.potency
        } else {
            let init = stacks.min(3.0);
            self.statuses.push(StatusEffect {
                kind: StatusKind::PerformancePressure,
                remaining: duration,
                potency: init,
            });
            init
        };
        if new_stacks >= 3.0 {
            if self.has_status(StatusKind::KingsPlan) {
                let new_max = self.derived().max_stagger;
                self.stagger = (new_max * stag_ratio).max(self.stagger);
                return false;
            }
            self.statuses
                .retain(|s| s.kind != StatusKind::PerformancePressure);
            self.interrupt_armed_moves();
            self.breakdown_corner = nearest_safe_corner(self.pos);
            self.statuses.push(StatusEffect {
                kind: StatusKind::Breakdown,
                remaining: 2.5,
                potency: 1.0,
            });
            let after_d = self.derived();
            self.stagger = self.stagger.min(after_d.max_stagger);
            self.stamina = self.stamina.min(after_d.max_stamina);
            return true;
        }
        let new_max = self.derived().max_stagger;
        self.stagger = (new_max * stag_ratio).max(self.stagger);
        false
    }

    pub fn add_burn(&mut self, stacks: f32, duration: f32) {
        if stacks <= 0.0 || self.has_status(StatusKind::StatusImmune) {
            return;
        }
        let max_stacks = crate::data_db::physics_config().burn_max_stacks;
        if let Some(existing) = self.statuses.iter_mut().find(|s| s.kind == StatusKind::Burn) {
            existing.potency = (existing.potency + stacks).min(max_stacks);
            existing.remaining = existing.remaining.max(duration);
        } else {
            self.statuses.push(StatusEffect {
                kind: StatusKind::Burn,
                remaining: duration,
                potency: stacks.min(max_stacks),
            });
        }
    }

    pub fn add_dodge_charges(&mut self, charges: u32, duration: f32) {
        if charges == 0 || self.curse_blocks_buffs() {
            return;
        }
        if let Some(existing) = self
            .statuses
            .iter_mut()
            .find(|s| s.kind == StatusKind::DodgeCharges)
        {
            existing.potency = (existing.potency + charges as f32).min(4.0);
            existing.remaining = existing.remaining.max(duration);
        } else {
            self.statuses.push(StatusEffect {
                kind: StatusKind::DodgeCharges,
                remaining: duration,
                potency: (charges as f32).min(4.0),
            });
        }
    }

    /// Adds Chill stacks (-10% move speed per stack); converts into 5s `Frozen` once `threshold` (5 normal, 4 with AbsoluteZero) is reached.
    pub fn add_chill(&mut self, stacks: f32, duration: f32, freeze_threshold: f32) -> bool {
        if stacks <= 0.0
            || self.has_status(StatusKind::Unstoppable)
            || self.has_status(StatusKind::Frozen)
            || self.has_status(StatusKind::StatusImmune)
        {
            return false;
        }
        let max_chill = freeze_threshold.max(5.0);
        let new_stacks = if let Some(existing) = self
            .statuses
            .iter_mut()
            .find(|s| s.kind == StatusKind::Chill)
        {
            existing.potency = (existing.potency + stacks).min(max_chill);
            existing.remaining = existing.remaining.max(duration);
            existing.potency
        } else {
            let init = stacks.min(max_chill);
            self.statuses.push(StatusEffect {
                kind: StatusKind::Chill,
                remaining: duration,
                potency: init,
            });
            init
        };
        if new_stacks >= freeze_threshold {
            self.statuses.retain(|s| s.kind != StatusKind::Chill);
            self.add_status(StatusKind::Frozen, 5.0, 1.0);
            return true;
        }
        false
    }

    pub fn add_roll_momentum(&mut self, stacks: f32, duration: f32) {
        if stacks <= 0.0 || self.curse_blocks_buffs() {
            return;
        }
        if let Some(existing) = self
            .statuses
            .iter_mut()
            .find(|s| s.kind == StatusKind::RollMomentum)
        {
            existing.potency = (existing.potency + stacks).min(5.0);
            existing.remaining = existing.remaining.max(duration);
        } else {
            self.statuses.push(StatusEffect {
                kind: StatusKind::RollMomentum,
                remaining: duration,
                potency: stacks.min(5.0),
            });
        }
    }

    pub fn add_guard(&mut self, amount: f32) {
        if amount <= 0.0 {
            return;
        }
        let cap = self.derived().max_stagger * 0.65;
        self.guard = (self.guard + amount).min(cap);
    }

    pub fn consume_one_dodge(&mut self) -> bool {
        if let Some(pos) = self
            .statuses
            .iter()
            .position(|s| s.kind == StatusKind::DodgeCharges && s.remaining > 0.0 && s.potency >= 0.5)
        {
            self.statuses[pos].potency -= 1.0;
            if self.statuses[pos].potency < 0.5 {
                self.statuses.remove(pos);
            }
            return true;
        }
        false
    }

    /// Adds `stacks` of Unbreakable (capped at 3). Each stack negates an incoming attack.
    pub fn add_unbreakable(&mut self, stacks: u32, duration: f32) -> u32 {
        if stacks == 0 || self.curse_blocks_buffs() {
            return self.status_stacks(StatusKind::Unbreakable).round() as u32;
        }
        if let Some(existing) = self
            .statuses
            .iter_mut()
            .find(|s| s.kind == StatusKind::Unbreakable)
        {
            existing.potency = (existing.potency + stacks as f32).min(3.0);
            existing.remaining = existing.remaining.max(duration);
            existing.potency.round() as u32
        } else {
            let init = (stacks as f32).min(3.0);
            self.statuses.push(StatusEffect {
                kind: StatusKind::Unbreakable,
                remaining: duration,
                potency: init,
            });
            init.round() as u32
        }
    }

    /// Consumes one Unbreakable stack to negate an incoming attack, returning true if consumed.
    pub fn consume_one_unbreakable(&mut self) -> bool {
        if let Some(pos) = self.statuses.iter().position(|s| {
            s.kind == StatusKind::Unbreakable && s.remaining > 0.0 && s.potency >= 0.5
        }) {
            self.statuses[pos].potency -= 1.0;
            if self.statuses[pos].potency < 0.5 {
                self.statuses.remove(pos);
            }
            return true;
        }
        false
    }

    /// Cleanses all negative status effects on this Striker and grants `StatusImmune`.
    pub fn activate_status_immunity_and_cleanse(&mut self, duration: f32) {
        if self.curse_blocks_buffs() {
            return;
        }
        self.cursed_stat_mask = 0;
        self.statuses.retain(|s| !s.kind.is_negative_status());
        self.frozen_break_hp = 0.0;
        self.hitstun_timer = 0.0;
        self.add_status(StatusKind::StatusImmune, duration, 1.0);
    }

    /// Clears all active positive buffs and temporary buff timers on this Striker (triggered at 5 Curse stacks).
    pub fn clear_all_buffs(&mut self) {
        self.statuses.retain(|s| !s.kind.is_buff_status());
        self.fed_timers.clear();
        self.giant_growth_timer = 0.0;
        self.headhunter_buff_timer = 0.0;
        self.headhunter_buff_stacks = 0.0;
        self.blazing_trail_remaining = 0.0;
        let d = self.derived();
        self.stagger = self.stagger.min(d.max_stagger);
        self.stamina = self.stamina.min(d.max_stamina);
    }

    /// Era Dark Magicks: adds Curse stacks (up to 5). Each stack randomly picks an uncursed stat (-10%),
    /// refreshes the entire set's duration, and at 5 stacks clears existing buffs and blocks new ones.
    pub fn add_curse(&mut self, stacks: u32, duration: f32, rng_state: &mut u64) -> u32 {
        if stacks == 0 || self.is_ko() || self.has_status(StatusKind::StatusImmune) {
            return self.cursed_stat_mask.count_ones().min(5);
        }
        if !self.has_status(StatusKind::Curse) {
            self.cursed_stat_mask = 0;
        }
        for _ in 0..stacks {
            let mut avail = [0_u8; 5];
            let mut n = 0_usize;
            for b in 0..5_u8 {
                if (self.cursed_stat_mask & (1 << b)) == 0 {
                    avail[n] = b;
                    n += 1;
                }
            }
            if n > 0 {
                *rng_state = rng_state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let pick = ((*rng_state >> 33) as usize) % n;
                self.cursed_stat_mask |= 1 << avail[pick];
            }
        }
        let total = self.cursed_stat_mask.count_ones().min(5);
        if let Some(existing) = self.statuses.iter_mut().find(|s| s.kind == StatusKind::Curse) {
            existing.potency = total as f32;
            existing.remaining = existing.remaining.max(duration);
        } else {
            self.statuses.push(StatusEffect {
                kind: StatusKind::Curse,
                remaining: duration,
                potency: total as f32,
            });
        }
        if total >= 5 {
            self.clear_all_buffs();
        }
        let d = self.derived();
        self.stagger = self.stagger.min(d.max_stagger);
        self.stamina = self.stamina.min(d.max_stamina);
        total
    }

    /// Era Treasured Ally: stacks 1..=3 (+size at 1, +speed at 2, full Stamina refresh at 3; >3 refreshes set).
    pub fn add_treasured_empower(&mut self, stacks: u32, duration: f32) -> u32 {
        if stacks == 0 || self.is_ko() || self.curse_blocks_buffs() {
            return self.status_stacks(StatusKind::TreasuredEmpower).round() as u32;
        }
        let prev = self.status_stacks(StatusKind::TreasuredEmpower).round() as u32;
        let next = (prev + stacks).min(3);
        if let Some(existing) = self
            .statuses
            .iter_mut()
            .find(|s| s.kind == StatusKind::TreasuredEmpower)
        {
            existing.potency = next as f32;
            existing.remaining = existing.remaining.max(duration);
        } else {
            self.statuses.push(StatusEffect {
                kind: StatusKind::TreasuredEmpower,
                remaining: duration,
                potency: next as f32,
            });
        }
        if prev < 3 && next >= 3 {
            self.stamina = self.derived().max_stamina;
        }
        next
    }

    /// Era Butterfly Master: adds persistent Swarm stacks (capped at 5; adding beyond 5 does nothing) until spent or KO/goal.
    pub fn add_swarm_stacks(&mut self, stacks: u32) -> u32 {
        if stacks == 0 || self.is_ko() {
            return self.swarm_stacks.min(5);
        }
        if self.swarm_stacks >= 5 {
            self.swarm_stacks = 5;
        } else {
            self.swarm_stacks = (self.swarm_stacks + stacks).min(5);
        }
        if let Some(existing) = self.statuses.iter_mut().find(|s| s.kind == StatusKind::Swarm) {
            existing.potency = self.swarm_stacks as f32;
            existing.remaining = 999.0;
        } else if self.swarm_stacks > 0 {
            self.statuses.push(StatusEffect {
                kind: StatusKind::Swarm,
                remaining: 999.0,
                potency: self.swarm_stacks as f32,
            });
        }
        self.swarm_stacks
    }

    /// Consumes all Swarm stacks and clears the Swarm status badge.
    pub fn take_swarm_stacks(&mut self) -> u32 {
        let taken = self.swarm_stacks;
        self.swarm_stacks = 0;
        self.statuses.retain(|s| s.kind != StatusKind::Swarm);
        taken
    }

    /// Adds `stacks` of Tempo (up to 8), refreshing decay timer, returning the new integer stack count.
    pub fn add_tempo(&mut self, stacks: u32) -> u32 {
        if stacks == 0 || self.curse_blocks_buffs() {
            return self.status_stacks(StatusKind::Tempo).round() as u32;
        }
        if let Some(existing) = self.statuses.iter_mut().find(|s| s.kind == StatusKind::Tempo) {
            existing.potency = (existing.potency + stacks as f32).min(8.0);
            existing.remaining = 6.2;
            existing.potency.round() as u32
        } else {
            let init = (stacks as f32).min(8.0);
            self.statuses.push(StatusEffect {
                kind: StatusKind::Tempo,
                remaining: 6.2,
                potency: init,
            });
            init.round() as u32
        }
    }

    /// Removes `stacks` from `StatusKind::Tempo`, removing the status when it drops to 0.
    pub fn remove_tempo(&mut self, stacks: u32) {
        if stacks == 0 {
            return;
        }
        if let Some(pos) = self.statuses.iter().position(|s| s.kind == StatusKind::Tempo) {
            self.statuses[pos].potency -= stacks as f32;
            if self.statuses[pos].potency < 0.5 {
                self.statuses.remove(pos);
            }
        }
    }

    /// Returns `true` if this Striker's deck includes any Judoist `WeightShift` move.
    pub fn has_weight_shift_kit(&self) -> bool {
        self.personal_deck
            .hand
            .iter()
            .chain(self.personal_deck.draw_pile.iter())
            .chain(self.personal_deck.discard_pile.iter())
            .any(|c| c.def().tags.contains(&MoveTag::WeightShift))
    }

    /// Initializes Weight Shift into `OffenseStance` if neither stance is currently active.
    pub fn ensure_weight_stance(&mut self) {
        if !self.has_status(StatusKind::OffenseStance) && !self.has_status(StatusKind::DefenseStance)
        {
            self.add_status(StatusKind::OffenseStance, 999.0, 1.0);
        }
    }

    /// Toggles between `OffenseStance` and `DefenseStance`, returning the newly entered stance.
    pub fn swap_weight_stance(&mut self) -> StatusKind {
        let was_offense = self.has_status(StatusKind::OffenseStance);
        self.statuses
            .retain(|s| !matches!(s.kind, StatusKind::OffenseStance | StatusKind::DefenseStance));
        let next = if was_offense {
            StatusKind::DefenseStance
        } else {
            StatusKind::OffenseStance
        };
        self.add_status(next, 999.0, 1.0);
        next
    }

    /// Returns `true` if `Force Palm` is active in `DefenseStance` (making it uncancellable).
    pub fn is_uncancellable_force_palm(&self) -> bool {
        self.has_status(StatusKind::DefenseStance)
            && (self
                .windup_card
                .is_some_and(|(c, _)| c == CardId::JulietteForcePalm)
                || self
                    .armed_cards
                    .first()
                    .is_some_and(|a| a.card_id == CardId::JulietteForcePalm))
    }

    /// Checks whether a card can currently be cast given stamina and `min_tempo_to_cast`.
    pub fn can_cast_card(&self, def: &CardDef, cur_stam: f32, eff_cost: f32, inf_stam: bool) -> bool {
        let stam_ok = inf_stam || cur_stam >= eff_cost;
        let tempo_ok = def.min_tempo_to_cast == 0
            || self.status_stacks(StatusKind::Tempo).round() as u32 >= def.min_tempo_to_cast;
        stam_ok && tempo_ok
    }

    /// Cancels any pending armed moves, windup stance & active dash (e.g., on Stagger-break, Freeze, or KO).
    /// Returns `true` if a queued `ArmedCard` or winding-up move was interrupted (stamina stays spent).
    pub fn interrupt_armed_moves(&mut self) -> bool {
        if self.has_status(StatusKind::Unstoppable) || self.is_uncancellable_force_palm() {
            return false;
        }
        let had_armed = !self.armed_cards.is_empty() || self.windup_card.is_some();
        self.armed_cards.clear();
        self.windup_card = None;
        self.windup_timer = 0.0;
        self.windup_duration = 0.0;
        self.windup_take_aim_charge = 0.0;
        self.queued_take_aim_charge = 0.0;
        self.active_dash = None;
        self.active_leap = None;
        self.pending_burst_shots.clear();
        self.pending_landing_shot = None;
        self.pending_melee_swings.clear();
        self.card_chain_cooldown = 0.0;
        self.armed_elapsed = 0.0;
        had_armed
    }

    fn collect_all_modifiers(&self) -> Vec<StatModifier> {
        let mut all_mods = self.modifiers.clone();
        for t in &self.traits {
            all_mods.push(t.to_modifier());
        }
        if self.headhunter_buff_timer > 0.0 {
            let delta = 7.0 + 9.5 * self.headhunter_buff_stacks.min(5.0);
            all_mods.push(StatModifier {
                label: "Headhunter".to_string(),
                resilience_delta: delta,
                power_delta: delta,
                endurance_delta: delta,
                speed_delta: delta,
                wit_delta: delta,
                size_mult_delta: 0.0,
            });
        }
        if self.giant_growth_timer > 0.0 {
            all_mods.push(StatModifier {
                label: "Iron Wall".to_string(),
                resilience_delta: 0.0,
                power_delta: 0.0,
                endurance_delta: 0.0,
                speed_delta: 0.0,
                wit_delta: 0.0,
                size_mult_delta: 0.30,
            });
        }
        if self.has_status(StatusKind::Curse) && self.cursed_stat_mask != 0 {
            let pre = self.base_stats.effective(&all_mods);
            let m = self.cursed_stat_mask;
            all_mods.push(StatModifier {
                label: "Curse".to_string(),
                resilience_delta: if (m & (1 << 0)) != 0 { -0.10 * pre.resilience } else { 0.0 },
                power_delta: if (m & (1 << 1)) != 0 { -0.10 * pre.power } else { 0.0 },
                endurance_delta: if (m & (1 << 2)) != 0 { -0.10 * pre.endurance } else { 0.0 },
                speed_delta: if (m & (1 << 3)) != 0 { -0.10 * pre.speed } else { 0.0 },
                wit_delta: if (m & (1 << 4)) != 0 { -0.10 * pre.wit } else { 0.0 },
                size_mult_delta: 0.0,
            });
        }
        all_mods
    }

    pub fn derived(&self) -> DerivedStats {
        let all_mods = self.collect_all_modifiers();
        self.base_stats.derive(&all_mods, &self.statuses, &self.awakenings)
    }

    pub fn effective_stats(&self) -> EffectiveStats {
        let all_mods = self.collect_all_modifiers();
        self.base_stats
            .effective_with_statuses(&all_mods, &self.statuses)
    }

    pub fn add_trait(&mut self, tr: TraitId) {
        if !self.traits.contains(&tr) {
            self.traits.push(tr);
            let max_stag = self.derived().max_stagger;
            self.stagger = self.stagger.min(max_stag);
        }
    }
}

/// Play-by-play and UI popup event emitted by simulation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimEvent {
    pub step: u32,
    pub message: String,
    pub world_pos: Option<Vec2>,
    pub tag: EventTag,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventTag {
    Card,
    WindupStarted {
        card_id: CardId,
        team: TeamSide,
        slot: RoleSlot,
        tier: u8,
    },
    AbilityCast(CardId),
    LeapLanded {
        card_id: CardId,
        team: TeamSide,
        slot: RoleSlot,
    },
    ImpactVector {
        dir_x_mill: i16,
        dir_y_mill: i16,
        power: u16,
        attacker_id: StrikerId,
    },
    CoreStrike,
    HeavyHit,
    BarrierBroken,
    Knockout,
    ClutchEvade,
    Goal,
    EnergyBurst,
    PowerOrb,
    BurnCombust {
        stacks: u8,
    },
    CounterTriggered {
        from_x: i16,
        from_y: i16,
        team: TeamSide,
        slot: RoleSlot,
    },
    StanceSwitched {
        team: TeamSide,
        slot: RoleSlot,
        offense: bool,
    },
    ResonanceDetonated {
        team: TeamSide,
        slot: RoleSlot,
    },
    FireExplosion {
        radius_px: u16,
        attacker_id: StrikerId,
    },
    IgnitionErupted {
        radius_px: u16,
        attacker_id: StrikerId,
    },
    ProjectileSplit {
        count: u8,
    },
    PressureBreakdown {
        team: TeamSide,
        slot: RoleSlot,
    },
    KingsPlanActivated {
        team: TeamSide,
        slot: RoleSlot,
    },
    Info,
}

fn default_tactic_duration() -> f32 {
    COACH_TACTIC_DURATION_SECS
}

/// Active Timed Coach Tactic applied at kickoff or mid-point for up to `COACH_TACTIC_DURATION_SECS`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ActivePointTactic {
    pub card_id: CardId,
    pub target: MoveTarget,
    #[serde(default = "default_tactic_duration")]
    pub remaining: f32,
    #[serde(default = "default_tactic_duration")]
    pub max_duration: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CoachEmote {
    Point,
    Taunt,
    Frustrated,
    Cheer,
}

impl CoachEmote {
    pub const ALL: [CoachEmote; 4] = [
        CoachEmote::Point,
        CoachEmote::Taunt,
        CoachEmote::Frustrated,
        CoachEmote::Cheer,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CoachEmote::Point => "Point",
            CoachEmote::Taunt => "Taunt",
            CoachEmote::Frustrated => "Frustrated",
            CoachEmote::Cheer => "Cheer",
        }
    }

    pub fn short_badge(self) -> &'static str {
        match self {
            CoachEmote::Point => "POINT",
            CoachEmote::Taunt => "TAUNT",
            CoachEmote::Frustrated => "FRUST",
            CoachEmote::Cheer => "CHEER",
        }
    }

    pub fn atlas_row(self) -> usize {
        match self {
            CoachEmote::Point => 3,
            CoachEmote::Taunt => 4,
            CoachEmote::Frustrated => 5,
            CoachEmote::Cheer => 6,
        }
    }

    pub fn bubble_col(self) -> usize {
        match self {
            CoachEmote::Point => 0,
            CoachEmote::Taunt => 1,
            CoachEmote::Frustrated => 2,
            CoachEmote::Cheer => 3,
        }
    }

    pub fn duration(self) -> f32 {
        1.65
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CoachCommandKind {
    #[default]
    None,
    StrategyCall,
    PlayTactic,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SidelineCoach {
    pub team: TeamSide,
    pub pos: Vec2,
    pub target_pos: Vec2,
    pub rail_s: f32,
    pub target_rail_s: f32,
    pub vel: Vec2,
    pub facing_x: f32,
    pub command_timer: f32,
    pub command_kind: CoachCommandKind,
    #[serde(default)]
    pub active_emote: Option<(CoachEmote, f32)>,
    #[serde(default)]
    pub emote_relic_cd: f32,
}

impl SidelineCoach {
    pub fn default_player() -> Self {
        let rail_s = COACH_RAIL_SIDE_LEN + (-220.0 + COACH_RAIL_X);
        let pos = player_coach_rail_point(rail_s);
        Self {
            team: TeamSide::Player,
            pos,
            target_pos: pos,
            rail_s,
            target_rail_s: rail_s,
            vel: Vec2::ZERO,
            facing_x: 1.0,
            command_timer: 0.0,
            command_kind: CoachCommandKind::None,
            active_emote: None,
            emote_relic_cd: 0.0,
        }
    }

    pub fn default_opponent() -> Self {
        let pos = Vec2::new(220.0, -COACH_RAIL_TOP_Y);
        Self {
            team: TeamSide::Opponent,
            pos,
            target_pos: pos,
            rail_s: 220.0,
            target_rail_s: 220.0,
            vel: Vec2::ZERO,
            facing_x: -1.0,
            command_timer: 0.0,
            command_kind: CoachCommandKind::None,
            active_emote: None,
            emote_relic_cd: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GoalCelebrationInfo {
    pub scoring_team: TeamSide,
    pub scorer_id: StrikerId,
    pub scorer_slot: RoleSlot,
    pub scorer_name: String,
    pub assister_id: Option<StrikerId>,
    pub assister_name: Option<String>,
    pub goal_pos: Vec2,
    pub blast_triggered: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KoCelebrationInfo {
    pub attacker_team: TeamSide,
    pub attacker_id: StrikerId,
    pub attacker_slot: RoleSlot,
    pub attacker_name: String,
    pub victim_id: StrikerId,
    pub victim_name: String,
    #[serde(default)]
    pub assister_id: Option<StrikerId>,
    pub assister_name: Option<String>,
    pub ko_pos: Vec2,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArenaState {
    #[serde(default)]
    pub venue: crate::Venue,
    pub core: CoreState,
    pub strikers: Vec<StrikerEntity>,
    pub barriers: Vec<GoalBarrier>,
    pub orbs: Vec<PowerOrb>,
    pub projectiles: Vec<Projectile>,
    pub creations: Vec<Creation>,
    pub tofu_dishes: Vec<TofuDish>,
    #[serde(default)]
    pub fire_rings: Vec<FireRingZone>,
    #[serde(default)]
    pub fire_trails: Vec<FireTrailPatch>,
    #[serde(default)]
    pub ignition_zones: Vec<IgnitionZone>,
    #[serde(default)]
    pub fire_walls: Vec<FireWallLine>,
    #[serde(default)]
    pub reflection_prisms: Vec<ReflectionPrism>,
    #[serde(default)]
    pub stealth_mines: Vec<StealthMine>,
    pub beams: Vec<BeamFlash>,
    pub player_point_tactic: Option<ActivePointTactic>,
    pub opponent_point_tactic: Option<ActivePointTactic>,
    #[serde(default)]
    pub player_coach_gender: CoachGender,
    #[serde(default = "SidelineCoach::default_player")]
    pub player_sideline_coach: SidelineCoach,
    #[serde(default = "SidelineCoach::default_opponent")]
    pub opponent_sideline_coach: SidelineCoach,
    #[serde(default)]
    pub last_goal_info: Option<GoalCelebrationInfo>,
    #[serde(default)]
    pub last_ko_info: Option<KoCelebrationInfo>,
    pub hitstop_enabled: bool,
    pub hitstop_remaining: f32,
    #[serde(default)]
    pub hitstop_cooldown: f32,
    #[serde(default)]
    pub global_cast_gap_timer: f32,
    #[serde(default)]
    pub lab_sandbox_mode: bool,
    pub infinite_stamina_sandbox: bool,
    pub rng_state: u64,
    pub overtime_active: bool,
    pub next_entity_id: u32,
    pub player_score: u32,
    pub opponent_score: u32,
    pub pending_player_draws: usize,
    pub pending_opponent_draws: usize,
    #[serde(default)]
    pub goal_gate_open: [f32; 2],
    #[serde(default)]
    pub goal_gate_unlock_delay: [f32; 2],
    #[serde(default)]
    pub player_relics: Vec<CoachRelicId>,
    #[serde(default)]
    pub opponent_relics: Vec<CoachRelicId>,
    #[serde(default)]
    pub player_bonds: Vec<PairBond>,
    #[serde(default)]
    pub opponent_bonds: Vec<PairBond>,
    #[serde(default)]
    pub bond_trigger_cooldowns: Vec<(TeamSide, StrikerId, StrikerId, f32)>,
    #[serde(default)]
    pub pair_assists: Vec<(StrikerId, StrikerId)>,
}

impl ArenaState {
    pub fn spawn_position(team: TeamSide, role: RoleSlot) -> Vec2 {
        let sign = team.forward_x();
        match role {
            RoleSlot::Goalie => Vec2::new(-sign * 556.0, 0.0),
            RoleSlot::Midfield => Vec2::new(-sign * 340.0, -140.0 * sign),
            RoleSlot::Striker => Vec2::new(-sign * 150.0, 110.0 * sign),
        }
    }

    pub fn new(player_lineup: [StrikerId; 3], opponent_lineup: [StrikerId; 3]) -> Self {
        let mut strikers = Vec::with_capacity(6);
        for (idx, id) in player_lineup.iter().enumerate() {
            let role = RoleSlot::ALL[idx];
            strikers.push(StrikerEntity::from_template(
                *id,
                TeamSide::Player,
                role,
                Self::spawn_position(TeamSide::Player, role),
            ));
        }
        for (idx, id) in opponent_lineup.iter().enumerate() {
            let role = RoleSlot::ALL[idx];
            strikers.push(StrikerEntity::from_template(
                *id,
                TeamSide::Opponent,
                role,
                Self::spawn_position(TeamSide::Opponent, role),
            ));
        }

        let mut arena = Self {
            venue: crate::Venue::Ahten,
            core: CoreState::default(),
            strikers,
            barriers: Vec::new(),
            orbs: vec![
                PowerOrb {
                    id: 1,
                    pos: Vec2::new(0.0, -310.0),
                    radius: 22.0,
                    active: true,
                    respawn_timer: 0.0,
                    respawn_duration: 9.0,
                },
                PowerOrb {
                    id: 2,
                    pos: Vec2::new(0.0, 310.0),
                    radius: 22.0,
                    active: true,
                    respawn_timer: 0.0,
                    respawn_duration: 9.0,
                },
                PowerOrb {
                    id: 3,
                    pos: Vec2::new(0.0, 0.0),
                    radius: 22.0,
                    active: false,
                    respawn_timer: 4.5,
                    respawn_duration: 9.0,
                },
            ],
            projectiles: Vec::new(),
            creations: Vec::new(),
            tofu_dishes: Vec::new(),
            fire_rings: Vec::new(),
            fire_trails: Vec::new(),
            ignition_zones: Vec::new(),
            fire_walls: Vec::new(),
            reflection_prisms: Vec::new(),
            stealth_mines: Vec::new(),
            beams: Vec::new(),
            player_point_tactic: None,
            opponent_point_tactic: None,
            player_coach_gender: CoachGender::Male,
            player_sideline_coach: SidelineCoach::default_player(),
            opponent_sideline_coach: SidelineCoach::default_opponent(),
            last_goal_info: None,
            last_ko_info: None,
            hitstop_enabled: false,
            hitstop_remaining: 0.0,
            hitstop_cooldown: 0.0,
            global_cast_gap_timer: 0.0,
            lab_sandbox_mode: false,
            infinite_stamina_sandbox: false,
            rng_state: 0x9E37_79B9_7F4A_7C15,
            overtime_active: false,
            next_entity_id: 100,
            player_score: 0,
            opponent_score: 0,
            pending_player_draws: 0,
            pending_opponent_draws: 0,
            goal_gate_open: [0.0, 0.0],
            goal_gate_unlock_delay: [0.0, 0.0],
            player_relics: Vec::new(),
            opponent_relics: Vec::new(),
            player_bonds: Vec::new(),
            opponent_bonds: Vec::new(),
            bond_trigger_cooldowns: Vec::new(),
            pair_assists: Vec::new(),
        };
        arena.reset_barriers();
        arena
    }

    pub fn reset_barriers(&mut self) {
        self.goal_gate_open = [0.0, 0.0];
        self.goal_gate_unlock_delay = [0.0, 0.0];
        self.barriers = vec![
            GoalBarrier {
                id: 1,
                team: TeamSide::Player,
                pos: Vec2::new(-615.0, -155.0),
                radius: 46.0,
                alive: true,
                hit_cooldown: 0.0,
            },
            GoalBarrier {
                id: 2,
                team: TeamSide::Player,
                pos: Vec2::new(-615.0, 155.0),
                radius: 46.0,
                alive: true,
                hit_cooldown: 0.0,
            },
            GoalBarrier {
                id: 3,
                team: TeamSide::Opponent,
                pos: Vec2::new(615.0, -155.0),
                radius: 46.0,
                alive: true,
                hit_cooldown: 0.0,
            },
            GoalBarrier {
                id: 4,
                team: TeamSide::Opponent,
                pos: Vec2::new(615.0, 155.0),
                radius: 46.0,
                alive: true,
                hit_cooldown: 0.0,
            },
        ];
    }

    pub fn reset_for_kickoff(&mut self) {
        self.core = CoreState::default();
        self.projectiles.clear();
        self.creations.clear();
        self.tofu_dishes.clear();
        self.fire_rings.clear();
        self.fire_trails.clear();
        self.ignition_zones.clear();
        self.fire_walls.clear();
        self.reflection_prisms.clear();
        self.stealth_mines.clear();
        self.beams.clear();
        self.player_point_tactic = None;
        self.opponent_point_tactic = None;
        self.player_sideline_coach.vel = Vec2::ZERO;
        self.player_sideline_coach.command_timer = 0.0;
        self.player_sideline_coach.command_kind = CoachCommandKind::None;
        self.player_sideline_coach.active_emote = None;
        self.player_sideline_coach.emote_relic_cd = 0.0;
        self.opponent_sideline_coach.vel = Vec2::ZERO;
        self.opponent_sideline_coach.command_timer = 0.0;
        self.opponent_sideline_coach.command_kind = CoachCommandKind::None;
        self.opponent_sideline_coach.active_emote = None;
        self.opponent_sideline_coach.emote_relic_cd = 0.0;
        self.bond_trigger_cooldowns.clear();
        self.last_goal_info = None;
        self.last_ko_info = None;
        self.hitstop_remaining = 0.0;
        self.hitstop_cooldown = 0.0;
        self.global_cast_gap_timer = 0.0;
        self.overtime_active = false;
        self.reset_barriers();
        let stam_recovery = crate::data_db::physics_config().kickoff_stamina_recovery_ratio;
        let mut rng_state = self.rng_state;
        for s in &mut self.strikers {
            let derived = s.derived();
            s.pos = Self::spawn_position(s.team, s.role);
            s.prev_pos = s.pos;
            s.breakdown_corner = nearest_safe_corner(s.pos);
            s.vel = Vec2::ZERO;
            s.knockback_vel = Vec2::ZERO;
            s.facing = Vec2::new(s.team.forward_x(), 0.0);
            s.stagger = derived.max_stagger;
            s.guard = 0.0;
            s.stamina = (s.stamina + (derived.max_stamina - s.stamina) * stam_recovery)
                .min(derived.max_stamina);
            s.ko_timer = 0.0;
            s.combo_hits = 0;
            s.combo_timer = 0.0;
            s.card_chain_cooldown = 0.0;
            s.body_block_cooldown = 0.0;
            s.hitstun_timer = 0.0;
            s.evade_cooldown = 0.0;
            s.ai_cast_cooldown = 0.50 + s.role.index() as f32 * 0.22;
            s.stamina_rest_timer = 0.0;
            s.hand_stall_timer = 0.0;
            s.armed_elapsed = 0.0;
            s.deck_draw_timer = derived.card_draw_interval;
            s.last_played_card_uid = None;
            s.resonance_source = None;
            s.active_dash = None;
            s.active_leap = None;
            s.last_cast_card = None;
            s.last_cast_dir = Vec2::new(s.team.forward_x(), 0.0);
            s.windup_card = None;
            s.windup_timer = 0.0;
            s.windup_duration = 0.0;
            s.windup_aim_pos = Vec2::ZERO;
            s.queued_take_aim_charge = 0.0;
            s.windup_take_aim_charge = 0.0;
            s.last_hit_dir = Vec2::ZERO;
            s.last_hit_by = None;
            s.last_hit_age = 0.0;
            s.prev_hit_by = None;
            s.pending_burst_shots.clear();
            s.frozen_break_hp = 0.0;
            s.pending_landing_shot = None;
            s.pending_melee_swings.clear();
            s.fed_timers.clear();
            s.flurry_punch_tempo_paid = false;
            s.giant_growth_timer = 0.0;
            s.headhunter_buff_timer = 0.0;
            s.headhunter_buff_stacks = 0.0;
            s.cursed_stat_mask = 0;
            s.swarm_stacks = 0;
            s.swarm_flight_timer = 0.0;
            s.last_cast_upgraded = false;
            s.queued_card_upgraded = false;
            s.windup_card_upgraded = false;
            s.snap_audible_cd = 0.0;
            s.blazing_trail_remaining = 0.0;
            s.blazing_trail_radius = 0.0;
            s.blazing_trail_seg_life = 0.0;
            s.blazing_trail_burn = 0.0;
            s.last_trail_pos = s.pos;
            s.fire_trail_burn_cd = 0.0;
            s.armed_cards.clear();
            s.statuses.clear();
            s.personal_deck.hand_limit = 0;
            s.personal_deck.discard_hand();
            s.personal_deck.draw_lcg(4, &mut rng_state);
            if s.has_weight_shift_kit() {
                s.ensure_weight_stance();
            }
        }
        self.rng_state = rng_state;
    }

    pub fn point_tactic(&self, side: TeamSide) -> Option<&ActivePointTactic> {
        match side {
            TeamSide::Player => self.player_point_tactic.as_ref(),
            TeamSide::Opponent => self.opponent_point_tactic.as_ref(),
        }
    }

    pub fn team_relics(&self, side: TeamSide) -> &[CoachRelicId] {
        match side {
            TeamSide::Player => &self.player_relics,
            TeamSide::Opponent => &self.opponent_relics,
        }
    }

    pub fn team_has_relic(&self, side: TeamSide, relic: CoachRelicId) -> bool {
        self.team_relics(side).contains(&relic)
    }

    pub fn team_bonds(&self, side: TeamSide) -> &[PairBond] {
        match side {
            TeamSide::Player => &self.player_bonds,
            TeamSide::Opponent => &self.opponent_bonds,
        }
    }

    /// Checks whether striker `striker_idx` can currently cast `def` given Stamina, Tempo, and `requires_ko_ally`.
    pub fn can_striker_cast_card(
        &self,
        striker_idx: usize,
        def: &CardDef,
        cur_stam: f32,
        eff_cost: f32,
        inf_stam: bool,
    ) -> bool {
        let s = &self.strikers[striker_idx];
        if !s.can_cast_card(def, cur_stam, eff_cost, inf_stam) {
            return false;
        }
        if def.requires_ko_ally() {
            return self.lab_sandbox_mode
                || self
                    .strikers
                    .iter()
                    .any(|ally| ally.team == s.team && ally.role != s.role && ally.is_ko());
        }
        true
    }

    pub fn set_point_tactic(&mut self, side: TeamSide, tactic: Option<ActivePointTactic>) {
        match side {
            TeamSide::Player => self.player_point_tactic = tactic,
            TeamSide::Opponent => self.opponent_point_tactic = tactic,
        }
    }

    pub fn sideline_coach(&self, side: TeamSide) -> &SidelineCoach {
        match side {
            TeamSide::Player => &self.player_sideline_coach,
            TeamSide::Opponent => &self.opponent_sideline_coach,
        }
    }

    pub fn sideline_coach_mut(&mut self, side: TeamSide) -> &mut SidelineCoach {
        match side {
            TeamSide::Player => &mut self.player_sideline_coach,
            TeamSide::Opponent => &mut self.opponent_sideline_coach,
        }
    }

    pub fn team_gate_index(team: TeamSide) -> usize {
        if team == TeamSide::Player {
            0
        } else {
            1
        }
    }

    pub fn are_barriers_down(&self, defending_team: TeamSide) -> bool {
        !self
            .barriers
            .iter()
            .any(|b| b.team == defending_team && b.alive)
    }

    pub fn goal_gate_open_ratio(&self, defending_team: TeamSide) -> f32 {
        if !self.are_barriers_down(defending_team) {
            return 0.0;
        }
        let t = self.goal_gate_open[Self::team_gate_index(defending_team)].clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    pub fn goal_gate_open_half_height(&self, defending_team: TeamSide) -> f32 {
        GOAL_HALF_H * self.goal_gate_open_ratio(defending_team)
    }

    pub fn is_core_in_open_goal_gap(
        &self,
        defending_team: TeamSide,
        core_y: f32,
        core_radius: f32,
    ) -> bool {
        let eased = self.goal_gate_open_ratio(defending_team);
        let open_half_h = GOAL_HALF_H * eased;
        let post_margin = core_radius * (1.0 - 0.65 * eased);
        open_half_h >= core_radius && core_y.abs() <= open_half_h - post_margin
    }

    pub fn is_goal_open(&self, defending_team: TeamSide) -> bool {
        self.are_barriers_down(defending_team)
            && self.goal_gate_open[Self::team_gate_index(defending_team)] >= 1.0 - 1e-4
    }

    pub fn unlock_goal_immediately(&mut self, defending_team: TeamSide) {
        for b in &mut self.barriers {
            if b.team == defending_team {
                b.alive = false;
            }
        }
        let idx = Self::team_gate_index(defending_team);
        self.goal_gate_unlock_delay[idx] = 0.0;
        self.goal_gate_open[idx] = 1.0;
    }

    pub fn alive_barriers_count(&self, team: TeamSide) -> usize {
        self.barriers
            .iter()
            .filter(|b| b.team == team && b.alive)
            .count()
    }

    pub fn striker_index(&self, team: TeamSide, slot: RoleSlot) -> Option<usize> {
        self.strikers
            .iter()
            .position(|s| s.team == team && s.role == slot)
    }

    pub fn striker(&self, team: TeamSide, slot: RoleSlot) -> &StrikerEntity {
        let idx = self
            .striker_index(team, slot)
            .expect("striker slot must exist");
        &self.strikers[idx]
    }

    pub fn striker_mut(&mut self, team: TeamSide, slot: RoleSlot) -> &mut StrikerEntity {
        let idx = self
            .striker_index(team, slot)
            .expect("striker slot must exist");
        &mut self.strikers[idx]
    }

    pub fn target_label(&self, target: MoveTarget) -> String {
        match target {
            MoveTarget::None => String::new(),
            MoveTarget::Core => "Core".to_string(),
            MoveTarget::Striker { team, slot } => self.striker(team, slot).name.clone(),
        }
    }

    pub fn resolve_marked_target_pos(
        &self,
        owner_team: TeamSide,
        target: MarkedTargetId,
    ) -> Option<Vec2> {
        match target {
            MarkedTargetId::EnemyStriker(slot) => self
                .strikers
                .iter()
                .find(|s| {
                    s.team == owner_team.opposite()
                        && s.role == slot
                        && !s.is_ko()
                        && !s.is_untargetable()
                        && s.has_status(StatusKind::Marked)
                })
                .map(|s| s.pos),
            MarkedTargetId::Core => self.core.is_marked_for(owner_team).then_some(self.core.pos),
        }
    }

    pub fn marked_targets_for(
        &self,
        owner_team: TeamSide,
        origin: Vec2,
    ) -> Vec<(MarkedTargetId, Vec2)> {
        let mut out = Vec::new();
        for s in &self.strikers {
            if s.team != owner_team
                && !s.is_ko()
                && !s.is_untargetable()
                && s.has_status(StatusKind::Marked)
            {
                out.push((MarkedTargetId::EnemyStriker(s.role), s.pos));
            }
        }
        if self.core.is_marked_for(owner_team) {
            out.push((MarkedTargetId::Core, self.core.pos));
        }
        out.sort_by(|a, b| {
            a.1.distance_squared(origin)
                .partial_cmp(&b.1.distance_squared(origin))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        out
    }

    pub fn alloc_id(&mut self) -> u32 {
        let id = self.next_entity_id;
        self.next_entity_id += 1;
        id
    }
}
