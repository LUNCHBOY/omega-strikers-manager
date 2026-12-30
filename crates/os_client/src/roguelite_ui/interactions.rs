use bevy::app::AppExit;
use bevy::prelude::*;
use os_core::{ClubEventTargetMode, RunOutcome, TeamSide};

use crate::editor::EditorState;
use crate::state::{AppScreen, MatchResource};

use super::{
    RlAdvancePostMatchBtn, RlBuyCoachCardBtn, RlBuyRelicBtn, RlClickStrikerPodBtn,
    RlCycleDraftStrikerBtn, RlCycleStarterCardBtn, RlDeckTabCoachBtn, RlDeckTabStrikerBtn,
    RlDismissTurnResultBtn,
    RlDraftPickBtn, RlDraftRerollBtn, RlDraftSkipBtn, RlEnterClubhouseBtn, RlGoPreMatchBtn,
    RlKickoffMatchBtn, RlNavBtn, RlPickTurnBonusCardBtn, RlPlayScheduleCardBtn,
    RlRerollTurnEventsBtn, RlReturnTitleBtn, RlSelectDraftStrikerBtn, RlSelectScheduleCardBtn,
    RlSelectScheduleTargetBtn, RlSelectStarterCardBtn, RlShopCutBasicBtn, RlShopSlotBtn,
    RlShopUpgradeCardBtn, RlSkipTurnBonusCardBtn, RlSummaryNewRunBtn, RlSummaryTitleBtn,
    RlSwapDraftRoleBtn, RlTitleContinueBtn, RlTitleExhibitionBtn, RlTitleMoveLabBtn,
    RlTitleNewRunBtn, RlTitleQuitBtn, RlToggleCoachGenderBtn, RlVsFocusOrderBtn,
};

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn handle_nav_and_title_actions(
    mut match_res: ResMut<MatchResource>,
    mut editor: ResMut<EditorState>,
    mut app_exit: EventWriter<AppExit>,
    career: Res<crate::career::Career>,
    new_run_q: Query<&Interaction, (Changed<Interaction>, With<RlTitleNewRunBtn>)>,
    cont_q: Query<&Interaction, (Changed<Interaction>, With<RlTitleContinueBtn>)>,
    exhib_q: Query<&Interaction, (Changed<Interaction>, With<RlTitleExhibitionBtn>)>,
    lab_q: Query<&Interaction, (Changed<Interaction>, With<RlTitleMoveLabBtn>)>,
    quit_q: Query<&Interaction, (Changed<Interaction>, With<RlTitleQuitBtn>)>,
    nav_q: Query<(&Interaction, &RlNavBtn), (Changed<Interaction>, With<Button>)>,
    ret_title_q: Query<&Interaction, (Changed<Interaction>, With<RlReturnTitleBtn>)>,
    gender_q: Query<&Interaction, (Changed<Interaction>, With<RlToggleCoachGenderBtn>)>,
) {
    for i in &new_run_q {
        if *i == Interaction::Pressed {
            editor.open = false;
            match_res.app_screen = AppScreen::CareerDesk;
            match_res.screen_dirty = true;
        }
    }
    for i in &cont_q {
        if *i == Interaction::Pressed {
            editor.open = false;
            career.resume(&mut match_res);
        }
    }
    for i in &exhib_q {
        if *i == Interaction::Pressed {
            editor.open = false;
            match_res.exit_to_exhibition_sandbox();
        }
    }
    for i in &lab_q {
        if *i == Interaction::Pressed {
            match_res.exit_to_exhibition_sandbox();
            editor.open = true;
        }
    }
    for i in &quit_q {
        if *i == Interaction::Pressed {
            app_exit.send(AppExit::Success);
        }
    }
    for (i, nav) in &nav_q {
        if *i == Interaction::Pressed {
            match_res.app_screen = nav.0;
            match_res.screen_dirty = true;
        }
    }
    for i in &ret_title_q {
        if *i == Interaction::Pressed {
            match_res.app_screen = AppScreen::TitleMenu;
            match_res.screen_dirty = true;
        }
    }
    for i in &gender_q {
        if *i == Interaction::Pressed {
            match_res.toggle_coach_gender();
            match_res.screen_dirty = true;
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn handle_clubhouse_and_shop_actions(
    mut match_res: ResMut<MatchResource>,
    mut draft_queries: ParamSet<(
        Query<(&Interaction, &RlCycleDraftStrikerBtn), (Changed<Interaction>, With<Button>)>,
        Query<(&Interaction, &RlSwapDraftRoleBtn), (Changed<Interaction>, With<Button>)>,
        Query<(&Interaction, &RlCycleStarterCardBtn), (Changed<Interaction>, With<Button>)>,
        Query<&Interaction, (Changed<Interaction>, With<RlEnterClubhouseBtn>)>,
        Query<(&Interaction, &RlSelectDraftStrikerBtn), (Changed<Interaction>, With<Button>)>,
        Query<(&Interaction, &RlSelectStarterCardBtn), (Changed<Interaction>, With<Button>)>,
        Query<&Interaction, (Changed<Interaction>, With<RlDismissTurnResultBtn>)>,
    )>,
    mut turn_queries: ParamSet<(
        Query<(&Interaction, &RlSelectScheduleCardBtn), (Changed<Interaction>, With<Button>)>,
        Query<(&Interaction, &RlSelectScheduleTargetBtn), (Changed<Interaction>, With<Button>)>,
        Query<(&Interaction, &RlClickStrikerPodBtn), (Changed<Interaction>, With<Button>)>,
        Query<(&Interaction, &RlPlayScheduleCardBtn), (Changed<Interaction>, With<Button>)>,
        Query<&Interaction, (Changed<Interaction>, With<RlRerollTurnEventsBtn>)>,
        Query<(&Interaction, &RlPickTurnBonusCardBtn), (Changed<Interaction>, With<Button>)>,
        Query<&Interaction, (Changed<Interaction>, With<RlSkipTurnBonusCardBtn>)>,
    )>,
    deck_str_q: Query<(&Interaction, &RlDeckTabStrikerBtn), (Changed<Interaction>, With<Button>)>,
    deck_coach_q: Query<&Interaction, (Changed<Interaction>, With<RlDeckTabCoachBtn>)>,
) {
    let mut cyc_str = None;
    for (i, b) in &draft_queries.p0() {
        if *i == Interaction::Pressed {
            cyc_str = Some((b.slot, b.delta));
        }
    }
    if let Some((slot, delta)) = cyc_str {
        match_res.cycle_slot_character(TeamSide::Player, slot, delta);
        match_res.screen_dirty = true;
    }

    let mut swap_role = None;
    for (i, b) in &draft_queries.p1() {
        if *i == Interaction::Pressed {
            swap_role = Some((b.from, b.to));
        }
    }
    if let Some((from, to)) = swap_role {
        match_res.set_role_for_striker_slot(TeamSide::Player, from, to);
        match_res.screen_dirty = true;
    }

    let mut cyc_card = None;
    for (i, b) in &draft_queries.p2() {
        if *i == Interaction::Pressed {
            cyc_card = Some(b.slot);
        }
    }
    if let Some(slot) = cyc_card {
        match_res.cycle_week1_starter(slot);
    }

    let enter_club = draft_queries
        .p3()
        .iter()
        .any(|i| *i == Interaction::Pressed);
    if enter_club {
        crate::career::sign_contract(&mut match_res);
    }

    let mut sel_striker = None;
    for (i, b) in &draft_queries.p4() {
        if *i == Interaction::Pressed {
            sel_striker = Some((b.slot, b.striker));
        }
    }
    if let Some((slot, striker)) = sel_striker {
        match_res.assign_slot_character(TeamSide::Player, slot, striker);
        match_res.screen_dirty = true;
    }

    let mut sel_starter = None;
    for (i, b) in &draft_queries.p5() {
        if *i == Interaction::Pressed {
            sel_starter = Some((b.slot, b.choice_idx));
        }
    }
    if let Some((slot, choice_idx)) = sel_starter {
        match_res.select_week1_starter(slot, choice_idx);
    }

    if draft_queries.p6().iter().any(|i| *i == Interaction::Pressed) {
        match_res.dismiss_turn_result();
    }

    let mut sel_offer = None;
    for (i, b) in &turn_queries.p0() {
        if *i == Interaction::Pressed {
            sel_offer = Some(b.0);
        }
    }
    if let Some(idx) = sel_offer {
        match_res.selected_schedule_idx = idx;
        match_res.screen_dirty = true;
    }

    let mut sel_tgt = None;
    for (i, b) in &turn_queries.p1() {
        if *i == Interaction::Pressed {
            sel_tgt = Some((b.slot_index, b.role));
        }
    }
    if let Some((slot_index, role)) = sel_tgt {
        match_res.select_schedule_target(slot_index, role);
    }

    let mut pod_role = None;
    for (i, b) in &turn_queries.p2() {
        if *i == Interaction::Pressed {
            pod_role = Some(b.0);
        }
    }
    if let Some(role) = pod_role {
        let mode = match_res.season_run.as_ref().and_then(|r| {
            r.current_turn_offers
                .get(match_res.selected_schedule_idx)
                .map(|o| o.id.target_mode())
        });
        if mode == Some(ClubEventTargetMode::Duo) && match_res.schedule_target_a != role {
            match_res.select_schedule_target(1, role);
        } else {
            match_res.select_schedule_target(0, role);
        }
    }

    let mut play_offer = None;
    for (i, b) in &turn_queries.p3() {
        if *i == Interaction::Pressed {
            play_offer = Some(b.0);
        }
    }
    if let Some(idx) = play_offer {
        match_res.choose_selected_turn_event(idx);
    }

    let reroll_turn = turn_queries.p4().iter().any(|i| *i == Interaction::Pressed);
    if reroll_turn {
        match_res.reroll_turn_events();
    }

    let mut pick_bonus = None;
    for (i, b) in &turn_queries.p5() {
        if *i == Interaction::Pressed {
            pick_bonus = Some(b.0);
        }
    }
    if let Some(idx) = pick_bonus {
        match_res.pick_turn_bonus_draft(Some(idx));
    }

    let skip_bonus = turn_queries.p6().iter().any(|i| *i == Interaction::Pressed);
    if skip_bonus {
        match_res.pick_turn_bonus_draft(None);
    }

    for (i, b) in &deck_str_q {
        if *i == Interaction::Pressed {
            match_res.deck_page=0;
            match_res.reserve_open=false;
            match_res.deck_view_coach = false;
            match_res.deck_builder_slot = b.0;
            match_res.screen_dirty = true;
        }
    }
    for i in &deck_coach_q {
        if *i == Interaction::Pressed {
            match_res.deck_view_coach = true;
            match_res.screen_dirty = true;
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn handle_matchflow_and_draft_actions(
    mut match_res: ResMut<MatchResource>,
    mut shop_queries: ParamSet<(
        Query<(&Interaction, &RlBuyRelicBtn), (Changed<Interaction>, With<Button>)>,
        Query<(&Interaction, &RlBuyCoachCardBtn), (Changed<Interaction>, With<Button>)>,
        Query<(&Interaction, &RlShopSlotBtn), (Changed<Interaction>, With<Button>)>,
        Query<(&Interaction, &RlShopUpgradeCardBtn), (Changed<Interaction>, With<Button>)>,
        Query<(&Interaction, &RlShopCutBasicBtn), (Changed<Interaction>, With<Button>)>,
    )>,
    go_vs_q: Query<&Interaction, (Changed<Interaction>, With<RlGoPreMatchBtn>)>,
    fo_q: Query<(&Interaction, &RlVsFocusOrderBtn), (Changed<Interaction>, With<Button>)>,
    kickoff_q: Query<&Interaction, (Changed<Interaction>, With<RlKickoffMatchBtn>)>,
    draft_pick_q: Query<(&Interaction, &RlDraftPickBtn), (Changed<Interaction>, With<Button>)>,
    reroll_q: Query<&Interaction, (Changed<Interaction>, With<RlDraftRerollBtn>)>,
    skip_q: Query<&Interaction, (Changed<Interaction>, With<RlDraftSkipBtn>)>,
    adv_post_q: Query<&Interaction, (Changed<Interaction>, With<RlAdvancePostMatchBtn>)>,
    sum_new_q: Query<&Interaction, (Changed<Interaction>, With<RlSummaryNewRunBtn>)>,
    sum_title_q: Query<&Interaction, (Changed<Interaction>, With<RlSummaryTitleBtn>)>,
) {
    let mut relic_buy = None;
    for (i, b) in &shop_queries.p0() {
        if *i == Interaction::Pressed {
            relic_buy = Some(b.0);
        }
    }
    if let Some(idx) = relic_buy {
        match_res.buy_shop_relic(idx);
    }

    let mut coach_buy = None;
    for (i, b) in &shop_queries.p1() {
        if *i == Interaction::Pressed {
            coach_buy = Some(b.0);
        }
    }
    if let Some(idx) = coach_buy {
        match_res.buy_shop_coach_card(idx);
    }

    let mut shop_slot = None;
    for (i, b) in &shop_queries.p2() {
        if *i == Interaction::Pressed {
            shop_slot = Some(b.0);
        }
    }
    if let Some(slot) = shop_slot {
        match_res.shop_target_slot = slot;
        match_res.shop_page = 0;
        match_res.screen_dirty = true;
    }

    let mut shop_upg = None;
    for (i, b) in &shop_queries.p3() {
        if *i == Interaction::Pressed {
            shop_upg = Some(b.0);
        }
    }
    if let Some(cid) = shop_upg {
        match_res.buy_shop_upgrade_card(cid);
    }

    let mut shop_cut = None;
    for (i, b) in &shop_queries.p4() {
        if *i == Interaction::Pressed {
            shop_cut = Some(b.0);
        }
    }
    if let Some(cid) = shop_cut {
        match_res.buy_shop_cut_basic(cid);
    }

    for i in &go_vs_q {
        if *i == Interaction::Pressed {
            match_res.app_screen = if match_res.season_run.as_ref().is_some_and(|r|r.pending_turn_draft.is_some()){
                AppScreen::Clubhouse
            }else{AppScreen::PreMatchVs};
            match_res.screen_dirty = true;
        }
    }
    for (i, b) in &fo_q {
        if *i == Interaction::Pressed {
            match_res.set_player_focus(b.slot, b.order);
        }
    }
    for i in &kickoff_q {
        if *i == Interaction::Pressed {
            match_res.launch_season_match();
        }
    }
    for (i, b) in &draft_pick_q {
        if *i == Interaction::Pressed {
            match_res.pick_draft_choice(b.0);
        }
    }
    for i in &reroll_q {
        if *i == Interaction::Pressed {
            match_res.reroll_current_draft();
        }
    }
    for i in &skip_q {
        if *i == Interaction::Pressed {
            match_res.skip_draft_pick();
        }
    }
    for i in &adv_post_q {
        if *i == Interaction::Pressed {
            let run_over = match_res
                .season_run
                .as_ref()
                .is_some_and(|r| r.outcome != RunOutcome::InProgress);
            match_res.app_screen = if run_over {
                AppScreen::RunSummary
            } else {
                AppScreen::Clubhouse
            };
            match_res.screen_dirty = true;
        }
    }
    for i in &sum_new_q {
        if *i == Interaction::Pressed {
            match_res.app_screen = AppScreen::CareerDesk;
            match_res.screen_dirty = true;
        }
    }
    for i in &sum_title_q {
        if *i == Interaction::Pressed {
            match_res.app_screen = AppScreen::TitleMenu;
            match_res.screen_dirty = true;
        }
    }
}
