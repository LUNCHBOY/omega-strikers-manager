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
use crate::roguelite::{canonical_striker_pair, CoachRelicId};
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
pub(crate) use strikes::distance_point_to_segment;
pub use strikes::{
    apply_beam_or_cone, execute_frost_lance_stab, execute_melee_counting_hits,
    execute_melee_with_mod, execute_melee_with_mod_at_origin, fire_charged_or_laser_beam,
    strike_core, strike_core_along_attack,
};

/// Triggers a `PairBond` Lv 1 (`+45` Guard & `+8` Stamina) or Lv 2 (`+Haste` & `+Empowered`)
/// synergy burst between `slot_a` and `slot_b` on an `8.0s` per-bond cooldown.
pub(crate) fn try_trigger_pair_bond(
    arena: &mut ArenaState,
    team: TeamSide,
    slot_a: RoleSlot,
    slot_b: RoleSlot,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) -> bool {
    if slot_a == slot_b {
        return false;
    }
    let Some(idx_a) = arena.striker_index(team, slot_a) else {
        return false;
    };
    let Some(idx_b) = arena.striker_index(team, slot_b) else {
        return false;
    };
    if arena.strikers[idx_a].is_ko() || arena.strikers[idx_b].is_ko() {
        return false;
    }
    let id_a = arena.strikers[idx_a].id;
    let id_b = arena.strikers[idx_b].id;
    let (ca, cb) = canonical_striker_pair(id_a, id_b);
    let bond_lvl = arena
        .team_bonds(team)
        .iter()
        .find(|b| b.matches(ca, cb))
        .map(|b| b.level)
        .unwrap_or(0);
    if bond_lvl < 1 {
        return false;
    }
    if arena
        .bond_trigger_cooldowns
        .iter()
        .any(|&(t, a, b, cd)| t == team && a == ca && b == cb && cd > 0.0)
    {
        return false;
    }

    arena.bond_trigger_cooldowns.push((team, ca, cb, 8.0));
    let mut mid_pos = Vec2::ZERO;
    for idx in [idx_a, idx_b] {
        let max_stam = arena.strikers[idx].derived().max_stamina;
        let s = &mut arena.strikers[idx];
        s.add_guard(45.0);
        s.stamina = (s.stamina + 8.0).min(max_stam);
        if bond_lvl >= 2 {
            s.add_status(StatusKind::Haste, 1.8, 1.0);
            s.add_status(StatusKind::Empowered, 1.8, 1.0);
        }
        mid_pos += s.pos * 0.5;
    }
    let name_a = arena.strikers[idx_a].name.clone();
    let name_b = arena.strikers[idx_b].name.clone();
    events.push(SimEvent {
        step: step_num,
        message: if bond_lvl >= 2 {
            format!("BOND SURGE Lv {}! {} & {} (+Guard, Stam, Haste & Empower)", bond_lvl, name_a, name_b)
        } else {
            format!("BOND SYNC Lv 1! {} & {} (+45 Guard & +8 Stam)", name_a, name_b)
        },
        world_pos: Some(mid_pos),
        tag: EventTag::Info,
    });
    true
}
