#[allow(unused_imports)]
use super::*;

pub fn sync_arena_world_and_gizmos(
    mut commands: Commands,
    time: Res<Time>,
    vp: Res<PitchViewport>,
    editor: Res<crate::editor::EditorState>,
    vfx_tracker: Res<vfx::VfxTracker>,
    match_res: Res<MatchResource>,
    mut assets: ResMut<ArenaAssets>,
    mut vfx_mats: ResMut<Assets<vfx::AnimeVfxMaterial>>,
    pixel_assets: Res<PixelArtAssets>,
    mut stage_vis_q: ParamSet<(
        Query<
            &mut Visibility,
            (
                With<PitchBackdrop>,
                Without<StadiumOuterDeck>,
                Without<CoreMeshMarker>,
                Without<BarrierVisual>,
                Without<OrbVisual>,
                Without<TelegraphQuadSlot>,
            ),
        >,
        Query<
            &mut Visibility,
            (
                With<StadiumOuterDeck>,
                Without<PitchBackdrop>,
                Without<CoreMeshMarker>,
                Without<BarrierVisual>,
                Without<OrbVisual>,
                Without<TelegraphQuadSlot>,
            ),
        >,
    )>,
    mut core_q: Query<
        (&mut Transform, &mut Sprite, &mut Visibility),
        (
            With<CoreMeshMarker>,
            Without<BarrierVisual>,
            Without<OrbVisual>,
            Without<PitchBackdrop>,
            Without<StadiumOuterDeck>,
            Without<TelegraphQuadSlot>,
        ),
    >,
    mut barrier_q: Query<
        (&BarrierVisual, &mut Transform, &mut Sprite, &mut Visibility),
        (
            Without<CoreMeshMarker>,
            Without<OrbVisual>,
            Without<PitchBackdrop>,
            Without<StadiumOuterDeck>,
            Without<TelegraphQuadSlot>,
        ),
    >,
    mut orb_q: Query<
        (&OrbVisual, &mut Transform, &mut Sprite, &mut Visibility),
        (
            Without<CoreMeshMarker>,
            Without<BarrierVisual>,
            Without<PitchBackdrop>,
            Without<StadiumOuterDeck>,
            Without<TelegraphQuadSlot>,
        ),
    >,
    mut telegraph_quad_q: Query<
        (&TelegraphQuadSlot, &mut Transform, &mut Visibility),
        (
            Without<CoreMeshMarker>,
            Without<BarrierVisual>,
            Without<OrbVisual>,
            Without<PitchBackdrop>,
            Without<StadiumOuterDeck>,
        ),
    >,
    transient_q: Query<Entity, With<TransientArenaMesh>>,
    mut gizmos: Gizmos,
) {
    if match_res.app_screen != crate::state::AppScreen::LiveMatch {
        for mut v in &mut stage_vis_q.p0() {
            *v = Visibility::Hidden;
        }
        for mut v in &mut stage_vis_q.p1() {
            *v = Visibility::Hidden;
        }
        for (_, _, mut v) in &mut core_q {
            *v = Visibility::Hidden;
        }
        for (_, _, _, mut v) in &mut barrier_q {
            *v = Visibility::Hidden;
        }
        for (_, _, _, mut v) in &mut orb_q {
            *v = Visibility::Hidden;
        }
        for (_, _, mut v) in &mut telegraph_quad_q {
            *v = Visibility::Hidden;
        }
        for e in &transient_q {
            commands.entity(e).despawn_recursive();
        }
        return;
    }
    for mut v in &mut stage_vis_q.p1() {
        *v = Visibility::Visible;
    }
    let arena = &match_res.match_state.arena;
    let s = vp.scale;
    let dt = time.delta_secs().min(0.05);
    let elapsed = time.elapsed_secs();
    let in_lab = editor.open && editor.lab_mode;
    assets.telegraph_cursor = 0;
    assets.telegraph_transforms.clear();
    for slot_flash in &mut assets.cast_flash {
        if let Some((_, _, _, _, ref mut rem)) = slot_flash {
            *rem -= dt;
            if *rem <= 0.0 {
                *slot_flash = None;
            }
        }
    }

    for mut bvis in &mut stage_vis_q.p0() {
        *bvis = if in_lab {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }

    if in_lab {
        // Dark crisp blueprint board + grid rulers + range rings + live Hitbox overlays
        commands.spawn((
            Mesh2d(assets.unit_rect.clone()),
            MeshMaterial2d(assets.court_cutout_mat.clone()),
            Transform::from_xyz(vp.center.x, vp.center.y, 0.2).with_scale(Vec3::new(
                ARENA_HALF_W * 2.0 * s,
                ARENA_HALF_H * 2.0 * s,
                1.0,
            )),
            TransientArenaMesh,
        ));
        draw_lab_blueprint_and_hitboxes(&vp, &editor, arena, elapsed, &mut gizmos);
    } else {
        // 1. Two-Leaf Sliding Goal Gates synchronized with arena barrier/unlock aperture
        for side in [TeamSide::Player, TeamSide::Opponent] {
            let alive_cnt = arena
                .barriers
                .iter()
                .filter(|b| b.team == side && b.alive)
                .count();
            let gx = if side == TeamSide::Player {
                -ARENA_HALF_W
            } else {
                ARENA_HALF_W
            };
            let base_col = if side == TeamSide::Player {
                ACCENT_CLUB
            } else {
                ACCENT_RIVAL
            };
            let beam_w = 14.0 * s.max(0.65);

            for anchor_y in [-GOAL_HALF_H, GOAL_HALF_H] {
                let ap = vp.to_world(Vec2::new(gx, anchor_y));
                let mut crest = Sprite::from_atlas_image(
                    pixel_assets.vfx_ceremony_sheet.clone(),
                    TextureAtlas {
                        layout: pixel_assets.vfx_grid4_layout.clone(),
                        index: 11,
                    },
                );
                crest.custom_size = Some(Vec2::splat(14.0 * s.max(0.6)));
                crest.color = ACCENT_GOLD.with_alpha(0.42);
                commands.spawn((
                    crest,
                    Transform::from_xyz(ap.x, ap.y, 2.25),
                    TransientArenaMesh,
                ));
            }

            let side_idx = os_core::ArenaState::team_gate_index(side);
            let open_half_h = arena.goal_gate_open_half_height(side);
            let leaf_h = (GOAL_HALF_H - open_half_h).max(0.0);
            let tuck_fade = (leaf_h / 18.0).clamp(0.0, 1.0);

            if leaf_h > 1.5 {
                let (outer_alpha, core_alpha) = if alive_cnt >= 2 {
                    (0.82, 0.90)
                } else if alive_cnt == 1 {
                    let pulse = (elapsed * 4.5).sin();
                    (0.62 + 0.14 * pulse, 0.65 + 0.16 * pulse)
                } else {
                    (0.82 * tuck_fade, 0.90 * tuck_fade)
                };
                for sign_y in [-1.0_f32, 1.0] {
                    let seg_cy = sign_y * (open_half_h + leaf_h * 0.5);
                    let seg_wp = vp.to_world(Vec2::new(gx, seg_cy));
                    let mut outer_sp = Sprite::from_atlas_image(
                        pixel_assets.vfx_ceremony_sheet.clone(),
                        TextureAtlas {
                            layout: pixel_assets.vfx_grid4_layout.clone(),
                            index: 15,
                        },
                    );
                    outer_sp.custom_size = Some(Vec2::new(beam_w, leaf_h * s));
                    outer_sp.color = base_col.with_alpha(outer_alpha);
                    commands.spawn((
                        outer_sp,
                        Transform::from_xyz(seg_wp.x, seg_wp.y, 2.2),
                        TransientArenaMesh,
                    ));
                    let mut core_sp = Sprite::from_atlas_image(
                        pixel_assets.vfx_ceremony_sheet.clone(),
                        TextureAtlas {
                            layout: pixel_assets.vfx_grid4_layout.clone(),
                            index: 15,
                        },
                    );
                    core_sp.custom_size = Some(Vec2::new(beam_w * 0.35, leaf_h * s));
                    core_sp.color = Color::srgba(1.0, 0.99, 0.97, core_alpha);
                    commands.spawn((
                        core_sp,
                        Transform::from_xyz(seg_wp.x, seg_wp.y, 2.25),
                        TransientArenaMesh,
                    ));
                }
            }

            if open_half_h <= 1.0 {
                let lock_wp = vp.to_world(Vec2::new(gx, 0.0));
                let delay_rem = arena.goal_gate_unlock_delay[side_idx];
                let mut seal_sp = Sprite::from_image(pixel_assets.barrier_hex_icon.clone());
                if alive_cnt == 0 && delay_rem > 0.0 {
                    let delay_prog =
                        1.0 - (delay_rem / GOAL_GATE_UNLOCK_DELAY).clamp(0.0, 1.0);
                    seal_sp.custom_size =
                        Some(Vec2::splat(15.0 * (1.0 + 0.32 * delay_prog) * s.max(0.65)));
                    seal_sp.color = ACCENT_GOLD.with_alpha(0.88 * (1.0 - delay_prog * 0.35));
                } else {
                    seal_sp.custom_size = Some(Vec2::splat(15.0 * s.max(0.65)));
                    seal_sp.color = base_col.with_alpha(0.72);
                }
                commands.spawn((
                    seal_sp,
                    Transform::from_xyz(lock_wp.x, lock_wp.y, 2.32),
                    TransientArenaMesh,
                ));
            } else if leaf_h > 2.0 {
                for sign_y in [-1.0_f32, 1.0] {
                    let tip_wp = vp.to_world(Vec2::new(gx, sign_y * open_half_h));
                    let mut tip_sp = Sprite::from_atlas_image(
                        pixel_assets.vfx_ceremony_sheet.clone(),
                        TextureAtlas {
                            layout: pixel_assets.vfx_grid4_layout.clone(),
                            index: 2,
                        },
                    );
                    tip_sp.custom_size = Some(Vec2::splat(13.5 * s.max(0.65)));
                    tip_sp.color = Color::WHITE.with_alpha(0.50 * tuck_fade);
                    commands.spawn((
                        tip_sp,
                        Transform::from_xyz(tip_wp.x, tip_wp.y, 2.35),
                        TransientArenaMesh,
                    ));
                }
            }
        }
    }

    // 2. Pixel Barriers (hidden in Lab mode) + Localized Gate Shatter Shards
    for (bv, mut tf, mut sp, mut bvis) in &mut barrier_q {
        if in_lab {
            *bvis = Visibility::Hidden;
            continue;
        }
        *bvis = Visibility::Visible;
        if let Some(b) = arena.barriers.get(bv.index) {
            let wp = vp.to_world(b.pos);
            tf.translation = Vec3::new(wp.x, wp.y, 2.0);
            let shatter_rem = vfx_tracker.barrier_shatter_timers.get(bv.index).copied().unwrap_or(0.0);
            let shatter_prog = (1.0 - (shatter_rem / 0.45)).clamp(0.0, 1.0);
            let pop_mult = if shatter_rem > 0.0 {
                1.0 + 0.16 * (shatter_prog * std::f32::consts::PI).sin()
            } else {
                1.0
            };
            let r = b.radius * s * pop_mult;
            sp.custom_size = Some(Vec2::splat(r * 2.25));
            if let Some(atlas) = sp.texture_atlas.as_mut() {
                atlas.index = if !b.alive {
                    2
                } else if b.team == TeamSide::Player {
                    0
                } else {
                    1
                };
            }
            sp.color = if shatter_rem > 0.0 {
                Color::srgba(1.2, 1.2, 1.25, 1.0 - shatter_prog * 0.55)
            } else if b.alive {
                Color::WHITE
            } else {
                Color::WHITE.with_alpha(0.38)
            };
            if shatter_rem > 0.0 {
                let shard_col = if b.team == TeamSide::Player {
                    ACCENT_CLUB
                } else {
                    ACCENT_RIVAL
                };
                for k in 0..4 {
                    let ang = (k as f32 / 4.0) * TAU + shatter_prog * 0.5;
                    let p_sh = wp + Vec2::new(ang.cos(), ang.sin()) * (r * (0.55 + shatter_prog * 0.85));
                    let mut sh_sp = Sprite::from_atlas_image(
                        pixel_assets.vfx_ceremony_sheet.clone(),
                        TextureAtlas {
                            layout: pixel_assets.vfx_grid4_layout.clone(),
                            index: 2,
                        },
                    );
                    sh_sp.custom_size = Some(Vec2::splat((18.0 * (1.0 - shatter_prog * 0.40)) * s.max(0.65)));
                    sh_sp.color = shard_col.with_alpha((1.0 - shatter_prog) * 0.60);
                    commands.spawn((
                        sh_sp,
                        Transform::from_xyz(p_sh.x, p_sh.y, 2.35)
                            .with_rotation(Quat::from_rotation_z(ang)),
                        TransientArenaMesh,
                    ));
                }
            }
        }
    }

    // 3. Pixel Power Orbs (hidden in Lab mode)
    for (ov, mut tf, mut sp, mut ovis) in &mut orb_q {
        if in_lab {
            *ovis = Visibility::Hidden;
            continue;
        }
        *ovis = Visibility::Visible;
        if let Some(orb) = arena.orbs.get(ov.index) {
            let wp = vp.to_world(orb.pos);
            tf.translation = Vec3::new(wp.x, wp.y, 2.5);
            let r = orb.radius * s;
            if orb.active {
                sp.custom_size = Some(Vec2::splat(r * 2.22));
                sp.color = Color::WHITE;
                if let Some(atlas) = sp.texture_atlas.as_mut() {
                    atlas.index = ((elapsed * 7.0) as usize) % 4;
                }
            } else {
                let pct = 1.0 - (orb.respawn_timer / orb.respawn_duration).clamp(0.0, 1.0);
                sp.custom_size = Some(Vec2::splat(r * 1.4));
                sp.color = Color::WHITE.with_alpha(0.25);
                if let Some(atlas) = sp.texture_atlas.as_mut() {
                    atlas.index = 0;
                }
                let mut ring_sp = Sprite::from_atlas_image(
                    pixel_assets.vfx_ceremony_sheet.clone(),
                    TextureAtlas {
                        layout: pixel_assets.vfx_grid4_layout.clone(),
                        index: 9,
                    },
                );
                ring_sp.custom_size = Some(Vec2::splat(r * 2.15 * (0.42 + 0.58 * pct)));
                ring_sp.color = Color::srgba(0.30, 0.90, 0.58, 0.35 + 0.50 * pct);
                commands.spawn((
                    ring_sp,
                    Transform::from_xyz(wp.x, wp.y, 2.4)
                        .with_rotation(Quat::from_rotation_z(elapsed * 1.4)),
                    TransientArenaMesh,
                ));
            }
        }
    }

    // 4. Pixel Core & velocity-driven Omega / Flame / Overdrive / Spin states
    let core_wp = vp.to_world(arena.core.pos);
    let core_speed = arena.core.vel.length();
    let core_row: usize = if arena.core.overcharge_pierce || core_speed >= 880.0 {
        2
    } else if arena.core.flame_charge_timer > 0.0 || core_speed >= 740.0 {
        1
    } else if arena.core.spin_boost_timer > 0.0
        || arena.core.curve_spin.abs() > 15.0
        || arena.core.accel_timer > 0.0
    {
        3
    } else {
        0
    };
    let spin_fps = (6.0 + core_speed * 0.016).clamp(6.0, 24.0);
    let goal_celebrating =
        !in_lab && matches!(match_res.match_state.phase, MatchPhase::GoalCelebration { .. });
    for (mut tf, mut sp, mut core_vis) in &mut core_q {
        if goal_celebrating {
            if let Some(ref cexp) = vfx_tracker.active_core_explosion {
                if cexp.elapsed < 0.08 {
                    let swell = 1.0 + (cexp.elapsed / 0.08) * 0.35;
                    *core_vis = Visibility::Visible;
                    tf.translation = Vec3::new(core_wp.x, core_wp.y, 6.0);
                    sp.custom_size = Some(Vec2::splat(CORE_RADIUS * s * 2.94 * swell));
                    sp.color = Color::WHITE;
                } else {
                    *core_vis = Visibility::Hidden;
                }
            } else {
                *core_vis = Visibility::Hidden;
            }
        } else {
            *core_vis = Visibility::Visible;
            sp.color = Color::WHITE;
            tf.translation = Vec3::new(core_wp.x, core_wp.y, 6.0);
            sp.custom_size = Some(Vec2::splat(CORE_RADIUS * s * 2.94));
            if let Some(atlas) = sp.texture_atlas.as_mut() {
                atlas.index = core_row * 4 + (((elapsed * spin_fps) as usize) % 4);
            }
        }
    }

    // 5. Recreate transient creations, Tofu dishes, owned Core ribbon, turf telegraphs, projectiles, beams & Goal/KO bursts
    for e in &transient_q {
        commands.entity(e).despawn_recursive();
    }

    // 5a. Clean Exploding Core Fragments on Goal
    if goal_celebrating {
        if let Some(ref cexp) = vfx_tracker.active_core_explosion {
            let p = (cexp.elapsed / cexp.duration.max(0.1)).clamp(0.0, 1.0);
            let team_col = if cexp.scoring_team == TeamSide::Player {
                ACCENT_CLUB
            } else {
                ACCENT_RIVAL
            };
            let pal = vfx::striker_visual_identity(cexp.scorer_id);
            let gp = vp.to_world(cexp.goal_pos);

            if cexp.elapsed >= 0.05 && p < 0.85 {
                let shard_t = ((cexp.elapsed - 0.05) / (cexp.duration * 0.80)).clamp(0.0, 1.0);
                let ease = 1.0 - (1.0 - shard_t).powf(2.4);
                let fade = (1.0 - shard_t * shard_t).clamp(0.0, 1.0);
                let in_ang = cexp.inward_dir.y.atan2(cexp.inward_dir.x);
                for k in 0..5 {
                    let frac = (k as f32 / 4.0) - 0.5;
                    let ang = in_ang + frac * 1.85;
                    let dir = Vec2::new(ang.cos(), ang.sin());
                    let dist = (40.0 + (k % 3) as f32 * 21.0) * ease * s;
                    let sp_pos = gp + dir * dist;
                    let mut wake_sp = Sprite::from_atlas_image(
                        pixel_assets.vfx_elements_sheet.clone(),
                        TextureAtlas {
                            layout: pixel_assets.vfx_grid4_layout.clone(),
                            index: 15,
                        },
                    );
                    wake_sp.custom_size = Some(Vec2::new(28.0 * s, (12.0 * (1.0 - shard_t * 0.45)) * s.max(0.7)));
                    wake_sp.color = team_col.with_alpha(fade * 0.42);
                    commands.spawn((
                        wake_sp,
                        Transform::from_xyz(sp_pos.x, sp_pos.y, 7.12)
                            .with_rotation(Quat::from_rotation_z(ang)),
                        TransientArenaMesh,
                    ));

                    let head = sp_pos + dir * (14.0 * s);
                    let mut sh = Sprite::from_atlas_image(
                        pixel_assets.vfx_ceremony_sheet.clone(),
                        TextureAtlas {
                            layout: pixel_assets.vfx_grid4_layout.clone(),
                            index: 2,
                        },
                    );
                    sh.custom_size = Some(Vec2::splat((20.0 * (1.0 - shard_t * 0.35)) * s.max(0.65)));
                    sh.color = if k % 2 == 0 { Color::WHITE } else { pal.primary }.with_alpha(fade * 0.72);
                    commands.spawn((
                        sh,
                        Transform::from_xyz(head.x, head.y, 7.16)
                            .with_rotation(Quat::from_rotation_z(ang + shard_t * 2.0)),
                        TransientArenaMesh,
                    ));
                }
            }
        }
    }

    // 5b. Localized KO Arena-Rail Fracture & Inward Ejection Sparks (hand-drawn sprites)
    if !in_lab {
        for kexp in &vfx_tracker.active_ko_explosions {
            let p = (kexp.elapsed / kexp.duration.max(0.1)).clamp(0.0, 1.0);
            let fade = (1.0 - p * p).clamp(0.0, 1.0);
            let kp = vp.to_world(kexp.ko_pos);
            let in_ang = kexp.wall_normal.y.atan2(kexp.wall_normal.x);

            let mut breach = Sprite::from_atlas_image(
                pixel_assets.vfx_ceremony_sheet.clone(),
                TextureAtlas {
                    layout: pixel_assets.vfx_grid4_layout.clone(),
                    index: 4,
                },
            );
            breach.custom_size = Some(Vec2::splat((88.0 + p * 16.0) * s));
            breach.color = Color::WHITE.with_alpha(fade * 0.65);
            commands.spawn((
                breach,
                Transform::from_xyz(kp.x, kp.y, 7.18).with_rotation(Quat::from_rotation_z(in_ang)),
                TransientArenaMesh,
            ));

            if p < 0.78 {
                let sp_t = (p / 0.78).clamp(0.0, 1.0);
                let ease = 1.0 - (1.0 - sp_t).powf(2.2);
                for k in 0..4 {
                    let frac = (k as f32 / 3.0) - 0.5;
                    let ang = in_ang + frac * 1.70;
                    let dir = Vec2::new(ang.cos(), ang.sin());
                    let dist = (28.0 + (k % 2) as f32 * 28.0) * ease * s;
                    let sp_pos = kp + dir * dist;
                    let mut bolt = Sprite::from_atlas_image(
                        pixel_assets.vfx_ceremony_sheet.clone(),
                        TextureAtlas {
                            layout: pixel_assets.vfx_grid4_layout.clone(),
                            index: 6,
                        },
                    );
                    bolt.custom_size = Some(Vec2::splat((22.0 - sp_t * 6.0) * s.max(0.65)));
                    bolt.color = Color::WHITE.with_alpha(fade * 0.70);
                    commands.spawn((
                        bolt,
                        Transform::from_xyz(sp_pos.x, sp_pos.y, 7.22)
                            .with_rotation(Quat::from_rotation_z(ang)),
                        TransientArenaMesh,
                    ));
                }
            }
        }
    }

    // Tier 2 Anime Super-Freeze backdrop dimming curtain
    if !in_lab && vfx_tracker.super_freeze_timer > 0.0 {
        commands.spawn((
            Mesh2d(assets.unit_rect.clone()),
            MeshMaterial2d(assets.super_dim_mat.clone()),
            Transform::from_xyz(vp.center.x, vp.center.y, 4.8).with_scale(Vec3::new(
                ARENA_HALF_W * 2.08 * s,
                ARENA_HALF_H * 2.08 * s,
                1.0,
            )),
            TransientArenaMesh,
        ));
    }

    // Diegetic Turf Hitbox Telegraphs during active pre-cast windup, active dashes, burst shots & Coach Huddle previews
    draw_windup_turf_telegraphs(
        &mut commands,
        &vp,
        &mut assets,
        &mut vfx_mats,
        &pixel_assets,
        &match_res,
        arena,
        elapsed,
        in_lab,
        &mut gizmos,
    );

    // KO Respawns & Coach Huddle Geometric Target Reticles
    if !in_lab {
        let ko_respawn_time = read_db(|db| db.physics.ko_respawn_time).max(0.5);
        for st in &arena.strikers {
            if st.is_ko() {
                if st.ko_timer < 900.0 {
                    let spawn_wp = vp.to_world(os_core::ArenaState::spawn_position(st.team, st.role));
                    let pct = (1.0 - (st.ko_timer / ko_respawn_time)).clamp(0.08, 1.0);
                    let col = if st.team == TeamSide::Player {
                        ACCENT_CLUB
                    } else {
                        ACCENT_RIVAL
                    };
                    let rad = st.derived().radius * s;
                    gizmos.circle_2d(
                        Isometry2d::from_translation(spawn_wp),
                        rad * (0.45 + 0.55 * pct),
                        col.with_alpha(0.75),
                    );
                }
            }
        }

        if matches!(
            match_res.match_state.phase,
            MatchPhase::CoachHuddle | MatchPhase::LivePoint { .. }
        ) {
            if let Some(uid) = match_res.pending_card_uid {
                if let Some(inst) = match_res
                    .match_state
                    .player_coach
                    .deck
                    .hand
                    .iter()
                    .find(|c| c.uid == uid)
                {
                    let def = inst.def();
                    let pulse = 1.0 + 0.14 * (elapsed * 6.0).sin();

                    if def.target_rule.is_valid_target(
                        TeamSide::Player,
                        def.owner,
                        MoveTarget::Core,
                        arena,
                    ) {
                        let cw = vp.to_world(arena.core.pos);
                        let r = (CORE_RADIUS * s * 1.35) * pulse;
                        gizmos.circle_2d(Isometry2d::from_translation(cw), r, ACCENT_GOLD);
                        draw_diamond_reticle(&mut gizmos, cw, r * 1.15, ACCENT_GOLD);
                    }
                    for st in &arena.strikers {
                        let tgt = MoveTarget::Striker {
                            team: st.team,
                            slot: st.role,
                        };
                        if def
                            .target_rule
                            .is_valid_target(TeamSide::Player, def.owner, tgt, arena)
                        {
                            let sw = vp.to_world(st.pos);
                            let r = (st.derived().radius * s * 1.35) * pulse;
                            gizmos.circle_2d(Isometry2d::from_translation(sw), r, ACCENT_EMERALD);
                            draw_diamond_reticle(&mut gizmos, sw, r * 1.15, ACCENT_EMERALD);
                        }
                    }
                }
            }
        }
    }

    // Core Marked reticle + floating Mark badge when Reign Archer has Marked the Core
    if !goal_celebrating
        && (arena.core.marked_by_team[0] > 0.0 || arena.core.marked_by_team[1] > 0.0)
    {
        let pulse = 1.0 + 0.14 * (elapsed * 7.0).sin();
        let mark_col = if arena.core.marked_by_team[0] > 0.0 && arena.core.marked_by_team[1] > 0.0
        {
            ACCENT_GOLD
        } else if arena.core.marked_by_team[0] > 0.0 {
            Color::srgb(0.98, 0.36, 0.72)
        } else {
            ACCENT_RIVAL
        };
        let r = CORE_RADIUS * s * 1.48 * pulse;
        gizmos.circle_2d(
            Isometry2d::from_translation(core_wp),
            r,
            mark_col.with_alpha(0.88),
        );
        draw_diamond_reticle(&mut gizmos, core_wp, r * 1.18, mark_col.with_alpha(0.92));
        let mut icon_sp = Sprite::from_image(pixel_assets.status_icon(StatusKind::Marked));
        let icon_sz = (18.0 * s).clamp(14.0, 26.0);
        icon_sp.custom_size = Some(Vec2::splat(icon_sz));
        commands.spawn((
            icon_sp,
            Transform::from_xyz(core_wp.x, core_wp.y + CORE_RADIUS * s * 1.72, 7.2),
            TransientArenaMesh,
        ));
    }

    if core_speed > 240.0 {
        let dir = arena.core.vel.normalize_or(Vec2::X);
        let ang = dir.y.atan2(dir.x);
        let r_w = CORE_RADIUS * s;
        let power_shot = core_speed >= 740.0
            || arena.core.flame_charge_timer > 0.0
            || arena.core.overcharge_pierce;
        let intensity = ((core_speed - 240.0) / 720.0).clamp(0.16, 1.0);
        let mult_len = if power_shot { 1.85 } else { 1.30 };
        let mult_thick = if power_shot { 1.20 } else { 0.80 };
        let tail_len = r_w * (1.15 + 1.45 * intensity) * mult_len;
        let tail_pos = core_wp - dir * (r_w * 0.24 + tail_len * 0.44);
        let ribbon_h = r_w * mult_thick;
        let (wake_idx, wake_tint, wake_alpha) =
            if arena.core.overcharge_pierce || core_speed >= 880.0 {
                (14, Color::WHITE, 0.85)
            } else if arena.core.flame_charge_timer > 0.0 || core_speed >= 740.0 {
                (12, Color::WHITE, 0.85)
            } else {
                (15, ACCENT_CLUB, 0.56)
            };
        let mut wake_sp = Sprite::from_atlas_image(
            pixel_assets.vfx_elements_sheet.clone(),
            TextureAtlas {
                layout: pixel_assets.vfx_grid4_layout.clone(),
                index: wake_idx,
            },
        );
        wake_sp.custom_size = Some(Vec2::new(tail_len, ribbon_h.max(12.0)));
        wake_sp.color = wake_tint.with_alpha(wake_alpha);
        commands.spawn((
            wake_sp,
            Transform::from_xyz(tail_pos.x, tail_pos.y, 5.75)
                .with_rotation(Quat::from_rotation_z(ang)),
            TransientArenaMesh,
        ));
    }
    for dish in &arena.tofu_dishes {
        let (draw_pos, arc_h) = if dish.flight_duration > 0.0 && dish.flight_elapsed < dish.flight_duration {
            let t = (dish.flight_elapsed / dish.flight_duration).clamp(0.0, 1.0);
            let arc = 4.0 * t * (1.0 - t) * 44.0;
            (dish.start_pos.lerp(dish.pos, t), arc)
        } else {
            (dish.pos, 0.0)
        };
        let wp = vp.to_world(draw_pos);
        let tex_idx = match dish.soondubu_kind {
            Some(os_core::SoondubuKind::Spicy) => 3,
            Some(os_core::SoondubuKind::Soupy) => 2,
            None => {
                if dish.grant_wildfire {
                    3
                } else {
                    2
                }
            }
        };
        let mut sp = Sprite::from_atlas_image(
            pixel_assets.creation_sheet.clone(),
            TextureAtlas {
                layout: pixel_assets.creation_layout.clone(),
                index: tex_idx,
            },
        );
        sp.custom_size = Some(Vec2::splat(dish.radius * 2.0 * s));
        commands.spawn((
            sp,
            Transform::from_xyz(wp.x, wp.y + arc_h * s, 3.2),
            TransientArenaMesh,
        ));
    }
    for c in &arena.creations {
        let wp = vp.to_world(c.pos);
        if c.is_rock_tofu || c.is_tofu_block {
            let key = match (c.is_rock_tofu, c.owner_team) {
                (true, TeamSide::Player) => "dubu_rock_tofu_player",
                (true, TeamSide::Opponent) => "dubu_rock_tofu_opponent",
                (false, TeamSide::Player) => "dubu_tofu_block_player",
                (false, TeamSide::Opponent) => "dubu_tofu_block_opponent",
            };
            if let Some(handle) = pixel_assets.prop_sprites.get(key) {
                let mut sp = Sprite::from_image(handle.clone());
                sp.custom_size = Some(Vec2::splat(c.radius * 2.15 * s));
                commands.spawn((
                    sp,
                    Transform::from_xyz(wp.x, wp.y, 3.0),
                    TransientArenaMesh,
                ));
                continue;
            }
        }
        let tex_idx = if c.is_tofu_block {
            if c.owner_team == TeamSide::Player {
                4
            } else {
                5
            }
        } else if c.owner_team == TeamSide::Player {
            0
        } else {
            1
        };
        let mut sp = Sprite::from_atlas_image(
            pixel_assets.creation_sheet.clone(),
            TextureAtlas {
                layout: pixel_assets.creation_layout.clone(),
                index: tex_idx,
            },
        );
        let mult = if c.is_tofu_block { 2.05 } else { 1.85 };
        sp.custom_size = Some(Vec2::splat(c.radius * mult * s));
        commands.spawn((
            sp,
            Transform::from_xyz(wp.x, wp.y, 3.0),
            TransientArenaMesh,
        ));
    }
    // Persistent Fire Prison ring geometry matching exact hitbox + lingering flame VFX
    for ring in &arena.fire_rings {
        let fade = (ring.remaining / 0.40).clamp(0.0, 1.0);
        let (r_style, r_pri, r_sec) =
            vfx::telegraph_visual_for_card(CardId::JulietteFirePrison, Some(StrikerId::Juliette));
        spawn_ring_band_telegraph(
            &mut commands,
            &vp,
            &mut assets,
            &mut vfx_mats,
            ring.center,
            ring.radius,
            ring.thickness,
            r_style,
            r_pri,
            r_sec,
            ring.owner_team,
            -1.0,
            0.78 * fade,
            elapsed,
            1.62,
        );
        let c_wp = vp.to_world(ring.center);
        let outer_r = ring.radius + ring.thickness * 0.5;
        let diam_px = (outer_r * 2.0 * s).max(16.0);
        let ratio = (ring.thickness / outer_r.max(1.0)).clamp(0.08, 0.45);
        queue_telegraph_quad(
            &mut assets,
            &mut vfx_mats,
            48,
            -1.0,
            diam_px,
            ratio,
            r_pri,
            r_sec,
            ring.owner_team,
            0.94 * fade,
            elapsed,
            Transform::from_xyz(c_wp.x, c_wp.y, 2.86).with_scale(Vec3::new(diam_px, diam_px, 1.0)),
        );
    }
    // Kai Blazing Pace fire trail patches rendered with exact radius geometry + lingering embers VFX
    for patch in &arena.fire_trails {
        let fade = (patch.remaining / 0.45).clamp(0.0, 1.0);
        let (t_style, t_pri, t_sec) =
            vfx::telegraph_visual_for_card(CardId::KaiBlazingPace, Some(StrikerId::Kai));
        spawn_aoe_sweep(
            &mut commands,
            &vp,
            &mut assets,
            &mut vfx_mats,
            t_style,
            t_pri,
            t_sec,
            patch.owner_team,
            patch.pos,
            patch.radius,
            -1.0,
            0.68 * fade,
            t_pri,
            elapsed,
            in_lab,
            &mut gizmos,
            1.60,
        );
        let p_wp = vp.to_world(patch.pos);
        let diam_px = (patch.radius * 2.0 * s).max(12.0);
        queue_telegraph_quad(
            &mut assets,
            &mut vfx_mats,
            49,
            -1.0,
            diam_px,
            diam_px,
            t_pri,
            t_sec,
            patch.owner_team,
            0.90 * fade,
            elapsed,
            Transform::from_xyz(p_wp.x, p_wp.y, 2.82).with_scale(Vec3::new(diam_px, diam_px, 1.0)),
        );
    }
    // Kai Ignition Zone delayed fuse telegraph & eruption zone (exact geometry + simmering/erupting VFX)
    for zone in &arena.ignition_zones {
        let (z_style, z_pri, z_sec) =
            vfx::telegraph_visual_for_card(CardId::KaiIgnitionZone, Some(StrikerId::Kai));
        let z_wp = vp.to_world(zone.center);
        let diam_px = (zone.radius * 2.0 * s).max(14.0);
        if !zone.ignited {
            let fuse_prog = (1.0 - zone.fuse_remaining / zone.fuse_duration.max(0.05)).clamp(0.0, 1.0);
            spawn_aoe_sweep(
                &mut commands,
                &vp,
                &mut assets,
                &mut vfx_mats,
                z_style,
                z_pri,
                z_sec,
                zone.owner_team,
                zone.center,
                zone.radius,
                fuse_prog,
                0.86,
                z_pri,
                elapsed,
                in_lab,
                &mut gizmos,
                1.62,
            );
            queue_telegraph_quad(
                &mut assets,
                &mut vfx_mats,
                50,
                fuse_prog.min(0.98),
                diam_px,
                diam_px,
                z_pri,
                z_sec,
                zone.owner_team,
                0.88,
                elapsed,
                Transform::from_xyz(z_wp.x, z_wp.y, 2.88).with_scale(Vec3::new(diam_px, diam_px, 1.0)),
            );
        } else {
            let linger_fade = (zone.linger_remaining / zone.linger_duration.max(0.05)).clamp(0.0, 1.0);
            let erupt_prog = 1.0 + (1.0 - linger_fade);
            spawn_aoe_sweep(
                &mut commands,
                &vp,
                &mut assets,
                &mut vfx_mats,
                z_style,
                z_pri,
                z_sec,
                zone.owner_team,
                zone.center,
                zone.radius,
                erupt_prog,
                0.76 * linger_fade,
                z_pri,
                elapsed,
                in_lab,
                &mut gizmos,
                1.62,
            );
            queue_telegraph_quad(
                &mut assets,
                &mut vfx_mats,
                50,
                erupt_prog,
                diam_px,
                diam_px,
                z_pri,
                z_sec,
                zone.owner_team,
                0.96 * linger_fade,
                elapsed,
                Transform::from_xyz(z_wp.x, z_wp.y, 2.88).with_scale(Vec3::new(diam_px, diam_px, 1.0)),
            );
        }
    }
    // Persistent Kai Fire Wall barrier lines (styled corridor hitbox + blazing fire wall VFX + 3-way split ticks)
    for wall in &arena.fire_walls {
        let fade = (wall.remaining / 0.45).clamp(0.0, 1.0);
        let wall_vec = wall.p1 - wall.p0;
        let wall_len = wall_vec.length().max(24.0);
        let wall_dir = wall_vec / wall_len;
        let wall_ang = wall_dir.y.atan2(wall_dir.x);
        let (w_style, w_pri, w_sec) =
            vfx::telegraph_visual_for_card(CardId::KaiFireWall, Some(StrikerId::Kai));
        spawn_corridor_sweep_unclipped(
            &mut commands,
            &vp,
            &mut assets,
            &mut vfx_mats,
            w_style,
            w_pri,
            w_sec,
            wall.owner_team,
            wall.p0,
            wall_dir,
            wall_len,
            wall.thickness * 0.5,
            -1.0,
            0.84 * fade,
            w_pri,
            elapsed,
            in_lab,
            &mut gizmos,
            1.62,
        );
        let w_px = wall_len * s;
        let h_px = (wall.thickness * s).max(10.0);
        let mid_wp = vp.to_world(wall.p0 + wall_dir * (wall_len * 0.5));
        queue_telegraph_quad(
            &mut assets,
            &mut vfx_mats,
            51,
            -1.0,
            w_px,
            h_px,
            w_pri,
            w_sec,
            wall.owner_team,
            0.95 * fade,
            elapsed,
            Transform::from_xyz(mid_wp.x, mid_wp.y, 2.90)
                .with_rotation(Quat::from_rotation_z(wall_ang))
                .with_scale(Vec3::new(w_px, h_px, 1.0)),
        );
        // 3 mini split-angle guides (0°, +30°, -30°) showing projectile split directions
        let norm_ang = wall.normal.y.atan2(wall.normal.x);
        for offset in [0.0_f32, std::f32::consts::FRAC_PI_6, -std::f32::consts::FRAC_PI_6] {
            let ang = norm_ang + offset;
            let s_dir = Vec2::new(ang.cos(), ang.sin());
            spawn_corridor_sweep_unclipped(
                &mut commands,
                &vp,
                &mut assets,
                &mut vfx_mats,
                vfx::TelegraphStyle::Sniper,
                w_sec,
                w_pri,
                wall.owner_team,
                wall.center + wall.normal * (wall.thickness * 0.45),
                s_dir,
                58.0,
                5.5,
                -1.0,
                0.70 * fade,
                w_sec,
                elapsed,
                false,
                &mut gizmos,
                1.63,
            );
        }
    }
    // Estelle Reflection Prisms: diamond mirror crystal + facet mirror bar + bounce guide
    for prism in &arena.reflection_prisms {
        let fade = (prism.remaining / 0.55).clamp(0.0, 1.0);
        let (p_style, p_pri, p_sec) = vfx::telegraph_visual_for_card(
            CardId::EstelleReflectionPrism,
            Some(StrikerId::Estelle),
        );
        spawn_aoe_sweep(
            &mut commands,
            &vp,
            &mut assets,
            &mut vfx_mats,
            p_style,
            p_pri,
            p_sec,
            prism.owner_team,
            prism.pos,
            prism.radius,
            -1.0,
            0.74 * fade,
            p_pri,
            elapsed,
            in_lab,
            &mut gizmos,
            1.62,
        );
        let p_wp = vp.to_world(prism.pos);
        let diam_px = (prism.radius * 2.0 * s).max(16.0);
        queue_telegraph_quad(
            &mut assets,
            &mut vfx_mats,
            51,
            -1.0,
            diam_px,
            diam_px * 0.65,
            p_pri,
            p_sec,
            prism.owner_team,
            0.92 * fade,
            elapsed,
            Transform::from_xyz(p_wp.x, p_wp.y, 2.88)
                .with_rotation(Quat::from_rotation_z(
                    prism.facet_normal.y.atan2(prism.facet_normal.x) + std::f32::consts::FRAC_PI_2,
                ))
                .with_scale(Vec3::new(diam_px, diam_px * 0.65, 1.0)),
        );
        let tangent = Vec2::new(-prism.facet_normal.y, prism.facet_normal.x);
        gizmos.line_2d(
            vp.to_world(prism.pos - tangent * prism.radius * 0.95),
            vp.to_world(prism.pos + tangent * prism.radius * 0.95),
            p_sec.with_alpha(0.90 * fade),
        );
        gizmos.line_2d(
            p_wp,
            vp.to_world(prism.pos + prism.out_dir * 72.0),
            p_pri.with_alpha(0.60 * fade),
        );
    }
    // Estelle Stealth Mines: friendly team sees translucent marker; enemy mines fade invisible quickly
    for mine in &arena.stealth_mines {
        let fade_out = (mine.remaining / 0.50).clamp(0.0, 1.0);
        let stealth_alpha = if mine.owner_team == TeamSide::Player {
            if mine.elapsed >= mine.stealth_fade_secs {
                0.34 * fade_out
            } else {
                0.82 * fade_out
            }
        } else {
            (1.0 - mine.elapsed / mine.stealth_fade_secs.max(0.05)).clamp(0.0, 1.0) * 0.85 * fade_out
        };
        if stealth_alpha <= 0.01 {
            continue;
        }
        let (m_style, m_pri, m_sec) =
            vfx::telegraph_visual_for_card(CardId::EstelleMine, Some(StrikerId::Estelle));
        spawn_aoe_sweep(
            &mut commands,
            &vp,
            &mut assets,
            &mut vfx_mats,
            m_style,
            m_pri,
            m_sec,
            mine.owner_team,
            mine.pos,
            mine.trigger_radius,
            -1.0,
            stealth_alpha,
            m_pri,
            elapsed,
            in_lab,
            &mut gizmos,
            1.62,
        );
    }
    // Estelle Warp Shot post-warp landing aim telegraph
    for st in &arena.strikers {
        if let Some(ref pls) = st.pending_landing_shot {
            let (l_style, l_pri, l_sec) = vfx::telegraph_visual_for_card(
                CardId::EstelleWarpShot,
                Some(StrikerId::Estelle),
            );
            let prog = (1.0 - pls.remaining_aim / pls.total_aim.max(0.05)).clamp(0.0, 1.0);
            spawn_corridor_sweep(
                &mut commands,
                &vp,
                &mut assets,
                &mut vfx_mats,
                l_style,
                l_pri,
                l_sec,
                st.team,
                st.pos,
                pls.aim_dir,
                pls.range,
                pls.half_width,
                prog,
                0.86,
                l_pri,
                elapsed,
                in_lab,
                &mut gizmos,
                1.63,
            );
        }
    }
    for p in &arena.projectiles {
        let wp = vp.to_world(p.pos);
        let ang = p.vel.y.atan2(p.vel.x);
        let prof = vfx::ability_vfx_profile(p.card_id);
        let proj_rot = match prof.proj_base_idx {
            0 | 2 | 4 | 8 | 14 => ang,
            6 | 12 => ang + elapsed * 9.0,
            _ => 0.15 * (elapsed * 8.0).sin(),
        };
        let frame_idx = prof.proj_base_idx + (((elapsed * 10.0) as usize) % 2);
        let mut sp = Sprite::from_atlas_image(
            pixel_assets.projectiles_sheet.clone(),
            TextureAtlas {
                layout: pixel_assets.projectiles_layout.clone(),
                index: frame_idx.min(15),
            },
        );
        let proj_sz = if p.card_id == CardId::KaiFireBarrage {
            (p.radius * s * 3.05).max(26.0)
        } else if p.card_id == CardId::KaiInfernus || p.explode_radius > 0.0 {
            (p.radius * s * 3.75).max(64.0)
        } else if matches!(p.card_id, CardId::KaiMarksmanBolt | CardId::KaiSalvo) {
            (p.radius * s * 3.35).max(34.0)
        } else {
            (p.radius * s * 3.55).max(38.0)
        };
        if p.empowered_snipe {
            sp.color = Color::srgb(1.35, 1.15, 0.70);
        }
        sp.custom_size = Some(Vec2::splat(proj_sz));
        commands.spawn((
            sp,
            Transform::from_xyz(wp.x, wp.y, 5.55).with_rotation(Quat::from_rotation_z(proj_rot)),
            TransientArenaMesh,
        ));
    }
    for b in &arena.beams {
        let p1 = vp.to_world(b.from);
        let p2 = vp.to_world(b.to);
        let alpha = (b.remaining / b.max_duration.max(0.05)).clamp(0.0, 1.0);
        let cast_age = (1.0 - alpha).clamp(0.0, 1.0);
        let b_choreo = b.card_id.map(vfx::move_choreography);
        let b_pri = if let Some(ch) = b_choreo {
            ch.primary
        } else if b.team == TeamSide::Player {
            ACCENT_CLUB
        } else {
            ACCENT_RIVAL
        };

        match b.style {
            BeamStyle::CoreStrikeArc => {}
            BeamStyle::BlinkTrace => {
                gizmos.line_2d(p1, p2, b_pri.with_alpha(alpha * 0.65));
                draw_diamond_reticle(
                    &mut gizmos,
                    p2,
                    12.0 * s.max(0.75),
                    b_pri.with_alpha(alpha * 0.80),
                );
                let diff = b.to - b.from;
                let len = diff.length();
                if len > 4.0 {
                    let (style, pri, sec) = b
                        .card_id
                        .map(|cid| vfx::telegraph_visual_for_card(cid, None))
                        .unwrap_or((vfx::TelegraphStyle::TempoWind, b_pri, PAPER_BG));
                    spawn_corridor_cast_vfx(
                        &vp,
                        &mut assets,
                        &mut vfx_mats,
                        style,
                        pri,
                        sec,
                        b.team,
                        b.from,
                        diff / len,
                        len,
                        b.width.max(14.0),
                        cast_age,
                        0.92 * alpha.sqrt(),
                        elapsed,
                        false,
                        false,
                        3.62,
                    );
                }
            }
            BeamStyle::Laser => {
                let clipped_to = clip_segment_end_to_arena(b.from, b.to);
                let arena_diff = clipped_to - b.from;
                let arena_len = arena_diff.length();
                if arena_len > 2.0 {
                    let arena_dir = arena_diff / arena_len;
                    let (style, pri, sec) = b
                        .card_id
                        .map(|cid| vfx::telegraph_visual_for_card(cid, None))
                        .unwrap_or((vfx::TelegraphStyle::Sniper, b_pri, PAPER_BG));
                    spawn_corridor_sweep(
                        &mut commands,
                        &vp,
                        &mut assets,
                        &mut vfx_mats,
                        style,
                        pri,
                        sec,
                        b.team,
                        b.from,
                        arena_dir,
                        arena_len,
                        b.width.max(12.0),
                        1.0 + cast_age,
                        0.84 * alpha.sqrt(),
                        pri,
                        elapsed,
                        in_lab,
                        &mut gizmos,
                        1.63,
                    );
                    spawn_corridor_cast_vfx(
                        &vp,
                        &mut assets,
                        &mut vfx_mats,
                        style,
                        pri,
                        sec,
                        b.team,
                        b.from,
                        arena_dir,
                        arena_len,
                        b.width.max(12.0),
                        cast_age,
                        0.96,
                        elapsed,
                        false,
                        true,
                        3.68,
                    );
                }
            }
            BeamStyle::MeleeSlash => {
                let diff = b.to - b.from;
                let len = diff.length();
                if len > 2.0 {
                    let dir = diff / len;
                    let (style, pri, sec) = b
                        .card_id
                        .map(|cid| vfx::telegraph_visual_for_card(cid, None))
                        .unwrap_or((vfx::TelegraphStyle::HeavyBrawl, b_pri, PAPER_BG));
                    if b.card_id == Some(CardId::JulietteCombustionKick) {
                        let arc_rad = b.width.max(len).max(40.0);
                        spawn_front_arc_telegraph(
                            &vp,
                            &mut assets,
                            &mut vfx_mats,
                            pri,
                            sec,
                            b.team,
                            b.from,
                            dir,
                            arc_rad,
                            1.0 + cast_age,
                            0.86 * alpha.sqrt(),
                            elapsed,
                            in_lab,
                            &mut gizmos,
                            1.63,
                        );
                        spawn_aoe_cast_vfx(
                            &vp,
                            &mut assets,
                            &mut vfx_mats,
                            style,
                            pri,
                            sec,
                            b.team,
                            b.from,
                            arc_rad,
                            Some(dir),
                            cast_age,
                            0.96,
                            elapsed,
                            3.66,
                        );
                    } else {
                        spawn_corridor_sweep(
                            &mut commands,
                            &vp,
                            &mut assets,
                            &mut vfx_mats,
                            style,
                            pri,
                            sec,
                            b.team,
                            b.from,
                            dir,
                            len,
                            b.width.max(14.0),
                            1.0 + cast_age,
                            0.88 * alpha.sqrt(),
                            pri,
                            elapsed,
                            in_lab,
                            &mut gizmos,
                            1.63,
                        );
                        spawn_corridor_cast_vfx(
                            &vp,
                            &mut assets,
                            &mut vfx_mats,
                            style,
                            pri,
                            sec,
                            b.team,
                            b.from,
                            dir,
                            len,
                            b.width.max(14.0),
                            cast_age,
                            0.96,
                            elapsed,
                            false,
                            true,
                            3.66,
                        );
                    }
                }
            }
            BeamStyle::ShockRing => {
                let radius = (b.width * 0.5).max(18.0);
                let (style, pri, sec) = b
                    .card_id
                    .map(|cid| vfx::telegraph_visual_for_card(cid, None))
                    .unwrap_or((vfx::TelegraphStyle::HeavyBrawl, b_pri, PAPER_BG));
                let is_cmd = style == vfx::TelegraphStyle::CommandAura;
                let base_op = if is_cmd {
                    0.26 * alpha
                } else {
                    0.86 * alpha.sqrt()
                };
                let cast_op = if is_cmd { 0.30 * alpha } else { 0.95 };
                let cast_z = if is_cmd { 1.64 } else { 3.64 };
                spawn_aoe_sweep(
                    &mut commands,
                    &vp,
                    &mut assets,
                    &mut vfx_mats,
                    style,
                    pri,
                    sec,
                    b.team,
                    b.from,
                    radius,
                    1.0 + cast_age,
                    base_op,
                    pri,
                    elapsed,
                    in_lab,
                    &mut gizmos,
                    1.63,
                );
                if !is_cmd || b.card_id == Some(CardId::KaiGetOff) {
                    spawn_aoe_cast_vfx(
                        &vp,
                        &mut assets,
                        &mut vfx_mats,
                        style,
                        pri,
                        sec,
                        b.team,
                        b.from,
                        radius,
                        None,
                        cast_age,
                        cast_op,
                        elapsed,
                        cast_z,
                    );
                }
            }
        }
    }

    let used_telegraphs = assets.telegraph_transforms.len();
    for (slot, mut t_tf, mut t_vis) in &mut telegraph_quad_q {
        if slot.0 < used_telegraphs {
            *t_tf = assets.telegraph_transforms[slot.0];
            *t_vis = Visibility::Visible;
        } else {
            *t_vis = Visibility::Hidden;
        }
    }
}

