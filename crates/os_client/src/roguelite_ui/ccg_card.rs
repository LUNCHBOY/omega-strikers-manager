use bevy::prelude::*;
use os_core::{
    awakening_def, card_def, CardCategory, CardId, CardOwner, ClubEventCategory, ClubEventId,
    CoachRelicId, StrikerEntity,
};

use crate::hud::clean_card_summary;

use crate::pixel_art::PixelArtAssets;
use crate::theme::{
    txt, UiFonts, ACCENT_CLUB, ACCENT_EMERALD, ACCENT_GOLD, ACCENT_VIOLET, AHTEN_INK_SOFT, COL_END,
    COL_PWR, COL_RES, COL_SPD, COL_WIT,
};
use crate::ui_style::PersonaUiMaterial;

pub struct CcgCardSpec {
    pub width: f32,
    pub height: f32,
    pub cost_label: String,
    pub show_bolt: bool,
    pub cost_color: Color,
    pub count_badge: Option<String>,
    pub play_id: Option<CardId>,
    pub illustration: Option<Handle<Image>>,
    pub art_icon: Handle<Image>,
    pub tags: Vec<String>,
    pub title: String,
    pub summary: String,
    pub footer_label: Option<(String, Color)>,
    pub interactive: bool,
    pub disabled: bool,
}

pub fn category_accent(cat: CardCategory) -> Color {
    match cat {
        CardCategory::StrikePlay => COL_PWR,
        CardCategory::RushPlay => COL_SPD,
        CardCategory::RangedPlay => ACCENT_VIOLET,
        CardCategory::DefensePlay => COL_END,
        CardCategory::TempoPlay | CardCategory::CoachTactic => ACCENT_GOLD,
    }
}

pub fn club_event_icon_and_accent(
    pixel_assets: &PixelArtAssets,
    ev: ClubEventId,
) -> (Handle<Image>, Color) {
    match ev {
        ClubEventId::IronBodyDrill | ClubEventId::GoalieCreaseClinic => {
            (pixel_assets.stat_res_icon.clone(), COL_RES)
        }
        ClubEventId::HeavyHitClinic
        | ClubEventId::GravityChamber
        | ClubEventId::StrikerFinishingCamp => (pixel_assets.stat_pwr_icon.clone(), COL_PWR),
        ClubEventId::CardioCircuit | ClubEventId::FullSquadConditioning => {
            (pixel_assets.stat_end_icon.clone(), COL_END)
        }
        ClubEventId::SprintFootwork | ClubEventId::CryoReflexPod => {
            (pixel_assets.stat_spd_icon.clone(), COL_SPD)
        }
        ClubEventId::TapeStudyLab
        | ClubEventId::MidfieldTempoLab
        | ClubEventId::ComebackFilmSession => (pixel_assets.stat_wit_icon.clone(), COL_WIT),
        ClubEventId::PlayoffChampionshipCamp => (pixel_assets.mvp_crown_icon.clone(), ACCENT_GOLD),
        _ => match ev.category() {
            ClubEventCategory::StatTraining => (pixel_assets.stat_pwr_icon.clone(), ACCENT_CLUB),
            ClubEventCategory::Relationship => {
                (pixel_assets.cat_tempo_icon.clone(), ACCENT_EMERALD)
            }
            ClubEventCategory::Credits => (pixel_assets.goal_crest_icon.clone(), ACCENT_GOLD),
            ClubEventCategory::StrikerCards => (pixel_assets.cat_strike_icon.clone(), ACCENT_CLUB),
            ClubEventCategory::CoachPlaybook => {
                (pixel_assets.cat_coach_icon.clone(), ACCENT_VIOLET)
            }
            ClubEventCategory::StoryChain => (pixel_assets.mvp_crown_icon.clone(), ACCENT_VIOLET),
        },
    }
}

pub fn striker_move_ccg_spec(
    pixel_assets: &PixelArtAssets,
    card_id: CardId,
    owner: CardOwner,
    arena_st: Option<&StrikerEntity>,
    width: f32,
    height: f32,
    _use_full_plate: bool,
    upgraded: bool,
    count: usize,
    footer_label: Option<(String, Color)>,
    disabled: bool,
) -> CcgCardSpec {
    let def = card_def(card_id, owner);
    let accent = category_accent(def.category);
    let mut tags: Vec<String> = def
        .tags
        .iter()
        .take(2)
        .map(|t| t.label().to_uppercase())
        .collect();
    if tags.is_empty() {
        tags.push(def.category.label().to_uppercase());
    }

    CcgCardSpec {
        width,
        height,
        cost_label: format!(
            "{:.0}",
            os_core::match_sim::apply_upgrade_discount(def.stamina_cost, upgraded)
        ),
        show_bolt: true,
        cost_color: if upgraded { ACCENT_GOLD } else { accent },
        count_badge: (count > 1).then(|| format!("x{}", count)),
        play_id: Some(card_id),
        illustration: None,
        art_icon: pixel_assets.card_category_icon(def.category, false),
        tags,
        title: if upgraded {
            format!("{} +", def.name.to_uppercase())
        } else {
            def.name.to_uppercase()
        },
        summary: clean_card_summary(&def, arena_st),
        footer_label,
        interactive: true,
        disabled,
    }
}

pub fn coach_card_ccg_spec(
    pixel_assets: &PixelArtAssets,
    card_id: CardId,
    width: f32,
    height: f32,
    _use_full_plate: bool,
    count: usize,
    footer_label: Option<(String, Color)>,
    disabled: bool,
) -> CcgCardSpec {
    let def = card_def(card_id, CardOwner::Manager);
    let is_duo = card_id.is_duo_combo();
    let accent = if is_duo { ACCENT_GOLD } else { ACCENT_CLUB };
    CcgCardSpec {
        width,
        height,
        cost_label: if is_duo {
            "DUO".to_string()
        } else {
            "COACH".to_string()
        },
        show_bolt: false,
        cost_color: accent,
        count_badge: (count > 1).then(|| format!("x{}", count)),
        play_id: Some(card_id),
        illustration: None,
        art_icon: if is_duo {
            pixel_assets.mvp_crown_icon.clone()
        } else {
            pixel_assets.cat_coach_icon.clone()
        },
        tags: vec![if is_duo {
            "PAIR COMBO"
        } else {
            "SIDELINE TACTIC"
        }
        .to_string()],
        title: def.name.to_uppercase(),
        summary: clean_card_summary(&def, None),
        footer_label,
        interactive: true,
        disabled,
    }
}

pub fn awakening_ccg_spec(
    pixel_assets: &PixelArtAssets,
    aid: os_core::AwakeningId,
    width: f32,
    height: f32,
) -> CcgCardSpec {
    let def = awakening_def(aid);
    CcgCardSpec {
        width,
        height,
        cost_label: def.badge.to_uppercase(),
        show_bolt: false,
        cost_color: ACCENT_GOLD,
        count_badge: None,
        play_id: None,
        illustration: pixel_assets.perks.get(&aid).cloned(),
        art_icon: pixel_assets.cat_coach_icon.clone(),
        tags: vec!["AWAKENING".to_string()],
        title: def.name.to_uppercase(),
        summary: def.summary.to_string(),
        footer_label: Some(("PASSIVE PERK".to_string(), ACCENT_GOLD)),
        interactive: true,
        disabled: false,
    }
}

pub fn relic_ccg_spec(
    pixel_assets: &PixelArtAssets,
    relic: CoachRelicId,
    price: u32,
    sold: bool,
    affordable: bool,
    width: f32,
    height: f32,
) -> CcgCardSpec {
    let footer = if sold {
        ("SOLD".to_string(), AHTEN_INK_SOFT)
    } else if affordable {
        (format!("BUY {} CR", price), ACCENT_GOLD)
    } else {
        (format!("{} CR", price), Color::srgb(1., 0.56, 0.63))
    };
    CcgCardSpec {
        width,
        height,
        cost_label: if sold {
            "OWNED".to_string()
        } else {
            format!("{} CR", price)
        },
        show_bolt: false,
        cost_color: if sold {
            AHTEN_INK_SOFT
        } else if affordable {
            ACCENT_GOLD
        } else {
            Color::srgb(1., 0.56, 0.63)
        },
        count_badge: None,
        play_id: None,
        illustration: pixel_assets.relics.get(&relic).cloned(),
        art_icon: pixel_assets.mvp_crown_icon.clone(),
        tags: vec!["COACH RELIC".to_string()],
        title: relic.name().to_uppercase(),
        summary: relic.short_desc().to_string(),
        footer_label: Some(footer),
        interactive: !sold,
        disabled: sold || !affordable,
    }
}

// UI layout in design pixels. One material composites the frame, the original
// illustration and the shade behind the rules. No separate image panel.
pub fn spawn_ccg_card(
    parent: &mut ChildBuilder,
    f: &UiFonts,
    assets: &PixelArtAssets,
    mats: &mut Assets<PersonaUiMaterial>,
    spec: CcgCardSpec,
    marker: impl Bundle,
) {
    use super::title_and_draft::area;
    use crate::interactions::UiHoverMat;
    use crate::ui_style::{col_vec4, PersonaUiUniforms};

    let (w, h) = (spec.width, spec.height);
    let compact = w < 250.;
    let wide = w > h;
    let large = h >= 395.;
    let pad = if compact { 12. } else { 19. };
    let usable = w - 2. * pad;
    let foot = if spec.footer_label.is_none() {
        0.
    } else if large {
        49.
    } else {
        35.
    };
    let play = spec
        .play_id
        .and_then(|id| assets.plays.get(&id).map(|p| (id, p)));
    let accent = spec.cost_color;
    let color = if spec.disabled {
        Color::srgb(0.40, 0.46, 0.60)
    } else {
        accent
    };
    let title_y = if large {
        0.585
    } else if wide {
        0.435
    } else if foot == 0. {
        0.604
    } else {
        0.538
    };
    let (texture, uv, mode) = if let Some((id, art)) = play {
        (
            art.image.clone(),
            art.face_uv(id, w / h),
            if art.is_paper_study(id) { 1. } else { 0. },
        )
    } else {
        let icon = spec
            .play_id
            .and_then(|id| assets.cards.get(&id).cloned())
            .or(spec.illustration)
            .unwrap_or(spec.art_icon);
        let side = (h * title_y * if wide { 1.06 } else { 0.86 }).min(w * 0.81);
        let uv = Vec4::new(
            0.5 - w * 0.5 / side,
            0.5 - h * (title_y * 0.53) / side,
            w / side,
            h / side,
        );
        (icon, uv, 2.)
    };
    let cost = if spec.show_bolt {
        format!("{} ST", spec.cost_label)
    } else {
        spec.cost_label
    };
    let cost_size = if large {
        23.
    } else if compact {
        16.
    } else {
        18.
    };
    let cost_w = (cost.chars().count() as f32 * cost_size * 0.63 + pad * 1.5).min(w * 0.78);
    let cost_h = if large { 44. } else { 31. };
    let mut root = parent.spawn((
        Button,
        marker,
        Node {
            width: Val::Px(w),
            height: Val::Px(h),
            flex_shrink: 0.,
            overflow: Overflow::clip(),
            ..default()
        },
        MaterialNode(mats.add(PersonaUiMaterial {
            artwork: Some(texture),
            uniforms: PersonaUiUniforms {
                fill_color: col_vec4(color),
                accent_color: Vec4::new(
                    cost_w / w,
                    cost_h / h,
                    foot / h,
                    if spec.disabled { 1. } else { 0. },
                ),
                border_color: Vec4::ZERO,
                shadow_color: uv,
                params: Vec4::new(8., title_y, mode, 0.),
            },
        })),
    ));
    if spec.interactive && !spec.disabled {
        root.insert(UiHoverMat {
            base_fill: color,
            hover_fill: color,
            base_border: Color::NONE,
            hover_border: Color::WHITE,
        });
    }
    root.with_children(|c| {
        let cost_size = cost_size.min((cost_w - pad) * 1.62 / cost.chars().count().max(1) as f32);
        let line = |parent: &mut ChildBuilder,
                    value: String,
                    font: &Handle<Font>,
                    size: f32,
                    ink: Color,
                    node: Node| {
            parent.spawn((node, PickingBehavior::IGNORE)).with_child((
                Text::new(value),
                txt(font, size),
                TextColor(ink),
                PickingBehavior::IGNORE,
            ));
        };
        line(
            c,
            cost,
            &f.display,
            cost_size,
            Color::WHITE,
            area(pad * 0.68, 0., cost_w - pad * 0.68, cost_h),
        );
        if let Some(count) = spec.count_badge {
            let mut n = area(w - pad - 46., 0., 46., cost_h);
            n.justify_content = JustifyContent::End;
            line(
                c,
                count,
                &f.display,
                if large { 22. } else { 17. },
                Color::WHITE,
                n,
            );
        }
        let title_size: f32 = if large {
            35.
        } else if wide {
            24.
        } else if w < 200. {
            20.
        } else {
            23.
        };
        let title_size = title_size
            .min(usable / (0.63 * spec.title.chars().count() as f32))
            .max(if large { 24. } else { 16. });
        let detail = if large {
            19.
        } else if wide {
            16.5
        } else if h < 250. {
            14.
        } else {
            15.5
        };
        // Anchor from the bottom. Long localised rules lift the title rather
        // than spilling into the action or dropping the last line of text.
        let lines = if large {
            2.8
        } else if wide {
            2.65
        } else if h < 230. {
            2.6
        } else {
            3.5
        };
        c.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(pad),
                width: Val::Px(usable),
                bottom: Val::Px(foot + if large { 13. } else { 8. }),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(if large { 4. } else { 2. }),
                ..default()
            },
            PickingBehavior::IGNORE,
        ))
        .with_children(|copy| {
            if large {
                copy.spawn((
                    Text::new(spec.tags.join("   /   ")),
                    txt(&f.bold, 15.),
                    TextColor(Color::WHITE.mix(&color, 0.47)),
                    PickingBehavior::IGNORE,
                ));
            }
            copy.spawn((
                Text::new(spec.title),
                txt(&f.display, title_size),
                TextColor(Color::WHITE),
                PickingBehavior::IGNORE,
            ));
            copy.spawn((
                Node {
                    width: Val::Percent(100.),
                    min_height: Val::Px(lines * detail * 1.2),
                    ..default()
                },
                PickingBehavior::IGNORE,
            ))
            .with_child((
                Text::new(spec.summary),
                txt(&f.regular, detail),
                TextColor(Color::srgb(0.94, 0.96, 1.)),
                PickingBehavior::IGNORE,
            ));
        });
        if let Some((name, ink)) = spec.footer_label {
            let fs: f32 = if large { 19. } else { 15.5 };
            let fs = fs
                .min(usable / (0.54 * name.chars().count().max(1) as f32))
                .max(13.);
            let mut node = area(pad, h - foot, usable, foot);
            node.justify_content = JustifyContent::Center;
            line(c, name, &f.bold, fs, ink, node);
        }
    });
}
