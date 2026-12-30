#[allow(unused_imports)]
use super::*;

pub fn editor_ui_system(
    mut contexts: EguiContexts,
    mut editor: ResMut<EditorState>,
    mut match_res: ResMut<MatchResource>,
    data_dir: Res<DataDirResource>,
) {
    if !editor.open || match_res.app_screen != crate::state::AppScreen::LiveMatch {
        return;
    }
    let ctx = contexts.ctx_mut();
    ctx.set_visuals(egui::Visuals::dark());

    let mut want_save = false;
    let mut want_reload = false;
    let mut want_reset_defaults = false;
    let mut want_close = false;
    let mut create_new_move = false;
    let mut duplicate_move = false;
    let mut next_tab = editor.tab;
    let mut next_card = editor.selected_card;
    let mut next_striker = editor.selected_striker;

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
                        want_close = true;
                    }
                    if ui.button("Reset Defaults").clicked() {
                        want_reset_defaults = true;
                    }
                    if ui.button("Reload JSON").clicked() {
                        want_reload = true;
                    }
                    let save_txt = if editor.dirty {
                        "Save JSON *"
                    } else {
                        "Save JSON"
                    };
                    if ui.button(save_txt).clicked() {
                        want_save = true;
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
                ui.selectable_value(&mut next_tab, EditorTab::Moves, "Moves");
                ui.selectable_value(&mut next_tab, EditorTab::Characters, "Characters");
                ui.selectable_value(&mut next_tab, EditorTab::Physics, "Physics & Sim");
            });
            ui.separator();

            match editor.tab {
                EditorTab::Moves => draw_moves_browser(
                    ui,
                    &mut editor,
                    &mut next_card,
                    &mut create_new_move,
                    &mut duplicate_move,
                ),
                EditorTab::Characters => {
                    egui::ScrollArea::vertical().id_salt("character_browser").show(ui, |ui| {
                        draw_characters_browser(ui, &mut match_res, &mut next_striker)
                    });
                }
                EditorTab::Physics => draw_physics_editor(ui, &mut editor, &mut want_save),
            }
        });

    // === 3. RIGHT INSPECTOR (PROPERTIES & EFFECTS) ===
    egui::SidePanel::right("editor_right_inspector")
        .exact_width(360.0)
        .resizable(false)
        .show(ctx, |ui| match editor.tab {
            EditorTab::Moves | EditorTab::Physics => {
                draw_move_inspector(ui, &mut editor, &mut match_res, &mut want_save)
            }
            EditorTab::Characters => {
                draw_character_inspector(ui, &mut editor, &mut match_res, &mut want_save)
            }
        });

    // Apply navigation, creation, save, and close actions AFTER inspectors commit focused widgets.
    if create_new_move {
        let new_id = create_custom_move(None);
        next_card = new_id;
        editor.dirty = true;
        want_save = true;
        editor.status_msg = "Created custom move".to_string();
    }
    if duplicate_move {
        let new_id = create_custom_move(Some(editor.selected_card));
        next_card = new_id;
        editor.dirty = true;
        want_save = true;
        editor.status_msg = "Duplicated move".to_string();
    }
    if want_save || (want_close && editor.dirty) {
        match save_data_dir(&data_dir.0) {
            Ok(()) => {
                editor.dirty = false;
                editor.status_msg = "Saved to assets/data/*.json".to_string();
            }
            Err(e) => editor.status_msg = format!("Save err: {}", e),
        }
    }
    editor.tab = next_tab;
    editor.selected_card = next_card;
    editor.selected_striker = next_striker;

    if want_reset_defaults {
        reset_db_to_defaults();
        sync_live_arena_from_db(&mut match_res);
        editor.dirty = true;
        editor.status_msg = "Reset DB to compiled defaults (unsaved)".to_string();
    }
    if want_reload {
        match load_or_init_data_dir(&data_dir.0) {
            Ok(()) => {
                sync_live_arena_from_db(&mut match_res);
                editor.dirty = false;
                editor.status_msg = "Reloaded JSON from assets/data".to_string();
            }
            Err(e) => editor.status_msg = format!("Reload err: {}", e),
        }
    }
    if want_close {
        editor.open = false;
        if editor.lab_initialized {
            exit_lab_arena(&mut editor, &mut match_res);
        }
    }
}

fn draw_moves_browser(
    ui: &mut egui::Ui,
    editor: &mut EditorState,
    next_card: &mut CardId,
    create_new_move: &mut bool,
    duplicate_move: &mut bool,
) {
    ui.horizontal(|ui| {
        if ui.button("+ New Move").clicked() {
            *create_new_move = true;
        }
        if ui.button("Duplicate").clicked() {
            *duplicate_move = true;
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
                .selectable_label(*next_card == cid, label)
                .clicked()
            {
                *next_card = cid;
            }
        }
    });
}

fn draw_characters_browser(
    ui: &mut egui::Ui,
    match_res: &mut MatchResource,
    next_striker: &mut StrikerId,
) {
    ui.strong("Roster Characters");
    for sid in all_strikers() {
        let tpl = striker_template(sid);
        let label = format!("{} — {}", tpl.name, tpl.archetype);
        if ui
            .selectable_label(*next_striker == sid, label)
            .clicked()
        {
            *next_striker = sid;
        }
    }

    ui.separator();
    if match_res.is_season_mode() {
        ui.label("The season lineup is locked. Switch to Exhibition to swap players.");
        return;
    }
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
                match_res.assign_slot_character(team, slot, next_id);
            }
        }
    }
}

fn draw_physics_editor(ui: &mut egui::Ui, editor: &mut EditorState, want_save: &mut bool) {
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
        ui.add(
            egui::DragValue::new(&mut phys.burn_max_hp_pct_per_stack)
                .prefix("Burn %MaxHP/Stack: ")
                .suffix("%/s")
                .speed(0.1)
                .range(0.0..=25.0),
        );
        ui.add(egui::DragValue::new(&mut phys.burn_max_stacks).prefix("Max Burn Stacks: ").speed(0.5));
        ui.add(egui::DragValue::new(&mut phys.burn_regen_mult).prefix("Burn Regen Mult: ").speed(0.02));
        ui.add(egui::DragValue::new(&mut phys.wildfire_splash_damage).prefix("Wildfire Splash Dmg: ").speed(1.0));
        ui.add(egui::DragValue::new(&mut phys.wildfire_splash_radius).prefix("Wildfire Radius: ").speed(2.0));

        ui.separator();
        if ui.button("Run Roster Balance Check").clicked() {
            editor.balance_summary = run_quick_balance_check();
        }
        if !editor.balance_summary.is_empty() {
            ui.monospace(&editor.balance_summary);
        }
    });

    if phys != before {
        write_db(|db| db.physics = phys);
        editor.dirty = true;
        *want_save = true;
    }
}

fn run_quick_balance_check() -> String {
    let all = all_strikers();
    let mut wins = all.map(|_| 0_usize);
    let mut games = all.map(|_| 0_usize);
    let mut saves = 0_usize;
    let pairs = [
        ([StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette], [StrikerId::Era, StrikerId::Kai, StrikerId::X]),
        ([StrikerId::Era, StrikerId::Kai, StrikerId::X], [StrikerId::Dubu, StrikerId::Estelle, StrikerId::Juliette]),
        ([StrikerId::Atlas, StrikerId::Juno, StrikerId::Zentaro], [StrikerId::Asher, StrikerId::Luna, StrikerId::Drekar]),
        ([StrikerId::Asher, StrikerId::Luna, StrikerId::Drekar], [StrikerId::Atlas, StrikerId::Juno, StrikerId::Zentaro]),
        ([StrikerId::Rune, StrikerId::AiMi, StrikerId::Rasmus], [StrikerId::Dubu, StrikerId::Kai, StrikerId::X]),
        ([StrikerId::Dubu, StrikerId::Kai, StrikerId::X], [StrikerId::Rune, StrikerId::AiMi, StrikerId::Rasmus]),
        ([StrikerId::Mako, StrikerId::Finii, StrikerId::Vyce], [StrikerId::Nao, StrikerId::Octavia, StrikerId::Kazan]),
        ([StrikerId::Nao, StrikerId::Octavia, StrikerId::Kazan], [StrikerId::Mako, StrikerId::Finii, StrikerId::Vyce]),
    ];
    const REPEATS: usize = 3;
    for (p_idx, &(p_ids, o_ids)) in pairs.iter().enumerate() {
        for rep in 0..REPEATS {
            let mut m = MatchState::new_seeded(p_ids, o_ids, 9000 + p_idx as u64 * 31 + rep as u64, MatchConfig::default());
            m.auto_player_coach = true;
            for _ in 0..12 {
                if matches!(m.phase, MatchPhase::MatchOver { .. }) {
                    break;
                }
                if matches!(m.phase, MatchPhase::CoachHuddle) {
                    let mut tmp = m.player_coach.clone();
                    ai::plan_opponent_huddle(&mut m.arena, &mut tmp, TeamSide::Player);
                    m.player_coach = tmp;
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
    let matches = pairs.len() * REPEATS;
    let mut out = format!("{matches}-Match Check (Saves/M: {:.1})\n", saves as f32 / matches as f32);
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
    want_save: &mut bool,
) {
    let Some(mut card) = read_db(|db| db.cards.iter().find(|c| c.id == editor.selected_card).cloned()) else {
        ui.label("Select a move in the Left Browser.");
        return;
    };
    let original = card.clone();

    ui.push_id(card.id, |ui| {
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
        ui.horizontal(|ui| {
            ui.strong("Move Properties");
            if ui.button("Save Attack to JSON").clicked() {
                *want_save = true;
            }
        });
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
            ui.push_id(("eff_item", i), |ui| {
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
            });
        }
        if let Some((a, b)) = swap_pair {
            card.effects.swap(a, b);
        }
        if let Some(rm) = remove_idx {
            card.effects.remove(rm);
        }
        });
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
        *want_save = true;
    }
}

fn draw_character_inspector(
    ui: &mut egui::Ui,
    editor: &mut EditorState,
    match_res: &mut MatchResource,
    want_save: &mut bool,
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

    ui.push_id(sid, |ui| {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(format!("Character: {}", tpl.name));
                if ui.button("Save Character to JSON").clicked() {
                    *want_save = true;
                }
            });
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
    });

    if tpl != original {
        write_db(|db| {
            if let Some(slot) = db.strikers.iter_mut().find(|s| s.id == sid) {
                *slot = tpl;
            }
        });
        sync_live_arena_from_db(match_res);
        editor.dirty = true;
        *want_save = true;
    }
}

