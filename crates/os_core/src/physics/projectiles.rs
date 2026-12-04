#[allow(unused_imports)]
use super::*;

pub(super) fn point_to_segment_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_squared();
    if len_sq < 1e-6 {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// Detonates an explosive projectile on impact (e.g. Kai Infernus), triggering an AoE hit, Combust, and Core blast.
pub(super) fn detonate_explosive_projectile(
    arena: &mut ArenaState,
    proj: &mut crate::arena::Projectile,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) {
    let impact_pos = proj.pos;
    let proj_dir = proj
        .vel
        .normalize_or(Vec2::new(proj.owner_team.forward_x(), 0.0));
    let owner_idx_opt = arena.striker_index(proj.owner_team, proj.owner_slot);
    let attacker_id = owner_idx_opt
        .map(|oi| arena.strikers[oi].id)
        .unwrap_or(crate::roster::StrikerId::Kai);
    let pow_mult = owner_idx_opt
        .map(|oi| arena.strikers[oi].derived().power_mult)
        .unwrap_or(1.0);

    events.push(SimEvent {
        step: step_num,
        message: "INFERNUS EXPLOSION!".to_string(),
        world_pos: Some(impact_pos),
        tag: EventTag::FireExplosion {
            radius_px: proj.explode_radius.round().clamp(1.0, 2000.0) as u16,
            attacker_id,
        },
    });
    arena.beams.push(BeamFlash {
        from: impact_pos,
        to: impact_pos,
        width: proj.explode_radius * 2.0,
        team: proj.owner_team,
        style: BeamStyle::ShockRing,
        card_id: Some(proj.card_id),
        remaining: 0.30,
        max_duration: 0.30,
    });

    for idx in 0..arena.strikers.len() {
        if arena.strikers[idx].team == proj.owner_team
            || arena.strikers[idx].is_ko()
            || arena.strikers[idx].is_untargetable()
            || arena.strikers[idx].airborne_height() > 24.0
        {
            continue;
        }
        let e_rad = arena.strikers[idx].derived().radius;
        let e_pos = arena.strikers[idx].pos;
        if e_pos.distance(impact_pos) <= proj.explode_radius + e_rad {
            let e_slot = arena.strikers[idx].role;
            proj.hit_enemies.push(e_slot);
            let radial = (e_pos - impact_pos).normalize_or(proj_dir);
            let kb_dir = (proj_dir * 0.65 + radial * 0.35).normalize_or(proj_dir);
            if apply_hit_to_striker_ext(
                arena,
                idx,
                Some((proj.owner_team, proj.owner_slot)),
                proj.damage,
                proj.knockback,
                kb_dir,
                proj.slow_on_hit,
                proj.combust_on_hit,
                step_num,
                events,
            ) && proj.burn_stacks > 0.0
            {
                arena.strikers[idx].add_burn(proj.burn_stacks, 4.5);
            }
        }
    }

    if arena.core.pos.distance(impact_pos) <= proj.explode_radius + arena.core.radius {
        if let Some(oi) = owner_idx_opt {
            let radial = (arena.core.pos - impact_pos).normalize_or(proj_dir);
            let c_dir = (proj_dir * 0.75 + radial * 0.25).normalize_or(proj_dir);
            strike_core_along_attack(
                arena,
                oi,
                c_dir,
                proj.core_speed * pow_mult,
                10.0,
                step_num,
                events,
            );
        }
    }

    proj.remaining = 0.0;
}


pub(super) fn step_orbs_projectiles_and_core(
    arena: &mut ArenaState,
    phys: &crate::data_db::PhysicsConfig,
    dt: f32,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) -> Option<TeamSide> {
    // 4. Power Orb pickups
    for orb in &mut arena.orbs {
        if !orb.active {
            continue;
        }
        for idx in 0..arena.strikers.len() {
            if arena.strikers[idx].is_ko() || arena.strikers[idx].airborne_height() > 24.0 {
                continue;
            }
            let rad = arena.strikers[idx].derived().radius;
            if arena.strikers[idx].pos.distance(orb.pos) <= rad + orb.radius {
                let max_stag = arena.strikers[idx].derived().max_stagger;
                let s = &mut arena.strikers[idx];
                s.stagger = (s.stagger + max_stag * 0.25).min(max_stag);
                s.energy = (s.energy + 25.0).min(100.0);
                s.xp_in_match += 15;
                s.contribution.orbs_collected += 1;
                s.add_status(StatusKind::Haste, 1.8, 0.8);
                orb.active = false;
                orb.respawn_timer = orb.respawn_duration;
                events.push(SimEvent {
                    step: step_num,
                    message: format!("{} picked up a Power Orb!", s.name),
                    world_pos: Some(orb.pos),
                    tag: EventTag::PowerOrb,
                });
                break;
            }
        }
    }

    // 4b. Tofu Dish & Soondubu pickups (Dubu Master Chef)
    let mut dishes = std::mem::take(&mut arena.tofu_dishes);
    dishes.retain_mut(|d| {
        if d.flight_duration > 0.0 && d.flight_elapsed < d.flight_duration {
            d.flight_elapsed = (d.flight_elapsed + dt).min(d.flight_duration);
        } else {
            d.remaining -= dt;
        }
        d.remaining > 0.0
    });
    dishes.retain(|dish| {
        if dish.flight_duration > 0.0 && dish.flight_elapsed < dish.flight_duration {
            return true;
        }
        let mut eaten = false;
        let has_chef_on_team = arena
            .strikers
            .iter()
            .any(|s| s.team == dish.team && s.has_awakening(AwakeningId::FiveStarChef));
        let chef_mult = if has_chef_on_team { 1.4 } else { 1.0 };

        for idx in 0..arena.strikers.len() {
            if arena.strikers[idx].team != dish.team || arena.strikers[idx].is_ko() {
                continue;
            }
            if dish.soondubu_kind.is_some() && !arena.strikers[idx].can_eat_food() {
                continue;
            }
            let rad = arena.strikers[idx].derived().radius;
            if arena.strikers[idx].pos.distance(dish.pos) <= rad + dish.radius {
                if let Some(kind) = dish.soondubu_kind {
                    let s = &mut arena.strikers[idx];
                    s.eat_one_food();
                    match kind {
                        crate::cards::SoondubuKind::Spicy => {
                            s.add_burn(1.0, 5.0);
                            s.add_status(StatusKind::SpicyHeat, 4.2, 1.0);
                            events.push(SimEvent {
                                step: step_num,
                                message: format!("SPICY SOONDUBU! {} deals +1 Burn", s.name),
                                world_pos: Some(dish.pos),
                                tag: EventTag::PowerOrb,
                            });
                        }
                        crate::cards::SoondubuKind::Soupy => {
                            s.add_status(StatusKind::SoupyBroth, 4.2, 0.5);
                            events.push(SimEvent {
                                step: step_num,
                                message: format!("SOUPY SOONDUBU! {} Evade cost halved", s.name),
                                world_pos: Some(dish.pos),
                                tag: EventTag::PowerOrb,
                            });
                        }
                    }
                    eaten = true;
                    break;
                }
                let d = arena.strikers[idx].derived();
                let s = &mut arena.strikers[idx];
                s.stagger = (s.stagger + dish.heal_stagger * chef_mult).min(d.max_stagger);
                s.stamina = (s.stamina + dish.restore_stamina * chef_mult).min(d.max_stamina);
                s.add_status(StatusKind::Empowered, 2.8, 1.0);
                s.add_status(StatusKind::Haste, 2.5, 1.0);
                if dish.grant_wildfire {
                    s.add_status(StatusKind::WildfireAura, 3.5, 2.0);
                }
                if dish.grant_supercharge || has_chef_on_team {
                    s.add_status(StatusKind::Supercharged, 3.2, 0.9);
                }
                events.push(SimEvent {
                    step: step_num,
                    message: format!("TOFU DISH! {} powered up!", s.name),
                    world_pos: Some(dish.pos),
                    tag: EventTag::PowerOrb,
                });
                eaten = true;
                break;
            }
        }
        !eaten
    });
    arena.tofu_dishes = dishes;

    // 5. Projectiles movement (homing, Fire Wall 3-way split, ally buff pass, debuffs) & collisions
    let mut projectiles = std::mem::take(&mut arena.projectiles);
    let mut spawned_splits: Vec<Projectile> = Vec::new();
    for proj in &mut projectiles {
        if let Some(dslot) = proj.direct_seek_slot {
            if proj.vel.length_squared() > 1.0 {
                let speed = proj.vel.length();
                if let Some(tpt) = arena
                    .strikers
                    .iter()
                    .find(|s| {
                        s.team == proj.owner_team.opposite()
                            && s.role == dslot
                            && !s.is_ko()
                            && !s.is_untargetable()
                    })
                    .map(|s| s.pos)
                {
                    let cur_dir = proj.vel / speed;
                    let desired = (tpt - proj.pos).normalize_or(cur_dir);
                    let cur_ang = cur_dir.y.atan2(cur_dir.x);
                    let des_ang = desired.y.atan2(desired.x);
                    let mut diff = des_ang - cur_ang;
                    while diff > std::f32::consts::PI {
                        diff -= std::f32::consts::TAU;
                    }
                    while diff < -std::f32::consts::PI {
                        diff += std::f32::consts::TAU;
                    }
                    let max_turn = 18.0 * dt;
                    let next_ang = cur_ang + diff.clamp(-max_turn, max_turn);
                    proj.vel = Vec2::new(next_ang.cos(), next_ang.sin()) * speed;
                }
            }
        } else if proj.seeks_marked && proj.vel.length_squared() > 1.0 {
            let speed = proj.vel.length();
            let already_hit = |mt: crate::arena::MarkedTargetId, p: &Projectile| -> bool {
                match mt {
                    crate::arena::MarkedTargetId::EnemyStriker(slot) => p.hit_enemies.contains(&slot),
                    crate::arena::MarkedTargetId::Core => p.hit_core,
                }
            };
            if let Some(mt) = proj.assigned_mark_target {
                if already_hit(mt, proj) {
                    if proj.card_id == crate::cards::CardId::EstelleTrueShot {
                        proj.seeks_marked = false;
                        proj.assigned_mark_target = None;
                    } else {
                        proj.assigned_mark_target = None;
                    }
                }
            }
            if proj.seeks_marked {
                let mut target_pt = proj.assigned_mark_target.and_then(|mt| {
                    arena.resolve_marked_target_pos(proj.owner_team, mt)
                });
                if target_pt.is_none() {
                    if let Some((mt, pt)) = arena
                        .marked_targets_for(proj.owner_team, proj.pos)
                        .into_iter()
                        .find(|(mt, _)| !already_hit(*mt, proj))
                    {
                        proj.assigned_mark_target = Some(mt);
                        target_pt = Some(pt);
                    }
                }
                if let Some(tpt) = target_pt {
                    let cur_dir = proj.vel / speed;
                    let desired = (tpt - proj.pos).normalize_or(cur_dir);
                    let cur_ang = cur_dir.y.atan2(cur_dir.x);
                    let des_ang = desired.y.atan2(desired.x);
                    let mut diff = des_ang - cur_ang;
                    while diff > std::f32::consts::PI {
                        diff -= std::f32::consts::TAU;
                    }
                    while diff < -std::f32::consts::PI {
                        diff += std::f32::consts::TAU;
                    }
                    let max_turn = proj.homing_strength.max(10.5) * dt;
                    let next_ang = cur_ang + diff.clamp(-max_turn, max_turn);
                    proj.vel = Vec2::new(next_ang.cos(), next_ang.sin()) * speed;
                }
            }
        } else if proj.homing_strength > 0.0 && proj.vel.length_squared() > 1.0 {
            let speed = proj.vel.length();
            let fwd = proj.owner_team.forward_x();
            let nearest_enemy = arena
                .strikers
                .iter()
                .filter(|e| {
                    e.team != proj.owner_team
                        && !e.is_ko()
                        && !e.is_untargetable()
                        && e.pos.distance(proj.pos) < 520.0
                        && (e.pos.x - proj.pos.x) * fwd >= -25.0
                })
                .min_by(|a, b| {
                    a.pos
                        .distance_squared(proj.pos)
                        .partial_cmp(&b.pos.distance_squared(proj.pos))
                        .unwrap()
                })
                .map(|e| e.pos);
            let fallback_core =
                ((arena.core.pos.x - proj.pos.x) * fwd >= 15.0).then_some(arena.core.pos);
            if let Some(target_pt) = nearest_enemy.or(fallback_core) {
                let desired = (target_pt - proj.pos).normalize_or(proj.vel / speed);
                let cur_dir = proj.vel / speed;
                let blended = cur_dir
                    .lerp(desired, (proj.homing_strength * dt).min(0.65))
                    .normalize_or(cur_dir);
                proj.vel = blended * speed;
            }
        }
        let prev_proj_pos = proj.pos;
        proj.pos += proj.vel * dt;
        proj.remaining -= dt;

        // Fire Wall: firing a friendly shot through Kai's Fire Wall splits it into 3 (0°, +30°, -30°)
        if proj.remaining > 0.0 && proj.vel.length_squared() > 1.0 {
            for wall in &arena.fire_walls {
                if wall.owner_team != proj.owner_team
                    || wall.remaining <= 0.0
                    || proj.split_wall_ids.contains(&wall.id)
                {
                    continue;
                }
                let hit_wall = [0.0_f32, 0.5, 1.0].into_iter().any(|t| {
                    let pt = prev_proj_pos.lerp(proj.pos, t);
                    point_to_segment_dist(pt, wall.p0, wall.p1)
                        <= wall.thickness * 0.65 + proj.radius * 0.45
                });
                if hit_wall {
                    proj.split_wall_ids.push(wall.id);
                    let base_ang = proj.vel.y.atan2(proj.vel.x);
                    let spd = proj.vel.length();
                    for offset in [std::f32::consts::FRAC_PI_6, -std::f32::consts::FRAC_PI_6] {
                        let mut branch = proj.clone();
                        branch.id = arena.alloc_id();
                        let ang = base_ang + offset;
                        branch.vel = Vec2::new(ang.cos(), ang.sin()) * spd;
                        branch.hit_enemies.clear();
                        branch.buffed_allies.clear();
                        branch.hit_core = false;
                        spawned_splits.push(branch);
                    }
                    events.push(SimEvent {
                        step: step_num,
                        message: "FIRE WALL SPLIT! x3".to_string(),
                        world_pos: Some(proj.pos),
                        tag: EventTag::ProjectileSplit { count: 3 },
                    });
                    break;
                }
            }
        }

        let (abs_zero, cursed_ground) = arena
            .striker_index(proj.owner_team, proj.owner_slot)
            .map(|oi| {
                (
                    arena.strikers[oi].has_awakening(AwakeningId::AbsoluteZero),
                    arena.strikers[oi].has_awakening(AwakeningId::CursedGround),
                )
            })
            .unwrap_or((false, false));

        if proj.explode_radius > 0.0 {
            let mut impact_pt: Option<Vec2> = None;
            let (core_d, core_pt) =
                distance_point_to_segment(arena.core.pos, prev_proj_pos, proj.pos);
            if core_d <= proj.radius + arena.core.radius {
                impact_pt = Some(core_pt);
            }
            if impact_pt.is_none() {
                for st in &arena.strikers {
                    if st.team != proj.owner_team
                        && !st.is_ko()
                        && !st.is_untargetable()
                        && st.airborne_height() <= 24.0
                    {
                        let (sd, spt) = distance_point_to_segment(st.pos, prev_proj_pos, proj.pos);
                        if sd <= proj.radius + st.derived().radius {
                            impact_pt = Some(spt);
                            break;
                        }
                    }
                }
            }
            if impact_pt.is_none() {
                for c in &arena.creations {
                    if c.owner_team != proj.owner_team {
                        let (cd, cpt) = distance_point_to_segment(c.pos, prev_proj_pos, proj.pos);
                        if cd <= proj.radius + c.radius {
                            impact_pt = Some(cpt);
                            break;
                        }
                    }
                }
            }
            let hit_wall = proj.pos.x.abs() >= ARENA_HALF_W - proj.radius
                || proj.pos.y.abs() >= ARENA_HALF_H - proj.radius;
            if impact_pt.is_some() || hit_wall {
                if let Some(pt) = impact_pt {
                    proj.pos = pt;
                } else if hit_wall {
                    proj.pos = Vec2::new(
                        proj.pos
                            .x
                            .clamp(-ARENA_HALF_W + proj.radius, ARENA_HALF_W - proj.radius),
                        proj.pos
                            .y
                            .clamp(-ARENA_HALF_H + proj.radius, ARENA_HALF_H - proj.radius),
                    );
                }
                detonate_explosive_projectile(arena, proj, step_num, events);
                continue;
            }
        }

        for idx in 0..arena.strikers.len() {
            let team = arena.strikers[idx].team;
            let slot = arena.strikers[idx].role;
            if arena.strikers[idx].is_ko()
                || arena.strikers[idx].is_untargetable()
                || arena.strikers[idx].airborne_height() > 24.0
            {
                continue;
            }
            let rad = arena.strikers[idx].derived().radius;
            let swept_dist = point_to_segment_dist(arena.strikers[idx].pos, prev_proj_pos, proj.pos);
            if team == proj.owner_team {
                if !proj.buffed_allies.contains(&slot) && swept_dist <= proj.radius + rad {
                    let mut did_buff = false;
                    if proj.ally_shield_on_pass > 0.0 {
                        arena.strikers[idx].add_guard(proj.ally_shield_on_pass);
                        did_buff = true;
                    }
                    if proj.ally_empower_on_pass > 0 {
                        arena.strikers[idx].add_treasured_empower(proj.ally_empower_on_pass, 4.9);
                        did_buff = true;
                    }
                    if did_buff {
                        proj.buffed_allies.push(slot);
                    }
                }
                continue;
            }
            if proj.hit_enemies.contains(&slot) {
                continue;
            }
            if swept_dist <= proj.radius + rad {
                proj.hit_enemies.push(slot);
                let kb_dir = if proj.vel.length_squared() > 1e-4 {
                    proj.vel.normalize()
                } else {
                    Vec2::X
                };
                if apply_hit_to_striker_ext(
                    arena,
                    idx,
                    Some((proj.owner_team, proj.owner_slot)),
                    proj.damage,
                    proj.knockback,
                    kb_dir,
                    proj.slow_on_hit,
                    proj.combust_on_hit,
                    step_num,
                    events,
                ) {
                    if proj.burn_stacks > 0.0 {
                        arena.strikers[idx].add_burn(proj.burn_stacks, 4.5);
                    }
                    if proj.chill_stacks > 0.0 {
                        let thresh = if abs_zero { 4.0 } else { 5.0 };
                        if arena.strikers[idx].add_chill(proj.chill_stacks, 6.0, thresh) {
                            let cname = arena.strikers[idx].name.clone();
                            let cpos = arena.strikers[idx].pos;
                            events.push(SimEvent {
                                step: step_num,
                                message: format!("{} FROZEN!", cname),
                                world_pos: Some(cpos),
                                tag: EventTag::Info,
                            });
                            if arena.strikers[idx].interrupt_armed_moves() {
                                events.push(SimEvent {
                                    step: step_num,
                                    message: format!("INTERRUPTED! {}", cname),
                                    world_pos: Some(cpos),
                                    tag: EventTag::HeavyHit,
                                });
                            }
                        }
                    }
                    if proj.apply_shrunk_hex {
                        let dur = if cursed_ground { 5.6 } else { 4.0 };
                        arena.strikers[idx].add_status(StatusKind::Shrunk, dur, 1.0);
                        arena.strikers[idx].add_status(StatusKind::Hexed, dur, 1.0);
                    }
                    if proj.curse_on_hit > 0 {
                        let dur = if cursed_ground { 5.5 } else { 3.95 };
                        let mut rng = arena.rng_state;
                        arena.strikers[idx].add_curse(proj.curse_on_hit, dur, &mut rng);
                        arena.rng_state = rng;
                    }
                    if proj.apply_mark_duration > 0.0 {
                        arena.strikers[idx].add_status(
                            StatusKind::Marked,
                            proj.apply_mark_duration,
                            1.0,
                        );
                    }
                    if proj.stun_duration > 0.0
                        && !arena.strikers[idx].has_status(StatusKind::StatusImmune)
                    {
                        arena.strikers[idx].hitstun_timer =
                            arena.strikers[idx].hitstun_timer.max(proj.stun_duration);
                        let sname = arena.strikers[idx].name.clone();
                        let spos = arena.strikers[idx].pos;
                        if arena.strikers[idx].interrupt_armed_moves() {
                            events.push(SimEvent {
                                step: step_num,
                                message: format!("INTERRUPTED! {}", sname),
                                world_pos: Some(spos),
                                tag: EventTag::HeavyHit,
                            });
                        }
                    }
                }
                if proj.card_id == crate::cards::CardId::EstelleTrueShot
                    && proj.assigned_mark_target
                        == Some(crate::arena::MarkedTargetId::EnemyStriker(slot))
                {
                    proj.seeks_marked = false;
                    proj.assigned_mark_target = None;
                }
                if !proj.pierce_players {
                    proj.remaining = 0.0;
                    break;
                }
            }
        }

        let direct_target_alive = proj.direct_seek_slot.is_some_and(|ds| {
            arena.strikers.iter().any(|s| {
                s.team == proj.owner_team.opposite()
                    && s.role == ds
                    && !s.is_ko()
                    && !s.is_untargetable()
            })
        });
        if proj.remaining > 0.0
            && !proj.hit_core
            && !direct_target_alive
            && point_to_segment_dist(arena.core.pos, prev_proj_pos, proj.pos)
                <= proj.radius + arena.core.radius
        {
            proj.hit_core = true;
            if proj.apply_mark_duration > 0.0 {
                arena
                    .core
                    .mark_for_team(proj.owner_team, proj.apply_mark_duration);
            }
            if proj.stop_core_dead {
                arena.core.vel = Vec2::ZERO;
                arena.core.spin_boost_timer = 0.0;
                arena.core.flame_charge_timer = 0.0;
                arena.core.accel_timer = 0.0;
                arena.core.curve_spin = 0.0;
                arena.core.overcharge_pierce = false;
                arena.core.record_touch(proj.owner_team, proj.owner_slot, false);
                events.push(SimEvent {
                    step: step_num,
                    message: "CORE STOPPED!".to_string(),
                    world_pos: Some(arena.core.pos),
                    tag: EventTag::HeavyHit,
                });
            } else if let Some(owner_idx) = arena.striker_index(proj.owner_team, proj.owner_slot) {
                let pow_mult = arena.strikers[owner_idx].derived().power_mult;
                let raw_dir = proj
                    .vel
                    .normalize_or(Vec2::new(proj.owner_team.forward_x(), 0.0));
                let proj_dir = if arena.strikers[owner_idx].role == RoleSlot::Goalie
                    && arena.core.pos.x * proj.owner_team.forward_x() < -120.0
                {
                    let wit_f = arena.strikers[owner_idx].derived().wit_factor;
                    let clear_dir = ai::choose_best_core_shot_dir(
                        arena,
                        proj.owner_team,
                        proj.owner_slot,
                        arena.core.pos,
                        Vec2::new(-proj.owner_team.forward_x() * ARENA_HALF_W, 0.0),
                    );
                    raw_dir
                        .lerp(clear_dir, 0.35 + 0.65 * wit_f)
                        .normalize_or(clear_dir)
                } else {
                    raw_dir
                };
                strike_core_along_attack(
                    arena,
                    owner_idx,
                    proj_dir,
                    proj.core_speed * pow_mult,
                    8.0,
                    step_num,
                    events,
                );
                if proj.spin_overcharge {
                    arena.core.spin_boost_timer = arena.core.spin_boost_timer.max(3.5);
                    arena.core.overcharge_pierce = true;
                }
                if proj.curve_spin.abs() > 1.0 {
                    arena.core.curve_spin =
                        proj.curve_spin * if proj_dir.y >= 0.0 { -1.0 } else { 1.0 };
                }
                if proj.refund_stam_on_core > 0.0 {
                    let max_stam = arena.strikers[owner_idx].derived().max_stamina;
                    arena.strikers[owner_idx].stamina =
                        (arena.strikers[owner_idx].stamina + proj.refund_stam_on_core).min(max_stam);
                }
            }
            if proj.card_id == crate::cards::CardId::EstelleTrueShot
                && proj.assigned_mark_target == Some(crate::arena::MarkedTargetId::Core)
            {
                proj.seeks_marked = false;
                proj.assigned_mark_target = None;
            }
            if !proj.pierce_players && !proj.pierce_core {
                proj.remaining = 0.0;
            }
        }
        if proj.remaining > 0.0 && !proj.pierce_players && proj.explode_radius <= 0.0 {
            for c in &mut arena.creations {
                if c.owner_team != proj.owner_team
                    && point_to_segment_dist(c.pos, prev_proj_pos, proj.pos)
                        <= proj.radius + c.radius
                {
                    c.remaining = (c.remaining - 0.90).max(0.0);
                    proj.remaining = 0.0;
                    break;
                }
            }
        }
    }
    projectiles.extend(spawned_splits);
    projectiles.retain(|p| {
        p.remaining > 0.0
            && p.pos.x.abs() <= ARENA_HALF_W
            && p.pos.y.abs() <= ARENA_HALF_H
    });
    arena.projectiles = projectiles;

    // 6. Core movement (4 sub-steps for zero Goalie tunneling) + Sub-step Strikes & Body Blocks + Creations + Barriers
    let sub_dt = dt * 0.25;
    for _ in 0..4 {
        arena.core.spin_boost_timer = (arena.core.spin_boost_timer - sub_dt).max(0.0);
        arena.core.flame_charge_timer = (arena.core.flame_charge_timer - sub_dt).max(0.0);
        arena.core.accel_timer = (arena.core.accel_timer - sub_dt).max(0.0);
        if arena.core.curve_spin.abs() > 1.0 && arena.core.vel.length_squared() > 100.0 {
            let dir = arena.core.vel.normalize();
            let perp = Vec2::new(-dir.y, dir.x);
            arena.core.vel += perp * arena.core.curve_spin * sub_dt;
            arena.core.curve_spin *= (-1.8 * sub_dt).exp();
        }
        arena.core.pos += arena.core.vel * sub_dt;
        if arena.core.accel_timer > 0.0 && arena.core.vel.length_squared() > 25.0 {
            let spd = (arena.core.vel.length() + 420.0 * sub_dt).min(phys.max_core_speed);
            arena.core.vel = arena.core.vel.normalize() * spd;
        } else {
            let drag = if arena.core.spin_boost_timer > 0.0 { 0.12 } else { 0.42 };
            if arena.core.vel.length() > 380.0 {
                arena.core.vel *= (-drag * sub_dt).exp();
            }
        }

        // 6a. Sub-step reactive Basic Strikes (prevents fast shots passing between striker ticks)
        for s_idx in 0..arena.strikers.len() {
            let s = &arena.strikers[s_idx];
            if s.is_ko()
                || s.hitstun_timer > 0.0
                || s.has_status(StatusKind::Frozen)
                || s.has_status(StatusKind::Staggered)
                || s.active_dash.is_some()
                || s.active_leap.as_ref().is_some_and(|l| l.slam_on_land)
                || s.knockback_vel.length() > 125.0
                || s.strike_cooldown > 0.0
            {
                continue;
            }
            let d = s.derived();
            let reach = d.radius + arena.core.radius + 30.0;
            if s.pos.distance(arena.core.pos) <= reach {
                let team = s.team;
                let role = s.role;
                let cd_mult = if role == RoleSlot::Goalie {
                    phys.goalie_strike_cooldown_mult
                } else {
                    1.0
                };
                arena.strikers[s_idx].strike_cooldown = d.strike_cooldown * cd_mult;
                let dir = ai::choose_best_core_shot_dir(
                    arena,
                    team,
                    role,
                    arena.core.pos,
                    Vec2::new(-team.forward_x() * ARENA_HALF_W, 0.0),
                );
                strike_core(arena, s_idx, dir, d.core_hit_speed, 12.0, step_num, events);
            }
        }

        // 6b. Core phases cleanly through alive player bodies (only Strikes, Abilities, Creations, Barriers & Walls affect it)

        for c in &arena.creations {
            let diff = arena.core.pos - c.pos;
            let min_d = arena.core.radius + c.radius;
            let d = diff.length();
            if d < min_d && d > 1e-4 {
                let n = diff / d;
                arena.core.pos = c.pos + n * min_d;
                if arena.core.vel.dot(n) < 0.0 {
                    arena.core.vel = arena.core.vel - 2.0 * arena.core.vel.dot(n) * n;
                }
            }
        }

        for b_idx in 0..arena.barriers.len() {
            if !arena.barriers[b_idx].alive || arena.barriers[b_idx].hit_cooldown > 0.0 {
                continue;
            }
            let b_pos = arena.barriers[b_idx].pos;
            let b_rad = arena.barriers[b_idx].radius;
            let b_team = arena.barriers[b_idx].team;
            let diff = arena.core.pos - b_pos;
            let min_d = arena.core.radius + b_rad;
            let d = diff.length();
            if d < min_d && d > 1e-4 {
                let n = diff / d;
                arena.core.pos = b_pos + n * (min_d + 2.0);
                arena.barriers[b_idx].alive = false;
                arena.barriers[b_idx].hit_cooldown = 0.25;

                if let Some((touch_team, touch_slot)) = arena.core.last_touched_by {
                    if touch_team != b_team {
                        if let Some(idx) = arena.striker_index(touch_team, touch_slot) {
                            arena.strikers[idx].contribution.barriers_broken += 1;
                            arena.strikers[idx].xp_in_match += 14;
                        }
                        if arena
                            .point_tactic(touch_team)
                            .is_some_and(|t| t.card_id == crate::cards::CardId::PowerPlay)
                        {
                            for ally in arena.strikers.iter_mut() {
                                if ally.team == touch_team && !ally.is_ko() {
                                    let max_s = ally.derived().max_stamina;
                                    ally.stamina = (ally.stamina + 5.0).min(max_s);
                                }
                            }
                        }
                        if arena.core.flame_charge_timer > 0.0 {
                            arena.core.flame_charge_timer = 0.0;
                            trigger_burn_splash(
                                arena,
                                touch_team,
                                touch_slot,
                                b_pos,
                                140.0,
                                45.0,
                                1.5,
                                step_num,
                                events,
                            );
                        }
                    }
                }
                let stopwatch_team = match arena.core.last_touched_by {
                    Some((t, _)) if t != b_team => Some(t),
                    Some(_) => None,
                    None => Some(b_team.opposite()),
                };
                if let Some(sw_team) = stopwatch_team {
                    if arena.team_has_relic(sw_team, CoachRelicId::ClutchStopwatch) {
                        for ally in arena.strikers.iter_mut() {
                            if ally.team == sw_team && !ally.is_ko() {
                                let max_s = ally.derived().max_stamina;
                                ally.stamina = (ally.stamina + 20.0).min(max_s);
                            }
                        }
                    }
                }

                if arena.core.overcharge_pierce {
                    arena.core.overcharge_pierce = false;
                    let next_target = arena
                        .barriers
                        .iter()
                        .find(|other| other.team == b_team && other.alive)
                        .map(|other| other.pos)
                        .unwrap_or_else(|| {
                            Vec2::new(
                                if b_team == TeamSide::Player {
                                    -ARENA_HALF_W
                                } else {
                                    ARENA_HALF_W
                                },
                                0.0,
                            )
                        });
                    let spd = arena.core.vel.length().max(820.0) * 0.95;
                    let p_dir = (next_target - arena.core.pos).normalize_or(-n);
                    arena.core.vel = p_dir * spd;
                    events.push(SimEvent {
                        step: step_num,
                        message: "OVERCHARGED PIERCE!".to_string(),
                        world_pos: Some(b_pos),
                        tag: EventTag::Info,
                    });
                } else if arena.core.vel.dot(n) < 0.0 {
                    arena.core.vel = (arena.core.vel - 2.0 * arena.core.vel.dot(n) * n) * 0.88;
                }

                let remaining = arena.alive_barriers_count(b_team);
                let side_label = if b_team == TeamSide::Player {
                    "Your Club"
                } else {
                    "Rival"
                };
                let msg = if remaining == 0 {
                    let g_idx = ArenaState::team_gate_index(b_team);
                    arena.goal_gate_open[g_idx] = 0.0;
                    arena.goal_gate_unlock_delay[g_idx] = GOAL_GATE_UNLOCK_DELAY;
                    format!("{} Barriers down! Goal Gate sliding open...", side_label)
                } else {
                    format!("{} Shield shattered! ({} left)", side_label, remaining)
                };
                events.push(SimEvent {
                    step: step_num,
                    message: msg,
                    world_pos: Some(b_pos),
                    tag: EventTag::BarrierBroken,
                });
            }
        }

        let r = arena.core.radius;
        if arena.core.pos.y <= -ARENA_HALF_H + r {
            arena.core.pos.y = -ARENA_HALF_H + r;
            arena.core.vel.y = arena.core.vel.y.abs();
        } else if arena.core.pos.y >= ARENA_HALF_H - r {
            arena.core.pos.y = ARENA_HALF_H - r;
            arena.core.vel.y = -arena.core.vel.y.abs();
        }

        if arena.core.pos.x <= -ARENA_HALF_W + r {
            if arena.is_core_in_open_goal_gap(TeamSide::Player, arena.core.pos.y, r)
                && !arena.lab_sandbox_mode
            {
                return Some(TeamSide::Opponent);
            }
            arena.core.pos.x = -ARENA_HALF_W + r;
            arena.core.vel.x = arena.core.vel.x.abs() * 0.92;
        } else if arena.core.pos.x >= ARENA_HALF_W - r {
            if arena.is_core_in_open_goal_gap(TeamSide::Opponent, arena.core.pos.y, r)
                && !arena.lab_sandbox_mode
            {
                return Some(TeamSide::Player);
            }
            arena.core.pos.x = ARENA_HALF_W - r;
            arena.core.vel.x = -arena.core.vel.x.abs() * 0.92;
        }
    }

    None
}
