use bevy::prelude::*;
use os_core::{
    awakening_def, card_def, CardCategory, CardId, CardOwner, ClubEventCategory, ClubEventId,
    ClubEventOffer, ClubRoster, CoachRelicId, SeasonRunState, StrikerEntity,
};

use crate::hud::clean_card_summary;
use crate::interactions::{UiHoverMat, UiHoverTint};
use crate::pixel_art::PixelArtAssets;
use crate::theme::{
    txt, UiFonts, ACCENT_CLUB, ACCENT_EMERALD, ACCENT_GOLD, ACCENT_RIVAL, ACCENT_VIOLET,
    AHTEN_BORDER, AHTEN_CARD, AHTEN_CARD_HOVER, AHTEN_INK, AHTEN_INK_SOFT, AHTEN_SHELL,
    AHTEN_SURFACE, COL_END, COL_PWR, COL_RES, COL_SPD, COL_WIT,
};
use crate::ui_style::{card_material, PersonaUiMaterial};

const DARK_TEXT: Color = Color::srgb(0.045, 0.065, 0.115);
const CARD_SHADOW: Color = Color::srgba(0.0, 0.0, 0.0, 0.88);

#[derive(Clone, Copy)]
pub enum CcgPlateStyle {
    CyanPlate,
    VioletPlate,
    Material {
        fill: Color,
        accent: Color,
        border: Color,
    },
}

pub struct CcgCardSpec {
    pub width: f32,
    pub height: f32,
    pub plate: CcgPlateStyle,
    pub cost_label: String,
    pub show_bolt: bool,
    pub cost_color: Color,
    pub count_badge: Option<String>,
    pub upgraded: bool,
    pub art_icon: Handle<Image>,
    pub art_icon_size: f32,
    pub art_tint: Color,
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
        ClubEventId::HeavyHitClinic | ClubEventId::GravityChamber | ClubEventId::StrikerFinishingCamp => {
            (pixel_assets.stat_pwr_icon.clone(), COL_PWR)
        }
        ClubEventId::CardioCircuit | ClubEventId::FullSquadConditioning => {
            (pixel_assets.stat_end_icon.clone(), COL_END)
        }
        ClubEventId::SprintFootwork | ClubEventId::CryoReflexPod => {
            (pixel_assets.stat_spd_icon.clone(), COL_SPD)
        }
        ClubEventId::TapeStudyLab | ClubEventId::MidfieldTempoLab | ClubEventId::ComebackFilmSession => {
            (pixel_assets.stat_wit_icon.clone(), COL_WIT)
        }
        ClubEventId::PlayoffChampionshipCamp => (pixel_assets.mvp_crown_icon.clone(), ACCENT_GOLD),
        _ => match ev.category() {
            ClubEventCategory::StatTraining => (pixel_assets.stat_pwr_icon.clone(), ACCENT_CLUB),
            ClubEventCategory::Relationship => (pixel_assets.cat_tempo_icon.clone(), ACCENT_EMERALD),
            ClubEventCategory::Credits => (pixel_assets.goal_crest_icon.clone(), ACCENT_GOLD),
            ClubEventCategory::StrikerCards => (pixel_assets.cat_strike_icon.clone(), ACCENT_CLUB),
            ClubEventCategory::CoachPlaybook => (pixel_assets.cat_coach_icon.clone(), ACCENT_VIOLET),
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
    use_full_plate: bool,
    upgraded: bool,
    count: usize,
    footer_label: Option<(String, Color)>,
    disabled: bool,
) -> CcgCardSpec {
    let def = card_def(card_id, owner);
    let accent = category_accent(def.category);
    let plate = if use_full_plate {
        if upgraded || def.stamina_cost >= 29.0 {
            CcgPlateStyle::VioletPlate
        } else {
            CcgPlateStyle::CyanPlate
        }
    } else {
        let border = if upgraded { ACCENT_GOLD } else { AHTEN_BORDER };
        let fill = if disabled {
            AHTEN_SURFACE
        } else if upgraded {
            Color::srgb(0.135, 0.125, 0.085)
        } else {
            AHTEN_CARD
        };
        CcgPlateStyle::Material {
            fill,
            accent: if upgraded { ACCENT_GOLD } else { accent },
            border,
        }
    };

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
        plate,
        cost_label: format!("{:.0}", def.stamina_cost),
        show_bolt: true,
        cost_color: ACCENT_EMERALD,
        count_badge: (count > 1).then(|| format!("x{}", count)),
        upgraded,
        art_icon: pixel_assets.card_category_icon(def.category, false),
        art_icon_size: (width * 0.24).clamp(36.0, 56.0),
        art_tint: if upgraded { ACCENT_GOLD } else { accent },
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
    use_full_plate: bool,
    count: usize,
    footer_label: Option<(String, Color)>,
    disabled: bool,
) -> CcgCardSpec {
    let def = card_def(card_id, CardOwner::Manager);
    let is_duo = card_id.is_duo_combo();
    let accent = if is_duo { ACCENT_GOLD } else { ACCENT_VIOLET };
    let plate = if use_full_plate {
        CcgPlateStyle::VioletPlate
    } else {
        CcgPlateStyle::Material {
            fill: if disabled {
                AHTEN_SURFACE
            } else if is_duo {
                Color::srgb(0.14, 0.12, 0.08)
            } else {
                AHTEN_CARD
            },
            accent,
            border: if is_duo { ACCENT_GOLD } else { AHTEN_BORDER },
        }
    };

    CcgCardSpec {
        width,
        height,
        plate,
        cost_label: if is_duo {
            "DUO".to_string()
        } else {
            "COACH".to_string()
        },
        show_bolt: false,
        cost_color: accent,
        count_badge: (count > 1).then(|| format!("x{}", count)),
        upgraded: is_duo,
        art_icon: if is_duo {
            pixel_assets.mvp_crown_icon.clone()
        } else {
            pixel_assets.cat_coach_icon.clone()
        },
        art_icon_size: (width * 0.24).clamp(36.0, 54.0),
        art_tint: accent,
        tags: vec![if is_duo { "PAIR COMBO" } else { "SIDELINE TACTIC" }.to_string()],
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
        plate: CcgPlateStyle::VioletPlate,
        cost_label: def.badge.to_uppercase(),
        show_bolt: false,
        cost_color: ACCENT_GOLD,
        count_badge: None,
        upgraded: true,
        art_icon: pixel_assets.cat_coach_icon.clone(),
        art_icon_size: 52.0,
        art_tint: ACCENT_VIOLET,
        tags: vec!["AWAKENING".to_string()],
        title: def.name.to_uppercase(),
        summary: def.summary.to_string(),
        footer_label: Some(("PASSIVE PERK".to_string(), ACCENT_GOLD)),
        interactive: true,
        disabled: false,
    }
}

pub fn club_event_ccg_spec(
    pixel_assets: &PixelArtAssets,
    club: &ClubRoster,
    run: &SeasonRunState,
    offer: &ClubEventOffer,
    selected: bool,
    width: f32,
    height: f32,
) -> CcgCardSpec {
    let (icon, accent) = club_event_icon_and_accent(pixel_assets, offer.id);
    let cost = offer.id.credit_cost();
    let affordable = club.club_funds >= cost && run.outcome == os_core::RunOutcome::InProgress;
    let mode_tag = offer.id.target_mode().label().to_string();
    let cat_tag = offer.id.category().label().to_string();
    let fill = if selected {
        Color::srgb(0.145, 0.215, 0.365)
    } else if affordable {
        AHTEN_CARD
    } else {
        AHTEN_SURFACE
    };
    let border = if selected {
        ACCENT_GOLD
    } else if offer.id.category() == ClubEventCategory::StoryChain {
        ACCENT_VIOLET
    } else if affordable {
        AHTEN_BORDER
    } else {
        Color::srgba(0.18, 0.22, 0.32, 0.6)
    };
    let cost_label = if cost > 0 {
        format!("-{} CR", cost)
    } else if let Some(tag) = offer.id.badge_tag() {
        tag.to_string()
    } else {
        cat_tag.clone()
    };
    let cost_color = if cost > 0 {
        if affordable {
            ACCENT_GOLD
        } else {
            ACCENT_RIVAL
        }
    } else if offer.id.category() == ClubEventCategory::StoryChain {
        ACCENT_VIOLET
    } else {
        accent
    };
    let footer = if selected {
        Some(("SELECTED".to_string(), ACCENT_GOLD))
    } else if !affordable {
        Some(("LOCKED".to_string(), ACCENT_RIVAL))
    } else {
        None
    };

    CcgCardSpec {
        width,
        height,
        plate: CcgPlateStyle::Material {
            fill,
            accent,
            border,
        },
        cost_label,
        show_bolt: false,
        cost_color,
        count_badge: None,
        upgraded: selected || offer.id.category() == ClubEventCategory::StoryChain,
        art_icon: icon,
        art_icon_size: 40.0,
        art_tint: accent,
        tags: vec![mode_tag, cat_tag],
        title: offer.id.name().to_uppercase(),
        summary: offer.summary(club, run),
        footer_label: footer,
        interactive: true,
        disabled: !affordable && !selected,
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
    let accent = if sold { AHTEN_INK_SOFT } else { ACCENT_GOLD };
    let footer = if sold {
        ("SOLD".to_string(), AHTEN_INK_SOFT)
    } else if affordable {
        (format!("BUY {} CR", price), ACCENT_GOLD)
    } else {
        (format!("{} CR", price), ACCENT_RIVAL)
    };
    CcgCardSpec {
        width,
        height,
        plate: CcgPlateStyle::Material {
            fill: if sold {
                AHTEN_SURFACE
            } else {
                Color::srgb(0.13, 0.12, 0.085)
            },
            accent,
            border: if sold { AHTEN_BORDER } else { ACCENT_GOLD },
        },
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
            ACCENT_RIVAL
        },
        count_badge: None,
        upgraded: !sold,
        art_icon: pixel_assets.mvp_crown_icon.clone(),
        art_icon_size: 40.0,
        art_tint: accent,
        tags: vec!["COACH RELIC".to_string()],
        title: relic.name().to_uppercase(),
        summary: relic.short_desc().to_string(),
        footer_label: Some(footer),
        interactive: !sold,
        disabled: sold || !affordable,
    }
}

pub fn spawn_ccg_card(
    parent: &mut ChildBuilder,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
    spec: CcgCardSpec,
    marker: impl Bundle,
) {
    let compact = spec.height < 250.0;
    let pad_x = if matches!(spec.plate, CcgPlateStyle::Material { .. }) {
        11.0
    } else {
        18.0
    };
    let pad_top = if matches!(spec.plate, CcgPlateStyle::Material { .. }) {
        8.0
    } else {
        8.0
    };
    let pad_bot = if matches!(spec.plate, CcgPlateStyle::Material { .. }) {
        9.0
    } else {
        14.0
    };

    let node = Node {
        width: Val::Px(spec.width),
        height: Val::Px(spec.height),
        flex_shrink: 0.0,
        padding: UiRect::new(
            Val::Px(pad_x),
            Val::Px(pad_x),
            Val::Px(pad_top),
            Val::Px(pad_bot),
        ),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::SpaceBetween,
        overflow: Overflow::clip(),
        ..default()
    };

    let build_inner = |card: &mut ChildBuilder| {
        // 1. Top Header: Cost Pill + Stack/Upgrade Badges
        card.spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Px(22.0),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        })
        .with_children(|hdr| {
            // Left Cost Pill
            hdr.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(3.0),
                    ..default()
                },
                BackgroundColor(AHTEN_SHELL),
            ))
            .with_children(|cost| {
                if spec.show_bolt {
                    cost.spawn((
                        ImageNode::new(pixel_assets.stamina_bolt_icon.clone()),
                        Node {
                            width: Val::Px(11.0),
                            height: Val::Px(11.0),
                            ..default()
                        },
                    ));
                }
                cost.spawn((
                    Text::new(spec.cost_label.clone()),
                    txt(&fonts.display, 10.5),
                    TextColor(spec.cost_color),
                ));
            });

            // Right Stack / Upgrade Pills
            hdr.spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(4.0),
                ..default()
            })
            .with_children(|badges| {
                if let Some(ref cnt) = spec.count_badge {
                    badges
                        .spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(5.0), Val::Px(1.5)),
                                ..default()
                            },
                            BackgroundColor(ACCENT_CLUB),
                        ))
                        .with_child((
                            Text::new(cnt.clone()),
                            txt(&fonts.display, 10.0),
                            TextColor(DARK_TEXT),
                        ));
                }
                if spec.upgraded {
                    badges
                        .spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(5.0), Val::Px(1.5)),
                                ..default()
                            },
                            BackgroundColor(ACCENT_GOLD),
                        ))
                        .with_child((
                            Text::new("+"),
                            txt(&fonts.display, 10.5),
                            TextColor(DARK_TEXT),
                        ));
                }
            });
        });

        // 2. Upper-Mid Art Window + Tag Pills
        let art_h = if compact { 60.0 } else { 86.0 };
        card.spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(art_h),
                flex_shrink: 0.0,
                padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
                border: UiRect::bottom(Val::Px(2.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.03, 0.045, 0.09, 0.85)),
            BorderColor(spec.art_tint),
        ))
        .with_children(|art| {
            art.spawn((
                ImageNode::new(spec.art_icon.clone()),
                Node {
                    width: Val::Px(spec.art_icon_size),
                    height: Val::Px(spec.art_icon_size),
                    ..default()
                },
            ));
            art.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(4.0),
                overflow: Overflow::clip(),
                ..default()
            })
            .with_children(|tags| {
                for tag in spec.tags.iter().take(2) {
                    tags.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(5.0), Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(AHTEN_SURFACE),
                    ))
                    .with_child((
                        Text::new(tag.clone()),
                        txt(&fonts.bold, 8.2),
                        TextColor(spec.art_tint),
                    ));
                }
            });
        });

        // 3. Title Banner + Effect Panel
        card.spawn(Node {
            width: Val::Percent(100.0),
            flex_grow: 1.0,
            flex_basis: Val::Px(0.0),
            min_height: Val::Px(0.0),
            padding: UiRect::top(Val::Px(4.0)),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::FlexStart,
            row_gap: Val::Px(3.0),
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|mid| {
            let title_col = if spec.disabled {
                AHTEN_INK_SOFT
            } else if spec.upgraded {
                ACCENT_GOLD
            } else {
                AHTEN_INK
            };
            let title_size = if compact { 13.0 } else { 16.0 };
            mid.spawn((
                Text::new(spec.title.clone()),
                txt(&fonts.display, title_size),
                TextLayout::new_with_linebreak(LineBreak::WordBoundary),
                TextColor(title_col),
            ));
            let body_size = if compact { 10.0 } else { 11.2 };
            mid.spawn((
                Text::new(spec.summary.clone()),
                txt(&fonts.regular, body_size),
                TextLayout::new_with_linebreak(LineBreak::WordBoundary),
                TextColor(if spec.disabled {
                    AHTEN_INK_SOFT.with_alpha(0.65)
                } else {
                    AHTEN_INK_SOFT
                }),
            ));
        });

        // 4. Optional Footer CTA / Price Pill
        if let Some((ref flabel, fcol)) = spec.footer_label {
            card.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(22.0),
                    flex_shrink: 0.0,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::top(Val::Px(1.5)),
                    ..default()
                },
                BackgroundColor(AHTEN_SHELL),
                BorderColor(fcol.with_alpha(0.7)),
            ))
            .with_child((
                Text::new(flabel.clone()),
                txt(&fonts.display, 10.0),
                TextColor(fcol),
            ));
        }
    };

    match spec.plate {
        CcgPlateStyle::CyanPlate => {
            let mut ec = parent.spawn((
                Button,
                ImageNode::new(pixel_assets.card_cyan_plate.clone()),
                node,
                UiHoverTint {
                    base: if spec.disabled {
                        Color::srgba(0.65, 0.70, 0.78, 0.8)
                    } else {
                        Color::WHITE
                    },
                    hover: if spec.interactive && !spec.disabled {
                        Color::srgb(1.12, 1.10, 1.04)
                    } else {
                        Color::WHITE
                    },
                },
                marker,
            ));
            ec.with_children(build_inner);
        }
        CcgPlateStyle::VioletPlate => {
            let mut ec = parent.spawn((
                Button,
                ImageNode::new(pixel_assets.card_violet_plate.clone()),
                node,
                UiHoverTint {
                    base: if spec.disabled {
                        Color::srgba(0.65, 0.70, 0.78, 0.8)
                    } else {
                        Color::WHITE
                    },
                    hover: if spec.interactive && !spec.disabled {
                        Color::srgb(1.12, 1.10, 1.04)
                    } else {
                        Color::WHITE
                    },
                },
                marker,
            ));
            ec.with_children(build_inner);
        }
        CcgPlateStyle::Material {
            fill,
            accent,
            border,
        } => {
            let hover_fill = if spec.interactive && !spec.disabled {
                AHTEN_CARD_HOVER
            } else {
                fill
            };
            let hover_border = if spec.interactive && !spec.disabled {
                ACCENT_GOLD
            } else {
                border
            };
            let mut ec = parent.spawn((
                Button,
                MaterialNode(ui_mats.add(card_material(fill, accent, border, CARD_SHADOW, 0.0))),
                node,
                UiHoverMat {
                    base_fill: fill,
                    hover_fill,
                    base_border: border,
                    hover_border,
                },
                marker,
            ));
            ec.with_children(build_inner);
        }
    }
}
