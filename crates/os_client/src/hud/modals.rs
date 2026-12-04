#[allow(unused_imports)]
use super::*;

pub fn sync_draft_modal(
    mut commands: Commands,
    mut match_res: ResMut<MatchResource>,
    fonts: Res<UiFonts>,
    pixel_assets: Res<PixelArtAssets>,
    mut ui_mats: ResMut<Assets<PersonaUiMaterial>>,
    mut modal_q: Query<(Entity, Option<&Children>, &mut Node), With<DraftModalRoot>>,
) {
    if match_res.app_screen != crate::state::AppScreen::LiveMatch {
        if let Ok((_, _, mut root_node)) = modal_q.get_single_mut() {
            root_node.display = Display::None;
        }
        return;
    }
    if !match_res.draft_dirty {
        return;
    }
    match_res.draft_dirty = false;

    let Ok((root_ent, children_opt, mut root_node)) = modal_q.get_single_mut() else {
        return;
    };
    if let Some(children) = children_opt {
        for &c in children.iter() {
            commands.entity(c).despawn_recursive();
        }
    }

    let Some(&prompt) = match_res.draft_queue.front() else {
        root_node.display = Display::None;
        return;
    };
    if !match_res.draft_open {
        root_node.display = Display::None;
        return;
    }
    root_node.display = Display::Flex;

    let prompt_slot = match prompt {
        DraftPrompt::Awakening { slot } | DraftPrompt::Card { slot } => slot,
        DraftPrompt::CoachCard => RoleSlot::Striker,
    };
    let ps = &match_res.club.strikers[prompt_slot.index()];
    let arena_st = match_res.match_state.arena.striker(TeamSide::Player, prompt_slot);
    let portrait = match prompt {
        DraftPrompt::CoachCard => {
            pixel_assets.coach_bust_hd(TeamSide::Player, match_res.club.coach_gender)
        }
        _ => pixel_assets.striker_bust_hd(ps.id),
    };
    let _s_accent = striker_accent_color(ps.id);
    let queue_len = match_res.draft_queue.len();
    let header_col = match prompt {
        DraftPrompt::Awakening { .. } => ACCENT_VIOLET,
        DraftPrompt::Card { .. } => ACCENT_CLUB,
        DraftPrompt::CoachCard => ACCENT_GOLD,
    };

    commands.entity(root_ent).with_children(|bg| {
        bg.spawn((
            MaterialNode(ui_mats.add(modal_shell_material(AHTEN_SHELL, header_col, 68.0))),
            Node {
                width: Val::Px(890.0),
                padding: UiRect::new(Val::Px(26.0), Val::Px(26.0), Val::Px(14.0), Val::Px(22.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(16.0),
                ..default()
            },
        ))
        .with_children(|panel| {
            panel
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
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
                            ImageNode::new(portrait),
                            Node {
                                width: Val::Px(66.0),
                                height: Val::Px(66.0),
                                margin: UiRect::top(Val::Px(-12.0)),
                                ..default()
                            },
                        ));
                        let sname = os_core::striker_template(ps.id).name.to_uppercase();
                        let title = match prompt {
                            DraftPrompt::Awakening { .. } => format!("{} · AWAKENING", sname),
                            DraftPrompt::Card { .. } => format!("{} · MOVE DRAFT", sname),
                            DraftPrompt::CoachCard => "COACH · MILESTONE TACTIC".to_string(),
                        };
                        left.spawn((
                            Text::new(title),
                            txt(&fonts.display, 21.0),
                            TextColor(AHTEN_INK),
                        ));
                    });

                    // Visual Draft Pick Pips
                    hdr.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(5.0),
                        ..default()
                    })
                    .with_children(|pips| {
                        for _ in 0..queue_len.min(6) {
                            pips.spawn((
                                Node {
                                    width: Val::Px(10.0),
                                    height: Val::Px(10.0),
                                    border: UiRect::all(Val::Px(1.5)),
                                    ..default()
                                },
                                BackgroundColor(ACCENT_GOLD),
                                BorderColor(AHTEN_SHELL),
                            ));
                        }
                    });
                });

            panel
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(16.0),
                    padding: UiRect::top(Val::Px(4.0)),
                    ..default()
                })
                .with_children(|row| match prompt {
                    DraftPrompt::Awakening { .. } => {
                        for (idx, &aid) in match_res.awakening_choices.iter().enumerate() {
                            let def = awakening_def(aid);
                            row.spawn((
                                Button,
                                ImageNode::new(pixel_assets.card_violet_plate.clone()),
                                Node {
                                    width: Val::Px(242.0),
                                    height: Val::Px(326.0),
                                    padding: UiRect::new(
                                        Val::Px(22.0),
                                        Val::Px(22.0),
                                        Val::Px(6.0),
                                        Val::Px(16.0),
                                    ),
                                    flex_direction: FlexDirection::Column,
                                    justify_content: JustifyContent::SpaceBetween,
                                    ..default()
                                },
                                UiHoverTint {
                                    base: Color::WHITE,
                                    hover: Color::srgb(1.12, 1.10, 1.04),
                                },
                                DraftChoiceBtn(idx),
                            ))
                            .with_children(|c| {
                                c.spawn(Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(22.0),
                                    align_items: AlignItems::Center,
                                    ..default()
                                })
                                .with_child((
                                    Text::new(def.badge.to_uppercase()),
                                    txt(&fonts.display, 10.0),
                                    TextColor(PAPER_BG),
                                ));

                                c.spawn(Node {
                                    width: Val::Percent(100.0),
                                    flex_grow: 1.0,
                                    padding: UiRect::vertical(Val::Px(14.0)),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::SpaceEvenly,
                                    ..default()
                                })
                                .with_children(|body| {
                                    body.spawn((
                                        ImageNode::new(pixel_assets.cat_coach_icon.clone()),
                                        Node {
                                            width: Val::Px(56.0),
                                            height: Val::Px(56.0),
                                            ..default()
                                        },
                                    ));
                                    body.spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(6.0),
                                        ..default()
                                    })
                                    .with_children(|mid| {
                                        mid.spawn((
                                            Text::new(def.name.to_uppercase()),
                                            txt(&fonts.display, 18.5),
                                            TextColor(AHTEN_INK),
                                        ));
                                        mid.spawn((
                                            Text::new(def.summary),
                                            txt(&fonts.regular, 11.5),
                                            TextColor(AHTEN_INK_SOFT),
                                        ));
                                    });
                                });

                                c.spawn(Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(28.0),
                                    align_items: AlignItems::Center,
                                    ..default()
                                })
                                .with_child((
                                    Text::new("AWAKENING"),
                                    txt(&fonts.display, 10.5),
                                    TextColor(ACCENT_GOLD),
                                ));
                            });
                        }
                    }
                    DraftPrompt::CoachCard => {
                        for (idx, &cid) in match_res.coach_card_choices.iter().enumerate() {
                            let def = card_def(cid, CardOwner::Manager);
                            row.spawn((
                                Button,
                                ImageNode::new(pixel_assets.card_violet_plate.clone()),
                                Node {
                                    width: Val::Px(242.0),
                                    height: Val::Px(326.0),
                                    padding: UiRect::new(
                                        Val::Px(22.0),
                                        Val::Px(22.0),
                                        Val::Px(6.0),
                                        Val::Px(16.0),
                                    ),
                                    flex_direction: FlexDirection::Column,
                                    justify_content: JustifyContent::SpaceBetween,
                                    ..default()
                                },
                                UiHoverTint {
                                    base: Color::WHITE,
                                    hover: Color::srgb(1.12, 1.10, 1.04),
                                },
                                DraftChoiceBtn(idx),
                            ))
                            .with_children(|c| {
                                c.spawn(Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(22.0),
                                    align_items: AlignItems::Center,
                                    ..default()
                                })
                                .with_child((
                                    Text::new("COACH TACTIC"),
                                    txt(&fonts.display, 10.0),
                                    TextColor(PAPER_BG),
                                ));

                                c.spawn(Node {
                                    width: Val::Percent(100.0),
                                    flex_grow: 1.0,
                                    padding: UiRect::vertical(Val::Px(14.0)),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::SpaceEvenly,
                                    ..default()
                                })
                                .with_children(|body| {
                                    body.spawn((
                                        ImageNode::new(pixel_assets.cat_coach_icon.clone()),
                                        Node {
                                            width: Val::Px(56.0),
                                            height: Val::Px(56.0),
                                            ..default()
                                        },
                                    ));
                                    body.spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(6.0),
                                        ..default()
                                    })
                                    .with_children(|mid| {
                                        mid.spawn((
                                            Text::new(def.name.to_uppercase()),
                                            txt(&fonts.display, 18.5),
                                            TextColor(AHTEN_INK),
                                        ));
                                        mid.spawn((
                                            Text::new(clean_card_summary(&def, None)),
                                            txt(&fonts.regular, 11.5),
                                            TextColor(AHTEN_INK_SOFT),
                                        ));
                                    });
                                });

                                c.spawn(Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(28.0),
                                    align_items: AlignItems::Center,
                                    ..default()
                                })
                                .with_child((
                                    Text::new("PLAYBOOK"),
                                    txt(&fonts.display, 10.5),
                                    TextColor(ACCENT_GOLD),
                                ));
                            });
                        }
                    }
                    DraftPrompt::Card { slot } => {
                        let tiers = striker_unlock_tiers(ps.id);
                        let mut deck_tags = Vec::new();
                        if match_res.season_run.is_some() {
                            for &dc in &ps.deck {
                                let ddef = card_def(dc, CardOwner::Striker(slot));
                                if ddef.origin == os_core::CardOrigin::Signature {
                                    for t in ddef.tags {
                                        if !deck_tags.contains(&t) {
                                            deck_tags.push(t);
                                        }
                                    }
                                }
                            }
                        }
                        for (idx, &cid) in match_res.card_choices.iter().enumerate() {
                            let def = card_def(cid, CardOwner::Striker(slot));
                            let tier = tiers
                                .iter()
                                .find(|(_, tc)| *tc == cid)
                                .map(|(lvl, _)| *lvl)
                                .unwrap_or(1);
                            let has_synergy = match_res.season_run.is_some()
                                && def.tags.iter().any(|t| deck_tags.contains(t));
                            let tags: Vec<&str> = def.tags.iter().take(2).map(|t| t.label()).collect();

                            row.spawn((
                                Button,
                                ImageNode::new(pixel_assets.card_cyan_plate.clone()),
                                Node {
                                    width: Val::Px(242.0),
                                    height: Val::Px(326.0),
                                    padding: UiRect::new(
                                        Val::Px(22.0),
                                        Val::Px(22.0),
                                        Val::Px(6.0),
                                        Val::Px(16.0),
                                    ),
                                    flex_direction: FlexDirection::Column,
                                    justify_content: JustifyContent::SpaceBetween,
                                    ..default()
                                },
                                UiHoverTint {
                                    base: Color::WHITE,
                                    hover: Color::srgb(1.12, 1.10, 1.04),
                                },
                                DraftChoiceBtn(idx),
                            ))
                            .with_children(|c| {
                                c.spawn(Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(22.0),
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::SpaceBetween,
                                    ..default()
                                })
                                .with_children(|hdr| {
                                    hdr.spawn((
                                        Text::new(tags.join(" · ").to_uppercase()),
                                        txt(&fonts.display, 9.5),
                                        TextColor(DARK_TEXT),
                                    ));
                                    hdr.spawn(Node {
                                        flex_direction: FlexDirection::Row,
                                        column_gap: Val::Px(3.0),
                                        ..default()
                                    })
                                    .with_children(|stars| {
                                        for _ in 0..tier.min(3) {
                                            stars.spawn((
                                                Node {
                                                    width: Val::Px(7.0),
                                                    height: Val::Px(7.0),
                                                    ..default()
                                                },
                                                BackgroundColor(ACCENT_GOLD),
                                            ));
                                        }
                                    });
                                });

                                c.spawn(Node {
                                    width: Val::Percent(100.0),
                                    flex_grow: 1.0,
                                    padding: UiRect::vertical(Val::Px(14.0)),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::SpaceEvenly,
                                    ..default()
                                })
                                .with_children(|body| {
                                    body.spawn((
                                        ImageNode::new(
                                            pixel_assets.card_category_icon(def.category, false),
                                        ),
                                        Node {
                                            width: Val::Px(56.0),
                                            height: Val::Px(56.0),
                                            ..default()
                                        },
                                    ));
                                    body.spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(6.0),
                                        ..default()
                                    })
                                    .with_children(|mid| {
                                        mid.spawn((
                                            Text::new(def.name.to_uppercase()),
                                            txt(&fonts.display, 18.5),
                                            TextColor(AHTEN_INK),
                                        ));
                                        mid.spawn((
                                            Text::new(clean_card_summary(&def, Some(arena_st))),
                                            txt(&fonts.regular, 11.5),
                                            TextColor(AHTEN_INK_SOFT),
                                        ));
                                    });
                                });

                                c.spawn(Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(28.0),
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::SpaceBetween,
                                    ..default()
                                })
                                .with_children(|bot| {
                                    bot.spawn(Node {
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(4.0),
                                        ..default()
                                    })
                                    .with_children(|cost| {
                                        cost.spawn((
                                            ImageNode::new(pixel_assets.stamina_bolt_icon.clone()),
                                            Node {
                                                width: Val::Px(14.0),
                                                height: Val::Px(14.0),
                                                ..default()
                                            },
                                        ));
                                        cost.spawn((
                                            Text::new(format!("{:.0}", def.stamina_cost)),
                                            txt(&fonts.display, 12.0),
                                            TextColor(ACCENT_EMERALD),
                                        ));
                                    });
                                    if def.draw_on_play > 0 {
                                        bot.spawn((
                                            Text::new(format!("+{} DRAW", def.draw_on_play)),
                                            txt(&fonts.display, 11.0),
                                            TextColor(ACCENT_CLUB),
                                        ));
                                    } else if has_synergy {
                                        bot.spawn((
                                            Text::new("HYBRID SYNERGY"),
                                            txt(&fonts.display, 10.5),
                                            TextColor(ACCENT_GOLD),
                                        ));
                                    }
                                });
                            });
                        }
                    }
                });

            panel
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(12.0),
                    ..default()
                })
                .with_children(|acts| {
                    let rerolls_left = match_res
                        .season_run
                        .as_ref()
                        .map(|r| r.draft_rerolls_remaining)
                        .unwrap_or(0);
                    if rerolls_left > 0 && matches!(prompt, DraftPrompt::Card { .. }) {
                        acts.spawn((
                            Button,
                            MaterialNode(ui_mats.add(strike_btn_material(
                                AHTEN_CARD,
                                ACCENT_GOLD,
                                ACCENT_GOLD,
                            ))),
                            Node {
                                padding: UiRect::new(
                                    Val::Px(18.0),
                                    Val::Px(20.0),
                                    Val::Px(6.0),
                                    Val::Px(8.0),
                                ),
                                ..default()
                            },
                            UiHoverMat {
                                base_fill: AHTEN_CARD,
                                hover_fill: ACCENT_GOLD,
                                base_border: ACCENT_GOLD,
                                hover_border: PAPER_BG,
                            },
                            RerollDraftBtn,
                        ))
                        .with_child((
                            Text::new(format!("REROLL ({})", rerolls_left)),
                            txt(&fonts.display, 14.0),
                            TextColor(ACCENT_GOLD),
                        ));
                    }

                    acts.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            AHTEN_CARD,
                            AHTEN_BORDER,
                            AHTEN_BORDER,
                        ))),
                        Node {
                            padding: UiRect::new(
                                Val::Px(18.0),
                                Val::Px(20.0),
                                Val::Px(6.0),
                                Val::Px(8.0),
                            ),
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: AHTEN_CARD,
                            hover_fill: AHTEN_CARD_HOVER,
                            base_border: AHTEN_BORDER,
                            hover_border: AHTEN_INK,
                        },
                        SkipDraftBtn,
                    ))
                    .with_child((
                        Text::new("SKIP"),
                        txt(&fonts.display, 14.0),
                        TextColor(AHTEN_INK_SOFT),
                    ));

                    acts.spawn((
                        Button,
                        MaterialNode(
                            ui_mats.add(strike_btn_material(CTA_BG, ACCENT_GOLD, AHTEN_BORDER)),
                        ),
                        Node {
                            padding: UiRect::new(
                                Val::Px(20.0),
                                Val::Px(22.0),
                                Val::Px(6.0),
                                Val::Px(8.0),
                            ),
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: CTA_BG,
                            hover_fill: ACCENT_GOLD,
                            base_border: AHTEN_BORDER,
                            hover_border: PAPER_BG,
                        },
                        CloseDraftBtn,
                    ))
                    .with_child((
                        Text::new("DONE"),
                        txt(&fonts.display, 14.0),
                        TextColor(CTA_TEXT),
                    ));
                });
        });
    });
}

fn mvp_score(st: &StrikerEntity) -> u32 {
    let c = &st.contribution;
    c.goals * 30
        + c.assists * 18
        + c.saves * 14
        + c.knockouts * 24
        + c.barriers_broken * 12
        + c.player_hits * 3
        + (c.damage_dealt / 120.0) as u32
        + c.core_strikes * 2
}

pub fn sync_scoreboard_modal(
    mut commands: Commands,
    mut match_res: ResMut<MatchResource>,
    fonts: Res<UiFonts>,
    pixel_assets: Res<PixelArtAssets>,
    mut ui_mats: ResMut<Assets<PersonaUiMaterial>>,
    mut modal_q: Query<(Entity, Option<&Children>, &mut Node), With<ScoreboardModalRoot>>,
) {
    if match_res.app_screen != crate::state::AppScreen::LiveMatch {
        if let Ok((_, _, mut root_node)) = modal_q.get_single_mut() {
            root_node.display = Display::None;
        }
        return;
    }
    if !match_res.scoreboard_dirty {
        return;
    }
    match_res.scoreboard_dirty = false;

    let Ok((root_ent, children_opt, mut root_node)) = modal_q.get_single_mut() else {
        return;
    };
    if let Some(children) = children_opt {
        for &c in children.iter() {
            commands.entity(c).despawn_recursive();
        }
    }
    if !match_res.scoreboard_open {
        root_node.display = Display::None;
        return;
    }
    root_node.display = Display::Flex;

    let ms = &match_res.match_state;
    let mvp_target = ms
        .arena
        .strikers
        .iter()
        .max_by_key(|s| mvp_score(s))
        .map(|s| (s.team, s.role, mvp_score(s)))
        .filter(|(_, _, sc)| *sc > 0);

    let phase_label = match &ms.phase {
        MatchPhase::CoachHuddle => "COACH HUDDLE".to_string(),
        MatchPhase::LivePoint { elapsed } => {
            if ms.arena.overtime_active {
                format!("OVERTIME · {:.0}S", elapsed)
            } else {
                format!("LIVE PLAY · {:.0}S", elapsed)
            }
        }
        MatchPhase::GoalCelebration { .. } => "GOAL CELEBRATION".to_string(),
        MatchPhase::MatchOver { winner } => {
            if *winner == TeamSide::Player {
                "FINAL · HOME VICTORY".to_string()
            } else {
                "FINAL · RIVAL VICTORY".to_string()
            }
        }
    };

    let max_dmg = ms
        .arena
        .strikers
        .iter()
        .map(|s| s.contribution.damage_dealt)
        .fold(400.0_f32, f32::max);

    commands.entity(root_ent).with_children(|bg| {
        bg.spawn((
            MaterialNode(ui_mats.add(modal_shell_material(AHTEN_SHELL, ACCENT_CLUB, 0.0))),
            Node {
                width: Val::Px(1080.0),
                padding: UiRect::new(Val::Px(26.0), Val::Px(26.0), Val::Px(18.0), Val::Px(24.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(18.0),
                ..default()
            },
        ))
        .with_children(|sheet| {
            // 1. Broadcast Versus Header (Team SSR vs Scorebug Plate vs Clarion + Close)
            sheet
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn(Node {
                        width: Val::Px(330.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(12.0),
                        ..default()
                    })
                    .with_children(|left| {
                        left.spawn((
                            Text::new(match_res.club.club_name.to_uppercase()),
                            txt(&fonts.display, 23.0),
                            TextColor(ACCENT_CLUB),
                        ));
                        left.spawn((
                            Text::new(phase_label),
                            txt(&fonts.bold, 11.5),
                            TextColor(ACCENT_GOLD),
                        ));
                    });

                    // Center Illustrated Scorebug
                    hdr.spawn((
                        ImageNode::new(pixel_assets.scorebug_plate.clone()),
                        Node {
                            width: Val::Px(300.0),
                            height: Val::Px(60.0),
                            padding: UiRect::axes(Val::Px(24.0), Val::Px(4.0)),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        },
                    ))
                    .with_children(|sc| {
                        sc.spawn((
                            Text::new(format!("{}", ms.arena.player_score)),
                            txt(&fonts.display, 27.0),
                            TextColor(PAPER_BG),
                        ));
                        sc.spawn((
                            Text::new("VS"),
                            txt(&fonts.display, 14.0),
                            TextColor(AHTEN_INK_SOFT),
                        ));
                        sc.spawn((
                            Text::new(format!("{}", ms.arena.opponent_score)),
                            txt(&fonts.display, 27.0),
                            TextColor(PAPER_BG),
                        ));
                    });

                    hdr.spawn(Node {
                        width: Val::Px(330.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::FlexEnd,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(14.0),
                        ..default()
                    })
                    .with_children(|right| {
                        let rival_title = match_res
                            .season_run
                            .as_ref()
                            .map(|r| r.upcoming_rival.club_name.to_uppercase())
                            .unwrap_or_else(|| "CLARION".to_string());
                        right.spawn((
                            Text::new(rival_title),
                            txt(&fonts.display, 23.0),
                            TextColor(ACCENT_RIVAL),
                        ));
                        right
                            .spawn((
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
                                    ..default()
                                },
                                UiHoverMat {
                                    base_fill: AHTEN_CARD,
                                    hover_fill: ACCENT_CLUB,
                                    base_border: AHTEN_BORDER,
                                    hover_border: PAPER_BG,
                                },
                                CloseScoreboardBtn,
                            ))
                            .with_child((
                                Text::new("CLOSE"),
                                txt(&fonts.display, 13.0),
                                TextColor(AHTEN_INK),
                            ));
                    });
                });

            // 2. 3v3 Split Head-to-Head Broadcast Cards (Zero Spreadsheet Grid)
            sheet
                .spawn(Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::top(Val::Px(8.0)),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(18.0),
                    ..default()
                })
                .with_children(|cols| {
                    for (team, accent) in [
                        (TeamSide::Player, ACCENT_CLUB),
                        (TeamSide::Opponent, ACCENT_RIVAL),
                    ] {
                        cols.spawn(Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(12.0),
                            ..default()
                        })
                        .with_children(|col| {
                            for role in RoleSlot::ALL {
                                let st = ms.arena.striker(team, role);
                                let c = &st.contribution;
                                let rating = mvp_score(st);
                                let is_mvp = mvp_target
                                    .is_some_and(|(mt, mr, _)| mt == team && mr == role);
                                let card_fill = if is_mvp {
                                    Color::srgb(0.135, 0.118, 0.072)
                                } else {
                                    AHTEN_CARD
                                };
                                let edge_accent = if is_mvp { ACCENT_GOLD } else { accent };
                                let dmg_ratio = (c.damage_dealt / max_dmg).clamp(0.03, 1.0);

                                col.spawn((
                                    MaterialNode(ui_mats.add(sub_panel_material(
                                        card_fill,
                                        edge_accent,
                                        AHTEN_BORDER,
                                        4.5,
                                    ))),
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Px(112.0),
                                        padding: UiRect::new(
                                            Val::Px(14.0),
                                            Val::Px(16.0),
                                            Val::Px(10.0),
                                            Val::Px(10.0),
                                        ),
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(14.0),
                                        ..default()
                                    },
                                ))
                                .with_children(|card| {
                                    // Unboxed Frame-Breaking Bust + Striker Name & MVP Crown
                                    card.spawn(Node {
                                        width: Val::Px(168.0),
                                        height: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(10.0),
                                        ..default()
                                    })
                                    .with_children(|id| {
                                        id.spawn((
                                            ImageNode::new(pixel_assets.striker_bust_hd(st.id)),
                                            Node {
                                                width: Val::Px(84.0),
                                                height: Val::Px(84.0),
                                                margin: UiRect::top(Val::Px(-12.0)),
                                                ..default()
                                            },
                                        ));
                                        id.spawn(Node {
                                            flex_direction: FlexDirection::Column,
                                            row_gap: Val::Px(3.0),
                                            ..default()
                                        })
                                        .with_children(|meta| {
                                            meta.spawn(Node {
                                                flex_direction: FlexDirection::Row,
                                                align_items: AlignItems::Center,
                                                column_gap: Val::Px(5.0),
                                                ..default()
                                            })
                                            .with_children(|rrow| {
                                                rrow.spawn((
                                                    ImageNode::new(pixel_assets.role_icon(role)),
                                                    Node {
                                                        width: Val::Px(14.0),
                                                        height: Val::Px(14.0),
                                                        ..default()
                                                    },
                                                ));
                                                if is_mvp {
                                                    rrow.spawn((
                                                        ImageNode::new(
                                                            pixel_assets.mvp_crown_icon.clone(),
                                                        ),
                                                        Node {
                                                            width: Val::Px(15.0),
                                                            height: Val::Px(15.0),
                                                            ..default()
                                                        },
                                                    ));
                                                    rrow.spawn((
                                                        Text::new("MVP"),
                                                        txt(&fonts.display, 10.5),
                                                        TextColor(ACCENT_GOLD),
                                                    ));
                                                }
                                            });
                                            meta.spawn((
                                                Text::new(st.name.to_uppercase()),
                                                txt(&fonts.display, 17.5),
                                                TextColor(AHTEN_INK),
                                            ));
                                        });
                                    });

                                    // Right Telemetry: Visual K/G/A Icon Pods + Smooth Impact Bar + Secondary Line
                                    card.spawn(Node {
                                        flex_grow: 1.0,
                                        height: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Column,
                                        justify_content: JustifyContent::SpaceBetween,
                                        ..default()
                                    })
                                    .with_children(|stats| {
                                        // Top Row: Goals / Assists / KOs + Match Score
                                        stats
                                            .spawn(Node {
                                                width: Val::Percent(100.0),
                                                flex_direction: FlexDirection::Row,
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::SpaceBetween,
                                                ..default()
                                            })
                                            .with_children(|top_row| {
                                                top_row
                                                    .spawn(Node {
                                                        flex_direction: FlexDirection::Row,
                                                        align_items: AlignItems::Center,
                                                        column_gap: Val::Px(18.0),
                                                        ..default()
                                                    })
                                                    .with_children(|pods| {
                                                        for (icon, val, active_col) in [
                                                            (
                                                                pixel_assets.goal_crest_icon.clone(),
                                                                c.goals,
                                                                ACCENT_CLUB,
                                                            ),
                                                            (
                                                                pixel_assets.cat_tempo_icon.clone(),
                                                                c.assists,
                                                                ACCENT_EMERALD,
                                                            ),
                                                            (
                                                                pixel_assets.ko_burst_icon.clone(),
                                                                c.knockouts,
                                                                ACCENT_RIVAL,
                                                            ),
                                                        ] {
                                                            pods.spawn(Node {
                                                                flex_direction: FlexDirection::Row,
                                                                align_items: AlignItems::Center,
                                                                column_gap: Val::Px(5.0),
                                                                ..default()
                                                            })
                                                            .with_children(|pod| {
                                                                pod.spawn((
                                                                    ImageNode::new(icon),
                                                                    Node {
                                                                        width: Val::Px(19.0),
                                                                        height: Val::Px(19.0),
                                                                        ..default()
                                                                    },
                                                                ));
                                                                pod.spawn((
                                                                    Text::new(format!("{}", val)),
                                                                    txt(&fonts.display, 20.0),
                                                                    TextColor(if val > 0 {
                                                                        active_col
                                                                    } else {
                                                                        AHTEN_INK_SOFT
                                                                            .with_alpha(0.55)
                                                                    }),
                                                                ));
                                                            });
                                                        }
                                                    });

                                                top_row.spawn((
                                                    Text::new(format!("{}", rating)),
                                                    txt(&fonts.display, 21.0),
                                                    TextColor(if is_mvp {
                                                        ACCENT_GOLD
                                                    } else {
                                                        AHTEN_INK
                                                    }),
                                                ));
                                            });

                                        // Smooth Damage Impact Gauge
                                        stats.spawn((
                                            MaterialNode(ui_mats.add(stat_gauge_material(
                                                edge_accent,
                                                1.0,
                                                dmg_ratio,
                                            ))),
                                            Node {
                                                width: Val::Percent(100.0),
                                                height: Val::Px(6.0),
                                                ..default()
                                            },
                                        ));

                                        // Bottom Secondary Line
                                        stats
                                            .spawn(Node {
                                                width: Val::Percent(100.0),
                                                flex_direction: FlexDirection::Row,
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::SpaceBetween,
                                                ..default()
                                            })
                                            .with_children(|sec| {
                                                for (lbl, v_nonzero) in [
                                                    (
                                                        format!("{:.0} DMG", c.damage_dealt),
                                                        c.damage_dealt > 0.0,
                                                    ),
                                                    (format!("{} SAVES", c.saves), c.saves > 0),
                                                    (
                                                        format!("{} HITS", c.core_strikes),
                                                        c.core_strikes > 0,
                                                    ),
                                                    (
                                                        format!("{} GATES", c.barriers_broken),
                                                        c.barriers_broken > 0,
                                                    ),
                                                ] {
                                                    sec.spawn((
                                                        Text::new(lbl),
                                                        txt(&fonts.bold, 10.5),
                                                        TextColor(if v_nonzero {
                                                            AHTEN_INK
                                                        } else {
                                                            AHTEN_INK_SOFT.with_alpha(0.55)
                                                        }),
                                                    ));
                                                }
                                            });
                                    });
                                });
                            }
                        });
                    }
                });
        });
    });
}
