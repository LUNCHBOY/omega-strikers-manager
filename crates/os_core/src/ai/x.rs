#[allow(unused_imports)]
use glam::Vec2;

#[allow(unused_imports)]
use super::{nearest_ko_wall_dir, CastExecCtx, CoreScoreCtx, DeckPacingCtx, EnemyScoreCtx};
#[allow(unused_imports)]
use crate::arena::{ArenaState, SimEvent, StrikerEntity};
#[allow(unused_imports)]
use crate::cards::{CardDef, CardEffect, CardId, MoveTag};
#[allow(unused_imports)]
use crate::match_sim::effective_stamina_cost_in_arena;
#[allow(unused_imports)]
use crate::stats::{FocusOrder, RoleSlot, StatusKind, TeamSide};

pub(crate) fn is_signature_special(id: CardId) -> bool {
    matches!(
        id,
        CardId::XBloodGod | CardId::XSlayer | CardId::XIronWall
    )
}

pub(crate) fn is_brawl_card(id: CardId) -> bool {
    matches!(
        id,
        CardId::XFuriousPunch
            | CardId::BellRinger
            | CardId::XBullLunge
            | CardId::XChainWhip
            | CardId::XDeathringer
            | CardId::XDeathcharge
            | CardId::XPull
            | CardId::XPound
            | CardId::XLeap
    )
}

pub(crate) fn prefers_ko_flank(s: &StrikerEntity) -> bool {
    if s.role == RoleSlot::Goalie {
        return false;
    }
    let has_iron_wall = s
        .personal_deck
        .hand
        .iter()
        .chain(s.personal_deck.draw_pile.iter())
        .chain(s.personal_deck.discard_pile.iter())
        .any(|c| c.id == CardId::XIronWall);
    if !has_iron_wall {
        return true;
    }
    let stag_pct = s.stagger / s.derived().max_stagger.max(1.0);
    stag_pct >= 0.55 || s.giant_growth_timer > 0.1 || s.status_stacks(StatusKind::Unbreakable) >= 1.0
}

pub(crate) fn default_focus_order(role: RoleSlot) -> Option<FocusOrder> {
    (role != RoleSlot::Goalie).then_some(FocusOrder::Balanced)
}

pub(crate) fn leap_apex_height(card_id: CardId) -> Option<f32> {
    (card_id == CardId::XLeap).then_some(112.0)
}

pub(crate) fn should_hold_for_combo(
    ctx: &DeckPacingCtx,
    def: &CardDef,
    eff_cost: f32,
    score: f32,
) -> bool {
    let caster = &ctx.arena.strikers[ctx.striker_idx];
    if ctx.inf_stam || score >= 11.2 {
        return false;
    }
    // Iron Brawler: if X holds Pull and can pull a mid-range enemy into point-blank Pound sweetspot first, hold Pound unless Core/open-goal urgency overrides
    if def.id == CardId::XPound
        && score < 8.20
        && ctx.arena.core.pos.distance(caster.pos) > 460.0
    {
        let has_pull = ctx.hand_snapshot.iter().any(|c| c.id == CardId::XPull);
        if has_pull && ctx.cur_stam >= eff_cost + 10.0 {
            let any_close = ctx.arena.strikers.iter().any(|e| {
                e.team != caster.team && !e.is_ko() && e.pos.distance(caster.pos) <= 132.0
            });
            let any_mid = ctx.arena.strikers.iter().any(|e| {
                e.team != caster.team
                    && !e.is_ko()
                    && (135.0..=255.0).contains(&e.pos.distance(caster.pos))
            });
            if !any_close && any_mid {
                return true;
            }
        }
    }
    false
}

pub(crate) fn score_untargeted(
    arena: &ArenaState,
    side: TeamSide,
    enemy: TeamSide,
    _slot: RoleSlot,
    caster: &StrikerEntity,
    def: &CardDef,
) -> Option<Option<f32>> {
    let near_play = arena
        .strikers
        .iter()
        .any(|e| e.team == enemy && !e.is_ko() && e.pos.distance(caster.pos) < 360.0)
        || caster.pos.distance(arena.core.pos) < 340.0;
    match def.id {
        CardId::XBloodGod => {
            if caster.role == RoleSlot::Goalie && arena.core.pos.x * side.forward_x() < 120.0 {
                return Some(None);
            }
            if !near_play {
                return Some(None);
            }
            let max_stag = caster.derived().max_stagger.max(1.0);
            let hp_pct = caster.stagger / max_stag;
            let wall_dist = nearest_ko_wall_dir(caster.pos).1;
            if hp_pct < 0.85 || wall_dist < 220.0 {
                return Some(None);
            }
            if caster.stamina <= 28.0 || caster.personal_deck.hand.len() <= 2 {
                Some(Some(9.85))
            } else {
                Some(None)
            }
        }
        CardId::XSlayer => {
            if !arena.infinite_stamina_sandbox && caster.slayer_stacks == 0 {
                return Some(None);
            }
            let wants_refresh = caster.headhunter_buff_timer <= 1.2
                || (caster.slayer_stacks as f32) > caster.headhunter_buff_stacks + 0.5;
            if !near_play || !wants_refresh {
                return Some(None);
            }
            let ko_bonus = (caster.slayer_stacks.min(5) as f32) * 0.25;
            Some(Some(9.55 + ko_bonus))
        }
        CardId::XIronWall => {
            let stacks = caster.status_stacks(StatusKind::Unbreakable);
            let stag_pct = caster.stagger / caster.derived().max_stagger.max(1.0);
            if caster.giant_growth_timer > 1.5
                || !near_play
                || (caster.stamina < 42.0 && stag_pct >= 0.45)
                || (arena.core.pos.x * side.forward_x() < -220.0
                    && arena.core.vel.x * side.forward_x() < -150.0)
            {
                return Some(None);
            }
            let enemy_pressure = arena
                .strikers
                .iter()
                .filter(|e| e.team == enemy && !e.is_ko() && e.pos.distance(caster.pos) < 260.0)
                .count() as f32;
            Some(Some(10.25 - stacks * 0.12 + (enemy_pressure * 0.25).min(0.50)))
        }
        _ => {
            let _ = side;
            None
        }
    }
}

pub(crate) fn untargeted_fallback_base(id: CardId) -> Option<f32> {
    match id {
        CardId::XBloodGod => Some(8.2),
        CardId::XSlayer => Some(8.8),
        CardId::XIronWall => Some(9.0),
        _ => None,
    }
}

pub(crate) fn score_core_candidate(ctx: &CoreScoreCtx, def: &CardDef) -> Option<f32> {
    let ko_adv = (ctx
        .arena
        .strikers
        .iter()
        .filter(|e| e.team != ctx.side && e.is_ko())
        .count() as f32)
        .min(2.0)
        * 0.45;
    match def.id {
        CardId::XPull => {
            if ctx.core_danger
                || (ctx.arena.core.vel.x * ctx.fwd < -240.0 && ctx.dist_core <= 225.0)
            {
                Some(10.65)
            } else {
                Some(3.20)
            }
        }
        CardId::XPound => {
            if ctx.dist_core < 265.0 {
                Some(if ctx.core_danger || ctx.open_goal {
                    11.85
                } else {
                    10.20 + ko_adv
                })
            } else {
                Some(6.40)
            }
        }
        CardId::XLeap => {
            if ctx.dist_core < 400.0 {
                Some(if ctx.core_danger || ctx.open_goal {
                    11.70
                } else {
                    10.05 + ko_adv
                })
            } else {
                Some(6.40)
            }
        }
        CardId::XChainWhip
        | CardId::XDeathringer
        | CardId::XDeathcharge
        | CardId::XFuriousPunch
        | CardId::BellRinger
        | CardId::XBullLunge => {
            if ko_adv > 0.0 && ctx.dist_core < 310.0 && !ctx.open_goal && !ctx.core_danger {
                Some(9.55 + ko_adv)
            } else {
                None
            }
        }
        _ => None,
    }
}

pub(crate) fn custom_offense_core_override(
    ctx: &CoreScoreCtx,
    def: &CardDef,
    core_base: &mut f32,
) -> bool {
    if def.id == CardId::XPull {
        if ctx.open_goal || ctx.arena.core.vel.x * ctx.fwd >= 140.0 {
            *core_base = (*core_base).min(3.20);
        }
        return true;
    }
    false
}

pub(crate) fn should_skip_core_candidate(ctx: &CoreScoreCtx, def: &CardDef) -> bool {
    def.id == CardId::XPull
        && ctx.slot == RoleSlot::Goalie
        && ctx.arena.core.vel.x * ctx.fwd > 20.0
}

pub(crate) fn adjust_core_score_post(ctx: &CoreScoreCtx, def: &CardDef, core_base: &mut f32) {
    if def.id == CardId::XPull && (ctx.open_goal || ctx.arena.core.vel.x * ctx.fwd >= 140.0) {
        *core_base = (*core_base).min(3.20);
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
        wall_dist,
        stag_pct,
        is_imm_ko,
        imm_ko_score,
        ..
    } = ctx;
    let d_cur = caster.derived();
    let missing_hp = (1.0 - (caster.stagger / d_cur.max_stagger.max(1.0)).clamp(0.0, 1.0)).max(0.0);
    let ko_stacks = (caster.slayer_stacks.min(5)) as f32;
    let first_ko_drive = if caster.slayer_stacks == 0 && (stag_pct < 0.55 || wall_dist < 210.0) {
        0.35
    } else {
        0.0
    };

    match def.id {
        CardId::XFuriousPunch => {
            if dist_e > 215.0 {
                return Some(None);
            }
            if is_imm_ko {
                return Some(Some(imm_ko_score));
            }
            let sustain = missing_hp * 1.25;
            let finish = (1.0 - stag_pct) * 0.30;
            Some(Some(9.20 + sustain + finish))
        }
        CardId::BellRinger | CardId::XDeathringer => {
            if dist_e > 168.0 {
                return Some(None);
            }
            if is_imm_ko {
                return Some(Some(imm_ko_score + 0.15 + if def.id == CardId::XDeathringer { first_ko_drive } else { 0.0 }));
            }
            let edge_bonus = if dist_e >= 82.0 { 0.85 } else { 0.0 };
            let rage_bonus = if def.id == CardId::BellRinger {
                missing_hp * 0.45
            } else {
                ko_stacks * 0.12 + first_ko_drive
            };
            Some(Some(8.95 + edge_bonus + rage_bonus + (1.0 - stag_pct) * 0.25))
        }
        CardId::XBullLunge | CardId::XDeathcharge => {
            if caster.role == RoleSlot::Goalie && e.pos.x * caster.team.forward_x() > -340.0 {
                return Some(None);
            }
            let eff_dist = if def.id == CardId::XBullLunge {
                225.0 * (1.0 + 0.65 * missing_hp) * d_cur.mobility_range_mult
            } else {
                225.0 * d_cur.mobility_range_mult
            };
            if dist_e > eff_dist + 45.0 {
                return Some(None);
            }
            let slayer_drive = if def.id == CardId::XDeathcharge { first_ko_drive } else { 0.0 };
            if is_imm_ko || (wall_dist < 220.0 && stag_pct < 0.65) {
                return Some(Some(imm_ko_score + slayer_drive));
            }
            Some(Some(9.05 + slayer_drive + (1.0 - stag_pct) * 0.25))
        }
        CardId::XChainWhip => {
            let eff_range = 245.0 + 38.0 * ko_stacks;
            if dist_e > eff_range + 42.0 {
                return Some(None);
            }
            if is_imm_ko {
                return Some(Some(imm_ko_score + first_ko_drive));
            }
            Some(Some(9.00 + ko_stacks * 0.14 + first_ko_drive + (1.0 - stag_pct) * 0.28))
        }
        CardId::XPull => {
            if dist_e > 265.0
                || (wall_dist < 185.0 && (stag_pct < 0.50 || e.knockback_vel.length() > 140.0))
            {
                return Some(None);
            }
            let unbrk_bonus = if caster.status_stacks(StatusKind::Unbreakable) < 3.0 {
                0.25
            } else {
                0.0
            };
            let holds_pound = caster.personal_deck.hand.iter().any(|c| c.id == CardId::XPound);
            let pound_bonus = if holds_pound { 0.30 } else { 0.0 };
            if dist_e >= 100.0 {
                Some(Some(9.55 + unbrk_bonus + pound_bonus))
            } else {
                Some(Some(9.05 + unbrk_bonus))
            }
        }
        CardId::XPound => {
            if dist_e > 225.0 {
                return Some(None);
            }
            let sweet = dist_e <= 148.0;
            if is_imm_ko && sweet {
                return Some(Some(imm_ko_score + 0.30));
            }
            let unbrk_bonus = if caster.status_stacks(StatusKind::Unbreakable) < 3.0 {
                0.35
            } else {
                0.0
            };
            if sweet {
                Some(Some(10.55 + unbrk_bonus + (1.0 - stag_pct) * 0.30))
            } else if is_imm_ko {
                Some(Some(imm_ko_score))
            } else {
                Some(Some(9.75 + (1.0 - stag_pct) * 0.20))
            }
        }
        CardId::XLeap => {
            if caster.role == RoleSlot::Goalie && e.pos.x * caster.team.forward_x() > -340.0 {
                return Some(None);
            }
            let reach = 285.0 * d_cur.mobility_range_mult + 95.0;
            if dist_e > reach {
                return Some(None);
            }
            let cluster = arena
                .strikers
                .iter()
                .filter(|other| other.team == e.team && !other.is_ko() && other.pos.distance(e.pos) < 125.0)
                .count() as f32;
            Some(Some(9.65 + (cluster - 1.0).max(0.0) * 0.45 + (1.0 - stag_pct) * 0.25))
        }
        _ => None,
    }
}

pub(crate) fn execute_custom_effect(
    arena: &mut ArenaState,
    ctx: &CastExecCtx,
    effect: CardEffect,
    _events: &mut Vec<SimEvent>,
) -> Option<CardEffect> {
    #[allow(unused_variables)]
    let _ = (arena, ctx);
    Some(effect)
}
