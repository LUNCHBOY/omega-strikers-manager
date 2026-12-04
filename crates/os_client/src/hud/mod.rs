pub mod club_hub;
pub mod layout;
pub mod match_hud;
pub mod modals;

pub use club_hub::sync_setup_modal;
pub use layout::setup_hud;
#[allow(unused_imports)]
pub(super) use match_hud::clean_card_summary;
pub use match_hud::{
    sync_ceremony_overlays, sync_hud_feed_and_hand, sync_hud_roster, sync_hud_topbar,
};
pub use modals::{sync_draft_modal, sync_scoreboard_modal};

#[allow(unused_imports)]
use bevy::prelude::*;
#[allow(unused_imports)]
use os_core::{
    awakening_def, card_def, stat_grade, striker_archetype_names, striker_unlock_tiers,
    CardCategory, CardDef, CardId, CardOwner, CoachEmote, CoachRelicId, FocusOrder, MatchPhase,
    MoveTarget, RoleSlot, RunOutcome, StatusKind, StrikerEntity, TeamSide, TrainingActivity,
    PAIR_BOND_LV1_XP, PAIR_BOND_LV2_XP, PAIR_BOND_LV3_XP,
};

#[allow(unused_imports)]
use crate::interactions::{UiHoverColors, UiHoverMat, UiHoverTint};
use crate::pixel_art::PixelArtAssets;
use crate::state::{ClubHubTab, DraftPrompt, MatchResource, SimSpeed};
#[allow(unused_imports)]
use crate::theme::{
    txt, UiFonts, ACCENT_CLUB, ACCENT_EMERALD, ACCENT_GOLD, ACCENT_RIVAL, ACCENT_VIOLET,
    AHTEN_BORDER, AHTEN_CARD, AHTEN_CARD_HOVER, AHTEN_INK, AHTEN_INK_SOFT, AHTEN_SHELL,
    AHTEN_SURFACE, AHTEN_TRACK, COL_END, COL_PWR, COL_RES, COL_SPD, COL_WIT, CTA_BG, CTA_TEXT,
    PAPER_BG, TEXT_PRIMARY,
};
#[allow(unused_imports)]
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
pub struct ToggleCoachGenderBtn;

#[derive(Component, Clone, Copy)]
pub struct CoachEmoteBtn(pub CoachEmote);

#[derive(Component)]
pub struct ArenaPlayspacePane;

#[derive(Component)]
pub struct CoachPortraitImg;

#[derive(Component)]
pub struct CoachGenderBadgeText;

#[derive(Component)]
pub struct CoachRelicsBadgeText;

#[derive(Component)]
pub struct CoachStatusText;

#[derive(Component)]
pub struct ActiveTacticsBanner;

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

#[derive(Component, Clone, Copy)]
pub struct SwapRoleSlotBtn {
    pub team: TeamSide,
    pub from_slot: RoleSlot,
    pub to_slot: RoleSlot,
}

#[derive(Component, Clone, Copy)]
pub struct CycleSlotStrikerBtn {
    pub team: TeamSide,
    pub slot: RoleSlot,
    pub delta: i32,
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
pub struct RerollDraftBtn;

#[derive(Component)]
pub struct SelectScheduleCardBtn(pub usize);

#[derive(Component, Clone, Copy)]
pub struct SelectScheduleTargetBtn {
    pub slot_index: usize,
    pub role: RoleSlot,
}

#[derive(Component)]
pub struct PlayScheduleCardBtn(pub usize);

#[derive(Component, Clone, Copy)]
pub struct CycleWeek1StarterBtn {
    pub slot: RoleSlot,
}

#[derive(Component)]
pub struct BuyShopRelicBtn(pub usize);

#[derive(Component)]
pub struct BuyShopCoachCardBtn(pub usize);

#[derive(Component)]
pub struct ShopSelectSlotBtn(pub RoleSlot);

#[derive(Component)]
pub struct BuyShopUpgradeCardBtn(pub CardId);

#[derive(Component)]
pub struct BuyShopCutBasicBtn(pub CardId);

#[derive(Component)]
pub struct StartNewSeasonBtn;

#[derive(Component)]
pub struct ToggleExhibitionModeBtn;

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

