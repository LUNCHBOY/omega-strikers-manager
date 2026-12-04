#[allow(unused_imports)]
use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_card_cast_vfx_layer(
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    st: &os_core::StrikerEntity,
    arena: &os_core::ArenaState,
    card: &os_core::CardDef,
    aim_pos: Vec2,
    cast_age: f32,
    opacity: f32,
    elapsed: f32,
    z_layer: f32,
) {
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

    for eff in &card.effects {
        match eff {
            CardEffect::DashHit { distance, .. } => {
                let d_dist = *distance * mob_mult;
                spawn_corridor_cast_vfx(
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
                    cast_age,
                    opacity,
                    elapsed,
                    false,
                    true,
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
                    spawn_corridor_cast_vfx(
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + pdir * 16.0,
                        pdir,
                        travel.min(340.0),
                        (*radius).max(14.0),
                        cast_age,
                        opacity,
                        elapsed,
                        true,
                        true,
                        z_layer,
                    );
                }
            }
            CardEffect::AerialSalvo {
                bolt_speed,
                bolt_radius,
                bolt_lifetime,
                ..
            } => {
                let travel = (*bolt_speed * *bolt_lifetime).min(380.0);
                let perp = Vec2::new(-aim_dir.y, aim_dir.x);
                let lat_off = os_core::aerial_salvo_lateral_offset(st_rad, *bolt_radius);
                for lat in [lat_off, -lat_off] {
                    spawn_corridor_cast_vfx(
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
                        (*bolt_radius).max(14.0),
                        cast_age,
                        opacity,
                        elapsed,
                        true,
                        true,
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
                spawn_aoe_cast_vfx(
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    pt,
                    *bowl_radius,
                    None,
                    cast_age,
                    opacity,
                    elapsed,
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
                    spawn_aoe_cast_vfx(
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        bpos,
                        *block_radius,
                        None,
                        cast_age,
                        opacity,
                        elapsed,
                        z_layer,
                    );
                }
            }
            CardEffect::TofuSmashDouble {
                range, half_width, ..
            } => {
                spawn_corridor_cast_vfx(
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
                    cast_age,
                    opacity,
                    elapsed,
                    false,
                    false,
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
                        spawn_aoe_cast_vfx(
                            vp,
                            assets,
                            vfx_mats,
                            style,
                            pri,
                            sec,
                            st.team,
                            st.pos,
                            eff_range,
                            None,
                            cast_age,
                            opacity,
                            elapsed,
                            z_layer,
                        );
                    } else if melee.alternating_lateral_offset > 0.0 {
                        let perp = Vec2::new(-aim_dir.y, aim_dir.x);
                        for sign in [1.0_f32, -1.0_f32] {
                            let origin = st.pos + perp * (melee.alternating_lateral_offset * sign);
                            spawn_corridor_cast_vfx(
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
                                cast_age,
                                opacity * 0.85,
                                elapsed,
                                false,
                                false,
                                z_layer,
                            );
                        }
                    } else {
                        spawn_corridor_cast_vfx(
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
                            cast_age,
                            opacity,
                            elapsed,
                            false,
                            false,
                            z_layer,
                        );
                    }
                }
                if let Some(ref proj) = bp.projectile {
                    let travel = proj.speed * proj.lifetime;
                    let eff_rad = proj.radius + proj.scale_radius_per_swarm * (st.swarm_stacks as f32);
                    spawn_corridor_cast_vfx(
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
                        cast_age,
                        opacity,
                        elapsed,
                        false,
                        false,
                        z_layer,
                    );
                }
                if bp.swarm_release_aoe_radius > 0.0 && cast_age < 0.55 {
                    let s = vp.scale;
                    let c_wp = vp.to_world(st.pos);
                    let diam_px = (bp.swarm_release_aoe_radius * 2.0 * s).max(12.0);
                    let fade = (1.0 - (cast_age / 0.55)).clamp(0.0, 1.0);
                    queue_telegraph_quad(
                        assets,
                        vfx_mats,
                        23 + vfx::TelegraphStyle::CommandAura.id(),
                        1.0 + cast_age,
                        diam_px,
                        diam_px,
                        pri,
                        sec,
                        st.team,
                        opacity * 0.22 * fade,
                        elapsed,
                        Transform::from_xyz(c_wp.x, c_wp.y, 1.60)
                            .with_scale(Vec3::new(diam_px, diam_px, 1.0)),
                    );
                }
                if bp.stop_core_on_cast {
                    spawn_aoe_cast_vfx(
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        arena.core.pos,
                        96.0,
                        None,
                        cast_age,
                        opacity,
                        elapsed,
                        z_layer,
                    );
                }
                if bp.swarm_flight_base_secs > 0.0 {
                    spawn_aoe_cast_vfx(
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos,
                        60.0,
                        None,
                        cast_age,
                        opacity,
                        elapsed,
                        z_layer,
                    );
                }
                if let Some(ref dash) = bp.dash {
                    let eff_dist = dash.distance * (1.0 + dash.blood_rage_range_mult * missing_hp);
                    spawn_corridor_cast_vfx(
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
                        cast_age,
                        opacity,
                        elapsed,
                        false,
                        false,
                        z_layer,
                    );
                }
                if let Some(ref leap) = bp.leap {
                    let center = st.pos + aim_dir * raw_delta.length().min(leap.range);
                    spawn_aoe_cast_vfx(
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        center,
                        leap.radius.max(36.0),
                        None,
                        cast_age,
                        opacity,
                        elapsed,
                        z_layer,
                    );
                }
                if let Some(ref spawn) = bp.spawn {
                    if spawn.bracket_fortress {
                        for bpos in os_core::blueprint::tofu_fortress_bracket_positions(st.pos, aim_dir) {
                            spawn_aoe_cast_vfx(
                                vp,
                                assets,
                                vfx_mats,
                                style,
                                pri,
                                sec,
                                st.team,
                                bpos,
                                spawn.radius.max(24.0),
                                None,
                                cast_age,
                                opacity * 0.85,
                                elapsed,
                                z_layer,
                            );
                        }
                    } else {
                        let center = st.pos + aim_dir * raw_delta.length().min(spawn.range);
                        spawn_aoe_cast_vfx(
                            vp,
                            assets,
                            vfx_mats,
                            style,
                            pri,
                            sec,
                            st.team,
                            center,
                            spawn.radius.max(24.0),
                            None,
                            cast_age,
                            opacity,
                            elapsed,
                            z_layer,
                        );
                    }
                }
            }
            CardEffect::SpawnButterflies { count, .. } => {
                let n = (*count).max(1);
                for k in 0..n {
                    let frac = if n == 1 {
                        0.0
                    } else {
                        k as f32 / (n - 1) as f32 - 0.5
                    };
                    let ang = aim_dir.y.atan2(aim_dir.x) + frac * 0.65;
                    let pdir = Vec2::new(ang.cos(), ang.sin());
                    spawn_corridor_cast_vfx(
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + pdir * 16.0,
                        pdir,
                        310.0,
                        16.0,
                        cast_age,
                        opacity,
                        elapsed,
                        true,
                        true,
                        z_layer,
                    );
                }
            }
            CardEffect::StartBlazingTrail { trail_radius, .. } => {
                spawn_aoe_cast_vfx(
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    *trail_radius,
                    None,
                    cast_age,
                    opacity,
                    elapsed,
                    z_layer,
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
                let travel = (*speed * *lifetime).min(380.0);
                for k in 0..n {
                    let frac = if n == 1 {
                        0.0
                    } else {
                        k as f32 / (n - 1) as f32 - 0.5
                    };
                    let ang = aim_dir.y.atan2(aim_dir.x) + frac * *spread_rad;
                    let pdir = Vec2::new(ang.cos(), ang.sin());
                    spawn_corridor_cast_vfx(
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
                        (*radius).max(13.0),
                        cast_age,
                        opacity * 0.85,
                        elapsed,
                        true,
                        true,
                        z_layer,
                    );
                }
            }
            CardEffect::FrostLanceStab {
                range, half_width, ..
            } => {
                spawn_corridor_cast_vfx(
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
                    (*half_width).max(14.0),
                    cast_age,
                    opacity,
                    elapsed,
                    false,
                    true,
                    z_layer,
                );
            }
            CardEffect::MarkingShot {
                speed,
                radius,
                lifetime,
                ..
            } => {
                let travel = (*speed * *lifetime).min(420.0);
                spawn_corridor_cast_vfx(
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
                    (*radius).max(14.0),
                    cast_age,
                    opacity,
                    elapsed,
                    true,
                    true,
                    z_layer,
                );
            }
            CardEffect::MarkSeekingBolts {
                speed,
                radius,
                lifetime,
                ..
            } => {
                let travel = (*speed * *lifetime).min(360.0);
                spawn_corridor_cast_vfx(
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
                    (*radius).max(13.0),
                    cast_age,
                    opacity,
                    elapsed,
                    true,
                    true,
                    z_layer,
                );
            }
            CardEffect::TrueShotVolley {
                speed,
                radius,
                lifetime,
                ..
            } => {
                let travel = (*speed * *lifetime).min(760.0);
                let marked = arena.marked_targets_for(st.team, st.pos);
                if marked.is_empty() {
                    spawn_corridor_cast_vfx(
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
                        (*radius).max(16.0),
                        cast_age,
                        opacity,
                        elapsed,
                        true,
                        true,
                        z_layer,
                    );
                } else {
                    for (_, mt_pos) in marked {
                        let mdir = (mt_pos - st.pos).normalize_or(aim_dir);
                        spawn_corridor_cast_vfx(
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
                            (*radius).max(16.0),
                            cast_age,
                            opacity * 0.90,
                            elapsed,
                            true,
                            true,
                            z_layer,
                        );
                    }
                }
            }
            CardEffect::ApplySelfStatus { .. } | CardEffect::ApplyAllyStatus { .. } => {
                let status_op = if style == vfx::TelegraphStyle::CommandAura {
                    opacity * 0.28
                } else {
                    opacity * 0.85
                };
                spawn_aoe_cast_vfx(
                    vp,
                    assets,
                    vfx_mats,
                    style,
                    pri,
                    sec,
                    st.team,
                    st.pos,
                    st_rad * 2.1,
                    None,
                    cast_age,
                    status_op,
                    elapsed,
                    z_layer,
                );
            }
            _ => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_windup_turf_telegraphs(
    commands: &mut Commands,
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    pixel_assets: &PixelArtAssets,
    match_res: &MatchResource,
    arena: &os_core::ArenaState,
    elapsed: f32,
    in_lab: bool,
    gizmos: &mut Gizmos,
) {
    read_db(|db| {
        for (si, st) in arena.strikers.iter().enumerate() {
            if st.is_ko() {
                if si < 6 {
                    assets.prev_windup[si] = None;
                }
                continue;
            }
            if !in_lab {
                if let Some(leap) = &st.active_leap {
                    if leap.slam_on_land && leap.radius > 1.0 {
                        let (style, pri, sec) =
                            vfx::telegraph_visual_for_card(leap.card_id, Some(st.id));
                        let prog = (leap.elapsed / leap.duration.max(0.05)).clamp(0.05, 1.0);
                        spawn_aoe_sweep(
                            commands,
                            vp,
                            assets,
                            vfx_mats,
                            style,
                            pri,
                            sec,
                            st.team,
                            leap.end_pos,
                            leap.radius,
                            prog,
                            0.90,
                            pri,
                            elapsed,
                            false,
                            gizmos,
                            1.64,
                        );
                    }
                }
                if let Some(dash) = &st.active_dash {
                    let traversed = (dash.total_distance - dash.remaining_distance).max(0.0);
                    let (style, pri, sec) =
                        vfx::telegraph_visual_for_card(dash.card_id, Some(st.id));
                    let dash_prog =
                        (traversed / dash.total_distance.max(1.0)).clamp(0.05, 1.0);
                    let wake_len = traversed.min(170.0) + st.derived().radius + 18.0;
                    spawn_corridor_cast_vfx(
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos - dash.dir * traversed.min(170.0),
                        dash.dir,
                        wake_len,
                        st.derived().radius + 14.0,
                        (dash_prog * 0.65).clamp(0.05, 0.85),
                        0.92,
                        elapsed,
                        false,
                        true,
                        3.60,
                    );
                    if dash.remaining_distance > 4.0 {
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
                            dash.dir,
                            dash.remaining_distance,
                            st.derived().radius + 14.0,
                            dash_prog,
                            0.85,
                            pri,
                            elapsed,
                            false,
                            gizmos,
                            1.64,
                        );
                    }
                }
                for sh in &st.pending_burst_shots {
                    let mut dir = sh.base_dir.normalize_or(st.facing.normalize_or(Vec2::X));
                    if sh.card_id != CardId::KaiFireBarrage {
                        let target_pt = match sh.target {
                            MoveTarget::Core => Some(arena.core.pos),
                            MoveTarget::Striker { team, slot } => {
                                let tgt = arena.striker(team, slot);
                                (!tgt.is_ko()).then_some(tgt.pos)
                            }
                            MoveTarget::None => None,
                        };
                        if let Some(tp) = target_pt {
                            let desired = (tp - st.pos).normalize_or(dir);
                            let base_ang = dir.y.atan2(dir.x);
                            let des_ang = desired.y.atan2(desired.x);
                            let mut diff = des_ang - base_ang;
                            while diff > std::f32::consts::PI {
                                diff -= std::f32::consts::TAU;
                            }
                            while diff < -std::f32::consts::PI {
                                diff += std::f32::consts::TAU;
                            }
                            let clamped = base_ang + diff.clamp(-0.28, 0.28) + sh.angle_offset;
                            dir = Vec2::new(clamped.cos(), clamped.sin());
                        } else if sh.angle_offset.abs() > 1e-4 {
                            let ang = dir.y.atan2(dir.x) + sh.angle_offset;
                            dir = Vec2::new(ang.cos(), ang.sin());
                        }
                    } else if sh.angle_offset.abs() > 1e-4 {
                        let ang = dir.y.atan2(dir.x) + sh.angle_offset;
                        dir = Vec2::new(ang.cos(), ang.sin());
                    }
                    let perp = Vec2::new(-dir.y, dir.x);
                    let (style, pri, sec) =
                        vfx::telegraph_visual_for_card(sh.card_id, Some(st.id));
                    let total_wait = 0.28_f32;
                    let prog = (1.0 - (sh.delay / total_wait)).clamp(0.10, 0.98);
                    spawn_corridor_sweep(
                        commands,
                        vp,
                        assets,
                        vfx_mats,
                        style,
                        pri,
                        sec,
                        st.team,
                        st.pos + dir * 30.0 + perp * sh.lateral_offset,
                        dir,
                        (sh.speed * sh.lifetime).min(1850.0),
                        sh.radius,
                        prog,
                        0.82,
                        pri,
                        elapsed,
                        false,
                        gizmos,
                        1.65,
                    );
                }
            }

            if let Some((w_card, w_target)) = st.windup_card {
                let Some(card) = db.cards.iter().find(|c| c.id == w_card) else {
                    continue;
                };
                let dur = st.windup_duration.max(0.05);
                let prog = (1.0 - (st.windup_timer / dur)).clamp(0.02, 1.0);
                let aim_pos = if st.windup_aim_pos.length_squared() > 1.0 {
                    st.windup_aim_pos
                } else {
                    st.pos + st.facing.normalize_or(Vec2::X) * 180.0
                };
                if si < 6 {
                    assets.prev_windup[si] = Some((w_card, w_target, st.pos, aim_pos));
                }
                draw_card_effects_telegraphs(
                    commands, vp, assets, vfx_mats, pixel_assets, st, card, aim_pos, w_target, arena,
                    prog, 0.94, elapsed, in_lab, gizmos, 1.66,
                );
            } else if si < 6 {
                if let Some((prev_cid, prev_tgt, prev_pos, prev_aim)) = assets.prev_windup[si].take() {
                    let interrupted = st.has_status(StatusKind::Staggered)
                        || st.has_status(StatusKind::Frozen)
                        || st.has_status(StatusKind::Grappled)
                        || st.has_status(StatusKind::Breakdown);
                    if !interrupted {
                        assets.cast_flash[si] = Some((prev_cid, prev_tgt, prev_pos, prev_aim, 0.32));
                    }
                }
                if !in_lab {
                    if let Some((f_cid, f_tgt, f_pos, f_aim, rem)) = assets.cast_flash[si] {
                        if let Some(f_card) = db.cards.iter().find(|c| c.id == f_cid) {
                            let emits_beam = f_card.effects.iter().any(|e| {
                                matches!(
                                    e,
                                    CardEffect::MeleeStrike { .. }
                                        | CardEffect::InstantBeam { .. }
                                        | CardEffect::TempoFlurry { .. }
                                        | CardEffect::JudoGrapple { .. }
                                        | CardEffect::ShoutAllyPressure { .. }
                                        | CardEffect::ActivateKingsPlan { .. }
                                        | CardEffect::SpawnFireRing { .. }
                                )
                            });
                            if !emits_beam {
                                let cast_age = (1.0 - (rem / 0.32).clamp(0.0, 1.0)).clamp(0.0, 1.0);
                                let impact_prog = 1.01 + cast_age * 0.98;
                                let mut flash_st = st.clone();
                                flash_st.pos = f_pos;
                                draw_card_effects_telegraphs(
                                    commands,
                                    vp,
                                    assets,
                                    vfx_mats,
                                    pixel_assets,
                                    &flash_st,
                                    f_card,
                                    f_aim,
                                    f_tgt,
                                    arena,
                                    impact_prog,
                                    0.86,
                                    elapsed,
                                    false,
                                    gizmos,
                                    1.62,
                                );
                                draw_card_cast_vfx_layer(
                                    vp,
                                    assets,
                                    vfx_mats,
                                    &flash_st,
                                    arena,
                                    f_card,
                                    f_aim,
                                    cast_age,
                                    0.94,
                                    elapsed,
                                    3.62,
                                );
                            }
                        }
                    } else if st.active_dash.is_none()
                        && st.active_leap.is_none()
                        && st.armed_elapsed < 1.1
                    {
                        if let Some(armed) = st.armed_cards.first() {
                            if let Some(acard) = db.cards.iter().find(|c| c.id == armed.card_id) {
                                let skip_wide_preview = acard.effects.iter().any(|e| {
                                    matches!(
                                        e,
                                        CardEffect::ShoutAllyPressure { .. }
                                            | CardEffect::ActivateKingsPlan { .. }
                                    ) || matches!(
                                        e,
                                        CardEffect::Blueprint(bp) if bp.swarm_release_aoe_radius > 0.0
                                    )
                                });
                                let tgt_pos = match armed.target {
                                    MoveTarget::Core => arena.core.pos,
                                    MoveTarget::Striker { team, slot } => arena.striker(team, slot).pos,
                                    MoveTarget::None => st.pos + st.facing.normalize_or(Vec2::X) * 200.0,
                                };
                                if !skip_wide_preview && st.pos.distance(tgt_pos) <= 460.0 {
                                    draw_card_effects_telegraphs(
                                        commands,
                                        vp,
                                        assets,
                                        vfx_mats,
                                        pixel_assets,
                                        st,
                                        acard,
                                        tgt_pos,
                                        armed.target,
                                        arena,
                                        -1.0,
                                        0.42,
                                        elapsed,
                                        false,
                                        gizmos,
                                        1.56,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }

        // Coach Huddle planning previews for queued / hovered Striker plays
        if !in_lab && matches!(match_res.match_state.phase, MatchPhase::CoachHuddle) {
            let preview_aim = |st: &os_core::StrikerEntity, tgt: MoveTarget| -> Vec2 {
                match tgt {
                    MoveTarget::Core => arena.core.pos,
                    MoveTarget::Striker { team, slot } => arena.striker(team, slot).pos,
                    MoveTarget::None => {
                        let fwd = st.team.forward_x();
                        if arena.core.pos.distance(st.pos) < 520.0 {
                            arena.core.pos
                        } else {
                            st.pos + Vec2::new(fwd * 220.0, 0.0)
                        }
                    }
                }
            };
            if let Some(ref qc) = match_res.match_state.player_coach.queued_card {
                if let CardOwner::Striker(slot) = qc.owner {
                    let st = arena.striker(TeamSide::Player, slot);
                    if !st.is_ko() {
                        let qdef = db
                            .cards
                            .iter()
                            .find(|c| c.id == qc.card_id)
                            .cloned()
                            .unwrap_or_else(|| card_def(qc.card_id, CardOwner::Striker(slot)));
                        draw_card_effects_telegraphs(
                            commands,
                            vp,
                            assets,
                            vfx_mats,
                            pixel_assets,
                            st,
                            &qdef,
                            preview_aim(st, qc.target),
                            qc.target,
                            arena,
                            -1.0,
                            0.36,
                            elapsed,
                            false,
                            gizmos,
                            1.60,
                        );
                    }
                }
            }
            if let Some(uid) = match_res.pending_card_uid {
                if let Some(inst) = match_res
                    .match_state
                    .player_coach
                    .deck
                    .hand
                    .iter()
                    .find(|c| c.uid == uid)
                {
                    let def = inst.def();
                    if let CardOwner::Striker(slot) = def.owner {
                        let st = arena.striker(TeamSide::Player, slot);
                        if !st.is_ko() {
                            let default_tgt = if def.target_rule.is_valid_target(
                                TeamSide::Player,
                                def.owner,
                                MoveTarget::Core,
                                arena,
                            ) {
                                MoveTarget::Core
                            } else {
                                MoveTarget::None
                            };
                            draw_card_effects_telegraphs(
                                commands,
                                vp,
                                assets,
                                vfx_mats,
                                pixel_assets,
                                st,
                                &def,
                                preview_aim(st, default_tgt),
                                default_tgt,
                                arena,
                                -1.0,
                                0.54,
                                elapsed,
                                false,
                                gizmos,
                                1.61,
                            );
                        }
                    }
                }
            }
        }
    });
}

