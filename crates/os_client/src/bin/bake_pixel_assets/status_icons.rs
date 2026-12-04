#[allow(unused_imports)]
use super::*;

pub(super) fn sd_box(px: f32, py: f32, hx: f32, hy: f32) -> f32 {
    let dx = px.abs() - hx;
    let dy = py.abs() - hy;
    let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
    let inside = dx.max(dy).min(0.0);
    outside + inside
}

pub(super) fn sd_capsule(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32, r: f32) -> f32 {
    sd_segment(px, py, ax, ay, bx, by) - r
}

pub(super) fn bake_status_icons(icons_dir: &Path) {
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


pub(super) fn bake_shot_caller_status_icons(out_dir: &std::path::Path, raw_path: &std::path::Path) {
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

pub(super) fn bake_sniper_status_icons(out_dir: &std::path::Path, raw_path: &std::path::Path) {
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

pub(super) fn bake_dubu_status_icons(out_dir: &std::path::Path, raw_path: &std::path::Path) {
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

pub(super) fn bake_era_status_icons(out_dir: &std::path::Path, raw_path: &std::path::Path) {
    let icons_dir = out_dir.join("ui").join("icons");
    fs::create_dir_all(&icons_dir).expect("create icons subdir");
    let raw = image::open(raw_path)
        .unwrap_or_else(|e| panic!("open {:?}: {}", raw_path, e))
        .to_rgba8();
    let spans = find_row_components_x(&raw, 0, raw.height(), 3);
    for (idx, filename) in [
        "status_curse.png",
        "status_treasured_empower.png",
        "status_swarm.png",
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

pub(super) fn bake_dubu_kit_assets(out_dir: &std::path::Path) {
    let icons_dir = out_dir.join("ui").join("icons");
    let props_dir = out_dir.join("sprites").join("props");
    fs::create_dir_all(&icons_dir).expect("create icons subdir");
    fs::create_dir_all(&props_dir).expect("create props subdir");

    let badges_path = std::path::Path::new(
        r"C:\Users\daxan\.gemini\antigravity\brain\c0ac42cc-190e-4048-8a24-ea16feff5234\status_badges_unbreakable_unstoppable_1795981175041.jpg",
    );
    let raw_badges = image::open(badges_path)
        .unwrap_or_else(|e| panic!("open {:?}: {}", badges_path, e))
        .to_rgba8();
    let badge_spans = find_row_components_x(&raw_badges, 0, raw_badges.height(), 2);
    for (idx, filename) in ["status_unbreakable.png", "status_status_immune.png"]
        .iter()
        .enumerate()
    {
        let (x0, x1) = badge_spans[idx];
        let mut sub =
            image::imageops::crop_imm(&raw_badges, x0, 0, x1 - x0, raw_badges.height()).to_image();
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

    let tofu_path = std::path::Path::new(
        r"C:\Users\daxan\.gemini\antigravity\brain\c0ac42cc-190e-4048-8a24-ea16feff5234\tofu_fortress_sheet_1795981175897.jpg",
    );
    let raw_tofu = image::open(tofu_path)
        .unwrap_or_else(|e| panic!("open {:?}: {}", tofu_path, e))
        .to_rgba8();
    let tofu_spans = find_row_components_x(&raw_tofu, 0, raw_tofu.height(), 2);
    for (idx, filename) in ["dubu_rock_tofu_player.png", "dubu_rock_tofu_opponent.png"]
        .iter()
        .enumerate()
    {
        let (x0, x1) = tofu_spans[idx];
        let mut sub =
            image::imageops::crop_imm(&raw_tofu, x0, 0, x1 - x0, raw_tofu.height()).to_image();
        strip_cell_perimeter_white(&mut sub);
        strip_enclosed_paper_white(&mut sub);
        let q64 = quantize_cell_to_grid(&sub, 64, 56, false, false, true);
        let opaque_cnt = q64.pixels().filter(|p| p[3] >= 128).count();
        assert!(
            opaque_cnt >= 120,
            "Rock tofu prop {} has too few opaque pixels ({})",
            filename,
            opaque_cnt
        );
        let up256 = image::imageops::resize(&q64, 256, 256, image::imageops::FilterType::Nearest);
        up256
            .save(props_dir.join(filename))
            .unwrap_or_else(|e| panic!("save {}: {}", filename, e));
    }

    let blocks_path = std::path::Path::new(
        r"C:\Users\daxan\.gemini\antigravity\brain\c0ac42cc-190e-4048-8a24-ea16feff5234\dubu_tofu_blocks_sheet_1795977608643.jpg",
    );
    let raw_blocks = image::open(blocks_path)
        .unwrap_or_else(|e| panic!("open {:?}: {}", blocks_path, e))
        .to_rgba8();
    let block_spans = find_row_components_x(&raw_blocks, 0, raw_blocks.height(), 2);
    let mut baked_blocks: Vec<RgbaImage> = Vec::with_capacity(2);
    for (idx, filename) in ["dubu_tofu_block_player.png", "dubu_tofu_block_opponent.png"]
        .iter()
        .enumerate()
    {
        let (x0, x1) = block_spans[idx];
        let mut sub =
            image::imageops::crop_imm(&raw_blocks, x0, 0, x1 - x0, raw_blocks.height()).to_image();
        strip_cell_perimeter_white(&mut sub);
        let q64 = quantize_cell_to_grid(&sub, 64, 56, false, false, true);
        let opaque_cnt = q64.pixels().filter(|p| p[3] >= 128).count();
        assert!(
            opaque_cnt >= 400,
            "Edible tofu prop {} has too few opaque pixels ({})",
            filename,
            opaque_cnt
        );
        let up256 = image::imageops::resize(&q64, 256, 256, image::imageops::FilterType::Nearest);
        up256
            .save(props_dir.join(filename))
            .unwrap_or_else(|e| panic!("save {}: {}", filename, e));
        baked_blocks.push(up256);
    }

    let creation_path = out_dir.join("sprites").join("creation_sheet.png");
    let existing = image::open(&creation_path)
        .unwrap_or_else(|e| panic!("open {:?}: {}", creation_path, e))
        .to_rgba8();
    assert!(
        existing.height() == 256 && existing.width() >= 1024,
        "Expected creation_sheet.png >= 1024x256, got {:?}",
        existing.dimensions()
    );
    let mut expanded = RgbaImage::new(1536, 256);
    let base_left = image::imageops::crop_imm(&existing, 0, 0, 1024, 256).to_image();
    image::imageops::overlay(&mut expanded, &base_left, 0, 0);
    image::imageops::overlay(&mut expanded, &baked_blocks[0], 1024, 0);
    image::imageops::overlay(&mut expanded, &baked_blocks[1], 1280, 0);
    expanded
        .save(&creation_path)
        .unwrap_or_else(|e| panic!("save {:?}: {}", creation_path, e));
}

