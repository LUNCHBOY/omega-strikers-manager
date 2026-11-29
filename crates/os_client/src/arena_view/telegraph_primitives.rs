#[allow(unused_imports)]
use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn queue_telegraph_quad(
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    kind: u8,
    prog: f32,
    quad_w_px: f32,
    quad_h_px: f32,
    pri: Color,
    sec: Color,
    team: TeamSide,
    opacity: f32,
    elapsed: f32,
    transform: Transform,
) {
    let idx = assets.telegraph_cursor;
    if idx >= assets.telegraph_pool.len() {
        return;
    }
    assets.telegraph_cursor += 1;

    let mut pri_lin = pri.to_linear();
    pri_lin.alpha = opacity.clamp(0.0, 1.0);
    let sign = if team == TeamSide::Player { 1.0 } else { -1.0 };
    let mut sec_lin = sec.to_linear();
    sec_lin.alpha = sign * (1.0 + (elapsed % 600.0));
    let params = Vec4::new(prog, kind as f32, quad_w_px.max(4.0), quad_h_px);

    let handle = &assets.telegraph_pool[idx];
    if let Some(mat) = vfx_mats.get_mut(handle) {
        mat.params = params;
        mat.primary_color = pri_lin;
        mat.secondary_color = sec_lin;
    }
    assets.telegraph_transforms.push(transform);
}

pub(super) fn draw_styled_corridor_gizmos(
    gizmos: &mut Gizmos,
    vp: &PitchViewport,
    style: vfx::TelegraphStyle,
    pri: Color,
    sec: Color,
    origin: Vec2,
    dir: Vec2,
    length: f32,
    half_width: f32,
    prog: f32,
    opacity: f32,
    elapsed: f32,
    in_lab: bool,
) {
    let s = vp.scale;
    let perp = Vec2::new(-dir.y, dir.x);
    let impact_fade = if prog > 1.005 {
        (1.0 - (prog - 1.0).clamp(0.0, 1.0) * 0.72).max(0.20)
    } else {
        1.0
    };
    let alpha_main = if in_lab {
        (0.94 * opacity * impact_fade).clamp(0.18, 0.98)
    } else {
        (0.43 * opacity * impact_fade).clamp(0.06, 0.52)
    };
    let alpha_sec = if in_lab {
        (0.88 * opacity * impact_fade).clamp(0.14, 0.94)
    } else {
        (0.38 * opacity * impact_fade).clamp(0.05, 0.44)
    };
    let col_main = pri.with_alpha(alpha_main);
    let col_sec = sec.with_alpha(alpha_sec);

    draw_oriented_box_gizmo(gizmos, vp, origin, dir, length, half_width, col_main);

    if prog >= 0.0 && prog <= 1.0 {
        let fill_len = (length * prog.clamp(0.04, 1.0)).max(6.0);
        let edge_pt = origin + dir * fill_len;
        gizmos.line_2d(
            vp.to_world(edge_pt - perp * half_width),
            vp.to_world(edge_pt + perp * half_width),
            PAPER_BG.with_alpha(alpha_main),
        );
    }

    match style {
        vfx::TelegraphStyle::Flame => {
            // Serrated flame teeth along both corridor flanks + bright tip flare
            let teeth = ((length / 58.0).round() as usize).clamp(3, 8);
            let tooth_h = (half_width * 0.28).max(4.5);
            for i in 0..teeth {
                let d0 = length * ((i as f32 + 0.35) / teeth as f32);
                let d1 = (d0 + 18.0).min(length - 2.0);
                for sign in [-1.0_f32, 1.0] {
                    let p0 = origin + dir * d0 + perp * (half_width * sign);
                    let tip = origin + dir * ((d0 + d1) * 0.5) + perp * ((half_width - tooth_h) * sign);
                    let p1 = origin + dir * d1 + perp * (half_width * sign);
                    gizmos.linestrip_2d([vp.to_world(p0), vp.to_world(tip), vp.to_world(p1)], col_sec);
                }
            }
        }
        vfx::TelegraphStyle::Sniper => {
            // Dashed center railgun sightline + periodic perpendicular range ticks + tip crosshair
            let segs = ((length / 54.0).round() as usize).clamp(3, 10);
            for i in 0..segs {
                let a0 = length * (i as f32 / segs as f32);
                let a1 = length * ((i as f32 + 0.58) / segs as f32);
                gizmos.line_2d(vp.to_world(origin + dir * a0), vp.to_world(origin + dir * a1), col_sec);
                let tick_w = (half_width * 0.45).max(4.0);
                let t_pt = origin + dir * a0;
                gizmos.line_2d(
                    vp.to_world(t_pt - perp * tick_w),
                    vp.to_world(t_pt + perp * tick_w),
                    col_sec,
                );
            }
            let tip_wp = vp.to_world(origin + dir * length);
            draw_diamond_reticle(gizmos, tip_wp, (half_width * 0.65 * s).clamp(7.0, 16.0), col_sec);
        }
        vfx::TelegraphStyle::Frost => {
            // Double crystalline inset frame + faceted diamond chevrons inside corridor
            if half_width > 9.0 && length > 24.0 {
                draw_oriented_box_gizmo(
                    gizmos,
                    vp,
                    origin + dir * 4.0,
                    dir,
                    (length - 8.0).max(8.0),
                    (half_width - 4.0).max(4.0),
                    col_sec,
                );
            }
            let facets = ((length / 64.0).round() as usize).clamp(2, 7);
            for i in 0..facets {
                let cx = origin + dir * (length * ((i as f32 + 0.5) / facets as f32));
                let span = (half_width * 0.72).max(5.0);
                let step = 12.0_f32.min(length * 0.14);
                gizmos.linestrip_2d(
                    [
                        vp.to_world(cx - dir * step),
                        vp.to_world(cx + perp * span),
                        vp.to_world(cx + dir * step),
                        vp.to_world(cx - perp * span),
                        vp.to_world(cx - dir * step),
                    ],
                    col_sec,
                );
            }
        }
        vfx::TelegraphStyle::TempoWind => {
            // Animated forward >>> kinetic chevrons
            let chevs = ((length / 48.0).round() as usize).clamp(2, 7);
            let phase = (elapsed * 2.4).fract();
            let wing = (half_width * 0.72).max(5.0);
            let depth = (wing * 0.75).min(24.0);
            for i in 0..chevs {
                let frac = ((i as f32 + phase) / chevs as f32).clamp(0.08, 0.94);
                let apex = origin + dir * (length * frac);
                let l_pt = apex - dir * depth + perp * wing;
                let r_pt = apex - dir * depth - perp * wing;
                gizmos.linestrip_2d([vp.to_world(l_pt), vp.to_world(apex), vp.to_world(r_pt)], col_sec);
            }
        }
        vfx::TelegraphStyle::HeavyBrawl => {
            // Bold inner impact frame + heavy L-brackets at corners
            let inset = (half_width * 0.18).clamp(3.0, 7.0);
            if half_width > inset + 3.0 && length > 20.0 {
                draw_oriented_box_gizmo(
                    gizmos,
                    vp,
                    origin + dir * 3.0,
                    dir,
                    (length - 6.0).max(8.0),
                    half_width - inset,
                    col_sec,
                );
            }
            let tip = origin + dir * length;
            let cross = (half_width * 0.55).max(8.0);
            gizmos.line_2d(vp.to_world(tip - perp * cross), vp.to_world(tip + perp * cross), col_sec);
        }
        vfx::TelegraphStyle::CommandAura => {}
        vfx::TelegraphStyle::ArcaneHex => {
            // Checkered diamond sigils down the lane
            let runes = ((length / 66.0).round() as usize).clamp(2, 6);
            for i in 0..runes {
                let c = origin + dir * (length * ((i as f32 + 0.5) / runes as f32));
                draw_diamond_reticle(gizmos, vp.to_world(c), (half_width * 0.55 * s).clamp(5.0, 14.0), col_sec);
            }
        }
    }
}

pub(super) fn draw_styled_aoe_gizmos(
    gizmos: &mut Gizmos,
    vp: &PitchViewport,
    style: vfx::TelegraphStyle,
    pri: Color,
    sec: Color,
    center: Vec2,
    radius: f32,
    inner_radius: Option<f32>,
    prog: f32,
    opacity: f32,
    elapsed: f32,
    in_lab: bool,
) {
    let s = vp.scale;
    let c_wp = vp.to_world(center);
    let r_w = radius * s;
    let impact_fade = if prog > 1.005 {
        (1.0 - (prog - 1.0).clamp(0.0, 1.0) * 0.72).max(0.20)
    } else {
        1.0
    };
    let is_cmd_aura = style == vfx::TelegraphStyle::CommandAura;
    let alpha_main = if in_lab {
        (0.94 * opacity * impact_fade).clamp(0.18, 0.98)
    } else {
        let base = (0.43 * opacity * impact_fade).clamp(0.06, 0.52);
        if is_cmd_aura { base * 0.60 } else { base }
    };
    let alpha_sec = if in_lab {
        (0.88 * opacity * impact_fade).clamp(0.14, 0.94)
    } else {
        (0.38 * opacity * impact_fade).clamp(0.05, 0.44)
    };
    let col_main = pri.with_alpha(alpha_main);
    let col_sec = sec.with_alpha(alpha_sec);

    gizmos.circle_2d(Isometry2d::from_translation(c_wp), r_w, col_main);
    if let Some(ir) = inner_radius {
        gizmos.circle_2d(Isometry2d::from_translation(c_wp), (ir * s).max(4.0), col_sec);
    } else if !is_cmd_aura && prog >= 0.0 && prog <= 1.0 {
        let fill_r = (radius * prog.clamp(0.06, 1.0)).max(6.0);
        gizmos.circle_2d(
            Isometry2d::from_translation(c_wp),
            fill_r * s,
            PAPER_BG.with_alpha(alpha_main),
        );
    }

    match style {
        vfx::TelegraphStyle::Flame => {
            // Radial flame serration spikes around rim
            let spikes = 10_usize;
            for i in 0..spikes {
                let a = (i as f32 / spikes as f32) * TAU + elapsed * 1.6;
                let p0 = c_wp + Vec2::new(a.cos(), a.sin()) * (r_w * 0.84);
                let p1 = c_wp + Vec2::new(a.cos(), a.sin()) * (r_w * 1.06);
                gizmos.line_2d(p0, p1, col_sec);
            }
        }
        vfx::TelegraphStyle::Sniper => {
            // Precision crosshair axes + outer scope tick marks
            let r_in = r_w * 0.35;
            for (dx, dy) in [(1.0_f32, 0.0_f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                let d = Vec2::new(dx, dy);
                gizmos.line_2d(c_wp + d * r_in, c_wp + d * (r_w * 1.04), col_sec);
            }
            draw_diamond_reticle(gizmos, c_wp, (r_w * 0.24).clamp(5.0, 12.0), col_sec);
        }
        vfx::TelegraphStyle::Frost => {
            // Inscribed 6-point crystal hexagon + inner frost spokes
            let mut hex_pts = Vec::with_capacity(7);
            for i in 0..=6 {
                let a = (i as f32 / 6.0) * TAU + 0.5236;
                hex_pts.push(c_wp + Vec2::new(a.cos(), a.sin()) * (r_w * 0.90));
            }
            gizmos.linestrip_2d(hex_pts, col_sec);
            for i in 0..3 {
                let a = (i as f32 / 3.0) * std::f32::consts::PI + 0.5236;
                let v = Vec2::new(a.cos(), a.sin()) * (r_w * 0.52);
                gizmos.line_2d(c_wp - v, c_wp + v, col_sec);
            }
        }
        vfx::TelegraphStyle::TempoWind => {
            // 4 spinning curved wind-vane spokes
            for i in 0..4 {
                let a = (i as f32 / 4.0) * TAU + elapsed * 3.8;
                let a2 = a + 0.55;
                let p0 = c_wp + Vec2::new(a.cos(), a.sin()) * (r_w * 0.32);
                let p1 = c_wp + Vec2::new(a2.cos(), a2.sin()) * (r_w * 0.95);
                gizmos.line_2d(p0, p1, col_sec);
            }
        }
        vfx::TelegraphStyle::HeavyBrawl => {
            // Reinforced seismic inner ring + 4 heavy corner impact ticks
            gizmos.circle_2d(Isometry2d::from_translation(c_wp), r_w * 0.62, col_sec);
            for i in 0..4 {
                let a = (i as f32 / 4.0) * TAU + std::f32::consts::FRAC_PI_4;
                let d = Vec2::new(a.cos(), a.sin());
                gizmos.line_2d(c_wp + d * (r_w * 0.72), c_wp + d * (r_w * 1.06), col_sec);
            }
        }
        vfx::TelegraphStyle::CommandAura => {}
        vfx::TelegraphStyle::ArcaneHex => {
            // Inscribed octagon + rotating 4-point runic star
            let mut oct = Vec::with_capacity(9);
            for i in 0..=8 {
                let a = (i as f32 / 8.0) * TAU + elapsed * 0.8;
                oct.push(c_wp + Vec2::new(a.cos(), a.sin()) * (r_w * 0.88));
            }
            gizmos.linestrip_2d(oct, col_sec);
            draw_diamond_reticle(gizmos, c_wp, (r_w * 0.42).clamp(6.0, 22.0), col_sec);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_corridor_sweep_inner(
    _commands: &mut Commands,
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    style: vfx::TelegraphStyle,
    pri: Color,
    sec: Color,
    team: TeamSide,
    origin: Vec2,
    dir: Vec2,
    length: f32,
    half_width: f32,
    prog: f32,
    opacity: f32,
    _flash_col: Color,
    elapsed: f32,
    in_lab: bool,
    clip_to_bounds: bool,
    gizmos: &mut Gizmos,
    z_layer: f32,
) {
    let s = vp.scale;
    let d = dir.normalize_or(Vec2::X);
    let ang = d.y.atan2(d.x);
    let effective_len = if clip_to_bounds {
        let clipped_end = clip_segment_end_to_arena(origin, origin + d * length);
        (clipped_end - origin).length().max(8.0)
    } else {
        length.max(8.0)
    };
    let w_px = effective_len * s;
    let h_px = (half_width * 2.0 * s).max(8.0);
    let mid = vp.to_world(origin + d * (effective_len * 0.5));
    queue_telegraph_quad(
        assets,
        vfx_mats,
        15 + style.id(),
        prog,
        w_px,
        h_px,
        pri,
        sec,
        team,
        opacity,
        elapsed,
        Transform::from_xyz(mid.x, mid.y, z_layer)
            .with_rotation(Quat::from_rotation_z(ang))
            .with_scale(Vec3::new(w_px, h_px, 1.0)),
    );

    draw_styled_corridor_gizmos(
        gizmos,
        vp,
        style,
        pri,
        sec,
        origin,
        d,
        effective_len,
        half_width,
        prog,
        opacity,
        elapsed,
        in_lab,
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_corridor_sweep(
    commands: &mut Commands,
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    style: vfx::TelegraphStyle,
    pri: Color,
    sec: Color,
    team: TeamSide,
    origin: Vec2,
    dir: Vec2,
    length: f32,
    half_width: f32,
    prog: f32,
    opacity: f32,
    flash_col: Color,
    elapsed: f32,
    in_lab: bool,
    gizmos: &mut Gizmos,
    z_layer: f32,
) {
    spawn_corridor_sweep_inner(
        commands,
        vp,
        assets,
        vfx_mats,
        style,
        pri,
        sec,
        team,
        origin,
        dir,
        length,
        half_width,
        prog,
        opacity,
        flash_col,
        elapsed,
        in_lab,
        true,
        gizmos,
        z_layer,
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_corridor_sweep_unclipped(
    commands: &mut Commands,
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    style: vfx::TelegraphStyle,
    pri: Color,
    sec: Color,
    team: TeamSide,
    origin: Vec2,
    dir: Vec2,
    length: f32,
    half_width: f32,
    prog: f32,
    opacity: f32,
    flash_col: Color,
    elapsed: f32,
    in_lab: bool,
    gizmos: &mut Gizmos,
    z_layer: f32,
) {
    spawn_corridor_sweep_inner(
        commands,
        vp,
        assets,
        vfx_mats,
        style,
        pri,
        sec,
        team,
        origin,
        dir,
        length,
        half_width,
        prog,
        opacity,
        flash_col,
        elapsed,
        in_lab,
        false,
        gizmos,
        z_layer,
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_aoe_sweep(
    _commands: &mut Commands,
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    style: vfx::TelegraphStyle,
    pri: Color,
    sec: Color,
    team: TeamSide,
    center: Vec2,
    radius: f32,
    prog: f32,
    opacity: f32,
    _border_col: Color,
    elapsed: f32,
    in_lab: bool,
    gizmos: &mut Gizmos,
    z_layer: f32,
) {
    let s = vp.scale;
    let c_wp = vp.to_world(center);
    let diam_px = (radius * 2.0 * s).max(10.0);
    queue_telegraph_quad(
        assets,
        vfx_mats,
        23 + style.id(),
        prog,
        diam_px,
        diam_px,
        pri,
        sec,
        team,
        opacity,
        elapsed,
        Transform::from_xyz(c_wp.x, c_wp.y, z_layer).with_scale(Vec3::new(diam_px, diam_px, 1.0)),
    );

    draw_styled_aoe_gizmos(
        gizmos,
        vp,
        style,
        pri,
        sec,
        center,
        radius,
        None,
        prog,
        opacity,
        elapsed,
        in_lab,
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_ring_band_telegraph(
    _commands: &mut Commands,
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    center: Vec2,
    radius: f32,
    thickness: f32,
    style: vfx::TelegraphStyle,
    pri: Color,
    sec: Color,
    team: TeamSide,
    prog: f32,
    opacity: f32,
    elapsed: f32,
    z_layer: f32,
) {
    let s = vp.scale;
    let c_wp = vp.to_world(center);
    let outer_r = radius + thickness * 0.5;
    let diam_px = (outer_r * 2.0 * s).max(16.0);
    let ratio = (thickness / outer_r.max(1.0)).clamp(0.08, 0.45);
    queue_telegraph_quad(
        assets,
        vfx_mats,
        30,
        prog,
        diam_px,
        ratio,
        pri,
        sec,
        team,
        opacity,
        elapsed,
        Transform::from_xyz(c_wp.x, c_wp.y, z_layer).with_scale(Vec3::new(diam_px, diam_px, 1.0)),
    );
    let _ = style;
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_styled_front_arc_gizmos(
    gizmos: &mut Gizmos,
    vp: &PitchViewport,
    pri: Color,
    sec: Color,
    origin: Vec2,
    dir: Vec2,
    radius: f32,
    prog: f32,
    opacity: f32,
    in_lab: bool,
) {
    let d = dir.normalize_or(Vec2::X);
    let base_ang = d.y.atan2(d.x);
    let impact_fade = if prog > 1.005 {
        (1.0 - (prog - 1.0).clamp(0.0, 1.0) * 0.72).max(0.20)
    } else {
        1.0
    };
    let alpha_main = if in_lab {
        (0.94 * opacity * impact_fade).clamp(0.18, 0.98)
    } else {
        (0.43 * opacity * impact_fade).clamp(0.06, 0.52)
    };
    let alpha_sec = if in_lab {
        (0.88 * opacity * impact_fade).clamp(0.14, 0.94)
    } else {
        (0.38 * opacity * impact_fade).clamp(0.05, 0.44)
    };
    let col_main = pri.with_alpha(alpha_main);
    let col_sec = sec.with_alpha(alpha_sec);

    let segs = 20_usize;
    let mut pts = Vec::with_capacity(segs + 2);
    for i in 0..=segs {
        let off = -std::f32::consts::FRAC_PI_2
            + (i as f32 / segs as f32) * std::f32::consts::PI;
        let a = base_ang + off;
        pts.push(vp.to_world(origin + Vec2::new(a.cos(), a.sin()) * radius));
    }
    pts.push(pts[0]);
    gizmos.linestrip_2d(pts, col_main);

    for spoke in [-std::f32::consts::FRAC_PI_4, 0.0_f32, std::f32::consts::FRAC_PI_4] {
        let a = base_ang + spoke;
        let sd = Vec2::new(a.cos(), a.sin());
        gizmos.line_2d(
            vp.to_world(origin + sd * (radius * 0.35)),
            vp.to_world(origin + sd * radius),
            col_sec,
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_front_arc_telegraph(
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    pri: Color,
    sec: Color,
    team: TeamSide,
    origin: Vec2,
    dir: Vec2,
    radius: f32,
    prog: f32,
    opacity: f32,
    elapsed: f32,
    in_lab: bool,
    gizmos: &mut Gizmos,
    z_layer: f32,
) {
    let s = vp.scale;
    let d = dir.normalize_or(Vec2::X);
    let ang = d.y.atan2(d.x);
    let c_wp = vp.to_world(origin);
    let diam_px = (radius * 2.0 * s).max(12.0);
    queue_telegraph_quad(
        assets,
        vfx_mats,
        47,
        prog,
        diam_px,
        diam_px,
        pri,
        sec,
        team,
        opacity,
        elapsed,
        Transform::from_xyz(c_wp.x, c_wp.y, z_layer)
            .with_rotation(Quat::from_rotation_z(ang))
            .with_scale(Vec3::new(diam_px, diam_px, 1.0)),
    );
    draw_styled_front_arc_gizmos(gizmos, vp, pri, sec, origin, d, radius, prog, opacity, in_lab);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_corridor_cast_vfx(
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    style: vfx::TelegraphStyle,
    pri: Color,
    sec: Color,
    team: TeamSide,
    origin: Vec2,
    dir: Vec2,
    length: f32,
    half_width: f32,
    cast_age: f32,
    opacity: f32,
    elapsed: f32,
    muzzle_taper: bool,
    clip_to_bounds: bool,
    z_layer: f32,
) {
    let s = vp.scale;
    let d = dir.normalize_or(Vec2::X);
    let ang = d.y.atan2(d.x);
    let effective_len = if clip_to_bounds {
        let clipped_end = clip_segment_end_to_arena(origin, origin + d * length);
        (clipped_end - origin).length().max(8.0)
    } else {
        length.max(8.0)
    };
    let w_px = effective_len * s;
    let h_px = (half_width * 2.0 * s).max(8.0);
    let mid = vp.to_world(origin + d * (effective_len * 0.5));
    queue_telegraph_quad(
        assets,
        vfx_mats,
        32 + style.id(),
        cast_age.clamp(0.0, 1.0),
        w_px,
        if muzzle_taper { -h_px } else { h_px },
        pri,
        sec,
        team,
        opacity,
        elapsed,
        Transform::from_xyz(mid.x, mid.y, z_layer)
            .with_rotation(Quat::from_rotation_z(ang))
            .with_scale(Vec3::new(w_px, h_px, 1.0)),
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_aoe_cast_vfx(
    vp: &PitchViewport,
    assets: &mut ArenaAssets,
    vfx_mats: &mut Assets<vfx::AnimeVfxMaterial>,
    style: vfx::TelegraphStyle,
    pri: Color,
    sec: Color,
    team: TeamSide,
    center: Vec2,
    radius: f32,
    front_arc_dir: Option<Vec2>,
    cast_age: f32,
    opacity: f32,
    elapsed: f32,
    z_layer: f32,
) {
    let s = vp.scale;
    let c_wp = vp.to_world(center);
    let diam_px = (radius * 2.0 * s).max(12.0);
    let rot_ang = front_arc_dir
        .map(|d| {
            let nd = d.normalize_or(Vec2::X);
            nd.y.atan2(nd.x)
        })
        .unwrap_or(0.0);
    let h_param = if front_arc_dir.is_some() {
        -diam_px
    } else {
        diam_px
    };
    queue_telegraph_quad(
        assets,
        vfx_mats,
        40 + style.id(),
        cast_age.clamp(0.0, 1.0),
        diam_px,
        h_param,
        pri,
        sec,
        team,
        opacity,
        elapsed,
        Transform::from_xyz(c_wp.x, c_wp.y, z_layer)
            .with_rotation(Quat::from_rotation_z(rot_ang))
            .with_scale(Vec3::new(diam_px, diam_px, 1.0)),
    );
}


pub(super) fn draw_diamond_reticle(gizmos: &mut Gizmos, center: Vec2, radius: f32, color: Color) {
    let top = center + Vec2::Y * radius;
    let right = center + Vec2::X * radius;
    let bot = center - Vec2::Y * radius;
    let left = center - Vec2::X * radius;
    gizmos.line_2d(top, right, color);
    gizmos.line_2d(right, bot, color);
    gizmos.line_2d(bot, left, color);
    gizmos.line_2d(left, top, color);
    let tick = (radius * 0.22).max(3.0);
    gizmos.line_2d(top, top + Vec2::Y * tick, color);
    gizmos.line_2d(bot, bot - Vec2::Y * tick, color);
    gizmos.line_2d(left, left - Vec2::X * tick, color);
    gizmos.line_2d(right, right + Vec2::X * tick, color);
}

