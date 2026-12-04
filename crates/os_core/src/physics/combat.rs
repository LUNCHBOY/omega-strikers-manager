#[allow(unused_imports)]
use super::*;

pub fn compute_impact_hitstop_and_hitstun(
    final_dmg: f32,
    final_kb: f32,
    max_stag: f32,
    is_now_staggered: bool,
    fresh_stagger_break: bool,
    phys: &crate::data_db::PhysicsConfig,
) -> (f32, f32) {
    let stag_ratio = (final_dmg / max_stag.max(200.0)).clamp(0.0, 1.0);
    let impact_power = final_kb.max(final_dmg * 1.15) + stag_ratio * 110.0;

    let stun_secs = if final_dmg < 15.0 && final_kb < 80.0 && !is_now_staggered {
        0.0
    } else if is_now_staggered {
        phys.hitstun_heavy_secs
    } else {
        let stun_t = ((final_kb - 80.0) / (300.0 - 80.0)).clamp(0.0, 1.0);
        phys.hitstun_light_secs + (phys.hitstun_heavy_secs - phys.hitstun_light_secs) * stun_t
    };

    let stop_secs = if impact_power < 225.0 && !fresh_stagger_break {
        0.0
    } else {
        let stop_t = ((impact_power - 225.0) / (540.0 - 225.0)).clamp(0.0, 1.0);
        let mut stop = phys.hitstop_light_secs
            + (phys.hitstop_heavy_secs - phys.hitstop_light_secs) * stop_t.powf(1.25);
        if fresh_stagger_break {
            stop = stop.max(phys.hitstop_heavy_secs) + 0.045;
        }
        stop
    };

    (stop_secs, stun_secs)
}

pub(crate) fn apply_arena_hitstop(
    arena: &mut ArenaState,
    desired_secs: f32,
    bypass_cooldown: bool,
    cooldown_secs: f32,
    heavy_threshold: f32,
) {
    if desired_secs <= 0.0 {
        return;
    }
    if bypass_cooldown {
        arena.hitstop_remaining = arena.hitstop_remaining.max(desired_secs);
        arena.hitstop_cooldown = arena.hitstop_cooldown.max(cooldown_secs);
    } else if arena.hitstop_cooldown > 0.0 {
        if desired_secs >= heavy_threshold {
            arena.hitstop_remaining = arena.hitstop_remaining.max(desired_secs * 0.5);
        }
    } else {
        arena.hitstop_remaining = arena.hitstop_remaining.max(desired_secs);
        if desired_secs >= 0.02 {
            arena.hitstop_cooldown = cooldown_secs;
        }
    }
}

pub(super) fn record_striker_attacker(victim: &mut StrikerEntity, atk_team: TeamSide, atk_slot: RoleSlot) {
    if victim.last_hit_by == Some((atk_team, atk_slot)) {
        victim.last_hit_age = 0.0;
        return;
    }
    if let Some((prev_team, prev_slot)) = victim.last_hit_by {
        if prev_team == atk_team && prev_slot != atk_slot && victim.last_hit_age <= 6.5 {
            victim.prev_hit_by = Some((prev_team, prev_slot, victim.last_hit_age));
        } else if prev_team != atk_team {
            victim.prev_hit_by = None;
        }
    }
    victim.last_hit_by = Some((atk_team, atk_slot));
    victim.last_hit_age = 0.0;
}

pub(super) fn absorb_stagger_damage(victim: &mut StrikerEntity, dmg: f32) -> (f32, bool) {
    let absorbed = victim.guard.min(dmg);
    victim.guard -= absorbed;
    (dmg - absorbed, absorbed > 0.0)
}

pub fn trigger_burn_splash(
    arena: &mut ArenaState,
    caster_team: TeamSide,
    caster_slot: RoleSlot,
    center: Vec2,
    radius: f32,
    base_damage: f32,
    burn_stacks: f32,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) {
    trigger_burn_splash_excluding(
        arena,
        caster_team,
        caster_slot,
        center,
        radius,
        base_damage,
        burn_stacks,
        None,
        step_num,
        events,
    );
}

/// Triggers an AoE Burn Splash around `center`, optionally excluding `exclude_idx` (so on-hit Wildfire never double-hits primary target).
pub fn trigger_burn_splash_excluding(
    arena: &mut ArenaState,
    caster_team: TeamSide,
    caster_slot: RoleSlot,
    center: Vec2,
    radius: f32,
    base_damage: f32,
    burn_stacks: f32,
    exclude_idx: Option<usize>,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) {
    let pow_mult = arena
        .striker_index(caster_team, caster_slot)
        .map(|i| arena.strikers[i].derived().power_mult)
        .unwrap_or(1.0);
    let mut splashed = false;

    for i in 0..arena.strikers.len() {
        if exclude_idx == Some(i)
            || arena.strikers[i].team == caster_team
            || arena.strikers[i].is_ko()
            || arena.strikers[i].has_status(StatusKind::Evading)
        {
            continue;
        }
        let rad = arena.strikers[i].derived().radius;
        if arena.strikers[i].pos.distance(center) > radius + rad {
            continue;
        }
        if arena.strikers[i].consume_one_dodge() {
            let sidestep = (arena.strikers[i].pos - center).normalize_or(Vec2::Y) * 28.0;
            let s = &mut arena.strikers[i];
            s.pos = Vec2::new(
                (s.pos.x + sidestep.x).clamp(-ARENA_HALF_W + rad, ARENA_HALF_W - rad),
                (s.pos.y + sidestep.y).clamp(-ARENA_HALF_H + rad, ARENA_HALF_H - rad),
            );
            s.add_status(StatusKind::Evading, 0.22, 1.0);
            s.combo_hits += 1;
            s.combo_timer = 4.2;
            continue;
        }

        splashed = true;
        let was_stag = arena.strikers[i].has_status(StatusKind::Staggered);
        let dmg = base_damage * pow_mult;
        let (hp_dmg, _) = absorb_stagger_damage(&mut arena.strikers[i], dmg);
        let victim = &mut arena.strikers[i];
        if burn_stacks > 0.0 {
            victim.add_burn(burn_stacks, 4.5);
        }
        if hp_dmg > 0.0 {
            victim.stagger = (victim.stagger - hp_dmg).max(0.0);
            victim.time_since_damaged = 0.0;
            record_striker_attacker(victim, caster_team, caster_slot);
            if victim.stagger <= 0.0 && !was_stag {
                victim.add_status(StatusKind::Staggered, STAGGERED_DURATION, 1.0);
                let v_name = victim.name.clone();
                let v_pos = victim.pos;
                events.push(SimEvent {
                    step: step_num,
                    message: format!("{} is STAGGERED!", v_name),
                    world_pos: Some(v_pos),
                    tag: EventTag::Info,
                });
                if victim.interrupt_armed_moves() {
                    events.push(SimEvent {
                        step: step_num,
                        message: format!("INTERRUPTED! {}", v_name),
                        world_pos: Some(v_pos),
                        tag: EventTag::HeavyHit,
                    });
                }
            }
        }
        if let Some(atk_idx) = arena.striker_index(caster_team, caster_slot) {
            arena.strikers[atk_idx].contribution.damage_dealt += dmg;
        }
    }

    if splashed || base_damage > 0.0 {
        arena.beams.push(BeamFlash {
            from: center,
            to: center,
            width: radius * 2.0,
            team: caster_team,
            style: BeamStyle::ShockRing,
            card_id: Some(crate::cards::CardId::JulietteFirePunch),
            remaining: 0.28,
            max_duration: 0.28,
        });
    }
    if splashed {
        events.push(SimEvent {
            step: step_num,
            message: format!("BURN SPLASH! (+{:.0} Burn AoE)", burn_stacks),
            world_pos: Some(center),
            tag: EventTag::Info,
        });
    }
}

/// Applies stagger damage and knockback to a striker, respecting DodgeCharges/Evading/Guard/Shielded/Marked/Staggered.
/// Returns `true` if the hit connected (not KO, Evading, Countered, or Dodged).
pub fn apply_hit_to_striker(
    arena: &mut ArenaState,
    victim_idx: usize,
    attacker: Option<(TeamSide, RoleSlot)>,
    raw_damage: f32,
    raw_knockback: f32,
    knockback_dir: Vec2,
    slow_on_hit: bool,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) -> bool {
    apply_hit_to_striker_ext(
        arena,
        victim_idx,
        attacker,
        raw_damage,
        raw_knockback,
        knockback_dir,
        slow_on_hit,
        false,
        step_num,
        events,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn apply_hit_to_striker_ext(
    arena: &mut ArenaState,
    victim_idx: usize,
    attacker: Option<(TeamSide, RoleSlot)>,
    raw_damage: f32,
    raw_knockback: f32,
    knockback_dir: Vec2,
    slow_on_hit: bool,
    combust_on_hit: bool,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) -> bool {
    if arena.strikers[victim_idx].is_ko()
        || arena.strikers[victim_idx].has_status(StatusKind::Evading)
        || arena.strikers[victim_idx].is_untargetable()
    {
        return false;
    }

    // Juliette Tempo Counter: negate hit & teleport behind the attacking opponent
    if arena.strikers[victim_idx].has_status(StatusKind::CounterStance) {
        let old_pos = arena.strikers[victim_idx].pos;
        let v_team = arena.strikers[victim_idx].team;
        let v_slot = arena.strikers[victim_idx].role;
        let vic_rad = arena.strikers[victim_idx].derived().radius;
        let v_name = arena.strikers[victim_idx].name.clone();
        arena.strikers[victim_idx]
            .statuses
            .retain(|st| st.kind != StatusKind::CounterStance);
        arena.strikers[victim_idx].add_status(StatusKind::Evading, 0.22, 1.0);
        arena.strikers[victim_idx].vel = Vec2::ZERO;
        arena.strikers[victim_idx].knockback_vel = Vec2::ZERO;
        arena.strikers[victim_idx].ai_cast_cooldown = 0.04;
        arena.strikers[victim_idx].card_chain_cooldown = 0.0;

        if let Some((atk_team, atk_slot)) = attacker {
            if let Some(atk_idx) = arena.striker_index(atk_team, atk_slot) {
                if !arena.strikers[atk_idx].is_ko() {
                    let atk_pos = arena.strikers[atk_idx].pos;
                    let atk_rad = arena.strikers[atk_idx].derived().radius;
                    let atk_vec = (old_pos - atk_pos).normalize_or(arena.strikers[atk_idx].facing);
                    let raw_behind = atk_pos - atk_vec * (atk_rad + vic_rad + 24.0);
                    let v_fwd = v_team.forward_x();
                    let max_x_fwd = if v_slot == RoleSlot::Goalie {
                        -185.0
                    } else {
                        ARENA_HALF_W - vic_rad
                    };
                    let dest = Vec2::new(
                        (raw_behind.x * v_fwd).clamp(-ARENA_HALF_W + vic_rad, max_x_fwd) * v_fwd,
                        raw_behind
                            .y
                            .clamp(-ARENA_HALF_H + vic_rad, ARENA_HALF_H - vic_rad),
                    );
                    arena.strikers[victim_idx].pos = dest;
                    arena.strikers[victim_idx].facing =
                        (atk_pos - dest).normalize_or(Vec2::new(v_team.forward_x(), 0.0));
                    arena.beams.push(BeamFlash {
                        from: old_pos,
                        to: dest,
                        width: 16.0,
                        team: v_team,
                        style: BeamStyle::BlinkTrace,
                        card_id: Some(CardId::JulietteTempoCounter),
                        remaining: 0.24,
                        max_duration: 0.24,
                    });
                }
            }
        }
        events.push(SimEvent {
            step: step_num,
            message: format!("COUNTER! {}", v_name),
            world_pos: Some(arena.strikers[victim_idx].pos),
            tag: EventTag::CounterTriggered {
                from_x: old_pos.x.round() as i16,
                from_y: old_pos.y.round() as i16,
                team: v_team,
                slot: v_slot,
            },
        });
        return false;
    }

    if arena.strikers[victim_idx].consume_one_dodge() {
        let rad = arena.strikers[victim_idx].derived().radius;
        let max_stam = arena.strikers[victim_idx].derived().max_stamina;
        let extra_stam = if arena.strikers[victim_idx].has_awakening(AwakeningId::IronFootwork) {
            6.0
        } else {
            0.0
        };
        let kb_norm = if knockback_dir.length_squared() > 1e-5 {
            knockback_dir.normalize()
        } else {
            Vec2::X
        };
        let sidestep_dir = Vec2::new(-kb_norm.y, kb_norm.x);
        let name = arena.strikers[victim_idx].name.clone();
        let v = &mut arena.strikers[victim_idx];
        v.pos = Vec2::new(
            (v.pos.x + sidestep_dir.x * 36.0).clamp(-ARENA_HALF_W + rad, ARENA_HALF_W - rad),
            (v.pos.y + sidestep_dir.y * 36.0).clamp(-ARENA_HALF_H + rad, ARENA_HALF_H - rad),
        );
        v.add_status(StatusKind::Evading, 0.22, 1.0);
        v.add_status(StatusKind::Haste, 1.4, 0.8);
        if extra_stam > 0.0 {
            v.stamina = (v.stamina + extra_stam).min(max_stam);
        }
        v.combo_hits += 1;
        v.combo_timer = 4.2;
        events.push(SimEvent {
            step: step_num,
            message: format!("{} DODGES!", name),
            world_pos: Some(v.pos),
            tag: EventTag::ClutchEvade,
        });
        return false;
    }

    if arena.strikers[victim_idx].consume_one_unbreakable() {
        let name = arena.strikers[victim_idx].name.clone();
        let v_pos = arena.strikers[victim_idx].pos;
        events.push(SimEvent {
            step: step_num,
            message: format!("{} UNBREAKABLE!", name),
            world_pos: Some(v_pos),
            tag: EventTag::HeavyHit,
        });
        return false;
    }

    // Reactive Stamina Evade: triggers when dodging incoming dangerous enemy moves
    let phys_ev = crate::data_db::physics_config();
    let eff_evade_cost = arena.strikers[victim_idx].effective_evade_cost(phys_ev.evade_stamina_cost);
    if attacker.is_some()
        && !arena.strikers[victim_idx].has_status(StatusKind::Staggered)
        && !arena.strikers[victim_idx].has_status(StatusKind::Frozen)
        && !arena.strikers[victim_idx].has_status(StatusKind::Grappled)
        && arena.strikers[victim_idx].evade_cooldown <= 0.0
        && (arena.infinite_stamina_sandbox
            || arena.strikers[victim_idx].stamina >= eff_evade_cost)
    {
        let vd = arena.strikers[victim_idx].derived();
        let vpos = arena.strikers[victim_idx].pos;
        let near_wall =
            vpos.x.abs() >= ARENA_HALF_W - 150.0 || vpos.y.abs() >= ARENA_HALF_H - 115.0;
        let threatens_break = arena.strikers[victim_idx].stagger <= raw_damage * 1.15 + 40.0;
        let low_stag_launch = raw_knockback >= 290.0
            && arena.strikers[victim_idx].stagger < vd.max_stagger * 0.42;
        let v_team = arena.strikers[victim_idx].team;
        let saving_combo_finisher = arena.strikers[victim_idx].stagger > vd.max_stagger * 0.36
            && ((arena.strikers[victim_idx].status_stacks(StatusKind::Tempo) >= 0.95
                && arena.strikers[victim_idx]
                    .personal_deck
                    .hand
                    .iter()
                    .any(|c| c.def().min_tempo_to_cast >= 3))
                || (arena.strikers[victim_idx]
                    .personal_deck
                    .hand
                    .iter()
                    .any(|c| c.id == crate::cards::CardId::JulietteCombustionKick)
                    && arena.strikers.iter().any(|e| {
                        e.team != v_team
                            && !e.is_ko()
                            && e.pos.distance(vpos) <= 440.0
                            && e.status_stacks(StatusKind::Burn) >= 0.9
                    }))
                || (arena.strikers[victim_idx]
                    .personal_deck
                    .hand
                    .iter()
                    .any(|c| c.id == crate::cards::CardId::KaiInfernus)
                    && arena.strikers.iter().any(|e| {
                        e.team != v_team
                            && !e.is_ko()
                            && e.pos.distance(vpos) <= 880.0
                            && e.status_stacks(StatusKind::Burn) >= 0.9
                    })));
        let can_pay_and_keep_finisher = !saving_combo_finisher
            || arena.infinite_stamina_sandbox
            || (arena.strikers[victim_idx].stamina - eff_evade_cost >= 50.0);
        let wall_ko_danger =
            near_wall && raw_knockback >= if saving_combo_finisher { 380.0 } else { 230.0 };
        if wall_ko_danger || threatens_break || (low_stag_launch && can_pay_and_keep_finisher) {
            let kb_norm = if knockback_dir.length_squared() > 1e-5 {
                knockback_dir.normalize()
            } else {
                Vec2::X
            };
            let mut sidestep_dir = Vec2::new(-kb_norm.y, kb_norm.x);
            if sidestep_dir.dot(-vpos.normalize_or(Vec2::Y)) < 0.0 {
                sidestep_dir = -sidestep_dir;
            }
            let inf_stam = arena.infinite_stamina_sandbox;
            let v = &mut arena.strikers[victim_idx];
            if !inf_stam {
                v.stamina = (v.stamina - eff_evade_cost).max(0.0);
            }
            v.evade_cooldown = phys_ev.evade_cooldown_secs;
            v.pos = Vec2::new(
                (v.pos.x + sidestep_dir.x * 38.0).clamp(-ARENA_HALF_W + vd.radius, ARENA_HALF_W - vd.radius),
                (v.pos.y + sidestep_dir.y * 38.0).clamp(-ARENA_HALF_H + vd.radius, ARENA_HALF_H - vd.radius),
            );
            v.add_status(StatusKind::Evading, 0.30, 1.0);
            events.push(SimEvent {
                step: step_num,
                message: format!("EVADE! -{:.1} Stam", eff_evade_cost),
                world_pos: Some(v.pos),
                tag: EventTag::ClutchEvade,
            });
            return false;
        }
    }

    let mut dmg_mult = 1.0_f32;
    let mut kb_mult = 1.0_f32;
    let victim_pos = arena.strikers[victim_idx].pos;
    let victim_has_nemesis = arena.strikers[victim_idx].has_status(StatusKind::NemesisMarked);
    let victim_has_hex = arena.strikers[victim_idx].has_status(StatusKind::Hexed);
    let victim_has_marked = arena.strikers[victim_idx].has_status(StatusKind::Marked);
    let victim_has_shrunk = arena.strikers[victim_idx].has_status(StatusKind::Shrunk);
    let victim_has_frozen = arena.strikers[victim_idx].has_status(StatusKind::Frozen);
    let victim_is_x = arena.strikers[victim_idx].id == StrikerId::X;
    let victim_vengeance = arena.strikers[victim_idx].has_awakening(AwakeningId::MarkedForVengeance);

    if victim_has_marked {
        dmg_mult *= 1.35;
        kb_mult *= 1.35;
    }
    if victim_has_hex {
        dmg_mult *= 1.25;
    }
    if victim_has_shrunk {
        kb_mult *= 1.25;
    }
    if arena.strikers[victim_idx].has_status(StatusKind::Shielded) {
        dmg_mult *= 0.65;
        kb_mult *= 0.60;
    }
    if arena.strikers[victim_idx].has_status(StatusKind::OffenseStance) {
        kb_mult *= 1.16;
    } else if arena.strikers[victim_idx].has_status(StatusKind::DefenseStance) {
        kb_mult *= 0.60;
    }

    let mut attacker_pow_mult = 1.0_f32;
    let mut combo_mult = 1.0_f32;
    let mut wildfire_stacks = 0.0_f32;
    let mut spark_ignition = false;
    let mut wildfire_catalyst = false;
    let mut relentless_tempo_proc = false;
    let mut deadeye_chill = false;
    let mut cursed_ground = false;
    let mut awakening_lifesteal = 0.0_f32;
    let mut abs_zero_attacker = false;
    let mut attacker_spicy_heat = false;

    if let Some((atk_team, atk_slot)) = attacker {
        if let Some(i) = arena.striker_index(atk_team, atk_slot) {
            let atk_pos = arena.strikers[i].pos;
            let dist = atk_pos.distance(victim_pos);
            let atk_d = arena.strikers[i].derived();
            let atk_id = arena.strikers[i].id;
            let atk_missing =
                (1.0 - (arena.strikers[i].stagger / atk_d.max_stagger).clamp(0.0, 1.0)).max(0.0);

            attacker_pow_mult = atk_d.power_mult;
            combo_mult = 1.0 + (arena.strikers[i].combo_hits.min(10) as f32) * 0.06;
            wildfire_stacks = arena.strikers[i].status_stacks(StatusKind::WildfireAura);
            attacker_spicy_heat = (raw_damage > 0.0 || raw_knockback > 0.0)
                && arena.strikers[i].has_status(StatusKind::SpicyHeat);
            spark_ignition = arena.strikers[i].has_awakening(AwakeningId::SparkOfIgnition);
            wildfire_catalyst = arena.strikers[i].has_awakening(AwakeningId::WildfireCatalyst);
            cursed_ground = arena.strikers[i].has_awakening(AwakeningId::CursedGround);
            if arena.strikers[i].has_status(StatusKind::OffenseStance) {
                kb_mult *= 1.38;
            } else if arena.strikers[i].has_status(StatusKind::DefenseStance) {
                kb_mult *= 0.82;
            }

            if arena.strikers[i].has_awakening(AwakeningId::CloseQuartersFury) && dist <= 230.0 {
                dmg_mult *= 1.30;
                kb_mult *= 1.30;
                if arena.strikers[i].status_stacks(StatusKind::DodgeCharges) < 0.5 {
                    arena.strikers[i].add_dodge_charges(1, 3.0);
                }
            }
            if arena.strikers[i].has_awakening(AwakeningId::DeadeyeScope) && dist >= 340.0 {
                dmg_mult *= 1.32;
                kb_mult *= 1.32;
                deadeye_chill = true;
            }
            if arena.strikers[i].has_awakening(AwakeningId::DeathlessRage) {
                dmg_mult *= 1.0 + 0.55 * atk_missing;
                awakening_lifesteal = 0.25 * atk_missing;
            }
            if arena.strikers[i].has_awakening(AwakeningId::CaptainPresence) {
                let buffed_allies = arena
                    .strikers
                    .iter()
                    .filter(|ally| {
                        ally.team == atk_team
                            && ally.role != atk_slot
                            && !ally.is_ko()
                            && (ally.has_status(StatusKind::Haste)
                                || ally.has_status(StatusKind::Empowered)
                                || ally.has_status(StatusKind::Supercharged)
                                || ally.has_status(StatusKind::Shielded)
                                || ally.has_status(StatusKind::WildfireAura))
                    })
                    .count() as f32;
                dmg_mult *= 1.0 + 0.12 * buffed_allies;
            }
            if victim_has_nemesis && atk_id == StrikerId::X {
                dmg_mult *= 1.35;
                kb_mult *= 1.35;
            }
            if victim_vengeance
                && (arena.strikers[i].has_status(StatusKind::NemesisMarked)
                    || arena.strikers[i].has_status(StatusKind::Marked)
                    || arena.strikers[i].has_status(StatusKind::Hexed))
            {
                dmg_mult *= 0.75;
            } else if victim_is_x && arena.strikers[i].has_status(StatusKind::NemesisMarked) {
                dmg_mult *= 0.75;
            }
            if arena.strikers[i].has_awakening(AwakeningId::MarkedForVengeance)
                && (victim_has_nemesis || victim_has_marked || victim_has_hex)
            {
                dmg_mult *= 1.30;
                kb_mult *= 1.30;
            }
            if victim_has_frozen {
                abs_zero_attacker = arena.strikers[i].has_awakening(AwakeningId::AbsoluteZero);
                kb_mult *= 1.25;
            }

            arena.strikers[i].combo_hits += 1;
            arena.strikers[i].combo_timer = 4.2;
            if arena.strikers[i].last_cast_upgraded {
                dmg_mult *= 1.20;
                kb_mult *= 1.10;
            }
            if arena
                .point_tactic(atk_team.opposite())
                .is_some_and(|t| {
                    t.card_id == crate::cards::CardId::CoachShutdownHex
                        && t.target
                            == crate::cards::MoveTarget::Striker {
                                team: atk_team,
                                slot: atk_slot,
                            }
                })
            {
                dmg_mult *= 0.75;
            }
            if arena.strikers[i].has_awakening(AwakeningId::RelentlessTempo)
                && arena.strikers[i].combo_hits % 3 == 0
            {
                relentless_tempo_proc = true;
            }
        }
    }

    let phys = crate::data_db::physics_config();
    if arena.overtime_active {
        dmg_mult *= 1.35;
        kb_mult *= 1.35;
    }
    let victim_team = arena.strikers[victim_idx].team;
    let victim_slot = arena.strikers[victim_idx].role;
    if let Some((atk_team, _)) = attacker {
        if let Some(pt) = arena.point_tactic(atk_team) {
            match pt.card_id {
                crate::cards::CardId::PowerPlay => {
                    dmg_mult *= 1.20;
                    kb_mult *= 1.20;
                }
                crate::cards::CardId::DuoTwinBlitz => {
                    dmg_mult *= 1.18;
                    kb_mult *= 1.18;
                }
                _ => {}
            }
        }
    }
    if let Some(pt) = arena.point_tactic(victim_team.opposite()) {
        if pt.target
            == (crate::cards::MoveTarget::Striker {
                team: victim_team,
                slot: victim_slot,
            })
        {
            if pt.card_id == crate::cards::CardId::ExploitOpening {
                dmg_mult *= 1.25;
                kb_mult *= 1.25;
            } else if pt.card_id == crate::cards::CardId::CoachShutdownHex {
                dmg_mult *= 1.20;
                kb_mult *= 1.20;
            }
        }
    }
    let max_stag = arena.strikers[victim_idx].derived().max_stagger.max(1.0);
    let mut combust_dmg = 0.0_f32;
    let mut combust_stacks = 0.0_f32;
    if combust_on_hit {
        if let Some(pos) = arena.strikers[victim_idx]
            .statuses
            .iter()
            .position(|st| st.kind == StatusKind::Burn && st.remaining > 0.0 && st.potency > 0.0)
        {
            let burn_eff = arena.strikers[victim_idx].statuses.remove(pos);
            let opp_catalyst = attacker.is_some_and(|(at, aslot)| {
                arena
                    .striker_index(at, aslot)
                    .is_some_and(|i| arena.strikers[i].has_awakening(AwakeningId::WildfireCatalyst))
            });
            let dot_mult = if opp_catalyst { 1.4 } else { 1.0 };
            combust_stacks = burn_eff.potency;
            let burn_dps_per_stack = max_stag * (phys.burn_max_hp_pct_per_stack * 0.01);
            combust_dmg = burn_dps_per_stack * burn_eff.potency * burn_eff.remaining * dot_mult;
        }
    }
    let base_hit_dmg = raw_damage * attacker_pow_mult * dmg_mult * combo_mult + combust_dmg;
    let mut frozen_broken = false;
    let mut shatter_bonus = 0.0_f32;
    if victim_has_frozen {
        arena.strikers[victim_idx].frozen_break_hp -= base_hit_dmg;
        if arena.strikers[victim_idx].frozen_break_hp <= 0.0 {
            frozen_broken = true;
            arena.strikers[victim_idx].frozen_break_hp = 0.0;
            shatter_bonus = if abs_zero_attacker { 140.0 } else { 0.0 };
        }
    }
    let final_dmg = base_hit_dmg + shatter_bonus;
    if combust_dmg > 0.0 {
        events.push(SimEvent {
            step: step_num,
            message: format!("COMBUST! -{:.0} ({:.0}x Burn)", combust_dmg, combust_stacks),
            world_pos: Some(victim_pos),
            tag: EventTag::BurnCombust {
                stacks: combust_stacks.round().clamp(1.0, 255.0) as u8,
            },
        });
    }
    let was_staggered = arena.strikers[victim_idx].has_status(StatusKind::Staggered);
    let was_burning = arena.strikers[victim_idx].status_stacks(StatusKind::Burn) > 0.0 || combust_stacks > 0.0;
    let mut victim_kb_resist = arena.strikers[victim_idx].derived().knockback_resist;
    if let Some(pt) = arena.point_tactic(victim_team) {
        match pt.card_id {
            crate::cards::CardId::DefensiveFormation
            | crate::cards::CardId::CoachEmergencyBarrier => {
                victim_kb_resist = (victim_kb_resist + 0.20).min(0.90);
            }
            crate::cards::CardId::DuoFortressCounter => {
                victim_kb_resist = (victim_kb_resist + 0.25).min(0.90);
            }
            _ => {}
        }
    }
    if arena.team_has_relic(victim_team, CoachRelicId::TouchlineMegaphone)
        && victim_pos.distance(arena.sideline_coach(victim_team).pos) <= 300.0
    {
        victim_kb_resist = (victim_kb_resist + 0.12).min(0.90);
    }

    let (hp_dmg, guard_absorbed) = absorb_stagger_damage(&mut arena.strikers[victim_idx], final_dmg);
    if guard_absorbed && final_dmg > 1.0 {
        let absorbed_amt = (final_dmg - hp_dmg).max(0.0);
        let frac = (absorbed_amt / final_dmg).clamp(0.0, 1.0);
        kb_mult *= 1.0 - phys.guard_max_kb_reduction * frac;
    }

    let chill_thresh = if deadeye_chill {
        if let Some((atk_team, atk_slot)) = attacker {
            if arena
                .striker_index(atk_team, atk_slot)
                .is_some_and(|i| arena.strikers[i].has_awakening(AwakeningId::AbsoluteZero))
            {
                4.0
            } else {
                5.0
            }
        } else {
            5.0
        }
    } else {
        5.0
    };

    let victim = &mut arena.strikers[victim_idx];
    if frozen_broken {
        victim.statuses.retain(|st| st.kind != StatusKind::Frozen);
        events.push(SimEvent {
            step: step_num,
            message: format!("ICE SHATTER on {}!", victim.name),
            world_pos: Some(victim_pos),
            tag: EventTag::Info,
        });
    }
    if victim_has_hex {
        let drain = 5.0 + if cursed_ground { 6.0 } else { 0.0 };
        victim.stamina = (victim.stamina - drain).max(0.0);
    }
    victim.stagger = (victim.stagger - hp_dmg).max(0.0);
    victim.time_since_damaged = 0.0;
    if raw_damage > 0.0 || raw_knockback > 0.0 {
        victim.remove_tempo(1);
    }
    if let Some((atk_team, atk_slot)) = attacker {
        record_striker_attacker(victim, atk_team, atk_slot);
    }

    let is_now_staggered = if victim.stagger <= 0.0 && !was_staggered {
        victim.add_status(StatusKind::Staggered, STAGGERED_DURATION, 1.0);
        let v_name = victim.name.clone();
        events.push(SimEvent {
            step: step_num,
            message: format!("{} is STAGGERED!", v_name),
            world_pos: Some(victim.pos),
            tag: EventTag::Info,
        });
        true
    } else {
        was_staggered
    };

    let missing_stag = (1.0 - (victim.stagger / max_stag).clamp(0.0, 1.0)).max(0.0);
    if is_now_staggered {
        kb_mult *= phys.staggered_kb_mult;
    } else {
        let missing_bonus = 1.0
            + phys.kb_missing_stag_linear * missing_stag
            + phys.kb_missing_stag_quad * missing_stag * missing_stag;
        kb_mult *= (1.0 - victim_kb_resist) * missing_bonus;
    }
    if slow_on_hit && !victim.has_status(StatusKind::Unstoppable) {
        victim.add_status(StatusKind::Slowed, 1.8, 1.0);
    }
    if spark_ignition {
        victim.add_burn(1.0, 4.5);
    }
    if attacker_spicy_heat {
        victim.add_burn(1.0, 5.0);
    }
    if deadeye_chill {
        victim.add_chill(1.0, 6.0, chill_thresh);
    }

    let dir = if knockback_dir.length_squared() > 1e-5 {
        knockback_dir.normalize()
    } else {
        Vec2::X
    };
    let final_kb = raw_knockback * attacker_pow_mult * kb_mult;
    victim.last_hit_dir = dir;
    victim.vel *= 0.20;
    victim.knockback_vel += dir * final_kb;
    let max_kb_speed = if is_now_staggered {
        phys.max_kb_speed_staggered
    } else {
        phys.max_kb_speed_base + 320.0 * missing_stag
    };
    let cur_kb = victim.knockback_vel.length();
    if cur_kb > max_kb_speed {
        victim.knockback_vel = (victim.knockback_vel / cur_kb) * max_kb_speed;
    }

    // Apply dynamic impact-scaled Hit-Stun and Hit-Stop (light pokes never freeze the arena)
    let fresh_stagger_break = is_now_staggered && !was_staggered;
    let (stop_secs, stun_secs) = compute_impact_hitstop_and_hitstun(
        final_dmg,
        final_kb,
        max_stag,
        is_now_staggered,
        fresh_stagger_break,
        &phys,
    );
    if stun_secs > 0.0 {
        victim.hitstun_timer = victim.hitstun_timer.max(stun_secs);
    }
    if (final_kb >= 280.0 || is_now_staggered) && !victim.has_status(StatusKind::Unstoppable) {
        victim.active_dash = None;
        victim.active_leap = None;
    }
    if (fresh_stagger_break || victim.has_status(StatusKind::Frozen))
        && victim.interrupt_armed_moves()
    {
        let v_name = victim.name.clone();
        events.push(SimEvent {
            step: step_num,
            message: format!("INTERRUPTED! {}", v_name),
            world_pos: Some(victim_pos),
            tag: EventTag::HeavyHit,
        });
    }

    apply_arena_hitstop(
        arena,
        stop_secs,
        false,
        phys.hitstop_cooldown_secs,
        phys.hitstop_heavy_secs,
    );
    if final_kb >= 220.0 || final_dmg >= 65.0 || fresh_stagger_break {
        events.push(SimEvent {
            step: step_num,
            message: if final_kb >= 420.0 {
                format!("SMASH! -{:.0}", final_dmg)
            } else {
                format!("-{:.0}", final_dmg)
            },
            world_pos: Some(victim_pos),
            tag: EventTag::HeavyHit,
        });
    }

    if final_kb >= 95.0 || final_dmg >= 35.0 {
        let (impact_pos, attacker_id) = if let Some((atk_team, atk_slot)) = attacker {
            if let Some(i) = arena.striker_index(atk_team, atk_slot) {
                (
                    (arena.strikers[i].pos + victim_pos) * 0.5,
                    arena.strikers[i].id,
                )
            } else {
                (victim_pos, arena.strikers[victim_idx].id)
            }
        } else {
            (victim_pos, arena.strikers[victim_idx].id)
        };
        events.push(SimEvent {
            step: step_num,
            message: String::new(),
            world_pos: Some(impact_pos),
            tag: EventTag::ImpactVector {
                dir_x_mill: (dir.x * 1000.0).round().clamp(-1000.0, 1000.0) as i16,
                dir_y_mill: (dir.y * 1000.0).round().clamp(-1000.0, 1000.0) as i16,
                power: final_kb.max(final_dmg * 1.5).round().clamp(1.0, 5000.0) as u16,
                attacker_id,
            },
        });
    }

    if let Some((atk_team, atk_slot)) = attacker {
        if let Some(atk_idx) = arena.striker_index(atk_team, atk_slot) {
            let max_stag = arena.strikers[atk_idx].derived().max_stagger;
            let max_stam = arena.strikers[atk_idx].derived().max_stamina;
            let atk = &mut arena.strikers[atk_idx];
            atk.contribution.damage_dealt += final_dmg;
            if atk_team != victim_team {
                atk.contribution.player_hits += 1;
            }
            atk.energy = (atk.energy + 8.0).min(100.0);
            if awakening_lifesteal > 0.0 {
                atk.stagger = (atk.stagger + final_dmg * awakening_lifesteal).min(max_stag);
            }
            if spark_ignition && was_burning {
                atk.stamina = (atk.stamina + 4.0).min(max_stam);
            }
            if relentless_tempo_proc {
                atk.add_guard(55.0);
                let mut rng_state = arena.rng_state;
                arena.strikers[atk_idx]
                    .personal_deck
                    .draw_lcg(1, &mut rng_state);
                arena.rng_state = rng_state;
            }
        }
        if wildfire_stacks > 0.0 {
            trigger_burn_splash_excluding(
                arena,
                atk_team,
                atk_slot,
                victim_pos,
                phys.wildfire_splash_radius,
                phys.wildfire_splash_damage,
                wildfire_stacks,
                Some(victim_idx),
                step_num,
                events,
            );
        }
        if wildfire_catalyst && is_now_staggered && !was_staggered && was_burning {
            trigger_burn_splash(
                arena,
                atk_team,
                atk_slot,
                victim_pos,
                130.0,
                55.0,
                2.0,
                step_num,
                events,
            );
        }
    }
    true
}

