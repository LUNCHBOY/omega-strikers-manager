#[allow(unused_imports)]
use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_card_effects_telegraphs(
    commands: &mut Commands,
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    _pixel_assets: &PixelArtAssets,
    st: &os_core::StrikerEntity,
    card: &os_core::CardDef,
    aim_pos: Vec2,
    target: MoveTarget,
    arena: &os_core::ArenaState,
    prog: f32,
    opacity: f32,
    elapsed: f32,
    in_lab: bool,
    gizmos: &mut Gizmos,
    z_layer: f32,
) {
    let s = vp.scale;
    let raw_delta = aim_pos - st.pos;
    let aim_dir = raw_delta.normalize_or(st.facing.normalize_or(Vec2::X));
    let mob_mult = (st.derived().move_speed / 230.0).clamp(0.75, 1.45);
    let st_rad = st.derived().radius;
    let (style, mut pri, mut sec) = vfx::telegraph_visual_for_card(card.id, Some(st.id));
    if card.take_aim
        && (st.windup_take_aim_charge >= 99.5 || st.status_stacks(StatusKind::TakeAim) >= 99.5)
    {
        sec = ACCENT_GOLD;
        pri = pri.mix(&ACCENT_GOLD, 0.25);
    }
    let flash_col = if prog > 0.80 { PAPER_BG } else { pri };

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
                    let rad_op = if style == vfx::TelegraphStyle::CommandAura {
                        opacity * 0.36
                    } else {
                        opacity
                    };
                    spawn_aoe_sweep(
                        commands, vp, assets, vfx_mats, style, pri, sec, st.team, st.pos, *range,
                        prog, rad_op, flash_col, elapsed, in_lab, gizmos, z_layer,
                    );
                } else if strike_mod.front_arc_180 {
                    spawn_front_arc_telegraph(
                        vp, assets, vfx_mats, pri, sec, st.team, st.pos, aim_dir, *range, prog,
                        opacity, elapsed, in_lab, gizmos, z_layer,
                    );
                } else {
                    spawn_corridor_sweep(
                        commands, vp, assets, vfx_mats, style, pri, sec, st.team, st.pos, aim_dir,
                        *range, *half_width, prog, opacity, flash_col, elapsed, in_lab, gizmos,
                        z_layer,
                    );
                }
            }
            CardEffect::DashHit { distance, .. } => {
                let d_dist = *distance * mob_mult;
                spawn_corridor_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    aim_dir,
                    d_dist,
                    st_rad + 14.0,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::LeapSlam { radius, .. } => {
                let max_jump = 340.0 * mob_mult;
                let land = if raw_delta.length() > max_jump {
                    st.pos + aim_dir * max_jump
                } else {
                    aim_pos
                };
                let p0 = vp.to_world(st.pos);
                let p1 = vp.to_world(land);
                if in_lab {
                    gizmos.line_2d(p0, p1, sec);
                } else if (land - st.pos).length() > 16.0 {
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        sec,
                        pri,
                        st.team,
                        st.pos,
                        (land - st.pos).normalize_or(aim_dir),
                        (land - st.pos).length(),
                        10.0,
                        prog,
                        opacity * 0.65,
                        flash_col,
                        elapsed,
                        false,
                        gizmos,
                        z_layer - 0.01,
                    );
                }
                spawn_aoe_sweep(
                    commands, vp, assets, vfx_mats, style, pri, sec, st.team, land, *radius, prog,
                    opacity, flash_col, elapsed, in_lab, gizmos, z_layer,
                );
            }
            CardEffect::InstantBeam {
                range, half_width, ..
            } => {
                spawn_corridor_sweep(
                    commands, vp, assets, vfx_mats, style, pri, sec, st.team, st.pos, aim_dir,
                    *range, *half_width, prog, opacity, flash_col, elapsed, in_lab, gizmos,
                    z_layer,
                );
            }
            CardEffect::SpawnProjectile {
                count,
                spread_rad,
                burst_interval,
                speed,
                radius,
                lifetime,
                ..
            } => {
                let n = if *burst_interval > 0.0 && *spread_rad <= 0.01 {
                    1
                } else {
                    (*count).max(1)
                };
                let travel = (*speed * *lifetime).min(1650.0);
                for k in 0..n {
                    let frac = if n == 1 {
                        0.0
                    } else {
                        k as f32 / (n - 1) as f32 - 0.5
                    };
                    let ang = aim_dir.y.atan2(aim_dir.x) + frac * *spread_rad;
                    let pdir = Vec2::new(ang.cos(), ang.sin());
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + pdir * 16.0,
                        pdir,
                        travel,
                        *radius,
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
            }
            CardEffect::ThrowSoondubu {
                range,
                bowl_radius,
                ..
            } => {
                let pt = st.pos + aim_dir * raw_delta.length().min(*range);
                spawn_aoe_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    pt,
                    *bowl_radius,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::SpawnTofuWall {
                range,
                block_count,
                block_radius,
                spacing,
                ..
            } => {
                let dist = raw_delta.length().clamp(85.0, *range);
                let center = st.pos + aim_dir * dist;
                let perp = Vec2::new(-aim_dir.y, aim_dir.x);
                let cnt = (*block_count).max(1);
                for i in 0..cnt {
                    let off = (i as f32 - (cnt - 1) as f32 * 0.5) * *spacing;
                    let bpos = center + perp * off;
                    spawn_aoe_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        bpos,
                        *block_radius,
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
            }
            CardEffect::TofuSmashDouble {
                range, half_width, ..
            } => {
                spawn_corridor_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    aim_dir,
                    *range,
                    *half_width,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::Blueprint(bp) => {
                let d_st = st.derived();
                let missing_hp =
                    (1.0 - (st.stagger / d_st.max_stagger.max(1.0)).clamp(0.0, 1.0)).max(0.0);
                let ko_stacks = (st.slayer_stacks.min(5)) as f32;
                if let Some(ref melee) = bp.melee {
                    let eff_range = melee.range + melee.headhunter_range_per_ko * ko_stacks;
                    if melee.is_radial {
                        spawn_aoe_sweep(
                            commands,
                            vp,
                            assets,
                            vfx_mats,
                            style,
                            pri,
                            sec,
                            st.team,
                            st.pos,
                            eff_range,
                            prog,
                            opacity,
                            flash_col,
                            elapsed,
                            in_lab,
                            gizmos,
                            z_layer,
                        );
                        if melee.edge_sweetspot_dmg_mult > 1.0 {
                            spawn_aoe_sweep(
                                commands,
                                vp,
                                assets,
                                vfx_mats,
                                style,
                                sec,
                                pri,
                                st.team,
                                st.pos,
                                eff_range * 0.56,
                                prog,
                                opacity * 0.55,
                                flash_col,
                                elapsed,
                                in_lab,
                                gizmos,
                                z_layer + 0.01,
                            );
                        }
                    } else if melee.alternating_lateral_offset > 0.0 {
                        let perp = Vec2::new(-aim_dir.y, aim_dir.x);
                        for sign in [1.0_f32, -1.0_f32] {
                            let origin = st.pos + perp * (melee.alternating_lateral_offset * sign);
                            spawn_corridor_sweep(
                                commands,
                                vp,
                                assets,
                                vfx_mats,
                                style,
                                pri,
                                sec,
                                st.team,
                                origin,
                                aim_dir,
                                eff_range,
                                melee.half_width,
                                prog,
                                opacity * 0.85,
                                flash_col,
                                elapsed,
                                in_lab,
                                gizmos,
                                z_layer,
                            );
                        }
                    } else {
                        spawn_corridor_sweep(
                            commands,
                            vp,
                            assets,
                            vfx_mats,
                            style,
                            pri,
                            sec,
                            st.team,
                            st.pos,
                            aim_dir,
                            eff_range,
                            melee.half_width,
                            prog,
                            opacity,
                            flash_col,
                            elapsed,
                            in_lab,
                            gizmos,
                            z_layer,
                        );
                        if melee.close_sweetspot_dist > 0.0 {
                            spawn_corridor_sweep(
                                commands,
                                vp,
                                assets,
                                vfx_mats,
                                style,
                                sec,
                                pri,
                                st.team,
                                st.pos,
                                aim_dir,
                                melee.close_sweetspot_dist.min(eff_range),
                                melee.half_width * 0.90,
                                prog,
                                (opacity * 1.15).min(0.82),
                                flash_col,
                                elapsed,
                                in_lab,
                                gizmos,
                                z_layer + 0.01,
                            );
                        }
                    }
                }
                if let Some(ref proj) = bp.projectile {
                    let travel = proj.speed * proj.lifetime;
                    let eff_rad = proj.radius + proj.scale_radius_per_swarm * (st.swarm_stacks as f32);
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos,
                        aim_dir,
                        travel,
                        eff_rad.max(20.0),
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
                if bp.swarm_release_aoe_radius > 0.0 && prog <= 1.005 {
                    spawn_aoe_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        vfx::TelegraphStyle::CommandAura,
                        pri,
                        sec,
                        st.team,
                        st.pos,
                        bp.swarm_release_aoe_radius,
                        prog,
                        opacity * 0.28,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
                if bp.stop_core_on_cast {
                    spawn_aoe_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        arena.core.pos,
                        88.0,
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
                if bp.swarm_flight_base_secs > 0.0 {
                    spawn_aoe_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos,
                        56.0,
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
                if let Some(ref dash) = bp.dash {
                    let eff_dist = dash.distance * (1.0 + dash.blood_rage_range_mult * missing_hp);
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos,
                        aim_dir,
                        eff_dist * d_st.mobility_range_mult,
                        32.0,
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
                if let Some(ref leap) = bp.leap {
                    let center = st.pos + aim_dir * raw_delta.length().min(leap.range);
                    spawn_aoe_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        center,
                        leap.radius.max(36.0),
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
                if let Some(ref spawn) = bp.spawn {
                    if spawn.bracket_fortress {
                        for bpos in os_core::blueprint::tofu_fortress_bracket_positions(st.pos, aim_dir) {
                            spawn_aoe_sweep(
                                commands,
                                vp,
                                assets,
                                vfx_mats,
                                style,
                                pri,
                                sec,
                                st.team,
                                bpos,
                                spawn.radius.max(24.0),
                                prog,
                                opacity * 0.85,
                                flash_col,
                                elapsed,
                                in_lab,
                                gizmos,
                                z_layer,
                            );
                        }
                    } else {
                        let center = st.pos + aim_dir * raw_delta.length().min(spawn.range);
                        spawn_aoe_sweep(
                            commands,
                            vp,
                            assets,
                            vfx_mats,
                            style,
                            pri,
                            sec,
                            st.team,
                            center,
                            spawn.radius.max(24.0),
                            prog,
                            opacity,
                            flash_col,
                            elapsed,
                            in_lab,
                            gizmos,
                            z_layer,
                        );
                    }
                }
            }
            CardEffect::SpawnButterflies { count, .. } => {
                let n = (*count).max(1);
                let travel = 560.0 * 1.45;
                for k in 0..n {
                    let frac = if n == 1 {
                        0.0
                    } else {
                        k as f32 / (n - 1) as f32 - 0.5
                    };
                    let ang = aim_dir.y.atan2(aim_dir.x) + frac * 0.65;
                    let pdir = Vec2::new(ang.cos(), ang.sin());
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + pdir * 16.0,
                        pdir,
                        travel,
                        14.0,
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
            }
            CardEffect::SpawnFireRing {
                radius, thickness, ..
            } => {
                spawn_aoe_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    *radius * 0.72,
                    prog,
                    opacity * 0.85,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
                spawn_ring_band_telegraph(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    st.pos,
                    *radius,
                    *thickness,
                    style,
                    pri,
                    sec,
                    st.team,
                    prog,
                    opacity,
                    elapsed,
                    z_layer + 0.01,
                );
            }
            CardEffect::StartBlazingTrail { trail_radius, .. } => {
                spawn_aoe_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    *trail_radius,
                    prog,
                    opacity * 0.85,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::SpawnIgnitionZone {
                max_cast_range,
                radius,
                ..
            } => {
                let zone_pt = if raw_delta.length() > *max_cast_range {
                    st.pos + aim_dir * *max_cast_range
                } else {
                    aim_pos
                };
                spawn_aoe_sweep(
                    commands, vp, assets, vfx_mats, style, pri, sec, st.team, zone_pt, *radius,
                    prog, opacity, flash_col, elapsed, in_lab, gizmos, z_layer,
                );
            }
            CardEffect::SpawnFireWall {
                forward_offset,
                half_length,
                thickness,
                ..
            } => {
                let center = st.pos + aim_dir * *forward_offset;
                let tangent = Vec2::new(-aim_dir.y, aim_dir.x);
                spawn_corridor_sweep_unclipped(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    center - tangent * *half_length,
                    tangent,
                    *half_length * 2.0,
                    *thickness * 0.5,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
                let norm_ang = aim_dir.y.atan2(aim_dir.x);
                for offset in [0.0_f32, std::f32::consts::FRAC_PI_6, -std::f32::consts::FRAC_PI_6] {
                    let ang = norm_ang + offset;
                    let s_dir = Vec2::new(ang.cos(), ang.sin());
                    spawn_corridor_sweep_unclipped(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        vfx::TelegraphStyle::Sniper,
                        sec,
                        pri,
                        st.team,
                        center + aim_dir * (*thickness * 0.45),
                        s_dir,
                        56.0,
                        5.5,
                        prog,
                        opacity * 0.75,
                        sec,
                        elapsed,
                        false,
                        gizmos,
                        z_layer + 0.01,
                    );
                }
            }
            CardEffect::AerialSalvo {
                bolt_speed,
                bolt_radius,
                bolt_lifetime,
                ..
            } => {
                let travel = (*bolt_speed * *bolt_lifetime).min(1850.0);
                let perp = Vec2::new(-aim_dir.y, aim_dir.x);
                let lat_off = os_core::aerial_salvo_lateral_offset(st_rad, *bolt_radius);
                for lat in [lat_off, -lat_off] {
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + aim_dir * 30.0 + perp * lat,
                        aim_dir,
                        travel,
                        *bolt_radius,
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
            }
            CardEffect::ShoutAllyPressure { radius, .. } => {
                let has_radial_strike = card
                    .effects
                    .iter()
                    .any(|e| matches!(e, CardEffect::MeleeStrike { is_radial: true, .. }));
                if prog <= 1.005 && !has_radial_strike {
                    spawn_aoe_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos,
                        *radius,
                        prog,
                        opacity * 0.26,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
            }
            CardEffect::ActivateKingsPlan { .. } => {
                if prog <= 1.005 {
                    spawn_aoe_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos,
                        110.0,
                        prog,
                        opacity * 0.28,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
            }
            CardEffect::WarpChargedShot {
                warp_range,
                beam_range,
                beam_half_width,
                ..
            } => {
                let w_dist = raw_delta.length().min(*warp_range * mob_mult);
                let warp_pt = st.pos + aim_dir * w_dist;
                spawn_corridor_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    warp_pt,
                    aim_dir,
                    *beam_range,
                    *beam_half_width,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::SpawnReflectionPrism {
                max_cast_range,
                radius,
                ..
            } => {
                let pt = if raw_delta.length() > *max_cast_range {
                    st.pos + aim_dir * *max_cast_range
                } else {
                    aim_pos
                };
                spawn_aoe_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    pt,
                    *radius,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::SpawnStealthMine {
                max_cast_range,
                trigger_radius,
                ..
            } => {
                let pt = if raw_delta.length() > *max_cast_range {
                    st.pos + aim_dir * *max_cast_range
                } else {
                    aim_pos
                };
                spawn_aoe_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    pt,
                    *trigger_radius,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::IceDualWarp {
                warp_range,
                aoe_radius,
                ..
            } => {
                let w_dist = raw_delta.length().min(*warp_range * mob_mult);
                let warp_pt = st.pos + aim_dir * w_dist;
                spawn_aoe_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    *aoe_radius,
                    prog,
                    opacity * 0.78,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
                spawn_aoe_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    warp_pt,
                    *aoe_radius,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer + 0.01,
                );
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
                    let frac = if n == 1 {
                        0.0
                    } else {
                        k as f32 / (n - 1) as f32 - 0.5
                    };
                    let ang = aim_dir.y.atan2(aim_dir.x) + frac * *spread_rad;
                    let pdir = Vec2::new(ang.cos(), ang.sin());
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + pdir * 32.0,
                        pdir,
                        travel,
                        *radius,
                        prog,
                        opacity * 0.85,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                }
            }
            CardEffect::FrostLanceStab {
                range, half_width, ..
            } => {
                spawn_corridor_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    aim_dir,
                    *range,
                    *half_width,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::MarkingShot {
                speed,
                radius,
                lifetime,
                ..
            } => {
                let travel = (*speed * *lifetime).min(780.0);
                spawn_corridor_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos + aim_dir * 32.0,
                    aim_dir,
                    travel,
                    *radius,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::MarkSeekingBolts {
                speed,
                radius,
                lifetime,
                ..
            } => {
                let travel = (*speed * *lifetime).min(680.0);
                let marked = arena.marked_targets_for(st.team, st.pos);
                if marked.is_empty() {
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + aim_dir * 30.0,
                        aim_dir,
                        travel,
                        *radius,
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                } else {
                    for (_, mt_pos) in marked {
                        let mdir = (mt_pos - st.pos).normalize_or(aim_dir);
                        let mdist = st.pos.distance(mt_pos).clamp(90.0, travel);
                        spawn_corridor_sweep(
                            commands,
                            vp,
                            assets,
                            vfx_mats,
                            style,
                            pri,
                            sec,
                            st.team,
                            st.pos + mdir * 30.0,
                            mdir,
                            mdist,
                            *radius,
                            prog,
                            opacity * 0.85,
                            flash_col,
                            elapsed,
                            in_lab,
                            gizmos,
                            z_layer,
                        );
                    }
                }
            }
            CardEffect::TrueShotVolley {
                speed,
                radius,
                lifetime,
                ..
            } => {
                let travel = (*speed * *lifetime).min(1850.0);
                let marked = arena.marked_targets_for(st.team, st.pos);
                if marked.is_empty() {
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + aim_dir * 34.0,
                        aim_dir,
                        travel,
                        *radius,
                        prog,
                        opacity,
                        flash_col,
                        elapsed,
                        in_lab,
                        gizmos,
                        z_layer,
                    );
                } else {
                    for (_, mt_pos) in marked {
                        let mdir = (mt_pos - st.pos).normalize_or(aim_dir);
                        spawn_corridor_sweep(
                            commands,
                            vp,
                            assets,
                            vfx_mats,
                            style,
                            pri,
                            sec,
                            st.team,
                            st.pos + mdir * 34.0,
                            mdir,
                            travel,
                            *radius,
                            prog,
                            opacity * 0.90,
                            flash_col,
                            elapsed,
                            in_lab,
                            gizmos,
                            z_layer,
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
                spawn_corridor_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    aim_dir,
                    *flurry_range,
                    *flurry_half_width,
                    prog,
                    opacity,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer + 0.01,
                );
                spawn_aoe_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    *kick_radius,
                    prog,
                    opacity * 0.85,
                    flash_col,
                    elapsed,
                    in_lab,
                    gizmos,
                    z_layer,
                );
            }
            CardEffect::JudoGrapple { range, .. } => {
                spawn_corridor_sweep(
                    commands, vp, assets, vfx_mats, style, pri, sec, st.team, st.pos, aim_dir,
                    *range, 46.0, prog, opacity, flash_col, elapsed, in_lab, gizmos, z_layer,
                );
            }
            _ => {}
        }
    }

    // Targeted Ally/Enemy tether & seal lock (Era buffs / X Call Out / etc.)
    if let MoveTarget::Striker { team, slot } = target {
        let tgt = arena.striker(team, slot);
        if !tgt.is_ko() {
            let s_wp = vp.to_world(st.pos);
            let t_wp = vp.to_world(tgt.pos);
            let lock_r = (tgt.derived().radius + 10.0) * s * (0.9 + 0.15 * prog.clamp(0.0, 1.0));
            if in_lab {
                gizmos.line_2d(s_wp, t_wp, pri);
                draw_diamond_reticle(gizmos, t_wp, lock_r, flash_col);
            } else {
                let d = tgt.pos - st.pos;
                let len = d.length().max(1.0);
                spawn_corridor_sweep(
                    commands,
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    d / len,
                    len,
                    6.0,
                    prog,
                    opacity * 0.55,
                    flash_col,
                    elapsed,
                    false,
                    gizmos,
                    z_layer - 0.01,
                );
                draw_diamond_reticle(gizmos, t_wp, lock_r, flash_col.with_alpha(0.65 * opacity));
            }
        }
    }
}

