use std::path::PathBuf;

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use os_core::{
    ai, all_strikers, create_custom_move, execute_striker_card_in_lab, load_or_init_data_dir,
    read_db, reset_db_to_defaults, save_data_dir, striker_template, write_db, CardCategory,
    CardEffect, CardId, CardInstance, CardOrigin, CardOwner, DashMod, MatchConfig, MatchPhase,
    MatchState, MoveTag, MoveTarget, RoleSlot, StatusKind, StrikeMod, StrikerEntity, StrikerId,
    TargetRule, TeamSide, ARENA_HALF_H, ARENA_HALF_W,
};

use crate::arena_view::PitchViewport;
use crate::state::{MatchResource, SimSpeed};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabDragTarget {
    Caster,
    Dummy,
    Core,
}

#[derive(Clone, Copy)]
#[allow(dead_code)]
pub struct LabFiredGhost {
    pub card_id: CardId,
    pub origin: Vec2,
    pub aim_dir: Vec2,
    pub ttl: f32,
    pub max_ttl: f32,
}

#[derive(Resource, Clone)]
pub struct DataDirResource(pub PathBuf);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorTab {
    Moves,
    Characters,
    Physics,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveFilter {
    All,
    Striker(StrikerId),
    Generic,
    Coach,
    CustomOnly,
}

#[derive(Resource)]
pub struct EditorState {
    pub open: bool,
    pub sim_paused: bool,
    pub step_ticks_requested: u32,
    pub tab: EditorTab,
    pub selected_card: CardId,
    pub card_search: String,
    pub move_filter: MoveFilter,
    pub selected_striker: StrikerId,
    pub test_caster: (TeamSide, RoleSlot),
    pub test_target: MoveTarget,
    pub deck_add_card: CardId,
    pub dirty: bool,
    pub status_msg: String,
    pub balance_summary: String,
    pub lab_mode: bool,
    pub lab_initialized: bool,
    pub show_hitboxes: bool,
    pub show_range_rings: bool,
    pub auto_reset_dummy: bool,
    pub lab_aim_pos: Vec2,
    pub drag_target: Option<LabDragTarget>,
    pub last_fired_ghost: Option<LabFiredGhost>,
    pub saved_match_backup: Option<(MatchState, SimSpeed)>,
}

impl EditorState {
    pub fn new() -> Self {
        Self {
            open: std::env::var_os("OS_OPEN_EDITOR_TEST").is_some(),
            sim_paused: false,
            step_ticks_requested: 0,
            tab: EditorTab::Moves,
            selected_card: CardId::JulietteFirePunch,
            card_search: String::new(),
            move_filter: MoveFilter::All,
            selected_striker: StrikerId::Juliette,
            test_caster: (TeamSide::Player, RoleSlot::Striker),
            test_target: MoveTarget::Striker {
                team: TeamSide::Opponent,
                slot: RoleSlot::Striker,
            },
            deck_add_card: CardId::PowerStrike,
            dirty: false,
            status_msg: "Loaded assets/data/*.json".to_string(),
            balance_summary: String::new(),
            lab_mode: true,
            lab_initialized: false,
            show_hitboxes: true,
            show_range_rings: true,
            auto_reset_dummy: true,
            lab_aim_pos: Vec2::new(220.0, 0.0),
            drag_target: None,
            last_fired_ghost: None,
            saved_match_backup: None,
        }
    }
}

pub fn reset_lab_positions(editor: &mut EditorState, match_res: &mut MatchResource) {
    let arena = &mut match_res.match_state.arena;
    arena.projectiles.clear();
    arena.creations.clear();
    arena.beams.clear();
    arena.core.pos = Vec2::new(30.0, -110.0);
    arena.core.vel = Vec2::ZERO;
    arena.core.last_touched_by = None;

    for st in &mut arena.strikers {
        let d = st.derived();
        st.vel = Vec2::ZERO;
        st.statuses.clear();
        st.armed_cards.clear();
        st.windup_card = None;
        st.windup_timer = 0.0;
        st.active_dash = None;
        st.active_leap = None;
        st.hitstun_timer = 0.0;
        st.stagger = d.max_stagger;
        st.guard = 0.0;
        st.stamina = d.max_stamina;
        if st.team == TeamSide::Player && st.role == RoleSlot::Striker {
            st.pos = Vec2::new(-160.0, 0.0);
            st.facing = Vec2::X;
            st.ko_timer = 0.0;
        } else if st.team == TeamSide::Opponent && st.role == RoleSlot::Striker {
            st.pos = Vec2::new(220.0, 0.0);
            st.facing = Vec2::NEG_X;
            st.ko_timer = 0.0;
        } else {
            st.pos = Vec2::new(0.0, -2400.0);
            st.ko_timer = 9999.0;
        }
    }
    for b in &mut arena.barriers {
        b.alive = false;
    }
    for o in &mut arena.orbs {
        o.active = false;
        o.respawn_timer = 9999.0;
    }
    editor.test_caster = (TeamSide::Player, RoleSlot::Striker);
    editor.test_target = MoveTarget::Striker {
        team: TeamSide::Opponent,
        slot: RoleSlot::Striker,
    };
    editor.lab_aim_pos = Vec2::new(220.0, 0.0);
}

pub fn setup_lab_arena(editor: &mut EditorState, match_res: &mut MatchResource) {
    if editor.saved_match_backup.is_none() {
        editor.saved_match_backup = Some((match_res.match_state.clone(), match_res.sim_speed));
    }
    match_res.match_state.phase = MatchPhase::LivePoint { elapsed: 0.0 };
    match_res.match_state.arena.lab_sandbox_mode = true;
    match_res.match_state.arena.infinite_stamina_sandbox = true;
    match_res.match_state.arena.hitstop_enabled = false;
    match_res.sim_speed = SimSpeed::Normal1x;
    reset_lab_positions(editor, match_res);
    editor.lab_initialized = true;
    editor.sim_paused = false;
    editor.drag_target = None;
}

pub fn exit_lab_arena(editor: &mut EditorState, match_res: &mut MatchResource) {
    if let Some((saved_state, saved_speed)) = editor.saved_match_backup.take() {
        match_res.match_state = saved_state;
        match_res.sim_speed = saved_speed;
        sync_live_arena_from_db(match_res);
    }
    match_res.match_state.arena.lab_sandbox_mode = false;
    editor.lab_initialized = false;
    editor.drag_target = None;
    editor.last_fired_ghost = None;
}

pub fn fire_lab_move(editor: &mut EditorState, match_res: &mut MatchResource, instant: bool) {
    let Some(card) = read_db(|db| db.cards.iter().find(|c| c.id == editor.selected_card).cloned())
    else {
        return;
    };
    if !editor.lab_initialized {
        setup_lab_arena(editor, match_res);
    }
    let (team, slot) = if editor.lab_mode {
        (TeamSide::Player, RoleSlot::Striker)
    } else {
        editor.test_caster
    };
    let Some(c_idx) = match_res.match_state.arena.striker_index(team, slot) else {
        return;
    };
    let caster_pos = match_res.match_state.arena.strikers[c_idx].pos;
    let aim_dir = (editor.lab_aim_pos - caster_pos).normalize_or_zero();
    let aim_dir = if aim_dir.length_squared() < 1e-4 {
        Vec2::X
    } else {
        aim_dir
    };
    {
        let c_st = &mut match_res.match_state.arena.strikers[c_idx];
        c_st.ko_timer = 0.0;
        let max_stam = c_st.derived().max_stamina;
        c_st.stamina = max_stam;
        c_st.facing = aim_dir;
        c_st.windup_card = None;
        c_st.windup_timer = 0.0;
        c_st.active_dash = None;
        c_st.active_leap = None;
    }

    let eff_target = match card.target_rule {
        TargetRule::Untargeted => MoveTarget::None,
        _ if editor.test_target == MoveTarget::None => MoveTarget::Striker {
            team: TeamSide::Opponent,
            slot: RoleSlot::Striker,
        },
        _ => editor.test_target,
    };

    if !instant {
        let (tier, windup) = os_core::card_windup_tier_and_secs(&card, slot);
        let c_st = &mut match_res.match_state.arena.strikers[c_idx];
        c_st.windup_card = Some((card.id, eff_target));
        c_st.windup_duration = windup;
        c_st.windup_timer = windup;
        c_st.windup_aim_pos = editor.lab_aim_pos;
        let c_pos = c_st.pos;
        let step_num = match_res.match_state.step_number;
        match_res.match_state.events.push(os_core::SimEvent {
            step: step_num,
            message: String::new(),
            world_pos: Some(c_pos),
            tag: os_core::EventTag::WindupStarted {
                card_id: card.id,
                team,
                slot,
                tier,
            },
        });
    } else {
        let mut events = Vec::new();
        let step_num = match_res.match_state.step_number;
        execute_striker_card_in_lab(
            &mut match_res.match_state.arena,
            c_idx,
            card.id,
            eff_target,
            Some(editor.lab_aim_pos),
            step_num,
            &mut events,
        );
        match_res.match_state.events.extend(events);
    }

    editor.last_fired_ghost = Some(LabFiredGhost {
        card_id: card.id,
        origin: caster_pos,
        aim_dir,
        ttl: 0.45,
        max_ttl: 0.45,
    });
    editor.sim_paused = false;
    match_res.match_state.arena.hitstop_enabled = !editor.lab_mode && match_res.sim_speed != SimSpeed::Instant;
}

pub fn lab_input_system(
    time: Res<Time>,
    windows: Query<&Window>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    vp: Res<PitchViewport>,
    mut egui_ctx: EguiContexts,
    mut editor: ResMut<EditorState>,
    mut match_res: ResMut<MatchResource>,
) {
    let dt = time.delta_secs();
    if let Some(mut g) = editor.last_fired_ghost {
        g.ttl -= dt;
        editor.last_fired_ghost = if g.ttl > 0.0 { Some(g) } else { None };
    }

    if !editor.open {
        if editor.lab_initialized {
            exit_lab_arena(&mut editor, &mut match_res);
        }
        return;
    }

    if editor.lab_mode && !editor.lab_initialized {
        setup_lab_arena(&mut editor, &mut match_res);
    } else if !editor.lab_mode && editor.lab_initialized {
        exit_lab_arena(&mut editor, &mut match_res);
    }

    if !(editor.lab_mode && editor.lab_initialized) {
        return;
    }

    // Auto-recover Dummy cleanly in Hitbox Lab so testers can spam abilities without downtime
    if editor.auto_reset_dummy {
        let dummy = match_res
            .match_state
            .arena
            .striker_mut(TeamSide::Opponent, RoleSlot::Striker);
        let d_max = dummy.derived().max_stagger;
        let respawn_time = os_core::read_db(|db| db.physics.ko_respawn_time);
        if dummy.ko_timer > 0.0 && dummy.ko_timer < 100.0 && dummy.ko_timer < (respawn_time - 0.65) {
            dummy.ko_timer = 0.0;
            dummy.pos = Vec2::new(220.0, 0.0);
            dummy.vel = Vec2::ZERO;
            dummy.hitstun_timer = 0.0;
            dummy.stagger = d_max;
            dummy.statuses.clear();
        } else if !dummy.is_ko()
            && dummy.hitstun_timer <= 0.0
            && dummy.vel.length_squared() < 40.0
            && dummy.stagger < d_max * 0.99
        {
            dummy.stagger = (dummy.stagger + d_max * dt * 1.4).min(d_max);
            dummy.statuses.clear();
        }
    }

    let ctx = egui_ctx.ctx_mut();
    let wants_ptr = ctx.wants_pointer_input() || ctx.is_pointer_over_area();
    let wants_kbd = ctx.wants_keyboard_input();

    if !wants_kbd && keys.just_pressed(KeyCode::Space) {
        fire_lab_move(&mut editor, &mut match_res, true);
    }

    let Ok(win) = windows.get_single() else {
        return;
    };
    if !wants_ptr {
        if let Some(cursor) = win.cursor_position() {
            let world_pos = Vec2::new(
                cursor.x - win.width() * 0.5,
                win.height() * 0.5 - cursor.y,
            );
            let arena_pos = vp.to_arena(world_pos);
            let inside = arena_pos.x.abs() <= ARENA_HALF_W + 40.0
                && arena_pos.y.abs() <= ARENA_HALF_H + 40.0;
            if inside {
                let clamped = Vec2::new(
                    arena_pos.x.clamp(-ARENA_HALF_W + 24.0, ARENA_HALF_W - 24.0),
                    arena_pos.y.clamp(-ARENA_HALF_H + 24.0, ARENA_HALF_H - 24.0),
                );
                if mouse.just_pressed(MouseButton::Left) {
                    let caster_p = match_res
                        .match_state
                        .arena
                        .striker(TeamSide::Player, RoleSlot::Striker)
                        .pos;
                    let dummy_p = match_res
                        .match_state
                        .arena
                        .striker(TeamSide::Opponent, RoleSlot::Striker)
                        .pos;
                    let core_p = match_res.match_state.arena.core.pos;
                    if clamped.distance(caster_p) < 46.0 {
                        editor.drag_target = Some(LabDragTarget::Caster);
                    } else if clamped.distance(dummy_p) < 46.0 {
                        editor.drag_target = Some(LabDragTarget::Dummy);
                    } else if clamped.distance(core_p) < 40.0 {
                        editor.drag_target = Some(LabDragTarget::Core);
                    } else {
                        editor.lab_aim_pos = clamped;
                    }
                }
                if mouse.just_pressed(MouseButton::Right) {
                    editor.lab_aim_pos = clamped;
                    fire_lab_move(&mut editor, &mut match_res, true);
                }
                if mouse.pressed(MouseButton::Left) {
                    if let Some(drag) = editor.drag_target {
                        match drag {
                            LabDragTarget::Caster => {
                                let st = match_res
                                    .match_state
                                    .arena
                                    .striker_mut(TeamSide::Player, RoleSlot::Striker);
                                st.pos = clamped;
                                st.vel = Vec2::ZERO;
                            }
                            LabDragTarget::Dummy => {
                                let st = match_res
                                    .match_state
                                    .arena
                                    .striker_mut(TeamSide::Opponent, RoleSlot::Striker);
                                st.pos = clamped;
                                st.vel = Vec2::ZERO;
                                editor.lab_aim_pos = clamped;
                            }
                            LabDragTarget::Core => {
                                match_res.match_state.arena.core.pos = clamped;
                                match_res.match_state.arena.core.vel = Vec2::ZERO;
                                editor.lab_aim_pos = clamped;
                            }
                        }
                    }
                }
            }
        }
    }
    if mouse.just_released(MouseButton::Left) {
        editor.drag_target = None;
    }
}

fn striker_label(id: StrikerId) -> &'static str {
    match id {
        StrikerId::Juliette => "Juliette",
        StrikerId::Dubu => "Dubu",
        StrikerId::Kai => "Kai",
        StrikerId::Estelle => "Estelle",
        StrikerId::Era => "Era",
        StrikerId::X => "X",
    }
}

fn sync_live_arena_from_db(match_res: &mut MatchResource) {
    let arena = &mut match_res.match_state.arena;
    for st in &mut arena.strikers {
        let tpl = striker_template(st.id);
        st.name = tpl.name.clone();
        st.color_rgb = tpl.color_rgb;
        st.base_stats = tpl.base_stats;
        let d = st.derived();
        st.stagger = st.stagger.min(d.max_stagger);
        st.stamina = st.stamina.min(d.max_stamina);
    }
    match_res.hand_dirty = true;
    match_res.setup_dirty = true;
    match_res.draft_dirty = true;
}

fn target_label(arena: &os_core::ArenaState, t: MoveTarget) -> String {
    match t {
        MoveTarget::None => "None (Untargeted)".to_string(),
        MoveTarget::Core => "Core".to_string(),
        MoveTarget::Striker { team, slot } => {
            let side = if team == TeamSide::Player { "You" } else { "Rival" };
            format!("{} ({} {})", arena.striker(team, slot).name, side, slot.short_label())
        }
    }
}

pub fn editor_ui_system(
    mut contexts: EguiContexts,
    mut editor: ResMut<EditorState>,
    mut match_res: ResMut<MatchResource>,
    data_dir: Res<DataDirResource>,
) {
    if !editor.open {
        return;
    }
    let ctx = contexts.ctx_mut();
    ctx.set_visuals(egui::Visuals::dark());

    // === 1. TOP ENGINE TRANSPORT & SANDBOX TOOLBAR ===
    egui::TopBottomPanel::top("editor_top_bar")
        .exact_height(38.0)
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                ui.strong("ENGINE EDITOR");
                ui.separator();

                let play_label = if editor.sim_paused { "Play" } else { "Pause" };
                if ui.button(play_label).clicked() {
                    editor.sim_paused = !editor.sim_paused;
                }
                if ui.button("+1 Tick").clicked() {
                    editor.sim_paused = true;
                    editor.step_ticks_requested = editor.step_ticks_requested.saturating_add(1);
                }
                if ui.button("+5 Ticks").clicked() {
                    editor.sim_paused = true;
                    editor.step_ticks_requested = editor.step_ticks_requested.saturating_add(5);
                }
                if matches!(match_res.match_state.phase, MatchPhase::CoachHuddle) {
                    if ui.button("Kickoff Point").clicked() {
                        match_res.pending_card_uid = None;
                        match_res.match_state.commit_huddle_and_kickoff();
                        match_res.hand_dirty = true;
                    }
                }
                ui.separator();

                for sp in SimSpeed::ALL {
                    if ui
                        .selectable_label(match_res.sim_speed == sp, sp.label())
                        .clicked()
                    {
                        match_res.sim_speed = sp;
                    }
                }
                ui.separator();

                let mut lab = editor.lab_mode;
                if ui.toggle_value(&mut lab, "Hitbox Lab").changed() {
                    editor.lab_mode = lab;
                    if lab {
                        setup_lab_arena(&mut editor, &mut match_res);
                    } else {
                        exit_lab_arena(&mut editor, &mut match_res);
                    }
                }
                if editor.lab_mode {
                    ui.checkbox(&mut editor.show_hitboxes, "Hitboxes");
                    ui.checkbox(&mut editor.show_range_rings, "Rings");
                    ui.checkbox(&mut editor.auto_reset_dummy, "Auto-Reset");
                    if ui.button("Reset Lab").clicked() {
                        reset_lab_positions(&mut editor, &mut match_res);
                    }
                } else {
                    let mut inf = match_res.match_state.arena.infinite_stamina_sandbox;
                    if ui.checkbox(&mut inf, "Inf Stamina").changed() {
                        match_res.match_state.arena.infinite_stamina_sandbox = inf;
                        match_res.hand_dirty = true;
                    }
                    if ui.button("Refill All").clicked() {
                        for s in &mut match_res.match_state.arena.strikers {
                            let d = s.derived();
                            s.ko_timer = 0.0;
                            s.stagger = d.max_stagger;
                            s.stamina = d.max_stamina;
                            s.statuses.clear();
                        }
                    }
                    if ui.button("Reset Kickoff").clicked() {
                        match_res.match_state.arena.reset_for_kickoff();
                    }
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Exit (F1)").clicked() {
                        editor.open = false;
                        if editor.lab_initialized {
                            exit_lab_arena(&mut editor, &mut match_res);
                        }
                        return;
                    }
                    if ui.button("Reset Defaults").clicked() {
                        reset_db_to_defaults();
                        sync_live_arena_from_db(&mut match_res);
                        editor.dirty = true;
                        editor.status_msg = "Reset DB to compiled defaults (unsaved)".to_string();
                    }
                    if ui.button("Reload JSON").clicked() {
                        match load_or_init_data_dir(&data_dir.0) {
                            Ok(()) => {
                                sync_live_arena_from_db(&mut match_res);
                                editor.dirty = false;
                                editor.status_msg = "Reloaded JSON from assets/data".to_string();
                            }
                            Err(e) => editor.status_msg = format!("Reload err: {}", e),
                        }
                    }
                    let save_txt = if editor.dirty {
                        "Save JSON *"
                    } else {
                        "Save JSON"
                    };
                    if ui.button(save_txt).clicked() {
                        match save_data_dir(&data_dir.0) {
                            Ok(()) => {
                                editor.dirty = false;
                                editor.status_msg = "Saved assets/data/*.json".to_string();
                            }
                            Err(e) => editor.status_msg = format!("Save err: {}", e),
                        }
                    }
                    ui.label(
                        egui::RichText::new(&editor.status_msg)
                            .small()
                            .color(if editor.dirty {
                                egui::Color32::from_rgb(245, 210, 75)
                            } else {
                                egui::Color32::from_rgb(160, 210, 175)
                            }),
                    );
                });
            });
        });

    // Reserve bottom HUD strip when Coach Huddle dock is visible
    if matches!(match_res.match_state.phase, MatchPhase::CoachHuddle)
        && !match_res.setup_open
        && !match_res.draft_open
    {
        egui::TopBottomPanel::bottom("editor_hud_reserve")
            .exact_height(176.0)
            .show_separator_line(false)
            .frame(egui::Frame::NONE)
            .show(ctx, |_ui| {});
    }

    // === 2. LEFT BROWSER (MOVES / CHARACTERS / PHYSICS) ===
    egui::SidePanel::left("editor_left_browser")
        .exact_width(290.0)
        .resizable(false)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut editor.tab, EditorTab::Moves, "Moves");
                ui.selectable_value(&mut editor.tab, EditorTab::Characters, "Characters");
                ui.selectable_value(&mut editor.tab, EditorTab::Physics, "Physics & Sim");
            });
            ui.separator();

            match editor.tab {
                EditorTab::Moves => draw_moves_browser(ui, &mut editor),
                EditorTab::Characters => draw_characters_browser(ui, &mut editor, &mut match_res),
                EditorTab::Physics => draw_physics_editor(ui, &mut editor),
            }
        });

    // === 3. RIGHT INSPECTOR (PROPERTIES & EFFECTS) ===
    egui::SidePanel::right("editor_right_inspector")
        .exact_width(360.0)
        .resizable(false)
        .show(ctx, |ui| match editor.tab {
            EditorTab::Moves | EditorTab::Physics => {
                draw_move_inspector(ui, &mut editor, &mut match_res)
            }
            EditorTab::Characters => draw_character_inspector(ui, &mut editor, &mut match_res),
        });
}

fn draw_moves_browser(ui: &mut egui::Ui, editor: &mut EditorState) {
    ui.horizontal(|ui| {
        if ui.button("+ New Move").clicked() {
            let new_id = create_custom_move(None);
            editor.selected_card = new_id;
            editor.dirty = true;
            editor.status_msg = "Created custom move".to_string();
        }
        if ui.button("Duplicate").clicked() {
            let new_id = create_custom_move(Some(editor.selected_card));
            editor.selected_card = new_id;
            editor.dirty = true;
            editor.status_msg = "Duplicated move".to_string();
        }
    });
    ui.horizontal(|ui| {
        ui.label("Search:");
        ui.text_edit_singleline(&mut editor.card_search);
    });
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut editor.move_filter, MoveFilter::All, "All");
        for sid in all_strikers() {
            ui.selectable_value(
                &mut editor.move_filter,
                MoveFilter::Striker(sid),
                striker_label(sid),
            );
        }
        ui.selectable_value(&mut editor.move_filter, MoveFilter::Generic, "Generic");
        ui.selectable_value(&mut editor.move_filter, MoveFilter::Coach, "Coach");
        ui.selectable_value(&mut editor.move_filter, MoveFilter::CustomOnly, "Custom");
    });
    ui.separator();

    let search_lc = editor.card_search.to_lowercase();
    let list: Vec<(CardId, String, f32)> = read_db(|db| {
        db.cards
            .iter()
            .filter(|c| {
                if !search_lc.is_empty() && !c.name.to_lowercase().contains(&search_lc) {
                    return false;
                }
                match editor.move_filter {
                    MoveFilter::All => true,
                    MoveFilter::Striker(s) => {
                        (0..3).any(|p| os_core::archetype_cards_for_path(s, p).contains(&c.id))
                            || (matches!(c.id, CardId::Custom(_)) && c.striker_hint == Some(s))
                    }
                    MoveFilter::Generic => c.origin == CardOrigin::Generic && c.striker_hint.is_none(),
                    MoveFilter::Coach => c.origin == CardOrigin::Coach,
                    MoveFilter::CustomOnly => matches!(c.id, CardId::Custom(_)),
                }
            })
            .map(|c| (c.id, c.name.clone(), c.stamina_cost))
            .collect()
    });

    egui::ScrollArea::vertical().show(ui, |ui| {
        for (cid, name, stam) in list {
            let prefix = if matches!(cid, CardId::Custom(_)) {
                "*"
            } else {
                ""
            };
            let label = format!("{prefix}[{:.0}] {}", stam, name);
            if ui
                .selectable_label(editor.selected_card == cid, label)
                .clicked()
            {
                editor.selected_card = cid;
            }
        }
    });
}

fn draw_characters_browser(
    ui: &mut egui::Ui,
    editor: &mut EditorState,
    match_res: &mut MatchResource,
) {
    ui.strong("Roster Characters");
    for sid in all_strikers() {
        let tpl = striker_template(sid);
        let label = format!("{} — {}", tpl.name, tpl.archetype);
        if ui
            .selectable_label(editor.selected_striker == sid, label)
            .clicked()
        {
            editor.selected_striker = sid;
        }
    }

    ui.separator();
    ui.strong("Live Pitch Lineup Swap");
    for team in [TeamSide::Player, TeamSide::Opponent] {
        let t_lbl = if team == TeamSide::Player {
            "Your Club"
        } else {
            "Rival Club"
        };
        ui.label(t_lbl);
        for slot in RoleSlot::ALL {
            let cur_id = match_res.match_state.arena.striker(team, slot).id;
            let mut next_id = cur_id;
            egui::ComboBox::from_id_salt(("lineup", team, slot))
                .selected_text(format!("[{}] {}", slot.short_label(), striker_label(cur_id)))
                .show_ui(ui, |ui| {
                    for sid in all_strikers() {
                        ui.selectable_value(&mut next_id, sid, striker_label(sid));
                    }
                });
            if next_id != cur_id {
                let pos = match_res.match_state.arena.striker(team, slot).pos;
                let mut replacement = StrikerEntity::from_template(next_id, team, slot, pos);
                replacement.facing = Vec2::new(team.forward_x(), 0.0);
                *match_res.match_state.arena.striker_mut(team, slot) = replacement;
                if team == TeamSide::Player {
                    match_res.club.strikers[slot.index()].id = next_id;
                }
                match_res.hand_dirty = true;
                match_res.setup_dirty = true;
            }
        }
    }
}

fn draw_physics_editor(ui: &mut egui::Ui, editor: &mut EditorState) {
    let mut phys = os_core::physics_config();
    let before = phys.clone();

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.strong("Knockback & KOs");
        ui.add(egui::DragValue::new(&mut phys.ko_speed_threshold).prefix("KO Speed: ").speed(2.0));
        ui.add(egui::DragValue::new(&mut phys.staggered_ko_threshold).prefix("Staggered KO Speed: ").speed(2.0));
        ui.add(egui::DragValue::new(&mut phys.kb_resist_per_resilience).prefix("KB Resist/Res: ").speed(0.0002));
        ui.add(egui::DragValue::new(&mut phys.kb_missing_stag_linear).prefix("Missing Stag Lin: ").speed(0.02));
        ui.add(egui::DragValue::new(&mut phys.kb_missing_stag_quad).prefix("Missing Stag Quad: ").speed(0.02));
        ui.add(egui::DragValue::new(&mut phys.staggered_kb_mult).prefix("Staggered KB Mult: ").speed(0.05));
        ui.add(egui::DragValue::new(&mut phys.guard_max_kb_reduction).prefix("Guard Max KB Abs: ").speed(0.02));
        ui.add(egui::DragValue::new(&mut phys.kb_drag_normal).prefix("KB Drag: ").speed(0.05));
        ui.add(egui::DragValue::new(&mut phys.kb_drag_staggered).prefix("KB Drag (Stag): ").speed(0.05));
        ui.add(egui::DragValue::new(&mut phys.max_kb_speed_base).prefix("Max KB Speed: ").speed(10.0));
        ui.add(egui::DragValue::new(&mut phys.max_kb_speed_staggered).prefix("Max KB (Stag): ").speed(10.0));

        ui.separator();
        ui.strong("Core, Goalie & Hit-Stun");
        ui.add(egui::DragValue::new(&mut phys.max_core_speed).prefix("Max Core Speed: ").speed(10.0));
        ui.add(egui::DragValue::new(&mut phys.goalie_strike_cooldown_mult).prefix("Goalie CD Mult: ").speed(0.02));
        ui.add(egui::DragValue::new(&mut phys.hitstop_light_secs).prefix("Light Hitstop (s): ").speed(0.005));
        ui.add(egui::DragValue::new(&mut phys.hitstop_heavy_secs).prefix("Heavy Hitstop (s): ").speed(0.005));
        ui.add(egui::DragValue::new(&mut phys.hitstop_ko_secs).prefix("KO Hitstop (s): ").speed(0.005));
        ui.add(egui::DragValue::new(&mut phys.hitstop_cooldown_secs).prefix("Hitstop CD (s): ").speed(0.01));
        ui.add(egui::DragValue::new(&mut phys.hitstun_light_secs).prefix("Light Hitstun (s): ").speed(0.01));
        ui.add(egui::DragValue::new(&mut phys.hitstun_heavy_secs).prefix("Heavy Hitstun (s): ").speed(0.01));

        ui.separator();
        ui.strong("Stamina & Evade");
        ui.add(egui::DragValue::new(&mut phys.evade_stamina_cost).prefix("Evade Stam Cost: ").speed(1.0));
        ui.add(egui::DragValue::new(&mut phys.evade_cooldown_secs).prefix("Evade Cooldown (s): ").speed(0.1));
        ui.add(egui::DragValue::new(&mut phys.stamina_base_pool).prefix("Base Stamina: ").speed(1.0));
        ui.add(egui::DragValue::new(&mut phys.stamina_per_endurance).prefix("Stam/Endurance: ").speed(0.02));
        ui.add(egui::DragValue::new(&mut phys.stamina_regen_base).prefix("Base Stam Regen: ").speed(0.1));
        ui.add(egui::DragValue::new(&mut phys.kickoff_stamina_recovery_ratio).prefix("Kickoff Stam Rec: ").speed(0.02));

        ui.separator();
        ui.strong("Burn & Wildfire");
        ui.add(egui::DragValue::new(&mut phys.burn_dps_per_stack).prefix("Burn DPS/Stack: ").speed(0.5));
        ui.add(egui::DragValue::new(&mut phys.burn_max_stacks).prefix("Max Burn Stacks: ").speed(0.5));
        ui.add(egui::DragValue::new(&mut phys.burn_regen_mult).prefix("Burn Regen Mult: ").speed(0.02));
        ui.add(egui::DragValue::new(&mut phys.wildfire_splash_damage).prefix("Wildfire Splash Dmg: ").speed(1.0));
        ui.add(egui::DragValue::new(&mut phys.wildfire_splash_radius).prefix("Wildfire Radius: ").speed(2.0));

        ui.separator();
        if ui.button("Run Quick 18-Match Balance Check").clicked() {
            editor.balance_summary = run_quick_balance_check();
        }
        if !editor.balance_summary.is_empty() {
            ui.monospace(&editor.balance_summary);
        }
    });

    if phys != before {
        write_db(|db| db.physics = phys);
        editor.dirty = true;
    }
}

fn run_quick_balance_check() -> String {
    let mut wins = [0_usize; 6];
    let mut games = [0_usize; 6];
    let mut saves = 0_usize;
    let pairs = [
        ([StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette], [StrikerId::Era, StrikerId::Kai, StrikerId::X]),
        ([StrikerId::Dubu, StrikerId::Kai, StrikerId::X], [StrikerId::Era, StrikerId::Estelle, StrikerId::Juliette]),
        ([StrikerId::Dubu, StrikerId::Kai, StrikerId::Juliette], [StrikerId::Era, StrikerId::Estelle, StrikerId::X]),
    ];
    let all = all_strikers();
    for (p_idx, &(p_ids, o_ids)) in pairs.iter().enumerate() {
        for rep in 0..6 {
            let mut m = MatchState::new_seeded(p_ids, o_ids, 9000 + p_idx as u64 * 31 + rep as u64, MatchConfig::default());
            for _ in 0..12 {
                if matches!(m.phase, MatchPhase::MatchOver { .. }) {
                    break;
                }
                if matches!(m.phase, MatchPhase::CoachHuddle) {
                    let mut tmp = m.player_coach.clone();
                    ai::plan_opponent_huddle(&mut m.arena, &mut tmp, TeamSide::Player);
                    m.player_coach.queued_card = tmp.queued_card;
                    m.player_coach.manager_plays_used = tmp.manager_plays_used;
                    m.commit_huddle_and_kickoff();
                }
                m.simulate_point_headless();
            }
            let win_side = match m.phase {
                MatchPhase::MatchOver { winner } => Some(winner),
                _ => (m.arena.player_score != m.arena.opponent_score).then_some(
                    if m.arena.player_score > m.arena.opponent_score { TeamSide::Player } else { TeamSide::Opponent }
                ),
            };
            for r in RoleSlot::ALL {
                let pe = m.arena.striker(TeamSide::Player, r);
                let oe = m.arena.striker(TeamSide::Opponent, r);
                saves += (pe.contribution.saves + oe.contribution.saves) as usize;
                let pi = all.iter().position(|x| *x == pe.id).unwrap();
                let oi = all.iter().position(|x| *x == oe.id).unwrap();
                games[pi] += 1;
                games[oi] += 1;
                if win_side == Some(TeamSide::Player) {
                    wins[pi] += 1;
                } else if win_side == Some(TeamSide::Opponent) {
                    wins[oi] += 1;
                }
            }
        }
    }
    let mut out = format!("18-Match Check (Saves/M: {:.1})\n", saves as f32 / 18.0);
    for (i, sid) in all.iter().enumerate() {
        let pct = (wins[i] as f32 / games[i].max(1) as f32) * 100.0;
        out.push_str(&format!("{:<9}: {:5.1}% ({}/{})\n", striker_label(*sid), pct, wins[i], games[i]));
    }
    out
}

fn draw_move_inspector(
    ui: &mut egui::Ui,
    editor: &mut EditorState,
    match_res: &mut MatchResource,
) {
    let Some(mut card) = read_db(|db| db.cards.iter().find(|c| c.id == editor.selected_card).cloned()) else {
        ui.label("Select a move in the Left Browser.");
        return;
    };
    let original = card.clone();

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.group(|ui| {
            ui.strong(if editor.lab_mode {
                "Hitbox Lab & Range Tester"
            } else {
                "Live Sandbox Cast"
            });
            if editor.lab_mode {
                ui.label(
                    egui::RichText::new(
                        "Drag Caster / Dummy / Core on pitch | Click to Aim | Right-Click or [Space] fires",
                    )
                    .small()
                    .color(egui::Color32::from_rgb(165, 215, 245)),
                );
                let caster_p = match_res
                    .match_state
                    .arena
                    .striker(TeamSide::Player, RoleSlot::Striker)
                    .pos;
                let dummy_p = match_res
                    .match_state
                    .arena
                    .striker(TeamSide::Opponent, RoleSlot::Striker)
                    .pos;
                let aim_dist = caster_p.distance(editor.lab_aim_pos);
                let dummy_dist = caster_p.distance(dummy_p);
                ui.label(
                    egui::RichText::new(format!(
                        "Aim dist: {:.0}u  |  Dummy dist: {:.0}u",
                        aim_dist, dummy_dist
                    ))
                    .small(),
                );
                ui.horizontal(|ui| {
                    if ui.button("FIRE INSTANT [Space]").clicked() {
                        fire_lab_move(editor, match_res, true);
                    }
                    if ui.button("FIRE W/ WINDUP").clicked() {
                        fire_lab_move(editor, match_res, false);
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Distance Preset:");
                    for (lbl, dx) in [("90u", 90.0_f32), ("240u", 240.0), ("420u", 420.0)] {
                        if ui.button(lbl).clicked() {
                            let cpos = match_res
                                .match_state
                                .arena
                                .striker(TeamSide::Player, RoleSlot::Striker)
                                .pos;
                            let target_p = Vec2::new(
                                (cpos.x + dx).clamp(-ARENA_HALF_W + 40.0, ARENA_HALF_W - 40.0),
                                cpos.y,
                            );
                            let d_st = match_res
                                .match_state
                                .arena
                                .striker_mut(TeamSide::Opponent, RoleSlot::Striker);
                            d_st.pos = target_p;
                            d_st.vel = Vec2::ZERO;
                            editor.lab_aim_pos = target_p;
                        }
                    }
                });
            } else {
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("test_caster")
                        .selected_text(format!(
                            "{:?} {}",
                            editor.test_caster.0,
                            editor.test_caster.1.short_label()
                        ))
                        .show_ui(ui, |ui| {
                            for t in [TeamSide::Player, TeamSide::Opponent] {
                                for r in RoleSlot::ALL {
                                    let name = match_res.match_state.arena.striker(t, r).name.clone();
                                    ui.selectable_value(
                                        &mut editor.test_caster,
                                        (t, r),
                                        format!("{:?} [{}] {}", t, r.short_label(), name),
                                    );
                                }
                            }
                        });

                    let arena = &match_res.match_state.arena;
                    egui::ComboBox::from_id_salt("test_target")
                        .selected_text(target_label(arena, editor.test_target))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut editor.test_target, MoveTarget::Core, "Core");
                            ui.selectable_value(&mut editor.test_target, MoveTarget::None, "None");
                            for t in [TeamSide::Player, TeamSide::Opponent] {
                                for r in RoleSlot::ALL {
                                    let tgt = MoveTarget::Striker { team: t, slot: r };
                                    ui.selectable_value(
                                        &mut editor.test_target,
                                        tgt,
                                        target_label(arena, tgt),
                                    );
                                }
                            }
                        });
                });

                ui.horizontal(|ui| {
                    if ui.button("TEST-CAST ON PITCH").clicked() {
                        fire_lab_move(editor, match_res, false);
                    }
                    if ui.button("+ Add to Hand").clicked() {
                        if card.origin == CardOrigin::Coach {
                            let uid = match_res.match_state.player_coach.deck.next_uid.max(10000);
                            match_res.match_state.player_coach.deck.next_uid = uid + 1;
                            match_res
                                .match_state
                                .player_coach
                                .deck
                                .hand
                                .push(CardInstance::new(uid, card.id, CardOwner::Manager));
                        } else {
                            let (team, slot) = editor.test_caster;
                            let st = match_res.match_state.arena.striker_mut(team, slot);
                            let uid = st.personal_deck.next_uid.max(10000);
                            st.personal_deck.next_uid = uid + 1;
                            st.personal_deck.hand.push(CardInstance::new(
                                uid,
                                card.id,
                                CardOwner::Striker(slot),
                            ));
                        }
                        match_res.hand_dirty = true;
                    }
                });
            }
        });

        ui.separator();
        ui.strong("Move Properties");
        ui.horizontal(|ui| {
            ui.label("Name:");
            ui.text_edit_singleline(&mut card.name);
        });
        ui.label("Summary:");
        ui.text_edit_multiline(&mut card.summary);

        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut card.stamina_cost).prefix("Stam: ").range(0.0..=100.0));
            ui.add(egui::DragValue::new(&mut card.min_tempo_to_cast).prefix("MinTempo: ").range(0..=6));
            ui.add(egui::DragValue::new(&mut card.draw_on_play).prefix("Draw: ").range(0..=5));
            ui.checkbox(&mut card.take_aim, "Take Aim");
            ui.checkbox(&mut card.exhausts, "Exhaust");
        });

        egui::ComboBox::from_label("Category")
            .selected_text(card.category.label())
            .show_ui(ui, |ui| {
                for cat in [
                    CardCategory::StrikePlay,
                    CardCategory::RushPlay,
                    CardCategory::RangedPlay,
                    CardCategory::DefensePlay,
                    CardCategory::TempoPlay,
                    CardCategory::CoachTactic,
                ] {
                    ui.selectable_value(&mut card.category, cat, cat.label());
                }
            });

        egui::ComboBox::from_label("Target Rule")
            .selected_text(format!("{:?}", card.target_rule))
            .show_ui(ui, |ui| {
                for tr in [
                    TargetRule::Untargeted,
                    TargetRule::CoreOrCharacter,
                    TargetRule::AllyCharacter,
                    TargetRule::EnemyCharacter,
                ] {
                    ui.selectable_value(&mut card.target_rule, tr, format!("{:?}", tr));
                }
            });

        egui::ComboBox::from_label("Striker Hint")
            .selected_text(card.striker_hint.map(striker_label).unwrap_or("Generic / Any"))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut card.striker_hint, None, "Generic / Any");
                for sid in all_strikers() {
                    ui.selectable_value(&mut card.striker_hint, Some(sid), striker_label(sid));
                }
            });

        ui.collapsing("Move Tags", |ui| {
            ui.horizontal_wrapped(|ui| {
                for tag in [
                    MoveTag::Burn,
                    MoveTag::Combo,
                    MoveTag::Mobility,
                    MoveTag::Strike,
                    MoveTag::Defense,
                    MoveTag::Support,
                    MoveTag::Berserker,
                    MoveTag::Slayer,
                    MoveTag::Nemesis,
                    MoveTag::Sniper,
                    MoveTag::Freeze,
                    MoveTag::CoreCtrl,
                    MoveTag::Chef,
                    MoveTag::Wall,
                    MoveTag::Swarm,
                    MoveTag::Hex,
                    MoveTag::Combust,
                    MoveTag::Tempo,
                    MoveTag::WeightShift,
                    MoveTag::ShotCaller,
                    MoveTag::Marked,
                ] {
                    let mut present = card.tags.contains(&tag);
                    if ui.checkbox(&mut present, tag.label()).changed() {
                        if present {
                            if !card.tags.contains(&tag) {
                                card.tags.push(tag);
                            }
                        } else {
                            card.tags.retain(|t| *t != tag);
                        }
                    }
                }
            });
        });

        ui.separator();
        ui.horizontal(|ui| {
            ui.strong(format!("Effects ({})", card.effects.len()));
            if ui.button("+ Add Effect").clicked() {
                card.effects.push(CardEffect::MeleeStrike {
                    range: 165.0,
                    half_width: 60.0,
                    damage: 140.0,
                    knockback: 320.0,
                    core_speed: 840.0,
                    is_radial: false,
                    strike_mod: StrikeMod::default(),
                });
            }
        });

        let mut remove_idx: Option<usize> = None;
        let mut swap_pair: Option<(usize, usize)> = None;
        let len = card.effects.len();

        for i in 0..len {
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    let cur_kind = effect_kind(&card.effects[i]);
                    let mut next_kind = cur_kind;
                    egui::ComboBox::from_id_salt(("eff_kind", i))
                        .selected_text(cur_kind.label())
                        .show_ui(ui, |ui| {
                            for k in EffectKind::ALL {
                                ui.selectable_value(&mut next_kind, k, k.label());
                            }
                        });
                    if next_kind != cur_kind {
                        card.effects[i] = next_kind.default_effect();
                    }
                    if i > 0 && ui.button("^").clicked() {
                        swap_pair = Some((i, i - 1));
                    }
                    if i + 1 < len && ui.button("v").clicked() {
                        swap_pair = Some((i, i + 1));
                    }
                    if ui.button("X").clicked() {
                        remove_idx = Some(i);
                    }
                });
                draw_effect_fields(ui, &mut card.effects[i], i);
            });
        }
        if let Some((a, b)) = swap_pair {
            card.effects.swap(a, b);
        }
        if let Some(rm) = remove_idx {
            card.effects.remove(rm);
        }
    });

    if card != original {
        write_db(|db| {
            if let Some(slot) = db.cards.iter_mut().find(|c| c.id == card.id) {
                *slot = card;
            }
        });
        match_res.hand_dirty = true;
        match_res.draft_dirty = true;
        editor.dirty = true;
    }
}

fn draw_character_inspector(
    ui: &mut egui::Ui,
    editor: &mut EditorState,
    match_res: &mut MatchResource,
) {
    let sid = editor.selected_striker;
    let Some(mut tpl) = read_db(|db| db.strikers.iter().find(|s| s.id == sid).cloned()) else {
        return;
    };
    let original = tpl.clone();

    let all_cards: Vec<(CardId, String)> = read_db(|db| {
        db.cards
            .iter()
            .filter(|c| c.origin != CardOrigin::Coach)
            .map(|c| (c.id, c.name.clone()))
            .collect()
    });

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.strong(format!("Character: {}", tpl.name));
        ui.horizontal(|ui| {
            ui.label("Name:");
            ui.text_edit_singleline(&mut tpl.name);
        });
        ui.horizontal(|ui| {
            ui.label("Title:");
            ui.text_edit_singleline(&mut tpl.title);
        });
        ui.horizontal(|ui| {
            ui.label("Style:");
            ui.text_edit_singleline(&mut tpl.archetype);
        });

        ui.horizontal(|ui| {
            ui.label("Team Tint:");
            let mut rgb = [
                tpl.color_rgb[0] as f32 / 255.0,
                tpl.color_rgb[1] as f32 / 255.0,
                tpl.color_rgb[2] as f32 / 255.0,
            ];
            if ui.color_edit_button_rgb(&mut rgb).changed() {
                tpl.color_rgb = [
                    (rgb[0] * 255.0).round().clamp(0.0, 255.0) as u8,
                    (rgb[1] * 255.0).round().clamp(0.0, 255.0) as u8,
                    (rgb[2] * 255.0).round().clamp(0.0, 255.0) as u8,
                ];
            }
        });

        ui.separator();
        ui.strong("Base Attributes");
        ui.add(egui::Slider::new(&mut tpl.base_stats.resilience, 10.0..=120.0).text("Resilience"));
        ui.add(egui::Slider::new(&mut tpl.base_stats.power, 10.0..=120.0).text("Power"));
        ui.add(egui::Slider::new(&mut tpl.base_stats.endurance, 10.0..=120.0).text("Endurance"));
        ui.add(egui::Slider::new(&mut tpl.base_stats.speed, 10.0..=120.0).text("Speed"));
        ui.add(egui::Slider::new(&mut tpl.base_stats.wit, 10.0..=120.0).text("Wit"));
        ui.add(egui::Slider::new(&mut tpl.base_stats.radius, 18.0..=48.0).text("Body Radius"));

        let d = tpl.base_stats.derive(&[], &[], &[]);
        ui.collapsing("Derived Combat Stats (Read-Only)", |ui| {
            ui.monospace(format!(
                "Max Stagger:  {:5.0} | KB Resist: {:.0}%\n\
                 Power Mult:   {:5.2}x| Core Hit:  {:5.0}\n\
                 Max Stamina:  {:5.0} | Stam/Step: {:5.1}\n\
                 Move Speed:   {:5.0} | Strike CD: {:4.2}s",
                d.max_stagger,
                d.knockback_resist * 100.0,
                d.power_mult,
                d.core_hit_speed,
                d.max_stamina,
                d.stamina_regen_per_step,
                d.move_speed,
                d.strike_cooldown,
            ));
        });

        ui.separator();
        ui.strong("Archetype Names & Decks");
        let add_name = all_cards
            .iter()
            .find(|(id, _)| *id == editor.deck_add_card)
            .map(|(_, n)| n.as_str())
            .unwrap_or("Pick Card");
        egui::ComboBox::from_label("Card to Add")
            .selected_text(add_name)
            .show_ui(ui, |ui| {
                for (cid, cname) in &all_cards {
                    ui.selectable_value(&mut editor.deck_add_card, *cid, cname);
                }
            });

        for path_idx in 0..3 {
            ui.collapsing(format!("Path {}: {}", path_idx + 1, tpl.archetype_names[path_idx]), |ui| {
                ui.horizontal(|ui| {
                    ui.label("Name:");
                    ui.text_edit_singleline(&mut tpl.archetype_names[path_idx]);
                });
                let mut rm_i: Option<usize> = None;
                for (ci, &cid) in tpl.archetype_decks[path_idx].iter().enumerate() {
                    let cname = all_cards
                        .iter()
                        .find(|(id, _)| *id == cid)
                        .map(|(_, n)| n.as_str())
                        .unwrap_or("Card");
                    ui.horizontal(|ui| {
                        ui.label(format!("{}. {}", ci + 1, cname));
                        if ui.small_button("X").clicked() {
                            rm_i = Some(ci);
                        }
                    });
                }
                if let Some(i) = rm_i {
                    tpl.archetype_decks[path_idx].remove(i);
                }
                if ui.small_button("+ Add Selected Card").clicked() {
                    tpl.archetype_decks[path_idx].push(editor.deck_add_card);
                }
            });
        }

        ui.separator();
        if ui.button("Apply Decks & Stats to Live Match").clicked() {
            let mut matching_slots = Vec::new();
            for s in &mut match_res.match_state.arena.strikers {
                if s.id == sid {
                    s.base_stats = tpl.base_stats;
                    s.color_rgb = tpl.color_rgb;
                    s.name = tpl.name.clone();
                    matching_slots.push((s.team, s.role));
                }
            }
            for (team, role) in matching_slots {
                let arch = match_res.archetype_index(sid);
                let deck = tpl.archetype_decks[arch].clone();
                match_res.match_state.replace_striker_deck(team, role, &deck);
            }
            match_res.hand_dirty = true;
            match_res.setup_dirty = true;
            editor.status_msg = format!("Applied {} to match", tpl.name);
        }
    });

    if tpl != original {
        write_db(|db| {
            if let Some(slot) = db.strikers.iter_mut().find(|s| s.id == sid) {
                *slot = tpl;
            }
        });
        sync_live_arena_from_db(match_res);
        editor.dirty = true;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EffectKind {
    MeleeStrike,
    DashHit,
    SpawnProjectile,
    InstantBeam,
    BlinkAndShoot,
    LeapSlam,
    SpawnCreation,
    HealSelfStagger,
    GainSelfEnergy,
    GainGuard,
    GainDodge,
    GainRollMomentum,
    ApplySelfStatus,
    ApplyAllyStatus,
    ApplyEnemyStatus,
    RestoreAllyStamina,
    RestoreTeamStamina,
    DrawCards,
    MarkNemesis,
    SpawnTofuDish,
    SpawnButterflies,
    AmplifyTeamBuffs,
    ManipulateCore,
    SelfSacrificeStaggerPct,
    StepBackFromEnemies,
    SpawnFireRing,
    TempoFlurry,
    JudoGrapple,
    StartBlazingTrail,
    SpawnIgnitionZone,
    SpawnFireWall,
    AerialSalvo,
    ShoutAllyPressure,
    ActivateKingsPlan,
    WarpChargedShot,
    SpawnReflectionPrism,
    SpawnStealthMine,
    IceDualWarp,
    FanOfIceVolley,
    FrostLanceStab,
    ThrowSoondubu,
    SpawnTofuWall,
    TofuSmashDouble,
    MarkingShot,
    MarkSeekingBolts,
    TrueShotVolley,
    Blueprint,
}

impl EffectKind {
    const ALL: [EffectKind; 47] = [
        EffectKind::MeleeStrike,
        EffectKind::DashHit,
        EffectKind::SpawnProjectile,
        EffectKind::InstantBeam,
        EffectKind::BlinkAndShoot,
        EffectKind::LeapSlam,
        EffectKind::SpawnCreation,
        EffectKind::HealSelfStagger,
        EffectKind::GainSelfEnergy,
        EffectKind::GainGuard,
        EffectKind::GainDodge,
        EffectKind::GainRollMomentum,
        EffectKind::ApplySelfStatus,
        EffectKind::ApplyAllyStatus,
        EffectKind::ApplyEnemyStatus,
        EffectKind::RestoreAllyStamina,
        EffectKind::RestoreTeamStamina,
        EffectKind::DrawCards,
        EffectKind::MarkNemesis,
        EffectKind::SpawnTofuDish,
        EffectKind::SpawnButterflies,
        EffectKind::AmplifyTeamBuffs,
        EffectKind::ManipulateCore,
        EffectKind::SelfSacrificeStaggerPct,
        EffectKind::StepBackFromEnemies,
        EffectKind::SpawnFireRing,
        EffectKind::TempoFlurry,
        EffectKind::JudoGrapple,
        EffectKind::StartBlazingTrail,
        EffectKind::SpawnIgnitionZone,
        EffectKind::SpawnFireWall,
        EffectKind::AerialSalvo,
        EffectKind::ShoutAllyPressure,
        EffectKind::ActivateKingsPlan,
        EffectKind::WarpChargedShot,
        EffectKind::SpawnReflectionPrism,
        EffectKind::SpawnStealthMine,
        EffectKind::IceDualWarp,
        EffectKind::FanOfIceVolley,
        EffectKind::FrostLanceStab,
        EffectKind::ThrowSoondubu,
        EffectKind::SpawnTofuWall,
        EffectKind::TofuSmashDouble,
        EffectKind::MarkingShot,
        EffectKind::MarkSeekingBolts,
        EffectKind::TrueShotVolley,
        EffectKind::Blueprint,
    ];

    fn label(self) -> &'static str {
        match self {
            EffectKind::MeleeStrike => "Melee Strike",
            EffectKind::DashHit => "Dash Hit",
            EffectKind::SpawnProjectile => "Spawn Projectiles",
            EffectKind::InstantBeam => "Instant Beam",
            EffectKind::BlinkAndShoot => "Blink & Shoot",
            EffectKind::LeapSlam => "Leap Slam",
            EffectKind::SpawnCreation => "Spawn Creation",
            EffectKind::HealSelfStagger => "Heal Self Stagger",
            EffectKind::GainSelfEnergy => "Gain Energy",
            EffectKind::GainGuard => "Gain Guard",
            EffectKind::GainDodge => "Gain Dodge",
            EffectKind::GainRollMomentum => "Gain Roll Momentum",
            EffectKind::ApplySelfStatus => "Apply Self Status",
            EffectKind::ApplyAllyStatus => "Apply Ally Status",
            EffectKind::ApplyEnemyStatus => "Apply Enemy Status",
            EffectKind::RestoreAllyStamina => "Restore Ally Stamina",
            EffectKind::RestoreTeamStamina => "Restore Team Stamina",
            EffectKind::DrawCards => "Draw Cards",
            EffectKind::MarkNemesis => "Mark Nemesis",
            EffectKind::SpawnTofuDish => "Spawn Tofu Dish",
            EffectKind::SpawnButterflies => "Spawn Butterflies",
            EffectKind::AmplifyTeamBuffs => "Amplify Team Buffs",
            EffectKind::ManipulateCore => "Manipulate Core",
            EffectKind::SelfSacrificeStaggerPct => "Self Sacrifice Stagger%",
            EffectKind::StepBackFromEnemies => "Step Back",
            EffectKind::SpawnFireRing => "Spawn Fire Ring",
            EffectKind::TempoFlurry => "Tempo Flurry",
            EffectKind::JudoGrapple => "Judo Grapple",
            EffectKind::StartBlazingTrail => "Start Blazing Trail",
            EffectKind::SpawnIgnitionZone => "Spawn Ignition Zone",
            EffectKind::SpawnFireWall => "Spawn Fire Wall",
            EffectKind::AerialSalvo => "Aerial Salvo",
            EffectKind::ShoutAllyPressure => "Shout Ally Pressure",
            EffectKind::ActivateKingsPlan => "Activate King's Plan",
            EffectKind::WarpChargedShot => "Warp Charged Shot",
            EffectKind::SpawnReflectionPrism => "Reflection Prism",
            EffectKind::SpawnStealthMine => "Stealth Mine",
            EffectKind::IceDualWarp => "Ice Dual Warp",
            EffectKind::FanOfIceVolley => "Fan of Ice",
            EffectKind::FrostLanceStab => "Frost Lance",
            EffectKind::ThrowSoondubu => "Throw Soondubu",
            EffectKind::SpawnTofuWall => "Spawn Tofu Wall",
            EffectKind::TofuSmashDouble => "Tofu Smash (2-Hit)",
            EffectKind::MarkingShot => "Marking Shot",
            EffectKind::MarkSeekingBolts => "Mark-Seeking Bolts",
            EffectKind::TrueShotVolley => "True Shot Volley",
            EffectKind::Blueprint => "Data Blueprint",
        }
    }

    fn default_effect(self) -> CardEffect {
        match self {
            EffectKind::MeleeStrike => CardEffect::MeleeStrike {
                range: 170.0,
                half_width: 65.0,
                damage: 140.0,
                knockback: 320.0,
                core_speed: 840.0,
                is_radial: false,
                strike_mod: StrikeMod::default(),
            },
            EffectKind::DashHit => CardEffect::DashHit {
                distance: 260.0,
                speed: 780.0,
                damage: 120.0,
                knockback: 300.0,
                core_speed: 820.0,
                shield_self: false,
                dash_mod: DashMod::default(),
            },
            EffectKind::SpawnProjectile => CardEffect::SpawnProjectile {
                count: 1,
                spread_rad: 0.0,
                burst_interval: 0.0,
                speed: 840.0,
                radius: 15.0,
                lifetime: 1.0,
                damage: 130.0,
                knockback: 260.0,
                core_speed: 860.0,
                pierce_players: false,
                slow_on_hit: false,
                burn_stacks: 0.0,
                chill_stacks: 0.0,
                apply_shrunk_hex: false,
                homing_strength: 0.0,
                ally_shield_on_pass: 0.0,
                curve_spin: 0.0,
                explode_radius: 0.0,
                combust_on_hit: false,
            },
            EffectKind::InstantBeam => CardEffect::InstantBeam {
                range: 720.0,
                half_width: 30.0,
                damage: 150.0,
                knockback: 300.0,
                core_speed: 900.0,
                long_range_mult: 0.0,
                chill_stacks: 0.0,
                lifesteal: 0.0,
                drain_enemy_stamina: 0.0,
                per_buffed_ally_dmg: 0.0,
            },
            EffectKind::BlinkAndShoot => CardEffect::BlinkAndShoot {
                damage: 130.0,
                knockback: 260.0,
                core_speed: 900.0,
                spin_overcharge: false,
                refund_stam_on_core: 0.0,
            },
            EffectKind::LeapSlam => CardEffect::LeapSlam {
                radius: 115.0,
                damage: 165.0,
                knockback: 380.0,
                core_speed: 860.0,
                spawn_creation: false,
                burn_aoe: 0.0,
                ignite_core: false,
            },
            EffectKind::SpawnCreation => CardEffect::SpawnCreation {
                radius: 44.0,
                duration: 4.5,
            },
            EffectKind::HealSelfStagger => CardEffect::HealSelfStagger {
                base: 120.0,
                resilience_mult: 2.5,
            },
            EffectKind::GainSelfEnergy => CardEffect::GainSelfEnergy(25.0),
            EffectKind::GainGuard => CardEffect::GainGuard {
                base: 110.0,
                per_combo: 0.0,
            },
            EffectKind::GainDodge => CardEffect::GainDodge {
                charges: 1,
                duration: 3.5,
            },
            EffectKind::GainRollMomentum => CardEffect::GainRollMomentum {
                stacks: 1.0,
                duration: 4.5,
            },
            EffectKind::ApplySelfStatus => CardEffect::ApplySelfStatus {
                status: StatusKind::Haste,
                duration: 2.5,
                potency: 1.0,
            },
            EffectKind::ApplyAllyStatus => CardEffect::ApplyAllyStatus {
                status: StatusKind::Empowered,
                duration: 2.5,
                potency: 1.0,
                all_allies: false,
            },
            EffectKind::ApplyEnemyStatus => CardEffect::ApplyEnemyStatus {
                status: StatusKind::Marked,
                duration: 3.0,
                potency: 1.0,
            },
            EffectKind::RestoreAllyStamina => CardEffect::RestoreAllyStamina {
                amount: 25.0,
                restore_stagger: 160.0,
            },
            EffectKind::RestoreTeamStamina => CardEffect::RestoreTeamStamina(18.0),
            EffectKind::DrawCards => CardEffect::DrawCards(1),
            EffectKind::MarkNemesis => CardEffect::MarkNemesis { duration: 4.5 },
            EffectKind::SpawnTofuDish => CardEffect::SpawnTofuDish {
                count: 1,
                heal_stagger: 170.0,
                restore_stamina: 12.0,
                grant_wildfire: false,
                grant_supercharge: false,
            },
            EffectKind::SpawnButterflies => CardEffect::SpawnButterflies {
                count: 3,
                damage: 70.0,
                core_speed: 800.0,
                slow_on_hit: false,
                ally_shield: 50.0,
            },
            EffectKind::AmplifyTeamBuffs => CardEffect::AmplifyTeamBuffs {
                extra_duration: 1.5,
                team_guard: 60.0,
                self_supercharge_if_two: true,
            },
            EffectKind::ManipulateCore => CardEffect::ManipulateCore {
                redirect_to_goal: false,
                min_speed: 900.0,
                curve_spin: 420.0,
                accel_duration: 2.0,
                overcharge: false,
            },
            EffectKind::SelfSacrificeStaggerPct => CardEffect::SelfSacrificeStaggerPct(0.15),
            EffectKind::StepBackFromEnemies => CardEffect::StepBackFromEnemies(110.0),
            EffectKind::SpawnFireRing => CardEffect::SpawnFireRing {
                radius: 175.0,
                thickness: 26.0,
                duration: 4.5,
                slam_damage: 135.0,
                slam_knockback: 310.0,
                burn_on_cross: 1.0,
            },
            EffectKind::TempoFlurry => CardEffect::TempoFlurry {
                flurry_range: 135.0,
                flurry_half_width: 56.0,
                flurry_hits: 3,
                flurry_damage: 45.0,
                flurry_knockback: 140.0,
                kick_radius: 155.0,
                kick_damage: 120.0,
                kick_knockback: 340.0,
                core_speed: 960.0,
            },
            EffectKind::JudoGrapple => CardEffect::JudoGrapple {
                range: 145.0,
                throw_damage: 125.0,
                throw_knockback: 420.0,
                hold_damage: 105.0,
                hold_duration: 1.8,
            },
            EffectKind::StartBlazingTrail => CardEffect::StartBlazingTrail {
                duration: 3.0,
                haste_potency: 1.32,
                trail_radius: 34.0,
                segment_lifetime: 2.4,
                burn_stacks: 1.0,
            },
            EffectKind::SpawnIgnitionZone => CardEffect::SpawnIgnitionZone {
                max_cast_range: 460.0,
                radius: 112.0,
                fuse_delay: 0.50,
                active_duration: 0.38,
                damage: 92.0,
                knockback: 165.0,
                core_speed: 785.0,
                burn_stacks: 2.0,
            },
            EffectKind::SpawnFireWall => CardEffect::SpawnFireWall {
                forward_offset: 88.0,
                half_length: 118.0,
                thickness: 24.0,
                duration: 5.5,
            },
            EffectKind::AerialSalvo => CardEffect::AerialSalvo {
                leap_duration: 0.58,
                apex_height: 96.0,
                bolt_speed: 1280.0,
                bolt_radius: 17.0,
                bolt_lifetime: 1.60,
                bolt_damage: 140.0,
                bolt_knockback: 360.0,
                core_speed: 980.0,
            },
            EffectKind::ShoutAllyPressure => CardEffect::ShoutAllyPressure {
                radius: 380.0,
                stacks: 1.0,
                duration: 7.5,
            },
            EffectKind::ActivateKingsPlan => CardEffect::ActivateKingsPlan {
                duration: 6.0,
                self_pressure_stacks: 3.0,
            },
            EffectKind::WarpChargedShot => CardEffect::WarpChargedShot {
                warp_range: 320.0,
                beam_range: 960.0,
                beam_half_width: 30.0,
                damage: 125.0,
                knockback: 245.0,
                core_speed: 920.0,
                aim_windup: 0.18,
            },
            EffectKind::SpawnReflectionPrism => CardEffect::SpawnReflectionPrism {
                max_cast_range: 440.0,
                radius: 32.0,
                duration: 9.0,
            },
            EffectKind::SpawnStealthMine => CardEffect::SpawnStealthMine {
                max_cast_range: 155.0,
                trigger_radius: 44.0,
                blast_radius: 128.0,
                stealth_fade_secs: 0.65,
                duration: 14.0,
                damage: 145.0,
                knockback: 420.0,
                core_speed: 880.0,
            },
            EffectKind::IceDualWarp => CardEffect::IceDualWarp {
                warp_range: 320.0,
                aoe_radius: 135.0,
                damage: 75.0,
                knockback: 165.0,
                core_speed: 860.0,
                chill_stacks: 1.0,
            },
            EffectKind::FanOfIceVolley => CardEffect::FanOfIceVolley {
                waves: 2,
                shards_per_wave: 6,
                wave_interval: 0.22,
                spread_rad: 0.58,
                speed: 1120.0,
                radius: 13.0,
                lifetime: 1.55,
                damage: 38.0,
                knockback: 110.0,
                core_speed: 860.0,
                chill_stacks: 1.0,
            },
            EffectKind::FrostLanceStab => CardEffect::FrostLanceStab {
                range: 195.0,
                half_width: 24.0,
                damage: 145.0,
                knockback: 310.0,
                frozen_knockback: 660.0,
                core_speed: 910.0,
            },
            EffectKind::ThrowSoondubu => CardEffect::ThrowSoondubu {
                range: 420.0,
                bowl_radius: 30.0,
                duration: 9.0,
                kind: os_core::SoondubuKind::Spicy,
            },
            EffectKind::SpawnTofuWall => CardEffect::SpawnTofuWall {
                range: 380.0,
                block_count: 5,
                block_radius: 32.0,
                spacing: 54.0,
                duration: 8.5,
                heal_amount: 185.0,
            },
            EffectKind::TofuSmashDouble => CardEffect::TofuSmashDouble {
                range: 162.0,
                half_width: 68.0,
                first_damage: 95.0,
                first_knockback: 265.0,
                second_damage: 110.0,
                second_knockback: 365.0,
                second_delay: 0.18,
                core_speed: 890.0,
            },
            EffectKind::MarkingShot => CardEffect::MarkingShot {
                speed: 960.0,
                radius: 15.0,
                lifetime: 0.64,
                damage: 114.0,
                knockback: 225.0,
                core_speed: 880.0,
                mark_duration: 6.5,
            },
            EffectKind::MarkSeekingBolts => CardEffect::MarkSeekingBolts {
                count: 3,
                burst_interval: 0.11,
                speed: 960.0,
                radius: 13.0,
                lifetime: 0.64,
                damage: 38.0,
                knockback: 225.0,
                core_speed: 860.0,
                stun_duration: 0.0,
                stop_core_dead: false,
            },
            EffectKind::TrueShotVolley => CardEffect::TrueShotVolley {
                speed: 1340.0,
                radius: 18.0,
                lifetime: 1.55,
                damage: 195.0,
                knockback: 560.0,
                core_speed: 1080.0,
            },
            EffectKind::Blueprint => CardEffect::Blueprint(os_core::MoveBlueprint::default()),
        }
    }
}

fn effect_kind(e: &CardEffect) -> EffectKind {
    match e {
        CardEffect::MeleeStrike { .. } => EffectKind::MeleeStrike,
        CardEffect::DashHit { .. } => EffectKind::DashHit,
        CardEffect::SpawnProjectile { .. } => EffectKind::SpawnProjectile,
        CardEffect::InstantBeam { .. } => EffectKind::InstantBeam,
        CardEffect::BlinkAndShoot { .. } => EffectKind::BlinkAndShoot,
        CardEffect::LeapSlam { .. } => EffectKind::LeapSlam,
        CardEffect::SpawnCreation { .. } => EffectKind::SpawnCreation,
        CardEffect::HealSelfStagger { .. } => EffectKind::HealSelfStagger,
        CardEffect::GainSelfEnergy(_) => EffectKind::GainSelfEnergy,
        CardEffect::GainGuard { .. } => EffectKind::GainGuard,
        CardEffect::GainDodge { .. } => EffectKind::GainDodge,
        CardEffect::GainRollMomentum { .. } => EffectKind::GainRollMomentum,
        CardEffect::ApplySelfStatus { .. } => EffectKind::ApplySelfStatus,
        CardEffect::ApplyAllyStatus { .. } => EffectKind::ApplyAllyStatus,
        CardEffect::ApplyEnemyStatus { .. } => EffectKind::ApplyEnemyStatus,
        CardEffect::RestoreAllyStamina { .. } => EffectKind::RestoreAllyStamina,
        CardEffect::RestoreTeamStamina(_) => EffectKind::RestoreTeamStamina,
        CardEffect::DrawCards(_) => EffectKind::DrawCards,
        CardEffect::MarkNemesis { .. } => EffectKind::MarkNemesis,
        CardEffect::SpawnTofuDish { .. } => EffectKind::SpawnTofuDish,
        CardEffect::SpawnButterflies { .. } => EffectKind::SpawnButterflies,
        CardEffect::AmplifyTeamBuffs { .. } => EffectKind::AmplifyTeamBuffs,
        CardEffect::ManipulateCore { .. } => EffectKind::ManipulateCore,
        CardEffect::SelfSacrificeStaggerPct(_) => EffectKind::SelfSacrificeStaggerPct,
        CardEffect::StepBackFromEnemies(_) => EffectKind::StepBackFromEnemies,
        CardEffect::SpawnFireRing { .. } => EffectKind::SpawnFireRing,
        CardEffect::TempoFlurry { .. } => EffectKind::TempoFlurry,
        CardEffect::JudoGrapple { .. } => EffectKind::JudoGrapple,
        CardEffect::StartBlazingTrail { .. } => EffectKind::StartBlazingTrail,
        CardEffect::SpawnIgnitionZone { .. } => EffectKind::SpawnIgnitionZone,
        CardEffect::SpawnFireWall { .. } => EffectKind::SpawnFireWall,
        CardEffect::AerialSalvo { .. } => EffectKind::AerialSalvo,
        CardEffect::ShoutAllyPressure { .. } => EffectKind::ShoutAllyPressure,
        CardEffect::ActivateKingsPlan { .. } => EffectKind::ActivateKingsPlan,
        CardEffect::WarpChargedShot { .. } => EffectKind::WarpChargedShot,
        CardEffect::SpawnReflectionPrism { .. } => EffectKind::SpawnReflectionPrism,
        CardEffect::SpawnStealthMine { .. } => EffectKind::SpawnStealthMine,
        CardEffect::IceDualWarp { .. } => EffectKind::IceDualWarp,
        CardEffect::FanOfIceVolley { .. } => EffectKind::FanOfIceVolley,
        CardEffect::FrostLanceStab { .. } => EffectKind::FrostLanceStab,
        CardEffect::ThrowSoondubu { .. } => EffectKind::ThrowSoondubu,
        CardEffect::SpawnTofuWall { .. } => EffectKind::SpawnTofuWall,
        CardEffect::TofuSmashDouble { .. } => EffectKind::TofuSmashDouble,
        CardEffect::MarkingShot { .. } => EffectKind::MarkingShot,
        CardEffect::MarkSeekingBolts { .. } => EffectKind::MarkSeekingBolts,
        CardEffect::TrueShotVolley { .. } => EffectKind::TrueShotVolley,
        CardEffect::Blueprint(_) => EffectKind::Blueprint,
    }
}

fn status_combo(ui: &mut egui::Ui, id_salt: (&str, usize), status: &mut StatusKind) {
    egui::ComboBox::from_id_salt(id_salt)
        .selected_text(format!("{:?}", status))
        .show_ui(ui, |ui| {
            for s in os_core::StatusKind::ALL {
                ui.selectable_value(status, s, format!("{:?}", s));
            }
        });
}

fn draw_effect_fields(ui: &mut egui::Ui, eff: &mut CardEffect, idx: usize) {
    match eff {
        CardEffect::MeleeStrike {
            range,
            half_width,
            damage,
            knockback,
            core_speed,
            is_radial,
            strike_mod,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(5.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(range).prefix("Rng: ").speed(2.0));
                ui.add(egui::DragValue::new(half_width).prefix("HalfW: ").speed(2.0));
                ui.checkbox(is_radial, "Radial");
            });
            ui.push_id(("smod", idx), |ui| {
                ui.collapsing("Strike Modifiers", |ui| {
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut strike_mod.hits).prefix("Hits: ").range(1..=6));
                        ui.add(egui::DragValue::new(&mut strike_mod.burn_on_hit).prefix("Burn: ").speed(0.5));
                        ui.add(egui::DragValue::new(&mut strike_mod.chill_on_hit).prefix("Chill: ").speed(0.5));
                    });
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut strike_mod.bonus_dmg_per_burn).prefix("+Dmg/Burn: "));
                        ui.add(egui::DragValue::new(&mut strike_mod.bonus_kb_per_burn).prefix("+KB/Burn: "));
                    });
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut strike_mod.bonus_dmg_per_combo).prefix("+Dmg/Combo: "));
                        ui.add(egui::DragValue::new(&mut strike_mod.guard_on_hit).prefix("Guard: "));
                    });
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut strike_mod.lifesteal).prefix("Lifesteal: ").speed(0.05));
                        ui.add(egui::DragValue::new(&mut strike_mod.close_range_mult).prefix("Close+: ").speed(0.05));
                        ui.add(egui::DragValue::new(&mut strike_mod.long_range_mult).prefix("Long+: ").speed(0.05));
                    });
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut strike_mod.refund_stam_if_burned).prefix("StamIfBurn: "));
                        ui.add(egui::DragValue::new(&mut strike_mod.draw_next_if_burned).prefix("DrawIfBurn: "));
                    });
                });
            });
        }
        CardEffect::DashHit {
            distance,
            speed,
            damage,
            knockback,
            core_speed,
            shield_self,
            dash_mod,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(5.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(distance).prefix("Dist: ").speed(2.0));
                ui.add(egui::DragValue::new(speed).prefix("Spd: ").speed(5.0));
                ui.checkbox(shield_self, "Shield Self");
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut dash_mod.hits).prefix("Hits: ").range(1..=5));
                ui.add(egui::DragValue::new(&mut dash_mod.burn_on_hit).prefix("Burn: ").speed(0.5));
                ui.checkbox(&mut dash_mod.ignite_core, "Ignite Core");
                ui.checkbox(&mut dash_mod.spin_core, "Spin Core");
            });
        }
        CardEffect::SpawnProjectile {
            count,
            spread_rad,
            burst_interval,
            speed,
            radius,
            lifetime,
            damage,
            knockback,
            core_speed,
            pierce_players,
            slow_on_hit,
            burn_stacks,
            chill_stacks,
            apply_shrunk_hex,
            homing_strength,
            ally_shield_on_pass,
            curve_spin,
            explode_radius,
            combust_on_hit,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(count).prefix("Count: ").range(1..=10));
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(5.0));
                ui.add(egui::DragValue::new(speed).prefix("Spd: ").speed(5.0));
                ui.add(egui::DragValue::new(radius).prefix("Rad: ").speed(0.5));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(lifetime).prefix("Life: ").speed(0.05));
                ui.add(egui::DragValue::new(spread_rad).prefix("Spread: ").speed(0.02));
                ui.add(egui::DragValue::new(burst_interval).prefix("BurstDt: ").speed(0.01));
                ui.add(egui::DragValue::new(homing_strength).prefix("Home: ").speed(0.1));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(burn_stacks).prefix("Burn: ").speed(0.5));
                ui.add(egui::DragValue::new(chill_stacks).prefix("Chill: ").speed(0.5));
                ui.add(egui::DragValue::new(explode_radius).prefix("ExplodeR: ").speed(2.0));
                ui.add(egui::DragValue::new(ally_shield_on_pass).prefix("AllyGrd: ").speed(2.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(curve_spin).prefix("Curve: ").speed(10.0));
                ui.checkbox(combust_on_hit, "Combust");
                ui.checkbox(pierce_players, "Pierce");
                ui.checkbox(slow_on_hit, "Slow");
                ui.checkbox(apply_shrunk_hex, "Hex");
            });
        }
        CardEffect::InstantBeam {
            range,
            half_width,
            damage,
            knockback,
            core_speed,
            long_range_mult,
            chill_stacks,
            ..
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(5.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(range).prefix("Rng: ").speed(5.0));
                ui.add(egui::DragValue::new(half_width).prefix("HalfW: ").speed(1.0));
                ui.add(egui::DragValue::new(long_range_mult).prefix("Long+: ").speed(0.05));
                ui.add(egui::DragValue::new(chill_stacks).prefix("Chill: ").speed(0.5));
            });
        }
        CardEffect::BlinkAndShoot {
            damage,
            knockback,
            core_speed,
            spin_overcharge,
            refund_stam_on_core,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(5.0));
            });
            ui.horizontal(|ui| {
                ui.checkbox(spin_overcharge, "Overcharge");
                ui.add(egui::DragValue::new(refund_stam_on_core).prefix("CoreStam+: ").speed(1.0));
            });
        }
        CardEffect::LeapSlam {
            radius,
            damage,
            knockback,
            core_speed,
            spawn_creation,
            burn_aoe,
            ignite_core,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(5.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(radius).prefix("Rad: ").speed(2.0));
                ui.add(egui::DragValue::new(burn_aoe).prefix("BurnAoE: ").speed(0.5));
                ui.checkbox(spawn_creation, "SpawnTofu");
                ui.checkbox(ignite_core, "Ignite");
            });
        }
        CardEffect::SpawnCreation { radius, duration } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(radius).prefix("Rad: ").speed(1.0));
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
            });
        }
        CardEffect::HealSelfStagger { base, resilience_mult } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(base).prefix("BaseHeal: ").speed(5.0));
                ui.add(egui::DragValue::new(resilience_mult).prefix("ResMult: ").speed(0.1));
            });
        }
        CardEffect::GainSelfEnergy(e)
        | CardEffect::RestoreTeamStamina(e)
        | CardEffect::SelfSacrificeStaggerPct(e)
        | CardEffect::StepBackFromEnemies(e) => {
            ui.add(egui::DragValue::new(e).prefix("Value: ").speed(1.0));
        }
        CardEffect::GainGuard { base, per_combo } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(base).prefix("Guard: ").speed(5.0));
                ui.add(egui::DragValue::new(per_combo).prefix("/Combo: ").speed(2.0));
            });
        }
        CardEffect::GainDodge { charges, duration } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(charges).prefix("Charges: ").range(1..=5));
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
            });
        }
        CardEffect::GainRollMomentum { stacks, duration } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(stacks).prefix("Stacks: ").speed(0.5));
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
            });
        }
        CardEffect::ApplySelfStatus { status, duration, potency }
        | CardEffect::ApplyEnemyStatus { status, duration, potency } => {
            ui.horizontal(|ui| {
                status_combo(ui, ("stat", idx), status);
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
                ui.add(egui::DragValue::new(potency).prefix("Pot: ").speed(0.1));
            });
        }
        CardEffect::ApplyAllyStatus { status, duration, potency, all_allies } => {
            ui.horizontal(|ui| {
                status_combo(ui, ("allystat", idx), status);
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
                ui.add(egui::DragValue::new(potency).prefix("Pot: ").speed(0.1));
                ui.checkbox(all_allies, "Squad");
            });
        }
        CardEffect::RestoreAllyStamina { amount, restore_stagger } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(amount).prefix("Stam: ").speed(1.0));
                ui.add(egui::DragValue::new(restore_stagger).prefix("Heal: ").speed(5.0));
            });
        }
        CardEffect::DrawCards(n) => {
            ui.add(egui::DragValue::new(n).prefix("Draw: ").range(0..=5));
        }
        CardEffect::MarkNemesis { duration } => {
            ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
        }
        CardEffect::SpawnTofuDish {
            count,
            heal_stagger,
            restore_stamina,
            grant_wildfire,
            grant_supercharge,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(count).prefix("Count: ").range(1..=4));
                ui.add(egui::DragValue::new(heal_stagger).prefix("Heal: ").speed(5.0));
                ui.add(egui::DragValue::new(restore_stamina).prefix("Stam: ").speed(1.0));
            });
            ui.horizontal(|ui| {
                ui.checkbox(grant_wildfire, "Wildfire");
                ui.checkbox(grant_supercharge, "Supercharge");
            });
        }
        CardEffect::SpawnButterflies {
            count,
            damage,
            core_speed,
            slow_on_hit,
            ally_shield,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(count).prefix("Count: ").range(1..=10));
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(5.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(ally_shield).prefix("AllyGrd: ").speed(2.0));
                ui.checkbox(slow_on_hit, "Slow");
            });
        }
        CardEffect::AmplifyTeamBuffs {
            extra_duration,
            team_guard,
            self_supercharge_if_two,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(extra_duration).prefix("+Dur: ").speed(0.2));
                ui.add(egui::DragValue::new(team_guard).prefix("TeamGrd: ").speed(5.0));
                ui.checkbox(self_supercharge_if_two, "SelfSuper2+");
            });
        }
        CardEffect::ManipulateCore {
            redirect_to_goal,
            min_speed,
            curve_spin,
            accel_duration,
            overcharge,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(min_speed).prefix("MinSpd: ").speed(10.0));
                ui.add(egui::DragValue::new(curve_spin).prefix("Curve: ").speed(10.0));
                ui.add(egui::DragValue::new(accel_duration).prefix("Accel: ").speed(0.2));
            });
            ui.horizontal(|ui| {
                ui.checkbox(redirect_to_goal, "To Goal");
                ui.checkbox(overcharge, "Overcharge");
            });
        }
        CardEffect::SpawnFireRing {
            radius,
            thickness,
            duration,
            slam_damage,
            slam_knockback,
            burn_on_cross,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(radius).prefix("Rad: ").speed(2.0));
                ui.add(egui::DragValue::new(thickness).prefix("Thick: ").speed(1.0));
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(slam_damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(slam_knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(burn_on_cross).prefix("Burn: ").speed(0.5));
            });
        }
        CardEffect::TempoFlurry {
            flurry_range,
            flurry_half_width,
            flurry_hits,
            flurry_damage,
            flurry_knockback,
            kick_radius,
            kick_damage,
            kick_knockback,
            core_speed,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(flurry_range).prefix("Rng: ").speed(2.0));
                ui.add(egui::DragValue::new(flurry_half_width).prefix("HalfW: ").speed(1.0));
                ui.add(egui::DragValue::new(flurry_hits).prefix("Hits: ").range(1..=6));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(flurry_damage).prefix("FDmg: ").speed(2.0));
                ui.add(egui::DragValue::new(flurry_knockback).prefix("FKB: ").speed(5.0));
                ui.add(egui::DragValue::new(kick_radius).prefix("KRad: ").speed(2.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(kick_damage).prefix("KDmg: ").speed(2.0));
                ui.add(egui::DragValue::new(kick_knockback).prefix("KKB: ").speed(5.0));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(5.0));
            });
        }
        CardEffect::JudoGrapple {
            range,
            throw_damage,
            throw_knockback,
            hold_damage,
            hold_duration,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(range).prefix("Rng: ").speed(2.0));
                ui.add(egui::DragValue::new(throw_damage).prefix("ThrowDmg: ").speed(2.0));
                ui.add(egui::DragValue::new(throw_knockback).prefix("ThrowKB: ").speed(5.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(hold_damage).prefix("HoldDmg: ").speed(2.0));
                ui.add(egui::DragValue::new(hold_duration).prefix("HoldDur: ").speed(0.1));
            });
        }
        CardEffect::StartBlazingTrail {
            duration,
            haste_potency,
            trail_radius,
            segment_lifetime,
            burn_stacks,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.1));
                ui.add(egui::DragValue::new(haste_potency).prefix("Haste: ").speed(0.05));
                ui.add(egui::DragValue::new(trail_radius).prefix("Rad: ").speed(1.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(segment_lifetime).prefix("SegLife: ").speed(0.1));
                ui.add(egui::DragValue::new(burn_stacks).prefix("Burn: ").speed(0.5));
            });
        }
        CardEffect::SpawnIgnitionZone {
            max_cast_range,
            radius,
            fuse_delay,
            active_duration,
            damage,
            knockback,
            core_speed,
            burn_stacks,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(max_cast_range).prefix("Rng: ").speed(5.0));
                ui.add(egui::DragValue::new(radius).prefix("Rad: ").speed(2.0));
                ui.add(egui::DragValue::new(fuse_delay).prefix("Fuse: ").speed(0.05));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(active_duration).prefix("Linger: ").speed(0.05));
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(5.0));
                ui.add(egui::DragValue::new(burn_stacks).prefix("Burn: ").speed(0.5));
            });
        }
        CardEffect::SpawnFireWall {
            forward_offset,
            half_length,
            thickness,
            duration,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(forward_offset).prefix("FwdOff: ").speed(2.0));
                ui.add(egui::DragValue::new(half_length).prefix("HalfLen: ").speed(2.0));
                ui.add(egui::DragValue::new(thickness).prefix("Thick: ").speed(1.0));
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
            });
        }
        CardEffect::AerialSalvo {
            leap_duration,
            apex_height,
            bolt_speed,
            bolt_radius,
            bolt_lifetime,
            bolt_damage,
            bolt_knockback,
            core_speed,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(leap_duration).prefix("LeapDur: ").speed(0.05));
                ui.add(egui::DragValue::new(apex_height).prefix("Apex: ").speed(2.0));
                ui.add(egui::DragValue::new(bolt_speed).prefix("Spd: ").speed(15.0));
                ui.add(egui::DragValue::new(bolt_radius).prefix("Rad: ").speed(1.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(bolt_lifetime).prefix("Life: ").speed(0.05));
                ui.add(egui::DragValue::new(bolt_damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(bolt_knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(10.0));
            });
        }
        CardEffect::ShoutAllyPressure {
            radius,
            stacks,
            duration,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(radius).prefix("Rad: ").speed(5.0));
                ui.add(egui::DragValue::new(stacks).prefix("Stacks: ").speed(0.5));
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
            });
        }
        CardEffect::ActivateKingsPlan {
            duration,
            self_pressure_stacks,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
                ui.add(egui::DragValue::new(self_pressure_stacks).prefix("SelfStacks: ").speed(0.5));
            });
        }
        CardEffect::WarpChargedShot {
            warp_range,
            beam_range,
            damage,
            knockback,
            ..
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(warp_range).prefix("Warp: ").speed(5.0));
                ui.add(egui::DragValue::new(beam_range).prefix("Range: ").speed(10.0));
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
            });
        }
        CardEffect::SpawnReflectionPrism {
            max_cast_range,
            radius,
            duration,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(max_cast_range).prefix("CastR: ").speed(5.0));
                ui.add(egui::DragValue::new(radius).prefix("Rad: ").speed(1.0));
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
            });
        }
        CardEffect::SpawnStealthMine {
            max_cast_range,
            trigger_radius,
            blast_radius,
            damage,
            knockback,
            ..
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(max_cast_range).prefix("CastR: ").speed(5.0));
                ui.add(egui::DragValue::new(trigger_radius).prefix("TrigR: ").speed(1.0));
                ui.add(egui::DragValue::new(blast_radius).prefix("BlastR: ").speed(2.0));
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
            });
        }
        CardEffect::IceDualWarp {
            warp_range,
            aoe_radius,
            damage,
            knockback,
            chill_stacks,
            ..
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(warp_range).prefix("Warp: ").speed(5.0));
                ui.add(egui::DragValue::new(aoe_radius).prefix("AoER: ").speed(2.0));
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(chill_stacks).prefix("Chill: ").speed(0.5));
            });
        }
        CardEffect::FanOfIceVolley {
            waves,
            shards_per_wave,
            damage,
            chill_stacks,
            ..
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(waves).prefix("Waves: ").speed(1.0));
                ui.add(egui::DragValue::new(shards_per_wave).prefix("Shards: ").speed(1.0));
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(chill_stacks).prefix("Chill: ").speed(0.5));
            });
        }
        CardEffect::FrostLanceStab {
            range,
            damage,
            knockback,
            frozen_knockback,
            ..
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(range).prefix("Range: ").speed(5.0));
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(frozen_knockback).prefix("FrzKB: ").speed(10.0));
            });
        }
        CardEffect::ThrowSoondubu {
            range,
            bowl_radius,
            duration,
            kind,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(range).prefix("Rng: ").speed(5.0));
                ui.add(egui::DragValue::new(bowl_radius).prefix("Rad: ").speed(1.0));
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
                if ui
                    .button(match kind {
                        os_core::SoondubuKind::Spicy => "Spicy",
                        os_core::SoondubuKind::Soupy => "Soupy",
                    })
                    .clicked()
                {
                    *kind = match kind {
                        os_core::SoondubuKind::Spicy => os_core::SoondubuKind::Soupy,
                        os_core::SoondubuKind::Soupy => os_core::SoondubuKind::Spicy,
                    };
                }
            });
        }
        CardEffect::SpawnTofuWall {
            range,
            block_count,
            block_radius,
            spacing,
            duration,
            heal_amount,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(range).prefix("Rng: ").speed(5.0));
                ui.add(egui::DragValue::new(block_count).prefix("Blocks: ").speed(1.0));
                ui.add(egui::DragValue::new(block_radius).prefix("Rad: ").speed(1.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(spacing).prefix("Spacing: ").speed(1.0));
                ui.add(egui::DragValue::new(duration).prefix("Dur: ").speed(0.2));
                ui.add(egui::DragValue::new(heal_amount).prefix("Heal: ").speed(5.0));
            });
        }
        CardEffect::TofuSmashDouble {
            range,
            half_width,
            first_damage,
            first_knockback,
            second_damage,
            second_knockback,
            second_delay,
            core_speed,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(range).prefix("Rng: ").speed(2.0));
                ui.add(egui::DragValue::new(half_width).prefix("HalfW: ").speed(2.0));
                ui.add(egui::DragValue::new(second_delay).prefix("Delay2: ").speed(0.02));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(10.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(first_damage).prefix("Dmg1: ").speed(2.0));
                ui.add(egui::DragValue::new(first_knockback).prefix("KB1: ").speed(5.0));
                ui.add(egui::DragValue::new(second_damage).prefix("Dmg2: ").speed(2.0));
                ui.add(egui::DragValue::new(second_knockback).prefix("KB2: ").speed(5.0));
            });
        }
        CardEffect::MarkingShot {
            speed,
            radius,
            lifetime,
            damage,
            knockback,
            core_speed,
            mark_duration,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(10.0));
                ui.add(egui::DragValue::new(mark_duration).prefix("MarkDur: ").speed(0.2));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(speed).prefix("Spd: ").speed(10.0));
                ui.add(egui::DragValue::new(radius).prefix("Rad: ").speed(0.5));
                ui.add(egui::DragValue::new(lifetime).prefix("Life: ").speed(0.05));
            });
        }
        CardEffect::MarkSeekingBolts {
            count,
            burst_interval,
            speed,
            radius,
            lifetime,
            damage,
            knockback,
            core_speed,
            stun_duration,
            stop_core_dead,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(count).prefix("Count: ").range(1..=6));
                ui.add(egui::DragValue::new(burst_interval).prefix("Int: ").speed(0.02));
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(speed).prefix("Spd: ").speed(10.0));
                ui.add(egui::DragValue::new(radius).prefix("Rad: ").speed(0.5));
                ui.add(egui::DragValue::new(lifetime).prefix("Life: ").speed(0.05));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(10.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(stun_duration).prefix("Stun: ").speed(0.1));
                ui.checkbox(stop_core_dead, "Stop Core");
            });
        }
        CardEffect::TrueShotVolley {
            speed,
            radius,
            lifetime,
            damage,
            knockback,
            core_speed,
        } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(damage).prefix("Dmg: ").speed(2.0));
                ui.add(egui::DragValue::new(knockback).prefix("KB: ").speed(5.0));
                ui.add(egui::DragValue::new(core_speed).prefix("Core: ").speed(10.0));
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(speed).prefix("Spd: ").speed(10.0));
                ui.add(egui::DragValue::new(radius).prefix("Rad: ").speed(0.5));
                ui.add(egui::DragValue::new(lifetime).prefix("Life: ").speed(0.05));
            });
        }
        CardEffect::Blueprint(bp) => {
            ui.label("Composable Data Blueprint:");
            if let Some(proj) = bp.projectile.as_mut() {
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut proj.count).prefix("ProjCnt: ").range(1..=12));
                    ui.add(egui::DragValue::new(&mut proj.speed).prefix("Spd: ").speed(10.0));
                    ui.add(egui::DragValue::new(&mut proj.damage).prefix("Dmg: ").speed(2.0));
                    ui.add(egui::DragValue::new(&mut proj.core_speed).prefix("Core: ").speed(10.0));
                });
            }
            if let Some(melee) = bp.melee.as_mut() {
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut melee.range).prefix("Rng: ").speed(4.0));
                    ui.add(egui::DragValue::new(&mut melee.half_width).prefix("HalfW: ").speed(2.0));
                    ui.add(egui::DragValue::new(&mut melee.damage).prefix("Dmg: ").speed(2.0));
                    ui.add(egui::DragValue::new(&mut melee.core_speed).prefix("Core: ").speed(10.0));
                });
            }
            if let Some(dash) = bp.dash.as_mut() {
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut dash.distance).prefix("Dist: ").speed(5.0));
                    ui.add(egui::DragValue::new(&mut dash.speed).prefix("Spd: ").speed(10.0));
                    ui.add(egui::DragValue::new(&mut dash.damage).prefix("Dmg: ").speed(2.0));
                });
            }
            if let Some(spawn) = bp.spawn.as_mut() {
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut spawn.range).prefix("Rng: ").speed(4.0));
                    ui.add(egui::DragValue::new(&mut spawn.radius).prefix("SpawnR: ").speed(2.0));
                    ui.add(egui::DragValue::new(&mut spawn.duration).prefix("Dur: ").speed(0.2));
                });
            }
        }
    }
}
