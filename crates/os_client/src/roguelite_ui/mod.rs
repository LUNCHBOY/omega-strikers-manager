pub mod art;
pub mod bracket_and_matchflow;
pub mod ccg_card;
pub mod clubhouse;
pub mod decks_and_shop;
pub mod desk;
pub mod interactions;
pub(crate) mod plays;
pub mod title_and_draft;

use bevy::prelude::*;
use os_core::{CardId, FocusOrder, RoleSlot, RunOutcome, StrikerId};

use crate::pixel_art::PixelArtAssets;
use crate::state::{AppScreen, MatchResource};
use crate::theme::{
    txt, UiFonts, ACCENT_CLUB, ACCENT_EMERALD, ACCENT_GOLD, AHTEN_CARD, AHTEN_CARD_HOVER,
    AHTEN_INK, AHTEN_INK_SOFT, PAPER_BG,
};
use crate::ui_style::PersonaUiMaterial;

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
    s: &MatchResource,
    f: &UiFonts,
    _: &PixelArtAssets,
    _: &mut Assets<PersonaUiMaterial>,
) {
    use title_and_draft::*;
    parent
        .spawn((
            Node {
                height: Val::Px(72.),
                width: Val::Percent(100.),
                flex_shrink: 0.,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(NAVY),
        ))
        .with_children(|bar| {
            bar.spawn(Node {
                width: Val::Px(1600.),
                height: Val::Px(72.),
                ..default()
            })
            .with_children(|row| {
                if let Some(r) = &s.season_run {
                    let week = r
                        .playoff_round
                        .map(|i| format!("PLAYOFF {}", i + 1))
                        .unwrap_or_else(|| format!("WEEK {}", r.week));
                    label(
                        row,
                        &f.display,
                        week,
                        24.,
                        PAPER_BG,
                        area(37., 14., 167., 47.),
                    );
                    label(
                        row,
                        &f.bold,
                        format!(
                            "{}W   {}L     /     {} TURN{}",
                            r.wins, r.losses, r.turns_remaining, if r.turns_remaining == 1 { "" } else { "S" }
                        ),
                        19.,
                        ACCENT_CLUB,
                        area(195., 21., 236., 38.),
                    );
                    let chains = r
                        .chain_progress
                        .iter()
                        .filter(|&&v| v == 1 || v == 2)
                        .count();
                    let info = format!(
                        "{} CR     {} RELIC{}",
                        s.club.club_funds,
                        s.club.relics.len(),
                        if s.club.relics.len() == 1 { "" } else { "S" }
                    );
                    label(
                        row,
                        &f.bold,
                        if chains > 0 {
                            format!(
                                "{info}    {chains} CHAIN{}",
                                if chains == 1 { "" } else { "S" }
                            )
                        } else {
                            info
                        },
                        17.,
                        ACCENT_GOLD,
                        area(421., 23., 231., 34.),
                    );
                    if r.outcome == RunOutcome::InProgress {
                        action(
                            row,
                            f,
                            RlGoPreMatchBtn,
                            if r.pending_turn_draft.is_some() {
                                "FINISH DRAFT"
                            } else {
                                "MATCH DAY"
                            },
                            19.,
                            area(1268., 10., 178., 52.),
                            PINK,
                        );
                    }
                }
                for (idx, (screen, name)) in [
                    (AppScreen::Clubhouse, "CLUBHOUSE"),
                    (AppScreen::SquadDecks, "DECKS"),
                    (AppScreen::ClubShop, "SHOP"),
                    (AppScreen::SeasonBracket, "SEASON"),
                ]
                .into_iter()
                .enumerate()
                {
                    action(
                        row,
                        f,
                        RlNavBtn(screen),
                        name,
                        17.,
                        area(660. + idx as f32 * 147., 13., 141., 46.),
                        if screen == s.app_screen {
                            PAPER_BG
                        } else {
                            AHTEN_CARD
                        },
                    );
                }
                action(
                    row,
                    f,
                    RlReturnTitleBtn,
                    "TITLE",
                    17.,
                    area(1458., 13., 108., 46.),
                    NAVY,
                );
            });
        });
}

pub fn sync_roguelite_screen(
    mut commands: Commands,
    mut match_res: ResMut<MatchResource>,
    fonts: Res<UiFonts>,
    pixel_assets: Res<PixelArtAssets>,
    asset_server: Res<AssetServer>,
    career: Res<crate::career::Career>,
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
    commands
        .entity(root_ent)
        .with_children(|root| match screen {
            AppScreen::CareerDesk => {
                desk::render(root, &career, &fonts, &pixel_assets, &mut ui_mats)
            }
            AppScreen::TitleMenu => {
                title_and_draft::render_title_menu(
                    root,
                    &career,
                    &fonts,
                    &pixel_assets,
                    &mut ui_mats,
                );
            }
            AppScreen::SquadDraft => {
                title_and_draft::render_squad_draft(
                    root,
                    &match_res,
                    &fonts,
                    &pixel_assets,
                    &mut ui_mats,
                );
            }
            AppScreen::Clubhouse => {
                clubhouse::render_clubhouse(
                    root,
                    &match_res,
                    &fonts,
                    &pixel_assets,
                    &art,
                    &mut ui_mats,
                );
            }
            AppScreen::SquadDecks => {
                decks_and_shop::render_squad_decks(
                    root,
                    &match_res,
                    &fonts,
                    &pixel_assets,
                    &mut ui_mats,
                );
            }
            AppScreen::ClubShop => {
                decks_and_shop::render_club_shop(
                    root,
                    &match_res,
                    &fonts,
                    &pixel_assets,
                    &mut ui_mats,
                );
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
