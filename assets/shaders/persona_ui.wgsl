#import bevy_ui::ui_vertex_output::UiVertexOutput

struct PersonaUiUniforms {
    fill_color: vec4<f32>,
    accent_color: vec4<f32>,
    border_color: vec4<f32>,
    shadow_color: vec4<f32>,
    // x: kind (0=Card, 1=RosterLeft, 2=RosterRight, 3=ScoreVersus, 4=StrikeBtn, 5=ModalShell, 6=SubPanel, 7=StatGauge)
    // y: skew_px (or segment_count for StatGauge), z: halftone_alpha, w: header_px / bar_px / ratio
    params: vec4<f32>,
};

@group(1) @binding(0)
var<uniform> mat: PersonaUiUniforms;

fn edge_dist(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let e = b - a;
    let n = normalize(vec2<f32>(e.y, -e.x));
    return dot(p - a, n);
}

fn sd_quad(p: vec2<f32>, v0: vec2<f32>, v1: vec2<f32>, v2: vec2<f32>, v3: vec2<f32>) -> f32 {
    return max(
        max(edge_dist(p, v0, v1), edge_dist(p, v1, v2)),
        max(edge_dist(p, v2, v3), edge_dist(p, v3, v0))
    );
}

fn sd_hex(
    p: vec2<f32>,
    v0: vec2<f32>,
    v1: vec2<f32>,
    v2: vec2<f32>,
    v3: vec2<f32>,
    v4: vec2<f32>,
    v5: vec2<f32>,
) -> f32 {
    let d0 = max(max(edge_dist(p, v0, v1), edge_dist(p, v1, v2)), edge_dist(p, v2, v3));
    let d1 = max(max(edge_dist(p, v3, v4), edge_dist(p, v4, v5)), edge_dist(p, v5, v0));
    return max(d0, d1);
}

fn sd_shard(p: vec2<f32>, sz: vec2<f32>, kind: i32) -> f32 {
    if kind == 0 {
        let l = 2.0;
        let r = sz.x - 5.0;
        let t = 2.0;
        let b = sz.y - 5.0;
        let bev = min(14.0, min(sz.x, sz.y) * 0.14);
        let notch = min(14.0, min(sz.x, sz.y) * 0.14);
        return sd_hex(
            p,
            vec2<f32>(l + bev, t),
            vec2<f32>(r, t),
            vec2<f32>(r, b - notch),
            vec2<f32>(r - notch, b),
            vec2<f32>(l, b),
            vec2<f32>(l, t + bev),
        );
    } else if kind == 1 {
        let l = 2.0;
        let r = sz.x - 4.0;
        let t = 2.0;
        let b = sz.y - 4.0;
        let sk = min(abs(mat.params.y), sz.x * 0.18);
        return sd_quad(
            p,
            vec2<f32>(l + sk, t),
            vec2<f32>(r, t),
            vec2<f32>(r - sk, b),
            vec2<f32>(l, b),
        );
    } else if kind == 2 {
        let l = 2.0;
        let r = sz.x - 4.0;
        let t = 2.0;
        let b = sz.y - 4.0;
        let sk = min(abs(mat.params.y), sz.x * 0.18);
        return sd_quad(
            p,
            vec2<f32>(l, t),
            vec2<f32>(r - sk, t),
            vec2<f32>(r, b),
            vec2<f32>(l + sk, b),
        );
    } else if kind == 3 {
        let l = 2.0;
        let r = sz.x - 2.0;
        let t = 2.0;
        let b = sz.y - 4.0;
        let wing = min(14.0, sz.x * 0.11);
        return sd_quad(
            p,
            vec2<f32>(l, t),
            vec2<f32>(r, t),
            vec2<f32>(r - wing, b),
            vec2<f32>(l + wing, b),
        );
    } else if kind == 4 {
        let l = 2.0;
        let r = sz.x - 4.0;
        let t = 2.0;
        let b = sz.y - 4.0;
        let sk = min(13.0, sz.x * 0.18);
        return sd_quad(
            p,
            vec2<f32>(l + sk, t),
            vec2<f32>(r, t),
            vec2<f32>(r - sk, b),
            vec2<f32>(l, b),
        );
    } else if kind == 5 || kind == 6 {
        let l = 2.0;
        let r = sz.x - 5.0;
        let t = 2.0;
        let b = sz.y - 5.0;
        let cut = select(min(10.0, min(sz.x, sz.y) * 0.12), min(18.0, min(sz.x, sz.y) * 0.14), kind == 5);
        return sd_hex(
            p,
            vec2<f32>(l + cut, t),
            vec2<f32>(r, t),
            vec2<f32>(r, b - cut),
            vec2<f32>(r - cut, b),
            vec2<f32>(l, b),
            vec2<f32>(l, t + cut),
        );
    } else {
        let l = 1.0;
        let r = sz.x - 1.0;
        let t = 1.0;
        let b = sz.y - 1.0;
        let sk = min(4.0, sz.y * 0.45);
        return sd_quad(
            p,
            vec2<f32>(l + sk, t),
            vec2<f32>(r, t),
            vec2<f32>(r - sk, b),
            vec2<f32>(l, b),
        );
    }
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let sz = max(in.size, vec2<f32>(1.0, 1.0));
    let p = in.uv * sz;
    let kind = i32(round(mat.params.x));

    // Kind 7: Dark Night-Stadium Skewed Stat Bar (smooth bar when segs <= 1.5, segmented when segs > 1.5)
    if kind == 7 {
        let segs = round(mat.params.y);
        let ratio = clamp(mat.params.w, 0.0, 1.0);
        let u = p.x / sz.x;
        let v = p.y / sz.y;
        let skewed_u = clamp(u + (v - 0.5) * (sz.y / sz.x) * 0.65, 0.0, 1.0);
        if segs <= 1.5 {
            var track_col = mix(vec3<f32>(0.042, 0.060, 0.110), vec3<f32>(0.028, 0.040, 0.075), v);
            if skewed_u <= ratio {
                var fill_col = mix(mat.fill_color.rgb * 1.12, mat.fill_color.rgb * 0.80, v);
                if skewed_u > max(0.0, ratio - 0.022) && ratio > 0.04 {
                    fill_col = mix(fill_col, vec3<f32>(1.0), 0.45);
                } else if v < 0.28 {
                    fill_col = mix(fill_col, vec3<f32>(1.0), 0.18);
                }
                track_col = fill_col;
            }
            return vec4<f32>(track_col, mat.fill_color.a);
        }
        let seg_pos = skewed_u * max(segs, 2.0);
        let seg_idx = floor(seg_pos);
        let seg_f = fract(seg_pos);
        let gap = 0.14;
        if seg_f < gap * 0.5 || seg_f > (1.0 - gap * 0.5) {
            return vec4<f32>(0.025, 0.038, 0.072, 0.96);
        }
        var cell_col = mix(vec3<f32>(0.075, 0.105, 0.185), vec3<f32>(0.055, 0.080, 0.145), v);
        if ratio >= (seg_idx + 0.12) / segs {
            cell_col = mix(mat.fill_color.rgb * 1.10, mat.fill_color.rgb * 0.78, v);
            if v < 0.30 {
                cell_col = mix(cell_col, vec3<f32>(1.0), 0.22);
            }
        }
        return vec4<f32>(cell_col, mat.fill_color.a);
    }

    let shadow_off = select(vec2<f32>(3.0, 4.0), vec2<f32>(3.5, 4.0), kind == 4);
    let d_body = sd_shard(p, sz, kind);
    let d_shadow = sd_shard(p - shadow_off, sz, kind);

    let body_cov = 1.0 - smoothstep(-0.75, 0.75, d_body);
    let shadow_cov = (1.0 - smoothstep(-0.75, 0.75, d_shadow)) * (mat.shadow_color.a * 0.68);

    let v_norm = clamp(p.y / sz.y, 0.0, 1.0);
    let u_norm = clamp(p.x / sz.x, 0.0, 1.0);
    // Clean, smooth matte slate-obsidian fill (zero procedural stripes or dot grids)
    var col = mix(mat.fill_color.rgb * 1.04, mat.fill_color.rgb * 0.92, v_norm);

    if kind == 0 {
        // Clean Matte Night-Stadium Card: Smooth angled header blade + crisp corner brackets
        let hdr_h = max(mat.params.w, 26.0);
        let hdr_edge = hdr_h - (p.x / sz.x) * 8.0 + 4.0;
        let slash_d = p.y - hdr_edge;

        if slash_d < 0.0 {
            let sweep = clamp(p.x / sz.x, 0.0, 1.0);
            col = mix(mat.accent_color.rgb * 0.80, mat.accent_color.rgb * 1.04, sweep);
        } else if v_norm > 0.92 {
            col = col * 0.84;
        }

        let tr_tick = (p.x > sz.x - 24.0 && p.y < 14.0 && (p.x > sz.x - 9.0 || p.y < 6.0));
        let bl_tick = (p.x < 22.0 && p.y > sz.y - 14.0 && (p.x < 8.0 || p.y > sz.y - 7.5));
        if tr_tick || bl_tick {
            col = mix(col, mat.accent_color.rgb, 0.68);
        }

        let seam = 1.0 - smoothstep(0.8, 1.9, abs(slash_d));
        col = mix(col, mix(mat.accent_color.rgb, vec3<f32>(1.0), 0.35), seam * 0.90);
    } else if kind == 1 || kind == 2 {
        // Floating Wing Blade: 5.5px leading team blade + 1.5px lower energy rail
        let sk_px = min(abs(mat.params.y), sz.x * 0.18);
        let left_edge = 2.0 + (1.0 - v_norm) * sk_px;
        let right_edge = (sz.x - 4.0) - v_norm * sk_px;
        let in_bar = select(p.x > (right_edge - 5.5), p.x < (left_edge + 5.5), kind == 1);
        if in_bar {
            col = mix(mat.accent_color.rgb * 1.18, mat.accent_color.rgb * 0.82, v_norm);
        } else {
            let team_wash = select(clamp((u_norm - 0.50) * 1.4, 0.0, 1.0), clamp((0.50 - u_norm) * 1.4, 0.0, 1.0), kind == 1);
            col = mix(col, mat.accent_color.rgb * 0.36, team_wash * 0.45);
            if p.y > sz.y - 6.0 {
                col = mix(col, mat.accent_color.rgb, 0.72);
            }
        }
    } else if kind == 3 {
        let left_cut = sz.x * 0.30 + (p.y - sz.y * 0.5) * 0.24;
        let right_cut = sz.x * 0.70 - (p.y - sz.y * 0.5) * 0.24;
        if p.x < left_cut {
            col = mix(vec3<f32>(0.05, 0.48, 0.88), vec3<f32>(0.094, 0.643, 1.0), 1.0 - v_norm * 0.45);
        } else if p.x > right_cut {
            col = mix(vec3<f32>(0.85, 0.10, 0.26), vec3<f32>(1.0, 0.165, 0.345), 1.0 - v_norm * 0.45);
        } else {
            col = mix(vec3<f32>(0.045, 0.062, 0.105), vec3<f32>(0.028, 0.040, 0.072), v_norm);
        }
        let div_l = 1.0 - smoothstep(0.8, 1.8, abs(p.x - left_cut));
        let div_r = 1.0 - smoothstep(0.8, 1.8, abs(p.x - right_cut));
        col = mix(col, vec3<f32>(0.88, 0.94, 1.0), max(div_l, div_r) * 0.65);
    } else if kind == 4 {
        // Skewed Night-Stadium Slash Button: Smooth gradient + crisp glowing trailing slash
        if v_norm < 0.26 {
            col = mix(col, vec3<f32>(1.0), 0.14);
        } else if v_norm > 0.82 {
            col = col * 0.76;
        }
        let sk_px = min(13.0, sz.x * 0.18);
        let right_edge = (sz.x - 4.0) - v_norm * sk_px;
        if p.x > right_edge - 6.0 {
            col = mix(col, mat.accent_color.rgb, 0.94);
        }
    } else if kind == 5 {
        // Deep Solid Matte Obsidian Modal Shell with razor-sharp top accent blade (zero header stripes/washed-out band)
        if p.y < 5.5 {
            col = mat.accent_color.rgb;
        } else if mat.params.w > 1.0 && p.y < mat.params.w {
            col = mix(vec3<f32>(0.055, 0.075, 0.132), vec3<f32>(0.040, 0.056, 0.100), clamp(p.y / mat.params.w, 0.0, 1.0));
        }
    } else {
        // Kind 6: Smooth Matte Carbon Card with Solid Left Accent Bar (zero stripes)
        let bar_w = max(mat.params.w, 4.0);
        if p.x < bar_w + 2.0 {
            col = mix(mat.accent_color.rgb * 1.08, mat.accent_color.rgb * 0.82, v_norm);
        }
    }

    let rim_strength = select(select(0.28, 0.14, kind == 1 || kind == 2), 0.55, kind == 0);
    let outer_rim = smoothstep(-2.0, -0.9, d_body);
    col = mix(col, mat.border_color.rgb, outer_rim * rim_strength);

    let out_a = clamp(body_cov + shadow_cov * (1.0 - body_cov), 0.0, 1.0);
    if out_a <= 0.002 {
        discard;
    }
    let out_rgb = (col * body_cov + mat.shadow_color.rgb * shadow_cov * (1.0 - body_cov)) / out_a;
    return vec4<f32>(out_rgb, out_a * mat.fill_color.a);
}
