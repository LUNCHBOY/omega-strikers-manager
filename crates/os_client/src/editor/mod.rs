pub mod effect_inspector;
pub mod panels;

pub use panels::editor_ui_system;

#[allow(unused_imports)]
use effect_inspector::{draw_effect_fields, effect_kind, status_combo, EffectKind};

use std::path::PathBuf;

#[allow(unused_imports)]
use bevy::prelude::*;
#[allow(unused_imports)]
use bevy_egui::{egui, EguiContexts};
#[allow(unused_imports)]
use os_core::{
    ai, all_strikers, create_custom_move, execute_striker_card_in_lab, load_or_init_data_dir,
    read_db, reset_db_to_defaults, save_data_dir, striker_template, write_db, CardCategory,
    CardEffect, CardId, CardInstance, CardOrigin, CardOwner, DashMod, MatchConfig, MatchPhase,
    MatchState, MoveTag, MoveTarget, RoleSlot, StatusKind, StrikeMod, StrikerEntity, StrikerId,
    TargetRule, TeamSide, ARENA_HALF_H, ARENA_HALF_W,
};

#[allow(unused_imports)]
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

    if !editor.open || match_res.app_screen != crate::state::AppScreen::LiveMatch {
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

pub(super) fn striker_label(id: StrikerId) -> &'static str {
    match id {
        StrikerId::Juliette => "Juliette",
        StrikerId::Dubu => "Dubu",
        StrikerId::Kai => "Kai",
        StrikerId::Estelle => "Estelle",
        StrikerId::Era => "Era",
        StrikerId::X => "X",
        StrikerId::Juno => "Juno",
        StrikerId::Asher => "Asher",
        StrikerId::Atlas => "Atlas",
        StrikerId::Luna => "Luna",
        StrikerId::Drekar => "Drek'Ar",
        StrikerId::AiMi => "Ai.Mi",
        StrikerId::Rune => "Rune",
        StrikerId::Zentaro => "Zentaro",
        StrikerId::Rasmus => "Rasmus",
        StrikerId::Finii => "Finii",
        StrikerId::Kazan => "Kazan",
        StrikerId::Mako => "Mako",
        StrikerId::Nao => "Nao",
        StrikerId::Octavia => "Octavia",
        StrikerId::Vyce => "Vyce",
    }
}

pub(super) fn sync_live_arena_from_db(match_res: &mut MatchResource) {
    // An active season owns its trained stats and the rival's difficulty bonuses.
    let persistent = match_res.is_season_mode() && !match_res.match_state.arena.lab_sandbox_mode;
    let arena = &mut match_res.match_state.arena;
    for st in &mut arena.strikers {
        let tpl = striker_template(st.id);
        st.name = tpl.name.clone();
        st.color_rgb = tpl.color_rgb;
        if !persistent { st.base_stats = tpl.base_stats; }
        let d = st.derived();
        st.stagger = st.stagger.min(d.max_stagger);
        st.stamina = st.stamina.min(d.max_stamina);
    }
    match_res.hand_dirty = true;
    match_res.setup_dirty = true;
    match_res.draft_dirty = true;
}

pub(super) fn target_label(arena: &os_core::ArenaState, t: MoveTarget) -> String {
    match t {
        MoveTarget::None => "None (Untargeted)".to_string(),
        MoveTarget::Core => "Core".to_string(),
        MoveTarget::Striker { team, slot } => {
            let side = if team == TeamSide::Player { "You" } else { "Rival" };
            format!("{} ({} {})", arena.striker(team, slot).name, side, slot.short_label())
        }
    }
}

