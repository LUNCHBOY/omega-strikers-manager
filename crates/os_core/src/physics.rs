use glam::Vec2;

use crate::ai;
use crate::arena::{
    ArenaState, BeamFlash, BeamStyle, Creation, EventTag, FireTrailPatch, KoCelebrationInfo,
    Projectile, SimEvent, StrikerEntity, ARENA_HALF_H, ARENA_HALF_W, GOAL_GATE_SLIDE_DURATION,
    GOAL_GATE_UNLOCK_DELAY,
};
use crate::awakenings::AwakeningId;
use crate::cards::{CardId, MoveTarget, StrikeMod};
use crate::roster::StrikerId;
use crate::stats::{RoleSlot, StatusKind, TeamSide};

pub const KO_SPEED_THRESHOLD: f32 = 205.0;
pub const KO_RESPAWN_TIME: f32 = 20.0;
pub const STAGGERED_DURATION: f32 = 2.4;
pub const MAX_CORE_SPEED: f32 = 1350.0;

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

fn apply_arena_hitstop(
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

fn record_striker_attacker(victim: &mut StrikerEntity, atk_team: TeamSide, atk_slot: RoleSlot) {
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

fn absorb_stagger_damage(victim: &mut StrikerEntity, dmg: f32) -> (f32, bool) {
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
                    let dest = Vec2::new(
                        raw_behind
                            .x
                            .clamp(-ARENA_HALF_W + vic_rad, ARENA_HALF_W - vic_rad),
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
        let wall_ko_danger =
            near_wall && raw_knockback >= if saving_combo_finisher { 380.0 } else { 230.0 };
        let heavy_incoming = (raw_damage >= 165.0 || raw_knockback >= 370.0 || combust_on_hit)
            && (arena.infinite_stamina_sandbox
                || arena.strikers[victim_idx].stamina >= eff_evade_cost + 8.0);
        let soupy_nimble = arena.strikers[victim_idx].has_status(StatusKind::SoupyBroth)
            && (raw_damage >= 75.0 || raw_knockback >= 180.0);
        if wall_ko_danger || threatens_break || low_stag_launch || heavy_incoming || soupy_nimble {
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
        kb_mult *= 1.28;
    } else if arena.strikers[victim_idx].has_status(StatusKind::DefenseStance) {
        kb_mult *= 0.68;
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
                kb_mult *= 1.32;
            } else if arena.strikers[i].has_status(StatusKind::DefenseStance) {
                kb_mult *= 0.75;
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
        if arena
            .point_tactic(atk_team)
            .is_some_and(|t| t.card_id == crate::cards::CardId::PowerPlay)
        {
            dmg_mult *= 1.20;
            kb_mult *= 1.20;
        }
    }
    if arena.point_tactic(victim_team.opposite()).is_some_and(|t| {
        t.card_id == crate::cards::CardId::ExploitOpening
            && t.target
                == crate::cards::MoveTarget::Striker {
                    team: victim_team,
                    slot: victim_slot,
                }
    }) {
        dmg_mult *= 1.25;
        kb_mult *= 1.25;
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
    if arena
        .point_tactic(victim_team)
        .is_some_and(|t| t.card_id == crate::cards::CardId::DefensiveFormation)
    {
        victim_kb_resist = (victim_kb_resist + 0.20).min(0.90);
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

/// Launches the Core in `dir` with `speed` (for aimed Basic Strikes), preventing accidental own-goal shots.
pub fn strike_core(
    arena: &mut ArenaState,
    striker_idx: usize,
    dir: Vec2,
    speed: f32,
    energy_gain: f32,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) {
    strike_core_raw(arena, striker_idx, dir, speed, energy_gain, true, step_num, events);
}

/// Launches the Core strictly along `dir` (the attack's true physical vector) without forward clamping.
pub fn strike_core_along_attack(
    arena: &mut ArenaState,
    striker_idx: usize,
    dir: Vec2,
    speed: f32,
    energy_gain: f32,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) {
    strike_core_raw(arena, striker_idx, dir, speed, energy_gain, false, step_num, events);
}

#[allow(clippy::too_many_arguments)]
fn strike_core_raw(
    arena: &mut ArenaState,
    striker_idx: usize,
    dir: Vec2,
    speed: f32,
    energy_gain: f32,
    clamp_forward: bool,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) {
    let striker_team = arena.strikers[striker_idx].team;
    let striker_role = arena.strikers[striker_idx].role;
    let striker_name = arena.strikers[striker_idx].name.clone();
    let striker_pos = arena.strikers[striker_idx].pos;

    if arena.core.flame_charge_timer > 0.0 {
        if let Some((flame_team, flame_slot)) = arena.core.last_touched_by {
            if flame_team != striker_team {
                arena.core.flame_charge_timer = 0.0;
                trigger_burn_splash(
                    arena,
                    flame_team,
                    flame_slot,
                    arena.core.pos,
                    130.0,
                    45.0,
                    1.5,
                    step_num,
                    events,
                );
            }
        }
    }

    let has_wildfire = arena.strikers[striker_idx].status_stacks(StatusKind::WildfireAura) > 0.0;
    let has_dynamo = arena.strikers[striker_idx].has_status(StatusKind::CoreDynamo);
    let has_overclock = arena.strikers[striker_idx].has_awakening(AwakeningId::CoreOverclock);
    let has_curve = arena.strikers[striker_idx].has_awakening(AwakeningId::CurvedTrajectory);
    let mut effective_speed = speed;
    if let Some(pt) = arena.point_tactic(striker_team) {
        if matches!(
            pt.card_id,
            crate::cards::CardId::TacticalPress | crate::cards::CardId::PowerPlay
        ) {
            effective_speed *= 1.10;
        }
    }

    if has_wildfire {
        arena.core.flame_charge_timer = arena.core.flame_charge_timer.max(4.0);
    }
    if has_overclock {
        effective_speed *= 1.15;
        arena.core.spin_boost_timer = arena.core.spin_boost_timer.max(2.0);
    }
    if !clamp_forward && speed >= 960.0 {
        arena.core.accel_timer = arena.core.accel_timer.max(1.5);
    }
    if has_curve {
        let enemy_goalie_y = arena
            .striker_index(striker_team.opposite(), RoleSlot::Goalie)
            .map(|i| arena.strikers[i].pos.y)
            .unwrap_or(0.0);
        let sign = if enemy_goalie_y >= 0.0 { -1.0 } else { 1.0 };
        arena.core.curve_spin = sign * striker_team.forward_x() * 480.0;
        arena.core.accel_timer = arena.core.accel_timer.max(1.5);
    }
    if has_dynamo {
        arena.strikers[striker_idx]
            .statuses
            .retain(|st| st.kind != StatusKind::CoreDynamo);
        effective_speed *= 1.28;
        arena.core.spin_boost_timer = arena.core.spin_boost_timer.max(3.5);
        arena.core.overcharge_pierce = true;
        events.push(SimEvent {
            step: step_num,
            message: format!("{} unleashes CORE DYNAMO! (+Spin & Pierce)", striker_name),
            world_pos: Some(arena.core.pos),
            tag: EventTag::Info,
        });
    }

    let mut norm_dir = if dir.length_squared() > 1e-5 {
        dir.normalize()
    } else {
        Vec2::new(striker_team.forward_x(), 0.0)
    };
    let fwd_x = striker_team.forward_x();
    if clamp_forward && norm_dir.x * fwd_x < 0.05 {
        let sign_y = if norm_dir.y >= 0.0 { 1.0 } else { -1.0 };
        norm_dir = Vec2::new(fwd_x * 0.09, sign_y * 0.9959).normalize();
    }

    let phys = crate::data_db::physics_config();
    let inward_x = -striker_team.forward_x();
    let is_defensive_zone = striker_pos.x * striker_team.forward_x() < -320.0;
    let core_was_threatening = arena.core.vel.x * inward_x > 160.0;
    let redirecting_out = norm_dir.x * striker_team.forward_x() > 0.2;
    let is_save = striker_role == RoleSlot::Goalie
        && is_defensive_zone
        && core_was_threatening
        && redirecting_out;
    if is_save {
        arena.strikers[striker_idx].contribution.saves += 1;
        arena.strikers[striker_idx].xp_in_match += 12;
        events.push(SimEvent {
            step: step_num,
            message: format!("SAVE by {}!", striker_name),
            world_pos: Some(striker_pos),
            tag: EventTag::CoreStrike,
        });
    }

    let cleared_possession =
        norm_dir.x * striker_team.forward_x() > 0.22 && effective_speed >= 250.0;
    arena
        .core
        .record_touch(striker_team, striker_role, cleared_possession);

    let clamped_speed = (effective_speed * if arena.overtime_active { 1.22 } else { 1.0 })
        .min(phys.max_core_speed);
    arena.core.last_strike_by = Some((striker_team, norm_dir));
    arena.core.vel = norm_dir * clamped_speed;

    let core_pos = arena.core.pos;
    arena.beams.push(BeamFlash {
        from: striker_pos,
        to: core_pos + norm_dir * 54.0,
        width: 38.0,
        team: striker_team,
        style: BeamStyle::CoreStrikeArc,
        card_id: None,
        remaining: 0.20,
        max_duration: 0.20,
    });

    let s = &mut arena.strikers[striker_idx];
    s.facing = norm_dir;
    s.contribution.core_strikes += 1;
    s.energy = (s.energy + energy_gain).min(100.0);
}

fn distance_point_to_segment(p: Vec2, a: Vec2, b: Vec2) -> (f32, Vec2) {
    let ab = b - a;
    let len_sq = ab.length_squared();
    if len_sq < 1e-5 {
        return (p.distance(a), a);
    }
    let t = ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0);
    let closest = a + ab * t;
    (p.distance(closest), closest)
}

pub fn apply_beam_or_cone(
    arena: &mut ArenaState,
    caster_idx: usize,
    dir: Vec2,
    range: f32,
    half_width: f32,
    damage: f32,
    knockback: f32,
    core_speed: f32,
    is_radial: bool,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) -> bool {
    execute_melee_with_mod(
        arena,
        caster_idx,
        dir,
        range,
        half_width,
        damage,
        knockback,
        core_speed,
        is_radial,
        StrikeMod::default(),
        step_num,
        events,
    )
}

pub fn execute_melee_with_mod(
    arena: &mut ArenaState,
    caster_idx: usize,
    dir: Vec2,
    range: f32,
    half_width: f32,
    damage: f32,
    knockback: f32,
    core_speed: f32,
    is_radial: bool,
    strike_mod: StrikeMod,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) -> bool {
    let origin = arena.strikers[caster_idx].pos;
    let mut hit_enemies = [false; 12];
    let mut hit_core = false;
    execute_melee_with_mod_from_origin(
        arena,
        caster_idx,
        origin,
        dir,
        range,
        half_width,
        damage,
        knockback,
        core_speed,
        is_radial,
        strike_mod,
        &mut hit_enemies,
        &mut hit_core,
        step_num,
        events,
    )
}

#[allow(clippy::too_many_arguments)]
fn execute_melee_with_mod_from_origin(
    arena: &mut ArenaState,
    caster_idx: usize,
    origin: Vec2,
    dir: Vec2,
    range: f32,
    half_width: f32,
    damage: f32,
    knockback: f32,
    core_speed: f32,
    is_radial: bool,
    strike_mod: StrikeMod,
    already_hit_enemies: &mut [bool; 12],
    already_hit_core: &mut bool,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) -> bool {
    let caster_team = arena.strikers[caster_idx].team;
    let caster_slot = arena.strikers[caster_idx].role;
    let caster_pos = origin;
    let caster_d = arena.strikers[caster_idx].derived();
    let pow_mult = caster_d.power_mult;
    let caster_missing = (1.0 - (arena.strikers[caster_idx].stagger / caster_d.max_stagger).clamp(0.0, 1.0)).max(0.0);
    let caster_slayer = arena.strikers[caster_idx].slayer_stacks as f32;
    let caster_guard = arena.strikers[caster_idx].guard;
    let chill_thresh = if arena.strikers[caster_idx].has_awakening(AwakeningId::AbsoluteZero) {
        4.0
    } else {
        5.0
    };
    let buffed_allies = arena
        .strikers
        .iter()
        .filter(|ally| {
            ally.team == caster_team
                && ally.role != caster_slot
                && !ally.is_ko()
                && (ally.has_status(StatusKind::Haste)
                    || ally.has_status(StatusKind::Empowered)
                    || ally.has_status(StatusKind::Supercharged)
                    || ally.has_status(StatusKind::Shielded)
                    || ally.has_status(StatusKind::WildfireAura))
        })
        .count() as f32;

    let norm_dir = if dir.length_squared() > 1e-5 {
        dir.normalize()
    } else {
        Vec2::new(caster_team.forward_x(), 0.0)
    };
    let end = caster_pos + norm_dir * range;
    let hits = strike_mod.hits.max(1);
    let mut any_enemy_hit = false;
    let mut hit_burned_enemy = false;

    for i in 0..arena.strikers.len() {
        if arena.strikers[i].team == caster_team
            || arena.strikers[i].is_ko()
            || (i < already_hit_enemies.len() && already_hit_enemies[i])
        {
            continue;
        }
        let enemy_pos = arena.strikers[i].pos;
        let enemy_rad = arena.strikers[i].derived().radius;
        let in_zone = if is_radial {
            enemy_pos.distance(caster_pos) <= range + enemy_rad
        } else if strike_mod.front_arc_180 {
            let rel = enemy_pos - caster_pos;
            rel.length() <= range + enemy_rad
                && rel.normalize_or(norm_dir).dot(norm_dir) >= -0.05
        } else {
            let (dist, _) = distance_point_to_segment(enemy_pos, caster_pos, end);
            dist <= half_width + enemy_rad
        };
        if !in_zone {
            continue;
        }
        if i < already_hit_enemies.len() {
            already_hit_enemies[i] = true;
        }

        let kb_dir = if is_radial {
            let d = enemy_pos - caster_pos;
            if d.length_squared() > 1e-4 {
                d.normalize()
            } else {
                norm_dir
            }
        } else {
            let phys = (enemy_pos - caster_pos).normalize_or(norm_dir);
            (phys * 0.65 + norm_dir * 0.35).normalize_or(norm_dir)
        };

        let dist_to_enemy = caster_pos.distance(enemy_pos);
        let mut mod_mult = 1.0_f32;
        if strike_mod.close_range_mult > 0.0 && dist_to_enemy <= 230.0 {
            mod_mult += strike_mod.close_range_mult;
        }
        if strike_mod.long_range_mult > 0.0 && dist_to_enemy >= 340.0 {
            mod_mult += strike_mod.long_range_mult;
        }
        if strike_mod.missing_hp_mult > 0.0 {
            mod_mult += strike_mod.missing_hp_mult * caster_missing;
        }

        let target_burn = arena.strikers[i].status_stacks(StatusKind::Burn);
        let mut landed_this_enemy = false;
        let mut total_enemy_dmg = 0.0_f32;
        for h in 0..hits {
            let caster_combo = arena.strikers[caster_idx].combo_hits as f32;
            let hit_dmg = damage * mod_mult
                + if h == 0 {
                    target_burn * strike_mod.bonus_dmg_per_burn
                        + caster_slayer * strike_mod.per_slayer_dmg
                        + buffed_allies * strike_mod.per_buffed_ally_dmg
                        + caster_guard * strike_mod.guard_dmg_scale
                } else {
                    0.0
                }
                + caster_combo * strike_mod.bonus_dmg_per_combo;
            let hit_kb = if h + 1 == hits {
                knockback * mod_mult
                    + target_burn * strike_mod.bonus_kb_per_burn
                    + caster_slayer * strike_mod.per_slayer_kb
                    + caster_guard * (strike_mod.guard_dmg_scale * 0.8)
            } else {
                knockback * 0.22
            };
            if apply_hit_to_striker_ext(
                arena,
                i,
                Some((caster_team, caster_slot)),
                hit_dmg,
                hit_kb,
                kb_dir,
                false,
                strike_mod.combust_on_hit && h == 0,
                step_num,
                events,
            ) {
                landed_this_enemy = true;
                any_enemy_hit = true;
                total_enemy_dmg += hit_dmg * pow_mult;
                if strike_mod.burn_on_hit > 0.0 {
                    arena.strikers[i].add_burn(strike_mod.burn_on_hit, 5.0);
                }
                if strike_mod.chill_on_hit > 0.0 {
                    if arena.strikers[i].add_chill(strike_mod.chill_on_hit, 6.0, chill_thresh) {
                        events.push(SimEvent {
                            step: step_num,
                            message: format!("{} FROZEN!", arena.strikers[i].name),
                            world_pos: Some(enemy_pos),
                            tag: EventTag::Info,
                        });
                    }
                }
            }
        }

        if landed_this_enemy {
            if strike_mod.resonance_in_offense
                && arena.strikers[caster_idx].has_status(StatusKind::OffenseStance)
            {
                arena.strikers[i].add_status(StatusKind::Resonance, 2.2, 1.0);
                arena.strikers[i].resonance_source = Some((caster_team, caster_slot));
                let v_name = arena.strikers[i].name.clone();
                events.push(SimEvent {
                    step: step_num,
                    message: format!("RESONANCE on {}!", v_name),
                    world_pos: Some(enemy_pos),
                    tag: EventTag::Info,
                });
            }
            if strike_mod.drain_enemy_stamina > 0.0 {
                let d = strike_mod.drain_enemy_stamina;
                arena.strikers[i].stamina = (arena.strikers[i].stamina - d).max(0.0);
                let max_stam = arena.strikers[caster_idx].derived().max_stamina;
                arena.strikers[caster_idx].stamina =
                    (arena.strikers[caster_idx].stamina + d * 0.6).min(max_stam);
            }
            if strike_mod.lifesteal > 0.0 {
                let heal = total_enemy_dmg * strike_mod.lifesteal;
                let max_stag = arena.strikers[caster_idx].derived().max_stagger;
                arena.strikers[caster_idx].stagger =
                    (arena.strikers[caster_idx].stagger + heal).min(max_stag);
            }
            if strike_mod.grant_extra_slayer_on_ko
                && arena.strikers[i].has_status(StatusKind::Staggered)
            {
                arena.strikers[caster_idx].slayer_stacks += 1;
            }
            if target_burn > 0.0 {
                hit_burned_enemy = true;
                if strike_mod.splash_burn_radius > 0.0 {
                    trigger_burn_splash(
                        arena,
                        caster_team,
                        caster_slot,
                        enemy_pos,
                        strike_mod.splash_burn_radius,
                        70.0,
                        strike_mod.splash_burn_stacks,
                        step_num,
                        events,
                    );
                }
            }
        }
    }

    if any_enemy_hit && strike_mod.guard_on_hit > 0.0 {
        arena.strikers[caster_idx].add_guard(strike_mod.guard_on_hit);
    }
    if hit_burned_enemy {
        if strike_mod.refund_stam_if_burned > 0.0 {
            let max_stam = arena.strikers[caster_idx].derived().max_stamina;
            arena.strikers[caster_idx].stamina =
                (arena.strikers[caster_idx].stamina + strike_mod.refund_stam_if_burned).min(max_stam);
        }
        if strike_mod.draw_next_if_burned > 0 {
            let mut rng_state = arena.rng_state;
            arena.strikers[caster_idx]
                .personal_deck
                .draw_lcg(strike_mod.draw_next_if_burned, &mut rng_state);
            arena.rng_state = rng_state;
        }
    }
    if strike_mod.post_combo_threshold > 0
        && arena.strikers[caster_idx].combo_hits >= strike_mod.post_combo_threshold
    {
        if strike_mod.post_guard > 0.0 {
            arena.strikers[caster_idx].add_guard(strike_mod.post_guard);
        }
        if strike_mod.post_draw_next > 0 {
            let mut rng_state = arena.rng_state;
            arena.strikers[caster_idx]
                .personal_deck
                .draw_lcg(strike_mod.post_draw_next, &mut rng_state);
            arena.rng_state = rng_state;
        }
    }

    let core_hit = !*already_hit_core
        && if is_radial {
            arena.core.pos.distance(caster_pos) <= range + arena.core.radius + 10.0
        } else if strike_mod.front_arc_180 {
            let rel = arena.core.pos - caster_pos;
            rel.length() <= range + arena.core.radius + 8.0
                && rel.normalize_or(norm_dir).dot(norm_dir) >= -0.05
        } else {
            let (dist, _) = distance_point_to_segment(arena.core.pos, caster_pos, end);
            dist <= half_width + arena.core.radius + 6.0
        };
    if core_hit {
        *already_hit_core = true;
        let base_strike_dir = if is_radial || strike_mod.front_arc_180 {
            let d = arena.core.pos - caster_pos;
            if d.length_squared() > 1e-4 {
                if strike_mod.front_arc_180 {
                    (d.normalize() * 0.45 + norm_dir * 0.55).normalize_or(norm_dir)
                } else {
                    d.normalize()
                }
            } else {
                norm_dir
            }
        } else {
            norm_dir
        };
        let strike_dir = if caster_slot == RoleSlot::Goalie
            && arena.core.pos.x * caster_team.forward_x() < -120.0
        {
            let goalie_clear = ai::choose_best_core_shot_dir(
                arena,
                caster_team,
                caster_slot,
                arena.core.pos,
                Vec2::new(-caster_team.forward_x() * ARENA_HALF_W, 0.0),
            );
            if is_radial {
                goalie_clear
            } else {
                let b_ang = norm_dir.y.atan2(norm_dir.x);
                let g_ang = goalie_clear.y.atan2(goalie_clear.x);
                let mut diff = g_ang - b_ang;
                while diff > std::f32::consts::PI {
                    diff -= std::f32::consts::TAU;
                }
                while diff < -std::f32::consts::PI {
                    diff += std::f32::consts::TAU;
                }
                let ang = b_ang + diff.clamp(-0.85, 0.85);
                Vec2::new(ang.cos(), ang.sin())
            }
        } else {
            base_strike_dir
        };
        strike_core_along_attack(
            arena,
            caster_idx,
            strike_dir,
            core_speed * pow_mult,
            10.0,
            step_num,
            events,
        );
    }

    let hit_anything = any_enemy_hit || core_hit;
    if hit_anything && strike_mod.tempo_gain_on_hit > 0 {
        let new_tempo = arena.strikers[caster_idx].add_tempo(strike_mod.tempo_gain_on_hit);
        if strike_mod.tempo_self_draw_req > 0 && new_tempo >= strike_mod.tempo_self_draw_req {
            if let Some(cid) = arena.strikers[caster_idx].last_cast_card {
                let excl = arena.strikers[caster_idx].last_played_card_uid;
                let mut rng_state = arena.rng_state;
                arena.strikers[caster_idx]
                    .personal_deck
                    .draw_specific_card_lcg(cid, excl, &mut rng_state);
                arena.rng_state = rng_state;
            }
        }
    }
    hit_anything
}

/// Executes a Charged Shot or Instant Beam, refracting off the first friendly `ReflectionPrism`
/// when `can_refract_prism` is enabled (bending its path and doubling total beam range).
#[allow(clippy::too_many_arguments)]
pub fn fire_charged_or_laser_beam(
    arena: &mut ArenaState,
    caster_idx: usize,
    card_id: CardId,
    dir: Vec2,
    range: f32,
    half_width: f32,
    damage: f32,
    knockback: f32,
    core_speed: f32,
    strike_mod: StrikeMod,
    can_refract_prism: bool,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) -> bool {
    let side = arena.strikers[caster_idx].team;
    let caster_pos = arena.strikers[caster_idx].pos;
    let norm_dir = dir.normalize_or(Vec2::new(side.forward_x(), 0.0));
    let mut hit_enemies = [false; 12];
    let mut hit_core = false;

    let hit_prism = if can_refract_prism {
        arena
            .reflection_prisms
            .iter()
            .filter(|p| p.owner_team == side && p.remaining > 0.0)
            .filter_map(|p| {
                let rel = p.pos - caster_pos;
                let proj = rel.dot(norm_dir);
                if proj < 16.0 || proj > range {
                    return None;
                }
                let perp = (rel - norm_dir * proj).length();
                if perp <= p.radius + half_width * 0.65 {
                    Some((proj, p.pos, p.facet_normal, p.out_dir, p.radius))
                } else {
                    None
                }
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
    } else {
        None
    };

    if let Some((leg1_len, prism_pos, facet_normal, fallback_out, prism_rad)) = hit_prism {
        let reflected = norm_dir - 2.0 * norm_dir.dot(facet_normal) * facet_normal;
        let bent_dir = if reflected.length_squared() > 1e-4 {
            reflected.normalize()
        } else {
            fallback_out.normalize_or(norm_dir)
        };
        let total_range = range * 2.0;
        let leg2_len = (total_range - leg1_len).max(range);

        let h1 = execute_melee_with_mod_from_origin(
            arena,
            caster_idx,
            caster_pos,
            norm_dir,
            leg1_len,
            half_width,
            damage,
            knockback,
            core_speed,
            false,
            strike_mod,
            &mut hit_enemies,
            &mut hit_core,
            step_num,
            events,
        );
        let h2 = execute_melee_with_mod_from_origin(
            arena,
            caster_idx,
            prism_pos,
            bent_dir,
            leg2_len,
            half_width,
            damage,
            knockback,
            core_speed,
            false,
            strike_mod,
            &mut hit_enemies,
            &mut hit_core,
            step_num,
            events,
        );
        arena.beams.push(BeamFlash {
            from: caster_pos,
            to: prism_pos,
            width: half_width,
            team: side,
            style: BeamStyle::Laser,
            card_id: Some(card_id),
            remaining: 0.34,
            max_duration: 0.34,
        });
        arena.beams.push(BeamFlash {
            from: prism_pos,
            to: prism_pos + bent_dir * leg2_len,
            width: half_width,
            team: side,
            style: BeamStyle::Laser,
            card_id: Some(card_id),
            remaining: 0.34,
            max_duration: 0.34,
        });
        arena.beams.push(BeamFlash {
            from: prism_pos,
            to: prism_pos,
            width: prism_rad * 2.4,
            team: side,
            style: BeamStyle::ShockRing,
            card_id: Some(CardId::EstelleReflectionPrism),
            remaining: 0.28,
            max_duration: 0.28,
        });
        events.push(SimEvent {
            step: step_num,
            message: "PRISM REFRACT! (2x Range)".to_string(),
            world_pos: Some(prism_pos),
            tag: EventTag::Info,
        });
        h1 || h2
    } else {
        let hit = execute_melee_with_mod_from_origin(
            arena,
            caster_idx,
            caster_pos,
            norm_dir,
            range,
            half_width,
            damage,
            knockback,
            core_speed,
            false,
            strike_mod,
            &mut hit_enemies,
            &mut hit_core,
            step_num,
            events,
        );
        arena.beams.push(BeamFlash {
            from: caster_pos,
            to: caster_pos + norm_dir * range,
            width: half_width,
            team: side,
            style: BeamStyle::Laser,
            card_id: Some(card_id),
            remaining: 0.30,
            max_duration: 0.30,
        });
        hit
    }
}

/// Executes Estelle's narrow Frost Lance stab: hits ONLY the single closest target (enemy or Core),
/// dealing high knockback to Frozen targets and applying zero Chill stacks.
#[allow(clippy::too_many_arguments)]
pub fn execute_frost_lance_stab(
    arena: &mut ArenaState,
    caster_idx: usize,
    card_id: CardId,
    dir: Vec2,
    range: f32,
    half_width: f32,
    damage: f32,
    knockback: f32,
    frozen_knockback: f32,
    core_speed: f32,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) -> bool {
    let caster_team = arena.strikers[caster_idx].team;
    let caster_slot = arena.strikers[caster_idx].role;
    let caster_pos = arena.strikers[caster_idx].pos;
    let pow_mult = arena.strikers[caster_idx].derived().power_mult;
    let norm_dir = dir.normalize_or(Vec2::new(caster_team.forward_x(), 0.0));
    let end = caster_pos + norm_dir * range;

    enum FirstHit {
        Striker(usize, f32),
        Core(f32),
    }

    let mut closest: Option<FirstHit> = None;
    for i in 0..arena.strikers.len() {
        if arena.strikers[i].team == caster_team
            || arena.strikers[i].is_ko()
            || arena.strikers[i].is_untargetable()
        {
            continue;
        }
        let ep = arena.strikers[i].pos;
        let er = arena.strikers[i].derived().radius;
        let proj = (ep - caster_pos).dot(norm_dir);
        if proj < -10.0 || proj > range + er {
            continue;
        }
        let (dist, _) = distance_point_to_segment(ep, caster_pos, end);
        if dist <= half_width + er {
            let better = match closest {
                None => true,
                Some(FirstHit::Striker(_, best_p)) | Some(FirstHit::Core(best_p)) => proj < best_p,
            };
            if better {
                closest = Some(FirstHit::Striker(i, proj));
            }
        }
    }

    let core_proj = (arena.core.pos - caster_pos).dot(norm_dir);
    if core_proj >= -8.0 && core_proj <= range + arena.core.radius + 6.0 {
        let (cdist, _) = distance_point_to_segment(arena.core.pos, caster_pos, end);
        if cdist <= half_width + arena.core.radius + 4.0 {
            let better = match closest {
                None => true,
                Some(FirstHit::Striker(_, best_p)) | Some(FirstHit::Core(best_p)) => {
                    core_proj < best_p
                }
            };
            if better {
                closest = Some(FirstHit::Core(core_proj));
            }
        }
    }

    let mut visual_end = end;
    let hit = match closest {
        Some(FirstHit::Striker(ei, proj)) => {
            visual_end = caster_pos + norm_dir * proj.clamp(36.0, range);
            let is_frozen = arena.strikers[ei].has_status(StatusKind::Frozen);
            let kb = if is_frozen { frozen_knockback } else { knockback };
            let ep = arena.strikers[ei].pos;
            let kb_dir = ((ep - caster_pos).normalize_or(norm_dir) * 0.45 + norm_dir * 0.55)
                .normalize_or(norm_dir);
            let hit_ok = apply_hit_to_striker_ext(
                arena,
                ei,
                Some((caster_team, caster_slot)),
                damage,
                kb,
                kb_dir,
                false,
                false,
                step_num,
                events,
            );
            if hit_ok && is_frozen {
                let v_name = arena.strikers[ei].name.clone();
                events.push(SimEvent {
                    step: step_num,
                    message: format!("FROST LANCE LAUNCH on {}!", v_name),
                    world_pos: Some(ep),
                    tag: EventTag::HeavyHit,
                });
            }
            hit_ok
        }
        Some(FirstHit::Core(proj)) => {
            visual_end = caster_pos + norm_dir * proj.clamp(36.0, range);
            strike_core_along_attack(
                arena,
                caster_idx,
                norm_dir,
                core_speed * pow_mult,
                10.0,
                step_num,
                events,
            );
            true
        }
        None => false,
    };

    arena.beams.push(BeamFlash {
        from: caster_pos,
        to: visual_end,
        width: half_width,
        team: caster_team,
        style: BeamStyle::Laser,
        card_id: Some(card_id),
        remaining: 0.24,
        max_duration: 0.24,
    });
    hit
}

/// Advances the continuous 2D physics simulation by `dt` seconds.
/// Returns `Some(scoring_team)` if a goal was scored during this tick.
fn point_to_segment_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_squared();
    if len_sq < 1e-6 {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// Detonates an explosive projectile on impact (e.g. Kai Infernus), triggering an AoE hit, Combust, and Core blast.
fn detonate_explosive_projectile(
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

pub fn step_physics(
    arena: &mut ArenaState,
    dt: f32,
    _step_elapsed: f32,
    _step_duration: f32,
    step_num: u32,
    events: &mut Vec<SimEvent>,
) -> Option<TeamSide> {
    let phys = crate::data_db::physics_config();
    // 1. Update timers, status durations, KO respawns, and stagger recovery
    for b in &mut arena.barriers {
        b.hit_cooldown = (b.hit_cooldown - dt).max(0.0);
    }
    for team in [TeamSide::Player, TeamSide::Opponent] {
        let g_idx = ArenaState::team_gate_index(team);
        if !arena.are_barriers_down(team) {
            arena.goal_gate_open[g_idx] = 0.0;
            arena.goal_gate_unlock_delay[g_idx] = 0.0;
        } else {
            let was_open = arena.goal_gate_open[g_idx] >= 1.0 - 1e-4;
            let used_delay = dt.min(arena.goal_gate_unlock_delay[g_idx]);
            arena.goal_gate_unlock_delay[g_idx] -= used_delay;
            let rem_dt = dt - used_delay;
            if rem_dt > 0.0 && !was_open {
                arena.goal_gate_open[g_idx] =
                    (arena.goal_gate_open[g_idx] + rem_dt / GOAL_GATE_SLIDE_DURATION).min(1.0);
                if arena.goal_gate_open[g_idx] >= 1.0 - 1e-4 {
                    let side_label = if team == TeamSide::Player {
                        "Your Club"
                    } else {
                        "Rival"
                    };
                    let gx = if team == TeamSide::Player {
                        -ARENA_HALF_W
                    } else {
                        ARENA_HALF_W
                    };
                    events.push(SimEvent {
                        step: step_num,
                        message: format!("{} GOAL GATE OPEN!", side_label),
                        world_pos: Some(Vec2::new(gx, 0.0)),
                        tag: EventTag::Info,
                    });
                }
            }
        }
    }
    for orb in &mut arena.orbs {
        if !orb.active {
            orb.respawn_timer -= dt;
            if orb.respawn_timer <= 0.0 {
                orb.active = true;
                orb.respawn_timer = 0.0;
            }
        }
    }
    for beam in &mut arena.beams {
        beam.remaining -= dt;
    }
    arena.beams.retain(|b| b.remaining > 0.0);
    arena.core.tick_touch_timers(dt);
    arena.global_cast_gap_timer = (arena.global_cast_gap_timer - dt).max(0.0);

    for creation in &mut arena.creations {
        creation.remaining -= dt;
        creation.age += dt;
    }
    arena.creations.retain(|c| c.remaining > 0.0);

    for ring in &mut arena.fire_rings {
        ring.remaining -= dt;
        for cd in &mut ring.hit_cooldowns {
            cd.2 -= dt;
        }
        ring.hit_cooldowns.retain(|cd| cd.2 > 0.0);
    }
    arena.fire_rings.retain(|r| r.remaining > 0.0);

    for patch in &mut arena.fire_trails {
        patch.remaining -= dt;
    }
    arena.fire_trails.retain(|p| p.remaining > 0.0);

    for wall in &mut arena.fire_walls {
        wall.remaining -= dt;
    }
    arena.fire_walls.retain(|w| w.remaining > 0.0);

    for prism in &mut arena.reflection_prisms {
        prism.remaining -= dt;
    }
    arena.reflection_prisms.retain(|p| p.remaining > 0.0);

    // Estelle Mine: fades invisible to enemies, detonates on enemy walk-over
    let mut mines = std::mem::take(&mut arena.stealth_mines);
    for mine in &mut mines {
        mine.elapsed += dt;
        mine.remaining -= dt;
    }
    mines.retain(|mine| {
        if mine.remaining <= 0.0 {
            return false;
        }
        let triggered = arena.strikers.iter().any(|e| {
            e.team != mine.owner_team
                && !e.is_ko()
                && !e.is_untargetable()
                && e.airborne_height() <= 24.0
                && !e.has_status(StatusKind::Evading)
                && e.pos.distance(mine.pos) <= mine.trigger_radius + e.derived().radius
        });
        if !triggered {
            return true;
        }
        let owner_idx_opt = arena.striker_index(mine.owner_team, mine.owner_slot);
        let pow_mult = owner_idx_opt
            .map(|oi| arena.strikers[oi].derived().power_mult)
            .unwrap_or(1.0);
        for ei in 0..arena.strikers.len() {
            if arena.strikers[ei].team == mine.owner_team
                || arena.strikers[ei].is_ko()
                || arena.strikers[ei].is_untargetable()
                || arena.strikers[ei].airborne_height() > 28.0
            {
                continue;
            }
            let e_rad = arena.strikers[ei].derived().radius;
            let e_pos = arena.strikers[ei].pos;
            if e_pos.distance(mine.pos) <= mine.blast_radius + e_rad {
                let radial = (e_pos - mine.pos).normalize_or(Vec2::new(mine.owner_team.forward_x(), 0.0));
                let (wall_dir, wall_dist) = ai::nearest_ko_wall_dir(e_pos);
                let kb_dir = if wall_dist < 260.0 {
                    (radial * 0.72 + wall_dir * 0.28).normalize_or(radial)
                } else {
                    radial
                };
                apply_hit_to_striker(
                    arena,
                    ei,
                    Some((mine.owner_team, mine.owner_slot)),
                    mine.damage,
                    mine.knockback,
                    kb_dir,
                    false,
                    step_num,
                    events,
                );
            }
        }
        if arena.core.pos.distance(mine.pos) <= mine.blast_radius + arena.core.radius {
            if let Some(oi) = owner_idx_opt {
                let c_dir = if arena.core.pos.distance(mine.pos) > 4.0 {
                    (arena.core.pos - mine.pos).normalize()
                } else {
                    Vec2::new(mine.owner_team.forward_x(), 0.0)
                };
                let fwd = mine.owner_team.forward_x();
                let safe_dir = if c_dir.x * fwd < 0.05 {
                    Vec2::new(fwd, c_dir.y * 0.5).normalize_or(Vec2::new(fwd, 0.0))
                } else {
                    c_dir
                };
                strike_core_along_attack(
                    arena,
                    oi,
                    safe_dir,
                    mine.core_speed * pow_mult,
                    10.0,
                    step_num,
                    events,
                );
            }
        }
        arena.beams.push(BeamFlash {
            from: mine.pos,
            to: mine.pos,
            width: mine.blast_radius * 2.0,
            team: mine.owner_team,
            style: BeamStyle::ShockRing,
            card_id: Some(CardId::EstelleMine),
            remaining: 0.30,
            max_duration: 0.30,
        });
        events.push(SimEvent {
            step: step_num,
            message: "MINE DETONATED!".to_string(),
            world_pos: Some(mine.pos),
            tag: EventTag::HeavyHit,
        });
        false
    });
    arena.stealth_mines = mines;

    let wildfire_cat_teams = (
        arena
            .strikers
            .iter()
            .any(|s| s.team == TeamSide::Player && s.has_awakening(AwakeningId::WildfireCatalyst)),
        arena
            .strikers
            .iter()
            .any(|s| s.team == TeamSide::Opponent && s.has_awakening(AwakeningId::WildfireCatalyst)),
    );
    let player_tactic = arena.point_tactic(TeamSide::Player).map(|t| (t.card_id, t.target));
    let opponent_tactic = arena
        .point_tactic(TeamSide::Opponent)
        .map(|t| (t.card_id, t.target));
    let mut resonance_detonations: Vec<(usize, Vec2, Option<(TeamSide, RoleSlot)>)> = Vec::new();

    for idx in 0..arena.strikers.len() {
        let s = &mut arena.strikers[idx];
        s.prev_pos = s.pos;
        s.strike_cooldown = (s.strike_cooldown - dt).max(0.0);
        s.card_chain_cooldown = (s.card_chain_cooldown - dt).max(0.0);
        s.body_block_cooldown = (s.body_block_cooldown - dt).max(0.0);
        s.hitstun_timer = (s.hitstun_timer - dt).max(0.0);
        s.evade_cooldown = (s.evade_cooldown - dt).max(0.0);
        s.stamina_rest_timer = (s.stamina_rest_timer - dt).max(0.0);
        s.fire_trail_burn_cd = (s.fire_trail_burn_cd - dt).max(0.0);
        if s.blazing_trail_remaining > 0.0 {
            s.blazing_trail_remaining = (s.blazing_trail_remaining - dt).max(0.0);
        }
        s.time_since_damaged += dt;
        s.last_hit_age += dt;
        if let Some((_, _, ref mut age)) = s.prev_hit_by {
            *age += dt;
        }
        if s.combo_timer > 0.0 {
            s.combo_timer -= dt;
        }

        let mut just_recovered_stagger = false;
        let mut resonance_triggered = false;
        let mut kings_plan_expired = false;
        for st in &mut s.statuses {
            if matches!(st.kind, StatusKind::OffenseStance | StatusKind::DefenseStance) {
                st.remaining = 999.0;
                continue;
            }
            st.remaining -= dt;
            if st.kind == StatusKind::Tempo && st.remaining <= 0.0 && st.potency > 1.05 {
                st.potency -= 1.0;
                st.remaining = 3.8;
            }
            if st.kind == StatusKind::Staggered && st.remaining <= 0.0 {
                just_recovered_stagger = true;
            }
            if st.kind == StatusKind::Resonance && st.remaining <= 0.0 {
                resonance_triggered = true;
            }
            if st.kind == StatusKind::KingsPlan && st.remaining <= 0.0 {
                kings_plan_expired = true;
            }
        }
        s.statuses.retain(|st| st.remaining > 0.0);
        if !s.fed_timers.is_empty() {
            for ft in &mut s.fed_timers {
                *ft -= dt;
            }
            s.fed_timers.retain(|&t| t > 0.0);
            if s.fed_timers.is_empty() {
                s.statuses.retain(|st| st.kind != StatusKind::Fed);
            } else {
                let max_rem = s.fed_timers.iter().copied().fold(0.0_f32, f32::max);
                let stacks = s.fed_timers.len() as f32;
                if let Some(existing) = s.statuses.iter_mut().find(|st| st.kind == StatusKind::Fed)
                {
                    existing.remaining = max_rem;
                    existing.potency = stacks;
                } else {
                    s.statuses.push(crate::stats::StatusEffect {
                        kind: StatusKind::Fed,
                        remaining: max_rem,
                        potency: stacks,
                    });
                }
            }
        }
        if kings_plan_expired
            && !s.has_status(StatusKind::KingsPlan)
            && s.status_stacks(StatusKind::PerformancePressure) >= 3.0
        {
            s.statuses
                .retain(|st| st.kind != StatusKind::PerformancePressure);
        }
        if resonance_triggered && !s.is_ko() {
            resonance_detonations.push((idx, s.pos, s.resonance_source.take()));
        }

        if just_recovered_stagger {
            let d = s.derived();
            s.stagger = (d.max_stagger * d.stagger_recovery_ratio).max(s.stagger);
        }

        if s.is_ko() {
            s.ko_timer -= dt;
            if s.ko_timer <= 0.0 {
                s.ko_timer = 0.0;
                let derived = s.derived();
                s.pos = ArenaState::spawn_position(s.team, s.role);
                s.prev_pos = s.pos;
                s.breakdown_corner = crate::arena::nearest_safe_corner(s.pos);
                s.vel = Vec2::ZERO;
                s.knockback_vel = Vec2::ZERO;
                s.stagger = derived.max_stagger;
                s.guard = 0.0;
                s.stamina = derived.max_stamina;
                s.combo_hits = 0;
                s.combo_timer = 0.0;
                s.card_chain_cooldown = 0.0;
                s.hitstun_timer = 0.0;
                s.evade_cooldown = 0.0;
                s.ai_cast_cooldown = 0.30;
                s.stamina_rest_timer = 0.0;
                s.hand_stall_timer = 0.0;
                s.armed_elapsed = 0.0;
                s.deck_draw_timer = derived.card_draw_interval;
                s.last_played_card_uid = None;
                s.resonance_source = None;
                s.personal_deck.hand_limit = 0;
                let mut rng_state = arena.rng_state;
                s.personal_deck.discard_hand();
                s.personal_deck.draw_lcg(4, &mut rng_state);
                arena.rng_state = rng_state;
                s.windup_card = None;
                s.windup_timer = 0.0;
                s.windup_duration = 0.0;
                s.pending_burst_shots.clear();
                s.pending_melee_swings.clear();
                s.fed_timers.clear();
                s.blazing_trail_remaining = 0.0;
                s.armed_cards.clear();
                s.last_hit_by = None;
                if s.has_weight_shift_kit() {
                    s.ensure_weight_stance();
                }
                events.push(SimEvent {
                    step: step_num,
                    message: format!("{} respawned!", s.name),
                    world_pos: Some(s.pos),
                    tag: EventTag::Info,
                });
            }
            continue;
        }

        if !arena.lab_sandbox_mode {
            let team_tactic = if s.team == TeamSide::Player {
                player_tactic
            } else {
                opponent_tactic
            };
            let draw_rate = if matches!(team_tactic, Some((crate::cards::CardId::CoachsOverdrive, _))) {
                1.35
            } else {
                1.0
            };
            let draw_interval = s.derived().card_draw_interval;
            s.deck_draw_timer -= dt * draw_rate;
            if s.deck_draw_timer <= 0.0 {
                let mut rng_state = arena.rng_state;
                s.personal_deck.draw_lcg(1, &mut rng_state);
                arena.rng_state = rng_state;
                s.deck_draw_timer += draw_interval;
                if s.deck_draw_timer <= 0.0 {
                    s.deck_draw_timer = draw_interval;
                }
            }
        }

        // Take Aim: Sniper cards in hand gradually charge from 0 to 100 (Empowered at 100)
        let mut max_take_aim: Option<f32> = None;
        for card in &mut s.personal_deck.hand {
            if card.def().take_aim {
                card.take_aim_charge = (card.take_aim_charge + 28.0 * dt).min(100.0);
                max_take_aim = Some(max_take_aim.map_or(card.take_aim_charge, |m| m.max(card.take_aim_charge)));
            }
        }
        if let Some((wc, _)) = s.windup_card {
            if crate::cards::card_def(wc, crate::cards::CardOwner::Striker(s.role)).take_aim {
                let wc_ch = s.windup_take_aim_charge;
                max_take_aim = Some(max_take_aim.map_or(wc_ch, |m| m.max(wc_ch)));
            }
        }
        if let Some(ch) = max_take_aim {
            s.statuses.retain(|st| st.kind != StatusKind::TakeAim);
            s.statuses.push(crate::stats::StatusEffect {
                kind: StatusKind::TakeAim,
                remaining: 1.0,
                potency: ch,
            });
        } else {
            s.statuses.retain(|st| st.kind != StatusKind::TakeAim);
        }

        if s.combo_timer <= 0.0 || s.has_status(StatusKind::Staggered) {
            s.combo_hits = 0;
            s.combo_timer = 0.0;
        }

        let d = s.derived();
        let burn_stacks = s.status_stacks(StatusKind::Burn);
        if burn_stacks > 0.0 {
            s.time_since_damaged = 0.0;
            let was_stag = s.has_status(StatusKind::Staggered);
            let opp_catalyst = if s.team == TeamSide::Player {
                wildfire_cat_teams.1
            } else {
                wildfire_cat_teams.0
            };
            let dot_mult = if opp_catalyst { 1.4 } else { 1.0 };
            let dot =
                d.max_stagger * (phys.burn_max_hp_pct_per_stack * 0.01) * burn_stacks * dot_mult * dt;
            s.stagger = (s.stagger - dot).max(0.0);
            if s.stagger <= 0.0 && !was_stag {
                s.add_status(StatusKind::Staggered, phys.staggered_duration, 1.0);
                let s_name = s.name.clone();
                let s_pos = s.pos;
                events.push(SimEvent {
                    step: step_num,
                    message: format!("BURNED OUT! {} is STAGGERED!", s_name),
                    world_pos: Some(s_pos),
                    tag: EventTag::Info,
                });
                if s.interrupt_armed_moves() {
                    events.push(SimEvent {
                        step: step_num,
                        message: format!("INTERRUPTED! {}", s_name),
                        world_pos: Some(s_pos),
                        tag: EventTag::HeavyHit,
                    });
                }
            }
        }

        let s_team = s.team;
        let s_slot = s.role;
        let pt_card = if s_team == TeamSide::Player {
            player_tactic
        } else {
            opponent_tactic
        };
        let pt_second_wind = pt_card == Some((crate::cards::CardId::SecondWind, crate::cards::MoveTarget::Striker { team: s_team, slot: s_slot }));
        let mut regen_per_sec = d.stamina_regen_per_step / 1.32;
        if pt_second_wind {
            regen_per_sec *= 1.45;
        } else if matches!(pt_card, Some((crate::cards::CardId::CoachsOverdrive, _))) {
            regen_per_sec *= 1.25;
        }
        s.stamina = (s.stamina + regen_per_sec * dt).min(d.max_stamina);
        if matches!(pt_card, Some((crate::cards::CardId::DefensiveFormation, _)))
            && s.pos.x * s_team.forward_x() < 40.0
            && s.guard < 120.0
        {
            s.guard = (s.guard + 18.0 * dt).min(120.0);
        }
        if !s.has_status(StatusKind::Staggered) {
            let mut regen_rate = if s.time_since_damaged >= d.stagger_regen_delay {
                d.stagger_regen_per_sec
            } else {
                0.0
            };
            if burn_stacks > 0.0 {
                regen_rate *= phys.burn_regen_mult;
            }
            s.stagger = (s.stagger + regen_rate * dt).min(d.max_stagger);
        }
    }

    // 1b. Resolve expired Judoist Resonance AoE explosions
    for (host_idx, center, source) in resonance_detonations {
        let host_team = arena.strikers[host_idx].team;
        let host_slot = arena.strikers[host_idx].role;
        let aoe_radius = 165.0_f32;
        for ei in 0..arena.strikers.len() {
            if arena.strikers[ei].team != host_team || arena.strikers[ei].is_ko() {
                continue;
            }
            let e_rad = arena.strikers[ei].derived().radius;
            if arena.strikers[ei].pos.distance(center) <= aoe_radius + e_rad {
                let push_dir = (arena.strikers[ei].pos - center).normalize_or(Vec2::X);
                apply_hit_to_striker(
                    arena,
                    ei,
                    source,
                    115.0,
                    265.0,
                    push_dir,
                    false,
                    step_num,
                    events,
                );
            }
        }
        if arena.core.pos.distance(center) <= aoe_radius + arena.core.radius {
            if let Some((src_team, src_slot)) = source {
                if let Some(src_idx) = arena.striker_index(src_team, src_slot) {
                    let kick_dir = (arena.core.pos - center)
                        .normalize_or(Vec2::new(src_team.forward_x(), 0.0));
                    strike_core_along_attack(
                        arena,
                        src_idx,
                        kick_dir,
                        880.0,
                        8.0,
                        step_num,
                        events,
                    );
                }
            }
        }
        arena.beams.push(BeamFlash {
            from: center,
            to: center,
            width: aoe_radius * 2.0,
            team: host_team.opposite(),
            style: BeamStyle::ShockRing,
            card_id: Some(CardId::JulietteForcePalm),
            remaining: 0.28,
            max_duration: 0.28,
        });
        events.push(SimEvent {
            step: step_num,
            message: "RESONANCE BLAST!".to_string(),
            world_pos: Some(center),
            tag: EventTag::ResonanceDetonated {
                team: host_team,
                slot: host_slot,
            },
        });
    }

    // 2. Real-time autonomous Striker deck picks + Armed card triggers + AI steering + Basic Strikes
    for idx in 0..arena.strikers.len() {
        if arena.strikers[idx].is_ko() {
            continue;
        }
        if !arena.lab_sandbox_mode {
            ai::tick_autonomous_striker_deck(arena, idx, dt, step_num, events);
        }
        ai::try_trigger_armed_cards(arena, idx, dt, step_num, events);

        // Fire queued post-warp landing Charged Shot (Estelle Warp Shot)
        if let Some(mut pls) = arena.strikers[idx].pending_landing_shot.take() {
            let interrupted = arena.strikers[idx].is_ko()
                || arena.strikers[idx].has_status(StatusKind::Staggered)
                || arena.strikers[idx].has_status(StatusKind::Frozen)
                || arena.strikers[idx].has_status(StatusKind::Breakdown);
            if !interrupted {
                let s_pos = arena.strikers[idx].pos;
                let s_team = arena.strikers[idx].team;
                let s_fwd = s_team.forward_x();
                let live_pt = match pls.target {
                    MoveTarget::Core => {
                        ai::find_prism_bank_aim(arena, s_team, s_pos, arena.core.pos)
                            .unwrap_or(arena.core.pos)
                    }
                    MoveTarget::Striker { team, slot } => arena
                        .striker_index(team, slot)
                        .filter(|&i| !arena.strikers[i].is_ko() && !arena.strikers[i].is_untargetable())
                        .map(|i| {
                            ai::find_prism_bank_aim(arena, s_team, s_pos, arena.strikers[i].pos)
                                .unwrap_or(arena.strikers[i].pos)
                        })
                        .unwrap_or(s_pos + pls.aim_dir * 320.0),
                    MoveTarget::None => s_pos + pls.aim_dir * 320.0,
                };
                let des_dir = (live_pt - s_pos).normalize_or(pls.aim_dir);
                if pls.target != MoveTarget::Core || des_dir.x * s_fwd >= 0.05 {
                    pls.aim_dir = pls
                        .aim_dir
                        .lerp(des_dir, (16.0 * dt).min(1.0))
                        .normalize_or(des_dir);
                }
                arena.strikers[idx].facing = pls.aim_dir;
                pls.remaining_aim -= dt;
                if pls.remaining_aim <= 0.0 {
                    let (ta_dmg, ta_kb, ta_core, _) = ai::take_aim_multipliers(pls.take_aim_charge);
                    let mut dummy_mod = crate::cards::StrikeMod::default();
                    let _ = &mut dummy_mod;
                    fire_charged_or_laser_beam(
                        arena,
                        idx,
                        CardId::EstelleChargedShot,
                        pls.aim_dir,
                        pls.range,
                        pls.half_width,
                        pls.damage * ta_dmg,
                        pls.knockback * ta_kb,
                        pls.core_speed * ta_core,
                        dummy_mod,
                        true,
                        step_num,
                        events,
                    );
                } else {
                    arena.strikers[idx].pending_landing_shot = Some(pls);
                }
            }
        }

        // Fire queued sequential burst projectiles (e.g. Kai Fire Barrage, Estelle Fan of Ice)
        if !arena.strikers[idx].pending_burst_shots.is_empty() {
            let interrupted = arena.strikers[idx].is_ko()
                || arena.strikers[idx].has_status(StatusKind::Staggered)
                || arena.strikers[idx].has_status(StatusKind::Frozen)
                || arena.strikers[idx].has_status(StatusKind::Breakdown);
            if interrupted {
                arena.strikers[idx].pending_burst_shots.clear();
            } else {
                let mut shots = std::mem::take(&mut arena.strikers[idx].pending_burst_shots);
                let mut ready = Vec::new();
                let mut remaining = Vec::new();
                for mut sh in shots.drain(..) {
                    sh.delay -= dt;
                    if sh.delay <= 0.0 {
                        ready.push(sh);
                    } else {
                        remaining.push(sh);
                    }
                }
                arena.strikers[idx].pending_burst_shots = remaining;
                let s_pos = arena.strikers[idx].pos;
                let s_team = arena.strikers[idx].team;
                let s_slot = arena.strikers[idx].role;
                let s_fwd = s_team.forward_x();
                for sh in ready {
                    let mut dir = sh.base_dir.normalize_or(Vec2::X);
                    let mut assigned_mt = sh.assigned_mark_target;
                    let mut homing_val = sh.homing_strength;
                    if sh.seeks_marked {
                        let resolved_mt = assigned_mt
                            .and_then(|mt| arena.resolve_marked_target_pos(s_team, mt).map(|p| (mt, p)))
                            .or_else(|| arena.marked_targets_for(s_team, s_pos).first().copied());
                        if let Some((mt_id, tp)) = resolved_mt {
                            dir = (tp - s_pos).normalize_or(dir);
                            assigned_mt = Some(mt_id);
                        } else {
                            // No targets are Marked: fire straight in front along base_dir without tracking
                            assigned_mt = None;
                        }
                        homing_val = homing_val.max(11.0);
                    } else if sh.card_id != crate::cards::CardId::KaiFireBarrage {
                        let live_target_pos = match sh.target {
                            MoveTarget::Core => {
                                let mut est = arena.core.pos;
                                for _ in 0..4 {
                                    let flight = ((s_pos.distance(est) - 30.0).max(0.0)
                                        / sh.speed.max(200.0))
                                    .clamp(0.0, 1.35);
                                    est = ai::predict_core_trajectory(arena, flight);
                                }
                                Some(est)
                            }
                            MoveTarget::Striker { team, slot } => arena
                                .striker_index(team, slot)
                                .filter(|&i| !arena.strikers[i].is_ko())
                                .map(|i| {
                                    let mut est = arena.strikers[i].pos;
                                    for _ in 0..4 {
                                        let flight = ((s_pos.distance(est) - 30.0).max(0.0)
                                            / sh.speed.max(200.0))
                                        .clamp(0.0, 1.35);
                                        est = ai::predict_striker_pos(arena, i, flight);
                                    }
                                    est
                                }),
                            MoveTarget::None => None,
                        };
                        if let Some(tp) = live_target_pos {
                            let desired = (tp - s_pos).normalize_or(dir);
                            if sh.target != MoveTarget::Core || desired.x * s_fwd >= 0.05 {
                                let base_ang = dir.y.atan2(dir.x);
                                let des_ang = desired.y.atan2(desired.x);
                                let mut diff = des_ang - base_ang;
                                while diff > std::f32::consts::PI {
                                    diff -= std::f32::consts::TAU;
                                }
                                while diff < -std::f32::consts::PI {
                                    diff += std::f32::consts::TAU;
                                }
                                let clamped = base_ang + diff.clamp(-0.65, 0.65) + sh.angle_offset;
                                dir = Vec2::new(clamped.cos(), clamped.sin());
                            } else if sh.angle_offset.abs() > 1e-4 {
                                let ang = dir.y.atan2(dir.x) + sh.angle_offset;
                                dir = Vec2::new(ang.cos(), ang.sin());
                            }
                        } else if sh.angle_offset.abs() > 1e-4 {
                            let ang = dir.y.atan2(dir.x) + sh.angle_offset;
                            dir = Vec2::new(ang.cos(), ang.sin());
                        }
                    } else if sh.angle_offset.abs() > 1e-4 {
                        let ang = dir.y.atan2(dir.x) + sh.angle_offset;
                        dir = Vec2::new(ang.cos(), ang.sin());
                    }
                    arena.strikers[idx].facing = dir;
                    let perp = Vec2::new(-dir.y, dir.x);
                    let pid = arena.alloc_id();
                    arena.projectiles.push(Projectile {
                        id: pid,
                        card_id: sh.card_id,
                        owner_team: s_team,
                        owner_slot: s_slot,
                        pos: s_pos + dir * 30.0 + perp * sh.lateral_offset,
                        vel: dir * sh.speed,
                        radius: sh.radius,
                        remaining: sh.lifetime,
                        damage: sh.damage,
                        knockback: sh.knockback,
                        core_speed: sh.core_speed,
                        pierce_players: sh.pierce_players,
                        slow_on_hit: sh.slow_on_hit,
                        spin_overcharge: false,
                        refund_stam_on_core: 0.0,
                        homing_strength: homing_val,
                        ally_shield_on_pass: sh.ally_shield_on_pass,
                        chill_stacks: sh.chill_stacks,
                        apply_shrunk_hex: sh.apply_shrunk_hex,
                        burn_stacks: sh.burn_stacks,
                        curve_spin: sh.curve_spin,
                        explode_radius: sh.explode_radius,
                        combust_on_hit: sh.combust_on_hit,
                        empowered_snipe: false,
                        apply_mark_duration: 0.0,
                        seeks_marked: sh.seeks_marked,
                        assigned_mark_target: assigned_mt,
                        stun_duration: sh.stun_duration,
                        stop_core_dead: sh.stop_core_dead,
                        pierce_core: false,
                        hit_core: false,
                        split_wall_ids: Vec::new(),
                        hit_enemies: Vec::new(),
                        buffed_allies: Vec::new(),
                    });
                }
            }
        }

        // Fire queued sequential follow-up melee swings (e.g. Dubu Tofu Smash back-and-forth)
        if !arena.strikers[idx].pending_melee_swings.is_empty() {
            let interrupted = arena.strikers[idx].is_ko()
                || arena.strikers[idx].has_status(StatusKind::Staggered)
                || arena.strikers[idx].has_status(StatusKind::Frozen)
                || arena.strikers[idx].has_status(StatusKind::Grappled)
                || arena.strikers[idx].has_status(StatusKind::Breakdown);
            if interrupted {
                arena.strikers[idx].pending_melee_swings.clear();
            } else {
                let mut swings = std::mem::take(&mut arena.strikers[idx].pending_melee_swings);
                let mut ready = Vec::new();
                let mut remaining = Vec::new();
                for mut sw in swings.drain(..) {
                    sw.delay -= dt;
                    if sw.delay <= 0.0 {
                        ready.push(sw);
                    } else {
                        remaining.push(sw);
                    }
                }
                arena.strikers[idx].pending_melee_swings = remaining;
                let s_pos = arena.strikers[idx].pos;
                let s_team = arena.strikers[idx].team;
                for sw in ready {
                    arena.strikers[idx].facing = sw.dir;
                    let _ = execute_melee_with_mod(
                        arena,
                        idx,
                        sw.dir,
                        sw.range,
                        sw.half_width,
                        sw.damage,
                        sw.knockback,
                        sw.core_speed,
                        false,
                        crate::cards::StrikeMod::default(),
                        step_num,
                        events,
                    );
                    arena.beams.push(BeamFlash {
                        from: s_pos,
                        to: s_pos + sw.dir * sw.range,
                        width: sw.half_width,
                        team: s_team,
                        style: BeamStyle::MeleeSlash,
                        card_id: Some(sw.card_id),
                        remaining: 0.24,
                        max_duration: 0.24,
                    });
                }
            }
        }

        if let Some(mut leap) = arena.strikers[idx].active_leap.take() {
            leap.elapsed += dt;
            let t = (leap.elapsed / leap.duration.max(0.05)).clamp(0.0, 1.0);
            if t < 0.78 {
                if let Some(tgt) = leap.track_target {
                    let tgt_pos = match tgt {
                        MoveTarget::Core => Some(arena.core.pos),
                        MoveTarget::Striker { team, slot } => arena
                            .striker_index(team, slot)
                            .filter(|&i| !arena.strikers[i].is_ko())
                            .map(|i| arena.strikers[i].pos),
                        MoveTarget::None => None,
                    };
                    if let Some(tp) = tgt_pos {
                        let diff = tp - leap.end_pos;
                        let max_step = 380.0 * dt;
                        if diff.length() > max_step {
                            leap.end_pos += diff.normalize() * max_step;
                        } else {
                            leap.end_pos = tp;
                        }
                        let from_start = leap.end_pos - leap.start_pos;
                        if from_start.length() > 340.0 {
                            leap.end_pos = leap.start_pos + from_start.normalize() * 340.0;
                        }
                        leap.end_pos.x = leap.end_pos.x.clamp(-ARENA_HALF_W + 45.0, ARENA_HALF_W - 45.0);
                        leap.end_pos.y = leap.end_pos.y.clamp(-ARENA_HALF_H + 45.0, ARENA_HALF_H - 45.0);
                    }
                }
            }
            let mut next_pos = leap.start_pos.lerp(leap.end_pos, t);
            if arena.strikers[idx].role == RoleSlot::Goalie {
                let fwd = arena.strikers[idx].team.forward_x();
                if fwd > 0.0 {
                    next_pos.x = next_pos.x.min(-185.0);
                } else {
                    next_pos.x = next_pos.x.max(185.0);
                }
            }
            arena.strikers[idx].pos = next_pos;
            arena.strikers[idx].vel = Vec2::ZERO;
            let early_core_intercept = leap.slam_on_land
                && t >= 0.72
                && arena.core.pos.distance(next_pos)
                    <= arena.strikers[idx].derived().radius + arena.core.radius + 32.0;
            if t < 1.0 && !early_core_intercept {
                arena.strikers[idx].active_leap = Some(leap);
            } else if leap.slam_on_land {
                let side = arena.strikers[idx].team;
                let slot = arena.strikers[idx].role;
                let fwd = side.forward_x();
                let dest = arena.strikers[idx].pos;
                let step_dir = (leap.end_pos - leap.start_pos).normalize_or(Vec2::new(fwd, 0.0));
                apply_beam_or_cone(
                    arena,
                    idx,
                    step_dir,
                    leap.radius,
                    leap.radius,
                    leap.damage,
                    leap.knockback,
                    leap.core_speed,
                    true,
                    step_num,
                    events,
                );
                if leap.burn_aoe > 0.0 {
                    trigger_burn_splash(
                        arena,
                        side,
                        slot,
                        dest,
                        leap.radius,
                        0.0,
                        leap.burn_aoe,
                        step_num,
                        events,
                    );
                }
                if leap.ignite_core {
                    arena.core.flame_charge_timer = arena.core.flame_charge_timer.max(4.0);
                }
                arena.beams.push(BeamFlash {
                    from: dest,
                    to: dest,
                    width: leap.radius * 2.0,
                    team: side,
                    style: BeamStyle::ShockRing,
                    card_id: Some(leap.card_id),
                    remaining: 0.30,
                    max_duration: 0.30,
                });
                if leap.spawn_creation {
                    let id = arena.alloc_id();
                    arena.creations.push(Creation {
                        id,
                        owner_team: side,
                        owner_slot: slot,
                        pos: dest,
                        radius: 46.0,
                        remaining: 3.5,
                        is_tofu_block: false,
                        edible_heal: 0.0,
                        age: 0.0,
                    });
                }
                let actor_name = arena.strikers[idx].name.clone();
                events.push(SimEvent {
                    step: step_num,
                    message: format!("LANDING SLAM! {}", actor_name),
                    world_pos: Some(dest),
                    tag: EventTag::LeapLanded {
                        card_id: leap.card_id,
                        team: side,
                        slot,
                    },
                });
                if leap.swap_stance_on_land {
                    let entered = arena.strikers[idx].swap_weight_stance();
                    events.push(SimEvent {
                        step: step_num,
                        message: if entered == StatusKind::OffenseStance {
                            "STANCE: OFFENSE".to_string()
                        } else {
                            "STANCE: DEFENSE".to_string()
                        },
                        world_pos: Some(dest),
                        tag: EventTag::StanceSwitched {
                            team: side,
                            slot,
                            offense: entered == StatusKind::OffenseStance,
                        },
                    });
                }
                let move_spd = arena.strikers[idx].derived().move_speed;
                arena.strikers[idx].vel = arena.strikers[idx].facing * (move_spd * 0.65);
            } else {
                let move_spd = arena.strikers[idx].derived().move_speed;
                let step_dir = (leap.end_pos - leap.start_pos).normalize_or(Vec2::ZERO);
                arena.strikers[idx].vel = step_dir * (move_spd * 0.85);
            }
        } else if let Some(mut dash) = arena.strikers[idx].active_dash.take() {
            let step_dist = (dash.speed * dt).min(dash.remaining_distance);
            let total_d = dash.total_distance.max(dash.remaining_distance).max(1.0);
            let prev_t = (1.0 - (dash.remaining_distance / total_d)).clamp(0.0, 1.0);
            let next_t =
                (1.0 - ((dash.remaining_distance - step_dist) / total_d)).clamp(0.0, 1.0);
            let perp = Vec2::new(-dash.dir.y, dash.dir.x);
            let weave_delta = if dash.lateral_weave > 0.0 {
                let s0 = (prev_t * std::f32::consts::TAU).sin() * dash.lateral_weave;
                let s1 = (next_t * std::f32::consts::TAU).sin() * dash.lateral_weave;
                perp * (s1 - s0)
            } else {
                Vec2::ZERO
            };
            arena.strikers[idx].pos += dash.dir * step_dist + weave_delta;
            if arena.strikers[idx].role == RoleSlot::Goalie {
                let fwd = arena.strikers[idx].team.forward_x();
                if fwd > 0.0 {
                    arena.strikers[idx].pos.x = arena.strikers[idx].pos.x.min(-185.0);
                } else {
                    arena.strikers[idx].pos.x = arena.strikers[idx].pos.x.max(185.0);
                }
            }
            arena.strikers[idx].facing = dash.dir;
            dash.remaining_distance -= step_dist;

            let caster_team = arena.strikers[idx].team;
            let caster_slot = arena.strikers[idx].role;
            let caster_pos = arena.strikers[idx].pos;
            let caster_rad = arena.strikers[idx].derived().radius;
            let pow_mult = arena.strikers[idx].derived().power_mult;
            let mut stopped_early = false;

            for enemy_idx in 0..arena.strikers.len() {
                if arena.strikers[enemy_idx].team == caster_team
                    || arena.strikers[enemy_idx].is_ko()
                {
                    continue;
                }
                let enemy_slot = arena.strikers[enemy_idx].role;
                if dash.hit_enemies.contains(&enemy_slot) {
                    continue;
                }
                let enemy_rad = arena.strikers[enemy_idx].derived().radius;
                if arena.strikers[enemy_idx].pos.distance(caster_pos)
                    <= caster_rad + enemy_rad + 14.0
                {
                    dash.hit_enemies.push(enemy_slot);
                    let hits = dash.hits.max(1);
                    let mut landed_any = false;
                    for h in 0..hits {
                        let kb = if h + 1 == hits {
                            dash.knockback
                        } else {
                            dash.knockback * 0.25
                        };
                        if apply_hit_to_striker(
                            arena,
                            enemy_idx,
                            Some((caster_team, caster_slot)),
                            dash.damage,
                            kb,
                            dash.dir,
                            false,
                            step_num,
                            events,
                        ) {
                            landed_any = true;
                        }
                    }
                    if landed_any && dash.burn_on_hit > 0.0 {
                        arena.strikers[enemy_idx].add_burn(dash.burn_on_hit, 5.0);
                    }
                    if landed_any && !dash.granted_tempo && dash.tempo_gain_on_hit > 0 {
                        dash.granted_tempo = true;
                        let new_t = arena.strikers[idx].add_tempo(dash.tempo_gain_on_hit);
                        if dash.tempo_self_draw_req > 0 && new_t >= dash.tempo_self_draw_req {
                            let excl = dash.card_uid.or(arena.strikers[idx].last_played_card_uid);
                            let mut rng_state = arena.rng_state;
                            arena.strikers[idx]
                                .personal_deck
                                .draw_specific_card_lcg(dash.card_id, excl, &mut rng_state);
                            arena.rng_state = rng_state;
                        }
                    }
                    if dash.stop_on_first_hit {
                        stopped_early = true;
                        dash.remaining_distance = 0.0;
                        break;
                    }
                }
            }

            if !stopped_early
                && !dash.hit_core
                && arena.core.pos.distance(caster_pos) <= caster_rad + arena.core.radius + 16.0
            {
                dash.hit_core = true;
                strike_core_along_attack(
                    arena,
                    idx,
                    dash.dir,
                    dash.core_speed * pow_mult,
                    10.0,
                    step_num,
                    events,
                );
                if dash.ignite_core {
                    arena.core.flame_charge_timer = arena.core.flame_charge_timer.max(4.0);
                }
                if dash.spin_core {
                    arena.core.spin_boost_timer = arena.core.spin_boost_timer.max(3.5);
                    arena.core.overcharge_pierce = true;
                }
                if !dash.granted_tempo && dash.tempo_gain_on_hit > 0 {
                    dash.granted_tempo = true;
                    let new_t = arena.strikers[idx].add_tempo(dash.tempo_gain_on_hit);
                    if dash.tempo_self_draw_req > 0 && new_t >= dash.tempo_self_draw_req {
                        let excl = dash.card_uid.or(arena.strikers[idx].last_played_card_uid);
                        let mut rng_state = arena.rng_state;
                        arena.strikers[idx]
                            .personal_deck
                            .draw_specific_card_lcg(dash.card_id, excl, &mut rng_state);
                        arena.rng_state = rng_state;
                    }
                }
                if dash.stop_on_first_hit {
                    stopped_early = true;
                    dash.remaining_distance = 0.0;
                }
            }

            if dash.remaining_distance > 1.0 && !stopped_early {
                arena.strikers[idx].active_dash = Some(dash);
            } else if dash.swap_stance_after {
                let entered = arena.strikers[idx].swap_weight_stance();
                events.push(SimEvent {
                    step: step_num,
                    message: if entered == StatusKind::OffenseStance {
                        "STANCE: OFFENSE".to_string()
                    } else {
                        "STANCE: DEFENSE".to_string()
                    },
                    world_pos: Some(caster_pos),
                    tag: EventTag::StanceSwitched {
                        team: caster_team,
                        slot: caster_slot,
                        offense: entered == StatusKind::OffenseStance,
                    },
                });
            }
        } else {
            let (raw_desired_vel, strike_dir) = if arena.strikers[idx].has_status(StatusKind::Grappled)
                || (arena.lab_sandbox_mode
                    && !arena.strikers[idx].has_status(StatusKind::Breakdown)
                    && arena.strikers[idx].armed_cards.is_empty()
                    && arena.strikers[idx].windup_card.is_none())
            {
                (Vec2::ZERO, None)
            } else {
                ai::compute_striker_ai(arena, idx)
            };
            let derived = arena.strikers[idx].derived();
            let pt_for_striker = arena
                .point_tactic(arena.strikers[idx].team)
                .map(|t| t.card_id);
            let mut desired_vel = if pt_for_striker == Some(crate::cards::CardId::TacticalPress) {
                raw_desired_vel * 1.14
            } else {
                raw_desired_vel
            };
            if arena.strikers[idx].windup_card.is_some()
                || arena.strikers[idx].pending_landing_shot.is_some()
            {
                desired_vel *= 0.04;
            }
            let s = &mut arena.strikers[idx];
            let accel = if s.role == RoleSlot::Goalie {
                derived.steering_accel * 0.36
            } else {
                derived.steering_accel
            };
            let kb_len = s.knockback_vel.length();
            let stunned = s.hitstun_timer > 0.0;
            if stunned {
                // Suppress forward AI steering during active hit-stun
                s.vel = s.vel.lerp(Vec2::ZERO, (14.0 * dt).min(1.0));
                if kb_len > 95.0 {
                    s.facing = -s.knockback_vel.normalize_or(Vec2::X);
                }
            } else {
                s.vel = s.vel.lerp(desired_vel, (accel * dt).min(1.0));
                if s.windup_card.is_none() && desired_vel.length_squared() > 25.0 {
                    s.facing = desired_vel.normalize();
                }
            }
            s.pos += (s.vel + s.knockback_vel) * dt;
            let base_drag = if s.has_status(StatusKind::Staggered) {
                phys.kb_drag_staggered
            } else {
                phys.kb_drag_normal
            };
            let kb_drag = if kb_len > 310.0 {
                base_drag * 0.90
            } else {
                base_drag * 1.12
            };
            s.knockback_vel *= (-kb_drag * dt).exp();
            if s.knockback_vel.length() < 8.0 {
                s.knockback_vel = Vec2::ZERO;
            }

            if kb_len <= 110.0 && !stunned {
                if let Some(dir) = strike_dir {
                    let mut cd_mult = if s.role == RoleSlot::Goalie {
                        phys.goalie_strike_cooldown_mult
                    } else {
                        1.0
                    };
                    if s.role == RoleSlot::Goalie
                        && pt_for_striker == Some(crate::cards::CardId::DefensiveFormation)
                    {
                        cd_mult *= 0.75;
                    }
                    s.strike_cooldown = derived.strike_cooldown * cd_mult;
                    strike_core(
                        arena,
                        idx,
                        dir,
                        derived.core_hit_speed,
                        12.0,
                        step_num,
                        events,
                    );
                }
            }
        }
    }

    // 3. Striker collisions with creations, other strikers, Clutch Evades, Wall Slams & Arena Edge KOs
    for idx in 0..arena.strikers.len() {
        if arena.strikers[idx].is_ko() {
            continue;
        }
        let rad = arena.strikers[idx].derived().radius;

        if arena.strikers[idx].airborne_height() <= 24.0 {
            let s_team = arena.strikers[idx].team;
            let max_stag = arena.strikers[idx].derived().max_stagger;
            let chef_mult = if arena
                .strikers
                .iter()
                .any(|st| st.team == s_team && st.has_awakening(AwakeningId::FiveStarChef))
            {
                1.4
            } else {
                1.0
            };
            for c_idx in 0..arena.creations.len() {
                if arena.creations[c_idx].remaining <= 0.0 {
                    continue;
                }
                let c_pos = arena.creations[c_idx].pos;
                let c_rad = arena.creations[c_idx].radius;
                let diff = arena.strikers[idx].pos - c_pos;
                let min_d = rad + c_rad;
                let d = diff.length();
                if arena.creations[c_idx].is_tofu_block
                    && arena.creations[c_idx].edible_heal > 0.0
                    && arena.creations[c_idx].age >= 0.15
                    && arena.creations[c_idx].owner_team == s_team
                    && d <= min_d + 4.0
                    && arena.strikers[idx].can_eat_food()
                    && arena.strikers[idx].stagger < max_stag - 0.5
                {
                    let heal = arena.creations[c_idx].edible_heal * chef_mult;
                    arena.creations[c_idx].remaining = 0.0;
                    let s = &mut arena.strikers[idx];
                    s.eat_one_food();
                    s.stagger = (s.stagger + heal).min(max_stag);
                    let s_name = s.name.clone();
                    events.push(SimEvent {
                        step: step_num,
                        message: format!("{} ate Tofu Block! +{:.0} HP", s_name, heal),
                        world_pos: Some(c_pos),
                        tag: EventTag::PowerOrb,
                    });
                    continue;
                }
                if d < min_d && d > 1e-4 {
                    arena.strikers[idx].pos += (diff / d) * (min_d - d);
                }
            }
        }
        arena.creations.retain(|c| c.remaining > 0.0);

        let pos = arena.strikers[idx].pos;
        let kb_speed = arena.strikers[idx].knockback_vel.length();
        let hit_x_edge = pos.x.abs() >= ARENA_HALF_W - rad - 6.0;
        let hit_y_edge = pos.y.abs() >= ARENA_HALF_H - rad - 6.0;
        let ko_thresh = if arena.strikers[idx].has_status(StatusKind::Staggered) {
            phys.staggered_ko_threshold
        } else {
            phys.ko_speed_threshold
        };
        if (hit_x_edge || hit_y_edge)
            && kb_speed >= ko_thresh
            && !arena.strikers[idx].has_status(StatusKind::Evading)
        {
            let victim_name = arena.strikers[idx].name.clone();
            let victim_id = arena.strikers[idx].id;
            let last_attacker = arena.strikers[idx].last_hit_by;
            let ko_assist = arena.strikers[idx].prev_hit_by;
            let victim = &mut arena.strikers[idx];
            victim.ko_timer = phys.ko_respawn_time;
            victim.vel = Vec2::ZERO;
            victim.knockback_vel = Vec2::ZERO;
            victim.guard = 0.0;
            victim.combo_hits = 0;
            victim.combo_timer = 0.0;
            victim.slayer_stacks = 0;
            victim.active_dash = None;
            victim.active_leap = None;
            victim.windup_card = None;
            victim.windup_timer = 0.0;
            victim.windup_duration = 0.0;
            victim.pending_burst_shots.clear();
            victim.pending_melee_swings.clear();
            victim.fed_timers.clear();
            victim.blazing_trail_remaining = 0.0;
            victim.armed_cards.clear();
            victim.statuses.clear();
            victim.last_hit_by = None;
            victim.last_hit_age = 0.0;
            victim.prev_hit_by = None;
            victim.pos.x = pos.x.clamp(-ARENA_HALF_W + rad, ARENA_HALF_W - rad);
            victim.pos.y = pos.y.clamp(-ARENA_HALF_H + rad, ARENA_HALF_H - rad);

            let mut msg = format!("KO! {} knocked out of the arena!", victim_name);
            let mut ko_info: Option<KoCelebrationInfo> = None;
            if let Some((atk_team, atk_slot)) = last_attacker {
                if let Some(atk_idx) = arena.striker_index(atk_team, atk_slot) {
                    let attacker_id = arena.strikers[atk_idx].id;
                    let attacker_name = arena.strikers[atk_idx].name.clone();
                    let atk = &mut arena.strikers[atk_idx];
                    atk.contribution.knockouts += 1;
                    atk.xp_in_match += 22;
                    let is_slayer =
                        atk.id == StrikerId::X || atk.has_awakening(AwakeningId::Headhunter);
                    if is_slayer {
                        atk.slayer_stacks += 1;
                        if atk.has_awakening(AwakeningId::Headhunter) {
                            let max_stag = atk.derived().max_stagger;
                            atk.stagger = (atk.stagger + max_stag * 0.35).min(max_stag);
                        }
                        msg = format!(
                            "KO! {} knocked out {}! (SLAYER x{})",
                            atk.name, victim_name, atk.slayer_stacks
                        );
                    } else {
                        msg = format!("KO! {} knocked out {}!", atk.name, victim_name);
                    }

                    let mut assister_id = None;
                    let mut assister_name = None;
                    if let Some((ast_team, ast_slot, age)) = ko_assist {
                        if ast_team == atk_team && ast_slot != atk_slot && age <= 6.5 {
                            if let Some(ast_idx) = arena.striker_index(ast_team, ast_slot) {
                                let ast = &mut arena.strikers[ast_idx];
                                ast.contribution.assists += 1;
                                ast.xp_in_match += 12;
                                assister_id = Some(ast.id);
                                assister_name = Some(ast.name.clone());
                            }
                        }
                    }

                    ko_info = Some(KoCelebrationInfo {
                        attacker_team: atk_team,
                        attacker_id,
                        attacker_slot: atk_slot,
                        attacker_name,
                        victim_id,
                        victim_name: victim_name.clone(),
                        assister_id,
                        assister_name,
                        ko_pos: pos,
                    });
                }
            }
            arena.last_ko_info = ko_info;
            apply_arena_hitstop(
                arena,
                phys.hitstop_ko_secs,
                true,
                phys.hitstop_cooldown_secs,
                phys.hitstop_heavy_secs,
            );
            events.push(SimEvent {
                step: step_num,
                message: msg,
                world_pos: Some(pos),
                tag: EventTag::Knockout,
            });
            continue;
        } else if (hit_x_edge || hit_y_edge)
            && kb_speed >= 70.0
            && !arena.strikers[idx].has_status(StatusKind::Evading)
        {
            // Sub-lethal wall impact bounces victim inward and deals Wall Slam Stagger damage
            let was_stag = arena.strikers[idx].has_status(StatusKind::Staggered);
            let s = &mut arena.strikers[idx];
            if hit_x_edge {
                s.knockback_vel.x = -s.knockback_vel.x * 0.42;
                s.pos.x = pos
                    .x
                    .clamp(-ARENA_HALF_W + rad + 4.0, ARENA_HALF_W - rad - 4.0);
            }
            if hit_y_edge {
                s.knockback_vel.y = -s.knockback_vel.y * 0.42;
                s.pos.y = pos
                    .y
                    .clamp(-ARENA_HALF_H + rad + 4.0, ARENA_HALF_H - rad - 4.0);
            }
            s.stagger = (s.stagger - 85.0).max(0.0);
            s.time_since_damaged = 0.0;
            let name = s.name.clone();
            events.push(SimEvent {
                step: step_num,
                message: format!("WALL SLAM! {}", name),
                world_pos: Some(pos),
                tag: EventTag::Info,
            });
            if s.stagger <= 0.0 && !was_stag {
                s.add_status(StatusKind::Staggered, STAGGERED_DURATION, 1.0);
                let s_pos = s.pos;
                events.push(SimEvent {
                    step: step_num,
                    message: format!("{} is STAGGERED!", name),
                    world_pos: Some(s_pos),
                    tag: EventTag::Info,
                });
                if s.interrupt_armed_moves() {
                    events.push(SimEvent {
                        step: step_num,
                        message: format!("INTERRUPTED! {}", name),
                        world_pos: Some(s_pos),
                        tag: EventTag::HeavyHit,
                    });
                }
            }
        }

        arena.strikers[idx].pos.x = arena.strikers[idx]
            .pos
            .x
            .clamp(-ARENA_HALF_W + rad, ARENA_HALF_W - rad);
        arena.strikers[idx].pos.y = arena.strikers[idx]
            .pos
            .y
            .clamp(-ARENA_HALF_H + rad, ARENA_HALF_H - rad);
    }

    for i in 0..arena.strikers.len() {
        if arena.strikers[i].is_ko() {
            continue;
        }
        let i_phase = arena.strikers[i]
            .active_dash
            .as_ref()
            .is_some_and(|d| d.phase_through);
        for j in (i + 1)..arena.strikers.len() {
            if arena.strikers[j].is_ko() {
                continue;
            }
            let j_phase = arena.strikers[j]
                .active_dash
                .as_ref()
                .is_some_and(|d| d.phase_through);
            if (i_phase || j_phase) && arena.strikers[i].team != arena.strikers[j].team {
                continue;
            }
            let r1 = arena.strikers[i].derived().radius;
            let r2 = arena.strikers[j].derived().radius;
            let diff = arena.strikers[j].pos - arena.strikers[i].pos;
            let d = diff.length();
            let min_d = r1 + r2;
            if d < min_d && d > 1e-4 {
                let push = (diff / d) * ((min_d - d) * 0.5);
                arena.strikers[i].pos -= push;
                arena.strikers[j].pos += push;
            }
        }
    }

    // 3b. Persistent Fire Ring zones (Fire Prison): apply Burn when enemy crosses/moves through the ring boundary
    let mut ring_burns: Vec<(usize, f32, Vec2)> = Vec::new();
    for ring in &mut arena.fire_rings {
        for idx in 0..arena.strikers.len() {
            let s = &arena.strikers[idx];
            if s.team == ring.owner_team
                || s.is_ko()
                || s.is_untargetable()
                || s.airborne_height() > 36.0
            {
                continue;
            }
            if ring
                .hit_cooldowns
                .iter()
                .any(|(t, r, _)| *t == s.team && *r == s.role)
            {
                continue;
            }
            let rad = s.derived().radius;
            let prev_d = s.prev_pos.distance(ring.center);
            let cur_d = s.pos.distance(ring.center);
            let crossed = (prev_d - ring.radius) * (cur_d - ring.radius) <= 0.0;
            let moving_in_band = (cur_d - ring.radius).abs() <= ring.thickness + rad * 0.65
                && s.pos.distance_squared(s.prev_pos) > 0.04;
            if crossed || moving_in_band {
                ring.hit_cooldowns.push((s.team, s.role, 0.40));
                ring_burns.push((idx, ring.burn_on_cross, s.pos));
            }
        }
    }
    for (idx, burn_amt, bpos) in ring_burns {
        if !arena.strikers[idx].has_status(StatusKind::Evading) {
            arena.strikers[idx].add_burn(burn_amt, 5.0);
            let v_name = arena.strikers[idx].name.clone();
            events.push(SimEvent {
                step: step_num,
                message: format!("{} seared by Fire Ring!", v_name),
                world_pos: Some(bpos),
                tag: EventTag::Info,
            });
        }
    }

    // 3c. Kai Blazing Pace sprint trail spawning & walker Burn collision
    for idx in 0..arena.strikers.len() {
        if arena.strikers[idx].is_ko() || arena.strikers[idx].blazing_trail_remaining <= 0.0 {
            continue;
        }
        let s_pos = arena.strikers[idx].pos;
        if s_pos.distance(arena.strikers[idx].last_trail_pos) >= 28.0 {
            arena.strikers[idx].last_trail_pos = s_pos;
            let owner_team = arena.strikers[idx].team;
            let owner_slot = arena.strikers[idx].role;
            let radius = arena.strikers[idx].blazing_trail_radius.max(24.0);
            let life = arena.strikers[idx].blazing_trail_seg_life.max(1.0);
            let burn_stacks = arena.strikers[idx].blazing_trail_burn.max(1.0);
            let pid = arena.alloc_id();
            arena.fire_trails.push(FireTrailPatch {
                id: pid,
                owner_team,
                owner_slot,
                pos: s_pos,
                radius,
                remaining: life,
                max_duration: life,
                burn_stacks,
            });
        }
    }

    let mut trail_burns: Vec<(usize, f32, Vec2)> = Vec::new();
    for idx in 0..arena.strikers.len() {
        let s = &arena.strikers[idx];
        if s.is_ko()
            || s.is_untargetable()
            || s.airborne_height() > 28.0
            || s.has_status(StatusKind::Evading)
            || s.fire_trail_burn_cd > 0.0
        {
            continue;
        }
        let rad = s.derived().radius;
        let moving = s.pos.distance_squared(s.prev_pos) > 1e-4;
        if let Some(patch) = arena.fire_trails.iter().find(|p| {
            p.owner_team != s.team
                && p.remaining > 0.0
                && s.pos.distance(p.pos) <= p.radius + rad * 0.65
                && (moving || p.remaining >= p.max_duration - dt * 1.5)
        }) {
            trail_burns.push((idx, patch.burn_stacks, s.pos));
        }
    }
    for (idx, burn_amt, bpos) in trail_burns {
        arena.strikers[idx].add_burn(burn_amt, 5.0);
        arena.strikers[idx].fire_trail_burn_cd = 0.55;
        let v_name = arena.strikers[idx].name.clone();
        events.push(SimEvent {
            step: step_num,
            message: format!("{} burned by Blazing Trail!", v_name),
            world_pos: Some(bpos),
            tag: EventTag::Info,
        });
    }

    // 3d. Kai Ignition Zone delayed fuse & ground eruption
    let mut zones = std::mem::take(&mut arena.ignition_zones);
    for zone in &mut zones {
        if !zone.ignited {
            zone.fuse_remaining -= dt;
            if zone.fuse_remaining <= 0.0 {
                zone.ignited = true;
                let owner_idx_opt = arena.striker_index(zone.owner_team, zone.owner_slot);
                let attacker_id = owner_idx_opt
                    .map(|oi| arena.strikers[oi].id)
                    .unwrap_or(StrikerId::Kai);
                let pow_mult = owner_idx_opt
                    .map(|oi| arena.strikers[oi].derived().power_mult)
                    .unwrap_or(1.0);
                events.push(SimEvent {
                    step: step_num,
                    message: "IGNITION ZONE ERUPTS!".to_string(),
                    world_pos: Some(zone.center),
                    tag: EventTag::IgnitionErupted {
                        radius_px: zone.radius.round().clamp(1.0, 2000.0) as u16,
                        attacker_id,
                    },
                });
                arena.beams.push(BeamFlash {
                    from: zone.center,
                    to: zone.center,
                    width: zone.radius * 2.0,
                    team: zone.owner_team,
                    style: BeamStyle::ShockRing,
                    card_id: Some(CardId::KaiIgnitionZone),
                    remaining: 0.28,
                    max_duration: 0.28,
                });
                for ei in 0..arena.strikers.len() {
                    if arena.strikers[ei].team == zone.owner_team
                        || arena.strikers[ei].is_ko()
                        || arena.strikers[ei].is_untargetable()
                        || arena.strikers[ei].airborne_height() > 36.0
                    {
                        continue;
                    }
                    let e_rad = arena.strikers[ei].derived().radius;
                    let e_pos = arena.strikers[ei].pos;
                    if e_pos.distance(zone.center) <= zone.radius + e_rad * 0.65 {
                        let e_slot = arena.strikers[ei].role;
                        zone.hit_enemies.push(e_slot);
                        let radial = (e_pos - zone.center).normalize_or(zone.cast_dir);
                        let kb_dir = (zone.cast_dir * 0.55 + radial * 0.45).normalize_or(zone.cast_dir);
                        if apply_hit_to_striker(
                            arena,
                            ei,
                            Some((zone.owner_team, zone.owner_slot)),
                            zone.damage,
                            zone.knockback,
                            kb_dir,
                            false,
                            step_num,
                            events,
                        ) {
                            arena.strikers[ei].add_burn(zone.burn_stacks, 5.0);
                        }
                    }
                }
                if arena.core.pos.distance(zone.center) <= zone.radius + arena.core.radius {
                    if let Some(oi) = owner_idx_opt {
                        let radial = (arena.core.pos - zone.center).normalize_or(zone.cast_dir);
                        let c_dir = (zone.cast_dir * 0.65 + radial * 0.35).normalize_or(zone.cast_dir);
                        strike_core_along_attack(
                            arena,
                            oi,
                            c_dir,
                            zone.core_speed * pow_mult,
                            10.0,
                            step_num,
                            events,
                        );
                    }
                }
            }
        } else {
            zone.linger_remaining -= dt;
            for ei in 0..arena.strikers.len() {
                if arena.strikers[ei].team == zone.owner_team
                    || arena.strikers[ei].is_ko()
                    || arena.strikers[ei].is_untargetable()
                    || arena.strikers[ei].airborne_height() > 36.0
                {
                    continue;
                }
                let e_slot = arena.strikers[ei].role;
                if zone.hit_enemies.contains(&e_slot) {
                    continue;
                }
                let e_rad = arena.strikers[ei].derived().radius;
                if arena.strikers[ei].pos.distance(zone.center) <= zone.radius + e_rad * 0.55 {
                    zone.hit_enemies.push(e_slot);
                    if !arena.strikers[ei].has_status(StatusKind::Evading) {
                        arena.strikers[ei].add_burn(zone.burn_stacks.min(1.5), 5.0);
                    }
                }
            }
        }
    }
    zones.retain(|z| !z.ignited || z.linger_remaining > 0.0);
    arena.ignition_zones = zones;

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
                            s.add_status(StatusKind::SpicyHeat, 5.0, 1.0);
                            events.push(SimEvent {
                                step: step_num,
                                message: format!("SPICY SOONDUBU! {} deals +1 Burn", s.name),
                                world_pos: Some(dish.pos),
                                tag: EventTag::PowerOrb,
                            });
                        }
                        crate::cards::SoondubuKind::Soupy => {
                            s.add_status(StatusKind::SoupyBroth, 5.0, 0.5);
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
        if proj.seeks_marked && proj.vel.length_squared() > 1.0 {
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
                if proj.ally_shield_on_pass > 0.0
                    && !proj.buffed_allies.contains(&slot)
                    && swept_dist <= proj.radius + rad
                {
                    proj.buffed_allies.push(slot);
                    arena.strikers[idx].add_guard(proj.ally_shield_on_pass);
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
                    if proj.apply_mark_duration > 0.0 {
                        arena.strikers[idx].add_status(
                            StatusKind::Marked,
                            proj.apply_mark_duration,
                            1.0,
                        );
                    }
                    if proj.stun_duration > 0.0 {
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

        if proj.remaining > 0.0
            && !proj.hit_core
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
                let proj_dir = proj
                    .vel
                    .normalize_or(Vec2::new(proj.owner_team.forward_x(), 0.0));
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
                                    ally.stamina = (ally.stamina + 18.0).min(max_s);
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
