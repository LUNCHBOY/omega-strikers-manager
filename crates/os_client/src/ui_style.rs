use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::render_resource::{AsBindGroup, ShaderRef, ShaderType};

use crate::theme::{
    ACCENT_GOLD, AHTEN_BORDER, AHTEN_SHELL, AHTEN_SURFACE, AHTEN_TRACK,
};

const DARK_DROP_SHADOW: Color = Color::srgba(0.0, 0.0, 0.0, 0.85);

const KIND_CARD: f32 = 0.0;
const KIND_ROSTER_LEFT: f32 = 1.0;
const KIND_ROSTER_RIGHT: f32 = 2.0;
const KIND_SCORE_VERSUS: f32 = 3.0;
const KIND_STRIKE_BTN: f32 = 4.0;
const KIND_MODAL_SHELL: f32 = 5.0;
const KIND_SUB_PANEL: f32 = 6.0;
const KIND_STAT_GAUGE: f32 = 7.0;

#[derive(ShaderType, Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct PersonaUiUniforms {
    pub fill_color: Vec4,
    pub accent_color: Vec4,
    pub border_color: Vec4,
    pub shadow_color: Vec4,
    pub params: Vec4,
}

#[derive(AsBindGroup, Asset, TypePath, Debug, Clone)]
pub struct PersonaUiMaterial {
    #[uniform(0)]
    pub uniforms: PersonaUiUniforms,
    #[texture(1)]
    #[sampler(2)]
    pub artwork: Option<Handle<Image>>,
}

impl UiMaterial for PersonaUiMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/persona_ui.wgsl".into()
    }
}

pub fn col_vec4(c: Color) -> Vec4 {
    LinearRgba::from(c).to_f32_array().into()
}

pub fn card_material(
    fill: Color,
    accent: Color,
    border: Color,
    shadow: Color,
    halftone_alpha: f32,
) -> PersonaUiMaterial {
    PersonaUiMaterial {
        artwork: None,
        uniforms: PersonaUiUniforms {
            fill_color: col_vec4(fill),
            accent_color: col_vec4(accent),
            border_color: col_vec4(border),
            shadow_color: col_vec4(shadow),
            params: Vec4::new(KIND_CARD, -7.0, halftone_alpha, 34.0),
        },
    }
}

pub fn roster_material(is_left: bool, team_accent: Color) -> PersonaUiMaterial {
    PersonaUiMaterial {
        artwork: None,
        uniforms: PersonaUiUniforms {
            fill_color: col_vec4(AHTEN_SURFACE),
            accent_color: col_vec4(team_accent),
            border_color: col_vec4(AHTEN_BORDER),
            shadow_color: col_vec4(DARK_DROP_SHADOW),
            params: Vec4::new(
                if is_left {
                    KIND_ROSTER_LEFT
                } else {
                    KIND_ROSTER_RIGHT
                },
                14.0,
                0.0,
                0.0,
            ),
        },
    }
}

pub fn score_versus_material() -> PersonaUiMaterial {
    PersonaUiMaterial {
        artwork: None,
        uniforms: PersonaUiUniforms {
            fill_color: col_vec4(AHTEN_SHELL),
            accent_color: col_vec4(ACCENT_GOLD),
            border_color: col_vec4(AHTEN_BORDER),
            shadow_color: col_vec4(DARK_DROP_SHADOW),
            params: Vec4::new(KIND_SCORE_VERSUS, 0.0, 0.0, 0.0),
        },
    }
}

pub fn strike_btn_material(fill: Color, accent: Color, border: Color) -> PersonaUiMaterial {
    PersonaUiMaterial {
        artwork: None,
        uniforms: PersonaUiUniforms {
            fill_color: col_vec4(fill),
            accent_color: col_vec4(accent),
            border_color: col_vec4(border),
            shadow_color: col_vec4(DARK_DROP_SHADOW),
            params: Vec4::new(KIND_STRIKE_BTN, -13.0, 0.0, 0.0),
        },
    }
}

pub fn modal_shell_material(fill: Color, accent: Color, header_px: f32) -> PersonaUiMaterial {
    PersonaUiMaterial {
        artwork: None,
        uniforms: PersonaUiUniforms {
            fill_color: col_vec4(fill),
            accent_color: col_vec4(accent),
            border_color: col_vec4(AHTEN_BORDER),
            shadow_color: col_vec4(DARK_DROP_SHADOW),
            params: Vec4::new(KIND_MODAL_SHELL, -10.0, 0.14, header_px),
        },
    }
}

#[allow(dead_code)]
pub fn zine_panel_material(fill: Color, accent: Color, header_px: f32) -> PersonaUiMaterial {
    modal_shell_material(fill, accent, header_px)
}

pub fn sub_panel_material(
    fill: Color,
    accent: Color,
    border: Color,
    left_bar_px: f32,
) -> PersonaUiMaterial {
    PersonaUiMaterial {
        artwork: None,
        uniforms: PersonaUiUniforms {
            fill_color: col_vec4(fill),
            accent_color: col_vec4(accent),
            border_color: col_vec4(border),
            shadow_color: col_vec4(DARK_DROP_SHADOW),
            params: Vec4::new(KIND_SUB_PANEL, 0.0, 0.12, left_bar_px),
        },
    }
}

pub fn stat_gauge_material(fill_col: Color, segments: f32, ratio: f32) -> PersonaUiMaterial {
    PersonaUiMaterial {
        artwork: None,
        uniforms: PersonaUiUniforms {
            fill_color: col_vec4(fill_col),
            accent_color: col_vec4(AHTEN_SHELL),
            border_color: col_vec4(AHTEN_BORDER),
            shadow_color: col_vec4(AHTEN_TRACK),
            params: Vec4::new(KIND_STAT_GAUGE, segments, 0.0, ratio.clamp(0.0, 1.0)),
        },
    }
}
