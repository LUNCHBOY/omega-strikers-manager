#[allow(unused_imports)]
use super::*;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_hud_topbar(
    match_res: Res<MatchResource>,
    editor: Res<crate::editor::EditorState>,
    mut ui_mats: ResMut<Assets<PersonaUiMaterial>>,
    mut texts: ParamSet<(
        Query<&mut Text, With<ScoreText>>,
        Query<&mut Text, With<PlayerScoreText>>,
        Query<&mut Text, With<OpponentScoreText>>,
        Query<(&mut Text, &mut TextColor), With<CommitBtnText>>,
        Query<(&SpeedBtnText, &mut TextColor)>,
    )>,
    mut nodes: ParamSet<(
        Query<&mut Node, With<CommitBtnLead>>,
        Query<&mut Node, With<UndoBtn>>,
        Query<&mut Node, With<HudTopBarRoot>>,
        Query<&mut Node, With<HudBottomDockRoot>>,
        Query<&mut Node, With<PointTacticBannerRoot>>,
        Query<&mut Node, With<ClubAlertDot>>,
    )>,
    commit_btn_q: Query<&MaterialNode<PersonaUiMaterial>, (With<CommitBtn>, Without<SpeedBtn>)>,
    mut pip_q: Query<(&BarrierPip, &mut ImageNode)>,
    mut speed_btn_q: Query<(
        &SpeedBtn,
        Option<&mut BackgroundColor>,
        Option<&MaterialNode<PersonaUiMaterial>>,
    )>,
) {
    let ms = &match_res.match_state;
    let is_huddle = matches!(ms.phase, MatchPhase::CoachHuddle);

    for mut top_node in &mut nodes.p2() {
        top_node.display = if editor.open {
            Display::None
        } else {
            Display::Flex
        };
    }
    for mut bot_node in &mut nodes.p3() {
        bot_node.display =
            if is_huddle && !match_res.setup_open && !match_res.draft_open && !match_res.scoreboard_open {
                Display::Flex
            } else {
                Display::None
            };
        bot_node.padding = UiRect::axes(Val::Px(12.0), Val::Px(6.0));
    }

    let phase_label = match &ms.phase {
        MatchPhase::CoachHuddle => "HUDDLE".to_string(),
        MatchPhase::LivePoint { elapsed } => {
            let secs = (*elapsed).floor() as u32;
            let mins = secs / 60;
            let rem = secs % 60;
            if ms.arena.overtime_active {
                format!("OT {}:{:02}", mins, rem)
            } else {
                format!("{}:{:02}", mins, rem)
            }
        }
        MatchPhase::GoalCelebration { .. } => "GOAL!".to_string(),
        MatchPhase::MatchOver { winner } => {
            if *winner == TeamSide::Player {
                "WIN".to_string()
            } else {
                "FINAL".to_string()
            }
        }
    };
    for mut t in &mut texts.p0() {
        t.0 = phase_label.clone();
    }
    let p_score_str = format!("{}", ms.arena.player_score);
    for mut t in &mut texts.p1() {
        if t.0 != p_score_str {
            t.0 = p_score_str.clone();
        }
    }
    let o_score_str = format!("{}", ms.arena.opponent_score);
    for mut t in &mut texts.p2() {
        if t.0 != o_score_str {
            t.0 = o_score_str.clone();
        }
    }

    let p_barriers = ms.arena.alive_barriers_count(TeamSide::Player);
    let o_barriers = ms.arena.alive_barriers_count(TeamSide::Opponent);
    for (pip, mut img) in &mut pip_q {
        let (alive, alive_col) = match pip.team {
            TeamSide::Player => (pip.index < p_barriers, Color::srgb(0.68, 0.92, 1.0)),
            TeamSide::Opponent => (pip.index < o_barriers, Color::srgb(1.0, 0.65, 0.75)),
        };
        img.color = if alive {
            alive_col
        } else {
            Color::srgba(0.12, 0.16, 0.25, 0.30)
        };
    }

    let has_club_alert =
        match_res.club.training_points > 0 || match_res.club.draft_picks_available > 0;
    for mut dot in &mut nodes.p5() {
        dot.display = if has_club_alert {
            Display::Flex
        } else {
            Display::None
        };
    }

    for (sb, bg_opt, mat_opt) in &mut speed_btn_q {
        let active = sb.0 == match_res.sim_speed;
        if let Some(mut bg) = bg_opt {
            bg.0 = if active { ACCENT_CLUB } else { Color::NONE };
        }
        if let Some(mat_node) = mat_opt {
            if let Some(mat) = ui_mats.get_mut(&mat_node.0) {
                mat.uniforms.fill_color = col_vec4(if active { ACCENT_CLUB } else { AHTEN_CARD });
                mat.uniforms.accent_color = col_vec4(if active { PAPER_BG } else { ACCENT_CLUB });
            }
        }
    }
    for (st, mut col) in &mut texts.p4() {
        col.0 = if st.0 == match_res.sim_speed {
            PAPER_BG
        } else {
            AHTEN_INK_SOFT
        };
    }

    for mut lead_node in &mut nodes.p0() {
        lead_node.display = Display::None;
    }
    for (mut t, mut col) in &mut texts.p3() {
        if is_huddle {
            t.0 = "KICKOFF!".to_string();
            col.0 = CTA_TEXT;
        } else {
            t.0 = "LIVE".to_string();
            col.0 = AHTEN_INK_SOFT;
        }
    }
    for mat_node in &commit_btn_q {
        if let Some(mat) = ui_mats.get_mut(&mat_node.0) {
            if is_huddle {
                mat.uniforms.fill_color = col_vec4(CTA_BG);
                mat.uniforms.accent_color = col_vec4(ACCENT_GOLD);
                mat.uniforms.border_color = col_vec4(AHTEN_BORDER);
            } else {
                mat.uniforms.fill_color = col_vec4(AHTEN_SURFACE);
                mat.uniforms.accent_color = col_vec4(AHTEN_BORDER);
                mat.uniforms.border_color = col_vec4(AHTEN_BORDER);
            }
        }
    }

    let can_undo = is_huddle && ms.player_coach.queued_card.is_some();
    for mut node in &mut nodes.p1() {
        node.display = if can_undo {
            Display::Flex
        } else {
            Display::None
        };
    }

    for mut node in &mut nodes.p4() {
        node.display = Display::None;
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_ceremony_overlays(
    match_res: Res<MatchResource>,
    editor: Res<crate::editor::EditorState>,
    pixel_assets: Res<PixelArtAssets>,
    vfx_tracker: Res<crate::vfx::VfxTracker>,
    mut overlay_nodes: ParamSet<(
        Query<&mut Node, With<CutInOverlayRoot>>,
        Query<&mut Node, With<KoSplashRoot>>,
        Query<&mut Node, With<KoSplashAssistFrame>>,
        Query<&mut Node, With<GoalSplashRoot>>,
        Query<&mut Node, With<GoalSplashAssistFrame>>,
    )>,
    mut plate_and_portrait_imgs: Query<
        (
            &mut ImageNode,
            Option<&CutInOverlayRoot>,
            Option<&KoSplashCard>,
            Option<&GoalSplashCard>,
            Option<&CutInPortraitImg>,
            Option<&CutInCategoryImg>,
            Option<&KoSplashAttackerImg>,
            Option<&KoSplashAssistImg>,
            Option<&KoSplashVictimImg>,
            Option<&GoalSplashPortraitImg>,
            Option<&GoalSplashAssistImg>,
        ),
        Or<(
            With<CutInOverlayRoot>,
            With<KoSplashCard>,
            With<GoalSplashCard>,
            With<CutInPortraitImg>,
            With<CutInCategoryImg>,
            With<KoSplashAttackerImg>,
            With<KoSplashAssistImg>,
            With<KoSplashVictimImg>,
            With<GoalSplashPortraitImg>,
            With<GoalSplashAssistImg>,
        )>,
    >,
    mut overlay_texts: Query<(
        &mut Text,
        &mut TextColor,
        Option<&CutInMoveText>,
        Option<&GoalSplashHeadlineText>,
        Option<&GoalSplashScorerText>,
        Option<&GoalSplashScoreText>,
    )>,
) {
    let hide_all =
        editor.open || match_res.setup_open || match_res.draft_open || match_res.scoreboard_open;
    let ms = &match_res.match_state;

    let cut_active = vfx_tracker.active_cut_in.as_ref().filter(|_| !hide_all);
    let ko_active = vfx_tracker
        .active_ko_banner
        .as_ref()
        .filter(|_| !hide_all && !matches!(ms.phase, MatchPhase::GoalCelebration { .. }));
    let goal_active = if !hide_all && matches!(ms.phase, MatchPhase::GoalCelebration { .. }) {
        ms.arena.last_goal_info.as_ref()
    } else {
        None
    };

    if let Some(cut) = cut_active {
        let prog = (cut.elapsed / cut.duration.max(0.05)).clamp(0.0, 1.0);
        let slide_in = if prog < 0.12 {
            let k = 1.0 - (prog / 0.12);
            k * k
        } else if prog > 0.84 {
            let k = (prog - 0.84) / 0.16;
            k * k
        } else {
            0.0
        };
        let off_px = 18.0 - slide_in * 360.0;
        let top_px = if cut.team == TeamSide::Opponent && ko_active.is_some() {
            162.0
        } else {
            84.0
        };
        for mut node in &mut overlay_nodes.p0() {
            node.display = Display::Flex;
            node.top = Val::Px(top_px);
            if cut.team == TeamSide::Player {
                node.left = Val::Px(off_px);
                node.right = Val::Auto;
            } else {
                node.left = Val::Auto;
                node.right = Val::Px(off_px);
            }
        }
    } else {
        for mut node in &mut overlay_nodes.p0() {
            node.display = Display::None;
        }
    }

    if let Some(ko) = ko_active {
        for mut node in &mut overlay_nodes.p1() {
            node.display = Display::Flex;
        }
        if ko.info.assister_id.is_some() {
            for mut f in &mut overlay_nodes.p2() {
                f.display = Display::Flex;
            }
        } else {
            for mut f in &mut overlay_nodes.p2() {
                f.display = Display::None;
            }
        }
    } else {
        for mut node in &mut overlay_nodes.p1() {
            node.display = Display::None;
        }
    }

    if let Some(g) = goal_active {
        for mut node in &mut overlay_nodes.p3() {
            node.display = Display::Flex;
        }
        if g.assister_id.is_some() {
            for mut f in &mut overlay_nodes.p4() {
                f.display = Display::Flex;
            }
        } else {
            for mut f in &mut overlay_nodes.p4() {
                f.display = Display::None;
            }
        }
    } else {
        for mut node in &mut overlay_nodes.p3() {
            node.display = Display::None;
        }
    }

    for (mut img, c_root, k_card, g_card, c_port, c_cat, k_atk, k_ast, k_vic, g_port, g_ast) in
        &mut plate_and_portrait_imgs
    {
        if let Some(cut) = cut_active {
            if c_root.is_some() {
                img.image = if cut.team == TeamSide::Player {
                    pixel_assets.slash_cyan_plate.clone()
                } else {
                    pixel_assets.slash_crimson_plate.clone()
                };
            } else if c_port.is_some() {
                img.image = pixel_assets.striker_bust_hd(cut.striker_id);
            } else if c_cat.is_some() {
                img.image = pixel_assets.card_category_icon(cut.category, false);
            }
        }
        if let Some(ko) = ko_active {
            if k_card.is_some() {
                img.image = if ko.info.attacker_team == TeamSide::Player {
                    pixel_assets.slash_cyan_plate.clone()
                } else {
                    pixel_assets.slash_crimson_plate.clone()
                };
            } else if k_atk.is_some() {
                img.image = pixel_assets.striker_bust_hd(ko.info.attacker_id);
            } else if k_ast.is_some() {
                if let Some(ast_id) = ko.info.assister_id {
                    img.image = pixel_assets.striker_bust_hd(ast_id);
                }
            } else if k_vic.is_some() {
                img.image = pixel_assets.striker_bust_hd(ko.info.victim_id);
                img.color = Color::srgba(0.68, 0.34, 0.40, 0.94);
            }
        }
        if let Some(g) = goal_active {
            if g_card.is_some() {
                img.image = if g.scoring_team == TeamSide::Player {
                    pixel_assets.slash_cyan_plate.clone()
                } else {
                    pixel_assets.slash_crimson_plate.clone()
                };
            } else if g_port.is_some() {
                img.image = pixel_assets.striker_bust_hd(g.scorer_id);
            } else if g_ast.is_some() {
                if let Some(ast_id) = g.assister_id {
                    img.image = pixel_assets.striker_bust_hd(ast_id);
                }
            }
        }
    }

    for (mut t, mut c, c_move, g_head, g_scorer, g_score) in &mut overlay_texts {
        if let Some(cut) = cut_active {
            if c_move.is_some() {
                t.0 = cut.move_name.clone();
                c.0 = AHTEN_INK;
            }
        }
        if let Some(g) = goal_active {
            let team_col = if g.scoring_team == TeamSide::Player {
                ACCENT_CLUB
            } else {
                ACCENT_RIVAL
            };
            if g_head.is_some() {
                t.0 = "GOAL!".to_string();
                c.0 = team_col;
            } else if g_scorer.is_some() {
                t.0 = g.scorer_name.to_uppercase();
                c.0 = AHTEN_INK;
            } else if g_score.is_some() {
                t.0 = format!("{}  -  {}", ms.arena.player_score, ms.arena.opponent_score);
                c.0 = ACCENT_GOLD;
            }
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_hud_roster(
    match_res: Res<MatchResource>,
    pixel_assets: Res<PixelArtAssets>,
    mut images: ParamSet<(
        Query<(&SlotPortraitImg, &mut ImageNode)>,
        Query<(&SlotCastIcon, &mut ImageNode, &mut Node)>,
        Query<
            (&RosterTargetBtn, &Interaction, &mut ImageNode),
            (Without<SlotPortraitImg>, Without<SlotCastIcon>),
        >,
    )>,
    mut names: Query<(&SlotNameText, &mut Text, &mut TextColor)>,
    mut ko_overlays: Query<
        (&SlotKoOverlay, &mut Node),
        (Without<SlotStaggerFill>, Without<SlotStaminaFill>, Without<SlotCastIcon>),
    >,
    mut ko_timers: Query<(&SlotKoTimerText, &mut Text), Without<SlotNameText>>,
    mut stagger_bars: Query<
        (&SlotStaggerFill, &mut Node, &mut BackgroundColor),
        (Without<SlotKoOverlay>, Without<SlotStaminaFill>, Without<SlotCastIcon>),
    >,
    mut stamina_bars: Query<
        (&SlotStaminaFill, &mut Node, &mut BackgroundColor),
        (Without<SlotKoOverlay>, Without<SlotStaggerFill>, Without<SlotCastIcon>),
    >,
) {
    let ms = &match_res.match_state;
    let ko_respawn = os_core::read_db(|db| db.physics.ko_respawn_time).max(1.0);

    for (sp, mut img) in &mut images.p0() {
        let st = ms.arena.striker(sp.team, sp.role);
        img.image = pixel_assets.striker_bust_hd(st.id);
        img.color = if st.is_ko() {
            Color::srgba(0.45, 0.24, 0.30, 0.85)
        } else {
            Color::WHITE
        };
    }

    for (sc, mut img, mut node) in &mut images.p1() {
        let st = ms.arena.striker(sc.team, sc.role);
        let active_cid = st
            .windup_card
            .as_ref()
            .map(|w| w.0)
            .or_else(|| st.armed_cards.first().map(|a| a.card_id));
        if let Some(cid) = active_cid {
            let def = card_def(cid, CardOwner::Striker(sc.role));
            img.image = pixel_assets.card_category_icon(def.category, false);
            node.display = Display::Flex;
        } else {
            node.display = Display::None;
        }
    }

    for (sn, mut t, mut col) in &mut names {
        let st = ms.arena.striker(sn.team, sn.role);
        let upper = st.name.to_uppercase();
        if t.0 != upper {
            t.0 = upper;
        }
        col.0 = if st.is_ko() { AHTEN_INK_SOFT } else { AHTEN_INK };
    }

    for (ko_ov, mut node) in &mut ko_overlays {
        let st = ms.arena.striker(ko_ov.team, ko_ov.role);
        node.display = if st.is_ko() {
            Display::Flex
        } else {
            Display::None
        };
    }

    for (kt, mut t) in &mut ko_timers {
        let st = ms.arena.striker(kt.team, kt.role);
        if st.is_ko() {
            let secs = format!("{:.0}", st.ko_timer.ceil().max(1.0));
            if t.0 != secs {
                t.0 = secs;
            }
        }
    }

    for (sf, mut node, mut bg) in &mut stagger_bars {
        let st = ms.arena.striker(sf.team, sf.role);
        if st.is_ko() {
            let pct = (1.0 - st.ko_timer / ko_respawn).clamp(0.0, 1.0) * 100.0;
            node.width = Val::Percent(pct);
            bg.0 = Color::srgba(1.0, 0.25, 0.42, 0.55);
        } else {
            let pct = (st.stagger / st.derived().max_stagger).clamp(0.0, 1.0) * 100.0;
            node.width = Val::Percent(pct);
            bg.0 = if st.has_status(StatusKind::Staggered) {
                ACCENT_RIVAL
            } else if st.guard > 20.0 {
                ACCENT_GOLD
            } else if sf.team == TeamSide::Player {
                ACCENT_CLUB
            } else {
                ACCENT_RIVAL
            };
        }
    }

    for (sb, mut node, mut bg) in &mut stamina_bars {
        let st = ms.arena.striker(sb.team, sb.role);
        if st.is_ko() {
            node.width = Val::Percent(0.0);
        } else {
            let pct = (st.stamina / st.derived().max_stamina.max(1.0)).clamp(0.0, 1.0) * 100.0;
            node.width = Val::Percent(pct);
            bg.0 = if st.stamina < 18.0 {
                Color::srgb(1.0, 0.38, 0.22)
            } else {
                ACCENT_EMERALD
            };
        }
    }

    for (rb, interaction, mut wing_img) in &mut images.p2() {
        let st = ms.arena.striker(rb.team, rb.role);
        let is_casting = !st.armed_cards.is_empty() || st.windup_card.is_some();
        if st.is_ko() {
            wing_img.color = Color::srgba(0.60, 0.36, 0.42, 0.85);
        } else if st.has_status(StatusKind::Staggered) {
            wing_img.color = Color::srgb(1.18, 0.65, 0.65);
        } else if is_casting {
            wing_img.color = Color::srgb(1.18, 1.10, 0.88);
        } else if *interaction == Interaction::None {
            wing_img.color = Color::WHITE;
        }
    }
}

pub(crate) fn clean_card_summary(def: &CardDef, striker: Option<&StrikerEntity>) -> String {
    let raw = def.dynamic_summary(striker);
    raw.strip_prefix("Lv2: ")
        .or_else(|| raw.strip_prefix("Lv3: "))
        .or_else(|| raw.strip_prefix("Coach: "))
        .unwrap_or(&raw)
        .to_string()
}

pub fn sync_hud_feed_and_hand(
    mut commands: Commands,
    mut match_res: ResMut<MatchResource>,
    fonts: Res<UiFonts>,
    pixel_assets: Res<PixelArtAssets>,
    mut ui_mats: ResMut<Assets<PersonaUiMaterial>>,
    focus_box_q: Query<(Entity, Option<&Children>), With<FocusOrdersContainer>>,
    hand_dock_q: Query<(Entity, Option<&Children>), With<HandDockContainer>>,
    mut target_bar_q: Query<(Entity, Option<&Children>, &mut Node), With<TargetSelectorBar>>,
) {
    if !match_res.hand_dirty {
        return;
    }
    match_res.hand_dirty = false;

    let pending_uid = match_res.pending_card_uid;
    let ms = &match_res.match_state;
    let is_huddle = matches!(ms.phase, MatchPhase::CoachHuddle);

    // 1. Contextual Coach Card Target Bar (Option 1 Ahten Light)
    if let Ok((bar_ent, children_opt, mut bar_node)) = target_bar_q.get_single_mut() {
        if let Some(children) = children_opt {
            for &c in children.iter() {
                commands.entity(c).despawn_recursive();
            }
        }
        let pending_card = pending_uid.and_then(|uid| {
            ms.player_coach
                .deck
                .hand
                .iter()
                .find(|c| c.uid == uid)
                .map(|c| c.def())
        });
        if let (true, Some(p_def)) = (is_huddle, pending_card) {
            bar_node.display = Display::Flex;
            commands.entity(bar_ent).with_children(|bar| {
                bar.spawn((
                    Text::new(format!("SELECT TARGET · {}", p_def.name.to_uppercase())),
                    txt(&fonts.display, 14.5),
                    TextColor(AHTEN_INK),
                ));

                for role in RoleSlot::ALL {
                    let tgt = MoveTarget::Striker {
                        team: TeamSide::Opponent,
                        slot: role,
                    };
                    if p_def
                        .target_rule
                        .is_valid_target(TeamSide::Player, p_def.owner, tgt, &ms.arena)
                    {
                        let s = ms.arena.striker(TeamSide::Opponent, role);
                        bar.spawn((
                            Button,
                            Node {
                                padding: UiRect::axes(Val::Px(9.0), Val::Px(4.0)),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(5.0),
                                border: UiRect::all(Val::Px(1.5)),
                                ..default()
                            },
                            BackgroundColor(AHTEN_CARD),
                            BorderColor(ACCENT_RIVAL),
                            UiHoverColors {
                                base_bg: AHTEN_CARD,
                                hover_bg: ACCENT_RIVAL,
                                base_border: ACCENT_RIVAL,
                                hover_border: PAPER_BG,
                            },
                            TargetChoiceBtn(tgt),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                ImageNode::new(pixel_assets.striker_bust_hd(s.id)),
                                Node {
                                    width: Val::Px(26.0),
                                    height: Val::Px(26.0),
                                    ..default()
                                },
                            ));
                            b.spawn((
                                Text::new(s.name.to_uppercase()),
                                txt(&fonts.bold, 11.5),
                                TextColor(AHTEN_INK),
                            ));
                        });
                    }
                }

                for role in RoleSlot::ALL {
                    let tgt = MoveTarget::Striker {
                        team: TeamSide::Player,
                        slot: role,
                    };
                    if p_def
                        .target_rule
                        .is_valid_target(TeamSide::Player, p_def.owner, tgt, &ms.arena)
                    {
                        let s = ms.arena.striker(TeamSide::Player, role);
                        bar.spawn((
                            Button,
                            Node {
                                padding: UiRect::axes(Val::Px(9.0), Val::Px(4.0)),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(5.0),
                                border: UiRect::left(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(AHTEN_CARD),
                            BorderColor(ACCENT_CLUB),
                            UiHoverColors {
                                base_bg: AHTEN_CARD,
                                hover_bg: ACCENT_CLUB,
                                base_border: ACCENT_CLUB,
                                hover_border: PAPER_BG,
                            },
                            TargetChoiceBtn(tgt),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                ImageNode::new(pixel_assets.striker_bust_hd(s.id)),
                                Node {
                                    width: Val::Px(26.0),
                                    height: Val::Px(26.0),
                                    ..default()
                                },
                            ));
                            b.spawn((
                                Text::new(s.name.to_uppercase()),
                                txt(&fonts.bold, 11.5),
                                TextColor(AHTEN_INK),
                            ));
                        });
                    }
                }

                bar.spawn((
                    Button,
                    Node {
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                        ..default()
                    },
                    BackgroundColor(AHTEN_SURFACE),
                    UiHoverColors {
                        base_bg: AHTEN_SURFACE,
                        hover_bg: AHTEN_CARD_HOVER,
                        base_border: Color::NONE,
                        hover_border: Color::NONE,
                    },
                    CancelTargetBtn,
                ))
                .with_child((
                    Text::new("CANCEL"),
                    txt(&fonts.bold, 11.0),
                    TextColor(AHTEN_INK_SOFT),
                ));
            });
        } else {
            bar_node.display = Display::None;
        }
    }

    // 2. Per-Striker Unboxed Squad Focus Strips (No Box-in-Box Borders)
    if let Ok((focus_ent, children_opt)) = focus_box_q.get_single() {
        if let Some(children) = children_opt {
            for &c in children.iter() {
                commands.entity(c).despawn_recursive();
            }
        }
        commands.entity(focus_ent).with_children(|fbox| {
            for role in RoleSlot::ALL {
                let st = ms.arena.striker(TeamSide::Player, role);
                let active_order = st.focus_order;
                fbox.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::new(Val::Px(8.0), Val::Px(6.0), Val::Px(4.0), Val::Px(4.0)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: Val::Px(6.0),
                        border: UiRect::left(Val::Px(3.5)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.055, 0.082, 0.155, 0.88)),
                    BorderColor(striker_accent_color(st.id)),
                ))
                .with_children(|row| {
                    row.spawn(Node {
                        width: Val::Px(110.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(5.0),
                        ..default()
                    })
                    .with_children(|id| {
                        id.spawn((
                            ImageNode::new(pixel_assets.striker_bust_hd(st.id)),
                            Node {
                                width: Val::Px(30.0),
                                height: Val::Px(30.0),
                                margin: UiRect::top(Val::Px(-4.0)),
                                ..default()
                            },
                        ));
                        id.spawn((
                            ImageNode::new(pixel_assets.role_icon(role)),
                            Node {
                                width: Val::Px(13.0),
                                height: Val::Px(13.0),
                                ..default()
                            },
                        ));
                        id.spawn((
                            Text::new(st.name.to_uppercase()),
                            txt(&fonts.display, 10.5),
                            TextColor(AHTEN_INK),
                        ));
                    });

                    row.spawn((
                        Node {
                            flex_grow: 1.0,
                            padding: UiRect::all(Val::Px(2.0)),
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(2.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.03, 0.045, 0.09, 0.85)),
                    ))
                    .with_children(|pills| {
                        for order in FocusOrder::ALL {
                            let is_active = order == active_order;
                            let base_bg = if is_active { ACCENT_CLUB } else { Color::NONE };
                            pills
                                .spawn((
                                    Button,
                                    Node {
                                        flex_grow: 1.0,
                                        flex_basis: Val::Px(0.0),
                                        padding: UiRect::axes(Val::Px(2.0), Val::Px(4.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(base_bg),
                                    UiHoverColors {
                                        base_bg,
                                        hover_bg: if is_active {
                                            ACCENT_CLUB
                                        } else {
                                            AHTEN_CARD_HOVER
                                        },
                                        base_border: Color::NONE,
                                        hover_border: Color::NONE,
                                    },
                                    FocusOrderBtn { slot: role, order },
                                ))
                                .with_child((
                                    Text::new(order.short_badge()),
                                    txt(&fonts.bold, 9.5),
                                    TextColor(if is_active { PAPER_BG } else { AHTEN_INK_SOFT }),
                                ));
                        }
                    });
                });
            }
        });
    }

    // 3. Dark Collectible Coach Tactic Cards
    if let Ok((dock_ent, children_opt)) = hand_dock_q.get_single() {
        if let Some(children) = children_opt {
            for &c in children.iter() {
                commands.entity(c).despawn_recursive();
            }
        }
        commands.entity(dock_ent).with_children(|dock| {
            let stagger_offsets = [-2.0_f32, 2.0, -2.0];
            for (card_idx, inst) in ms.player_coach.deck.hand.iter().enumerate() {
                let def = inst.def();
                let queued_card = ms
                    .player_coach
                    .queued_card
                    .as_ref()
                    .filter(|qa| qa.card_uid == inst.uid);
                let queued = queued_card.is_some();
                let is_pending = pending_uid == Some(inst.uid);
                let playable_res = ms.can_play_coach_card(TeamSide::Player, inst.uid);
                let playable = playable_res.is_ok();

                let plate_handle = if queued || is_pending {
                    pixel_assets.hcard_emerald_plate.clone()
                } else {
                    pixel_assets.hcard_cyan_plate.clone()
                };
                let card_tint = if !is_huddle || (!playable && !queued && !is_pending) {
                    Color::srgba(0.55, 0.60, 0.72, 0.84)
                } else if is_pending {
                    Color::srgb(1.15, 1.08, 0.90)
                } else {
                    Color::WHITE
                };

                let dim_text = !is_huddle || (!playable && !queued && !is_pending);
                let title_col = if dim_text { AHTEN_INK_SOFT } else { AHTEN_INK };
                let body_col = if dim_text {
                    AHTEN_INK_SOFT.with_alpha(0.65)
                } else {
                    AHTEN_INK_SOFT
                };

                let status_badge: Option<(String, Color)> = if is_pending {
                    Some(("SELECT TARGET".to_string(), ACCENT_GOLD))
                } else if let Some(qc) = queued_card {
                    if qc.target == MoveTarget::None {
                        Some(("LOCKED".to_string(), ACCENT_EMERALD))
                    } else {
                        Some((
                            ms.arena.target_label(qc.target).to_uppercase(),
                            ACCENT_EMERALD,
                        ))
                    }
                } else {
                    None
                };

                let top_pop = if is_huddle && (is_pending || queued) {
                    -10.0
                } else {
                    stagger_offsets[card_idx % stagger_offsets.len()]
                };
                let header_text_col = DARK_TEXT;

                dock.spawn((
                    Button,
                    ImageNode::new(plate_handle).with_color(card_tint),
                    Node {
                        width: Val::Px(194.0),
                        height: Val::Px(154.0),
                        margin: UiRect::top(Val::Px(top_pop)),
                        padding: UiRect::new(
                            Val::Px(16.0),
                            Val::Px(16.0),
                            Val::Px(5.0),
                            Val::Px(14.0),
                        ),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    },
                    HandCardBtn {
                        card_uid: inst.uid,
                        playable: is_huddle && playable,
                        queued,
                        base_fill: card_tint,
                        base_border: AHTEN_BORDER,
                        base_shadow: SHADOW_INK,
                    },
                ))
                .with_children(|card| {
                    card.spawn(Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(20.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    })
                    .with_children(|hl| {
                        hl.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(5.0),
                            ..default()
                        })
                        .with_children(|left| {
                            left.spawn((
                                ImageNode::new(pixel_assets.card_category_icon(def.category, true)),
                                Node {
                                    width: Val::Px(16.0),
                                    height: Val::Px(16.0),
                                    ..default()
                                },
                            ));
                            left.spawn((
                                Text::new("TACTIC"),
                                txt(&fonts.display, 9.5),
                                TextColor(header_text_col),
                            ));
                        });
                        if let Some((badge_txt, badge_col)) = &status_badge {
                            hl.spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(6.0), Val::Px(1.5)),
                                    ..default()
                                },
                                BackgroundColor(AHTEN_SHELL),
                            ))
                            .with_child((
                                Text::new(badge_txt.clone()),
                                txt(&fonts.bold, 8.5),
                                TextColor(*badge_col),
                            ));
                        }
                    });

                    card.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        padding: UiRect::top(Val::Px(12.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|mid| {
                        mid.spawn((
                            Text::new(def.name.to_uppercase()),
                            txt(&fonts.display, 14.5),
                            TextColor(title_col),
                        ));
                        mid.spawn((
                            Text::new(clean_card_summary(&def, None)),
                            txt(&fonts.regular, 10.5),
                            TextColor(body_col),
                        ));
                    });
                });
            }
        });
    }
}

