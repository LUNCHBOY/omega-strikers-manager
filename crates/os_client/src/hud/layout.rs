#[allow(unused_imports)]
use super::*;

pub fn setup_hud(
    mut commands: Commands,
    fonts: Res<UiFonts>,
    pixel_assets: Res<PixelArtAssets>,
    match_res: Res<MatchResource>,
    mut ui_mats: ResMut<Assets<PersonaUiMaterial>>,
) {
    let ms = &match_res.match_state;

    // Root transparent layout spanning full window
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            PickingBehavior::IGNORE,
        ))
        .with_children(|root| {
            // === 1. FLOATING OMEGA STRIKERS BROADCAST TOP HUD (NO NAVBAR STRIP) ===
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(74.0),
                    padding: UiRect::new(Val::Px(14.0), Val::Px(14.0), Val::Px(6.0), Val::Px(0.0)),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::FlexStart,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
                BackgroundColor(Color::NONE),
                PickingBehavior::IGNORE,
                HudTopBarRoot,
            ))
            .with_children(|top| {
                // Left Corner Pod: Floating Skewed Sim Speed Blades
                top.spawn((
                    Node {
                        width: Val::Px(156.0),
                        margin: UiRect::top(Val::Px(8.0)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::FlexStart,
                        column_gap: Val::Px(4.0),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                ))
                .with_children(|pod| {
                    for sp in [SimSpeed::Slow05x, SimSpeed::Normal1x, SimSpeed::Fast2x] {
                        let active = sp == match_res.sim_speed;
                        pod.spawn((
                            Button,
                            MaterialNode(ui_mats.add(strike_btn_material(
                                if active { ACCENT_CLUB } else { AHTEN_CARD },
                                if active { PAPER_BG } else { ACCENT_CLUB },
                                AHTEN_BORDER,
                            ))),
                            Node {
                                padding: UiRect::new(
                                    Val::Px(10.0),
                                    Val::Px(12.0),
                                    Val::Px(5.0),
                                    Val::Px(7.0),
                                ),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            SpeedBtn(sp),
                        ))
                        .with_child((
                            Text::new(sp.label().to_uppercase()),
                            txt(&fonts.bold, 10.5),
                            TextColor(if active { PAPER_BG } else { AHTEN_INK_SOFT }),
                            SpeedBtnText(sp),
                        ));
                    }
                });

                // Center Floating 3v3 Broadcast Scorebug + Frame-Breaking Roster Wings
                top.spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::FlexStart,
                        column_gap: Val::Px(8.0),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                ))
                .with_children(|rig| {
                    // Left Wing: Home Club [Goalie, Midfield, Striker]
                    rig.spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(6.0),
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                    ))
                    .with_children(|left| {
                        for role in [RoleSlot::Goalie, RoleSlot::Midfield, RoleSlot::Striker] {
                            spawn_striker_chip(
                                left,
                                &fonts,
                                &pixel_assets,
                                &mut ui_mats,
                                ms,
                                TeamSide::Player,
                                role,
                            );
                        }
                    });

                    // Center Illustrated Omega Strikers Scorebug Plate
                    rig.spawn((
                        ImageNode::new(pixel_assets.scorebug_plate.clone()),
                        Node {
                            width: Val::Px(292.0),
                            height: Val::Px(58.0),
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        },
                        ScoreCapsule,
                    ))
                    .with_children(|sc| {
                        // Left Cyan Wing: 2 Barrier Hex Pips + Home Score
                        sc.spawn((
                            Node {
                                width: Val::Px(78.0),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceEvenly,
                                ..default()
                            },
                            PickingBehavior::IGNORE,
                        ))
                        .with_children(|lw| {
                            for idx in 0..2 {
                                lw.spawn((
                                    ImageNode::new(pixel_assets.barrier_hex_icon.clone())
                                        .with_color(Color::srgb(0.68, 0.92, 1.0)),
                                    Node {
                                        width: Val::Px(15.0),
                                        height: Val::Px(15.0),
                                        ..default()
                                    },
                                    BarrierPip {
                                        team: TeamSide::Player,
                                        index: idx,
                                    },
                                ));
                            }
                            lw.spawn((
                                Text::new(format!("{}", ms.arena.player_score)),
                                txt(&fonts.display, 26.0),
                                TextColor(TEXT_PRIMARY),
                                PlayerScoreText,
                            ));
                        });

                        // Center Obsidian Clock Core
                        sc.spawn((
                            Node {
                                width: Val::Px(104.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            PickingBehavior::IGNORE,
                        ))
                        .with_child((
                            Text::new("HUDDLE"),
                            txt(&fonts.display, 13.5),
                            TextColor(AHTEN_INK),
                            ScoreText,
                        ));

                        // Right Crimson Wing: Rival Score + 2 Barrier Hex Pips
                        sc.spawn((
                            Node {
                                width: Val::Px(78.0),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceEvenly,
                                ..default()
                            },
                            PickingBehavior::IGNORE,
                        ))
                        .with_children(|rw| {
                            rw.spawn((
                                Text::new(format!("{}", ms.arena.opponent_score)),
                                txt(&fonts.display, 26.0),
                                TextColor(TEXT_PRIMARY),
                                OpponentScoreText,
                            ));
                            for idx in 0..2 {
                                rw.spawn((
                                    ImageNode::new(pixel_assets.barrier_hex_icon.clone())
                                        .with_color(Color::srgb(1.0, 0.65, 0.75)),
                                    Node {
                                        width: Val::Px(15.0),
                                        height: Val::Px(15.0),
                                        ..default()
                                    },
                                    BarrierPip {
                                        team: TeamSide::Opponent,
                                        index: idx,
                                    },
                                ));
                            }
                        });
                    });

                    // Right Wing (MIRRORED): Rival [Striker, Midfield, Goalie]
                    rig.spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(6.0),
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                    ))
                    .with_children(|right| {
                        for role in [RoleSlot::Striker, RoleSlot::Midfield, RoleSlot::Goalie] {
                            spawn_striker_chip(
                                right,
                                &fonts,
                                &pixel_assets,
                                &mut ui_mats,
                                ms,
                                TeamSide::Opponent,
                                role,
                            );
                        }
                    });
                });

                // Right Corner Pod: Floating Skewed TAB | CLUB | LAB Slash Blades
                top.spawn((
                    Node {
                        width: Val::Px(178.0),
                        margin: UiRect::top(Val::Px(8.0)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::FlexEnd,
                        column_gap: Val::Px(5.0),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                ))
                .with_children(|util| {
                    util.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            AHTEN_CARD,
                            ACCENT_CLUB,
                            AHTEN_BORDER,
                        ))),
                        Node {
                            padding: UiRect::new(Val::Px(11.0), Val::Px(13.0), Val::Px(5.0), Val::Px(7.0)),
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
                        ToggleScoreboardBtn,
                    ))
                    .with_child((
                        Text::new("TAB"),
                        txt(&fonts.bold, 10.5),
                        TextColor(AHTEN_INK),
                    ));

                    util.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            ACCENT_GOLD,
                            PAPER_BG,
                            ACCENT_GOLD,
                        ))),
                        Node {
                            padding: UiRect::new(Val::Px(12.0), Val::Px(14.0), Val::Px(5.0), Val::Px(7.0)),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(5.0),
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: ACCENT_GOLD,
                            hover_fill: PAPER_BG,
                            base_border: ACCENT_GOLD,
                            hover_border: PAPER_BG,
                        },
                        OpenSetupBtn,
                    ))
                    .with_children(|club_btn| {
                        club_btn.spawn((
                            Text::new("CLUB"),
                            txt(&fonts.display, 11.0),
                            TextColor(DARK_TEXT),
                        ));
                        club_btn.spawn((
                            Node {
                                width: Val::Px(7.0),
                                height: Val::Px(7.0),
                                ..default()
                            },
                            BackgroundColor(ACCENT_RIVAL),
                            ClubAlertDot,
                        ));
                    });

                    util.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            AHTEN_CARD,
                            ACCENT_VIOLET,
                            AHTEN_BORDER,
                        ))),
                        Node {
                            padding: UiRect::new(Val::Px(11.0), Val::Px(13.0), Val::Px(5.0), Val::Px(7.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: AHTEN_CARD,
                            hover_fill: ACCENT_VIOLET,
                            base_border: AHTEN_BORDER,
                            hover_border: PAPER_BG,
                        },
                        OpenEditorBtn,
                    ))
                    .with_child((
                        Text::new("LAB"),
                        txt(&fonts.bold, 10.5),
                        TextColor(AHTEN_INK_SOFT),
                    ));
                });
            });

            // === 2. CENTER ARENA + CONTEXTUAL TARGET BAR ===
            root.spawn((
                Node {
                    flex_grow: 1.0,
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::FlexEnd,
                    align_items: AlignItems::Center,
                    padding: UiRect::bottom(Val::Px(6.0)),
                    ..default()
                },
                PickingBehavior::IGNORE,
            ))
            .with_child((
                MaterialNode(ui_mats.add(sub_panel_material(
                    AHTEN_SHELL,
                    ACCENT_GOLD,
                    AHTEN_BORDER,
                    5.0,
                ))),
                Node {
                    display: Display::None,
                    padding: UiRect::new(Val::Px(18.0), Val::Px(20.0), Val::Px(8.0), Val::Px(11.0)),
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(7.0),
                    row_gap: Val::Px(4.0),
                    ..default()
                },
                TargetSelectorBar,
            ));

            // === 3. BETWEEN-POINTS COACH HUDDLE DOCK ===
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(172.0),
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(12.0),
                    ..default()
                },
                PickingBehavior::IGNORE,
                HudBottomDockRoot,
            ))
            .with_children(|bot| {
                // Left: Sleek Unboxed Squad Focus Blades
                bot.spawn((
                    Node {
                        width: Val::Px(336.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(5.0),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                    FocusOrdersContainer,
                ));

                // Center: Collectible Coach Tactic Cards
                bot.spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(10.0),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                    HandDockContainer,
                ));

                // Right: Undo + Bold Slanted KICKOFF Trigger
                bot.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(6.0),
                        margin: UiRect::left(Val::Px(4.0)),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                ))
                .with_children(|acts| {
                    acts.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            AHTEN_CARD,
                            ACCENT_GOLD,
                            AHTEN_BORDER,
                        ))),
                        Node {
                            display: Display::None,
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
                            hover_fill: ACCENT_GOLD,
                            base_border: AHTEN_BORDER,
                            hover_border: PAPER_BG,
                        },
                        UndoBtn,
                    ))
                    .with_child((
                        Text::new("UNDO"),
                        txt(&fonts.bold, 11.5),
                        TextColor(AHTEN_INK),
                    ));

                    acts.spawn((
                        Button,
                        MaterialNode(
                            ui_mats.add(strike_btn_material(CTA_BG, ACCENT_GOLD, PAPER_BG)),
                        ),
                        Node {
                            width: Val::Px(156.0),
                            height: Val::Px(58.0),
                            padding: UiRect::new(
                                Val::Px(14.0),
                                Val::Px(16.0),
                                Val::Px(4.0),
                                Val::Px(8.0),
                            ),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        CommitBtn,
                    ))
                    .with_children(|cb| {
                        cb.spawn((
                            Node {
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            PickingBehavior::IGNORE,
                        ))
                        .with_children(|col| {
                            col.spawn((
                                Node {
                                    display: Display::None,
                                    ..default()
                                },
                                CommitBtnLead,
                            ));
                            col.spawn((
                                Text::new("KICKOFF!"),
                                txt(&fonts.display, 23.0),
                                TextColor(CTA_TEXT),
                                CommitBtnText,
                            ));
                        });
                    });
                });
            });
        });

    // === 4A. UNBOXED SLASH ABILITY CUT-IN ===
    commands
        .spawn((
            ImageNode::new(pixel_assets.slash_cyan_plate.clone()),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(84.0),
                left: Val::Px(18.0),
                width: Val::Px(332.0),
                height: Val::Px(86.0),
                display: Display::None,
                padding: UiRect::new(Val::Px(26.0), Val::Px(34.0), Val::Px(8.0), Val::Px(10.0)),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                ..default()
            },
            ZIndex(42),
            PickingBehavior::IGNORE,
            CutInOverlayRoot,
        ))
        .with_children(|card| {
            card.spawn((
                ImageNode::new(pixel_assets.striker_bust_hd(os_core::StrikerId::Juliette)),
                Node {
                    width: Val::Px(82.0),
                    height: Val::Px(82.0),
                    margin: UiRect::top(Val::Px(-20.0)),
                    ..default()
                },
                PickingBehavior::IGNORE,
                CutInPortraitImg,
            ));

            card.spawn((
                ImageNode::new(pixel_assets.cat_strike_icon.clone()),
                Node {
                    width: Val::Px(26.0),
                    height: Val::Px(26.0),
                    ..default()
                },
                PickingBehavior::IGNORE,
                CutInCategoryImg,
            ));

            card.spawn((
                Text::new("FLAME FLURRY"),
                txt(&fonts.display, 18.5),
                TextColor(AHTEN_INK),
                PickingBehavior::IGNORE,
                CutInMoveText,
            ));
        });

    // === 4B. UNBOXED VISUAL-ONLY KO SLASH STINGER (UPPER RIGHT) ===
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(84.0),
                right: Val::Px(18.0),
                display: Display::None,
                align_items: AlignItems::Center,
                ..default()
            },
            ZIndex(43),
            PickingBehavior::IGNORE,
            KoSplashRoot,
        ))
        .with_children(|wrap| {
            wrap.spawn((
                ImageNode::new(pixel_assets.slash_crimson_plate.clone()),
                Node {
                    width: Val::Px(256.0),
                    height: Val::Px(74.0),
                    padding: UiRect::new(
                        Val::Px(28.0),
                        Val::Px(28.0),
                        Val::Px(6.0),
                        Val::Px(8.0),
                    ),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: Val::Px(10.0),
                    ..default()
                },
                PickingBehavior::IGNORE,
                KoSplashCard,
            ))
            .with_children(|pill| {
                // Attacker Unboxed HD Bust + Assister Cameo
                pill.spawn((
                    Node {
                        width: Val::Px(58.0),
                        height: Val::Px(58.0),
                        margin: UiRect::top(Val::Px(-12.0)),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                ))
                .with_children(|atk| {
                    atk.spawn((
                        ImageNode::new(pixel_assets.striker_bust_hd(os_core::StrikerId::Juliette)),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                        KoSplashAttackerImg,
                    ));
                    atk.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            right: Val::Px(-8.0),
                            bottom: Val::Px(-4.0),
                            width: Val::Px(28.0),
                            height: Val::Px(28.0),
                            display: Display::None,
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                        KoSplashAssistFrame,
                    ))
                    .with_child((
                        ImageNode::new(pixel_assets.striker_bust_hd(os_core::StrikerId::Estelle)),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                        KoSplashAssistImg,
                    ));
                });

                // Center Illustrated KO Burst Emblem
                pill.spawn((
                    ImageNode::new(pixel_assets.ko_burst_icon.clone()),
                    Node {
                        width: Val::Px(34.0),
                        height: Val::Px(34.0),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                ));

                // Victim Unboxed Bust (Dimmed + Corner KO Stamp)
                pill.spawn((
                    Node {
                        width: Val::Px(54.0),
                        height: Val::Px(54.0),
                        margin: UiRect::top(Val::Px(-10.0)),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                ))
                .with_children(|vic| {
                    vic.spawn((
                        ImageNode::new(pixel_assets.striker_bust_hd(os_core::StrikerId::X))
                            .with_color(Color::srgba(0.55, 0.28, 0.34, 0.88)),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                        KoSplashVictimImg,
                    ));
                    vic.spawn((
                        ImageNode::new(pixel_assets.ko_burst_icon.clone()),
                        Node {
                            position_type: PositionType::Absolute,
                            right: Val::Px(-4.0),
                            bottom: Val::Px(-4.0),
                            width: Val::Px(18.0),
                            height: Val::Px(18.0),
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                    ));
                });
            });
        });

    // === 4C. UNBOXED ANIME SLASH GOAL STINGER ===
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(28.0),
                width: Val::Percent(100.0),
                display: Display::None,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            ZIndex(44),
            PickingBehavior::IGNORE,
            GoalSplashRoot,
        ))
        .with_children(|wrap| {
            wrap.spawn((
                ImageNode::new(pixel_assets.slash_cyan_plate.clone()),
                Node {
                    width: Val::Px(540.0),
                    height: Val::Px(122.0),
                    padding: UiRect::new(
                        Val::Px(42.0),
                        Val::Px(54.0),
                        Val::Px(12.0),
                        Val::Px(14.0),
                    ),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: Val::Px(14.0),
                    ..default()
                },
                PickingBehavior::IGNORE,
                GoalSplashCard,
            ))
            .with_children(|card| {
                // Scorer Oversized Unboxed Bust + Assister Cameo
                card.spawn((
                    Node {
                        width: Val::Px(116.0),
                        height: Val::Px(116.0),
                        margin: UiRect::top(Val::Px(-32.0)),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                ))
                .with_children(|pf| {
                    pf.spawn((
                        ImageNode::new(pixel_assets.striker_bust_hd(os_core::StrikerId::Juliette)),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                        GoalSplashPortraitImg,
                    ));
                    pf.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            right: Val::Px(-8.0),
                            bottom: Val::Px(-2.0),
                            width: Val::Px(44.0),
                            height: Val::Px(44.0),
                            display: Display::None,
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                        GoalSplashAssistFrame,
                    ))
                    .with_child((
                        ImageNode::new(pixel_assets.striker_bust_hd(os_core::StrikerId::Estelle)),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                        GoalSplashAssistImg,
                    ));
                });

                // Center Emblem + Goal Headline + Scorer Name
                card.spawn(Node {
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|mid| {
                    mid.spawn((
                        ImageNode::new(pixel_assets.goal_crest_icon.clone()),
                        Node {
                            width: Val::Px(36.0),
                            height: Val::Px(36.0),
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                    ));
                    mid.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(1.0),
                        ..default()
                    })
                    .with_children(|col| {
                        col.spawn((
                            Text::new("GOAL!"),
                            txt(&fonts.display, 32.0),
                            TextColor(ACCENT_CLUB),
                            PickingBehavior::IGNORE,
                            GoalSplashHeadlineText,
                        ));
                        col.spawn((
                            Text::new("JULIETTE"),
                            txt(&fonts.bold, 15.0),
                            TextColor(AHTEN_INK),
                            PickingBehavior::IGNORE,
                            GoalSplashScorerText,
                        ));
                    });
                });

                // Unboxed Broadcast Score Directly Over Slash Wing
                card.spawn((
                    Text::new("1  -  0"),
                    txt(&fonts.display, 34.0),
                    TextColor(ACCENT_GOLD),
                    PickingBehavior::IGNORE,
                    GoalSplashScoreText,
                ));
            });
        });

    // === 5. CLUB HUB 3-TAB BROADCAST MODAL ===
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            display: Display::None,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        ZIndex(55),
        BackgroundColor(Color::srgba(0.03, 0.05, 0.11, 0.72)),
        SetupModalRoot,
    ));

    // === 6. AWAKENING / SIGNATURE MOVE DRAFT MODAL ===
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            display: Display::None,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        ZIndex(50),
        BackgroundColor(Color::srgba(0.03, 0.05, 0.11, 0.72)),
        DraftModalRoot,
    ));

    // === 7. TAB MATCH STAT SHEET OVERLAY ===
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            display: Display::None,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        ZIndex(58),
        BackgroundColor(Color::srgba(0.03, 0.05, 0.11, 0.68)),
        ScoreboardModalRoot,
    ));

    // Unused legacy node retained hidden so queries remain trivial
    commands.spawn((
        Node {
            display: Display::None,
            ..default()
        },
        PointTacticBannerRoot,
    ))
    .with_child((Text::new(""), txt(&fonts.bold, 10.0), PointTacticBannerText));
}

pub(super) fn spawn_striker_chip(
    parent: &mut ChildBuilder,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    _ui_mats: &mut Assets<PersonaUiMaterial>,
    ms: &os_core::MatchState,
    team: TeamSide,
    role: RoleSlot,
) {
    let st = ms.arena.striker(team, role);
    let is_left = team == TeamSide::Player;
    let team_accent = if is_left { ACCENT_CLUB } else { ACCENT_RIVAL };
    let wing_plate = if is_left {
        pixel_assets.wing_left_plate.clone()
    } else {
        pixel_assets.wing_right_plate.clone()
    };

    parent
        .spawn((
            Button,
            ImageNode::new(wing_plate),
            Node {
                width: Val::Px(126.0),
                height: Val::Px(52.0),
                margin: UiRect::top(Val::Px(6.0)),
                padding: UiRect::new(
                    Val::Px(if is_left { 14.0 } else { 9.0 }),
                    Val::Px(if is_left { 9.0 } else { 14.0 }),
                    Val::Px(6.0),
                    Val::Px(6.0),
                ),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: Val::Px(5.0),
                ..default()
            },
            UiHoverTint {
                base: Color::WHITE,
                hover: Color::srgb(1.12, 1.12, 1.18),
            },
            RosterTargetBtn { team, role },
        ))
        .with_children(|chip| {
            let spawn_portrait = |p: &mut ChildBuilder| {
                p.spawn((
                    Node {
                        width: Val::Px(42.0),
                        height: Val::Px(44.0),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                ))
                .with_children(|pf| {
                    pf.spawn((
                        ImageNode::new(pixel_assets.striker_bust_hd(st.id)),
                        Node {
                            width: Val::Px(44.0),
                            height: Val::Px(44.0),
                            margin: UiRect::top(Val::Px(-10.0)),
                            ..default()
                        },
                        SlotPortraitImg { team, role },
                    ));

                    // Role Corner Emblem
                    pf.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            bottom: Val::Px(0.0),
                            left: if is_left { Val::Px(-2.0) } else { Val::Auto },
                            right: if is_left { Val::Auto } else { Val::Px(-2.0) },
                            width: Val::Px(14.0),
                            height: Val::Px(14.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.03, 0.05, 0.10, 0.88)),
                    ))
                    .with_child((
                        ImageNode::new(pixel_assets.role_icon(role)),
                        Node {
                            width: Val::Px(12.0),
                            height: Val::Px(12.0),
                            ..default()
                        },
                    ));

                    // Direct KO Countdown Scrim
                    pf.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            top: Val::Px(-4.0),
                            width: Val::Px(46.0),
                            height: Val::Px(46.0),
                            display: Display::None,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.07, 0.02, 0.04, 0.82)),
                        SlotKoOverlay { team, role },
                    ))
                    .with_child((
                        Text::new("20"),
                        txt(&fonts.display, 18.0),
                        TextColor(Color::srgb(1.0, 0.34, 0.46)),
                        SlotKoTimerText { team, role },
                    ));
                });
            };

            let spawn_bars = |p: &mut ChildBuilder| {
                p.spawn(Node {
                    width: Val::Px(58.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(3.5),
                    ..default()
                })
                .with_children(|col| {
                    col.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: if is_left {
                            JustifyContent::SpaceBetween
                        } else {
                            JustifyContent::FlexEnd
                        },
                        column_gap: Val::Px(3.0),
                        ..default()
                    })
                    .with_children(|top_row| {
                        top_row.spawn((
                            Text::new(st.name.to_uppercase()),
                            txt(&fonts.display, 10.0),
                            TextColor(AHTEN_INK),
                            SlotNameText { team, role },
                        ));
                        top_row.spawn((
                            ImageNode::new(pixel_assets.cat_strike_icon.clone()),
                            Node {
                                width: Val::Px(12.0),
                                height: Val::Px(12.0),
                                display: Display::None,
                                ..default()
                            },
                            SlotCastIcon { team, role },
                        ));
                    });

                    // Chunky Unboxed Primary Stagger Bar
                    col.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(7.5),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(AHTEN_TRACK),
                    ))
                    .with_child((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(team_accent),
                        SlotStaggerFill { team, role },
                    ));

                    // Secondary Stamina Bar
                    col.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(3.5),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(AHTEN_TRACK),
                    ))
                    .with_child((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(ACCENT_EMERALD),
                        SlotStaminaFill { team, role },
                    ));
                });
            };

            if is_left {
                spawn_portrait(chip);
                spawn_bars(chip);
            } else {
                spawn_bars(chip);
                spawn_portrait(chip);
            }
        });
}

