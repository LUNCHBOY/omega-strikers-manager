use bevy::prelude::*;
use bevy_egui::EguiContexts;
use os_core::{MatchPhase, MoveTarget, RoleSlot, TargetRule, TeamSide, ARENA_HALF_H, ARENA_HALF_W};

use crate::arena_view::PitchViewport;
use crate::editor::EditorState;
use crate::hud::{
    CancelTargetBtn, CloseDraftBtn, CloseScoreboardBtn, CloseSetupBtn, ClubHubTabBtn, CommitBtn,
    DeckAddCardBtn, DeckRemoveCardBtn, DeckSelectSlotBtn, DraftChoiceBtn, FocusOrderBtn,
    HandCardBtn, NextMatchBtn, OpenDraftBtn, OpenEditorBtn, OpenSetupBtn, RematchBtn,
    RosterTargetBtn, SelectArchetypeBtn, SkipDraftBtn, SpeedBtn, SwapMatchupBtn, TargetChoiceBtn,
    ToggleAwakeningsBtn, ToggleScoreboardBtn, TrainBondingBtn, TrainStrikerBtn, UndoBtn,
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
    open_setup_q: Query<&Interaction, (Changed<Interaction>, With<OpenSetupBtn>)>,
    toggle_sb_q: Query<&Interaction, (Changed<Interaction>, With<ToggleScoreboardBtn>)>,
    close_sb_q: Query<&Interaction, (Changed<Interaction>, With<CloseScoreboardBtn>)>,
    open_editor_q: Query<&Interaction, (Changed<Interaction>, With<OpenEditorBtn>)>,
    close_setup_q: Query<&Interaction, (Changed<Interaction>, With<CloseSetupBtn>)>,
    select_arch_q: Query<(&Interaction, &SelectArchetypeBtn), (Changed<Interaction>, With<Button>)>,
    open_draft_q: Query<&Interaction, (Changed<Interaction>, With<OpenDraftBtn>)>,
    toggle_awk_q: Query<&Interaction, (Changed<Interaction>, With<ToggleAwakeningsBtn>)>,
    draft_choice_q: Query<(&Interaction, &DraftChoiceBtn), (Changed<Interaction>, With<Button>)>,
    skip_draft_q: Query<&Interaction, (Changed<Interaction>, With<SkipDraftBtn>)>,
    close_draft_q: Query<&Interaction, (Changed<Interaction>, With<CloseDraftBtn>)>,
) {
    for interaction in &open_setup_q {
        if *interaction == Interaction::Pressed {
            match_res.scoreboard_open = false;
            match_res.scoreboard_dirty = true;
            match_res.toggle_setup();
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
                match_res.close_draft();
            } else if editor.lab_initialized {
                crate::editor::exit_lab_arena(&mut editor, &mut match_res);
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
            && matches!(match_res.match_state.phase, MatchPhase::CoachHuddle)
            && !match_res.setup_open
            && !match_res.draft_open
        {
            match_res.set_player_focus(fb.slot, fb.order);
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
        {
            match_res.pending_card_uid = None;
            match_res.match_state.commit_huddle_and_kickoff();
            match_res.hand_dirty = true;
        }
    }
}

pub fn handle_target_selection_inputs(
    mut match_res: ResMut<MatchResource>,
    mut egui_ctx: EguiContexts,
    keys: Res<ButtonInput<KeyCode>>,
    mouse_btns: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    vp: Res<PitchViewport>,
    choice_q: Query<(&Interaction, &TargetChoiceBtn), (Changed<Interaction>, With<Button>)>,
    cancel_q: Query<&Interaction, (Changed<Interaction>, With<CancelTargetBtn>)>,
    roster_q: Query<(&Interaction, &RosterTargetBtn), (Changed<Interaction>, With<Button>)>,
) {
    if match_res.draft_open || match_res.setup_open {
        return;
    }
    let Some(pending_uid) = match_res.pending_card_uid else {
        for (interaction, rbtn) in &roster_q {
            if *interaction == Interaction::Pressed && rbtn.team == TeamSide::Player {
                // Quick Focus Order cycle when clicking your own topbar chip outside targeting
                if matches!(match_res.match_state.phase, MatchPhase::CoachHuddle) {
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
        }
        return;
    };
    if !matches!(match_res.match_state.phase, MatchPhase::CoachHuddle) {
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
    mut egui_ctx: EguiContexts,
) {
    let ctx = egui_ctx.ctx_mut();
    if keys.just_pressed(KeyCode::F1) && !ctx.wants_keyboard_input() {
        editor.open = !editor.open;
        if editor.open {
            match_res.scoreboard_open = false;
            match_res.scoreboard_dirty = true;
            match_res.close_setup();
            match_res.close_draft();
        } else if editor.lab_initialized {
            crate::editor::exit_lab_arena(&mut editor, &mut match_res);
        }
        return;
    }
    if ctx.wants_keyboard_input() {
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
        match_res.toggle_setup();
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

    if !matches!(match_res.match_state.phase, MatchPhase::CoachHuddle) {
        return;
    }

    if keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::KeyK) {
        match_res.pending_card_uid = None;
        match_res.match_state.commit_huddle_and_kickoff();
        match_res.hand_dirty = true;
        return;
    }

    if keys.just_pressed(KeyCode::KeyZ) || keys.just_pressed(KeyCode::Backspace) {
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
