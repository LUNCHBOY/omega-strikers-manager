pub mod art;
pub mod bracket_and_matchflow;
pub mod ccg_card;
pub mod clubhouse;
pub mod decks_and_shop;
pub mod interactions;
pub mod title_and_draft;

use bevy::prelude::*;
use os_core::{CardId, FocusOrder, RoleSlot, RunOutcome, StrikerId};

use crate::interactions::UiHoverMat;
use crate::pixel_art::PixelArtAssets;
use crate::state::{AppScreen, MatchResource};
use crate::theme::{
    txt, UiFonts, ACCENT_CLUB, ACCENT_EMERALD, ACCENT_GOLD, ACCENT_RIVAL, AHTEN_BORDER,
    AHTEN_CARD, AHTEN_CARD_HOVER, AHTEN_INK, AHTEN_INK_SOFT, AHTEN_SURFACE, CTA_BG, CTA_TEXT,
    PAPER_BG,
};
use crate::ui_style::{strike_btn_material, PersonaUiMaterial};

pub use interactions::{
    handle_clubhouse_and_shop_actions, handle_matchflow_and_draft_actions,
    handle_nav_and_title_actions,
};

pub(super) const DARK_TEXT: Color = Color::srgb(0.045, 0.065, 0.115);

#[derive(Component)]
pub struct RogueliteScreenRoot;

// --- Title & Top Navigation Markers ---
#[derive(Component)]
pub struct RlTitleNewRunBtn;

#[derive(Component)]
pub struct RlTitleContinueBtn;

#[derive(Component)]
pub struct RlTitleExhibitionBtn;

#[derive(Component)]
pub struct RlTitleMoveLabBtn;

#[derive(Component)]
pub struct RlTitleQuitBtn;

#[derive(Component, Clone, Copy)]
pub struct RlNavBtn(pub AppScreen);

#[derive(Component)]
pub struct RlGoPreMatchBtn;

#[derive(Component)]
pub struct RlReturnTitleBtn;

#[derive(Component)]
pub struct RlToggleCoachGenderBtn;

// --- Squad Draft Markers ---
#[derive(Component, Clone, Copy)]
pub struct RlCycleDraftStrikerBtn {
    pub slot: RoleSlot,
    pub delta: i32,
}

#[derive(Component, Clone, Copy)]
pub struct RlSwapDraftRoleBtn {
    pub from: RoleSlot,
    pub to: RoleSlot,
}

#[derive(Component, Clone, Copy)]
pub struct RlCycleStarterCardBtn {
    pub slot: RoleSlot,
}

#[derive(Component, Clone, Copy)]
pub struct RlSelectDraftStrikerBtn {
    pub slot: RoleSlot,
    pub striker: StrikerId,
}

#[derive(Component, Clone, Copy)]
pub struct RlSelectStarterCardBtn {
    pub slot: RoleSlot,
    pub choice_idx: usize,
}

#[derive(Component)]
pub struct RlEnterClubhouseBtn;

// --- Clubhouse Markers ---
#[derive(Component, Clone, Copy)]
pub struct RlSelectScheduleCardBtn(pub usize);

#[derive(Component, Clone, Copy)]
pub struct RlSelectScheduleTargetBtn {
    pub slot_index: usize,
    pub role: RoleSlot,
}

#[derive(Component, Clone, Copy)]
pub struct RlClickStrikerPodBtn(pub RoleSlot);

#[derive(Component, Clone, Copy)]
pub struct RlPlayScheduleCardBtn(pub usize);

#[derive(Component)]
pub struct RlRerollTurnEventsBtn;

#[derive(Component, Clone, Copy)]
pub struct RlPickTurnBonusCardBtn(pub usize);

#[derive(Component)]
pub struct RlSkipTurnBonusCardBtn;

#[derive(Component)]
pub struct RlDismissTurnResultBtn;

// --- Squad & Decks Markers ---
#[derive(Component, Clone, Copy)]
pub struct RlDeckTabStrikerBtn(pub RoleSlot);

#[derive(Component)]
pub struct RlDeckTabCoachBtn;

// --- Club Shop Markers ---
#[derive(Component, Clone, Copy)]
pub struct RlBuyRelicBtn(pub usize);

#[derive(Component, Clone, Copy)]
pub struct RlBuyCoachCardBtn(pub usize);

#[derive(Component, Clone, Copy)]
pub struct RlShopSlotBtn(pub RoleSlot);

#[derive(Component, Clone, Copy)]
pub struct RlShopUpgradeCardBtn(pub CardId);

#[derive(Component, Clone, Copy)]
pub struct RlShopCutBasicBtn(pub CardId);

// --- Pre-Match VS Markers ---
#[derive(Component, Clone, Copy)]
pub struct RlVsFocusOrderBtn {
    pub slot: RoleSlot,
    pub order: FocusOrder,
}

#[derive(Component)]
pub struct RlKickoffMatchBtn;

// --- Post-Match Rewards & Run Summary Markers ---
#[derive(Component, Clone, Copy)]
pub struct RlDraftPickBtn(pub usize);

#[derive(Component)]
pub struct RlDraftRerollBtn;

#[derive(Component)]
pub struct RlDraftSkipBtn;

#[derive(Component)]
pub struct RlAdvancePostMatchBtn;

#[derive(Component)]
pub struct RlSummaryNewRunBtn;

#[derive(Component)]
pub struct RlSummaryTitleBtn;

pub(super) fn striker_accent_color(id: StrikerId) -> Color {
    let rgb = os_core::striker_template(id).color_rgb;
    Color::srgb(
        rgb[0] as f32 / 255.0,
        rgb[1] as f32 / 255.0,
        rgb[2] as f32 / 255.0,
    )
}

pub(super) fn grade_color(grade: &str) -> Color {
    match grade {
        "SS" | "S" => ACCENT_GOLD,
        "A" => ACCENT_EMERALD,
        "B" => ACCENT_CLUB,
        "C" => AHTEN_INK,
        _ => AHTEN_INK_SOFT,
    }
}

pub fn setup_roguelite_ui(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            overflow: Overflow::clip(),
            ..default()
        },
        ZIndex(45),
        RogueliteScreenRoot,
    ));
}

pub(super) fn spawn_backdrop_layer(
    parent: &mut ChildBuilder,
    backdrop: Handle<Image>,
    scrim_alpha: f32,
) {
    parent.spawn((
        ImageNode::new(backdrop),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        PickingBehavior::IGNORE,
    ));
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.025, 0.035, 0.070, scrim_alpha)),
        PickingBehavior::IGNORE,
    ));
}

pub(super) fn spawn_season_top_nav(
    parent: &mut ChildBuilder,
    match_res: &MatchResource,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    let club = &match_res.club;
    let active = match_res.app_screen;

    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(56.0),
                flex_shrink: 0.0,
                padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
                border: UiRect::bottom(Val::Px(2.0)),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: Val::Px(10.0),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.035, 0.052, 0.105, 0.96)),
            BorderColor(AHTEN_BORDER),
        ))
        .with_children(|nav| {
            // Left: Club Identity + Week Badge + AP Pips + Gold + Relics
            nav.spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|left| {
                left.spawn((
                    Text::new(club.club_name.to_uppercase()),
                    txt(&fonts.display, 18.0),
                    TextColor(AHTEN_INK),
                ));

                if let Some(ref run) = match_res.season_run {
                    let (badge_txt, badge_col) = match run.outcome {
                        RunOutcome::Champion => ("CHAMPIONS".to_string(), ACCENT_GOLD),
                        RunOutcome::MissedPlayoffs | RunOutcome::EliminatedPlayoffs { .. } => {
                            (format!("{}-{}", run.wins, run.losses), ACCENT_RIVAL)
                        }
                        RunOutcome::InProgress => {
                            if let Some(pr) = run.playoff_round {
                                let rnd = match pr {
                                    0 => "QF",
                                    1 => "SF",
                                    _ => "FINAL",
                                };
                                (format!("{} · {}-{}", rnd, run.wins, run.losses), ACCENT_GOLD)
                            } else {
                                (
                                    format!("WK {}/8 · {}-{}", run.week, run.wins, run.losses),
                                    ACCENT_CLUB,
                                )
                            }
                        }
                    };
                    left.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(7.0), Val::Px(3.0)),
                            ..default()
                        },
                        BackgroundColor(AHTEN_SURFACE),
                    ))
                    .with_child((
                        Text::new(badge_txt),
                        txt(&fonts.display, 11.0),
                        TextColor(badge_col),
                    ));

                    // Pick-3 Turns pill (5 Regular Season / 3 Post-Season)
                    left.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(7.0), Val::Px(3.0)),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(4.0),
                            ..default()
                        },
                        BackgroundColor(AHTEN_SURFACE),
                    ))
                    .with_children(|tp| {
                        let has_draft = run.pending_turn_draft.is_some();
                        let turn_lbl = if has_draft {
                            "DRAFT".to_string()
                        } else {
                            format!("TURNS {}/{}", run.turns_remaining, run.turns_total)
                        };
                        let pip_col = if run.playoff_round.is_some() {
                            ACCENT_GOLD
                        } else {
                            ACCENT_EMERALD
                        };
                        tp.spawn((
                            Text::new(turn_lbl),
                            txt(&fonts.display, 11.0),
                            TextColor(if run.turns_remaining > 0 || has_draft {
                                pip_col
                            } else {
                                AHTEN_INK_SOFT
                            }),
                        ));
                        for idx in 0..run.turns_total.min(5) {
                            let filled = idx < run.turns_remaining;
                            tp.spawn((
                                Node {
                                    width: Val::Px(7.0),
                                    height: Val::Px(10.0),
                                    ..default()
                                },
                                BackgroundColor(if filled {
                                    pip_col
                                } else {
                                    Color::srgba(0.16, 0.22, 0.34, 0.65)
                                }),
                            ));
                        }
                    });

                    let active_chains = run.chain_progress.iter().filter(|&&c| c == 1 || c == 2).count();
                    if active_chains > 0 {
                        left.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(7.0), Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(AHTEN_SURFACE),
                        ))
                        .with_child((
                            Text::new(format!("CHAINS: {}", active_chains)),
                            txt(&fonts.display, 10.5),
                            TextColor(crate::theme::ACCENT_VIOLET),
                        ));
                    }
                }

                // Credits pill
                left.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(7.0), Val::Px(3.0)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(4.0),
                        ..default()
                    },
                    BackgroundColor(AHTEN_SURFACE),
                ))
                .with_children(|g| {
                    g.spawn((
                        ImageNode::new(pixel_assets.goal_crest_icon.clone()),
                        Node {
                            width: Val::Px(13.0),
                            height: Val::Px(13.0),
                            ..default()
                        },
                    ));
                    g.spawn((
                        Text::new(format!("{} CR", club.club_funds)),
                        txt(&fonts.display, 11.5),
                        TextColor(ACCENT_GOLD),
                    ));
                });

                // Relics pill
                left.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(7.0), Val::Px(3.0)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(4.0),
                        ..default()
                    },
                    BackgroundColor(AHTEN_SURFACE),
                ))
                .with_children(|r| {
                    r.spawn((
                        ImageNode::new(pixel_assets.mvp_crown_icon.clone()),
                        Node {
                            width: Val::Px(13.0),
                            height: Val::Px(13.0),
                            ..default()
                        },
                    ));
                    let relic_lbl = if club.relics.len() == 1 {
                        "1 RELIC".to_string()
                    } else {
                        format!("{} RELICS", club.relics.len())
                    };
                    r.spawn((
                        Text::new(relic_lbl),
                        txt(&fonts.bold, 10.0),
                        TextColor(if club.relics.is_empty() {
                            AHTEN_INK_SOFT
                        } else {
                            ACCENT_GOLD
                        }),
                    ));
                });
            });

            // Center: 4 Skewed Navigation Blades
            nav.spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|tabs| {
                for (screen, label) in [
                    (AppScreen::Clubhouse, "CLUBHOUSE"),
                    (AppScreen::SquadDecks, "DECKS"),
                    (AppScreen::ClubShop, "SHOP"),
                    (AppScreen::SeasonBracket, "SEASON"),
                ] {
                    let is_active = active == screen;
                    let fill = if is_active { ACCENT_CLUB } else { AHTEN_CARD };
                    let border = if is_active { PAPER_BG } else { AHTEN_BORDER };
                    let accent = if is_active { ACCENT_GOLD } else { ACCENT_CLUB };
                    tabs.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(fill, accent, border))),
                        Node {
                            padding: UiRect::new(
                                Val::Px(11.0),
                                Val::Px(13.0),
                                Val::Px(6.0),
                                Val::Px(7.0),
                            ),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: fill,
                            hover_fill: if is_active {
                                ACCENT_CLUB
                            } else {
                                AHTEN_CARD_HOVER
                            },
                            base_border: border,
                            hover_border: ACCENT_CLUB,
                        },
                        RlNavBtn(screen),
                    ))
                    .with_child((
                        Text::new(label),
                        txt(&fonts.display, 11.5),
                        TextColor(if is_active { DARK_TEXT } else { AHTEN_INK }),
                    ));
                }
            });

            // Right: MATCH DAY -> CTA + TITLE button
            nav.spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|right| {
                let can_play = match_res
                    .season_run
                    .as_ref()
                    .is_some_and(|r| r.outcome == RunOutcome::InProgress);
                if can_play {
                    right
                        .spawn((
                            Button,
                            MaterialNode(ui_mats.add(strike_btn_material(
                                CTA_BG,
                                ACCENT_GOLD,
                                PAPER_BG,
                            ))),
                            Node {
                                padding: UiRect::new(
                                    Val::Px(13.0),
                                    Val::Px(15.0),
                                    Val::Px(6.0),
                                    Val::Px(7.0),
                                ),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            UiHoverMat {
                                base_fill: CTA_BG,
                                hover_fill: ACCENT_GOLD,
                                base_border: PAPER_BG,
                                hover_border: PAPER_BG,
                            },
                            RlGoPreMatchBtn,
                        ))
                        .with_child((
                            Text::new("MATCH ->"),
                            txt(&fonts.display, 12.0),
                            TextColor(CTA_TEXT),
                        ));
                }

                right
                    .spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            AHTEN_SURFACE,
                            AHTEN_BORDER,
                            AHTEN_BORDER,
                        ))),
                        Node {
                            padding: UiRect::new(
                                Val::Px(10.0),
                                Val::Px(12.0),
                                Val::Px(6.0),
                                Val::Px(7.0),
                            ),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: AHTEN_SURFACE,
                            hover_fill: AHTEN_CARD_HOVER,
                            base_border: AHTEN_BORDER,
                            hover_border: ACCENT_CLUB,
                        },
                        RlReturnTitleBtn,
                    ))
                    .with_child((
                        Text::new("TITLE"),
                        txt(&fonts.display, 11.0),
                        TextColor(AHTEN_INK_SOFT),
                    ));
            });
        });
}

pub fn sync_roguelite_screen(
    mut commands: Commands,
    mut match_res: ResMut<MatchResource>,
    fonts: Res<UiFonts>,
    pixel_assets: Res<PixelArtAssets>,
    asset_server: Res<AssetServer>,
    data_dir: Res<crate::editor::DataDirResource>,
    mut ui_mats: ResMut<Assets<PersonaUiMaterial>>,
    mut root_q: Query<(Entity, Option<&Children>, &mut Node), With<RogueliteScreenRoot>>,
) {
    let Ok((root_ent, children_opt, mut root_node)) = root_q.get_single_mut() else {
        return;
    };

    if match_res.app_screen == AppScreen::LiveMatch {
        root_node.display = Display::None;
        if match_res.screen_dirty {
            match_res.screen_dirty = false;
            if let Some(children) = children_opt {
                for &c in children.iter() {
                    commands.entity(c).despawn_recursive();
                }
            }
        }
        return;
    }

    root_node.display = Display::Flex;
    if !match_res.screen_dirty {
        return;
    }
    match_res.screen_dirty = false;

    if let Some(children) = children_opt {
        for &c in children.iter() {
            commands.entity(c).despawn_recursive();
        }
    }

    let screen = match_res.app_screen;
    let art = art::ArtCtx::new(&asset_server, &data_dir.0);
    commands.entity(root_ent).with_children(|root| match screen {
        AppScreen::TitleMenu => {
            title_and_draft::render_title_menu(root, &match_res, &fonts, &pixel_assets, &mut ui_mats);
        }
        AppScreen::SquadDraft => {
            title_and_draft::render_squad_draft(root, &match_res, &fonts, &pixel_assets, &mut ui_mats);
        }
        AppScreen::Clubhouse => {
            clubhouse::render_clubhouse(root, &match_res, &fonts, &pixel_assets, &art, &mut ui_mats);
        }
        AppScreen::SquadDecks => {
            decks_and_shop::render_squad_decks(root, &match_res, &fonts, &pixel_assets, &mut ui_mats);
        }
        AppScreen::ClubShop => {
            decks_and_shop::render_club_shop(root, &match_res, &fonts, &pixel_assets, &mut ui_mats);
        }
        AppScreen::SeasonBracket => {
            bracket_and_matchflow::render_season_bracket(
                root,
                &match_res,
                &fonts,
                &pixel_assets,
                &mut ui_mats,
            );
        }
        AppScreen::PreMatchVs => {
            bracket_and_matchflow::render_pre_match_vs(
                root,
                &match_res,
                &fonts,
                &pixel_assets,
                &mut ui_mats,
            );
        }
        AppScreen::PostMatchRewards => {
            bracket_and_matchflow::render_post_match_rewards(
                root,
                &match_res,
                &fonts,
                &pixel_assets,
                &mut ui_mats,
            );
        }
        AppScreen::RunSummary => {
            bracket_and_matchflow::render_run_summary(
                root,
                &match_res,
                &fonts,
                &pixel_assets,
                &mut ui_mats,
            );
        }
        AppScreen::LiveMatch => {}
    });
}
