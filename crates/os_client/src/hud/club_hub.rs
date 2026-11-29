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

    let ms = &match_res.match_state;
    let club = &match_res.club;
    let active_tab = match_res.club_hub_tab;
    let is_match_over = matches!(ms.phase, MatchPhase::MatchOver { .. });

    commands.entity(root_ent).with_children(|bg| {
        bg.spawn((
            MaterialNode(ui_mats.add(modal_shell_material(AHTEN_SHELL, ACCENT_CLUB, 56.0))),
            Node {
                width: Val::Px(1140.0),
                max_height: Val::Px(790.0),
                padding: UiRect::new(Val::Px(24.0), Val::Px(24.0), Val::Px(12.0), Val::Px(20.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(12.0),
                ..default()
            },
        ))
        .with_children(|sheet| {
            // 1. Dark Obsidian Stadium Header
            sheet
                .spawn(Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(38.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(12.0),
                        ..default()
                    })
                    .with_children(|left| {
                        left.spawn((
                            Text::new(club.club_name.to_uppercase()),
                            txt(&fonts.display, 22.0),
                            TextColor(AHTEN_INK),
                        ));

                        for (icon_handle, chip_lbl, chip_col) in [
                            (
                                pixel_assets.goal_crest_icon.clone(),
                                format!("{}G", club.club_funds),
                                AHTEN_INK,
                            ),
                            (
                                pixel_assets.stamina_bolt_icon.clone(),
                                format!("{} TP", club.training_points),
                                if club.training_points > 0 { ACCENT_EMERALD } else { AHTEN_INK_SOFT },
                            ),
                            (
                                pixel_assets.cat_coach_icon.clone(),
                                format!("{} DRAFT", club.draft_picks_available),
                                if club.draft_picks_available > 0 { ACCENT_GOLD } else { AHTEN_INK_SOFT },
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
                                        width: Val::Px(15.0),
                                        height: Val::Px(15.0),
                                        ..default()
                                    },
                                ));
                                chip.spawn((
                                    Text::new(chip_lbl),
                                    txt(&fonts.display, 12.0),
                                    TextColor(chip_col),
                                ));
                            });
                        }
                    });

                    hdr.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(8.0),
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|btns| {
                        if is_match_over {
                            btns.spawn((
                                Button,
                                MaterialNode(ui_mats.add(strike_btn_material(
                                    CTA_BG,
                                    ACCENT_GOLD,
                                    AHTEN_BORDER,
                                ))),
                                Node {
                                    padding: UiRect::new(
                                        Val::Px(16.0),
                                        Val::Px(18.0),
                                        Val::Px(6.0),
                                        Val::Px(8.0),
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
                                Text::new("NEXT MATCH"),
                                txt(&fonts.display, 14.0),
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
                                padding: UiRect::new(
                                    Val::Px(16.0),
                                    Val::Px(18.0),
                                    Val::Px(6.0),
                                    Val::Px(8.0),
                                ),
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
                            txt(&fonts.display, 13.0),
                            TextColor(AHTEN_INK),
                        ));
                    });
                });

            // 2. Skewed Dark Broadcast Tabs
            sheet
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(8.0),
                    padding: UiRect::top(Val::Px(6.0)),
                    ..default()
                })
                .with_children(|tabs| {
                    for tab in ClubHubTab::ALL {
                        let active = tab == active_tab;
                        let fill = if active { ACCENT_CLUB } else { AHTEN_SURFACE };
                        let border = if active { PAPER_BG } else { AHTEN_BORDER };
                        let accent = if active { ACCENT_GOLD } else { ACCENT_CLUB };
                        let tab_txt = match tab {
                            ClubHubTab::Training => "1. TRAINING",
                            ClubHubTab::DeckBuilder => "2. LOADOUTS",
                            ClubHubTab::Matchup => "3. MATCHUP",
                        };
                        tabs.spawn((
                            Button,
                            MaterialNode(ui_mats.add(strike_btn_material(fill, accent, border))),
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            UiHoverMat {
                                base_fill: fill,
                                hover_fill: if active { ACCENT_CLUB } else { AHTEN_CARD_HOVER },
                                base_border: border,
                                hover_border: ACCENT_CLUB,
                            },
                            ClubHubTabBtn(tab),
                        ))
                        .with_child((
                            Text::new(tab_txt),
                            txt(&fonts.display, 14.0),
                            TextColor(if active { PAPER_BG } else { AHTEN_INK_SOFT }),
                        ));
                    }
                });

            // 3. Active Tab Content
            match active_tab {
                ClubHubTab::Training => {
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
                                    padding: UiRect::new(
                                        Val::Px(14.0),
                                        Val::Px(14.0),
                                        Val::Px(6.0),
                                        Val::Px(7.0),
                                    ),
                                    ..default()
                                },
                            ))
                            .with_child((
                                Text::new(banner_msg.clone()),
                                txt(&fonts.bold, 11.0),
                                TextColor(ACCENT_EMERALD),
                            ));
                    }

                    // Borderless Utility Pill Chips + Slanted Squad Bonding CTA
                    let can_train = club.training_points > 0;
                    sheet
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(AHTEN_SURFACE),
                        ))
                        .with_children(|bar| {
                            bar.spawn((
                                Text::new(format!("{} TP AVAILABLE", club.training_points)),
                                txt(&fonts.bold, 12.0),
                                TextColor(if can_train { ACCENT_EMERALD } else { AHTEN_INK_SOFT }),
                            ));

                            let b_fill = if can_train {
                                ACCENT_EMERALD
                            } else {
                                AHTEN_CARD
                            };
                            let b_border = if can_train { ACCENT_EMERALD } else { AHTEN_BORDER };
                            bar.spawn((
                                Button,
                                MaterialNode(ui_mats.add(strike_btn_material(
                                    b_fill,
                                    ACCENT_GOLD,
                                    b_border,
                                ))),
                                Node {
                                    padding: UiRect::new(
                                        Val::Px(14.0),
                                        Val::Px(18.0),
                                        Val::Px(5.0),
                                        Val::Px(7.0),
                                    ),
                                    ..default()
                                },
                                UiHoverMat {
                                    base_fill: b_fill,
                                    hover_fill: if can_train {
                                        ACCENT_GOLD
                                    } else {
                                        AHTEN_CARD
                                    },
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

                    // 3 Carbon Striker Athlete Cards with Frame-Breaking HD Busts
                    sheet
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::top(Val::Px(10.0)),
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
                                    (ps.career_xp as f32 / ps.xp_for_next_level().max(1) as f32)
                                        .clamp(0.05, 1.0);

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
                                            Val::Px(16.0),
                                            Val::Px(14.0),
                                            Val::Px(10.0),
                                            Val::Px(12.0),
                                        ),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(10.0),
                                        ..default()
                                    },
                                ))
                                .with_children(|card| {
                                    // Unboxed Frame-Breaking Bust + Role Icon + LV Badge
                                    card.spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(10.0),
                                        ..default()
                                    })
                                    .with_children(|hdr| {
                                        hdr.spawn(Node {
                                            width: Val::Px(78.0),
                                            height: Val::Px(66.0),
                                            ..default()
                                        })
                                        .with_children(|pf| {
                                            pf.spawn((
                                                ImageNode::new(pixel_assets.striker_bust_hd(ps.id)),
                                                Node {
                                                    width: Val::Px(82.0),
                                                    height: Val::Px(82.0),
                                                    margin: UiRect::top(Val::Px(-18.0)),
                                                    ..default()
                                                },
                                            ));
                                            pf.spawn((
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    left: Val::Px(-4.0),
                                                    top: Val::Px(-4.0),
                                                    width: Val::Px(20.0),
                                                    height: Val::Px(20.0),
                                                    justify_content: JustifyContent::Center,
                                                    align_items: AlignItems::Center,
                                                    ..default()
                                                },
                                                BackgroundColor(AHTEN_SHELL),
                                            ))
                                            .with_child((
                                                ImageNode::new(pixel_assets.role_icon(role)),
                                                Node {
                                                    width: Val::Px(16.0),
                                                    height: Val::Px(16.0),
                                                    ..default()
                                                },
                                            ));
                                            pf.spawn((
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    right: Val::Px(-4.0),
                                                    bottom: Val::Px(-4.0),
                                                    padding: UiRect::axes(Val::Px(6.0), Val::Px(1.5)),
                                                    ..default()
                                                },
                                                BackgroundColor(ACCENT_GOLD),
                                            ))
                                            .with_child((
                                                Text::new(format!("LV {}", ps.level)),
                                                txt(&fonts.bold, 9.5),
                                                TextColor(DARK_TEXT),
                                            ));
                                        });

                                        hdr.spawn(Node {
                                            flex_grow: 1.0,
                                            flex_direction: FlexDirection::Column,
                                            row_gap: Val::Px(4.0),
                                            ..default()
                                        })
                                        .with_children(|meta| {
                                            meta.spawn((
                                                Text::new(sname),
                                                txt(&fonts.display, 21.0),
                                                TextColor(AHTEN_INK),
                                            ));
                                            meta.spawn((
                                                MaterialNode(ui_mats.add(stat_gauge_material(
                                                    ACCENT_GOLD,
                                                    1.0,
                                                    xp_ratio,
                                                ))),
                                                Node {
                                                    width: Val::Percent(100.0),
                                                    height: Val::Px(6.5),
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

                                    // 5 Clean Unified Cyan Stat Rows with Smooth Bars & [+] Drill Buttons
                                    let stat_rows = [
                                        ("PWR", ps.stats.power, pixel_assets.stat_pwr_icon.clone(), TrainingActivity::PowerTraining),
                                        ("SPD", ps.stats.speed, pixel_assets.stat_spd_icon.clone(), TrainingActivity::SpeedWork),
                                        ("RES", ps.stats.resilience, pixel_assets.stat_res_icon.clone(), TrainingActivity::ResilienceConditioning),
                                        ("END", ps.stats.endurance, pixel_assets.stat_end_icon.clone(), TrainingActivity::EnduranceDrills),
                                        ("WIT", ps.stats.wit, pixel_assets.stat_wit_icon.clone(), TrainingActivity::WitFilmStudy),
                                    ];

                                    card.spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(7.0),
                                        padding: UiRect::vertical(Val::Px(2.0)),
                                        ..default()
                                    })
                                    .with_children(|stats_col| {
                                        for (label, val, icon_handle, act) in stat_rows {
                                            let grade = stat_grade(val);
                                            let g_col = grade_color(grade);
                                            let ratio = (val / 115.0).clamp(0.08, 1.0);
                                            let plus_bg = if can_train { ACCENT_CLUB } else { AHTEN_SHELL };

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
                                                            width: Val::Px(19.0),
                                                            height: Val::Px(19.0),
                                                            ..default()
                                                        },
                                                    ));
                                                    row.spawn((
                                                        Text::new(format!("{} {:.0}", label, val)),
                                                        txt(&fonts.bold, 12.0),
                                                        TextColor(AHTEN_INK),
                                                        Node {
                                                            width: Val::Px(54.0),
                                                            ..default()
                                                        },
                                                    ));
                                                    row.spawn((
                                                        Text::new(grade),
                                                        txt(&fonts.display, 12.5),
                                                        TextColor(g_col),
                                                        Node {
                                                            width: Val::Px(20.0),
                                                            ..default()
                                                        },
                                                    ));
                                                    row.spawn((
                                                        MaterialNode(ui_mats.add(stat_gauge_material(
                                                            ACCENT_CLUB, 1.0, ratio,
                                                        ))),
                                                        Node {
                                                            flex_grow: 1.0,
                                                            height: Val::Px(8.0),
                                                            ..default()
                                                        },
                                                    ));
                                                    row.spawn((
                                                        Button,
                                                        Node {
                                                            width: Val::Px(26.0),
                                                            height: Val::Px(20.0),
                                                            justify_content: JustifyContent::Center,
                                                            align_items: AlignItems::Center,
                                                            ..default()
                                                        },
                                                        BackgroundColor(plus_bg),
                                                        UiHoverColors {
                                                            base_bg: plus_bg,
                                                            hover_bg: if can_train { ACCENT_GOLD } else { AHTEN_SHELL },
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
                                                        txt(&fonts.display, 13.0),
                                                        TextColor(if can_train { DARK_TEXT } else { AHTEN_INK_SOFT }),
                                                    ));
                                                });
                                        }
                                    });

                                    // Clean Left-Accented Derived / Hover Preview Strip
                                    let hovered_act = match_res
                                        .hovered_drill
                                        .filter(|(s_slot, _)| *s_slot == role)
                                        .map(|(_, act)| act);
                                    let (readout_str, readout_col, strip_accent) =
                                        if let Some(act) = hovered_act {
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
                                            padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                                            border: UiRect::left(Val::Px(3.0)),
                                            ..default()
                                        },
                                        BackgroundColor(AHTEN_SURFACE),
                                        BorderColor(strip_accent),
                                    ))
                                    .with_child((
                                        Text::new(readout_str),
                                        txt(&fonts.bold, 10.0),
                                        TextColor(readout_col),
                                    ));

                                    // Traits & Awakenings Pills (only when non-empty)
                                    if !ps.traits.is_empty() || !ps.awakenings.is_empty() {
                                        card.spawn(Node {
                                            width: Val::Percent(100.0),
                                            flex_direction: FlexDirection::Row,
                                            flex_wrap: FlexWrap::Wrap,
                                            align_items: AlignItems::Center,
                                            column_gap: Val::Px(4.0),
                                            row_gap: Val::Px(3.0),
                                            ..default()
                                        })
                                        .with_children(|tags| {
                                            for &tr in &ps.traits {
                                                tags.spawn((
                                                    Node {
                                                        padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)),
                                                        border: UiRect::all(Val::Px(1.0)),
                                                        ..default()
                                                    },
                                                    BackgroundColor(AHTEN_SURFACE),
                                                    BorderColor(ACCENT_VIOLET),
                                                ))
                                                .with_child((
                                                    Text::new(tr.name().to_uppercase()),
                                                    txt(&fonts.bold, 9.0),
                                                    TextColor(ACCENT_VIOLET),
                                                ));
                                            }
                                            for &aw in &ps.awakenings {
                                                tags.spawn((
                                                    Node {
                                                        padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)),
                                                        border: UiRect::all(Val::Px(1.0)),
                                                        ..default()
                                                    },
                                                    BackgroundColor(ACCENT_GOLD),
                                                    BorderColor(AHTEN_SHELL),
                                                ))
                                                .with_child((
                                                    Text::new(awakening_def(aw).name.to_uppercase()),
                                                    txt(&fonts.bold, 9.0),
                                                    TextColor(DARK_TEXT),
                                                ));
                                            }
                                        });
                                    }
                                });
                            }
                        });
                }

                ClubHubTab::DeckBuilder => {
                    let sel_slot = match_res.deck_builder_slot;
                    let ps = &club.strikers[sel_slot.index()];
                    let arena_st = ms.arena.striker(TeamSide::Player, sel_slot);
                    let available = ps.all_available_deck_cards();

                    sheet
                        .spawn(Node {
                            width: Val::Percent(100.0),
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
                                            padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            column_gap: Val::Px(8.0),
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
                                                width: Val::Px(38.0),
                                                height: Val::Px(38.0),
                                                margin: UiRect::top(Val::Px(-6.0)),
                                                ..default()
                                            },
                                        ));
                                        let sname = os_core::striker_template(s.id).name;
                                        sb.spawn((
                                            Text::new(format!(
                                                "{}  {}/10",
                                                sname.to_uppercase(),
                                                s.deck.len()
                                            )),
                                            txt(&fonts.display, 13.5),
                                            TextColor(if active { ACCENT_CLUB } else { AHTEN_INK }),
                                        ));
                                    });
                                }
                            });

                            sbar.spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)),
                                    ..default()
                                },
                                BackgroundColor(AHTEN_SURFACE),
                            ))
                            .with_child((
                                Text::new(format!("{}/10 · MIN 5 · MAX 2/MOVE", ps.deck.len())),
                                txt(&fonts.bold, 10.5),
                                TextColor(AHTEN_INK_SOFT),
                            ));
                        });

                    sheet
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(460.0),
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(12.0),
                            ..default()
                        })
                        .with_children(|cols| {
                            // Left: Equipped Loadout
                            cols.spawn((
                                Node {
                                    flex_grow: 1.0,
                                    flex_basis: Val::Px(0.0),
                                    padding: UiRect::all(Val::Px(12.0)),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(6.0),
                                    overflow: Overflow::scroll_y(),
                                    ..default()
                                },
                                BackgroundColor(AHTEN_SURFACE),
                            ))
                            .with_children(|left| {
                                left.spawn((
                                    Text::new("EQUIPPED"),
                                    txt(&fonts.display, 12.5),
                                    TextColor(ACCENT_CLUB),
                                ));

                                for (idx, &cid) in ps.deck.iter().enumerate() {
                                    let def = card_def(cid, CardOwner::Striker(sel_slot));
                                    let cat_col = category_accent(def.category);
                                    let can_rem = ps.deck.len() > 5;
                                    left.spawn((
                                        Node {
                                            width: Val::Percent(100.0),
                                            padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                                            flex_direction: FlexDirection::Row,
                                            justify_content: JustifyContent::SpaceBetween,
                                            align_items: AlignItems::Center,
                                            column_gap: Val::Px(8.0),
                                            border: UiRect::left(Val::Px(3.5)),
                                            ..default()
                                        },
                                        BackgroundColor(AHTEN_CARD),
                                        BorderColor(cat_col),
                                    ))
                                    .with_children(|row| {
                                        row.spawn((
                                            ImageNode::new(pixel_assets.card_category_icon(
                                                def.category,
                                                false,
                                            )),
                                            Node {
                                                width: Val::Px(26.0),
                                                height: Val::Px(26.0),
                                                ..default()
                                            },
                                        ));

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
                                                txt(&fonts.bold, 11.5),
                                                TextColor(AHTEN_INK),
                                            ));
                                            info.spawn((
                                                Text::new(clean_card_summary(&def, Some(arena_st))),
                                                txt(&fonts.regular, 10.0),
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
                                                    width: Val::Px(13.0),
                                                    height: Val::Px(13.0),
                                                    ..default()
                                                },
                                            ));
                                            cost.spawn((
                                                Text::new(format!("{:.0}", def.stamina_cost)),
                                                txt(&fonts.bold, 11.0),
                                                TextColor(ACCENT_EMERALD),
                                            ));
                                        });

                                        let rem_bg = if can_rem {
                                            ACCENT_RIVAL
                                        } else {
                                            AHTEN_SURFACE
                                        };
                                        row.spawn((
                                            Button,
                                            Node {
                                                width: Val::Px(26.0),
                                                height: Val::Px(24.0),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                border: UiRect::all(Val::Px(1.0)),
                                                ..default()
                                            },
                                            BackgroundColor(rem_bg),
                                            BorderColor(AHTEN_BORDER),
                                            UiHoverColors {
                                                base_bg: rem_bg,
                                                hover_bg: if can_rem {
                                                    ACCENT_GOLD
                                                } else {
                                                    AHTEN_SURFACE
                                                },
                                                base_border: AHTEN_BORDER,
                                                hover_border: PAPER_BG,
                                            },
                                            DeckRemoveCardBtn {
                                                slot: sel_slot,
                                                card_idx: idx,
                                            },
                                        ))
                                        .with_child((
                                            Text::new("-"),
                                            txt(&fonts.display, 13.0),
                                            TextColor(if can_rem {
                                                PAPER_BG
                                            } else {
                                                AHTEN_INK_SOFT
                                            }),
                                        ));
                                    });
                                }
                            });

                            // Right: Unlocked Move Pool
                            cols.spawn((
                                Node {
                                    flex_grow: 1.0,
                                    flex_basis: Val::Px(0.0),
                                    padding: UiRect::all(Val::Px(12.0)),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(6.0),
                                    overflow: Overflow::scroll_y(),
                                    ..default()
                                },
                                BackgroundColor(AHTEN_SURFACE),
                            ))
                            .with_children(|right| {
                                right.spawn((
                                    Text::new("MOVE POOL"),
                                    txt(&fonts.display, 12.5),
                                    TextColor(ACCENT_GOLD),
                                ));

                                for &cid in &available {
                                    let def = card_def(cid, CardOwner::Striker(sel_slot));
                                    let cat_col = category_accent(def.category);
                                    let copies = ps.deck.iter().filter(|&&c| c == cid).count();
                                    let can_add = ps.deck.len() < 14 && copies < 4;
                                    right
                                        .spawn((
                                            Node {
                                                width: Val::Percent(100.0),
                                                padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                                                flex_direction: FlexDirection::Row,
                                                justify_content: JustifyContent::SpaceBetween,
                                                align_items: AlignItems::Center,
                                                column_gap: Val::Px(8.0),
                                                border: UiRect::left(Val::Px(3.5)),
                                                ..default()
                                            },
                                            BackgroundColor(AHTEN_CARD),
                                            BorderColor(cat_col),
                                        ))
                                        .with_children(|row| {
                                            row.spawn((
                                                ImageNode::new(pixel_assets.card_category_icon(
                                                    def.category,
                                                    false,
                                                )),
                                                Node {
                                                    width: Val::Px(26.0),
                                                    height: Val::Px(26.0),
                                                    ..default()
                                                },
                                            ));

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
                                                    txt(&fonts.bold, 11.5),
                                                    TextColor(AHTEN_INK),
                                                ));
                                                info.spawn((
                                                    Text::new(clean_card_summary(
                                                        &def,
                                                        Some(arena_st),
                                                    )),
                                                    txt(&fonts.regular, 10.0),
                                                    TextColor(AHTEN_INK_SOFT),
                                                ));
                                            });

                                            // Visual Stamina Cost + Copy Pips
                                            row.spawn(Node {
                                                flex_direction: FlexDirection::Row,
                                                align_items: AlignItems::Center,
                                                column_gap: Val::Px(8.0),
                                                ..default()
                                            })
                                            .with_children(|meta| {
                                                meta.spawn(Node {
                                                    flex_direction: FlexDirection::Row,
                                                    align_items: AlignItems::Center,
                                                    column_gap: Val::Px(2.0),
                                                    ..default()
                                                })
                                                .with_children(|cost| {
                                                    cost.spawn((
                                                        ImageNode::new(
                                                            pixel_assets.stamina_bolt_icon.clone(),
                                                        ),
                                                        Node {
                                                            width: Val::Px(13.0),
                                                            height: Val::Px(13.0),
                                                            ..default()
                                                        },
                                                    ));
                                                    cost.spawn((
                                                        Text::new(format!(
                                                            "{:.0}",
                                                            def.stamina_cost
                                                        )),
                                                        txt(&fonts.bold, 11.0),
                                                        TextColor(ACCENT_EMERALD),
                                                    ));
                                                });

                                                meta.spawn(Node {
                                                    flex_direction: FlexDirection::Row,
                                                    column_gap: Val::Px(3.0),
                                                    ..default()
                                                })
                                                .with_children(|pips| {
                                                    for pi in 0..4 {
                                                        pips.spawn((
                                                            Node {
                                                                width: Val::Px(7.0),
                                                                height: Val::Px(7.0),
                                                                border: UiRect::all(Val::Px(1.0)),
                                                                ..default()
                                                            },
                                                            BackgroundColor(if pi < copies {
                                                                ACCENT_CLUB
                                                            } else {
                                                                AHTEN_SHELL
                                                            }),
                                                            BorderColor(AHTEN_BORDER),
                                                        ));
                                                    }
                                                });
                                            });

                                            let add_bg = if can_add {
                                                ACCENT_CLUB
                                            } else {
                                                AHTEN_SURFACE
                                            };
                                            row.spawn((
                                                Button,
                                                Node {
                                                    width: Val::Px(28.0),
                                                    height: Val::Px(24.0),
                                                    justify_content: JustifyContent::Center,
                                                    align_items: AlignItems::Center,
                                                    border: UiRect::all(Val::Px(1.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(add_bg),
                                                BorderColor(AHTEN_BORDER),
                                                UiHoverColors {
                                                    base_bg: add_bg,
                                                    hover_bg: if can_add {
                                                        ACCENT_GOLD
                                                    } else {
                                                        AHTEN_SURFACE
                                                    },
                                                    base_border: AHTEN_BORDER,
                                                    hover_border: PAPER_BG,
                                                },
                                                DeckAddCardBtn {
                                                    slot: sel_slot,
                                                    card_id: cid,
                                                },
                                            ))
                                            .with_child((
                                                Text::new("+"),
                                                txt(&fonts.display, 14.0),
                                                TextColor(if can_add {
                                                    PAPER_BG
                                                } else {
                                                    AHTEN_INK_SOFT
                                                }),
                                            ));
                                        });
                                }
                            });
                        });
                }

                ClubHubTab::Matchup => {
                    sheet
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(16.0),
                            padding: UiRect::top(Val::Px(4.0)),
                            ..default()
                        })
                        .with_children(|cols| {
                            for (team, heading, accent) in [
                                (TeamSide::Player, format!("HOME · {}", club.club_name.to_uppercase()), ACCENT_CLUB),
                                (TeamSide::Opponent, "RIVAL · CLARION".to_string(), ACCENT_RIVAL),
                            ] {
                                cols.spawn(Node {
                                    flex_grow: 1.0,
                                    flex_basis: Val::Px(0.0),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(9.0),
                                    ..default()
                                })
                                .with_children(|col| {
                                    col.spawn((
                                        Node {
                                            padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                                            ..default()
                                        },
                                        BackgroundColor(accent),
                                    ))
                                    .with_child((
                                        Text::new(heading),
                                        txt(&fonts.display, 14.0),
                                        TextColor(PAPER_BG),
                                    ));

                                    for role in RoleSlot::ALL {
                                        let st = ms.arena.striker(team, role);
                                        let active_idx = match_res.archetype_index(st.id);
                                        let names = striker_archetype_names(st.id);
                                        let eff = st.effective_stats();
                                        let _s_accent = striker_accent_color(st.id);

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
                                                    Val::Px(14.0),
                                                    Val::Px(12.0),
                                                    Val::Px(9.0),
                                                    Val::Px(10.0),
                                                ),
                                                flex_direction: FlexDirection::Column,
                                                row_gap: Val::Px(7.0),
                                                ..default()
                                            },
                                        ))
                                        .with_children(|row_box| {
                                            row_box
                                                .spawn(Node {
                                                    flex_direction: FlexDirection::Row,
                                                    align_items: AlignItems::Center,
                                                    justify_content: JustifyContent::SpaceBetween,
                                                    ..default()
                                                })
                                                .with_children(|top| {
                                                    top.spawn(Node {
                                                        flex_direction: FlexDirection::Row,
                                                        align_items: AlignItems::Center,
                                                        column_gap: Val::Px(9.0),
                                                        ..default()
                                                    })
                                                    .with_children(|id_row| {
                                                        id_row.spawn((
                                                            ImageNode::new(
                                                                pixel_assets
                                                                    .striker_bust_hd(st.id),
                                                            ),
                                                            Node {
                                                                width: Val::Px(50.0),
                                                                height: Val::Px(50.0),
                                                                margin: UiRect::top(Val::Px(-6.0)),
                                                                ..default()
                                                            },
                                                        ));
                                                        id_row.spawn((
                                                            ImageNode::new(
                                                                pixel_assets.role_icon(role),
                                                            ),
                                                            Node {
                                                                width: Val::Px(18.0),
                                                                height: Val::Px(18.0),
                                                                ..default()
                                                            },
                                                        ));
                                                        id_row.spawn((
                                                            Text::new(st.name.to_uppercase()),
                                                            txt(&fonts.display, 16.5),
                                                            TextColor(AHTEN_INK),
                                                        ));
                                                    });

                                                    top.spawn((
                                                        Text::new(format!(
                                                            "PWR {} · SPD {} · RES {} · WIT {}",
                                                            stat_grade(eff.power),
                                                            stat_grade(eff.speed),
                                                            stat_grade(eff.resilience),
                                                            stat_grade(eff.wit),
                                                        )),
                                                        txt(&fonts.bold, 10.5),
                                                        TextColor(ACCENT_GOLD),
                                                    ));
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
                                                        let seg_bg = if active {
                                                            accent
                                                        } else {
                                                            AHTEN_CARD
                                                        };
                                                        seg.spawn((
                                                            Button,
                                                            Node {
                                                                flex_grow: 1.0,
                                                                flex_basis: Val::Px(0.0),
                                                                padding: UiRect::axes(
                                                                    Val::Px(5.0),
                                                                    Val::Px(5.0),
                                                                ),
                                                                justify_content:
                                                                    JustifyContent::Center,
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
                                                            txt(&fonts.bold, 10.5),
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

                    // Matchup Footer Bar
                    sheet
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::top(Val::Px(10.0)),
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
                                    border: UiRect::all(Val::Px(1.5)),
                                    ..default()
                                },
                                BackgroundColor(AHTEN_SURFACE),
                                BorderColor(AHTEN_BORDER),
                            ))
                            .with_children(|sp_seg| {
                                for sp in SimSpeed::ALL {
                                    let active = sp == match_res.sim_speed;
                                    sp_seg
                                        .spawn((
                                            Button,
                                            Node {
                                                padding: UiRect::axes(Val::Px(11.0), Val::Px(5.0)),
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
                                            txt(&fonts.bold, 11.0),
                                            TextColor(if active {
                                                PAPER_BG
                                            } else {
                                                AHTEN_INK_SOFT
                                            }),
                                        ));
                                }
                            });

                            foot.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                column_gap: Val::Px(8.0),
                                ..default()
                            })
                            .with_children(|btns| {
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
                                        padding: UiRect::new(
                                            Val::Px(14.0),
                                            Val::Px(18.0),
                                            Val::Px(6.0),
                                            Val::Px(8.0),
                                        ),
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
                                    txt(&fonts.bold, 11.0),
                                    TextColor(if match_res.awakenings_enabled {
                                        PAPER_BG
                                    } else {
                                        AHTEN_INK
                                    }),
                                ));

                                for (label, marker_kind) in [
                                    ("DRAFT CARD", 0_u8),
                                    ("SWAP SIDES", 1_u8),
                                    ("REMATCH", 2_u8),
                                ] {
                                    let mut ent = btns.spawn((
                                        Button,
                                        MaterialNode(ui_mats.add(strike_btn_material(
                                            AHTEN_CARD,
                                            ACCENT_CLUB,
                                            AHTEN_BORDER,
                                        ))),
                                        Node {
                                            padding: UiRect::new(
                                                Val::Px(14.0),
                                                Val::Px(18.0),
                                                Val::Px(6.0),
                                                Val::Px(8.0),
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
                                        txt(&fonts.bold, 11.0),
                                        TextColor(AHTEN_INK),
                                    ));
                                }
                            });
                        });
                }
            }
        });
    });
}

