use bevy::prelude::*;
use os_core::{card_def, stat_grade, CardOwner, RoleSlot, RunOutcome, StrikerId, TeamSide};

use crate::interactions::UiHoverMat;
use crate::pixel_art::PixelArtAssets;
use crate::state::MatchResource;
use crate::theme::{
    txt, UiFonts, ACCENT_CLUB, ACCENT_EMERALD, ACCENT_GOLD, ACCENT_RIVAL, AHTEN_BORDER,
    AHTEN_CARD, AHTEN_CARD_HOVER, AHTEN_INK, AHTEN_INK_SOFT, AHTEN_SHELL, AHTEN_SURFACE, COL_END,
    COL_PWR, COL_RES, COL_SPD, COL_WIT, CTA_BG, CTA_TEXT, PAPER_BG,
};
use crate::ui_style::{
    modal_shell_material, stat_gauge_material, strike_btn_material, sub_panel_material,
    PersonaUiMaterial,
};

use super::ccg_card::category_accent;
use super::{
    grade_color, spawn_backdrop_layer, striker_accent_color, RlCycleDraftStrikerBtn,
    RlEnterClubhouseBtn, RlReturnTitleBtn, RlSelectDraftStrikerBtn, RlSelectStarterCardBtn,
    RlTitleContinueBtn, RlTitleExhibitionBtn, RlTitleMoveLabBtn, RlTitleNewRunBtn, RlTitleQuitBtn,
    RlToggleCoachGenderBtn, DARK_TEXT,
};

pub fn render_title_menu(
    parent: &mut ChildBuilder,
    match_res: &MatchResource,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    spawn_backdrop_layer(parent, pixel_assets.bg_title_stadium.clone(), 0.30);

    // Dark left vignette scrim for crisp typography contrast
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(58.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.02, 0.03, 0.065, 0.78)),
        PickingBehavior::IGNORE,
    ));

    let can_continue = match_res
        .season_run
        .as_ref()
        .is_some_and(|r| r.outcome == RunOutcome::InProgress);

    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            padding: UiRect::axes(Val::Px(56.0), Val::Px(42.0)),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            column_gap: Val::Px(28.0),
            ..default()
        })
        .with_children(|row| {
            // Left Lockup + Skewed Action Blades
            row.spawn(Node {
                width: Val::Px(450.0),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(18.0),
                ..default()
            })
            .with_children(|left| {
                left.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(2.0),
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn((
                        Text::new("OMEGA STRIKERS"),
                        txt(&fonts.display, 50.0),
                        TextColor(PAPER_BG),
                    ));
                    hdr.spawn((
                        Text::new("CLUB MANAGER"),
                        txt(&fonts.display, 34.0),
                        TextColor(ACCENT_CLUB),
                    ));
                });

                // Skewed Blade Menu Stack
                left.spawn(Node {
                    width: Val::Px(280.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|btns| {
                    btns.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            CTA_BG,
                            ACCENT_GOLD,
                            PAPER_BG,
                        ))),
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(22.0), Val::Px(13.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: CTA_BG,
                            hover_fill: ACCENT_GOLD,
                            base_border: PAPER_BG,
                            hover_border: PAPER_BG,
                        },
                        RlTitleNewRunBtn,
                    ))
                    .with_child((
                        Text::new("NEW SEASON"),
                        txt(&fonts.display, 18.0),
                        TextColor(CTA_TEXT),
                    ));

                    if can_continue {
                        btns.spawn((
                            Button,
                            MaterialNode(ui_mats.add(strike_btn_material(
                                ACCENT_CLUB,
                                ACCENT_GOLD,
                                PAPER_BG,
                            ))),
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(22.0), Val::Px(11.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            UiHoverMat {
                                base_fill: ACCENT_CLUB,
                                hover_fill: ACCENT_EMERALD,
                                base_border: PAPER_BG,
                                hover_border: PAPER_BG,
                            },
                            RlTitleContinueBtn,
                        ))
                        .with_child((
                            Text::new("CONTINUE"),
                            txt(&fonts.display, 16.5),
                            TextColor(DARK_TEXT),
                        ));
                    }

                    btns.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            AHTEN_CARD,
                            ACCENT_CLUB,
                            AHTEN_BORDER,
                        ))),
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(22.0), Val::Px(11.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: AHTEN_CARD,
                            hover_fill: AHTEN_CARD_HOVER,
                            base_border: AHTEN_BORDER,
                            hover_border: ACCENT_CLUB,
                        },
                        RlTitleExhibitionBtn,
                    ))
                    .with_child((
                        Text::new("EXHIBITION"),
                        txt(&fonts.display, 15.5),
                        TextColor(AHTEN_INK),
                    ));

                    btns.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            AHTEN_CARD,
                            ACCENT_GOLD,
                            AHTEN_BORDER,
                        ))),
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(22.0), Val::Px(11.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: AHTEN_CARD,
                            hover_fill: AHTEN_CARD_HOVER,
                            base_border: AHTEN_BORDER,
                            hover_border: ACCENT_GOLD,
                        },
                        RlTitleMoveLabBtn,
                    ))
                    .with_child((
                        Text::new("MOVE LAB"),
                        txt(&fonts.display, 15.5),
                        TextColor(AHTEN_INK),
                    ));

                    btns.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            AHTEN_SURFACE,
                            ACCENT_RIVAL,
                            AHTEN_BORDER,
                        ))),
                        Node {
                            width: Val::Px(190.0),
                            padding: UiRect::axes(Val::Px(18.0), Val::Px(9.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: AHTEN_SURFACE,
                            hover_fill: ACCENT_RIVAL,
                            base_border: AHTEN_BORDER,
                            hover_border: PAPER_BG,
                        },
                        RlTitleQuitBtn,
                    ))
                    .with_child((
                        Text::new("QUIT"),
                        txt(&fonts.display, 14.0),
                        TextColor(AHTEN_INK_SOFT),
                    ));
                });
            });

            // Right Hero Trio Bust Showcase (Juliette, Estelle, Dubu)
            row.spawn(Node {
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::FlexEnd,
                align_items: AlignItems::FlexEnd,
                overflow: Overflow::clip(),
                ..default()
            })
            .with_children(|trio| {
                for (id, sz, mb) in [
                    (StrikerId::Dubu, 235.0, 26.0),
                    (StrikerId::Estelle, 260.0, 52.0),
                    (StrikerId::Juliette, 285.0, 12.0),
                ] {
                    trio.spawn((
                        Node {
                            width: Val::Px(sz * 0.78),
                            height: Val::Px(sz),
                            margin: UiRect::new(
                                Val::Px(-22.0),
                                Val::Px(0.0),
                                Val::Px(0.0),
                                Val::Px(mb),
                            ),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                    ))
                    .with_child((
                        ImageNode::new(pixel_assets.striker_bust_hd(id)),
                        Node {
                            width: Val::Px(sz),
                            height: Val::Px(sz),
                            ..default()
                        },
                    ));
                }
            });
        });
}

pub fn render_squad_draft(
    parent: &mut ChildBuilder,
    match_res: &MatchResource,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    spawn_backdrop_layer(parent, pixel_assets.bg_clubhouse_lounge.clone(), 0.72);

    let club = &match_res.club;

    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            padding: UiRect::axes(Val::Px(22.0), Val::Px(14.0)),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::FlexStart,
            row_gap: Val::Px(12.0),
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|col| {
            // 1. Top Broadcast Bar: Back + Title | Coach Bust & Selector | Start Season CTA
            col.spawn((
                MaterialNode(ui_mats.add(modal_shell_material(AHTEN_SHELL, ACCENT_CLUB, 0.0))),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(68.0),
                    flex_shrink: 0.0,
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(8.0)),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: Val::Px(16.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .with_children(|hdr| {
                // Left: Back to Title + Screen Title
                hdr.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(14.0),
                    ..default()
                })
                .with_children(|left| {
                    left.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            AHTEN_CARD,
                            ACCENT_CLUB,
                            AHTEN_BORDER,
                        ))),
                        Node {
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: AHTEN_CARD,
                            hover_fill: AHTEN_CARD_HOVER,
                            base_border: AHTEN_BORDER,
                            hover_border: ACCENT_CLUB,
                        },
                        RlReturnTitleBtn,
                    ))
                    .with_child((
                        Text::new("<- TITLE"),
                        txt(&fonts.display, 13.0),
                        TextColor(AHTEN_INK),
                    ));

                    left.spawn((
                        Text::new("SQUAD DRAFT"),
                        txt(&fonts.display, 26.0),
                        TextColor(AHTEN_INK),
                    ));
                });

                // Center: Coach Portrait + Gender Toggle + Playbook Count
                hdr.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(12.0),
                    ..default()
                })
                .with_children(|mid| {
                    mid.spawn((
                        ImageNode::new(
                            pixel_assets.coach_bust_hd(TeamSide::Player, club.coach_gender),
                        ),
                        Node {
                            width: Val::Px(52.0),
                            height: Val::Px(52.0),
                            flex_shrink: 0.0,
                            ..default()
                        },
                    ));

                    mid.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            AHTEN_CARD,
                            ACCENT_CLUB,
                            AHTEN_BORDER,
                        ))),
                        Node {
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)),
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: AHTEN_CARD,
                            hover_fill: ACCENT_CLUB,
                            base_border: AHTEN_BORDER,
                            hover_border: PAPER_BG,
                        },
                        RlToggleCoachGenderBtn,
                    ))
                    .with_child((
                        Text::new(format!(
                            "COACH: {}",
                            club.coach_gender.label().to_uppercase()
                        )),
                        txt(&fonts.display, 13.0),
                        TextColor(AHTEN_INK),
                    ));

                    mid.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                            ..default()
                        },
                        BackgroundColor(AHTEN_SURFACE),
                    ))
                    .with_child((
                        Text::new(format!("{} COACH TACTICS", club.manager_deck.len())),
                        txt(&fonts.display, 11.0),
                        TextColor(ACCENT_GOLD),
                    ));
                });

                // Right: Start Season CTA
                hdr.spawn((
                    Button,
                    MaterialNode(ui_mats.add(strike_btn_material(
                        CTA_BG,
                        ACCENT_GOLD,
                        PAPER_BG,
                    ))),
                    Node {
                        padding: UiRect::axes(Val::Px(24.0), Val::Px(11.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    UiHoverMat {
                        base_fill: CTA_BG,
                        hover_fill: ACCENT_GOLD,
                        base_border: PAPER_BG,
                        hover_border: PAPER_BG,
                    },
                    RlEnterClubhouseBtn,
                ))
                .with_child((
                    Text::new("START SEASON ->"),
                    txt(&fonts.display, 17.0),
                    TextColor(CTA_TEXT),
                ));
            });

            // 2. 3 Balanced Role Draft Columns (Goalie, Midfield, Forward)
            col.spawn(Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                min_height: Val::Px(0.0),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(16.0),
                ..default()
            })
            .with_children(|pods| {
                for role in RoleSlot::ALL {
                    let ps = &club.strikers[role.index()];
                    let s_accent = striker_accent_color(ps.id);
                    let sname = os_core::striker_template(ps.id).name.to_uppercase();
                    let starter_cid = match_res.week1_starter_card(role);
                    let arena_st = match_res.match_state.arena.striker(TeamSide::Player, role);
                    let starter_choices = crate::state::week1_starter_choices(ps.id);

                    pods.spawn((
                        MaterialNode(ui_mats.add(sub_panel_material(
                            AHTEN_SHELL,
                            s_accent,
                            AHTEN_BORDER,
                            5.0,
                        ))),
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            min_width: Val::Px(0.0),
                            height: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(15.0), Val::Px(12.0)),
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::FlexStart,
                            row_gap: Val::Px(10.0),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                    ))
                    .with_children(|pod| {
                        // A. Role Header + Striker Name & < > Quick Cycle
                        pod.spawn(Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(34.0),
                            flex_shrink: 0.0,
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|top| {
                            top.spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(9.0), Val::Px(4.0)),
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(6.0),
                                    ..default()
                                },
                                BackgroundColor(AHTEN_SURFACE),
                            ))
                            .with_children(|rp| {
                                rp.spawn((
                                    ImageNode::new(pixel_assets.role_icon(role)),
                                    Node {
                                        width: Val::Px(16.0),
                                        height: Val::Px(16.0),
                                        ..default()
                                    },
                                ));
                                rp.spawn((
                                    Text::new(role.display_role_name().to_uppercase()),
                                    txt(&fonts.display, 15.0),
                                    TextColor(s_accent),
                                ));
                            });

                            top.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(7.0),
                                ..default()
                            })
                            .with_children(|cyc| {
                                cyc.spawn((
                                    Button,
                                    Node {
                                        padding: UiRect::axes(Val::Px(9.0), Val::Px(3.0)),
                                        ..default()
                                    },
                                    BackgroundColor(AHTEN_CARD),
                                    UiHoverMat {
                                        base_fill: AHTEN_CARD,
                                        hover_fill: ACCENT_CLUB,
                                        base_border: AHTEN_BORDER,
                                        hover_border: PAPER_BG,
                                    },
                                    RlCycleDraftStrikerBtn {
                                        slot: role,
                                        delta: -1,
                                    },
                                ))
                                .with_child((
                                    Text::new("<"),
                                    txt(&fonts.display, 14.0),
                                    TextColor(AHTEN_INK),
                                ));

                                cyc.spawn((
                                    Text::new(sname),
                                    txt(&fonts.display, 21.0),
                                    TextColor(AHTEN_INK),
                                ));

                                cyc.spawn((
                                    Button,
                                    Node {
                                        padding: UiRect::axes(Val::Px(9.0), Val::Px(3.0)),
                                        ..default()
                                    },
                                    BackgroundColor(AHTEN_CARD),
                                    UiHoverMat {
                                        base_fill: AHTEN_CARD,
                                        hover_fill: ACCENT_CLUB,
                                        base_border: AHTEN_BORDER,
                                        hover_border: PAPER_BG,
                                    },
                                    RlCycleDraftStrikerBtn {
                                        slot: role,
                                        delta: 1,
                                    },
                                ))
                                .with_child((
                                    Text::new(">"),
                                    txt(&fonts.display, 14.0),
                                    TextColor(AHTEN_INK),
                                ));
                            });
                        });

                        // B. 6-Striker Direct Roster Strip (click any Striker to assign or swap roles)
                        pod.spawn(Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(56.0),
                            flex_shrink: 0.0,
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|strip| {
                            for cand_id in os_core::all_strikers() {
                                let is_cur = cand_id == ps.id;
                                let other_slot = RoleSlot::ALL
                                    .into_iter()
                                    .find(|&r| r != role && club.strikers[r.index()].id == cand_id);
                                let tile_bg = if is_cur {
                                    s_accent.with_alpha(0.28)
                                } else {
                                    AHTEN_SURFACE
                                };
                                let tile_border = if is_cur { PAPER_BG } else { AHTEN_BORDER };

                                strip
                                    .spawn((
                                        Button,
                                        Node {
                                            flex_grow: 1.0,
                                            flex_basis: Val::Px(0.0),
                                            height: Val::Px(54.0),
                                            border: UiRect::all(Val::Px(if is_cur { 2.0 } else { 1.0 })),
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            overflow: Overflow::clip(),
                                            ..default()
                                        },
                                        BackgroundColor(tile_bg),
                                        BorderColor(tile_border),
                                        RlSelectDraftStrikerBtn {
                                            slot: role,
                                            striker: cand_id,
                                        },
                                    ))
                                    .with_children(|tile| {
                                        let mut portrait =
                                            ImageNode::new(pixel_assets.striker_bust_hd(cand_id));
                                        if !is_cur && other_slot.is_none() {
                                            portrait.color = Color::srgba(0.85, 0.88, 0.96, 0.72);
                                        }
                                        tile.spawn((
                                            portrait,
                                            Node {
                                                width: Val::Px(46.0),
                                                height: Val::Px(46.0),
                                                ..default()
                                            },
                                        ));

                                        if let Some(oslot) = other_slot {
                                            let badge = match oslot {
                                                RoleSlot::Goalie => "G",
                                                RoleSlot::Midfield => "M",
                                                RoleSlot::Striker => "F",
                                            };
                                            tile.spawn((
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    right: Val::Px(2.0),
                                                    bottom: Val::Px(2.0),
                                                    padding: UiRect::axes(Val::Px(4.0), Val::Px(1.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(Color::srgba(0.03, 0.04, 0.09, 0.92)),
                                            ))
                                            .with_child((
                                                Text::new(badge),
                                                txt(&fonts.display, 9.5),
                                                TextColor(ACCENT_GOLD),
                                            ));
                                        }
                                    });
                            }
                        });

                        // C. Hero 162x162 Bust + 5 Segmented Stat Gauges
                        pod.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(176.0),
                                flex_shrink: 0.0,
                                padding: UiRect::all(Val::Px(8.0)),
                                border: UiRect::left(Val::Px(3.0)),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(12.0),
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.04, 0.065, 0.125, 0.85)),
                            BorderColor(s_accent),
                        ))
                        .with_children(|hero| {
                            hero.spawn((
                                ImageNode::new(pixel_assets.striker_bust_hd(ps.id)),
                                Node {
                                    width: Val::Px(162.0),
                                    height: Val::Px(162.0),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                            ));

                            let stat_rows = [
                                ("PWR", ps.stats.power, COL_PWR, pixel_assets.stat_pwr_icon.clone()),
                                ("SPD", ps.stats.speed, COL_SPD, pixel_assets.stat_spd_icon.clone()),
                                (
                                    "RES",
                                    ps.stats.resilience,
                                    COL_RES,
                                    pixel_assets.stat_res_icon.clone(),
                                ),
                                (
                                    "END",
                                    ps.stats.endurance,
                                    COL_END,
                                    pixel_assets.stat_end_icon.clone(),
                                ),
                                ("WIT", ps.stats.wit, COL_WIT, pixel_assets.stat_wit_icon.clone()),
                            ];
                            hero.spawn(Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(7.0),
                                ..default()
                            })
                            .with_children(|bars| {
                                for (lbl, val, col_bar, icon) in stat_rows {
                                    let gr = stat_grade(val);
                                    let ratio = (val / 110.0).clamp(0.08, 1.0);
                                    bars.spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(2.0),
                                        ..default()
                                    })
                                    .with_children(|row| {
                                        row.spawn(Node {
                                            width: Val::Percent(100.0),
                                            flex_direction: FlexDirection::Row,
                                            justify_content: JustifyContent::SpaceBetween,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        })
                                        .with_children(|top_row| {
                                            top_row
                                                .spawn(Node {
                                                    flex_direction: FlexDirection::Row,
                                                    align_items: AlignItems::Center,
                                                    column_gap: Val::Px(5.0),
                                                    ..default()
                                                })
                                                .with_children(|l| {
                                                    l.spawn((
                                                        ImageNode::new(icon),
                                                        Node {
                                                            width: Val::Px(13.0),
                                                            height: Val::Px(13.0),
                                                            ..default()
                                                        },
                                                    ));
                                                    l.spawn((
                                                        Text::new(lbl),
                                                        txt(&fonts.bold, 11.0),
                                                        TextColor(AHTEN_INK),
                                                    ));
                                                });

                                            top_row
                                                .spawn(Node {
                                                    flex_direction: FlexDirection::Row,
                                                    align_items: AlignItems::Center,
                                                    column_gap: Val::Px(4.0),
                                                    ..default()
                                                })
                                                .with_children(|r| {
                                                    r.spawn((
                                                        Text::new(format!("{:.0}", val)),
                                                        txt(&fonts.bold, 11.0),
                                                        TextColor(AHTEN_INK),
                                                    ));
                                                    r.spawn((
                                                        Text::new(gr),
                                                        txt(&fonts.display, 11.5),
                                                        TextColor(grade_color(gr)),
                                                    ));
                                                });
                                        });

                                        row.spawn((
                                            MaterialNode(
                                                ui_mats.add(stat_gauge_material(col_bar, 1.0, ratio)),
                                            ),
                                            Node {
                                                width: Val::Percent(100.0),
                                                height: Val::Px(6.0),
                                                ..default()
                                            },
                                        ));
                                    });
                                }
                            });
                        });

                        // D. All 3 Tier-1 Starter Signatures Shown Directly for 1-Click Selection
                        pod.spawn(Node {
                            width: Val::Percent(100.0),
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            min_height: Val::Px(0.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(7.0),
                            overflow: Overflow::clip(),
                            ..default()
                        })
                        .with_children(|sig| {
                            sig.spawn(Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(20.0),
                                flex_shrink: 0.0,
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|shdr| {
                                shdr.spawn((
                                    Text::new("STARTER SIGNATURE"),
                                    txt(&fonts.display, 11.5),
                                    TextColor(ACCENT_GOLD),
                                ));
                                shdr.spawn((
                                    Text::new("x2 COPIES IN DECK"),
                                    txt(&fonts.bold, 10.5),
                                    TextColor(AHTEN_INK_SOFT),
                                ));
                            });

                            for (c_idx, &cid) in starter_choices.iter().enumerate() {
                                let is_selected = cid == starter_cid;
                                let def = card_def(cid, CardOwner::Striker(role));
                                let cat_acc = category_accent(def.category);
                                let card_bg = if is_selected {
                                    Color::srgb(0.11, 0.165, 0.285)
                                } else {
                                    AHTEN_CARD
                                };
                                let card_border = if is_selected { s_accent } else { AHTEN_BORDER };
                                let summary = crate::hud::clean_card_summary(&def, Some(arena_st));
                                let tags_txt = if def.tags.is_empty() {
                                    def.category.label().to_uppercase()
                                } else {
                                    def.tags
                                        .iter()
                                        .take(2)
                                        .map(|t| t.label().to_uppercase())
                                        .collect::<Vec<_>>()
                                        .join(" · ")
                                };

                                sig.spawn((
                                    Button,
                                    Node {
                                        width: Val::Percent(100.0),
                                        flex_grow: 1.0,
                                        flex_basis: Val::Px(0.0),
                                        min_height: Val::Px(0.0),
                                        padding: UiRect::axes(Val::Px(11.0), Val::Px(8.0)),
                                        border: UiRect::all(Val::Px(if is_selected { 2.0 } else { 1.0 })),
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(10.0),
                                        overflow: Overflow::clip(),
                                        ..default()
                                    },
                                    BackgroundColor(card_bg),
                                    BorderColor(card_border),
                                    RlSelectStarterCardBtn {
                                        slot: role,
                                        choice_idx: c_idx,
                                    },
                                ))
                                .with_children(|mv| {
                                    // Left Icon + Cost
                                    mv.spawn(Node {
                                        width: Val::Px(48.0),
                                        flex_shrink: 0.0,
                                        flex_direction: FlexDirection::Column,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        row_gap: Val::Px(4.0),
                                        ..default()
                                    })
                                    .with_children(|ic| {
                                        let mut icon_node = ImageNode::new(
                                            pixel_assets.card_category_icon(def.category, false),
                                        );
                                        icon_node.color = cat_acc;
                                        ic.spawn((
                                            icon_node,
                                            Node {
                                                width: Val::Px(34.0),
                                                height: Val::Px(34.0),
                                                ..default()
                                            },
                                        ));
                                        ic.spawn((
                                            Text::new(format!("{:.0} ST", def.stamina_cost)),
                                            txt(&fonts.display, 10.5),
                                            TextColor(ACCENT_EMERALD),
                                        ));
                                    });

                                    // Center Title + Tag + Summary
                                    mv.spawn(Node {
                                        flex_grow: 1.0,
                                        flex_basis: Val::Px(0.0),
                                        flex_direction: FlexDirection::Column,
                                        justify_content: JustifyContent::Center,
                                        row_gap: Val::Px(3.0),
                                        ..default()
                                    })
                                    .with_children(|tx| {
                                        tx.spawn(Node {
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            column_gap: Val::Px(6.0),
                                            ..default()
                                        })
                                        .with_children(|head| {
                                            head.spawn((
                                                Text::new(def.name.to_uppercase()),
                                                txt(&fonts.display, 14.0),
                                                TextColor(if is_selected {
                                                    PAPER_BG
                                                } else {
                                                    AHTEN_INK
                                                }),
                                            ));
                                            head.spawn((
                                                Node {
                                                    padding: UiRect::axes(Val::Px(5.0), Val::Px(1.5)),
                                                    ..default()
                                                },
                                                BackgroundColor(AHTEN_SURFACE),
                                            ))
                                            .with_child((
                                                Text::new(tags_txt),
                                                txt(&fonts.bold, 9.5),
                                                TextColor(cat_acc),
                                            ));
                                        });

                                        tx.spawn((
                                            Text::new(summary),
                                            txt(&fonts.regular, 11.0),
                                            TextLayout::new_with_linebreak(LineBreak::WordBoundary),
                                            TextColor(AHTEN_INK_SOFT),
                                        ));
                                    });

                                    // Right Status Pill
                                    mv.spawn((
                                        Node {
                                            flex_shrink: 0.0,
                                            padding: UiRect::axes(Val::Px(9.0), Val::Px(4.0)),
                                            ..default()
                                        },
                                        BackgroundColor(if is_selected {
                                            s_accent
                                        } else {
                                            AHTEN_SURFACE
                                        }),
                                    ))
                                    .with_child((
                                        Text::new(if is_selected { "ACTIVE" } else { "PICK" }),
                                        txt(&fonts.display, 10.0),
                                        TextColor(if is_selected {
                                            DARK_TEXT
                                        } else {
                                            AHTEN_INK_SOFT
                                        }),
                                    ));
                                });
                            }
                        });
                    });
                }
            });
        });
}
