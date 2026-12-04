#[allow(unused_imports)]
use super::*;

pub fn tick_autonomous_striker_deck(
    arena: &mut ArenaState,
    striker_idx: usize,
    dt: f32,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) {
    let global_gap = arena.global_cast_gap_timer;
    let s = &mut arena.strikers[striker_idx];
    s.ai_cast_cooldown = (s.ai_cast_cooldown - dt).max(0.0);
    if s.is_ko()
        || s.has_status(StatusKind::Staggered)
        || s.has_status(StatusKind::Frozen)
        || s.has_status(StatusKind::Grappled)
        || s.has_status(StatusKind::Breakdown)
        || s.hitstun_timer > 0.0
        || s.active_dash.is_some()
        || s.active_leap.as_ref().is_some_and(|l| l.slam_on_land)
        || s.windup_card.is_some()
        || !s.armed_cards.is_empty()
        || s.ai_cast_cooldown > 0.0
        || global_gap > 0.0
    {
        return;
    }

    if s.personal_deck.hand.is_empty() {
        return;
    }

    let side = arena.strikers[striker_idx].team;
    let role = arena.strikers[striker_idx].role;
    let cur_stam = arena.strikers[striker_idx].stamina;
    let cur_tempo = arena.strikers[striker_idx].status_stacks(StatusKind::Tempo).round() as u32;
    let inf_stam = arena.infinite_stamina_sandbox;
    let hand_snapshot = arena.strikers[striker_idx].personal_deck.hand.clone();
    let tempo_remaining = arena.strikers[striker_idx]
        .statuses
        .iter()
        .find(|st| st.kind == StatusKind::Tempo)
        .map(|st| st.remaining)
        .unwrap_or(0.0);
    let regen_rate = arena.strikers[striker_idx].derived().stamina_regen_per_step / 1.32;
    let pacing_ctx = DeckPacingCtx {
        arena,
        striker_idx,
        inf_stam,
        cur_stam,
        cur_tempo,
        tempo_remaining,
        regen_rate,
        hand_snapshot: &hand_snapshot,
    };

    let mut chosen: Option<(
        u64,
        CardId,
        MoveTarget,
        f32,
        f32,
        usize,
        bool,
        CardCategory,
        Vec<MoveTag>,
        f32,
        bool,
    )> = None;
    for inst in &hand_snapshot {
        let def = inst.def();
        let eff_cost = if inf_stam {
            0.0
        } else {
            effective_stamina_cost_for_instance(arena, striker_idx, inst)
        };
        if !arena.can_striker_cast_card(striker_idx, &def, cur_stam, eff_cost, inf_stam) {
            continue;
        }
        let Some((target, score)) = choose_best_card_target_for_striker_with_charge(
            arena,
            striker_idx,
            &def,
            inst.take_aim_charge,
        ) else {
            continue;
        };
        if should_hold_for_combo(arena.strikers[striker_idx].id, &pacing_ctx, &def, eff_cost, score) {
            continue;
        }
        // Preserve emergency reactive Evade Stamina unless a high-impact Scoring/KO/Save opportunity or cheap Tempo starter is open
        let phys_ev = crate::data_db::physics_config();
        let eff_evade_cost = arena.strikers[striker_idx].effective_evade_cost(phys_ev.evade_stamina_cost);
        if !inf_stam
            && cur_stam < eff_evade_cost
            && score < 8.6
            && !def.tags.contains(&MoveTag::Tempo)
            && eff_cost > 11.0
        {
            continue;
        }
        if score >= 6.1 && score > chosen.as_ref().map(|c| c.4).unwrap_or(0.0) {
            chosen = Some((
                inst.uid,
                inst.id,
                target,
                eff_cost,
                score,
                def.draw_on_play,
                def.exhausts,
                def.category,
                def.tags,
                if def.take_aim { inst.take_aim_charge } else { 0.0 },
                inst.upgraded,
            ));
        }
    }

    if let Some((
        uid,
        card_id,
        target,
        eff_cost,
        _score,
        draw_on_play,
        exhausts,
        cat,
        tags,
        take_aim_charge,
        is_upgraded,
    )) = chosen
    {
        let def_name = card_def(card_id, CardOwner::Striker(role)).name;
        let has_overdrive = arena
            .point_tactic(side)
            .is_some_and(|t| matches!(t.card_id, CardId::CoachsOverdrive | CardId::CoachTempoSurge));
        let mut rng_state = arena.rng_state;
        let s = &mut arena.strikers[striker_idx];
        s.last_played_card_uid = Some(uid);
        s.queued_card_upgraded = is_upgraded;
        s.last_cast_upgraded = is_upgraded;
        if let Some(pos) = s.personal_deck.hand.iter().position(|c| c.uid == uid) {
            let removed = s.personal_deck.hand.remove(pos);
            if exhausts {
                s.personal_deck.exhaust_pile.push(removed);
            } else {
                s.personal_deck.discard_pile.push(removed);
            }
        }
        if !inf_stam {
            s.stamina = (s.stamina - eff_cost).max(0.0);
        }
        s.stamina_rest_timer = 0.0;
        s.played_card_this_turn = true;
        s.contribution.cards_played += 1;
        s.hand_stall_timer = 0.0;
        let base_cd = if tags.contains(&MoveTag::Tempo) {
            0.42
        } else if tags.contains(&MoveTag::WeightShift)
            || tags.contains(&MoveTag::Burn)
            || tags.contains(&MoveTag::Sniper)
            || tags.contains(&MoveTag::ShotCaller)
            || tags.contains(&MoveTag::Marked)
            || tags.contains(&MoveTag::Swarm)
            || tags.contains(&MoveTag::Wall)
        {
            0.58
        } else if s.stamina < 19.0 {
            1.65
        } else if tags.contains(&MoveTag::Combo) || matches!(cat, CardCategory::TempoPlay) {
            0.92
        } else {
            1.35
        };
        s.ai_cast_cooldown = if has_overdrive { base_cd * 0.75 } else { base_cd };
        if draw_on_play > 0 {
            s.personal_deck.draw_lcg(draw_on_play, &mut rng_state);
        }
        s.armed_elapsed = 0.0;
        s.queued_take_aim_charge = take_aim_charge;
        s.armed_cards.push(crate::arena::ArmedCard { card_id, target });
        let caster_name = s.name.clone();
        let caster_pos = s.pos;
        arena.global_cast_gap_timer = if has_overdrive { 0.18 } else { 0.24 };
        arena.rng_state = rng_state;

        let side_label = if side == TeamSide::Player { "You" } else { "Rival" };
        let tgt_suffix = if target == MoveTarget::None {
            String::new()
        } else {
            format!(" -> {}", arena.target_label(target))
        };
        events.push(SimEvent {
            step: step_num,
            message: format!("[{}] {} plays {}{}", side_label, caster_name, def_name, tgt_suffix),
            world_pos: Some(caster_pos),
            tag: EventTag::Card,
        });
    } else {
        arena.strikers[striker_idx].ai_cast_cooldown = 0.20;
    }
}

pub(crate) fn strategy_target_nudge(
    focus: FocusOrder,
    def: &crate::cards::CardDef,
    target: MoveTarget,
    side: TeamSide,
) -> f32 {
    let is_enemy_target = matches!(target, MoveTarget::Striker { team, .. } if team != side);
    let is_ally_target = matches!(target, MoveTarget::Striker { team, .. } if team == side);
    match focus {
        FocusOrder::Balanced => 0.0,
        FocusOrder::Scoring => {
            if target == MoveTarget::Core {
                if matches!(def.category, CardCategory::DefensePlay)
                    || (def.tags.contains(&MoveTag::Wall) && !def.tags.contains(&MoveTag::Mobility))
                {
                    0.0
                } else {
                    let core_bonus = if def.tags.contains(&MoveTag::CoreCtrl)
                        || matches!(
                            def.category,
                            CardCategory::RangedPlay | CardCategory::StrikePlay | CardCategory::TempoPlay
                        )
                    {
                        0.25
                    } else {
                        0.0
                    };
                    1.45 + core_bonus
                }
            } else if is_enemy_target {
                if def.tags.contains(&MoveTag::Burn) || def.tags.contains(&MoveTag::Combust) {
                    -0.45
                } else {
                    -0.75
                }
            } else {
                0.0
            }
        }
        FocusOrder::KoHunt => {
            if is_enemy_target {
                let ko_tag_bonus = if def.tags.contains(&MoveTag::Berserker)
                    || def.tags.contains(&MoveTag::Slayer)
                    || def.tags.contains(&MoveTag::Nemesis)
                    || def.tags.contains(&MoveTag::Burn)
                    || def.tags.contains(&MoveTag::Combust)
                {
                    0.25
                } else {
                    0.0
                };
                0.95 + ko_tag_bonus
            } else if target == MoveTarget::Core {
                -0.15
            } else if def.tags.contains(&MoveTag::Berserker)
                || def.tags.contains(&MoveTag::Slayer)
                || def.tags.contains(&MoveTag::Nemesis)
                || def.tags.contains(&MoveTag::Burn)
            {
                0.85
            } else if matches!(def.category, CardCategory::DefensePlay) {
                -0.60
            } else {
                0.0
            }
        }
        FocusOrder::Defensive => {
            let is_defensive_tool = matches!(def.category, CardCategory::DefensePlay)
                || def.tags.contains(&MoveTag::Defense)
                || def.tags.contains(&MoveTag::Wall)
                || def.tags.contains(&MoveTag::Freeze);
            if is_enemy_target {
                if is_defensive_tool {
                    1.65
                } else {
                    -0.55
                }
            } else {
                let mut bonus = if is_defensive_tool { 2.00 } else { 0.0 };
                if is_ally_target {
                    bonus += 0.90;
                } else if target == MoveTarget::Core {
                    bonus += 0.35;
                }
                bonus
            }
        }
        FocusOrder::Combos => {
            let is_combo_card = def.tags.contains(&MoveTag::Combo)
                || def.tags.contains(&MoveTag::Tempo)
                || def.tags.contains(&MoveTag::WeightShift)
                || def.tags.contains(&MoveTag::Support)
                || def.tags.contains(&MoveTag::Mobility)
                || def.draw_on_play > 0
                || matches!(def.category, CardCategory::TempoPlay);
            let has_enemy_combo_tag = def.tags.contains(&MoveTag::Combo)
                || def.tags.contains(&MoveTag::Tempo)
                || def.tags.contains(&MoveTag::WeightShift)
                || def.tags.contains(&MoveTag::Burn)
                || def.tags.contains(&MoveTag::Combust)
                || def.tags.contains(&MoveTag::Marked)
                || matches!(def.category, CardCategory::TempoPlay);
            if is_enemy_target {
                if has_enemy_combo_tag {
                    (if is_combo_card { 1.10 } else { 0.0 }) + 0.55
                } else {
                    0.0
                }
            } else {
                let mut bonus = if is_combo_card { 1.10 } else { 0.0 };
                if is_ally_target || target == MoveTarget::None {
                    bonus += 0.75;
                }
                bonus
            }
        }
    }
}

pub(crate) fn score_teammate_combo_synergy(
    arena: &ArenaState,
    striker_idx: usize,
    def: &crate::cards::CardDef,
    target: MoveTarget,
    base_score: f32,
) -> f32 {
    let caster = &arena.strikers[striker_idx];
    let wit_factor = caster.derived().wit_factor;
    if wit_factor < 0.45 {
        return base_score;
    }
    let side = caster.team;
    let role = caster.role;
    let mut score = base_score;

    match target {
        MoveTarget::Core => {
            if arena
                .core
                .last_touched_by
                .is_some_and(|(t, r)| t == side && r != role)
            {
                let to_caster = caster.pos - arena.core.pos;
                let travel_dir = arena.core.vel.normalize_or(Vec2::ZERO);
                if arena.core.vel.length() > 140.0
                    && to_caster.dot(travel_dir) > 60.0
                    && matches!(
                        def.category,
                        CardCategory::StrikePlay
                            | CardCategory::RangedPlay
                            | CardCategory::RushPlay
                            | CardCategory::TempoPlay
                    )
                {
                    score += 1.8 * wit_factor;
                }
            }
        }
        MoveTarget::Striker {
            team: tgt_team,
            slot: tgt_slot,
        } if tgt_team != side => {
            let ally_engaging = arena.strikers.iter().any(|ally| {
                ally.team == side
                    && ally.role != role
                    && !ally.is_ko()
                    && (ally
                        .windup_card
                        .is_some_and(|(_, t)| t == target)
                        || ally.armed_cards.iter().any(|a| a.target == target))
            });
            let (enemy_vulnerable, wall_align) = arena
                .striker_index(tgt_team, tgt_slot)
                .map(|ei| {
                    let e = &arena.strikers[ei];
                    let vuln = e.knockback_vel.length() > 120.0
                        || e.has_status(StatusKind::Slowed)
                        || e.has_status(StatusKind::Chill)
                        || e.has_status(StatusKind::Frozen)
                        || e.has_status(StatusKind::Shrunk)
                        || e.has_status(StatusKind::Hexed)
                        || e.has_status(StatusKind::Staggered);
                    let (wall_dir, _) = nearest_ko_wall_dir(e.pos);
                    let align = (e.pos - caster.pos).normalize_or(Vec2::ZERO).dot(wall_dir);
                    (vuln, align)
                })
                .unwrap_or((false, 0.0));
            if (ally_engaging || enemy_vulnerable) && wall_align >= 0.15 {
                score += 1.7 * wit_factor;
            } else if wall_align < -0.10 {
                score -= 0.6 * wit_factor;
            }
        }
        MoveTarget::Striker {
            team: tgt_team,
            slot: tgt_slot,
        } if tgt_team == side && tgt_slot != role => {
            let primary_role = primary_core_chaser_role(arena, side);
            if let Some(ai) = arena.striker_index(tgt_team, tgt_slot) {
                let ally = &arena.strikers[ai];
                if ally.windup_card.is_some()
                    || !ally.armed_cards.is_empty()
                    || primary_role == Some(tgt_slot)
                {
                    score += 1.5 * wit_factor;
                }
            }
        }
        _ => {}
    }

    score
}


/// Initializes default kickoff `FocusOrder`s for `side` without auto-queuing a free t=0 Coach card.
pub fn init_huddle_focus_orders(arena: &mut ArenaState, side: TeamSide) {
    for r in RoleSlot::ALL {
        let s = arena.striker_mut(side, r);
        s.focus_order = match r {
            RoleSlot::Goalie => FocusOrder::Defensive,
            RoleSlot::Midfield => striker_default_focus_order(s, r).unwrap_or(FocusOrder::Combos),
            RoleSlot::Striker => striker_default_focus_order(s, r).unwrap_or(FocusOrder::Scoring),
        };
    }
}

/// Coach Huddle AI: sets initial Focus Orders per Striker without auto-queuing a free t=0 card.
pub fn plan_opponent_huddle(arena: &mut ArenaState, _huddle: &mut CoachHuddleState, side: TeamSide) {
    init_huddle_focus_orders(arena, side);
}

/// Evaluates the Coach's hand in live play and returns the highest-scoring `(card_uid, target)`.
pub fn choose_best_coach_card(
    arena: &ArenaState,
    side: TeamSide,
    hand: &[crate::cards::CardInstance],
) -> Option<(u64, MoveTarget)> {
    let mut best: Option<(u64, MoveTarget, f32)> = None;
    for inst in hand {
        let def = inst.def();
        if def.owner != CardOwner::Manager {
            continue;
        }
        if let Some((target, score)) = choose_target_and_score_for_ai(arena, side, &def) {
            if score > best.as_ref().map(|c| c.2).unwrap_or(0.0) {
                best = Some((inst.uid, target, score));
            }
        }
    }
    best.map(|(uid, tgt, _)| (uid, tgt))
}

/// Evaluates live pitch state to dynamically adapt 1 teammate's `FocusOrder` mid-point.
pub fn evaluate_midpoint_focus_order(
    arena: &ArenaState,
    side: TeamSide,
) -> Option<(RoleSlot, FocusOrder)> {
    let fwd = side.forward_x();
    let enemy = side.opposite();
    let core_x_fwd = arena.core.pos.x * fwd;

    // 1. Core deep in defense -> Midfield Defensive
    let midfield = arena.striker(side, RoleSlot::Midfield);
    if !midfield.is_ko()
        && (core_x_fwd < -240.0 || (arena.are_barriers_down(side) && core_x_fwd < -120.0))
    {
        if midfield.focus_order != FocusOrder::Defensive {
            return Some((RoleSlot::Midfield, FocusOrder::Defensive));
        }
    }

    // 2. Opponent < 38% stagger -> Striker KoHunt
    let striker = arena.striker(side, RoleSlot::Striker);
    let any_low_enemy = arena.strikers.iter().any(|e| {
        e.team == enemy
            && !e.is_ko()
            && !e.is_untargetable()
            && e.stagger / e.derived().max_stagger.max(1.0) < 0.38
    });
    if !striker.is_ko() && any_low_enemy {
        if striker.focus_order != FocusOrder::KoHunt {
            return Some((RoleSlot::Striker, FocusOrder::KoHunt));
        }
    }

    // 3. Core in offense -> Scoring
    if core_x_fwd > 180.0 || arena.is_goal_open(enemy) {
        if !striker.is_ko() && striker.focus_order != FocusOrder::Scoring {
            return Some((RoleSlot::Striker, FocusOrder::Scoring));
        }
        if !midfield.is_ko() && midfield.focus_order != FocusOrder::Scoring {
            return Some((RoleSlot::Midfield, FocusOrder::Scoring));
        }
    }

    // 4. Zero-stack combo Striker -> Combos
    for slot in [RoleSlot::Midfield, RoleSlot::Striker] {
        let s = arena.striker(side, slot);
        if s.is_ko() {
            continue;
        }
        let is_combo_kit = s
            .personal_deck
            .hand
            .iter()
            .chain(s.personal_deck.draw_pile.iter())
            .chain(s.personal_deck.discard_pile.iter())
            .any(|c| {
                let tags = &c.def().tags;
                tags.contains(&MoveTag::Tempo)
                    || tags.contains(&MoveTag::Burn)
                    || tags.contains(&MoveTag::Swarm)
                    || tags.contains(&MoveTag::Marked)
            });
        let zero_stacks = s.status_stacks(StatusKind::Tempo) < 0.5 && s.swarm_stacks == 0;
        if is_combo_kit && zero_stacks && s.focus_order != FocusOrder::Combos {
            return Some((slot, FocusOrder::Combos));
        }
    }

    // 5. Restore Midfield from Defensive once Core clears defense
    if core_x_fwd > -60.0 && !midfield.is_ko() && midfield.focus_order == FocusOrder::Defensive {
        let def_order =
            striker_default_focus_order(midfield, RoleSlot::Midfield).unwrap_or(FocusOrder::Combos);
        if def_order != FocusOrder::Defensive {
            return Some((RoleSlot::Midfield, def_order));
        }
    }

    None
}

pub(crate) fn would_blast_core_toward_own_goal(
    arena: &ArenaState,
    side: TeamSide,
    caster_pos: Vec2,
    def: &crate::cards::CardDef,
    target_pos: Vec2,
    target: MoveTarget,
) -> bool {
    if arena.lab_sandbox_mode {
        return false;
    }
    let fwd = side.forward_x();
    let core_pos = arena.core.pos;
    let Some(first_eff) = def.effects.first() else {
        return false;
    };
    match first_eff {
        CardEffect::MeleeStrike {
            range,
            is_radial: true,
            ..
        } => {
            core_pos.distance(caster_pos) <= *range + arena.core.radius + 24.0
                && (core_pos.x - caster_pos.x) * fwd < 4.0
        }
        CardEffect::SpawnFireRing { radius, .. } => {
            core_pos.distance(caster_pos) <= *radius * 0.72 + arena.core.radius + 16.0
                && (core_pos.x - caster_pos.x) * fwd < 4.0
        }
        CardEffect::TempoFlurry {
            flurry_range,
            kick_radius,
            ..
        } if target != MoveTarget::Core => {
            let max_r = flurry_range.max(*kick_radius);
            core_pos.distance(caster_pos) <= max_r + arena.core.radius + 22.0
                && (core_pos.x - caster_pos.x) * fwd < 4.0
        }
        CardEffect::LeapSlam { radius, .. } if target != MoveTarget::Core => {
            core_pos.distance(target_pos) <= *radius + arena.core.radius + 24.0
                && (core_pos.x - target_pos.x) * fwd < 4.0
        }
        CardEffect::SpawnIgnitionZone {
            max_cast_range,
            radius,
            ..
        } if target != MoveTarget::Core => {
            let delta = target_pos - caster_pos;
            let zone_pos = if delta.length() > *max_cast_range {
                caster_pos + delta.normalize_or(Vec2::new(fwd, 0.0)) * *max_cast_range
            } else {
                target_pos
            };
            core_pos.distance(zone_pos) <= *radius + arena.core.radius + 18.0
                && (core_pos.x - zone_pos.x) * fwd < 4.0
        }
        CardEffect::MeleeStrike {
            range,
            half_width,
            is_radial: false,
            ..
        }
        | CardEffect::InstantBeam {
            range, half_width, ..
        }
        | CardEffect::FrostLanceStab {
            range, half_width, ..
        }
        | CardEffect::TofuSmashDouble {
            range, half_width, ..
        } if target != MoveTarget::Core => {
            let dir = if target == MoveTarget::None {
                Vec2::new(fwd, 0.0)
            } else {
                (target_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
            };
            if dir.x * fwd >= -0.02 {
                return false;
            }
            let rel = core_pos - caster_pos;
            let along = rel.dot(dir);
            let perp = (rel - dir * along.clamp(0.0, *range)).length();
            along >= -18.0 && along <= *range + 28.0 && perp <= *half_width + arena.core.radius + 18.0
        }
        CardEffect::DashHit { distance, .. } if target != MoveTarget::Core => {
            let dir = if target == MoveTarget::None {
                Vec2::new(fwd, 0.0)
            } else {
                (target_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
            };
            if dir.x * fwd >= -0.02 {
                return false;
            }
            let rel = core_pos - caster_pos;
            let along = rel.dot(dir);
            let perp = (rel - dir * along.clamp(0.0, distance * 1.3)).length();
            along >= -18.0 && along <= distance * 1.3 + 28.0 && perp <= 62.0
        }
        CardEffect::SpawnProjectile {
            speed,
            lifetime,
            explode_radius,
            ..
        } if target != MoveTarget::Core => {
            let dir = if target == MoveTarget::None {
                Vec2::new(fwd, 0.0)
            } else {
                (target_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
            };
            if dir.x * fwd >= -0.02 {
                return false;
            }
            let max_d = (speed * lifetime).min(620.0);
            let rel = core_pos - caster_pos;
            let along = rel.dot(dir);
            let perp = (rel - dir * along.clamp(0.0, max_d)).length();
            along >= -12.0 && along <= max_d && perp <= 68.0 + explode_radius
        }
        CardEffect::MarkingShot {
            speed, lifetime, ..
        }
        | CardEffect::TrueShotVolley {
            speed, lifetime, ..
        } if target != MoveTarget::Core => {
            let dir = if target == MoveTarget::None {
                Vec2::new(fwd, 0.0)
            } else {
                (target_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
            };
            if dir.x * fwd >= -0.02 {
                return false;
            }
            let max_d = (speed * lifetime).min(780.0);
            let rel = core_pos - caster_pos;
            let along = rel.dot(dir);
            let perp = (rel - dir * along.clamp(0.0, max_d)).length();
            along >= -12.0 && along <= max_d && perp <= 68.0
        }
        CardEffect::MarkSeekingBolts {
            speed,
            lifetime,
            stop_core_dead,
            ..
        } if target != MoveTarget::Core && !stop_core_dead => {
            let dir = if target == MoveTarget::None {
                Vec2::new(fwd, 0.0)
            } else {
                (target_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
            };
            if dir.x * fwd >= -0.02 {
                return false;
            }
            let max_d = (speed * lifetime).min(620.0);
            let rel = core_pos - caster_pos;
            let along = rel.dot(dir);
            let perp = (rel - dir * along.clamp(0.0, max_d)).length();
            along >= -12.0 && along <= max_d && perp <= 68.0
        }
        CardEffect::FanOfIceVolley {
            speed, lifetime, ..
        } if target != MoveTarget::Core => {
            let dir = if target == MoveTarget::None {
                Vec2::new(fwd, 0.0)
            } else {
                (target_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
            };
            if dir.x * fwd >= -0.02 {
                return false;
            }
            let max_d = (speed * lifetime).min(780.0);
            let rel = core_pos - caster_pos;
            let along = rel.dot(dir);
            let perp = (rel - dir * along.clamp(0.0, max_d)).length();
            along >= -12.0 && along <= max_d && perp <= 115.0
        }
        CardEffect::SpawnButterflies { .. } if target != MoveTarget::Core => {
            let dir = if target == MoveTarget::None {
                Vec2::new(fwd, 0.0)
            } else {
                (target_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
            };
            dir.x * fwd < -0.02 && core_pos.distance(caster_pos) < 340.0
        }
        CardEffect::AerialSalvo {
            bolt_speed,
            bolt_lifetime,
            ..
        } if target != MoveTarget::Core => {
            let dir = if target == MoveTarget::None {
                Vec2::new(fwd, 0.0)
            } else {
                (target_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
            };
            if dir.x * fwd >= -0.02 {
                return false;
            }
            let max_d = (bolt_speed * bolt_lifetime).min(720.0);
            let rel = core_pos - caster_pos;
            let along = rel.dot(dir);
            let perp = (rel - dir * along.clamp(0.0, max_d)).length();
            along >= -12.0 && along <= max_d && perp <= 82.0
        }
        CardEffect::Blueprint(bp) => {
            if let Some(ref melee) = bp.melee {
                if melee.pull_first_target {
                    return false;
                }
                if melee.is_radial {
                    return core_pos.distance(caster_pos) <= melee.range + arena.core.radius + 24.0
                        && (core_pos.x - caster_pos.x) * fwd < 4.0;
                }
                if target != MoveTarget::Core {
                    let dir = if target == MoveTarget::None {
                        Vec2::new(fwd, 0.0)
                    } else {
                        (target_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
                    };
                    if dir.x * fwd < -0.02 {
                        let rel = core_pos - caster_pos;
                        let along = rel.dot(dir);
                        let perp = (rel - dir * along.clamp(0.0, melee.range)).length();
                        return along >= -18.0
                            && along <= melee.range + 28.0
                            && perp <= melee.half_width + arena.core.radius + 18.0;
                    }
                }
            }
            if let Some(ref proj) = bp.projectile {
                if target != MoveTarget::Core {
                    let dir = if target == MoveTarget::None {
                        Vec2::new(fwd, 0.0)
                    } else {
                        (target_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
                    };
                    if dir.x * fwd < -0.02 {
                        let max_d = (proj.speed * proj.lifetime).min(780.0);
                        let rel = core_pos - caster_pos;
                        let along = rel.dot(dir);
                        let perp = (rel - dir * along.clamp(0.0, max_d)).length();
                        return along >= -12.0 && along <= max_d && perp <= proj.radius + 36.0;
                    }
                }
            }
            if let Some(ref dash) = bp.dash {
                if target != MoveTarget::Core {
                    let dir = if target == MoveTarget::None {
                        Vec2::new(fwd, 0.0)
                    } else {
                        (target_pos - caster_pos).normalize_or(Vec2::new(fwd, 0.0))
                    };
                    if dir.x * fwd < -0.02 {
                        let rel = core_pos - caster_pos;
                        let along = rel.dot(dir);
                        let perp = (rel - dir * along.clamp(0.0, dash.distance * 1.3)).length();
                        return along >= -18.0 && along <= dash.distance * 1.3 + 28.0 && perp <= 62.0;
                    }
                }
            }
            if let Some(ref leap) = bp.leap {
                if target != MoveTarget::Core {
                    return core_pos.distance(target_pos) <= leap.radius + arena.core.radius + 24.0
                        && (core_pos.x - target_pos.x) * fwd < 4.0;
                }
            }
            false
        }
        _ => false,
    }
}

/// Selects the best legal target and composite score for an autonomous Striker card play.
/// Evaluates both `MoveTarget::Core` and valid enemy `MoveTarget::Striker` candidates,
/// applies the caster's `FocusOrder` strategy nudge, teammate combo synergy, and `ExploitOpening`
/// bonus before choosing the winning target.
pub fn choose_best_card_target_for_striker(
    arena: &ArenaState,
    striker_idx: usize,
    def: &crate::cards::CardDef,
) -> Option<(MoveTarget, f32)> {
    choose_best_card_target_for_striker_with_charge(arena, striker_idx, def, 0.0)
}

/// Same as `choose_best_card_target_for_striker`, passing the Sniper hand `TakeAim` charge (`0..=100`).
pub fn choose_best_card_target_for_striker_with_charge(
    arena: &ArenaState,
    striker_idx: usize,
    def: &crate::cards::CardDef,
    take_aim_charge: f32,
) -> Option<(MoveTarget, f32)> {
    let side = arena.strikers[striker_idx].team;
    choose_target_and_score_inner(arena, side, Some(striker_idx), def, true, take_aim_charge)
}

pub(crate) fn score_enemy_candidate_for_striker(
    arena: &ArenaState,
    caster: &crate::arena::StrikerEntity,
    def: &crate::cards::CardDef,
    e: &crate::arena::StrikerEntity,
    take_aim_charge: f32,
) -> Option<f32> {
    let enemy = e.team;
    if e.is_untargetable() {
        return None;
    }
    if caster.role == RoleSlot::Goalie
        && e.pos.x * caster.team.forward_x() > -340.0
        && (card_has_movement_effect(def)
            || matches!(
                def.id,
                CardId::BodyCheck | CardId::BasicDash | CardId::QuickDash
            ))
    {
        return None;
    }
    let dist_e = e.pos.distance(caster.pos);
    let wall_dist = nearest_ko_wall_dir(e.pos).1;
    let stag_pct = e.stagger / e.derived().max_stagger.max(1.0);
    let burn = e.status_stacks(StatusKind::Burn);
    let is_imm_ko = wall_dist < 130.0 || e.has_status(StatusKind::Staggered);
    let imm_ko_score = 10.85 + (1.0 - (wall_dist / 400.0).min(1.0)) * 0.15;

    let ctx = EnemyScoreCtx {
        enemy,
        dist_e,
        wall_dist,
        stag_pct,
        burn,
        is_imm_ko,
        imm_ko_score,
    };
    if let Some(res) = score_enemy_candidate_by_striker(arena, caster, def, e, take_aim_charge, &ctx)
    {
        return res;
    }

    if def.tags.contains(&MoveTag::Combust) && burn > 0.0 && dist_e < 290.0 {
        return Some(9.55 + (burn.min(4.0) * 0.40) + if is_imm_ko { 0.45 } else { 0.0 });
    }

    let is_brawl_card = def.tags.contains(&MoveTag::Berserker)
        || def.tags.contains(&MoveTag::Slayer)
        || def.tags.contains(&MoveTag::Nemesis)
        || matches!(def.id, CardId::BodyCheck | CardId::BellRinger)
        || is_character_brawl_card(caster.id, def.id);

    if is_brawl_card {
        if dist_e > 420.0 {
            return None;
        }
        if is_imm_ko {
            return Some(imm_ko_score);
        }
        if stag_pct < 0.65 || wall_dist < 210.0 || dist_e < caster.pos.distance(arena.core.pos) * 0.85 {
            return Some(8.75 + (1.0 - stag_pct) * 0.25);
        }
        return Some(5.80 + (1.0 - (dist_e / 420.0).min(1.0)) * 0.12);
    }

    if matches!(
        def.category,
        CardCategory::StrikePlay
            | CardCategory::RushPlay
            | CardCategory::RangedPlay
            | CardCategory::TempoPlay
            | CardCategory::DefensePlay
    ) {
        if dist_e > 420.0 {
            return None;
        }
        if is_imm_ko {
            return Some(imm_ko_score);
        }
        if wall_dist < 190.0 || stag_pct < 0.50 {
            return Some(9.10);
        }
        let base = if matches!(def.category, CardCategory::DefensePlay) {
            5.20
        } else {
            6.55
        };
        return Some(base + (1.0 - (dist_e / 420.0).min(1.0)) * 0.08);
    }

    None
}

/// Evaluates Coach & Striker card suitability against live arena context for autonomous play.
pub(crate) fn choose_target_and_score_for_ai(
    arena: &ArenaState,
    side: TeamSide,
    def: &crate::cards::CardDef,
) -> Option<(MoveTarget, f32)> {
    choose_target_and_score_inner(arena, side, None, def, false, 0.0)
}

pub(crate) fn choose_target_and_score_inner(
    arena: &ArenaState,
    side: TeamSide,
    striker_idx_opt: Option<usize>,
    def: &crate::cards::CardDef,
    enforce_reach: bool,
    take_aim_charge: f32,
) -> Option<(MoveTarget, f32)> {
    let fwd = side.forward_x();
    let enemy = side.opposite();
    let open_goal = arena.is_goal_open(enemy)
        || (arena.are_barriers_down(enemy) && arena.goal_gate_open_ratio(enemy) >= 0.35);
    let core_in_offense = arena.core.pos.x * fwd > 120.0;
    let core_danger = arena.core.pos.x * fwd < -320.0;

    // 4-Layer Scoring Pipeline: Layer 1 (Kit) -> Layer 2 (Role) -> Layer 3 (Coach Tactics) -> Layer 4 (Wit)
    let score_candidate = |target: MoveTarget, base_score: f32| -> f32 {
        let Some(s_idx) = striker_idx_opt else {
            return base_score;
        };
        let st = &arena.strikers[s_idx];
        let wit_f = st.derived().wit_factor;
        let slot = st.role;

        // Layer 2: Role nudge (Goalie / Midfield / Forward)
        let role_nudge = match slot {
            RoleSlot::Goalie => {
                if target == MoveTarget::Core
                    && (core_danger
                        || (arena.core.pos.x * fwd < -120.0 && arena.core.vel.x * fwd < -60.0))
                {
                    0.95
                } else if matches!(def.category, CardCategory::DefensePlay)
                    || def.tags.contains(&MoveTag::Wall)
                {
                    if core_danger || arena.core.pos.x * fwd < 0.0 {
                        0.70
                    } else {
                        0.25
                    }
                } else if matches!(target, MoveTarget::Striker { team, .. } if team != side) {
                    if let MoveTarget::Striker { team, slot: es } = target {
                        if arena.striker(team, es).pos.x * fwd > -180.0 {
                            -1.15
                        } else {
                            0.25
                        }
                    } else {
                        0.0
                    }
                } else {
                    0.0
                }
            }
            RoleSlot::Midfield => {
                if def.tags.contains(&MoveTag::Support)
                    || def.tags.contains(&MoveTag::ShotCaller)
                    || def.tags.contains(&MoveTag::Marked)
                    || matches!(target, MoveTarget::Striker { team, .. } if team == side)
                {
                    0.45
                } else if target == MoveTarget::Core && arena.core.pos.x.abs() < 420.0 {
                    0.35
                } else {
                    0.0
                }
            }
            RoleSlot::Striker => {
                if target == MoveTarget::Core {
                    if core_in_offense || open_goal {
                        0.55
                    } else {
                        0.35
                    }
                } else if matches!(target, MoveTarget::Striker { team, .. } if team != side) {
                    0.35
                } else {
                    0.0
                }
            }
        };

        // Layer 3: Coach Tactics (FocusOrder + active Coach point tactic + teammate combo synergy)
        let focus_nudge = strategy_target_nudge(st.focus_order, def, target, side);
        let mut tactic_nudge = 0.0_f32;
        if let Some(pt) = arena.point_tactic(side) {
            if pt.card_id == CardId::ExploitOpening && pt.target == target {
                tactic_nudge += 1.30;
            } else if pt.card_id == CardId::PowerPlay
                && (target == MoveTarget::Core || core_in_offense)
            {
                tactic_nudge += 0.40;
            } else if pt.card_id == CardId::DefensiveFormation
                && (matches!(def.category, CardCategory::DefensePlay)
                    || matches!(target, MoveTarget::Striker { team, .. } if team == side))
            {
                tactic_nudge += 0.55;
            }
        }
        let synergy_score = score_teammate_combo_synergy(arena, s_idx, def, target, base_score);
        let synergy_delta = synergy_score - base_score;
        let coach_nudge = focus_nudge + tactic_nudge + synergy_delta;

        // Layer 4: Wit modulates strategic adherence (Role, Coach Tactics, Synergy) & target prioritization cleanly without impairing mechanical aim
        let kit_score = base_score;
        let tactical_scaled = (role_nudge + coach_nudge) * (0.45 + 0.55 * wit_f);
        let strategic_read = match target {
            MoveTarget::Striker { team, slot: es } if team != side => {
                let e = arena.striker(team, es);
                let stag_pct = e.stagger / e.derived().max_stagger.max(1.0);
                let wall_dist = nearest_ko_wall_dir(e.pos).1;
                let dist_e = st.pos.distance(e.pos);
                if wit_f >= 0.45 {
                    let vuln = if stag_pct < 0.45 || (stag_pct < 0.72 && wall_dist < 165.0) {
                        0.65
                    } else {
                        0.0
                    };
                    (wit_f - 0.45) * vuln
                } else {
                    let myopia = if dist_e <= 145.0 {
                        0.30
                    } else if dist_e > 340.0 {
                        -0.35
                    } else {
                        0.0
                    };
                    (0.45 - wit_f) * myopia
                }
            }
            MoveTarget::Core if open_goal && wit_f >= 0.45 => (wit_f - 0.45) * 0.45,
            _ => 0.0,
        };
        kit_score + tactical_scaled + strategic_read
    };

    let check_reach = |slot: RoleSlot, target: MoveTarget| -> bool {
        !enforce_reach || is_target_in_cast_reach(arena, side, slot, def, target)
    };

    match def.target_rule {
        TargetRule::Untargeted => {
            if let Some(slot) = striker_idx_opt
                .map(|si| arena.strikers[si].role)
                .or(match def.owner {
                    CardOwner::Striker(s) => Some(s),
                    CardOwner::Manager => None,
                })
            {
                if slot == RoleSlot::Goalie && card_has_movement_effect(def) {
                    if !check_reach(slot, MoveTarget::None) {
                        return None;
                    }
                    return goalie_movement_intercept(arena, side, def)
                        .map(|_| (MoveTarget::None, score_candidate(MoveTarget::None, 9.6)));
                }
                if !check_reach(slot, MoveTarget::None) {
                    return None;
                }
                let caster = arena.striker(side, slot);
                let is_offensive_untargeted = match def.effects.first() {
                    Some(
                        CardEffect::MeleeStrike { .. }
                        | CardEffect::SpawnProjectile { .. }
                        | CardEffect::LeapSlam { .. }
                        | CardEffect::DashHit { .. }
                        | CardEffect::SpawnFireRing { .. },
                    ) => true,
                    Some(CardEffect::Blueprint(bp)) => {
                        (bp.melee.is_some() && bp.add_self_swarm == 0)
                            || bp.dash.is_some()
                            || bp.projectile.is_some()
                    }
                    _ => false,
                };
                if is_offensive_untargeted {
                    let near_core = caster.pos.distance(arena.core.pos) < 260.0
                        && !matches!(def.effects.first(), Some(CardEffect::SpawnFireRing { .. }));
                    let near_enemy = arena
                        .strikers
                        .iter()
                        .any(|e| e.team == enemy && !e.is_ko() && e.pos.distance(caster.pos) < 250.0);
                    if (!near_core && !near_enemy)
                        || would_blast_core_toward_own_goal(
                            arena,
                            side,
                            caster.pos,
                            def,
                            caster.pos + Vec2::new(fwd * 140.0, 0.0),
                            MoveTarget::None,
                        )
                    {
                        return None;
                    }
                }
                if let Some(res) = score_untargeted_for_striker(arena, side, enemy, fwd, slot, caster, def) {
                    return res.map(|base| (MoveTarget::None, score_candidate(MoveTarget::None, base)));
                }
            }
            let base = match def.id {
                CardId::CoachsOverdrive | CardId::CoachTempoSurge => 9.3,
                CardId::PowerPlay | CardId::DuoTwinBlitz | CardId::DuoCrossfireVolley
                    if open_goal || core_in_offense =>
                {
                    9.0
                }
                CardId::PowerPlay | CardId::DuoTwinBlitz | CardId::DuoCrossfireVolley => 8.2,
                CardId::DefensiveFormation
                | CardId::CoachEmergencyBarrier
                | CardId::DuoFortressCounter
                    if core_danger =>
                {
                    8.9
                }
                CardId::DefensiveFormation
                | CardId::CoachEmergencyBarrier
                | CardId::DuoFortressCounter => 7.4,
                CardId::TacticalPress | CardId::CoachBreakaway => 8.2,
                _ if untargeted_fallback_base_for_striker(def.id).is_some() => {
                    untargeted_fallback_base_for_striker(def.id).unwrap()
                }
                CardId::Brace => {
                    if let Some(slot) = striker_idx_opt
                        .map(|si| arena.strikers[si].role)
                        .or(match def.owner {
                            CardOwner::Striker(s) => Some(s),
                            CardOwner::Manager => None,
                        })
                    {
                        let s = arena.striker(side, slot);
                        if s.stagger / s.derived().max_stagger < 0.65 {
                            8.2
                        } else {
                            4.5
                        }
                    } else {
                        5.0
                    }
                }
                CardId::BasicBlock => {
                    if let Some(slot) = striker_idx_opt
                        .map(|si| arena.strikers[si].role)
                        .or(match def.owner {
                            CardOwner::Striker(s) => Some(s),
                            CardOwner::Manager => None,
                        })
                    {
                        let s = arena.striker(side, slot);
                        let threat = s.stagger / s.derived().max_stagger < 0.78
                            || core_danger
                            || arena.strikers.iter().any(|e| {
                                e.team == enemy && !e.is_ko() && e.pos.distance(s.pos) < 240.0
                            });
                        if s.guard < 90.0 && threat { 7.85 } else { 4.4 }
                    } else {
                        5.0
                    }
                }
                _ => 6.2,
            };
            Some((MoveTarget::None, score_candidate(MoveTarget::None, base)))
        }
        TargetRule::AllyCharacter => {
            let caster_slot = striker_idx_opt
                .map(|si| arena.strikers[si].role)
                .or(match def.owner {
                    CardOwner::Striker(s) => Some(s),
                    CardOwner::Manager => None,
                });
            if let Some(res) = score_ally_target_for_striker(
                arena,
                side,
                enemy,
                caster_slot,
                def,
                &check_reach,
                &score_candidate,
            ) {
                return res;
            }
            let slot = if def.id == CardId::SecondWind {
                RoleSlot::ALL
                    .into_iter()
                    .filter(|r| !arena.striker(side, *r).is_ko())
                    .filter(|r| {
                        caster_slot.is_none_or(|cs| {
                            check_reach(cs, MoveTarget::Striker { team: side, slot: *r })
                        })
                    })
                    .min_by(|a, b| {
                        let sa = arena.striker(side, *a);
                        let sb = arena.striker(side, *b);
                        (sa.stamina / sa.derived().max_stamina)
                            .partial_cmp(&(sb.stamina / sb.derived().max_stamina))
                            .unwrap()
                    })?
            } else {
                [RoleSlot::Striker, RoleSlot::Midfield, RoleSlot::Goalie]
                    .into_iter()
                    .find(|r| {
                        !arena.striker(side, *r).is_ko()
                            && caster_slot.is_none_or(|cs| {
                                check_reach(cs, MoveTarget::Striker { team: side, slot: *r })
                            })
                    })?
            };
            let s = arena.striker(side, slot);
            let base = if def.id == CardId::SecondWind {
                if s.stamina / s.derived().max_stamina < 0.60 {
                    9.0
                } else {
                    7.6
                }
            } else {
                6.5
            };
            let tgt = MoveTarget::Striker { team: side, slot };
            Some((tgt, score_candidate(tgt, base)))
        }
        TargetRule::EnemyCharacter => {
            let caster_slot = striker_idx_opt
                .map(|si| arena.strikers[si].role)
                .or(match def.owner {
                    CardOwner::Striker(s) => Some(s),
                    CardOwner::Manager => None,
                });
            if caster_slot == Some(RoleSlot::Goalie) && card_has_movement_effect(def) {
                return None;
            }
            let mut best: Option<(MoveTarget, f32)> = None;
            for r in RoleSlot::ALL {
                let target_e = arena.striker(enemy, r);
                if target_e.is_ko() || target_e.is_untargetable() {
                    continue;
                }
                let tgt = MoveTarget::Striker { team: enemy, slot: r };
                if let Some(c_slot) = caster_slot {
                    let c_pos = arena.striker(side, c_slot).pos;
                    if !check_reach(c_slot, tgt) {
                        continue;
                    }

                    if would_blast_core_toward_own_goal(
                        arena,
                        side,
                        c_pos,
                        def,
                        target_e.pos,
                        tgt,
                    ) {
                        continue;
                    }
                }
                let stag_pct = target_e.stagger / target_e.derived().max_stagger.max(1.0);
                let base = if let Some(custom_res) =
                    score_enemy_only_target_for_striker(arena, side, caster_slot, def, target_e)
                {
                    let Some(sc) = custom_res else {
                        continue;
                    };
                    sc
                } else if matches!(def.id, CardId::ExploitOpening | CardId::CoachShutdownHex) {
                    8.4
                } else if stag_pct < 0.55 || target_e.has_status(StatusKind::Staggered) {
                    8.7
                } else {
                    7.2
                };
                let prox_tiebreak = caster_slot
                    .map(|c_slot| {
                        let d = arena.striker(side, c_slot).pos.distance(target_e.pos);
                        (1.0 - (d / 500.0).min(1.0)) * 0.05
                    })
                    .unwrap_or(0.0);
                let scored = score_candidate(tgt, base + prox_tiebreak);
                if best.is_none_or(|(_, b_s)| scored > b_s) {
                    best = Some((tgt, scored));
                }
            }
            best
        }
        TargetRule::CoreOrCharacter => {
            let slot = match striker_idx_opt
                .map(|si| arena.strikers[si].role)
                .or(match def.owner {
                    CardOwner::Striker(s) => Some(s),
                    CardOwner::Manager => None,
                }) {
                Some(s) => s,
                None => return Some((MoveTarget::Core, score_candidate(MoveTarget::Core, 5.0))),
            };

            if slot == RoleSlot::Goalie && card_has_movement_effect(def) {
                if check_reach(slot, MoveTarget::Core)
                    && goalie_movement_intercept(arena, side, def).is_some()
                {
                    return Some((MoveTarget::Core, score_candidate(MoveTarget::Core, 10.65)));
                }
                if arena.is_goal_open(side) && arena.core.pos.x * fwd > -520.0 {
                    return None;
                }
            }

            let caster = arena.striker(side, slot);
            if veto_core_or_character_for_striker(arena, side, caster, def) {
                return None;
            }
            let dist_core = caster.pos.distance(arena.core.pos);
            let is_projectile_shot = matches!(def.category, CardCategory::RangedPlay)
                || def.effects.iter().any(|e| {
                    matches!(
                        e,
                        CardEffect::SpawnProjectile { .. }
                            | CardEffect::MarkingShot { .. }
                            | CardEffect::MarkSeekingBolts { .. }
                            | CardEffect::TrueShotVolley { .. }
                            | CardEffect::AerialSalvo { .. }
                            | CardEffect::SpawnButterflies { .. }
                    ) || matches!(e, CardEffect::Blueprint(bp) if bp.projectile.is_some())
                });
            let core_forward_shot_ok =
                if allow_backward_core_projectile_for_striker(arena, caster.id, def, fwd, core_danger)
            {
                true
            } else if is_projectile_shot {
                let c_idx = striker_idx_opt
                    .or_else(|| arena.striker_index(side, slot))
                    .unwrap_or(0);
                let (_, windup) = super::windup::card_windup_tier_and_secs_for_striker(
                    &arena.strikers[c_idx],
                    def,
                );
                let pred_c = predict_ability_aim_pos(arena, c_idx, def, MoveTarget::Core, windup);
                (arena.core.pos - caster.pos).normalize_or(Vec2::ZERO).x * fwd >= 0.10
                    && (pred_c - caster.pos).normalize_or(Vec2::ZERO).x * fwd >= 0.10
            } else {
                true
            };

            let mut candidates: Vec<(MoveTarget, f32)> = Vec::with_capacity(4);

            // 1. Evaluate MoveTarget::Core candidate
            let core_ctx = CoreScoreCtx {
                arena,
                side,
                slot,
                fwd,
                caster,
                dist_core,
                open_goal,
                core_in_offense,
                core_danger,
                take_aim_charge,
            };
            let skip_core_for_combust = should_skip_core_candidate_for_striker(&core_ctx, def);
            let aligned_wall_core = has_special_aligned_core_setup(arena, side, caster, def);
            let min_charge = if def.id == CardId::EstelleWarpShot {
                25.0
            } else {
                56.0
            };
            let skip_core_for_take_aim = def.take_aim
                && !open_goal
                && !core_danger
                && (take_aim_charge < min_charge
                    || (!aligned_wall_core
                        && def.id != CardId::EstelleWarpShot
                        && take_aim_charge < 70.0
                        && caster.stamina < caster.derived().max_stamina - 4.0
                        && !core_in_offense));
            if core_forward_shot_ok
                && !skip_core_for_combust
                && !skip_core_for_take_aim
                && check_reach(slot, MoveTarget::Core)
            {
                let mut core_base: f32 =
                    if let Some(custom_core) = score_core_candidate_for_striker(&core_ctx, def) {
                        custom_core
                    } else {
                        match def.category {
                            CardCategory::StrikePlay => {
                                if dist_core < 270.0 { 8.80 } else { 6.20 }
                            }
                            CardCategory::TempoPlay => {
                                if dist_core < 290.0 { 8.75 } else { 6.30 }
                            }
                            CardCategory::RushPlay => {
                                if dist_core < 420.0 { 8.55 } else { 6.60 }
                            }
                            CardCategory::RangedPlay => {
                                if dist_core < 680.0 { 8.40 } else { 6.10 }
                            }
                            CardCategory::DefensePlay => {
                                if arena.core.pos.x * fwd < 0.0 { 8.40 } else { 5.40 }
                            }
                            _ => 6.40,
                        }
                    };
                if slot == RoleSlot::Goalie
                    && !core_danger
                    && caster.strike_cooldown <= 0.18
                    && matches!(
                        def.effects.first(),
                        Some(
                            CardEffect::SpawnProjectile { .. }
                                | CardEffect::MarkingShot { .. }
                                | CardEffect::MarkSeekingBolts {
                                    stop_core_dead: false,
                                    ..
                                }
                                | CardEffect::FanOfIceVolley { .. }
                                | CardEffect::InstantBeam { .. }
                                | CardEffect::DashHit { .. }
                                | CardEffect::FrostLanceStab { .. }
                        )
                    )
                {
                    let line_dir = (arena.core.pos - caster.pos).normalize_or(Vec2::new(fwd, 0.0));
                    if !ray_segment_clear_of_enemies(
                        arena,
                        enemy,
                        arena.core.pos,
                        arena.core.pos + line_dir * 420.0,
                        28.0,
                    ) {
                        core_base -= 2.40;
                    }
                }
                if (slot == RoleSlot::Goalie && core_danger)
                    || (core_danger && matches!(def.category, CardCategory::DefensePlay))
                {
                    core_base = core_base.max(11.60);
                }
                let max_shot_dist = if let Some(d) = max_core_shot_dist_for_striker(caster.id, def.id) {
                    d
                } else if matches!(def.category, CardCategory::RangedPlay) {
                    640.0
                } else if matches!(
                    def.effects.first(),
                    Some(CardEffect::MeleeStrike { .. } | CardEffect::FrostLanceStab { .. })
                ) {
                    210.0
                } else {
                    440.0
                };
                if open_goal
                    && matches!(
                        def.category,
                        CardCategory::RangedPlay
                            | CardCategory::StrikePlay
                            | CardCategory::RushPlay
                            | CardCategory::TempoPlay
                    )
                    && dist_core < max_shot_dist
                {
                    core_base = core_base.max(11.35);
                } else if custom_offense_core_override_for_striker(&core_ctx, def, &mut core_base) {
                    // handled in Striker AI module
                } else if core_in_offense
                    && matches!(
                        def.category,
                        CardCategory::RangedPlay
                            | CardCategory::StrikePlay
                            | CardCategory::RushPlay
                            | CardCategory::TempoPlay
                    )
                    && dist_core < max_shot_dist
                {
                    core_base = core_base.max(9.50);
                }
                if def.take_aim {
                    core_base += if take_aim_charge >= 99.5 {
                        0.95
                    } else {
                        (take_aim_charge / 100.0) * 0.45
                    };
                }
                adjust_core_score_post_for_striker(&core_ctx, def, &mut core_base);
                candidates.push((MoveTarget::Core, core_base));
            }

            // 2. Evaluate all valid enemy Striker candidates
            for e in &arena.strikers {
                if e.team != enemy || e.is_ko() || e.is_untargetable() {
                    continue;
                }
                let tgt = MoveTarget::Striker {
                    team: enemy,
                    slot: e.role,
                };
                if !check_reach(slot, tgt) {
                    continue;
                }
                if would_blast_core_toward_own_goal(arena, side, caster.pos, def, e.pos, tgt) {
                    continue;
                }
                if let Some(enemy_base) =
                    score_enemy_candidate_for_striker(arena, caster, def, e, take_aim_charge)
                {
                    candidates.push((tgt, enemy_base));
                }
            }

            // 3. Evaluate teammate candidates for beam/storm support abilities (e.g. Era Treasured Ally)
            for (tgt, ally_base) in
                score_ally_in_core_or_char_for_striker(arena, side, caster, def, &check_reach)
            {
                let t_pos = match tgt {
                    MoveTarget::Striker { team, slot: s } => arena.striker(team, s).pos,
                    _ => caster.pos,
                };
                if !would_blast_core_toward_own_goal(arena, side, caster.pos, def, t_pos, tgt) {
                    candidates.push((tgt, ally_base));
                }
            }

            candidates
                .into_iter()
                .map(|(t, base)| (t, score_candidate(t, base)))
                .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        }
    }
}

