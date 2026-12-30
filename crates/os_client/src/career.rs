//! One resumable season, with the coaching record kept across seasons.
use crate::state::{AppScreen, MatchResource};
use bevy::prelude::*;
use os_core::{CardId, MatchPhase, RunOutcome, StrikerId};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Serialize, Deserialize)]
pub struct Record {
    pub lineup: [StrikerId; 3],
    pub division: u8,
    pub result: RunOutcome,
    pub wins: u32,
    pub losses: u32,
    pub goals: u32,
    pub kos: u32,
    pub seed: u64,
}

#[derive(Default, Serialize, Deserialize)]
struct Archive {
    completed: Vec<Record>,
    current: Option<MatchResource>,
}

impl Archive {
    fn capture(&mut self, state: &MatchResource) {
        let Some(run) = &state.season_run else { return };
        if run.outcome != RunOutcome::InProgress
            && !self.completed.iter().any(|r| r.seed == run.run_seed)
        {
            self.completed.push(Record {
                lineup: state.club.lineup_ids(),
                division: state.division,
                result: run.outcome,
                wins: run.wins,
                losses: run.losses,
                goals: run.total_goals_scored,
                kos: run.total_kos,
                seed: run.run_seed,
            });
        }
        self.current = Some(state.clone());
    }

    fn read(path: &Path) -> io::Result<Self> {
        let data: Self = serde_json::from_slice(&fs::read(path)?)?;
        if let Some(s) = &data.current {
            if s.season_run.is_none()
                || s.match_state.arena.strikers.len() != 6
                || s.sponsor >= SPONSORS.len()
                || matches!(s.app_screen, AppScreen::TitleMenu | AppScreen::CareerDesk)
                || (s.app_screen == AppScreen::PostMatchRewards && s.last_match_report.is_none())
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Invalid season checkpoint",
                ));
            }
        }
        Ok(data)
    }

    fn store(&self, path: &Path) -> io::Result<()> {
        fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension("tmp");
        let mut file = fs::File::create(&tmp)?;
        file.write_all(&serde_json::to_vec(self)?)?;
        file.sync_all()?;
        drop(file);
        if path.exists() && Self::read(path).is_ok() {
            fs::copy(path, path.with_extension("bak"))?;
        }
        fs::rename(tmp, path)
    }
}

pub const SPONSORS: [(&str, &str); 4] = [
    ("INDEPENDENT", "Keep the full 100 CR starting budget."),
    ("BREAKAWAY", "Start with 55 CR and a Breakaway coach card."),
    (
        "DOUBLE SHIFT",
        "Start with 60 CR and upgrade each signature once.",
    ),
    (
        "FILM ROOM",
        "Start with 40 CR and the Analyst Lens for extra draft rerolls.",
    ),
];

#[derive(Resource, Default)]
pub struct Career {
    archive: Archive,
    path: Option<PathBuf>,
    pub error: Option<String>,
    pub division: u8,
    pub sponsor: usize,
    pub replacing: bool,
    protected_files: bool,
    failed_screen: Option<AppScreen>,
    paused_for_save: bool,
    last_phase: Option<std::mem::Discriminant<MatchPhase>>,
    last_write: f32,
}

impl Career {
    pub fn load() -> Self {
        let mut c = Self::default();
        if [
            "OS_UI_SHOWCASE",
            "OS_SCREENSHOT_PATH",
            "OS_OPEN_EDITOR_TEST",
            "OS_OPEN_CLUB_HUB_TEST",
            "OS_CEREMONY_TEST",
            "OS_AUTOCOMMIT_TEST",
        ]
        .iter()
        .any(|v| std::env::var_os(v).is_some())
        {
            return c;
        }
        let dir = std::env::var_os("OS_SAVE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                std::env::var_os("LOCALAPPDATA")
                    .map(PathBuf::from)
                    .unwrap_or_default()
                    .join("OmegaClubManager")
            });
        let p = dir.join("career-v1.json");
        if p.exists() || p.with_extension("bak").exists() {
            match Archive::read(&p) {
                Ok(data) => c.archive = data,
                Err(_) => match Archive::read(&p.with_extension("bak")) {
                    Ok(data) => {
                        c.archive = data;
                        c.error = Some("Recovered the previous checkpoint.".into());
                    }
                    Err(_) => {
                        c.error = Some(
                            "Unreadable career file. Autosave disabled to protect your data."
                                .into(),
                        );
                        c.protected_files = true;
                    }
                },
            }
        }
        c.path = Some(p);
        c
    }

    fn persist(&mut self, state: &MatchResource) -> io::Result<()> {
        if self.protected_files {
            let path = self.path.as_ref().unwrap();
            if path.try_exists()? || path.with_extension("bak").try_exists()? {
                return Err(io::Error::new(io::ErrorKind::InvalidData,
                    "Move the damaged career JSON and backup to a safe folder first."));
            }
            self.protected_files = false;
        }
        // Publish a new Continue slot and season record only after a durable write.
        let mut next = Archive {
            completed: self.archive.completed.clone(),
            current: None,
        };
        next.capture(state);
        if let Some(path) = &self.path {
            next.store(path)?;
        }
        self.archive = next;
        self.failed_screen = None;
        self.error = None;
        Ok(())
    }

    pub fn records(&self) -> &[Record] {
        &self.archive.completed
    }
    pub fn titles(&self) -> usize {
        self.records()
            .iter()
            .filter(|s| s.result == RunOutcome::Champion)
            .count()
    }
    pub fn max_division(&self) -> u8 {
        self.records()
            .iter()
            .filter(|s| s.result == RunOutcome::Champion)
            .map(|s| s.division + 1)
            .max()
            .unwrap_or(0)
            .min(4)
    }
    pub fn available(&self) -> usize {
        2 + usize::from(!self.records().is_empty()) + usize::from(self.titles() > 0)
    }
    pub fn saved(&self) -> Option<&MatchResource> {
        self.archive.current.as_ref()
    }
    pub fn continue_label(&self) -> String {
        if let Some(s) = self.saved() {
            let r = s.season_run.as_ref().unwrap();
            if r.outcome != RunOutcome::InProgress {
                return "SEASON RECAP".into();
            }
            if let Some(i) = r.playoff_round {
                return format!("CONTINUE   /   PLAYOFF {}", i + 1);
            }
            return format!("CONTINUE   /   WEEK {}", r.week);
        }
        "CONTINUE".into()
    }
    pub fn resume(&self, state: &mut MatchResource) {
        if let Some(s) = self.saved() {
            *state = s.clone();
            state.screen_dirty = true;
            state.hand_dirty = true;
            state.setup_dirty = true;
            state.draft_dirty = true;
            state.scoreboard_dirty = true;
            state.tab_pressed_at = None;
        }
    }

    pub fn start(&mut self, state: &mut MatchResource) {
        if !self.replacing
            && self
                .saved()
                .and_then(|s| s.season_run.as_ref())
                .is_some_and(|r| r.outcome == RunOutcome::InProgress)
        {
            self.replacing = true;
            state.screen_dirty = true;
            return;
        }
        self.replacing = false;
        let mut next = MatchResource::new();
        next.seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_micros() as u64;
        next.club.coach_gender = state.club.coach_gender;
        next.begin_season_squad_draft();
        next.division = self.division;
        next.sponsor = self.sponsor;
        next.season_run
            .as_mut()
            .unwrap()
            .upcoming_rival
            .stat_bonus_all += next.division as f32 * 4.;
        next.sync_season_match_from_club();
        *state = next;
    }
}

pub fn sign_contract(s: &mut MatchResource) {
    if s.app_screen != AppScreen::SquadDraft {
        return;
    }
    match s.sponsor {
        1 => {
            s.club.club_funds = 55;
            s.club.manager_deck.push(CardId::CoachBreakaway);
        }
        2 => {
            s.club.club_funds = 60;
            for ps in &mut s.club.strikers {
                if let Some(id) = ps.deck.iter().copied().find(|c| !c.is_starter_default()) {
                    ps.upgrade_card(id);
                }
            }
        }
        3 => {
            s.club.club_funds = 40;
            s.club.relics.push(os_core::CoachRelicId::AnalystLens);
            if let Some(run) = s.season_run.as_mut() {
                run.draft_rerolls_remaining += 1;
            }
        }
        _ => {}
    }
    s.sync_season_match_from_club();
    s.app_screen = AppScreen::Clubhouse;
    s.screen_dirty = true;
}

#[derive(Component)]
pub(crate) struct SaveWarning;

pub fn checkpoint(
    mut c: ResMut<Career>,
    mut s: ResMut<MatchResource>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    editor: Res<crate::editor::EditorState>,
    mut close: EventReader<bevy::window::WindowCloseRequested>,
    mut commands: Commands,
    mut clock: Option<ResMut<Time<Virtual>>>,
    warning: Query<Entity, With<SaveWarning>>,
    fonts: Option<Res<crate::theme::UiFonts>>,
) {
    let windows: Vec<_> = close.read().map(|event| event.window).collect();
    let closing = !windows.is_empty();
    if let Some(screen) = c.failed_screen {
        // Lab state is temporary. Never close over a known unsaved season
        // or serialize the editor's sandbox in place of that season.
        if editor.open {
            return;
        }
        if matches!(s.app_screen, AppScreen::TitleMenu | AppScreen::CareerDesk) {
            s.app_screen = screen;
            s.screen_dirty = true;
        } else {
            c.failed_screen = Some(s.app_screen);
        }
    }
    let live = s.app_screen == AppScreen::LiveMatch;
    let retry = keys.just_pressed(KeyCode::F10);
    let leave = !editor.open && live && (retry || s.return_requested);
    if leave {
        s.return_requested = false;
    }
    let phase = std::mem::discriminant(&s.match_state.phase);
    let autosave = s.screen_dirty || live && (s.hand_dirty
        || c.last_phase != Some(phase)
        || time.elapsed_secs() - c.last_write >= 10.0);
    if !editor.open && s.season_run.is_some()
        && !matches!(s.app_screen, AppScreen::TitleMenu | AppScreen::CareerDesk)
        && (leave || closing || retry || (autosave && c.failed_screen.is_none()))
    {
        for entity in &warning {
            commands.entity(entity).despawn_recursive();
        }
        if let Err(e) = c.persist(&s) {
            c.failed_screen = Some(s.app_screen);
            let folder = c.path.as_deref().and_then(Path::parent)
                .map(|p| p.display().to_string()).unwrap_or_default();
            let message = format!("Season not saved. {e}\n{folder}    Fix the folder and press F10 to retry.");
            warn!("{message}");
            c.error = Some(message.clone());
            commands.spawn((
                SaveWarning,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Percent(12.0),
                    left: Val::Percent(10.0),
                    width: Val::Percent(80.0),
                    padding: UiRect::all(Val::Px(16.0)),
                    ..default()
                },
                ZIndex(1000),
                BackgroundColor(Color::srgb(0.12, 0.05, 0.13)),
            )).with_child((
                Text::new(message),
                TextFont {
                    font: fonts.as_ref().map(|f| f.bold.clone()).unwrap_or_default(),
                    font_size: 23.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.84, 0.34)),
            ));
            if live && (leave || closing) {
                if let Some(t) = clock.as_mut() {
                    if !t.is_paused() {
                        t.pause();
                        c.paused_for_save = true;
                    }
                }
            }
            return;
        }
        if c.paused_for_save {
            if let Some(t) = clock.as_mut() {
                t.unpause();
            }
            c.paused_for_save = false;
        }
        c.last_phase = Some(phase);
        c.last_write = time.elapsed_secs();
    }
    // WindowPlugin's automatic close is disabled so a failed flush can veto Alt+F4.
    for window in windows {
        commands.entity(window).despawn_recursive();
    }
    if leave {
        s.scoreboard_open = false;
        s.setup_open = false;
        s.draft_open = false;
        s.app_screen = AppScreen::TitleMenu;
        s.screen_dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::DraftPrompt;
    use os_core::{RoleSlot, TeamSide, Venue};

    #[test]
    fn season_controls_persist_reserves_and_finish_playoffs() {
        use crate::roguelite_ui::{
            self as ui, decks_and_shop::{handle_deck, DeckAction}, desk,
            interactions::{handle_clubhouse_and_shop_actions, handle_matchflow_and_draft_actions,
                handle_nav_and_title_actions},
        };
        fn click(app: &mut App, marker: impl Component) {
            let button = app.world_mut().spawn((Button, marker, Interaction::Pressed)).id();
            app.update();
            app.world_mut().despawn(button);
        }
        fn state(app: &App) -> &MatchResource {
            app.world().resource::<MatchResource>()
        }
        let mut app = App::new();
        app.insert_resource(MatchResource::new())
            .insert_resource(Career::default())
            .insert_resource(crate::editor::EditorState {
                open: false,
                ..crate::editor::EditorState::new()
            })
            .init_resource::<Time>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_event::<AppExit>()
            .add_event::<bevy::window::WindowCloseRequested>()
            .add_systems(Update, (
                handle_nav_and_title_actions, desk::handle, handle_clubhouse_and_shop_actions,
                handle_matchflow_and_draft_actions, handle_deck, checkpoint,
            ).chain());
        click(&mut app, ui::RlTitleNewRunBtn);
        click(&mut app, desk::Action::Sign);
        assert_eq!(state(&app).app_screen, AppScreen::SquadDraft);
        click(&mut app, ui::RlEnterClubhouseBtn);
        click(&mut app, ui::RlNavBtn(AppScreen::SquadDecks));
        let slot = state(&app).deck_builder_slot;
        let ps = state(&app).club.striker(slot);
        let sig = *ps.deck.iter().find(|c| !c.is_starter_default()).unwrap();
        let original = ps.deck.len();
        click(&mut app, DeckAction::Path(2));
        click(&mut app, DeckAction::Move(sig, false));
        assert_eq!(state(&app).club.striker(slot).deck.len(), original - 1);
        click(&mut app, ui::RlReturnTitleBtn);
        app.world_mut().resource_mut::<MatchResource>().exit_to_exhibition_sandbox();
        click(&mut app, ui::RlTitleContinueBtn);
        assert_eq!(state(&app).app_screen, AppScreen::SquadDecks);
        assert_eq!(state(&app).club.striker(slot).path, 2);
        assert_eq!(state(&app).club.striker(slot).reserve, [(sig, false)]);
        click(&mut app, DeckAction::Toggle);
        click(&mut app, DeckAction::Move(sig, false));
        assert_eq!(state(&app).club.striker(slot).deck.len(), original);
        for game in 0..11 {
            click(&mut app, ui::RlNavBtn(AppScreen::SeasonBracket));
            click(&mut app, ui::RlGoPreMatchBtn);
            assert_eq!(state(&app).app_screen, AppScreen::PreMatchVs);
            click(&mut app, ui::RlKickoffMatchBtn);
            assert_eq!(state(&app).app_screen, AppScreen::LiveMatch);
            // Supply scores only. The actual client handles every transition and reward.
            {
                let mut s = app.world_mut().resource_mut::<MatchResource>();
                s.match_state.arena.player_score = 3;
                s.complete_season_match_and_advance();
            }
            assert_eq!(state(&app).app_screen, AppScreen::PostMatchRewards);
            let prompts = state(&app).draft_queue.len();
            click(&mut app, ui::RlDraftPickBtn(99));
            assert_eq!(state(&app).draft_queue.len(), prompts);
            for _ in 0..prompts {
                click(&mut app, ui::RlDraftPickBtn(0));
            }
            assert!(state(&app).draft_queue.is_empty());
            click(&mut app, ui::RlAdvancePostMatchBtn);
            assert_eq!(state(&app).fixtures.len(), game + 1);
        }
        assert_eq!(state(&app).app_screen, AppScreen::RunSummary);
        click(&mut app, ui::RlSummaryNewRunBtn);
        click(&mut app, desk::Action::Division(1));
        click(&mut app, desk::Action::Sign);
        assert_eq!(state(&app).app_screen, AppScreen::SquadDraft);
        assert_eq!(state(&app).division, 1);
        assert!(state(&app).fixtures.is_empty());
        assert_eq!(app.world().resource::<Career>().titles(), 1);
    }

    #[test]
    fn failed_exit_keeps_live_game_until_retry_and_protects_previous_archive() {
        let mut state = MatchResource::new();
        state.begin_season_squad_draft();
        sign_contract(&mut state);
        let dir = std::env::temp_dir().join(format!("career-exit-test-{}", std::process::id()));
        let path = dir.join("career.json");
        let mut career = Career { path: Some(path.clone()), ..default() };
        career.persist(&state).unwrap();
        state.launch_season_match();
        state.return_requested = true;
        // A directory at the temporary file path causes a real write failure on Windows.
        let blocker = path.with_extension("tmp");
        fs::create_dir(&blocker).unwrap();
        let mut app = App::new();
        app.insert_resource(state)
            .insert_resource(career)
            .insert_resource(crate::editor::EditorState {
                open: false,
                ..crate::editor::EditorState::new()
            })
            .init_resource::<Time>()
            .init_resource::<Time<Virtual>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_event::<bevy::window::WindowCloseRequested>()
            .add_systems(Update, checkpoint);
        app.update();
        assert_eq!(app.world().resource::<MatchResource>().app_screen, AppScreen::LiveMatch);
        let career = app.world().resource::<Career>();
        assert!(career.error.as_ref().unwrap().contains("F10"));
        assert_eq!(career.saved().unwrap().app_screen, AppScreen::Clubhouse);
        assert_eq!(Archive::read(&path).unwrap().current.unwrap().app_screen, AppScreen::Clubhouse);
        assert!(app.world().resource::<Time<Virtual>>().is_paused());

        let window = app.world_mut().spawn_empty().id();
        app.world_mut().send_event(bevy::window::WindowCloseRequested { window });
        app.update();
        assert!(app.world().get_entity(window).is_ok());
        fs::remove_dir(blocker).unwrap();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::F10);
        app.update();
        assert!(app.world().resource::<Career>().error.is_none());
        assert!(!app.world().resource::<Time<Virtual>>().is_paused());
        assert_eq!(app.world().resource::<MatchResource>().app_screen, AppScreen::TitleMenu);
        assert_eq!(Archive::read(&path).unwrap().current.unwrap().app_screen, AppScreen::LiveMatch);
        app.world_mut().send_event(bevy::window::WindowCloseRequested { window });
        app.update();
        assert!(app.world().get_entity(window).is_err());
        fs::remove_file(&path).unwrap();
        fs::remove_file(path.with_extension("bak")).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn damaged_files_must_be_moved_before_retry_can_replace_them() {
        let dir = std::env::temp_dir().join(format!("career-protect-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("career.json");
        let backup = path.with_extension("bak");
        fs::write(&path, b"damaged").unwrap();
        fs::write(&backup, b"original").unwrap();
        let mut career = Career { protected_files: true, path: Some(path.clone()), ..default() };
        let mut state = MatchResource::new();
        state.begin_season_squad_draft();
        assert!(career.persist(&state).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"damaged");
        fs::remove_file(&path).unwrap();
        assert!(career.persist(&state).is_err());
        assert_eq!(fs::read(&backup).unwrap(), b"original");
        fs::remove_file(backup).unwrap();
        career.persist(&state).unwrap();
        assert_eq!(Archive::read(&path).unwrap().current.unwrap().seed, state.seed);
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn exhibition_new_season_requires_confirmation_before_replacing_a_save() {
        use crate::interactions::handle_season_interactions;
        use crate::roguelite_ui::desk;

        let mut career = Career::default();
        let mut state = MatchResource::new();
        career.start(&mut state);
        sign_contract(&mut state);
        career.archive.capture(&state);
        let saved_seed = state.seed;
        state.exit_to_exhibition_sandbox();
        state.setup_open = true;

        let mut app = App::new();
        app.insert_resource(state)
            .insert_resource(career)
            .insert_resource(crate::editor::EditorState {
                open: false,
                ..crate::editor::EditorState::new()
            })
            .init_resource::<Time>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_event::<bevy::window::WindowCloseRequested>()
            .add_systems(
                Update,
                (handle_season_interactions, desk::handle, checkpoint).chain(),
            );
        app.world_mut()
            .spawn((crate::hud::StartNewSeasonBtn, Interaction::Pressed));
        app.update();
        let state = app.world().resource::<MatchResource>();
        assert_eq!(state.app_screen, AppScreen::CareerDesk);
        assert!(!state.setup_open);
        assert!(state.season_run.is_none());

        let sign = app
            .world_mut()
            .spawn((desk::Action::Sign, Interaction::Pressed))
            .id();
        app.update();
        let career = app.world().resource::<Career>();
        assert!(career.replacing);
        assert_eq!(career.saved().unwrap().seed, saved_seed);
        assert!(app.world().resource::<MatchResource>().season_run.is_none());

        app.world_mut().entity_mut(sign).insert(Interaction::Pressed);
        app.update();
        let career = app.world().resource::<Career>();
        assert!(!career.replacing);
        assert_eq!(career.saved().unwrap().app_screen, AppScreen::SquadDraft);
    }

    #[test]
    fn archives_restore_the_exact_live_deal_and_backup() {
        let mut s = MatchResource::new();
        s.begin_season_squad_draft();
        sign_contract(&mut s);
        s.launch_season_match();
        s.match_state.commit_huddle_and_kickoff();
        for _ in 0..240 {
            s.match_state.step_real_time(1. / 60.);
        }
        let mut archive = Archive::default();
        archive.capture(&s);
        let dir = std::env::temp_dir().join(format!("club-career-test-{}", std::process::id()));
        let path = dir.join("career.json");
        archive.store(&path).unwrap();
        let mut loaded = Archive::read(&path).unwrap().current.unwrap();
        assert_eq!(s.app_screen, loaded.app_screen);
        assert_eq!(s.match_state.arena, loaded.match_state.arena);
        for _ in 0..120 {
            s.match_state.step_real_time(1. / 60.);
            loaded.match_state.step_real_time(1. / 60.);
        }
        assert_eq!(
            serde_json::to_vec(&s.match_state).unwrap(),
            serde_json::to_vec(&loaded.match_state).unwrap()
        );
        archive.store(&path).unwrap();
        fs::write(&path, b"incomplete").unwrap();
        assert!(Archive::read(&path).is_err());
        assert!(Archive::read(&path.with_extension("bak")).is_ok());
        fs::remove_file(&path).unwrap();
        fs::remove_file(path.with_extension("bak")).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn champion_tour_with_resumed_rewards_and_next_division() {
        let mut c = Career::default();
        let mut s = MatchResource::new();
        c.start(&mut s);
        sign_contract(&mut s);
        let mut milestone_count = 0;
        for week in 1..=11 {
            let run = s.season_run.as_ref().unwrap();
            let venue = Venue::for_round(run.run_seed, run.week, run.playoff_round);
            s.launch_season_match();
            assert_eq!(s.match_state.arena.venue, venue);
            s.match_state.arena.player_score = 3;
            s.complete_season_match_and_advance();
            assert_eq!(s.app_screen, AppScreen::PostMatchRewards);
            c.archive.capture(&s);
            let snapshot = serde_json::to_vec(&c.archive).unwrap();
            c.archive = serde_json::from_slice(&snapshot).unwrap();
            s.exit_to_exhibition_sandbox();
            c.resume(&mut s);
            assert_eq!(s.app_screen, AppScreen::PostMatchRewards);
            while let Some(&p) = s.draft_queue.front() {
                if let DraftPrompt::Awakening { slot } = p {
                    let ps = s.club.striker(slot);
                    assert!(s
                        .awakening_choices
                        .iter()
                        .all(|a| !ps.awakenings.contains(a)));
                    milestone_count += 1;
                }
                s.pick_draft_choice(0);
            }
            if week != 11 {
                assert_eq!(
                    s.season_run.as_ref().unwrap().outcome,
                    RunOutcome::InProgress
                );
            }
        }
        assert_eq!(milestone_count, 4);
        c.archive.capture(&s);
        assert_eq!(c.records().len(), 1);
        assert_eq!(c.max_division(), 1);
        assert_eq!(c.available(), 4);
        assert_eq!(c.records()[0].goals, 33);
        c.division = 1;
        c.sponsor = 2;
        c.start(&mut s);
        assert_eq!(
            s.season_run.as_ref().unwrap().upcoming_rival.stat_bonus_all,
            4.
        );
        s.assign_slot_character(TeamSide::Player, RoleSlot::Goalie, StrikerId::Kai);
        assert_eq!(
            s.season_run.as_ref().unwrap().upcoming_rival.stat_bonus_all,
            4.
        );
        sign_contract(&mut s);
        assert!(s.club.strikers.iter().all(|p| p.upgraded_copies.len() == 1));
        assert_eq!(s.club.club_funds, 60);
        assert_eq!(c.titles(), 1);
    }

    #[test]
    fn missed_cut_and_postseason_losses_close_one_season() {
        for wins in [0, 8, 9, 10] {
            let mut c = Career::default();
            let mut s = MatchResource::new();
            c.start(&mut s);
            sign_contract(&mut s);
            for i in 0..11 {
                s.launch_season_match();
                if i < wins {
                    s.match_state.arena.player_score = 3;
                } else {
                    s.match_state.arena.opponent_score = 3;
                }
                s.complete_season_match_and_advance();
                while !s.draft_queue.is_empty() {
                    s.skip_draft_pick();
                }
                if s.season_run.as_ref().unwrap().outcome != RunOutcome::InProgress {
                    break;
                }
            }
            c.archive.capture(&s);
            c.archive.capture(&s);
            assert_eq!(c.records().len(), 1);
            assert_eq!(c.available(), 3);
            assert_eq!(c.titles(), 0);
            let result = if wins == 0 {
                RunOutcome::MissedPlayoffs
            } else {
                RunOutcome::EliminatedPlayoffs { round: wins - 8 }
            };
            assert_eq!(c.records()[0].result, result);
        }
    }

    #[test]
    fn each_build_can_guide_picks_and_store_upgrades() {
        for id in os_core::all_strikers() {
            for path in 0..3 {
                let mut ps = os_core::PersistentStriker::from_starter(id, RoleSlot::Midfield);
                let cards = os_core::archetype_cards_for_path(id, path);
                assert_eq!(cards.len(), 4);
                ps.choose_starter_path(cards[0]);
                assert_eq!(ps.path, path);
                let picks = ps.guide_draft(os_core::roll_hybrid_draft_choices(&ps, 432), 521);
                assert!(cards.contains(&picks[0]));
                assert_ne!(picks[0], picks[1]);
                ps.receive_copy(cards[0], true);
                assert!(ps.bench(cards[0], true));
                assert_eq!(ps.upgraded_count(cards[0]), 0);
                assert!(ps.field_copy(0));
                assert_eq!(ps.upgraded_count(cards[0]), 1);
                for _ in 0..8 {
                    ps.receive_copy(cards[0], false);
                }
                assert!(ps.deck.len() <= 14);
                assert_eq!(ps.deck.iter().filter(|&&c| c == cards[0]).count(), 4);
                assert!(!ps.field_copy(0));
            }
        }
    }
}

#[derive(Component)]
pub struct ClubCaption;

pub fn adapt_ui(
    s: Res<MatchResource>,
    window: Query<&Window>,
    mut scale: ResMut<UiScale>,
    mut caption: Query<&mut Text, With<ClubCaption>>,
) {
    let Ok(w) = window.get_single() else {
        return;
    };
    let ratio = (w.width() / 1600.).min(w.height() / 900.).clamp(0.4, 2.);
    let target = if s.app_screen == AppScreen::LiveMatch {
        ratio.min(1.)
    } else {
        ratio
    };
    if scale.0 != target {
        scale.0 = target;
    }
    for mut text in &mut caption {
        let label = if s.is_season_mode() {
            "SAVE & EXIT"
        } else {
            "CLUB"
        };
        if text.0 != label {
            text.0 = label.into();
        }
    }
}
