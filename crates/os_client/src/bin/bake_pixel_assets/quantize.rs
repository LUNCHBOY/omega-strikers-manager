#[allow(unused_imports)]
use super::*;

pub(super) fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let delta = max - min;
    let h = if delta < 1e-5 {
        0.0
    } else if (max - rf).abs() < 1e-5 {
        60.0 * (((gf - bf) / delta).rem_euclid(6.0))
    } else if (max - gf).abs() < 1e-5 {
        60.0 * (((bf - rf) / delta) + 2.0)
    } else {
        60.0 * (((rf - gf) / delta) + 4.0)
    };
    let s = if max < 1e-5 { 0.0 } else { delta / max };
    (h, s, max)
}

pub(super) fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let c = v * s;
    let x = c * (1.0 - (((h / 60.0).rem_euclid(2.0)) - 1.0).abs());
    let m = v - c;
    let (r1, g1, b1) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    [
        ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

pub(super) fn quantize_anime_hsv(p: Rgba<u8>, v_steps: f32, s_steps: f32) -> Rgba<u8> {
    if p[3] < 128 {
        return TRANSPARENT;
    }
    let (h, s, v) = rgb_to_hsv(p[0], p[1], p[2]);
    let s_boost = if s > 0.12 { (s * 1.04).min(1.0) } else { s };
    let sq = ((s_boost * s_steps).round() / s_steps).clamp(0.0, 1.0);
    let vq = ((v * v_steps).round() / v_steps).clamp(0.0, 1.0);
    let [r, g, b] = hsv_to_rgb(h, sq, vq);
    Rgba([r, g, b, 255])
}

pub(super) fn normalize_pose_to_128(src: &RgbaImage, kind: PoseKind) -> Option<RgbaImage> {
    let (w, h) = src.dimensions();
    let mut min_x = w;
    let mut max_x = 0;
    let mut min_y = h;
    let mut max_y = 0;
    let mut opaque_count = 0usize;

    for y in 0..h {
        for x in 0..w {
            if src.get_pixel(x, y)[3] >= 128 {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
                opaque_count += 1;
            }
        }
    }
    if opaque_count < ((w * h) as usize / 200).max(24) || max_x <= min_x || max_y <= min_y {
        return None;
    }

    let cw = (max_x - min_x + 1) as f32;
    let ch = (max_y - min_y + 1) as f32;
    let (scale, off_x_mode, anchor_y) = match kind {
        PoseKind::Standing => {
            let s = (94.0 / ch).min(110.0 / cw);
            (s, 0, 114_u32)
        }
        PoseKind::Attack => {
            let s = (90.0 / ch).min(114.0 / cw);
            (s, 1, 114_u32)
        }
        PoseKind::Dash {
            compact_roll,
            airborne,
        } => {
            let bx = if compact_roll { 74.0 } else { 88.0 };
            let s = (bx / ch).min(104.0 / cw);
            (s, 0, if airborne { 107 } else { 112 })
        }
        PoseKind::Ko => {
            let s = (102.0 / cw).min(68.0 / ch);
            (s, 2, 115_u32)
        }
    };

    let dst_w = (cw * scale).round().clamp(16.0, 118.0) as u32;
    let dst_h = (ch * scale).round().clamp(16.0, 108.0) as u32;
    let off_x = match off_x_mode {
        1 => (118_u32.saturating_sub(dst_w)) / 2,
        2 => (128_u32.saturating_sub(dst_w)) / 2,
        _ => (124_u32.saturating_sub(dst_w)) / 2,
    };
    let off_y = anchor_y.saturating_sub(dst_h);

    let mut out = RgbaImage::new(128, 128);
    for dy in 0..dst_h {
        for dx in 0..dst_w {
            let sx0 = min_x + ((dx as f32 / dst_w as f32) * cw) as u32;
            let sy0 = min_y + ((dy as f32 / dst_h as f32) * ch) as u32;
            let sx1 =
                (min_x + (((dx + 1) as f32 / dst_w as f32) * cw).ceil() as u32).min(max_x + 1);
            let sy1 =
                (min_y + (((dy + 1) as f32 / dst_h as f32) * ch).ceil() as u32).min(max_y + 1);

            let mut r_sum = 0u32;
            let mut g_sum = 0u32;
            let mut b_sum = 0u32;
            let mut cnt = 0u32;
            let mut total = 0u32;
            for sy in sy0..sy1.max(sy0 + 1) {
                for sx in sx0..sx1.max(sx0 + 1) {
                    total += 1;
                    let p = *src.get_pixel(sx.min(w - 1), sy.min(h - 1));
                    if p[3] >= 128 && !is_green_chroma(p) {
                        r_sum += p[0] as u32;
                        g_sum += p[1] as u32;
                        b_sum += p[2] as u32;
                        cnt += 1;
                    }
                }
            }
            if cnt * 2 >= total.max(1) && cnt > 0 {
                let avg = Rgba([
                    (r_sum / cnt) as u8,
                    (g_sum / cnt) as u8,
                    (b_sum / cnt) as u8,
                    255,
                ]);
                let px = off_x + dx;
                let py = off_y + dy;
                if px < 128 && py < 128 {
                    out.put_pixel(px, py, quantize_anime_hsv(avg, 20.0, 15.0));
                }
            }
        }
    }
    Some(out)
}

pub(super) fn procedural_chibi_fallback(spec: StrikerSpec) -> RgbaImage {
    let mut img = RgbaImage::new(128, 128);
    let cx = 64_i32;
    let fat = matches!(spec.key, "dubu" | "x");
    let body_r = if fat { 26 } else { 19 };
    for y in 26..62_i32 {
        for x in 42..86_i32 {
            let dx = x - cx;
            let dy = y - 44;
            if dx * dx + dy * dy <= 310 {
                img.put_pixel(
                    x as u32,
                    y as u32,
                    if y < 39 { spec.hair } else { spec.skin },
                );
            }
        }
    }
    for y in 60..98_i32 {
        for x in (cx - body_r)..=(cx + body_r) {
            if ((x - cx) * (x - cx)) as f32 / ((body_r * body_r) as f32)
                + ((y - 79) * (y - 79)) as f32 / 360.0
                <= 1.0
            {
                img.put_pixel(
                    x as u32,
                    y as u32,
                    if (y - 74).abs() < 5 {
                        spec.secondary
                    } else {
                        spec.accent
                    },
                );
            }
        }
    }
    img
}

pub(super) fn put_px(img: &mut RgbaImage, x: i32, y: i32, col: Rgba<u8>) {
    let (w, h) = img.dimensions();
    if x >= 0 && y >= 0 && (x as u32) < w && (y as u32) < h {
        img.put_pixel(x as u32, y as u32, col);
    }
}

pub(super) fn sample_128(base: &RgbaImage, sx: f32, sy: f32) -> Rgba<u8> {
    let ix = sx.round() as i32;
    let iy = sy.round() as i32;
    if ix >= 0 && iy >= 0 && (ix as u32) < 128 && (iy as u32) < 128 {
        *base.get_pixel(ix as u32, iy as u32)
    } else {
        TRANSPARENT
    }
}

pub(super) fn apply_outline(frame: &mut RgbaImage) {
    let src = frame.clone();
    let (w, h) = src.dimensions();
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            if src.get_pixel(x as u32, y as u32)[3] >= 128 {
                continue;
            }
            let touches_opaque = [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|&(dx, dy)| {
                let nx = x + dx;
                let ny = y + dy;
                nx >= 0
                    && ny >= 0
                    && (nx as u32) < w
                    && (ny as u32) < h
                    && src.get_pixel(nx as u32, ny as u32)[3] >= 128
            });
            if touches_opaque {
                frame.put_pixel(x as u32, y as u32, OUTLINE);
            }
        }
    }
}

pub(super) fn add_ground_shadow(frame: &mut RgbaImage, rx: i32, cy: i32) {
    let (w, h) = frame.dimensions();
    let cx = w as i32 / 2;
    let shadow = Rgba([10, 14, 24, 105]);
    for y in (cy - 5)..=(cy + 5) {
        for x in (cx - rx)..=(cx + rx) {
            let norm = ((x - cx) as f32 / rx.max(1) as f32).powi(2)
                + ((y - cy) as f32 / 5.0).powi(2);
            if norm <= 1.0 && x >= 0 && y >= 0 && (x as u32) < w && (y as u32) < h {
                if frame.get_pixel(x as u32, y as u32)[3] == 0 {
                    put_px(frame, x, y, shadow);
                }
            }
        }
    }
}

pub(super) fn copy_warped(frame: &mut RgbaImage, base: &RgbaImage, dx: f32, dy: f32, sy_scale: f32, lean_top: f32, y_foot: f32) {
    for y in 0..128_i32 {
        let src_y = y_foot - (y_foot - (y as f32 - dy)) / sy_scale;
        let t = ((y_foot - src_y) / 92.0).clamp(0.0, 1.0);
        let shear = lean_top * t;
        for x in 0..128_i32 {
            let p = sample_128(base, x as f32 - dx - shear, src_y);
            if p[3] >= 128 {
                put_px(frame, x, y, p);
            }
        }
    }
}

pub(super) struct PoseSet {
    pub(super) idle: RgbaImage,
    pub(super) run1: RgbaImage,
    pub(super) run2: RgbaImage,
    pub(super) dash: RgbaImage,
    pub(super) windup: RgbaImage,
    pub(super) attack: RgbaImage,
    pub(super) hit: RgbaImage,
    pub(super) ko: RgbaImage,
}

pub(super) fn open_raw_image(raw_dir: &Path, stem: &str) -> Option<image::DynamicImage> {
    for ext in ["png", "jpg", "jpeg", "webp"] {
        let p = raw_dir.join(format!("{}.{}", stem, ext));
        if p.exists() {
            if let Ok(img) = image::open(&p) {
                return Some(img);
            }
        }
    }
    None
}

pub(super) fn load_pose(raw_dir: &Path, key: &str, pose_name: &str, kind: PoseKind) -> Option<RgbaImage> {
    open_raw_image(raw_dir, &format!("{}_pose_{}", key, pose_name)).and_then(|dyn_img| {
        let mut rgba = dyn_img.to_rgba8();
        if key == "x" && pose_name == "run1" {
            rgba = image::imageops::flip_horizontal(&rgba);
        }
        strip_bg_flood_fill(&mut rgba);
        normalize_pose_to_128(&rgba, kind)
    })
}

pub(super) fn rotate_slump_ko(src: &RgbaImage) -> RgbaImage {
    let mut dst = RgbaImage::new(128, 128);
    for y in 0..128_i32 {
        for x in 0..128_i32 {
            let sx = (64.0 - (y as f32 - 71.0) * 1.12).round() as i32;
            let sy = (66.0 + (x as f32 - 64.0) * 1.12).round() as i32;
            if sx >= 0 && sx < 128 && sy >= 0 && sy < 128 {
                let p = *src.get_pixel(sx as u32, sy as u32);
                if p[3] >= 128 {
                    dst.put_pixel(x as u32, y as u32, p);
                }
            }
        }
    }
    dst
}


pub(super) const PIXEL_GEN_DIR: &str =
    r"C:\Users\daxan\.gemini\antigravity\brain\4ed017a3-a7df-453f-b5b3-ef4ccd8096e6";

pub(super) fn open_generated_rgba(filename: &str) -> RgbaImage {
    let p = Path::new(PIXEL_GEN_DIR).join(filename);
    image::ImageReader::open(&p)
        .unwrap_or_else(|e| panic!("failed to open generated image {:?}: {}", p, e))
        .with_guessed_format()
        .unwrap_or_else(|e| panic!("failed to guess format {:?}: {}", p, e))
        .decode()
        .unwrap_or_else(|e| panic!("failed to decode generated image {:?}: {}", p, e))
        .to_rgba8()
}

pub(super) fn is_near_white_bg(p: Rgba<u8>) -> bool {
    if p[3] < 24 {
        return true;
    }
    let max_c = p[0].max(p[1]).max(p[2]) as i32;
    let min_c = p[0].min(p[1]).min(p[2]) as i32;
    let sum = p[0] as i32 + p[1] as i32 + p[2] as i32;
    (min_c >= 208 && (max_c - min_c) <= 40) || (sum >= 675 && (max_c - min_c) <= 26)
}

pub(super) fn is_chroma_green_bg(p: Rgba<u8>) -> bool {
    if p[3] < 24 {
        return true;
    }
    let r = p[0] as i32;
    let g = p[1] as i32;
    let b = p[2] as i32;
    (g > 85 && (g - r) > 26 && (g - b) > 26)
        || (g > 115 && (g - r) > 18 && (g - b) > 18)
}

pub(super) fn strip_cell_perimeter_white(cell: &mut RgbaImage) {
    let (w, h) = cell.dimensions();
    if w == 0 || h == 0 {
        return;
    }
    let mut visited = vec![false; (w * h) as usize];
    let mut queue = VecDeque::new();
    for x in 0..w {
        for y in [0, h - 1] {
            let idx = (y * w + x) as usize;
            if !visited[idx] && is_near_white_bg(*cell.get_pixel(x, y)) {
                visited[idx] = true;
                queue.push_back((x, y));
            }
        }
    }
    for y in 0..h {
        for x in [0, w - 1] {
            let idx = (y * w + x) as usize;
            if !visited[idx] && is_near_white_bg(*cell.get_pixel(x, y)) {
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
            if nx < w && ny < h {
                let nidx = (ny * w + nx) as usize;
                if !visited[nidx] && is_near_white_bg(*cell.get_pixel(nx, ny)) {
                    visited[nidx] = true;
                    queue.push_back((nx, ny));
                }
            }
        }
    }
}

pub(super) fn strip_cell_chroma_green(cell: &mut RgbaImage) {
    let (w, h) = cell.dimensions();
    for y in 0..h {
        for x in 0..w {
            let mut p = *cell.get_pixel(x, y);
            if is_chroma_green_bg(p) {
                cell.put_pixel(x, y, TRANSPARENT);
            } else {
                let max_rb = p[0].max(p[2]);
                if p[1] > max_rb.saturating_add(10) {
                    p[1] = max_rb.saturating_add(6);
                    cell.put_pixel(x, y, p);
                }
            }
        }
    }
}

pub(super) fn strip_enclosed_paper_white(cell: &mut RgbaImage) {
    for p in cell.pixels_mut() {
        let min_c = p[0].min(p[1]).min(p[2]);
        let max_c = p[0].max(p[1]).max(p[2]);
        if p[3] >= 24 && min_c >= 243 && (max_c - min_c) <= 14 {
            *p = TRANSPARENT;
        }
    }
}

pub(super) fn find_row_components_x(sheet: &RgbaImage, y0: u32, y1: u32, expected: usize) -> Vec<(u32, u32)> {
    let w = sheet.width();
    let mut spans: Vec<(u32, u32)> = Vec::new();
    for x in 0..w {
        let mut has_ink = false;
        for y in y0..y1 {
            let p = *sheet.get_pixel(x, y);
            if p[0] < 236 || p[1] < 236 || p[2] < 236 {
                has_ink = true;
                break;
            }
        }
        if has_ink {
            if let Some(last) = spans.last_mut() {
                if x <= last.1 + 6 {
                    last.1 = x;
                    continue;
                }
            }
            spans.push((x, x));
        }
    }
    if spans.len() != expected {
        return (0..expected)
            .map(|i| {
                let cw = w as f32 / expected as f32;
                let a = (i as f32 * cw).round() as u32;
                let b = ((i + 1) as f32 * cw).round() as u32;
                (a, b.clamp(a + 1, w))
            })
            .collect();
    }
    let mut out = Vec::with_capacity(expected);
    for i in 0..expected {
        let lo = if i == 0 {
            0
        } else {
            (spans[i - 1].1 + spans[i].0) / 2
        };
        let hi = if i + 1 == expected {
            w
        } else {
            (spans[i].1 + spans[i + 1].0) / 2
        };
        out.push((lo, hi.clamp(lo + 1, w)));
    }
    out
}

pub(super) fn extract_raw_cell(
    sheet: &RgbaImage,
    cols: u32,
    rows: u32,
    col: u32,
    row: u32,
    inset_x_pct: f32,
    inset_y_pct: f32,
    chroma_green: bool,
) -> RgbaImage {
    let cw = sheet.width() as f32 / cols as f32;
    let ch = sheet.height() as f32 / rows as f32;
    let ix = (cw * inset_x_pct).round() as u32;
    let iy = (ch * inset_y_pct).round() as u32;
    let x0 = ((col as f32 * cw).round() as u32 + ix).min(sheet.width().saturating_sub(1));
    let y0 = ((row as f32 * ch).round() as u32 + iy).min(sheet.height().saturating_sub(1));
    let x1 = (((col + 1) as f32 * cw).round() as u32).saturating_sub(ix).clamp(x0 + 1, sheet.width());
    let y1 = (((row + 1) as f32 * ch).round() as u32).saturating_sub(iy).clamp(y0 + 1, sheet.height());
    let mut sub = image::imageops::crop_imm(sheet, x0, y0, x1 - x0, y1 - y0).to_image();
    if chroma_green {
        strip_cell_chroma_green(&mut sub);
    } else {
        strip_cell_perimeter_white(&mut sub);
    }
    sub
}

pub(super) fn quantize_cell_to_grid(
    src: &RgbaImage,
    grid_size: u32,
    target_span: u32,
    preserve_full_span: bool,
    monochrome_tint_pure: bool,
    add_outline: bool,
) -> RgbaImage {
    let (w, h) = src.dimensions();
    let (min_x, min_y, max_x, max_y) = if preserve_full_span {
        (0_u32, 0_u32, w.saturating_sub(1), h.saturating_sub(1))
    } else {
        let mut mx0 = w;
        let mut my0 = h;
        let mut mx1 = 0_u32;
        let mut my1 = 0_u32;
        for y in 0..h {
            for x in 0..w {
                if src.get_pixel(x, y)[3] >= 128 {
                    mx0 = mx0.min(x);
                    my0 = my0.min(y);
                    mx1 = mx1.max(x);
                    my1 = my1.max(y);
                }
            }
        }
        if mx1 <= mx0 || my1 <= my0 {
            return RgbaImage::new(grid_size, grid_size);
        }
        (mx0, my0, mx1, my1)
    };

    let bw = (max_x - min_x + 1) as f32;
    let bh = (max_y - min_y + 1) as f32;
    let (dst_w, dst_h, off_x, off_y) = if preserve_full_span {
        (grid_size, grid_size, 0_u32, 0_u32)
    } else {
        let scale = (target_span as f32 / bw.max(bh)).min(1.0);
        let dw = (bw * scale).round().clamp(4.0, target_span as f32) as u32;
        let dh = (bh * scale).round().clamp(4.0, target_span as f32) as u32;
        ((dw), (dh), (grid_size - dw) / 2, (grid_size - dh) / 2)
    };

    let mut out = RgbaImage::new(grid_size, grid_size);
    for pass_thresh in [40_u32, 20_u32] {
        let mut opaque_px = 0_u32;
        out = RgbaImage::new(grid_size, grid_size);
        for dy in 0..dst_h {
            for dx in 0..dst_w {
                let sx0 = min_x + ((dx as f32 / dst_w as f32) * bw) as u32;
                let sy0 = min_y + ((dy as f32 / dst_h as f32) * bh) as u32;
                let sx1 = (min_x + (((dx + 1) as f32 / dst_w as f32) * bw).ceil() as u32)
                    .clamp(sx0 + 1, max_x + 1);
                let sy1 = (min_y + (((dy + 1) as f32 / dst_h as f32) * bh).ceil() as u32)
                    .clamp(sy0 + 1, max_y + 1);

                let mut r_sum = 0_u32;
                let mut g_sum = 0_u32;
                let mut b_sum = 0_u32;
                let mut cnt = 0_u32;
                let mut total = 0_u32;
                let mut dark_cnt = 0_u32;
                let outline_lum_thresh = if monochrome_tint_pure { 72 } else { 34 };
                for sy in sy0..sy1 {
                    for sx in sx0..sx1 {
                        total += 1;
                        let p = *src.get_pixel(sx.min(w - 1), sy.min(h - 1));
                        if p[3] >= 128 {
                            cnt += 1;
                            let lum = (p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114) / 1000;
                            if lum < outline_lum_thresh {
                                dark_cnt += 1;
                            }
                            r_sum += p[0] as u32;
                            g_sum += p[1] as u32;
                            b_sum += p[2] as u32;
                        }
                    }
                }
                if cnt * 100 >= total.max(1) * pass_thresh && cnt > 0 {
                    let px = off_x + dx;
                    let py = off_y + dy;
                    if px >= grid_size || py >= grid_size {
                        continue;
                    }
                    let c = if dark_cnt * 2 >= cnt {
                        OUTLINE
                    } else {
                        let avg = Rgba([
                            (r_sum / cnt) as u8,
                            (g_sum / cnt) as u8,
                            (b_sum / cnt) as u8,
                            255,
                        ]);
                        if monochrome_tint_pure {
                            let lum = (avg[0] as u32 * 299 + avg[1] as u32 * 587 + avg[2] as u32 * 114) / 1000;
                            if lum >= 218 {
                                Rgba([255, 255, 255, 255])
                            } else if lum >= 165 {
                                Rgba([226, 236, 248, 255])
                            } else {
                                Rgba([176, 194, 220, 255])
                            }
                        } else {
                            quantize_anime_hsv(avg, 16.0, 12.0)
                        }
                    };
                    out.put_pixel(px, py, c);
                    opaque_px += 1;
                }
            }
        }
        if opaque_px >= 32 || pass_thresh == 20 {
            break;
        }
    }

    if add_outline {
        apply_outline(&mut out);
    }
    out
}

