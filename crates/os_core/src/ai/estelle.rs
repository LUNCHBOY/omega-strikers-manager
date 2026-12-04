use glam::Vec2;

#[allow(unused_imports)]
use super::{
    card_windup_tier_and_secs, choose_best_core_shot_dir, nearest_ko_wall_dir,
    predict_ability_aim_pos, ray_segment_clear_of_enemies, CastExecCtx, CoreScoreCtx,
    DeckPacingCtx, EnemyScoreCtx,
};
#[allow(unused_imports)]
use crate::arena::{
    ArenaState, BeamFlash, BeamStyle, Creation, EventTag, FireTrailPatch, FireWallLine,
    IgnitionZone, PendingBurstShot, PendingLandingShot, Projectile, ReflectionPrism, SimEvent,
    StealthMine, StrikerEntity, TofuDish, ARENA_HALF_H, ARENA_HALF_W,
};
#[allow(unused_imports)]
use crate::cards::{
    CardCategory, CardDef, CardEffect, CardId, MoveTag, MoveTarget, StrikeMod,
};
#[allow(unused_imports)]
use crate::match_sim::effective_stamina_cost_in_arena;
#[allow(unused_imports)]
use crate::physics;
#[allow(unused_imports)]
use crate::stats::{FocusOrder, RoleSlot, StatusKind, TeamSide};

/// Returns a friendly `ReflectionPrism` position if firing from `caster_pos` into that prism
/// refracts cleanly into `target_pos` (or unlocks a longer/unblocked angle).
pub fn find_prism_bank_aim(
    arena: &ArenaState,
    side: TeamSide,
    caster_pos: Vec2,
    target_pos: Vec2,
) -> Option<Vec2> {
    let direct_dist = caster_pos.distance(target_pos);
    let mut best: Option<(Vec2, f32)> = None;
    for p in &arena.reflection_prisms {
        if p.owner_team != side || p.remaining <= 0.0 {
            continue;
        }
        let d1 = caster_pos.distance(p.pos);
        if !(45.0..=920.0).contains(&d1) {
            continue;
        }
        let u_in = (p.pos - caster_pos) / d1;
        let bent = (u_in - 2.0 * u_in.dot(p.facet_normal) * p.facet_normal).normalize_or(p.out_dir);
        let rel = target_pos - p.pos;
        let d2 = rel.dot(bent);
        let leg2_cap = (1920.0 - d1).max(960.0);
        if d2 < 24.0 || d2 > leg2_cap {
            continue;
        }
        let perp = (rel - bent * d2).length();
        if perp <= 34.0 {
            let need_range = direct_dist > 910.0;
            let direct_screened = !ray_segment_clear_of_enemies(
                arena,
                side.opposite(),
                caster_pos,
                target_pos,
                10.0,
            );
            if need_range || direct_screened || perp <= 22.0 {
                if best.is_none_or(|b| perp < b.1) {
                    best = Some((p.pos, perp));
                }
            }
        }
    }
    best.map(|(pt, _)| pt)
}


pub(crate) fn is_signature_special(id: CardId) -> bool {
    matches!(id, CardId::EstelleFanOfIce | CardId::EstelleTrueShot)
}

pub(crate) fn should_hold_for_combo(
    ctx: &DeckPacingCtx,
    def: &CardDef,
    eff_cost: f32,
    score: f32,
) -> bool {
    if ctx.inf_stam || score >= 10.75 {
        return false;
    }
    let caster = &ctx.arena.strikers[ctx.striker_idx];
    let side = caster.team;
    let enemy = side.opposite();

    // Reign Archer: mark targets with Marking Shot before casting Mark-payoff bolts / True Shot
    if matches!(
        def.id,
        CardId::EstelleKnockbackBolts | CardId::EstelleStunBolts | CardId::EstelleTrueShot
    ) {
        let marked_cnt = ctx.arena.marked_targets_for(side, caster.pos).len();
        let need_more_marks = marked_cnt == 0;
        if need_more_marks
            && ctx
                .hand_snapshot
                .iter()
                .any(|c| c.id == CardId::EstelleMarkingShot)
            && ctx.cur_stam >= eff_cost + 10.0
        {
            let core_unmarked = !ctx.arena.core.is_marked_for(side)
                && caster.pos.distance(ctx.arena.core.pos) <= 615.0;
            let enemy_unmarked = ctx.arena.strikers.iter().any(|e| {
                e.team == enemy
                    && !e.is_ko()
                    && !e.is_untargetable()
                    && !e.has_status(StatusKind::Marked)
                    && caster.pos.distance(e.pos) <= 615.0
            });
            if core_unmarked || enemy_unmarked {
                return true;
            }
        }
    }

    // Ice Queen: freeze a 3+ Chill enemy before shattering with Frost Lance
    if def.id == CardId::EstelleFrostLance && score < 10.50 {
        let any_frozen = ctx.arena.strikers.iter().any(|e| {
            e.team == enemy
                && !e.is_ko()
                && !e.is_untargetable()
                && e.has_status(StatusKind::Frozen)
                && caster.pos.distance(e.pos) <= 290.0
        });
        let high_chill_near = ctx.arena.strikers.iter().any(|e| {
            e.team == enemy
                && !e.is_ko()
                && !e.is_untargetable()
                && !e.has_status(StatusKind::Frozen)
                && e.status_stacks(StatusKind::Chill) >= 3.0
                && caster.pos.distance(e.pos) <= 290.0
        });
        if !any_frozen && high_chill_near {
            let can_freeze_first = ctx.hand_snapshot.iter().any(|c| {
                (c.id == CardId::EstelleFrigidBeam && ctx.cur_stam >= eff_cost + 10.0)
                    || (c.id == CardId::EstelleIceWarp && ctx.cur_stam >= eff_cost + 20.0)
            });
            if can_freeze_first {
                return true;
            }
        }
    }

    // Sniper: drop a Reflection Prism first only for long-range shots beyond 910px (unless Charged Shot is already charged)
    if def.id == CardId::EstelleChargedShot && score < 9.00 {
        let charged_ready = ctx
            .hand_snapshot
            .iter()
            .any(|c| c.id == CardId::EstelleChargedShot && c.take_aim_charge >= 72.0);
        let has_prism = ctx
            .arena
            .reflection_prisms
            .iter()
            .any(|p| p.owner_team == side && p.remaining > 0.8);
        if !charged_ready && !has_prism
            && ctx
                .hand_snapshot
                .iter()
                .any(|c| c.id == CardId::EstelleReflectionPrism)
            && ctx.cur_stam >= 35.0
        {
            let core_d = caster.pos.distance(ctx.arena.core.pos);
            let long_shot = (core_d > 910.0 && core_d < 1750.0)
                || ctx.arena.strikers.iter().any(|e| {
                    e.team == enemy
                        && !e.is_ko()
                        && !e.is_untargetable()
                        && caster.pos.distance(e.pos) > 910.0
                        && caster.pos.distance(e.pos) < 1750.0
                });
            if long_shot {
                return true;
            }
        }
    }

    false
}

pub(crate) fn beam_refract_aim(
    arena: &ArenaState,
    ctx: &CastExecCtx,
    beam_aim: Vec2,
) -> (Option<Vec2>, bool) {
    if ctx.card_id == CardId::EstelleChargedShot {
        let bank_pt = if !ctx.is_lab_call {
            find_prism_bank_aim(arena, ctx.side, ctx.caster_pos, beam_aim)
        } else {
            None
        };
        (bank_pt, true)
    } else {
        (None, false)
    }
}

pub(crate) fn score_untargeted(
    _arena: &ArenaState,
    _caster: &StrikerEntity,
    _def: &CardDef,
) -> Option<Option<f32>> {
    None
}

pub(crate) fn untargeted_fallback_base(_id: CardId) -> Option<f32> {
    None
}

pub(crate) fn veto_core_or_character(
    arena: &ArenaState,
    side: TeamSide,
    caster: &StrikerEntity,
    def: &CardDef,
) -> bool {
    if def.id == CardId::EstelleReflectionPrism
        && arena
            .reflection_prisms
            .iter()
            .any(|p| p.owner_team == side && p.remaining > 1.2 && p.pos.distance(caster.pos) < 320.0)
    {
        return true;
    }
    if def.id == CardId::EstelleMine
        && arena
            .stealth_mines
            .iter()
            .any(|m| m.owner_team == side && m.pos.distance(caster.pos) < 160.0)
    {
        return true;
    }
    false
}

pub(crate) fn allow_backward_core_projectile(
    arena: &ArenaState,
    def: &CardDef,
    fwd: f32,
    core_danger: bool,
) -> bool {
    def.id == CardId::EstelleStunBolts && (core_danger || arena.core.vel.x * fwd < -160.0)
}

pub(crate) fn has_aligned_core_setup(
    arena: &ArenaState,
    side: TeamSide,
    caster_pos: Vec2,
    def: &CardDef,
) -> bool {
    def.id == CardId::EstelleChargedShot
        && find_prism_bank_aim(arena, side, caster_pos, arena.core.pos).is_some()
}

pub(crate) fn score_core_candidate(ctx: &CoreScoreCtx, def: &CardDef) -> Option<f32> {
    if def.id == CardId::EstelleReflectionPrism {
        if ctx.dist_core < 460.0
            && ray_segment_clear_of_enemies(
                ctx.arena,
                ctx.side.opposite(),
                ctx.caster.pos,
                ctx.arena.core.pos,
                18.0,
            )
        {
            return Some(5.10);
        }
        let has_charged = ctx
            .caster
            .personal_deck
            .hand
            .iter()
            .any(|c| matches!(c.id, CardId::EstelleChargedShot | CardId::EstelleWarpShot))
            || ctx.caster.stamina >= 28.0;
        return Some(if ctx.dist_core < 980.0 && (has_charged || ctx.core_in_offense || ctx.open_goal) {
            8.45
        } else if ctx.dist_core < 980.0 {
            7.80
        } else {
            5.40
        });
    }
    if def.id == CardId::EstelleMarkingShot {
        let core_marked = ctx.arena.core.is_marked_for(ctx.side);
        let has_followup = ctx.caster.personal_deck.hand.iter().any(|c| {
            matches!(
                c.id,
                CardId::EstelleKnockbackBolts | CardId::EstelleStunBolts | CardId::EstelleTrueShot
            )
        });
        return Some(if ctx.dist_core < 615.0 {
            if !core_marked && has_followup {
                9.55
            } else if !core_marked {
                9.05
            } else {
                8.20
            }
        } else {
            5.80
        });
    }
    if def.id == CardId::EstelleStunBolts {
        let threat_core =
            ctx.arena.core.vel.length() > 450.0 && ctx.arena.core.vel.x * ctx.fwd < -160.0;
        return Some(if ctx.dist_core < 615.0 && (ctx.core_danger || threat_core) {
            11.00
        } else {
            4.80
        });
    }
    if def.id == CardId::EstelleKnockbackBolts {
        let core_marked = ctx.arena.core.is_marked_for(ctx.side);
        return Some(if ctx.dist_core < 615.0 {
            if ctx.open_goal || ctx.core_danger {
                10.60
            } else if core_marked || ctx.core_in_offense {
                9.85
            } else {
                9.35
            }
        } else {
            5.80
        });
    }
    if def.id == CardId::EstelleTrueShot {
        let marked_cnt = ctx
            .arena
            .marked_targets_for(ctx.side, ctx.caster.pos)
            .len();
        return Some(if ctx.dist_core < 1800.0 && (ctx.open_goal || ctx.core_danger) {
            10.65 + 0.35 * (marked_cnt as f32).min(3.0)
        } else if ctx.dist_core < 1800.0 && marked_cnt >= 1 {
            10.15 + 0.35 * (marked_cnt as f32).min(3.0)
        } else if ctx.dist_core < 1800.0 {
            9.30
        } else {
            5.80
        });
    }
    if def.id == CardId::EstelleFrigidBeam {
        return Some(if ctx.dist_core < 960.0 {
            if ctx.open_goal || ctx.core_danger {
                10.25
            } else if ctx.core_in_offense {
                9.55
            } else {
                9.05
            }
        } else {
            5.80
        });
    }
    if def.id == CardId::EstelleIceWarp {
        return Some(if ctx.dist_core < 520.0 {
            if ctx.open_goal || ctx.core_danger {
                10.05
            } else if ctx.core_in_offense {
                9.35
            } else {
                8.85
            }
        } else {
            6.10
        });
    }
    if def.id == CardId::EstelleFrostLance {
        return Some(if ctx.dist_core < 290.0 {
            if ctx.open_goal || ctx.core_danger {
                10.35
            } else if ctx.core_in_offense {
                9.55
            } else {
                9.10
            }
        } else {
            5.90
        });
    }
    if def.id == CardId::EstelleFanOfIce {
        return Some(if ctx.dist_core < 1450.0 {
            if ctx.open_goal || ctx.core_danger {
                10.25
            } else if ctx.core_in_offense {
                9.55
            } else {
                8.95
            }
        } else {
            5.80
        });
    }
    if def.id == CardId::EstelleChargedShot {
        let max_d =
            if find_prism_bank_aim(ctx.arena, ctx.side, ctx.caster.pos, ctx.arena.core.pos)
                .is_some()
            {
                1750.0
            } else {
                960.0
            };
        let charge_b = (ctx.take_aim_charge / 100.0).clamp(0.0, 1.0) * 0.65;
        return Some(if ctx.dist_core < max_d {
            if ctx.open_goal || ctx.core_danger {
                10.90 + charge_b
            } else if ctx.core_in_offense {
                10.30 + charge_b
            } else {
                9.85 + charge_b
            }
        } else {
            5.80
        });
    }
    if def.id == CardId::EstelleMine {
        return Some(if ctx.dist_core < 360.0 && ctx.arena.core.pos.x * ctx.fwd < 180.0 {
            9.35
        } else {
            5.40
        });
    }
    if def.id == CardId::EstelleWarpShot {
        let charge_b = (ctx.take_aim_charge / 100.0).clamp(0.0, 1.0) * 0.65;
        return Some(if ctx.dist_core < 1220.0 {
            if ctx.open_goal || ctx.core_danger {
                10.65 + charge_b
            } else if ctx.core_in_offense {
                9.75 + charge_b
            } else {
                9.25 + charge_b
            }
        } else {
            5.80
        });
    }
    None
}

pub(crate) fn max_core_shot_dist(id: CardId) -> Option<f32> {
    match id {
        CardId::EstelleFanOfIce | CardId::EstelleTrueShot => Some(1650.0),
        CardId::EstelleChargedShot | CardId::EstelleFrigidBeam => Some(960.0),
        CardId::EstelleWarpShot => Some(1220.0),
        CardId::EstelleMarkingShot
        | CardId::EstelleKnockbackBolts
        | CardId::EstelleStunBolts => Some(615.0),
        _ => None,
    }
}

pub(crate) fn score_enemy_candidate(
    arena: &ArenaState,
    caster: &StrikerEntity,
    def: &CardDef,
    e: &StrikerEntity,
    take_aim_charge: f32,
    ctx: &EnemyScoreCtx,
) -> Option<Option<f32>> {
    #[allow(unused_variables)]
    let &EnemyScoreCtx {
        enemy,
        dist_e,
        wall_dist,
        stag_pct,
        burn,
        is_imm_ko,
        imm_ko_score,
    } = ctx;
        let chill_stacks = e.status_stacks(StatusKind::Chill);
        let is_frozen = e.has_status(StatusKind::Frozen);
        match def.id {
            CardId::EstelleChargedShot => {
                let reach = if find_prism_bank_aim(arena, caster.team, caster.pos, e.pos).is_some()
                {
                    1750.0
                } else {
                    960.0
                };
                if dist_e > reach {
                    return Some(None);
                }
                if is_imm_ko {
                    return Some(Some(imm_ko_score));
                }
                if take_aim_charge < 45.0 {
                    return Some(None);
                }
                let prism_banked =
                    find_prism_bank_aim(arena, caster.team, caster.pos, e.pos).is_some();
                if !prism_banked
                    && take_aim_charge < 58.0
                    && stag_pct > 0.48
                    && caster.stamina < caster.derived().max_stamina - 4.0
                {
                    return Some(None);
                }
                let charge_bonus = if take_aim_charge >= 99.5 {
                    0.95
                } else {
                    (take_aim_charge / 100.0) * 0.45
                };
                let prism_bonus = if prism_banked { 0.55 } else { 0.0 };
                return Some(Some(8.85 + charge_bonus + prism_bonus + (1.0 - stag_pct) * 0.30));
            }
            CardId::EstelleWarpShot => {
                if dist_e > 1250.0 {
                    return Some(None);
                }
                if is_imm_ko {
                    return Some(Some(imm_ko_score));
                }
                let threaten = arena.strikers.iter().any(|t| {
                    t.team == enemy
                        && !t.is_ko()
                        && !t.is_untargetable()
                        && t.pos.distance(caster.pos) < 200.0
                });
                let hold_thresh = if threaten { 15.0 } else { 30.0 };
                if take_aim_charge < hold_thresh && caster.stamina < caster.derived().max_stamina - 4.0 {
                    return Some(None);
                }
                let charge_bonus = (take_aim_charge / 100.0) * 0.55;
                let peel_bonus = if threaten { 0.55 } else { 0.0 };
                return Some(Some(8.55 + charge_bonus + peel_bonus + (1.0 - stag_pct) * 0.25));
            }
            CardId::EstelleReflectionPrism => {
                if dist_e > 1200.0
                    || (dist_e < 460.0
                        && ray_segment_clear_of_enemies(arena, enemy, caster.pos, e.pos, 18.0))
                {
                    return Some(None);
                }
                let has_prism_near = arena
                    .reflection_prisms
                    .iter()
                    .any(|p| p.owner_team == caster.team && p.remaining > 1.2);
                if has_prism_near {
                    return Some(None);
                }
                let has_charged = caster.personal_deck.hand.iter().any(|c| {
                    matches!(c.id, CardId::EstelleChargedShot | CardId::EstelleWarpShot)
                });
                return Some(Some(if has_charged { 9.28 } else { 8.70 }));
            }
            CardId::EstelleMine => {
                if dist_e > 360.0 {
                    return Some(None);
                }
                let mine_already_near = arena.stealth_mines.iter().any(|m| {
                    m.owner_team == caster.team && m.pos.distance(caster.pos) < 160.0
                });
                if mine_already_near {
                    return Some(None);
                }
                let urgency = if dist_e < 210.0 { 0.40 } else { 0.0 };
                return Some(Some(8.85 + urgency));
            }
            CardId::EstelleFrigidBeam => {
                if dist_e > 960.0 || is_frozen {
                    return Some(None);
                }
                if is_imm_ko {
                    return Some(Some(imm_ko_score));
                }
                let chill_bonus = chill_stacks.min(4.0) * 0.22;
                let freeze_finisher = if chill_stacks >= 3.0 { 0.55 } else { 0.0 };
                return Some(Some(9.05 + chill_bonus + freeze_finisher + (1.0 - stag_pct) * 0.22));
            }
            CardId::EstelleIceWarp => {
                if dist_e > 460.0 {
                    return Some(None);
                }
                if is_imm_ko {
                    return Some(Some(imm_ko_score));
                }
                let close_threat = dist_e < 215.0;
                let chill_bonus = if !is_frozen { chill_stacks.min(4.0) * 0.20 } else { 0.0 };
                let freeze_finisher = if !is_frozen && chill_stacks >= 3.0 { 0.55 } else { 0.0 };
                let bonus = if close_threat { 0.42 } else { 0.10 };
                return Some(Some(9.02 + bonus + chill_bonus + freeze_finisher));
            }
            CardId::EstelleFanOfIce => {
                if dist_e > 1650.0 {
                    return Some(None);
                }
                if is_imm_ko {
                    return Some(Some(imm_ko_score));
                }
                let cluster = arena
                    .strikers
                    .iter()
                    .filter(|o| o.team == enemy && !o.is_ko() && o.pos.distance(e.pos) < 220.0)
                    .count();
                let chill_bonus = if !is_frozen && chill_stacks >= 1.0 { 0.35 } else { 0.0 };
                let cluster_bonus = if cluster >= 2 { 0.45 } else { 0.0 };
                return Some(Some(9.20 + chill_bonus + cluster_bonus + (1.0 - stag_pct) * 0.25));
            }
            CardId::EstelleFrostLance => {
                if dist_e > 290.0 {
                    return Some(None);
                }
                if is_frozen {
                    return Some(Some(10.55 + if wall_dist < 220.0 { 0.45 } else { 0.0 }));
                }
                if is_imm_ko {
                    return Some(Some(imm_ko_score));
                }
                if dist_e <= 205.0 {
                    return Some(Some(8.98 + if wall_dist < 180.0 { 0.28 } else { 0.0 }));
                }
                return Some(Some(7.40));
            }
            CardId::EstelleMarkingShot => {
                if dist_e > 640.0 {
                    return Some(None);
                }
                if is_imm_ko {
                    return Some(Some(imm_ko_score));
                }
                let is_marked = e.has_status(StatusKind::Marked);
                let has_mark_followup = caster.personal_deck.hand.iter().any(|c| {
                    matches!(
                        c.id,
                        CardId::EstelleKnockbackBolts
                            | CardId::EstelleStunBolts
                            | CardId::EstelleTrueShot
                    )
                });
                if !is_marked {
                    let bonus = if has_mark_followup { 0.65 } else { 0.15 };
                    return Some(Some(9.20 + bonus));
                }
                return Some(Some(8.10));
            }
            CardId::EstelleKnockbackBolts => {
                if dist_e > 640.0 {
                    return Some(None);
                }
                if is_imm_ko {
                    return Some(Some(imm_ko_score));
                }
                let is_marked = e.has_status(StatusKind::Marked);
                let wall_bonus = if wall_dist < 230.0 { 0.30 } else { 0.0 };
                if is_marked {
                    return Some(Some(9.38 + wall_bonus + (1.0 - stag_pct) * 0.22));
                }
                return Some(Some(7.95 + wall_bonus));
            }
            CardId::EstelleStunBolts => {
                if dist_e > 640.0 {
                    return Some(None);
                }
                if is_imm_ko {
                    return Some(Some(imm_ko_score));
                }
                let is_marked = e.has_status(StatusKind::Marked);
                let wall_bonus = if wall_dist < 230.0 { 0.30 } else { 0.0 };
                if is_marked {
                    return Some(Some(9.58 + wall_bonus + (1.0 - stag_pct) * 0.25));
                }
                return Some(Some(8.05 + wall_bonus));
            }
            CardId::EstelleTrueShot => {
                if dist_e > 1800.0 {
                    return Some(None);
                }
                if is_imm_ko {
                    return Some(Some(imm_ko_score));
                }
                let marked_cnt = arena.marked_targets_for(caster.team, caster.pos).len();
                if marked_cnt == 0 {
                    return Some(Some(8.15));
                }
                let mark_bonus = 0.50 * (marked_cnt as f32).min(3.0);
                return Some(Some(9.25 + mark_bonus + (1.0 - stag_pct) * 0.25));
            }
            _ => {}
        }

    None
}

pub(crate) fn execute_custom_effect(
    arena: &mut ArenaState,
    ctx: &CastExecCtx,
    effect: CardEffect,
    events: &mut Vec<SimEvent>,
) -> Option<CardEffect> {
    #[allow(unused_variables)]
    let &CastExecCtx {
        side,
        slot,
        caster_idx,
        caster_pos,
        raw_t,
        pred_t,
        cast_dir,
        mob_mult,
        fwd,
        own_goal,
        target,
        aim_override,
        is_lab_call,
        card_id,
        active_take_aim,
        step_num,
        radius: _,
    } = ctx;
    match effect {
            CardEffect::WarpChargedShot {
                warp_range,
                beam_range,
                beam_half_width,
                damage,
                knockback,
                core_speed,
                aim_windup,
            } => {
                let max_warp = warp_range * mob_mult;
                let nearest_threat = arena
                    .strikers
                    .iter()
                    .filter(|e| e.team != side && !e.is_ko() && !e.is_untargetable())
                    .map(|e| (e.pos, e.pos.distance(caster_pos)))
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                let desired_dest = if is_lab_call {
                    let delta = pred_t - caster_pos;
                    if delta.length() > 24.0 {
                        caster_pos + delta.normalize() * (max_warp * 0.78).min(delta.length() * 0.65)
                    } else {
                        caster_pos + Vec2::new(fwd * max_warp * 0.75, 0.0)
                    }
                } else if let Some((t_pos, _)) = nearest_threat.filter(|(_, d)| *d < 175.0) {
                    let away = (caster_pos - t_pos).normalize_or(Vec2::new(-fwd, 0.0));
                    caster_pos + (away * 0.75 + Vec2::new(-fwd * 0.25, 0.0)).normalize_or(away) * max_warp
                } else if let Some(prism_dest) = arena
                    .reflection_prisms
                    .iter()
                    .filter(|p| p.owner_team == side && p.remaining > 0.8)
                    .filter_map(|p| {
                        let r_goal = (pred_t - p.pos).normalize_or(p.out_dir);
                        let i_ideal = (r_goal
                            - 2.0 * r_goal.dot(p.facet_normal) * p.facet_normal)
                            .normalize_or(Vec2::new(fwd, 0.0));
                        let pocket = p.pos - i_ideal * 190.0;
                        if pocket.distance(caster_pos) <= max_warp * 1.15
                            && (pred_t - p.pos).x * fwd >= -60.0
                        {
                            Some(pocket)
                        } else {
                            None
                        }
                    })
                    .next()
                {
                    let delta = prism_dest - caster_pos;
                    if delta.length() > max_warp {
                        caster_pos + delta.normalize_or(Vec2::new(fwd, 0.0)) * max_warp
                    } else {
                        prism_dest
                    }
                } else {
                    let to_t = (raw_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                    let flank_y = if caster_pos.y >= 0.0 { -1.0 } else { 1.0 };
                    let ideal = if raw_t.distance(caster_pos) < 340.0 {
                        caster_pos + Vec2::new(-to_t.x * 0.45, flank_y * 0.88).normalize() * (max_warp * 0.85)
                    } else {
                        caster_pos + (to_t * 0.72 + Vec2::new(0.0, flank_y * 0.68)).normalize() * (max_warp * 0.85)
                    };
                    let delta = ideal - caster_pos;
                    if delta.length() > max_warp {
                        caster_pos + delta.normalize() * max_warp
                    } else {
                        ideal
                    }
                };
                let max_x_fwd = if slot == RoleSlot::Goalie && !is_lab_call {
                    -185.0
                } else {
                    ARENA_HALF_W - 44.0
                };
                let dest = Vec2::new(
                    (desired_dest.x * fwd).clamp(-ARENA_HALF_W + 44.0, max_x_fwd) * fwd,
                    desired_dest.y.clamp(-ARENA_HALF_H + 44.0, ARENA_HALF_H - 44.0),
                );
                arena.beams.push(BeamFlash {
                    from: caster_pos,
                    to: dest,
                    width: 22.0,
                    team: side,
                    style: BeamStyle::BlinkTrace,
                    card_id: Some(card_id),
                    remaining: 0.28,
                    max_duration: 0.28,
                });
                arena.strikers[caster_idx].pos = dest;
                let bank_pt = if !is_lab_call {
                    find_prism_bank_aim(arena, side, dest, pred_t)
                } else {
                    None
                };
                let shoot_dir = (bank_pt.unwrap_or(pred_t) - dest).normalize_or(Vec2::new(fwd, 0.0));
                arena.strikers[caster_idx].facing = shoot_dir;
                arena.strikers[caster_idx].pending_landing_shot = Some(PendingLandingShot {
                    remaining_aim: aim_windup,
                    total_aim: aim_windup,
                    target,
                    aim_dir: shoot_dir,
                    range: beam_range,
                    half_width: beam_half_width,
                    damage,
                    knockback,
                    core_speed,
                    take_aim_charge: active_take_aim,
                });
            }
            CardEffect::SpawnReflectionPrism {
                max_cast_range,
                radius,
                duration,
            } => {
                let raw_dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                let dest_raw = if is_lab_call {
                    if pred_t.distance(caster_pos) <= max_cast_range
                        && pred_t.distance(caster_pos) >= 95.0
                    {
                        pred_t
                    } else {
                        caster_pos + raw_dir * (max_cast_range * 0.58)
                    }
                } else {
                    let enemy_goalie_y = arena
                        .striker_index(side.opposite(), RoleSlot::Goalie)
                        .map(|i| arena.strikers[i].pos.y)
                        .unwrap_or(0.0);
                    let wing_sign = if enemy_goalie_y >= 0.0 { -1.0 } else { 1.0 };
                    let perp = Vec2::new(-raw_dir.y, raw_dir.x);
                    let along = pred_t.distance(caster_pos).clamp(140.0, max_cast_range * 0.65);
                    caster_pos + raw_dir * along + perp * (150.0 * wing_sign)
                };
                let dest = Vec2::new(
                    dest_raw.x.clamp(-ARENA_HALF_W + 70.0, ARENA_HALF_W - 70.0),
                    dest_raw.y.clamp(-ARENA_HALF_H + 65.0, ARENA_HALF_H - 65.0),
                );
                let u_in = (dest - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                let goal_pt = Vec2::new(fwd * (ARENA_HALF_W - 60.0), 0.0);
                let mut u_out = if !is_lab_call && pred_t.distance(dest) > 75.0 {
                    (pred_t - dest).normalize_or((goal_pt - dest).normalize_or(u_in))
                } else {
                    (goal_pt - dest).normalize_or(u_in)
                };
                if u_in.dot(u_out) > 0.92 {
                    let sign = if dest.y >= 0.0 { -1.0 } else { 1.0 };
                    let ang = u_in.y.atan2(u_in.x) + sign * 0.66;
                    u_out = Vec2::new(ang.cos(), ang.sin());
                }
                let facet_normal = (u_out - u_in).normalize_or(Vec2::new(-u_in.y, u_in.x));
                let friendly_prisms: Vec<u32> = arena
                    .reflection_prisms
                    .iter()
                    .filter(|p| p.owner_team == side)
                    .map(|p| p.id)
                    .collect();
                if friendly_prisms.len() >= 2 {
                    let drop_id = friendly_prisms[0];
                    arena.reflection_prisms.retain(|p| p.id != drop_id);
                }
                let pid = arena.alloc_id();
                arena.reflection_prisms.push(ReflectionPrism {
                    id: pid,
                    owner_team: side,
                    owner_slot: slot,
                    pos: dest,
                    facet_normal,
                    out_dir: u_out,
                    radius,
                    remaining: duration,
                    max_duration: duration,
                });
                arena.beams.push(BeamFlash {
                    from: dest,
                    to: dest,
                    width: radius * 2.2,
                    team: side,
                    style: BeamStyle::ShockRing,
                    card_id: Some(card_id),
                    remaining: 0.24,
                    max_duration: 0.24,
                });
            }
            CardEffect::SpawnStealthMine {
                max_cast_range,
                trigger_radius,
                blast_radius,
                stealth_fade_secs,
                duration,
                damage,
                knockback,
                core_speed,
            } => {
                let dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                let raw_dist = caster_pos.distance(pred_t);
                let dest_raw = if raw_dist <= max_cast_range {
                    pred_t
                } else {
                    caster_pos + dir * max_cast_range
                };
                let dest = Vec2::new(
                    dest_raw.x.clamp(-ARENA_HALF_W + 48.0, ARENA_HALF_W - 48.0),
                    dest_raw.y.clamp(-ARENA_HALF_H + 48.0, ARENA_HALF_H - 48.0),
                );
                let friendly_mines: Vec<u32> = arena
                    .stealth_mines
                    .iter()
                    .filter(|m| m.owner_team == side)
                    .map(|m| m.id)
                    .collect();
                if friendly_mines.len() >= 3 {
                    let drop_id = friendly_mines[0];
                    arena.stealth_mines.retain(|m| m.id != drop_id);
                }
                let mid = arena.alloc_id();
                arena.stealth_mines.push(StealthMine {
                    id: mid,
                    owner_team: side,
                    owner_slot: slot,
                    pos: dest,
                    trigger_radius,
                    blast_radius,
                    damage,
                    knockback,
                    core_speed,
                    elapsed: 0.0,
                    stealth_fade_secs,
                    remaining: duration,
                });
                arena.beams.push(BeamFlash {
                    from: dest,
                    to: dest,
                    width: trigger_radius * 2.0,
                    team: side,
                    style: BeamStyle::ShockRing,
                    card_id: Some(card_id),
                    remaining: 0.22,
                    max_duration: 0.22,
                });
            }
            CardEffect::IceDualWarp {
                warp_range,
                aoe_radius,
                damage,
                knockback,
                core_speed,
                chill_stacks,
            } => {
                let face_dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                physics::execute_melee_with_mod(
                    arena,
                    caster_idx,
                    face_dir,
                    aoe_radius,
                    aoe_radius,
                    damage,
                    knockback,
                    core_speed,
                    true,
                    StrikeMod {
                        chill_on_hit: chill_stacks,
                        ..Default::default()
                    },
                    step_num,
                    events,
                );
                arena.beams.push(BeamFlash {
                    from: caster_pos,
                    to: caster_pos,
                    width: aoe_radius * 2.0,
                    team: side,
                    style: BeamStyle::ShockRing,
                    card_id: Some(card_id),
                    remaining: 0.26,
                    max_duration: 0.26,
                });

                let max_warp = warp_range * mob_mult;
                let ideal = if target == MoveTarget::Core {
                    let shot_dir =
                        choose_best_core_shot_dir(arena, side, slot, arena.core.pos, own_goal);
                    raw_t - shot_dir * 85.0
                } else {
                    raw_t
                };
                let delta = ideal - caster_pos;
                let dest_raw = if delta.length() > max_warp {
                    caster_pos + delta.normalize_or(face_dir) * max_warp
                } else {
                    ideal
                };
                let max_x_fwd = if slot == RoleSlot::Goalie && !is_lab_call {
                    -185.0
                } else {
                    ARENA_HALF_W - 44.0
                };
                let dest = Vec2::new(
                    (dest_raw.x * fwd).clamp(-ARENA_HALF_W + 44.0, max_x_fwd) * fwd,
                    dest_raw.y.clamp(-ARENA_HALF_H + 44.0, ARENA_HALF_H - 44.0),
                );
                arena.beams.push(BeamFlash {
                    from: caster_pos,
                    to: dest,
                    width: 22.0,
                    team: side,
                    style: BeamStyle::BlinkTrace,
                    card_id: Some(card_id),
                    remaining: 0.26,
                    max_duration: 0.26,
                });
                arena.strikers[caster_idx].pos = dest;
                let land_dir = (dest - caster_pos).normalize_or(face_dir);
                physics::execute_melee_with_mod(
                    arena,
                    caster_idx,
                    land_dir,
                    aoe_radius,
                    aoe_radius,
                    damage,
                    knockback,
                    core_speed,
                    true,
                    StrikeMod {
                        chill_on_hit: chill_stacks,
                        ..Default::default()
                    },
                    step_num,
                    events,
                );
                arena.beams.push(BeamFlash {
                    from: dest,
                    to: dest,
                    width: aoe_radius * 2.0,
                    team: side,
                    style: BeamStyle::ShockRing,
                    card_id: Some(card_id),
                    remaining: 0.28,
                    max_duration: 0.28,
                });
            }
            CardEffect::FanOfIceVolley {
                waves,
                shards_per_wave,
                wave_interval,
                spread_rad,
                speed,
                radius,
                lifetime,
                damage,
                knockback,
                core_speed,
                chill_stacks,
            } => {
                let base_dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                let origin = caster_pos + base_dir * 32.0;
                let base_angle = base_dir.y.atan2(base_dir.x);
                let n = shards_per_wave.max(1);
                for w in 0..waves.max(1) {
                    for k in 0..n {
                        let offset = if n == 1 {
                            0.0
                        } else {
                            (k as f32 - (n - 1) as f32 * 0.5) * (spread_rad / (n - 1) as f32)
                        };
                        if w == 0 {
                            let ang = base_angle + offset;
                            let dir = Vec2::new(ang.cos(), ang.sin());
                            let id = arena.alloc_id();
                            arena.projectiles.push(Projectile {
                                id,
                                card_id,
                                owner_team: side,
                                owner_slot: slot,
                                pos: origin,
                                vel: dir * speed,
                                radius,
                                remaining: lifetime,
                                damage,
                                knockback,
                                core_speed,
                                pierce_players: false,
                                slow_on_hit: false,
                                spin_overcharge: false,
                                refund_stam_on_core: 0.0,
                                homing_strength: 0.0,
                                ally_shield_on_pass: 0.0,
                                chill_stacks,
                                apply_shrunk_hex: false,
                                burn_stacks: 0.0,
                                curve_spin: 0.0,
                                explode_radius: 0.0,
                                combust_on_hit: false,
                                empowered_snipe: false,
                                apply_mark_duration: 0.0,
                                seeks_marked: false,
                                assigned_mark_target: None,
                                stun_duration: 0.0,
                                stop_core_dead: false,
                                pierce_core: false,
                                hit_core: false,
                                curse_on_hit: 0,
                                ally_empower_on_pass: 0,
                                direct_seek_slot: None,
                                split_wall_ids: Vec::new(),
                                buffed_allies: Vec::new(),
                                hit_enemies: Vec::new(),
                            });
                        } else {
                            arena.strikers[caster_idx]
                                .pending_burst_shots
                                .push(PendingBurstShot {
                                    delay: w as f32 * wave_interval,
                                    card_id,
                                    target,
                                    base_dir,
                                    angle_offset: offset,
                                    speed,
                                    radius,
                                    lifetime,
                                    damage,
                                    knockback,
                                    core_speed,
                                    pierce_players: false,
                                    slow_on_hit: false,
                                    burn_stacks: 0.0,
                                    chill_stacks,
                                    apply_shrunk_hex: false,
                                    homing_strength: 0.0,
                                    ally_shield_on_pass: 0.0,
                                    curve_spin: 0.0,
                                    explode_radius: 0.0,
                                    combust_on_hit: false,
                                    lateral_offset: 0.0,
                                    ignore_airborne_cancel: false,
                                    seeks_marked: false,
                                    assigned_mark_target: None,
                                    stun_duration: 0.0,
                                    stop_core_dead: false,
                                    curse_on_hit: 0,
                                    ally_empower_on_pass: 0,
                                    direct_seek_slot: None,
                                });
                        }
                    }
                }
            }
            CardEffect::FrostLanceStab {
                range,
                half_width,
                damage,
                knockback,
                frozen_knockback,
                core_speed,
            } => {
                let dir = if slot == RoleSlot::Goalie && target == MoveTarget::Core {
                    cast_dir
                } else {
                    (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
                };
                physics::execute_frost_lance_stab(
                    arena,
                    caster_idx,
                    card_id,
                    dir,
                    range,
                    half_width,
                    damage,
                    knockback,
                    frozen_knockback,
                    core_speed,
                    step_num,
                    events,
                );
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
                let dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                let id = arena.alloc_id();
                arena.projectiles.push(Projectile {
                    id,
                    card_id,
                    owner_team: side,
                    owner_slot: slot,
                    pos: caster_pos + dir * 32.0,
                    vel: dir * speed,
                    radius,
                    remaining: lifetime,
                    damage,
                    knockback,
                    core_speed,
                    pierce_players: false,
                    slow_on_hit: false,
                    spin_overcharge: false,
                    refund_stam_on_core: 0.0,
                    homing_strength: 0.0,
                    ally_shield_on_pass: 0.0,
                    chill_stacks: 0.0,
                    apply_shrunk_hex: false,
                    burn_stacks: 0.0,
                    curve_spin: 0.0,
                    explode_radius: 0.0,
                    combust_on_hit: false,
                    empowered_snipe: false,
                    apply_mark_duration: mark_duration,
                    seeks_marked: false,
                    assigned_mark_target: None,
                    stun_duration: 0.0,
                    stop_core_dead: false,
                    pierce_core: false,
                    hit_core: false,
                    curse_on_hit: 0,
                    ally_empower_on_pass: 0,
                    direct_seek_slot: None,
                    split_wall_ids: Vec::new(),
                    buffed_allies: Vec::new(),
                    hit_enemies: Vec::new(),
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
                let marked = arena.marked_targets_for(side, caster_pos);
                let base_dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                let first_mt = marked.first().copied();
                let first_dir = if let Some((_, mt_pos)) = first_mt {
                    (mt_pos - caster_pos).normalize_or(base_dir)
                } else {
                    base_dir
                };
                arena.strikers[caster_idx].facing = first_dir;
                let id = arena.alloc_id();
                arena.projectiles.push(Projectile {
                    id,
                    card_id,
                    owner_team: side,
                    owner_slot: slot,
                    pos: caster_pos + first_dir * 30.0,
                    vel: first_dir * speed,
                    radius,
                    remaining: lifetime,
                    damage,
                    knockback,
                    core_speed,
                    pierce_players: false,
                    slow_on_hit: false,
                    spin_overcharge: false,
                    refund_stam_on_core: 0.0,
                    homing_strength: 11.0,
                    ally_shield_on_pass: 0.0,
                    chill_stacks: 0.0,
                    apply_shrunk_hex: false,
                    burn_stacks: 0.0,
                    curve_spin: 0.0,
                    explode_radius: 0.0,
                    combust_on_hit: false,
                    empowered_snipe: false,
                    apply_mark_duration: 0.0,
                    seeks_marked: true,
                    assigned_mark_target: first_mt.map(|(mt, _)| mt),
                    stun_duration,
                    stop_core_dead,
                    pierce_core: false,
                    hit_core: false,
                    curse_on_hit: 0,
                    ally_empower_on_pass: 0,
                    direct_seek_slot: None,
                    split_wall_ids: Vec::new(),
                    buffed_allies: Vec::new(),
                    hit_enemies: Vec::new(),
                });
                for i in 1..count {
                    let assigned_mt = (!marked.is_empty()).then(|| marked[i as usize % marked.len()].0);
                    arena.strikers[caster_idx]
                        .pending_burst_shots
                        .push(PendingBurstShot {
                            delay: i as f32 * burst_interval.max(0.06),
                            card_id,
                            target,
                            base_dir,
                            angle_offset: 0.0,
                            speed,
                            radius,
                            lifetime,
                            damage,
                            knockback,
                            core_speed,
                            pierce_players: false,
                            slow_on_hit: false,
                            burn_stacks: 0.0,
                            chill_stacks: 0.0,
                            apply_shrunk_hex: false,
                            homing_strength: 11.0,
                            ally_shield_on_pass: 0.0,
                            curve_spin: 0.0,
                            explode_radius: 0.0,
                            combust_on_hit: false,
                            lateral_offset: 0.0,
                            ignore_airborne_cancel: false,
                            seeks_marked: true,
                            assigned_mark_target: assigned_mt,
                            stun_duration,
                            stop_core_dead,
                            curse_on_hit: 0,
                            ally_empower_on_pass: 0,
                            direct_seek_slot: None,
                        });
                }
            }
            CardEffect::TrueShotVolley {
                speed,
                radius,
                lifetime,
                damage,
                knockback,
                core_speed,
            } => {
                let marked = arena.marked_targets_for(side, caster_pos);
                let base_dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                if marked.is_empty() {
                    let id = arena.alloc_id();
                    arena.projectiles.push(Projectile {
                        id,
                        card_id,
                        owner_team: side,
                        owner_slot: slot,
                        pos: caster_pos + base_dir * 34.0,
                        vel: base_dir * speed,
                        radius,
                        remaining: lifetime,
                        damage,
                        knockback,
                        core_speed,
                        pierce_players: true,
                        slow_on_hit: false,
                        spin_overcharge: false,
                        refund_stam_on_core: 0.0,
                        homing_strength: 7.0,
                        ally_shield_on_pass: 0.0,
                        chill_stacks: 0.0,
                        apply_shrunk_hex: false,
                        burn_stacks: 0.0,
                        curve_spin: 0.0,
                        explode_radius: 0.0,
                        combust_on_hit: false,
                        empowered_snipe: false,
                        apply_mark_duration: 0.0,
                        seeks_marked: true,
                        assigned_mark_target: None,
                        stun_duration: 0.0,
                        stop_core_dead: false,
                        pierce_core: true,
                        hit_core: false,
                        curse_on_hit: 0,
                        ally_empower_on_pass: 0,
                        direct_seek_slot: None,
                        split_wall_ids: Vec::new(),
                        buffed_allies: Vec::new(),
                        hit_enemies: Vec::new(),
                    });
                } else {
                    for (mt_id, mt_pos) in marked {
                        let shot_dir = (mt_pos - caster_pos).normalize_or(base_dir);
                        let id = arena.alloc_id();
                        arena.projectiles.push(Projectile {
                            id,
                            card_id,
                            owner_team: side,
                            owner_slot: slot,
                            pos: caster_pos + shot_dir * 34.0,
                            vel: shot_dir * speed,
                            radius,
                            remaining: lifetime,
                            damage,
                            knockback,
                            core_speed,
                            pierce_players: true,
                            slow_on_hit: false,
                            spin_overcharge: false,
                            refund_stam_on_core: 0.0,
                            homing_strength: 7.0,
                            ally_shield_on_pass: 0.0,
                            chill_stacks: 0.0,
                            apply_shrunk_hex: false,
                            burn_stacks: 0.0,
                            curve_spin: 0.0,
                            explode_radius: 0.0,
                            combust_on_hit: false,
                            empowered_snipe: false,
                            apply_mark_duration: 0.0,
                            seeks_marked: true,
                            assigned_mark_target: Some(mt_id),
                            stun_duration: 0.0,
                            stop_core_dead: false,
                            pierce_core: true,
                            hit_core: false,
                            curse_on_hit: 0,
                            ally_empower_on_pass: 0,
                            direct_seek_slot: None,
                            split_wall_ids: Vec::new(),
                            buffed_allies: Vec::new(),
                            hit_enemies: Vec::new(),
                        });
                    }
                }
            }
        other => return Some(other),
    }
    None
}
