#import bevy_ui::ui_vertex_output::UiVertexOutput

struct PersonaUiUniforms {
    fill_color: vec4<f32>,
    accent_color: vec4<f32>,
    border_color: vec4<f32>,
    shadow_color: vec4<f32>,
    // x: kind (0=Card, 1=RosterLeft, 2=RosterRight, 3=ScoreVersus, 4=StrikeBtn, 5=ModalShell, 6=SubPanel, 7=StatGauge, 8=FullBleed)
    // y: skew_px (or segment_count for StatGauge), z: halftone_alpha, w: header_px / bar_px / ratio
    params: vec4<f32>,
};

@group(1) @binding(0)
var<uniform> mat: PersonaUiUniforms;

@group(1) @binding(1) var art: texture_2d<f32>;
@group(1) @binding(2) var art_sampler: sampler;

// Require an adjacent patch of unpainted paper before fading a light pixel.
// A glint on a tooth, hair lock or jacket is bright locally but surrounded
// by darker strokes in the coarser mip. Sample only in the legacy paper mode.
fn blank_patch(src: vec2<f32>, mip: f32) -> f32 {
    let vicinity = textureSampleLevel(art,art_sampler,src,mip).rgb;
    return min(vicinity.r,min(vicinity.g,vicinity.b));
}

fn paper_mask(src: vec2<f32>, color: vec3<f32>) -> f32 {
    let low = min(color.r,min(color.g,color.b));
    if low < 0.40 {return 0.;}
    // Only Flash Cut starts inside the top of the paper. Preserve broad
    // white hair highlights there. Keep the sample tight for the narrow gaps
    // between the glove and cheek or between the fingers and crystal.
    let white_hair = mat.shadow_color.y > 0.0;
    let d = select(5.,14.,white_hair) / vec2<f32>(textureDimensions(art));
    let mip = select(2.,3.5,white_hair);
    let a = max(blank_patch(src+vec2<f32>(d.x,0.),mip),blank_patch(src-vec2<f32>(d.x,0.),mip));
    let b = max(blank_patch(src+vec2<f32>(0.,d.y),mip),blank_patch(src-vec2<f32>(0.,d.y),mip));
    let outside = smoothstep(0.875,0.948,max(a,b));
    let chroma = max(color.r,max(color.g,color.b))-low;
    return outside * smoothstep(0.40,0.915,low) * (1.0-smoothstep(0.055,0.18,chroma));
}

// UV is local to the full card, including its rules and action.
// shadow_color stores the original image's UV origin and span for card faces.
fn card_face(uv: vec2<f32>, size: vec2<f32>, edge: f32, texel: vec4<f32>, src: vec2<f32>) -> vec4<f32> {
    let tone = mat.fill_color.rgb;
    let badge = mat.accent_color.xy;
    let foot = mat.accent_color.z;
    let disabled = mat.accent_color.w;
    let hover = mat.border_color.a;
    let rules = mat.params.y;
    let mode = mat.params.z;
    let ink = vec3<f32>(0.006,0.008,0.038);
    let ice = vec3<f32>(0.91,0.98,1.0);

    // Light the player's silhouette with a broad curve across the entire print.
    let hot = smoothstep(0.65,0.91,tone.r) * (1.0-smoothstep(0.1,0.60,tone.g));
    let sky = mix(tone,vec3<f32>(1.0,0.035,0.09),hot);
    let violet = vec3<f32>(0.07,0.027,0.38);
    let slope = uv.y + 0.33 * uv.x - 0.15 * uv.x * uv.x;
    let light = 1.0-smoothstep(0.0,0.56, length((uv-vec2<f32>(0.53,0.39))*vec2<f32>(0.71,1.02)));
    var bg = mix(violet,sky,smoothstep(-0.03,0.52,slope));
    bg *= 0.60 + 0.4*smoothstep(0.28,0.283,slope);
    let sweep = 1.0 - smoothstep(0.0,0.21,abs(slope-0.51));
    bg = mix(bg, mix(ice,sky,0.22), (sweep * sweep * 0.6 + 0.38*light*light));
    bg += 0.35 * (1.0-smoothstep(0.0,0.003,abs(slope-0.41))) * uv.x;
    let inside = all(src>=vec2<f32>(0.0)) && all(src<=vec2<f32>(1.0));
    var opacity = select(0.,texel.a,inside);
    if mode > 1.5 {
        // Temporary icons have a navy matte. Preserve their black contour.
        let dist = distance(texel.rgb, vec3<f32>(0.006,0.010,0.033));
        opacity *= smoothstep(0.013,0.028,dist);
    } else if mode > 0.5 {
        // Blend the three white-paper proofs into the stadium light.
        opacity *= 1.0-paper_mask(src,texel.rgb);
    }
    var rgb = mix(bg,texel.rgb,opacity);
    // Leave the pose visible behind the type and give the small rules high contrast.
    let small = 1.-smoothstep(0.43,0.54,rules);
    let dim = smoothstep(rules-0.20 + 0.035*small,rules+0.093,uv.y+0.024*(1.-uv.x));
    let base = ink + sky*0.011 + violet * (0.025+0.045*uv.x);
    if mode < 0.5 {
        // Printed portraits continue beneath the rules. Compress bright paint
        // there so white fabric and fire cannot wash out the small text.
        let luma = dot(rgb, vec3<f32>(0.2126,0.7152,0.0722));
        let shaded = base + rgb * (0.34 / (1.0 + 3.0*luma));
        let shade = smoothstep(rules-0.145, rules+0.013, uv.y+0.020*(1.-uv.x));
        rgb = mix(rgb,shaded,shade);
    } else {
        let through = max(0.,1.-dim);
        rgb = mix(base,rgb,through*through);
        let mist = smoothstep(0.50,1.16,uv.y+0.16*uv.x);
        rgb += sky * mist*mist * 0.105;
    }
    if foot>0. && uv.y>=1.0-foot {
        rgb = rgb * 0.60 + ink*0.40 + tone * 0.095*hover;
        if uv.y<1.0-foot+1./size.y && uv.x>0.06 && uv.x<0.94 {rgb=mix(ink,ice,0.12);}
    }
    if uv.y < badge.y && uv.x < badge.x - (uv.y/badge.y)*0.05 {
        rgb = mix(ink,rgb,0.02);
        if uv.x>badge.x - (uv.y/badge.y)*0.05-0.017 {rgb=tone;}
    }
    rgb = mix(rgb, vec3<f32>(dot(rgb,vec3<f32>(0.21,0.71,0.08))),disabled*0.60);
    let rim = mix(mix(tone,ice,0.20),ice,hover);
    rgb = mix(rgb,rim,(0.46 + hover*0.54)*(1.-smoothstep(-0.1,0.9,-edge-0.9-hover*2.)));
    return vec4<f32>(rgb,1.0-smoothstep(-1.0,0.0,edge));
}
@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let size = max(in.size, vec2<f32>(1.0));
    let xy = in.uv * size;
    let kind = i32(round(mat.params.x));
    var fill = mat.fill_color;
    if kind == 7 {
        fill = select(mat.shadow_color, fill, in.uv.x <= mat.params.w);
    }
    // A flat rounded silhouette, with a single team mark on roster and tactic panels.
    let half_size = size * 0.5;
    let r = min(10.0, min(half_size.x, half_size.y) * 0.45);
    let q = abs(xy - half_size) - half_size + vec2<f32>(r);
    let d = length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
    if kind == 8 {
        let src = mat.shadow_color.xy + mat.shadow_color.zw * in.uv;
        let px = textureSampleGrad(art, art_sampler, src,
            vec2<f32>(mat.shadow_color.z/size.x,0.0),vec2<f32>(0.0,mat.shadow_color.w/size.y));
        return card_face(in.uv,size,d,px,src);
    }
    let coverage = 1.0 - smoothstep(-1.0, 0.0, d);
    if (kind == 1 || kind == 2 || kind == 0) && xy.y > size.y - 4.0 {
        fill = mat.accent_color;
    }
    if kind == 6 && xy.x < min(4.0, mat.params.w) {
        fill = mat.accent_color;
    }
    return vec4<f32>(fill.rgb, fill.a * coverage);
}
