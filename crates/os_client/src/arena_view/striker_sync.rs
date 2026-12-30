#[allow(unused_imports)]
use super::*;

pub fn sync_arena_pucks_and_popups(
    _commands: Commands,
    time: Res<Time>,
    vp: Res<PitchViewport>,
    editor: Res<crate::editor::EditorState>,
    vfx_tracker: Res<vfx::VfxTracker>,
    mut match_res: ResMut<MatchResource>,
    pixel_assets: Res<PixelArtAssets>,
    assets: Res<ArenaAssets>,
    mut puck_q: Query<(&StrikerPuck, &mut StrikerAnimState, &mut Transform, &mut Visibility, &Children)>,
    mut ground_q: Query<
        (&StrikerGroundPart, &mut Transform, &mut MeshMaterial2d<ColorMaterial>, &mut Visibility),
        (
            Without<StrikerPuck>,
            Without<StrikerSprite>,
            Without<StrikerBarPart>,
            Without<StrikerStatusPart>,
            Without<StrikerStatusText>,
        ),
    >,
    mut sprite_q: Query<
        (&mut Transform, &mut Sprite),
        (
            With<StrikerSprite>,
            Without<StrikerPuck>,
            Without<StrikerGroundPart>,
            Without<StrikerBarPart>,
            Without<StrikerStatusPart>,
            Without<StrikerStatusText>,
        ),
    >,
    mut bar_q: Query<
        (&StrikerBarPart, &mut Transform, &mut Sprite, &mut Visibility),
        (
            Without<StrikerPuck>,
            Without<StrikerGroundPart>,
            Without<StrikerSprite>,
            Without<StrikerStatusPart>,
            Without<StrikerStatusText>,
        ),
    >,
    mut status_sprite_q: Query<
        (&StrikerStatusPart, &mut Transform, &mut Sprite, &mut Visibility),
        (
            Without<StrikerPuck>,
            Without<StrikerGroundPart>,
            Without<StrikerSprite>,
            Without<StrikerBarPart>,
            Without<StrikerStatusText>,
        ),
    >,
    mut status_text_q: Query<
        (&StrikerStatusText, &mut Transform, &mut Text2d, &mut Visibility),
        (
            Without<StrikerPuck>,
            Without<StrikerGroundPart>,
            Without<StrikerSprite>,
            Without<StrikerBarPart>,
            Without<StrikerStatusPart>,
        ),
    >,
) {
    if match_res.app_screen != crate::state::AppScreen::LiveMatch {
        for (_, _, _, mut vis, _) in &mut puck_q {
            *vis = Visibility::Hidden;
        }
        return;
    }

    let s = vp.scale;
    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();
    let hitstop_active = match_res.match_state.arena.hitstop_remaining > 0.0;
    let in_lab = editor.open && editor.lab_mode;

    // 6. Sync Animated Pixel Strikers & Visual-Only Status / Respawn Indicators (zero arena text)
    for (puck, mut anim, mut tf, mut vis, children) in &mut puck_q {
        let st = match_res.match_state.arena.striker(puck.team, puck.role);
        if st.ko_timer > 900.0 || (in_lab && puck.role != RoleSlot::Striker) {
            *vis = Visibility::Hidden;
            continue;
        }
        let wp = vp.to_world(st.pos);
        let derived = st.derived();
        let rad = derived.radius * s;

        let kb_speed = st.knockback_vel.length();
        let discrete_hit = st.hitstun_timer > anim.prev_hitstun + 0.005
            || kb_speed > anim.prev_kb_speed + 28.0
            || (st.last_hit_by.is_some()
                && st.last_hit_age < 0.05
                && anim.prev_last_hit_age >= 0.05
                && st.cards_cast_count == anim.prev_casts);
        if discrete_hit {
            anim.hit_flash_timer = anim.hit_flash_timer.max(0.11);
        }

        if st.cards_cast_count > anim.prev_casts {
            anim.active_ability_card = st.last_cast_card;
            let dur = st
                .last_cast_card
                .map(|c| vfx::move_choreography_for_caster(c, Some(st.id)).anim_duration)
                .unwrap_or(0.56);
            anim.ability_anim_duration = dur;
            anim.ability_anim_timer = dur;
        } else if st.contribution.core_strikes > anim.prev_strikes && anim.ability_anim_timer <= 0.0 {
            anim.basic_strike_timer = 0.32;
        }
        anim.prev_hitstun = st.hitstun_timer;
        anim.prev_kb_speed = kb_speed;
        anim.prev_last_hit_age = st.last_hit_age;
        anim.prev_strikes = st.contribution.core_strikes;
        anim.prev_casts = st.cards_cast_count;
        anim.basic_strike_timer = (anim.basic_strike_timer - dt).max(0.0);
        anim.ability_anim_timer = (anim.ability_anim_timer - dt).max(0.0);
        anim.hit_flash_timer = (anim.hit_flash_timer - dt).max(0.0);
        anim.afterimage_timer = (anim.afterimage_timer - dt).max(0.0);
        anim.anim_clock += dt;

        let lost_control = has_lost_character_control(st);
        if lost_control {
            anim.ability_anim_timer = 0.0;
            anim.basic_strike_timer = 0.0;
        }
        let sprite_size = (derived.radius * 3.85 * s).max(38.0);

        let facing_sign = if st.facing.x < -0.05 { -1.0_f32 } else { 1.0_f32 };
        let mut sprite_offset = Vec2::ZERO;
        let mut sprite_rot = 0.0_f32;
        let mut sprite_scale = Vec3::ONE;

        let is_goal_scorer_cel = !in_lab
            && matches!(match_res.match_state.phase, MatchPhase::GoalCelebration { .. })
            && match_res
                .match_state
                .arena
                .last_goal_info
                .as_ref()
                .is_some_and(|g| g.scoring_team == puck.team && g.scorer_slot == puck.role);
        let uncancellable_windup = st.windup_card.is_some()
            && (st.has_status(StatusKind::Unstoppable) || st.is_uncancellable_force_palm());
        let (row, frame_col): (usize, usize) = if st.is_ko() {
            (5, ((anim.anim_clock * 5.0) as usize) % 4)
        } else if is_goal_scorer_cel {
            sprite_offset.y = 8.0 * s * (elapsed * 7.0).sin().abs();
            (8, ((elapsed * 6.0) as usize) % 4)
        } else if let Some(leap) = &st.active_leap {
            let choreo = vfx::move_choreography_for_caster(leap.card_id, Some(st.id));
            let prog = (leap.elapsed / leap.duration.max(0.05)).clamp(0.0, 1.0);
            let k = ((prog * 4.0) as usize).min(3);
            sprite_rot = -facing_sign * 0.18 * (0.45 - prog);
            if prog < 0.18 || prog > 0.85 {
                sprite_scale = Vec3::new(1.12, 0.88, 1.0);
            }
            let (r, c) = choreo.frames[k];
            (r as usize, c as usize)
        } else if let Some(dash) = &st.active_dash {
            let ch = vfx::move_choreography_for_caster(dash.card_id, Some(st.id));
            let f = if ((anim.anim_clock * 14.0) as usize) % 2 == 0 {
                ch.frames[1]
            } else {
                ch.frames[2]
            };
            (f.0 as usize, f.1 as usize)
        } else if uncancellable_windup {
            sprite_scale = Vec3::new(1.12, 0.88, 1.0);
            let w_card = st.windup_card.expect("windup present").0;
            let f0 = vfx::move_choreography_for_caster(w_card, Some(st.id)).frames[0];
            (f0.0 as usize, f0.1 as usize)
        } else if lost_control {
            if st.has_status(StatusKind::Frozen) {
                (4, 1)
            } else if st.has_status(StatusKind::Grappled) {
                (4, ((anim.anim_clock * 6.0) as usize % 2) + 1)
            } else if st.hitstun_timer > 0.0 {
                let stun_prog = (1.0 - (st.hitstun_timer / 0.36).clamp(0.0, 1.0)).clamp(0.0, 0.99);
                (4, (stun_prog * 4.0) as usize)
            } else {
                (4, 2)
            }
        } else if anim.ability_anim_timer > 0.0 {
            let choreo = anim
                .active_ability_card
                .map(|c| vfx::move_choreography_for_caster(c, Some(st.id)));
            let prog = 1.0
                - (anim.ability_anim_timer / anim.ability_anim_duration.max(0.05)).clamp(0.0, 1.0);
            let k = ((prog * 4.0) as usize).min(3);
            let (mut target_row, mut col) = choreo
                .map(|ch| (ch.frames[k].0 as usize, ch.frames[k].1 as usize))
                .unwrap_or((6, k));
            if let Some(ch) = choreo {
                match ch.body_motion {
                    vfx::BodyMotion::HeavyLunge => {
                        let thrust = (prog * std::f32::consts::PI).sin();
                        sprite_offset.x = facing_sign * 14.0 * s * thrust;
                        sprite_rot = -facing_sign * 0.15 * thrust;
                        sprite_scale = Vec3::new(1.0 + 0.16 * thrust, 1.0 - 0.08 * thrust, 1.0);
                    }
                    vfx::BodyMotion::UppercutRise => {
                        let rise = (prog * std::f32::consts::PI).sin();
                        sprite_offset.y = 22.0 * s * rise;
                        sprite_scale = Vec3::new(0.92, 1.16 * (0.9 + 0.1 * rise), 1.0);
                    }
                    vfx::BodyMotion::LowSweep => {
                        let sweep = (prog * std::f32::consts::PI).sin();
                        sprite_offset.x = facing_sign * 10.0 * s * sweep;
                        sprite_offset.y = -5.0 * s * sweep;
                        sprite_rot = facing_sign * 0.18 * sweep;
                    }
                    vfx::BodyMotion::AerialDive => {
                        let arc = (prog * std::f32::consts::PI).sin();
                        sprite_offset.y = 24.0 * s * arc;
                        sprite_rot = -facing_sign * 0.14 * (0.5 - prog);
                        if prog > 0.78 {
                            sprite_scale = Vec3::new(1.18, 0.84, 1.0);
                        }
                    }
                    vfx::BodyMotion::SpinCyclone => {
                        sprite_offset.y = 10.0 * s * (prog * std::f32::consts::PI).sin();
                        sprite_rot = facing_sign * TAU * prog;
                    }
                    vfx::BodyMotion::RapidFlurry => {
                        let jab = (prog * std::f32::consts::PI * 7.0).sin();
                        sprite_offset.x = facing_sign * 6.0 * s * jab;
                        sprite_scale = Vec3::new(1.0 + 0.08 * jab.abs(), 0.96, 1.0);
                        let fk = if ((prog * 10.0) as usize) % 2 == 0 { 1 } else { 2 };
                        target_row = ch.frames[fk].0 as usize;
                        col = ch.frames[fk].1 as usize;
                    }
                    vfx::BodyMotion::RecoilShot => {
                        let kick = (1.0 - prog) * (prog * 3.5).min(1.0);
                        sprite_offset.x = -facing_sign * 10.0 * s * kick;
                    }
                    vfx::BodyMotion::SniperBrace => {
                        sprite_offset.x = -facing_sign * 5.0 * s * (prog * std::f32::consts::PI).sin();
                        sprite_scale = Vec3::new(1.06, 0.96, 1.0);
                    }
                    vfx::BodyMotion::CapeTwirl => {
                        sprite_rot = facing_sign * 0.24 * (prog * std::f32::consts::TAU).sin();
                        sprite_offset.y = 9.0 * s * (prog * std::f32::consts::PI).sin();
                    }
                    vfx::BodyMotion::GuardBrace => {
                        sprite_scale = Vec3::new(1.14, 0.88, 1.0);
                    }
                    vfx::BodyMotion::BellyCharge => {
                        let surge = (prog * std::f32::consts::PI).sin();
                        sprite_offset.x = facing_sign * 12.0 * s * surge;
                        sprite_scale = Vec3::new(1.18, 0.90, 1.0);
                    }
                    vfx::BodyMotion::ChainWhip => {
                        let snap = (prog * std::f32::consts::TAU).sin();
                        sprite_rot = -facing_sign * 0.18 * snap;
                        sprite_offset.x = facing_sign * 8.0 * s * snap.abs();
                    }
                    vfx::BodyMotion::RallyCommand => {
                        sprite_offset.y = 10.0 * s * (prog * std::f32::consts::PI).sin();
                        sprite_scale = Vec3::new(0.96, 1.12, 1.0);
                    }
                    vfx::BodyMotion::HexChannel => {
                        sprite_offset.y = 6.0 * s * (prog * 8.0).sin();
                    }
                    vfx::BodyMotion::ShadowGlide => {
                        sprite_offset.x = facing_sign * 9.0 * s * (prog * std::f32::consts::PI).sin();
                        sprite_scale = Vec3::new(1.12, 0.92, 1.0);
                    }
                    vfx::BodyMotion::GroundSlamFist => {
                        let slam = if prog < 0.45 {
                            -(prog / 0.45) * 14.0
                        } else {
                            let imp = ((prog - 0.45) / 0.55).clamp(0.0, 1.0);
                            14.0 * (1.0 - imp) - 6.0 * (imp * std::f32::consts::PI).sin()
                        };
                        sprite_offset.y = slam * s;
                        sprite_rot = -facing_sign * 0.14 * (prog * std::f32::consts::PI).sin();
                    }
                    vfx::BodyMotion::RoundhouseSweep => {
                        let swing = (prog * std::f32::consts::PI).sin();
                        sprite_offset.x = facing_sign * 11.0 * s * swing;
                        sprite_rot = -facing_sign * 0.28 * (prog * std::f32::consts::TAU).sin();
                    }
                    vfx::BodyMotion::BoxerCounterGuard => {
                        let brace = (prog * std::f32::consts::PI).sin();
                        sprite_offset.x = -facing_sign * 4.0 * s * brace;
                        sprite_scale = Vec3::new(1.06, 0.94, 1.0);
                    }
                    vfx::BodyMotion::PalmStrikeThrust => {
                        let strike = (prog * std::f32::consts::PI).sin();
                        sprite_offset.x = facing_sign * 13.0 * s * strike;
                        sprite_rot = -facing_sign * 0.12 * strike;
                    }
                    vfx::BodyMotion::GrappleClinch => {
                        let pull = (prog * std::f32::consts::TAU).sin();
                        sprite_offset.x = facing_sign * 9.0 * s * pull.abs();
                        sprite_rot = facing_sign * 0.16 * pull;
                    }
                }
            }
            (target_row.min(9), col.min(3))
        } else if anim.basic_strike_timer > 0.0 {
            let prog = 1.0 - (anim.basic_strike_timer / 0.32).clamp(0.0, 1.0);
            (3, ((prog * 4.0) as usize).min(3))
        } else if let Some((w_card, _)) = st.windup_card {
            sprite_scale = Vec3::new(1.12, 0.88, 1.0);
            let f0 = vfx::move_choreography_for_caster(w_card, Some(st.id)).frames[0];
            (f0.0 as usize, f0.1 as usize)
        } else if let Some(dash) = &st.active_dash {
            let ch = vfx::move_choreography_for_caster(dash.card_id, Some(st.id));
            let f = if ((anim.anim_clock * 14.0) as usize) % 2 == 0 {
                ch.frames[1]
            } else {
                ch.frames[2]
            };
            (f.0 as usize, f.1 as usize)
        } else if st.has_status(StatusKind::Evading) {
            (2, ((anim.anim_clock * 14.0) as usize) % 4)
        } else if st.vel.length() > 28.0 {
            (1, ((anim.anim_clock * 11.0) as usize) % 4)
        } else {
            (0, ((anim.anim_clock * 5.5) as usize) % 4)
        };
        let atlas_idx = row * 4 + frame_col;
        let flip_x = st.facing.x < -0.05;

        if lost_control && st.knockback_vel.length() > 165.0 {
            sprite_scale = Vec3::new(0.88, 1.15, 1.0);
        }

        let ko_respawn_time = read_db(|db| db.physics.ko_respawn_time).max(0.5);
        let ko_elapsed = if st.is_ko() {
            (ko_respawn_time - st.ko_timer).max(0.0)
        } else {
            0.0
        };
        let hide_ko_body = st.is_ko() && ko_elapsed > 0.55;

        let jitter_x = if lost_control && (hitstop_active || anim.hit_flash_timer > 0.02) {
            let intensity = (kb_speed / 360.0).clamp(0.4, 1.35);
            (elapsed * 75.0).sin() * 4.2 * intensity
        } else {
            0.0
        };
        let is_sf_caster = !in_lab
            && vfx_tracker.super_freeze_timer > 0.0
            && matches!(
                vfx_tracker.super_freeze_caster,
                Some((t, r, _, _)) if t == puck.team && r == puck.role
            );
        tf.translation = Vec3::new(
            wp.x + jitter_x,
            wp.y,
            if is_sf_caster {
                7.6
            } else if anim.ability_anim_timer > 0.18 || anim.basic_strike_timer > 0.16 || lost_control {
                5.6
            } else {
                5.0
            },
        );
        *vis = if hide_ko_body {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };

        let ko_alpha: f32 = if st.is_ko() {
            (1.0_f32 - ko_elapsed / 0.55).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let sprite_tint = if st.is_ko() {
            Color::srgba(0.95, 0.85, 0.90, ko_alpha)
        } else if lost_control && (hitstop_active || anim.hit_flash_timer > 0.02) {
            Color::srgb(2.3, 2.1, 1.9)
        } else if anim.hit_flash_timer > 0.0 {
            Color::srgb(1.85, 1.65, 1.5)
        } else if st.is_untargetable() {
            Color::srgba(0.68, 0.92, 1.30, 0.52)
        } else if st.has_status(StatusKind::Evading) {
            Color::srgb(0.65, 1.25, 1.45)
        } else if st.has_status(StatusKind::Breakdown) {
            Color::srgb(0.92, 0.62, 1.15)
        } else if st.has_status(StatusKind::Frozen) {
            Color::srgb(0.55, 0.92, 1.35)
        } else if st.has_status(StatusKind::Hexed)
            || st.has_status(StatusKind::Shrunk)
            || st.has_status(StatusKind::Curse)
        {
            Color::srgb(0.98, 0.52, 1.18)
        } else if st.status_stacks(StatusKind::Burn) > 0.0 {
            Color::srgb(1.25, 0.72, 0.50)
        } else {
            Color::WHITE
        };

        let air_h = st.airborne_height();
        let air_y = air_h * s;
        let y_bar = sprite_size * 0.60 + air_y;
        let is_staggered = st.has_status(StatusKind::Staggered);
        let pulse = if ((elapsed * 10.0) as i32) % 2 == 0 {
            1.0
        } else {
            0.55
        };

        let stag_pct = (st.stagger / derived.max_stagger).clamp(0.0, 1.0);
        let guard_pct = (st.guard / derived.max_stagger).clamp(0.0, 1.0);
        let stam_pct = (st.stamina / derived.max_stamina).clamp(0.0, 1.0);
        let bar_max_w = 48.0_f32;
        let sh_shrink = 1.0 - (air_h / 240.0).clamp(0.0, 0.45);

        let mut active_statuses: Vec<(StatusKind, f32)> = Vec::with_capacity(MAX_STATUS_SLOTS);
        if !st.is_ko() {
            for sf in &st.statuses {
                if sf.remaining <= 0.0 || active_statuses.iter().any(|(k, _)| *k == sf.kind) {
                    continue;
                }
                let val = if sf.kind.is_stackable() {
                    st.status_stacks(sf.kind)
                } else {
                    sf.potency
                };
                active_statuses.push((sf.kind, val));
            }
            active_statuses.sort_by_key(|(k, _)| k.display_priority());
            active_statuses.truncate(MAX_STATUS_SLOTS);
        }
        let status_count = active_statuses.len();
        let status_y = y_bar - 13.5;
        let status_step = 15.0_f32;

        for &child in children.iter() {
            if let Ok((part, mut gtf, mut gmat, mut gvis)) = ground_q.get_mut(child) {
                *gvis = if st.is_ko() {
                    Visibility::Hidden
                } else {
                    Visibility::Visible
                };
                match part {
                    StrikerGroundPart::Shadow => {
                        gtf.translation = Vec3::new(0.0, -rad * 0.16, -3.8);
                        gtf.scale = Vec3::new(rad * 0.88 * sh_shrink, rad * 0.42 * sh_shrink, 1.0);
                    }
                    StrikerGroundPart::RingOuter => {
                        let ring_scale = if !st.is_ko() && st.windup_card.is_some() {
                            1.12
                        } else if !st.is_ko() && is_staggered {
                            1.06
                        } else {
                            1.00
                        };
                        gtf.translation = Vec3::new(0.0, 0.0, -3.7);
                        gtf.scale = Vec3::new(rad * ring_scale, rad * ring_scale, 1.0);
                        gmat.0 = if st.is_ko() {
                            assets.ring_ko_mat.clone()
                        } else if st.windup_card.is_some() {
                            assets.ring_gold_mat.clone()
                        } else if is_staggered && ((elapsed * 10.0) as i32) % 2 == 0 {
                            assets.ring_gold_mat.clone()
                        } else if st.team == TeamSide::Player {
                            assets.ring_club_mat.clone()
                        } else {
                            assets.ring_rival_mat.clone()
                        };
                    }
                    StrikerGroundPart::RingInner => {
                        gtf.translation = Vec3::new(0.0, 0.0, -3.65);
                        gtf.scale = Vec3::new(rad * 0.86, rad * 0.86, 1.0);
                    }
                }
            }
            if let Ok((mut stf, mut sp)) = sprite_q.get_mut(child) {
                if anim.current_id != Some(st.id) {
                    anim.current_id = Some(st.id);
                    sp.image = pixel_assets.striker_sheet(st.id);
                    // Teams with pending artwork use their UI portrait as a match marker.
                    sp.texture_atlas = (!pixel_assets.uses_portrait_marker(st.id)).then(|| TextureAtlas {
                        layout: pixel_assets.striker_layout.clone(),
                        index: atlas_idx,
                    });
                }
                if let Some(atlas) = sp.texture_atlas.as_mut() {
                    atlas.index = atlas_idx;
                }
                sp.flip_x = flip_x;
                sp.color = sprite_tint;
                let marker = pixel_assets.uses_portrait_marker(st.id);
                sp.custom_size = Some(Vec2::splat(if marker { sprite_size * 0.68 } else { sprite_size }));
                stf.translation = Vec3::new(
                    sprite_offset.x,
                    sprite_size * 0.20 + sprite_offset.y + air_y,
                    0.2 + if air_y > 2.0 { 1.4 } else { 0.0 },
                );
                stf.rotation = Quat::from_rotation_z(sprite_rot);
                stf.scale = sprite_scale;
            }
            if let Ok((bpart, mut btf, mut bsp, mut bvis)) = bar_q.get_mut(child) {
                if st.is_ko() {
                    *bvis = Visibility::Hidden;
                } else {
                    *bvis = Visibility::Visible;
                    match bpart {
                        StrikerBarPart::Shadow => {
                            btf.translation = Vec3::new(2.0, y_bar - 2.0, 2.0);
                        }
                        StrikerBarPart::Rim => {
                            btf.translation = Vec3::new(0.0, y_bar, 2.1);
                            bsp.color = if is_staggered && pulse > 0.8 {
                                ACCENT_GOLD
                            } else {
                                PAPER_BG
                            };
                        }
                        StrikerBarPart::Bg => {
                            btf.translation = Vec3::new(0.0, y_bar, 2.2);
                        }
                        StrikerBarPart::StaggerFill => {
                            let w = bar_max_w * stag_pct;
                            btf.translation = Vec3::new(-bar_max_w * 0.5 + w * 0.5, y_bar + 1.3, 2.3);
                            bsp.custom_size = Some(Vec2::new(w, 4.0));
                            bsp.color = if is_staggered {
                                ACCENT_GOLD
                            } else if st.team == TeamSide::Player {
                                ACCENT_CLUB
                            } else {
                                ACCENT_RIVAL
                            };
                        }
                        StrikerBarPart::GuardFill => {
                            if st.guard > 1.0 {
                                let w = bar_max_w * guard_pct;
                                btf.translation = Vec3::new(-bar_max_w * 0.5 + w * 0.5, y_bar + 1.3, 2.35);
                                bsp.custom_size = Some(Vec2::new(w, 4.0));
                            } else {
                                *bvis = Visibility::Hidden;
                            }
                        }
                        StrikerBarPart::StaminaFill => {
                            let w = bar_max_w * stam_pct;
                            btf.translation = Vec3::new(-bar_max_w * 0.5 + w * 0.5, y_bar - 2.1, 2.3);
                            bsp.custom_size = Some(Vec2::new(w, 1.8));
                        }
                    }
                }
            }
            if let Ok((spart, mut sttf, mut stsp, mut stvis)) = status_sprite_q.get_mut(child) {
                let slot = match spart {
                    StrikerStatusPart::SlotBg(idx) | StrikerStatusPart::SlotIcon(idx) => *idx,
                };
                if let Some(&(kind, _)) = active_statuses.get(slot) {
                    let x = (slot as f32 - (status_count as f32 - 1.0) * 0.5) * status_step;
                    *stvis = Visibility::Visible;
                    match spart {
                        StrikerStatusPart::SlotBg(_) => {
                            sttf.translation = Vec3::new(x, status_y, 2.40);
                        }
                        StrikerStatusPart::SlotIcon(_) => {
                            sttf.translation = Vec3::new(x, status_y, 2.45);
                            stsp.image = pixel_assets.status_icon(kind);
                        }
                    }
                } else {
                    *stvis = Visibility::Hidden;
                }
            }
            if let Ok((tpart, mut ttf, mut t2d, mut tvis)) = status_text_q.get_mut(child) {
                let slot = match tpart {
                    StrikerStatusText::Shadow(idx) | StrikerStatusText::Count(idx) => *idx,
                };
                if let Some(&(kind, val)) = active_statuses.get(slot) {
                    if kind.is_stackable() || val >= 1.5 {
                        let x = (slot as f32 - (status_count as f32 - 1.0) * 0.5) * status_step;
                        let stacks = if kind == StatusKind::TakeAim {
                            val.round().clamp(0.0, 100.0) as u32
                        } else {
                            val.round().max(1.0) as u32
                        };
                        t2d.0 = stacks.to_string();
                        *tvis = Visibility::Visible;
                        match tpart {
                            StrikerStatusText::Shadow(_) => {
                                ttf.translation = Vec3::new(x + 4.5, status_y - 4.2, 2.50);
                            }
                            StrikerStatusText::Count(_) => {
                                ttf.translation = Vec3::new(x + 3.8, status_y - 3.5, 2.55);
                            }
                        }
                    } else {
                        *tvis = Visibility::Hidden;
                    }
                } else {
                    *tvis = Visibility::Hidden;
                }
            }
        }
    }

    match_res.seen_event_count = match_res.match_state.events.len();
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_sideline_coaches(
    time: Res<Time>,
    vp: Res<PitchViewport>,
    editor: Res<crate::editor::EditorState>,
    mut match_res: ResMut<MatchResource>,
    pixel_assets: Res<PixelArtAssets>,
    assets: Res<ArenaAssets>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut coach_q: Query<
        (
            &SidelineCoachVisual,
            &mut SidelineCoachAnimState,
            &mut Transform,
            &mut Visibility,
            &Children,
        ),
        (
            Without<SidelineCoachSprite>,
            Without<SidelineCoachEmoteBubble>,
            Without<SidelineCoachGroundPart>,
            Without<CoachMoveWaypoint>,
        ),
    >,
    mut ground_q: Query<
        (&SidelineCoachGroundPart, &mut Transform),
        (
            Without<SidelineCoachVisual>,
            Without<SidelineCoachSprite>,
            Without<SidelineCoachEmoteBubble>,
            Without<CoachMoveWaypoint>,
        ),
    >,
    mut sprite_q: Query<
        (&mut Transform, &mut Sprite),
        (
            With<SidelineCoachSprite>,
            Without<SidelineCoachVisual>,
            Without<SidelineCoachEmoteBubble>,
            Without<SidelineCoachGroundPart>,
            Without<CoachMoveWaypoint>,
        ),
    >,
    mut bubble_q: Query<
        (&mut Transform, &mut Sprite, &mut Visibility),
        (
            With<SidelineCoachEmoteBubble>,
            Without<SidelineCoachVisual>,
            Without<SidelineCoachSprite>,
            Without<SidelineCoachGroundPart>,
            Without<CoachMoveWaypoint>,
        ),
    >,
    mut waypoint_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<CoachMoveWaypoint>,
            Without<SidelineCoachVisual>,
            Without<SidelineCoachSprite>,
            Without<SidelineCoachEmoteBubble>,
            Without<SidelineCoachGroundPart>,
        ),
    >,
) {
    if match_res.app_screen != crate::state::AppScreen::LiveMatch {
        for (_, _, _, mut vis, _) in &mut coach_q {
            *vis = Visibility::Hidden;
        }
        for (_, mut wvis) in &mut waypoint_q {
            *wvis = Visibility::Hidden;
        }
        return;
    }

    let dt = time.delta_secs();
    let s = vp.scale;
    let in_lab = editor.open && editor.lab_mode;
    let gender = match_res.match_state.arena.player_coach_gender;

    for (visual, mut anim, mut tf, mut vis, children) in &mut coach_q {
        if in_lab {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let coach = match_res.match_state.arena.sideline_coach(visual.team);
        let top_walkway_nudge = if coach.pos.y > 475.0 { -18.0 } else { 0.0 };
        let wp = vp.to_world(coach.pos + Vec2::new(0.0, top_walkway_nudge));
        tf.translation = Vec3::new(wp.x, wp.y, 2.68);

        if coach.command_kind != anim.prev_cmd_kind {
            anim.cmd_clock = 0.0;
            anim.prev_cmd_kind = coach.command_kind;
        }
        let cur_emote = coach.active_emote.map(|(e, _)| e);
        if cur_emote != anim.prev_emote {
            anim.emote_clock = 0.0;
            anim.prev_emote = cur_emote;
        }
        anim.walk_clock += dt;
        anim.cmd_clock += dt;
        anim.emote_clock += dt;

        let (row, col) = if coach.command_timer > 0.0 {
            (2_usize, ((anim.cmd_clock * 8.0) as usize) % 4)
        } else if let Some((emote, _)) = coach.active_emote {
            let dur = emote.duration().max(0.1);
            let prog = (anim.emote_clock / dur).clamp(0.0, 0.999);
            (emote.atlas_row(), ((prog * 4.0) as usize).min(3))
        } else if coach.vel.length() > 10.0 {
            (1_usize, ((anim.walk_clock * 10.0) as usize) % 4)
        } else {
            (0_usize, ((anim.walk_clock * 4.5) as usize) % 4)
        };
        let atlas_idx = row * 4 + col;
        let flip_x = coach.facing_x < -0.05;
        let facing_sign = if flip_x { -1.0_f32 } else { 1.0_f32 };
        let sprite_size = (24.0 * 3.85 * s).max(38.0);
        let pulse = if coach.command_timer > 0.0
            && anim.cmd_clock < 0.25
            && matches!(
                coach.command_kind,
                CoachCommandKind::StrategyCall | CoachCommandKind::PlayTactic
            ) {
            1.08
        } else {
            1.0
        };

        let mut emote_offset = Vec2::ZERO;
        let mut emote_rot = 0.0_f32;
        let mut emote_scale = Vec3::ONE;
        if coach.command_timer <= 0.0 {
            if let Some((emote, _)) = coach.active_emote {
                let dur = emote.duration().max(0.1);
                let prog = (anim.emote_clock / dur).clamp(0.0, 1.0);
                match emote {
                    os_core::CoachEmote::Point => {
                        let thrust = (prog * std::f32::consts::PI).sin();
                        emote_offset.x = facing_sign * 7.0 * s * thrust;
                        emote_rot = -facing_sign * 0.09 * thrust;
                        emote_scale = Vec3::new(1.0 + 0.08 * thrust, 1.0 - 0.04 * thrust, 1.0);
                    }
                    os_core::CoachEmote::Taunt => {
                        let sway = (prog * std::f32::consts::TAU * 1.5).sin();
                        emote_offset.x = facing_sign * 3.5 * s * sway;
                        emote_rot = facing_sign * 0.11 * sway;
                        emote_scale = Vec3::new(1.04, 0.98 + 0.04 * sway.abs(), 1.0);
                    }
                    os_core::CoachEmote::Frustrated => {
                        let hop = (prog * std::f32::consts::PI * 4.0).sin().abs();
                        let jitter = (prog * std::f32::consts::PI * 10.0).sin();
                        emote_offset.x = jitter * 3.2 * s;
                        emote_offset.y = hop * 6.5 * s;
                        emote_scale = Vec3::new(
                            1.0 + 0.06 * (1.0 - hop),
                            1.0 - 0.06 * (1.0 - hop),
                            1.0,
                        );
                    }
                    os_core::CoachEmote::Cheer => {
                        let jump = (prog * std::f32::consts::PI).sin();
                        emote_offset.y = 14.0 * s * jump;
                        emote_scale = if prog < 0.16 || prog > 0.86 {
                            Vec3::new(1.10, 0.90, 1.0)
                        } else {
                            Vec3::new(0.96, 1.06, 1.0)
                        };
                    }
                }
            }
        }

        let gender_changed = anim.prev_gender != Some(gender);
        if gender_changed {
            anim.prev_gender = Some(gender);
        }

        for &child in children.iter() {
            if let Ok((part, mut gtf)) = ground_q.get_mut(child) {
                match part {
                    SidelineCoachGroundPart::Shadow => {
                        gtf.translation = Vec3::new(0.0, -3.5 * s, -0.18);
                        gtf.scale = Vec3::new(15.5 * s, 7.2 * s, 1.0);
                    }
                    SidelineCoachGroundPart::RingOuter => {
                        gtf.translation = Vec3::new(0.0, 0.0, -0.14);
                        gtf.scale = Vec3::new(16.5 * s, 16.5 * s, 1.0);
                    }
                    SidelineCoachGroundPart::RingInner => {
                        gtf.translation = Vec3::new(0.0, 0.0, -0.10);
                        gtf.scale = Vec3::new(14.2 * s, 14.2 * s, 1.0);
                    }
                }
            }
            if let Ok((mut stf, mut sp)) = sprite_q.get_mut(child) {
                if gender_changed {
                    sp.image = pixel_assets.coach_sheet(visual.team, gender);
                }
                if let Some(atlas) = sp.texture_atlas.as_mut() {
                    atlas.index = atlas_idx;
                }
                sp.flip_x = flip_x;
                sp.custom_size = Some(Vec2::splat(sprite_size));
                stf.translation = Vec3::new(
                    emote_offset.x,
                    sprite_size * 0.20 + emote_offset.y,
                    0.0,
                );
                stf.rotation = Quat::from_rotation_z(emote_rot);
                stf.scale = emote_scale * Vec3::splat(pulse);
            }
            if let Ok((mut btf, mut bsp, mut bvis)) = bubble_q.get_mut(child) {
                if let Some((emote, remaining)) = coach.active_emote {
                    *bvis = Visibility::Visible;
                    if let Some(atlas) = bsp.texture_atlas.as_mut() {
                        atlas.index = emote.bubble_col();
                    }
                    let pop = if anim.emote_clock < 0.15 {
                        let t = (anim.emote_clock / 0.15).clamp(0.0, 1.0);
                        let overshoot = 1.0 + 0.24 * (t * std::f32::consts::PI).sin();
                        (t * 1.15).min(1.0) * overshoot
                    } else {
                        1.0
                    };
                    let alpha = if remaining < 0.25 {
                        (remaining / 0.25).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    bsp.color = Color::srgba(1.0, 1.0, 1.0, alpha);
                    let bubble_size = (46.0 * s).max(34.0);
                    bsp.custom_size = Some(Vec2::splat(bubble_size));
                    let (bx, by) = if coach.pos.y > 475.0 {
                        (28.0 * s, 16.0 * s)
                    } else {
                        (22.0 * s, 32.0 * s)
                    };
                    btf.translation = Vec3::new(bx, by, 0.45);
                    btf.scale = Vec3::splat(pop);
                } else {
                    *bvis = Visibility::Hidden;
                }
            }
        }
    }

    if let Some((_, ref mut rem)) = match_res.coach_waypoint {
        *rem -= dt;
        if *rem <= 0.0 {
            match_res.coach_waypoint = None;
        }
    }

    for (mut wtf, mut wvis) in &mut waypoint_q {
        if let (false, Some((apos, rem))) = (in_lab, match_res.coach_waypoint) {
            let prog = (1.0 - (rem / 0.75).clamp(0.0, 1.0)).clamp(0.0, 1.0);
            let alpha = (1.0 - prog) * 0.88;
            if let Some(mat) = color_mats.get_mut(&assets.coach_waypoint_mat) {
                mat.color = ACCENT_CLUB.with_alpha(alpha);
            }
            let wp = vp.to_world(apos);
            wtf.translation = Vec3::new(wp.x, wp.y, 2.52);
            wtf.scale = Vec3::splat((18.0 + 10.0 * prog) * s);
            *wvis = Visibility::Visible;
        } else {
            *wvis = Visibility::Hidden;
        }
    }
}

