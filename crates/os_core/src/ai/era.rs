#[allow(unused_imports)]
use super::{CastExecCtx, CoreScoreCtx, DeckPacingCtx, EnemyScoreCtx};
#[allow(unused_imports)]
use crate::arena::{ArenaState, SimEvent, StrikerEntity};
#[allow(unused_imports)]
use crate::cards::{CardDef, CardEffect, CardId, MoveTarget};
#[allow(unused_imports)]
use crate::stats::{RoleSlot, StatusKind, TeamSide};

pub(crate) fn is_signature_special(id: CardId) -> bool {
    matches!(
        id,
        CardId::EraEvilVortex | CardId::EraSacredVortex | CardId::EraSwarmDestruction
    )
}

pub(crate) fn untargeted_fallback_base(id: CardId) -> Option<f32> {
    match id {
        CardId::EraBewitchingPulse | CardId::EraEnchantingPulse => Some(8.3),
        CardId::EraDarkPotents | CardId::EraBrightPotents => Some(8.6),
        CardId::EraButterfly => Some(8.4),
        CardId::EraSwarmRelease => Some(8.1),
        CardId::EraSwarmFlight => Some(8.2),
        _ => None,
    }
}

fn has_swarm_builders(caster: &StrikerEntity) -> bool {
    caster
        .personal_deck
        .hand
        .iter()
        .chain(caster.personal_deck.draw_pile.iter())
        .chain(caster.personal_deck.discard_pile.iter())
        .any(|c| matches!(c.id, CardId::EraButterfly | CardId::EraSwarmFlight))
}

fn curse_target_bonus(e: &StrikerEntity) -> f32 {
    let c = e.status_stacks(StatusKind::Curse);
    let rem = e
        .statuses
        .iter()
        .find(|s| s.kind == StatusKind::Curse)
        .map(|s| s.remaining)
        .unwrap_or(0.0);
    let has_buff = StatusKind::ALL
        .iter()
        .any(|&k| k.is_buff_status() && e.has_status(k))
        || e.giant_growth_timer > 0.1
        || e.headhunter_buff_timer > 0.1;
    if (3.9..4.99).contains(&c) {
        0.95 + if has_buff { 0.45 } else { 0.0 }
    } else if (2.9..3.9).contains(&c) {
        0.65
    } else if c >= 0.9 && rem < 2.1 {
        0.70
    } else if c < 5.0 {
        0.38
    } else {
        0.05
    }
}

fn empower_target_bonus(a: &StrikerEntity) -> f32 {
    let emp = a.status_stacks(StatusKind::TreasuredEmpower);
    let rem = a
        .statuses
        .iter()
        .find(|s| s.kind == StatusKind::TreasuredEmpower)
        .map(|s| s.remaining)
        .unwrap_or(0.0);
    let stam_pct = (a.stamina / a.derived().max_stamina.max(1.0)).clamp(0.0, 1.0);
    if (1.9..2.99).contains(&emp) {
        0.65 + (1.0 - stam_pct) * 0.95
    } else if emp >= 2.99 && rem < 2.4 {
        0.80
    } else if emp < 1.9 {
        0.50
    } else {
        0.08
    }
}

pub(crate) fn should_hold_for_combo(
    ctx: &DeckPacingCtx,
    def: &CardDef,
    eff_cost: f32,
    score: f32,
) -> bool {
    if ctx.inf_stam || score >= 10.55 {
        return false;
    }
    let caster = &ctx.arena.strikers[ctx.striker_idx];
    if matches!(
        def.id,
        CardId::EraSwarmRelease | CardId::EraSwarmDestruction
    ) && has_swarm_builders(caster)
    {
        let has_butterfly_in_hand = ctx
            .hand_snapshot
            .iter()
            .any(|c| c.id == CardId::EraButterfly);
        if def.id == CardId::EraSwarmDestruction && caster.swarm_stacks < 2 {
            return true;
        }
        if def.id == CardId::EraSwarmRelease && caster.swarm_stacks == 0 {
            return true;
        }
        if caster.swarm_stacks < 4
            && has_butterfly_in_hand
            && ctx.cur_stam >= eff_cost + 10.0
        {
            return true;
        }
    }
    false
}

pub(crate) fn score_untargeted(
    arena: &ArenaState,
    side: TeamSide,
    enemy: TeamSide,
    fwd: f32,
    caster: &StrikerEntity,
    def: &CardDef,
) -> Option<Option<f32>> {
    match def.id {
        CardId::EraBewitchingPulse | CardId::EraEnchantingPulse => {
            let radius = 185.0;
            let core_rel_x = (arena.core.pos.x - caster.pos.x) * fwd;
            let core_dist = arena.core.pos.distance(caster.pos);
            if core_dist <= radius + arena.core.radius + 55.0 && core_rel_x < -10.0 {
                return Some(None);
            }
            let near_enemies: Vec<&StrikerEntity> = arena
                .strikers
                .iter()
                .filter(|e| {
                    e.team == enemy
                        && !e.is_ko()
                        && !e.is_untargetable()
                        && e.pos.distance(caster.pos) <= radius + e.derived().radius + 15.0
                })
                .collect();
            let near_core_front = core_dist <= radius + arena.core.radius + 10.0 && core_rel_x >= 0.0;
            if def.id == CardId::EraBewitchingPulse {
                if near_enemies.is_empty() && !near_core_front {
                    return Some(None);
                }
                let curse_val: f32 = near_enemies.iter().map(|e| curse_target_bonus(e)).sum();
                Some(Some(
                    8.55
                        + curse_val.min(1.55)
                        + (near_enemies.len() as f32) * 0.20
                        + if near_core_front { 0.35 } else { 0.0 },
                ))
            } else {
                let mut empower_val = 0.0_f32;
                let mut needy_allies = 0_usize;
                for a in &arena.strikers {
                    if a.team == side
                        && !a.is_ko()
                        && a.pos.distance(caster.pos) <= radius + a.derived().radius
                    {
                        let eb = empower_target_bonus(a);
                        if eb >= 0.25 {
                            needy_allies += 1;
                        }
                        empower_val += eb;
                    }
                }
                if near_enemies.is_empty() && !near_core_front && needy_allies == 0 {
                    return Some(None);
                }
                Some(Some(
                    8.55
                        + (near_enemies.len() as f32) * 0.25
                        + empower_val.min(1.55)
                        + if near_core_front { 0.35 } else { 0.0 },
                ))
            }
        }
        CardId::EraDarkPotents | CardId::EraBrightPotents => {
            if caster.role != RoleSlot::Goalie
                && arena.core.pos.x * fwd > 60.0
                && arena.core.vel.x * fwd > -60.0
            {
                return Some(None);
            }
            if arena.core.vel.x * fwd > 40.0 && arena.core.pos.x * fwd > -40.0 {
                return Some(None);
            }
            if arena.core.vel.x * fwd < -220.0 && arena.core.pos.x * fwd < -160.0 {
                return Some(Some(10.25));
            }
            let base = if def.id == CardId::EraDarkPotents {
                let curse_val: f32 = arena
                    .strikers
                    .iter()
                    .filter(|e| e.team == enemy && !e.is_ko() && !e.is_untargetable())
                    .map(curse_target_bonus)
                    .sum();
                if curse_val < 1.05 {
                    return Some(None);
                }
                7.30 + curse_val.min(1.25)
            } else {
                let empower_val: f32 = arena
                    .strikers
                    .iter()
                    .filter(|a| a.team == side && !a.is_ko())
                    .map(empower_target_bonus)
                    .sum();
                if empower_val < 0.85 {
                    return Some(None);
                }
                7.85 + empower_val.min(1.50)
            };
            Some(Some(base))
        }
        CardId::EraButterfly => {
            let core_rel_x = (arena.core.pos.x - caster.pos.x) * fwd;
            let core_dist = arena.core.pos.distance(caster.pos);
            if core_dist <= 175.0 + arena.core.radius + 55.0 && core_rel_x < -10.0 {
                return Some(None);
            }
            if core_dist <= 270.0 && arena.core.vel.x * fwd < -220.0 && core_rel_x < -4.0 {
                return Some(None);
            }
            let near_enemy = arena.strikers.iter().any(|e| {
                e.team == enemy
                    && !e.is_ko()
                    && !e.is_untargetable()
                    && e.pos.distance(caster.pos) <= 180.0
            });
            let near_core = core_dist <= 180.0 && core_rel_x >= -6.0;
            if near_core && arena.core.vel.x * fwd < -120.0 {
                return Some(Some(10.65));
            }
            if caster.swarm_stacks >= 5 && !near_enemy && !near_core {
                return Some(None);
            }
            let sw = caster.swarm_stacks.min(5) as f32;
            let stack_score = if caster.swarm_stacks < 5 {
                9.05 + (5.0 - sw) * 0.12
            } else {
                8.05
            };
            let contact_bonus = if near_enemy || near_core { 0.45 } else { 0.0 };
            Some(Some(stack_score + contact_bonus))
        }
        CardId::EraSwarmRelease => {
            let core_rel_x = (arena.core.pos.x - caster.pos.x) * fwd;
            let core_dist = caster.pos.distance(arena.core.pos);
            if core_dist < 260.0 && core_rel_x < -10.0 {
                return Some(None);
            }
            let in_aoe = arena
                .strikers
                .iter()
                .filter(|e| {
                    e.team == enemy
                        && !e.is_ko()
                        && !e.is_untargetable()
                        && e.pos.distance(caster.pos) <= 515.0
                })
                .count();
            let core_save =
                core_dist <= 460.0 && core_rel_x >= 0.0 && arena.core.vel.x * fwd < -140.0;
            if in_aoe == 0 && !core_save {
                return Some(None);
            }
            let sw = (caster.swarm_stacks.min(5)) as f32;
            if core_save {
                return Some(Some(10.65 + sw * 0.15));
            }
            let base = if sw < 1.0 {
                7.40
            } else {
                9.15 + (sw - 1.0) * 0.36 + (in_aoe.saturating_sub(1) as f32) * 0.22
            };
            Some(Some(base))
        }
        CardId::EraSwarmFlight => {
            if caster.swarm_flight_timer > 0.1 {
                return Some(None);
            }
            if arena.core.vel.x * fwd < -120.0 && arena.core.pos.x * fwd < 80.0 {
                return Some(None);
            }
            let max_stag = caster.derived().max_stagger.max(1.0);
            let low_hp = caster.stagger / max_stag < 0.55;
            let enemy_close = arena.strikers.iter().any(|e| {
                e.team == enemy
                    && !e.is_ko()
                    && !e.is_untargetable()
                    && e.pos.distance(caster.pos) < 220.0
            });
            let sw = caster.swarm_stacks.min(5) as f32;
            if low_hp || enemy_close {
                return Some(Some(9.75 + sw * 0.12));
            }
            let core_heading_to_net =
                arena.core.pos.x * fwd < -160.0 && arena.core.vel.x * fwd < -80.0;
            if caster.swarm_stacks < 2 && caster.stamina >= 34.0 && !core_heading_to_net {
                return Some(Some(8.55));
            }
            Some(None)
        }
        _ => None,
    }
}

pub(crate) fn score_enemy_candidate(
    arena: &ArenaState,
    caster: &StrikerEntity,
    def: &CardDef,
    e: &StrikerEntity,
    _take_aim_charge: f32,
    ctx: &EnemyScoreCtx,
) -> Option<Option<f32>> {
    let &EnemyScoreCtx {
        dist_e,
        stag_pct,
        is_imm_ko,
        imm_ko_score,
        ..
    } = ctx;
    match def.id {
        CardId::BewitchingBeam | CardId::EraEnchantingBeam => {
            if dist_e > 475.0 {
                return Some(None);
            }
            if is_imm_ko {
                return Some(Some(imm_ko_score));
            }
            let stack_bonus = if def.id == CardId::BewitchingBeam {
                curse_target_bonus(e)
            } else {
                0.0
            };
            let goalie_far_pen = if caster.role == RoleSlot::Goalie && dist_e > 340.0 {
                0.65
            } else {
                0.0
            };
            Some(Some(8.75 + stack_bonus + (1.0 - stag_pct) * 0.25 - goalie_far_pen))
        }
        CardId::EraEvilVortex | CardId::EraSacredVortex => {
            let hit_corridor = 58.0 + e.derived().radius + 35.0;
            let multi_hit = arena
                .strikers
                .iter()
                .filter(|other| {
                    other.team == e.team
                        && other.role != e.role
                        && !other.is_ko()
                        && !other.is_untargetable()
                        && other.pos.distance(e.pos) <= hit_corridor * 1.4
                })
                .count() as f32;
            let curse_b = if def.id == CardId::EraEvilVortex {
                curse_target_bonus(e) * 0.65
            } else {
                0.0
            };
            let range_pen = ((dist_e - 560.0).max(0.0) / 480.0) * 0.70;
            Some(Some(9.05 + curse_b + multi_hit * 0.35 + (1.0 - stag_pct) * 0.25 - range_pen))
        }
        CardId::EraSwarmDestruction => {
            let sw = caster.swarm_stacks.min(5) as f32;
            let hit_corridor = 58.0 + sw * 14.0 + e.derived().radius + 35.0;
            let multi_hit = arena
                .strikers
                .iter()
                .filter(|other| {
                    other.team == e.team
                        && other.role != e.role
                        && !other.is_ko()
                        && !other.is_untargetable()
                        && other.pos.distance(e.pos) <= hit_corridor * 1.4
                })
                .count() as f32;
            if is_imm_ko && sw >= 2.0 {
                return Some(Some(imm_ko_score));
            }
            let base = if sw < 3.0 {
                7.60 + sw * 0.45 + multi_hit * 0.25
            } else {
                9.45 + (sw - 3.0) * 0.35 + multi_hit * 0.30 + (1.0 - stag_pct) * 0.22
            };
            Some(Some(base))
        }
        _ => None,
    }
}

pub(crate) fn score_core_candidate(ctx: &CoreScoreCtx, def: &CardDef) -> Option<f32> {
    match def.id {
        CardId::EraSwarmDestruction => {
            let sw = (ctx.caster.swarm_stacks.min(5)) as f32;
            if ctx.core_danger && (ctx.arena.core.pos.x - ctx.caster.pos.x) * ctx.fwd >= -25.0 {
                Some(10.75 + sw * 0.12)
            } else if ctx.open_goal && ctx.dist_core < 950.0 {
                Some(10.85 + sw * 0.12)
            } else if sw < 3.0 {
                Some(7.55 + sw * 0.45)
            } else {
                Some(9.45 + (sw - 3.0) * 0.35)
            }
        }
        CardId::EraEvilVortex
        | CardId::EraSacredVortex
        | CardId::BewitchingBeam
        | CardId::EraEnchantingBeam => {
            if ctx.slot == RoleSlot::Goalie && ctx.dist_core > 760.0 && !ctx.open_goal {
                Some(8.55)
            } else {
                None
            }
        }
        _ => None,
    }
}

pub(crate) fn max_core_shot_dist(id: CardId) -> Option<f32> {
    match id {
        CardId::EraEvilVortex | CardId::EraSacredVortex | CardId::EraSwarmDestruction => {
            Some(1450.0)
        }
        _ => None,
    }
}

pub(crate) fn custom_offense_core_override(
    ctx: &CoreScoreCtx,
    def: &CardDef,
    _core_base: &mut f32,
) -> bool {
    def.id == CardId::EraSwarmDestruction && ctx.caster.swarm_stacks < 2
}

pub(crate) fn score_ally_in_core_or_char(
    arena: &ArenaState,
    side: TeamSide,
    caster: &StrikerEntity,
    def: &CardDef,
    check_reach: &dyn Fn(RoleSlot, MoveTarget) -> bool,
) -> Vec<(MoveTarget, f32)> {
    if !matches!(def.id, CardId::EraEnchantingBeam | CardId::EraSacredVortex) {
        return Vec::new();
    }
    let fwd = side.forward_x();
    let max_dist = if def.id == CardId::EraEnchantingBeam {
        460.0
    } else {
        1400.0
    };
    let mut out = Vec::new();
    for ally in &arena.strikers {
        if ally.team != side || ally.role == caster.role || ally.is_ko() {
            continue;
        }
        let d = ally.pos.distance(caster.pos);
        if d > max_dist + ally.derived().radius {
            continue;
        }
        let allow_trailing_mid =
            caster.role == RoleSlot::Striker && ally.role == RoleSlot::Midfield;
        if !allow_trailing_mid && (ally.pos.x - caster.pos.x) * fwd < -20.0 {
            continue;
        }
        let tgt = MoveTarget::Striker {
            team: side,
            slot: ally.role,
        };
        if !check_reach(caster.role, tgt) {
            continue;
        }
        let emp_bonus = empower_target_bonus(ally);
        let role_bonus = if ally.role == RoleSlot::Striker {
            0.35
        } else {
            0.15
        };
        let base = if def.id == CardId::EraSacredVortex {
            8.35
        } else {
            8.45
        };
        out.push((tgt, base + emp_bonus + role_bonus));
    }
    out
}

pub(crate) fn execute_custom_effect(
    arena: &mut ArenaState,
    ctx: &CastExecCtx,
    effect: CardEffect,
    _events: &mut Vec<SimEvent>,
) -> Option<CardEffect> {
    let _ = (arena, ctx);
    Some(effect)
}
