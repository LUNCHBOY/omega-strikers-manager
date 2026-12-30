use bevy::prelude::*;
use bevy_egui::EguiContexts;
use os_core::{MatchPhase, MoveTarget, RoleSlot, TargetRule, TeamSide, ARENA_HALF_H, ARENA_HALF_W};

use crate::arena_view::{PitchViewport, HUD_BOTTOM_DOCK_H, HUD_TOPBAR_H};
use crate::editor::EditorState;
use crate::hud::{
    BuyShopCoachCardBtn, BuyShopCutBasicBtn, BuyShopRelicBtn, BuyShopUpgradeCardBtn,
    CancelTargetBtn, CloseDraftBtn, CloseScoreboardBtn, CloseSetupBtn, ClubHubTabBtn,
    CoachEmoteBtn, CommitBtn, CycleSlotStrikerBtn, CycleWeek1StarterBtn, DeckAddCardBtn,
    DeckRemoveCardBtn, DeckSelectSlotBtn, DraftChoiceBtn, FocusOrderBtn, HandCardBtn, NextMatchBtn,
    OpenDraftBtn, OpenEditorBtn, OpenSetupBtn, PlayScheduleCardBtn, RematchBtn, RerollDraftBtn,
    RosterTargetBtn, SelectArchetypeBtn, SelectScheduleCardBtn, SelectScheduleTargetBtn,
    ShopSelectSlotBtn, SkipDraftBtn, SpeedBtn, StartNewSeasonBtn, SwapMatchupBtn, SwapRoleSlotBtn,
    TargetChoiceBtn, ToggleAwakeningsBtn, ToggleCoachGenderBtn, ToggleExhibitionModeBtn,
    ToggleScoreboardBtn, TrainBondingBtn, TrainStrikerBtn, UndoBtn,
};
use crate::state::MatchResource;
use crate::theme::{ACCENT_GOLD, OS_CARD_HOVER};
use crate::ui_style::{col_vec4, PersonaUiMaterial};

#[derive(Component, Clone, Copy)]
pub struct UiHoverColors {
    pub base_bg: Color,
    pub hover_bg: Color,
    pub base_border: Color,
    pub hover_border: Color,
}

#[derive(Component, Clone, Copy)]
pub struct UiHoverMat {
    pub base_fill: Color,
    pub hover_fill: Color,
    pub base_border: Color,
    pub hover_border: Color,
}

#[derive(Component, Clone, Copy)]
pub struct UiHoverTint {
    pub base: Color,
    pub hover: Color,
}

#[allow(clippy::type_complexity)]
pub fn sync_button_hover_visuals(
    mut ui_mats: ResMut<Assets<PersonaUiMaterial>>,
    mut bg_btns: Query<
        (
            &Interaction,
            &UiHoverColors,
            &mut BackgroundColor,
            Option<&mut BorderColor>,
        ),
        (Changed<Interaction>, With<Button>),
    >,
    mat_btns: Query<
        (&Interaction, &UiHoverMat, &MaterialNode<PersonaUiMaterial>),
        (
            Changed<Interaction>,
            With<Button>,
            Without<UiHoverColors>,
            Without<UiHoverTint>,
        ),
    >,
    mut img_btns: Query<
        (&Interaction, &UiHoverTint, &mut ImageNode),
        (
            Changed<Interaction>,
            With<Button>,
            Without<UiHoverColors>,
            Without<UiHoverMat>,
        ),
    >,
) {
    for (interaction, hc, mut bg, border_opt) in &mut bg_btns {
        let hovered = *interaction != Interaction::None;
        bg.0 = if hovered { hc.hover_bg } else { hc.base_bg };
        if let Some(mut bc) = border_opt {
            bc.0 = if hovered {
                hc.hover_border
            } else {
                hc.base_border
            };
        }
    }
    for (interaction, hm, mat_node) in &mat_btns {
        if let Some(mat) = ui_mats.get_mut(&mat_node.0) {
            let hovered = *interaction != Interaction::None;
            mat.uniforms.fill_color = col_vec4(if hovered {
                hm.hover_fill
            } else {
                hm.base_fill
            });
            mat.uniforms.border_color = col_vec4(if hovered {
                hm.hover_border
            } else {
                hm.base_border
            });
        }
    }
    for (interaction, ht, mut img) in &mut img_btns {
        img.color = if *interaction != Interaction::None {
            ht.hover
        } else {
            ht.base
        };
    }
}

pub fn sync_drill_hover_previews(
    mut match_res: ResMut<MatchResource>,
    drill_q: Query<(&Interaction, &TrainStrikerBtn), With<Button>>,
) {
    if !match_res.setup_open {
        if match_res.hovered_drill.is_some() {
            match_res.hovered_drill = None;
            match_res.setup_dirty = true;
        }
        return;
    }
    let mut now_hovered: Option<(RoleSlot, os_core::TrainingActivity)> = None;
    for (interaction, tb) in &drill_q {
        if *interaction != Interaction::None {
            now_hovered = Some((tb.slot, tb.activity));
            break;
        }
    }
    if now_hovered != match_res.hovered_drill {
        match_res.hovered_drill = now_hovered;
        match_res.setup_dirty = true;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn handle_modal_interactions(
    mut match_res: ResMut<MatchResource>,
    mut editor: ResMut<EditorState>,
    data_dir: Res<crate::editor::DataDirResource>,
    open_setup_q: Query<&Interaction, (Changed<Interaction>, With<OpenSetupBtn>)>,
    toggle_sb_q: Query<&Interaction, (Changed<Interaction>, With<ToggleScoreboardBtn>)>,
    close_sb_q: Query<&Interaction, (Changed<Interaction>, With<CloseScoreboardBtn>)>,
    open_editor_q: Query<&Interaction, (Changed<Interaction>, With<OpenEditorBtn>)>,
    close_setup_q: Query<&Interaction, (Changed<Interaction>, With<CloseSetupBtn>)>,
    select_arch_q: Query<(&Interaction, &SelectArchetypeBtn), (Changed<Interaction>, With<Button>)>,
    swap_role_q: Query<(&Interaction, &SwapRoleSlotBtn), (Changed<Interaction>, With<Button>)>,
    cycle_striker_q: Query<(&Interaction, &CycleSlotStrikerBtn), (Changed<Interaction>, With<Button>)>,
    open_draft_q: Query<&Interaction, (Changed<Interaction>, With<OpenDraftBtn>)>,
    toggle_awk_q: Query<&Interaction, (Changed<Interaction>, With<ToggleAwakeningsBtn>)>,
    draft_choice_q: Query<(&Interaction, &DraftChoiceBtn), (Changed<Interaction>, With<Button>)>,
    skip_draft_q: Query<&Interaction, (Changed<Interaction>, With<SkipDraftBtn>)>,
    close_draft_q: Query<&Interaction, (Changed<Interaction>, With<CloseDraftBtn>)>,
) {
    for interaction in &open_setup_q {
        if *interaction == Interaction::Pressed {
            if match_res.app_screen != crate::state::AppScreen::LiveMatch {
                continue;
            }
            match_res.scoreboard_open = false;
            match_res.scoreboard_dirty = true;
            if match_res.is_season_mode() {
                match_res.return_requested=true;
            } else {
                match_res.toggle_setup();
            }
        }
    }
    for interaction in &toggle_sb_q {
        if *interaction == Interaction::Pressed {
            match_res.scoreboard_open = !match_res.scoreboard_open;
            match_res.scoreboard_dirty = true;
        }
    }
    for interaction in &close_sb_q {
        if *interaction == Interaction::Pressed {
            match_res.scoreboard_open = false;
            match_res.scoreboard_dirty = true;
        }
    }
    for interaction in &open_editor_q {
        if *interaction == Interaction::Pressed {
            editor.open = !editor.open;
            if editor.open {
                match_res.close_setup();
                if match_res.draft_open {match_res.close_draft();}
            } else {
                if editor.dirty {
                    if let Err(err) = os_core::save_data_dir(&data_dir.0) {
                        editor.status_msg = format!("Save err: {}", err);
                    } else {
                        editor.dirty = false;
                        editor.status_msg = "Saved to assets/data/*.json".to_string();
                    }
                }
                if editor.lab_initialized {
                    crate::editor::exit_lab_arena(&mut editor, &mut match_res);
                }
            }
        }
    }
    for interaction in &close_setup_q {
        if *interaction == Interaction::Pressed {
            match_res.close_setup();
        }
    }
    for (interaction, sbtn) in &select_arch_q {
        if *interaction == Interaction::Pressed {
            match_res.set_striker_archetype(sbtn.team, sbtn.role, sbtn.arch_idx);
        }
    }
    for (interaction, rbtn) in &swap_role_q {
        if *interaction == Interaction::Pressed {
            match_res.set_role_for_striker_slot(rbtn.team, rbtn.from_slot, rbtn.to_slot);
        }
    }
    for (interaction, cbtn) in &cycle_striker_q {
        if *interaction == Interaction::Pressed {
            match_res.cycle_slot_character(cbtn.team, cbtn.slot, cbtn.delta);
        }
    }
    for (interaction, dbtn) in &draft_choice_q {
        if *interaction == Interaction::Pressed {
            match_res.pick_draft_choice(dbtn.0);
        }
    }
    for interaction in &skip_draft_q {
        if *interaction == Interaction::Pressed {
            match_res.skip_draft_pick();
        }
    }
    for interaction in &close_draft_q {
        if *interaction == Interaction::Pressed {
            match_res.close_draft();
        }
    }
    for interaction in &open_draft_q {
        if *interaction == Interaction::Pressed {
            match_res.pending_card_uid = None;
            match_res.open_single_draft_pick();
        }
    }
    for interaction in &toggle_awk_q {
        if *interaction == Interaction::Pressed {
            match_res.toggle_awakenings();
        }
    }
}

pub fn handle_club_and_huddle_interactions(
    mut match_res: ResMut<MatchResource>,
    focus_q: Query<(&Interaction, &FocusOrderBtn), (Changed<Interaction>, With<Button>)>,
    coach_gender_q: Query<&Interaction, (Changed<Interaction>, With<ToggleCoachGenderBtn>)>,
    coach_emote_q: Query<(&Interaction, &CoachEmoteBtn), (Changed<Interaction>, With<Button>)>,
    hub_tab_q: Query<(&Interaction, &ClubHubTabBtn), (Changed<Interaction>, With<Button>)>,
    train_q: Query<(&Interaction, &TrainStrikerBtn), (Changed<Interaction>, With<Button>)>,
    bond_q: Query<&Interaction, (Changed<Interaction>, With<TrainBondingBtn>)>,
    deck_slot_q: Query<(&Interaction, &DeckSelectSlotBtn), (Changed<Interaction>, With<Button>)>,
    deck_rem_q: Query<(&Interaction, &DeckRemoveCardBtn), (Changed<Interaction>, With<Button>)>,
    deck_add_q: Query<(&Interaction, &DeckAddCardBtn), (Changed<Interaction>, With<Button>)>,
    next_match_q: Query<&Interaction, (Changed<Interaction>, With<NextMatchBtn>)>,
) {
    for (interaction, fb) in &focus_q {
        if *interaction == Interaction::Pressed
            && matches!(
                match_res.match_state.phase,
                MatchPhase::CoachHuddle | MatchPhase::LivePoint { .. }
            )
            && !match_res.setup_open
            && !match_res.draft_open
            && !match_res.scoreboard_open
        {
            match_res.set_player_focus(fb.slot, fb.order);
        }
    }
    for interaction in &coach_gender_q {
        if *interaction == Interaction::Pressed {
            match_res.toggle_coach_gender();
        }
    }
    for (interaction, ebtn) in &coach_emote_q {
        if *interaction == Interaction::Pressed
            && !match_res.setup_open
            && !match_res.draft_open
            && !match_res.scoreboard_open
        {
            match_res
                .match_state
                .trigger_coach_emote(TeamSide::Player, ebtn.0);
        }
    }
    for (interaction, tb) in &hub_tab_q {
        if *interaction == Interaction::Pressed {
            match_res.club_hub_tab = tb.0;
            match_res.setup_dirty = true;
        }
    }
    for (interaction, tr) in &train_q {
        if *interaction == Interaction::Pressed {
            match_res.train_striker(tr.slot, tr.activity);
        }
    }
    for interaction in &bond_q {
        if *interaction == Interaction::Pressed {
            match_res.train_team_bonding();
        }
    }
    for (interaction, ds) in &deck_slot_q {
        if *interaction == Interaction::Pressed {
            match_res.deck_builder_slot = ds.0;
            match_res.setup_dirty = true;
        }
    }
    for (interaction, dr) in &deck_rem_q {
        if *interaction == Interaction::Pressed {
            match_res.remove_card_from_striker_deck(dr.slot, dr.card_idx);
        }
    }
    for (interaction, da) in &deck_add_q {
        if *interaction == Interaction::Pressed {
            match_res.add_card_to_striker_deck(da.slot, da.card_id);
        }
    }
    for interaction in &next_match_q {
        if *interaction == Interaction::Pressed {
            match_res.start_next_match();
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn handle_season_interactions(
    mut match_res: ResMut<MatchResource>,
    sel_sched_q: Query<(&Interaction, &SelectScheduleCardBtn), (Changed<Interaction>, With<Button>)>,
    sel_tgt_q: Query<(&Interaction, &SelectScheduleTargetBtn), (Changed<Interaction>, With<Button>)>,
    play_sched_q: Query<(&Interaction, &PlayScheduleCardBtn), (Changed<Interaction>, With<Button>)>,
    cyc_starter_q: Query<(&Interaction, &CycleWeek1StarterBtn), (Changed<Interaction>, With<Button>)>,
    buy_relic_q: Query<(&Interaction, &BuyShopRelicBtn), (Changed<Interaction>, With<Button>)>,
    buy_coach_q: Query<(&Interaction, &BuyShopCoachCardBtn), (Changed<Interaction>, With<Button>)>,
    shop_slot_q: Query<(&Interaction, &ShopSelectSlotBtn), (Changed<Interaction>, With<Button>)>,
    buy_upg_q: Query<(&Interaction, &BuyShopUpgradeCardBtn), (Changed<Interaction>, With<Button>)>,
    buy_cut_q: Query<(&Interaction, &BuyShopCutBasicBtn), (Changed<Interaction>, With<Button>)>,
    new_season_q: Query<&Interaction, (Changed<Interaction>, With<StartNewSeasonBtn>)>,
    exhibition_q: Query<&Interaction, (Changed<Interaction>, With<ToggleExhibitionModeBtn>)>,
    reroll_draft_q: Query<&Interaction, (Changed<Interaction>, With<RerollDraftBtn>)>,
) {
    for (interaction, btn) in &sel_sched_q {
        if *interaction == Interaction::Pressed {
            match_res.selected_schedule_idx = btn.0;
            match_res.setup_dirty = true;
        }
    }
    for (interaction, btn) in &sel_tgt_q {
        if *interaction == Interaction::Pressed {
            match_res.select_schedule_target(btn.slot_index, btn.role);
        }
    }
    for (interaction, btn) in &play_sched_q {
        if *interaction == Interaction::Pressed {
            match_res.choose_selected_turn_event(btn.0);
        }
    }
    for (interaction, btn) in &cyc_starter_q {
        if *interaction == Interaction::Pressed {
            match_res.cycle_week1_starter(btn.slot);
        }
    }
    for (interaction, btn) in &buy_relic_q {
        if *interaction == Interaction::Pressed {
            match_res.buy_shop_relic(btn.0);
        }
    }
    for (interaction, btn) in &buy_coach_q {
        if *interaction == Interaction::Pressed {
            match_res.buy_shop_coach_card(btn.0);
        }
    }
    for (interaction, btn) in &shop_slot_q {
        if *interaction == Interaction::Pressed {
            match_res.shop_target_slot = btn.0;
            match_res.setup_dirty = true;
        }
    }
    for (interaction, btn) in &buy_upg_q {
        if *interaction == Interaction::Pressed {
            match_res.buy_shop_upgrade_card(btn.0);
        }
    }
    for (interaction, btn) in &buy_cut_q {
        if *interaction == Interaction::Pressed {
            match_res.buy_shop_cut_basic(btn.0);
        }
    }
    for interaction in &new_season_q {
        if *interaction == Interaction::Pressed {
            // The career desk owns the confirmation for replacing an active save.
            match_res.close_setup();
            match_res.app_screen = crate::state::AppScreen::CareerDesk;
            match_res.screen_dirty = true;
        }
    }
    for interaction in &exhibition_q {
        if *interaction == Interaction::Pressed {
            match_res.exit_to_exhibition_sandbox();
        }
    }
    for interaction in &reroll_draft_q {
        if *interaction == Interaction::Pressed {
            match_res.reroll_current_draft();
        }
    }
}

pub fn handle_ui_interactions(
    mut match_res: ResMut<MatchResource>,
    mut ui_mats: ResMut<Assets<PersonaUiMaterial>>,
    mut card_q: Query<
        (
            &Interaction,
            &HandCardBtn,
            Option<&MaterialNode<PersonaUiMaterial>>,
            Option<&mut ImageNode>,
        ),
        (
            Changed<Interaction>,
            With<Button>,
            (
                Without<SpeedBtn>,
                Without<SwapMatchupBtn>,
                Without<RematchBtn>,
                Without<UndoBtn>,
                Without<CommitBtn>,
                Without<TargetChoiceBtn>,
                Without<CancelTargetBtn>,
                Without<RosterTargetBtn>,
            ),
            (
                Without<OpenSetupBtn>,
                Without<OpenEditorBtn>,
                Without<CloseSetupBtn>,
                Without<SelectArchetypeBtn>,
                Without<OpenDraftBtn>,
                Without<ToggleAwakeningsBtn>,
                Without<DraftChoiceBtn>,
                Without<SkipDraftBtn>,
                Without<CloseDraftBtn>,
                Without<ToggleCoachGenderBtn>,
            ),
        ),
    >,
    speed_q: Query<(&Interaction, &SpeedBtn), (Changed<Interaction>, With<Button>)>,
    swap_q: Query<&Interaction, (Changed<Interaction>, With<SwapMatchupBtn>)>,
    rematch_q: Query<&Interaction, (Changed<Interaction>, With<RematchBtn>)>,
    undo_q: Query<&Interaction, (Changed<Interaction>, With<UndoBtn>)>,
    commit_q: Query<&Interaction, (Changed<Interaction>, With<CommitBtn>)>,
) {
    for (interaction, btn, mat_opt, img_opt) in &mut card_q {
        match *interaction {
            Interaction::Pressed => {
                if !match_res.draft_open && !match_res.setup_open {
                    trigger_hand_card_click(&mut match_res, btn.card_uid);
                }
            }
            Interaction::Hovered => {
                if btn.playable || btn.queued || match_res.pending_card_uid == Some(btn.card_uid) {
                    if let Some(mat_node) = mat_opt {
                        if let Some(mat) = ui_mats.get_mut(&mat_node.0) {
                            mat.uniforms.fill_color = col_vec4(OS_CARD_HOVER);
                            mat.uniforms.border_color = col_vec4(ACCENT_GOLD);
                            mat.uniforms.shadow_color = col_vec4(ACCENT_GOLD);
                        }
                    }
                    if let Some(mut img) = img_opt {
                        img.color = Color::srgb(1.16, 1.13, 1.04);
                    }
                }
            }
            Interaction::None => {
                if let Some(mat_node) = mat_opt {
                    if let Some(mat) = ui_mats.get_mut(&mat_node.0) {
                        mat.uniforms.fill_color = col_vec4(btn.base_fill);
                        mat.uniforms.border_color = col_vec4(btn.base_border);
                        mat.uniforms.shadow_color = col_vec4(btn.base_shadow);
                    }
                }
                if let Some(mut img) = img_opt {
                    img.color = btn.base_fill;
                }
            }
        }
    }

    for (interaction, sp) in &speed_q {
        if *interaction == Interaction::Pressed {
            match_res.sim_speed = sp.0;
            match_res.setup_dirty = true;
        }
    }

    for interaction in &swap_q {
        if *interaction == Interaction::Pressed {
            match_res.swap_trio_matchup();
        }
    }

    for interaction in &rematch_q {
        if *interaction == Interaction::Pressed {
            let next_seed = match_res.seed + 1;
            let lineup = match_res.lineup_index;
            match_res.reset_match(next_seed, lineup, false);
        }
    }

    for interaction in &undo_q {
        if *interaction == Interaction::Pressed
            && !match_res.draft_open
            && !match_res.setup_open
        {
            match_res.pending_card_uid = None;
            if match_res.match_state.unqueue_coach_card(TeamSide::Player) {
                match_res.hand_dirty = true;
            }
        }
    }

    for interaction in &commit_q {
        if *interaction == Interaction::Pressed
            && !match_res.draft_open
            && !match_res.setup_open
            && matches!(match_res.match_state.phase, MatchPhase::CoachHuddle)
        {
            match_res.pending_card_uid = None;
            match_res.match_state.commit_huddle_and_kickoff();
            match_res.hand_dirty = true;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn handle_target_selection_inputs(
    mut match_res: ResMut<MatchResource>,
    editor: Res<EditorState>,
    mut egui_ctx: EguiContexts,
    keys: Res<ButtonInput<KeyCode>>,
    mouse_btns: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    vp: Res<PitchViewport>,
    choice_q: Query<(&Interaction, &TargetChoiceBtn), (Changed<Interaction>, With<Button>)>,
    cancel_q: Query<&Interaction, (Changed<Interaction>, With<CancelTargetBtn>)>,
    roster_q: Query<(&Interaction, &RosterTargetBtn), (Changed<Interaction>, With<Button>)>,
    all_btns_q: Query<&Interaction, With<Button>>,
) {
    if match_res.app_screen != crate::state::AppScreen::LiveMatch
        || match_res.draft_open
        || match_res.setup_open
        || match_res.scoreboard_open
        || editor.open
    {
        return;
    }
    let can_command = matches!(
        match_res.match_state.phase,
        MatchPhase::CoachHuddle | MatchPhase::LivePoint { .. }
    );
    let Some(pending_uid) = match_res.pending_card_uid else {
        for (interaction, rbtn) in &roster_q {
            if *interaction == Interaction::Pressed && rbtn.team == TeamSide::Player && can_command {
                let cur = match_res.player_focus_orders[rbtn.role.index()];
                let pos = os_core::FocusOrder::ALL
                    .iter()
                    .position(|o| *o == cur)
                    .unwrap_or(0);
                let next =
                    os_core::FocusOrder::ALL[(pos + 1) % os_core::FocusOrder::ALL.len()];
                match_res.set_player_focus(rbtn.role, next);
                return;
            }
        }
        // Arena-edge click-to-move for Player Sideline Coach during CoachHuddle and LivePoint
        if can_command
            && (mouse_btns.just_pressed(MouseButton::Left)
                || mouse_btns.just_pressed(MouseButton::Right))
            && !egui_ctx.ctx_mut().wants_pointer_input()
            && !all_btns_q.iter().any(|i| *i != Interaction::None)
        {
            if let (Ok(win), Ok((cam, cam_tf))) = (windows.get_single(), camera_q.get_single()) {
                if let Some(cursor) = win.cursor_position() {
                    let dock_visible = !editor.open
                        && !match_res.setup_open
                        && !match_res.draft_open
                        && !match_res.scoreboard_open
                        && !matches!(match_res.match_state.phase, MatchPhase::MatchOver { .. });
                    let max_y = if dock_visible {
                        win.height() - HUD_BOTTOM_DOCK_H
                    } else {
                        win.height()
                    };
                    if cursor.y > HUD_TOPBAR_H && cursor.y < max_y {
                        if let Ok(world_pt) = cam.viewport_to_world_2d(cam_tf, cursor) {
                            let arena_pt = vp.to_arena(world_pt);
                            if match_res
                                .match_state
                                .command_coach_move(TeamSide::Player, arena_pt)
                            {
                                let target_pos =
                                    match_res.match_state.arena.player_sideline_coach.target_pos;
                                match_res.coach_waypoint = Some((target_pos, 0.75));
                            }
                        }
                    }
                }
            }
        }
        return;
    };
    if !can_command {
        match_res.pending_card_uid = None;
        match_res.hand_dirty = true;
        return;
    }

    if keys.just_pressed(KeyCode::Escape) || mouse_btns.just_pressed(MouseButton::Right) {
        match_res.pending_card_uid = None;
        match_res.hand_dirty = true;
        return;
    }
    for interaction in &cancel_q {
        if *interaction == Interaction::Pressed {
            match_res.pending_card_uid = None;
            match_res.hand_dirty = true;
            return;
        }
    }

    for (interaction, choice) in &choice_q {
        if *interaction == Interaction::Pressed {
            apply_pending_target(&mut match_res, pending_uid, choice.0);
            return;
        }
    }

    for (interaction, rbtn) in &roster_q {
        if *interaction == Interaction::Pressed {
            apply_pending_target(
                &mut match_res,
                pending_uid,
                MoveTarget::Striker {
                    team: rbtn.team,
                    slot: rbtn.role,
                },
            );
            return;
        }
    }

    let hotkey_target = if keys.just_pressed(KeyCode::KeyQ) {
        Some(MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Goalie,
        })
    } else if keys.just_pressed(KeyCode::KeyW) {
        Some(MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Midfield,
        })
    } else if keys.just_pressed(KeyCode::KeyE) {
        Some(MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Striker,
        })
    } else if keys.just_pressed(KeyCode::KeyA) {
        Some(MoveTarget::Striker {
            team: TeamSide::Player,
            slot: RoleSlot::Goalie,
        })
    } else if keys.just_pressed(KeyCode::KeyS) {
        Some(MoveTarget::Striker {
            team: TeamSide::Player,
            slot: RoleSlot::Midfield,
        })
    } else if keys.just_pressed(KeyCode::KeyD) {
        Some(MoveTarget::Striker {
            team: TeamSide::Player,
            slot: RoleSlot::Striker,
        })
    } else {
        None
    };

    if let Some(tgt) = hotkey_target {
        apply_pending_target(&mut match_res, pending_uid, tgt);
        return;
    }

    if mouse_btns.just_pressed(MouseButton::Left) && !egui_ctx.ctx_mut().wants_pointer_input() {
        let Ok(win) = windows.get_single() else {
            return;
        };
        let Ok((cam, cam_tf)) = camera_q.get_single() else {
            return;
        };
        let Some(cursor) = win.cursor_position() else {
            return;
        };
        let Ok(world_pt) = cam.viewport_to_world_2d(cam_tf, cursor) else {
            return;
        };
        let arena_pt = vp.to_arena(world_pt);
        if arena_pt.x.abs() > ARENA_HALF_W || arena_pt.y.abs() > ARENA_HALF_H {
            return;
        }

        let Some(inst) = match_res
            .match_state
            .player_coach
            .deck
            .hand
            .iter()
            .find(|c| c.uid == pending_uid)
        else {
            return;
        };
        let def = inst.def();
        let arena = &match_res.match_state.arena;

        let mut best: Option<(MoveTarget, f32)> = None;
        for st in &arena.strikers {
            let tgt = MoveTarget::Striker {
                team: st.team,
                slot: st.role,
            };
            if def
                .target_rule
                .is_valid_target(TeamSide::Player, def.owner, tgt, arena)
            {
                let d = arena_pt.distance(st.pos);
                if d <= 80.0 && d < best.map(|b| b.1).unwrap_or(f32::MAX) {
                    best = Some((tgt, d));
                }
            }
        }

        if let Some((tgt, _)) = best {
            apply_pending_target(&mut match_res, pending_uid, tgt);
        }
    }
}

pub fn handle_keyboard_shortcuts(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut match_res: ResMut<MatchResource>,
    mut editor: ResMut<EditorState>,
    data_dir: Res<crate::editor::DataDirResource>,
    mut egui_ctx: EguiContexts,
) {
    if match_res.app_screen != crate::state::AppScreen::LiveMatch {
        return;
    }
    let ctx = egui_ctx.ctx_mut();
    if keys.just_pressed(KeyCode::F1) && !ctx.wants_keyboard_input() {
        editor.open = !editor.open;
        if editor.open {
            match_res.scoreboard_open = false;
            match_res.scoreboard_dirty = true;
            match_res.close_setup();
            if match_res.draft_open {match_res.close_draft();}
        } else {
            if editor.dirty {
                if let Err(err) = os_core::save_data_dir(&data_dir.0) {
                    editor.status_msg = format!("Save err: {}", err);
                } else {
                    editor.dirty = false;
                    editor.status_msg = "Saved to assets/data/*.json".to_string();
                }
            }
            if editor.lab_initialized {
                crate::editor::exit_lab_arena(&mut editor, &mut match_res);
            }
        }
        return;
    }
    if ctx.wants_keyboard_input() {
        return;
    }
    if keys.just_pressed(KeyCode::F6) && !match_res.is_season_mode() && !editor.open
        && matches!(match_res.match_state.phase,MatchPhase::CoachHuddle) {
        let arena=&mut match_res.match_state.arena;
        arena.venue=os_core::Venue::ALL[(arena.venue as usize + 1)%4];
        return;
    }
    if keys.just_pressed(KeyCode::Tab) {
        match_res.tab_pressed_at = Some(time.elapsed_secs());
        match_res.scoreboard_open = !match_res.scoreboard_open;
        match_res.scoreboard_dirty = true;
        return;
    }
    if keys.just_released(KeyCode::Tab) {
        if let Some(t0) = match_res.tab_pressed_at.take() {
            if time.elapsed_secs() - t0 > 0.22 && match_res.scoreboard_open {
                match_res.scoreboard_open = false;
                match_res.scoreboard_dirty = true;
            }
        }
        return;
    }
    if keys.just_pressed(KeyCode::KeyC) && match_res.pending_card_uid.is_none() {
        match_res.scoreboard_open = false;
        match_res.scoreboard_dirty = true;
        if match_res.is_season_mode(){match_res.return_requested=true;}else{match_res.toggle_setup();}
        return;
    }
    if match_res.scoreboard_open {
        if keys.just_pressed(KeyCode::Escape) {
            match_res.scoreboard_open = false;
            match_res.scoreboard_dirty = true;
        }
        return;
    }
    if match_res.setup_open {
        if keys.just_pressed(KeyCode::Escape) {
            match_res.close_setup();
        }
        return;
    }
    if match_res.draft_open {
        if keys.just_pressed(KeyCode::Digit1) {
            match_res.pick_draft_choice(0);
        } else if keys.just_pressed(KeyCode::Digit2) {
            match_res.pick_draft_choice(1);
        } else if keys.just_pressed(KeyCode::Digit3) {
            match_res.pick_draft_choice(2);
        } else if keys.just_pressed(KeyCode::KeyS) {
            match_res.skip_draft_pick();
        } else if keys.just_pressed(KeyCode::Escape) {
            match_res.close_draft();
        }
        return;
    }

    let is_huddle = matches!(match_res.match_state.phase, MatchPhase::CoachHuddle);
    let can_command = matches!(
        match_res.match_state.phase,
        MatchPhase::CoachHuddle | MatchPhase::LivePoint { .. }
    );
    if !can_command {
        return;
    }

    if is_huddle && (keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::KeyK)) {
        match_res.pending_card_uid = None;
        match_res.match_state.commit_huddle_and_kickoff();
        match_res.hand_dirty = true;
        return;
    }

    if is_huddle && (keys.just_pressed(KeyCode::KeyZ) || keys.just_pressed(KeyCode::Backspace)) {
        match_res.pending_card_uid = None;
        if match_res.match_state.unqueue_coach_card(TeamSide::Player) {
            match_res.hand_dirty = true;
        }
        return;
    }

    let digit_keys = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3];
    for (idx, kc) in digit_keys.iter().enumerate() {
        if keys.just_pressed(*kc) {
            if let Some(uid) = match_res
                .match_state
                .player_coach
                .deck
                .hand
                .get(idx)
                .map(|c| c.uid)
            {
                trigger_hand_card_click(&mut match_res, uid);
            }
        }
    }

    let emote_keys = [
        (KeyCode::Digit4, os_core::CoachEmote::Point),
        (KeyCode::Digit5, os_core::CoachEmote::Taunt),
        (KeyCode::Digit6, os_core::CoachEmote::Frustrated),
        (KeyCode::Digit7, os_core::CoachEmote::Cheer),
    ];
    for (kc, emote) in emote_keys {
        if keys.just_pressed(kc) {
            match_res
                .match_state
                .trigger_coach_emote(TeamSide::Player, emote);
        }
    }
}

fn trigger_hand_card_click(match_res: &mut MatchResource, card_uid: u64) {
    if match_res
        .match_state
        .player_coach
        .queued_card
        .as_ref()
        .map(|q| q.card_uid)
        == Some(card_uid)
    {
        match_res.match_state.unqueue_coach_card(TeamSide::Player);
        match_res.pending_card_uid = None;
        match_res.hand_dirty = true;
        return;
    }

    if match_res
        .match_state
        .can_play_coach_card(TeamSide::Player, card_uid)
        .is_err()
    {
        return;
    }

    let Some(rule) = match_res
        .match_state
        .player_coach
        .deck
        .hand
        .iter()
        .find(|c| c.uid == card_uid)
        .map(|c| c.def().target_rule)
    else {
        return;
    };

    if rule == TargetRule::Untargeted {
        if match_res
            .match_state
            .play_coach_card(TeamSide::Player, card_uid, MoveTarget::None)
            .is_ok()
        {
            match_res.pending_card_uid = None;
            match_res.hand_dirty = true;
        }
    } else {
        match_res.pending_card_uid = if match_res.pending_card_uid == Some(card_uid) {
            None
        } else {
            Some(card_uid)
        };
        match_res.hand_dirty = true;
    }
}

fn apply_pending_target(match_res: &mut MatchResource, card_uid: u64, target: MoveTarget) {
    if match_res
        .match_state
        .play_coach_card(TeamSide::Player, card_uid, target)
        .is_ok()
    {
        match_res.pending_card_uid = None;
        match_res.hand_dirty = true;
    }
}
