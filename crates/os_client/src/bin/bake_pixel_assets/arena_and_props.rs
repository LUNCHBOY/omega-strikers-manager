#[allow(unused_imports)]
use super::*;

pub(super) fn blend_pixel(dst: Rgba<u8>, src: Rgba<u8>, t: f32) -> Rgba<u8> {
    let a = t.clamp(0.0, 1.0);
    Rgba([
        ((dst[0] as f32) * (1.0 - a) + (src[0] as f32) * a).round() as u8,
        ((dst[1] as f32) * (1.0 - a) + (src[1] as f32) * a).round() as u8,
        ((dst[2] as f32) * (1.0 - a) + (src[2] as f32) * a).round() as u8,
        255,
    ])
}

pub(super) fn build_ahten_pitch(_raw_dir: &Path, out_dir: &Path) {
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

pub(super) fn build_core_sheet(out_dir: &Path) {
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

pub(super) fn build_barrier_sheet(out_dir: &Path) {
    // 3. Sleek Omega Strikers Pixel-Art Energy Goal Locks (384x128 = 3 frames @ 128x128)
    let mut barrier_sheet = RgbaImage::new(384, 128);
    let dark_ink = Rgba([24, 32, 52, 255]);
    let gold_clasp = Rgba([255, 204, 60, 255]);
    for f in 0..3_u32 {
        let mut cell64 = RgbaImage::new(64, 64);
        let (rim, rim_hi, fill, core) = match f {
            0 => (
                Rgba([0, 206, 255, 255]),
                Rgba([168, 246, 255, 255]),
                Rgba([24, 142, 212, 138]),
                Rgba([240, 252, 255, 235]),
            ),
            1 => (
                Rgba([255, 48, 126, 255]),
                Rgba([255, 178, 210, 255]),
                Rgba([196, 36, 98, 138]),
                Rgba([255, 236, 244, 235]),
            ),
            _ => (
                Rgba([88, 102, 126, 170]),
                Rgba([138, 154, 182, 170]),
                Rgba([46, 56, 74, 85]),
                Rgba([154, 168, 192, 140]),
            ),
        };
        let r = if f < 2 { 25.0_f32 } else { 19.0_f32 };
        for y in 0..64_i32 {
            for x in 0..64_i32 {
                let ax = (x - 32).abs() as f32;
                let ay = (y - 32).abs() as f32;
                let hex = (ax * 0.866 + ay * 0.5).max(ay);
                if hex <= r {
                    let inner_ring = (hex - r * 0.62).abs() < 0.85;
                    let c = if hex >= r - 2.0 {
                        if x + y < 56 { rim_hi } else { rim }
                    } else if f < 2 && inner_ring {
                        Rgba([gold_clasp[0], gold_clasp[1], gold_clasp[2], 210])
                    } else {
                        fill
                    };
                    put_px(&mut cell64, x, y, c);
                }
            }
        }
        // Sleek white/silver top & bottom emitter clasps + golden center pip
        for py in [5_i32, 55_i32] {
            for y in py..(py + 4) {
                for x in 27..=37 {
                    let edge = y == py || y == py + 3 || x == 27 || x == 37;
                    put_px(&mut cell64, x, y, if edge { dark_ink } else { Rgba([226, 236, 248, 255]) });
                }
            }
            for x in 30..=34 {
                put_px(&mut cell64, x, py + 1, if f < 2 { gold_clasp } else { core });
                put_px(&mut cell64, x, py + 2, if f < 2 { gold_clasp } else { core });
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

pub(super) fn alpha_blend_px(img: &mut RgbaImage, x: u32, y: u32, src: Rgba<u8>) {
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

pub(super) fn smoothstep_aa(edge: f32, d: f32, feather: f32) -> f32 {
    ((edge + feather - d) / (2.0 * feather)).clamp(0.0, 1.0)
}

/// Canonical Omega Strikers Power Orb pad (`1024x256`, 4 frames @ `256x256`):
/// glowing neon-emerald outer ring, recessed dark floor pad, crisp 4-pointed star emblem.
pub(super) fn build_omega_orb_sheet(out_dir: &Path) {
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

pub(super) fn render_tofu_steamer_cell(opponent: bool) -> RgbaImage {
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
pub(super) fn patch_omega_creations(out_dir: &Path) {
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
    let (w, h) = sheet.dimensions();
    if h != 256 || (w != 1024 && w != 1536) {
        panic!("Expected creation_sheet.png to be 1024x256 or 1536x256, got {:?}", sheet.dimensions());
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

pub(super) fn build_prop_and_ui_sheets(out_dir: &Path) {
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


pub(super) fn emit_arena_layout_guide() {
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

fn draw_rooftop_flagstone(gx: i32, gy: i32) -> Rgba<u8> {
    // 24x18 twilight-slate Ahten rooftop flagstones (pixel-locked to 0.30 grid/u)
    let tile_w = 24_i32;
    let tile_h = 18_i32;
    let row = gy.div_euclid(tile_h);
    let ox = gx + if row.rem_euclid(2) == 1 { tile_w / 2 } else { 0 };
    let lx = ox.rem_euclid(tile_w);
    let ly = gy.rem_euclid(tile_h);
    let hash = ((ox.div_euclid(tile_w).wrapping_mul(37) ^ row.wrapping_mul(73)).rem_euclid(5)) as i32;

    if lx == 0 || ly == 0 {
        Rgba([22, 26, 40, 255])
    } else if lx == 1 || ly == 1 {
        Rgba([54, 64, 88, 255])
    } else if lx == tile_w - 1 || ly == tile_h - 1 {
        Rgba([30, 36, 54, 255])
    } else if hash == 0 && lx > 4 && lx < tile_w - 4 && ly > 4 && ly < tile_h - 4 {
        Rgba([45, 53, 76, 255])
    } else {
        Rgba([40, 48, 69, 255])
    }
}

fn draw_pixel_planter(
    grid: &mut RgbaImage,
    gw: u32,
    gh: u32,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
) {
    let put = |img: &mut RgbaImage, x: i32, y: i32, c: Rgba<u8>| {
        if x >= 0 && y >= 0 && (x as u32) < gw && (y as u32) < gh {
            img.put_pixel(x as u32, y as u32, c);
        }
    };
    let stone_hi = Rgba([88, 100, 128, 255]);
    let stone_mid = Rgba([58, 68, 92, 255]);
    let hedge_dark = Rgba([22, 78, 64, 255]);
    let hedge_mid = Rgba([38, 122, 92, 255]);
    let hedge_hi = Rgba([78, 174, 118, 255]);
    let blossom = Rgba([96, 214, 186, 255]);

    for y in (y0 - 1)..=(y1 + 2) {
        for x in (x0 - 1)..=(x1 + 2) {
            let is_drop = x > x1 || y > y1;
            if is_drop && x >= x0 && y >= y0 {
                put(grid, x, y, Rgba([16, 18, 30, 255]));
                continue;
            }
            if x < x0 || x > x1 || y < y0 || y > y1 {
                continue;
            }
            let on_outer = x == x0 || x == x1 || y == y0 || y == y1;
            let on_rim = x == x0 + 1 || x == x1 - 1 || y == y0 + 1 || y == y1 - 1;
            let on_inner_ink = x == x0 + 2 || x == x1 - 2 || y == y0 + 2 || y == y1 - 2;
            let c = if on_outer {
                OUTLINE
            } else if on_rim {
                if y == y0 + 1 || x == x0 + 1 { stone_hi } else { stone_mid }
            } else if on_inner_ink {
                OUTLINE
            } else {
                let dx = ((x - x0).min(x1 - x)).min((y - y0).min(y1 - y));
                let leaf = ((x * 5 + y * 3).rem_euclid(11)) == 0;
                if y <= y0 + 4 || (leaf && dx >= 4) {
                    if (x + y).rem_euclid(17) == 0 { blossom } else { hedge_hi }
                } else if y >= y1 - 3 || dx <= 3 {
                    hedge_dark
                } else {
                    hedge_mid
                }
            };
            put(grid, x, y, c);
        }
    }
}

fn draw_pixel_turbine(grid: &mut RgbaImage, gw: u32, gh: u32, cx: i32, cy: i32, rad: i32) {
    let put = |img: &mut RgbaImage, x: i32, y: i32, c: Rgba<u8>| {
        if x >= 0 && y >= 0 && (x as u32) < gw && (y as u32) < gh {
            img.put_pixel(x as u32, y as u32, c);
        }
    };
    let casing_hi = Rgba([96, 110, 140, 255]);
    let casing_mid = Rgba([60, 70, 96, 255]);
    let casing_dark = Rgba([34, 40, 58, 255]);
    let pit = Rgba([16, 22, 36, 255]);
    let blade_hi = Rgba([144, 162, 194, 255]);
    let blade_mid = Rgba([82, 96, 126, 255]);
    let cyan_glow = Rgba([0, 214, 255, 255]);
    let gold = Rgba([255, 206, 56, 255]);

    for dy in -(rad + 1)..=(rad + 2) {
        for dx in -(rad + 1)..=(rad + 2) {
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if d > rad as f32 + 1.2 && d <= rad as f32 + 2.2 && dx > 0 && dy > 0 {
                put(grid, cx + dx, cy + dy, Rgba([16, 18, 30, 255]));
                continue;
            }
            if d > rad as f32 + 0.4 {
                continue;
            }
            let c = if d > rad as f32 - 0.8 {
                OUTLINE
            } else if d > rad as f32 - 3.0 {
                if dx + dy < -2 {
                    casing_hi
                } else if dx + dy > 4 {
                    casing_dark
                } else {
                    casing_mid
                }
            } else if d > rad as f32 - 4.0 {
                OUTLINE
            } else if d <= 2.4 {
                if d <= 1.2 { gold } else { OUTLINE }
            } else {
                let on_cross = dx.abs() <= 1 || dy.abs() <= 1;
                let on_diag = (dx.abs() - dy.abs()).abs() <= 1;
                if on_cross {
                    if dx == 0 || dy == 0 { blade_hi } else { blade_mid }
                } else if on_diag && d > 5.0 && d < rad as f32 - 4.6 {
                    cyan_glow
                } else {
                    pit
                }
            };
            put(grid, cx + dx, cy + dy, c);
        }
    }
}

pub(super) fn build_arena_markers_sheet(out_dir: &Path) {
    let cell_sz = 64_u32;
    let cols = 4_u32;
    let rows = 2_u32;
    let mut grid = RgbaImage::new(cols * cell_sz, rows * cell_sz);
    let put = |img: &mut RgbaImage, col: u32, row: u32, x: i32, y: i32, c: Rgba<u8>| {
        if x >= 0 && y >= 0 && (x as u32) < cell_sz && (y as u32) < cell_sz {
            img.put_pixel(col * cell_sz + x as u32, row * cell_sz + y as u32, c);
        }
    };

    // Cell 0 (0,0): Pixel-art ground shadow ellipse (dithered rim + solid dark core)
    for y in 0..64_i32 {
        for x in 0..64_i32 {
            let nx = (x as f32 - 31.5) / 28.0;
            let ny = (y as f32 - 31.5) / 14.5;
            let d = (nx * nx + ny * ny).sqrt();
            if d <= 0.80 {
                put(&mut grid, 0, 0, x, y, Rgba([12, 15, 26, 175]));
            } else if d <= 0.98 && ((x + y) & 1) == 0 {
                put(&mut grid, 0, 0, x, y, Rgba([14, 18, 30, 110]));
            }
        }
    }

    // Cell 1 (1,0): Clean Omega Strikers ground ring (3px tintable WHITE band + 1px dark contrast rim)
    for y in 0..64_i32 {
        for x in 0..64_i32 {
            let dx = x as f32 - 31.5;
            let dy = y as f32 - 31.5;
            let r = (dx * dx + dy * dy).sqrt();
            let in_band = (24.0..=27.6).contains(&r);
            let on_rim = (23.0..24.0).contains(&r) || (27.6..=28.6).contains(&r);
            if in_band {
                put(&mut grid, 1, 0, x, y, WHITE);
            } else if on_rim {
                put(&mut grid, 1, 0, x, y, Rgba([20, 26, 42, 220]));
            }
        }
    }

    // Cell 2 (2,0): #141222-outlined pixel diamond reticle + corner brackets (tintable WHITE)
    for y in 0..64_i32 {
        for x in 0..64_i32 {
            let dx = (x - 32).abs();
            let dy = (y - 32).abs();
            let md = dx + dy;
            let on_diamond = (20..=22).contains(&md);
            let on_diamond_ink = md == 19 || md == 23;
            let on_tick = (dx <= 1 && (14..=27).contains(&dy)) || (dy <= 1 && (14..=27).contains(&dx));
            let in_center_dot = md <= 2;
            if on_diamond || in_center_dot {
                put(&mut grid, 2, 0, x, y, WHITE);
            } else if on_diamond_ink || on_tick {
                put(&mut grid, 2, 0, x, y, OUTLINE);
            }
        }
    }

    // Cell 3 (3,0): #141222-outlined 8-segment pixel respawn ring (tintable WHITE)
    for y in 0..64_i32 {
        for x in 0..64_i32 {
            let dx = x as f32 - 31.5;
            let dy = y as f32 - 31.5;
            let r = (dx * dx + dy * dy).sqrt();
            let ang = dy.atan2(dx).rem_euclid(std::f32::consts::TAU);
            let seg = ((ang * 8.0 / std::f32::consts::TAU).fract() - 0.5).abs();
            if seg < 0.34 {
                if (22.0..=26.5).contains(&r) {
                    put(&mut grid, 3, 0, x, y, WHITE);
                } else if (20.8..22.0).contains(&r) || (26.5..=27.8).contains(&r) {
                    put(&mut grid, 3, 0, x, y, OUTLINE);
                }
            }
        }
    }

    // Cell 4 (0,1): #141222-outlined Goalpost Emitter Cap (gold/steel)
    for y in 0..64_i32 {
        for x in 0..64_i32 {
            let dx = (x - 32).abs();
            let dy = (y - 32).abs();
            if dx <= 20 && dy <= 16 {
                let c = if dx >= 18 || dy >= 14 {
                    OUTLINE
                } else if dx <= 7 && dy <= 5 {
                    Rgba([255, 224, 118, 255])
                } else if dx <= 11 && dy <= 9 {
                    Rgba([255, 190, 42, 255])
                } else if dx <= 12 && dy <= 10 {
                    OUTLINE
                } else if x - 32 + y - 32 < -4 {
                    Rgba([92, 108, 138, 255])
                } else {
                    Rgba([54, 64, 88, 255])
                };
                put(&mut grid, 0, 1, x, y, c);
            }
        }
    }

    // Cell 5 (1,1): #141222-outlined Diamond Prism Crystal (for Estelle Prisms)
    for y in 0..64_i32 {
        for x in 0..64_i32 {
            let dx = (x - 32).abs();
            let dy = (y - 32).abs();
            let md = dx * 2 + dy;
            if md <= 28 {
                let c = if md >= 26 {
                    OUTLINE
                } else if x <= 32 && y <= 32 {
                    Rgba([228, 250, 255, 255])
                } else if x > 32 && y > 32 {
                    Rgba([42, 168, 226, 255])
                } else {
                    Rgba([110, 228, 255, 255])
                };
                put(&mut grid, 1, 1, x, y, c);
            }
        }
    }

    // Cell 6 (2,1): #141222-outlined Hex Barrier Pip
    for y in 0..64_i32 {
        for x in 0..64_i32 {
            let ax = (x - 32).abs() as f32;
            let ay = (y - 32).abs() as f32;
            let hex = (ax * 0.866 + ay * 0.5).max(ay);
            if hex <= 22.0 {
                let c = if hex >= 19.5 || (10.5..=12.5).contains(&hex) {
                    OUTLINE
                } else if hex < 10.5 {
                    WHITE
                } else {
                    Rgba([170, 210, 240, 255])
                };
                put(&mut grid, 2, 1, x, y, c);
            }
        }
    }

    // Cell 7 (3,1): #141222-outlined Directional Chevron
    for y in 0..64_i32 {
        for x in 0..64_i32 {
            let tip_x = 46 - (y - 32).abs();
            let d = tip_x - x;
            if (0..=12).contains(&d) && (y - 32).abs() <= 20 {
                let edge = d <= 1 || d >= 11 || (y - 32).abs() >= 19;
                put(&mut grid, 3, 1, x, y, if edge { OUTLINE } else { WHITE });
            }
        }
    }

    let upscaled = image::imageops::resize(
        &grid,
        cols * 256,
        rows * 256,
        image::imageops::FilterType::Nearest,
    );
    upscaled
        .save(out_dir.join("sprites").join("arena_markers_sheet.png"))
        .expect("save arena_markers_sheet.png");
}

pub(super) fn bake_pixel_arena_stadium(out_dir: &Path) {
    // 1. Pixel-Art Sunlit Ahten City Aerial Sky Backdrop (768x432 -> 3072x1728 Nearest, 1.60x pad)
    let raw_sky_path = out_dir
        .parent()
        .expect("assets parent")
        .join("assets_raw")
        .join("ahten_sky_pixel_raw.png");
    let raw_sky = image::open(&raw_sky_path)
        .unwrap_or_else(|e| panic!("open {:?}: {}", raw_sky_path, e))
        .to_rgba8();
    let (sw, sh) = raw_sky.dimensions();
    let ow = 768_u32;
    let oh = 432_u32;
    let mut outer = RgbaImage::new(ow, oh);
    for y in 0..oh {
        let sy_f = (y as f32 / oh as f32) * sh as f32;
        let sy0 = (sy_f.floor() as u32).min(sh - 1);
        for x in 0..ow {
            let sx_f = (x as f32 / ow as f32) * sw as f32;
            let sx0 = (sx_f.floor() as u32).min(sw - 1);
            let mut r_sum = 0_u32;
            let mut g_sum = 0_u32;
            let mut b_sum = 0_u32;
            let mut cnt = 0_u32;
            for oy in 0..=1_u32 {
                for ox in 0..=1_u32 {
                    let p = *raw_sky.get_pixel((sx0 + ox).min(sw - 1), (sy0 + oy).min(sh - 1));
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
            outer.put_pixel(x, y, quantize_anime_hsv(avg, 22.0, 16.0));
        }
    }
    let outer_final = image::imageops::resize(&outer, ow * 4, oh * 4, image::imageops::FilterType::Nearest);
    outer_final
        .save(out_dir.join("arena").join("ahten_outer_deck.png"))
        .expect("save pixel ahten_outer_deck.png");

    // 2. Floating Omega Strikers Ahten City Stadium Frame (576x324 -> 2304x1296 Nearest, 1.20x pad)
    let raw_stad_path = out_dir
        .parent()
        .expect("assets parent")
        .join("assets_raw")
        .join("ahten_stadium_pixel_raw.png");
    let raw = image::open(&raw_stad_path)
        .unwrap_or_else(|e| panic!("open {:?}: {}", raw_stad_path, e))
        .to_rgba8();
    let (rw, rh) = raw.dimensions();

    // Detect playable steel-blue court rectangle [cx0..cx1] x [cy0..cy1]
    let is_steel_court = |p: Rgba<u8>| -> bool {
        let r = p[0] as i32;
        let g = p[1] as i32;
        let b = p[2] as i32;
        r < 128 && g < 138 && b < 158 && b >= r + 6 && !(g > r + 24 && g > b + 24)
    };
    let probe_x = (rw * 3) / 5;
    let mid_y = rh / 2;
    let mut cy0 = (rh / 10).max(4);
    for y in (4..mid_y).rev() {
        if !is_steel_court(*raw.get_pixel(probe_x, y))
            && !is_steel_court(*raw.get_pixel(probe_x, y - 1))
            && !is_steel_court(*raw.get_pixel(probe_x, y - 2))
        {
            cy0 = y + 1;
            break;
        }
    }
    let mut cy1 = rh - (rh / 10).max(4);
    for y in mid_y..(rh - 3) {
        if !is_steel_court(*raw.get_pixel(probe_x, y))
            && !is_steel_court(*raw.get_pixel(probe_x, y + 1))
            && !is_steel_court(*raw.get_pixel(probe_x, y + 2))
        {
            cy1 = y.saturating_sub(1);
            break;
        }
    }
    let probe_y = (cy0 + ((cy1 - cy0) / 5)).clamp(16, rh - 16);
    let mut cx0 = (rw / 10).max(4);
    for x in (4..(rw / 2).saturating_sub(24)).rev() {
        if !is_steel_court(*raw.get_pixel(x, probe_y))
            && !is_steel_court(*raw.get_pixel(x - 1, probe_y))
            && !is_steel_court(*raw.get_pixel(x - 2, probe_y))
        {
            cx0 = x + 1;
            break;
        }
    }
    let mut cx1 = rw - (rw / 10).max(4);
    for x in ((rw / 2) + 24)..(rw - 3) {
        if !is_steel_court(*raw.get_pixel(x, probe_y))
            && !is_steel_court(*raw.get_pixel(x + 1, probe_y))
            && !is_steel_court(*raw.get_pixel(x + 2, probe_y))
        {
            cx1 = x.saturating_sub(1);
            break;
        }
    }
    assert!(
        cx0 < rw / 3 && cx1 > (rw * 2) / 3 && cy0 < rh / 3 && cy1 > (rh * 2) / 3,
        "Invalid detected stadium court ({}x{}): x=[{}..{}], y=[{}..{}]",
        rw, rh, cx0, cx1, cy0, cy1
    );
    println!(
        "Detected Omega Strikers stadium court ({}x{}): x=[{}..{}], y=[{}..{}]",
        rw, rh, cx0, cx1, cy0, cy1
    );

    let gw = 576_u32;
    let gh = 324_u32;
    let map_axis = |dst_i: u32, dst_lo: u32, dst_hi: u32, dst_max: u32, src_lo: f32, src_hi: f32, src_max: f32| -> f32 {
        let t = dst_i as f32 + 0.5;
        if t <= dst_lo as f32 {
            (t / dst_lo as f32) * src_lo
        } else if t <= dst_hi as f32 {
            src_lo + ((t - dst_lo as f32) / (dst_hi - dst_lo) as f32) * (src_hi - src_lo)
        } else {
            src_hi + ((t - dst_hi as f32) / (dst_max - dst_hi) as f32) * (src_max - src_hi)
        }
    };

    let mut grid = RgbaImage::new(gw, gh);
    for y in 0..gh {
        let sy_mid = (map_axis(y, 27, 297, gh, cy0 as f32, cy1 as f32, rh as f32).floor() as u32)
            .min(rh - 1);
        for x in 0..gw {
            let sx_mid = (map_axis(x, 48, 528, gw, cx0 as f32, cx1 as f32, rw as f32).floor() as u32)
                .min(rw - 1);
            let mut r_sum = 0_u32;
            let mut g_sum = 0_u32;
            let mut b_sum = 0_u32;
            let mut chroma_cnt = 0_u32;
            let mut cnt = 0_u32;
            for oy in 0..=1_u32 {
                for ox in 0..=1_u32 {
                    let p = *raw.get_pixel((sx_mid + ox).min(rw - 1), (sy_mid + oy).min(rh - 1));
                    let is_neon = p[1] > 140 && (p[1] as i32 - p[0] as i32) > 45 && (p[1] as i32 - p[2] as i32) > 45;
                    if is_neon {
                        chroma_cnt += 1;
                    } else {
                        r_sum += p[0] as u32;
                        g_sum += p[1] as u32;
                        b_sum += p[2] as u32;
                        cnt += 1;
                    }
                }
            }
            if chroma_cnt >= 2 || cnt == 0 {
                grid.put_pixel(x, y, TRANSPARENT);
            } else {
                let mut avg = Rgba([
                    (r_sum / cnt) as u8,
                    (g_sum / cnt) as u8,
                    (b_sum / cnt) as u8,
                    255,
                ]);
                let max_rb = avg[0].max(avg[2]);
                if avg[1] > max_rb.saturating_add(40) && avg[1] > 140 {
                    avg[1] = max_rb.saturating_add(16);
                }
                grid.put_pixel(x, y, quantize_anime_hsv(avg, 22.0, 16.0));
            }
        }
    }

    // Flood-fill any residual border-connected bright green chroma pixels cleanly (preserving cypress foliage!)
    {
        let mut visited = vec![false; (gw * gh) as usize];
        let mut q = VecDeque::new();
        let is_edge_green = |p: Rgba<u8>| -> bool {
            p[3] < 128 || (p[1] > 105 && (p[1] as i32 - p[0] as i32) > 28 && (p[1] as i32 - p[2] as i32) > 28)
        };
        for x in 0..gw {
            for y in [0, gh - 1] {
                let idx = (y * gw + x) as usize;
                if !visited[idx] && is_edge_green(*grid.get_pixel(x, y)) {
                    visited[idx] = true;
                    q.push_back((x, y));
                }
            }
        }
        for y in 0..gh {
            for x in [0, gw - 1] {
                let idx = (y * gw + x) as usize;
                if !visited[idx] && is_edge_green(*grid.get_pixel(x, y)) {
                    visited[idx] = true;
                    q.push_back((x, y));
                }
            }
        }
        while let Some((cx, cy)) = q.pop_front() {
            grid.put_pixel(cx, cy, TRANSPARENT);
            for (nx, ny) in [
                (cx.wrapping_sub(1), cy),
                (cx + 1, cy),
                (cx, cy.wrapping_sub(1)),
                (cx, cy + 1),
            ] {
                if nx < gw && ny < gh {
                    let nidx = (ny * gw + nx) as usize;
                    if !visited[nidx] && is_edge_green(*grid.get_pixel(nx, ny)) {
                        visited[nidx] = true;
                        q.push_back((nx, ny));
                    }
                }
            }
        }
    }

    // Add crisp 1px dark-navy pixel contour where floating white stadium meets transparent sky cutouts
    {
        let snap = grid.clone();
        let stadium_ink = Rgba([24, 32, 52, 255]);
        for y in 0..gh as i32 {
            for x in 0..gw as i32 {
                if snap.get_pixel(x as u32, y as u32)[3] >= 128 {
                    continue;
                }
                let touches = [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|&(dx, dy)| {
                    let nx = x + dx;
                    let ny = y + dy;
                    nx >= 0 && ny >= 0 && (nx as u32) < gw && (ny as u32) < gh
                        && snap.get_pixel(nx as u32, ny as u32)[3] >= 128
                });
                if touches {
                    grid.put_pixel(x as u32, y as u32, stadium_ink);
                }
            }
        }
    }

    // 3. Stamp Exact 1:1 Gameplay-Aligned Omega Strikers Court Interior, Curved Creases, KO Rails & Glass Goals
    let arena_to_gx = |ax: f32| -> i32 { ((ax + 960.0) * 0.3).round() as i32 };
    let arena_to_gy = |ay: f32| -> i32 { ((540.0 - ay) * 0.3).round() as i32 };
    let put_g = |img: &mut RgbaImage, x: i32, y: i32, c: Rgba<u8>| {
        if x >= 0 && y >= 0 && (x as u32) < gw && (y as u32) < gh {
            img.put_pixel(x as u32, y as u32, c);
        }
    };

    // Authentic Omega Strikers Ahten City palette (calm medium steel-slate blue turf)
    let turf_base = Rgba([66, 87, 114, 255]);       // #425772
    let turf_dot = Rgba([56, 75, 100, 255]);        // #384B64
    let turf_trim = Rgba([44, 60, 82, 255]);        // #2C3C52
    let center_seam = Rgba([48, 65, 88, 255]);      // #304158
    let crease_l_a = Rgba([52, 82, 118, 255]);      // #345276
    let crease_l_b = Rgba([59, 91, 129, 255]);      // #3B5B81 diagonal stripe
    let crease_l_rim = Rgba([92, 122, 158, 255]);
    let crease_r_a = Rgba([82, 74, 106, 255]);      // #524A6A
    let crease_r_b = Rgba([91, 82, 116, 255]);      // #5B5274 diagonal stripe
    let crease_r_rim = Rgba([126, 116, 152, 255]);
    let rail_ink = Rgba([26, 34, 52, 255]);
    let rail_amber = Rgba([238, 136, 24, 255]);
    let rail_gold = Rgba([255, 198, 44, 255]);
    let rail_hot = Rgba([255, 244, 168, 255]);
    let clamp_tick = Rgba([102, 128, 160, 255]);
    let white_metal = Rgba([228, 238, 248, 255]);
    let silver_metal = Rgba([164, 182, 206, 255]);

    let goal_gy0 = 109_i32; // y = +175
    let goal_gy1 = 215_i32; // y = -175

    // Curved Omega Strikers goalie crease boundary extending out to +/-533u (80px deep at cy=162)
    let crease_arc_depth = |y: i32| -> f32 {
        let dy = ((y - 162) as f32 / 124.0).clamp(-1.0, 1.0);
        if dy.abs() >= 1.0 {
            0.0
        } else {
            (1.0 - dy * dy).sqrt() * 80.0
        }
    };

    for y in 27_i32..297 {
        let arc_d = crease_arc_depth(y);
        let l_arc_x = 48.0 + arc_d;
        let r_arc_x = 527.0 - arc_d;
        for x in 48_i32..528 {
            let dot = (x % 6 == 0) && (y % 6 == 0);
            let seam = (y == 162) || (x == 192) || (x == 383);
            let stripe = ((x + y) / 14).rem_euclid(2) == 0;
            let xf = x as f32;
            let in_l_crease = arc_d > 0.5 && xf <= l_arc_x;
            let in_r_crease = arc_d > 0.5 && xf >= r_arc_x;

            let mut c = if in_l_crease {
                if (l_arc_x - xf) <= 1.6 {
                    crease_l_rim
                } else if (l_arc_x - xf) <= 2.8 {
                    turf_trim
                } else if stripe {
                    crease_l_b
                } else {
                    crease_l_a
                }
            } else if in_r_crease {
                if (xf - r_arc_x) <= 1.6 {
                    crease_r_rim
                } else if (xf - r_arc_x) <= 2.8 {
                    turf_trim
                } else if stripe {
                    crease_r_b
                } else {
                    crease_r_a
                }
            } else if dot {
                turf_dot
            } else if seam {
                center_seam
            } else {
                turf_base
            };

            // Subtle 2px dark center line (no soccer kickoff circle!)
            if (x == 287 || x == 288) && y >= 28 && y < 296 {
                c = center_seam;
            }

            // Inner court trim (1px inside KO walls)
            let on_h_border = (y == 27 || y == 296) && (48..528).contains(&x);
            let on_v_wall = (x == 48 || x == 527) && (y < goal_gy0 || y > goal_gy1);
            if on_h_border || on_v_wall {
                c = turf_trim;
            }

            // Goalie dash/leap clamp ticks
            if (x == 232 || x == 344) && ((29..=33).contains(&y) || (290..=294).contains(&y)) {
                c = clamp_tick;
            }

            put_g(&mut grid, x, y, c);
        }
    }

    // Subtle recessed Goal Barrier sockets at (±615, ±155)
    for (bx, by, is_left) in [
        (-615.0_f32, 155.0_f32, true),
        (-615.0_f32, -155.0_f32, true),
        (615.0_f32, 155.0_f32, false),
        (615.0_f32, -155.0_f32, false),
    ] {
        let cx = arena_to_gx(bx);
        let cy = arena_to_gy(by);
        let rim = if is_left { crease_l_rim } else { crease_r_rim };
        for dy in -14_i32..=14 {
            for dx in -14_i32..=14 {
                let ax = dx.abs() as f32;
                let ay = dy.abs() as f32;
                let hex = (ax * 0.866 + ay * 0.5).max(ay);
                if hex <= 13.5 && hex >= 12.1 {
                    put_g(&mut grid, cx + dx, cy + dy, rim);
                } else if hex < 12.1 && hex >= 11.0 {
                    put_g(&mut grid, cx + dx, cy + dy, turf_trim);
                }
            }
        }
    }

    // Subtle Power Orb emitter pads at (0, +310), (0, 0), (0, -310)
    for oy in [310.0_f32, 0.0, -310.0] {
        let ox = arena_to_gx(0.0);
        let ogy = arena_to_gy(oy);
        for dy in -6_i32..=6 {
            for dx in -6_i32..=6 {
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                if d <= 5.8 {
                    let c = if d > 4.6 {
                        turf_trim
                    } else if d > 3.2 {
                        Rgba([44, 186, 138, 255])
                    } else if d <= 2.2 {
                        Rgba([255, 208, 64, 255])
                    } else {
                        Rgba([30, 56, 72, 255])
                    };
                    put_g(&mut grid, ox + dx, ogy + dy, c);
                }
            }
        }
    }

    // Continuous Glowing Golden-Amber Perimeter KO Energy Rails (outside Goal mouths)
    for x in 42_i32..=533 {
        for y in 21_i32..27 {
            let c = if y == 21 || y == 26 { rail_ink } else if y == 23 || y == 24 { rail_hot } else { rail_gold };
            put_g(&mut grid, x, y, c);
        }
        for y in 297_i32..303 {
            let c = if y == 297 || y == 302 { rail_ink } else if y == 299 || y == 300 { rail_hot } else { rail_gold };
            put_g(&mut grid, x, y, c);
        }
    }
    for y in 27_i32..297 {
        if (goal_gy0..=goal_gy1).contains(&y) {
            continue;
        }
        for x in 42_i32..48 {
            let c = if x == 42 || x == 47 { rail_ink } else if x == 44 || x == 45 { rail_hot } else { rail_gold };
            put_g(&mut grid, x, y, c);
        }
        for x in 528_i32..534 {
            let c = if x == 528 || x == 533 { rail_ink } else if x == 530 || x == 531 { rail_hot } else { rail_gold };
            put_g(&mut grid, x, y, c);
        }
    }
    // Top & bottom center amber divider clasps
    for (cx, cy) in [(288, 24), (288, 300)] {
        for dy in -2_i32..=2 {
            for dx in -4_i32..=4 {
                let edge = dx.abs() == 4 || dy.abs() == 2;
                put_g(&mut grid, cx + dx, cy + dy, if edge { rail_ink } else { rail_amber });
            }
        }
    }

    // Translucent Glowing Cyan (Left) & Hot-Pink (Right) Glass Goal Pockets revealing city sky below
    for y in (goal_gy0 - 4)..=(goal_gy1 + 4) {
        for x in 20_i32..48 {
            let in_pocket = y >= goal_gy0 && y <= goal_gy1 && x >= 24;
            let on_outer_frame = y < goal_gy0 || y > goal_gy1 || x < 24;
            let sky_px = *outer.get_pixel((x + 96) as u32, (y + 54) as u32);
            let c = if x == 20 || (on_outer_frame && (y == goal_gy0 - 4 || y == goal_gy1 + 4)) {
                rail_ink
            } else if in_pocket {
                if x >= 46 {
                    Rgba([175, 250, 255, 255])
                } else if x == 24 || y == goal_gy0 || y == goal_gy1 {
                    Rgba([0, 214, 255, 255])
                } else {
                    let rib = if (x + y).rem_euclid(14) == 0 { 0.84 } else { 0.72 };
                    blend_pixel(sky_px, Rgba([18, 224, 255, 255]), rib)
                }
            } else if y == goal_gy0 - 3 || y == goal_gy1 + 3 || x == 21 {
                white_metal
            } else {
                silver_metal
            };
            put_g(&mut grid, x, y, c);
        }
        for x in 528_i32..556 {
            let in_pocket = y >= goal_gy0 && y <= goal_gy1 && x < 552;
            let on_outer_frame = y < goal_gy0 || y > goal_gy1 || x >= 552;
            let sky_px = *outer.get_pixel((x + 96) as u32, (y + 54) as u32);
            let c = if x == 555 || (on_outer_frame && (y == goal_gy0 - 4 || y == goal_gy1 + 4)) {
                rail_ink
            } else if in_pocket {
                if x <= 529 {
                    Rgba([255, 182, 216, 255])
                } else if x == 551 || y == goal_gy0 || y == goal_gy1 {
                    Rgba([255, 42, 128, 255])
                } else {
                    let rib = if (x - y).rem_euclid(14) == 0 { 0.84 } else { 0.72 };
                    blend_pixel(sky_px, Rgba([255, 46, 134, 255]), rib)
                }
            } else if y == goal_gy0 - 3 || y == goal_gy1 + 3 || x == 554 {
                white_metal
            } else {
                silver_metal
            };
            put_g(&mut grid, x, y, c);
        }
    }

    // Golden Goalpost Emitter Pylons at exact GOAL_HALF_H (±175 -> y = 108 & y = 216)
    for (px, py) in [
        (45_i32, goal_gy0 - 1),
        (45_i32, goal_gy1 + 1),
        (530_i32, goal_gy0 - 1),
        (530_i32, goal_gy1 + 1),
    ] {
        for dy in -2_i32..=2 {
            for dx in -3_i32..=3 {
                let edge = dx.abs() == 3 || dy.abs() == 2;
                let c = if edge {
                    rail_ink
                } else if dx.abs() <= 1 && dy.abs() <= 1 {
                    rail_hot
                } else {
                    rail_gold
                };
                put_g(&mut grid, px + dx, py + dy, c);
            }
        }
    }

    let final_img = image::imageops::resize(&grid, gw * 4, gh * 4, image::imageops::FilterType::Nearest);
    final_img
        .save(out_dir.join("arena").join("ahten_pitch.png"))
        .expect("save pixel ahten_pitch.png");

    build_arena_markers_sheet(out_dir);
}

pub(super) fn assemble_64x4_grid_sheet<F>(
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

pub(super) fn bake_pixel_vfx_and_env(out_dir: &Path) {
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

