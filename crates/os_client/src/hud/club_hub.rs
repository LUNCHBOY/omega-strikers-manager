#[allow(unused_imports)]
use super::*;

pub fn sync_setup_modal(
    mut commands: Commands,
    mut match_res: ResMut<MatchResource>,
    fonts: Res<UiFonts>,
    pixel_assets: Res<PixelArtAssets>,
    mut ui_mats: ResMut<Assets<PersonaUiMaterial>>,
    mut modal_q: Query<(Entity, Option<&Children>, &mut Node), With<SetupModalRoot>>,
) {
    if match_res.app_screen != crate::state::AppScreen::LiveMatch {
        if let Ok((_, _, mut root_node)) = modal_q.get_single_mut() {
            root_node.display = Display::None;
        }
        return;
    }
    if !match_res.setup_dirty {
        return;
    }
    match_res.setup_dirty = false;

    let Ok((root_ent, children_opt, mut root_node)) = modal_q.get_single_mut() else {
        return;
    };
    if let Some(children) = children_opt {
        for &c in children.iter() {
            commands.entity(c).despawn_recursive();
        }
    }
    if !match_res.setup_open {
        root_node.display = Display::None;
        return;
    }
    root_node.display = Display::Flex;

    let in_season = match_res.season_run.is_some();
    let active_tab = match_res.club_hub_tab;
    let is_match_over = matches!(match_res.match_state.phase, MatchPhase::MatchOver { .. });

    commands.entity(root_ent).with_children(|bg| {
        bg.spawn((
            MaterialNode(ui_mats.add(modal_shell_material(AHTEN_SHELL, ACCENT_CLUB, 56.0))),
            Node {
                width: Val::Px(1140.0),
                max_height: Val::Px(700.0),
                padding: UiRect::new(Val::Px(22.0), Val::Px(22.0), Val::Px(10.0), Val::Px(14.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                overflow: Overflow::clip(),
                ..default()
            },
        ))
        .with_children(|sheet| {
            // 1. Dark Obsidian Stadium Header
            render_hub_header(
                sheet,
                &match_res,
                &fonts,
                &pixel_assets,
                &mut ui_mats,
                is_match_over,
            );

            // 2. Owned Relics Strip (compact 1-row bar in Season Run or when relics exist)
            if in_season || !match_res.club.relics.is_empty() {
                render_relics_strip(sheet, &match_res.club, &fonts);
            }

            // 3. 4-Tab Broadcast Bar
            sheet
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_shrink: 0.0,
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|tabs| {
                    for tab in ClubHubTab::ALL {
                        let active = tab == active_tab;
                        let fill = if active { ACCENT_CLUB } else { AHTEN_SURFACE };
                        let border = if active { PAPER_BG } else { AHTEN_BORDER };
                        let accent = if active { ACCENT_GOLD } else { ACCENT_CLUB };
                        tabs.spawn((
                            Button,
                            MaterialNode(ui_mats.add(strike_btn_material(fill, accent, border))),
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            UiHoverMat {
                                base_fill: fill,
                                hover_fill: if active {
                                    ACCENT_CLUB
                                } else {
                                    AHTEN_CARD_HOVER
                                },
                                base_border: border,
                                hover_border: ACCENT_CLUB,
                            },
                            ClubHubTabBtn(tab),
                        ))
                        .with_child((
                            Text::new(tab.season_label(in_season)),
                            txt(&fonts.display, 13.0),
                            TextColor(if active { PAPER_BG } else { AHTEN_INK_SOFT }),
                        ));
                    }
                });

            // 4. Active Tab Content
            match active_tab {
                ClubHubTab::Training => {
                    if in_season {
                        render_season_schedule_tab(
                            sheet,
                            &match_res,
                            &fonts,
                            &pixel_assets,
                            &mut ui_mats,
                        );
                    } else {
                        render_exhibition_training_tab(
                            sheet,
                            &match_res,
                            &fonts,
                            &pixel_assets,
                            &mut ui_mats,
                        );
                    }
                }
                ClubHubTab::DeckBuilder => {
                    render_deck_builder_tab(
                        sheet,
                        &match_res,
                        &fonts,
                        &pixel_assets,
                        &mut ui_mats,
                    );
                }
                ClubHubTab::Shop => {
                    render_shop_tab(sheet, &match_res, &fonts, &pixel_assets, &mut ui_mats);
                }
                ClubHubTab::Matchup => {
                    if in_season {
                        render_season_rival_tab(
                            sheet,
                            &match_res,
                            &fonts,
                            &pixel_assets,
                            &mut ui_mats,
                        );
                    } else {
                        render_exhibition_matchup_tab(
                            sheet,
                            &match_res,
                            &fonts,
                            &pixel_assets,
                            &mut ui_mats,
                        );
                    }
                }
            }
        });
    });
}

fn render_hub_header(
    sheet: &mut ChildBuilder,
    match_res: &MatchResource,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
    is_match_over: bool,
) {
    let club = &match_res.club;
    sheet
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Px(36.0),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|hdr| {
            hdr.spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                ..default()
            })
            .with_children(|left| {
                left.spawn((
                    Text::new(club.club_name.to_uppercase()),
                    txt(&fonts.display, 21.0),
                    TextColor(AHTEN_INK),
                ));

                if let Some(ref run) = match_res.season_run {
                    let (season_txt, season_col) = match run.outcome {
                        RunOutcome::Champion => ("CHAMPIONS!".to_string(), ACCENT_GOLD),
                        RunOutcome::MissedPlayoffs | RunOutcome::EliminatedPlayoffs { .. } => {
                            (format!("SEASON OVER · {}-{}", run.wins, run.losses), ACCENT_RIVAL)
                        }
                        RunOutcome::InProgress => {
                            if let Some(pr) = run.playoff_round {
                                let rnd = match pr {
                                    0 => "PLAYOFF QF",
                                    1 => "PLAYOFF SF",
                                    _ => "FINALS",
                                };
                                (format!("{} · {}-{}", rnd, run.wins, run.losses), ACCENT_GOLD)
                            } else {
                                (
                                    format!(
                                        "WEEK {}/8 · {}-{} · PLAYOFF CUT: 5W",
                                        run.week, run.wins, run.losses
                                    ),
                                    ACCENT_CLUB,
                                )
                            }
                        }
                    };
                    left.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                            ..default()
                        },
                        BackgroundColor(AHTEN_SURFACE),
                    ))
                    .with_child((
                        Text::new(season_txt),
                        txt(&fonts.display, 11.5),
                        TextColor(season_col),
                    ));

                    left.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(7.0), Val::Px(3.0)),
                            ..default()
                        },
                        BackgroundColor(AHTEN_SURFACE),
                    ))
                    .with_child((
                        Text::new(format!("TURNS: {}/{}", run.turns_remaining, run.turns_total)),
                        txt(&fonts.display, 11.5),
                        TextColor(if run.turns_remaining > 0 {
                            ACCENT_EMERALD
                        } else {
                            AHTEN_INK_SOFT
                        }),
                    ));

                    left.spawn(Node {
                        padding: UiRect::axes(Val::Px(6.0), Val::Px(3.0)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|chip| {
                        chip.spawn((
                            ImageNode::new(pixel_assets.goal_crest_icon.clone()),
                            Node {
                                width: Val::Px(14.0),
                                height: Val::Px(14.0),
                                ..default()
                            },
                        ));
                        chip.spawn((
                            Text::new(format!("CREDITS: {} CR", club.club_funds)),
                            txt(&fonts.display, 11.5),
                            TextColor(ACCENT_GOLD),
                        ));
                    });
                } else {
                    for (icon_handle, chip_lbl, chip_col) in [
                        (
                            pixel_assets.goal_crest_icon.clone(),
                            format!("{} CR", club.club_funds),
                            AHTEN_INK,
                        ),
                        (
                            pixel_assets.stamina_bolt_icon.clone(),
                            format!("{} TP", club.training_points),
                            if club.training_points > 0 {
                                ACCENT_EMERALD
                            } else {
                                AHTEN_INK_SOFT
                            },
                        ),
                        (
                            pixel_assets.cat_coach_icon.clone(),
                            format!("{} DRAFT", club.draft_picks_available),
                            if club.draft_picks_available > 0 {
                                ACCENT_GOLD
                            } else {
                                AHTEN_INK_SOFT
                            },
                        ),
                    ] {
                        left.spawn(Node {
                            padding: UiRect::axes(Val::Px(6.0), Val::Px(3.0)),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(5.0),
                            ..default()
                        })
                        .with_children(|chip| {
                            chip.spawn((
                                ImageNode::new(icon_handle),
                                Node {
                                    width: Val::Px(14.0),
                                    height: Val::Px(14.0),
                                    ..default()
                                },
                            ));
                            chip.spawn((
                                Text::new(chip_lbl),
                                txt(&fonts.display, 11.5),
                                TextColor(chip_col),
                            ));
                        });
                    }
                }
            });

            hdr.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(8.0),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|btns| {
                btns.spawn((
                    Button,
                    MaterialNode(ui_mats.add(strike_btn_material(
                        AHTEN_CARD,
                        ACCENT_CLUB,
                        AHTEN_BORDER,
                    ))),
                    Node {
                        padding: UiRect::new(Val::Px(10.0), Val::Px(12.0), Val::Px(4.0), Val::Px(5.0)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(5.0),
                        ..default()
                    },
                    UiHoverMat {
                        base_fill: AHTEN_CARD,
                        hover_fill: ACCENT_CLUB,
                        base_border: AHTEN_BORDER,
                        hover_border: PAPER_BG,
                    },
                    ToggleCoachGenderBtn,
                ))
                .with_children(|cb| {
                    cb.spawn((
                        ImageNode::new(
                            pixel_assets.coach_bust_hd(TeamSide::Player, club.coach_gender),
                        ),
                        Node {
                            width: Val::Px(20.0),
                            height: Val::Px(20.0),
                            ..default()
                        },
                    ));
                    cb.spawn((
                        Text::new(format!(
                            "COACH: {}",
                            club.coach_gender.label().to_uppercase()
                        )),
                        txt(&fonts.display, 11.0),
                        TextColor(AHTEN_INK),
                    ));
                });

                let season_active = match_res
                    .season_run
                    .as_ref()
                    .is_some_and(|r| r.outcome == RunOutcome::InProgress);
                if season_active || is_match_over {
                    let cta_label = if is_match_over {
                        "NEXT MATCH"
                    } else {
                        "START MATCH"
                    };
                    btns.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            CTA_BG,
                            ACCENT_GOLD,
                            AHTEN_BORDER,
                        ))),
                        Node {
                            padding: UiRect::new(
                                Val::Px(14.0),
                                Val::Px(16.0),
                                Val::Px(5.0),
                                Val::Px(7.0),
                            ),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: CTA_BG,
                            hover_fill: ACCENT_GOLD,
                            base_border: AHTEN_BORDER,
                            hover_border: PAPER_BG,
                        },
                        NextMatchBtn,
                    ))
                    .with_child((
                        Text::new(cta_label),
                        txt(&fonts.display, 13.0),
                        TextColor(CTA_TEXT),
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
                        padding: UiRect::new(Val::Px(14.0), Val::Px(16.0), Val::Px(5.0), Val::Px(7.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    UiHoverMat {
                        base_fill: AHTEN_CARD,
                        hover_fill: ACCENT_CLUB,
                        base_border: AHTEN_BORDER,
                        hover_border: PAPER_BG,
                    },
                    CloseSetupBtn,
                ))
                .with_child((
                    Text::new("CLOSE"),
                    txt(&fonts.display, 12.0),
                    TextColor(AHTEN_INK),
                ));
            });
        });
}

fn render_relics_strip(sheet: &mut ChildBuilder, club: &os_core::ClubRoster, fonts: &UiFonts) {
    sheet
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(24.0),
                flex_shrink: 0.0,
                padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(AHTEN_SURFACE),
        ))
        .with_children(|bar| {
            bar.spawn((
                Text::new("RELICS:"),
                txt(&fonts.display, 10.0),
                TextColor(ACCENT_GOLD),
            ));
            if club.relics.is_empty() {
                bar.spawn((
                    Text::new("NO RELICS YET — VISIT SHOP OR REACH WEEK 4"),
                    txt(&fonts.bold, 9.5),
                    TextColor(AHTEN_INK_SOFT),
                ));
            } else {
                for &relic in club.relics.iter().take(6) {
                    bar.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(7.0), Val::Px(1.5)),
                            ..default()
                        },
                        BackgroundColor(AHTEN_CARD),
                    ))
                    .with_child((
                        Text::new(relic.name().to_uppercase()),
                        txt(&fonts.bold, 9.0),
                        TextColor(ACCENT_GOLD),
                    ));
                }
                if club.relics.len() > 6 {
                    bar.spawn((
                        Text::new(format!("+{} MORE", club.relics.len() - 6)),
                        txt(&fonts.bold, 9.5),
                        TextColor(AHTEN_INK_SOFT),
                    ));
                }
            }
        });
}

fn render_season_schedule_tab(
    sheet: &mut ChildBuilder,
    match_res: &MatchResource,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    let Some(ref run) = match_res.season_run else {
        return;
    };
    let club = &match_res.club;
    let is_wk1_pre = match_res.is_week1_pre_match();

    if let Some(ref banner) = match_res.season_banner_msg {
        sheet
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(24.0),
                    flex_shrink: 0.0,
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
                    border: UiRect::left(Val::Px(3.0)),
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.07, 0.17, 0.16)),
                BorderColor(ACCENT_EMERALD),
            ))
            .with_child((
                Text::new(banner.clone()),
                txt(&fonts.bold, 10.0),
                TextColor(ACCENT_EMERALD),
            ));
    }

    // Row A: 4 Weekly Schedule Cards side-by-side
    sheet
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Px(112.0),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(10.0),
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|row| {
            if run.turns_remaining == 0 || run.current_turn_offers.is_empty() {
                row.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(AHTEN_SURFACE),
                ))
                .with_child((
                    Text::new(format!(
                        "ALL {} CLUB TURNS COMPLETE — CLICK START MATCH TO TIP OFF!",
                        run.turns_total
                    )),
                    txt(&fonts.display, 13.0),
                    TextColor(ACCENT_GOLD),
                ));
            } else {
                let sel_idx = match_res
                    .selected_schedule_idx
                    .min(run.current_turn_offers.len().saturating_sub(1));
                for (idx, offer) in run.current_turn_offers.iter().enumerate() {
                    let selected = idx == sel_idx;
                    let cost = offer.id.credit_cost();
                    let affordable = club.club_funds >= cost
                        && run.outcome == RunOutcome::InProgress;
                    let mode_col = match offer.id.category() {
                        os_core::ClubEventCategory::StatTraining => ACCENT_CLUB,
                        os_core::ClubEventCategory::Relationship => ACCENT_EMERALD,
                        os_core::ClubEventCategory::Credits => ACCENT_GOLD,
                        os_core::ClubEventCategory::StrikerCards => ACCENT_CLUB,
                        os_core::ClubEventCategory::CoachPlaybook => ACCENT_VIOLET,
                        os_core::ClubEventCategory::StoryChain => ACCENT_VIOLET,
                    };
                    let mode_lbl = offer.id.target_mode().label();
                    let fill = if selected {
                        Color::srgb(0.14, 0.20, 0.34)
                    } else if affordable {
                        AHTEN_CARD
                    } else {
                        AHTEN_SURFACE
                    };
                    let border = if selected { ACCENT_GOLD } else { AHTEN_BORDER };

                    row.spawn((
                        Button,
                        MaterialNode(ui_mats.add(sub_panel_material(fill, mode_col, border, 4.0))),
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            height: Val::Percent(100.0),
                            padding: UiRect::new(
                                Val::Px(12.0),
                                Val::Px(10.0),
                                Val::Px(7.0),
                                Val::Px(7.0),
                            ),
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::SpaceBetween,
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: fill,
                            hover_fill: AHTEN_CARD_HOVER,
                            base_border: border,
                            hover_border: ACCENT_GOLD,
                        },
                        SelectScheduleCardBtn(idx),
                    ))
                    .with_children(|card| {
                        card.spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|top| {
                            top.spawn((
                                Text::new(mode_lbl),
                                txt(&fonts.display, 10.0),
                                TextColor(mode_col),
                            ));
                            top.spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(6.0), Val::Px(1.5)),
                                    ..default()
                                },
                                BackgroundColor(AHTEN_SHELL),
                            ))
                            .with_child((
                                Text::new(if cost > 0 {
                                    format!("-{} CR", cost)
                                } else {
                                    offer.id.category().label().to_string()
                                }),
                                txt(&fonts.display, 10.0),
                                TextColor(if affordable {
                                    ACCENT_EMERALD
                                } else {
                                    ACCENT_RIVAL
                                }),
                            ));
                        });

                        card.spawn((
                            Text::new(offer.id.name().to_uppercase()),
                            txt(&fonts.display, 13.0),
                            TextColor(if affordable {
                                AHTEN_INK
                            } else {
                                AHTEN_INK_SOFT
                            }),
                        ));

                        card.spawn((
                            Text::new(offer.summary(club, run)),
                            txt(&fonts.regular, 10.0),
                            TextLayout::new_with_linebreak(LineBreak::WordBoundary),
                            TextColor(AHTEN_INK_SOFT),
                        ));
                    });
                }
            }
        });

    // Target selector bar + PICK EVENT CTA
    if run.turns_remaining > 0 && !run.current_turn_offers.is_empty() {
        let sel_idx = match_res
            .selected_schedule_idx
            .min(run.current_turn_offers.len() - 1);
        let sel_offer = &run.current_turn_offers[sel_idx];
        let can_play = club.club_funds >= sel_offer.id.credit_cost()
            && run.outcome == RunOutcome::InProgress;
        let mode = sel_offer.id.target_mode();

        sheet
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(32.0),
                    flex_shrink: 0.0,
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(AHTEN_SURFACE),
            ))
            .with_children(|bar| {
                bar.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|tgts| {
                    if matches!(mode, os_core::ClubEventTargetMode::Team | os_core::ClubEventTargetMode::Coach | os_core::ClubEventTargetMode::RoleFixed(_))
                        && !sel_offer.id.uses_target_a_upgrade_focus()
                    {
                        tgts.spawn((
                            Text::new(format!(
                                "SELECTED: {} ({})",
                                sel_offer.id.name().to_uppercase(),
                                mode.label()
                            )),
                            txt(&fonts.bold, 10.5),
                            TextColor(ACCENT_EMERALD),
                        ));
                    } else {
                        let lbl_a = if mode == os_core::ClubEventTargetMode::Duo {
                            "PAIR A:"
                        } else if sel_offer.id.uses_target_a_upgrade_focus() {
                            "UPGRADE FOCUS:"
                        } else {
                            "TARGET:"
                        };
                        tgts.spawn((
                            Text::new(lbl_a),
                            txt(&fonts.bold, 10.0),
                            TextColor(AHTEN_INK_SOFT),
                        ));
                        for role in RoleSlot::ALL {
                            let active = role == match_res.schedule_target_a;
                            let name = os_core::striker_template(club.striker(role).id)
                                .name
                                .to_uppercase();
                            let bg = if active { ACCENT_CLUB } else { AHTEN_CARD };
                            tgts.spawn((
                                Button,
                                Node {
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                                    ..default()
                                },
                                BackgroundColor(bg),
                                UiHoverColors {
                                    base_bg: bg,
                                    hover_bg: if active {
                                        ACCENT_CLUB
                                    } else {
                                        AHTEN_CARD_HOVER
                                    },
                                    base_border: Color::NONE,
                                    hover_border: Color::NONE,
                                },
                                SelectScheduleTargetBtn {
                                    slot_index: 0,
                                    role,
                                },
                            ))
                            .with_child((
                                Text::new(name),
                                txt(&fonts.bold, 10.0),
                                TextColor(if active { PAPER_BG } else { AHTEN_INK }),
                            ));
                        }

                        if mode == os_core::ClubEventTargetMode::Duo {
                            tgts.spawn((
                                Text::new("B:"),
                                txt(&fonts.bold, 10.0),
                                TextColor(AHTEN_INK_SOFT),
                            ));
                            for role in RoleSlot::ALL {
                                let active = role == match_res.schedule_target_b;
                                let name = os_core::striker_template(club.striker(role).id)
                                    .name
                                    .to_uppercase();
                                let bg = if active { ACCENT_GOLD } else { AHTEN_CARD };
                                tgts.spawn((
                                    Button,
                                    Node {
                                        padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                                        ..default()
                                    },
                                    BackgroundColor(bg),
                                    UiHoverColors {
                                        base_bg: bg,
                                        hover_bg: if active {
                                            ACCENT_GOLD
                                        } else {
                                            AHTEN_CARD_HOVER
                                        },
                                        base_border: Color::NONE,
                                        hover_border: Color::NONE,
                                    },
                                    SelectScheduleTargetBtn {
                                        slot_index: 1,
                                        role,
                                    },
                                ))
                                .with_child((
                                    Text::new(name),
                                    txt(&fonts.bold, 10.0),
                                    TextColor(if active { DARK_TEXT } else { AHTEN_INK }),
                                ));
                            }
                        }
                    }
                });

                let play_bg = if can_play {
                    ACCENT_EMERALD
                } else {
                    AHTEN_CARD
                };
                bar.spawn((
                    Button,
                    MaterialNode(ui_mats.add(strike_btn_material(
                        play_bg,
                        ACCENT_GOLD,
                        AHTEN_BORDER,
                    ))),
                    Node {
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(4.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    UiHoverMat {
                        base_fill: play_bg,
                        hover_fill: if can_play { ACCENT_GOLD } else { AHTEN_CARD },
                        base_border: AHTEN_BORDER,
                        hover_border: PAPER_BG,
                    },
                    PlayScheduleCardBtn(sel_idx),
                ))
                .with_child((
                    Text::new(format!("CHOOSE ({} LEFT)", run.turns_remaining)),
                    txt(&fonts.display, 11.5),
                    TextColor(if can_play { DARK_TEXT } else { AHTEN_INK_SOFT }),
                ));
            });
    }

    // Row B: 3 Athlete Summary & Role Cards
    sheet
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Px(212.0),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(12.0),
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|cols| {
            for role in RoleSlot::ALL {
                let ps = &club.strikers[role.index()];
                let s_accent = striker_accent_color(ps.id);
                let sname = os_core::striker_template(ps.id).name.to_uppercase();
                let xp_ratio =
                    (ps.career_xp as f32 / ps.xp_for_next_level().max(1) as f32).clamp(0.05, 1.0);

                cols.spawn((
                    MaterialNode(ui_mats.add(sub_panel_material(
                        AHTEN_CARD,
                        s_accent,
                        AHTEN_BORDER,
                        4.5,
                    ))),
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        height: Val::Percent(100.0),
                        padding: UiRect::new(
                            Val::Px(12.0),
                            Val::Px(12.0),
                            Val::Px(8.0),
                            Val::Px(8.0),
                        ),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::SpaceBetween,
                        overflow: Overflow::clip(),
                        ..default()
                    },
                ))
                .with_children(|card| {
                    // Bust + Name + Level + XP
                    card.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn(Node {
                            width: Val::Px(54.0),
                            height: Val::Px(48.0),
                            ..default()
                        })
                        .with_children(|pf| {
                            pf.spawn((
                                ImageNode::new(pixel_assets.striker_bust_hd(ps.id)),
                                Node {
                                    width: Val::Px(54.0),
                                    height: Val::Px(54.0),
                                    margin: UiRect::top(Val::Px(-6.0)),
                                    ..default()
                                },
                            ));
                            pf.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    right: Val::Px(-2.0),
                                    bottom: Val::Px(-2.0),
                                    padding: UiRect::axes(Val::Px(4.0), Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(ACCENT_GOLD),
                            ))
                            .with_child((
                                Text::new(format!("LV {}", ps.level)),
                                txt(&fonts.bold, 8.5),
                                TextColor(DARK_TEXT),
                            ));
                        });

                        hdr.spawn(Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(3.0),
                            ..default()
                        })
                        .with_children(|meta| {
                            if is_wk1_pre {
                                spawn_character_cycle_row(
                                    meta,
                                    fonts,
                                    TeamSide::Player,
                                    role,
                                    &sname,
                                    16.0,
                                    s_accent,
                                );
                            } else {
                                meta.spawn((
                                    Text::new(sname),
                                    txt(&fonts.display, 16.0),
                                    TextColor(AHTEN_INK),
                                ));
                            }
                            meta.spawn((
                                MaterialNode(ui_mats.add(stat_gauge_material(
                                    ACCENT_GOLD,
                                    1.0,
                                    xp_ratio,
                                ))),
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(5.0),
                                    ..default()
                                },
                            ));
                            meta.spawn((
                                Text::new(format!(
                                    "{}/{} XP · {} CARDS ({}+)",
                                    ps.career_xp,
                                    ps.xp_for_next_level(),
                                    ps.deck.len(),
                                    ps.upgraded_copies
                                        .iter()
                                        .map(|(_, c)| *c)
                                        .sum::<usize>()
                                )),
                                txt(&fonts.bold, 9.0),
                                TextColor(AHTEN_INK_SOFT),
                            ));
                        });
                    });

                    // Role Swap Strip
                    spawn_role_swap_strip(
                        card,
                        fonts,
                        TeamSide::Player,
                        role,
                        ACCENT_CLUB,
                        true,
                        false,
                    );

                    // Week 1 Pre-Match Starter Card Toggle (8 Basic + 2 Starter)
                    if is_wk1_pre {
                        let starter = match_res.week1_starter_card(role);
                        let st_name = card_def(starter, CardOwner::Striker(role)).name;
                        card.spawn((
                            Button,
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(AHTEN_SURFACE),
                            UiHoverColors {
                                base_bg: AHTEN_SURFACE,
                                hover_bg: AHTEN_CARD_HOVER,
                                base_border: Color::NONE,
                                hover_border: Color::NONE,
                            },
                            CycleWeek1StarterBtn { slot: role },
                        ))
                        .with_children(|sb| {
                            sb.spawn((
                                Text::new(format!("2X STARTER: {}", st_name.to_uppercase())),
                                txt(&fonts.bold, 9.5),
                                TextColor(ACCENT_GOLD),
                            ));
                            sb.spawn((
                                Text::new("CYCLE >"),
                                txt(&fonts.bold, 9.0),
                                TextColor(ACCENT_CLUB),
                            ));
                        });
                    }

                    // Compact 5-Stat Grid (3 + 2 pills)
                    let stats_list = [
                        ("PWR", ps.stats.power),
                        ("SPD", ps.stats.speed),
                        ("RES", ps.stats.resilience),
                        ("END", ps.stats.endurance),
                        ("WIT", ps.stats.wit),
                    ];
                    card.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(5.0),
                        row_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|grid| {
                        for (lbl, val) in stats_list {
                            let gr = stat_grade(val);
                            grid.spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(6.0), Val::Px(2.5)),
                                    flex_direction: FlexDirection::Row,
                                    column_gap: Val::Px(4.0),
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(AHTEN_SURFACE),
                            ))
                            .with_children(|pill| {
                                pill.spawn((
                                    Text::new(format!("{} {:.0}", lbl, val)),
                                    txt(&fonts.bold, 9.5),
                                    TextColor(AHTEN_INK),
                                ));
                                pill.spawn((
                                    Text::new(gr),
                                    txt(&fonts.display, 9.5),
                                    TextColor(grade_color(gr)),
                                ));
                            });
                        }
                    });

                    // Awakenings row if any
                    if !ps.awakenings.is_empty() {
                        card.spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(4.0),
                            overflow: Overflow::clip(),
                            ..default()
                        })
                        .with_children(|aw_row| {
                            for &aw in &ps.awakenings {
                                aw_row
                                    .spawn((
                                        Node {
                                            padding: UiRect::axes(Val::Px(5.0), Val::Px(1.5)),
                                            ..default()
                                        },
                                        BackgroundColor(ACCENT_GOLD),
                                    ))
                                    .with_child((
                                        Text::new(awakening_def(aw).name.to_uppercase()),
                                        txt(&fonts.bold, 8.5),
                                        TextColor(DARK_TEXT),
                                    ));
                            }
                        });
                    }
                });
            }
        });

    // Row C: Squad Chemistry / 3 Pairwise Bonds Bar
    sheet
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Px(62.0),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(10.0),
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|bonds_row| {
            for bond in &club.bonds {
                let name_a = os_core::striker_template(bond.a).name.to_uppercase();
                let name_b = os_core::striker_template(bond.b).name.to_uppercase();
                let duo_name = card_def(bond.duo_card, CardOwner::Manager)
                    .name
                    .to_uppercase();
                let ratio = (bond.xp as f32 / PAIR_BOND_LV3_XP as f32).clamp(0.03, 1.0);
                let accent = if bond.level >= 3 {
                    ACCENT_GOLD
                } else if bond.level >= 1 {
                    ACCENT_EMERALD
                } else {
                    ACCENT_CLUB
                };
                let perk_txt = match bond.level {
                    0 => format!("SYNC PASS AT {} XP ({}/{})", PAIR_BOND_LV1_XP, bond.xp, PAIR_BOND_LV3_XP),
                    1 => format!("LV1 SYNC PASS · LINK AT {} XP", PAIR_BOND_LV2_XP),
                    2 => format!("LV2 LINK FOLLOW-UP · DUO AT {} XP", PAIR_BOND_LV3_XP),
                    _ => format!("UNLOCKED: {}", duo_name),
                };

                bonds_row
                    .spawn((
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            height: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                            border: UiRect::left(Val::Px(3.0)),
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::SpaceBetween,
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(AHTEN_SURFACE),
                        BorderColor(accent),
                    ))
                    .with_children(|bcard| {
                        bcard
                            .spawn(Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|top| {
                                top.spawn((
                                    Text::new(format!("BOND: {} + {}", name_a, name_b)),
                                    txt(&fonts.display, 10.5),
                                    TextColor(AHTEN_INK),
                                ));
                                top.spawn((
                                    Text::new(format!("LV {}/3", bond.level)),
                                    txt(&fonts.display, 10.5),
                                    TextColor(accent),
                                ));
                            });

                        bcard.spawn((
                            MaterialNode(ui_mats.add(stat_gauge_material(accent, 1.0, ratio))),
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(5.5),
                                ..default()
                            },
                        ));

                        bcard.spawn((
                            Text::new(perk_txt),
                            txt(&fonts.bold, 9.0),
                            TextColor(if bond.level >= 3 {
                                ACCENT_GOLD
                            } else {
                                AHTEN_INK_SOFT
                            }),
                        ));
                    });
            }
        });
}

fn render_exhibition_training_tab(
    sheet: &mut ChildBuilder,
    match_res: &MatchResource,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    let club = &match_res.club;
    let ms = &match_res.match_state;

    if let Some(banner_msg) = &match_res.last_training_banner {
        sheet
            .spawn((
                MaterialNode(ui_mats.add(sub_panel_material(
                    Color::srgb(0.07, 0.19, 0.16),
                    ACCENT_EMERALD,
                    AHTEN_BORDER,
                    4.0,
                ))),
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::new(Val::Px(14.0), Val::Px(14.0), Val::Px(5.0), Val::Px(6.0)),
                    ..default()
                },
            ))
            .with_child((
                Text::new(banner_msg.clone()),
                txt(&fonts.bold, 11.0),
                TextColor(ACCENT_EMERALD),
            ));
    }

    let can_train = club.training_points > 0;
    sheet
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(AHTEN_SURFACE),
        ))
        .with_children(|bar| {
            bar.spawn((
                Text::new(format!("{} TP AVAILABLE (EXHIBITION)", club.training_points)),
                txt(&fonts.bold, 12.0),
                TextColor(if can_train {
                    ACCENT_EMERALD
                } else {
                    AHTEN_INK_SOFT
                }),
            ));

            let b_fill = if can_train {
                ACCENT_EMERALD
            } else {
                AHTEN_CARD
            };
            let b_border = if can_train {
                ACCENT_EMERALD
            } else {
                AHTEN_BORDER
            };
            bar.spawn((
                Button,
                MaterialNode(ui_mats.add(strike_btn_material(b_fill, ACCENT_GOLD, b_border))),
                Node {
                    padding: UiRect::new(Val::Px(14.0), Val::Px(18.0), Val::Px(4.0), Val::Px(6.0)),
                    ..default()
                },
                UiHoverMat {
                    base_fill: b_fill,
                    hover_fill: if can_train { ACCENT_GOLD } else { AHTEN_CARD },
                    base_border: b_border,
                    hover_border: PAPER_BG,
                },
                TrainBondingBtn,
            ))
            .with_child((
                Text::new("SQUAD BONDING +3"),
                txt(&fonts.bold, 11.0),
                TextColor(if can_train { DARK_TEXT } else { AHTEN_INK_SOFT }),
            ));
        });

    sheet
        .spawn(Node {
            width: Val::Percent(100.0),
            padding: UiRect::top(Val::Px(6.0)),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(14.0),
            ..default()
        })
        .with_children(|cols| {
            for role in RoleSlot::ALL {
                let ps = &club.strikers[role.index()];
                let st = ms.arena.striker(TeamSide::Player, role);
                let derived = st.derived();
                let s_accent = striker_accent_color(ps.id);
                let sname = os_core::striker_template(ps.id).name.to_uppercase();
                let xp_ratio =
                    (ps.career_xp as f32 / ps.xp_for_next_level().max(1) as f32).clamp(0.05, 1.0);

                cols.spawn((
                    MaterialNode(ui_mats.add(sub_panel_material(
                        AHTEN_CARD,
                        s_accent,
                        AHTEN_BORDER,
                        5.0,
                    ))),
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        padding: UiRect::new(
                            Val::Px(14.0),
                            Val::Px(12.0),
                            Val::Px(9.0),
                            Val::Px(10.0),
                        ),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        ..default()
                    },
                ))
                .with_children(|card| {
                    card.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn(Node {
                            width: Val::Px(68.0),
                            height: Val::Px(58.0),
                            ..default()
                        })
                        .with_children(|pf| {
                            pf.spawn((
                                ImageNode::new(pixel_assets.striker_bust_hd(ps.id)),
                                Node {
                                    width: Val::Px(70.0),
                                    height: Val::Px(70.0),
                                    margin: UiRect::top(Val::Px(-12.0)),
                                    ..default()
                                },
                            ));
                            pf.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    right: Val::Px(-2.0),
                                    bottom: Val::Px(-2.0),
                                    padding: UiRect::axes(Val::Px(5.0), Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(ACCENT_GOLD),
                            ))
                            .with_child((
                                Text::new(format!("LV {}", ps.level)),
                                txt(&fonts.bold, 9.0),
                                TextColor(DARK_TEXT),
                            ));
                        });

                        hdr.spawn(Node {
                            flex_grow: 1.0,
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(3.0),
                            ..default()
                        })
                        .with_children(|meta| {
                            spawn_character_cycle_row(
                                meta,
                                fonts,
                                TeamSide::Player,
                                role,
                                &sname,
                                17.5,
                                s_accent,
                            );
                            meta.spawn((
                                MaterialNode(ui_mats.add(stat_gauge_material(
                                    ACCENT_GOLD,
                                    1.0,
                                    xp_ratio,
                                ))),
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(5.5),
                                    ..default()
                                },
                            ));
                            meta.spawn((
                                Text::new(format!(
                                    "{}/{} XP",
                                    ps.career_xp,
                                    ps.xp_for_next_level()
                                )),
                                txt(&fonts.bold, 9.5),
                                TextColor(AHTEN_INK_SOFT),
                            ));
                        });
                    });

                    spawn_role_swap_strip(
                        card,
                        fonts,
                        TeamSide::Player,
                        role,
                        ACCENT_CLUB,
                        true,
                        false,
                    );

                    let stat_rows = [
                        (
                            "PWR",
                            ps.stats.power,
                            pixel_assets.stat_pwr_icon.clone(),
                            TrainingActivity::PowerTraining,
                        ),
                        (
                            "SPD",
                            ps.stats.speed,
                            pixel_assets.stat_spd_icon.clone(),
                            TrainingActivity::SpeedWork,
                        ),
                        (
                            "RES",
                            ps.stats.resilience,
                            pixel_assets.stat_res_icon.clone(),
                            TrainingActivity::ResilienceConditioning,
                        ),
                        (
                            "END",
                            ps.stats.endurance,
                            pixel_assets.stat_end_icon.clone(),
                            TrainingActivity::EnduranceDrills,
                        ),
                        (
                            "WIT",
                            ps.stats.wit,
                            pixel_assets.stat_wit_icon.clone(),
                            TrainingActivity::WitFilmStudy,
                        ),
                    ];

                    card.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|stats_col| {
                        for (label, val, icon_handle, act) in stat_rows {
                            let grade = stat_grade(val);
                            let g_col = grade_color(grade);
                            let ratio = (val / 115.0).clamp(0.08, 1.0);
                            let plus_bg = if can_train {
                                ACCENT_CLUB
                            } else {
                                AHTEN_SHELL
                            };

                            stats_col
                                .spawn(Node {
                                    width: Val::Percent(100.0),
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(7.0),
                                    ..default()
                                })
                                .with_children(|row| {
                                    row.spawn((
                                        ImageNode::new(icon_handle),
                                        Node {
                                            width: Val::Px(18.0),
                                            height: Val::Px(18.0),
                                            ..default()
                                        },
                                    ));
                                    row.spawn((
                                        Text::new(format!("{} {:.0}", label, val)),
                                        txt(&fonts.bold, 11.5),
                                        TextColor(AHTEN_INK),
                                        Node {
                                            width: Val::Px(52.0),
                                            ..default()
                                        },
                                    ));
                                    row.spawn((
                                        Text::new(grade),
                                        txt(&fonts.display, 12.0),
                                        TextColor(g_col),
                                        Node {
                                            width: Val::Px(20.0),
                                            ..default()
                                        },
                                    ));
                                    row.spawn((
                                        MaterialNode(ui_mats.add(stat_gauge_material(
                                            ACCENT_CLUB,
                                            1.0,
                                            ratio,
                                        ))),
                                        Node {
                                            flex_grow: 1.0,
                                            height: Val::Px(7.5),
                                            ..default()
                                        },
                                    ));
                                    row.spawn((
                                        Button,
                                        Node {
                                            width: Val::Px(24.0),
                                            height: Val::Px(19.0),
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        },
                                        BackgroundColor(plus_bg),
                                        UiHoverColors {
                                            base_bg: plus_bg,
                                            hover_bg: if can_train {
                                                ACCENT_GOLD
                                            } else {
                                                AHTEN_SHELL
                                            },
                                            base_border: Color::NONE,
                                            hover_border: Color::NONE,
                                        },
                                        TrainStrikerBtn {
                                            slot: role,
                                            activity: act,
                                        },
                                    ))
                                    .with_child((
                                        Text::new("+"),
                                        txt(&fonts.display, 12.5),
                                        TextColor(if can_train {
                                            DARK_TEXT
                                        } else {
                                            AHTEN_INK_SOFT
                                        }),
                                    ));
                                });
                        }
                    });

                    let hovered_act = match_res
                        .hovered_drill
                        .filter(|(s_slot, _)| *s_slot == role)
                        .map(|(_, act)| act);
                    let (readout_str, readout_col, strip_accent) = if let Some(act) = hovered_act
                    {
                        let (msg, accent) = drill_hover_preview_text(ps, act);
                        (msg, accent, accent)
                    } else {
                        (
                            format!(
                                "{:.0} SHOT · {:.0} SPD · {:.0} STAG · {:.2}S",
                                derived.core_hit_speed,
                                derived.move_speed,
                                derived.max_stagger,
                                derived.lead_prediction_secs,
                            ),
                            AHTEN_INK_SOFT,
                            s_accent,
                        )
                    };
                    card.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                            border: UiRect::left(Val::Px(3.0)),
                            ..default()
                        },
                        BackgroundColor(AHTEN_SURFACE),
                        BorderColor(strip_accent),
                    ))
                    .with_child((
                        Text::new(readout_str),
                        txt(&fonts.bold, 9.5),
                        TextColor(readout_col),
                    ));
                });
            }
        });
}

fn render_deck_builder_tab(
    sheet: &mut ChildBuilder,
    match_res: &MatchResource,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    _ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    let club = &match_res.club;
    let ms = &match_res.match_state;
    let in_season = match_res.season_run.is_some();
    let sel_slot = match_res.deck_builder_slot;
    let ps = &club.strikers[sel_slot.index()];
    let arena_st = ms.arena.striker(TeamSide::Player, sel_slot);
    let available = ps.all_available_deck_cards();

    sheet
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        })
        .with_children(|sbar| {
            sbar.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|srow| {
                for role in RoleSlot::ALL {
                    let s = &club.strikers[role.index()];
                    let active = role == sel_slot;
                    let s_accent = striker_accent_color(s.id);
                    let base_bg = if active { AHTEN_CARD } else { AHTEN_SURFACE };
                    let base_bd = if active { ACCENT_CLUB } else { s_accent };
                    srow.spawn((
                        Button,
                        Node {
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(7.0),
                            border: UiRect::bottom(Val::Px(2.5)),
                            ..default()
                        },
                        BackgroundColor(base_bg),
                        BorderColor(base_bd),
                        UiHoverColors {
                            base_bg,
                            hover_bg: AHTEN_CARD_HOVER,
                            base_border: base_bd,
                            hover_border: ACCENT_CLUB,
                        },
                        DeckSelectSlotBtn(role),
                    ))
                    .with_children(|sb| {
                        sb.spawn((
                            ImageNode::new(pixel_assets.striker_bust_hd(s.id)),
                            Node {
                                width: Val::Px(32.0),
                                height: Val::Px(32.0),
                                ..default()
                            },
                        ));
                        let sname = os_core::striker_template(s.id).name;
                        sb.spawn((
                            Text::new(format!("{} ({})", sname.to_uppercase(), s.deck.len())),
                            txt(&fonts.display, 12.5),
                            TextColor(if active { ACCENT_CLUB } else { AHTEN_INK }),
                        ));
                    });
                }
            });

            sbar.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                    ..default()
                },
                BackgroundColor(AHTEN_SURFACE),
            ))
            .with_child((
                Text::new(if in_season {
                    format!(
                        "{} CARDS · {} UPGRADED (+) · UPGRADE/CUT IN CLUB SHOP",
                        ps.deck.len(),
                        ps.upgraded_copies.iter().map(|(_, c)| *c).sum::<usize>()
                    )
                } else {
                    format!("{}/14 · MIN 5 · MAX 4/MOVE", ps.deck.len())
                }),
                txt(&fonts.bold, 10.0),
                TextColor(AHTEN_INK_SOFT),
            ));
        });

    sheet
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Px(440.0),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(10.0),
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|cols| {
            // Left: Equipped Striker Deck (with + upgrade badges)
            cols.spawn((
                Node {
                    flex_grow: 1.15,
                    flex_basis: Val::Px(0.0),
                    padding: UiRect::all(Val::Px(10.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(5.0),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                BackgroundColor(AHTEN_SURFACE),
            ))
            .with_children(|left| {
                left.spawn((
                    Text::new("EQUIPPED STRIKER DECK"),
                    txt(&fonts.display, 12.0),
                    TextColor(ACCENT_CLUB),
                ));

                let mut seen_counts: Vec<(CardId, usize)> = Vec::new();
                for (idx, &cid) in ps.deck.iter().enumerate() {
                    let copy_idx = if let Some(entry) =
                        seen_counts.iter_mut().find(|(c, _)| *c == cid)
                    {
                        let i = entry.1;
                        entry.1 += 1;
                        i
                    } else {
                        seen_counts.push((cid, 1));
                        0
                    };
                    let is_upgraded = ps.is_copy_upgraded(cid, copy_idx);
                    let def = card_def(cid, CardOwner::Striker(sel_slot));
                    let eff_cost = if is_upgraded {
                        (def.stamina_cost - 2.0).max(6.0)
                    } else {
                        def.stamina_cost
                    };
                    let cat_col = if is_upgraded {
                        ACCENT_GOLD
                    } else {
                        category_accent(def.category)
                    };
                    let can_rem = !in_season && ps.deck.len() > 5;

                    left.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(6.0),
                            border: UiRect::left(Val::Px(3.5)),
                            ..default()
                        },
                        BackgroundColor(if is_upgraded {
                            Color::srgb(0.14, 0.13, 0.08)
                        } else {
                            AHTEN_CARD
                        }),
                        BorderColor(cat_col),
                    ))
                    .with_children(|row| {
                        row.spawn((
                            ImageNode::new(pixel_assets.card_category_icon(def.category, false)),
                            Node {
                                width: Val::Px(22.0),
                                height: Val::Px(22.0),
                                ..default()
                            },
                        ));

                        row.spawn(Node {
                            flex_grow: 1.0,
                            flex_shrink: 1.0,
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(1.5),
                            ..default()
                        })
                        .with_children(|info| {
                            info.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(5.0),
                                ..default()
                            })
                            .with_children(|title| {
                                title.spawn((
                                    Text::new(format!(
                                        "{}{}",
                                        def.name.to_uppercase(),
                                        if is_upgraded { " +" } else { "" }
                                    )),
                                    txt(&fonts.bold, 11.0),
                                    TextColor(if is_upgraded { ACCENT_GOLD } else { AHTEN_INK }),
                                ));
                                if is_upgraded {
                                    title
                                        .spawn((
                                            Node {
                                                padding: UiRect::axes(Val::Px(4.0), Val::Px(0.5)),
                                                ..default()
                                            },
                                            BackgroundColor(ACCENT_GOLD),
                                        ))
                                        .with_child((
                                            Text::new("+UPG"),
                                            txt(&fonts.display, 8.0),
                                            TextColor(DARK_TEXT),
                                        ));
                                }
                            });
                            info.spawn((
                                Text::new(clean_card_summary(&def, Some(arena_st))),
                                txt(&fonts.regular, 9.5),
                                TextColor(AHTEN_INK_SOFT),
                            ));
                        });

                        row.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(3.0),
                            ..default()
                        })
                        .with_children(|cost| {
                            cost.spawn((
                                ImageNode::new(pixel_assets.stamina_bolt_icon.clone()),
                                Node {
                                    width: Val::Px(12.0),
                                    height: Val::Px(12.0),
                                    ..default()
                                },
                            ));
                            cost.spawn((
                                Text::new(format!("{:.0}", eff_cost)),
                                txt(&fonts.bold, 10.5),
                                TextColor(if is_upgraded {
                                    ACCENT_GOLD
                                } else {
                                    ACCENT_EMERALD
                                }),
                            ));
                        });

                        if !in_season {
                            let rem_bg = if can_rem {
                                ACCENT_RIVAL
                            } else {
                                AHTEN_SURFACE
                            };
                            row.spawn((
                                Button,
                                Node {
                                    width: Val::Px(24.0),
                                    height: Val::Px(22.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(rem_bg),
                                UiHoverColors {
                                    base_bg: rem_bg,
                                    hover_bg: if can_rem {
                                        ACCENT_GOLD
                                    } else {
                                        AHTEN_SURFACE
                                    },
                                    base_border: Color::NONE,
                                    hover_border: Color::NONE,
                                },
                                DeckRemoveCardBtn {
                                    slot: sel_slot,
                                    card_idx: idx,
                                },
                            ))
                            .with_child((
                                Text::new("-"),
                                txt(&fonts.display, 12.5),
                                TextColor(if can_rem { PAPER_BG } else { AHTEN_INK_SOFT }),
                            ));
                        }
                    });
                }
            });

            // Center (Exhibition only): Unlocked Move Pool
            if !in_season {
                cols.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        padding: UiRect::all(Val::Px(10.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(5.0),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                    BackgroundColor(AHTEN_SURFACE),
                ))
                .with_children(|mid| {
                    mid.spawn((
                        Text::new("MOVE POOL"),
                        txt(&fonts.display, 12.0),
                        TextColor(ACCENT_GOLD),
                    ));
                    for &cid in &available {
                        let def = card_def(cid, CardOwner::Striker(sel_slot));
                        let cat_col = category_accent(def.category);
                        let copies = ps.deck.iter().filter(|&&c| c == cid).count();
                        let can_add = ps.deck.len() < 14 && copies < 4;
                        mid.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(6.0),
                                border: UiRect::left(Val::Px(3.5)),
                                ..default()
                            },
                            BackgroundColor(AHTEN_CARD),
                            BorderColor(cat_col),
                        ))
                        .with_children(|row| {
                            row.spawn(Node {
                                flex_grow: 1.0,
                                flex_shrink: 1.0,
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(1.5),
                                ..default()
                            })
                            .with_children(|info| {
                                info.spawn((
                                    Text::new(format!("{} ({}/4)", def.name.to_uppercase(), copies)),
                                    txt(&fonts.bold, 10.5),
                                    TextColor(AHTEN_INK),
                                ));
                                info.spawn((
                                    Text::new(clean_card_summary(&def, Some(arena_st))),
                                    txt(&fonts.regular, 9.0),
                                    TextColor(AHTEN_INK_SOFT),
                                ));
                            });

                            let add_bg = if can_add {
                                ACCENT_CLUB
                            } else {
                                AHTEN_SURFACE
                            };
                            row.spawn((
                                Button,
                                Node {
                                    width: Val::Px(24.0),
                                    height: Val::Px(22.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(add_bg),
                                UiHoverColors {
                                    base_bg: add_bg,
                                    hover_bg: if can_add {
                                        ACCENT_GOLD
                                    } else {
                                        AHTEN_SURFACE
                                    },
                                    base_border: Color::NONE,
                                    hover_border: Color::NONE,
                                },
                                DeckAddCardBtn {
                                    slot: sel_slot,
                                    card_id: cid,
                                },
                            ))
                            .with_child((
                                Text::new("+"),
                                txt(&fonts.display, 13.0),
                                TextColor(if can_add { PAPER_BG } else { AHTEN_INK_SOFT }),
                            ));
                        });
                    }
                });
            }

            // Right Column: Coach Sideline Deck (including Duo Combo Cards) + Owned Relics
            cols.spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: Val::Px(0.0),
                    padding: UiRect::all(Val::Px(10.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                BackgroundColor(AHTEN_SURFACE),
            ))
            .with_children(|right| {
                right.spawn((
                    Text::new(format!("COACH SIDELINE DECK ({})", club.manager_deck.len())),
                    txt(&fonts.display, 12.0),
                    TextColor(ACCENT_GOLD),
                ));

                for &cid in &club.manager_deck {
                    let def = card_def(cid, CardOwner::Manager);
                    let is_duo = cid.is_duo_combo();
                    let accent = if is_duo { ACCENT_GOLD } else { ACCENT_CLUB };
                    right
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(2.0),
                                border: UiRect::left(Val::Px(3.5)),
                                ..default()
                            },
                            BackgroundColor(if is_duo {
                                Color::srgb(0.145, 0.125, 0.075)
                            } else {
                                AHTEN_CARD
                            }),
                            BorderColor(accent),
                        ))
                        .with_children(|card| {
                            card.spawn(Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|top| {
                                top.spawn((
                                    Text::new(def.name.to_uppercase()),
                                    txt(&fonts.bold, 11.0),
                                    TextColor(if is_duo { ACCENT_GOLD } else { AHTEN_INK }),
                                ));
                                top.spawn((
                                    Text::new(if is_duo { "DUO COMBO" } else { "TACTIC" }),
                                    txt(&fonts.display, 9.0),
                                    TextColor(accent),
                                ));
                            });
                            card.spawn((
                                Text::new(clean_card_summary(&def, None)),
                                txt(&fonts.regular, 9.5),
                                TextLayout::new_with_linebreak(LineBreak::WordBoundary),
                                TextColor(AHTEN_INK_SOFT),
                            ));
                        });
                }

                right.spawn((
                    Text::new(format!("OWNED COACH RELICS ({})", club.relics.len())),
                    txt(&fonts.display, 12.0),
                    TextColor(ACCENT_EMERALD),
                    Node {
                        margin: UiRect::top(Val::Px(6.0)),
                        ..default()
                    },
                ));
                if club.relics.is_empty() {
                    right.spawn((
                        Text::new("No Coach Relics yet. Visit Club Shop or reach Week 4."),
                        txt(&fonts.regular, 10.0),
                        TextColor(AHTEN_INK_SOFT),
                    ));
                } else {
                    for &relic in &club.relics {
                        right
                            .spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                                    border: UiRect::left(Val::Px(3.0)),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(1.5),
                                    ..default()
                                },
                                BackgroundColor(AHTEN_CARD),
                                BorderColor(ACCENT_EMERALD),
                            ))
                            .with_children(|rc| {
                                rc.spawn((
                                    Text::new(relic.name().to_uppercase()),
                                    txt(&fonts.bold, 10.5),
                                    TextColor(ACCENT_GOLD),
                                ));
                                rc.spawn((
                                    Text::new(relic.short_desc()),
                                    txt(&fonts.regular, 9.5),
                                    TextLayout::new_with_linebreak(LineBreak::WordBoundary),
                                    TextColor(AHTEN_INK_SOFT),
                                ));
                            });
                    }
                }
            });
        });
}

fn render_shop_tab(
    sheet: &mut ChildBuilder,
    match_res: &MatchResource,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    let Some(ref run) = match_res.season_run else {
        sheet
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(420.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(14.0),
                    ..default()
                },
                BackgroundColor(AHTEN_SURFACE),
            ))
            .with_children(|box_node| {
                box_node.spawn((
                    Text::new("CLUB SHOP IS ACTIVE DURING SEASON RUNS"),
                    txt(&fonts.display, 18.0),
                    TextColor(ACCENT_GOLD),
                ));
                box_node.spawn((
                    Text::new(
                        "Spend Club Credits on Coach Relics, new Coach Tactics, Card (+) Upgrades, and Basic Cuts.",
                    ),
                    txt(&fonts.regular, 12.0),
                    TextColor(AHTEN_INK_SOFT),
                ));
                box_node
                    .spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            CTA_BG,
                            ACCENT_GOLD,
                            AHTEN_BORDER,
                        ))),
                        Node {
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(8.0)),
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: CTA_BG,
                            hover_fill: ACCENT_GOLD,
                            base_border: AHTEN_BORDER,
                            hover_border: PAPER_BG,
                        },
                        StartNewSeasonBtn,
                    ))
                    .with_child((
                        Text::new("NEW SEASON RUN"),
                        txt(&fonts.display, 14.0),
                        TextColor(CTA_TEXT),
                    ));
            });
        return;
    };

    let club = &match_res.club;
    if let Some(ref banner) = match_res.season_banner_msg {
        sheet
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(24.0),
                    flex_shrink: 0.0,
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
                    border: UiRect::left(Val::Px(3.0)),
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.07, 0.17, 0.16)),
                BorderColor(ACCENT_EMERALD),
            ))
            .with_child((
                Text::new(banner.clone()),
                txt(&fonts.bold, 10.0),
                TextColor(ACCENT_EMERALD),
            ));
    }

    // Top Row: 2 Columns (Coach Relics | Coach Tactic Cards)
    sheet
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Px(182.0),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(12.0),
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|top| {
            // Left: 2 Coach Relic Offers
            top.spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: Val::Px(0.0),
                    height: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(10.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(AHTEN_SURFACE),
            ))
            .with_children(|col| {
                col.spawn((
                    Text::new("COACH RELICS"),
                    txt(&fonts.display, 12.0),
                    TextColor(ACCENT_GOLD),
                ));
                for (idx, &(relic, price, sold)) in run.shop.relics.iter().enumerate() {
                    let can_buy = !sold && club.club_funds >= price && !club.relics.contains(&relic);
                    col.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            border: UiRect::left(Val::Px(3.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(AHTEN_CARD),
                        BorderColor(if sold { AHTEN_BORDER } else { ACCENT_GOLD }),
                    ))
                    .with_children(|row| {
                        row.spawn(Node {
                            flex_grow: 1.0,
                            flex_shrink: 1.0,
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(2.0),
                            ..default()
                        })
                        .with_children(|info| {
                            info.spawn((
                                Text::new(relic.name().to_uppercase()),
                                txt(&fonts.bold, 11.0),
                                TextColor(if sold { AHTEN_INK_SOFT } else { AHTEN_INK }),
                            ));
                            info.spawn((
                                Text::new(relic.short_desc()),
                                txt(&fonts.regular, 9.5),
                                TextLayout::new_with_linebreak(LineBreak::WordBoundary),
                                TextColor(AHTEN_INK_SOFT),
                            ));
                        });

                        let btn_bg = if sold {
                            AHTEN_SHELL
                        } else if can_buy {
                            ACCENT_GOLD
                        } else {
                            AHTEN_SURFACE
                        };
                        row.spawn((
                            Button,
                            Node {
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                                flex_shrink: 0.0,
                                ..default()
                            },
                            BackgroundColor(btn_bg),
                            UiHoverColors {
                                base_bg: btn_bg,
                                hover_bg: if can_buy { ACCENT_EMERALD } else { btn_bg },
                                base_border: Color::NONE,
                                hover_border: Color::NONE,
                            },
                            BuyShopRelicBtn(idx),
                        ))
                        .with_child((
                            Text::new(if sold {
                                "SOLD".to_string()
                            } else {
                                format!("BUY {} CR", price)
                            }),
                            txt(&fonts.display, 10.5),
                            TextColor(if can_buy { DARK_TEXT } else { AHTEN_INK_SOFT }),
                        ));
                    });
                }
            });

            // Right: 2 Coach Tactic Card Offers
            top.spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: Val::Px(0.0),
                    height: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(10.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(AHTEN_SURFACE),
            ))
            .with_children(|col| {
                col.spawn((
                    Text::new("NEW COACH TACTIC CARDS"),
                    txt(&fonts.display, 12.0),
                    TextColor(ACCENT_CLUB),
                ));
                for (idx, &(cid, price, sold)) in run.shop.coach_cards.iter().enumerate() {
                    let def = card_def(cid, CardOwner::Manager);
                    let can_buy = !sold && club.club_funds >= price;
                    col.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            border: UiRect::left(Val::Px(3.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(AHTEN_CARD),
                        BorderColor(if sold { AHTEN_BORDER } else { ACCENT_CLUB }),
                    ))
                    .with_children(|row| {
                        row.spawn(Node {
                            flex_grow: 1.0,
                            flex_shrink: 1.0,
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(2.0),
                            ..default()
                        })
                        .with_children(|info| {
                            info.spawn((
                                Text::new(def.name.to_uppercase()),
                                txt(&fonts.bold, 11.0),
                                TextColor(if sold { AHTEN_INK_SOFT } else { AHTEN_INK }),
                            ));
                            info.spawn((
                                Text::new(clean_card_summary(&def, None)),
                                txt(&fonts.regular, 9.5),
                                TextLayout::new_with_linebreak(LineBreak::WordBoundary),
                                TextColor(AHTEN_INK_SOFT),
                            ));
                        });

                        let btn_bg = if sold {
                            AHTEN_SHELL
                        } else if can_buy {
                            ACCENT_CLUB
                        } else {
                            AHTEN_SURFACE
                        };
                        row.spawn((
                            Button,
                            Node {
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                                flex_shrink: 0.0,
                                ..default()
                            },
                            BackgroundColor(btn_bg),
                            UiHoverColors {
                                base_bg: btn_bg,
                                hover_bg: if can_buy { ACCENT_GOLD } else { btn_bg },
                                base_border: Color::NONE,
                                hover_border: Color::NONE,
                            },
                            BuyShopCoachCardBtn(idx),
                        ))
                        .with_child((
                            Text::new(if sold {
                                "SOLD".to_string()
                            } else {
                                format!("BUY {} CR", price)
                            }),
                            txt(&fonts.display, 10.5),
                            TextColor(if can_buy { PAPER_BG } else { AHTEN_INK_SOFT }),
                        ));
                    });
                }
            });
        });

    // Bottom Row: Striker Forge & Conditioning (Upgrade + 45G & Cut Basic 35G+)
    let target_slot = match_res.shop_target_slot;
    let ps = club.striker(target_slot);
    sheet
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(270.0),
                flex_shrink: 0.0,
                padding: UiRect::all(Val::Px(10.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(AHTEN_SURFACE),
        ))
        .with_children(|forge| {
            forge
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_shrink: 0.0,
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|sel| {
                        sel.spawn((
                            Text::new("STRIKER FORGE:"),
                            txt(&fonts.display, 12.0),
                            TextColor(ACCENT_EMERALD),
                        ));
                        for role in RoleSlot::ALL {
                            let s = club.striker(role);
                            let active = role == target_slot;
                            let name = os_core::striker_template(s.id).name.to_uppercase();
                            let bg = if active { ACCENT_CLUB } else { AHTEN_CARD };
                            sel.spawn((
                                Button,
                                Node {
                                    padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(5.0),
                                    ..default()
                                },
                                BackgroundColor(bg),
                                UiHoverColors {
                                    base_bg: bg,
                                    hover_bg: if active {
                                        ACCENT_CLUB
                                    } else {
                                        AHTEN_CARD_HOVER
                                    },
                                    base_border: Color::NONE,
                                    hover_border: Color::NONE,
                                },
                                ShopSelectSlotBtn(role),
                            ))
                            .with_children(|sb| {
                                sb.spawn((
                                    ImageNode::new(pixel_assets.striker_bust_hd(s.id)),
                                    Node {
                                        width: Val::Px(20.0),
                                        height: Val::Px(20.0),
                                        ..default()
                                    },
                                ));
                                sb.spawn((
                                    Text::new(format!("{} ({})", name, s.deck.len())),
                                    txt(&fonts.bold, 10.5),
                                    TextColor(if active { PAPER_BG } else { AHTEN_INK }),
                                ));
                            });
                        }
                    });

                    hdr.spawn((
                        Text::new(format!(
                            "UPGRADE (+): {} · CUT BASIC: {} CR (MIN 6 CARDS)",
                            if run.shop.upgrade_used {
                                "USED THIS WEEK".to_string()
                            } else {
                                format!("{} CR", run.shop.upgrade_price)
                            },
                            run.shop.cut_base_price
                        )),
                        txt(&fonts.bold, 10.0),
                        TextColor(ACCENT_GOLD),
                    ));
                });

            forge
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_grow: 1.0,
                    flex_basis: Val::Px(0.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(10.0),
                    overflow: Overflow::clip(),
                    ..default()
                })
                .with_children(|cols| {
                    // Left: Upgrade (+) Cards
                    cols.spawn((
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            padding: UiRect::all(Val::Px(8.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(5.0),
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                        BackgroundColor(AHTEN_SHELL),
                    ))
                    .with_children(|ul| {
                        ul.spawn((
                            Text::new(format!(
                                "UPGRADE A CARD (+) · {} CR (-2 STAM, +20% DMG/GUARD)",
                                run.shop.upgrade_price
                            )),
                            txt(&fonts.display, 10.5),
                            TextColor(ACCENT_GOLD),
                        ));
                        let mut uniq: Vec<CardId> = Vec::new();
                        for &cid in &ps.deck {
                            if !uniq.contains(&cid) {
                                uniq.push(cid);
                            }
                        }
                        for cid in uniq {
                            let total = ps.deck.iter().filter(|&&c| c == cid).count();
                            let upg = ps.upgraded_count(cid);
                            let has_unupgraded = upg < total;
                            let can_upg = !run.shop.upgrade_used
                                && has_unupgraded
                                && club.club_funds >= run.shop.upgrade_price;
                            let def = card_def(cid, CardOwner::Striker(target_slot));

                            ul.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                                    flex_direction: FlexDirection::Row,
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    border: UiRect::left(Val::Px(3.0)),
                                    ..default()
                                },
                                BackgroundColor(AHTEN_CARD),
                                BorderColor(if has_unupgraded {
                                    ACCENT_GOLD
                                } else {
                                    AHTEN_BORDER
                                }),
                            ))
                            .with_children(|row| {
                                row.spawn((
                                    Text::new(format!(
                                        "{} ({}/{} +)",
                                        def.name.to_uppercase(),
                                        upg,
                                        total
                                    )),
                                    txt(&fonts.bold, 10.5),
                                    TextColor(AHTEN_INK),
                                ));

                                let b_bg = if can_upg { ACCENT_GOLD } else { AHTEN_SURFACE };
                                row.spawn((
                                    Button,
                                    Node {
                                        padding: UiRect::axes(Val::Px(9.0), Val::Px(3.0)),
                                        ..default()
                                    },
                                    BackgroundColor(b_bg),
                                    UiHoverColors {
                                        base_bg: b_bg,
                                        hover_bg: if can_upg { ACCENT_EMERALD } else { b_bg },
                                        base_border: Color::NONE,
                                        hover_border: Color::NONE,
                                    },
                                    BuyShopUpgradeCardBtn(cid),
                                ))
                                .with_child((
                                    Text::new(if !has_unupgraded {
                                        "MAXED".to_string()
                                    } else if run.shop.upgrade_used {
                                        "USED".to_string()
                                    } else {
                                        format!("+ {} CR", run.shop.upgrade_price)
                                    }),
                                    txt(&fonts.display, 10.0),
                                    TextColor(if can_upg { DARK_TEXT } else { AHTEN_INK_SOFT }),
                                ));
                            });
                        }
                    });

                    // Right: Cut Basic Cards
                    cols.spawn((
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            padding: UiRect::all(Val::Px(8.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(5.0),
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                        BackgroundColor(AHTEN_SHELL),
                    ))
                    .with_children(|cl| {
                        cl.spawn((
                            Text::new(format!(
                                "CONDITIONING: CUT BASIC CARD · {} CR (DECK: {}/6 MIN)",
                                run.shop.cut_base_price,
                                ps.deck.len()
                            )),
                            txt(&fonts.display, 10.5),
                            TextColor(ACCENT_RIVAL),
                        ));
                        let basics = [CardId::BasicSmack, CardId::BasicDash, CardId::BasicBlock];
                        let mut any_basic = false;
                        for cid in basics {
                            let count = ps.deck.iter().filter(|&&c| c == cid).count();
                            if count == 0 {
                                continue;
                            }
                            any_basic = true;
                            let can_cut =
                                ps.deck.len() > 6 && club.club_funds >= run.shop.cut_base_price;
                            let def = card_def(cid, CardOwner::Striker(target_slot));

                            cl.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                                    flex_direction: FlexDirection::Row,
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    border: UiRect::left(Val::Px(3.0)),
                                    ..default()
                                },
                                BackgroundColor(AHTEN_CARD),
                                BorderColor(ACCENT_RIVAL),
                            ))
                            .with_children(|row| {
                                row.spawn((
                                    Text::new(format!("{} (x{})", def.name.to_uppercase(), count)),
                                    txt(&fonts.bold, 10.5),
                                    TextColor(AHTEN_INK),
                                ));

                                let b_bg = if can_cut {
                                    ACCENT_RIVAL
                                } else {
                                    AHTEN_SURFACE
                                };
                                row.spawn((
                                    Button,
                                    Node {
                                        padding: UiRect::axes(Val::Px(9.0), Val::Px(3.0)),
                                        ..default()
                                    },
                                    BackgroundColor(b_bg),
                                    UiHoverColors {
                                        base_bg: b_bg,
                                        hover_bg: if can_cut { ACCENT_GOLD } else { b_bg },
                                        base_border: Color::NONE,
                                        hover_border: Color::NONE,
                                    },
                                    BuyShopCutBasicBtn(cid),
                                ))
                                .with_child((
                                    Text::new(if ps.deck.len() <= 6 {
                                        "MIN 6".to_string()
                                    } else {
                                        format!("CUT {} CR", run.shop.cut_base_price)
                                    }),
                                    txt(&fonts.display, 10.0),
                                    TextColor(if can_cut { PAPER_BG } else { AHTEN_INK_SOFT }),
                                ));
                            });
                        }
                        if !any_basic {
                            cl.spawn((
                                Text::new("No Basic cards remaining in this Striker's deck."),
                                txt(&fonts.regular, 10.0),
                                TextColor(AHTEN_INK_SOFT),
                            ));
                        }
                    });
                });
        });
}

fn render_season_rival_tab(
    sheet: &mut ChildBuilder,
    match_res: &MatchResource,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    let Some(ref run) = match_res.season_run else {
        return;
    };
    let rival = &run.upcoming_rival;

    sheet
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Px(430.0),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(14.0),
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|cols| {
            // Left: Canonical Rival Club Scout Report
            cols.spawn((
                Node {
                    flex_grow: 1.05,
                    flex_basis: Val::Px(0.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(AHTEN_SURFACE),
            ))
            .with_children(|left| {
                left.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn((
                        Text::new(format!("RIVAL · {}", rival.club_name.to_uppercase())),
                        txt(&fonts.display, 15.0),
                        TextColor(ACCENT_RIVAL),
                    ));
                    hdr.spawn((
                        Text::new(format!("+{:.0} ALL STATS", rival.stat_bonus_all)),
                        txt(&fonts.display, 11.5),
                        TextColor(ACCENT_GOLD),
                    ));
                });

                for (i, role) in RoleSlot::ALL.into_iter().enumerate() {
                    let sid = rival.lineup[i];
                    let sname = os_core::striker_template(sid).name.to_uppercase();
                    let deck_len = rival.custom_decks[i].as_ref().map(|d| d.len()).unwrap_or(10);
                    let upg_cnt: usize = rival.upgraded_copies[i].iter().map(|(_, c)| *c).sum();

                    left.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
                            border: UiRect::left(Val::Px(3.5)),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            column_gap: Val::Px(10.0),
                            ..default()
                        },
                        BackgroundColor(AHTEN_CARD),
                        BorderColor(ACCENT_RIVAL),
                    ))
                    .with_children(|card| {
                        card.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|id_row| {
                            id_row.spawn((
                                ImageNode::new(pixel_assets.striker_bust_hd(sid)),
                                Node {
                                    width: Val::Px(46.0),
                                    height: Val::Px(46.0),
                                    ..default()
                                },
                            ));
                            id_row.spawn(Node {
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(2.0),
                                ..default()
                            })
                            .with_children(|meta| {
                                meta.spawn((
                                    Text::new(format!(
                                        "{} · {}",
                                        role.display_role_name().to_uppercase(),
                                        sname
                                    )),
                                    txt(&fonts.display, 13.5),
                                    TextColor(AHTEN_INK),
                                ));
                                meta.spawn((
                                    Text::new(format!(
                                        "{} CARDS · {} UPGRADED (+) · {} AWAKENING(S)",
                                        deck_len,
                                        upg_cnt,
                                        rival.awakenings[i].len()
                                    )),
                                    txt(&fonts.bold, 9.5),
                                    TextColor(AHTEN_INK_SOFT),
                                ));
                            });
                        });

                        if !rival.awakenings[i].is_empty() {
                            card.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: Val::Px(4.0),
                                ..default()
                            })
                            .with_children(|aws| {
                                for &aw in &rival.awakenings[i] {
                                    aws.spawn((
                                        Node {
                                            padding: UiRect::axes(Val::Px(5.0), Val::Px(1.5)),
                                            ..default()
                                        },
                                        BackgroundColor(ACCENT_GOLD),
                                    ))
                                    .with_child((
                                        Text::new(awakening_def(aw).name.to_uppercase()),
                                        txt(&fonts.bold, 8.5),
                                        TextColor(DARK_TEXT),
                                    ));
                                }
                            });
                        }
                    });
                }

                if !rival.relics.is_empty() {
                    left.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(6.0),
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|rrow| {
                        rrow.spawn((
                            Text::new("RIVAL RELICS:"),
                            txt(&fonts.bold, 10.0),
                            TextColor(ACCENT_RIVAL),
                        ));
                        for &rel in &rival.relics {
                            rrow.spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)),
                                    ..default()
                                },
                                BackgroundColor(AHTEN_CARD),
                            ))
                            .with_child((
                                Text::new(rel.name().to_uppercase()),
                                txt(&fonts.bold, 9.5),
                                TextColor(ACCENT_GOLD),
                            ));
                        }
                    });
                }
            });

            // Right: Season Standings, Playoff Bracket & Mode Controls
            cols.spawn((
                Node {
                    flex_grow: 0.95,
                    flex_basis: Val::Px(0.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(AHTEN_SURFACE),
            ))
            .with_children(|right| {
                right
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|top| {
                        top.spawn((
                            Text::new("SEASON STANDINGS & PLAYOFF BRACKET"),
                            txt(&fonts.display, 14.5),
                            TextColor(ACCENT_CLUB),
                        ));

                        let outcome_banner = match run.outcome {
                            RunOutcome::Champion => ("OMEGA STRIKERS CHAMPIONS!", ACCENT_GOLD),
                            RunOutcome::MissedPlayoffs => (
                                "SEASON COMPLETE — MISSED 5-WIN PLAYOFF CUT",
                                ACCENT_RIVAL,
                            ),
                            RunOutcome::EliminatedPlayoffs { round } => (
                                match round {
                                    0 => "ELIMINATED IN QUARTERFINALS",
                                    1 => "ELIMINATED IN SEMIFINALS",
                                    _ => "FINALS RUNNER-UP",
                                },
                                ACCENT_RIVAL,
                            ),
                            RunOutcome::InProgress => {
                                if run.playoff_round.is_some() {
                                    ("PLAYOFF KNOCKOUT STAGE ACTIVE", ACCENT_GOLD)
                                } else {
                                    ("REGULAR SEASON · 5+ WINS QUALIFIES FOR PLAYOFFS", ACCENT_EMERALD)
                                }
                            }
                        };

                        top.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                                border: UiRect::left(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(AHTEN_CARD),
                            BorderColor(outcome_banner.1),
                        ))
                        .with_child((
                            Text::new(outcome_banner.0),
                            txt(&fonts.display, 12.0),
                            TextColor(outcome_banner.1),
                        ));

                        // Week 1..8 Progress Pips
                        top.spawn((
                            Text::new("REGULAR SEASON (WEEKS 1–8)"),
                            txt(&fonts.bold, 10.0),
                            TextColor(AHTEN_INK_SOFT),
                        ));
                        top.spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(5.0),
                            ..default()
                        })
                        .with_children(|pips| {
                            for wk in 1..=8 {
                                let is_cur = run.playoff_round.is_none()
                                    && run.outcome == RunOutcome::InProgress
                                    && run.week == wk;
                                let is_done = run.playoff_round.is_some() || wk < run.week;
                                let bg = if is_cur {
                                    ACCENT_CLUB
                                } else if is_done {
                                    ACCENT_EMERALD
                                } else {
                                    AHTEN_CARD
                                };
                                pips.spawn((
                                    Node {
                                        flex_grow: 1.0,
                                        flex_basis: Val::Px(0.0),
                                        padding: UiRect::axes(Val::Px(4.0), Val::Px(5.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(bg),
                                ))
                                .with_child((
                                    Text::new(format!("W{}", wk)),
                                    txt(&fonts.display, 11.0),
                                    TextColor(if is_cur || is_done {
                                        DARK_TEXT
                                    } else {
                                        AHTEN_INK_SOFT
                                    }),
                                ));
                            }
                        });

                        // Playoff Bracket Strip
                        top.spawn((
                            Text::new("PLAYOFF BRACKET (QF -> SF -> FINAL)"),
                            txt(&fonts.bold, 10.0),
                            TextColor(AHTEN_INK_SOFT),
                        ));
                        top.spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|br| {
                            for (rnd_idx, lbl) in [
                                (0_u32, "QUARTERFINALS"),
                                (1_u32, "SEMIFINALS"),
                                (2_u32, "CHAMPIONSHIP FINAL"),
                            ] {
                                let is_cur = run.playoff_round == Some(rnd_idx)
                                    && run.outcome == RunOutcome::InProgress;
                                let is_won = run.outcome == RunOutcome::Champion
                                    || run.playoff_round.is_some_and(|p| p > rnd_idx);
                                let bg = if is_won {
                                    ACCENT_GOLD
                                } else if is_cur {
                                    ACCENT_RIVAL
                                } else {
                                    AHTEN_CARD
                                };
                                br.spawn((
                                    Node {
                                        flex_grow: 1.0,
                                        flex_basis: Val::Px(0.0),
                                        padding: UiRect::axes(Val::Px(6.0), Val::Px(6.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(bg),
                                ))
                                .with_child((
                                    Text::new(lbl),
                                    txt(&fonts.display, 10.0),
                                    TextColor(if is_won || is_cur {
                                        PAPER_BG
                                    } else {
                                        AHTEN_INK_SOFT
                                    }),
                                ));
                            }
                        });

                        top.spawn((
                            Text::new(format!(
                                "RECORD: {}-{} · GOALS SCORED: {} · TOTAL KOs: {}",
                                run.wins, run.losses, run.total_goals_scored, run.total_kos
                            )),
                            txt(&fonts.bold, 11.0),
                            TextColor(AHTEN_INK),
                        ));
                    });

                // Bottom Controls: Sim Speed + New Season Run + Exhibition Sandbox
                right
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|foot| {
                        foot.spawn((
                            Node {
                                padding: UiRect::all(Val::Px(3.0)),
                                flex_direction: FlexDirection::Row,
                                column_gap: Val::Px(4.0),
                                ..default()
                            },
                            BackgroundColor(AHTEN_SHELL),
                        ))
                        .with_children(|sp_seg| {
                            for sp in SimSpeed::ALL {
                                let active = sp == match_res.sim_speed;
                                sp_seg
                                    .spawn((
                                        Button,
                                        Node {
                                            flex_grow: 1.0,
                                            flex_basis: Val::Px(0.0),
                                            padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        },
                                        BackgroundColor(if active {
                                            ACCENT_CLUB
                                        } else {
                                            Color::NONE
                                        }),
                                        SpeedBtn(sp),
                                    ))
                                    .with_child((
                                        Text::new(sp.label().to_uppercase()),
                                        txt(&fonts.bold, 10.5),
                                        TextColor(if active {
                                            PAPER_BG
                                        } else {
                                            AHTEN_INK_SOFT
                                        }),
                                    ));
                            }
                        });

                        foot.spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|btns| {
                            btns.spawn((
                                Button,
                                MaterialNode(ui_mats.add(strike_btn_material(
                                    CTA_BG,
                                    ACCENT_GOLD,
                                    AHTEN_BORDER,
                                ))),
                                Node {
                                    flex_grow: 1.0,
                                    flex_basis: Val::Px(0.0),
                                    padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                UiHoverMat {
                                    base_fill: CTA_BG,
                                    hover_fill: ACCENT_GOLD,
                                    base_border: AHTEN_BORDER,
                                    hover_border: PAPER_BG,
                                },
                                StartNewSeasonBtn,
                            ))
                            .with_child((
                                Text::new("NEW SEASON RUN"),
                                txt(&fonts.display, 12.0),
                                TextColor(CTA_TEXT),
                            ));

                            btns.spawn((
                                Button,
                                MaterialNode(ui_mats.add(strike_btn_material(
                                    AHTEN_CARD,
                                    ACCENT_CLUB,
                                    AHTEN_BORDER,
                                ))),
                                Node {
                                    flex_grow: 1.0,
                                    flex_basis: Val::Px(0.0),
                                    padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                UiHoverMat {
                                    base_fill: AHTEN_CARD,
                                    hover_fill: ACCENT_CLUB,
                                    base_border: AHTEN_BORDER,
                                    hover_border: PAPER_BG,
                                },
                                ToggleExhibitionModeBtn,
                            ))
                            .with_child((
                                Text::new("EXHIBITION SANDBOX"),
                                txt(&fonts.display, 12.0),
                                TextColor(AHTEN_INK),
                            ));
                        });
                    });
            });
        });
}

fn render_exhibition_matchup_tab(
    sheet: &mut ChildBuilder,
    match_res: &MatchResource,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    let club = &match_res.club;
    let ms = &match_res.match_state;

    sheet
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(14.0),
            ..default()
        })
        .with_children(|cols| {
            for (team, heading, accent) in [
                (
                    TeamSide::Player,
                    format!("HOME · {}", club.club_name.to_uppercase()),
                    ACCENT_CLUB,
                ),
                (TeamSide::Opponent, "RIVAL · CLARION".to_string(), ACCENT_RIVAL),
            ] {
                cols.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: Val::Px(0.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(7.0),
                    ..default()
                })
                .with_children(|col| {
                    col.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                            ..default()
                        },
                        BackgroundColor(accent),
                    ))
                    .with_child((
                        Text::new(heading),
                        txt(&fonts.display, 13.0),
                        TextColor(PAPER_BG),
                    ));

                    for role in RoleSlot::ALL {
                        let st = ms.arena.striker(team, role);
                        let active_idx = match_res.archetype_index(st.id);
                        let names = striker_archetype_names(st.id);
                        let eff = st.effective_stats();

                        col.spawn((
                            MaterialNode(ui_mats.add(sub_panel_material(
                                AHTEN_CARD,
                                accent,
                                AHTEN_BORDER,
                                4.0,
                            ))),
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::new(
                                    Val::Px(12.0),
                                    Val::Px(10.0),
                                    Val::Px(7.0),
                                    Val::Px(8.0),
                                ),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(5.0),
                                ..default()
                            },
                        ))
                        .with_children(|row_box| {
                            row_box
                                .spawn(Node {
                                    width: Val::Percent(100.0),
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::SpaceBetween,
                                    column_gap: Val::Px(6.0),
                                    ..default()
                                })
                                .with_children(|top| {
                                    top.spawn(Node {
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(7.0),
                                        ..default()
                                    })
                                    .with_children(|id_row| {
                                        id_row.spawn((
                                            ImageNode::new(pixel_assets.striker_bust_hd(st.id)),
                                            Node {
                                                width: Val::Px(40.0),
                                                height: Val::Px(40.0),
                                                ..default()
                                            },
                                        ));
                                        id_row
                                            .spawn(Node {
                                                flex_direction: FlexDirection::Column,
                                                row_gap: Val::Px(2.0),
                                                ..default()
                                            })
                                            .with_children(|name_col| {
                                                name_col.spawn((
                                                    Text::new(
                                                        role.display_role_name().to_uppercase(),
                                                    ),
                                                    txt(&fonts.bold, 9.0),
                                                    TextColor(accent),
                                                ));
                                                spawn_character_cycle_row(
                                                    name_col,
                                                    fonts,
                                                    team,
                                                    role,
                                                    &st.name.to_uppercase(),
                                                    14.0,
                                                    accent,
                                                );
                                            });
                                    });

                                    top.spawn(Node {
                                        flex_direction: FlexDirection::Column,
                                        align_items: AlignItems::FlexEnd,
                                        row_gap: Val::Px(3.0),
                                        ..default()
                                    })
                                    .with_children(|right_col| {
                                        right_col.spawn((
                                            Text::new(format!(
                                                "PWR {} · SPD {} · RES {} · WIT {}",
                                                stat_grade(eff.power),
                                                stat_grade(eff.speed),
                                                stat_grade(eff.resilience),
                                                stat_grade(eff.wit),
                                            )),
                                            txt(&fonts.bold, 9.5),
                                            TextColor(ACCENT_GOLD),
                                        ));
                                        spawn_role_swap_strip(
                                            right_col,
                                            fonts,
                                            team,
                                            role,
                                            accent,
                                            false,
                                            true,
                                        );
                                    });
                                });

                            row_box
                                .spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        padding: UiRect::all(Val::Px(2.0)),
                                        flex_direction: FlexDirection::Row,
                                        column_gap: Val::Px(4.0),
                                        ..default()
                                    },
                                    BackgroundColor(AHTEN_SURFACE),
                                ))
                                .with_children(|seg| {
                                    for (idx, label) in names.iter().enumerate() {
                                        let active = idx == active_idx;
                                        let seg_bg = if active { accent } else { AHTEN_CARD };
                                        seg.spawn((
                                            Button,
                                            Node {
                                                flex_grow: 1.0,
                                                flex_basis: Val::Px(0.0),
                                                padding: UiRect::axes(Val::Px(4.0), Val::Px(4.0)),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            BackgroundColor(seg_bg),
                                            UiHoverColors {
                                                base_bg: seg_bg,
                                                hover_bg: if active {
                                                    accent
                                                } else {
                                                    AHTEN_CARD_HOVER
                                                },
                                                base_border: Color::NONE,
                                                hover_border: Color::NONE,
                                            },
                                            SelectArchetypeBtn {
                                                team,
                                                role,
                                                arch_idx: idx,
                                            },
                                        ))
                                        .with_child((
                                            Text::new(label.to_uppercase()),
                                            txt(&fonts.bold, 10.0),
                                            TextColor(if active {
                                                PAPER_BG
                                            } else {
                                                AHTEN_INK_SOFT
                                            }),
                                        ));
                                    }
                                });
                        });
                    }
                });
            }
        });

    sheet
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::top(Val::Px(8.0)),
                border: UiRect::top(Val::Px(1.5)),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },
            BorderColor(AHTEN_BORDER),
        ))
        .with_children(|foot| {
            foot.spawn((
                Node {
                    padding: UiRect::all(Val::Px(3.0)),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(3.0),
                    ..default()
                },
                BackgroundColor(AHTEN_SURFACE),
            ))
            .with_children(|sp_seg| {
                for sp in SimSpeed::ALL {
                    let active = sp == match_res.sim_speed;
                    sp_seg
                        .spawn((
                            Button,
                            Node {
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                                ..default()
                            },
                            BackgroundColor(if active {
                                ACCENT_CLUB
                            } else {
                                Color::NONE
                            }),
                            SpeedBtn(sp),
                        ))
                        .with_child((
                            Text::new(sp.label().to_uppercase()),
                            txt(&fonts.bold, 10.5),
                            TextColor(if active { PAPER_BG } else { AHTEN_INK_SOFT }),
                        ));
                }
            });

            foot.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(7.0),
                ..default()
            })
            .with_children(|btns| {
                btns.spawn((
                    Button,
                    MaterialNode(ui_mats.add(strike_btn_material(
                        ACCENT_EMERALD,
                        ACCENT_GOLD,
                        AHTEN_BORDER,
                    ))),
                    Node {
                        padding: UiRect::new(Val::Px(12.0), Val::Px(14.0), Val::Px(5.0), Val::Px(6.0)),
                        ..default()
                    },
                    UiHoverMat {
                        base_fill: ACCENT_EMERALD,
                        hover_fill: ACCENT_GOLD,
                        base_border: AHTEN_BORDER,
                        hover_border: PAPER_BG,
                    },
                    StartNewSeasonBtn,
                ))
                .with_child((
                    Text::new("NEW SEASON RUN"),
                    txt(&fonts.bold, 10.5),
                    TextColor(DARK_TEXT),
                ));

                let awk_bg = if match_res.awakenings_enabled {
                    ACCENT_VIOLET
                } else {
                    AHTEN_CARD
                };
                btns.spawn((
                    Button,
                    MaterialNode(ui_mats.add(strike_btn_material(
                        awk_bg,
                        ACCENT_GOLD,
                        AHTEN_BORDER,
                    ))),
                    Node {
                        padding: UiRect::new(Val::Px(12.0), Val::Px(14.0), Val::Px(5.0), Val::Px(6.0)),
                        ..default()
                    },
                    UiHoverMat {
                        base_fill: awk_bg,
                        hover_fill: ACCENT_GOLD,
                        base_border: AHTEN_BORDER,
                        hover_border: PAPER_BG,
                    },
                    ToggleAwakeningsBtn,
                ))
                .with_child((
                    Text::new(if match_res.awakenings_enabled {
                        "AWAKENINGS ON"
                    } else {
                        "AWAKENINGS OFF"
                    }),
                    txt(&fonts.bold, 10.5),
                    TextColor(if match_res.awakenings_enabled {
                        PAPER_BG
                    } else {
                        AHTEN_INK
                    }),
                ));

                for (label, marker_kind) in [("DRAFT CARD", 0_u8), ("SWAP SIDES", 1_u8), ("REMATCH", 2_u8)] {
                    let mut ent = btns.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            AHTEN_CARD,
                            ACCENT_CLUB,
                            AHTEN_BORDER,
                        ))),
                        Node {
                            padding: UiRect::new(
                                Val::Px(12.0),
                                Val::Px(14.0),
                                Val::Px(5.0),
                                Val::Px(6.0),
                            ),
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: AHTEN_CARD,
                            hover_fill: ACCENT_CLUB,
                            base_border: AHTEN_BORDER,
                            hover_border: PAPER_BG,
                        },
                    ));
                    match marker_kind {
                        0 => {
                            ent.insert(OpenDraftBtn);
                        }
                        1 => {
                            ent.insert(SwapMatchupBtn);
                        }
                        _ => {
                            ent.insert(RematchBtn);
                        }
                    }
                    ent.with_child((
                        Text::new(label),
                        txt(&fonts.bold, 10.5),
                        TextColor(AHTEN_INK),
                    ));
                }
            });
        });
}

fn spawn_character_cycle_row(
    parent: &mut ChildBuilder,
    fonts: &UiFonts,
    team: TeamSide,
    slot: RoleSlot,
    name: &str,
    font_size: f32,
    hover_accent: Color,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(5.0),
            ..default()
        })
        .with_children(|row| {
            for (delta, arrow) in [(-1, "<"), (1, ">")] {
                if delta == 1 {
                    row.spawn((
                        Text::new(name),
                        txt(&fonts.display, font_size),
                        TextColor(AHTEN_INK),
                    ));
                }
                row.spawn((
                    Button,
                    Node {
                        width: Val::Px(20.0),
                        height: Val::Px(20.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(AHTEN_SURFACE),
                    UiHoverColors {
                        base_bg: AHTEN_SURFACE,
                        hover_bg: hover_accent,
                        base_border: Color::NONE,
                        hover_border: Color::NONE,
                    },
                    CycleSlotStrikerBtn { team, slot, delta },
                ))
                .with_child((
                    Text::new(arrow),
                    txt(&fonts.display, 11.5),
                    TextColor(AHTEN_INK),
                ));
            }
        });
}

fn spawn_role_swap_strip(
    parent: &mut ChildBuilder,
    fonts: &UiFonts,
    team: TeamSide,
    role: RoleSlot,
    active_accent: Color,
    expand_pills: bool,
    show_prefix_label: bool,
) {
    parent
        .spawn((
            Node {
                width: if expand_pills {
                    Val::Percent(100.0)
                } else {
                    Val::Auto
                },
                padding: UiRect::all(Val::Px(2.0)),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(3.0),
                ..default()
            },
            BackgroundColor(AHTEN_SURFACE),
        ))
        .with_children(|seg| {
            if show_prefix_label {
                seg.spawn((
                    Text::new("ROLE:"),
                    txt(&fonts.bold, 9.0),
                    TextColor(AHTEN_INK_SOFT),
                    Node {
                        margin: UiRect::horizontal(Val::Px(3.0)),
                        ..default()
                    },
                ));
            }
            for target_role in RoleSlot::ALL {
                let active = target_role == role;
                let pill_bg = if active { active_accent } else { AHTEN_CARD };
                let mut node = Node {
                    padding: UiRect::axes(Val::Px(7.0), Val::Px(2.5)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                };
                if expand_pills {
                    node.flex_grow = 1.0;
                    node.flex_basis = Val::Px(0.0);
                }
                seg.spawn((
                    Button,
                    node,
                    BackgroundColor(pill_bg),
                    UiHoverColors {
                        base_bg: pill_bg,
                        hover_bg: if active {
                            active_accent
                        } else {
                            AHTEN_CARD_HOVER
                        },
                        base_border: Color::NONE,
                        hover_border: Color::NONE,
                    },
                    SwapRoleSlotBtn {
                        team,
                        from_slot: role,
                        to_slot: target_role,
                    },
                ))
                .with_child((
                    Text::new(target_role.short_role_badge()),
                    txt(&fonts.bold, 9.5),
                    TextColor(if active { PAPER_BG } else { AHTEN_INK_SOFT }),
                ));
            }
        });
}
