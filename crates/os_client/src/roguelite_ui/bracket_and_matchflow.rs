use bevy::prelude::*;
use os_core::{
    awakening_def, card_def, stat_grade, CardOwner, FocusOrder, RoleSlot, RunOutcome, TeamSide,
};

use crate::interactions::UiHoverMat;
use crate::pixel_art::PixelArtAssets;
use crate::state::{AppScreen, DraftPrompt, MatchResource};
use crate::theme::{
    txt, UiFonts, ACCENT_CLUB, ACCENT_EMERALD, ACCENT_GOLD, ACCENT_RIVAL,
    AHTEN_BORDER, AHTEN_CARD, AHTEN_CARD_HOVER, AHTEN_INK, AHTEN_INK_SOFT, AHTEN_SHELL,
    AHTEN_SURFACE, CTA_BG, CTA_TEXT, PAPER_BG,
};
use crate::ui_style::{
    modal_shell_material, strike_btn_material, sub_panel_material, PersonaUiMaterial,
};

use super::ccg_card::{
    awakening_ccg_spec, coach_card_ccg_spec, spawn_ccg_card, striker_move_ccg_spec,
};
use super::{
    grade_color, spawn_backdrop_layer, spawn_season_top_nav, striker_accent_color,
    RlAdvancePostMatchBtn, RlDraftPickBtn, RlDraftRerollBtn, RlDraftSkipBtn,
    RlKickoffMatchBtn, RlNavBtn, RlSummaryNewRunBtn, RlSummaryTitleBtn, RlVsFocusOrderBtn,
    DARK_TEXT,
};

pub fn render_season_bracket(
    parent: &mut ChildBuilder,
    match_res: &MatchResource,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    spawn_backdrop_layer(parent, pixel_assets.bg_clubhouse_lounge.clone(), 0.22);
    spawn_season_top_nav(parent, match_res, fonts, pixel_assets, ui_mats);

    let Some(ref run) = match_res.season_run else {
        return;
    };
    let rival = &run.upcoming_rival;

    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_grow: 1.0,
            flex_basis: Val::Px(0.0),
            min_height: Val::Px(0.0),
            padding: UiRect::new(Val::Px(18.0), Val::Px(18.0), Val::Px(10.0), Val::Px(12.0)),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            row_gap: Val::Px(12.0),
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|body| {
            // 1. 8-Week Regular Season + 3-Round Playoff Route Track
            body.spawn((
                MaterialNode(ui_mats.add(sub_panel_material(
                    AHTEN_SHELL,
                    ACCENT_GOLD,
                    AHTEN_BORDER,
                    4.5,
                ))),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(165.0),
                    flex_shrink: 0.0,
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
            ))
            .with_children(|track| {
                track
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn((
                            Text::new(if run.playoff_round.is_some() { "PLAYOFFS" } else { "REGULAR SEASON" }),
                            txt(&fonts.display, 23.0),
                            TextColor(ACCENT_GOLD),
                        ));
                        hdr.spawn((
                            Text::new(if run.playoff_round.is_some() {
                                "SINGLE ELIMINATION".to_string()
                            } else if run.wins >= 6 {
                                "QUALIFIED   /   40 CR BONUS SECURED".to_string()
                            } else if run.wins == 5 {
                                "QUALIFIED   /   WIN ONCE MORE FOR 40 CR".to_string()
                            } else if run.losses >= 4 {
                                "OUT OF PLAYOFF CONTENTION".to_string()
                            } else {
                                let need = 5 - run.wins;
                                format!("{need} MORE WIN{} TO QUALIFY", if need == 1 { "" } else { "S" })
                            }),
                            txt(&fonts.display, 19.0),
                            TextColor(ACCENT_CLUB),
                        ));
                    });

                track
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|nodes| {
                        for wk in 1..=8 {
                            let is_cur = run.playoff_round.is_none()
                                && run.outcome == RunOutcome::InProgress
                                && run.week == wk;
                            let is_done = run.playoff_round.is_some()
                                || run.week > wk
                                || run.outcome != RunOutcome::InProgress;
                            let score=match_res.fixtures.get(wk as usize-1);
                            let lost=score.is_some_and(|(a,b)|a<b);
                            let fill = if lost {Color::srgb(0.27,0.07,0.12)} else if is_cur {
                                ACCENT_CLUB
                            } else if is_done {
                                Color::srgb(0.08, 0.20, 0.18)
                            } else {
                                AHTEN_CARD
                            };
                            let border = if lost {ACCENT_RIVAL} else if is_cur {
                                PAPER_BG
                            } else if is_done {
                                ACCENT_EMERALD
                            } else {
                                AHTEN_BORDER
                            };
                            nodes
                                .spawn((
                                    Node {
                                        flex_grow: 1.0,
                                        flex_basis: Val::Px(0.0),
                                        height: Val::Px(74.0),
                                        border: UiRect::all(Val::Px(2.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(fill),
                                    BorderColor(border),
                                ))
                                .with_child((
                                    Text::new(format!("WK {}\n{}", wk,score.map(|(a,b)|format!("{a} - {b}")).unwrap_or_else(||os_core::Venue::for_round(run.run_seed,wk,None).name().into()))),
                                    TextLayout::new_with_justify(JustifyText::Center),
                                    txt(&fonts.display, 15.0),
                                    TextColor(if is_cur { DARK_TEXT } else { AHTEN_INK }),
                                ));
                        }

                        for (pr, label) in [(0, "QF"), (1, "SF"), (2, "FINAL")] {
                            let is_cur = run.playoff_round == Some(pr)
                                && run.outcome == RunOutcome::InProgress;
                            let is_done = run.outcome == RunOutcome::Champion
                                || run.playoff_round.is_some_and(|cur| cur > pr);
                            let fill = if is_cur {
                                ACCENT_GOLD
                            } else if is_done {
                                Color::srgb(0.20, 0.17, 0.08)
                            } else {
                                AHTEN_SURFACE
                            };
                            let border = if is_cur || pr == 2 {
                                ACCENT_GOLD
                            } else {
                                AHTEN_BORDER
                            };
                            nodes
                                .spawn((
                                    Node {
                                        flex_grow: 1.15,
                                        flex_basis: Val::Px(0.0),
                                        height: Val::Px(74.0),
                                        border: UiRect::all(Val::Px(2.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(fill),
                                    BorderColor(border),
                                ))
                                .with_child((
                                    Text::new(format!("{}\n{}",label,match_res.fixtures.get(8+pr as usize).map(|(a,b)|format!("{a} - {b}")).unwrap_or_else(||os_core::Venue::for_round(run.run_seed,8,Some(pr)).name().into()))),
                                    TextLayout::new_with_justify(JustifyText::Center),
                                    txt(&fonts.display, 15.0),
                                    TextColor(if is_cur { DARK_TEXT } else { ACCENT_GOLD }),
                                ));
                        }
                    });
            });

            // 2. Upcoming Rival Scouting Showcase
            body.spawn((
                MaterialNode(ui_mats.add(sub_panel_material(
                    AHTEN_SHELL,
                    ACCENT_RIVAL,
                    AHTEN_BORDER,
                    5.0,
                ))),
                Node {
                    width: Val::Percent(100.0),
                    flex_grow: 1.0,
                    flex_basis: Val::Px(0.0),
                    min_height: Val::Px(0.0),
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(14.0)),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    row_gap: Val::Px(10.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .with_children(|scout| {
                scout
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(2.0),
                            ..default()
                        })
                        .with_children(|left| {
                            left.spawn((
                                Text::new(rival.club_name.to_uppercase()),
                                txt(&fonts.display, 27.0),
                                TextColor(ACCENT_RIVAL),
                            ));
                            let court = os_core::Venue::for_round(run.run_seed, run.week, run.playoff_round);
                            let mut sub_parts = vec![court.name().to_string(), court.rule().to_string()];
                            if rival.stat_bonus_all > 0.0 {
                                sub_parts.push(format!("+{:.0} STATS", rival.stat_bonus_all));
                            }
                            if !rival.relics.is_empty() {
                                sub_parts.push(
                                    rival
                                        .relics
                                        .iter()
                                        .map(|r| r.name().to_uppercase())
                                        .collect::<Vec<_>>()
                                        .join(" · "),
                                );
                            }
                            if !sub_parts.is_empty() {
                                left.spawn((
                                    Text::new(sub_parts.join(" · ")),
                                    txt(&fonts.bold, 18.0),
                                    TextColor(AHTEN_INK_SOFT),
                                ));
                            }
                        });


                    });

                scout
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        min_height: Val::Px(0.0),
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(14.0),
                        ..default()
                    })
                    .with_children(|rpods| {
                        for (idx, role) in RoleSlot::ALL.into_iter().enumerate() {
                            let sid = rival.lineup[idx];
                            let tpl = os_core::striker_template(sid);
                            let s_acc = striker_accent_color(sid);
                            let sigs: Vec<String> = rival.custom_decks[idx]
                                .as_ref()
                                .map(|d| {
                                    let mut out = Vec::new();
                                    for &c in d {
                                        if !c.is_starter_default() {
                                            let nm = card_def(c, CardOwner::Striker(role))
                                                .name
                                                .to_uppercase();
                                            if !out.contains(&nm) {
                                                out.push(nm);
                                            }
                                        }
                                    }
                                    out
                                })
                                .unwrap_or_default();

                            rpods
                                .spawn((
                                    Node {
                                        flex_grow: 1.0,
                                        flex_basis: Val::Px(0.0),
                                        height: Val::Percent(100.0),
                                        padding: UiRect::top(Val::Px(22.0)),
                                        border: UiRect::left(Val::Px(4.0)),
                                        flex_direction: FlexDirection::ColumnReverse,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(12.0),
                                        overflow: Overflow::clip(),
                                        ..default()
                                    },
                                    BackgroundColor(AHTEN_SURFACE),
                                    BorderColor(s_acc),
                                ))
                                .with_children(|p| {
                                    p.spawn((
                                        ImageNode::new(pixel_assets.striker_bust_hd(sid)),
                                        Node {
                                            width: Val::Px(324.0),
                                            height: Val::Px(324.0),
                                            flex_shrink: 0.0,
                                            ..default()
                                        },
                                    ));
                                    p.spawn(Node {
                                        flex_grow: 1.0,
                                        flex_basis: Val::Px(0.0),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(7.0),
                                        align_items: AlignItems::Center,
                                        width: Val::Percent(92.0),
                                        ..default()
                                    })
                                    .with_children(|info| {
                                        info.spawn((
                                            Text::new(role.display_role_name().to_uppercase()),
                                            txt(&fonts.display, 17.0),
                                            TextColor(ACCENT_GOLD),
                                        ));
                                        info.spawn((
                                            Text::new(tpl.name.to_uppercase()),
                                            txt(&fonts.display, 32.0),
                                            TextColor(AHTEN_INK),
                                        ));
                                        info.spawn((
                                            Text::new(if sigs.is_empty() {
                                                "STANDARD".to_string()
                                            } else {
                                                sigs.chunks(2).take(2).map(|pair| pair.join(" · ")).collect::<Vec<_>>().join("\n")
                                            }),
                                            txt(&fonts.bold, 19.0),
                                            TextLayout::new_with_justify(JustifyText::Center),
                                            TextColor(AHTEN_INK_SOFT),
                                        ));
                                        if !rival.awakenings[idx].is_empty() {
                                            let awks = rival.awakenings[idx]
                                                .iter()
                                                .map(|a| awakening_def(*a).name.to_uppercase().replace(' ', "\u{a0}"))
                                                .collect::<Vec<_>>()
                                                .join(" · ");
                                            info.spawn((
                                                Text::new(awks),
                                                TextLayout::new_with_justify(JustifyText::Center),
                                                txt(&fonts.bold, 17.0),
                                                TextColor(ACCENT_GOLD),
                                            ));
                                        }
                                    });
                                });
                        }
                    });
            });
        });
}

pub fn render_pre_match_vs(
    parent: &mut ChildBuilder,
    match_res: &MatchResource,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    let venue=match_res.match_state.arena.venue;
    spawn_backdrop_layer(parent, pixel_assets.bg_vs_stage.clone(), 0.19);

    let club = &match_res.club;
    let rival_opt = match_res.season_run.as_ref().map(|r| &r.upcoming_rival);
    let rival_name = rival_opt
        .map(|r| r.club_name.to_uppercase())
        .unwrap_or_else(|| "CLARION RIVALS".to_string());
    let stage_title = match_res
        .season_run
        .as_ref()
        .map(|r| {
            if let Some(pr) = r.playoff_round {
                match pr {
                    0 => "QUARTERFINAL".to_string(),
                    1 => "SEMIFINAL".to_string(),
                    _ => "FINAL".to_string(),
                }
            } else {
                format!("WEEK {}", r.week)
            }
        })
        .unwrap_or_else(|| "MATCH".to_string());

    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            padding: UiRect::axes(Val::Px(24.0), Val::Px(16.0)),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            row_gap: Val::Px(12.0),
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|col| {
            // Top Broadcast Header
            col.spawn((
                MaterialNode(ui_mats.add(modal_shell_material(AHTEN_SHELL, ACCENT_GOLD, 0.0))),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(64.0),
                    flex_shrink: 0.0,
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(8.0)),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
            ))
            .with_children(|hdr| {
                hdr.spawn((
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
                    RlNavBtn(AppScreen::Clubhouse),
                ))
                .with_child((
                    Text::new("BACK"),
                    txt(&fonts.display, 16.0),
                    TextColor(AHTEN_INK),
                ));

                hdr.spawn((
                    Text::new(format!("{}    /    {}      •      {}",stage_title,venue.name(),venue.rule())),
                    txt(&fonts.display, 22.0),
                    TextColor(ACCENT_GOLD),
                ));

                hdr.spawn((
                    Button,
                    MaterialNode(ui_mats.add(strike_btn_material(
                        CTA_BG,
                        ACCENT_GOLD,
                        PAPER_BG,
                    ))),
                    Node {
                        padding: UiRect::axes(Val::Px(22.0), Val::Px(10.0)),
                        ..default()
                    },
                    UiHoverMat {
                        base_fill: CTA_BG,
                        hover_fill: ACCENT_GOLD,
                        base_border: PAPER_BG,
                        hover_border: PAPER_BG,
                    },
                    RlKickoffMatchBtn,
                ))
                .with_child((
                    Text::new(match match_res.season_run.as_ref().map(|r|r.turns_remaining){
                        Some(1) => "SKIP 1 TURN & KICK OFF".into(),
                        Some(n) if n>0=>format!("SKIP {n} TURNS & KICK OFF"),
                        _=>"KICK OFF".into()
                    }),
                    txt(&fonts.display, 15.5),
                    TextColor(CTA_TEXT),
                ));
            });

            // Split VS Stage: Left Player Squad | Center VS | Right Rival Squad
            col.spawn(Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                min_height: Val::Px(0.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Stretch,
                column_gap: Val::Px(16.0),
                overflow: Overflow::clip(),
                ..default()
            })
            .with_children(|stage| {
                // Left Wing: Player Squad + Focus Orders
                stage
                    .spawn((
                        MaterialNode(ui_mats.add(sub_panel_material(
                            Color::srgba(0.04, 0.075, 0.145, 0.90),
                            ACCENT_CLUB,
                            AHTEN_BORDER,
                            5.0,
                        ))),
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            height: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::SpaceBetween,
                            row_gap: Val::Px(8.0),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                    ))
                    .with_children(|left| {
                        left.spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|th| {
                            th.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(10.0),
                                ..default()
                            })
                            .with_children(|ch| {
                                ch.spawn((
                                    ImageNode::new(pixel_assets.coach_bust_hd(
                                        TeamSide::Player,
                                        club.coach_gender,
                                    )),
                                    Node {
                                        width: Val::Px(54.0),
                                        height: Val::Px(54.0),
                                        ..default()
                                    },
                                ));
                                ch.spawn((
                                    Text::new(club.club_name.to_uppercase()),
                                    txt(&fonts.display, 22.0),
                                    TextColor(ACCENT_CLUB),
                                ));
                            });
                            th.spawn((
                                Text::new(format!(
                                    "{} COACH CARDS · {} RELICS",
                                    club.manager_deck.len(),
                                    club.relics.len()
                                )),
                                txt(&fonts.bold, 14.0),
                                TextColor(ACCENT_GOLD),
                            ));
                        });

                        for role in RoleSlot::ALL {
                            let ps = &club.strikers[role.index()];
                            let sname = os_core::striker_template(ps.id).name.to_uppercase();
                            let cur_fo = match_res.player_focus_orders[role.index()];
                            let stats_list = [
                                ("PWR", ps.stats.power),
                                ("SPD", ps.stats.speed),
                                ("RES", ps.stats.resilience),
                                ("END", ps.stats.endurance),
                                ("WIT", ps.stats.wit),
                            ];

                            left.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    flex_grow: 1.0,
                                    flex_basis: Val::Px(0.0),
                                    padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                                    border: UiRect::left(Val::Px(4.0)),
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(14.0),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(AHTEN_SURFACE),
                                BorderColor(striker_accent_color(ps.id)),
                            ))
                            .with_children(|row| {
                                row.spawn((
                                    ImageNode::new(pixel_assets.striker_bust_hd(ps.id)),
                                    Node {
                                        width: Val::Px(166.0),
                                        height: Val::Px(166.0),
                                        align_self: AlignSelf::FlexEnd,
                                        flex_shrink: 0.0,
                                        ..default()
                                    },
                                ));
                                row.spawn(Node {
                                    flex_grow: 1.0,
                                    flex_basis: Val::Px(0.0),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(7.0),
                                    ..default()
                                })
                                .with_children(|info| {
                                    info.spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Row,
                                        justify_content: JustifyContent::SpaceBetween,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    })
                                    .with_children(|nh| {
                                        nh.spawn((
                                            Text::new(format!(
                                                "{} · {}",
                                                role.display_role_name().to_uppercase(),
                                                sname
                                            )),
                                            txt(&fonts.display, 18.0),
                                            TextColor(AHTEN_INK),
                                        ));
                                        nh.spawn((
                                            Node {
                                                padding: UiRect::axes(Val::Px(7.0), Val::Px(2.0)),
                                                ..default()
                                            },
                                            BackgroundColor(AHTEN_CARD),
                                        ))
                                        .with_child((
                                            Text::new(format!("LV {}   /   {}   /   {} CARDS",ps.level,os_core::striker_archetype_names(ps.id)[ps.path%3].to_uppercase(),ps.deck.len())),
                                            txt(&fonts.display, 14.0),
                                            TextColor(ACCENT_GOLD),
                                        ));
                                    });

                                    info.spawn(Node {
                                        flex_direction: FlexDirection::Row,
                                        flex_wrap: FlexWrap::Wrap,
                                        column_gap: Val::Px(5.0),
                                        row_gap: Val::Px(4.0),
                                        ..default()
                                    })
                                    .with_children(|sg| {
                                        for (lbl, val) in stats_list {
                                            let gr = stat_grade(val);
                                            sg.spawn((
                                                Node {
                                                    padding: UiRect::axes(Val::Px(6.0), Val::Px(2.5)),
                                                    column_gap: Val::Px(4.0),
                                                    align_items: AlignItems::Center,
                                                    ..default()
                                                },
                                                BackgroundColor(AHTEN_CARD),
                                            ))
                                            .with_children(|pill| {
                                                pill.spawn((
                                                    Text::new(format!("{} {:.0}", lbl, val)),
                                                    txt(&fonts.bold, 14.0),
                                                    TextColor(AHTEN_INK),
                                                ));
                                                pill.spawn((
                                                    Text::new(gr),
                                                    txt(&fonts.display, 14.0),
                                                    TextColor(grade_color(gr)),
                                                ));
                                            });
                                        }
                                    });

                                    info.spawn(Node {
                                        flex_direction: FlexDirection::Row,
                                        column_gap: Val::Px(6.0),
                                        ..default()
                                    })
                                    .with_children(|fos| {
                                        for order in FocusOrder::ALL {
                                            let active = order == cur_fo;
                                            fos.spawn((
                                                Button,
                                                Node {
                                                    padding: UiRect::axes(Val::Px(11.0), Val::Px(6.0)),
                                                    border: UiRect::all(Val::Px(1.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(if active {
                                                    ACCENT_CLUB
                                                } else {
                                                    AHTEN_CARD
                                                }),
                                                BorderColor(if active {
                                                    PAPER_BG
                                                } else {
                                                    AHTEN_BORDER
                                                }),
                                                RlVsFocusOrderBtn { slot: role, order },
                                            ))
                                            .with_child((
                                                Text::new(order.label().to_uppercase()),
                                                txt(&fonts.display, 14.0),
                                                TextColor(if active {
                                                    DARK_TEXT
                                                } else {
                                                    AHTEN_INK_SOFT
                                                }),
                                            ));
                                        }
                                    });
                                });
                            });
                        }
                    });

                // Center VS Emblem Column
                stage
                    .spawn(Node {
                        width: Val::Px(96.0),
                        flex_shrink: 0.0,
                        height: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(14.0),
                        ..default()
                    })
                    .with_children(|vs| {
                        vs.spawn((
                            Text::new("VS"),
                            txt(&fonts.display, 44.0),
                            TextColor(ACCENT_GOLD),
                        ));
                    });

                // Right Wing: Rival Squad
                stage
                    .spawn((
                        MaterialNode(ui_mats.add(sub_panel_material(
                            Color::srgba(0.145, 0.045, 0.085, 0.90),
                            ACCENT_RIVAL,
                            AHTEN_BORDER,
                            5.0,
                        ))),
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            height: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::SpaceBetween,
                            row_gap: Val::Px(8.0),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                    ))
                    .with_children(|right| {
                        right
                            .spawn(Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|th| {
                                th.spawn((
                                    Text::new(rival_name),
                                    txt(&fonts.display, 22.0),
                                    TextColor(ACCENT_RIVAL),
                                ));
                                th.spawn((
                                    ImageNode::new(pixel_assets.coach_enemy_bust_hd.clone()),
                                    Node {
                                        width: Val::Px(54.0),
                                        height: Val::Px(54.0),
                                        ..default()
                                    },
                                ));
                            });

                        for role in RoleSlot::ALL.into_iter() {
                            let sid = rival_opt
                                .map(|r| r.lineup[role.index()])
                                .unwrap_or(match_res.opponent_lineup[role.index()]);
                            let tpl = os_core::striker_template(sid);
                            let bonus = rival_opt.map(|r| r.stat_bonus_all).unwrap_or(0.0);
                            let r_stats = [
                                ("PWR", tpl.base_stats.power + bonus),
                                ("SPD", tpl.base_stats.speed + bonus),
                                ("RES", tpl.base_stats.resilience + bonus),
                                ("END", tpl.base_stats.endurance + bonus),
                                ("WIT", tpl.base_stats.wit + bonus),
                            ];
                            let sigs: Vec<String> = rival_opt
                                .and_then(|r| r.custom_decks[role.index()].as_ref())
                                .map(|d| {
                                    let mut out = Vec::new();
                                    for &c in d {
                                        if !c.is_starter_default() {
                                            let nm = card_def(c, CardOwner::Striker(role))
                                                .name
                                                .to_uppercase();
                                            if !out.contains(&nm) {
                                                out.push(nm);
                                            }
                                        }
                                    }
                                    out
                                })
                                .unwrap_or_default();

                            right
                                .spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        flex_grow: 1.0,
                                        flex_basis: Val::Px(0.0),
                                        padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                                        border: UiRect::right(Val::Px(4.0)),
                                        flex_direction: FlexDirection::Row,
                                        justify_content: JustifyContent::SpaceBetween,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(14.0),
                                        overflow: Overflow::clip(),
                                        ..default()
                                    },
                                    BackgroundColor(AHTEN_SURFACE),
                                    BorderColor(ACCENT_RIVAL),
                                ))
                                .with_children(|row| {
                                    row.spawn(Node {
                                        flex_grow: 1.0,
                                        flex_basis: Val::Px(0.0),
                                        flex_direction: FlexDirection::Column,
                                        align_items: AlignItems::FlexEnd,
                                        row_gap: Val::Px(7.0),
                                        ..default()
                                    })
                                    .with_children(|info| {
                                        info.spawn((
                                            Text::new(format!(
                                                "{} · {}",
                                                role.display_role_name().to_uppercase(),
                                                tpl.name.to_uppercase()
                                            )),
                                            txt(&fonts.display, 18.0),
                                            TextColor(AHTEN_INK),
                                        ));

                                        info.spawn((
                                            Text::new(if sigs.is_empty() {
                                                "STANDARD DECK".to_string()
                                            } else {
                                                sigs.chunks(2).take(2).map(|pair| pair.join(" · ")).collect::<Vec<_>>().join("\n")
                                            }),
                                            txt(&fonts.bold, 14.0),
                                            TextColor(ACCENT_GOLD),
                                        ));

                                        info.spawn(Node {
                                            flex_direction: FlexDirection::Row,
                                            flex_wrap: FlexWrap::Wrap,
                                            justify_content: JustifyContent::FlexEnd,
                                            column_gap: Val::Px(5.0),
                                            row_gap: Val::Px(4.0),
                                            ..default()
                                        })
                                        .with_children(|sg| {
                                            for (lbl, val) in r_stats {
                                                let gr = stat_grade(val);
                                                sg.spawn((
                                                    Node {
                                                        padding: UiRect::axes(Val::Px(6.0), Val::Px(2.5)),
                                                        column_gap: Val::Px(4.0),
                                                        align_items: AlignItems::Center,
                                                        ..default()
                                                    },
                                                    BackgroundColor(AHTEN_CARD),
                                                ))
                                                .with_children(|pill| {
                                                    pill.spawn((
                                                        Text::new(format!("{} {:.0}", lbl, val)),
                                                        txt(&fonts.bold, 14.0),
                                                        TextColor(AHTEN_INK),
                                                    ));
                                                    pill.spawn((
                                                        Text::new(gr),
                                                        txt(&fonts.display, 14.0),
                                                        TextColor(grade_color(gr)),
                                                    ));
                                                });
                                            }
                                        });
                                    });

                                    row.spawn((
                                        ImageNode::new(pixel_assets.striker_bust_hd(sid)),
                                        Node {
                                            width: Val::Px(144.0),
                                            height: Val::Px(144.0),
                                            flex_shrink: 0.0,
                                            ..default()
                                        },
                                    ));
                                });
                        }
                    });
            });
        });
}

pub fn render_post_match_rewards(
    parent: &mut ChildBuilder,
    match_res: &MatchResource,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    spawn_backdrop_layer(parent, pixel_assets.bg_vs_stage.clone(), 0.26);

    let report = match_res.last_match_report.clone();
    let won = report.as_ref().is_none_or(|r| r.won);
    let accent = if won { ACCENT_GOLD } else { ACCENT_RIVAL };
    let rerolls = match_res
        .season_run
        .as_ref()
        .map(|r| r.draft_rerolls_remaining)
        .unwrap_or(0);
    let run_finished = match_res
        .season_run
        .as_ref()
        .is_some_and(|r| r.outcome != RunOutcome::InProgress);

    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            padding: UiRect::axes(Val::Px(26.0), Val::Px(16.0)),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            row_gap: Val::Px(14.0),
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|col| {
            // 1. Scoreboard + MVP Spotlight Banner
            col.spawn((
                MaterialNode(ui_mats.add(modal_shell_material(AHTEN_SHELL, accent, 0.0))),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(132.0),
                    flex_shrink: 0.0,
                    padding: UiRect::axes(Val::Px(22.0), Val::Px(12.0)),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: Val::Px(18.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .with_children(|top| {
                if let Some(ref rep) = report {
                    top.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|sc| {
                        sc.spawn((
                            Text::new(format!(
                                "{} · {} - {}",
                                if rep.won { "VICTORY" } else { "DEFEAT" },
                                rep.player_score,
                                rep.opponent_score
                            )),
                            txt(&fonts.display, 32.0),
                            TextColor(if rep.won { ACCENT_CLUB } else { ACCENT_RIVAL }),
                        ));
                        sc.spawn((
                            Text::new(format!("+{} CR", rep.credits_earned)),
                            txt(&fonts.display, 18.0),
                            TextColor(ACCENT_GOLD),
                        ));
                        let mut notes = rep.bond_ups.clone();
                        notes.extend(rep.leveled_notes.clone());
                        if !notes.is_empty() {
                            sc.spawn((
                                Text::new(notes.join(" · ")),
                                txt(&fonts.bold, 19.0),
                                TextColor(ACCENT_EMERALD),
                            ));
                        }
                    });

                    top.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
                            border: UiRect::left(Val::Px(4.0)),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(12.0),
                            ..default()
                        },
                        BackgroundColor(AHTEN_SURFACE),
                        BorderColor(ACCENT_GOLD),
                    ))
                    .with_children(|mvp| {
                        mvp.spawn((
                            ImageNode::new(pixel_assets.striker_bust_hd(rep.mvp_id)),
                            Node {
                                width: Val::Px(96.0),
                                height: Val::Px(96.0),
                                ..default()
                            },
                        ));
                        mvp.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(4.0),
                            ..default()
                        })
                        .with_children(|m| {
                            m.spawn((
                                Text::new(format!(
                                    "MVP · {}",
                                    os_core::striker_template(rep.mvp_id).name.to_uppercase()
                                )),
                                txt(&fonts.display, 19.0),
                                TextColor(ACCENT_GOLD),
                            ));
                            m.spawn((
                                Text::new(format!(
                                    "{}G · {}S · {}KO",
                                    rep.goals, rep.saves, rep.kos
                                )),
                                txt(&fonts.bold, 17.0),
                                TextColor(AHTEN_INK),
                            ));
                        });
                    });
                }


            });

            // 2. Interactive 3-Card Vertical CCG Draft Stage
            col.spawn((
                BackgroundColor(AHTEN_SHELL.with_alpha(0.42)),
                Node {
                    width: Val::Percent(100.0),
                    flex_grow: 1.0,
                    flex_basis: Val::Px(0.0),
                    min_height: Val::Px(0.0),
                    padding: UiRect::axes(Val::Px(24.0), Val::Px(16.0)),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .with_children(|stage| {
                if let Some(&prompt) = match_res.draft_queue.front() {
                    stage
                        .spawn((BackgroundColor(AHTEN_SHELL), BorderRadius::all(Val::Px(12.0)), Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(8.0)),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        }))
                        .with_children(|hdr| {
                            hdr.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(12.0),
                                ..default()
                            })
                            .with_children(|left| {
                                let (bust, title_txt) = match prompt {
                                    DraftPrompt::Card { slot } => {
                                        let ps = &match_res.club.strikers[slot.index()];
                                        let nm = os_core::striker_template(ps.id)
                                            .name
                                            .to_uppercase();
                                        let path=&os_core::striker_archetype_names(ps.id)[ps.path%3];
                                        (pixel_assets.striker_bust_hd(ps.id), format!("{nm}   /   {}",path.to_uppercase()))
                                    }
                                    DraftPrompt::Awakening { slot } => {
                                        let ps = &match_res.club.strikers[slot.index()];
                                        let nm = os_core::striker_template(ps.id)
                                            .name
                                            .to_uppercase();
                                        (
                                            pixel_assets.striker_bust_hd(ps.id),
                                            format!("{} · AWAKENING", nm),
                                        )
                                    }
                                    DraftPrompt::CoachCard => (
                                        pixel_assets.coach_bust_hd(
                                            TeamSide::Player,
                                            match_res.club.coach_gender,
                                        ),
                                        "COACH PLAYBOOK".to_string(),
                                    ),
                                };

                                left.spawn((
                                    ImageNode::new(bust),
                                    Node {
                                        width: Val::Px(76.0),
                                        height: Val::Px(76.0),
                                        ..default()
                                    },
                                ));
                                left.spawn((
                                    Text::new(title_txt),
                                    txt(&fonts.display, 22.0),
                                    TextColor(AHTEN_INK),
                                ));
                                let rem = match_res.draft_queue.len();
                                left.spawn((
                                    Node {
                                        padding: UiRect::axes(Val::Px(9.0), Val::Px(4.0)),
                                        ..default()
                                    },
                                    BackgroundColor(AHTEN_SURFACE),
                                ))
                                .with_child((
                                    Text::new(format!(
                                        "{} REWARD{} LEFT",
                                        rem,
                                        if rem == 1 { "" } else { "S" }
                                    )),
                                    txt(&fonts.display, 17.0),
                                    TextColor(ACCENT_GOLD),
                                ));
                            });

                            hdr.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(10.0),
                                ..default()
                            })
                            .with_children(|btns| {
                                if matches!(prompt, DraftPrompt::Card { .. } | DraftPrompt::CoachCard)
                                    && rerolls > 0
                                {
                                    btns.spawn((
                                        Button,
                                        MaterialNode(ui_mats.add(strike_btn_material(
                                            ACCENT_CLUB,
                                            ACCENT_GOLD,
                                            PAPER_BG,
                                        ))),
                                        Node {
                                            padding: UiRect::axes(Val::Px(26.0), Val::Px(12.0)),
                                            ..default()
                                        },
                                        UiHoverMat {
                                            base_fill: ACCENT_CLUB,
                                            hover_fill: ACCENT_GOLD,
                                            base_border: PAPER_BG,
                                            hover_border: PAPER_BG,
                                        },
                                        RlDraftRerollBtn,
                                    ))
                                    .with_child((
                                        Text::new(format!("REROLL ({})", rerolls)),
                                        txt(&fonts.display, 18.0),
                                        TextColor(DARK_TEXT),
                                    ));
                                }

                                btns.spawn((
                                    Button,
                                    MaterialNode(ui_mats.add(strike_btn_material(
                                        AHTEN_CARD,
                                        AHTEN_BORDER,
                                        AHTEN_BORDER,
                                    ))),
                                    Node {
                                        padding: UiRect::axes(Val::Px(26.0), Val::Px(12.0)),
                                        ..default()
                                    },
                                    UiHoverMat {
                                        base_fill: AHTEN_CARD,
                                        hover_fill: AHTEN_CARD_HOVER,
                                        base_border: AHTEN_BORDER,
                                        hover_border: PAPER_BG,
                                    },
                                    RlDraftSkipBtn,
                                ))
                                .with_child((
                                    Text::new("SKIP"),
                                    txt(&fonts.display, 18.0),
                                    TextColor(AHTEN_INK_SOFT),
                                ));
                            });
                        });

                    stage
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(32.0),
                            ..default()
                        })
                        .with_children(|row| match prompt {
                            DraftPrompt::Card { slot } => {
                                let arena_st = match_res
                                    .match_state
                                    .arena
                                    .striker(TeamSide::Player, slot);
                                for (idx, &cid) in match_res.card_choices.iter().enumerate() {
                                    let destination = match match_res.club.striker(slot).draft_destination(cid) {
                                        Ok(Some(old)) => format!("REPLACES {}", card_def(old, CardOwner::Striker(slot)).name.to_uppercase()),
                                        Ok(None) => "ADD TO DECK".to_string(),
                                        Err(reason) => format!("RESERVE   /   {reason}"),
                                    };
                                    let spec = striker_move_ccg_spec(
                                        pixel_assets,
                                        cid,
                                        CardOwner::Striker(slot),
                                        Some(arena_st),
                                        340.0,
                                        490.0,
                                        true,
                                        false,
                                        1,
                                        Some((destination, ACCENT_GOLD)),
                                        false,
                                    );
                                    spawn_ccg_card(
                                        row,
                                        fonts,
                                        pixel_assets,
                                        ui_mats,
                                        spec,
                                        RlDraftPickBtn(idx),
                                    );
                                }
                            }
                            DraftPrompt::Awakening { .. } => {
                                for (idx, &aid) in match_res.awakening_choices.iter().enumerate() {
                                    let spec =
                                        awakening_ccg_spec(pixel_assets, aid, 340.0, 490.0);
                                    spawn_ccg_card(
                                        row,
                                        fonts,
                                        pixel_assets,
                                        ui_mats,
                                        spec,
                                        RlDraftPickBtn(idx),
                                    );
                                }
                            }
                            DraftPrompt::CoachCard => {
                                for (idx, &cid) in match_res.coach_card_choices.iter().enumerate() {
                                    let spec = coach_card_ccg_spec(
                                        pixel_assets,
                                        cid,
                                        340.0,
                                        490.0,
                                        true,
                                        1,
                                        Some(("ADD TO PLAYBOOK".to_string(), ACCENT_GOLD)),
                                        false,
                                    );
                                    spawn_ccg_card(
                                        row,
                                        fonts,
                                        pixel_assets,
                                        ui_mats,
                                        spec,
                                        RlDraftPickBtn(idx),
                                    );
                                }
                            }
                        });
                } else {
                    stage
                        .spawn(Node {
                            flex_grow: 1.0,
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(16.0),
                            ..default()
                        })
                        .with_children(|done| {
                            let btn_lbl = if run_finished {
                                "SEASON SUMMARY"
                            } else {
                                "NEXT WEEK"
                            };
                            done.spawn((
                                Button,
                                MaterialNode(ui_mats.add(strike_btn_material(
                                    CTA_BG,
                                    ACCENT_GOLD,
                                    PAPER_BG,
                                ))),
                                Node {
                                    padding: UiRect::axes(Val::Px(28.0), Val::Px(14.0)),
                                    ..default()
                                },
                                UiHoverMat {
                                    base_fill: CTA_BG,
                                    hover_fill: ACCENT_GOLD,
                                    base_border: PAPER_BG,
                                    hover_border: PAPER_BG,
                                },
                                RlAdvancePostMatchBtn,
                            ))
                            .with_child((
                                Text::new(btn_lbl),
                                txt(&fonts.display, 18.0),
                                TextColor(CTA_TEXT),
                            ));
                        });
                }
            });
        });
}

pub fn render_run_summary(
    parent: &mut ChildBuilder,
    match_res: &MatchResource,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    _: &mut Assets<PersonaUiMaterial>,
) {
    use super::title_and_draft::{action, area, art_at, label, stage, NAVY, PINK};
    let Some(run) = &match_res.season_run else { return };
    let (headline, accent) = match run.outcome {
        RunOutcome::Champion => ("CHAMPIONS", ACCENT_GOLD),
        RunOutcome::EliminatedPlayoffs { round: 2 } => ("FINALISTS", ACCENT_CLUB),
        RunOutcome::EliminatedPlayoffs { round: 1 } => ("SEMIFINALISTS", ACCENT_CLUB),
        RunOutcome::EliminatedPlayoffs { .. } => ("QUARTERFINALISTS", ACCENT_CLUB),
        _ => ("MISSED PLAYOFFS", Color::srgb(1., 0.48, 0.55)),
    };
    spawn_backdrop_layer(parent, pixel_assets.bg_title_stadium.clone(), 0.14);
    parent.spawn(stage()).with_children(|screen| {
        let slab = |x,y,w,h| (area(x,y,w,h), BackgroundColor(NAVY), BorderRadius::all(Val::Px(12.)));
        screen.spawn(slab(48., 32., 1504., 124.)).with_children(|top| {
            label(top, &fonts.bold, format!("DIVISION {}    /    SEASON RECAP", match_res.division+1),
                22., PAPER_BG, area(32., 14., 605., 32.));
            label(top, &fonts.display, headline, 51., accent, area(29., 43., 710., 78.));
            for (i,(caption, value)) in [
                ("RECORD", format!("{}W  {}L",run.wins,run.losses)),
                ("GOALS", run.total_goals_scored.to_string()),
                ("KNOCKOUTS", run.total_kos.to_string()),
                ("RELICS", match_res.club.relics.len().to_string()),
            ].into_iter().enumerate() {
                let x = 750. + i as f32 * 188.;
                label(top,&fonts.bold,caption,20.,ACCENT_CLUB,area(x,26.,181.,34.));
                label(top,&fonts.display,value,33.,PAPER_BG,area(x,58.,185.,58.));
            }
        });
        for i in 0..11 {
            let round = match i {
                8 => "QF".to_string(),
                9 => "SF".to_string(),
                10 => "FINAL".to_string(),
                _ => format!("WEEK {}",i+1),
            };
            let (score, ink) = match match_res.fixtures.get(i) {
                Some((a,b)) => (format!("{a} - {b}"), if a > b { ACCENT_EMERALD } else { Color::srgb(1.,0.49,0.57) }),
                None => ("—".into(), AHTEN_INK_SOFT),
            };
            screen.spawn(slab(48.+i as f32*137.5,172.,129.,87.)).with_children(|tile| {
                label(tile,&fonts.bold,round,18.,AHTEN_INK_SOFT,area(18.,9.,108.,29.));
                label(tile,&fonts.display,score,26.,ink,area(17.,36.,110.,42.));
            });
        }
        for (index,role) in RoleSlot::ALL.into_iter().enumerate() {
            let ps = match_res.club.striker(role);
            let tpl = os_core::striker_template(ps.id);
            screen.spawn(slab(48.+index as f32*507.,278.,490.,488.)).with_children(|plate|{
                let band = striker_accent_color(ps.id);
                plate.spawn((area(0.,0.,8.,488.),BackgroundColor(band)));
                label(plate,&fonts.bold,role.display_role_name().to_uppercase(),21.,ACCENT_CLUB,area(30.,18.,265.,36.));
                label(plate,&fonts.display,tpl.name.to_uppercase(),35.,PAPER_BG,area(28.,52.,335.,60.));
                label(plate,&fonts.display,format!("LV {}", ps.level),24.,ACCENT_GOLD,area(366.,28.,116.,44.));
                art_at(plate,pixel_assets.striker_bust_hd(ps.id),94.,108.,302.);
                plate.spawn((area(8.,402.,482.,86.), BackgroundColor(AHTEN_CARD)));
                label(plate,&fonts.display,os_core::striker_archetype_names(ps.id)[ps.path%3].to_uppercase(),
                    23.,PAPER_BG,area(28.,412.,436.,35.));
                label(plate,&fonts.bold,format!("CARDS  {}    /    UPGRADES  {}    /    RESERVE  {}",
                    ps.deck.len(), ps.upgraded_copies.iter().map(|pair|pair.1).sum::<usize>(),ps.reserve.len()),
                    18.,AHTEN_INK_SOFT,area(29.,449.,449.,32.));
            });
        }
        action(screen,fonts,RlSummaryTitleBtn,"TITLE",21.,area(48.,791.,215.,72.),NAVY);
        action(screen,fonts,RlSummaryNewRunBtn,"NEW SEASON",27.,area(1172.,791.,380.,72.),PINK);
    });
}
