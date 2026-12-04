#import bevy_sprite::mesh2d_vertex_output::VertexOutput

@group(2) @binding(0) var<uniform> params: vec4<f32>; // x=progress(0..1), y=kind(0..15), z=aux(res/aspect/time), w=angle_rad
@group(2) @binding(1) var<uniform> primary_color: vec4<f32>;
@group(2) @binding(2) var<uniform> secondary_color: vec4<f32>;

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    // Smooth native UV coordinates (zero blocky low-res pixel stair-stepping)
    let p = (mesh.uv - 0.5) * 2.0; // -1..1
    let prog = clamp(params.x, 0.0, 1.0);
    let kind = i32(params.y + 0.5);
    if (kind < 12 && prog > 0.94) {
        discard;
    }

    let r = length(p);
    let raw_ang = atan2(p.y, p.x);
    let ink = vec3<f32>(0.071, 0.078, 0.102);   // #12141A sumi-ink outline
    let hot = vec3<f32>(1.000, 0.992, 0.969);   // #FFFDF7 white-hot core

    let ca = cos(-params.w);
    let sa = sin(-params.w);
    let rp = vec2<f32>(p.x * ca - p.y * sa, p.x * sa + p.y * ca);
    let r_ang = atan2(rp.y, rp.x);
    let erode = prog * prog;
    let step_prog = floor(prog * 14.0) / 14.0;
    let step_erode = step_prog * step_prog;

    var alpha = 0.0;
    var col = primary_color.rgb;

    if (kind == 0) {
        // 0: Asymmetrical 8-Spike Sakuga Impact Cross-Star + Expanding Ink Shock Ring
        let cardinal = pow(abs(cos(r_ang * 2.0)), 10.0);
        let diagonal = pow(abs(cos(r_ang * 2.0 + 0.785398)), 14.0) * 0.78;
        let spike = max(cardinal, diagonal);
        let reach = (0.38 + prog * 0.46) * (0.28 + 0.72 * spike) * (1.0 - erode * 0.30);
        let core_r = (0.20 + (1.0 - prog) * 0.14) * (0.45 + 0.55 * spike);
        let ring_d = abs(r - (0.30 + prog * 0.58));
        let ring_w = 0.055 * (1.0 - erode * 0.75);
        if (r <= reach && r > erode * 0.25) {
            alpha = 0.96 * smoothstep(reach, reach - 0.014, r);
            if (r > reach - 0.052) {
                col = ink;
            } else if (r <= core_r) {
                col = hot;
            } else if (r <= core_r + 0.12) {
                col = secondary_color.rgb;
            } else {
                col = primary_color.rgb;
            }
        } else if (ring_d < ring_w) {
            alpha = 0.94 * smoothstep(ring_w, ring_w - 0.012, ring_d);
            col = mix(hot, ink, step(ring_w * 0.56, ring_d));
        }
    } else if (kind == 1) {
        // 1: Sweeping Cel-Shaded Flame Eruption (smooth ink + stepped flame flicker)
        let tongues = 0.5 + 0.5 * sin(r_ang * 7.0 + step_prog * 4.5);
        let reach = (0.30 + step_prog * 0.50) * (0.55 + 0.45 * pow(tongues, 2.0));
        let inner = step_prog * 0.38;
        if (r <= reach && r >= inner) {
            alpha = 0.96 * smoothstep(reach, reach - 0.015, r) * smoothstep(inner, inner + 0.015, r);
            if (r > reach - 0.048 || r < inner + 0.030) {
                col = ink;
            } else if (r < inner + (reach - inner) * 0.28) {
                col = hot;
            } else if (r < inner + (reach - inner) * 0.62) {
                col = secondary_color.rgb;
            } else {
                col = primary_color.rgb;
            }
        }
    } else if (kind == 2) {
        // 2: Wide 150-degree Tapered Sakuga Smear Slash Arc along facing
        let spread = 1.32;
        let in_arc = abs(r_ang) < spread;
        let taper = clamp(1.0 - abs(r_ang) / spread, 0.0, 1.0);
        let r_mid = 0.36 + prog * 0.42;
        let half_t = (0.14 * taper + 0.025) * (1.0 - erode * 0.70);
        let notch = step(0.18, abs(sin(r_ang * 14.0)));
        let d = abs(r - r_mid);
        if (in_arc && d < half_t && (r > r_mid - 0.02 || notch > 0.5)) {
            alpha = 0.96 * smoothstep(half_t, half_t - 0.012, d);
            if (d > half_t - 0.034) {
                col = ink;
            } else if (r > r_mid + half_t * 0.18) {
                col = hot;
            } else if (r > r_mid - half_t * 0.28) {
                col = primary_color.rgb;
            } else {
                col = secondary_color.rgb;
            }
        }
    } else if (kind == 3) {
        // 3: Directional Mach Shockcone + Trailing Speed Streaks along params.w
        let cone_d = abs(abs(rp.y) - max(0.0, (0.55 + prog * 0.25 - rp.x) * 0.85));
        let cone_mask = rp.x > -0.45 && rp.x < 0.72;
        let band = 0.075 * (1.0 - erode * 0.72);
        let streak_y = abs(abs(rp.y) - 0.36);
        let streak_mid = abs(rp.y);
        let in_streak = (rp.x < 0.32 - prog * 0.35 && rp.x > -0.82)
            && ((streak_y < 0.036 * (1.0 - erode * 0.65)) || (streak_mid < 0.044 * (1.0 - erode * 0.65)));
        if (cone_mask && cone_d < band) {
            alpha = 0.96 * smoothstep(band, band - 0.012, cone_d);
            if (cone_d > band - 0.026) {
                col = ink;
            } else if (cone_d < band * 0.36) {
                col = hot;
            } else {
                col = primary_color.rgb;
            }
        } else if (in_streak) {
            alpha = 0.92;
            col = mix(secondary_color.rgb, ink, step(0.026, min(streak_y, streak_mid)));
        }
    } else if (kind == 4) {
        // 4: 6-Point Glacial Diamond Prism Burst + Faceted Inner Highlights
        let hex = pow(abs(cos(r_ang * 3.0)), 5.0);
        let reach = (0.30 + prog * 0.48) * (0.34 + 0.66 * hex);
        let inner = prog * 0.30;
        if (r <= reach && r >= inner && hex > 0.26) {
            alpha = 0.96 * smoothstep(reach, reach - 0.014, r);
            if (r > reach - 0.045 || r < inner + 0.03) {
                col = ink;
            } else if (hex > 0.76 || abs(sin(r_ang * 6.0)) < 0.14) {
                col = hot;
            } else if (hex > 0.50) {
                col = secondary_color.rgb;
            } else {
                col = primary_color.rgb;
            }
        }
    } else if (kind == 5) {
        // 5: Geometric Rotating Arcane Sigil Ring + 4-Point Star Runes
        let spin_ang = r_ang + step_prog * 2.2;
        let star = pow(abs(cos(spin_ang * 2.0)), 10.0);
        let outer_ring = abs(r - (0.38 + step_prog * 0.38));
        let inner_ring = abs(r - (0.24 + step_prog * 0.28));
        let w = 0.052 * (1.0 - step_erode * 0.72);
        if (outer_ring < w || inner_ring < w * 0.75 || (r < 0.65 && r > 0.14 && star > 0.72)) {
            alpha = 0.94;
            if (outer_ring > w - 0.020 && outer_ring < w) {
                col = ink;
            } else if (star > 0.88 || inner_ring < w * 0.35) {
                col = secondary_color.rgb;
            } else {
                col = primary_color.rgb;
            }
        }
    } else if (kind == 6) {
        // 6: 3-Beat Staggered Sakuga Flurry Arcs
        var hit_band = false;
        var edge_dist = 1.0;
        var norm_w = 0.0;
        for (var k = 0; k < 3; k = k + 1) {
            let kf = f32(k);
            let a_off = (kf - 1.0) * 0.42;
            let delay = kf * 0.16;
            let p_k = clamp((step_prog - delay) / 0.68, 0.0, 1.0);
            if (p_k > 0.01 && p_k < 0.95) {
                let da = r_ang - a_off;
                if (abs(da) < 0.85) {
                    let r_k = 0.34 + p_k * 0.48;
                    let t_k = (0.10 - p_k * 0.07) * (1.0 - abs(da) / 0.95);
                    let dk = abs(r - r_k);
                    if (dk < t_k) {
                        hit_band = true;
                        edge_dist = min(edge_dist, t_k - dk);
                        norm_w = clamp(dk / max(t_k, 0.01), 0.0, 1.0);
                    }
                }
            }
        }
        if (hit_band) {
            alpha = 0.96 * smoothstep(0.0, 0.012, edge_dist);
            if (edge_dist < 0.024) {
                col = ink;
            } else if (norm_w < 0.35) {
                col = hot;
            } else {
                col = primary_color.rgb;
            }
        }
    } else if (kind == 7) {
        // 7: Violent Twin Crossed X-Slash + Jagged Cleave Ring
        let slash_a = abs(rp.y - (rp.x - 0.15) * 0.68);
        let slash_b = abs(rp.y + (rp.x - 0.15) * 0.68);
        let sd = min(slash_a, slash_b);
        let slash_t = (0.115 * (1.0 - erode * 0.72)) * clamp(1.0 - abs(rp.x - 0.15) * 0.95, 0.25, 1.0);
        let ring_d = abs(r - (0.30 + prog * 0.50));
        if (rp.x > -0.35 && rp.x < 0.86 && sd < slash_t) {
            alpha = 0.96 * smoothstep(slash_t, slash_t - 0.012, sd);
            if (sd > slash_t - 0.030) {
                col = ink;
            } else if (sd < slash_t * 0.38) {
                col = hot;
            } else {
                col = primary_color.rgb;
            }
        } else if (ring_d < 0.048 * (1.0 - erode * 0.75)) {
            alpha = 0.92;
            col = mix(secondary_color.rgb, ink, step(0.028, ring_d));
        }
    } else if (kind == 8) {
        // 8: 4-Blade Sweeping Sakuga Razor Cyclone
        let blade = cos(r_ang * 4.0 + r * 8.5 - step_prog * 11.0);
        let thresh = 0.32 + step_erode * 0.35;
        if (blade > thresh && r > 0.10 + step_prog * 0.18 && r < 0.84) {
            alpha = 0.96 * smoothstep(thresh, thresh + 0.04, blade);
            if (blade < thresh + 0.10) {
                col = ink;
            } else if (blade > thresh + 0.34) {
                col = hot;
            } else {
                col = mix(primary_color.rgb, secondary_color.rgb, step(0.50, r));
            }
        }
    } else if (kind == 9) {
        // 9: Sniper Railgun Lance-Star along params.w + Crisp Cross-Glint
        let main_lance = abs(rp.y) / max(0.06, 0.92 - abs(rp.x - 0.10));
        let perp_glint = abs(rp.x) / max(0.06, 0.68 - abs(rp.y));
        let d_min = min(main_lance * 0.22, perp_glint * 0.16);
        let cap = (0.145 * (1.0 - erode * 0.72));
        if (abs(rp.x - 0.10) < 0.88 && abs(rp.y) < 0.72 && d_min < cap) {
            alpha = 0.96 * smoothstep(cap, cap - 0.012, d_min);
            if (d_min > cap - 0.030) {
                col = ink;
            } else if (d_min < cap * 0.42) {
                col = hot;
            } else {
                col = primary_color.rgb;
            }
        }
    } else if (kind == 10) {
        // 10: Hexagonal Aegis / Power Stance Shock-Ring
        let seg = abs(cos((raw_ang % 1.0471975) - 0.523598));
        let hex_r = r * seg / cos(0.523598);
        let target_r = 0.34 + prog * 0.44;
        let d = abs(hex_r - target_r);
        let w = 0.078 * (1.0 - erode * 0.72);
        if (d < w) {
            alpha = 0.95 * smoothstep(w, w - 0.012, d);
            if (d > w - 0.028) {
                col = ink;
            } else if (d < w * 0.38) {
                col = hot;
            } else {
                col = primary_color.rgb;
            }
        }
    } else if (kind == 11) {
        // 11: Directional Impact Hit-Spark Cone along +rp.x (from attacker through victim)
        let fwd_x = rp.x + 0.15;
        let shard_center = abs(rp.y) / max(0.08, fwd_x);
        let upper_shard = abs(abs(rp.y) - fwd_x * 0.46) / max(0.10, fwd_x + 0.18);
        let d_cone = min(shard_center * 0.32, upper_shard * 0.48);
        let max_len = 0.55 + prog * 0.42;
        let band = 0.14 * (1.0 - erode * 0.78);
        let contact_r = length(rp + vec2<f32>(0.15, 0.0));
        if (fwd_x > -0.05 && fwd_x < max_len && d_cone < band) {
            alpha = 0.96 * smoothstep(band, band - 0.014, d_cone);
            if (d_cone > band - 0.028 || fwd_x > max_len - 0.04) {
                col = ink;
            } else if (contact_r < 0.28 * (1.0 - erode * 0.5) || d_cone < band * 0.32) {
                col = hot;
            } else if (d_cone < band * 0.65) {
                col = secondary_color.rgb;
            } else {
                col = primary_color.rgb;
            }
        } else if (contact_r < 0.22 * (1.0 - erode * 0.65)) {
            alpha = 0.96;
            col = mix(hot, ink, step(0.16 * (1.0 - erode * 0.65), contact_r));
        }
    } else if (kind == 12) {
        // 12: Tapered Sakuga Comet Wake along +p.x (oriented by entity transform; +1 is head near Core, -1 is tip)
        let u = (p.x + 1.0) * 0.5; // 0 = sharp tail tip, 1 = broad comet collar at Core
        let wave = sin(p.x * 11.0 - params.z * 18.0) * 0.10 * (1.0 - u * 0.5);
        let half_w = pow(clamp(u, 0.0, 1.0), 0.75) * 0.72 + wave;
        let ay = abs(p.y);
        if (u > 0.03 && ay < half_w && p.x < 0.96) {
            let rim = half_w - ay;
            alpha = 0.92 * smoothstep(0.0, 0.035, rim) * smoothstep(0.96, 0.88, p.x) * smoothstep(0.03, 0.14, u);
            if (rim < 0.095) {
                col = ink;
            } else if (ay < half_w * (0.28 + 0.18 * u)) {
                col = hot;
            } else if (ay < half_w * 0.64) {
                col = secondary_color.rgb;
            } else {
                col = primary_color.rgb;
            }
        }
    } else if (kind == 13) {
        // 13: Anime Energy Rail-Beam / Forcefield along p.x (-1..1), with pulsing helical waves
        let edge_fade = smoothstep(1.0, 0.90, abs(p.x));
        let helix = abs(sin(p.x * 16.0 - params.z * 14.0)) * 0.18;
        let half_w = (0.64 + helix) * edge_fade;
        let ay = abs(p.y);
        if (ay < half_w && abs(p.x) < 0.98) {
            let rim = half_w - ay;
            alpha = 0.94 * smoothstep(0.0, 0.04, rim) * mix(0.65, 1.0, params.x);
            if (rim < 0.11) {
                col = ink;
            } else if (ay < half_w * 0.34) {
                col = hot;
            } else if (ay < half_w * 0.68) {
                col = primary_color.rgb;
            } else {
                col = secondary_color.rgb;
            }
        }
    } else if (kind == 14) {
        // 14: Diegetic Anime Turf Lane Telegraph (p.x -1..1 = length, p.y -1..1 = half_width, prog = sweep)
        let aspect = max(params.z, 1.0);
        let fill_x = -1.0 + prog * 2.0;
        let chev = abs(p.y) * 0.35 + (fill_x - p.x);
        let border_x = 1.0 - 0.06 / aspect;
        let border_y = 0.86;
        let is_border = abs(p.x) > border_x || abs(p.y) > border_y;
        let tip_chev = abs(abs(p.y) - max(0.0, (0.94 - p.x) * aspect * 0.55));
        let diag_stripe = 0.5 + 0.5 * sin((p.x * aspect * 2.5 - abs(p.y) * 2.5) * 3.2 - prog * 12.0);
        if (abs(p.x) <= 0.99 && abs(p.y) <= 0.98) {
            if (is_border || (p.x > 0.55 && tip_chev < 0.12)) {
                alpha = 0.88 * (0.65 + 0.35 * prog);
                col = mix(primary_color.rgb, hot, step(0.82, prog));
            } else if (p.x <= fill_x) {
                let sweep_edge = smoothstep(0.18 / aspect, 0.0, fill_x - p.x);
                alpha = 0.30 + 0.14 * step(0.65, diag_stripe) + sweep_edge * 0.52;
                col = mix(primary_color.rgb, hot, sweep_edge * 0.85);
            } else {
                alpha = 0.11 + 0.05 * step(0.75, diag_stripe);
                col = primary_color.rgb;
            }
        }
    } else if ((kind >= 15 && kind <= 30) || kind == 47) {
        // 15..=21: Pixel-Art Ability Corridor Box (style = kind - 15, 0..=6)
        // 23..=29: Pixel-Art Ability Radial AoE Circle (style = kind - 23, 0..=6)
        // 30:      Pixel-Art Hollow Fire Ring Band (thickness ratio in params.w)
        // 47:      Pixel-Art Front-180° Semicircle Telegraph (HeavyBrawl/Flame)
        let raw_prog = params.x;
        let is_preview = raw_prog < -0.5;
        let is_impact = raw_prog > 1.005;
        let impact_t = clamp(raw_prog - 1.0, 0.0, 1.0);
        let sweep_prog = select(clamp(raw_prog, 0.0, 1.0), 1.0, is_preview || is_impact);
        let opacity_mult = clamp(primary_color.a, 0.0, 1.0) * 0.50;
        let p_col = pow(max(primary_color.rgb, vec3<f32>(0.0)), vec3<f32>(0.55));
        let s_col = pow(max(secondary_color.rgb, vec3<f32>(0.0)), vec3<f32>(0.55));
        let anim_raw = secondary_color.a;
        let team_is_player = anim_raw >= 0.0;
        let anim_t = max(abs(anim_raw) - 1.0, 0.0);
        let team_pip_col = select(vec3<f32>(1.0, 0.24, 0.44), vec3<f32>(0.18, 0.92, 1.0), team_is_player);

        let is_ring = kind == 30;
        let is_front_arc = kind == 47;
        let is_circle = (kind >= 23 && kind <= 29) || is_ring || is_front_arc;
        let style_id = select(
            select(select(0, kind - 23, kind >= 23 && kind <= 29), 4, is_front_arc),
            kind - 15,
            kind <= 21
        );

        let dims_px = vec2<f32>(max(params.z, 8.0), max(params.w, 8.0));
        let box_dims = select(dims_px, vec2<f32>(dims_px.x, dims_px.x), is_circle);
        let cell_px = 2.0;
        let grid_dims = max(floor(box_dims / cell_px), vec2<f32>(4.0, 4.0));
        let cell_coord = clamp(floor(mesh.uv * grid_dims), vec2<f32>(0.0, 0.0), grid_dims - vec2<f32>(1.0, 1.0));
        let snap_uv = (cell_coord + vec2<f32>(0.5, 0.5)) / grid_dims;
        let half_grid = grid_dims * 0.5;
        let px_from_center = (cell_coord + vec2<f32>(0.5, 0.5)) - half_grid;
        let edge_px = min(
            vec2<f32>(cell_coord.x, grid_dims.x - 1.0 - cell_coord.x),
            vec2<f32>(cell_coord.y, grid_dims.y - 1.0 - cell_coord.y)
        );
        let px_radius = length(px_from_center);
        let max_px_r = max(min(half_grid.x, half_grid.y), 3.0);

        if (is_circle) {
            let rim_dist = max_px_r - px_radius;
            let ring_thick_px = select(1000.0, max(clamp(params.w, 0.06, 0.45) * max_px_r * 1.15, 3.0), is_ring);
            let inner_bound = select(-1.0, max_px_r - ring_thick_px * 2.0, is_ring);
            let arc_ok = (!is_front_arc) || (px_from_center.x >= -0.6);
            let in_shape = px_radius <= max_px_r && px_radius >= inner_bound && arc_ok;
            if (in_shape) {
                let s_ang = atan2(px_from_center.y, px_from_center.x);
                let chord_dist = select(1000.0, px_from_center.x + 0.6, is_front_arc);
                let is_outline = rim_dist < 0.7 || (is_ring && (px_radius - inner_bound) < 0.7) || (is_front_arc && chord_dist < 0.8);
                let is_border = (!is_outline) && (rim_dist < 2.8 || (is_ring && (px_radius - inner_bound) < 2.6) || (is_front_arc && chord_dist < 2.6));
                let sweep_px = sweep_prog * max_px_r;
                let sweep_rim = abs(px_radius - sweep_px);

                var pat = 0.0;
                var pat_sec = false;
                if (style_id == 0) {
                    // Flame / Fire Ring: serrated flickering flame teeth + rising ember specks
                    let wave = sin(s_ang * 10.0 + anim_t * 7.5);
                    if (rim_dist < 5.5 + 1.8 * wave) { pat = 0.85; pat_sec = wave > 0.15; }
                    let ember = fract(sin(dot(cell_coord + floor(anim_t * 6.0), vec2<f32>(12.9898, 78.233))) * 43758.5453);
                    if (ember > 0.92) { pat = 1.0; pat_sec = true; }
                } else if (style_id == 1) {
                    // Sniper: crosshair axes + range tick notches on compass
                    let axis_x = abs(px_from_center.x) < 0.9;
                    let axis_y = abs(px_from_center.y) < 0.9;
                    if ((axis_x || axis_y) && px_radius > max_px_r * 0.22 && (i32(px_radius) % 3) != 0) {
                        pat = 0.92;
                    }
                    if (abs(abs(px_from_center.x) - abs(px_from_center.y)) < 1.3 && rim_dist < 5.5) {
                        pat = 1.0; pat_sec = true;
                    }
                } else if (style_id == 2) {
                    // Frost: 6-point crystal spokes + faceted glints
                    let hex_ang = abs(cos(s_ang * 3.0 + anim_t * 0.5));
                    if (hex_ang > 0.88 && px_radius > max_px_r * 0.22) { pat = 0.86; pat_sec = hex_ang > 0.95; }
                    if ((i32(cell_coord.x + cell_coord.y) % 6) == 0 && (i32(cell_coord.x - cell_coord.y + 100.0) % 6) == 0) {
                        pat = 0.98; pat_sec = true;
                    }
                } else if (style_id == 3) {
                    // Tempo Wind: spinning cyclone blades along rim + swirling inner arcs
                    let spin = cos(s_ang * 4.0 - anim_t * 9.0 + px_radius * 0.14);
                    if (spin > 0.60 && px_radius > max_px_r * 0.22) { pat = 0.86; pat_sec = spin > 0.86; }
                } else if (style_id == 4) {
                    // Heavy Brawl: diagonal hazard rim stripes + seismic ring
                    let notch = ((i32(floor((s_ang + 3.14159) * 3.82))) % 2) == 0;
                    if (rim_dist < 5.2 && notch) { pat = 0.90; pat_sec = true; }
                    if (abs(px_radius - max_px_r * 0.56) < 1.3) { pat = 0.72; }
                } else if (style_id == 5) {
                    // Command Aura: clean single perimeter ring, zero interior concentric lines or ticks
                    pat = 0.0;
                    pat_sec = false;
                } else {
                    // Arcane Hex: rotating 4-point runic hex lattice + diamond rim pips
                    let rot_a = s_ang + anim_t * 1.8;
                    let star = abs(cos(rot_a * 2.0));
                    if (star > 0.90 && px_radius > max_px_r * 0.25) { pat = 0.88; pat_sec = true; }
                    let pip = abs(sin(s_ang * 4.0 + anim_t * 1.2)) > 0.90 && rim_dist < 5.0;
                    if (pip) { pat = 1.0; pat_sec = true; }
                }

                let is_cmd_aura = style_id == 5;
                let compass_pip = (!is_cmd_aura) && rim_dist < 4.0 && (abs(px_from_center.x) < 1.6 || abs(px_from_center.y) < 1.6);
                let fade_out = select(1.0, (1.0 - impact_t) * (1.0 - impact_t * 0.55), is_impact);

                if (is_outline) {
                    alpha = select(0.92, 0.34, is_cmd_aura) * fade_out;
                    col = mix(p_col, s_col, 0.35);
                } else if (is_border) {
                    alpha = select(select(0.92, 0.98, is_impact || sweep_prog > 0.80), 0.42, is_cmd_aura) * fade_out;
                    col = select(p_col, team_pip_col, compass_pip && rim_dist < 2.6);
                    if (!is_cmd_aura && is_impact && impact_t < 0.38) { col = mix(col, hot, 0.72); }
                } else if (!is_cmd_aura && !is_ring && !is_preview && !is_impact && sweep_rim < 1.5) {
                    alpha = 0.96;
                    col = mix(s_col, hot, 0.75);
                } else if (pat > 0.05) {
                    alpha = (select(0.46, 0.72, is_impact) * pat + select(0.0, 0.16, px_radius <= sweep_px)) * fade_out;
                    col = select(p_col, s_col, pat_sec);
                    if (is_impact && impact_t < 0.30) { col = mix(col, hot, 0.60); }
                } else if (is_impact) {
                    alpha = select(0.52, 0.12, is_cmd_aura) * fade_out;
                    col = select(mix(p_col, hot, max(0.0, 1.0 - impact_t * 2.1)), p_col, is_cmd_aura);
                } else if (px_radius <= sweep_px && !is_preview) {
                    alpha = (0.34 + 0.16 * sweep_prog) * select(1.0, 0.16, is_cmd_aura);
                    col = p_col;
                } else {
                    alpha = select(0.22, 0.28, is_preview) * select(1.0, 0.22, is_cmd_aura);
                    col = p_col;
                }
                alpha = alpha * opacity_mult;
            }
        } else {
            // Oriented Box Corridor: +x is travel direction, y is lateral half-width
            let border_thick = select(2.6, 1.5, grid_dims.y <= 10.0);
            let min_edge = min(edge_px.x, edge_px.y);
            let is_outline = min_edge < 0.5;
            let is_border = (!is_outline) && min_edge < border_thick;
            let fill_u = clamp(sweep_prog, 0.0, 1.0);
            let swept = snap_uv.x <= fill_u;
            let sweep_px_d = abs((snap_uv.x - fill_u) * grid_dims.x);

            // Team corner pips on casting base edge (left end)
            let is_base_pip = snap_uv.x < 0.14 && min_edge >= 0.5 && min_edge < border_thick;
            // Tip forward chevron pointer
            let dx_tip_px = (grid_dims.x - 2.0) - cell_coord.x;
            let dy_mid_px = abs(px_from_center.y);
            let tip_arrow = dx_tip_px >= 1.0 && dx_tip_px < 6.0 && abs(dy_mid_px - dx_tip_px * 0.75) < 1.35;

            var pat = 0.0;
            var pat_sec = false;
            if (style_id == 0) {
                // Flame: stepped flame teeth along edges + scrolling ember sparks
                let tooth = fract((cell_coord.x - floor(anim_t * 14.0)) / 4.0) < 0.34 && edge_px.y < 4.2;
                let spark = fract(sin(dot(cell_coord + vec2<f32>(floor(anim_t * 9.0), 0.0), vec2<f32>(17.13, 91.7))) * 19384.2) > 0.90;
                if (tooth || spark) { pat = 0.92; pat_sec = spark; }
            } else if (style_id == 1) {
                // Sniper: precision center dashed sightline + side range ticks
                let dash_center = abs(px_from_center.y) < 0.95 && fract(cell_coord.x / 5.0) < 0.62;
                let side_tick = edge_px.y < 3.8 && fract(cell_coord.x / 8.0) < 0.18;
                if (dash_center || side_tick) { pat = 0.98; pat_sec = dash_center; }
            } else if (style_id == 2) {
                // Frost: faceted diagonal ice-crystal chevron facets
                let diag = fract((cell_coord.x + abs(px_from_center.y) * 1.4 - floor(anim_t * 6.0)) / 8.0) < 0.20;
                if (diag) { pat = 0.84; pat_sec = fract(cell_coord.x / 16.0) < 0.32; }
            } else if (style_id == 3) {
                // Tempo Wind: scrolling kinetic speed chevrons >>>
                let chev = abs(fract((cell_coord.x - abs(px_from_center.y) * 0.9 - anim_t * 22.0) / 9.0) - 0.5) * 9.0;
                if (chev < 1.35) { pat = 0.90; pat_sec = true; }
            } else if (style_id == 4) {
                // Heavy Brawl: thick hazard bracket corners + heavy diagonal tread stripes
                let corner_br = (edge_px.x < 5.5 && edge_px.y < 4.5);
                let tread = fract((cell_coord.x + cell_coord.y) / 7.0) < 0.32 && edge_px.y < 5.0;
                if (corner_br || tread) { pat = 0.88; pat_sec = corner_br; }
            } else if (style_id == 5) {
                // Command Aura: clean lane border without repeating interior rungs
                pat = 0.0;
            } else {
                // Arcane Hex: checkered diamond rune rail + center sigil trail
                let diamond = (fract(cell_coord.x / 6.0) < 0.24) && (fract(abs(px_from_center.y) / 4.0) < 0.32);
                if (diamond) { pat = 0.92; pat_sec = true; }
            }

            let fade_out = select(1.0, (1.0 - impact_t) * (1.0 - impact_t * 0.55), is_impact);
            if (is_outline) {
                alpha = 0.94 * fade_out;
                col = mix(p_col, s_col, 0.35);
            } else if (is_base_pip) {
                alpha = 0.96 * fade_out;
                col = team_pip_col;
            } else if (is_border || tip_arrow) {
                alpha = select(0.94, 0.99, is_impact || sweep_prog > 0.80) * fade_out;
                col = select(p_col, s_col, tip_arrow);
                if (is_impact && impact_t < 0.38) { col = mix(col, hot, 0.72); }
            } else if (!is_preview && !is_impact && sweep_px_d < 1.6) {
                alpha = 0.96;
                col = mix(s_col, hot, 0.75);
            } else if (pat > 0.05) {
                alpha = (select(0.46, 0.72, is_impact) * pat + select(0.0, 0.16, swept)) * fade_out;
                col = select(p_col, s_col, pat_sec);
                if (is_impact && impact_t < 0.30) { col = mix(col, hot, 0.60); }
            } else if (is_impact) {
                alpha = 0.52 * fade_out;
                col = mix(p_col, hot, max(0.0, 1.0 - impact_t * 2.1));
            } else if (swept && !is_preview) {
                alpha = 0.36 + 0.16 * sweep_prog;
                col = p_col;
            } else {
                alpha = select(0.24, 0.30, is_preview);
                col = p_col;
            }
            alpha = alpha * opacity_mult;
        }
    } else if (kind >= 32 && kind <= 51) {
        // 32..=38: Hitbox-Fitted Corridor Cast VFX (style = kind - 32, params.w < 0 => muzzle wave)
        // 40..=46: Hitbox-Fitted Radial / Front-180° Cast VFX (style = kind - 40, params.w < 0 => front 180° arc)
        // 48:      Lingering Fire Prison Hollow Ring Band (params.z = diam_px, params.w = ratio)
        // 49:      Lingering Blazing Pace Fire Trail Patch (params.z = diam_px)
        // 50:      Lingering Kai Ignition Zone (params.x < 1.0 fuse, >= 1.0 eruption)
        // 51:      Lingering Kai Fire Wall Barrier (params.z = w_px, params.w = h_px)
        let raw_prog = params.x;
        let cast_prog = clamp(raw_prog, 0.0, 1.0);
        let opacity_mult = clamp(primary_color.a, 0.0, 1.0);
        let p_col = max(primary_color.rgb, vec3<f32>(0.0));
        let s_col = max(secondary_color.rgb, vec3<f32>(0.0));
        let hi_col = mix(s_col, hot, 0.42);
        let anim_t = max(abs(secondary_color.a) - 1.0, 0.0);

        let is_corridor = (kind >= 32 && kind <= 38) || kind == 51;
        let is_muzzle = (kind >= 32 && kind <= 38) && params.w < 0.0;
        let is_front_arc = (kind >= 40 && kind <= 46) && params.w < 0.0;
        let dims_px = vec2<f32>(max(params.z, 8.0), max(abs(params.w), 8.0));
        let box_dims = select(vec2<f32>(dims_px.x, dims_px.x), dims_px, is_corridor);

        let cell_px = 2.0;
        let grid_dims = max(floor(box_dims / cell_px), vec2<f32>(4.0, 4.0));
        let cell_coord = clamp(floor(mesh.uv * grid_dims), vec2<f32>(0.0, 0.0), grid_dims - vec2<f32>(1.0, 1.0));
        let snap_uv = (cell_coord + vec2<f32>(0.5, 0.5)) / grid_dims;
        let half_grid = grid_dims * 0.5;
        let px_from_center = (cell_coord + vec2<f32>(0.5, 0.5)) - half_grid;
        let edge_px = min(
            vec2<f32>(cell_coord.x, grid_dims.x - 1.0 - cell_coord.x),
            vec2<f32>(cell_coord.y, grid_dims.y - 1.0 - cell_coord.y)
        );
        let px_radius = length(px_from_center);
        let max_px_r = max(min(half_grid.x, half_grid.y), 3.0);
        let cell_hash = fract(sin(dot(cell_coord + vec2<f32>(floor(anim_t * 14.0), 3.0), vec2<f32>(12.9898, 78.233))) * 43758.5453);
        let static_hash = fract(sin(dot(cell_coord, vec2<f32>(37.1, 91.7))) * 29384.71);

        if (kind >= 32 && kind <= 38) {
            let style_id = kind - 32;
            let ny = px_from_center.y / max(half_grid.y, 1.0); // -1..1 lateral
            let abs_ny = abs(ny);
            let u = snap_uv.x; // 0 (caster) -> 1 (tip)
            let front_u = select(clamp(0.84 + cast_prog * 1.4, 0.84, 1.02), clamp(0.35 + cast_prog * 1.45, 0.35, 1.02), is_muzzle);
            let flash = max(0.0, 1.0 - cast_prog * 4.5);
            let decay = 1.0 - cast_prog * cast_prog;
            let lane_env = select(1.0, clamp(1.10 - u * 0.68, 0.28, 1.0), is_muzzle);
            let ahead_fade = select(0.0, 1.0, u <= front_u);
            let dissolve_cut = step(cast_prog * 0.82, static_hash * 0.55 + (1.0 - abs_ny) * 0.55);

            var fill = 0.0;
            var tone = 0.0; // 0=p_col, 1=s_col, 2=hi_col, 3=hot, -1=ink

            if (style_id == 0) {
                // Flame: undulating fiery body + serrated flame teeth + thin hot spine + dark char rim
                let flame_wave = 0.82 + 0.14 * sin(cell_coord.x * 0.42 - anim_t * 18.0 + cast_prog * 6.0);
                let muzzle_taper = select(1.0, clamp(1.06 - u * 0.48, 0.45, 1.0), is_muzzle);
                let reach_y = flame_wave * muzzle_taper;
                if (abs_ny <= reach_y) {
                    let edge_d = reach_y - abs_ny;
                    if (edge_d < 0.10 || edge_px.x < 1.0) {
                        fill = 0.90; tone = -1.0;
                    } else if (abs_ny < 0.15 * muzzle_taper) {
                        fill = 0.96; tone = 3.0;
                    } else if (abs_ny < 0.36 * muzzle_taper || edge_d < 0.24) {
                        fill = 0.86; tone = select(1.0, 2.0, abs_ny < 0.24);
                    } else {
                        fill = 0.62; tone = 0.0;
                    }
                } else if (cell_hash > 0.92 && abs_ny < 0.98) {
                    fill = 0.88; tone = 3.0;
                }
            } else if (style_id == 1) {
                // Sniper: thin white-hot laser core + inner beam + ionized wake + mach chevrons + ink rails
                let core_h = select(0.15, 0.22, is_muzzle) * (1.0 - cast_prog * 0.25);
                let inner_h = 0.34 * select(1.0, clamp(1.05 - u * 0.45, 0.45, 1.0), is_muzzle);
                let wing_h = 0.88 * select(1.0, clamp(1.08 - u * 0.52, 0.35, 1.0), is_muzzle);
                let chev = abs(fract((cell_coord.x - abs(px_from_center.y) * 1.15 - cast_prog * 24.0) / 10.0) - 0.5) * 10.0;
                if (abs_ny <= core_h) {
                    fill = 0.98; tone = 3.0;
                } else if (abs_ny <= inner_h) {
                    fill = 0.88; tone = 1.0;
                } else if (abs_ny <= wing_h) {
                    if (chev < 1.5) {
                        fill = 0.84; tone = 2.0;
                    } else {
                        fill = 0.50; tone = 0.0;
                    }
                } else if (abs_ny <= 0.96) {
                    fill = 0.84; tone = -1.0;
                }
            } else if (style_id == 2) {
                // Frost: faceted glacial lance + crystal chevrons + thin ice spire + ink outline
                let crystal_w = (0.88 - 0.14 * abs(sin(cell_coord.x * 0.30))) * clamp(1.10 - u * 0.32, 0.48, 1.0);
                let facet = abs(fract((cell_coord.x + abs(px_from_center.y) * 1.4 - cast_prog * 8.0) / 7.0) - 0.5);
                if (abs_ny <= crystal_w) {
                    if (crystal_w - abs_ny < 0.10) {
                        fill = 0.88; tone = -1.0;
                    } else if (abs_ny < 0.14) {
                        fill = 0.96; tone = 3.0;
                    } else if (facet < 0.14) {
                        fill = 0.86; tone = 1.0;
                    } else {
                        fill = 0.56; tone = 0.0;
                    }
                }
            } else if (style_id == 3) {
                // Tempo Wind: vibrant slipstream + curved supersonic slash chevrons + thin hot streak
                let chev = abs(fract((cell_coord.x - abs(px_from_center.y) * 0.85 - cast_prog * 28.0) / 8.0) - 0.5) * 8.0;
                if (abs_ny <= 0.92) {
                    if (abs_ny > 0.86) {
                        fill = 0.86; tone = -1.0;
                    } else if (abs_ny < 0.12) {
                        fill = 0.95; tone = 3.0;
                    } else if (chev < 1.8) {
                        fill = 0.86; tone = select(1.0, 2.0, chev < 0.9);
                    } else {
                        fill = 0.46; tone = 0.0;
                    }
                }
            } else if (style_id == 4) {
                // Heavy Brawl: bold impact sweep across corridor + leading crescent cleave + thick ink rim
                let slash_band = abs((u - front_u * 0.82) + abs_ny * abs_ny * 0.32);
                let teeth = fract((cell_coord.x + cell_coord.y) / 6.0) < 0.32;
                if (abs_ny <= 0.92) {
                    if (abs_ny > 0.85 || edge_px.x < 1.2 || (slash_band > 0.21 && slash_band < 0.27)) {
                        fill = 0.92; tone = -1.0;
                    } else if (slash_band < 0.08) {
                        fill = 0.98; tone = 3.0;
                    } else if (slash_band < 0.21 || teeth) {
                        fill = 0.86; tone = select(1.0, 2.0, slash_band < 0.15);
                    } else {
                        fill = 0.58; tone = 0.0;
                    }
                }
            } else if (style_id == 5) {
                // Command Aura: translucent tactical lane + bright advancing sonic arcs
                let sonic = abs(fract((cell_coord.x - abs(px_from_center.y) * 0.55 - cast_prog * 18.0) / 8.0) - 0.5) * 8.0;
                if (abs_ny <= 0.92) {
                    if (abs_ny > 0.86) {
                        fill = 0.84; tone = -1.0;
                    } else if (sonic < 1.8 || edge_px.y < 1.6) {
                        fill = 0.86; tone = select(1.0, 2.0, sonic < 0.8);
                    } else {
                        fill = 0.44; tone = 0.0;
                    }
                }
            } else {
                // Arcane Hex: rich dark-magic wake + zigzag lightning bolt + diamond runes
                let zig = sin(cell_coord.x * 0.45 + anim_t * 22.0) * 0.38;
                let bolt_d = abs(ny - zig);
                let diamond = (fract(cell_coord.x / 7.0) < 0.28) && (fract(abs(px_from_center.y) / 4.5) < 0.35);
                if (bolt_d < 0.14) {
                    fill = 0.96; tone = select(2.0, 3.0, bolt_d < 0.07);
                } else if (abs_ny <= 0.88) {
                    if (diamond) {
                        fill = 0.84; tone = 1.0;
                    } else {
                        fill = 0.52; tone = 0.0;
                    }
                } else if (abs_ny <= 0.95) {
                    fill = 0.84; tone = -1.0;
                }
            }

            if (fill > 0.01 && ahead_fade > 0.5 && (dissolve_cut > 0.5 || flash > 0.15)) {
                let c_out = select(
                    select(select(select(p_col, s_col, tone > 0.5), hi_col, tone > 1.5), hot, tone > 2.5),
                    ink,
                    tone < -0.5
                );
                col = mix(c_out, hot, flash * 0.28 * step(-0.2, tone));
                alpha = fill * decay * lane_env * opacity_mult;
            }
        } else if (kind >= 40 && kind <= 46) {
            // Radial Circle & Front-180° Arc Cast VFX
            let style_id = kind - 40;
            let arc_ok = (!is_front_arc) || (px_from_center.x >= -0.6);
            if (px_radius <= max_px_r && arc_ok) {
                let s_ang = atan2(px_from_center.y, px_from_center.x);
                let nr = px_radius / max_px_r; // 0..1
                let shock_r = clamp(0.64 + 0.34 * sqrt(cast_prog), 0.64, 0.98);
                let shock_d = abs(nr - shock_r);
                let rim_dist = max_px_r - px_radius;
                let chord_dist = select(1000.0, px_from_center.x + 0.6, is_front_arc);
                let flash = max(0.0, 1.0 - cast_prog * 4.5);
                let decay = 1.0 - cast_prog * cast_prog;
                let serration = sin(s_ang * 10.0 + anim_t * 14.0) * 0.06;

                var fill = 0.0;
                var tone = 0.0;

                if (style_id != 5 && (rim_dist < 1.2 || (is_front_arc && chord_dist < 1.4))) {
                    fill = 0.92; tone = -1.0;
                } else if (style_id != 5 && shock_d < 0.065) {
                    fill = 0.95; tone = select(1.0, 3.0, shock_d < 0.032);
                } else if (nr <= 0.98) {
                    if (style_id == 0) {
                        // Flame detonation: scorching flame tongues across full radius + tight core
                        let tongue = sin(s_ang * 9.0 - cast_prog * 8.0) * 0.12;
                        let wave = abs(nr - (shock_r * 0.64 + tongue));
                        if (nr < 0.16) {
                            fill = 0.96; tone = 3.0;
                        } else if (wave < 0.11 || nr > shock_r - 0.10 + serration) {
                            fill = 0.86; tone = select(1.0, 2.0, wave < 0.06);
                        } else if (cell_hash > 0.92) {
                            fill = 0.88; tone = 3.0;
                        } else {
                            fill = 0.56; tone = 0.0;
                        }
                    } else if (style_id == 1) {
                        // Sniper shock-burst: crosshair axes + translucent blast fill
                        let cross = abs(px_from_center.x) < 1.5 || abs(px_from_center.y) < 1.5;
                        if (nr < 0.16) {
                            fill = 0.96; tone = 3.0;
                        } else if (cross) {
                            fill = 0.88; tone = 2.0;
                        } else {
                            fill = 0.48; tone = 0.0;
                        }
                    } else if (style_id == 2) {
                        // Frost Nova: 6-point shattering ice crystal spikes
                        let star = abs(cos(s_ang * 3.0));
                        if (nr < 0.16) {
                            fill = 0.95; tone = 3.0;
                        } else if (star > 0.72) {
                            fill = 0.88; tone = select(1.0, 2.0, star > 0.88);
                        } else {
                            fill = 0.50; tone = 0.0;
                        }
                    } else if (style_id == 3) {
                        // Tempo Wind: swirling hurricane blades
                        let blade = cos(s_ang * 4.0 - cast_prog * 14.0 + nr * 4.0);
                        if (nr < 0.15) {
                            fill = 0.95; tone = 3.0;
                        } else if (blade > 0.25) {
                            fill = 0.86; tone = select(1.0, 2.0, blade > 0.70);
                        } else {
                            fill = 0.46; tone = 0.0;
                        }
                    } else if (style_id == 4) {
                        // Heavy Brawl: sweeping crescent smash + radial cleave spikes
                        let spike = cos(s_ang * 12.0);
                        let inner_ring = abs(nr - shock_r * 0.60) < 0.08;
                        if (nr < 0.16) {
                            fill = 0.96; tone = 3.0;
                        } else if (inner_ring || spike > 0.48) {
                            fill = 0.88; tone = select(1.0, 2.0, inner_ring || spike > 0.78);
                        } else {
                            fill = 0.54; tone = 0.0;
                        }
                    } else if (style_id == 5) {
                        // Command Aura: clean perimeter glow + quiet translucent wash, no interior rings/lines
                        let edge_glow = smoothstep(0.84, 0.99, nr);
                        fill = 0.05 + 0.34 * edge_glow;
                        tone = select(0.0, 1.0, nr > 0.92);
                    } else {
                        // Arcane Hex: rotating 4-point runic star detonation
                        let star = abs(cos((s_ang + cast_prog * 2.5) * 2.0));
                        if (nr < 0.15) {
                            fill = 0.94; tone = 3.0;
                        } else if (star > 0.76) {
                            fill = 0.88; tone = select(1.0, 2.0, star > 0.90);
                        } else {
                            fill = 0.50; tone = 0.0;
                        }
                    }
                }

                if (fill > 0.01) {
                    let c_out = select(
                        select(select(select(p_col, s_col, tone > 0.5), hi_col, tone > 1.5), hot, tone > 2.5),
                        ink,
                        tone < -0.5
                    );
                    col = mix(c_out, hot, flash * 0.28 * step(-0.2, tone));
                    alpha = fill * decay * opacity_mult;
                }
            }
        } else if (kind == 48) {
            // 48: Lingering Fire Prison Hollow Flame Ring Band
            let rim_dist = max_px_r - px_radius;
            let ring_thick_px = max(clamp(params.w, 0.06, 0.45) * max_px_r * 1.15, 3.0);
            let inner_bound = max_px_r - ring_thick_px * 2.0;
            if (px_radius <= max_px_r && px_radius >= inner_bound) {
                let s_ang = atan2(px_from_center.y, px_from_center.x);
                let band_w = max(max_px_r - inner_bound, 2.0);
                let band_u = (px_radius - inner_bound) / band_w;
                let lick = sin(s_ang * 12.0 + anim_t * 10.0) * 0.16 + cos(s_ang * 7.0 - anim_t * 7.0) * 0.10;
                let mid_d = abs(band_u - 0.5 + lick * 0.45);
                if (rim_dist < 1.1 || (px_radius - inner_bound) < 1.1) {
                    col = ink;
                    alpha = 0.90 * opacity_mult;
                } else if (mid_d < 0.085) {
                    col = hot;
                    alpha = 0.92 * opacity_mult;
                } else if (mid_d < 0.28 || cell_hash > 0.86) {
                    col = s_col;
                    alpha = 0.84 * opacity_mult;
                } else {
                    col = p_col;
                    alpha = 0.72 * opacity_mult;
                }
            }
        } else if (kind == 49) {
            // 49: Lingering Blazing Pace Fire Trail Patch
            let rim_dist = max_px_r - px_radius;
            let s_ang = atan2(px_from_center.y, px_from_center.x);
            let wobble = 1.6 * sin(s_ang * 7.0 + anim_t * 9.5);
            if (px_radius <= max_px_r + min(wobble, 0.0)) {
                let nr = px_radius / max_px_r;
                if (rim_dist < 1.1 + max(wobble, 0.0) * 0.4) {
                    col = ink;
                    alpha = 0.88 * opacity_mult;
                } else if (cell_hash > 0.92 || nr < 0.16) {
                    col = hot;
                    alpha = 0.90 * opacity_mult;
                } else if (nr < 0.54 + 0.12 * sin(s_ang * 5.0 + anim_t * 8.0)) {
                    col = s_col;
                    alpha = 0.84 * opacity_mult;
                } else {
                    col = p_col;
                    alpha = 0.62 * opacity_mult;
                }
            }
        } else if (kind == 50) {
            // 50: Lingering Kai Ignition Zone (raw_prog < 1.0 = fuse countdown, >= 1.0 = active eruption)
            if (px_radius <= max_px_r) {
                let s_ang = atan2(px_from_center.y, px_from_center.x);
                let nr = px_radius / max_px_r;
                let rim_dist = max_px_r - px_radius;
                if (raw_prog < 1.0) {
                    let fuse_p = clamp(raw_prog, 0.0, 1.0);
                    let pulse_r = clamp(0.92 - fuse_p * 0.72, 0.16, 0.92);
                    let crack = abs(cos(s_ang * 4.0 + nr * 5.0 - anim_t * 4.0)) > 0.88;
                    if (abs(nr - pulse_r) < 0.08) {
                        col = mix(s_col, hot, fuse_p);
                        alpha = 0.90 * opacity_mult;
                    } else if (crack || cell_hash > (0.94 - fuse_p * 0.18)) {
                        col = select(p_col, s_col, fuse_p > 0.55);
                        alpha = (0.65 + 0.25 * fuse_p) * opacity_mult;
                    } else if (rim_dist < 1.4) {
                        col = ink;
                        alpha = 0.86 * opacity_mult;
                    }
                } else {
                    let roar = sin(nr * 15.0 - anim_t * 16.0 + sin(s_ang * 6.0) * 1.4);
                    if (rim_dist < 1.4) {
                        col = ink;
                        alpha = 0.92 * opacity_mult;
                    } else if (nr < 0.16 || cell_hash > 0.91) {
                        col = select(hi_col, hot, nr < 0.11 || cell_hash > 0.94);
                        alpha = 0.92 * opacity_mult;
                    } else if (roar > 0.18) {
                        col = s_col;
                        alpha = 0.84 * opacity_mult;
                    } else {
                        col = p_col;
                        alpha = 0.68 * opacity_mult;
                    }
                }
            }
        } else if (kind == 51) {
            // 51: Lingering Kai Fire Wall Barrier (corridor w_px x h_px)
            let min_edge = min(edge_px.x, edge_px.y);
            let ny = abs(px_from_center.y) / max(half_grid.y, 1.0);
            let flame_curl = 0.16 * sin(cell_coord.x * 0.35 - anim_t * 14.0);
            let prism_node = (abs(snap_uv.x - 0.5) < 0.035 || abs(snap_uv.x - 0.22) < 0.028 || abs(snap_uv.x - 0.78) < 0.028) && ny < 0.42;
            if (min_edge < 0.8) {
                col = ink;
                alpha = 0.90 * opacity_mult;
            } else if (ny + flame_curl * 0.5 < 0.13 || prism_node) {
                col = select(hi_col, hot, prism_node || ny < 0.08);
                alpha = 0.92 * opacity_mult;
            } else if (ny + flame_curl < 0.58 || cell_hash > 0.86) {
                col = s_col;
                alpha = 0.86 * opacity_mult;
            } else {
                col = p_col;
                alpha = 0.74 * opacity_mult;
            }
        }
    } else {
        // 31+: Fallback legacy AoE Magic Circle Telegraph (r 0..1, prog = charge sweep)
        let outer_rim = abs(r - 0.93);
        let charge_r = prog * 0.91;
        let charge_rim = abs(r - charge_r);
        let notches = step(0.84, abs(cos(raw_ang * 4.0 + prog * 3.14)));
        if (r <= 0.97) {
            if (outer_rim < 0.042 || (r > 0.80 && r < 0.91 && notches > 0.5)) {
                alpha = 0.90;
                col = mix(primary_color.rgb, hot, step(0.84, prog));
            } else if (charge_rim < 0.045) {
                alpha = 0.92;
                col = hot;
            } else if (r < charge_r) {
                alpha = 0.24 + 0.16 * (r / max(charge_r, 0.05));
                col = primary_color.rgb;
            } else {
                alpha = 0.10;
                col = primary_color.rgb;
            }
        }
    }

    if (alpha <= 0.01) {
        discard;
    }
    return vec4<f32>(col, alpha);
}
