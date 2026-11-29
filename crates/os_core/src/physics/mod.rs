pub mod combat;
pub mod projectiles;
pub mod step;
pub mod strikes;

use glam::Vec2;

use crate::ai;
#[allow(unused_imports)]
use crate::arena::{
    ArenaState, BeamFlash, BeamStyle, Creation, EventTag, FireTrailPatch, KoCelebrationInfo,
    Projectile, SimEvent, StrikerEntity, ARENA_HALF_H, ARENA_HALF_W, GOAL_GATE_SLIDE_DURATION,
    GOAL_GATE_UNLOCK_DELAY,
};
use crate::awakenings::AwakeningId;
#[allow(unused_imports)]
use crate::cards::{CardId, MoveTarget, StrikeMod};
use crate::roster::StrikerId;
use crate::stats::{RoleSlot, StatusKind, TeamSide};

pub const KO_SPEED_THRESHOLD: f32 = 205.0;
pub const KO_RESPAWN_TIME: f32 = 20.0;
pub const STAGGERED_DURATION: f32 = 2.4;
pub const MAX_CORE_SPEED: f32 = 1350.0;

pub(super) use combat::apply_arena_hitstop;
pub use combat::{
    apply_hit_to_striker, apply_hit_to_striker_ext, compute_impact_hitstop_and_hitstun,
    trigger_burn_splash, trigger_burn_splash_excluding,
};
pub use step::step_physics;
pub(super) use strikes::distance_point_to_segment;
pub use strikes::{
    apply_beam_or_cone, execute_frost_lance_stab, execute_melee_with_mod,
    fire_charged_or_laser_beam, strike_core, strike_core_along_attack,
};
