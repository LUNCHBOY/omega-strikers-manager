//! Clubhouse turn screen: visual-novel event scene.
//!
//! Full-bleed event illustration, frame-breaking character busts, a VN dialogue box with
//! event flavor, and a right-hand choice column (3 illustrated options, target picker, confirm).
//! After confirming, a reaction beat plays (striker line + rewards) before the next turn.

use bevy::prelude::*;
use os_core::{
    CardOwner, ClubEventOffer, ClubEventTargetMode, RoleSlot, RunOutcome, SeasonRunState, TeamSide,
    TurnBonusDraft,
};

use crate::interactions::UiHoverMat;
use crate::pixel_art::PixelArtAssets;
use crate::state::{MatchResource, TurnResultBeat};
use crate::theme::{
    txt, UiFonts, ACCENT_CLUB, ACCENT_EMERALD, ACCENT_GOLD, ACCENT_RIVAL, AHTEN_BORDER, AHTEN_CARD,
    AHTEN_CARD_HOVER, AHTEN_INK, AHTEN_INK_SOFT, AHTEN_SURFACE, COL_END, COL_PWR, COL_RES, COL_SPD,
    COL_WIT, CTA_BG, CTA_TEXT, PAPER_BG,
};
use crate::ui_style::{stat_gauge_material, strike_btn_material, sub_panel_material, PersonaUiMaterial};

use super::art::ArtCtx;
use super::ccg_card::{
    club_event_icon_and_accent, coach_card_ccg_spec, spawn_ccg_card, striker_move_ccg_spec,
};
use super::{
    spawn_backdrop_layer, spawn_season_top_nav, striker_accent_color, RlClickStrikerPodBtn,
    RlDismissTurnResultBtn, RlGoPreMatchBtn, RlPickTurnBonusCardBtn, RlPlayScheduleCardBtn,
    RlRerollTurnEventsBtn, RlSelectScheduleCardBtn, RlSkipTurnBonusCardBtn, DARK_TEXT,
};

const RIGHT_COL_W: f32 = 520.0;
const EDGE: f32 = 24.0;
const PANEL_FILL: Color = Color::srgba(0.035, 0.05, 0.10, 0.94);
const DIALOGUE_FILL: Color = Color::srgb(0.03, 0.04, 0.085);

enum Mode<'a> {
    Choose(&'a ClubEventOffer),
    Result(&'a TurnResultBeat),
    Draft(&'a TurnBonusDraft),
    Done,
}

struct Scene {
    backdrop: Handle<Image>,
    scrim: f32,
    /// Front-most bust first.
    busts: Vec<Handle<Image>>,
    nameplate: String,
    nameplate_col: Color,
    line: String,
}

pub fn render_clubhouse(
    parent: &mut ChildBuilder,
    match_res: &MatchResource,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    art: &ArtCtx,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    let Some(ref run) = match_res.season_run else {
        spawn_backdrop_layer(parent, pixel_assets.bg_clubhouse_lounge.clone(), 0.55);
        spawn_season_top_nav(parent, match_res, fonts, pixel_assets, ui_mats);
        return;
    };
    let club = &match_res.club;
    let sel_idx = match_res
        .selected_schedule_idx
        .min(run.current_turn_offers.len().saturating_sub(1));

    let mode = if let Some(ref beat) = match_res.turn_result {
        Mode::Result(beat)
    } else if let Some(ref draft) = run.pending_turn_draft {
        Mode::Draft(draft)
    } else if run.turns_remaining > 0 && run.outcome == RunOutcome::InProgress {
        match run.current_turn_offers.get(sel_idx) {
            Some(o) => Mode::Choose(o),
            None => Mode::Done,
        }
    } else {
        Mode::Done
    };

    let lounge = pixel_assets.bg_clubhouse_lounge.clone();
    let coach_bust = pixel_assets.coach_bust_hd(TeamSide::Player, club.coach_gender);
    let bust_of = |slot: RoleSlot| pixel_assets.striker_bust_hd(club.strikers[slot.index()].id);

    let scene = match &mode {
        Mode::Choose(offer) => {
            let (_, accent) = club_event_icon_and_accent(pixel_assets, offer.id);
            let busts = match offer.id.target_mode() {
                ClubEventTargetMode::Solo => vec![bust_of(match_res.schedule_target_a)],
                ClubEventTargetMode::Duo => vec![
                    bust_of(match_res.schedule_target_a),
                    bust_of(match_res.schedule_target_b),
                ],
                ClubEventTargetMode::RoleFixed(slot) => vec![bust_of(slot)],
                ClubEventTargetMode::Team => {
                    if offer.id.uses_target_a_upgrade_focus() {
                        vec![bust_of(match_res.schedule_target_a)]
                    } else {
                        vec![
                            bust_of(RoleSlot::Striker),
                            bust_of(RoleSlot::Midfield),
                            bust_of(RoleSlot::Goalie),
                        ]
                    }
                }
                ClubEventTargetMode::Coach => vec![coach_bust.clone()],
            };
            match art.event(offer.id) {
                Some(img) => Scene {
                    backdrop: img,
                    scrim: 0.0,
                    busts,
                    nameplate: offer.id.name().to_uppercase(),
                    nameplate_col: accent,
                    line: crate::flavor::event_flavor(offer.id).to_string(),
                },
                None => Scene {
                    backdrop: lounge.clone(),
                    scrim: 0.35,
                    busts,
                    nameplate: offer.id.name().to_uppercase(),
                    nameplate_col: accent,
                    line: crate::flavor::event_flavor(offer.id).to_string(),
                },
            }
        }
        Mode::Result(beat) => {
            let cat = beat.event.category();
            let (backdrop, scrim) = match art.event(beat.event) {
                Some(img) => (img, 0.0),
                None => (lounge.clone(), 0.35),
            };
            match beat.speaker {
                Some(id) => Scene {
                    backdrop,
                    scrim,
                    busts: vec![pixel_assets.striker_bust_hd(id)],
                    nameplate: os_core::striker_template(id).name.to_uppercase(),
                    nameplate_col: striker_accent_color(id),
                    line: crate::flavor::striker_reaction(id, cat).to_string(),
                },
                None => Scene {
                    backdrop,
                    scrim,
                    busts: vec![coach_bust.clone()],
                    nameplate: "COACH".to_string(),
                    nameplate_col: ACCENT_GOLD,
                    line: crate::flavor::coach_reaction(cat).to_string(),
                },
            }
        }
        Mode::Draft(_) => Scene {
            backdrop: lounge.clone(),
            scrim: 0.62,
            busts: Vec::new(),
            nameplate: String::new(),
            nameplate_col: ACCENT_GOLD,
            line: String::new(),
        },
        Mode::Done => Scene {
            backdrop: lounge.clone(),
            scrim: 0.25,
            busts: vec![coach_bust.clone()],
            nameplate: "COACH".to_string(),
            nameplate_col: ACCENT_GOLD,
            line: crate::flavor::coach_week_done(run.week).to_string(),
        },
    };

    spawn_backdrop_layer(parent, scene.backdrop.clone(), scene.scrim);
    spawn_season_top_nav(parent, match_res, fonts, pixel_assets, ui_mats);

    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_grow: 1.0,
            flex_basis: Val::Px(0.0),
            min_height: Val::Px(0.0),
            position_type: PositionType::Relative,
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|stage| {
            spawn_busts(stage, &scene.busts);
            if !matches!(mode, Mode::Draft(_)) {
                spawn_dialogue(stage, fonts, ui_mats, &scene);
            }
            match mode {
                Mode::Choose(_) => spawn_choice_column(
                    stage,
                    match_res,
                    run,
                    sel_idx,
                    fonts,
                    pixel_assets,
                    art,
                    ui_mats,
                ),
                Mode::Result(beat) => {
                    spawn_result_column(stage, match_res, run, beat, fonts, pixel_assets, ui_mats)
                }
                Mode::Done => spawn_done_column(stage, run, fonts, pixel_assets, ui_mats),
                Mode::Draft(draft) => {
                    spawn_draft_overlay(stage, match_res, draft, fonts, pixel_assets, ui_mats)
                }
            }
        });
}

fn spawn_busts(stage: &mut ChildBuilder, busts: &[Handle<Image>]) {
    // Each bust sits in a clipped portrait window just left of the choice column, so the
    // source art's hard crop edges are hidden behind clean window edges.
    // (right offset, window width, window height, tint) per depth; back-most spawned first.
    let base = RIGHT_COL_W + EDGE + 14.0;
    let layout: &[(f32, f32, f32, f32)] = match busts.len() {
        0 => &[],
        1 => &[(base, 470.0, 660.0, 1.0)],
        2 => &[(base, 400.0, 640.0, 1.0), (base + 414.0, 360.0, 600.0, 0.82)],
        _ => &[
            (base, 330.0, 620.0, 1.0),
            (base + 340.0, 300.0, 580.0, 0.86),
            (base + 650.0, 280.0, 540.0, 0.74),
        ],
    };
    for (i, handle) in busts.iter().enumerate().take(layout.len()).rev() {
        let (right, w, h, tint) = layout[i];
        let mut img = ImageNode::new(handle.clone());
        img.color = Color::srgb(tint, tint, tint + (1.0 - tint) * 0.35);
        stage
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(right),
                    bottom: Val::Px(EDGE + 40.0),
                    width: Val::Px(w),
                    height: Val::Px(h),
                    border: UiRect::all(Val::Px(2.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.07, 0.13, 0.55)),
                BorderColor(Color::srgba(1.0, 1.0, 1.0, 0.18)),
                PickingBehavior::IGNORE,
            ))
            .with_children(|win| {
                win.spawn((
                    img,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px((w - h) * 0.5),
                        top: Val::Px(0.0),
                        width: Val::Px(h),
                        height: Val::Px(h),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                ));
            });
    }
}

fn spawn_dialogue(
    stage: &mut ChildBuilder,
    fonts: &UiFonts,
    ui_mats: &mut Assets<PersonaUiMaterial>,
    scene: &Scene,
) {
    stage
        .spawn((
            MaterialNode(ui_mats.add(sub_panel_material(
                DIALOGUE_FILL,
                scene.nameplate_col,
                AHTEN_BORDER,
                5.0,
            ))),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(EDGE),
                right: Val::Px(RIGHT_COL_W + EDGE + 20.0),
                bottom: Val::Px(EDGE),
                height: Val::Px(172.0),
                padding: UiRect::new(Val::Px(38.0), Val::Px(38.0), Val::Px(38.0), Val::Px(18.0)),
                ..default()
            },
        ))
        .with_children(|dlg| {
            dlg.spawn((
                MaterialNode(ui_mats.add(strike_btn_material(
                    scene.nameplate_col,
                    PAPER_BG,
                    PAPER_BG,
                ))),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(28.0),
                    top: Val::Px(-18.0),
                    padding: UiRect::new(Val::Px(18.0), Val::Px(22.0), Val::Px(6.0), Val::Px(7.0)),
                    ..default()
                },
            ))
            .with_child((
                Text::new(scene.nameplate.clone()),
                txt(&fonts.display, 17.0),
                TextColor(DARK_TEXT),
            ));

            dlg.spawn((
                Text::new(scene.line.clone()),
                txt(&fonts.regular, 22.0),
                TextLayout::new_with_linebreak(LineBreak::WordBoundary),
                TextColor(AHTEN_INK),
                Node {
                    width: Val::Percent(100.0),
                    ..default()
                },
            ));
        });
}

fn right_column<'a>(
    stage: &'a mut ChildBuilder,
    ui_mats: &mut Assets<PersonaUiMaterial>,
    accent: Color,
) -> EntityCommands<'a> {
    stage.spawn((
        MaterialNode(ui_mats.add(sub_panel_material(PANEL_FILL, accent, AHTEN_BORDER, 5.0))),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(EDGE),
            top: Val::Px(16.0),
            bottom: Val::Px(EDGE),
            width: Val::Px(RIGHT_COL_W),
            padding: UiRect::all(Val::Px(18.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(12.0),
            overflow: Overflow::clip(),
            ..default()
        },
    ))
}

fn big_button<C: Component>(
    col: &mut ChildBuilder,
    fonts: &UiFonts,
    ui_mats: &mut Assets<PersonaUiMaterial>,
    label: &str,
    fill: Color,
    text_col: Color,
    enabled: bool,
    marker: C,
) {
    col.spawn((
        Button,
        MaterialNode(ui_mats.add(strike_btn_material(fill, ACCENT_GOLD, PAPER_BG))),
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(60.0),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        UiHoverMat {
            base_fill: fill,
            hover_fill: if enabled { ACCENT_GOLD } else { fill },
            base_border: PAPER_BG,
            hover_border: PAPER_BG,
        },
        marker,
    ))
    .with_child((
        Text::new(label.to_string()),
        txt(&fonts.display, 20.0),
        TextColor(text_col),
    ));
}

fn turn_header(
    col: &mut ChildBuilder,
    run: &SeasonRunState,
    fonts: &UiFonts,
    ui_mats: &mut Assets<PersonaUiMaterial>,
    show_reroll: bool,
) {
    let turn_num = (run.turns_total.saturating_sub(run.turns_remaining) + 1).min(run.turns_total);
    col.spawn(Node {
        width: Val::Percent(100.0),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Row,
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Center,
        ..default()
    })
    .with_children(|hdr| {
        hdr.spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(10.0),
            ..default()
        })
        .with_children(|l| {
            l.spawn((
                Text::new(format!("TURN {}/{}", turn_num, run.turns_total)),
                txt(&fonts.display, 18.0),
                TextColor(ACCENT_GOLD),
            ));
            for i in 0..run.turns_total {
                let used = i < run.turns_total - run.turns_remaining;
                l.spawn((
                    Node {
                        width: Val::Px(16.0),
                        height: Val::Px(6.0),
                        ..default()
                    },
                    BackgroundColor(if used {
                        Color::srgba(0.25, 0.30, 0.42, 0.8)
                    } else {
                        ACCENT_GOLD
                    }),
                ));
            }
        });

        if show_reroll {
            let can = run.turn_rerolls_remaining > 0 && run.outcome == RunOutcome::InProgress;
            let fill = if can { AHTEN_CARD } else { AHTEN_SURFACE };
            hdr.spawn((
                Button,
                MaterialNode(ui_mats.add(strike_btn_material(fill, ACCENT_CLUB, AHTEN_BORDER))),
                Node {
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                    ..default()
                },
                UiHoverMat {
                    base_fill: fill,
                    hover_fill: if can { AHTEN_CARD_HOVER } else { fill },
                    base_border: AHTEN_BORDER,
                    hover_border: ACCENT_CLUB,
                },
                RlRerollTurnEventsBtn,
            ))
            .with_child((
                Text::new(format!("REROLL ({})", run.turn_rerolls_remaining)),
                txt(&fonts.display, 11.0),
                TextColor(if can { ACCENT_CLUB } else { AHTEN_INK_SOFT }),
            ));
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn spawn_choice_column(
    stage: &mut ChildBuilder,
    match_res: &MatchResource,
    run: &SeasonRunState,
    sel_idx: usize,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    art: &ArtCtx,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    let club = &match_res.club;
    let offer = &run.current_turn_offers[sel_idx];
    let (_, sel_accent) = club_event_icon_and_accent(pixel_assets, offer.id);

    right_column(stage, ui_mats, sel_accent).with_children(|col| {
        turn_header(col, run, fonts, ui_mats, true);

        // 3 illustrated choices
        for (idx, o) in run.current_turn_offers.iter().enumerate() {
            let selected = idx == sel_idx;
            let (icon, accent) = club_event_icon_and_accent(pixel_assets, o.id);
            let cost = o.id.credit_cost();
            let affordable = club.club_funds >= cost;
            let fill = if selected {
                Color::srgba(0.12, 0.18, 0.31, 0.98)
            } else {
                AHTEN_CARD
            };
            let border = if selected { ACCENT_GOLD } else { AHTEN_BORDER };

            col.spawn((
                Button,
                MaterialNode(ui_mats.add(sub_panel_material(fill, accent, border, 4.0))),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(140.0),
                    flex_shrink: 0.0,
                    padding: UiRect::all(Val::Px(9.0)),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(14.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                UiHoverMat {
                    base_fill: fill,
                    hover_fill: if selected { fill } else { AHTEN_CARD_HOVER },
                    base_border: border,
                    hover_border: ACCENT_GOLD,
                },
                RlSelectScheduleCardBtn(idx),
            ))
            .with_children(|row| {
                // Thumbnail (event illustration, or tinted category icon while art is pending)
                row.spawn((
                    Node {
                        width: Val::Px(200.0),
                        height: Val::Px(112.0),
                        flex_shrink: 0.0,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(accent.with_alpha(0.22)),
                ))
                .with_children(|th| match art.event(o.id) {
                    Some(img) => {
                        th.spawn((
                            ImageNode::new(img),
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                        ));
                    }
                    None => {
                        th.spawn((
                            ImageNode::new(icon),
                            Node {
                                width: Val::Px(52.0),
                                height: Val::Px(52.0),
                                ..default()
                            },
                        ));
                    }
                });

                row.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: Val::Px(0.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    ..default()
                })
                .with_children(|info| {
                    info.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|tags| {
                        match o.id.badge_tag() {
                            Some(b) if o.id.category() == os_core::ClubEventCategory::StoryChain => {
                                tags.spawn((
                                    Text::new(b),
                                    txt(&fonts.display, 11.0),
                                    TextColor(accent),
                                ));
                            }
                            _ => {
                                tags.spawn((
                                    Text::new(o.id.category().label()),
                                    txt(&fonts.display, 11.0),
                                    TextColor(accent),
                                ));
                            }
                        }
                        tags.spawn((
                            Text::new(o.id.target_mode().label()),
                            txt(&fonts.display, 11.0),
                            TextColor(AHTEN_INK_SOFT),
                        ));
                        if cost > 0 {
                            tags.spawn((
                                Text::new(format!("{} CR", cost)),
                                txt(&fonts.display, 11.0),
                                TextColor(if affordable { ACCENT_GOLD } else { ACCENT_RIVAL }),
                            ));
                        } else if let Some(b) = o.id.badge_tag() {
                            if o.id.category() != os_core::ClubEventCategory::StoryChain {
                                tags.spawn((
                                    Text::new(b),
                                    txt(&fonts.display, 11.0),
                                    TextColor(crate::theme::ACCENT_VIOLET),
                                ));
                            }
                        }
                    });
                    info.spawn((
                        Text::new(o.id.name().to_uppercase()),
                        txt(&fonts.display, 18.0),
                        TextColor(if selected { PAPER_BG } else { AHTEN_INK }),
                    ));
                    info.spawn((
                        Text::new(o.summary(club, run)),
                        txt(&fonts.bold, 13.0),
                        TextLayout::new_with_linebreak(LineBreak::WordBoundary),
                        TextColor(if selected { ACCENT_GOLD } else { AHTEN_INK_SOFT }),
                    ));
                });
            });
        }

        // Target picker
        spawn_target_picker(col, match_res, offer, fonts, pixel_assets, ui_mats);

        if let Some(ref msg) = match_res.season_banner_msg {
            col.spawn((
                Text::new(msg.clone()),
                txt(&fonts.bold, 12.0),
                TextColor(ACCENT_RIVAL),
            ));
        }

        col.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });

        let cost = offer.id.credit_cost();
        let can_play = club.club_funds >= cost && run.outcome == RunOutcome::InProgress;
        if can_play {
            big_button(col, fonts, ui_mats, "CONFIRM", ACCENT_EMERALD, DARK_TEXT, true, RlPlayScheduleCardBtn(sel_idx));
        } else {
            big_button(
                col,
                fonts,
                ui_mats,
                &format!("NEED {} CR", cost),
                AHTEN_SURFACE,
                AHTEN_INK_SOFT,
                false,
                RlPlayScheduleCardBtn(sel_idx),
            );
        }
    });
}

fn spawn_target_picker(
    col: &mut ChildBuilder,
    match_res: &MatchResource,
    offer: &ClubEventOffer,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    let club = &match_res.club;
    let mode = offer.id.target_mode();
    let focus = offer.id.uses_target_a_upgrade_focus();
    let label = match mode {
        ClubEventTargetMode::Solo => "WHO GOES",
        ClubEventTargetMode::Duo => "PICK A PAIR",
        ClubEventTargetMode::RoleFixed(_) => "ASSIGNED",
        ClubEventTargetMode::Team if focus => "UPGRADE FOCUS",
        ClubEventTargetMode::Team => "WHOLE SQUAD",
        ClubEventTargetMode::Coach => "COACH ONLY",
    };

    col.spawn(Node {
        width: Val::Percent(100.0),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(6.0),
        ..default()
    })
    .with_children(|tp| {
        tp.spawn((
            Text::new(label),
            txt(&fonts.display, 12.0),
            TextColor(AHTEN_INK_SOFT),
        ));

        if mode == ClubEventTargetMode::Coach {
            tp.spawn((
                MaterialNode(ui_mats.add(sub_panel_material(AHTEN_CARD, ACCENT_GOLD, ACCENT_GOLD, 3.0))),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(80.0),
                    padding: UiRect::all(Val::Px(6.0)),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                },
            ))
            .with_children(|t| {
                t.spawn((
                    ImageNode::new(pixel_assets.coach_bust_hd(TeamSide::Player, club.coach_gender)),
                    Node {
                        width: Val::Px(68.0),
                        height: Val::Px(68.0),
                        ..default()
                    },
                ));
                t.spawn((
                    Text::new("HEAD COACH"),
                    txt(&fonts.display, 15.0),
                    TextColor(AHTEN_INK),
                ));
            });
            return;
        }

        tp.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|tiles| {
            for role in RoleSlot::ALL {
                let ps = &club.strikers[role.index()];
                let s_acc = striker_accent_color(ps.id);
                let (active, badge, clickable) = match mode {
                    ClubEventTargetMode::Solo => (role == match_res.schedule_target_a, None, true),
                    ClubEventTargetMode::Duo => {
                        if role == match_res.schedule_target_a {
                            (true, Some(("A", ACCENT_CLUB)), true)
                        } else if role == match_res.schedule_target_b {
                            (true, Some(("B", ACCENT_GOLD)), true)
                        } else {
                            (false, None, true)
                        }
                    }
                    ClubEventTargetMode::RoleFixed(r) => (role == r, None, false),
                    ClubEventTargetMode::Team if focus => {
                        (role == match_res.schedule_target_a, None, true)
                    }
                    _ => (true, None, false),
                };
                let border = match badge {
                    Some((_, c)) => c,
                    None if active => s_acc,
                    None => AHTEN_BORDER,
                };
                let fill = if active {
                    Color::srgba(0.12, 0.17, 0.29, 0.98)
                } else {
                    AHTEN_SURFACE
                };

                let mut tile = tiles.spawn((
                    MaterialNode(ui_mats.add(sub_panel_material(fill, s_acc, border, 3.0))),
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        height: Val::Px(80.0),
                        padding: UiRect::all(Val::Px(5.0)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(6.0),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                ));
                if clickable {
                    tile.insert((
                        Button,
                        UiHoverMat {
                            base_fill: fill,
                            hover_fill: AHTEN_CARD_HOVER,
                            base_border: border,
                            hover_border: ACCENT_GOLD,
                        },
                        RlClickStrikerPodBtn(role),
                    ));
                }
                tile.with_children(|t| {
                    let mut img = ImageNode::new(pixel_assets.striker_bust_hd(ps.id));
                    if !active {
                        img.color = Color::srgba(0.7, 0.72, 0.8, 0.6);
                    }
                    t.spawn((
                        img,
                        Node {
                            width: Val::Px(68.0),
                            height: Val::Px(68.0),
                            flex_shrink: 0.0,
                            ..default()
                        },
                    ));
                    t.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(2.0),
                        ..default()
                    })
                    .with_children(|n| {
                        n.spawn((
                            Text::new(os_core::striker_template(ps.id).name.to_uppercase()),
                            txt(&fonts.display, 13.0),
                            TextColor(if active { AHTEN_INK } else { AHTEN_INK_SOFT }),
                        ));
                        match badge {
                            Some((b, c)) => {
                                n.spawn((
                                    Text::new(b),
                                    txt(&fonts.display, 13.0),
                                    TextColor(c),
                                ));
                            }
                            None => {
                                n.spawn((
                                    Text::new(role.short_label().to_uppercase()),
                                    txt(&fonts.bold, 10.0),
                                    TextColor(AHTEN_INK_SOFT),
                                ));
                            }
                        }
                    });
                });
            }
        });
    });
}

fn spawn_result_column(
    stage: &mut ChildBuilder,
    match_res: &MatchResource,
    run: &SeasonRunState,
    beat: &TurnResultBeat,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    right_column(stage, ui_mats, ACCENT_EMERALD).with_children(|col| {
        turn_header(col, run, fonts, ui_mats, false);
        col.spawn((
            Text::new("COMPLETE"),
            txt(&fonts.display, 13.0),
            TextColor(ACCENT_EMERALD),
        ));
        col.spawn((
            Text::new(beat.event.name().to_uppercase()),
            txt(&fonts.display, 28.0),
            TextColor(AHTEN_INK),
        ));
        col.spawn((
            MaterialNode(ui_mats.add(sub_panel_material(AHTEN_CARD, ACCENT_GOLD, AHTEN_BORDER, 3.0))),
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(16.0)),
                ..default()
            },
        ))
        .with_child((
            Text::new(beat.reward_text.to_uppercase()),
            txt(&fonts.display, 17.0),
            TextLayout::new_with_linebreak(LineBreak::WordBoundary),
            TextColor(ACCENT_GOLD),
        ));

        // Speaker's updated profile: level, XP, and stat bars.
        if let Some(ps) = beat
            .speaker
            .and_then(|id| match_res.club.strikers.iter().find(|p| p.id == id))
        {
            let s_acc = striker_accent_color(ps.id);
            let xp_ratio =
                (ps.career_xp as f32 / ps.xp_for_next_level().max(1) as f32).clamp(0.04, 1.0);
            col.spawn((
                MaterialNode(ui_mats.add(sub_panel_material(AHTEN_SURFACE, s_acc, AHTEN_BORDER, 3.0))),
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(14.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    ..default()
                },
            ))
            .with_children(|card| {
                card.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(12.0),
                    ..default()
                })
                .with_children(|top| {
                    top.spawn((
                        ImageNode::new(pixel_assets.striker_bust_hd(ps.id)),
                        Node {
                            width: Val::Px(64.0),
                            height: Val::Px(64.0),
                            ..default()
                        },
                    ));
                    top.spawn(Node {
                        flex_grow: 1.0,
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|m| {
                        m.spawn((
                            Text::new(format!(
                                "{} · LV {}",
                                os_core::striker_template(ps.id).name.to_uppercase(),
                                ps.level
                            )),
                            txt(&fonts.display, 15.0),
                            TextColor(AHTEN_INK),
                        ));
                        m.spawn((
                            MaterialNode(ui_mats.add(stat_gauge_material(s_acc, 1.0, xp_ratio))),
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(6.0),
                                ..default()
                            },
                        ));
                    });
                });
                for (lbl, val, c) in [
                    ("PWR", ps.stats.power, COL_PWR),
                    ("SPD", ps.stats.speed, COL_SPD),
                    ("RES", ps.stats.resilience, COL_RES),
                    ("END", ps.stats.endurance, COL_END),
                    ("WIT", ps.stats.wit, COL_WIT),
                ] {
                    card.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|r| {
                        r.spawn((
                            Text::new(lbl),
                            txt(&fonts.display, 12.0),
                            TextColor(AHTEN_INK_SOFT),
                            Node {
                                width: Val::Px(36.0),
                                ..default()
                            },
                        ));
                        r.spawn((
                            MaterialNode(ui_mats.add(stat_gauge_material(
                                c,
                                1.0,
                                (val / 110.0).clamp(0.05, 1.0),
                            ))),
                            Node {
                                flex_grow: 1.0,
                                height: Val::Px(8.0),
                                ..default()
                            },
                        ));
                        r.spawn((
                            Text::new(format!("{:.0} {}", val, os_core::stat_grade(val))),
                            txt(&fonts.display, 12.0),
                            TextColor(AHTEN_INK),
                            Node {
                                width: Val::Px(48.0),
                                ..default()
                            },
                        ));
                    });
                }
            });
        }

        col.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        let label = if run.turns_remaining > 0 {
            "NEXT TURN"
        } else {
            "CONTINUE"
        };
        big_button(col, fonts, ui_mats, label, CTA_BG, CTA_TEXT, true, RlDismissTurnResultBtn);
    });
}

fn spawn_done_column(
    stage: &mut ChildBuilder,
    run: &SeasonRunState,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    let rival = &run.upcoming_rival;
    right_column(stage, ui_mats, ACCENT_RIVAL).with_children(|col| {
        let stage_lbl = match run.playoff_round {
            Some(0) => "QUARTERFINAL".to_string(),
            Some(1) => "SEMIFINAL".to_string(),
            Some(_) => "FINAL".to_string(),
            None => format!("WEEK {}", run.week),
        };
        col.spawn((
            Text::new(stage_lbl),
            txt(&fonts.display, 14.0),
            TextColor(ACCENT_GOLD),
        ));
        col.spawn((
            Text::new("MATCH DAY"),
            txt(&fonts.display, 34.0),
            TextColor(AHTEN_INK),
        ));
        col.spawn((
            Text::new(format!("VS {}", rival.club_name.to_uppercase())),
            txt(&fonts.display, 20.0),
            TextColor(ACCENT_RIVAL),
        ));
        col.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|row| {
            for sid in rival.lineup {
                row.spawn((
                    MaterialNode(ui_mats.add(sub_panel_material(
                        AHTEN_SURFACE,
                        ACCENT_RIVAL,
                        AHTEN_BORDER,
                        3.0,
                    ))),
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        height: Val::Px(150.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::FlexEnd,
                        padding: UiRect::bottom(Val::Px(6.0)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                ))
                .with_children(|t| {
                    t.spawn((
                        ImageNode::new(pixel_assets.striker_bust_hd(sid)),
                        Node {
                            width: Val::Px(116.0),
                            height: Val::Px(116.0),
                            ..default()
                        },
                    ));
                    t.spawn((
                        Text::new(os_core::striker_template(sid).name.to_uppercase()),
                        txt(&fonts.display, 13.0),
                        TextColor(AHTEN_INK),
                    ));
                });
            }
        });
        col.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        big_button(col, fonts, ui_mats, "MATCH DAY ->", CTA_BG, CTA_TEXT, true, RlGoPreMatchBtn);
    });
}

fn spawn_draft_overlay(
    stage: &mut ChildBuilder,
    match_res: &MatchResource,
    draft: &TurnBonusDraft,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    let club = &match_res.club;
    stage
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            top: Val::Px(0.0),
            bottom: Val::Px(0.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(24.0),
            ..default()
        })
        .with_children(|ov| {
            let title = match draft {
                TurnBonusDraft::StrikerCard { slot, upgraded, .. } => {
                    let name = os_core::striker_template(club.striker(*slot).id)
                        .name
                        .to_uppercase();
                    if *upgraded {
                        format!("{} · PICK AN UPGRADED CARD", name)
                    } else {
                        format!("{} · PICK A CARD", name)
                    }
                }
                TurnBonusDraft::CoachCard { .. } => "COACH · PICK A TACTIC".to_string(),
            };
            ov.spawn((
                Text::new(title),
                txt(&fonts.display, 26.0),
                TextColor(AHTEN_INK),
            ));

            ov.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(28.0),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| match draft {
                TurnBonusDraft::StrikerCard {
                    slot,
                    choices,
                    upgraded,
                } => {
                    let arena_st = match_res.match_state.arena.striker(TeamSide::Player, *slot);
                    for (idx, &cid) in choices.iter().enumerate() {
                        let spec = striker_move_ccg_spec(
                            pixel_assets,
                            cid,
                            CardOwner::Striker(*slot),
                            Some(arena_st),
                            300.0,
                            410.0,
                            true,
                            *upgraded,
                            1,
                            Some(("ADD TO DECK".to_string(), ACCENT_GOLD)),
                            false,
                        );
                        spawn_ccg_card(row, fonts, pixel_assets, ui_mats, spec, RlPickTurnBonusCardBtn(idx));
                    }
                }
                TurnBonusDraft::CoachCard { choices } => {
                    for (idx, &cid) in choices.iter().enumerate() {
                        let spec = coach_card_ccg_spec(
                            pixel_assets,
                            cid,
                            300.0,
                            410.0,
                            true,
                            1,
                            Some(("ADD TO PLAYBOOK".to_string(), ACCENT_GOLD)),
                            false,
                        );
                        spawn_ccg_card(row, fonts, pixel_assets, ui_mats, spec, RlPickTurnBonusCardBtn(idx));
                    }
                }
            });

            ov.spawn((
                Button,
                MaterialNode(ui_mats.add(strike_btn_material(AHTEN_CARD, AHTEN_BORDER, AHTEN_BORDER))),
                Node {
                    padding: UiRect::axes(Val::Px(28.0), Val::Px(10.0)),
                    ..default()
                },
                UiHoverMat {
                    base_fill: AHTEN_CARD,
                    hover_fill: AHTEN_CARD_HOVER,
                    base_border: AHTEN_BORDER,
                    hover_border: PAPER_BG,
                },
                RlSkipTurnBonusCardBtn,
            ))
            .with_child((
                Text::new("SKIP"),
                txt(&fonts.display, 14.0),
                TextColor(AHTEN_INK_SOFT),
            ));
        });
}
