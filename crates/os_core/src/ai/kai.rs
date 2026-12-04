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
    IgnitionZone, LeapMotion, PendingBurstShot, PendingLandingShot, Projectile, ReflectionPrism,
    SimEvent, StealthMine, StrikerEntity, TofuDish, ARENA_HALF_H, ARENA_HALF_W,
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

fn ally_pressure_context(
    arena: &ArenaState,
    side: TeamSide,
    caster_role: RoleSlot,
    caster_pos: Vec2,
    radius: f32,
) -> (usize, bool, bool, bool) {
    let mut in_range = 0usize;
    let mut any_under_two = false;
    let mut any_at_two = false;
    let mut goalie_at_two = false;
    for s in &arena.strikers {
        if s.team != side || s.role == caster_role || s.is_ko() || s.has_status(StatusKind::Breakdown) {
            continue;
        }
        let stacks = s.status_stacks(StatusKind::PerformancePressure);
        let rad = s.derived().radius;
        if s.pos.distance(caster_pos) <= radius + rad {
            in_range += 1;
            if stacks >= 2.0 {
                any_at_two = true;
                if s.role == RoleSlot::Goalie {
                    goalie_at_two = true;
                }
            } else {
                any_under_two = true;
            }
        }
    }
    (in_range, any_under_two, any_at_two, goalie_at_two)
}

fn shot_caller_shout_adjustment(
    arena: &ArenaState,
    caster: &crate::arena::StrikerEntity,
    radius: f32,
    is_pure_buff: bool,
) -> f32 {
    if caster.has_status(StatusKind::KingsPlan) {
        return 0.0;
    }
    let (_, any_under_two, any_at_two, goalie_at_two) =
        ally_pressure_context(arena, caster.team, caster.role, caster.pos, radius);
    let mut delta = if any_under_two { 0.25 } else { 0.0 };
    if goalie_at_two {
        delta -= if is_pure_buff { 2.40 } else { 0.55 };
    } else if any_at_two {
        let holds_kings_plan = caster
            .personal_deck
            .hand
            .iter()
            .any(|c| c.id == CardId::KaiKingsPlan);
        delta -= if is_pure_buff {
            if holds_kings_plan { 1.60 } else { 0.35 }
        } else {
            0.25
        };
    }
    delta
}


pub(crate) fn has_aligned_fire_wall(
    arena: &ArenaState,
    side: TeamSide,
    caster_pos: Vec2,
    target_pos: Vec2,
) -> bool {
    let dir = (target_pos - caster_pos).normalize_or(Vec2::ZERO);
    if dir.length_squared() < 1e-4 {
        return false;
    }
    let target_dist = (target_pos - caster_pos).dot(dir);
    arena.fire_walls.iter().any(|w| {
        w.owner_team == side
            && w.remaining > 0.35
            && w.center.distance(caster_pos) < 340.0
            && dir.dot(w.normal) > 0.45
            && target_dist > (w.center - caster_pos).dot(dir)
    })
}


pub(crate) fn is_signature_special(id: CardId) -> bool {
    matches!(id, CardId::KaiInfernus | CardId::KaiSalvo)
}

pub(crate) fn should_hold_for_combo(
    ctx: &DeckPacingCtx,
    def: &CardDef,
    eff_cost: f32,
    score: f32,
) -> bool {
    if ctx.inf_stam {
        return false;
    }
    let caster = &ctx.arena.strikers[ctx.striker_idx];
    let side = caster.team;
    let s_pos = caster.pos;

    // Burn: build Burn stacks with Fire Barrage before Infernus, and avoid freezing hand on 1-stack Burn
    let combust_cost = ctx
        .hand_snapshot
        .iter()
        .filter_map(|c| {
            let d = c.def();
            if d.id == CardId::KaiInfernus {
                let ec = effective_stamina_cost_in_arena(ctx.arena, ctx.striker_idx, &d);
                if ec >= 22.0 { Some(ec) } else { None }
            } else {
                None
            }
        })
        .reduce(f32::min);
    if let Some(c_cost) = combust_cost {
        let best_burn = ctx
            .arena
            .strikers
            .iter()
            .filter(|e| e.team != side && !e.is_ko() && e.pos.distance(s_pos) <= 880.0)
            .filter_map(|e| {
                e.statuses
                    .iter()
                    .find(|st| st.kind == StatusKind::Burn && st.potency >= 0.9 && st.remaining > 0.25)
                    .map(|st| (st.potency, st.remaining))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)));
        if let Some((max_burn, burn_rem)) = best_burn {
            if def.id == CardId::KaiInfernus {
                let has_barrage = ctx.hand_snapshot.iter().any(|c| c.id == CardId::KaiFireBarrage);
                let enemy_in_barrage = ctx
                    .arena
                    .strikers
                    .iter()
                    .any(|e| e.team != side && !e.is_ko() && e.pos.distance(s_pos) <= 760.0);
                if score < 10.70
                    && max_burn < 2.0
                    && has_barrage
                    && enemy_in_barrage
                    && ctx.cur_stam >= eff_cost + 10.0
                {
                    return true;
                }
            } else if score < 9.60 {
                let is_fire_barrage_builder =
                    def.id == CardId::KaiFireBarrage && max_burn < 3.0 && ctx.cur_stam >= c_cost + eff_cost - 3.0;
                if !is_fire_barrage_builder
                    && eff_cost > 12.0
                    && max_burn >= 2.0
                    && ctx.cur_stam >= c_cost - 12.0
                    && ctx.cur_stam < c_cost + eff_cost - 4.0
                {
                    let flight_pad = 0.85;
                    let will_afford_before_burn_ends =
                        ctx.cur_stam + (burn_rem - flight_pad).max(0.0) * ctx.regen_rate >= c_cost;
                    if will_afford_before_burn_ends || ctx.cur_stam >= c_cost - 6.0 {
                        return true;
                    }
                }
            }
        }
    }

    // Sniper: place Fire Wall before Salvo when both are ready and not an open shot
    if def.id == CardId::KaiSalvo && score < 9.50 && !ctx.arena.is_goal_open(side.opposite()) {
        let has_active_wall = ctx.arena.fire_walls.iter().any(|w| {
            w.owner_team == side && w.remaining > 0.6 && w.center.distance(s_pos) < 340.0
        });
        let has_wall_card = ctx.hand_snapshot.iter().any(|c| c.id == CardId::KaiFireWall);
        if !has_active_wall && has_wall_card && ctx.cur_stam >= eff_cost + 24.0 {
            return true;
        }
    }

    // Shot Caller: activate King's Plan BEFORE shouts when teammates are already pressured
    if !caster.has_status(StatusKind::KingsPlan)
        && matches!(
            def.id,
            CardId::KaiPickUpThePace | CardId::KaiCalledShot | CardId::KaiGetOff
        )
        && score < 10.50
        && ctx.hand_snapshot.iter().any(|c| c.id == CardId::KaiKingsPlan)
        && ctx.cur_stam >= eff_cost + 20.0
    {
        let (_, any_under_two, any_at_two, _) =
            ally_pressure_context(ctx.arena, side, caster.role, s_pos, 410.0);
        if any_under_two || any_at_two {
            return true;
        }
    }

    false
}

pub(crate) fn score_untargeted(
    arena: &ArenaState,
    side: TeamSide,
    enemy: TeamSide,
    slot: RoleSlot,
    caster: &StrikerEntity,
    def: &CardDef,
) -> Option<Option<f32>> {
    if def.id == CardId::KaiBlazingPace {
        if caster.blazing_trail_remaining > 0.35 || caster.stamina < 34.0 {
            return Some(None);
        }
        let near_enemy_260 = arena
            .strikers
            .iter()
            .any(|e| e.team == enemy && !e.is_ko() && e.pos.distance(caster.pos) < 260.0);
        let near_core_300 = caster.pos.distance(arena.core.pos) < 300.0;
        if !near_enemy_260 && !near_core_300 {
            return Some(None);
        }
        let close_enemy = arena
            .strikers
            .iter()
            .any(|e| e.team == enemy && !e.is_ko() && e.pos.distance(caster.pos) < 190.0);
        return Some(Some(if close_enemy { 9.15 } else { 8.95 }));
    }
    if def.id == CardId::KaiSprint {
        if caster.has_status(StatusKind::Haste) {
            return Some(None);
        }
        let near_enemy_650 = arena.strikers.iter().any(|e| {
            e.team == enemy
                && !e.is_ko()
                && !e.is_untargetable()
                && e.pos.distance(caster.pos) < 650.0
        });
        let near_core = caster.pos.distance(arena.core.pos) < 650.0;
        if !near_enemy_650 && !near_core {
            return Some(None);
        }
        let close_or_contested = caster.pos.distance(arena.core.pos) < 280.0
            || arena.strikers.iter().any(|e| {
                e.team == enemy
                    && !e.is_ko()
                    && !e.is_untargetable()
                    && e.pos.distance(caster.pos) < 280.0
            });
        return Some(Some(if close_or_contested { 9.10 } else { 8.85 }));
    }
    if def.id == CardId::KaiKingsPlan {
        if caster.has_status(StatusKind::KingsPlan) {
            return Some(None);
        }
        let near_enemy_or_core = caster.pos.distance(arena.core.pos) < 620.0
            || arena.strikers.iter().any(|e| {
                e.team == enemy
                    && !e.is_ko()
                    && !e.is_untargetable()
                    && e.pos.distance(caster.pos) < 620.0
            });
        if !near_enemy_or_core {
            return Some(None);
        }
        let (_, _, any_at_two, _) = ally_pressure_context(arena, side, slot, caster.pos, 410.0);
        return Some(Some(if any_at_two { 9.55 } else { 9.05 }));
    }
    if def.id == CardId::KaiPickUpThePace {
        let kings_plan = caster.has_status(StatusKind::KingsPlan);
        let (in_range, _, _, _) = ally_pressure_context(arena, side, slot, caster.pos, 410.0);
        if caster.has_status(StatusKind::Haste) && (kings_plan || in_range == 0) {
            return Some(None);
        }
        let near_enemy_or_core = caster.pos.distance(arena.core.pos) < 520.0
            || arena.strikers.iter().any(|e| {
                e.team == enemy
                    && !e.is_ko()
                    && !e.is_untargetable()
                    && e.pos.distance(caster.pos) < 520.0
            });
        if in_range == 0 && !near_enemy_or_core {
            return Some(None);
        }
        return Some(Some(8.95_f32 + shot_caller_shout_adjustment(arena, caster, 410.0, true)));
    }
    if def.id == CardId::KaiGetOff {
        return Some(Some(9.05_f32 + shot_caller_shout_adjustment(arena, caster, 260.0, false)));
    }
    None
}

pub(crate) fn untargeted_fallback_base(id: CardId) -> Option<f32> {
    match id {
        CardId::KaiBlazingPace => Some(8.95),
        _ => None,
    }
}

fn is_kai_projectile_card(id: CardId) -> bool {
    matches!(
        id,
        CardId::KaiMarksmanBolt
            | CardId::KaiSalvo
            | CardId::KaiFireBarrage
            | CardId::KaiInfernus
            | CardId::KaiCalledShot
            | CardId::SnapPass
    )
}

fn has_ready_projectile_for_firewall(caster: &StrikerEntity) -> bool {
    let has_proj_in_deck = caster
        .personal_deck
        .hand
        .iter()
        .chain(caster.personal_deck.draw_pile.iter())
        .chain(caster.personal_deck.discard_pile.iter())
        .any(|c| is_kai_projectile_card(c.id));
    if !has_proj_in_deck {
        return true;
    }
    caster
        .personal_deck
        .hand
        .iter()
        .any(|c| is_kai_projectile_card(c.id) && (!c.def().take_aim || c.take_aim_charge >= 55.0))
}

pub(crate) fn veto_core_or_character(
    arena: &ArenaState,
    side: TeamSide,
    caster: &StrikerEntity,
    def: &CardDef,
) -> bool {
    if def.id != CardId::KaiFireWall {
        return false;
    }
    let wall_near = arena
        .fire_walls
        .iter()
        .any(|w| w.owner_team == side && w.remaining > 0.8 && w.center.distance(caster.pos) < 260.0);
    if wall_near {
        return true;
    }
    if !arena.lab_sandbox_mode {
        if !has_ready_projectile_for_firewall(caster) {
            return true;
        }
        if !arena.infinite_stamina_sandbox && caster.stamina < 34.0 {
            return true;
        }
    }
    false
}

pub(crate) fn should_skip_core_candidate(ctx: &CoreScoreCtx, def: &CardDef) -> bool {
    let enemy = ctx.side.opposite();
    def.id == CardId::KaiInfernus
        && !ctx.open_goal
        && !ctx.core_danger
        && ((ctx.caster.personal_deck.hand.iter().any(|c| {
            matches!(
                c.id,
                CardId::KaiFireBarrage | CardId::KaiBlazingPace | CardId::KaiIgnitionZone
            )
        }) && ctx
            .arena
            .strikers
            .iter()
            .any(|e| e.team == enemy && !e.is_ko() && e.pos.distance(ctx.caster.pos) < 780.0))
            || ctx.arena.strikers.iter().any(|e| {
                e.team == enemy
                    && !e.is_ko()
                    && e.status_stacks(StatusKind::Burn) >= 0.9
                    && e.pos.distance(ctx.caster.pos) <= 880.0
            }))
}

pub(crate) fn score_core_candidate(ctx: &CoreScoreCtx, def: &CardDef) -> Option<f32> {
    if def.id == CardId::KaiFireWall {
        let has_follow_up_shot = has_ready_projectile_for_firewall(ctx.caster);
        return Some(if ctx.dist_core < 980.0 && has_follow_up_shot {
            9.05
        } else if ctx.dist_core < 980.0 && (ctx.core_in_offense || ctx.open_goal) {
            8.65
        } else if ctx.dist_core < 980.0 {
            8.20
        } else {
            5.40
        });
    }
    if def.id == CardId::KaiMarksmanBolt {
        return Some(if ctx.dist_core < 1150.0 {
            if ctx.open_goal || ctx.core_danger {
                10.65
            } else if ctx.core_in_offense {
                9.85
            } else {
                9.35
            }
        } else {
            5.80
        });
    }
    if def.id == CardId::KaiSalvo {
        return Some(if ctx.dist_core < 1650.0 {
            if ctx.open_goal || ctx.core_danger {
                10.75
            } else if ctx.core_in_offense {
                9.95
            } else {
                9.45
            }
        } else {
            5.80
        });
    }
    if def.id == CardId::KaiCalledShot {
        return Some(if ctx.dist_core < 950.0 {
            if ctx.open_goal || ctx.core_danger {
                10.45
            } else if ctx.core_in_offense {
                9.75
            } else {
                9.25
            }
        } else {
            5.80
        });
    }
    None
}

pub(crate) fn max_core_shot_dist(id: CardId) -> Option<f32> {
    match id {
        CardId::KaiSalvo => Some(1650.0),
        CardId::KaiMarksmanBolt => Some(1150.0),
        CardId::KaiCalledShot => Some(950.0),
        _ => None,
    }
}

pub(crate) fn adjust_core_score_post(ctx: &CoreScoreCtx, def: &CardDef, core_base: &mut f32) {
    let aligned_wall_core = has_aligned_fire_wall(
        ctx.arena,
        ctx.side,
        ctx.caster.pos,
        ctx.arena.core.pos,
    );
    if aligned_wall_core
        && matches!(
            def.id,
            CardId::KaiMarksmanBolt | CardId::KaiFireBarrage | CardId::KaiSalvo
        )
    {
        *core_base += 0.85;
    }
    if def.id == CardId::KaiCalledShot {
        *core_base += shot_caller_shout_adjustment(ctx.arena, ctx.caster, 380.0, false);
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
        match def.id {
            CardId::KaiInfernus => {
                if dist_e > 880.0 {
                    return Some(None);
                }
                let e_burn_rem = e
                    .statuses
                    .iter()
                    .find(|st| st.kind == StatusKind::Burn && st.potency >= 0.9)
                    .map(|st| st.remaining)
                    .unwrap_or(0.0);
                let has_burn_builder = caster.personal_deck.hand.iter().any(|c| {
                    matches!(
                        c.id,
                        CardId::KaiFireBarrage
                            | CardId::KaiIgnitionZone
                            | CardId::KaiBlazingPace
                    )
                });
                if burn >= 0.9 && e_burn_rem >= (0.20 + dist_e / 1100.0) {
                    let burn_scale = burn.min(5.0) * 0.42;
                    let finish_bonus = (1.0 - stag_pct) * 0.45;
                    let wall_bonus = if wall_dist < 190.0 { 0.35 } else { 0.0 };
                    return Some(Some(9.95 + burn_scale + finish_bonus + wall_bonus));
                }
                if burn >= 0.9
                    && e_burn_rem < 0.35 + dist_e / 1400.0
                    && caster
                        .personal_deck
                        .hand
                        .iter()
                        .any(|c| c.id == CardId::KaiFireBarrage)
                {
                    return Some(None);
                }
                if is_imm_ko {
                    return Some(Some(imm_ko_score));
                }
                if has_burn_builder {
                    return Some(None);
                }
                if dist_e <= 720.0 && (wall_dist < 210.0 || stag_pct < 0.55) {
                    return Some(Some(8.75 + (1.0 - stag_pct) * 0.25));
                }
                return Some(if dist_e <= 720.0 { Some(8.20) } else { None });
            }
            CardId::KaiFireBarrage => {
                let reach = 780.0_f32;
                if dist_e > reach {
                    return Some(None);
                }
                if is_imm_ko {
                    return Some(Some(imm_ko_score));
                }
                let stack_bonus = if burn < 5.0 { 0.28 } else { 0.0 };
                let finish_bonus = (1.0 - stag_pct) * 0.35;
                let prox_bonus = (1.0 - (dist_e / reach).min(1.0)) * 0.08;
                let wall_bonus = if has_aligned_fire_wall(arena, caster.team, caster.pos, e.pos) {
                    0.70
                } else {
                    0.0
                };
                return Some(Some(8.92 + stack_bonus + finish_bonus + prox_bonus + wall_bonus));
            }
            CardId::KaiIgnitionZone => {
                let reach = 510.0_f32;
                if dist_e > reach {
                    return Some(None);
                }
                let zone_already_here = arena.ignition_zones.iter().any(|z| {
                    z.owner_team == caster.team && !z.ignited && z.center.distance(e.pos) < 95.0
                });
                if zone_already_here {
                    return Some(None);
                }
                let cluster = arena
                    .strikers
                    .iter()
                    .filter(|other| {
                        other.team == enemy && !other.is_ko() && other.pos.distance(e.pos) < 130.0
                    })
                    .count();
                let stack_bonus = if burn < 5.0 { 0.24 } else { 0.0 };
                let cluster_bonus = if cluster >= 2 { 0.40 } else { 0.0 };
                return Some(Some(9.04 + stack_bonus + cluster_bonus + (1.0 - stag_pct) * 0.25));
            }
            CardId::KaiFireWall => {
                let reach = 980.0_f32;
                if dist_e > reach {
                    return Some(None);
                }
                let wall_already_near = arena.fire_walls.iter().any(|w| {
                    w.owner_team == caster.team
                        && w.remaining > 0.8
                        && w.center.distance(caster.pos) < 260.0
                });
                if wall_already_near {
                    return Some(None);
                }
                let has_follow_up_shot = has_ready_projectile_for_firewall(caster);
                return Some(Some(if has_follow_up_shot { 9.05 } else { 8.35 }));
            }
            CardId::KaiMarksmanBolt => {
                let reach = 1180.0_f32;
                if dist_e > reach {
                    return Some(None);
                }
                if is_imm_ko {
                    return Some(Some(imm_ko_score));
                }
                let aligned_wall =
                    has_aligned_fire_wall(arena, caster.team, caster.pos, e.pos);
                let hold_threshold = 72.0;
                if take_aim_charge < 58.0 {
                    return Some(None);
                }
                if take_aim_charge < hold_threshold
                    && stag_pct > 0.55
                    && caster.stamina < caster.derived().max_stamina - 4.0
                {
                    return Some(None);
                }
                let charge_bonus = if take_aim_charge >= 99.5 {
                    0.95
                } else {
                    (take_aim_charge / 100.0) * 0.45
                };
                let wall_bonus = if aligned_wall { 0.75 } else { 0.0 };
                return Some(Some(8.65 + charge_bonus + wall_bonus + (1.0 - stag_pct) * 0.30));
            }
            CardId::KaiSalvo => {
                let fwd = caster.team.forward_x();
                if caster.role == RoleSlot::Goalie
                    && (e.pos.x * fwd > -340.0 || dist_e > 360.0)
                    && (arena.core.pos.x * fwd < 80.0 || arena.core.vel.x * fwd < -80.0)
                {
                    return Some(None);
                }
                let reach = 1650.0_f32;
                if dist_e > reach {
                    return Some(None);
                }
                if is_imm_ko {
                    return Some(Some(imm_ko_score));
                }
                let aligned_wall =
                    has_aligned_fire_wall(arena, caster.team, caster.pos, e.pos);
                let wall_bonus = if aligned_wall { 0.80 } else { 0.0 };
                let evade_threat = arena.strikers.iter().any(|threat| {
                    threat.team == enemy
                        && !threat.is_ko()
                        && !threat.is_untargetable()
                        && threat.pos.distance(caster.pos) < 210.0
                });
                let evade_bonus = if evade_threat { 0.38 } else { 0.0 };
                let finish_bonus = if stag_pct < 0.55 { 0.30 } else { 0.0 };
                return Some(Some(9.15_f32 + wall_bonus + evade_bonus + finish_bonus));
            }
            CardId::KaiCalledShot => {
                let reach = 640.0_f32;
                if dist_e > reach {
                    return Some(None);
                }
                if is_imm_ko {
                    return Some(Some(imm_ko_score));
                }
                let adj = shot_caller_shout_adjustment(arena, caster, 380.0, false);
                return Some(Some(9.10 + (1.0 - stag_pct) * 0.28 + adj));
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
            CardEffect::StartBlazingTrail {
                duration,
                haste_potency,
                trail_radius,
                segment_lifetime,
                burn_stacks,
            } => {
                let s = &mut arena.strikers[caster_idx];
                s.add_status(StatusKind::Haste, duration, haste_potency);
                if !s.curse_blocks_buffs() {
                    s.blazing_trail_remaining = duration;
                }
                s.blazing_trail_radius = trail_radius;
                s.blazing_trail_seg_life = segment_lifetime;
                s.blazing_trail_burn = burn_stacks;
                s.last_trail_pos = caster_pos;
                let pid = arena.alloc_id();
                arena.fire_trails.push(FireTrailPatch {
                    id: pid,
                    owner_team: side,
                    owner_slot: slot,
                    pos: caster_pos,
                    radius: trail_radius,
                    remaining: segment_lifetime,
                    max_duration: segment_lifetime,
                    burn_stacks,
                });
            }
            CardEffect::SpawnIgnitionZone {
                max_cast_range,
                radius,
                fuse_delay,
                active_duration,
                damage,
                knockback,
                core_speed,
                burn_stacks,
            } => {
                let delta = pred_t - caster_pos;
                let raw_zone = if delta.length() > max_cast_range {
                    caster_pos + delta.normalize_or(Vec2::new(fwd, 0.0)) * max_cast_range
                } else {
                    pred_t
                };
                let center = Vec2::new(
                    raw_zone
                        .x
                        .clamp(-ARENA_HALF_W + 60.0, ARENA_HALF_W - 60.0),
                    raw_zone
                        .y
                        .clamp(-ARENA_HALF_H + 60.0, ARENA_HALF_H - 60.0),
                );
                let zid = arena.alloc_id();
                arena.ignition_zones.push(IgnitionZone {
                    id: zid,
                    owner_team: side,
                    owner_slot: slot,
                    center,
                    cast_dir: (center - caster_pos).normalize_or(Vec2::new(fwd, 0.0)),
                    radius,
                    fuse_remaining: fuse_delay,
                    fuse_duration: fuse_delay,
                    linger_remaining: active_duration,
                    linger_duration: active_duration,
                    ignited: false,
                    damage,
                    knockback,
                    core_speed,
                    burn_stacks,
                    hit_enemies: Vec::new(),
                });
            }
            CardEffect::SpawnFireWall {
                forward_offset,
                half_length,
                thickness,
                duration,
            } => {
                let normal = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                let tangent = Vec2::new(-normal.y, normal.x);
                let center = Vec2::new(
                    (caster_pos.x + normal.x * forward_offset)
                        .clamp(-ARENA_HALF_W + 36.0, ARENA_HALF_W - 36.0),
                    (caster_pos.y + normal.y * forward_offset)
                        .clamp(-ARENA_HALF_H + 36.0, ARENA_HALF_H - 36.0),
                );
                let id = arena.alloc_id();
                arena.fire_walls.push(FireWallLine {
                    id,
                    owner_team: side,
                    owner_slot: slot,
                    center,
                    normal,
                    p0: center - tangent * half_length,
                    p1: center + tangent * half_length,
                    thickness,
                    remaining: duration,
                    max_duration: duration,
                });
            }
            CardEffect::AerialSalvo {
                leap_duration,
                apex_height,
                bolt_speed,
                bolt_radius,
                bolt_lifetime,
                bolt_damage,
                bolt_knockback,
                core_speed,
            } => {
                let base_dir = (pred_t - caster_pos).normalize_or(Vec2::new(fwd, 0.0));
                arena.strikers[caster_idx].add_status(
                    StatusKind::Untargetable,
                    leap_duration,
                    1.0,
                );
                arena.strikers[caster_idx].active_leap = Some(LeapMotion {
                    card_id,
                    card_uid: arena.strikers[caster_idx].last_played_card_uid,
                    start_pos: caster_pos,
                    end_pos: caster_pos,
                    elapsed: 0.0,
                    duration: leap_duration,
                    apex_height,
                    radius: 0.0,
                    damage: 0.0,
                    knockback: 0.0,
                    core_speed: 0.0,
                    spawn_creation: false,
                    burn_aoe: 0.0,
                    ignite_core: false,
                    slam_on_land: false,
                    swap_stance_on_land: false,
                    track_target: None,
                    tempo_per_hit: 0,
                    tempo_self_draw_req: 0,
                    stun_secs: 0.0,
                });
                let lat = crate::cards::aerial_salvo_lateral_offset(
                    arena.strikers[caster_idx].derived().radius,
                    bolt_radius,
                );
                for (delay, lateral_offset) in [
                    (leap_duration * 0.36, lat),
                    (leap_duration * 0.50, -lat),
                ] {
                    arena.strikers[caster_idx]
                        .pending_burst_shots
                        .push(PendingBurstShot {
                            delay,
                            card_id,
                            target,
                            base_dir,
                            angle_offset: 0.0,
                            speed: bolt_speed,
                            radius: bolt_radius,
                            lifetime: bolt_lifetime,
                            damage: bolt_damage,
                            knockback: bolt_knockback,
                            core_speed,
                            pierce_players: false,
                            slow_on_hit: false,
                            burn_stacks: 0.0,
                            chill_stacks: 0.0,
                            apply_shrunk_hex: false,
                            homing_strength: 0.0,
                            ally_shield_on_pass: 0.0,
                            curve_spin: 0.0,
                            explode_radius: 0.0,
                            combust_on_hit: false,
                            lateral_offset,
                            ignore_airborne_cancel: true,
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
            CardEffect::ShoutAllyPressure {
                radius,
                stacks,
                duration,
            } => {
                if card_id != CardId::KaiGetOff {
                    arena.beams.push(BeamFlash {
                        from: caster_pos,
                        to: caster_pos,
                        width: radius * 2.0,
                        team: side,
                        style: BeamStyle::ShockRing,
                        card_id: Some(card_id),
                        remaining: 0.24,
                        max_duration: 0.24,
                    });
                }
                let suppress_ally_pressure =
                    arena.strikers[caster_idx].has_status(StatusKind::KingsPlan);
                if !suppress_ally_pressure {
                    for ai_idx in 0..arena.strikers.len() {
                        if ai_idx == caster_idx
                            || arena.strikers[ai_idx].team != side
                            || arena.strikers[ai_idx].is_ko()
                            || arena.strikers[ai_idx].has_status(StatusKind::Breakdown)
                        {
                            continue;
                        }
                        let a_rad = arena.strikers[ai_idx].derived().radius;
                        if arena.strikers[ai_idx].pos.distance(caster_pos) <= radius + a_rad {
                            let ally_name = arena.strikers[ai_idx].name.clone();
                            let ally_slot = arena.strikers[ai_idx].role;
                            let ally_pos = arena.strikers[ai_idx].pos;
                            if arena.strikers[ai_idx].add_performance_pressure(stacks, duration) {
                                events.push(SimEvent {
                                    step: step_num,
                                    message: format!("{} CRACKED UNDER PRESSURE!", ally_name),
                                    world_pos: Some(ally_pos),
                                    tag: EventTag::PressureBreakdown {
                                        team: side,
                                        slot: ally_slot,
                                    },
                                });
                            }
                        }
                    }
                }
            }
            CardEffect::ActivateKingsPlan {
                duration,
                self_pressure_stacks,
            } => {
                arena.strikers[caster_idx]
                    .statuses
                    .retain(|st| st.kind != StatusKind::Breakdown);
                arena.strikers[caster_idx].add_status(StatusKind::KingsPlan, duration, 1.0);
                let _ = arena.strikers[caster_idx]
                    .add_performance_pressure(self_pressure_stacks, duration);
                arena.beams.push(BeamFlash {
                    from: caster_pos,
                    to: caster_pos,
                    width: 220.0,
                    team: side,
                    style: BeamStyle::ShockRing,
                    card_id: Some(card_id),
                    remaining: 0.24,
                    max_duration: 0.24,
                });
                events.push(SimEvent {
                    step: step_num,
                    message: "KING'S PLAN!".to_string(),
                    world_pos: Some(caster_pos),
                    tag: EventTag::KingsPlanActivated { team: side, slot },
                });
            }
        other => return Some(other),
    }
    None
}
