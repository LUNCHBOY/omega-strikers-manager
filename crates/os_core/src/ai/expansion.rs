//! Decisions shared by the blueprint kits. The main scorer has already checked
//! cast reach and own-goal safety before comparing these with Core shots.
use super::*;
use crate::arena::StrikerEntity;
use crate::cards::CardDef;
use crate::strikers::expansion::card_index;

fn can_set_mark(caster: &StrikerEntity) -> bool {
    caster.personal_deck.hand.iter().any(|c| matches!(c.id,
        CardId::LunaRangeFinder | CardId::DrekarScentTrail | CardId::RuneShadeBolt
        | CardId::FiniiBadLuck | CardId::NaoLockOn | CardId::VyceStaticCling))
}

pub(super) fn adjust_marked_shot(ctx: &CoreScoreCtx, def: &CardDef, score: &mut f32) {
    // On a routine possession, tag the Core before launching a homing shot.
    // Never delay a save or an open-net finish to set up a sequence.
    if ctx.core_danger || ctx.open_goal { return; }
    let Some(CardEffect::Blueprint(bp)) = def.effects.first() else { return };
    let Some(p) = &bp.projectile else { return };
    let marked = ctx.arena.core.is_marked_for(ctx.side);
    if p.seek_marked && marked {
        *score += 1.2;
    } else if p.seek_marked && can_set_mark(ctx.caster) {
        *score -= 1.0;
    } else if p.apply_mark_secs > 0.0 {
        *score += if marked { -0.8 } else { 0.7 };
    }
}

pub(super) fn score_enemy(
    arena: &ArenaState,
    caster: &StrikerEntity,
    def: &CardDef,
    enemy: &StrikerEntity,
    ctx: &EnemyScoreCtx,
) -> Option<Option<f32>> {
    let (id, _) = card_index(def.id)?;
    let Some(CardEffect::Blueprint(bp)) = def.effects.first() else { return None };
    // A pull would rescue a staggered opponent from the rail. Save it for
    // catching runners who are outside the caster's follow-up swing.
    let pull = bp.melee.as_ref().is_some_and(|m| m.pull_first_target);
    if pull && (ctx.is_imm_ko || ctx.dist_e < 185.0) {
        return Some(None);
    }
    if ctx.is_imm_ko {
        return Some(Some(ctx.imm_ko_score));
    }
    let contest = enemy.pos.distance(arena.core.pos) < 230.0;
    let exposed = ctx.wall_dist < 175.0 || ctx.stag_pct < 0.45;
    let finisher = matches!(id, StrikerId::Drekar | StrikerId::Zentaro | StrikerId::Rasmus
        | StrikerId::Kazan | StrikerId::Vyce);
    let defensive = caster.role == RoleSlot::Goalie;
    // Avoid spending a long-range shot on a distant opponent away from play.
    if !contest && !exposed && ctx.dist_e > 420.0 {
        return Some(None);
    }
    let mut score = if exposed && finisher {
        9.15
    } else if exposed {
        8.45
    } else if contest {
        7.75
    } else if defensive {
        5.2
    } else {
        6.4
    };
    let marked = enemy.has_status(StatusKind::Marked);
    if let Some(p) = &bp.projectile {
        if p.seek_marked {
            // A straight fallback remains available when the mark card isn't in hand.
            if marked {
                score += 1.6;
            } else if can_set_mark(caster) {
                return Some(None);
            }
        }
        if p.apply_mark_secs > 0.0 {
            score += if marked { -1.15 } else { 0.95 };
        }
        if p.chill_stacks > 0.0 {
            score += enemy.status_stacks(StatusKind::Chill).min(3.0) * 0.5;
        }
        if p.spread_rad > 0.0 && ctx.dist_e < 190.0 {
            score += 0.85;
        }
        if p.burst_interval > 0.0 && enemy.has_status(StatusKind::Slowed) {
            score += 0.8;
        }
    }
    if let Some(m) = &bp.melee {
        if pull || (m.close_sweetspot_dist > 0.0 && ctx.dist_e <= m.close_sweetspot_dist) {
            score += 1.05;
        }
        if m.swings > 1 && ctx.dist_e < m.range * 0.7 {
            score += 0.9;
        }
        // Reward a crowded disruption ring only when the second rival is
        // actually inside its radius. Cast reach includes a movement margin.
        if m.is_radial && ctx.dist_e < m.range && arena.strikers.iter().any(|other| {
            other.team == enemy.team && other.role != enemy.role && !other.is_ko()
                && !other.is_untargetable() && other.pos.distance(caster.pos) < m.range
        }) {
            score += 1.0;
        }
        if m.shrink_secs > 0.0 && enemy.has_status(StatusKind::Shrunk) {
            score -= 1.1;
        }
    }
    if marked && id == StrikerId::Rasmus && !pull {
        score += 1.05;
    }
    Some(Some(score))
}

fn under_pressure(arena: &ArenaState, player: &StrikerEntity) -> bool {
    arena.strikers.iter().any(|s| {
        s.team != player.team && !s.is_ko() && s.pos.distance(player.pos) < 245.0
    })
}

fn incoming_shot(arena: &ArenaState, player: &StrikerEntity) -> bool {
    arena.projectiles.iter().any(|p| {
        if p.owner_team == player.team { return false; }
        let delta = player.pos - p.pos;
        let t = delta.dot(p.vel) / p.vel.length_squared().max(1.0);
        (0.0..=0.5).contains(&t) && t <= p.remaining
            && (delta - p.vel * t).length() <= player.derived().radius + p.radius
    })
}

pub(super) fn score_self_buff(
    arena: &ArenaState,
    caster: &StrikerEntity,
    def: &CardDef,
) -> Option<Option<f32>> {
    card_index(def.id)?;
    let threatened = under_pressure(arena, caster);
    let contest = caster.pos.distance(arena.core.pos) < 400.0;
    if let Some(CardEffect::Blueprint(bp)) = def.effects.first() {
        if let Some((kind, _, _)) = bp.self_status {
            if caster.statuses.iter().any(|s| s.kind == kind && s.remaining > 0.4) {
                return Some(None);
            }
            match kind {
                StatusKind::Evading | StatusKind::Shielded => {
                    let incoming = incoming_shot(arena, caster);
                    return Some((incoming || threatened).then_some(if incoming { 9.7 } else { 8.45 }));
                }
                StatusKind::CoreDynamo => return Some(contest.then_some(8.6)),
                _ => {}
            }
        }
    }
    Some(if threatened && caster.guard < 65.0 {
        Some(8.45)
    } else if contest {
        Some(7.4)
    } else {
        None
    })
}

pub(super) fn score_support(
    arena: &ArenaState,
    side: TeamSide,
    caster: RoleSlot,
    def: &CardDef,
    check_reach: &dyn Fn(RoleSlot, MoveTarget) -> bool,
    score_candidate: &dyn Fn(MoveTarget, f32) -> f32,
) -> Option<(MoveTarget, f32)> {
    let buff = def.effects.iter().find_map(|e| match e {
        CardEffect::ApplyAllyStatus { status, potency, .. } => Some((*status, *potency)),
        _ => None,
    });
    RoleSlot::ALL.into_iter().filter_map(|slot| {
        let player = arena.striker(side, slot);
        let target = MoveTarget::Striker { team: side, slot };
        if player.is_ko() || !check_reach(caster, target) {
            return None;
        }
        if let Some((kind, potency)) = buff {
            if player.curse_blocks_buffs() || player.statuses.iter().any(|s| {
                s.kind == kind && s.remaining > 0.4 && s.potency >= potency
            }) {
                return None;
            }
        }
        let interception = matches!(buff, Some((StatusKind::Shielded, _)))
            && incoming_shot(arena, player);
        let danger = under_pressure(arena, player);
        let contest = player.pos.distance(arena.core.pos) < 300.0;
        if !danger && !contest && !interception {
            return None;
        }
        let missing = 1.0 - player.stagger / player.derived().max_stagger;
        let base = 6.45 + missing * 1.6
            + if interception { 2.6 } else { 0.0 }
            + if danger { 0.85 } else { 0.0 }
            + if contest { 0.6 } else { 0.0 }
            + if caster != slot { 0.25 } else { 0.0 };
        Some((target, score_candidate(target, base)))
    }).max_by(|a, b| a.1.total_cmp(&b.1))
}
