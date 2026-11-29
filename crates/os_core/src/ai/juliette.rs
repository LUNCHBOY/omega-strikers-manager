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

pub(crate) fn is_signature_special(id: CardId) -> bool {
    matches!(
        id,
        CardId::JulietteFlurry | CardId::JulietteSlamDown | CardId::JulietteFirePrison
    )
}

pub(crate) fn is_brawl_card(id: CardId) -> bool {
    matches!(
        id,
        CardId::JulietteCombustionKick | CardId::JulietteFlurry | CardId::JulietteSlamDown
    )
}

pub(crate) fn default_focus_order(s: &StrikerEntity, role: RoleSlot) -> Option<FocusOrder> {
    if role == RoleSlot::Striker {
        let is_tempo_brawler = s
            .personal_deck
            .hand
            .iter()
            .chain(s.personal_deck.draw_pile.iter())
            .chain(s.personal_deck.discard_pile.iter())
            .any(|c| c.id == CardId::JulietteTempoPunch);
        Some(if is_tempo_brawler {
            FocusOrder::Combos
        } else {
            FocusOrder::Balanced
        })
    } else {
        None
    }
}

pub(crate) fn on_windup_started(s: &mut StrikerEntity, card_id: CardId, windup: f32) {
    if card_id == CardId::JulietteForcePalm && s.has_status(StatusKind::DefenseStance) {
        s.add_status(StatusKind::Unstoppable, windup + 0.18, 1.0);
    }
}

pub(crate) fn leap_apex_height(card_id: CardId) -> Option<f32> {
    (card_id == CardId::JulietteSlamDown).then_some(126.0)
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
    let hand_snapshot = ctx.hand_snapshot;
    let cur_stam = ctx.cur_stam;
    let cur_tempo = ctx.cur_tempo;
    let tempo_remaining = ctx.tempo_remaining;
    let regen_rate = ctx.regen_rate;
    let side = ctx.arena.strikers[ctx.striker_idx].team;
    let s_pos = ctx.arena.strikers[ctx.striker_idx].pos;

    let flurry_hand_cost: Option<f32> = hand_snapshot
        .iter()
        .filter_map(|c| {
            let d = c.def();
            if d.min_tempo_to_cast >= 3 {
                let ec = effective_stamina_cost_in_arena(ctx.arena, ctx.striker_idx, &d);
                if ec >= 35.0 { Some(ec) } else { None }
            } else {
                None
            }
        })
        .reduce(f32::min);
    let has_cheap_tempo_builder = hand_snapshot.iter().any(|c| {
        let d = c.def();
        d.tags.contains(&MoveTag::Tempo)
            && d.min_tempo_to_cast == 0
            && effective_stamina_cost_in_arena(ctx.arena, ctx.striker_idx, &d) <= 12.0
    });
    let secs_at_tempo_3 = if cur_tempo >= 3 {
        tempo_remaining + (cur_tempo - 3) as f32 * 3.8
    } else {
        0.0
    };
    if let Some(flurry_cost) = flurry_hand_cost {
        if def.min_tempo_to_cast < 3 {
            let will_afford_before_expiry = cur_tempo >= 3
                && (cur_stam + (secs_at_tempo_3 - 0.50).max(0.0) * regen_rate >= flurry_cost);
            let build_or_refresh_tempo = if cur_tempo == 0 {
                (eff_cost <= 12.0)
                    || (eff_cost <= 26.0 && (cur_stam >= 46.0 || !has_cheap_tempo_builder))
            } else if cur_tempo < 3 {
                (eff_cost <= 12.0)
                    || (!has_cheap_tempo_builder && eff_cost <= 26.0 && cur_stam >= 38.0)
            } else if cur_tempo == 3
                && cur_stam < flurry_cost - 10.0
                && eff_cost <= 12.0
                && cur_stam >= 20.0
            {
                true
            } else {
                !will_afford_before_expiry
                    && secs_at_tempo_3 < 1.50
                    && ((eff_cost <= 12.0)
                        || (!has_cheap_tempo_builder && eff_cost <= 26.0 && cur_stam >= 38.0))
            };
            if !build_or_refresh_tempo && score < 12.10 {
                return true;
            }
        }
    } else if cur_tempo >= 2
        && score < 10.60
        && ((def.id == CardId::JulietteTempoKick && cur_stam < 44.0)
            || (def.id == CardId::JulietteTempoPunch
                && cur_tempo >= 3
                && secs_at_tempo_3 >= 1.50
                && cur_stam < 38.0))
    {
        return true;
    }

    let combust_cost = hand_snapshot
        .iter()
        .filter_map(|c| {
            let d = c.def();
            if d.id == CardId::JulietteCombustionKick {
                let ec = effective_stamina_cost_in_arena(ctx.arena, ctx.striker_idx, &d);
                if ec >= 35.0 { Some(ec) } else { None }
            } else {
                None
            }
        })
        .reduce(f32::min);
    if let Some(c_cost) = combust_cost {
        if let Some(burn_rem) = ctx
            .arena
            .strikers
            .iter()
            .filter(|e| e.team != side && !e.is_ko() && e.pos.distance(s_pos) <= 440.0)
            .filter_map(|e| {
                e.statuses
                    .iter()
                    .find(|st| st.kind == StatusKind::Burn && st.potency >= 0.9 && st.remaining > 0.25)
                    .map(|st| st.remaining)
            })
            .reduce(f32::max)
        {
            if def.id != CardId::JulietteCombustionKick {
                let flight_pad = 0.50;
                let will_afford_before_burn_ends =
                    cur_stam + (burn_rem - flight_pad).max(0.0) * regen_rate >= c_cost;
                let refresh_burn_cheap = !will_afford_before_burn_ends
                    && eff_cost <= 12.0
                    && burn_rem < flight_pad + 1.15;
                if !refresh_burn_cheap && score < 12.10 {
                    return true;
                }
            }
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
    if def.id == CardId::JulietteFirePrison {
        let enemies_inside = arena
            .strikers
            .iter()
            .filter(|e| e.team == enemy && !e.is_ko() && e.pos.distance(caster.pos) < 162.0)
            .count();
        let ring_already_here = arena
            .fire_rings
            .iter()
            .any(|r| r.owner_team == side && r.center.distance(caster.pos) < 160.0);
        if enemies_inside == 0
            || ring_already_here
            || super::would_blast_core_toward_own_goal(
                arena,
                side,
                caster.pos,
                def,
                caster.pos + Vec2::new(fwd * 140.0, 0.0),
                MoveTarget::None,
            )
        {
            return Some(None);
        }
        let multi_enemies = arena
            .strikers
            .iter()
            .filter(|e| e.team == enemy && !e.is_ko() && e.pos.distance(caster.pos) < 175.0)
            .count();
        let base = if multi_enemies >= 2 { 9.35 } else { 9.05 };
        return Some(Some(base));
    }
    if def.id == CardId::JulietteTempoCounter {
        let cur_tempo = caster.status_stacks(StatusKind::Tempo).round() as u32;
        if cur_tempo < 2 || caster.has_status(StatusKind::CounterStance) {
            return Some(None);
        }
        let threat_nearby = arena.strikers.iter().any(|e| {
            e.team == enemy
                && !e.is_ko()
                && e.pos.distance(caster.pos) < 205.0
                && (e.windup_card.is_some()
                    || e.active_dash.is_some()
                    || e.strike_cooldown < 0.35
                    || e.pos.distance(caster.pos) < 140.0)
        });
        if !threat_nearby {
            return Some(None);
        }
        return Some(Some(9.75));
    }
    None
}

pub(crate) fn untargeted_fallback_base(id: CardId) -> Option<f32> {
    (id == CardId::JulietteFirePrison).then_some(8.5)
}

pub(crate) fn score_enemy_only_target(
    arena: &ArenaState,
    side: TeamSide,
    caster_slot: Option<RoleSlot>,
    def: &CardDef,
    target_e: &StrikerEntity,
) -> Option<Option<f32>> {
    if def.id != CardId::JulietteGrapple {
        return None;
    }
    if let Some(c_slot) = caster_slot {
        let c_pos = arena.striker(side, c_slot).pos;
        if c_pos.distance(target_e.pos) > 245.0 {
            return Some(None);
        }
    }
    let stag_pct = target_e.stagger / target_e.derived().max_stagger.max(1.0);
    let in_offense = caster_slot.is_some_and(|c_slot| {
        arena
            .striker(side, c_slot)
            .has_status(StatusKind::OffenseStance)
    });
    let base = if !in_offense {
        9.15
    } else if nearest_ko_wall_dir(target_e.pos).1 < 195.0 || stag_pct < 0.55 {
        9.35
    } else {
        8.65
    };
    Some(Some(base))
}

pub(crate) fn should_skip_core_candidate(ctx: &CoreScoreCtx, def: &CardDef) -> bool {
    let enemy = ctx.side.opposite();
    def.id == CardId::JulietteCombustionKick
        && !ctx.open_goal
        && (ctx.caster.personal_deck.hand.iter().any(|c| {
            matches!(
                c.id,
                CardId::JulietteFirePunch | CardId::JulietteFireSurge | CardId::JulietteFirePrison
            )
        }) || (!ctx.core_danger
            && ctx.arena.strikers.iter().any(|e| {
                e.team == enemy
                    && !e.is_ko()
                    && e.status_stacks(StatusKind::Burn) > 0.0
                    && e.pos.distance(ctx.caster.pos) < 360.0
            })))
}

pub(crate) fn adjust_core_score_post(ctx: &CoreScoreCtx, def: &CardDef, core_base: &mut f32) -> bool {
    if ctx.dist_core < 215.0
        && (ctx.core_in_offense || ctx.arena.core.pos.x * ctx.fwd < -190.0)
        && matches!(
            def.id,
            CardId::JulietteFirePunch
                | CardId::JulietteFireSurge
                | CardId::JulietteTempoKick
                | CardId::JulietteForcePalm
                | CardId::JulietteDashKick
        )
    {
        *core_base = (*core_base).max(9.40);
        true
    } else if def.id == CardId::JulietteFlurry
        && ctx.dist_core < 215.0
        && ctx.core_in_offense
        && ctx.caster.status_stacks(StatusKind::Tempo).round() as u32 >= 3
    {
        *core_base = (*core_base).max(9.85);
        true
    } else {
        true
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
            CardId::JulietteCombustionKick => {
                if dist_e > 365.0 {
                    return Some(None);
                }
                if burn > 0.0 {
                    let burn_scale = burn.min(5.0) * 0.38;
                    let finish_bonus = (1.0 - stag_pct) * 0.50;
                    let wall_bonus = if wall_dist < 190.0 { 0.35 } else { 0.0 };
                    let combust_score = 10.15 + burn_scale + finish_bonus + wall_bonus;
                    return Some(Some(if is_imm_ko {
                        combust_score.max(imm_ko_score + 0.25)
                    } else {
                        combust_score
                    }));
                }
                let has_burn_builder = caster.personal_deck.hand.iter().any(|c| {
                    matches!(
                        c.id,
                        CardId::JulietteFirePunch
                            | CardId::JulietteFireSurge
                            | CardId::JulietteFirePrison
                    )
                });
                if has_burn_builder {
                    return Some(None);
                }
                if is_imm_ko {
                    return Some(Some(imm_ko_score));
                }
                if dist_e <= 260.0 && (wall_dist < 210.0 || stag_pct < 0.55) {
                    return Some(Some(8.85 + (1.0 - stag_pct) * 0.25));
                }
                return Some(if dist_e <= 260.0 { Some(8.25) } else { None });
            }
            CardId::JulietteFirePunch | CardId::JulietteFireSurge => {
                let (reach, pri_s) = if def.id == CardId::JulietteFirePunch {
                    (295.0, 8.85)
                } else {
                    (380.0, 8.95)
                };
                if dist_e > reach {
                    return Some(None);
                }
                let has_combust_kick = caster
                    .personal_deck
                    .hand
                    .iter()
                    .any(|c| c.id == CardId::JulietteCombustionKick);
                let combo_setup = if has_combust_kick && burn < 2.0 { 0.55 } else { 0.0 };
                let base = if is_imm_ko {
                    imm_ko_score
                } else {
                    let stack_bonus = if burn >= 1.0 && burn < 5.0 {
                        0.24
                    } else if burn < 1.0 {
                        0.08
                    } else {
                        0.0
                    };
                    let finish_bonus = (1.0 - stag_pct) * 0.35;
                    let prox_bonus = (1.0 - (dist_e / reach).min(1.0)) * 0.06;
                    pri_s + stack_bonus + finish_bonus + prox_bonus + combo_setup
                };
                return Some(Some(base));
            }
            CardId::JulietteFlurry => {
                let cur_tempo = caster.status_stacks(StatusKind::Tempo).round() as u32;
                if cur_tempo < 3 || dist_e > 385.0 {
                    return Some(None);
                }
                let cluster = arena
                    .strikers
                    .iter()
                    .filter(|other| {
                        other.team == enemy && !other.is_ko() && other.pos.distance(e.pos) < 165.0
                    })
                    .count();
                let mut base = if is_imm_ko {
                    imm_ko_score.max(10.90)
                } else {
                    10.15
                };
                if cluster >= 2 {
                    base += 0.45;
                }
                return Some(Some(base));
            }
            CardId::JulietteTempoPunch | CardId::JulietteTempoKick => {
                let reach = if def.id == CardId::JulietteTempoPunch {
                    215.0
                } else {
                    390.0
                };
                if dist_e > reach {
                    return Some(None);
                }
                let base = if is_imm_ko {
                    imm_ko_score
                } else if def.id == CardId::JulietteTempoPunch {
                    // In melee range, 10-stamina Tempo Punch always outscores 25-stamina Tempo Kick
                    9.12 + (1.0 - (dist_e / reach).min(1.0)) * 0.10
                } else if dist_e > 195.0 {
                    // Out of punch range, Tempo Kick serves as gap-closer dash
                    8.98 + (1.0 - (dist_e / reach).min(1.0)) * 0.08
                } else {
                    8.82 + (1.0 - (dist_e / reach).min(1.0)) * 0.06
                };
                return Some(Some(base));
            }
            CardId::JulietteForcePalm | CardId::JulietteDashKick | CardId::JulietteSlamDown => {
                let in_offense = caster.has_status(StatusKind::OffenseStance);
                if e.has_status(StatusKind::Grappled) && dist_e <= 250.0 {
                    let g_score = match def.id {
                        CardId::JulietteSlamDown => 9.85,
                        CardId::JulietteForcePalm => 9.75,
                        _ => 9.50,
                    };
                    return Some(Some(g_score));
                }
                if def.id == CardId::JulietteForcePalm {
                    let reach = if in_offense { 285.0 } else { 240.0 };
                    if dist_e > reach {
                        return Some(None);
                    }
                    if is_imm_ko {
                        return Some(Some(imm_ko_score));
                    }
                    if in_offense {
                        let res_bonus = if !e.has_status(StatusKind::Resonance) {
                            0.20
                        } else {
                            0.0
                        };
                        return Some(Some(8.88 + res_bonus));
                    }
                    let urgent = e.windup_card.is_some()
                        || e.active_dash.is_some()
                        || dist_e < 150.0;
                    return Some(Some(if urgent { 9.20 } else { 8.68 }));
                } else {
                    let reach = if def.id == CardId::JulietteDashKick {
                        380.0
                    } else {
                        420.0
                    };
                    if dist_e > reach {
                        return Some(None);
                    }
                    if is_imm_ko {
                        return Some(Some(imm_ko_score));
                    }
                    let base_s = if def.id == CardId::JulietteDashKick {
                        8.82
                    } else {
                        9.05
                    };
                    let self_low =
                        caster.stagger / caster.derived().max_stagger.max(1.0) < 0.45;
                    let tgt_low = stag_pct < 0.55;
                    let bonus = if (in_offense && self_low) || (!in_offense && tgt_low) {
                        0.32
                    } else {
                        0.0
                    };
                    return Some(Some(base_s + bonus));
                }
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
            CardEffect::SpawnFireRing {
                radius,
                thickness,
                duration,
                slam_damage,
                slam_knockback,
                burn_on_cross,
            } => {
                physics::execute_melee_with_mod(
                    arena,
                    caster_idx,
                    cast_dir,
                    radius * 0.72,
                    radius * 0.72,
                    slam_damage,
                    slam_knockback,
                    820.0,
                    true,
                    StrikeMod {
                        burn_on_hit: 1.0,
                        ..Default::default()
                    },
                    step_num,
                    events,
                );
                let ring_id = arena.alloc_id();
                arena.fire_rings.push(crate::arena::FireRingZone {
                    id: ring_id,
                    owner_team: side,
                    owner_slot: slot,
                    center: caster_pos,
                    radius,
                    thickness,
                    remaining: duration,
                    max_duration: duration,
                    burn_on_cross,
                    hit_cooldowns: Vec::new(),
                });
                arena.beams.push(BeamFlash {
                    from: caster_pos,
                    to: caster_pos,
                    width: radius * 2.0,
                    team: side,
                    style: BeamStyle::ShockRing,
                    card_id: Some(card_id),
                    remaining: 0.28,
                    max_duration: 0.28,
                });
            }
            CardEffect::TempoFlurry {
                flurry_range,
                flurry_half_width,
                flurry_hits,
                flurry_damage,
                flurry_knockback,
                kick_radius,
                kick_damage,
                kick_knockback,
                core_speed,
            } => {
                let dir = (pred_t - caster_pos).normalize_or(cast_dir);
                let flurry_hit = physics::execute_melee_with_mod(
                    arena,
                    caster_idx,
                    dir,
                    flurry_range,
                    flurry_half_width,
                    flurry_damage,
                    flurry_knockback,
                    core_speed * 0.88,
                    false,
                    StrikeMod {
                        hits: flurry_hits,
                        ..Default::default()
                    },
                    step_num,
                    events,
                );
                if flurry_hit {
                    arena.strikers[caster_idx].add_tempo(1);
                }
                arena.beams.push(BeamFlash {
                    from: caster_pos,
                    to: caster_pos + dir * flurry_range,
                    width: flurry_half_width,
                    team: side,
                    style: BeamStyle::MeleeSlash,
                    card_id: Some(card_id),
                    remaining: 0.28,
                    max_duration: 0.28,
                });
                let roundhouse_hit = physics::execute_melee_with_mod(
                    arena,
                    caster_idx,
                    dir,
                    kick_radius,
                    kick_radius,
                    kick_damage,
                    kick_knockback,
                    core_speed,
                    true,
                    StrikeMod::default(),
                    step_num,
                    events,
                );
                if roundhouse_hit {
                    arena.strikers[caster_idx].add_tempo(1);
                }
                arena.beams.push(BeamFlash {
                    from: caster_pos,
                    to: caster_pos,
                    width: kick_radius * 2.0,
                    team: side,
                    style: BeamStyle::ShockRing,
                    card_id: Some(card_id),
                    remaining: 0.32,
                    max_duration: 0.32,
                });
            }
            CardEffect::JudoGrapple {
                range,
                throw_damage,
                throw_knockback,
                hold_damage,
                hold_duration,
            } => {
                arena.strikers[caster_idx].ensure_weight_stance();
                let in_offense = arena.strikers[caster_idx].has_status(StatusKind::OffenseStance);
                let grab_idx = match target {
                    MoveTarget::Striker { team, slot: ts } if team != side => arena
                        .striker_index(team, ts)
                        .filter(|&ei| {
                            let st = &arena.strikers[ei];
                            !st.is_ko()
                                && st.pos.distance(caster_pos)
                                    <= range + st.derived().radius + 22.0
                        }),
                    _ => None,
                }
                .or_else(|| {
                    (0..arena.strikers.len())
                        .filter(|&ei| {
                            let st = &arena.strikers[ei];
                            st.team != side
                                && !st.is_ko()
                                && st.pos.distance(caster_pos)
                                    <= range + st.derived().radius + 22.0
                        })
                        .min_by(|&a, &b| {
                            arena.strikers[a]
                                .pos
                                .distance_squared(caster_pos)
                                .partial_cmp(&arena.strikers[b].pos.distance_squared(caster_pos))
                                .unwrap_or(std::cmp::Ordering::Equal)
                        })
                });
                let grapple_to = if let Some(ei) = grab_idx {
                    let e_rad = arena.strikers[ei].derived().radius;
                    let c_rad = ctx.radius;
                    if in_offense {
                        let throw_dir = if let Some(aim) = aim_override {
                            (aim - caster_pos).normalize_or(cast_dir)
                        } else {
                            let (wall_dir, _) = nearest_ko_wall_dir(arena.strikers[ei].pos);
                            wall_dir
                        };
                        let toss_origin = caster_pos + throw_dir * (c_rad + e_rad + 10.0);
                        arena.strikers[ei].pos = Vec2::new(
                            toss_origin.x.clamp(-ARENA_HALF_W + e_rad, ARENA_HALF_W - e_rad),
                            toss_origin.y.clamp(-ARENA_HALF_H + e_rad, ARENA_HALF_H - e_rad),
                        );
                        arena.strikers[caster_idx].facing = throw_dir;
                        physics::apply_hit_to_striker(
                            arena,
                            ei,
                            Some((side, slot)),
                            throw_damage,
                            throw_knockback,
                            throw_dir,
                            false,
                            step_num,
                            events,
                        );
                    } else {
                        let hold_dir = (arena.strikers[ei].pos - caster_pos).normalize_or(cast_dir);
                        let clinch_pos = caster_pos + hold_dir * (c_rad + e_rad + 4.0);
                        arena.strikers[ei].pos = Vec2::new(
                            clinch_pos.x.clamp(-ARENA_HALF_W + e_rad, ARENA_HALF_W - e_rad),
                            clinch_pos.y.clamp(-ARENA_HALF_H + e_rad, ARENA_HALF_H - e_rad),
                        );
                        arena.strikers[ei].vel = Vec2::ZERO;
                        arena.strikers[ei].knockback_vel = Vec2::ZERO;
                        if physics::apply_hit_to_striker(
                            arena,
                            ei,
                            Some((side, slot)),
                            hold_damage,
                            0.0,
                            hold_dir,
                            false,
                            step_num,
                            events,
                        ) {
                            arena.strikers[ei].add_status(
                                StatusKind::Grappled,
                                hold_duration,
                                1.0,
                            );
                            arena.strikers[ei].interrupt_armed_moves();
                            let pinned_name = arena.strikers[ei].name.clone();
                            let pinned_pos = arena.strikers[ei].pos;
                            events.push(SimEvent {
                                step: step_num,
                                message: format!("{} is GRAPPLED!", pinned_name),
                                world_pos: Some(pinned_pos),
                                tag: EventTag::Info,
                            });
                            arena.strikers[caster_idx].add_guard(60.0);
                        }
                    }
                    arena.strikers[ei].pos
                } else {
                    caster_pos + cast_dir * range
                };
                arena.beams.push(BeamFlash {
                    from: caster_pos,
                    to: grapple_to,
                    width: 46.0,
                    team: side,
                    style: BeamStyle::MeleeSlash,
                    card_id: Some(card_id),
                    remaining: 0.28,
                    max_duration: 0.28,
                });
                let entered = arena.strikers[caster_idx].swap_weight_stance();
                events.push(SimEvent {
                    step: step_num,
                    message: if entered == StatusKind::OffenseStance {
                        "STANCE: OFFENSE".to_string()
                    } else {
                        "STANCE: DEFENSE".to_string()
                    },
                    world_pos: Some(caster_pos),
                    tag: EventTag::StanceSwitched {
                        team: side,
                        slot,
                        offense: entered == StatusKind::OffenseStance,
                    },
                });
            }
        other => return Some(other),
    }
    None
}
