use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};

use image::{Rgba, RgbaImage};

const OUTLINE: Rgba<u8> = Rgba([20, 18, 34, 255]);
const WHITE: Rgba<u8> = Rgba([248, 250, 255, 255]);
const TRANSPARENT: Rgba<u8> = Rgba([0, 0, 0, 0]);
const REFS_DIR: &str =
    r"C:\Users\daxan\.gemini\antigravity\brain\4ed017a3-a7df-453f-b5b3-ef4ccd8096e6\scratch\refs";

#[derive(Clone, Copy)]
struct StrikerSpec {
    key: &'static str,
    accent: Rgba<u8>,
    secondary: Rgba<u8>,
    hair: Rgba<u8>,
    skin: Rgba<u8>,
}

const STRIKERS: [StrikerSpec; 6] = [
    StrikerSpec {
        key: "juliette",
        accent: Rgba([238, 72, 58, 255]),
        secondary: Rgba([242, 245, 252, 255]),
        hair: Rgba([92, 42, 34, 255]),
        skin: Rgba([162, 114, 92, 255]),
    },
    StrikerSpec {
        key: "dubu",
        accent: Rgba([245, 138, 44, 255]),
        secondary: Rgba([248, 224, 152, 255]),
        hair: Rgba([246, 206, 98, 255]),
        skin: Rgba([248, 226, 178, 255]),
    },
    StrikerSpec {
        key: "kai",
        accent: Rgba([232, 58, 148, 255]),
        secondary: Rgba([44, 48, 92, 255]),
        hair: Rgba([34, 28, 38, 255]),
        skin: Rgba([244, 224, 218, 255]),
    },
    StrikerSpec {
        key: "estelle",
        accent: Rgba([82, 192, 250, 255]),
        secondary: Rgba([240, 246, 255, 255]),
        hair: Rgba([102, 168, 246, 255]),
        skin: Rgba([244, 216, 204, 255]),
    },
    StrikerSpec {
        key: "era",
        accent: Rgba([196, 78, 236, 255]),
        secondary: Rgba([242, 46, 138, 255]),
        hair: Rgba([168, 148, 228, 255]),
        skin: Rgba([246, 226, 224, 255]),
    },
    StrikerSpec {
        key: "x",
        accent: Rgba([228, 38, 108, 255]),
        secondary: Rgba([38, 34, 44, 255]),
        hair: Rgba([224, 28, 112, 255]),
        skin: Rgba([206, 152, 130, 255]),
    },
];

#[derive(Clone, Copy)]
enum PoseKind {
    Standing,
    Attack,
    Dash { compact_roll: bool, airborne: bool },
    Ko,
}

fn root_dir() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .and_then(|p| p.parent())
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

fn prep_clean_refs() {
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

fn color_dist(a: Rgba<u8>, b: Rgba<u8>) -> i32 {
    (a[0] as i32 - b[0] as i32).abs()
        + (a[1] as i32 - b[1] as i32).abs()
        + (a[2] as i32 - b[2] as i32).abs()
}

fn is_green_chroma(p: Rgba<u8>) -> bool {
    let r = p[0] as i32;
    let g = p[1] as i32;
    let b = p[2] as i32;
    g > 85 && (g - r) > 26 && (g - b) > 26
}

fn strip_bg_flood_fill(img: &mut RgbaImage) {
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

fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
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

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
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

fn quantize_anime_hsv(p: Rgba<u8>, v_steps: f32, s_steps: f32) -> Rgba<u8> {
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

fn normalize_pose_to_128(src: &RgbaImage, kind: PoseKind) -> Option<RgbaImage> {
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

fn procedural_chibi_fallback(spec: StrikerSpec) -> RgbaImage {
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

fn put_px(img: &mut RgbaImage, x: i32, y: i32, col: Rgba<u8>) {
    let (w, h) = img.dimensions();
    if x >= 0 && y >= 0 && (x as u32) < w && (y as u32) < h {
        img.put_pixel(x as u32, y as u32, col);
    }
}

fn sample_128(base: &RgbaImage, sx: f32, sy: f32) -> Rgba<u8> {
    let ix = sx.round() as i32;
    let iy = sy.round() as i32;
    if ix >= 0 && iy >= 0 && (ix as u32) < 128 && (iy as u32) < 128 {
        *base.get_pixel(ix as u32, iy as u32)
    } else {
        TRANSPARENT
    }
}

fn apply_outline(frame: &mut RgbaImage) {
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

fn add_ground_shadow(frame: &mut RgbaImage, rx: i32, cy: i32) {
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

fn copy_warped(frame: &mut RgbaImage, base: &RgbaImage, dx: f32, dy: f32, sy_scale: f32, lean_top: f32, y_foot: f32) {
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

struct PoseSet {
    idle: RgbaImage,
    run1: RgbaImage,
    run2: RgbaImage,
    dash: RgbaImage,
    windup: RgbaImage,
    attack: RgbaImage,
    hit: RgbaImage,
    ko: RgbaImage,
}

fn open_raw_image(raw_dir: &Path, stem: &str) -> Option<image::DynamicImage> {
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

fn load_pose(raw_dir: &Path, key: &str, pose_name: &str, kind: PoseKind) -> Option<RgbaImage> {
    open_raw_image(raw_dir, &format!("{}_pose_{}", key, pose_name)).and_then(|dyn_img| {
        let mut rgba = dyn_img.to_rgba8();
        if key == "x" && pose_name == "run1" {
            rgba = image::imageops::flip_horizontal(&rgba);
        }
        strip_bg_flood_fill(&mut rgba);
        normalize_pose_to_128(&rgba, kind)
    })
}

fn rotate_slump_ko(src: &RgbaImage) -> RgbaImage {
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

fn synthesize_frame(poses: &PoseSet, spec: StrikerSpec, row: u32, col: u32) -> RgbaImage {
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

fn build_striker_sheet(raw_dir: &Path, out_dir: &Path, spec: StrikerSpec) {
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

fn downsample_square_area(src: &RgbaImage, size: u32) -> RgbaImage {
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

fn build_portrait(raw_dir: &Path, out_dir: &Path, spec: StrikerSpec) {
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

fn blend_pixel(dst: Rgba<u8>, src: Rgba<u8>, t: f32) -> Rgba<u8> {
    let a = t.clamp(0.0, 1.0);
    Rgba([
        ((dst[0] as f32) * (1.0 - a) + (src[0] as f32) * a).round() as u8,
        ((dst[1] as f32) * (1.0 - a) + (src[1] as f32) * a).round() as u8,
        ((dst[2] as f32) * (1.0 - a) + (src[2] as f32) * a).round() as u8,
        255,
    ])
}

fn build_ahten_pitch(_raw_dir: &Path, out_dir: &Path) {
    // 1:1 Elevated Neo-Shibuya Rooftop Stadium Platform (1600x900) with KO Force-Rails & Abyss Drop-Off
    let pw = 1600_u32;
    let ph = 900_u32;
    let mut pitch = RgbaImage::new(pw, ph);

    let abyss = Rgba([8, 10, 16, 255]);
    let abyss_dot = Rgba([16, 21, 33, 255]);
    let skirt_bg = Rgba([18, 23, 35, 255]);
    let skirt_rib = Rgba([28, 35, 52, 255]);

    let turf_a = Rgba([24, 30, 44, 255]);
    let turf_b = Rgba([29, 36, 52, 255]);
    let cobalt_box = Rgba([24, 48, 86, 255]);
    let cobalt_dot = Rgba([32, 64, 114, 255]);
    let crimson_box = Rgba([68, 26, 48, 255]);
    let crimson_dot = Rgba([94, 34, 64, 255]);

    let chalk = Rgba([214, 224, 240, 255]);
    let chalk_sub = Rgba([52, 64, 92, 255]);
    let gold_ring = Rgba([255, 214, 36, 255]);

    let parapet_dark = Rgba([30, 37, 54, 255]);
    let parapet_bevel = Rgba([46, 56, 78, 255]);
    let sumi_ink = Rgba([10, 12, 18, 255]);
    let ko_rail = Rgba([255, 24, 76, 255]);
    let ko_rail_core = Rgba([255, 130, 160, 255]);
    let pylon_silver = Rgba([226, 232, 246, 255]);

    let home_pocket = Rgba([12, 22, 42, 255]);
    let home_chevron = Rgba([18, 56, 104, 255]);
    let home_beam = Rgba([0, 216, 255, 255]);

    let rival_pocket = Rgba([38, 12, 24, 255]);
    let rival_chevron = Rgba([96, 20, 44, 255]);
    let rival_beam = Rgba([255, 24, 76, 255]);

    let cx = pw as i32 / 2;
    let cy = ph as i32 / 2;
    let goal_half_px = ((175.0 / 450.0) * (ph as f32 * 0.5)).round() as i32; // ~350px

    let left_court = 28_i32;
    let right_court = pw as i32 - 28;
    let top_court = 24_i32;
    let bot_court = ph as i32 - 34;

    for y in 0..ph as i32 {
        for x in 0..pw as i32 {
            let in_goal_y = (y - cy).abs() <= goal_half_px;
            let on_stage_x = x >= left_court && x < right_court;
            let on_stage_y = y >= top_court && y < bot_court;
            let in_court = on_stage_x && on_stage_y;

            let mut c = if !in_court {
                // Bottom 2.5D architectural platform cliff skirt
                if on_stage_x && y >= bot_court && y < ph as i32 - 10 {
                    if (x - left_court) % 96 < 8 {
                        skirt_rib
                    } else if y == bot_court || y == ph as i32 - 11 {
                        sumi_ink
                    } else {
                        skirt_bg
                    }
                } else if in_goal_y && y >= top_court && y < bot_court {
                    // Recessed Goal Pockets
                    let u = x - if x < cx { 0 } else { right_court };
                    let chev = ((u.abs() + (y - cy).abs()) / 12) % 2 == 0;
                    if x < left_court {
                        if x >= left_court - 4 {
                            home_beam
                        } else if x >= left_court - 7 {
                            sumi_ink
                        } else if chev {
                            home_chevron
                        } else {
                            home_pocket
                        }
                    } else if x < right_court + 4 {
                        rival_beam
                    } else if x < right_court + 7 {
                        sumi_ink
                    } else if chev {
                        rival_chevron
                    } else {
                        rival_pocket
                    }
                } else {
                    // Abyss drop-off with subtle 45° Ben-Day halftone dots
                    let rx = x + y;
                    let ry = x - y;
                    if (rx.rem_euclid(14) < 3) && (ry.rem_euclid(14) < 3) {
                        abyss_dot
                    } else {
                        abyss
                    }
                }
            } else {
                // Court Turf & Goal Boxes
                let in_left_box = x <= 296 && (190..=710).contains(&y);
                let in_right_box = x >= pw as i32 - 297 && (190..=710).contains(&y);
                let dot_45 = ((x + y).rem_euclid(10) < 2) && ((x - y).rem_euclid(10) < 2);

                if in_left_box {
                    if x <= 124 && (290..=610).contains(&y) && dot_45 {
                        cobalt_dot
                    } else {
                        cobalt_box
                    }
                } else if in_right_box {
                    if x >= pw as i32 - 125 && (290..=610).contains(&y) && dot_45 {
                        crimson_dot
                    } else {
                        crimson_box
                    }
                } else if ((x / 80) % 2) == 0 {
                    turf_a
                } else {
                    turf_b
                }
            };

            if in_court {
                // Smooth court markings
                let dx = (x - cx) as f32;
                let dy = (y - cy) as f32;
                let dist = (dx * dx + dy * dy).sqrt();

                // Center line
                if (x - cx).abs() <= 1 && y >= top_court + 10 && y < bot_court - 10 {
                    c = chalk;
                }

                // Penalty boxes
                let on_lbox = ((x == 295 || x == 296) && (190..=710).contains(&y))
                    || ((y == 190 || y == 191 || y == 709 || y == 710) && (left_court..=296).contains(&x));
                let on_rbox = ((x == pw as i32 - 297 || x == pw as i32 - 296) && (190..=710).contains(&y))
                    || ((y == 190 || y == 191 || y == 709 || y == 710)
                        && (pw as i32 - 297..right_court).contains(&x));
                let on_lcrease = ((x == 124 || x == 125) && (290..=610).contains(&y))
                    || ((y == 290 || y == 291 || y == 609 || y == 610) && (left_court..=125).contains(&x));
                let on_rcrease = ((x == pw as i32 - 126 || x == pw as i32 - 125) && (290..=610).contains(&y))
                    || ((y == 290 || y == 291 || y == 609 || y == 610)
                        && (pw as i32 - 126..right_court).contains(&x));
                if on_lbox || on_rbox {
                    c = chalk;
                } else if on_lcrease || on_rcrease {
                    c = chalk_sub;
                }

                // Inner touchline rectangle (clean inset border inside force rails)
                let tx0 = left_court + 10;
                let tx1 = right_court - 11;
                let ty0 = top_court + 10;
                let ty1 = bot_court - 11;
                let on_tx = (x == tx0 || x == tx0 + 1 || x == tx1 || x == tx1 - 1) && (ty0..=ty1).contains(&y);
                let on_ty = (y == ty0 || y == ty0 + 1 || y == ty1 || y == ty1 - 1) && (tx0..=tx1).contains(&x);
                if on_tx || on_ty {
                    c = chalk;
                }

                // Anti-aliased Center Circle (r = 132) + Gold Core Ring (r = 40)
                let ring_d = (dist - 132.0).abs();
                if ring_d < 2.2 {
                    let cov = (2.2 - ring_d).clamp(0.0, 1.0);
                    c = blend_pixel(c, chalk, cov);
                }
                let gold_d = (dist - 40.0).abs();
                if gold_d < 2.1 {
                    let cov = (2.1 - gold_d).clamp(0.0, 1.0);
                    c = blend_pixel(c, gold_ring, cov);
                }

                // 45° diamond ticks at N/S/E/W compass points of center circle
                for (px, py) in [(cx, cy - 132), (cx, cy + 132), (cx - 132, cy), (cx + 132, cy)] {
                    let md = (x - px).abs() + (y - py).abs();
                    if md <= 5 {
                        c = gold_ring;
                    } else if md <= 7 {
                        c = sumi_ink;
                    }
                }
            }

            // Perimeter Architectural Stadium Parapet + Psycho-Crimson KO Force-Rails
            let in_top_parapet = on_stage_x && y >= top_court - 10 && y < top_court + 3;
            let in_bot_parapet = on_stage_x && y >= bot_court - 3 && y < bot_court + 8;
            let in_left_parapet = on_stage_y && !in_goal_y && x >= left_court - 10 && x < left_court + 3;
            let in_right_parapet = on_stage_y && !in_goal_y && x >= right_court - 3 && x < right_court + 10;

            if in_top_parapet || in_bot_parapet || in_left_parapet || in_right_parapet {
                let is_inner_rail = (in_top_parapet && y >= top_court && y < top_court + 3)
                    || (in_bot_parapet && y >= bot_court - 3 && y < bot_court)
                    || (in_left_parapet && x >= left_court && x < left_court + 3)
                    || (in_right_parapet && x >= right_court - 3 && x < right_court);
                let is_core_line = (in_top_parapet && y == top_court + 1)
                    || (in_bot_parapet && y == bot_court - 2)
                    || (in_left_parapet && x == left_court + 1)
                    || (in_right_parapet && x == right_court - 2);
                let is_ink_seam = (in_top_parapet && y == top_court - 1)
                    || (in_bot_parapet && y == bot_court)
                    || (in_left_parapet && x == left_court - 1)
                    || (in_right_parapet && x == right_court);
                let is_bevel = (in_top_parapet && y <= top_court - 7)
                    || (in_bot_parapet && y >= bot_court + 5)
                    || (in_left_parapet && x <= left_court - 7)
                    || (in_right_parapet && x >= right_court + 7);

                if is_core_line {
                    c = ko_rail_core;
                } else if is_inner_rail {
                    c = ko_rail;
                } else if is_ink_seam {
                    c = sumi_ink;
                } else if is_bevel {
                    c = parapet_bevel;
                } else {
                    c = parapet_dark;
                }
            }

            // Clean Metallic Emitter Pylons along the KO rails & at goalposts
            let on_h_rail = y == top_court - 3 || y == bot_court + 3;
            let on_v_rail = x == left_court - 3 || x == right_court + 3;
            if on_h_rail && on_stage_x {
                for node_x in (left_court + 160..right_court - 80).step_by(220) {
                    if (x - node_x).abs() <= 4 {
                        c = pylon_silver;
                    }
                }
            }
            if on_v_rail && on_stage_y {
                for post_y in [cy - goal_half_px - 4, cy + goal_half_px + 4] {
                    if (y - post_y).abs() <= 5 {
                        c = if x < cx { home_beam } else { rival_beam };
                    }
                }
            }

            pitch.put_pixel(x as u32, y as u32, c);
        }
    }

    pitch
        .save(out_dir.join("arena").join("ahten_pitch.png"))
        .expect("save ahten pitch");
}

fn build_core_sheet(out_dir: &Path) {
    // Canonical 512x512 Omega Strikers Core sheet (4 state rows x 4 spin columns @ 128x128)
    let mut core_sheet = RgbaImage::new(512, 512);
    let (cx, cy) = (64.0_f32, 62.5_f32);

    for row in 0..4_u32 {
        let (rim_hi, rim_mid, bevel_side, torus_base, torus_ribbon, torus_deep, has_fins) =
            match row {
                0 => (
                    Rgba([255, 232, 102, 255]),
                    Rgba([248, 182, 28, 255]),
                    Rgba([172, 102, 18, 255]),
                    Rgba([255, 234, 38, 255]),
                    Rgba([255, 253, 168, 255]),
                    Rgba([242, 192, 16, 255]),
                    false,
                ),
                1 => (
                    Rgba([255, 224, 92, 255]),
                    Rgba([255, 156, 28, 255]),
                    Rgba([168, 68, 18, 255]),
                    Rgba([255, 142, 26, 255]),
                    Rgba([255, 240, 112, 255]),
                    Rgba([232, 88, 18, 255]),
                    true,
                ),
                2 => (
                    Rgba([255, 228, 104, 255]),
                    Rgba([255, 176, 48, 255]),
                    Rgba([176, 78, 52, 255]),
                    Rgba([255, 96, 146, 255]),
                    Rgba([255, 198, 224, 255]),
                    Rgba([226, 56, 114, 255]),
                    true,
                ),
                _ => (
                    Rgba([255, 234, 118, 255]),
                    Rgba([246, 192, 48, 255]),
                    Rgba([44, 112, 148, 255]),
                    Rgba([58, 216, 255, 255]),
                    Rgba([216, 252, 255, 255]),
                    Rgba([28, 156, 224, 255]),
                    true,
                ),
            };

        for col in 0..4_u32 {
            let mut cell = RgbaImage::new(128, 128);
            let rot = (col as f32) * std::f32::consts::FRAC_PI_2;

            for y in 0..128_i32 {
                for x in 0..128_i32 {
                    let dx = x as f32 - cx;
                    let dy = y as f32 - cy;
                    let d = (dx * dx + dy * dy).sqrt();
                    let ang = dy.atan2(dx);

                    // 1. Lower 3D cylindrical side bevel underneath the top rim
                    if d > 40.0 {
                        let dy_bev = y as f32 - (cy + 4.0);
                        let d_bev = (dx * dx + dy_bev * dy_bev).sqrt();
                        if d_bev <= 39.8 && y as f32 > cy + 2.0 {
                            put_px(&mut cell, x, y, bevel_side);
                        }
                    }

                    // 2. Two sleek tangential swept-back golden aero crescent fins
                    if has_fins && d > 40.0 && d <= 47.2 {
                        for fin_idx in 0..2 {
                            let base_a = rot + 0.35 + (fin_idx as f32) * std::f32::consts::PI;
                            let da = (ang - base_a).sin().atan2((ang - base_a).cos());
                            let t = (da + 0.45) / 0.90;
                            if (0.0..=1.0).contains(&t) {
                                let r_fin = 40.0 + 6.8 * (1.0 - t) * (t * 3.2).min(1.0);
                                if d <= r_fin {
                                    let fc = if d > r_fin - 1.6 || t < 0.16 {
                                        rim_hi
                                    } else {
                                        rim_mid
                                    };
                                    put_px(&mut cell, x, y, fc);
                                }
                            }
                        }
                        continue;
                    }

                    if d > 40.0 {
                        continue;
                    }

                    // 3. Outer golden casing rim
                    if d > 35.5 {
                        put_px(&mut cell, x, y, if dx + dy < -6.0 { rim_hi } else { rim_mid });
                    } else if d > 21.0 {
                        // 4. Luminous swirling energy torus (spiral vortex ribbons, no dark wheel spokes)
                        let swirl = (ang * 3.0 - d * 0.22 + rot).sin();
                        let highlight = dx + dy < -18.0 && d > 29.0 && d < 34.0;
                        let tc = if swirl > 0.38 || highlight {
                            torus_ribbon
                        } else if swirl < -0.45 {
                            torus_deep
                        } else {
                            torus_base
                        };
                        put_px(&mut cell, x, y, tc);
                    } else if d > 15.2 {
                        // 5. Brushed silver metallic inner collar + crisp 1px dark seams
                        let mc = if d > 19.8 {
                            Rgba([48, 42, 52, 255])
                        } else if d <= 16.4 {
                            Rgba([34, 30, 38, 255])
                        } else if dx + dy < -5.0 {
                            Rgba([232, 238, 246, 255])
                        } else if dx + dy > 8.0 {
                            Rgba([138, 146, 162, 255])
                        } else {
                            Rgba([190, 198, 210, 255])
                        };
                        put_px(&mut cell, x, y, mc);
                    } else {
                        // 6. Deep obsidian-black recessed center well
                        let mut wc = if dx + dy < -4.0 {
                            Rgba([22, 20, 26, 255])
                        } else {
                            Rgba([32, 28, 34, 255])
                        };

                        // Subtle 3-way trisector seam across obsidian core
                        if d <= 14.2 && d > 2.0 {
                            for k in 0..3 {
                                let ak = -std::f32::consts::FRAC_PI_2
                                    + (k as f32) * 2.094_395
                                    + rot * 0.15;
                                let dir_x = ak.cos();
                                let dir_y = ak.sin();
                                let along = dx * dir_x + dy * dir_y;
                                let perp = (dx * (-dir_y) + dy * dir_x).abs();
                                if along > 0.0 && perp < 0.85 {
                                    wc = if row == 3 {
                                        Rgba([62, 128, 156, 255])
                                    } else {
                                        Rgba([48, 46, 58, 255])
                                    };
                                }
                            }
                        }

                        // Row-specific inner core energy signatures
                        if row == 1 && d > 9.0 && d < 12.5 && dx > 2.0 && dy > 2.0 {
                            wc = Rgba([255, 214, 78, 255]);
                        } else if row == 2 && dy.abs() <= 11.5 {
                            let x_crack = (dy * 0.48 + (col as f32) * 1.35).sin() * 3.0
                                + (dy * 1.35).sin() * 1.1;
                            let dist_crack = (dx - x_crack).abs();
                            if dist_crack < 0.78 {
                                wc = Rgba([255, 196, 255, 255]);
                            } else if dist_crack < 1.65 {
                                wc = Rgba([206, 78, 255, 255]);
                            }
                        } else if row == 3 && d < 5.0 && (dx.abs() < 1.15 || dy.abs() < 1.15) {
                            wc = Rgba([170, 248, 255, 255]);
                        }

                        put_px(&mut cell, x, y, wc);
                    }
                }
            }

            apply_outline(&mut cell);
            image::imageops::overlay(&mut core_sheet, &cell, (col * 128) as i64, (row * 128) as i64);
        }
    }

    core_sheet
        .save(out_dir.join("sprites").join("core_sheet.png"))
        .expect("save core sheet");
}

fn build_barrier_sheet(out_dir: &Path) {
    // 3. Pixel-Art Barrier Sheet (384x128 = 3 frames x 128x128, baked at crisp 64x64 -> 2x Nearest)
    let mut barrier_sheet = RgbaImage::new(384, 128);
    for f in 0..3_u32 {
        let mut cell64 = RgbaImage::new(64, 64);
        let (rim, rim_hi, fill, core) = match f {
            0 => (
                Rgba([0, 174, 232, 255]),
                Rgba([140, 238, 255, 255]),
                Rgba([28, 88, 168, 215]),
                Rgba([230, 248, 255, 255]),
            ),
            1 => (
                Rgba([238, 44, 86, 255]),
                Rgba([255, 162, 188, 255]),
                Rgba([158, 34, 66, 215]),
                Rgba([255, 228, 236, 255]),
            ),
            _ => (
                Rgba([72, 82, 98, 185]),
                Rgba([112, 124, 146, 185]),
                Rgba([42, 48, 58, 95]),
                Rgba([130, 142, 160, 155]),
            ),
        };
        let r = if f < 2 { 25.0_f32 } else { 19.0_f32 };
        for y in 0..64_i32 {
            for x in 0..64_i32 {
                let ax = (x - 32).abs() as f32;
                let ay = (y - 32).abs() as f32;
                let hex = (ax * 0.866 + ay * 0.5).max(ay);
                if hex <= r {
                    let inner_hex = ((ax * 0.866 + ay * 0.5).max(ay) - r * 0.56).abs() < 1.1;
                    let c = if hex >= r - 2.3 {
                        if x + y < 56 { rim_hi } else { rim }
                    } else if f < 2 && (inner_hex || (x - y).abs() % 7 == 0) {
                        Rgba([core[0], core[1], core[2], 150])
                    } else {
                        fill
                    };
                    put_px(&mut cell64, x, y, c);
                }
            }
        }
        // Metallic top & bottom projector pylons
        for py in [6_i32, 55_i32] {
            for y in py..(py + 3) {
                for x in 28..=36 {
                    put_px(&mut cell64, x, y, Rgba([44, 52, 74, 255]));
                }
            }
            for x in 30..=34 {
                put_px(&mut cell64, x, py + 1, core);
            }
        }
        apply_outline(&mut cell64);
        let cell128 = image::imageops::resize(&cell64, 128, 128, image::imageops::FilterType::Nearest);
        image::imageops::overlay(&mut barrier_sheet, &cell128, (f * 128) as i64, 0);
    }
    barrier_sheet
        .save(out_dir.join("sprites").join("barrier_sheet.png"))
        .expect("save barrier sheet");
}

fn alpha_blend_px(img: &mut RgbaImage, x: u32, y: u32, src: Rgba<u8>) {
    if src[3] == 0 {
        return;
    }
    let (w, h) = img.dimensions();
    if x >= w || y >= h {
        return;
    }
    if src[3] == 255 {
        img.put_pixel(x, y, src);
        return;
    }
    let dst = *img.get_pixel(x, y);
    let sa = src[3] as f32 / 255.0;
    let da = dst[3] as f32 / 255.0;
    let oa = sa + da * (1.0 - sa);
    if oa < 1e-4 {
        return;
    }
    let blend = |sc: u8, dc: u8| -> u8 {
        (((sc as f32 * sa) + (dc as f32 * da * (1.0 - sa))) / oa)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    img.put_pixel(
        x,
        y,
        Rgba([
            blend(src[0], dst[0]),
            blend(src[1], dst[1]),
            blend(src[2], dst[2]),
            (oa * 255.0).round().clamp(0.0, 255.0) as u8,
        ]),
    );
}

fn smoothstep_aa(edge: f32, d: f32, feather: f32) -> f32 {
    ((edge + feather - d) / (2.0 * feather)).clamp(0.0, 1.0)
}

/// Canonical Omega Strikers Power Orb pad (`1024x256`, 4 frames @ `256x256`):
/// glowing neon-emerald outer ring, recessed dark floor pad, crisp 4-pointed star emblem.
fn build_omega_orb_sheet(out_dir: &Path) {
    let mut sheet = RgbaImage::new(1024, 256);
    for f in 0..4_u32 {
        let mut cell = RgbaImage::new(256, 256);
        let phase = (f as f32) * std::f32::consts::FRAC_PI_2;
        let pulse = 1.0 + 0.035 * phase.sin();
        let outer_r = 90.0 * pulse;
        let ring_in = 69.0 * pulse;
        let star_r = 46.0 * (1.0 + 0.05 * phase.cos());

        for y in 0..256_u32 {
            for x in 0..256_u32 {
                let dx = x as f32 - 128.0;
                let dy = y as f32 - 128.0;
                let d = (dx * dx + dy * dy).sqrt();
                let ang = dy.atan2(dx);

                // Soft outer emerald ambient halo
                if d <= outer_r + 16.0 && d > outer_r - 2.0 {
                    let h = (1.0 - (d - outer_r + 2.0) / 18.0).clamp(0.0, 1.0);
                    alpha_blend_px(
                        &mut cell,
                        x,
                        y,
                        Rgba([28, 240, 138, (h * h * 85.0) as u8]),
                    );
                }

                // Main disc & notched neon-emerald outer ring
                if d <= outer_r + 1.5 {
                    let cov = smoothstep_aa(outer_r, d, 1.4);
                    let ink = Rgba([12, 18, 28, (cov * 245.0) as u8]);
                    let inner_pad = if d < ring_in - 5.0 {
                        let center_glow = (1.0 - d / ring_in).clamp(0.0, 1.0);
                        Rgba([
                            (16.0 + center_glow * 24.0) as u8,
                            (34.0 + center_glow * 104.0) as u8,
                            (44.0 + center_glow * 70.0) as u8,
                            (cov * 230.0) as u8,
                        ])
                    } else if d < ring_in {
                        Rgba([10, 74, 52, (cov * 240.0) as u8])
                    } else if d < outer_r - 4.0 {
                        let sweep = ((ang - phase).cos() * 0.5 + 0.5).powf(2.0);
                        let is_notch = (ang - phase).cos().abs() > 0.96 && d < outer_r - 7.0;
                        if is_notch {
                            Rgba([14, 156, 92, (cov * 255.0) as u8])
                        } else {
                            Rgba([
                                (28.0 + sweep * 124.0).min(255.0) as u8,
                                (226.0 + sweep * 29.0).min(255.0) as u8,
                                (132.0 + sweep * 86.0).min(255.0) as u8,
                                (cov * 255.0) as u8,
                            ])
                        }
                    } else {
                        ink
                    };
                    alpha_blend_px(&mut cell, x, y, inner_pad);
                }

                // Sharp 4-pointed Omega Strikers Power Orb star emblem
                let ax = dx.abs();
                let ay = dy.abs();
                let u = ax + ay;
                let s_dist = if ax.max(ay) <= star_r {
                    let pinch = 0.24 * star_r;
                    let arm = ((ax / pinch).min(1.0) * (ay / pinch).min(1.0)).powf(0.45);
                    let r_eff = u * (0.48 + 0.85 * arm);
                    r_eff
                } else {
                    999.0
                };
                let star_edge = star_r * 0.58;
                if s_dist <= star_edge + 2.2 {
                    let cov = smoothstep_aa(star_edge + 1.8, s_dist, 1.2);
                    let col = if s_dist <= star_edge * 0.52 {
                        Rgba([250, 255, 232, (cov * 255.0) as u8])
                    } else if s_dist <= star_edge * 0.84 {
                        Rgba([198, 255, 134, (cov * 255.0) as u8])
                    } else {
                        Rgba([18, 92, 62, (cov * 245.0) as u8])
                    };
                    alpha_blend_px(&mut cell, x, y, col);
                }
            }
        }

        image::imageops::overlay(&mut sheet, &cell, (f * 256) as i64, 0);
    }

    sheet
        .save(out_dir.join("sprites").join("orb_sheet.png"))
        .expect("save omega orb sheet");
}

fn render_tofu_steamer_cell(opponent: bool) -> RgbaImage {
    let mut cell = RgbaImage::new(256, 256);
    let (cx, cy) = (128.0_f32, 122.0_f32);
    let outer_r = 92.0_f32;
    let rim_in = 70.0_f32;

    let (rim_hi, rim_mid, wall_col, trim_col, broth_edge, broth_core) = if !opponent {
        (
            Rgba([198, 146, 86, 255]),
            Rgba([146, 98, 52, 255]),
            Rgba([62, 42, 32, 255]),
            Rgba([56, 212, 255, 255]),
            Rgba([218, 162, 74, 255]),
            Rgba([248, 214, 132, 255]),
        )
    } else {
        (
            Rgba([172, 92, 82, 255]),
            Rgba([116, 52, 48, 255]),
            Rgba([52, 28, 32, 255]),
            Rgba([255, 68, 112, 255]),
            Rgba([212, 128, 72, 255]),
            Rgba([246, 186, 118, 255]),
        )
    };

    for y in 0..256_u32 {
        for x in 0..256_u32 {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let d = (dx * dx + dy * dy).sqrt();

            // 1. Lower 2.5D cylindrical bamboo steamer wall + ink rim
            let d_wall = (dx * dx + (y as f32 - (cy + 11.0)).powi(2)).sqrt();
            if d_wall <= outer_r + 2.0 && y as f32 >= cy + 2.0 {
                let cov = smoothstep_aa(outer_r + 0.5, d_wall, 1.3);
                let c = if d_wall > outer_r - 4.0 {
                    Rgba([16, 14, 22, (cov * 255.0) as u8])
                } else {
                    Rgba([wall_col[0], wall_col[1], wall_col[2], (cov * 255.0) as u8])
                };
                alpha_blend_px(&mut cell, x, y, c);
            }

            // 2. Top circular steamer rim & creamy broth soup pool
            if d <= outer_r + 1.5 {
                let cov = smoothstep_aa(outer_r, d, 1.3);
                let col = if d >= outer_r - 4.2 {
                    Rgba([16, 14, 22, (cov * 255.0) as u8])
                } else if d >= outer_r - 9.0 {
                    // Dark charcoal outer band around wooden steamer
                    Rgba([38, 42, 54, (cov * 255.0) as u8])
                } else if d >= rim_in + 3.0 {
                    // Warm cedar steamer wood with radial wood stave lines
                    let ang = dy.atan2(dx);
                    let stave = ((ang * 6.0).sin().abs() < 0.08) as i32;
                    let base = if stave == 1 {
                        wall_col
                    } else if dx + dy < -12.0 {
                        rim_hi
                    } else {
                        rim_mid
                    };
                    Rgba([base[0], base[1], base[2], (cov * 255.0) as u8])
                } else if d >= rim_in - 3.5 {
                    Rgba([18, 16, 26, (cov * 255.0) as u8])
                } else {
                    let t = (1.0 - d / rim_in).clamp(0.0, 1.0);
                    Rgba([
                        (broth_edge[0] as f32 * (1.0 - t) + broth_core[0] as f32 * t) as u8,
                        (broth_edge[1] as f32 * (1.0 - t) + broth_core[1] as f32 * t) as u8,
                        (broth_edge[2] as f32 * (1.0 - t) + broth_core[2] as f32 * t) as u8,
                        (cov * 255.0) as u8,
                    ])
                };
                alpha_blend_px(&mut cell, x, y, col);
            }
        }
    }

    // 3. Team-accent bamboo handle tabs at N/S/E/W rim points
    for &(hx, hy) in &[
        (cx - 82.0, cy),
        (cx + 82.0, cy),
        (cx, cy - 82.0),
        (cx, cy + 82.0),
    ] {
        for y in 0..256_u32 {
            for x in 0..256_u32 {
                let d = ((x as f32 - hx).powi(2) + (y as f32 - hy).powi(2)).sqrt();
                if d <= 9.5 {
                    let c = if d > 6.5 {
                        Rgba([16, 14, 22, 255])
                    } else if d < 3.5 {
                        trim_col
                    } else {
                        Rgba([228, 234, 246, 255])
                    };
                    alpha_blend_px(&mut cell, x, y, c);
                }
            }
        }
    }

    // 4. Three plump creamy white tofu blocks floating inside the pot + chopped green scallions
    let cubes: [(f32, f32, f32, f32); 3] = [
        (cx - 26.0, cy - 16.0, 22.0, -0.22),
        (cx + 24.0, cy - 12.0, 20.0, 0.28),
        (cx - 2.0, cy + 22.0, 23.0, 0.12),
    ];
    for (tcx, tcy, half, rot) in cubes {
        let (cr, sr) = (rot.cos(), rot.sin());
        for y in (tcy as i32 - 34)..=(tcy as i32 + 34) {
            for x in (tcx as i32 - 34)..=(tcx as i32 + 34) {
                if x < 0 || y < 0 || x >= 256 || y >= 256 {
                    continue;
                }
                let rx = x as f32 - tcx;
                let ry = y as f32 - tcy;
                let lx = rx * cr + ry * sr;
                let ly = -rx * sr + ry * cr;
                let sd = lx.abs().max(ly.abs());
                if sd <= half + 3.0 {
                    let cov = smoothstep_aa(half + 2.0, sd, 1.1);
                    let col = if sd >= half - 1.0 {
                        Rgba([28, 24, 34, (cov * 255.0) as u8])
                    } else if ly > half * 0.35 || lx > half * 0.45 {
                        Rgba([218, 206, 174, (cov * 255.0) as u8])
                    } else if ly < -half * 0.35 {
                        Rgba([255, 254, 248, (cov * 255.0) as u8])
                    } else {
                        Rgba([248, 242, 222, (cov * 255.0) as u8])
                    };
                    alpha_blend_px(&mut cell, x as u32, y as u32, col);
                }
            }
        }
    }

    // Small green scallion garnish specks
    for &(sx, sy) in &[
        (cx + 2.0, cy - 4.0),
        (cx + 12.0, cy + 8.0),
        (cx - 16.0, cy + 8.0),
    ] {
        for y in (sy as i32 - 7)..=(sy as i32 + 7) {
            for x in (sx as i32 - 7)..=(sx as i32 + 7) {
                if x < 0 || y < 0 || x >= 256 || y >= 256 {
                    continue;
                }
                let d = ((x as f32 - sx).powi(2) + (y as f32 - sy).powi(2)).sqrt();
                if d <= 5.5 {
                    let c = if d > 3.8 {
                        Rgba([22, 68, 34, 255])
                    } else {
                        Rgba([98, 206, 88, 255])
                    };
                    alpha_blend_px(&mut cell, x as u32, y as u32, c);
                }
            }
        }
    }

    cell
}

/// Replaces creation_sheet.png cells 0 & 1 (`512x256` left half) with Omega Strikers tofu steamer pots
/// while preserving cells 2 & 3 (Dubu's steaming soup & spicy ramen bowls).
fn patch_omega_creations(out_dir: &Path) {
    let path = out_dir.join("sprites").join("creation_sheet.png");
    let mut sheet = if let Ok(reader) = image::ImageReader::open(&path) {
        if let Ok(decoded) = reader.with_guessed_format().and_then(|r| r.decode().map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))) {
            decoded.to_rgba8()
        } else {
            RgbaImage::new(1024, 256)
        }
    } else {
        RgbaImage::new(1024, 256)
    };
    if sheet.dimensions() != (1024, 256) {
        panic!("Expected creation_sheet.png to be 1024x256, got {:?}", sheet.dimensions());
    }
    // Clear only cells 0 & 1 (left 512x256) so cells 2 & 3 remain untouched
    for y in 0..256 {
        for x in 0..512 {
            sheet.put_pixel(x, y, TRANSPARENT);
        }
    }
    image::imageops::overlay(&mut sheet, &render_tofu_steamer_cell(false), 0, 0);
    image::imageops::overlay(&mut sheet, &render_tofu_steamer_cell(true), 256, 0);
    sheet.save(&path).expect("save patched creation sheet");
}

fn build_prop_and_ui_sheets(out_dir: &Path) {
    // 1. Canonical Core Sheet (512x512 = 4x4 grid @ 128x128)
    build_core_sheet(out_dir);

    // 2. Power Orb Sheet (256x64 = 4 frames x 64x64)
    let mut orb_sheet = RgbaImage::new(256, 64);
    for f in 0..4_u32 {
        let mut cell = RgbaImage::new(64, 64);
        let rad = 16.0 + if f % 2 == 1 { 1.5 } else { 0.0 };
        for y in 0..64_i32 {
            for x in 0..64_i32 {
                let dx = x - 32;
                let dy = y - 32;
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                if d <= rad {
                    let spec = dx < -3 && dy < -3 && d < 12.0;
                    let c = if d < 6.0 || spec {
                        Rgba([232, 255, 244, 255])
                    } else if d < 11.5 {
                        Rgba([46, 228, 158, 255])
                    } else {
                        Rgba([16, 148, 108, 255])
                    };
                    put_px(&mut cell, x, y, c);
                }
            }
        }
        apply_outline(&mut cell);
        for m in 0..3 {
            let a = (f as f32) * std::f32::consts::FRAC_PI_2 + (m as f32) * 2.094;
            let mx = 32 + (a.cos() * 23.0).round() as i32;
            let my = 32 + (a.sin() * 23.0).round() as i32;
            put_px(&mut cell, mx, my, WHITE);
            put_px(&mut cell, mx + 1, my, Rgba([120, 255, 198, 255]));
        }
        image::imageops::overlay(&mut orb_sheet, &cell, (f * 64) as i64, 0);
    }
    orb_sheet
        .save(out_dir.join("sprites").join("orb_sheet.png"))
        .expect("save orb sheet");

    // 3. Barrier Sheet (384x128 = 3 frames x 128x128)
    build_barrier_sheet(out_dir);

    // 4. Creation & Tofu Dish Sheet (512x128 = 4 frames x 128x128)
    // 0: Dubu Tofu/Bamboo Wall, 1: Rival Crystal Pillar, 2: Tofu Ramen Bowl, 3: Spicy Wildfire Ramen
    let mut creation_sheet = RgbaImage::new(512, 128);
    // Frame 0: Tofu & Bamboo Barrier Block
    {
        let mut cell = RgbaImage::new(128, 128);
        for y in 26..102_i32 {
            for x in 26..102_i32 {
                let rim = x < 34 || x >= 94 || y < 34 || y >= 94;
                let col = if rim {
                    if (x + y) % 10 < 2 {
                        Rgba([92, 146, 56, 255])
                    } else {
                        Rgba([144, 198, 86, 255])
                    }
                } else if y < 44 {
                    Rgba([252, 246, 224, 255])
                } else {
                    Rgba([232, 220, 186, 255])
                };
                put_px(&mut cell, x, y, col);
            }
        }
        // Cute Tofu face emblem
        for &(fx, fy) in &[(52, 60), (53, 60), (52, 61), (75, 60), (76, 60), (75, 61), (62, 69), (63, 70), (64, 70), (65, 69)] {
            put_px(&mut cell, fx, fy, OUTLINE);
        }
        apply_outline(&mut cell);
        image::imageops::overlay(&mut creation_sheet, &cell, 0, 0);
    }
    // Frame 1: Rival Faceted Energy Pillar
    {
        let mut cell = RgbaImage::new(128, 128);
        for y in 22..106_i32 {
            for x in 22..106_i32 {
                let d = (x - 64).abs() + (y - 64).abs();
                if d <= 44 {
                    let c = if d > 35 {
                        Rgba([252, 118, 84, 255])
                    } else if (x - y).abs() < 6 {
                        Rgba([255, 240, 190, 255])
                    } else {
                        Rgba([232, 162, 58, 255])
                    };
                    put_px(&mut cell, x, y, c);
                }
            }
        }
        apply_outline(&mut cell);
        image::imageops::overlay(&mut creation_sheet, &cell, 128, 0);
    }
    // Frames 2 & 3: Steaming Tofu Ramen Bowl & Spicy Wildfire Ramen Bowl
    for (idx, spicy) in [(2_u32, false), (3_u32, true)] {
        let mut cell = RgbaImage::new(128, 128);
        let bowl_outer = Rgba([38, 54, 92, 255]);
        let bowl_rim = if spicy {
            Rgba([238, 72, 52, 255])
        } else {
            Rgba([88, 188, 242, 255])
        };
        let broth = if spicy {
            Rgba([232, 74, 34, 255])
        } else {
            Rgba([238, 186, 84, 255])
        };
        for y in 22..108_i32 {
            for x in 20..108_i32 {
                let d = (((x - 64) * (x - 64) + (y - 66) * (y - 66)) as f32).sqrt();
                if d <= 40.0 {
                    let c = if d > 35.0 {
                        bowl_outer
                    } else if d > 30.0 {
                        bowl_rim
                    } else {
                        broth
                    };
                    put_px(&mut cell, x, y, c);
                }
            }
        }
        // Soft tofu cubes + green scallions + narutomaki spiral
        for (tx, ty) in [(48, 58), (68, 52), (56, 74)] {
            for y in ty..(ty + 11) {
                for x in tx..(tx + 12) {
                    put_px(
                        &mut cell,
                        x,
                        y,
                        if y == ty { WHITE } else { Rgba([244, 236, 206, 255]) },
                    );
                }
            }
        }
        // Rising steam / wildfire wisps
        let wisp = if spicy {
            Rgba([255, 138, 48, 235])
        } else {
            Rgba([244, 250, 255, 210])
        };
        for sx in [48_i32, 64, 80] {
            for dy in 0..14_i32 {
                let wx = sx + if (dy / 4) % 2 == 0 { 1 } else { -1 };
                put_px(&mut cell, wx, 34 - dy, wisp);
                put_px(&mut cell, wx + 1, 34 - dy, wisp);
            }
        }
        apply_outline(&mut cell);
        image::imageops::overlay(&mut creation_sheet, &cell, (idx * 128) as i64, 0);
    }
    creation_sheet
        .save(out_dir.join("sprites").join("creation_sheet.png"))
        .expect("save creation sheet");

    // 5. Crisp Transparent-Center 9-Slice Pixel UI Frames (48x48, 12px border corners)
    for (fname, rim_col, inner_col) in [
        (
            "card_frame_9slice.png",
            Rgba([240, 246, 255, 240]),
            Rgba([148, 178, 226, 110]),
        ),
        (
            "panel_frame_9slice.png",
            Rgba([210, 224, 248, 225]),
            Rgba([120, 152, 204, 90]),
        ),
    ] {
        let mut ui = RgbaImage::new(48, 48);
        for y in 0..48_u32 {
            for x in 0..48_u32 {
                let d = x.min(47 - x).min(y).min(47 - y);
                let corner_cut = (x < 2 && y < 2)
                    || (x > 45 && y < 2)
                    || (x < 2 && y > 45)
                    || (x > 45 && y > 45);
                if corner_cut {
                    continue;
                }
                let in_corner_bracket = (x < 9 || x > 38) && (y < 9 || y > 38) && d < 5;
                if d < 2 {
                    ui.put_pixel(x, y, OUTLINE);
                } else if d == 2 || in_corner_bracket {
                    ui.put_pixel(x, y, rim_col);
                } else if d == 3 {
                    ui.put_pixel(x, y, inner_col);
                }
                // Interior d >= 4 remains TRANSPARENT so cards show dark slate UI styling cleanly!
            }
        }
        ui.save(out_dir.join("ui").join(fname))
            .expect("save 9slice frame");
    }
}

const RAW_EMBLEMS_PATH: &str =
    r"C:\Users\daxan\.gemini\antigravity\brain\4ed017a3-a7df-453f-b5b3-ef4ccd8096e6\vfx_emblems_raw_1795767518339.jpg";

fn blend_over(dst: Rgba<u8>, src: Rgba<u8>) -> Rgba<u8> {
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
fn sd_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let pax = px - ax;
    let pay = py - ay;
    let bax = bx - ax;
    let bay = by - ay;
    let denom = (bax * bax + bay * bay).max(1e-5);
    let h = ((pax * bax + pay * bay) / denom).clamp(0.0, 1.0);
    ((pax - bax * h).powi(2) + (pay - bay * h).powi(2)).sqrt()
}

fn sd_polygon(px: f32, py: f32, pts: &[(f32, f32)]) -> f32 {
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

fn render_cel_sdf_icon<F>(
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

fn bake_anime_stat_icons(icons_dir: &Path) {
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

fn sd_box(px: f32, py: f32, hx: f32, hy: f32) -> f32 {
    let dx = px.abs() - hx;
    let dy = py.abs() - hy;
    let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
    let inside = dx.max(dy).min(0.0);
    outside + inside
}

fn sd_capsule(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32, r: f32) -> f32 {
    sd_segment(px, py, ax, ay, bx, by) - r
}

fn bake_status_icons(icons_dir: &Path) {
    fs::create_dir_all(icons_dir).expect("create icons dir");

    // Dark chamfered badge backing so stacked icons pop crisply against arena floor & HP bar
    {
        let hi = 288_u32;
        let mut canvas = RgbaImage::new(hi, hi);
        let badge_pts = vec![
            (-0.62, -0.84),
            (0.62, -0.84),
            (0.84, -0.62),
            (0.84, 0.62),
            (0.62, 0.84),
            (-0.62, 0.84),
            (-0.84, 0.62),
            (-0.84, -0.62),
        ];
        for y in 0..hi {
            for x in 0..hi {
                let nx = (x as f32 + 0.5) / hi as f32 * 2.0 - 1.0;
                let ny = (y as f32 + 0.5) / hi as f32 * 2.0 - 1.0;
                let d = sd_polygon(nx, ny, &badge_pts);
                if d > 0.08 {
                    continue;
                }
                let outer_cov = (1.0 - ((d - 0.065) / 0.015).clamp(0.0, 1.0)).clamp(0.0, 1.0);
                let rim_mix = (1.0 - ((d + 0.045) / 0.018).clamp(0.0, 1.0)).clamp(0.0, 1.0);
                let inner_fill = [18_u8, 22, 38];
                let rim_col = [58_u8, 72, 108];
                let r = (rim_col[0] as f32 * (1.0 - rim_mix) + inner_fill[0] as f32 * rim_mix) as u8;
                let g = (rim_col[1] as f32 * (1.0 - rim_mix) + inner_fill[1] as f32 * rim_mix) as u8;
                let b = (rim_col[2] as f32 * (1.0 - rim_mix) + inner_fill[2] as f32 * rim_mix) as u8;
                canvas.put_pixel(
                    x,
                    y,
                    Rgba([r, g, b, (outer_cov * 238.0).round().clamp(0.0, 255.0) as u8]),
                );
            }
        }
        image::imageops::resize(&canvas, 96, 96, image::imageops::FilterType::Lanczos3)
            .save(icons_dir.join("status_slot_bg.png"))
            .expect("save status_slot_bg");
    }

    let save = |slug: &str, img: RgbaImage| {
        img.save(icons_dir.join(format!("status_{}.png", slug)))
            .unwrap_or_else(|e| panic!("save status_{}: {}", slug, e));
    };

    // Staggered: twin crooked dizziness stars + shock arc
    let star_pts = |cx: f32, cy: f32, r_out: f32, r_in: f32| -> Vec<(f32, f32)> {
        (0..10)
            .map(|i| {
                let ang = (i as f32) * std::f32::consts::PI / 5.0 - std::f32::consts::FRAC_PI_2;
                let r = if i % 2 == 0 { r_out } else { r_in };
                (cx + ang.cos() * r, cy + ang.sin() * r)
            })
            .collect()
    };
    let s1 = star_pts(-0.30, -0.18, 0.44, 0.18);
    let s2 = star_pts(0.34, 0.24, 0.36, 0.15);
    save(
        "staggered",
        render_cel_sdf_icon(
            |x, y| {
                let ring = ((x * x / 0.55 + (y + 0.1) * (y + 0.1) / 0.12).sqrt() - 1.0).abs() * 0.12 - 0.04;
                sd_polygon(x, y, &s1).min(sd_polygon(x, y, &s2)).min(ring)
            },
            [255, 232, 74],
            [236, 122, 24],
            [255, 252, 218],
        ),
    );

    // Evading: twin ghost slip chevrons
    let ev1 = vec![(-0.74, -0.58), (-0.30, -0.58), (0.14, 0.0), (-0.30, 0.58), (-0.74, 0.58), (-0.30, 0.0)];
    let ev2 = vec![(-0.08, -0.58), (0.36, -0.58), (0.80, 0.0), (0.36, 0.58), (-0.08, 0.58), (0.36, 0.0)];
    save(
        "evading",
        render_cel_sdf_icon(
            |x, y| sd_polygon(x, y, &ev1).min(sd_polygon(x, y, &ev2)),
            [176, 252, 255],
            [38, 172, 242],
            [244, 255, 255],
        ),
    );

    // Haste: forward triple-feathered wind arrow
    let haste_pts = vec![
        (-0.76, -0.22), (0.04, -0.22), (-0.10, -0.62), (0.80, 0.0), (-0.10, 0.62), (0.04, 0.22), (-0.76, 0.22),
    ];
    save(
        "haste",
        render_cel_sdf_icon(
            |x, y| sd_polygon(x, y, &haste_pts),
            [156, 255, 214],
            [18, 198, 146],
            [236, 255, 246],
        ),
    );

    // Slowed: heavy downward anchor/weight
    let slow_pts = vec![
        (-0.22, -0.74), (0.22, -0.74), (0.22, -0.26), (0.64, -0.26), (0.76, 0.68), (-0.76, 0.68), (-0.64, -0.26), (-0.22, -0.26),
    ];
    save(
        "slowed",
        render_cel_sdf_icon(
            |x, y| sd_polygon(x, y, &slow_pts),
            [202, 162, 255],
            [102, 46, 208],
            [242, 224, 255],
        ),
    );

    // Shielded: crisp Aegis crest
    let sh_pts = vec![(0.0, -0.78), (0.70, -0.46), (0.58, 0.28), (0.0, 0.80), (-0.58, 0.28), (-0.70, -0.46)];
    save(
        "shielded",
        render_cel_sdf_icon(
            |x, y| sd_polygon(x, y, &sh_pts),
            [176, 242, 255],
            [40, 148, 238],
            [240, 254, 255],
        ),
    );

    // Marked: sniper reticle ring + 4 ticks
    save(
        "marked",
        render_cel_sdf_icon(
            |x, y| {
                let r = (x * x + y * y).sqrt();
                let ring = (r - 0.52).abs() - 0.085;
                let t1 = sd_capsule(x, y, 0.0, -0.82, 0.0, -0.34, 0.075);
                let t2 = sd_capsule(x, y, 0.0, 0.34, 0.0, 0.82, 0.075);
                let t3 = sd_capsule(x, y, -0.82, 0.0, -0.34, 0.0, 0.075);
                let t4 = sd_capsule(x, y, 0.34, 0.0, 0.82, 0.0, 0.075);
                let dot = r - 0.16;
                ring.min(t1).min(t2).min(t3).min(t4).min(dot)
            },
            [255, 138, 132],
            [216, 32, 56],
            [255, 226, 224],
        ),
    );

    // Empowered: upward golden power chevron-sword
    let emp_pts = vec![
        (0.0, -0.82), (0.56, -0.14), (0.24, -0.14), (0.24, 0.76), (-0.24, 0.76), (-0.24, -0.14), (-0.56, -0.14),
    ];
    save(
        "empowered",
        render_cel_sdf_icon(
            |x, y| sd_polygon(x, y, &emp_pts),
            [255, 242, 118],
            [244, 138, 24],
            [255, 254, 220],
        ),
    );

    // Supercharged: jagged triple crown burst
    let sup_pts = vec![
        (-0.74, 0.56), (-0.74, -0.34), (-0.34, 0.06), (0.0, -0.74), (0.34, 0.06), (0.74, -0.34), (0.74, 0.56),
    ];
    save(
        "supercharged",
        render_cel_sdf_icon(
            |x, y| sd_polygon(x, y, &sup_pts),
            [255, 198, 255],
            [228, 38, 164],
            [255, 242, 255],
        ),
    );

    // Burn: dynamic roaring flame tongue
    let flame_pts = vec![
        (0.02, -0.82),
        (0.46, -0.26),
        (0.68, 0.20),
        (0.46, 0.68),
        (0.0, 0.80),
        (-0.50, 0.64),
        (-0.66, 0.14),
        (-0.34, -0.32),
        (-0.18, -0.12),
    ];
    save(
        "burn",
        render_cel_sdf_icon(
            |x, y| sd_polygon(x, y, &flame_pts),
            [255, 218, 66],
            [238, 56, 22],
            [255, 248, 206],
        ),
    );

    // Wildfire Aura: swirling blazing ember vortex
    let wf_l = vec![(-0.68, 0.36), (-0.54, -0.46), (-0.12, -0.12), (-0.24, 0.64)];
    let wf_c = vec![(-0.14, 0.66), (-0.08, -0.78), (0.32, -0.22), (0.20, 0.68)];
    let wf_r = vec![(0.32, 0.64), (0.42, -0.42), (0.74, 0.06), (0.62, 0.52)];
    save(
        "wildfire_aura",
        render_cel_sdf_icon(
            |x, y| sd_polygon(x, y, &wf_l).min(sd_polygon(x, y, &wf_c)).min(sd_polygon(x, y, &wf_r)),
            [255, 186, 62],
            [212, 34, 24],
            [255, 242, 196],
        ),
    );

    // Dodge Charges: sleek ice-cyan diamond plume
    let dc_pts = vec![(0.0, -0.80), (0.58, -0.10), (0.0, 0.80), (-0.58, -0.10)];
    save(
        "dodge_charges",
        render_cel_sdf_icon(
            |x, y| {
                let d1 = sd_polygon(x - 0.12, y, &dc_pts);
                let d2 = sd_polygon(x + 0.24, y, &dc_pts);
                d1.min(d2 + 0.08)
            },
            [208, 248, 255],
            [48, 174, 244],
            [246, 255, 255],
        ),
    );

    // Core Dynamo: orbital plasma sphere + lightning fins
    save(
        "core_dynamo",
        render_cel_sdf_icon(
            |x, y| {
                let r = (x * x + y * y).sqrt();
                let core = r - 0.36;
                let ring = ((x * 0.72 + y * 0.68).powi(2) / 0.64 + (-x * 0.68 + y * 0.72).powi(2) / 0.14).sqrt() - 1.0;
                core.min(ring * 0.14 - 0.03)
            },
            [188, 255, 255],
            [32, 178, 255],
            [246, 255, 255],
        ),
    );

    // Chill: sharp frosted icicle shard
    let chill_pts = vec![(0.0, -0.82), (0.48, -0.14), (0.18, 0.80), (-0.18, 0.80), (-0.48, -0.14)];
    save(
        "chill",
        render_cel_sdf_icon(
            |x, y| sd_polygon(x, y, &chill_pts),
            [212, 250, 255],
            [78, 188, 246],
            [246, 255, 255],
        ),
    );

    // Frozen: crisp 6-arm crystal snowflake
    save(
        "frozen",
        render_cel_sdf_icon(
            |x, y| {
                let a1 = sd_capsule(x, y, 0.0, -0.78, 0.0, 0.78, 0.095);
                let dx = 0.68;
                let dy = 0.39;
                let a2 = sd_capsule(x, y, -dx, -dy, dx, dy, 0.095);
                let a3 = sd_capsule(x, y, -dx, dy, dx, -dy, 0.095);
                a1.min(a2).min(a3)
            },
            [236, 255, 255],
            [56, 166, 238],
            [255, 255, 255],
        ),
    );

    // Shrunk: inward crushing violet triangles
    let sh_top = vec![(-0.56, -0.74), (0.56, -0.74), (0.0, -0.14)];
    let sh_bot = vec![(-0.56, 0.74), (0.56, 0.74), (0.0, 0.14)];
    save(
        "shrunk",
        render_cel_sdf_icon(
            |x, y| sd_polygon(x, y, &sh_top).min(sd_polygon(x, y, &sh_bot)),
            [238, 174, 255],
            [138, 46, 212],
            [252, 234, 255],
        ),
    );

    // Hexed: crescent curse eye
    save(
        "hexed",
        render_cel_sdf_icon(
            |x, y| {
                let c1 = (x * x + y * y).sqrt() - 0.68;
                let c2 = ((x - 0.34).powi(2) + (y + 0.14).powi(2)).sqrt() - 0.56;
                c1.max(-c2)
            },
            [255, 146, 236],
            [156, 26, 146],
            [255, 224, 250],
        ),
    );

    // Nemesis Marked: horned duel fang crest
    let nem_pts = vec![
        (-0.70, -0.74), (-0.28, -0.34), (0.28, -0.34), (0.70, -0.74), (0.56, 0.36), (0.0, 0.80), (-0.56, 0.36),
    ];
    save(
        "nemesis_marked",
        render_cel_sdf_icon(
            |x, y| sd_polygon(x, y, &nem_pts),
            [255, 152, 88],
            [212, 28, 48],
            [255, 228, 206],
        ),
    );

    // Unstoppable: heavy iron bastion tower
    let un_pts = vec![
        (-0.62, -0.74), (-0.26, -0.74), (-0.26, -0.50), (0.26, -0.50), (0.26, -0.74), (0.62, -0.74),
        (0.62, 0.50), (0.0, 0.82), (-0.62, 0.50),
    ];
    save(
        "unstoppable",
        render_cel_sdf_icon(
            |x, y| sd_polygon(x, y, &un_pts),
            [255, 224, 102],
            [212, 114, 24],
            [255, 250, 214],
        ),
    );

    // Roll Momentum: spiraling typhoon wheel
    let rm_pts = vec![
        (-0.10, -0.78), (0.76, -0.26), (0.44, 0.72), (-0.54, 0.72), (-0.76, -0.14), (0.0, 0.14),
    ];
    save(
        "roll_momentum",
        render_cel_sdf_icon(
            |x, y| sd_polygon(x, y, &rm_pts),
            [255, 208, 86],
            [226, 94, 26],
            [255, 244, 202],
        ),
    );

    // Tempo: crisp cyan-gold rhythm beat bars + peak note
    save(
        "tempo",
        render_cel_sdf_icon(
            |x, y| {
                let b1 = sd_box(x + 0.44, y - 0.16, 0.13, 0.52);
                let b2 = sd_box(x, y + 0.04, 0.13, 0.70);
                let b3 = sd_box(x - 0.44, y - 0.24, 0.13, 0.44);
                let bar = sd_capsule(x, y, -0.54, -0.52, 0.54, -0.76, 0.09);
                b1.min(b2).min(b3).min(bar)
            },
            [148, 248, 255],
            [255, 186, 36],
            [244, 255, 255],
        ),
    );

    // Counter Stance: crossed guard V-blades
    save(
        "counter_stance",
        render_cel_sdf_icon(
            |x, y| {
                let s1 = sd_capsule(x, y, -0.66, -0.62, 0.56, 0.62, 0.14);
                let s2 = sd_capsule(x, y, 0.66, -0.62, -0.56, 0.62, 0.14);
                s1.min(s2)
            },
            [255, 238, 128],
            [0, 192, 242],
            [255, 254, 230],
        ),
    );

    // Offense Stance: forward driving crimson-gold spearhead
    let off_pts = vec![
        (-0.68, -0.58), (0.78, 0.0), (-0.68, 0.58), (-0.34, 0.0),
    ];
    save(
        "offense_stance",
        render_cel_sdf_icon(
            |x, y| sd_polygon(x, y, &off_pts),
            [255, 158, 86],
            [226, 42, 42],
            [255, 236, 206],
        ),
    );

    // Defense Stance: grounded jade-teal octagonal guard slab
    let def_pts = vec![
        (-0.62, -0.58), (0.62, -0.58), (0.74, -0.18), (0.48, 0.72), (0.0, 0.84), (-0.48, 0.72), (-0.74, -0.18),
    ];
    save(
        "defense_stance",
        render_cel_sdf_icon(
            |x, y| sd_polygon(x, y, &def_pts),
            [138, 248, 214],
            [22, 152, 134],
            [236, 255, 248],
        ),
    );

    // Resonance: pulsing shock-core ring + inner bomb spark
    save(
        "resonance",
        render_cel_sdf_icon(
            |x, y| {
                let r = (x * x + y * y).sqrt();
                let outer = (r - 0.58).abs() - 0.10;
                let inner = r - 0.28;
                outer.min(inner)
            },
            [255, 222, 92],
            [236, 54, 34],
            [255, 248, 214],
        ),
    );

    // Grappled: interlocking clasp jaws
    let gl = vec![(-0.74, -0.54), (-0.06, -0.54), (0.14, 0.0), (-0.06, 0.54), (-0.74, 0.54), (-0.42, 0.0)];
    let gr = vec![(0.74, -0.54), (0.06, -0.54), (-0.14, 0.0), (0.06, 0.54), (0.74, 0.54), (0.42, 0.0)];
    save(
        "grappled",
        render_cel_sdf_icon(
            |x, y| sd_polygon(x, y, &gl).min(sd_polygon(x, y, &gr)),
            [168, 238, 222],
            [44, 140, 134],
            [238, 255, 250],
        ),
    );
}

fn extract_cell_emblem(sheet: &RgbaImage, col: u32, row: u32, out_path: &Path) {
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

fn bake_anime_portraits_hd(portraits_dir: &Path) {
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

fn bake_anime_ui_assets(out_dir: &Path) {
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

const PIXEL_GEN_DIR: &str =
    r"C:\Users\daxan\.gemini\antigravity\brain\4ed017a3-a7df-453f-b5b3-ef4ccd8096e6";

fn open_generated_rgba(filename: &str) -> RgbaImage {
    let p = Path::new(PIXEL_GEN_DIR).join(filename);
    image::ImageReader::open(&p)
        .unwrap_or_else(|e| panic!("failed to open generated image {:?}: {}", p, e))
        .with_guessed_format()
        .unwrap_or_else(|e| panic!("failed to guess format {:?}: {}", p, e))
        .decode()
        .unwrap_or_else(|e| panic!("failed to decode generated image {:?}: {}", p, e))
        .to_rgba8()
}

fn is_near_white_bg(p: Rgba<u8>) -> bool {
    if p[3] < 24 {
        return true;
    }
    let max_c = p[0].max(p[1]).max(p[2]) as i32;
    let min_c = p[0].min(p[1]).min(p[2]) as i32;
    let sum = p[0] as i32 + p[1] as i32 + p[2] as i32;
    (min_c >= 208 && (max_c - min_c) <= 40) || (sum >= 675 && (max_c - min_c) <= 26)
}

fn is_chroma_green_bg(p: Rgba<u8>) -> bool {
    if p[3] < 24 {
        return true;
    }
    let r = p[0] as i32;
    let g = p[1] as i32;
    let b = p[2] as i32;
    (g > 85 && (g - r) > 26 && (g - b) > 26)
        || (g > 115 && (g - r) > 18 && (g - b) > 18)
}

fn strip_cell_perimeter_white(cell: &mut RgbaImage) {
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

fn strip_cell_chroma_green(cell: &mut RgbaImage) {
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

fn strip_enclosed_paper_white(cell: &mut RgbaImage) {
    for p in cell.pixels_mut() {
        let min_c = p[0].min(p[1]).min(p[2]);
        let max_c = p[0].max(p[1]).max(p[2]);
        if p[3] >= 24 && min_c >= 243 && (max_c - min_c) <= 14 {
            *p = TRANSPARENT;
        }
    }
}

fn find_row_components_x(sheet: &RgbaImage, y0: u32, y1: u32, expected: usize) -> Vec<(u32, u32)> {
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

fn extract_raw_cell(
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

fn quantize_cell_to_grid(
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

fn emit_arena_layout_guide() {
    // Canonical 2x layout guide (1152x648 -> inner court [96..1056] x [54..594], matching STADIUM_PAD = 1.20)
    let gw = 1152_u32;
    let gh = 648_u32;
    let mut img = RgbaImage::new(gw, gh);
    let plaza = Rgba([226, 212, 184, 255]);
    let bezel = Rgba([38, 44, 62, 255]);
    let rail = Rgba([255, 146, 30, 255]);
    let turf = Rgba([26, 34, 52, 255]);
    let crease_l = Rgba([22, 48, 86, 255]);
    let crease_r = Rgba([72, 24, 52, 255]);
    let line = Rgba([188, 214, 242, 255]);
    let cyan_goal = Rgba([0, 216, 255, 255]);
    let pink_goal = Rgba([255, 36, 104, 255]);

    for y in 0..gh as i32 {
        for x in 0..gw as i32 {
            let in_court = (96..1056).contains(&x) && (54..594).contains(&y);
            let in_goal_y = (219..429).contains(&y);
            let c = if in_court {
                if (96..242).contains(&x) && (206..442).contains(&y) {
                    if x == 241 || y == 206 || y == 441 { line } else { crease_l }
                } else if (910..1056).contains(&x) && (206..442).contains(&y) {
                    if x == 910 || y == 206 || y == 441 { line } else { crease_r }
                } else if (x - 576).abs() <= 1 || ((((x - 576).pow(2) + (y - 324).pow(2)) as f32).sqrt() - 52.0).abs() < 1.8 {
                    line
                } else {
                    turf
                }
            } else if in_goal_y && (36..96).contains(&x) {
                cyan_goal
            } else if in_goal_y && (1056..1116).contains(&x) {
                pink_goal
            } else if (82..1070).contains(&x) && (40..608).contains(&y) {
                let on_rail = (y >= 46 && y < 54 && (96..1056).contains(&x))
                    || (y >= 594 && y < 602 && (96..1056).contains(&x))
                    || (x >= 88 && x < 96 && !in_goal_y && (54..594).contains(&y))
                    || (x >= 1056 && x < 1064 && !in_goal_y && (54..594).contains(&y));
                if on_rail { rail } else { bezel }
            } else {
                plaza
            };
            img.put_pixel(x as u32, y as u32, c);
        }
    }
    let guide_path = Path::new(REFS_DIR).join("ahten_layout_guide.png");
    img.save(&guide_path).expect("save ahten_layout_guide.png");
    println!("Saved strict orthographic guide {:?}", guide_path);
}

fn bake_pixel_arena_stadium(out_dir: &Path) {
    let raw = open_generated_rgba("ahten_city_pixel_arena_matched_v2_1795920011813.jpg");
    let (rw, rh) = raw.dimensions();

    // Auto-detect exact playable dark slate-navy court interior [cx0..cx1] x [cy0..cy1]
    let is_dark_turf = |p: Rgba<u8>| -> bool { p[0] < 65 && p[1] < 78 && p[2] < 105 };
    let probe_x = (rw * 3) / 5;
    let mid_y = rh / 2;
    let mut cy0 = 0_u32;
    for y in (4..mid_y).rev() {
        if !is_dark_turf(*raw.get_pixel(probe_x, y))
            && !is_dark_turf(*raw.get_pixel(probe_x, y - 1))
            && !is_dark_turf(*raw.get_pixel(probe_x, y - 2))
        {
            cy0 = y + 1;
            break;
        }
    }
    let mut cy1 = rh - 1;
    for y in mid_y..(rh - 3) {
        if !is_dark_turf(*raw.get_pixel(probe_x, y))
            && !is_dark_turf(*raw.get_pixel(probe_x, y + 1))
            && !is_dark_turf(*raw.get_pixel(probe_x, y + 2))
        {
            cy1 = y.saturating_sub(1);
            break;
        }
    }

    // Scan left/right starting off the center line (rw/2 - 48 and rw/2 + 48) at y above Goalie creases
    let probe_y = (cy0 + 60).min(rh / 4);
    let mut cx0 = 0_u32;
    for x in (4..(rw / 2).saturating_sub(48)).rev() {
        if !is_dark_turf(*raw.get_pixel(x, probe_y))
            && !is_dark_turf(*raw.get_pixel(x - 1, probe_y))
            && !is_dark_turf(*raw.get_pixel(x - 2, probe_y))
        {
            cx0 = x + 1;
            break;
        }
    }
    let mut cx1 = rw - 1;
    for x in ((rw / 2) + 48)..(rw - 3) {
        if !is_dark_turf(*raw.get_pixel(x, probe_y))
            && !is_dark_turf(*raw.get_pixel(x + 1, probe_y))
            && !is_dark_turf(*raw.get_pixel(x + 2, probe_y))
        {
            cx1 = x.saturating_sub(1);
            break;
        }
    }
    assert!(
        cx0 < rw / 4 && cx1 > (rw * 3) / 4 && cy0 < rh / 4 && cy1 > (rh * 3) / 4,
        "Invalid detected court interior ({}x{}): x=[{}..{}], y=[{}..{}]",
        rw,
        rh,
        cx0,
        cx1,
        cy0,
        cy1
    );
    println!(
        "Detected court interior in matched stadium ({}x{}): x=[{}..{}], y=[{}..{}]",
        rw, rh, cx0, cx1, cy0, cy1
    );

    // Canonical 576x324 pixel grid: inner court is [48..528] x [27..297] (480x270 = [-800..+800] x [-450..+450], STADIUM_PAD = 1.20)
    let gw = 576_u32;
    let gh = 324_u32;
    let map_axis = |dst_i: u32, dst_lo: u32, dst_hi: u32, dst_max: u32, src_lo: f32, src_hi: f32, src_max: f32| -> (f32, f32) {
        let map_pt = |t: f32| -> f32 {
            if t <= dst_lo as f32 {
                (t / dst_lo as f32) * src_lo
            } else if t <= dst_hi as f32 {
                src_lo + ((t - dst_lo as f32) / (dst_hi - dst_lo) as f32) * (src_hi - src_lo)
            } else {
                src_hi + ((t - dst_hi as f32) / (dst_max - dst_hi) as f32) * (src_max - src_hi)
            }
        };
        (map_pt(dst_i as f32), map_pt((dst_i + 1) as f32))
    };

    let mut grid = RgbaImage::new(gw, gh);
    for y in 0..gh {
        let (sy0_f, sy1_f) = map_axis(y, 27, 297, gh, cy0 as f32, cy1 as f32, rh as f32);
        let sy_mid = ((sy0_f + sy1_f) * 0.5).floor().clamp(0.0, (rh - 1) as f32) as u32;
        for x in 0..gw {
            let (sx0_f, sx1_f) = map_axis(x, 48, 528, gw, cx0 as f32, cx1 as f32, rw as f32);
            let sx_mid = ((sx0_f + sx1_f) * 0.5).floor().clamp(0.0, (rw - 1) as f32) as u32;
            let mut r_sum = 0_u32;
            let mut g_sum = 0_u32;
            let mut b_sum = 0_u32;
            let mut cnt = 0_u32;
            for oy in 0..=1_u32 {
                for ox in 0..=1_u32 {
                    let px = (sx_mid + ox).min(rw - 1);
                    let py = (sy_mid + oy).min(rh - 1);
                    let p = *raw.get_pixel(px, py);
                    r_sum += p[0] as u32;
                    g_sum += p[1] as u32;
                    b_sum += p[2] as u32;
                    cnt += 1;
                }
            }
            let avg = Rgba([
                (r_sum / cnt) as u8,
                (g_sum / cnt) as u8,
                (b_sum / cnt) as u8,
                255,
            ]);
            grid.put_pixel(x, y, quantize_anime_hsv(avg, 22.0, 16.0));
        }
    }

    // Stamp 1:1 gameplay-space court turf, KO force-rails, goals, creases, barrier sockets, orb pads & safe corners
    let arena_to_gx = |ax: f32| -> i32 { ((ax + 960.0) * 0.3).round() as i32 };
    let arena_to_gy = |ay: f32| -> i32 { ((540.0 - ay) * 0.3).round() as i32 };
    let put_g = |img: &mut RgbaImage, x: i32, y: i32, c: Rgba<u8>| {
        if x >= 0 && y >= 0 && (x as u32) < gw && (y as u32) < gh {
            img.put_pixel(x as u32, y as u32, c);
        }
    };

    let turf_base = Rgba([26, 33, 50, 255]);
    let turf_dot = Rgba([35, 45, 66, 255]);
    let crease_l_bg = Rgba([20, 44, 78, 255]);
    let crease_l_dot = Rgba([28, 58, 100, 255]);
    let crease_r_bg = Rgba([66, 22, 46, 255]);
    let crease_r_dot = Rgba([88, 30, 62, 255]);
    let line_white = Rgba([206, 224, 246, 255]);
    let crease_rim_l = Rgba([72, 164, 228, 255]);
    let crease_rim_r = Rgba([228, 72, 126, 255]);
    let rail_amber = Rgba([255, 148, 28, 255]);
    let rail_hot = Rgba([255, 220, 118, 255]);
    let bezel_dark = Rgba([34, 40, 58, 255]);
    let cyan_goal = Rgba([0, 214, 255, 255]);
    let cyan_deep = Rgba([10, 116, 178, 255]);
    let cyan_hot = Rgba([180, 248, 255, 255]);
    let pink_goal = Rgba([255, 34, 104, 255]);
    let pink_deep = Rgba([158, 20, 66, 255]);
    let pink_hot = Rgba([255, 188, 214, 255]);
    let gold_trim = Rgba([255, 206, 56, 255]);
    let orb_pad_rim = Rgba([44, 198, 142, 255]);
    let orb_pad_in = Rgba([16, 52, 54, 255]);

    let goal_gy0 = 109_i32; // y = +175
    let goal_gy1 = 215_i32; // y = -175
    let crease_gy0 = 103_i32; // y = +195
    let crease_gy1 = 221_i32; // y = -195
    let crease_lx1 = arena_to_gx(-556.0); // 121
    let crease_rx0 = arena_to_gx(556.0);  // 455

    // 1. Clean playable court [48..528) x [27..297) with Goalie creases, center line, center ring, clamp ticks
    for y in 27_i32..297 {
        for x in 48_i32..528 {
            let dot = (x % 6 == 0) && (y % 6 == 0);
            let in_l_crease = x < crease_lx1 && y >= crease_gy0 && y <= crease_gy1;
            let in_r_crease = x >= crease_rx0 && y >= crease_gy0 && y <= crease_gy1;

            let mut c = if in_l_crease {
                if dot { crease_l_dot } else { crease_l_bg }
            } else if in_r_crease {
                if dot { crease_r_dot } else { crease_r_bg }
            } else if dot {
                turf_dot
            } else {
                turf_base
            };

            // Goalie crease crisp borders
            if in_l_crease && (x == crease_lx1 - 1 || y == crease_gy0 || y == crease_gy1) {
                c = crease_rim_l;
            } else if in_r_crease && (x == crease_rx0 || y == crease_gy0 || y == crease_gy1) {
                c = crease_rim_r;
            }

            // Center line & center kickoff circle (r = 26 -> ~86u kickoff circle)
            let dx_c = (x - 288) as f32;
            let dy_c = (y - 162) as f32;
            let dist_c = (dx_c * dx_c + dy_c * dy_c).sqrt();
            if (x == 287 || x == 288) && y >= 29 && y < 295 {
                c = line_white;
            }
            if (dist_c - 26.0).abs() < 1.15 {
                c = line_white;
            }

            // Inner perimeter chalk edge (1px inside KO walls, open across goal mouths)
            let on_h_border = (y == 27 || y == 296) && (48..528).contains(&x);
            let on_v_wall = (x == 48 || x == 527) && (y < goal_gy0 || y > goal_gy1);
            if on_h_border || on_v_wall {
                c = Rgba([62, 74, 102, 255]);
            }

            // Goalie dash/leap horizontal clamp ticks (|x| = 185 -> gx = 232, 344)
            if (x == 232 || x == 344) && ((29..=34).contains(&y) || (290..=294).contains(&y)) {
                c = Rgba([130, 152, 188, 255]);
            }

            put_g(&mut grid, x, y, c);
        }
    }

    // 2. Floor conduits from Goal Barriers (±615, ±155) to Goalposts & Hex Barrier Floor Sockets
    for (bx, by, is_left) in [
        (-615.0_f32, 155.0_f32, true),
        (-615.0_f32, -155.0_f32, true),
        (615.0_f32, 155.0_f32, false),
        (615.0_f32, -155.0_f32, false),
    ] {
        let cx = arena_to_gx(bx);
        let cy = arena_to_gy(by);
        let post_x = if is_left { 48 } else { 527 };
        let post_y = if by > 0.0 { goal_gy0 } else { goal_gy1 };
        let rim = if is_left { crease_rim_l } else { crease_rim_r };
        let cond = if is_left { Rgba([34, 88, 138, 255]) } else { Rgba([128, 38, 72, 255]) };
        for step in 0..=64 {
            let t = step as f32 / 64.0;
            let px = (cx as f32 * (1.0 - t) + post_x as f32 * t).round() as i32;
            let py = (cy as f32 * (1.0 - t) + post_y as f32 * t).round() as i32;
            put_g(&mut grid, px, py, cond);
        }
        // Hexagonal floor socket (r_grid = 13.8 -> 46u barrier collider)
        for dy in -15_i32..=15 {
            for dx in -15_i32..=15 {
                let ax = dx.abs() as f32;
                let ay = dy.abs() as f32;
                let hex = (ax * 0.866 + ay * 0.5).max(ay);
                if hex <= 13.8 && hex >= 12.2 {
                    put_g(&mut grid, cx + dx, cy + dy, rim);
                } else if hex < 12.2 && hex >= 10.8 {
                    put_g(&mut grid, cx + dx, cy + dy, OUTLINE);
                }
            }
        }
    }

    // 3. 3 Power Orb Spawn Emitter Pads at (0, +310), (0, 0), (0, -310) (r_grid = 7 -> 22u)
    for oy in [310.0_f32, 0.0, -310.0] {
        let ox = arena_to_gx(0.0);
        let ogy = arena_to_gy(oy);
        for dy in -8_i32..=8 {
            for dx in -8_i32..=8 {
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                if d <= 7.6 {
                    let c = if d > 6.4 {
                        OUTLINE
                    } else if d > 5.0 {
                        orb_pad_rim
                    } else if dx == 0 || dy == 0 {
                        if d < 2.2 { gold_trim } else { orb_pad_rim }
                    } else {
                        orb_pad_in
                    };
                    put_g(&mut grid, ox + dx, ogy + dy, c);
                }
            }
        }
    }

    // 4. 4 Safe Corner Sanctuary Brackets at SAFE_CORNERS = (±705, ±365)
    for (sx, sy) in [(-705.0_f32, 365.0_f32), (-705.0, -365.0), (705.0, 365.0), (705.0, -365.0)] {
        let cx = arena_to_gx(sx);
        let cy = arena_to_gy(sy);
        let sgn_x = if sx < 0.0 { -1 } else { 1 };
        let sgn_y = if sy > 0.0 { -1 } else { 1 };
        let br_x = cx + sgn_x * 9;
        let br_y = cy + sgn_y * 9;
        for k in 0..=5_i32 {
            put_g(&mut grid, br_x - sgn_x * k, br_y, Rgba([88, 168, 152, 255]));
            put_g(&mut grid, br_x, br_y - sgn_y * k, Rgba([88, 168, 152, 255]));
        }
    }

    // 5. Continuous Amber-Orange KO Force-Rails on ALL non-goal court borders (top, bottom, upper/lower sides)
    for x in 42_i32..=533 {
        // Top rail: y = 20..27, Bottom rail: y = 297..304
        for y in 20_i32..27 {
            let c = if y == 20 || y == 26 { OUTLINE } else if y == 23 { rail_hot } else if y == 22 || y == 24 { rail_amber } else { bezel_dark };
            put_g(&mut grid, x, y, c);
        }
        for y in 297_i32..304 {
            let c = if y == 297 || y == 303 { OUTLINE } else if y == 300 { rail_hot } else if y == 299 || y == 301 { rail_amber } else { bezel_dark };
            put_g(&mut grid, x, y, c);
        }
    }
    for y in 27_i32..297 {
        if (goal_gy0..=goal_gy1).contains(&y) {
            continue;
        }
        for x in 41_i32..48 {
            let c = if x == 41 || x == 47 { OUTLINE } else if x == 44 { rail_hot } else if x == 43 || x == 45 { rail_amber } else { bezel_dark };
            put_g(&mut grid, x, y, c);
        }
        for x in 528_i32..535 {
            let c = if x == 528 || x == 534 { OUTLINE } else if x == 531 { rail_hot } else if x == 530 || x == 532 { rail_amber } else { bezel_dark };
            put_g(&mut grid, x, y, c);
        }
    }

    // Clean any outer raw goal-housing bleed outside exact GOAL_HALF_H [106..=218] by mirroring clean adjacent plaza tiles
    for y in 74_i32..252 {
        if (goal_gy0 - 3..=goal_gy1 + 3).contains(&y) {
            continue;
        }
        let sample_y = if y < 162 {
            (56 + (y - 56).rem_euclid(18)) as u32
        } else {
            (252 + (y - 252).rem_euclid(18)) as u32
        };
        for x in 14_i32..41 {
            let p = *grid.get_pixel(x as u32, y as u32);
            let dark_or_tinted = p[0] < 165 || p[1] < 165 || p[2] < 150 || p[2] > p[0].saturating_add(16);
            if dark_or_tinted {
                let clean = *grid.get_pixel(x as u32, sample_y);
                put_g(&mut grid, x, y, clean);
            }
        }
        for x in 535_i32..562 {
            let p = *grid.get_pixel(x as u32, y as u32);
            let dark_or_tinted = p[0] < 165 || p[1] < 165 || p[2] < 150 || p[0] > p[1].saturating_add(16);
            if dark_or_tinted {
                let clean = *grid.get_pixel(x as u32, sample_y);
                put_g(&mut grid, x, y, clean);
            }
        }
    }

    // 6. Exact-Height Recessed Cyan (Left) & Crimson-Magenta (Right) Goal Pockets (y = 109..=215) + Goalpost Pylons
    for y in (goal_gy0 - 3)..=(goal_gy1 + 3) {
        for x in 20_i32..48 {
            let in_pocket = y >= goal_gy0 && y <= goal_gy1 && x >= 24;
            let on_frame = y < goal_gy0 || y > goal_gy1 || x < 24;
            let c = if x == 20 || (on_frame && (y == goal_gy0 - 3 || y == goal_gy1 + 3)) {
                OUTLINE
            } else if in_pocket {
                if x >= 45 { cyan_hot } else if (y - goal_gy0) % 10 < 2 { cyan_deep } else { cyan_goal }
            } else {
                bezel_dark
            };
            put_g(&mut grid, x, y, c);
        }
        for x in 528_i32..556 {
            let in_pocket = y >= goal_gy0 && y <= goal_gy1 && x < 552;
            let on_frame = y < goal_gy0 || y > goal_gy1 || x >= 552;
            let c = if x == 555 || (on_frame && (y == goal_gy0 - 3 || y == goal_gy1 + 3)) {
                OUTLINE
            } else if in_pocket {
                if x <= 530 { pink_hot } else if (y - goal_gy0) % 10 < 2 { pink_deep } else { pink_goal }
            } else {
                bezel_dark
            };
            put_g(&mut grid, x, y, c);
        }
    }
    // Goalpost Anchor Pylons at exact GOAL_HALF_H (±175 -> y = 108 & y = 216)
    for (px, py, is_left) in [
        (45_i32, goal_gy0 - 1, true),
        (45_i32, goal_gy1 + 1, true),
        (530_i32, goal_gy0 - 1, false),
        (530_i32, goal_gy1 + 1, false),
    ] {
        let tip = if is_left { cyan_hot } else { pink_hot };
        for dy in -2_i32..=2 {
            for dx in -3_i32..=3 {
                let edge = dx.abs() == 3 || dy.abs() == 2;
                let c = if edge {
                    OUTLINE
                } else if dx.abs() <= 1 && dy.abs() <= 1 {
                    gold_trim
                } else {
                    tip
                };
                put_g(&mut grid, px + dx, py + dy, c);
            }
        }
    }

    let final_img = image::imageops::resize(&grid, gw * 4, gh * 4, image::imageops::FilterType::Nearest);
    final_img
        .save(out_dir.join("arena").join("ahten_pitch.png"))
        .expect("save pixel ahten_pitch.png");
}

fn assemble_64x4_grid_sheet<F>(
    raw: &RgbaImage,
    cols: u32,
    rows: u32,
    chroma_green: bool,
    cell_cfg: F,
    out_path: &Path,
) where
    F: Fn(u32, u32) -> (f32, f32, bool, bool, bool),
{
    let mut sheet = RgbaImage::new(cols * 256, rows * 256);
    for row in 0..rows {
        for col in 0..cols {
            let (ix, iy, full_span, mono, outline) = cell_cfg(col, row);
            let sub = extract_raw_cell(raw, cols, rows, col, row, ix, iy, chroma_green);
            let q64 = quantize_cell_to_grid(&sub, 64, 58, full_span, mono, outline);
            let up256 = image::imageops::resize(&q64, 256, 256, image::imageops::FilterType::Nearest);
            image::imageops::overlay(&mut sheet, &up256, (col * 256) as i64, (row * 256) as i64);
        }
    }
    sheet
        .save(out_path)
        .unwrap_or_else(|e| panic!("save {:?}: {}", out_path, e));
}

fn bake_pixel_vfx_and_env(out_dir: &Path) {
    let arena_dir = out_dir.join("arena");
    let sprites_dir = out_dir.join("sprites");
    let icons_dir = out_dir.join("ui").join("icons");
    fs::create_dir_all(&arena_dir).expect("create arena dir");
    fs::create_dir_all(&sprites_dir).expect("create sprites dir");
    fs::create_dir_all(&icons_dir).expect("create icons dir");

    // 1. Ahten City Rooftop Pixel Stadium (576x324 -> 2304x1296 Nearest) + Pixel Barrier Sheet
    bake_pixel_arena_stadium(out_dir);
    build_barrier_sheet(out_dir);

    // 2. VFX Slashes & Impacts (4x4 chroma-green, pure white/silver monochrome + dark pixel outline)
    let slashes_raw = open_generated_rgba("vfx_sprite_sheet_4x4_final_1795912417245.jpg");
    assemble_64x4_grid_sheet(
        &slashes_raw,
        4,
        4,
        true,
        |_col, _row| (0.025, 0.025, false, true, true),
        &sprites_dir.join("vfx_slashes_impacts.png"),
    );

    // 3. VFX Elements & Beams (4x4 chroma-green; row 3 horizontal beams preserve full horizontal span)
    let elements_raw = open_generated_rgba("elemental_vfx_spritesheet_4x4_1795912383229.jpg");
    assemble_64x4_grid_sheet(
        &elements_raw,
        4,
        4,
        true,
        |_col, row| {
            if row == 3 {
                (0.0, 0.03, true, false, true)
            } else {
                (0.025, 0.025, false, false, true)
            }
        },
        &sprites_dir.join("vfx_elements_beams.png"),
    );

    // 4. VFX Ceremony & Telegraphs (4x4 chroma-green; row 2 white/silver; (3,3) vertical gate beam full vertical span)
    let ceremony_raw = open_generated_rgba("ceremony_telegraph_vfx_sheet_v3_1795912433083.jpg");
    assemble_64x4_grid_sheet(
        &ceremony_raw,
        4,
        4,
        true,
        |col, row| {
            if row == 2 {
                (0.025, 0.025, false, true, true)
            } else if row == 3 && col == 3 {
                (0.03, 0.0, true, false, true)
            } else {
                (0.025, 0.025, false, false, true)
            }
        },
        &sprites_dir.join("vfx_ceremony_telegraphs.png"),
    );

    // 5. Signature Emblems Sheet (4x3 pure white -> 1024x768)
    let emblems_raw = open_generated_rgba("omega_strikers_emblem_sheet_final_1795912437550.jpg");
    {
        let mut sheet = RgbaImage::new(1024, 768);
        for row in 0..3_u32 {
            for col in 0..4_u32 {
                let mut sub = extract_raw_cell(&emblems_raw, 4, 3, col, row, 0.025, 0.025, false);
                if (row == 1 && col == 3) || (row == 2 && col == 0) {
                    strip_enclosed_paper_white(&mut sub);
                }
                let q64 = quantize_cell_to_grid(&sub, 64, 58, false, false, true);
                let up256 = image::imageops::resize(&q64, 256, 256, image::imageops::FilterType::Nearest);
                image::imageops::overlay(&mut sheet, &up256, (col * 256) as i64, (row * 256) as i64);
            }
        }
        sheet.save(sprites_dir.join("vfx_sheet.png")).expect("save vfx_sheet.png");
    }

    // 6. Projectiles Sheet (4x4 pure white -> 1024x1024)
    let proj_raw = open_generated_rgba("omega_strikers_projectiles_4x4_final_1795912425339.jpg");
    {
        let mut sheet = RgbaImage::new(1024, 1024);
        for row in 0..4_u32 {
            for col in 0..4_u32 {
                let mut sub = extract_raw_cell(&proj_raw, 4, 4, col, row, 0.025, 0.025, false);
                if row == 2 && col >= 2 {
                    strip_enclosed_paper_white(&mut sub);
                }
                let q64 = quantize_cell_to_grid(&sub, 64, 58, false, false, true);
                let up256 = image::imageops::resize(&q64, 256, 256, image::imageops::FilterType::Nearest);
                image::imageops::overlay(&mut sheet, &up256, (col * 256) as i64, (row * 256) as i64);
            }
        }
        sheet
            .save(sprites_dir.join("projectiles_sheet.png"))
            .expect("save projectiles_sheet.png");
    }

    // 7. Creations (row 0 -> 1024x256) & Power Orbs (row 1 -> 1024x256) using whitespace gutters
    let props_raw = open_generated_rgba("dubu_props_powerorb_sheet_1795912390065.jpg");
    let ph = props_raw.height();
    let mid_y = ph / 2;
    let r0_spans = find_row_components_x(&props_raw, 0, mid_y, 4);
    let r1_spans = find_row_components_x(&props_raw, mid_y, ph, 4);
    let mut creation_sheet = RgbaImage::new(1024, 256);
    let mut orb_sheet = RgbaImage::new(1024, 256);
    for col in 0..4_usize {
        let (x0, x1) = r0_spans[col];
        let mut c_sub = image::imageops::crop_imm(&props_raw, x0, 4, x1 - x0, mid_y.saturating_sub(8)).to_image();
        strip_cell_perimeter_white(&mut c_sub);
        let c_q64 = quantize_cell_to_grid(&c_sub, 64, 58, false, false, true);
        let c_up = image::imageops::resize(&c_q64, 256, 256, image::imageops::FilterType::Nearest);
        image::imageops::overlay(&mut creation_sheet, &c_up, (col as u32 * 256) as i64, 0);

        let (ox0, ox1) = r1_spans[col];
        let mut o_sub = image::imageops::crop_imm(&props_raw, ox0, mid_y + 4, ox1 - ox0, ph - mid_y - 8).to_image();
        strip_cell_perimeter_white(&mut o_sub);
        let o_q64 = quantize_cell_to_grid(&o_sub, 64, 58, false, false, true);
        let o_up = image::imageops::resize(&o_q64, 256, 256, image::imageops::FilterType::Nearest);
        image::imageops::overlay(&mut orb_sheet, &o_up, (col as u32 * 256) as i64, 0);
    }
    creation_sheet
        .save(sprites_dir.join("creation_sheet.png"))
        .expect("save creation_sheet.png");
    orb_sheet
        .save(sprites_dir.join("orb_sheet.png"))
        .expect("save orb_sheet.png");

    // 8. All 25 Status Effect Icons + Slot Badge BG (32x32 pixel grid -> 96x96 Nearest)
    let status_a = open_generated_rgba("status_effect_icons_sheet_v3_1795912441162.jpg");
    let status_b = open_generated_rgba("status_effect_icons_sheet_1795912392504.jpg");
    let bake_icon = |sheet: &RgbaImage, cols: u32, rows: u32, col: u32, row: u32, filename: &str| {
        let mut sub = extract_raw_cell(sheet, cols, rows, col, row, 0.025, 0.025, false);
        if filename != "status_slot_bg.png" {
            strip_enclosed_paper_white(&mut sub);
        }
        let q32 = quantize_cell_to_grid(&sub, 32, 28, false, false, true);
        let opaque_cnt = q32.pixels().filter(|p| p[3] >= 128).count();
        assert!(
            opaque_cnt >= 60,
            "Pixel icon {} ({},{}) has too few opaque pixels ({})",
            filename,
            col,
            row,
            opaque_cnt
        );
        let up96 = image::imageops::resize(&q32, 96, 96, image::imageops::FilterType::Nearest);
        up96.save(icons_dir.join(filename))
            .unwrap_or_else(|e| panic!("save {}: {}", filename, e));
    };

    for (col, row, fname) in [
        (0, 0, "status_staggered.png"),
        (1, 0, "status_burn.png"),
        (2, 0, "status_wildfire_aura.png"),
        (3, 0, "status_tempo.png"),
        (0, 1, "status_counter_stance.png"),
        (1, 1, "status_offense_stance.png"),
        (2, 1, "status_defense_stance.png"),
        (3, 1, "status_resonance.png"),
        (0, 2, "status_grappled.png"),
        (1, 2, "status_chill.png"),
        (2, 2, "status_frozen.png"),
        (3, 2, "status_shielded.png"),
        (0, 3, "status_unstoppable.png"),
        (1, 3, "status_slot_bg.png"),
    ] {
        bake_icon(&status_a, 4, 4, col, row, fname);
    }
    for (col, row, fname) in [
        (0, 0, "status_evading.png"),
        (1, 0, "status_haste.png"),
        (2, 0, "status_slowed.png"),
        (3, 0, "status_marked.png"),
        (0, 1, "status_empowered.png"),
        (1, 1, "status_supercharged.png"),
        (2, 1, "status_dodge_charges.png"),
        (3, 1, "status_core_dynamo.png"),
        (0, 2, "status_shrunk.png"),
        (1, 2, "status_hexed.png"),
        (2, 2, "status_nemesis_marked.png"),
        (3, 2, "status_roll_momentum.png"),
    ] {
        bake_icon(&status_b, 4, 3, col, row, fname);
    }

    // 8b. Kai Sniper icons (2x1 pure white -> status_take_aim.png & status_untargetable.png)
    let sniper_raw = open_generated_rgba("status_icons_sheet_2x1_1795914890582.jpg");
    bake_icon(&sniper_raw, 2, 1, 0, 0, "status_take_aim.png");
    bake_icon(&sniper_raw, 2, 1, 1, 0, "status_untargetable.png");

    // 8c. Kai Shot Caller icons (3x1 pure white -> status_performance_pressure.png, status_breakdown.png, status_kings_plan.png)
    let caller_raw = open_generated_rgba("omega_strikers_status_icons_sheet_1795916709866.jpg");
    bake_icon(&caller_raw, 3, 1, 0, 0, "status_performance_pressure.png");
    bake_icon(&caller_raw, 3, 1, 1, 0, "status_breakdown.png");
    bake_icon(&caller_raw, 3, 1, 2, 0, "status_kings_plan.png");

    // Verify all 30 StatusKind icons + slot bg exist
    assert!(icons_dir.join("status_slot_bg.png").exists());
    for kind in os_core::StatusKind::ALL {
        let p = icons_dir.join(format!("status_{}.png", kind.icon_slug()));
        assert!(p.exists(), "Missing baked status icon {:?}", p);
    }
}

fn bake_shot_caller_status_icons(out_dir: &std::path::Path, raw_path: &std::path::Path) {
    let icons_dir = out_dir.join("ui").join("icons");
    fs::create_dir_all(&icons_dir).expect("create icons subdir");
    let raw = image::open(raw_path).unwrap_or_else(|e| panic!("open {:?}: {}", raw_path, e)).to_rgba8();
    let spans = find_row_components_x(&raw, 0, raw.height(), 3);
    for (idx, filename) in [
        "status_performance_pressure.png",
        "status_breakdown.png",
        "status_kings_plan.png",
    ]
    .iter()
    .enumerate()
    {
        let (x0, x1) = spans[idx];
        let mut sub = image::imageops::crop_imm(&raw, x0, 0, x1 - x0, raw.height()).to_image();
        strip_cell_perimeter_white(&mut sub);
        strip_enclosed_paper_white(&mut sub);
        let q32 = quantize_cell_to_grid(&sub, 32, 28, false, false, true);
        let opaque_cnt = q32.pixels().filter(|p| p[3] >= 128).count();
        assert!(
            opaque_cnt >= 60,
            "Pixel icon {} has too few opaque pixels ({})",
            filename,
            opaque_cnt
        );
        let up96 = image::imageops::resize(&q32, 96, 96, image::imageops::FilterType::Nearest);
        up96.save(icons_dir.join(filename))
            .unwrap_or_else(|e| panic!("save {}: {}", filename, e));
    }
}

fn bake_sniper_status_icons(out_dir: &std::path::Path, raw_path: &std::path::Path) {
    let icons_dir = out_dir.join("ui").join("icons");
    fs::create_dir_all(&icons_dir).expect("create icons subdir");
    let raw = image::open(raw_path).unwrap_or_else(|e| panic!("open {:?}: {}", raw_path, e)).to_rgba8();
    let spans = find_row_components_x(&raw, 0, raw.height(), 2);
    for (idx, filename) in ["status_take_aim.png", "status_untargetable.png"].iter().enumerate() {
        let (x0, x1) = spans[idx];
        let mut sub = image::imageops::crop_imm(&raw, x0, 0, x1 - x0, raw.height()).to_image();
        strip_cell_perimeter_white(&mut sub);
        strip_enclosed_paper_white(&mut sub);
        let q32 = quantize_cell_to_grid(&sub, 32, 28, false, false, true);
        let opaque_cnt = q32.pixels().filter(|p| p[3] >= 128).count();
        assert!(
            opaque_cnt >= 60,
            "Pixel icon {} has too few opaque pixels ({})",
            filename,
            opaque_cnt
        );
        let up96 = image::imageops::resize(&q32, 96, 96, image::imageops::FilterType::Nearest);
        up96.save(icons_dir.join(filename))
            .unwrap_or_else(|e| panic!("save {}: {}", filename, e));
    }
}

fn bake_dubu_status_icons(out_dir: &std::path::Path, raw_path: &std::path::Path) {
    let icons_dir = out_dir.join("ui").join("icons");
    fs::create_dir_all(&icons_dir).expect("create icons subdir");
    let raw = image::open(raw_path)
        .unwrap_or_else(|e| panic!("open {:?}: {}", raw_path, e))
        .to_rgba8();
    let spans = find_row_components_x(&raw, 0, raw.height(), 3);
    for (idx, filename) in ["status_fed.png", "status_spicy_heat.png", "status_soupy_broth.png"]
        .iter()
        .enumerate()
    {
        let (x0, x1) = spans[idx];
        let mut sub = image::imageops::crop_imm(&raw, x0, 0, x1 - x0, raw.height()).to_image();
        strip_cell_perimeter_white(&mut sub);
        strip_enclosed_paper_white(&mut sub);
        let q32 = quantize_cell_to_grid(&sub, 32, 28, false, false, true);
        let opaque_cnt = q32.pixels().filter(|p| p[3] >= 128).count();
        assert!(
            opaque_cnt >= 60,
            "Pixel icon {} has too few opaque pixels ({})",
            filename,
            opaque_cnt
        );
        let up96 = image::imageops::resize(&q32, 96, 96, image::imageops::FilterType::Nearest);
        up96.save(icons_dir.join(filename))
            .unwrap_or_else(|e| panic!("save {}: {}", filename, e));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--sync-striker") {
        let slug = args
            .get(pos + 1)
            .expect("--sync-striker requires <striker_slug>");
        let id = os_core::strikers::striker_from_slug(slug)
            .unwrap_or_else(|| panic!("unknown striker slug: {}", slug));
        let data_dir = root_dir().join("assets").join("data");
        os_core::data_db::sync_striker_data_file(&data_dir, id)
            .expect("sync per-striker data json");
        println!(
            "Synced assets/data/strikers/{}.json!",
            os_core::strikers::striker_slug(id)
        );
        return;
    }
    if let Some(pos) = args.iter().position(|a| a == "--bake-dubu-icons") {
        let raw_arg = args
            .get(pos + 1)
            .expect("--bake-dubu-icons requires <raw_image_path>");
        let out_dir = root_dir().join("assets");
        bake_dubu_status_icons(&out_dir, std::path::Path::new(raw_arg));
        println!("Baked status_fed.png, status_spicy_heat.png & status_soupy_broth.png!");
        return;
    }
    if std::env::args().any(|a| a == "--emit-arena-guide") {
        emit_arena_layout_guide();
        return;
    }
    if std::env::args().any(|a| a == "--bake-arena-only") {
        let out_dir = root_dir().join("assets");
        bake_pixel_arena_stadium(&out_dir);
        build_barrier_sheet(&out_dir);
        println!("Baked matched ahten_pitch.png & barrier_sheet.png!");
        return;
    }
    if let Some(pos) = args.iter().position(|a| a == "--bake-shot-caller-icons") {
        let raw_arg = args
            .get(pos + 1)
            .expect("--bake-shot-caller-icons requires <raw_image_path>");
        let out_dir = root_dir().join("assets");
        bake_shot_caller_status_icons(&out_dir, std::path::Path::new(raw_arg));
        println!("Baked status_performance_pressure.png, status_breakdown.png & status_kings_plan.png!");
        return;
    }
    if let Some(pos) = args.iter().position(|a| a == "--bake-sniper-icons") {
        let raw_arg = args.get(pos + 1).expect("--bake-sniper-icons requires <raw_image_path>");
        let out_dir = root_dir().join("assets");
        bake_sniper_status_icons(&out_dir, std::path::Path::new(raw_arg));
        println!("Baked status_take_aim.png & status_untargetable.png!");
        return;
    }
    if std::env::args().any(|a| a == "--bake-pixel-vfx-and-env") {
        let out_dir = root_dir().join("assets");
        bake_pixel_vfx_and_env(&out_dir);
        println!("Baked authentic pixel-art Ahten stadium, VFX/projectile/creation/orb sheets, and 25 status icons!");
        return;
    }
    if std::env::args().any(|a| a == "--prep-refs") {
        prep_clean_refs();
        return;
    }
    if std::env::args().any(|a| a == "--bake-anime-ui") {
        let out_dir = root_dir().join("assets");
        bake_anime_ui_assets(&out_dir);
        println!("Baked HD anime portraits, SDF stat icons, and category emblems!");
        return;
    }
    if std::env::args().any(|a| a == "--omega-props-sync") {
        let bake_status = std::env::args().any(|a| a == "--bake-status-icons");
    let sync_json = std::env::args().any(|a| a == "--sync-data-json");
    if bake_status || sync_json {
        let out_dir = root_dir().join("assets");
        if bake_status {
            bake_status_icons(&out_dir.join("ui").join("icons"));
            println!("Baked status_slot_bg + all 25 StatusKind icons!");
        }
        if sync_json {
            let data_dir = out_dir.join("data");
            os_core::data_db::load_or_init_data_dir(&data_dir).expect("sync data json");
            println!("Synced assets/data/cards.json & strikers.json!");
        }
        return;
    }

    let root = root_dir();
        let out_dir = root.join("assets");
        fs::create_dir_all(out_dir.join("sprites")).expect("create sprites subdir");
        build_core_sheet(&out_dir);
        build_barrier_sheet(&out_dir);
        build_omega_orb_sheet(&out_dir);
        patch_omega_creations(&out_dir);
        println!("Synced Omega Strikers core, barriers, orbs, and creations!");
        return;
    }
    if std::env::args().any(|a| a == "--core-and-barriers-only") {
        let bake_status = std::env::args().any(|a| a == "--bake-status-icons");
    let sync_json = std::env::args().any(|a| a == "--sync-data-json");
    if bake_status || sync_json {
        let out_dir = root_dir().join("assets");
        if bake_status {
            bake_status_icons(&out_dir.join("ui").join("icons"));
            println!("Baked status_slot_bg + all 25 StatusKind icons!");
        }
        if sync_json {
            let data_dir = out_dir.join("data");
            os_core::data_db::load_or_init_data_dir(&data_dir).expect("sync data json");
            println!("Synced assets/data/cards.json & strikers.json!");
        }
        return;
    }

    let root = root_dir();
        let out_dir = root.join("assets");
        fs::create_dir_all(out_dir.join("sprites")).expect("create sprites subdir");
        build_core_sheet(&out_dir);
        build_barrier_sheet(&out_dir);
        println!("Restored canonical core_sheet.png and barrier_sheet.png!");
        return;
    }

    let bake_status = std::env::args().any(|a| a == "--bake-status-icons");
    let sync_json = std::env::args().any(|a| a == "--sync-data-json");
    if bake_status || sync_json {
        let out_dir = root_dir().join("assets");
        if bake_status {
            bake_status_icons(&out_dir.join("ui").join("icons"));
            println!("Baked status_slot_bg + all 25 StatusKind icons!");
        }
        if sync_json {
            let data_dir = out_dir.join("data");
            os_core::data_db::load_or_init_data_dir(&data_dir).expect("sync data json");
            println!("Synced assets/data/cards.json & strikers.json!");
        }
        return;
    }

    let root = root_dir();
    let raw_dir = root.join("assets_raw");
    let out_dir = root.join("assets");

    for sub in ["sprites", "portraits", "arena", "ui", "shaders"] {
        fs::create_dir_all(out_dir.join(sub)).expect("create assets subdir");
    }

    println!("Baking 128x128 multi-pose sprites & portraits from {:?} -> {:?}", raw_dir, out_dir);
    for spec in STRIKERS {
        build_striker_sheet(&raw_dir, &out_dir, spec);
        build_portrait(&raw_dir, &out_dir, spec);
    }
    build_ahten_pitch(&raw_dir, &out_dir);
    build_prop_and_ui_sheets(&out_dir);
    println!("Pixel art bake complete!");
}
