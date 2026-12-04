#[allow(unused_imports)]
use super::*;

pub(super) fn clip_segment_end_to_arena(start: Vec2, end: Vec2) -> Vec2 {
    let d = end - start;
    let mut t_max = 1.0_f32;
    if d.x.abs() > 1e-4 {
        let bx = if d.x > 0.0 { ARENA_HALF_W } else { -ARENA_HALF_W };
        let tx = (bx - start.x) / d.x;
        if tx >= 0.0 {
            t_max = t_max.min(tx);
        }
    }
    if d.y.abs() > 1e-4 {
        let by = if d.y > 0.0 { ARENA_HALF_H } else { -ARENA_HALF_H };
        let ty = (by - start.y) / d.y;
        if ty >= 0.0 {
            t_max = t_max.min(ty);
        }
    }
    start + d * t_max.clamp(0.0, 1.0)
}

pub(super) fn draw_oriented_box_gizmo(
    gizmos: &mut Gizmos,
    vp: &PitchViewport,
    origin: Vec2,
    dir: Vec2,
    length: f32,
    half_width: f32,
    color: Color,
) {
    let d = dir.normalize_or_zero();
    let d = if d.length_squared() < 1e-4 { Vec2::X } else { d };
    let perp = Vec2::new(-d.y, d.x);
    let a = vp.to_world(origin + perp * half_width);
    let b = vp.to_world(origin + d * length + perp * half_width);
    let c = vp.to_world(origin + d * length - perp * half_width);
    let e = vp.to_world(origin - perp * half_width);
    gizmos.linestrip_2d([a, b, c, e, a], color);
}

pub(super) fn draw_lab_blueprint_and_hitboxes(
    vp: &PitchViewport,
    editor: &crate::editor::EditorState,
    arena: &os_core::ArenaState,
    elapsed: f32,
    gizmos: &mut Gizmos,
) {
    let s = vp.scale;
    // Grid rulers every 100u
    let grid_col = Color::srgba(0.28, 0.42, 0.58, 0.30);
    let axis_col = Color::srgba(0.40, 0.58, 0.78, 0.50);
    for gx in (-7..=7).map(|k| k as f32 * 100.0) {
        if gx.abs() > ARENA_HALF_W {
            continue;
        }
        let col = if gx == 0.0 { axis_col } else { grid_col };
        gizmos.line_2d(
            vp.to_world(Vec2::new(gx, -ARENA_HALF_H)),
            vp.to_world(Vec2::new(gx, ARENA_HALF_H)),
            col,
        );
    }
    for gy in (-4..=4).map(|k| k as f32 * 100.0) {
        if gy.abs() > ARENA_HALF_H {
            continue;
        }
        let col = if gy == 0.0 { axis_col } else { grid_col };
        gizmos.line_2d(
            vp.to_world(Vec2::new(-ARENA_HALF_W, gy)),
            vp.to_world(Vec2::new(ARENA_HALF_W, gy)),
            col,
        );
    }

    // Crisp outer pitch & goal boundaries
    let tl = vp.to_world(Vec2::new(-ARENA_HALF_W, ARENA_HALF_H));
    let tr = vp.to_world(Vec2::new(ARENA_HALF_W, ARENA_HALF_H));
    let br = vp.to_world(Vec2::new(ARENA_HALF_W, -ARENA_HALF_H));
    let bl = vp.to_world(Vec2::new(-ARENA_HALF_W, -ARENA_HALF_H));
    gizmos.linestrip_2d([tl, tr, br, bl, tl], Color::srgba(0.60, 0.78, 0.96, 0.85));
    for side in [TeamSide::Player, TeamSide::Opponent] {
        let gx = if side == TeamSide::Player {
            -ARENA_HALF_W
        } else {
            ARENA_HALF_W
        };
        gizmos.line_2d(
            vp.to_world(Vec2::new(gx, -GOAL_HALF_H)),
            vp.to_world(Vec2::new(gx, GOAL_HALF_H)),
            ACCENT_GOLD.with_alpha(0.35),
        );
        let open_half_h = arena.goal_gate_open_half_height(side);
        let leaf_h = (GOAL_HALF_H - open_half_h).max(0.0);
        if leaf_h > 1.0 {
            let side_col = if side == TeamSide::Player {
                ACCENT_CLUB
            } else {
                ACCENT_RIVAL
            };
            for sign_y in [-1.0_f32, 1.0] {
                gizmos.line_2d(
                    vp.to_world(Vec2::new(gx, sign_y * open_half_h)),
                    vp.to_world(Vec2::new(gx, sign_y * GOAL_HALF_H)),
                    side_col,
                );
            }
        }
    }

    let caster = arena.striker(TeamSide::Player, RoleSlot::Striker);
    let dummy = arena.striker(TeamSide::Opponent, RoleSlot::Striker);
    let caster_wp = vp.to_world(caster.pos);
    let caster_rad = caster.derived().radius;

    // Hurtbox circles for Caster, Dummy, Core
    gizmos.circle_2d(
        Isometry2d::from_translation(caster_wp),
        caster_rad * s,
        ACCENT_CLUB,
    );
    if !dummy.is_ko() {
        gizmos.circle_2d(
            Isometry2d::from_translation(vp.to_world(dummy.pos)),
            dummy.derived().radius * s,
            ACCENT_RIVAL,
        );
    }
    gizmos.circle_2d(
        Isometry2d::from_translation(vp.to_world(arena.core.pos)),
        CORE_RADIUS * s,
        ACCENT_GOLD,
    );

    // Concentric range rings (100u .. 500u)
    if editor.show_range_rings {
        for r_u in [100.0_f32, 200.0, 300.0, 400.0, 500.0] {
            let alpha = if (r_u as i32) % 200 == 0 { 0.42 } else { 0.22 };
            gizmos.circle_2d(
                Isometry2d::from_translation(caster_wp),
                r_u * s,
                Color::srgba(0.45, 0.82, 1.0, alpha),
            );
        }
    }

    // Aim reticle + ray
    let aim_wp = vp.to_world(editor.lab_aim_pos);
    let raw_aim = editor.lab_aim_pos - caster.pos;
    let aim_dir = if raw_aim.length_squared() < 1e-4 {
        Vec2::X
    } else {
        raw_aim.normalize()
    };
    gizmos.line_2d(caster_wp, aim_wp, Color::srgba(0.95, 0.90, 0.40, 0.45));
    draw_diamond_reticle(gizmos, aim_wp, 8.5, ACCENT_GOLD);

    // Selected Move Live Hitbox Geometries
    if editor.show_hitboxes {
        if let Some(card) = read_db(|db| db.cards.iter().find(|c| c.id == editor.selected_card).cloned()) {
            let mob_mult = (caster.derived().move_speed / 230.0).clamp(0.75, 1.45);
            let prof = vfx::ability_vfx_profile(card.id);
            let hitbox_col = prof.primary.with_alpha(0.92);
            let sub_col = ACCENT_GOLD.with_alpha(0.78);

            for eff in &card.effects {
                match eff {
                    CardEffect::MeleeStrike {
                        range,
                        half_width,
                        is_radial,
                        strike_mod,
                        ..
                    } => {
                        if *is_radial {
                            gizmos.circle_2d(
                                Isometry2d::from_translation(caster_wp),
                                *range * s,
                                hitbox_col,
                            );
                        } else if strike_mod.front_arc_180 {
                            let base_ang = aim_dir.y.atan2(aim_dir.x);
                            let arc_segs = 20_usize;
                            let mut arc_pts = Vec::with_capacity(arc_segs + 2);
                            for i in 0..=arc_segs {
                                let t = -std::f32::consts::FRAC_PI_2
                                    + (i as f32 / arc_segs as f32) * std::f32::consts::PI;
                                let a = base_ang + t;
                                arc_pts.push(vp.to_world(
                                    caster.pos + Vec2::new(a.cos(), a.sin()) * (*range),
                                ));
                            }
                            arc_pts.push(arc_pts[0]);
                            gizmos.linestrip_2d(arc_pts, hitbox_col);
                        } else {
                            draw_oriented_box_gizmo(
                                gizmos,
                                vp,
                                caster.pos,
                                aim_dir,
                                *range,
                                *half_width,
                                hitbox_col,
                            );
                            gizmos.circle_2d(
                                Isometry2d::from_translation(vp.to_world(caster.pos + aim_dir * (*range))),
                                *half_width * s,
                                sub_col,
                            );
                        }
                    }
                    CardEffect::DashHit { distance, .. } => {
                        let d_dist = *distance * mob_mult;
                        let body_hw = caster_rad + 14.0;
                        draw_oriented_box_gizmo(
                            gizmos,
                            vp,
                            caster.pos,
                            aim_dir,
                            d_dist,
                            body_hw,
                            hitbox_col,
                        );
                        gizmos.circle_2d(
                            Isometry2d::from_translation(vp.to_world(caster.pos + aim_dir * d_dist)),
                            body_hw * s,
                            sub_col,
                        );
                    }
                    CardEffect::LeapSlam { radius, .. } => {
                        let max_jump = 340.0 * mob_mult;
                        let delta = editor.lab_aim_pos - caster.pos;
                        let land = if delta.length() > max_jump {
                            caster.pos + aim_dir * max_jump
                        } else {
                            editor.lab_aim_pos
                        };
                        gizmos.line_2d(caster_wp, vp.to_world(land), sub_col);
                        gizmos.circle_2d(
                            Isometry2d::from_translation(caster_wp),
                            max_jump * s,
                            Color::srgba(1.0, 0.72, 0.25, 0.35),
                        );
                        gizmos.circle_2d(
                            Isometry2d::from_translation(vp.to_world(land)),
                            *radius * s,
                            hitbox_col,
                        );
                    }
                    CardEffect::InstantBeam {
                        range, half_width, ..
                    } => {
                        draw_oriented_box_gizmo(
                            gizmos,
                            vp,
                            caster.pos,
                            aim_dir,
                            *range,
                            *half_width,
                            hitbox_col,
                        );
                    }
                    CardEffect::SpawnProjectile {
                        count,
                        spread_rad,
                        speed,
                        radius,
                        lifetime,
                        ..
                    } => {
                        let n = (*count).max(1);
                        let travel = *speed * *lifetime;
                        for k in 0..n {
                            let frac = if n == 1 {
                                0.0
                            } else {
                                k as f32 / (n - 1) as f32 - 0.5
                            };
                            let ang = aim_dir.y.atan2(aim_dir.x) + frac * *spread_rad;
                            let pdir = Vec2::new(ang.cos(), ang.sin());
                            draw_oriented_box_gizmo(
                                gizmos,
                                vp,
                                caster.pos + pdir * 16.0,
                                pdir,
                                travel,
                                *radius,
                                hitbox_col,
                            );
                            gizmos.circle_2d(
                                Isometry2d::from_translation(
                                    vp.to_world(caster.pos + pdir * (travel + 16.0)),
                                ),
                                *radius * s,
                                sub_col,
                            );
                        }
                    }
                    CardEffect::ThrowSoondubu {
                        range,
                        bowl_radius,
                        ..
                    } => {
                        let pt = caster.pos + aim_dir * raw_aim.length().min(*range);
                        gizmos.circle_2d(
                            Isometry2d::from_translation(vp.to_world(pt)),
                            *bowl_radius * s,
                            hitbox_col,
                        );
                    }
                    CardEffect::SpawnTofuWall {
                        range,
                        block_count,
                        block_radius,
                        spacing,
                        ..
                    } => {
                        let dist = raw_aim.length().clamp(85.0, *range);
                        let center = caster.pos + aim_dir * dist;
                        let perp = Vec2::new(-aim_dir.y, aim_dir.x);
                        let cnt = (*block_count).max(1);
                        for i in 0..cnt {
                            let off = (i as f32 - (cnt - 1) as f32 * 0.5) * *spacing;
                            let bpos = center + perp * off;
                            gizmos.circle_2d(
                                Isometry2d::from_translation(vp.to_world(bpos)),
                                *block_radius * s,
                                hitbox_col,
                            );
                        }
                    }
                    CardEffect::TofuSmashDouble {
                        range, half_width, ..
                    } => {
                        draw_oriented_box_gizmo(
                            gizmos,
                            vp,
                            caster.pos,
                            aim_dir,
                            *range,
                            *half_width,
                            hitbox_col,
                        );
                    }
                    CardEffect::Blueprint(bp) => {
                        if let Some(ref proj) = bp.projectile {
                            let travel = proj.speed * proj.lifetime;
                            let eff_rad = proj.radius
                                + proj.scale_radius_per_swarm * (caster.swarm_stacks as f32);
                            let n = proj.count.max(1);
                            for k in 0..n {
                                let frac = if n == 1 {
                                    0.0
                                } else {
                                    k as f32 / (n - 1) as f32 - 0.5
                                };
                                let ang = aim_dir.y.atan2(aim_dir.x) + frac * proj.spread_rad;
                                let pdir = Vec2::new(ang.cos(), ang.sin());
                                draw_oriented_box_gizmo(
                                    gizmos,
                                    vp,
                                    caster.pos + pdir * 16.0,
                                    pdir,
                                    travel,
                                    eff_rad,
                                    hitbox_col,
                                );
                            }
                        }
                        if bp.swarm_release_aoe_radius > 0.0 {
                            gizmos.circle_2d(
                                Isometry2d::from_translation(caster_wp),
                                bp.swarm_release_aoe_radius * s,
                                hitbox_col,
                            );
                        }
                        if bp.stop_core_on_cast {
                            gizmos.circle_2d(
                                Isometry2d::from_translation(vp.to_world(arena.core.pos)),
                                88.0 * s,
                                hitbox_col,
                            );
                        }
                        if let Some(ref melee) = bp.melee {
                            if melee.is_radial {
                                gizmos.circle_2d(
                                    Isometry2d::from_translation(vp.to_world(caster.pos)),
                                    melee.range * s,
                                    hitbox_col,
                                );
                                if melee.edge_sweetspot_dmg_mult > 1.0 {
                                    gizmos.circle_2d(
                                        Isometry2d::from_translation(vp.to_world(caster.pos)),
                                        melee.range * 0.56 * s,
                                        hitbox_col,
                                    );
                                }
                            } else if melee.alternating_lateral_offset > 0.0 {
                                let perp = Vec2::new(-aim_dir.y, aim_dir.x);
                                for sign in [1.0_f32, -1.0_f32] {
                                    draw_oriented_box_gizmo(
                                        gizmos,
                                        vp,
                                        caster.pos + perp * (melee.alternating_lateral_offset * sign),
                                        aim_dir,
                                        melee.range,
                                        melee.half_width,
                                        hitbox_col,
                                    );
                                }
                            } else {
                                draw_oriented_box_gizmo(
                                    gizmos,
                                    vp,
                                    caster.pos,
                                    aim_dir,
                                    melee.range,
                                    melee.half_width,
                                    hitbox_col,
                                );
                            }
                        }
                        if let Some(ref dash) = bp.dash {
                            draw_oriented_box_gizmo(
                                gizmos,
                                vp,
                                caster.pos,
                                aim_dir,
                                dash.distance,
                                32.0,
                                hitbox_col,
                            );
                        }
                        if let Some(ref leap) = bp.leap {
                            let pt = caster.pos + aim_dir * raw_aim.length().min(leap.range);
                            gizmos.circle_2d(
                                Isometry2d::from_translation(vp.to_world(pt)),
                                leap.radius.max(32.0) * s,
                                hitbox_col,
                            );
                        }
                        if let Some(ref spawn) = bp.spawn {
                            if spawn.bracket_fortress {
                                for bpos in os_core::blueprint::tofu_fortress_bracket_positions(
                                    caster.pos,
                                    aim_dir,
                                ) {
                                    gizmos.circle_2d(
                                        Isometry2d::from_translation(vp.to_world(bpos)),
                                        spawn.radius.max(20.0) * s,
                                        hitbox_col,
                                    );
                                }
                            } else {
                                let pt = caster.pos + aim_dir * raw_aim.length().min(spawn.range);
                                gizmos.circle_2d(
                                    Isometry2d::from_translation(vp.to_world(pt)),
                                    spawn.radius.max(20.0) * s,
                                    hitbox_col,
                                );
                            }
                        }
                    }
                    CardEffect::SpawnButterflies { count, .. } => {
                        let n = (*count).max(1);
                        let travel = 1320.0 * 0.70;
                        for k in 0..n {
                            let frac = if n == 1 {
                                0.0
                            } else {
                                k as f32 / (n - 1) as f32 - 0.5
                            };
                            let ang = aim_dir.y.atan2(aim_dir.x) + frac * 0.65;
                            let pdir = Vec2::new(ang.cos(), ang.sin());
                            draw_oriented_box_gizmo(
                                gizmos,
                                vp,
                                caster.pos + pdir * 16.0,
                                pdir,
                                travel,
                                14.0,
                                hitbox_col,
                            );
                        }
                    }
                    CardEffect::SpawnFireRing { radius, .. } => {
                        gizmos.circle_2d(
                            Isometry2d::from_translation(caster_wp),
                            *radius * s,
                            hitbox_col,
                        );
                    }
                    CardEffect::SpawnIgnitionZone {
                        max_cast_range,
                        radius,
                        ..
                    } => {
                        let delta = editor.lab_aim_pos - caster.pos;
                        let zone_pt = if delta.length() > *max_cast_range {
                            caster.pos + aim_dir * *max_cast_range
                        } else {
                            editor.lab_aim_pos
                        };
                        gizmos.line_2d(caster_wp, vp.to_world(zone_pt), sub_col);
                        gizmos.circle_2d(
                            Isometry2d::from_translation(vp.to_world(zone_pt)),
                            *radius * s,
                            hitbox_col,
                        );
                    }
                    CardEffect::StartBlazingTrail { trail_radius, .. } => {
                        gizmos.circle_2d(
                            Isometry2d::from_translation(caster_wp),
                            *trail_radius * s,
                            hitbox_col,
                        );
                    }
                    CardEffect::SpawnFireWall {
                        forward_offset,
                        half_length,
                        thickness,
                        ..
                    } => {
                        let center = caster.pos + aim_dir * *forward_offset;
                        let tangent = Vec2::new(-aim_dir.y, aim_dir.x);
                        draw_oriented_box_gizmo(
                            gizmos,
                            vp,
                            center - tangent * *half_length,
                            tangent,
                            *half_length * 2.0,
                            *thickness * 0.5,
                            hitbox_col,
                        );
                    }
                    CardEffect::AerialSalvo {
                        bolt_speed,
                        bolt_radius,
                        bolt_lifetime,
                        ..
                    } => {
                        let travel = (*bolt_speed * *bolt_lifetime).min(1850.0);
                        let perp = Vec2::new(-aim_dir.y, aim_dir.x);
                        let lat_off = os_core::aerial_salvo_lateral_offset(caster_rad, *bolt_radius);
                        for lat in [lat_off, -lat_off] {
                            draw_oriented_box_gizmo(
                                gizmos,
                                vp,
                                caster.pos + aim_dir * 30.0 + perp * lat,
                                aim_dir,
                                travel,
                                *bolt_radius,
                                hitbox_col,
                            );
                        }
                    }
                    CardEffect::ShoutAllyPressure { radius, .. } => {
                        gizmos.circle_2d(
                            Isometry2d::from_translation(caster_wp),
                            *radius * s,
                            sub_col,
                        );
                    }
                    CardEffect::ActivateKingsPlan { .. } => {
                        gizmos.circle_2d(
                            Isometry2d::from_translation(caster_wp),
                            110.0 * s,
                            hitbox_col,
                        );
                    }
                    CardEffect::WarpChargedShot {
                        warp_range,
                        beam_range,
                        beam_half_width,
                        ..
                    } => {
                        let w_dist = (editor.lab_aim_pos - caster.pos).length().min(*warp_range * mob_mult);
                        let warp_pt = caster.pos + aim_dir * w_dist;
                        gizmos.line_2d(caster_wp, vp.to_world(warp_pt), sub_col);
                        draw_oriented_box_gizmo(
                            gizmos,
                            vp,
                            warp_pt,
                            aim_dir,
                            *beam_range,
                            *beam_half_width,
                            hitbox_col,
                        );
                    }
                    CardEffect::SpawnReflectionPrism {
                        max_cast_range,
                        radius,
                        ..
                    } => {
                        let delta = editor.lab_aim_pos - caster.pos;
                        let pt = if delta.length() > *max_cast_range {
                            caster.pos + aim_dir * *max_cast_range
                        } else {
                            editor.lab_aim_pos
                        };
                        gizmos.circle_2d(Isometry2d::from_translation(vp.to_world(pt)), *radius * s, hitbox_col);
                    }
                    CardEffect::SpawnStealthMine {
                        max_cast_range,
                        trigger_radius,
                        blast_radius,
                        ..
                    } => {
                        let delta = editor.lab_aim_pos - caster.pos;
                        let pt = if delta.length() > *max_cast_range {
                            caster.pos + aim_dir * *max_cast_range
                        } else {
                            editor.lab_aim_pos
                        };
                        gizmos.circle_2d(Isometry2d::from_translation(vp.to_world(pt)), *trigger_radius * s, hitbox_col);
                        gizmos.circle_2d(Isometry2d::from_translation(vp.to_world(pt)), *blast_radius * s, sub_col);
                    }
                    CardEffect::IceDualWarp {
                        warp_range,
                        aoe_radius,
                        ..
                    } => {
                        let w_dist = (editor.lab_aim_pos - caster.pos).length().min(*warp_range * mob_mult);
                        let warp_pt = caster.pos + aim_dir * w_dist;
                        gizmos.circle_2d(Isometry2d::from_translation(caster_wp), *aoe_radius * s, hitbox_col);
                        gizmos.line_2d(caster_wp, vp.to_world(warp_pt), sub_col);
                        gizmos.circle_2d(Isometry2d::from_translation(vp.to_world(warp_pt)), *aoe_radius * s, hitbox_col);
                    }
                    CardEffect::FanOfIceVolley {
                        shards_per_wave,
                        spread_rad,
                        speed,
                        radius,
                        lifetime,
                        ..
                    } => {
                        let n = (*shards_per_wave).max(1);
                        let travel = (*speed * *lifetime).min(1850.0);
                        for k in 0..n {
                            let frac = if n == 1 { 0.0 } else { k as f32 / (n - 1) as f32 - 0.5 };
                            let ang = aim_dir.y.atan2(aim_dir.x) + frac * *spread_rad;
                            let pdir = Vec2::new(ang.cos(), ang.sin());
                            draw_oriented_box_gizmo(
                                gizmos,
                                vp,
                                caster.pos + pdir * 32.0,
                                pdir,
                                travel,
                                *radius,
                                hitbox_col,
                            );
                        }
                    }
                    CardEffect::FrostLanceStab {
                        range, half_width, ..
                    } => {
                        draw_oriented_box_gizmo(
                            gizmos,
                            vp,
                            caster.pos,
                            aim_dir,
                            *range,
                            *half_width,
                            hitbox_col,
                        );
                    }
                    CardEffect::MarkingShot {
                        speed,
                        radius,
                        lifetime,
                        ..
                    }
                    | CardEffect::MarkSeekingBolts {
                        speed,
                        radius,
                        lifetime,
                        ..
                    } => {
                        let travel = (*speed * *lifetime).min(1250.0);
                        draw_oriented_box_gizmo(
                            gizmos,
                            vp,
                            caster.pos + aim_dir * 32.0,
                            aim_dir,
                            travel,
                            *radius,
                            hitbox_col,
                        );
                        if matches!(eff, CardEffect::MarkSeekingBolts { .. }) {
                            for (_, mt_pos) in arena.marked_targets_for(caster.team, caster.pos) {
                                gizmos.line_2d(caster_wp, vp.to_world(mt_pos), sub_col);
                            }
                        }
                    }
                    CardEffect::TrueShotVolley {
                        speed,
                        radius,
                        lifetime,
                        ..
                    } => {
                        let travel = (*speed * *lifetime).min(1950.0);
                        let marked = arena.marked_targets_for(caster.team, caster.pos);
                        if marked.is_empty() {
                            draw_oriented_box_gizmo(
                                gizmos,
                                vp,
                                caster.pos + aim_dir * 34.0,
                                aim_dir,
                                travel,
                                *radius,
                                hitbox_col,
                            );
                        } else {
                            for (_, mt_pos) in marked {
                                let tdir = (mt_pos - caster.pos).normalize_or(aim_dir);
                                draw_oriented_box_gizmo(
                                    gizmos,
                                    vp,
                                    caster.pos + tdir * 34.0,
                                    tdir,
                                    travel,
                                    *radius,
                                    hitbox_col,
                                );
                            }
                        }
                    }
                    CardEffect::TempoFlurry {
                        flurry_range,
                        flurry_half_width,
                        kick_radius,
                        ..
                    } => {
                        draw_oriented_box_gizmo(
                            gizmos,
                            vp,
                            caster.pos,
                            aim_dir,
                            *flurry_range,
                            *flurry_half_width,
                            sub_col,
                        );
                        gizmos.circle_2d(
                            Isometry2d::from_translation(caster_wp),
                            *kick_radius * s,
                            hitbox_col,
                        );
                    }
                    CardEffect::JudoGrapple { range, .. } => {
                        draw_oriented_box_gizmo(
                            gizmos,
                            vp,
                            caster.pos,
                            aim_dir,
                            *range,
                            46.0,
                            hitbox_col,
                        );
                    }
                    _ => {}
                }
            }
        }

        // Live projectile & creation collider outlines during test-fire
        for p in &arena.projectiles {
            gizmos.circle_2d(
                Isometry2d::from_translation(vp.to_world(p.pos)),
                p.radius * s,
                ACCENT_EMERALD,
            );
        }
        for c in &arena.creations {
            let pulse = 1.0 + 0.05 * (elapsed * 8.0).sin();
            gizmos.circle_2d(
                Isometry2d::from_translation(vp.to_world(c.pos)),
                c.radius * s * pulse,
                ACCENT_VIOLET,
            );
        }

        if let Some(ghost) = editor.last_fired_ghost {
            let alpha = (ghost.ttl / ghost.max_ttl.max(0.01)).clamp(0.0, 1.0);
            draw_diamond_reticle(
                gizmos,
                vp.to_world(ghost.origin + ghost.aim_dir * 42.0),
                12.0 * (1.4 - alpha * 0.4),
                PAPER_BG.with_alpha(alpha),
            );
        }
    }
}

