use bevy::prelude::*;
use os_core::{
    awakening_def, card_def, stat_grade, striker_archetype_names, striker_unlock_tiers,
    CardCategory, CardDef, CardId, CardOwner, FocusOrder, MatchPhase, MoveTarget, RoleSlot,
    StatusKind, StrikerEntity, TeamSide, TrainingActivity,
};

use crate::interactions::{UiHoverColors, UiHoverMat, UiHoverTint};
use crate::pixel_art::PixelArtAssets;
use crate::state::{ClubHubTab, DraftPrompt, MatchResource, SimSpeed};
use crate::theme::{
    txt, UiFonts, ACCENT_CLUB, ACCENT_EMERALD, ACCENT_GOLD, ACCENT_RIVAL, ACCENT_VIOLET,
    AHTEN_BORDER, AHTEN_CARD, AHTEN_CARD_HOVER, AHTEN_INK, AHTEN_INK_SOFT, AHTEN_SHELL,
    AHTEN_SURFACE, AHTEN_TRACK, COL_END, COL_PWR, COL_RES, COL_SPD, COL_WIT, CTA_BG, CTA_TEXT,
    PAPER_BG, TEXT_PRIMARY,
};
use crate::ui_style::{
    col_vec4, modal_shell_material, stat_gauge_material, strike_btn_material,
    sub_panel_material, PersonaUiMaterial,
};

const SHADOW_INK: Color = Color::srgba(0.0, 0.0, 0.0, 0.85);
const DARK_TEXT: Color = Color::srgb(0.045, 0.065, 0.115);

// --- Interactive Button & Dynamic HUD Markers ---

#[derive(Component)]
pub struct HandCardBtn {
    pub card_uid: u64,
    pub playable: bool,
    pub queued: bool,
    pub base_fill: Color,
    pub base_border: Color,
    pub base_shadow: Color,
}

#[derive(Component)]
pub struct SpeedBtn(pub SimSpeed);

#[derive(Component)]
pub struct SpeedBtnText(pub SimSpeed);

#[derive(Component)]
pub struct SwapMatchupBtn;

#[derive(Component)]
pub struct RematchBtn;

#[derive(Component)]
pub struct UndoBtn;

#[derive(Component)]
pub struct CommitBtn;

#[derive(Component)]
pub struct CommitBtnLead;

#[derive(Component)]
pub struct OpenSetupBtn;

#[derive(Component)]
pub struct ClubAlertDot;

#[derive(Component)]
pub struct ToggleScoreboardBtn;

#[derive(Component)]
pub struct CloseScoreboardBtn;

#[derive(Component)]
pub struct OpenEditorBtn;

#[derive(Component)]
pub struct HudTopBarRoot;

#[derive(Component)]
pub struct HudBottomDockRoot;

#[derive(Component)]
pub struct FocusOrdersContainer;

#[derive(Component)]
pub struct FocusOrderBtn {
    pub slot: RoleSlot,
    pub order: FocusOrder,
}

#[derive(Component)]
pub struct CloseSetupBtn;

#[derive(Component)]
pub struct SetupModalRoot;

#[derive(Component)]
pub struct ScoreboardModalRoot;

#[derive(Component)]
pub struct ClubHubTabBtn(pub ClubHubTab);

#[derive(Component)]
pub struct TrainStrikerBtn {
    pub slot: RoleSlot,
    pub activity: TrainingActivity,
}

#[derive(Component)]
pub struct TrainBondingBtn;

#[derive(Component)]
pub struct DeckSelectSlotBtn(pub RoleSlot);

#[derive(Component)]
pub struct DeckRemoveCardBtn {
    pub slot: RoleSlot,
    pub card_idx: usize,
}

#[derive(Component)]
pub struct DeckAddCardBtn {
    pub slot: RoleSlot,
    pub card_id: CardId,
}

#[derive(Component)]
pub struct NextMatchBtn;

#[derive(Component)]
pub struct SelectArchetypeBtn {
    pub team: TeamSide,
    pub role: RoleSlot,
    pub arch_idx: usize,
}

#[derive(Component)]
pub struct OpenDraftBtn;

#[derive(Component)]
pub struct ToggleAwakeningsBtn;

#[derive(Component)]
pub struct DraftModalRoot;

#[derive(Component)]
pub struct DraftChoiceBtn(pub usize);

#[derive(Component)]
pub struct SkipDraftBtn;

#[derive(Component)]
pub struct CloseDraftBtn;

#[derive(Component)]
pub struct RosterTargetBtn {
    pub team: TeamSide,
    pub role: RoleSlot,
}

#[derive(Component)]
pub struct TargetSelectorBar;

#[derive(Component)]
pub struct TargetChoiceBtn(pub MoveTarget);

#[derive(Component)]
pub struct CancelTargetBtn;

#[derive(Component)]
pub struct HandDockContainer;

// --- Reactive Topbar & Overlay Elements ---

#[derive(Component)]
pub struct ScoreCapsule;

#[derive(Component)]
pub struct ScoreText;

#[derive(Component)]
pub struct PlayerScoreText;

#[derive(Component)]
pub struct OpponentScoreText;

#[derive(Component)]
pub struct PointTacticBannerRoot;

#[derive(Component)]
pub struct PointTacticBannerText;

#[derive(Component)]
pub struct BarrierPip {
    pub team: TeamSide,
    pub index: usize,
}

#[derive(Component)]
pub struct CommitBtnText;

#[derive(Component)]
pub struct CutInOverlayRoot;

#[derive(Component)]
pub struct CutInPortraitImg;

#[derive(Component)]
pub struct CutInCategoryImg;

#[derive(Component)]
pub struct CutInMoveText;

#[derive(Component)]
pub struct KoSplashRoot;

#[derive(Component)]
pub struct KoSplashCard;

#[derive(Component)]
pub struct KoSplashAttackerImg;

#[derive(Component)]
pub struct KoSplashAssistFrame;

#[derive(Component)]
pub struct KoSplashAssistImg;

#[derive(Component)]
pub struct KoSplashVictimImg;

#[derive(Component)]
pub struct GoalSplashRoot;

#[derive(Component)]
pub struct GoalSplashCard;

#[derive(Component)]
pub struct GoalSplashPortraitImg;

#[derive(Component)]
pub struct GoalSplashAssistFrame;

#[derive(Component)]
pub struct GoalSplashAssistImg;

#[derive(Component)]
pub struct GoalSplashHeadlineText;

#[derive(Component)]
pub struct GoalSplashScorerText;

#[derive(Component)]
pub struct GoalSplashScoreText;

#[derive(Component)]
pub struct SlotPortraitImg {
    pub team: TeamSide,
    pub role: RoleSlot,
}

#[derive(Component)]
pub struct SlotKoOverlay {
    pub team: TeamSide,
    pub role: RoleSlot,
}

#[derive(Component)]
pub struct SlotKoTimerText {
    pub team: TeamSide,
    pub role: RoleSlot,
}

#[derive(Component)]
pub struct SlotNameText {
    pub team: TeamSide,
    pub role: RoleSlot,
}

#[derive(Component)]
pub struct SlotCastIcon {
    pub team: TeamSide,
    pub role: RoleSlot,
}

#[derive(Component)]
pub struct SlotStaminaFill {
    pub team: TeamSide,
    pub role: RoleSlot,
}

#[derive(Component)]
pub struct SlotStaggerFill {
    pub team: TeamSide,
    pub role: RoleSlot,
}

fn striker_accent_color(id: os_core::StrikerId) -> Color {
    let rgb = os_core::striker_template(id).color_rgb;
    Color::srgb(
        rgb[0] as f32 / 255.0,
        rgb[1] as f32 / 255.0,
        rgb[2] as f32 / 255.0,
    )
}

fn category_accent(cat: CardCategory) -> Color {
    match cat {
        CardCategory::StrikePlay => COL_PWR,
        CardCategory::RushPlay => COL_SPD,
        CardCategory::RangedPlay => ACCENT_VIOLET,
        CardCategory::DefensePlay => COL_END,
        CardCategory::TempoPlay | CardCategory::CoachTactic => ACCENT_GOLD,
    }
}

fn grade_color(grade: &str) -> Color {
    match grade {
        "SS" | "S" => ACCENT_GOLD,
        "A" => ACCENT_EMERALD,
        "B" => ACCENT_CLUB,
        "C" => AHTEN_INK,
        _ => AHTEN_INK_SOFT,
    }
}

fn drill_hover_preview_text(
    ps: &os_core::PersistentStriker,
    act: TrainingActivity,
) -> (String, Color) {
    let mut after = ps.stats;
    match act {
        TrainingActivity::PowerTraining => {
            after.power = (after.power + 8.0).min(115.0);
            after.resilience = (after.resilience + 2.0).min(115.0);
        }
        TrainingActivity::SpeedWork => {
            after.speed = (after.speed + 8.0).min(115.0);
            after.endurance = (after.endurance + 2.0).min(115.0);
        }
        TrainingActivity::ResilienceConditioning => {
            after.resilience = (after.resilience + 8.0).min(115.0);
            after.power = (after.power + 2.0).min(115.0);
        }
        TrainingActivity::EnduranceDrills => {
            after.endurance = (after.endurance + 8.0).min(115.0);
            after.speed = (after.speed + 2.0).min(115.0);
        }
        TrainingActivity::WitFilmStudy => {
            after.wit = (after.wit + 8.0).min(115.0);
            after.speed = (after.speed + 2.0).min(115.0);
        }
        TrainingActivity::TeamBonding => {
            after.resilience = (after.resilience + 3.0).min(115.0);
            after.power = (after.power + 3.0).min(115.0);
            after.endurance = (after.endurance + 3.0).min(115.0);
            after.speed = (after.speed + 3.0).min(115.0);
            after.wit = (after.wit + 3.0).min(115.0);
        }
    }
    let b = ps.stats.derive(&[], &[], &ps.awakenings);
    let a = after.derive(&[], &[], &ps.awakenings);
    match act {
        TrainingActivity::PowerTraining => (
            format!(
                "POWER DRILL · +{:.0} SHOT SPEED · +{:.2}X HIT · +45 XP",
                a.core_hit_speed - b.core_hit_speed,
                a.power_mult - b.power_mult
            ),
            COL_PWR,
        ),
        TrainingActivity::SpeedWork => (
            format!(
                "SPEED DRILL · +{:.0} MOVE SPD · +{:.2}X DASH · +45 XP",
                a.move_speed - b.move_speed,
                a.mobility_range_mult - b.mobility_range_mult
            ),
            COL_SPD,
        ),
        TrainingActivity::ResilienceConditioning => (
            format!(
                "AEGIS DRILL · +{:.0} MAX STAGGER · +{:.0}% POISE · +45 XP",
                a.max_stagger - b.max_stagger,
                (a.knockback_resist - b.knockback_resist) * 100.0
            ),
            COL_RES,
        ),
        TrainingActivity::EnduranceDrills => (
            format!(
                "STAMINA DRILL · +{:.0} POOL · +{:.1}/S REGEN · +45 XP",
                a.max_stamina - b.max_stamina,
                (a.stamina_regen_per_step - b.stamina_regen_per_step) / 1.32
            ),
            COL_END,
        ),
        TrainingActivity::WitFilmStudy => (
            format!(
                "FILM STUDY · +{:.2}S READ LEAD · -{:.2}S STRIKE CD · +45 XP",
                a.lead_prediction_secs - b.lead_prediction_secs,
                (b.strike_cooldown - a.strike_cooldown).max(0.0)
            ),
            COL_WIT,
        ),
        TrainingActivity::TeamBonding => (
            format!(
                "SQUAD BONDING · +3 ALL STATS · +{:.0} STAGGER · +35 XP",
                a.max_stagger - b.max_stagger
            ),
            ACCENT_EMERALD,
        ),
    }
}

pub fn setup_hud(
    mut commands: Commands,
    fonts: Res<UiFonts>,
    pixel_assets: Res<PixelArtAssets>,
    match_res: Res<MatchResource>,
    mut ui_mats: ResMut<Assets<PersonaUiMaterial>>,
) {
    let ms = &match_res.match_state;

    // Root transparent layout spanning full window
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            PickingBehavior::IGNORE,
        ))
        .with_children(|root| {
            // === 1. FLOATING OMEGA STRIKERS BROADCAST TOP HUD (NO NAVBAR STRIP) ===
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(74.0),
                    padding: UiRect::new(Val::Px(14.0), Val::Px(14.0), Val::Px(6.0), Val::Px(0.0)),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::FlexStart,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
                BackgroundColor(Color::NONE),
                PickingBehavior::IGNORE,
                HudTopBarRoot,
            ))
            .with_children(|top| {
                // Left Corner Pod: Floating Skewed Sim Speed Blades
                top.spawn((
                    Node {
                        width: Val::Px(156.0),
                        margin: UiRect::top(Val::Px(8.0)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::FlexStart,
                        column_gap: Val::Px(4.0),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                ))
                .with_children(|pod| {
                    for sp in [SimSpeed::Slow05x, SimSpeed::Normal1x, SimSpeed::Fast2x] {
                        let active = sp == match_res.sim_speed;
                        pod.spawn((
                            Button,
                            MaterialNode(ui_mats.add(strike_btn_material(
                                if active { ACCENT_CLUB } else { AHTEN_CARD },
                                if active { PAPER_BG } else { ACCENT_CLUB },
                                AHTEN_BORDER,
                            ))),
                            Node {
                                padding: UiRect::new(
                                    Val::Px(10.0),
                                    Val::Px(12.0),
                                    Val::Px(5.0),
                                    Val::Px(7.0),
                                ),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            SpeedBtn(sp),
                        ))
                        .with_child((
                            Text::new(sp.label().to_uppercase()),
                            txt(&fonts.bold, 10.5),
                            TextColor(if active { PAPER_BG } else { AHTEN_INK_SOFT }),
                            SpeedBtnText(sp),
                        ));
                    }
                });

                // Center Floating 3v3 Broadcast Scorebug + Frame-Breaking Roster Wings
                top.spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::FlexStart,
                        column_gap: Val::Px(8.0),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                ))
                .with_children(|rig| {
                    // Left Wing: Home Club [Goalie, Midfield, Striker]
                    rig.spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(6.0),
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                    ))
                    .with_children(|left| {
                        for role in [RoleSlot::Goalie, RoleSlot::Midfield, RoleSlot::Striker] {
                            spawn_striker_chip(
                                left,
                                &fonts,
                                &pixel_assets,
                                &mut ui_mats,
                                ms,
                                TeamSide::Player,
                                role,
                            );
                        }
                    });

                    // Center Illustrated Omega Strikers Scorebug Plate
                    rig.spawn((
                        ImageNode::new(pixel_assets.scorebug_plate.clone()),
                        Node {
                            width: Val::Px(292.0),
                            height: Val::Px(58.0),
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        },
                        ScoreCapsule,
                    ))
                    .with_children(|sc| {
                        // Left Cyan Wing: 2 Barrier Hex Pips + Home Score
                        sc.spawn((
                            Node {
                                width: Val::Px(78.0),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceEvenly,
                                ..default()
                            },
                            PickingBehavior::IGNORE,
                        ))
                        .with_children(|lw| {
                            for idx in 0..2 {
                                lw.spawn((
                                    ImageNode::new(pixel_assets.barrier_hex_icon.clone())
                                        .with_color(Color::srgb(0.68, 0.92, 1.0)),
                                    Node {
                                        width: Val::Px(15.0),
                                        height: Val::Px(15.0),
                                        ..default()
                                    },
                                    BarrierPip {
                                        team: TeamSide::Player,
                                        index: idx,
                                    },
                                ));
                            }
                            lw.spawn((
                                Text::new(format!("{}", ms.arena.player_score)),
                                txt(&fonts.display, 26.0),
                                TextColor(TEXT_PRIMARY),
                                PlayerScoreText,
                            ));
                        });

                        // Center Obsidian Clock Core
                        sc.spawn((
                            Node {
                                width: Val::Px(104.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            PickingBehavior::IGNORE,
                        ))
                        .with_child((
                            Text::new("HUDDLE"),
                            txt(&fonts.display, 13.5),
                            TextColor(AHTEN_INK),
                            ScoreText,
                        ));

                        // Right Crimson Wing: Rival Score + 2 Barrier Hex Pips
                        sc.spawn((
                            Node {
                                width: Val::Px(78.0),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceEvenly,
                                ..default()
                            },
                            PickingBehavior::IGNORE,
                        ))
                        .with_children(|rw| {
                            rw.spawn((
                                Text::new(format!("{}", ms.arena.opponent_score)),
                                txt(&fonts.display, 26.0),
                                TextColor(TEXT_PRIMARY),
                                OpponentScoreText,
                            ));
                            for idx in 0..2 {
                                rw.spawn((
                                    ImageNode::new(pixel_assets.barrier_hex_icon.clone())
                                        .with_color(Color::srgb(1.0, 0.65, 0.75)),
                                    Node {
                                        width: Val::Px(15.0),
                                        height: Val::Px(15.0),
                                        ..default()
                                    },
                                    BarrierPip {
                                        team: TeamSide::Opponent,
                                        index: idx,
                                    },
                                ));
                            }
                        });
                    });

                    // Right Wing (MIRRORED): Rival [Striker, Midfield, Goalie]
                    rig.spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(6.0),
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                    ))
                    .with_children(|right| {
                        for role in [RoleSlot::Striker, RoleSlot::Midfield, RoleSlot::Goalie] {
                            spawn_striker_chip(
                                right,
                                &fonts,
                                &pixel_assets,
                                &mut ui_mats,
                                ms,
                                TeamSide::Opponent,
                                role,
                            );
                        }
                    });
                });

                // Right Corner Pod: Floating Skewed TAB | CLUB | LAB Slash Blades
                top.spawn((
                    Node {
                        width: Val::Px(178.0),
                        margin: UiRect::top(Val::Px(8.0)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::FlexEnd,
                        column_gap: Val::Px(5.0),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                ))
                .with_children(|util| {
                    util.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            AHTEN_CARD,
                            ACCENT_CLUB,
                            AHTEN_BORDER,
                        ))),
                        Node {
                            padding: UiRect::new(Val::Px(11.0), Val::Px(13.0), Val::Px(5.0), Val::Px(7.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: AHTEN_CARD,
                            hover_fill: ACCENT_CLUB,
                            base_border: AHTEN_BORDER,
                            hover_border: PAPER_BG,
                        },
                        ToggleScoreboardBtn,
                    ))
                    .with_child((
                        Text::new("TAB"),
                        txt(&fonts.bold, 10.5),
                        TextColor(AHTEN_INK),
                    ));

                    util.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            ACCENT_GOLD,
                            PAPER_BG,
                            ACCENT_GOLD,
                        ))),
                        Node {
                            padding: UiRect::new(Val::Px(12.0), Val::Px(14.0), Val::Px(5.0), Val::Px(7.0)),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(5.0),
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: ACCENT_GOLD,
                            hover_fill: PAPER_BG,
                            base_border: ACCENT_GOLD,
                            hover_border: PAPER_BG,
                        },
                        OpenSetupBtn,
                    ))
                    .with_children(|club_btn| {
                        club_btn.spawn((
                            Text::new("CLUB"),
                            txt(&fonts.display, 11.0),
                            TextColor(DARK_TEXT),
                        ));
                        club_btn.spawn((
                            Node {
                                width: Val::Px(7.0),
                                height: Val::Px(7.0),
                                ..default()
                            },
                            BackgroundColor(ACCENT_RIVAL),
                            ClubAlertDot,
                        ));
                    });

                    util.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            AHTEN_CARD,
                            ACCENT_VIOLET,
                            AHTEN_BORDER,
                        ))),
                        Node {
                            padding: UiRect::new(Val::Px(11.0), Val::Px(13.0), Val::Px(5.0), Val::Px(7.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: AHTEN_CARD,
                            hover_fill: ACCENT_VIOLET,
                            base_border: AHTEN_BORDER,
                            hover_border: PAPER_BG,
                        },
                        OpenEditorBtn,
                    ))
                    .with_child((
                        Text::new("LAB"),
                        txt(&fonts.bold, 10.5),
                        TextColor(AHTEN_INK_SOFT),
                    ));
                });
            });

            // === 2. CENTER ARENA + CONTEXTUAL TARGET BAR ===
            root.spawn((
                Node {
                    flex_grow: 1.0,
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::FlexEnd,
                    align_items: AlignItems::Center,
                    padding: UiRect::bottom(Val::Px(6.0)),
                    ..default()
                },
                PickingBehavior::IGNORE,
            ))
            .with_child((
                MaterialNode(ui_mats.add(sub_panel_material(
                    AHTEN_SHELL,
                    ACCENT_GOLD,
                    AHTEN_BORDER,
                    5.0,
                ))),
                Node {
                    display: Display::None,
                    padding: UiRect::new(Val::Px(18.0), Val::Px(20.0), Val::Px(8.0), Val::Px(11.0)),
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(7.0),
                    row_gap: Val::Px(4.0),
                    ..default()
                },
                TargetSelectorBar,
            ));

            // === 3. BETWEEN-POINTS COACH HUDDLE DOCK ===
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(172.0),
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(12.0),
                    ..default()
                },
                PickingBehavior::IGNORE,
                HudBottomDockRoot,
            ))
            .with_children(|bot| {
                // Left: Sleek Unboxed Squad Focus Blades
                bot.spawn((
                    Node {
                        width: Val::Px(336.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(5.0),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                    FocusOrdersContainer,
                ));

                // Center: Collectible Coach Tactic Cards
                bot.spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(10.0),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                    HandDockContainer,
                ));

                // Right: Undo + Bold Slanted KICKOFF Trigger
                bot.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(6.0),
                        margin: UiRect::left(Val::Px(4.0)),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                ))
                .with_children(|acts| {
                    acts.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            AHTEN_CARD,
                            ACCENT_GOLD,
                            AHTEN_BORDER,
                        ))),
                        Node {
                            display: Display::None,
                            padding: UiRect::new(
                                Val::Px(16.0),
                                Val::Px(18.0),
                                Val::Px(6.0),
                                Val::Px(8.0),
                            ),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: AHTEN_CARD,
                            hover_fill: ACCENT_GOLD,
                            base_border: AHTEN_BORDER,
                            hover_border: PAPER_BG,
                        },
                        UndoBtn,
                    ))
                    .with_child((
                        Text::new("UNDO"),
                        txt(&fonts.bold, 11.5),
                        TextColor(AHTEN_INK),
                    ));

                    acts.spawn((
                        Button,
                        MaterialNode(
                            ui_mats.add(strike_btn_material(CTA_BG, ACCENT_GOLD, PAPER_BG)),
                        ),
                        Node {
                            width: Val::Px(156.0),
                            height: Val::Px(58.0),
                            padding: UiRect::new(
                                Val::Px(14.0),
                                Val::Px(16.0),
                                Val::Px(4.0),
                                Val::Px(8.0),
                            ),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        CommitBtn,
                    ))
                    .with_children(|cb| {
                        cb.spawn((
                            Node {
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            PickingBehavior::IGNORE,
                        ))
                        .with_children(|col| {
                            col.spawn((
                                Node {
                                    display: Display::None,
                                    ..default()
                                },
                                CommitBtnLead,
                            ));
                            col.spawn((
                                Text::new("KICKOFF!"),
                                txt(&fonts.display, 23.0),
                                TextColor(CTA_TEXT),
                                CommitBtnText,
                            ));
                        });
                    });
                });
            });
        });

    // === 4A. UNBOXED SLASH ABILITY CUT-IN ===
    commands
        .spawn((
            ImageNode::new(pixel_assets.slash_cyan_plate.clone()),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(84.0),
                left: Val::Px(18.0),
                width: Val::Px(332.0),
                height: Val::Px(86.0),
                display: Display::None,
                padding: UiRect::new(Val::Px(26.0), Val::Px(34.0), Val::Px(8.0), Val::Px(10.0)),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                ..default()
            },
            ZIndex(42),
            PickingBehavior::IGNORE,
            CutInOverlayRoot,
        ))
        .with_children(|card| {
            card.spawn((
                ImageNode::new(pixel_assets.striker_bust_hd(os_core::StrikerId::Juliette)),
                Node {
                    width: Val::Px(82.0),
                    height: Val::Px(82.0),
                    margin: UiRect::top(Val::Px(-20.0)),
                    ..default()
                },
                PickingBehavior::IGNORE,
                CutInPortraitImg,
            ));

            card.spawn((
                ImageNode::new(pixel_assets.cat_strike_icon.clone()),
                Node {
                    width: Val::Px(26.0),
                    height: Val::Px(26.0),
                    ..default()
                },
                PickingBehavior::IGNORE,
                CutInCategoryImg,
            ));

            card.spawn((
                Text::new("FLAME FLURRY"),
                txt(&fonts.display, 18.5),
                TextColor(AHTEN_INK),
                PickingBehavior::IGNORE,
                CutInMoveText,
            ));
        });

    // === 4B. UNBOXED VISUAL-ONLY KO SLASH STINGER (UPPER RIGHT) ===
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(84.0),
                right: Val::Px(18.0),
                display: Display::None,
                align_items: AlignItems::Center,
                ..default()
            },
            ZIndex(43),
            PickingBehavior::IGNORE,
            KoSplashRoot,
        ))
        .with_children(|wrap| {
            wrap.spawn((
                ImageNode::new(pixel_assets.slash_crimson_plate.clone()),
                Node {
                    width: Val::Px(256.0),
                    height: Val::Px(74.0),
                    padding: UiRect::new(
                        Val::Px(28.0),
                        Val::Px(28.0),
                        Val::Px(6.0),
                        Val::Px(8.0),
                    ),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: Val::Px(10.0),
                    ..default()
                },
                PickingBehavior::IGNORE,
                KoSplashCard,
            ))
            .with_children(|pill| {
                // Attacker Unboxed HD Bust + Assister Cameo
                pill.spawn((
                    Node {
                        width: Val::Px(58.0),
                        height: Val::Px(58.0),
                        margin: UiRect::top(Val::Px(-12.0)),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                ))
                .with_children(|atk| {
                    atk.spawn((
                        ImageNode::new(pixel_assets.striker_bust_hd(os_core::StrikerId::Juliette)),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                        KoSplashAttackerImg,
                    ));
                    atk.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            right: Val::Px(-8.0),
                            bottom: Val::Px(-4.0),
                            width: Val::Px(28.0),
                            height: Val::Px(28.0),
                            display: Display::None,
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                        KoSplashAssistFrame,
                    ))
                    .with_child((
                        ImageNode::new(pixel_assets.striker_bust_hd(os_core::StrikerId::Estelle)),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                        KoSplashAssistImg,
                    ));
                });

                // Center Illustrated KO Burst Emblem
                pill.spawn((
                    ImageNode::new(pixel_assets.ko_burst_icon.clone()),
                    Node {
                        width: Val::Px(34.0),
                        height: Val::Px(34.0),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                ));

                // Victim Unboxed Bust (Dimmed + Corner KO Stamp)
                pill.spawn((
                    Node {
                        width: Val::Px(54.0),
                        height: Val::Px(54.0),
                        margin: UiRect::top(Val::Px(-10.0)),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                ))
                .with_children(|vic| {
                    vic.spawn((
                        ImageNode::new(pixel_assets.striker_bust_hd(os_core::StrikerId::X))
                            .with_color(Color::srgba(0.55, 0.28, 0.34, 0.88)),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                        KoSplashVictimImg,
                    ));
                    vic.spawn((
                        ImageNode::new(pixel_assets.ko_burst_icon.clone()),
                        Node {
                            position_type: PositionType::Absolute,
                            right: Val::Px(-4.0),
                            bottom: Val::Px(-4.0),
                            width: Val::Px(18.0),
                            height: Val::Px(18.0),
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                    ));
                });
            });
        });

    // === 4C. UNBOXED ANIME SLASH GOAL STINGER ===
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(28.0),
                width: Val::Percent(100.0),
                display: Display::None,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            ZIndex(44),
            PickingBehavior::IGNORE,
            GoalSplashRoot,
        ))
        .with_children(|wrap| {
            wrap.spawn((
                ImageNode::new(pixel_assets.slash_cyan_plate.clone()),
                Node {
                    width: Val::Px(540.0),
                    height: Val::Px(122.0),
                    padding: UiRect::new(
                        Val::Px(42.0),
                        Val::Px(54.0),
                        Val::Px(12.0),
                        Val::Px(14.0),
                    ),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: Val::Px(14.0),
                    ..default()
                },
                PickingBehavior::IGNORE,
                GoalSplashCard,
            ))
            .with_children(|card| {
                // Scorer Oversized Unboxed Bust + Assister Cameo
                card.spawn((
                    Node {
                        width: Val::Px(116.0),
                        height: Val::Px(116.0),
                        margin: UiRect::top(Val::Px(-32.0)),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                ))
                .with_children(|pf| {
                    pf.spawn((
                        ImageNode::new(pixel_assets.striker_bust_hd(os_core::StrikerId::Juliette)),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                        GoalSplashPortraitImg,
                    ));
                    pf.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            right: Val::Px(-8.0),
                            bottom: Val::Px(-2.0),
                            width: Val::Px(44.0),
                            height: Val::Px(44.0),
                            display: Display::None,
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                        GoalSplashAssistFrame,
                    ))
                    .with_child((
                        ImageNode::new(pixel_assets.striker_bust_hd(os_core::StrikerId::Estelle)),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                        GoalSplashAssistImg,
                    ));
                });

                // Center Emblem + Goal Headline + Scorer Name
                card.spawn(Node {
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|mid| {
                    mid.spawn((
                        ImageNode::new(pixel_assets.goal_crest_icon.clone()),
                        Node {
                            width: Val::Px(36.0),
                            height: Val::Px(36.0),
                            ..default()
                        },
                        PickingBehavior::IGNORE,
                    ));
                    mid.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(1.0),
                        ..default()
                    })
                    .with_children(|col| {
                        col.spawn((
                            Text::new("GOAL!"),
                            txt(&fonts.display, 32.0),
                            TextColor(ACCENT_CLUB),
                            PickingBehavior::IGNORE,
                            GoalSplashHeadlineText,
                        ));
                        col.spawn((
                            Text::new("JULIETTE"),
                            txt(&fonts.bold, 15.0),
                            TextColor(AHTEN_INK),
                            PickingBehavior::IGNORE,
                            GoalSplashScorerText,
                        ));
                    });
                });

                // Unboxed Broadcast Score Directly Over Slash Wing
                card.spawn((
                    Text::new("1  -  0"),
                    txt(&fonts.display, 34.0),
                    TextColor(ACCENT_GOLD),
                    PickingBehavior::IGNORE,
                    GoalSplashScoreText,
                ));
            });
        });

    // === 5. CLUB HUB 3-TAB BROADCAST MODAL ===
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            display: Display::None,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        ZIndex(55),
        BackgroundColor(Color::srgba(0.03, 0.05, 0.11, 0.72)),
        SetupModalRoot,
    ));

    // === 6. AWAKENING / SIGNATURE MOVE DRAFT MODAL ===
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            display: Display::None,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        ZIndex(50),
        BackgroundColor(Color::srgba(0.03, 0.05, 0.11, 0.72)),
        DraftModalRoot,
    ));

    // === 7. TAB MATCH STAT SHEET OVERLAY ===
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            display: Display::None,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        ZIndex(58),
        BackgroundColor(Color::srgba(0.03, 0.05, 0.11, 0.68)),
        ScoreboardModalRoot,
    ));

    // Unused legacy node retained hidden so queries remain trivial
    commands.spawn((
        Node {
            display: Display::None,
            ..default()
        },
        PointTacticBannerRoot,
    ))
    .with_child((Text::new(""), txt(&fonts.bold, 10.0), PointTacticBannerText));
}

fn spawn_striker_chip(
    parent: &mut ChildBuilder,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    _ui_mats: &mut Assets<PersonaUiMaterial>,
    ms: &os_core::MatchState,
    team: TeamSide,
    role: RoleSlot,
) {
    let st = ms.arena.striker(team, role);
    let is_left = team == TeamSide::Player;
    let team_accent = if is_left { ACCENT_CLUB } else { ACCENT_RIVAL };
    let wing_plate = if is_left {
        pixel_assets.wing_left_plate.clone()
    } else {
        pixel_assets.wing_right_plate.clone()
    };

    parent
        .spawn((
            Button,
            ImageNode::new(wing_plate),
            Node {
                width: Val::Px(126.0),
                height: Val::Px(52.0),
                margin: UiRect::top(Val::Px(6.0)),
                padding: UiRect::new(
                    Val::Px(if is_left { 14.0 } else { 9.0 }),
                    Val::Px(if is_left { 9.0 } else { 14.0 }),
                    Val::Px(6.0),
                    Val::Px(6.0),
                ),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: Val::Px(5.0),
                ..default()
            },
            UiHoverTint {
                base: Color::WHITE,
                hover: Color::srgb(1.12, 1.12, 1.18),
            },
            RosterTargetBtn { team, role },
        ))
        .with_children(|chip| {
            let spawn_portrait = |p: &mut ChildBuilder| {
                p.spawn((
                    Node {
                        width: Val::Px(42.0),
                        height: Val::Px(44.0),
                        ..default()
                    },
                    PickingBehavior::IGNORE,
                ))
                .with_children(|pf| {
                    pf.spawn((
                        ImageNode::new(pixel_assets.striker_bust_hd(st.id)),
                        Node {
                            width: Val::Px(44.0),
                            height: Val::Px(44.0),
                            margin: UiRect::top(Val::Px(-10.0)),
                            ..default()
                        },
                        SlotPortraitImg { team, role },
                    ));

                    // Role Corner Emblem
                    pf.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            bottom: Val::Px(0.0),
                            left: if is_left { Val::Px(-2.0) } else { Val::Auto },
                            right: if is_left { Val::Auto } else { Val::Px(-2.0) },
                            width: Val::Px(14.0),
                            height: Val::Px(14.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.03, 0.05, 0.10, 0.88)),
                    ))
                    .with_child((
                        ImageNode::new(pixel_assets.role_icon(role)),
                        Node {
                            width: Val::Px(12.0),
                            height: Val::Px(12.0),
                            ..default()
                        },
                    ));

                    // Direct KO Countdown Scrim
                    pf.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            top: Val::Px(-4.0),
                            width: Val::Px(46.0),
                            height: Val::Px(46.0),
                            display: Display::None,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.07, 0.02, 0.04, 0.82)),
                        SlotKoOverlay { team, role },
                    ))
                    .with_child((
                        Text::new("20"),
                        txt(&fonts.display, 18.0),
                        TextColor(Color::srgb(1.0, 0.34, 0.46)),
                        SlotKoTimerText { team, role },
                    ));
                });
            };

            let spawn_bars = |p: &mut ChildBuilder| {
                p.spawn(Node {
                    width: Val::Px(58.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(3.5),
                    ..default()
                })
                .with_children(|col| {
                    col.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: if is_left {
                            JustifyContent::SpaceBetween
                        } else {
                            JustifyContent::FlexEnd
                        },
                        column_gap: Val::Px(3.0),
                        ..default()
                    })
                    .with_children(|top_row| {
                        top_row.spawn((
                            Text::new(st.name.to_uppercase()),
                            txt(&fonts.display, 10.0),
                            TextColor(AHTEN_INK),
                            SlotNameText { team, role },
                        ));
                        top_row.spawn((
                            ImageNode::new(pixel_assets.cat_strike_icon.clone()),
                            Node {
                                width: Val::Px(12.0),
                                height: Val::Px(12.0),
                                display: Display::None,
                                ..default()
                            },
                            SlotCastIcon { team, role },
                        ));
                    });

                    // Chunky Unboxed Primary Stagger Bar
                    col.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(7.5),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(AHTEN_TRACK),
                    ))
                    .with_child((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(team_accent),
                        SlotStaggerFill { team, role },
                    ));

                    // Secondary Stamina Bar
                    col.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(3.5),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(AHTEN_TRACK),
                    ))
                    .with_child((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(ACCENT_EMERALD),
                        SlotStaminaFill { team, role },
                    ));
                });
            };

            if is_left {
                spawn_portrait(chip);
                spawn_bars(chip);
            } else {
                spawn_bars(chip);
                spawn_portrait(chip);
            }
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_hud_topbar(
    match_res: Res<MatchResource>,
    editor: Res<crate::editor::EditorState>,
    mut ui_mats: ResMut<Assets<PersonaUiMaterial>>,
    mut texts: ParamSet<(
        Query<&mut Text, With<ScoreText>>,
        Query<&mut Text, With<PlayerScoreText>>,
        Query<&mut Text, With<OpponentScoreText>>,
        Query<(&mut Text, &mut TextColor), With<CommitBtnText>>,
        Query<(&SpeedBtnText, &mut TextColor)>,
    )>,
    mut nodes: ParamSet<(
        Query<&mut Node, With<CommitBtnLead>>,
        Query<&mut Node, With<UndoBtn>>,
        Query<&mut Node, With<HudTopBarRoot>>,
        Query<&mut Node, With<HudBottomDockRoot>>,
        Query<&mut Node, With<PointTacticBannerRoot>>,
        Query<&mut Node, With<ClubAlertDot>>,
    )>,
    commit_btn_q: Query<&MaterialNode<PersonaUiMaterial>, (With<CommitBtn>, Without<SpeedBtn>)>,
    mut pip_q: Query<(&BarrierPip, &mut ImageNode)>,
    mut speed_btn_q: Query<(
        &SpeedBtn,
        Option<&mut BackgroundColor>,
        Option<&MaterialNode<PersonaUiMaterial>>,
    )>,
) {
    let ms = &match_res.match_state;
    let is_huddle = matches!(ms.phase, MatchPhase::CoachHuddle);

    for mut top_node in &mut nodes.p2() {
        top_node.display = if editor.open {
            Display::None
        } else {
            Display::Flex
        };
    }
    for mut bot_node in &mut nodes.p3() {
        bot_node.display =
            if is_huddle && !match_res.setup_open && !match_res.draft_open && !match_res.scoreboard_open {
                Display::Flex
            } else {
                Display::None
            };
        bot_node.padding = UiRect::axes(Val::Px(12.0), Val::Px(6.0));
    }

    let phase_label = match &ms.phase {
        MatchPhase::CoachHuddle => "HUDDLE".to_string(),
        MatchPhase::LivePoint { elapsed } => {
            let secs = (*elapsed).floor() as u32;
            let mins = secs / 60;
            let rem = secs % 60;
            if ms.arena.overtime_active {
                format!("OT {}:{:02}", mins, rem)
            } else {
                format!("{}:{:02}", mins, rem)
            }
        }
        MatchPhase::GoalCelebration { .. } => "GOAL!".to_string(),
        MatchPhase::MatchOver { winner } => {
            if *winner == TeamSide::Player {
                "WIN".to_string()
            } else {
                "FINAL".to_string()
            }
        }
    };
    for mut t in &mut texts.p0() {
        t.0 = phase_label.clone();
    }
    let p_score_str = format!("{}", ms.arena.player_score);
    for mut t in &mut texts.p1() {
        if t.0 != p_score_str {
            t.0 = p_score_str.clone();
        }
    }
    let o_score_str = format!("{}", ms.arena.opponent_score);
    for mut t in &mut texts.p2() {
        if t.0 != o_score_str {
            t.0 = o_score_str.clone();
        }
    }

    let p_barriers = ms.arena.alive_barriers_count(TeamSide::Player);
    let o_barriers = ms.arena.alive_barriers_count(TeamSide::Opponent);
    for (pip, mut img) in &mut pip_q {
        let (alive, alive_col) = match pip.team {
            TeamSide::Player => (pip.index < p_barriers, Color::srgb(0.68, 0.92, 1.0)),
            TeamSide::Opponent => (pip.index < o_barriers, Color::srgb(1.0, 0.65, 0.75)),
        };
        img.color = if alive {
            alive_col
        } else {
            Color::srgba(0.12, 0.16, 0.25, 0.30)
        };
    }

    let has_club_alert =
        match_res.club.training_points > 0 || match_res.club.draft_picks_available > 0;
    for mut dot in &mut nodes.p5() {
        dot.display = if has_club_alert {
            Display::Flex
        } else {
            Display::None
        };
    }

    for (sb, bg_opt, mat_opt) in &mut speed_btn_q {
        let active = sb.0 == match_res.sim_speed;
        if let Some(mut bg) = bg_opt {
            bg.0 = if active { ACCENT_CLUB } else { Color::NONE };
        }
        if let Some(mat_node) = mat_opt {
            if let Some(mat) = ui_mats.get_mut(&mat_node.0) {
                mat.uniforms.fill_color = col_vec4(if active { ACCENT_CLUB } else { AHTEN_CARD });
                mat.uniforms.accent_color = col_vec4(if active { PAPER_BG } else { ACCENT_CLUB });
            }
        }
    }
    for (st, mut col) in &mut texts.p4() {
        col.0 = if st.0 == match_res.sim_speed {
            PAPER_BG
        } else {
            AHTEN_INK_SOFT
        };
    }

    for mut lead_node in &mut nodes.p0() {
        lead_node.display = Display::None;
    }
    for (mut t, mut col) in &mut texts.p3() {
        if is_huddle {
            t.0 = "KICKOFF!".to_string();
            col.0 = CTA_TEXT;
        } else {
            t.0 = "LIVE".to_string();
            col.0 = AHTEN_INK_SOFT;
        }
    }
    for mat_node in &commit_btn_q {
        if let Some(mat) = ui_mats.get_mut(&mat_node.0) {
            if is_huddle {
                mat.uniforms.fill_color = col_vec4(CTA_BG);
                mat.uniforms.accent_color = col_vec4(ACCENT_GOLD);
                mat.uniforms.border_color = col_vec4(AHTEN_BORDER);
            } else {
                mat.uniforms.fill_color = col_vec4(AHTEN_SURFACE);
                mat.uniforms.accent_color = col_vec4(AHTEN_BORDER);
                mat.uniforms.border_color = col_vec4(AHTEN_BORDER);
            }
        }
    }

    let can_undo = is_huddle && ms.player_coach.queued_card.is_some();
    for mut node in &mut nodes.p1() {
        node.display = if can_undo {
            Display::Flex
        } else {
            Display::None
        };
    }

    for mut node in &mut nodes.p4() {
        node.display = Display::None;
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_ceremony_overlays(
    match_res: Res<MatchResource>,
    editor: Res<crate::editor::EditorState>,
    pixel_assets: Res<PixelArtAssets>,
    vfx_tracker: Res<crate::vfx::VfxTracker>,
    mut overlay_nodes: ParamSet<(
        Query<&mut Node, With<CutInOverlayRoot>>,
        Query<&mut Node, With<KoSplashRoot>>,
        Query<&mut Node, With<KoSplashAssistFrame>>,
        Query<&mut Node, With<GoalSplashRoot>>,
        Query<&mut Node, With<GoalSplashAssistFrame>>,
    )>,
    mut plate_and_portrait_imgs: Query<
        (
            &mut ImageNode,
            Option<&CutInOverlayRoot>,
            Option<&KoSplashCard>,
            Option<&GoalSplashCard>,
            Option<&CutInPortraitImg>,
            Option<&CutInCategoryImg>,
            Option<&KoSplashAttackerImg>,
            Option<&KoSplashAssistImg>,
            Option<&KoSplashVictimImg>,
            Option<&GoalSplashPortraitImg>,
            Option<&GoalSplashAssistImg>,
        ),
        Or<(
            With<CutInOverlayRoot>,
            With<KoSplashCard>,
            With<GoalSplashCard>,
            With<CutInPortraitImg>,
            With<CutInCategoryImg>,
            With<KoSplashAttackerImg>,
            With<KoSplashAssistImg>,
            With<KoSplashVictimImg>,
            With<GoalSplashPortraitImg>,
            With<GoalSplashAssistImg>,
        )>,
    >,
    mut overlay_texts: Query<(
        &mut Text,
        &mut TextColor,
        Option<&CutInMoveText>,
        Option<&GoalSplashHeadlineText>,
        Option<&GoalSplashScorerText>,
        Option<&GoalSplashScoreText>,
    )>,
) {
    let hide_all =
        editor.open || match_res.setup_open || match_res.draft_open || match_res.scoreboard_open;
    let ms = &match_res.match_state;

    let cut_active = vfx_tracker.active_cut_in.as_ref().filter(|_| !hide_all);
    let ko_active = vfx_tracker
        .active_ko_banner
        .as_ref()
        .filter(|_| !hide_all && !matches!(ms.phase, MatchPhase::GoalCelebration { .. }));
    let goal_active = if !hide_all && matches!(ms.phase, MatchPhase::GoalCelebration { .. }) {
        ms.arena.last_goal_info.as_ref()
    } else {
        None
    };

    if let Some(cut) = cut_active {
        let prog = (cut.elapsed / cut.duration.max(0.05)).clamp(0.0, 1.0);
        let slide_in = if prog < 0.12 {
            let k = 1.0 - (prog / 0.12);
            k * k
        } else if prog > 0.84 {
            let k = (prog - 0.84) / 0.16;
            k * k
        } else {
            0.0
        };
        let off_px = 18.0 - slide_in * 360.0;
        let top_px = if cut.team == TeamSide::Opponent && ko_active.is_some() {
            162.0
        } else {
            84.0
        };
        for mut node in &mut overlay_nodes.p0() {
            node.display = Display::Flex;
            node.top = Val::Px(top_px);
            if cut.team == TeamSide::Player {
                node.left = Val::Px(off_px);
                node.right = Val::Auto;
            } else {
                node.left = Val::Auto;
                node.right = Val::Px(off_px);
            }
        }
    } else {
        for mut node in &mut overlay_nodes.p0() {
            node.display = Display::None;
        }
    }

    if let Some(ko) = ko_active {
        for mut node in &mut overlay_nodes.p1() {
            node.display = Display::Flex;
        }
        if ko.info.assister_id.is_some() {
            for mut f in &mut overlay_nodes.p2() {
                f.display = Display::Flex;
            }
        } else {
            for mut f in &mut overlay_nodes.p2() {
                f.display = Display::None;
            }
        }
    } else {
        for mut node in &mut overlay_nodes.p1() {
            node.display = Display::None;
        }
    }

    if let Some(g) = goal_active {
        for mut node in &mut overlay_nodes.p3() {
            node.display = Display::Flex;
        }
        if g.assister_id.is_some() {
            for mut f in &mut overlay_nodes.p4() {
                f.display = Display::Flex;
            }
        } else {
            for mut f in &mut overlay_nodes.p4() {
                f.display = Display::None;
            }
        }
    } else {
        for mut node in &mut overlay_nodes.p3() {
            node.display = Display::None;
        }
    }

    for (mut img, c_root, k_card, g_card, c_port, c_cat, k_atk, k_ast, k_vic, g_port, g_ast) in
        &mut plate_and_portrait_imgs
    {
        if let Some(cut) = cut_active {
            if c_root.is_some() {
                img.image = if cut.team == TeamSide::Player {
                    pixel_assets.slash_cyan_plate.clone()
                } else {
                    pixel_assets.slash_crimson_plate.clone()
                };
            } else if c_port.is_some() {
                img.image = pixel_assets.striker_bust_hd(cut.striker_id);
            } else if c_cat.is_some() {
                img.image = pixel_assets.card_category_icon(cut.category, false);
            }
        }
        if let Some(ko) = ko_active {
            if k_card.is_some() {
                img.image = if ko.info.attacker_team == TeamSide::Player {
                    pixel_assets.slash_cyan_plate.clone()
                } else {
                    pixel_assets.slash_crimson_plate.clone()
                };
            } else if k_atk.is_some() {
                img.image = pixel_assets.striker_bust_hd(ko.info.attacker_id);
            } else if k_ast.is_some() {
                if let Some(ast_id) = ko.info.assister_id {
                    img.image = pixel_assets.striker_bust_hd(ast_id);
                }
            } else if k_vic.is_some() {
                img.image = pixel_assets.striker_bust_hd(ko.info.victim_id);
                img.color = Color::srgba(0.68, 0.34, 0.40, 0.94);
            }
        }
        if let Some(g) = goal_active {
            if g_card.is_some() {
                img.image = if g.scoring_team == TeamSide::Player {
                    pixel_assets.slash_cyan_plate.clone()
                } else {
                    pixel_assets.slash_crimson_plate.clone()
                };
            } else if g_port.is_some() {
                img.image = pixel_assets.striker_bust_hd(g.scorer_id);
            } else if g_ast.is_some() {
                if let Some(ast_id) = g.assister_id {
                    img.image = pixel_assets.striker_bust_hd(ast_id);
                }
            }
        }
    }

    for (mut t, mut c, c_move, g_head, g_scorer, g_score) in &mut overlay_texts {
        if let Some(cut) = cut_active {
            if c_move.is_some() {
                t.0 = cut.move_name.clone();
                c.0 = AHTEN_INK;
            }
        }
        if let Some(g) = goal_active {
            let team_col = if g.scoring_team == TeamSide::Player {
                ACCENT_CLUB
            } else {
                ACCENT_RIVAL
            };
            if g_head.is_some() {
                t.0 = "GOAL!".to_string();
                c.0 = team_col;
            } else if g_scorer.is_some() {
                t.0 = g.scorer_name.to_uppercase();
                c.0 = AHTEN_INK;
            } else if g_score.is_some() {
                t.0 = format!("{}  -  {}", ms.arena.player_score, ms.arena.opponent_score);
                c.0 = ACCENT_GOLD;
            }
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_hud_roster(
    match_res: Res<MatchResource>,
    pixel_assets: Res<PixelArtAssets>,
    mut images: ParamSet<(
        Query<(&SlotPortraitImg, &mut ImageNode)>,
        Query<(&SlotCastIcon, &mut ImageNode, &mut Node)>,
        Query<
            (&RosterTargetBtn, &Interaction, &mut ImageNode),
            (Without<SlotPortraitImg>, Without<SlotCastIcon>),
        >,
    )>,
    mut names: Query<(&SlotNameText, &mut Text, &mut TextColor)>,
    mut ko_overlays: Query<
        (&SlotKoOverlay, &mut Node),
        (Without<SlotStaggerFill>, Without<SlotStaminaFill>, Without<SlotCastIcon>),
    >,
    mut ko_timers: Query<(&SlotKoTimerText, &mut Text), Without<SlotNameText>>,
    mut stagger_bars: Query<
        (&SlotStaggerFill, &mut Node, &mut BackgroundColor),
        (Without<SlotKoOverlay>, Without<SlotStaminaFill>, Without<SlotCastIcon>),
    >,
    mut stamina_bars: Query<
        (&SlotStaminaFill, &mut Node, &mut BackgroundColor),
        (Without<SlotKoOverlay>, Without<SlotStaggerFill>, Without<SlotCastIcon>),
    >,
) {
    let ms = &match_res.match_state;
    let ko_respawn = os_core::read_db(|db| db.physics.ko_respawn_time).max(1.0);

    for (sp, mut img) in &mut images.p0() {
        let st = ms.arena.striker(sp.team, sp.role);
        img.image = pixel_assets.striker_bust_hd(st.id);
        img.color = if st.is_ko() {
            Color::srgba(0.45, 0.24, 0.30, 0.85)
        } else {
            Color::WHITE
        };
    }

    for (sc, mut img, mut node) in &mut images.p1() {
        let st = ms.arena.striker(sc.team, sc.role);
        let active_cid = st
            .windup_card
            .as_ref()
            .map(|w| w.0)
            .or_else(|| st.armed_cards.first().map(|a| a.card_id));
        if let Some(cid) = active_cid {
            let def = card_def(cid, CardOwner::Striker(sc.role));
            img.image = pixel_assets.card_category_icon(def.category, false);
            node.display = Display::Flex;
        } else {
            node.display = Display::None;
        }
    }

    for (sn, mut t, mut col) in &mut names {
        let st = ms.arena.striker(sn.team, sn.role);
        let upper = st.name.to_uppercase();
        if t.0 != upper {
            t.0 = upper;
        }
        col.0 = if st.is_ko() { AHTEN_INK_SOFT } else { AHTEN_INK };
    }

    for (ko_ov, mut node) in &mut ko_overlays {
        let st = ms.arena.striker(ko_ov.team, ko_ov.role);
        node.display = if st.is_ko() {
            Display::Flex
        } else {
            Display::None
        };
    }

    for (kt, mut t) in &mut ko_timers {
        let st = ms.arena.striker(kt.team, kt.role);
        if st.is_ko() {
            let secs = format!("{:.0}", st.ko_timer.ceil().max(1.0));
            if t.0 != secs {
                t.0 = secs;
            }
        }
    }

    for (sf, mut node, mut bg) in &mut stagger_bars {
        let st = ms.arena.striker(sf.team, sf.role);
        if st.is_ko() {
            let pct = (1.0 - st.ko_timer / ko_respawn).clamp(0.0, 1.0) * 100.0;
            node.width = Val::Percent(pct);
            bg.0 = Color::srgba(1.0, 0.25, 0.42, 0.55);
        } else {
            let pct = (st.stagger / st.derived().max_stagger).clamp(0.0, 1.0) * 100.0;
            node.width = Val::Percent(pct);
            bg.0 = if st.has_status(StatusKind::Staggered) {
                ACCENT_RIVAL
            } else if st.guard > 20.0 {
                ACCENT_GOLD
            } else if sf.team == TeamSide::Player {
                ACCENT_CLUB
            } else {
                ACCENT_RIVAL
            };
        }
    }

    for (sb, mut node, mut bg) in &mut stamina_bars {
        let st = ms.arena.striker(sb.team, sb.role);
        if st.is_ko() {
            node.width = Val::Percent(0.0);
        } else {
            let pct = (st.stamina / st.derived().max_stamina.max(1.0)).clamp(0.0, 1.0) * 100.0;
            node.width = Val::Percent(pct);
            bg.0 = if st.stamina < 18.0 {
                Color::srgb(1.0, 0.38, 0.22)
            } else {
                ACCENT_EMERALD
            };
        }
    }

    for (rb, interaction, mut wing_img) in &mut images.p2() {
        let st = ms.arena.striker(rb.team, rb.role);
        let is_casting = !st.armed_cards.is_empty() || st.windup_card.is_some();
        if st.is_ko() {
            wing_img.color = Color::srgba(0.60, 0.36, 0.42, 0.85);
        } else if st.has_status(StatusKind::Staggered) {
            wing_img.color = Color::srgb(1.18, 0.65, 0.65);
        } else if is_casting {
            wing_img.color = Color::srgb(1.18, 1.10, 0.88);
        } else if *interaction == Interaction::None {
            wing_img.color = Color::WHITE;
        }
    }
}

fn clean_card_summary(def: &CardDef, striker: Option<&StrikerEntity>) -> String {
    let raw = def.dynamic_summary(striker);
    raw.strip_prefix("Lv2: ")
        .or_else(|| raw.strip_prefix("Lv3: "))
        .or_else(|| raw.strip_prefix("Coach: "))
        .unwrap_or(&raw)
        .to_string()
}

pub fn sync_hud_feed_and_hand(
    mut commands: Commands,
    mut match_res: ResMut<MatchResource>,
    fonts: Res<UiFonts>,
    pixel_assets: Res<PixelArtAssets>,
    mut ui_mats: ResMut<Assets<PersonaUiMaterial>>,
    focus_box_q: Query<(Entity, Option<&Children>), With<FocusOrdersContainer>>,
    hand_dock_q: Query<(Entity, Option<&Children>), With<HandDockContainer>>,
    mut target_bar_q: Query<(Entity, Option<&Children>, &mut Node), With<TargetSelectorBar>>,
) {
    if !match_res.hand_dirty {
        return;
    }
    match_res.hand_dirty = false;

    let pending_uid = match_res.pending_card_uid;
    let ms = &match_res.match_state;
    let is_huddle = matches!(ms.phase, MatchPhase::CoachHuddle);

    // 1. Contextual Coach Card Target Bar (Option 1 Ahten Light)
    if let Ok((bar_ent, children_opt, mut bar_node)) = target_bar_q.get_single_mut() {
        if let Some(children) = children_opt {
            for &c in children.iter() {
                commands.entity(c).despawn_recursive();
            }
        }
        let pending_card = pending_uid.and_then(|uid| {
            ms.player_coach
                .deck
                .hand
                .iter()
                .find(|c| c.uid == uid)
                .map(|c| c.def())
        });
        if let (true, Some(p_def)) = (is_huddle, pending_card) {
            bar_node.display = Display::Flex;
            commands.entity(bar_ent).with_children(|bar| {
                bar.spawn((
                    Text::new(format!("SELECT TARGET · {}", p_def.name.to_uppercase())),
                    txt(&fonts.display, 14.5),
                    TextColor(AHTEN_INK),
                ));

                for role in RoleSlot::ALL {
                    let tgt = MoveTarget::Striker {
                        team: TeamSide::Opponent,
                        slot: role,
                    };
                    if p_def
                        .target_rule
                        .is_valid_target(TeamSide::Player, p_def.owner, tgt, &ms.arena)
                    {
                        let s = ms.arena.striker(TeamSide::Opponent, role);
                        bar.spawn((
                            Button,
                            Node {
                                padding: UiRect::axes(Val::Px(9.0), Val::Px(4.0)),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(5.0),
                                border: UiRect::all(Val::Px(1.5)),
                                ..default()
                            },
                            BackgroundColor(AHTEN_CARD),
                            BorderColor(ACCENT_RIVAL),
                            UiHoverColors {
                                base_bg: AHTEN_CARD,
                                hover_bg: ACCENT_RIVAL,
                                base_border: ACCENT_RIVAL,
                                hover_border: PAPER_BG,
                            },
                            TargetChoiceBtn(tgt),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                ImageNode::new(pixel_assets.striker_bust_hd(s.id)),
                                Node {
                                    width: Val::Px(26.0),
                                    height: Val::Px(26.0),
                                    ..default()
                                },
                            ));
                            b.spawn((
                                Text::new(s.name.to_uppercase()),
                                txt(&fonts.bold, 11.5),
                                TextColor(AHTEN_INK),
                            ));
                        });
                    }
                }

                for role in RoleSlot::ALL {
                    let tgt = MoveTarget::Striker {
                        team: TeamSide::Player,
                        slot: role,
                    };
                    if p_def
                        .target_rule
                        .is_valid_target(TeamSide::Player, p_def.owner, tgt, &ms.arena)
                    {
                        let s = ms.arena.striker(TeamSide::Player, role);
                        bar.spawn((
                            Button,
                            Node {
                                padding: UiRect::axes(Val::Px(9.0), Val::Px(4.0)),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(5.0),
                                border: UiRect::left(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(AHTEN_CARD),
                            BorderColor(ACCENT_CLUB),
                            UiHoverColors {
                                base_bg: AHTEN_CARD,
                                hover_bg: ACCENT_CLUB,
                                base_border: ACCENT_CLUB,
                                hover_border: PAPER_BG,
                            },
                            TargetChoiceBtn(tgt),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                ImageNode::new(pixel_assets.striker_bust_hd(s.id)),
                                Node {
                                    width: Val::Px(26.0),
                                    height: Val::Px(26.0),
                                    ..default()
                                },
                            ));
                            b.spawn((
                                Text::new(s.name.to_uppercase()),
                                txt(&fonts.bold, 11.5),
                                TextColor(AHTEN_INK),
                            ));
                        });
                    }
                }

                bar.spawn((
                    Button,
                    Node {
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                        ..default()
                    },
                    BackgroundColor(AHTEN_SURFACE),
                    UiHoverColors {
                        base_bg: AHTEN_SURFACE,
                        hover_bg: AHTEN_CARD_HOVER,
                        base_border: Color::NONE,
                        hover_border: Color::NONE,
                    },
                    CancelTargetBtn,
                ))
                .with_child((
                    Text::new("CANCEL"),
                    txt(&fonts.bold, 11.0),
                    TextColor(AHTEN_INK_SOFT),
                ));
            });
        } else {
            bar_node.display = Display::None;
        }
    }

    // 2. Per-Striker Unboxed Squad Focus Strips (No Box-in-Box Borders)
    if let Ok((focus_ent, children_opt)) = focus_box_q.get_single() {
        if let Some(children) = children_opt {
            for &c in children.iter() {
                commands.entity(c).despawn_recursive();
            }
        }
        commands.entity(focus_ent).with_children(|fbox| {
            for role in RoleSlot::ALL {
                let st = ms.arena.striker(TeamSide::Player, role);
                let active_order = st.focus_order;
                fbox.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::new(Val::Px(8.0), Val::Px(6.0), Val::Px(4.0), Val::Px(4.0)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: Val::Px(6.0),
                        border: UiRect::left(Val::Px(3.5)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.055, 0.082, 0.155, 0.88)),
                    BorderColor(striker_accent_color(st.id)),
                ))
                .with_children(|row| {
                    row.spawn(Node {
                        width: Val::Px(110.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(5.0),
                        ..default()
                    })
                    .with_children(|id| {
                        id.spawn((
                            ImageNode::new(pixel_assets.striker_bust_hd(st.id)),
                            Node {
                                width: Val::Px(30.0),
                                height: Val::Px(30.0),
                                margin: UiRect::top(Val::Px(-4.0)),
                                ..default()
                            },
                        ));
                        id.spawn((
                            ImageNode::new(pixel_assets.role_icon(role)),
                            Node {
                                width: Val::Px(13.0),
                                height: Val::Px(13.0),
                                ..default()
                            },
                        ));
                        id.spawn((
                            Text::new(st.name.to_uppercase()),
                            txt(&fonts.display, 10.5),
                            TextColor(AHTEN_INK),
                        ));
                    });

                    row.spawn((
                        Node {
                            flex_grow: 1.0,
                            padding: UiRect::all(Val::Px(2.0)),
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(2.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.03, 0.045, 0.09, 0.85)),
                    ))
                    .with_children(|pills| {
                        for order in FocusOrder::ALL {
                            let is_active = order == active_order;
                            let base_bg = if is_active { ACCENT_CLUB } else { Color::NONE };
                            pills
                                .spawn((
                                    Button,
                                    Node {
                                        flex_grow: 1.0,
                                        flex_basis: Val::Px(0.0),
                                        padding: UiRect::axes(Val::Px(2.0), Val::Px(4.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(base_bg),
                                    UiHoverColors {
                                        base_bg,
                                        hover_bg: if is_active {
                                            ACCENT_CLUB
                                        } else {
                                            AHTEN_CARD_HOVER
                                        },
                                        base_border: Color::NONE,
                                        hover_border: Color::NONE,
                                    },
                                    FocusOrderBtn { slot: role, order },
                                ))
                                .with_child((
                                    Text::new(order.short_badge()),
                                    txt(&fonts.bold, 9.5),
                                    TextColor(if is_active { PAPER_BG } else { AHTEN_INK_SOFT }),
                                ));
                        }
                    });
                });
            }
        });
    }

    // 3. Dark Collectible Coach Tactic Cards
    if let Ok((dock_ent, children_opt)) = hand_dock_q.get_single() {
        if let Some(children) = children_opt {
            for &c in children.iter() {
                commands.entity(c).despawn_recursive();
            }
        }
        commands.entity(dock_ent).with_children(|dock| {
            let stagger_offsets = [-2.0_f32, 2.0, -2.0];
            for (card_idx, inst) in ms.player_coach.deck.hand.iter().enumerate() {
                let def = inst.def();
                let queued_card = ms
                    .player_coach
                    .queued_card
                    .as_ref()
                    .filter(|qa| qa.card_uid == inst.uid);
                let queued = queued_card.is_some();
                let is_pending = pending_uid == Some(inst.uid);
                let playable_res = ms.can_play_coach_card(TeamSide::Player, inst.uid);
                let playable = playable_res.is_ok();

                let plate_handle = if queued || is_pending {
                    pixel_assets.hcard_emerald_plate.clone()
                } else {
                    pixel_assets.hcard_cyan_plate.clone()
                };
                let card_tint = if !is_huddle || (!playable && !queued && !is_pending) {
                    Color::srgba(0.55, 0.60, 0.72, 0.84)
                } else if is_pending {
                    Color::srgb(1.15, 1.08, 0.90)
                } else {
                    Color::WHITE
                };

                let dim_text = !is_huddle || (!playable && !queued && !is_pending);
                let title_col = if dim_text { AHTEN_INK_SOFT } else { AHTEN_INK };
                let body_col = if dim_text {
                    AHTEN_INK_SOFT.with_alpha(0.65)
                } else {
                    AHTEN_INK_SOFT
                };

                let status_badge: Option<(String, Color)> = if is_pending {
                    Some(("SELECT TARGET".to_string(), ACCENT_GOLD))
                } else if let Some(qc) = queued_card {
                    if qc.target == MoveTarget::None {
                        Some(("LOCKED".to_string(), ACCENT_EMERALD))
                    } else {
                        Some((
                            ms.arena.target_label(qc.target).to_uppercase(),
                            ACCENT_EMERALD,
                        ))
                    }
                } else {
                    None
                };

                let top_pop = if is_huddle && (is_pending || queued) {
                    -10.0
                } else {
                    stagger_offsets[card_idx % stagger_offsets.len()]
                };
                let header_text_col = DARK_TEXT;

                dock.spawn((
                    Button,
                    ImageNode::new(plate_handle).with_color(card_tint),
                    Node {
                        width: Val::Px(194.0),
                        height: Val::Px(154.0),
                        margin: UiRect::top(Val::Px(top_pop)),
                        padding: UiRect::new(
                            Val::Px(16.0),
                            Val::Px(16.0),
                            Val::Px(5.0),
                            Val::Px(14.0),
                        ),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    },
                    HandCardBtn {
                        card_uid: inst.uid,
                        playable: is_huddle && playable,
                        queued,
                        base_fill: card_tint,
                        base_border: AHTEN_BORDER,
                        base_shadow: SHADOW_INK,
                    },
                ))
                .with_children(|card| {
                    card.spawn(Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(20.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    })
                    .with_children(|hl| {
                        hl.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(5.0),
                            ..default()
                        })
                        .with_children(|left| {
                            left.spawn((
                                ImageNode::new(pixel_assets.card_category_icon(def.category, true)),
                                Node {
                                    width: Val::Px(16.0),
                                    height: Val::Px(16.0),
                                    ..default()
                                },
                            ));
                            left.spawn((
                                Text::new("TACTIC"),
                                txt(&fonts.display, 9.5),
                                TextColor(header_text_col),
                            ));
                        });
                        if let Some((badge_txt, badge_col)) = &status_badge {
                            hl.spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(6.0), Val::Px(1.5)),
                                    ..default()
                                },
                                BackgroundColor(AHTEN_SHELL),
                            ))
                            .with_child((
                                Text::new(badge_txt.clone()),
                                txt(&fonts.bold, 8.5),
                                TextColor(*badge_col),
                            ));
                        }
                    });

                    card.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        padding: UiRect::top(Val::Px(12.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|mid| {
                        mid.spawn((
                            Text::new(def.name.to_uppercase()),
                            txt(&fonts.display, 14.5),
                            TextColor(title_col),
                        ));
                        mid.spawn((
                            Text::new(clean_card_summary(&def, None)),
                            txt(&fonts.regular, 10.5),
                            TextColor(body_col),
                        ));
                    });
                });
            }
        });
    }
}

pub fn sync_setup_modal(
    mut commands: Commands,
    mut match_res: ResMut<MatchResource>,
    fonts: Res<UiFonts>,
    pixel_assets: Res<PixelArtAssets>,
    mut ui_mats: ResMut<Assets<PersonaUiMaterial>>,
    mut modal_q: Query<(Entity, Option<&Children>, &mut Node), With<SetupModalRoot>>,
) {
    if !match_res.setup_dirty {
        return;
    }
    match_res.setup_dirty = false;

    let Ok((root_ent, children_opt, mut root_node)) = modal_q.get_single_mut() else {
        return;
    };
    if let Some(children) = children_opt {
        for &c in children.iter() {
            commands.entity(c).despawn_recursive();
        }
    }
    if !match_res.setup_open {
        root_node.display = Display::None;
        return;
    }
    root_node.display = Display::Flex;

    let ms = &match_res.match_state;
    let club = &match_res.club;
    let active_tab = match_res.club_hub_tab;
    let is_match_over = matches!(ms.phase, MatchPhase::MatchOver { .. });

    commands.entity(root_ent).with_children(|bg| {
        bg.spawn((
            MaterialNode(ui_mats.add(modal_shell_material(AHTEN_SHELL, ACCENT_CLUB, 56.0))),
            Node {
                width: Val::Px(1140.0),
                max_height: Val::Px(790.0),
                padding: UiRect::new(Val::Px(24.0), Val::Px(24.0), Val::Px(12.0), Val::Px(20.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(12.0),
                ..default()
            },
        ))
        .with_children(|sheet| {
            // 1. Dark Obsidian Stadium Header
            sheet
                .spawn(Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(38.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(12.0),
                        ..default()
                    })
                    .with_children(|left| {
                        left.spawn((
                            Text::new(club.club_name.to_uppercase()),
                            txt(&fonts.display, 22.0),
                            TextColor(AHTEN_INK),
                        ));

                        for (icon_handle, chip_lbl, chip_col) in [
                            (
                                pixel_assets.goal_crest_icon.clone(),
                                format!("{}G", club.club_funds),
                                AHTEN_INK,
                            ),
                            (
                                pixel_assets.stamina_bolt_icon.clone(),
                                format!("{} TP", club.training_points),
                                if club.training_points > 0 { ACCENT_EMERALD } else { AHTEN_INK_SOFT },
                            ),
                            (
                                pixel_assets.cat_coach_icon.clone(),
                                format!("{} DRAFT", club.draft_picks_available),
                                if club.draft_picks_available > 0 { ACCENT_GOLD } else { AHTEN_INK_SOFT },
                            ),
                        ] {
                            left.spawn(Node {
                                padding: UiRect::axes(Val::Px(6.0), Val::Px(3.0)),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(5.0),
                                ..default()
                            })
                            .with_children(|chip| {
                                chip.spawn((
                                    ImageNode::new(icon_handle),
                                    Node {
                                        width: Val::Px(15.0),
                                        height: Val::Px(15.0),
                                        ..default()
                                    },
                                ));
                                chip.spawn((
                                    Text::new(chip_lbl),
                                    txt(&fonts.display, 12.0),
                                    TextColor(chip_col),
                                ));
                            });
                        }
                    });

                    hdr.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(8.0),
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|btns| {
                        if is_match_over {
                            btns.spawn((
                                Button,
                                MaterialNode(ui_mats.add(strike_btn_material(
                                    CTA_BG,
                                    ACCENT_GOLD,
                                    AHTEN_BORDER,
                                ))),
                                Node {
                                    padding: UiRect::new(
                                        Val::Px(16.0),
                                        Val::Px(18.0),
                                        Val::Px(6.0),
                                        Val::Px(8.0),
                                    ),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                UiHoverMat {
                                    base_fill: CTA_BG,
                                    hover_fill: ACCENT_GOLD,
                                    base_border: AHTEN_BORDER,
                                    hover_border: PAPER_BG,
                                },
                                NextMatchBtn,
                            ))
                            .with_child((
                                Text::new("NEXT MATCH"),
                                txt(&fonts.display, 14.0),
                                TextColor(CTA_TEXT),
                            ));
                        }

                        btns.spawn((
                            Button,
                            MaterialNode(ui_mats.add(strike_btn_material(
                                AHTEN_CARD,
                                ACCENT_CLUB,
                                AHTEN_BORDER,
                            ))),
                            Node {
                                padding: UiRect::new(
                                    Val::Px(16.0),
                                    Val::Px(18.0),
                                    Val::Px(6.0),
                                    Val::Px(8.0),
                                ),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            UiHoverMat {
                                base_fill: AHTEN_CARD,
                                hover_fill: ACCENT_CLUB,
                                base_border: AHTEN_BORDER,
                                hover_border: PAPER_BG,
                            },
                            CloseSetupBtn,
                        ))
                        .with_child((
                            Text::new("CLOSE"),
                            txt(&fonts.display, 13.0),
                            TextColor(AHTEN_INK),
                        ));
                    });
                });

            // 2. Skewed Dark Broadcast Tabs
            sheet
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(8.0),
                    padding: UiRect::top(Val::Px(6.0)),
                    ..default()
                })
                .with_children(|tabs| {
                    for tab in ClubHubTab::ALL {
                        let active = tab == active_tab;
                        let fill = if active { ACCENT_CLUB } else { AHTEN_SURFACE };
                        let border = if active { PAPER_BG } else { AHTEN_BORDER };
                        let accent = if active { ACCENT_GOLD } else { ACCENT_CLUB };
                        let tab_txt = match tab {
                            ClubHubTab::Training => "1. TRAINING",
                            ClubHubTab::DeckBuilder => "2. LOADOUTS",
                            ClubHubTab::Matchup => "3. MATCHUP",
                        };
                        tabs.spawn((
                            Button,
                            MaterialNode(ui_mats.add(strike_btn_material(fill, accent, border))),
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            UiHoverMat {
                                base_fill: fill,
                                hover_fill: if active { ACCENT_CLUB } else { AHTEN_CARD_HOVER },
                                base_border: border,
                                hover_border: ACCENT_CLUB,
                            },
                            ClubHubTabBtn(tab),
                        ))
                        .with_child((
                            Text::new(tab_txt),
                            txt(&fonts.display, 14.0),
                            TextColor(if active { PAPER_BG } else { AHTEN_INK_SOFT }),
                        ));
                    }
                });

            // 3. Active Tab Content
            match active_tab {
                ClubHubTab::Training => {
                    if let Some(banner_msg) = &match_res.last_training_banner {
                        sheet
                            .spawn((
                                MaterialNode(ui_mats.add(sub_panel_material(
                                    Color::srgb(0.07, 0.19, 0.16),
                                    ACCENT_EMERALD,
                                    AHTEN_BORDER,
                                    4.0,
                                ))),
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::new(
                                        Val::Px(14.0),
                                        Val::Px(14.0),
                                        Val::Px(6.0),
                                        Val::Px(7.0),
                                    ),
                                    ..default()
                                },
                            ))
                            .with_child((
                                Text::new(banner_msg.clone()),
                                txt(&fonts.bold, 11.0),
                                TextColor(ACCENT_EMERALD),
                            ));
                    }

                    // Borderless Utility Pill Chips + Slanted Squad Bonding CTA
                    let can_train = club.training_points > 0;
                    sheet
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(AHTEN_SURFACE),
                        ))
                        .with_children(|bar| {
                            bar.spawn((
                                Text::new(format!("{} TP AVAILABLE", club.training_points)),
                                txt(&fonts.bold, 12.0),
                                TextColor(if can_train { ACCENT_EMERALD } else { AHTEN_INK_SOFT }),
                            ));

                            let b_fill = if can_train {
                                ACCENT_EMERALD
                            } else {
                                AHTEN_CARD
                            };
                            let b_border = if can_train { ACCENT_EMERALD } else { AHTEN_BORDER };
                            bar.spawn((
                                Button,
                                MaterialNode(ui_mats.add(strike_btn_material(
                                    b_fill,
                                    ACCENT_GOLD,
                                    b_border,
                                ))),
                                Node {
                                    padding: UiRect::new(
                                        Val::Px(14.0),
                                        Val::Px(18.0),
                                        Val::Px(5.0),
                                        Val::Px(7.0),
                                    ),
                                    ..default()
                                },
                                UiHoverMat {
                                    base_fill: b_fill,
                                    hover_fill: if can_train {
                                        ACCENT_GOLD
                                    } else {
                                        AHTEN_CARD
                                    },
                                    base_border: b_border,
                                    hover_border: PAPER_BG,
                                },
                                TrainBondingBtn,
                            ))
                            .with_child((
                                Text::new("SQUAD BONDING +3"),
                                txt(&fonts.bold, 11.0),
                                TextColor(if can_train { DARK_TEXT } else { AHTEN_INK_SOFT }),
                            ));
                        });

                    // 3 Carbon Striker Athlete Cards with Frame-Breaking HD Busts
                    sheet
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::top(Val::Px(10.0)),
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(14.0),
                            ..default()
                        })
                        .with_children(|cols| {
                            for role in RoleSlot::ALL {
                                let ps = &club.strikers[role.index()];
                                let st = ms.arena.striker(TeamSide::Player, role);
                                let derived = st.derived();
                                let s_accent = striker_accent_color(ps.id);
                                let sname = os_core::striker_template(ps.id).name.to_uppercase();
                                let xp_ratio =
                                    (ps.career_xp as f32 / ps.xp_for_next_level().max(1) as f32)
                                        .clamp(0.05, 1.0);

                                cols.spawn((
                                    MaterialNode(ui_mats.add(sub_panel_material(
                                        AHTEN_CARD,
                                        s_accent,
                                        AHTEN_BORDER,
                                        5.0,
                                    ))),
                                    Node {
                                        flex_grow: 1.0,
                                        flex_basis: Val::Px(0.0),
                                        padding: UiRect::new(
                                            Val::Px(16.0),
                                            Val::Px(14.0),
                                            Val::Px(10.0),
                                            Val::Px(12.0),
                                        ),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(10.0),
                                        ..default()
                                    },
                                ))
                                .with_children(|card| {
                                    // Unboxed Frame-Breaking Bust + Role Icon + LV Badge
                                    card.spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(10.0),
                                        ..default()
                                    })
                                    .with_children(|hdr| {
                                        hdr.spawn(Node {
                                            width: Val::Px(78.0),
                                            height: Val::Px(66.0),
                                            ..default()
                                        })
                                        .with_children(|pf| {
                                            pf.spawn((
                                                ImageNode::new(pixel_assets.striker_bust_hd(ps.id)),
                                                Node {
                                                    width: Val::Px(82.0),
                                                    height: Val::Px(82.0),
                                                    margin: UiRect::top(Val::Px(-18.0)),
                                                    ..default()
                                                },
                                            ));
                                            pf.spawn((
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    left: Val::Px(-4.0),
                                                    top: Val::Px(-4.0),
                                                    width: Val::Px(20.0),
                                                    height: Val::Px(20.0),
                                                    justify_content: JustifyContent::Center,
                                                    align_items: AlignItems::Center,
                                                    ..default()
                                                },
                                                BackgroundColor(AHTEN_SHELL),
                                            ))
                                            .with_child((
                                                ImageNode::new(pixel_assets.role_icon(role)),
                                                Node {
                                                    width: Val::Px(16.0),
                                                    height: Val::Px(16.0),
                                                    ..default()
                                                },
                                            ));
                                            pf.spawn((
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    right: Val::Px(-4.0),
                                                    bottom: Val::Px(-4.0),
                                                    padding: UiRect::axes(Val::Px(6.0), Val::Px(1.5)),
                                                    ..default()
                                                },
                                                BackgroundColor(ACCENT_GOLD),
                                            ))
                                            .with_child((
                                                Text::new(format!("LV {}", ps.level)),
                                                txt(&fonts.bold, 9.5),
                                                TextColor(DARK_TEXT),
                                            ));
                                        });

                                        hdr.spawn(Node {
                                            flex_grow: 1.0,
                                            flex_direction: FlexDirection::Column,
                                            row_gap: Val::Px(4.0),
                                            ..default()
                                        })
                                        .with_children(|meta| {
                                            meta.spawn((
                                                Text::new(sname),
                                                txt(&fonts.display, 21.0),
                                                TextColor(AHTEN_INK),
                                            ));
                                            meta.spawn((
                                                MaterialNode(ui_mats.add(stat_gauge_material(
                                                    ACCENT_GOLD,
                                                    1.0,
                                                    xp_ratio,
                                                ))),
                                                Node {
                                                    width: Val::Percent(100.0),
                                                    height: Val::Px(6.5),
                                                    ..default()
                                                },
                                            ));
                                            meta.spawn((
                                                Text::new(format!(
                                                    "{}/{} XP",
                                                    ps.career_xp,
                                                    ps.xp_for_next_level()
                                                )),
                                                txt(&fonts.bold, 9.5),
                                                TextColor(AHTEN_INK_SOFT),
                                            ));
                                        });
                                    });

                                    // 5 Clean Unified Cyan Stat Rows with Smooth Bars & [+] Drill Buttons
                                    let stat_rows = [
                                        ("PWR", ps.stats.power, pixel_assets.stat_pwr_icon.clone(), TrainingActivity::PowerTraining),
                                        ("SPD", ps.stats.speed, pixel_assets.stat_spd_icon.clone(), TrainingActivity::SpeedWork),
                                        ("RES", ps.stats.resilience, pixel_assets.stat_res_icon.clone(), TrainingActivity::ResilienceConditioning),
                                        ("END", ps.stats.endurance, pixel_assets.stat_end_icon.clone(), TrainingActivity::EnduranceDrills),
                                        ("WIT", ps.stats.wit, pixel_assets.stat_wit_icon.clone(), TrainingActivity::WitFilmStudy),
                                    ];

                                    card.spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(7.0),
                                        padding: UiRect::vertical(Val::Px(2.0)),
                                        ..default()
                                    })
                                    .with_children(|stats_col| {
                                        for (label, val, icon_handle, act) in stat_rows {
                                            let grade = stat_grade(val);
                                            let g_col = grade_color(grade);
                                            let ratio = (val / 115.0).clamp(0.08, 1.0);
                                            let plus_bg = if can_train { ACCENT_CLUB } else { AHTEN_SHELL };

                                            stats_col
                                                .spawn(Node {
                                                    width: Val::Percent(100.0),
                                                    flex_direction: FlexDirection::Row,
                                                    align_items: AlignItems::Center,
                                                    column_gap: Val::Px(7.0),
                                                    ..default()
                                                })
                                                .with_children(|row| {
                                                    row.spawn((
                                                        ImageNode::new(icon_handle),
                                                        Node {
                                                            width: Val::Px(19.0),
                                                            height: Val::Px(19.0),
                                                            ..default()
                                                        },
                                                    ));
                                                    row.spawn((
                                                        Text::new(format!("{} {:.0}", label, val)),
                                                        txt(&fonts.bold, 12.0),
                                                        TextColor(AHTEN_INK),
                                                        Node {
                                                            width: Val::Px(54.0),
                                                            ..default()
                                                        },
                                                    ));
                                                    row.spawn((
                                                        Text::new(grade),
                                                        txt(&fonts.display, 12.5),
                                                        TextColor(g_col),
                                                        Node {
                                                            width: Val::Px(20.0),
                                                            ..default()
                                                        },
                                                    ));
                                                    row.spawn((
                                                        MaterialNode(ui_mats.add(stat_gauge_material(
                                                            ACCENT_CLUB, 1.0, ratio,
                                                        ))),
                                                        Node {
                                                            flex_grow: 1.0,
                                                            height: Val::Px(8.0),
                                                            ..default()
                                                        },
                                                    ));
                                                    row.spawn((
                                                        Button,
                                                        Node {
                                                            width: Val::Px(26.0),
                                                            height: Val::Px(20.0),
                                                            justify_content: JustifyContent::Center,
                                                            align_items: AlignItems::Center,
                                                            ..default()
                                                        },
                                                        BackgroundColor(plus_bg),
                                                        UiHoverColors {
                                                            base_bg: plus_bg,
                                                            hover_bg: if can_train { ACCENT_GOLD } else { AHTEN_SHELL },
                                                            base_border: Color::NONE,
                                                            hover_border: Color::NONE,
                                                        },
                                                        TrainStrikerBtn {
                                                            slot: role,
                                                            activity: act,
                                                        },
                                                    ))
                                                    .with_child((
                                                        Text::new("+"),
                                                        txt(&fonts.display, 13.0),
                                                        TextColor(if can_train { DARK_TEXT } else { AHTEN_INK_SOFT }),
                                                    ));
                                                });
                                        }
                                    });

                                    // Clean Left-Accented Derived / Hover Preview Strip
                                    let hovered_act = match_res
                                        .hovered_drill
                                        .filter(|(s_slot, _)| *s_slot == role)
                                        .map(|(_, act)| act);
                                    let (readout_str, readout_col, strip_accent) =
                                        if let Some(act) = hovered_act {
                                            let (msg, accent) = drill_hover_preview_text(ps, act);
                                            (msg, accent, accent)
                                        } else {
                                            (
                                                format!(
                                                    "{:.0} SHOT · {:.0} SPD · {:.0} STAG · {:.2}S",
                                                    derived.core_hit_speed,
                                                    derived.move_speed,
                                                    derived.max_stagger,
                                                    derived.lead_prediction_secs,
                                                ),
                                                AHTEN_INK_SOFT,
                                                s_accent,
                                            )
                                        };
                                    card.spawn((
                                        Node {
                                            width: Val::Percent(100.0),
                                            padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                                            border: UiRect::left(Val::Px(3.0)),
                                            ..default()
                                        },
                                        BackgroundColor(AHTEN_SURFACE),
                                        BorderColor(strip_accent),
                                    ))
                                    .with_child((
                                        Text::new(readout_str),
                                        txt(&fonts.bold, 10.0),
                                        TextColor(readout_col),
                                    ));

                                    // Traits & Awakenings Pills (only when non-empty)
                                    if !ps.traits.is_empty() || !ps.awakenings.is_empty() {
                                        card.spawn(Node {
                                            width: Val::Percent(100.0),
                                            flex_direction: FlexDirection::Row,
                                            flex_wrap: FlexWrap::Wrap,
                                            align_items: AlignItems::Center,
                                            column_gap: Val::Px(4.0),
                                            row_gap: Val::Px(3.0),
                                            ..default()
                                        })
                                        .with_children(|tags| {
                                            for &tr in &ps.traits {
                                                tags.spawn((
                                                    Node {
                                                        padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)),
                                                        border: UiRect::all(Val::Px(1.0)),
                                                        ..default()
                                                    },
                                                    BackgroundColor(AHTEN_SURFACE),
                                                    BorderColor(ACCENT_VIOLET),
                                                ))
                                                .with_child((
                                                    Text::new(tr.name().to_uppercase()),
                                                    txt(&fonts.bold, 9.0),
                                                    TextColor(ACCENT_VIOLET),
                                                ));
                                            }
                                            for &aw in &ps.awakenings {
                                                tags.spawn((
                                                    Node {
                                                        padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)),
                                                        border: UiRect::all(Val::Px(1.0)),
                                                        ..default()
                                                    },
                                                    BackgroundColor(ACCENT_GOLD),
                                                    BorderColor(AHTEN_SHELL),
                                                ))
                                                .with_child((
                                                    Text::new(awakening_def(aw).name.to_uppercase()),
                                                    txt(&fonts.bold, 9.0),
                                                    TextColor(DARK_TEXT),
                                                ));
                                            }
                                        });
                                    }
                                });
                            }
                        });
                }

                ClubHubTab::DeckBuilder => {
                    let sel_slot = match_res.deck_builder_slot;
                    let ps = &club.strikers[sel_slot.index()];
                    let arena_st = ms.arena.striker(TeamSide::Player, sel_slot);
                    let available = ps.all_available_deck_cards();

                    sheet
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        })
                        .with_children(|sbar| {
                            sbar.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                column_gap: Val::Px(8.0),
                                ..default()
                            })
                            .with_children(|srow| {
                                for role in RoleSlot::ALL {
                                    let s = &club.strikers[role.index()];
                                    let active = role == sel_slot;
                                    let s_accent = striker_accent_color(s.id);
                                    let base_bg = if active { AHTEN_CARD } else { AHTEN_SURFACE };
                                    let base_bd = if active { ACCENT_CLUB } else { s_accent };
                                    srow.spawn((
                                        Button,
                                        Node {
                                            padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            column_gap: Val::Px(8.0),
                                            border: UiRect::bottom(Val::Px(2.5)),
                                            ..default()
                                        },
                                        BackgroundColor(base_bg),
                                        BorderColor(base_bd),
                                        UiHoverColors {
                                            base_bg,
                                            hover_bg: AHTEN_CARD_HOVER,
                                            base_border: base_bd,
                                            hover_border: ACCENT_CLUB,
                                        },
                                        DeckSelectSlotBtn(role),
                                    ))
                                    .with_children(|sb| {
                                        sb.spawn((
                                            ImageNode::new(pixel_assets.striker_bust_hd(s.id)),
                                            Node {
                                                width: Val::Px(38.0),
                                                height: Val::Px(38.0),
                                                margin: UiRect::top(Val::Px(-6.0)),
                                                ..default()
                                            },
                                        ));
                                        let sname = os_core::striker_template(s.id).name;
                                        sb.spawn((
                                            Text::new(format!(
                                                "{}  {}/10",
                                                sname.to_uppercase(),
                                                s.deck.len()
                                            )),
                                            txt(&fonts.display, 13.5),
                                            TextColor(if active { ACCENT_CLUB } else { AHTEN_INK }),
                                        ));
                                    });
                                }
                            });

                            sbar.spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)),
                                    ..default()
                                },
                                BackgroundColor(AHTEN_SURFACE),
                            ))
                            .with_child((
                                Text::new(format!("{}/10 · MIN 5 · MAX 2/MOVE", ps.deck.len())),
                                txt(&fonts.bold, 10.5),
                                TextColor(AHTEN_INK_SOFT),
                            ));
                        });

                    sheet
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(460.0),
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(12.0),
                            ..default()
                        })
                        .with_children(|cols| {
                            // Left: Equipped Loadout
                            cols.spawn((
                                Node {
                                    flex_grow: 1.0,
                                    flex_basis: Val::Px(0.0),
                                    padding: UiRect::all(Val::Px(12.0)),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(6.0),
                                    overflow: Overflow::scroll_y(),
                                    ..default()
                                },
                                BackgroundColor(AHTEN_SURFACE),
                            ))
                            .with_children(|left| {
                                left.spawn((
                                    Text::new("EQUIPPED"),
                                    txt(&fonts.display, 12.5),
                                    TextColor(ACCENT_CLUB),
                                ));

                                for (idx, &cid) in ps.deck.iter().enumerate() {
                                    let def = card_def(cid, CardOwner::Striker(sel_slot));
                                    let cat_col = category_accent(def.category);
                                    let can_rem = ps.deck.len() > 5;
                                    left.spawn((
                                        Node {
                                            width: Val::Percent(100.0),
                                            padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                                            flex_direction: FlexDirection::Row,
                                            justify_content: JustifyContent::SpaceBetween,
                                            align_items: AlignItems::Center,
                                            column_gap: Val::Px(8.0),
                                            border: UiRect::left(Val::Px(3.5)),
                                            ..default()
                                        },
                                        BackgroundColor(AHTEN_CARD),
                                        BorderColor(cat_col),
                                    ))
                                    .with_children(|row| {
                                        row.spawn((
                                            ImageNode::new(pixel_assets.card_category_icon(
                                                def.category,
                                                false,
                                            )),
                                            Node {
                                                width: Val::Px(26.0),
                                                height: Val::Px(26.0),
                                                ..default()
                                            },
                                        ));

                                        row.spawn(Node {
                                            flex_grow: 1.0,
                                            flex_shrink: 1.0,
                                            flex_direction: FlexDirection::Column,
                                            row_gap: Val::Px(2.0),
                                            ..default()
                                        })
                                        .with_children(|info| {
                                            info.spawn((
                                                Text::new(def.name.to_uppercase()),
                                                txt(&fonts.bold, 11.5),
                                                TextColor(AHTEN_INK),
                                            ));
                                            info.spawn((
                                                Text::new(clean_card_summary(&def, Some(arena_st))),
                                                txt(&fonts.regular, 10.0),
                                                TextColor(AHTEN_INK_SOFT),
                                            ));
                                        });

                                        row.spawn(Node {
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            column_gap: Val::Px(3.0),
                                            ..default()
                                        })
                                        .with_children(|cost| {
                                            cost.spawn((
                                                ImageNode::new(pixel_assets.stamina_bolt_icon.clone()),
                                                Node {
                                                    width: Val::Px(13.0),
                                                    height: Val::Px(13.0),
                                                    ..default()
                                                },
                                            ));
                                            cost.spawn((
                                                Text::new(format!("{:.0}", def.stamina_cost)),
                                                txt(&fonts.bold, 11.0),
                                                TextColor(ACCENT_EMERALD),
                                            ));
                                        });

                                        let rem_bg = if can_rem {
                                            ACCENT_RIVAL
                                        } else {
                                            AHTEN_SURFACE
                                        };
                                        row.spawn((
                                            Button,
                                            Node {
                                                width: Val::Px(26.0),
                                                height: Val::Px(24.0),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                border: UiRect::all(Val::Px(1.0)),
                                                ..default()
                                            },
                                            BackgroundColor(rem_bg),
                                            BorderColor(AHTEN_BORDER),
                                            UiHoverColors {
                                                base_bg: rem_bg,
                                                hover_bg: if can_rem {
                                                    ACCENT_GOLD
                                                } else {
                                                    AHTEN_SURFACE
                                                },
                                                base_border: AHTEN_BORDER,
                                                hover_border: PAPER_BG,
                                            },
                                            DeckRemoveCardBtn {
                                                slot: sel_slot,
                                                card_idx: idx,
                                            },
                                        ))
                                        .with_child((
                                            Text::new("-"),
                                            txt(&fonts.display, 13.0),
                                            TextColor(if can_rem {
                                                PAPER_BG
                                            } else {
                                                AHTEN_INK_SOFT
                                            }),
                                        ));
                                    });
                                }
                            });

                            // Right: Unlocked Move Pool
                            cols.spawn((
                                Node {
                                    flex_grow: 1.0,
                                    flex_basis: Val::Px(0.0),
                                    padding: UiRect::all(Val::Px(12.0)),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(6.0),
                                    overflow: Overflow::scroll_y(),
                                    ..default()
                                },
                                BackgroundColor(AHTEN_SURFACE),
                            ))
                            .with_children(|right| {
                                right.spawn((
                                    Text::new("MOVE POOL"),
                                    txt(&fonts.display, 12.5),
                                    TextColor(ACCENT_GOLD),
                                ));

                                for &cid in &available {
                                    let def = card_def(cid, CardOwner::Striker(sel_slot));
                                    let cat_col = category_accent(def.category);
                                    let copies = ps.deck.iter().filter(|&&c| c == cid).count();
                                    let can_add = ps.deck.len() < 14 && copies < 4;
                                    right
                                        .spawn((
                                            Node {
                                                width: Val::Percent(100.0),
                                                padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                                                flex_direction: FlexDirection::Row,
                                                justify_content: JustifyContent::SpaceBetween,
                                                align_items: AlignItems::Center,
                                                column_gap: Val::Px(8.0),
                                                border: UiRect::left(Val::Px(3.5)),
                                                ..default()
                                            },
                                            BackgroundColor(AHTEN_CARD),
                                            BorderColor(cat_col),
                                        ))
                                        .with_children(|row| {
                                            row.spawn((
                                                ImageNode::new(pixel_assets.card_category_icon(
                                                    def.category,
                                                    false,
                                                )),
                                                Node {
                                                    width: Val::Px(26.0),
                                                    height: Val::Px(26.0),
                                                    ..default()
                                                },
                                            ));

                                            row.spawn(Node {
                                                flex_grow: 1.0,
                                                flex_shrink: 1.0,
                                                flex_direction: FlexDirection::Column,
                                                row_gap: Val::Px(2.0),
                                                ..default()
                                            })
                                            .with_children(|info| {
                                                info.spawn((
                                                    Text::new(def.name.to_uppercase()),
                                                    txt(&fonts.bold, 11.5),
                                                    TextColor(AHTEN_INK),
                                                ));
                                                info.spawn((
                                                    Text::new(clean_card_summary(
                                                        &def,
                                                        Some(arena_st),
                                                    )),
                                                    txt(&fonts.regular, 10.0),
                                                    TextColor(AHTEN_INK_SOFT),
                                                ));
                                            });

                                            // Visual Stamina Cost + Copy Pips
                                            row.spawn(Node {
                                                flex_direction: FlexDirection::Row,
                                                align_items: AlignItems::Center,
                                                column_gap: Val::Px(8.0),
                                                ..default()
                                            })
                                            .with_children(|meta| {
                                                meta.spawn(Node {
                                                    flex_direction: FlexDirection::Row,
                                                    align_items: AlignItems::Center,
                                                    column_gap: Val::Px(2.0),
                                                    ..default()
                                                })
                                                .with_children(|cost| {
                                                    cost.spawn((
                                                        ImageNode::new(
                                                            pixel_assets.stamina_bolt_icon.clone(),
                                                        ),
                                                        Node {
                                                            width: Val::Px(13.0),
                                                            height: Val::Px(13.0),
                                                            ..default()
                                                        },
                                                    ));
                                                    cost.spawn((
                                                        Text::new(format!(
                                                            "{:.0}",
                                                            def.stamina_cost
                                                        )),
                                                        txt(&fonts.bold, 11.0),
                                                        TextColor(ACCENT_EMERALD),
                                                    ));
                                                });

                                                meta.spawn(Node {
                                                    flex_direction: FlexDirection::Row,
                                                    column_gap: Val::Px(3.0),
                                                    ..default()
                                                })
                                                .with_children(|pips| {
                                                    for pi in 0..4 {
                                                        pips.spawn((
                                                            Node {
                                                                width: Val::Px(7.0),
                                                                height: Val::Px(7.0),
                                                                border: UiRect::all(Val::Px(1.0)),
                                                                ..default()
                                                            },
                                                            BackgroundColor(if pi < copies {
                                                                ACCENT_CLUB
                                                            } else {
                                                                AHTEN_SHELL
                                                            }),
                                                            BorderColor(AHTEN_BORDER),
                                                        ));
                                                    }
                                                });
                                            });

                                            let add_bg = if can_add {
                                                ACCENT_CLUB
                                            } else {
                                                AHTEN_SURFACE
                                            };
                                            row.spawn((
                                                Button,
                                                Node {
                                                    width: Val::Px(28.0),
                                                    height: Val::Px(24.0),
                                                    justify_content: JustifyContent::Center,
                                                    align_items: AlignItems::Center,
                                                    border: UiRect::all(Val::Px(1.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(add_bg),
                                                BorderColor(AHTEN_BORDER),
                                                UiHoverColors {
                                                    base_bg: add_bg,
                                                    hover_bg: if can_add {
                                                        ACCENT_GOLD
                                                    } else {
                                                        AHTEN_SURFACE
                                                    },
                                                    base_border: AHTEN_BORDER,
                                                    hover_border: PAPER_BG,
                                                },
                                                DeckAddCardBtn {
                                                    slot: sel_slot,
                                                    card_id: cid,
                                                },
                                            ))
                                            .with_child((
                                                Text::new("+"),
                                                txt(&fonts.display, 14.0),
                                                TextColor(if can_add {
                                                    PAPER_BG
                                                } else {
                                                    AHTEN_INK_SOFT
                                                }),
                                            ));
                                        });
                                }
                            });
                        });
                }

                ClubHubTab::Matchup => {
                    sheet
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(16.0),
                            padding: UiRect::top(Val::Px(4.0)),
                            ..default()
                        })
                        .with_children(|cols| {
                            for (team, heading, accent) in [
                                (TeamSide::Player, format!("HOME · {}", club.club_name.to_uppercase()), ACCENT_CLUB),
                                (TeamSide::Opponent, "RIVAL · CLARION".to_string(), ACCENT_RIVAL),
                            ] {
                                cols.spawn(Node {
                                    flex_grow: 1.0,
                                    flex_basis: Val::Px(0.0),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(9.0),
                                    ..default()
                                })
                                .with_children(|col| {
                                    col.spawn((
                                        Node {
                                            padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                                            ..default()
                                        },
                                        BackgroundColor(accent),
                                    ))
                                    .with_child((
                                        Text::new(heading),
                                        txt(&fonts.display, 14.0),
                                        TextColor(PAPER_BG),
                                    ));

                                    for role in RoleSlot::ALL {
                                        let st = ms.arena.striker(team, role);
                                        let active_idx = match_res.archetype_index(st.id);
                                        let names = striker_archetype_names(st.id);
                                        let eff = st.effective_stats();
                                        let _s_accent = striker_accent_color(st.id);

                                        col.spawn((
                                            MaterialNode(ui_mats.add(sub_panel_material(
                                                AHTEN_CARD,
                                                accent,
                                                AHTEN_BORDER,
                                                4.0,
                                            ))),
                                            Node {
                                                width: Val::Percent(100.0),
                                                padding: UiRect::new(
                                                    Val::Px(14.0),
                                                    Val::Px(12.0),
                                                    Val::Px(9.0),
                                                    Val::Px(10.0),
                                                ),
                                                flex_direction: FlexDirection::Column,
                                                row_gap: Val::Px(7.0),
                                                ..default()
                                            },
                                        ))
                                        .with_children(|row_box| {
                                            row_box
                                                .spawn(Node {
                                                    flex_direction: FlexDirection::Row,
                                                    align_items: AlignItems::Center,
                                                    justify_content: JustifyContent::SpaceBetween,
                                                    ..default()
                                                })
                                                .with_children(|top| {
                                                    top.spawn(Node {
                                                        flex_direction: FlexDirection::Row,
                                                        align_items: AlignItems::Center,
                                                        column_gap: Val::Px(9.0),
                                                        ..default()
                                                    })
                                                    .with_children(|id_row| {
                                                        id_row.spawn((
                                                            ImageNode::new(
                                                                pixel_assets
                                                                    .striker_bust_hd(st.id),
                                                            ),
                                                            Node {
                                                                width: Val::Px(50.0),
                                                                height: Val::Px(50.0),
                                                                margin: UiRect::top(Val::Px(-6.0)),
                                                                ..default()
                                                            },
                                                        ));
                                                        id_row.spawn((
                                                            ImageNode::new(
                                                                pixel_assets.role_icon(role),
                                                            ),
                                                            Node {
                                                                width: Val::Px(18.0),
                                                                height: Val::Px(18.0),
                                                                ..default()
                                                            },
                                                        ));
                                                        id_row.spawn((
                                                            Text::new(st.name.to_uppercase()),
                                                            txt(&fonts.display, 16.5),
                                                            TextColor(AHTEN_INK),
                                                        ));
                                                    });

                                                    top.spawn((
                                                        Text::new(format!(
                                                            "PWR {} · SPD {} · RES {} · WIT {}",
                                                            stat_grade(eff.power),
                                                            stat_grade(eff.speed),
                                                            stat_grade(eff.resilience),
                                                            stat_grade(eff.wit),
                                                        )),
                                                        txt(&fonts.bold, 10.5),
                                                        TextColor(ACCENT_GOLD),
                                                    ));
                                                });

                                            row_box
                                                .spawn((
                                                    Node {
                                                        width: Val::Percent(100.0),
                                                        padding: UiRect::all(Val::Px(2.0)),
                                                        flex_direction: FlexDirection::Row,
                                                        column_gap: Val::Px(4.0),
                                                        ..default()
                                                    },
                                                    BackgroundColor(AHTEN_SURFACE),
                                                ))
                                                .with_children(|seg| {
                                                    for (idx, label) in names.iter().enumerate() {
                                                        let active = idx == active_idx;
                                                        let seg_bg = if active {
                                                            accent
                                                        } else {
                                                            AHTEN_CARD
                                                        };
                                                        seg.spawn((
                                                            Button,
                                                            Node {
                                                                flex_grow: 1.0,
                                                                flex_basis: Val::Px(0.0),
                                                                padding: UiRect::axes(
                                                                    Val::Px(5.0),
                                                                    Val::Px(5.0),
                                                                ),
                                                                justify_content:
                                                                    JustifyContent::Center,
                                                                align_items: AlignItems::Center,
                                                                ..default()
                                                            },
                                                            BackgroundColor(seg_bg),
                                                            UiHoverColors {
                                                                base_bg: seg_bg,
                                                                hover_bg: if active {
                                                                    accent
                                                                } else {
                                                                    AHTEN_CARD_HOVER
                                                                },
                                                                base_border: Color::NONE,
                                                                hover_border: Color::NONE,
                                                            },
                                                            SelectArchetypeBtn {
                                                                team,
                                                                role,
                                                                arch_idx: idx,
                                                            },
                                                        ))
                                                        .with_child((
                                                            Text::new(label.to_uppercase()),
                                                            txt(&fonts.bold, 10.5),
                                                            TextColor(if active {
                                                                PAPER_BG
                                                            } else {
                                                                AHTEN_INK_SOFT
                                                            }),
                                                        ));
                                                    }
                                                });
                                        });
                                    }
                                });
                            }
                        });

                    // Matchup Footer Bar
                    sheet
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::top(Val::Px(10.0)),
                                border: UiRect::top(Val::Px(1.5)),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BorderColor(AHTEN_BORDER),
                        ))
                        .with_children(|foot| {
                            foot.spawn((
                                Node {
                                    padding: UiRect::all(Val::Px(3.0)),
                                    flex_direction: FlexDirection::Row,
                                    column_gap: Val::Px(3.0),
                                    border: UiRect::all(Val::Px(1.5)),
                                    ..default()
                                },
                                BackgroundColor(AHTEN_SURFACE),
                                BorderColor(AHTEN_BORDER),
                            ))
                            .with_children(|sp_seg| {
                                for sp in SimSpeed::ALL {
                                    let active = sp == match_res.sim_speed;
                                    sp_seg
                                        .spawn((
                                            Button,
                                            Node {
                                                padding: UiRect::axes(Val::Px(11.0), Val::Px(5.0)),
                                                ..default()
                                            },
                                            BackgroundColor(if active {
                                                ACCENT_CLUB
                                            } else {
                                                Color::NONE
                                            }),
                                            SpeedBtn(sp),
                                        ))
                                        .with_child((
                                            Text::new(sp.label().to_uppercase()),
                                            txt(&fonts.bold, 11.0),
                                            TextColor(if active {
                                                PAPER_BG
                                            } else {
                                                AHTEN_INK_SOFT
                                            }),
                                        ));
                                }
                            });

                            foot.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                column_gap: Val::Px(8.0),
                                ..default()
                            })
                            .with_children(|btns| {
                                let awk_bg = if match_res.awakenings_enabled {
                                    ACCENT_VIOLET
                                } else {
                                    AHTEN_CARD
                                };
                                btns.spawn((
                                    Button,
                                    MaterialNode(ui_mats.add(strike_btn_material(
                                        awk_bg,
                                        ACCENT_GOLD,
                                        AHTEN_BORDER,
                                    ))),
                                    Node {
                                        padding: UiRect::new(
                                            Val::Px(14.0),
                                            Val::Px(18.0),
                                            Val::Px(6.0),
                                            Val::Px(8.0),
                                        ),
                                        ..default()
                                    },
                                    UiHoverMat {
                                        base_fill: awk_bg,
                                        hover_fill: ACCENT_GOLD,
                                        base_border: AHTEN_BORDER,
                                        hover_border: PAPER_BG,
                                    },
                                    ToggleAwakeningsBtn,
                                ))
                                .with_child((
                                    Text::new(if match_res.awakenings_enabled {
                                        "AWAKENINGS ON"
                                    } else {
                                        "AWAKENINGS OFF"
                                    }),
                                    txt(&fonts.bold, 11.0),
                                    TextColor(if match_res.awakenings_enabled {
                                        PAPER_BG
                                    } else {
                                        AHTEN_INK
                                    }),
                                ));

                                for (label, marker_kind) in [
                                    ("DRAFT CARD", 0_u8),
                                    ("SWAP SIDES", 1_u8),
                                    ("REMATCH", 2_u8),
                                ] {
                                    let mut ent = btns.spawn((
                                        Button,
                                        MaterialNode(ui_mats.add(strike_btn_material(
                                            AHTEN_CARD,
                                            ACCENT_CLUB,
                                            AHTEN_BORDER,
                                        ))),
                                        Node {
                                            padding: UiRect::new(
                                                Val::Px(14.0),
                                                Val::Px(18.0),
                                                Val::Px(6.0),
                                                Val::Px(8.0),
                                            ),
                                            ..default()
                                        },
                                        UiHoverMat {
                                            base_fill: AHTEN_CARD,
                                            hover_fill: ACCENT_CLUB,
                                            base_border: AHTEN_BORDER,
                                            hover_border: PAPER_BG,
                                        },
                                    ));
                                    match marker_kind {
                                        0 => {
                                            ent.insert(OpenDraftBtn);
                                        }
                                        1 => {
                                            ent.insert(SwapMatchupBtn);
                                        }
                                        _ => {
                                            ent.insert(RematchBtn);
                                        }
                                    }
                                    ent.with_child((
                                        Text::new(label),
                                        txt(&fonts.bold, 11.0),
                                        TextColor(AHTEN_INK),
                                    ));
                                }
                            });
                        });
                }
            }
        });
    });
}

pub fn sync_draft_modal(
    mut commands: Commands,
    mut match_res: ResMut<MatchResource>,
    fonts: Res<UiFonts>,
    pixel_assets: Res<PixelArtAssets>,
    mut ui_mats: ResMut<Assets<PersonaUiMaterial>>,
    mut modal_q: Query<(Entity, Option<&Children>, &mut Node), With<DraftModalRoot>>,
) {
    if !match_res.draft_dirty {
        return;
    }
    match_res.draft_dirty = false;

    let Ok((root_ent, children_opt, mut root_node)) = modal_q.get_single_mut() else {
        return;
    };
    if let Some(children) = children_opt {
        for &c in children.iter() {
            commands.entity(c).despawn_recursive();
        }
    }

    let Some(&prompt) = match_res.draft_queue.front() else {
        root_node.display = Display::None;
        return;
    };
    if !match_res.draft_open {
        root_node.display = Display::None;
        return;
    }
    root_node.display = Display::Flex;

    let prompt_slot = match prompt {
        DraftPrompt::Awakening { slot } | DraftPrompt::Card { slot } => slot,
    };
    let ps = &match_res.club.strikers[prompt_slot.index()];
    let arena_st = match_res.match_state.arena.striker(TeamSide::Player, prompt_slot);
    let portrait = pixel_assets.striker_bust_hd(ps.id);
    let _s_accent = striker_accent_color(ps.id);
    let queue_len = match_res.draft_queue.len();
    let header_col = match prompt {
        DraftPrompt::Awakening { .. } => ACCENT_VIOLET,
        DraftPrompt::Card { .. } => ACCENT_CLUB,
    };

    commands.entity(root_ent).with_children(|bg| {
        bg.spawn((
            MaterialNode(ui_mats.add(modal_shell_material(AHTEN_SHELL, header_col, 68.0))),
            Node {
                width: Val::Px(890.0),
                padding: UiRect::new(Val::Px(26.0), Val::Px(26.0), Val::Px(14.0), Val::Px(22.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(16.0),
                ..default()
            },
        ))
        .with_children(|panel| {
            panel
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(12.0),
                        ..default()
                    })
                    .with_children(|left| {
                        left.spawn((
                            ImageNode::new(portrait),
                            Node {
                                width: Val::Px(66.0),
                                height: Val::Px(66.0),
                                margin: UiRect::top(Val::Px(-12.0)),
                                ..default()
                            },
                        ));
                        let sname = os_core::striker_template(ps.id).name.to_uppercase();
                        let title = match prompt {
                            DraftPrompt::Awakening { .. } => format!("{} · AWAKENING", sname),
                            DraftPrompt::Card { .. } => format!("{} · MOVE DRAFT", sname),
                        };
                        left.spawn((
                            Text::new(title),
                            txt(&fonts.display, 21.0),
                            TextColor(AHTEN_INK),
                        ));
                    });

                    // Visual Draft Pick Pips
                    hdr.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(5.0),
                        ..default()
                    })
                    .with_children(|pips| {
                        for _ in 0..queue_len.min(6) {
                            pips.spawn((
                                Node {
                                    width: Val::Px(10.0),
                                    height: Val::Px(10.0),
                                    border: UiRect::all(Val::Px(1.5)),
                                    ..default()
                                },
                                BackgroundColor(ACCENT_GOLD),
                                BorderColor(AHTEN_SHELL),
                            ));
                        }
                    });
                });

            panel
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(16.0),
                    padding: UiRect::top(Val::Px(4.0)),
                    ..default()
                })
                .with_children(|row| match prompt {
                    DraftPrompt::Awakening { .. } => {
                        for (idx, &aid) in match_res.awakening_choices.iter().enumerate() {
                            let def = awakening_def(aid);
                            row.spawn((
                                Button,
                                ImageNode::new(pixel_assets.card_violet_plate.clone()),
                                Node {
                                    width: Val::Px(242.0),
                                    height: Val::Px(326.0),
                                    padding: UiRect::new(
                                        Val::Px(22.0),
                                        Val::Px(22.0),
                                        Val::Px(6.0),
                                        Val::Px(16.0),
                                    ),
                                    flex_direction: FlexDirection::Column,
                                    justify_content: JustifyContent::SpaceBetween,
                                    ..default()
                                },
                                UiHoverTint {
                                    base: Color::WHITE,
                                    hover: Color::srgb(1.12, 1.10, 1.04),
                                },
                                DraftChoiceBtn(idx),
                            ))
                            .with_children(|c| {
                                c.spawn(Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(22.0),
                                    align_items: AlignItems::Center,
                                    ..default()
                                })
                                .with_child((
                                    Text::new(def.badge.to_uppercase()),
                                    txt(&fonts.display, 10.0),
                                    TextColor(PAPER_BG),
                                ));

                                c.spawn(Node {
                                    width: Val::Percent(100.0),
                                    flex_grow: 1.0,
                                    padding: UiRect::vertical(Val::Px(14.0)),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::SpaceEvenly,
                                    ..default()
                                })
                                .with_children(|body| {
                                    body.spawn((
                                        ImageNode::new(pixel_assets.cat_coach_icon.clone()),
                                        Node {
                                            width: Val::Px(56.0),
                                            height: Val::Px(56.0),
                                            ..default()
                                        },
                                    ));
                                    body.spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(6.0),
                                        ..default()
                                    })
                                    .with_children(|mid| {
                                        mid.spawn((
                                            Text::new(def.name.to_uppercase()),
                                            txt(&fonts.display, 18.5),
                                            TextColor(AHTEN_INK),
                                        ));
                                        mid.spawn((
                                            Text::new(def.summary),
                                            txt(&fonts.regular, 11.5),
                                            TextColor(AHTEN_INK_SOFT),
                                        ));
                                    });
                                });

                                c.spawn(Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(28.0),
                                    align_items: AlignItems::Center,
                                    ..default()
                                })
                                .with_child((
                                    Text::new("AWAKENING"),
                                    txt(&fonts.display, 10.5),
                                    TextColor(ACCENT_GOLD),
                                ));
                            });
                        }
                    }
                    DraftPrompt::Card { slot } => {
                        let tiers = striker_unlock_tiers(ps.id);
                        for (idx, &cid) in match_res.card_choices.iter().enumerate() {
                            let def = card_def(cid, CardOwner::Striker(slot));
                            let tier = tiers
                                .iter()
                                .find(|(_, tc)| *tc == cid)
                                .map(|(lvl, _)| *lvl)
                                .unwrap_or(1);
                            let tags: Vec<&str> = def.tags.iter().take(2).map(|t| t.label()).collect();

                            row.spawn((
                                Button,
                                ImageNode::new(pixel_assets.card_cyan_plate.clone()),
                                Node {
                                    width: Val::Px(242.0),
                                    height: Val::Px(326.0),
                                    padding: UiRect::new(
                                        Val::Px(22.0),
                                        Val::Px(22.0),
                                        Val::Px(6.0),
                                        Val::Px(16.0),
                                    ),
                                    flex_direction: FlexDirection::Column,
                                    justify_content: JustifyContent::SpaceBetween,
                                    ..default()
                                },
                                UiHoverTint {
                                    base: Color::WHITE,
                                    hover: Color::srgb(1.12, 1.10, 1.04),
                                },
                                DraftChoiceBtn(idx),
                            ))
                            .with_children(|c| {
                                c.spawn(Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(22.0),
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::SpaceBetween,
                                    ..default()
                                })
                                .with_children(|hdr| {
                                    hdr.spawn((
                                        Text::new(tags.join(" · ").to_uppercase()),
                                        txt(&fonts.display, 9.5),
                                        TextColor(DARK_TEXT),
                                    ));
                                    hdr.spawn(Node {
                                        flex_direction: FlexDirection::Row,
                                        column_gap: Val::Px(3.0),
                                        ..default()
                                    })
                                    .with_children(|stars| {
                                        for _ in 0..tier.min(3) {
                                            stars.spawn((
                                                Node {
                                                    width: Val::Px(7.0),
                                                    height: Val::Px(7.0),
                                                    ..default()
                                                },
                                                BackgroundColor(ACCENT_GOLD),
                                            ));
                                        }
                                    });
                                });

                                c.spawn(Node {
                                    width: Val::Percent(100.0),
                                    flex_grow: 1.0,
                                    padding: UiRect::vertical(Val::Px(14.0)),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::SpaceEvenly,
                                    ..default()
                                })
                                .with_children(|body| {
                                    body.spawn((
                                        ImageNode::new(
                                            pixel_assets.card_category_icon(def.category, false),
                                        ),
                                        Node {
                                            width: Val::Px(56.0),
                                            height: Val::Px(56.0),
                                            ..default()
                                        },
                                    ));
                                    body.spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(6.0),
                                        ..default()
                                    })
                                    .with_children(|mid| {
                                        mid.spawn((
                                            Text::new(def.name.to_uppercase()),
                                            txt(&fonts.display, 18.5),
                                            TextColor(AHTEN_INK),
                                        ));
                                        mid.spawn((
                                            Text::new(clean_card_summary(&def, Some(arena_st))),
                                            txt(&fonts.regular, 11.5),
                                            TextColor(AHTEN_INK_SOFT),
                                        ));
                                    });
                                });

                                c.spawn(Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(28.0),
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::SpaceBetween,
                                    ..default()
                                })
                                .with_children(|bot| {
                                    bot.spawn(Node {
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(4.0),
                                        ..default()
                                    })
                                    .with_children(|cost| {
                                        cost.spawn((
                                            ImageNode::new(pixel_assets.stamina_bolt_icon.clone()),
                                            Node {
                                                width: Val::Px(14.0),
                                                height: Val::Px(14.0),
                                                ..default()
                                            },
                                        ));
                                        cost.spawn((
                                            Text::new(format!("{:.0}", def.stamina_cost)),
                                            txt(&fonts.display, 12.0),
                                            TextColor(ACCENT_EMERALD),
                                        ));
                                    });
                                    if def.draw_on_play > 0 {
                                        bot.spawn((
                                            Text::new(format!("+{} DRAW", def.draw_on_play)),
                                            txt(&fonts.display, 11.0),
                                            TextColor(ACCENT_CLUB),
                                        ));
                                    }
                                });
                            });
                        }
                    }
                });

            panel
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(12.0),
                    ..default()
                })
                .with_children(|acts| {
                    acts.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            AHTEN_CARD,
                            AHTEN_BORDER,
                            AHTEN_BORDER,
                        ))),
                        Node {
                            padding: UiRect::new(
                                Val::Px(18.0),
                                Val::Px(20.0),
                                Val::Px(6.0),
                                Val::Px(8.0),
                            ),
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: AHTEN_CARD,
                            hover_fill: AHTEN_CARD_HOVER,
                            base_border: AHTEN_BORDER,
                            hover_border: AHTEN_INK,
                        },
                        SkipDraftBtn,
                    ))
                    .with_child((
                        Text::new("SKIP"),
                        txt(&fonts.display, 14.0),
                        TextColor(AHTEN_INK_SOFT),
                    ));

                    acts.spawn((
                        Button,
                        MaterialNode(
                            ui_mats.add(strike_btn_material(CTA_BG, ACCENT_GOLD, AHTEN_BORDER)),
                        ),
                        Node {
                            padding: UiRect::new(
                                Val::Px(20.0),
                                Val::Px(22.0),
                                Val::Px(6.0),
                                Val::Px(8.0),
                            ),
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: CTA_BG,
                            hover_fill: ACCENT_GOLD,
                            base_border: AHTEN_BORDER,
                            hover_border: PAPER_BG,
                        },
                        CloseDraftBtn,
                    ))
                    .with_child((
                        Text::new("DONE"),
                        txt(&fonts.display, 14.0),
                        TextColor(CTA_TEXT),
                    ));
                });
        });
    });
}

fn mvp_score(st: &StrikerEntity) -> u32 {
    let c = &st.contribution;
    c.goals * 30
        + c.assists * 18
        + c.saves * 14
        + c.knockouts * 24
        + c.barriers_broken * 12
        + c.player_hits * 3
        + (c.damage_dealt / 120.0) as u32
        + c.core_strikes * 2
}

pub fn sync_scoreboard_modal(
    mut commands: Commands,
    mut match_res: ResMut<MatchResource>,
    fonts: Res<UiFonts>,
    pixel_assets: Res<PixelArtAssets>,
    mut ui_mats: ResMut<Assets<PersonaUiMaterial>>,
    mut modal_q: Query<(Entity, Option<&Children>, &mut Node), With<ScoreboardModalRoot>>,
) {
    if !match_res.scoreboard_dirty {
        return;
    }
    match_res.scoreboard_dirty = false;

    let Ok((root_ent, children_opt, mut root_node)) = modal_q.get_single_mut() else {
        return;
    };
    if let Some(children) = children_opt {
        for &c in children.iter() {
            commands.entity(c).despawn_recursive();
        }
    }
    if !match_res.scoreboard_open {
        root_node.display = Display::None;
        return;
    }
    root_node.display = Display::Flex;

    let ms = &match_res.match_state;
    let mvp_target = ms
        .arena
        .strikers
        .iter()
        .max_by_key(|s| mvp_score(s))
        .map(|s| (s.team, s.role, mvp_score(s)))
        .filter(|(_, _, sc)| *sc > 0);

    let phase_label = match &ms.phase {
        MatchPhase::CoachHuddle => "COACH HUDDLE".to_string(),
        MatchPhase::LivePoint { elapsed } => {
            if ms.arena.overtime_active {
                format!("OVERTIME · {:.0}S", elapsed)
            } else {
                format!("LIVE PLAY · {:.0}S", elapsed)
            }
        }
        MatchPhase::GoalCelebration { .. } => "GOAL CELEBRATION".to_string(),
        MatchPhase::MatchOver { winner } => {
            if *winner == TeamSide::Player {
                "FINAL · HOME VICTORY".to_string()
            } else {
                "FINAL · RIVAL VICTORY".to_string()
            }
        }
    };

    let max_dmg = ms
        .arena
        .strikers
        .iter()
        .map(|s| s.contribution.damage_dealt)
        .fold(400.0_f32, f32::max);

    commands.entity(root_ent).with_children(|bg| {
        bg.spawn((
            MaterialNode(ui_mats.add(modal_shell_material(AHTEN_SHELL, ACCENT_CLUB, 0.0))),
            Node {
                width: Val::Px(1080.0),
                padding: UiRect::new(Val::Px(26.0), Val::Px(26.0), Val::Px(18.0), Val::Px(24.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(18.0),
                ..default()
            },
        ))
        .with_children(|sheet| {
            // 1. Broadcast Versus Header (Team SSR vs Scorebug Plate vs Clarion + Close)
            sheet
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn(Node {
                        width: Val::Px(330.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(12.0),
                        ..default()
                    })
                    .with_children(|left| {
                        left.spawn((
                            Text::new(match_res.club.club_name.to_uppercase()),
                            txt(&fonts.display, 23.0),
                            TextColor(ACCENT_CLUB),
                        ));
                        left.spawn((
                            Text::new(phase_label),
                            txt(&fonts.bold, 11.5),
                            TextColor(ACCENT_GOLD),
                        ));
                    });

                    // Center Illustrated Scorebug
                    hdr.spawn((
                        ImageNode::new(pixel_assets.scorebug_plate.clone()),
                        Node {
                            width: Val::Px(300.0),
                            height: Val::Px(60.0),
                            padding: UiRect::axes(Val::Px(24.0), Val::Px(4.0)),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        },
                    ))
                    .with_children(|sc| {
                        sc.spawn((
                            Text::new(format!("{}", ms.arena.player_score)),
                            txt(&fonts.display, 27.0),
                            TextColor(PAPER_BG),
                        ));
                        sc.spawn((
                            Text::new("VS"),
                            txt(&fonts.display, 14.0),
                            TextColor(AHTEN_INK_SOFT),
                        ));
                        sc.spawn((
                            Text::new(format!("{}", ms.arena.opponent_score)),
                            txt(&fonts.display, 27.0),
                            TextColor(PAPER_BG),
                        ));
                    });

                    hdr.spawn(Node {
                        width: Val::Px(330.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::FlexEnd,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(14.0),
                        ..default()
                    })
                    .with_children(|right| {
                        right.spawn((
                            Text::new("CLARION"),
                            txt(&fonts.display, 23.0),
                            TextColor(ACCENT_RIVAL),
                        ));
                        right
                            .spawn((
                                Button,
                                MaterialNode(ui_mats.add(strike_btn_material(
                                    AHTEN_CARD,
                                    ACCENT_CLUB,
                                    AHTEN_BORDER,
                                ))),
                                Node {
                                    padding: UiRect::new(
                                        Val::Px(16.0),
                                        Val::Px(18.0),
                                        Val::Px(6.0),
                                        Val::Px(8.0),
                                    ),
                                    ..default()
                                },
                                UiHoverMat {
                                    base_fill: AHTEN_CARD,
                                    hover_fill: ACCENT_CLUB,
                                    base_border: AHTEN_BORDER,
                                    hover_border: PAPER_BG,
                                },
                                CloseScoreboardBtn,
                            ))
                            .with_child((
                                Text::new("CLOSE"),
                                txt(&fonts.display, 13.0),
                                TextColor(AHTEN_INK),
                            ));
                    });
                });

            // 2. 3v3 Split Head-to-Head Broadcast Cards (Zero Spreadsheet Grid)
            sheet
                .spawn(Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::top(Val::Px(8.0)),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(18.0),
                    ..default()
                })
                .with_children(|cols| {
                    for (team, accent) in [
                        (TeamSide::Player, ACCENT_CLUB),
                        (TeamSide::Opponent, ACCENT_RIVAL),
                    ] {
                        cols.spawn(Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(12.0),
                            ..default()
                        })
                        .with_children(|col| {
                            for role in RoleSlot::ALL {
                                let st = ms.arena.striker(team, role);
                                let c = &st.contribution;
                                let rating = mvp_score(st);
                                let is_mvp = mvp_target
                                    .is_some_and(|(mt, mr, _)| mt == team && mr == role);
                                let card_fill = if is_mvp {
                                    Color::srgb(0.135, 0.118, 0.072)
                                } else {
                                    AHTEN_CARD
                                };
                                let edge_accent = if is_mvp { ACCENT_GOLD } else { accent };
                                let dmg_ratio = (c.damage_dealt / max_dmg).clamp(0.03, 1.0);

                                col.spawn((
                                    MaterialNode(ui_mats.add(sub_panel_material(
                                        card_fill,
                                        edge_accent,
                                        AHTEN_BORDER,
                                        4.5,
                                    ))),
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Px(112.0),
                                        padding: UiRect::new(
                                            Val::Px(14.0),
                                            Val::Px(16.0),
                                            Val::Px(10.0),
                                            Val::Px(10.0),
                                        ),
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(14.0),
                                        ..default()
                                    },
                                ))
                                .with_children(|card| {
                                    // Unboxed Frame-Breaking Bust + Striker Name & MVP Crown
                                    card.spawn(Node {
                                        width: Val::Px(168.0),
                                        height: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(10.0),
                                        ..default()
                                    })
                                    .with_children(|id| {
                                        id.spawn((
                                            ImageNode::new(pixel_assets.striker_bust_hd(st.id)),
                                            Node {
                                                width: Val::Px(84.0),
                                                height: Val::Px(84.0),
                                                margin: UiRect::top(Val::Px(-12.0)),
                                                ..default()
                                            },
                                        ));
                                        id.spawn(Node {
                                            flex_direction: FlexDirection::Column,
                                            row_gap: Val::Px(3.0),
                                            ..default()
                                        })
                                        .with_children(|meta| {
                                            meta.spawn(Node {
                                                flex_direction: FlexDirection::Row,
                                                align_items: AlignItems::Center,
                                                column_gap: Val::Px(5.0),
                                                ..default()
                                            })
                                            .with_children(|rrow| {
                                                rrow.spawn((
                                                    ImageNode::new(pixel_assets.role_icon(role)),
                                                    Node {
                                                        width: Val::Px(14.0),
                                                        height: Val::Px(14.0),
                                                        ..default()
                                                    },
                                                ));
                                                if is_mvp {
                                                    rrow.spawn((
                                                        ImageNode::new(
                                                            pixel_assets.mvp_crown_icon.clone(),
                                                        ),
                                                        Node {
                                                            width: Val::Px(15.0),
                                                            height: Val::Px(15.0),
                                                            ..default()
                                                        },
                                                    ));
                                                    rrow.spawn((
                                                        Text::new("MVP"),
                                                        txt(&fonts.display, 10.5),
                                                        TextColor(ACCENT_GOLD),
                                                    ));
                                                }
                                            });
                                            meta.spawn((
                                                Text::new(st.name.to_uppercase()),
                                                txt(&fonts.display, 17.5),
                                                TextColor(AHTEN_INK),
                                            ));
                                        });
                                    });

                                    // Right Telemetry: Visual K/G/A Icon Pods + Smooth Impact Bar + Secondary Line
                                    card.spawn(Node {
                                        flex_grow: 1.0,
                                        height: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Column,
                                        justify_content: JustifyContent::SpaceBetween,
                                        ..default()
                                    })
                                    .with_children(|stats| {
                                        // Top Row: Goals / Assists / KOs + Match Score
                                        stats
                                            .spawn(Node {
                                                width: Val::Percent(100.0),
                                                flex_direction: FlexDirection::Row,
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::SpaceBetween,
                                                ..default()
                                            })
                                            .with_children(|top_row| {
                                                top_row
                                                    .spawn(Node {
                                                        flex_direction: FlexDirection::Row,
                                                        align_items: AlignItems::Center,
                                                        column_gap: Val::Px(18.0),
                                                        ..default()
                                                    })
                                                    .with_children(|pods| {
                                                        for (icon, val, active_col) in [
                                                            (
                                                                pixel_assets.goal_crest_icon.clone(),
                                                                c.goals,
                                                                ACCENT_CLUB,
                                                            ),
                                                            (
                                                                pixel_assets.cat_tempo_icon.clone(),
                                                                c.assists,
                                                                ACCENT_EMERALD,
                                                            ),
                                                            (
                                                                pixel_assets.ko_burst_icon.clone(),
                                                                c.knockouts,
                                                                ACCENT_RIVAL,
                                                            ),
                                                        ] {
                                                            pods.spawn(Node {
                                                                flex_direction: FlexDirection::Row,
                                                                align_items: AlignItems::Center,
                                                                column_gap: Val::Px(5.0),
                                                                ..default()
                                                            })
                                                            .with_children(|pod| {
                                                                pod.spawn((
                                                                    ImageNode::new(icon),
                                                                    Node {
                                                                        width: Val::Px(19.0),
                                                                        height: Val::Px(19.0),
                                                                        ..default()
                                                                    },
                                                                ));
                                                                pod.spawn((
                                                                    Text::new(format!("{}", val)),
                                                                    txt(&fonts.display, 20.0),
                                                                    TextColor(if val > 0 {
                                                                        active_col
                                                                    } else {
                                                                        AHTEN_INK_SOFT
                                                                            .with_alpha(0.55)
                                                                    }),
                                                                ));
                                                            });
                                                        }
                                                    });

                                                top_row.spawn((
                                                    Text::new(format!("{}", rating)),
                                                    txt(&fonts.display, 21.0),
                                                    TextColor(if is_mvp {
                                                        ACCENT_GOLD
                                                    } else {
                                                        AHTEN_INK
                                                    }),
                                                ));
                                            });

                                        // Smooth Damage Impact Gauge
                                        stats.spawn((
                                            MaterialNode(ui_mats.add(stat_gauge_material(
                                                edge_accent,
                                                1.0,
                                                dmg_ratio,
                                            ))),
                                            Node {
                                                width: Val::Percent(100.0),
                                                height: Val::Px(6.0),
                                                ..default()
                                            },
                                        ));

                                        // Bottom Secondary Line
                                        stats
                                            .spawn(Node {
                                                width: Val::Percent(100.0),
                                                flex_direction: FlexDirection::Row,
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::SpaceBetween,
                                                ..default()
                                            })
                                            .with_children(|sec| {
                                                for (lbl, v_nonzero) in [
                                                    (
                                                        format!("{:.0} DMG", c.damage_dealt),
                                                        c.damage_dealt > 0.0,
                                                    ),
                                                    (format!("{} SAVES", c.saves), c.saves > 0),
                                                    (
                                                        format!("{} HITS", c.core_strikes),
                                                        c.core_strikes > 0,
                                                    ),
                                                    (
                                                        format!("{} GATES", c.barriers_broken),
                                                        c.barriers_broken > 0,
                                                    ),
                                                ] {
                                                    sec.spawn((
                                                        Text::new(lbl),
                                                        txt(&fonts.bold, 10.5),
                                                        TextColor(if v_nonzero {
                                                            AHTEN_INK
                                                        } else {
                                                            AHTEN_INK_SOFT.with_alpha(0.55)
                                                        }),
                                                    ));
                                                }
                                            });
                                    });
                                });
                            }
                        });
                    }
                });
        });
    });
}
