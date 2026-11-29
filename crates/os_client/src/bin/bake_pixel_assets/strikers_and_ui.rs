#[allow(unused_imports)]
use super::*;

pub(super) fn prep_clean_refs() {
    let refs_dir = Path::new(REFS_DIR);
    for spec in STRIKERS {
        let src_path = refs_dir.join(format!("{}_ref.png", spec.key));
        let dst_path = refs_dir.join(format!("{}_ref_clean.png", spec.key));
        let dyn_img = image::ImageReader::open(&src_path)
            .unwrap_or_else(|e| panic!("failed to open ref {:?}: {}", src_path, e))
            .with_guessed_format()
            .unwrap_or_else(|e| panic!("failed to guess format {:?}: {}", src_path, e))
            .decode()
            .unwrap_or_else(|e| panic!("failed to decode ref {:?}: {}", src_path, e));
        let mut rgba = dyn_img.to_rgba8();
        let bg = [228_u32, 232, 240];
        for p in rgba.pixels_mut() {
            let a = p[3] as u32;
            let inv = 255 - a;
            p[0] = ((p[0] as u32 * a + bg[0] * inv) / 255) as u8;
            p[1] = ((p[1] as u32 * a + bg[1] * inv) / 255) as u8;
            p[2] = ((p[2] as u32 * a + bg[2] * inv) / 255) as u8;
            p[3] = 255;
        }
        rgba.save(&dst_path).unwrap_or_else(|e| {
            panic!("failed to save clean ref {:?}: {}", dst_path, e);
        });
        println!("Saved clean ref {:?}", dst_path);
    }
}

pub(super) fn color_dist(a: Rgba<u8>, b: Rgba<u8>) -> i32 {
    (a[0] as i32 - b[0] as i32).abs()
        + (a[1] as i32 - b[1] as i32).abs()
        + (a[2] as i32 - b[2] as i32).abs()
}

pub(super) fn is_green_chroma(p: Rgba<u8>) -> bool {
    let r = p[0] as i32;
    let g = p[1] as i32;
    let b = p[2] as i32;
    g > 85 && (g - r) > 26 && (g - b) > 26
}

pub(super) fn strip_bg_flood_fill(img: &mut RgbaImage) {
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return;
    }
    let seeds = [
        *img.get_pixel(0, 0),
        *img.get_pixel(w - 1, 0),
        *img.get_pixel(0, h - 1),
        *img.get_pixel(w - 1, h - 1),
    ];

    let is_bg = |p: Rgba<u8>| -> bool {
        if p[3] < 24 {
            return true;
        }
        if is_green_chroma(p) {
            return true;
        }
        seeds.iter().any(|&s| s[3] > 200 && color_dist(p, s) < 58)
    };

    let mut visited = vec![false; (w * h) as usize];
    let mut queue = VecDeque::new();

    for x in 0..w {
        for y in [0, h - 1] {
            let idx = (y * w + x) as usize;
            if !visited[idx] && is_bg(*img.get_pixel(x, y)) {
                visited[idx] = true;
                queue.push_back((x, y));
            }
        }
    }
    for y in 0..h {
        for x in [0, w - 1] {
            let idx = (y * w + x) as usize;
            if !visited[idx] && is_bg(*img.get_pixel(x, y)) {
                visited[idx] = true;
                queue.push_back((x, y));
            }
        }
    }

    while let Some((cx, cy)) = queue.pop_front() {
        img.put_pixel(cx, cy, TRANSPARENT);
        let nbrs = [
            (cx.wrapping_sub(1), cy),
            (cx + 1, cy),
            (cx, cy.wrapping_sub(1)),
            (cx, cy + 1),
        ];
        for (nx, ny) in nbrs {
            if nx < w && ny < h {
                let nidx = (ny * w + nx) as usize;
                if !visited[nidx] && is_bg(*img.get_pixel(nx, ny)) {
                    visited[nidx] = true;
                    queue.push_back((nx, ny));
                }
            }
        }
    }

    for p in img.pixels_mut() {
        if p[3] == 0 {
            continue;
        }
        if is_green_chroma(*p) {
            *p = TRANSPARENT;
            continue;
        }
        let max_rb = p[0].max(p[2]);
        if p[1] > max_rb.saturating_add(14) {
            p[1] = max_rb.saturating_add(6);
        }
    }
}


pub(super) fn synthesize_frame(poses: &PoseSet, spec: StrikerSpec, row: u32, col: u32) -> RgbaImage {
    let mut frame = RgbaImage::new(128, 128);
    let y_foot = 114.0_f32;

    match row {
        0 => {
            // Row 0 Idle: subtle breathing bounce on dedicated idle pose
            let sy_scale = [1.00, 1.016, 1.030, 1.016][col as usize];
            copy_warped(&mut frame, &poses.idle, 0.0, 0.0, sy_scale, 0.0, y_foot);
            apply_outline(&mut frame);
            add_ground_shadow(&mut frame, 28, 116);
        }
        1 => {
            // Row 1 Run: alternates between distinct Sprint Stride A (run1) and B (run2)!
            let (pose, dy, lean, dust) = match col {
                0 => (&poses.run1, 0.0, 0.5, false),
                1 => (&poses.run1, -3.5, 2.5, true),
                2 => (&poses.run2, 0.0, 0.5, false),
                _ => (&poses.run2, -3.5, 2.5, true),
            };
            copy_warped(&mut frame, pose, 0.0, dy, 1.0, lean, y_foot);
            apply_outline(&mut frame);
            add_ground_shadow(&mut frame, 28, 116);
            if dust {
                for &(px, py) in &[(24, 111), (26, 109), (28, 112), (22, 113)] {
                    put_px(&mut frame, px, py, Rgba([226, 234, 248, 195]));
                    put_px(&mut frame, px + 1, py, Rgba([242, 246, 255, 180]));
                }
            }
        }
        2 => {
            // Row 2 Dash: dedicated Dash/Roll pose + accent afterimage echo + anime speedlines
            let dy = [0.0, -2.5, -1.0, -2.5][col as usize];
            copy_warped(&mut frame, &poses.dash, 4.0, dy, 1.0, 0.0, 112.0);
            apply_outline(&mut frame);
            let echo_dx = -16.0 - (col as f32) * 4.0;
            for y in 4..124_i32 {
                for x in 4..124_i32 {
                    if frame.get_pixel(x as u32, y as u32)[3] == 0 {
                        let gp = sample_128(&poses.dash, x as f32 - (4.0 + echo_dx), y as f32 - dy);
                        if gp[3] >= 128 {
                            put_px(
                                &mut frame,
                                x,
                                y,
                                Rgba([spec.accent[0], spec.accent[1], spec.accent[2], 96]),
                            );
                        }
                    }
                }
            }
            for sy in [34, 52, 74, 92] {
                let x0 = 5 + ((col as i32) * 5) % 12;
                for sx in x0..(x0 + 20) {
                    if sx < 128 && frame.get_pixel(sx as u32, sy as u32)[3] < 40 {
                        put_px(&mut frame, sx, sy, Rgba([224, 246, 255, 215]));
                    }
                }
            }
            add_ground_shadow(&mut frame, 30, 116);
        }
        3 => {
            // Row 3 Strike: 0 Windup -> 1 Full-Ext Attack + Crescent Slash -> 2 Impact Star -> 3 Idle Recover
            match col {
                0 => {
                    copy_warped(&mut frame, &poses.windup, -2.0, 0.0, 1.0, -1.5, y_foot);
                    apply_outline(&mut frame);
                    add_ground_shadow(&mut frame, 29, 116);
                }
                1 | 2 => {
                    let dx = if col == 1 { 3.0 } else { 1.0 };
                    copy_warped(&mut frame, &poses.attack, dx, 0.0, 1.0, 1.5, y_foot);
                    apply_outline(&mut frame);
                    add_ground_shadow(&mut frame, 31, 116);

                    // Crisp multi-tone tapered anime crescent slash in front of outstretched attack
                    let arc_cx = 86.0_f32;
                    let arc_cy = 62.0_f32;
                    let r_out = if col == 1 { 34.0 } else { 37.0 };
                    for y in 20..104_i32 {
                        for x in 86..127_i32 {
                            let adx = x as f32 - arc_cx;
                            let ady = y as f32 - arc_cy;
                            let r = (adx * adx + ady * ady).sqrt();
                            let ang = ady.atan2(adx);
                            if ang.abs() <= 1.08 {
                                let taper = (ang * 1.35).cos().max(0.0);
                                let thick = if col == 1 { 3.0 + 6.5 * taper } else { 2.0 + 4.0 * taper };
                                if r <= r_out && r >= r_out - thick {
                                    let c = if r >= r_out - 2.2 { WHITE } else { spec.accent };
                                    put_px(&mut frame, x, y, c);
                                }
                            }
                        }
                    }
                    if col == 2 {
                        for d in -7..=7_i32 {
                            put_px(&mut frame, 114 + d, 60, WHITE);
                            put_px(&mut frame, 114, 60 + d, spec.secondary);
                        }
                        for d in -4..=4_i32 {
                            put_px(&mut frame, 114 + d, 60 + d, WHITE);
                            put_px(&mut frame, 114 + d, 60 - d, WHITE);
                        }
                    }
                }
                _ => {
                    copy_warped(&mut frame, &poses.idle, 2.0, 0.0, 1.0, 1.0, y_foot);
                    apply_outline(&mut frame);
                    add_ground_shadow(&mut frame, 28, 116);
                }
            }
        }
        4 => {
            // Row 4 Hit / Stagger: dedicated recoil pose + hit-flash on col 0 + orbiting stun stars
            let dx = [-4.0, -3.0, -1.0, -2.0][col as usize];
            copy_warped(&mut frame, &poses.hit, dx, -1.0, 1.0, -1.0, y_foot);
            if col == 0 {
                for p in frame.pixels_mut() {
                    if p[3] >= 128 {
                        p[0] = ((p[0] as f32 * 0.50) + 255.0 * 0.50) as u8;
                        p[1] = ((p[1] as f32 * 0.50) + 255.0 * 0.50) as u8;
                        p[2] = ((p[2] as f32 * 0.50) + 255.0 * 0.50) as u8;
                    }
                }
            }
            apply_outline(&mut frame);
            let sx = 46 + ((col as i32 * 9) % 32);
            for d in -4..=4_i32 {
                put_px(&mut frame, sx + d, 14, Rgba([255, 226, 72, 255]));
                put_px(&mut frame, sx, 14 + d, WHITE);
            }
            add_ground_shadow(&mut frame, 28, 116);
        }
        _ => {
            // Row 5 KO: true grounded defeated pose + soft dizzy stars
            let alpha = [255_u8, 240, 225, 210][col as usize];
            for y in 0..128_i32 {
                for x in 0..128_i32 {
                    let p = *poses.ko.get_pixel(x as u32, y as u32);
                    if p[3] >= 128 {
                        put_px(&mut frame, x, y, Rgba([p[0], p[1], p[2], alpha]));
                    }
                }
            }
            apply_outline(&mut frame);
            let sx = 54 + ((col as i32 * 8) % 24);
            for d in -3..=3_i32 {
                put_px(&mut frame, sx + d, 36, Rgba([255, 226, 72, alpha]));
                put_px(&mut frame, sx, 36 + d, Rgba([255, 255, 255, alpha]));
            }
        }
    }
    frame
}

pub(super) fn build_striker_sheet(raw_dir: &Path, out_dir: &Path, spec: StrikerSpec) {
    let fallback_base = open_raw_image(raw_dir, &format!("{}_sprite_raw", spec.key))
        .and_then(|dyn_img| {
            let mut rgba = dyn_img.to_rgba8();
            strip_bg_flood_fill(&mut rgba);
            normalize_pose_to_128(&rgba, PoseKind::Standing)
        })
        .unwrap_or_else(|| procedural_chibi_fallback(spec));

    let idle = load_pose(raw_dir, spec.key, "idle", PoseKind::Standing)
        .unwrap_or_else(|| fallback_base.clone());
    let run1 = load_pose(raw_dir, spec.key, "run1", PoseKind::Standing)
        .unwrap_or_else(|| idle.clone());
    let run2 = load_pose(raw_dir, spec.key, "run2", PoseKind::Standing)
        .unwrap_or_else(|| run1.clone());
    let dash = load_pose(
        raw_dir,
        spec.key,
        "dash",
        PoseKind::Dash {
            compact_roll: spec.key == "dubu",
            airborne: matches!(spec.key, "kai" | "era"),
        },
    )
    .unwrap_or_else(|| run1.clone());
    let windup = load_pose(raw_dir, spec.key, "windup", PoseKind::Standing)
        .unwrap_or_else(|| idle.clone());
    let attack = load_pose(raw_dir, spec.key, "attack", PoseKind::Attack)
        .unwrap_or_else(|| idle.clone());
    let hit = load_pose(raw_dir, spec.key, "hit", PoseKind::Standing)
        .unwrap_or_else(|| idle.clone());
    let ko =
        load_pose(raw_dir, spec.key, "ko", PoseKind::Ko).unwrap_or_else(|| rotate_slump_ko(&hit));

    let poses = PoseSet {
        idle,
        run1,
        run2,
        dash,
        windup,
        attack,
        hit,
        ko,
    };

    let mut sheet = RgbaImage::new(512, 768);
    for row in 0..6_u32 {
        for col in 0..4_u32 {
            let frame = synthesize_frame(&poses, spec, row, col);
            image::imageops::overlay(&mut sheet, &frame, (col * 128) as i64, (row * 128) as i64);
        }
    }
    let out_path = out_dir.join("sprites").join(format!("{}_sheet.png", spec.key));
    sheet.save(&out_path).expect("save striker sheet");
}

pub(super) fn downsample_square_area(src: &RgbaImage, size: u32) -> RgbaImage {
    let (w, h) = src.dimensions();
    let side = w.min(h);
    let ox = (w - side) / 2;
    let oy = (h - side) / 2;

    let mut raw_avg = RgbaImage::new(size, size);
    for dy in 0..size {
        for dx in 0..size {
            let sx0 = ox + ((dx as f32 / size as f32) * side as f32) as u32;
            let sy0 = oy + ((dy as f32 / size as f32) * side as f32) as u32;
            let sx1 =
                (ox + (((dx + 1) as f32 / size as f32) * side as f32).ceil() as u32).min(ox + side);
            let sy1 =
                (oy + (((dy + 1) as f32 / size as f32) * side as f32).ceil() as u32).min(oy + side);

            let mut r_sum = 0u32;
            let mut g_sum = 0u32;
            let mut b_sum = 0u32;
            let mut cnt = 0u32;
            for sy in sy0..sy1.max(sy0 + 1) {
                for sx in sx0..sx1.max(sx0 + 1) {
                    let p = *src.get_pixel(sx.min(w - 1), sy.min(h - 1));
                    r_sum += p[0] as u32;
                    g_sum += p[1] as u32;
                    b_sum += p[2] as u32;
                    cnt += 1;
                }
            }
            let c = cnt.max(1);
            raw_avg.put_pixel(
                dx,
                dy,
                Rgba([(r_sum / c) as u8, (g_sum / c) as u8, (b_sum / c) as u8, 255]),
            );
        }
    }

    let mut out = RgbaImage::new(size, size);
    for y in 0..size as i32 {
        for x in 0..size as i32 {
            let c = *raw_avg.get_pixel(x as u32, y as u32);
            let mut n_r = 0i32;
            let mut n_g = 0i32;
            let mut n_b = 0i32;
            for (nx, ny) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                let cx = nx.clamp(0, size as i32 - 1) as u32;
                let cy = ny.clamp(0, size as i32 - 1) as u32;
                let np = *raw_avg.get_pixel(cx, cy);
                n_r += np[0] as i32;
                n_g += np[1] as i32;
                n_b += np[2] as i32;
            }
            let sharpen = |v: u8, nsum: i32| -> u8 {
                let avg = nsum as f32 / 4.0;
                (v as f32 + (v as f32 - avg) * 0.25).clamp(0.0, 255.0) as u8
            };
            let crisp = Rgba([
                sharpen(c[0], n_r),
                sharpen(c[1], n_g),
                sharpen(c[2], n_b),
                255,
            ]);
            out.put_pixel(x as u32, y as u32, quantize_anime_hsv(crisp, 18.0, 14.0));
        }
    }
    out
}

pub(super) fn build_portrait(raw_dir: &Path, out_dir: &Path, spec: StrikerSpec) {
    let size = 128_u32;
    let mut out = if let Some(dyn_img) = open_raw_image(raw_dir, &format!("{}_portrait_raw", spec.key))
    {
        downsample_square_area(&dyn_img.to_rgba8(), size)
    } else {
        let mut fallback = RgbaImage::new(size, size);
        for y in 0..size {
            for x in 0..size {
                let stripe = ((x + y) / 8) % 2 == 0;
                fallback.put_pixel(x, y, if stripe { spec.accent } else { OUTLINE });
            }
        }
        fallback
    };

    for i in 0..size {
        for k in 0..2_u32 {
            out.put_pixel(i, k, OUTLINE);
            out.put_pixel(i, size - 1 - k, OUTLINE);
            out.put_pixel(k, i, OUTLINE);
            out.put_pixel(size - 1 - k, i, OUTLINE);
        }
        if (2..(size - 2)).contains(&i) {
            out.put_pixel(i, 2, spec.accent);
            out.put_pixel(i, size - 3, spec.accent);
            out.put_pixel(2, i, spec.accent);
            out.put_pixel(size - 3, i, spec.accent);
        }
    }

    let out_path = out_dir.join("portraits").join(format!("{}.png", spec.key));
    out.save(&out_path).expect("save portrait");
}


pub(super) const RAW_EMBLEMS_PATH: &str =
    r"C:\Users\daxan\.gemini\antigravity\brain\4ed017a3-a7df-453f-b5b3-ef4ccd8096e6\vfx_emblems_raw_1795767518339.jpg";

pub(super) fn blend_over(dst: Rgba<u8>, src: Rgba<u8>) -> Rgba<u8> {
    let sa = src[3] as f32 / 255.0;
    if sa <= 0.001 {
        return dst;
    }
    let da = dst[3] as f32 / 255.0;
    let out_a = (sa + da * (1.0 - sa)).clamp(0.0, 1.0);
    if out_a <= 0.001 {
        return TRANSPARENT;
    }
    let r = (src[0] as f32 * sa + dst[0] as f32 * da * (1.0 - sa)) / out_a;
    let g = (src[1] as f32 * sa + dst[1] as f32 * da * (1.0 - sa)) / out_a;
    let b = (src[2] as f32 * sa + dst[2] as f32 * da * (1.0 - sa)) / out_a;
    Rgba([
        r.round().clamp(0.0, 255.0) as u8,
        g.round().clamp(0.0, 255.0) as u8,
        b.round().clamp(0.0, 255.0) as u8,
        (out_a * 255.0).round().clamp(0.0, 255.0) as u8,
    ])
}

#[allow(dead_code)]
pub(super) fn sd_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let pax = px - ax;
    let pay = py - ay;
    let bax = bx - ax;
    let bay = by - ay;
    let denom = (bax * bax + bay * bay).max(1e-5);
    let h = ((pax * bax + pay * bay) / denom).clamp(0.0, 1.0);
    ((pax - bax * h).powi(2) + (pay - bay * h).powi(2)).sqrt()
}

pub(super) fn sd_polygon(px: f32, py: f32, pts: &[(f32, f32)]) -> f32 {
    let n = pts.len();
    let mut d = f32::MAX;
    let mut s = 1.0_f32;
    let mut j = n - 1;
    for i in 0..n {
        let e_x = pts[j].0 - pts[i].0;
        let e_y = pts[j].1 - pts[i].1;
        let w_x = px - pts[i].0;
        let w_y = py - pts[i].1;
        let denom = (e_x * e_x + e_y * e_y).max(1e-5);
        let proj = ((w_x * e_x + w_y * e_y) / denom).clamp(0.0, 1.0);
        let b_x = w_x - e_x * proj;
        let b_y = w_y - e_y * proj;
        d = d.min(b_x * b_x + b_y * b_y);
        let c1 = py >= pts[i].1;
        let c2 = py < pts[j].1;
        let c3 = e_x * w_y > e_y * w_x;
        if (c1 && c2 && c3) || (!c1 && !c2 && !c3) {
            s = -s;
        }
        j = i;
    }
    s * d.sqrt()
}

pub(super) fn render_cel_sdf_icon<F>(
    dist_fn: F,
    top_col: [u8; 3],
    bot_col: [u8; 3],
    highlight_col: [u8; 3],
) -> RgbaImage
where
    F: Fn(f32, f32) -> f32,
{
    let hi = 288_u32;
    let mut canvas = RgbaImage::new(hi, hi);
    let ink = [14_u8, 18, 34];
    for y in 0..hi {
        for x in 0..hi {
            let nx = (x as f32 + 0.5) / hi as f32 * 2.0 - 1.0;
            let ny = (y as f32 + 0.5) / hi as f32 * 2.0 - 1.0;
            let d = dist_fn(nx, ny);
            let outline_outer = 0.085;
            if d > outline_outer + 0.012 {
                continue;
            }
            let outer_cov = (1.0 - ((d - outline_outer) / 0.012).clamp(0.0, 1.0)).clamp(0.0, 1.0);
            let t = ((ny + 0.85) / 1.7).clamp(0.0, 1.0);
            let mut rgb = [
                (top_col[0] as f32 * (1.0 - t) + bot_col[0] as f32 * t) as u8,
                (top_col[1] as f32 * (1.0 - t) + bot_col[1] as f32 * t) as u8,
                (top_col[2] as f32 * (1.0 - t) + bot_col[2] as f32 * t) as u8,
            ];
            // Diagonal anime specular glint band
            let shine = (nx * 0.72 + ny * 0.68).abs();
            if d < -0.05 && shine < 0.14 && ny < 0.25 {
                rgb = highlight_col;
            }
            let fill_mix = (1.0 - ((d + 0.01) / 0.016).clamp(0.0, 1.0)).clamp(0.0, 1.0);
            let r = (ink[0] as f32 * (1.0 - fill_mix) + rgb[0] as f32 * fill_mix) as u8;
            let g = (ink[1] as f32 * (1.0 - fill_mix) + rgb[1] as f32 * fill_mix) as u8;
            let b = (ink[2] as f32 * (1.0 - fill_mix) + rgb[2] as f32 * fill_mix) as u8;
            canvas.put_pixel(
                x,
                y,
                Rgba([r, g, b, (outer_cov * 255.0).round().clamp(0.0, 255.0) as u8]),
            );
        }
    }
    image::imageops::resize(&canvas, 96, 96, image::imageops::FilterType::Lanczos3)
}

pub(super) fn bake_anime_stat_icons(icons_dir: &Path) {
    // 1. Power: 6-spike anime impact starburst
    let pwr_pts: Vec<(f32, f32)> = (0..12)
        .map(|i| {
            let ang = (i as f32) * std::f32::consts::PI / 6.0 - std::f32::consts::FRAC_PI_2;
            let r = if i % 2 == 0 { 0.80 } else { 0.34 };
            (ang.cos() * r, ang.sin() * r)
        })
        .collect();
    let pwr_img = render_cel_sdf_icon(
        |x, y| sd_polygon(x, y, &pwr_pts),
        [255, 224, 58],
        [255, 56, 42],
        [255, 248, 210],
    );
    pwr_img
        .save(icons_dir.join("stat_pwr.png"))
        .expect("save stat_pwr");

    // 2. Speed: Twin aero wing chevrons (>>)
    let c1 = vec![
        (-0.74, -0.62),
        (-0.34, -0.62),
        (0.14, 0.0),
        (-0.34, 0.62),
        (-0.74, 0.62),
        (-0.26, 0.0),
    ];
    let c2 = vec![
        (-0.08, -0.62),
        (0.32, -0.62),
        (0.80, 0.0),
        (0.32, 0.62),
        (-0.08, 0.62),
        (0.40, 0.0),
    ];
    let spd_img = render_cel_sdf_icon(
        |x, y| sd_polygon(x, y, &c1).min(sd_polygon(x, y, &c2)),
        [152, 248, 255],
        [0, 168, 255],
        [240, 255, 255],
    );
    spd_img
        .save(icons_dir.join("stat_spd.png"))
        .expect("save stat_spd");

    // 3. Resilience: Chamfered Aegis crest shield
    let shield_pts = vec![
        (0.0, -0.78),
        (0.68, -0.50),
        (0.60, 0.24),
        (0.0, 0.80),
        (-0.60, 0.24),
        (-0.68, -0.50),
    ];
    let res_img = render_cel_sdf_icon(
        |x, y| sd_polygon(x, y, &shield_pts),
        [255, 232, 108],
        [242, 138, 26],
        [255, 250, 224],
    );
    res_img
        .save(icons_dir.join("stat_res.png"))
        .expect("save stat_res");

    // 4. Endurance: High-voltage lightning bolt
    let bolt_pts = vec![
        (0.16, -0.82),
        (0.56, -0.82),
        (0.10, -0.06),
        (0.54, -0.06),
        (-0.24, 0.82),
        (-0.04, 0.14),
        (-0.52, 0.14),
    ];
    let end_img = render_cel_sdf_icon(
        |x, y| sd_polygon(x, y, &bolt_pts),
        [168, 255, 220],
        [0, 214, 128],
        [236, 255, 248],
    );
    end_img
        .save(icons_dir.join("stat_end.png"))
        .expect("save stat_end");

    // 5. Wit: 4-point starlight tactical diamond + precision cross ring
    let wit_pts = vec![
        (0.0, -0.80),
        (0.22, -0.22),
        (0.80, 0.0),
        (0.22, 0.22),
        (0.0, 0.80),
        (-0.22, 0.22),
        (-0.80, 0.0),
        (-0.22, -0.22),
    ];
    let wit_img = render_cel_sdf_icon(
        |x, y| {
            let d_star = sd_polygon(x, y, &wit_pts);
            let r = (x * x + y * y).sqrt();
            let d_ring = (r - 0.52).abs() - 0.055;
            d_star.min(d_ring)
        },
        [236, 182, 255],
        [146, 56, 245],
        [252, 238, 255],
    );
    wit_img
        .save(icons_dir.join("stat_wit.png"))
        .expect("save stat_wit");
}


pub(super) fn extract_cell_emblem(sheet: &RgbaImage, col: u32, row: u32, out_path: &Path) {
    let cw = sheet.width() / 4;
    let ch = sheet.height() / 3;
    let x0 = col * cw;
    let y0 = row * ch;
    let mut cell = RgbaImage::new(cw, ch);
    for y in 0..ch {
        for x in 0..cw {
            cell.put_pixel(x, y, *sheet.get_pixel(x0 + x, y0 + y));
        }
    }

    // Perimeter flood-fill of near-white paper backdrop so internal white gleams stay opaque!
    let mut visited = vec![false; (cw * ch) as usize];
    let mut queue = VecDeque::new();
    let is_paper = |p: Rgba<u8>| -> bool {
        let max_c = p[0].max(p[1]).max(p[2]) as i32;
        let min_c = p[0].min(p[1]).min(p[2]) as i32;
        max_c >= 224 && (max_c - min_c) <= 28
    };
    for x in 0..cw {
        for y in [0, ch - 1] {
            let idx = (y * cw + x) as usize;
            if !visited[idx] && is_paper(*cell.get_pixel(x, y)) {
                visited[idx] = true;
                queue.push_back((x, y));
            }
        }
    }
    for y in 0..ch {
        for x in [0, cw - 1] {
            let idx = (y * cw + x) as usize;
            if !visited[idx] && is_paper(*cell.get_pixel(x, y)) {
                visited[idx] = true;
                queue.push_back((x, y));
            }
        }
    }
    while let Some((cx, cy)) = queue.pop_front() {
        cell.put_pixel(cx, cy, TRANSPARENT);
        for (nx, ny) in [
            (cx.wrapping_sub(1), cy),
            (cx + 1, cy),
            (cx, cy.wrapping_sub(1)),
            (cx, cy + 1),
        ] {
            if nx < cw && ny < ch {
                let idx = (ny * cw + nx) as usize;
                if !visited[idx] && is_paper(*cell.get_pixel(nx, ny)) {
                    visited[idx] = true;
                    queue.push_back((nx, ny));
                }
            }
        }
    }

    // Tight crop around non-transparent content and center on square before Lanczos3 96x96
    let mut min_x = cw;
    let mut min_y = ch;
    let mut max_x = 0_u32;
    let mut max_y = 0_u32;
    for y in 0..ch {
        for x in 0..cw {
            if cell.get_pixel(x, y)[3] > 20 {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    if max_x <= min_x || max_y <= min_y {
        image::imageops::resize(&cell, 96, 96, image::imageops::FilterType::Lanczos3)
            .save(out_path)
            .expect("save fallback emblem");
        return;
    }
    let bw = max_x - min_x + 1;
    let bh = max_y - min_y + 1;
    let pad = 8_u32;
    let side = bw.max(bh) + pad * 2;
    let mut sq = RgbaImage::new(side, side);
    let ox = (side - bw) / 2;
    let oy = (side - bh) / 2;
    for y in 0..bh {
        for x in 0..bw {
            sq.put_pixel(ox + x, oy + y, *cell.get_pixel(min_x + x, min_y + y));
        }
    }
    image::imageops::resize(&sq, 96, 96, image::imageops::FilterType::Lanczos3)
        .save(out_path)
        .expect("save emblem icon");
}

pub(super) fn bake_anime_portraits_hd(portraits_dir: &Path) {
    let refs_dir = Path::new(REFS_DIR);
    for spec in STRIKERS {
        let src_path = refs_dir.join(format!("{}_ref.png", spec.key));
        let dyn_img = image::ImageReader::open(&src_path)
            .unwrap_or_else(|e| panic!("failed to open {:?}: {}", src_path, e))
            .with_guessed_format()
            .expect("guess format")
            .decode()
            .expect("decode portrait ref");
        let rgba = dyn_img.to_rgba8();
        let (w, h) = rgba.dimensions();

        let mut min_x = w;
        let mut max_x = 0_u32;
        let mut min_y = h;
        let mut max_y = 0_u32;
        for y in 0..h {
            for x in 0..w {
                if rgba.get_pixel(x, y)[3] > 28 {
                    min_x = min_x.min(x);
                    max_x = max_x.max(x);
                    min_y = min_y.min(y);
                    max_y = max_y.max(y);
                }
            }
        }

        // Upper-body hero square crop centered on upper 55% of figure so head + scarf/eyes frame cleanly
        let bw = max_x.saturating_sub(min_x).max(64) as f32;
        let bh = max_y.saturating_sub(min_y).max(64) as f32;
        let upper_y_end = min_y + ((bh * 0.55) as u32).min(h - 1 - min_y);
        let mut sum_x = 0_u64;
        let mut cnt_x = 0_u64;
        for y in min_y..=upper_y_end {
            for x in min_x..=max_x {
                if rgba.get_pixel(x, y)[3] > 60 {
                    sum_x += x as u64;
                    cnt_x += 1;
                }
            }
        }
        let center_x = if cnt_x > 0 {
            (sum_x / cnt_x) as f32
        } else {
            min_x as f32 + bw * 0.5
        };
        let crop_side = (bw.max(bh) * 0.72).clamp(120.0, (w.min(h)) as f32);
        let crop_x = (center_x - crop_side * 0.5).clamp(0.0, (w as f32 - crop_side).max(0.0));
        let crop_y = (min_y as f32 - crop_side * 0.05).clamp(0.0, (h as f32 - crop_side).max(0.0));

        let cropped = image::imageops::crop_imm(
            &rgba,
            crop_x.round() as u32,
            crop_y.round() as u32,
            (crop_side.round() as u32).min(w - crop_x.round() as u32),
            (crop_side.round() as u32).min(h - crop_y.round() as u32),
        )
        .to_image();
        let hero_fg = image::imageops::resize(&cropped, 384, 384, image::imageops::FilterType::Lanczos3);

        // Rich Omega Strikers diagonal anime speed-line & halftone backdrop
        let sz = 384_u32;
        let mut out = RgbaImage::new(sz, sz);
        let ac = [spec.accent[0] as f32, spec.accent[1] as f32, spec.accent[2] as f32];
        let base_dark = [14.0_f32, 22.0, 46.0];
        for y in 0..sz {
            for x in 0..sz {
                let u = x as f32 / sz as f32;
                let v = y as f32 / sz as f32;
                let diag = (u * 0.65 + (1.0 - v) * 0.55).clamp(0.0, 1.0);
                let grad_t = diag * 0.72;
                let mut r = base_dark[0] * (1.0 - grad_t) + ac[0] * grad_t;
                let mut g = base_dark[1] * (1.0 - grad_t) + ac[1] * grad_t;
                let mut b = base_dark[2] * (1.0 - grad_t) + ac[2] * grad_t;

                // Subtle diagonal anime speed stripes
                let stripe_coord = u * 16.0 - v * 12.0;
                let band = (stripe_coord.fract() - 0.5).abs();
                if band < 0.08 {
                    let boost = 24.0;
                    r += boost;
                    g += boost;
                    b += boost;
                }
                // Crisp outer dark rim vignette
                let edge_dist = x.min(sz - 1 - x).min(y).min(sz - 1 - y);
                if edge_dist < 4 {
                    r *= 0.45;
                    g *= 0.45;
                    b *= 0.45;
                }
                let bg = Rgba([
                    r.round().clamp(0.0, 255.0) as u8,
                    g.round().clamp(0.0, 255.0) as u8,
                    b.round().clamp(0.0, 255.0) as u8,
                    255,
                ]);
                out.put_pixel(x, y, blend_over(bg, *hero_fg.get_pixel(x, y)));
            }
        }
        out.save(portraits_dir.join(format!("{}.png", spec.key)))
            .expect("save hd portrait");
    }
}

pub(super) fn bake_anime_ui_assets(out_dir: &Path) {
    let portraits_hd = out_dir.join("ui").join("portraits_hd");
    let icons_dir = out_dir.join("ui").join("icons");
    fs::create_dir_all(&portraits_hd).expect("create portraits_hd dir");
    fs::create_dir_all(&icons_dir).expect("create ui/icons dir");

    bake_anime_portraits_hd(&portraits_hd);
    bake_anime_stat_icons(&icons_dir);

    let emblems_img = image::ImageReader::open(RAW_EMBLEMS_PATH)
        .unwrap_or_else(|e| panic!("failed to open {}: {}", RAW_EMBLEMS_PATH, e))
        .with_guessed_format()
        .expect("guess emblems format")
        .decode()
        .expect("decode emblems sheet")
        .to_rgba8();

    for (col, row, fname) in [
        (0_u32, 0_u32, "cat_strike.png"),
        (3, 2, "cat_rush.png"),
        (2, 0, "cat_ranged.png"),
        (3, 1, "cat_defense.png"),
        (0, 2, "cat_tempo.png"),
        (1, 2, "cat_coach.png"),
    ] {
        extract_cell_emblem(&emblems_img, col, row, &icons_dir.join(fname));
    }
}

