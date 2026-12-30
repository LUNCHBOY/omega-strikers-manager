use super::*;
use crate::career::{Career, SPONSORS};

#[derive(Component, Clone, Copy)]
pub enum Action {
    Sponsor(usize),
    Division(u8),
    Sign,
    Back,
}

pub fn handle(
    mut s: ResMut<MatchResource>,
    mut c: ResMut<Career>,
    q: Query<(&Interaction, &Action), Changed<Interaction>>,
) {
    if s.app_screen != AppScreen::CareerDesk {
        c.replacing = false;
        return;
    }
    for (interaction, action) in &q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match *action {
            Action::Sponsor(i) => c.sponsor = i,
            Action::Division(i) => c.division = i,
            Action::Back => s.app_screen = AppScreen::TitleMenu,
            Action::Sign => c.start(&mut s),
        }
        s.screen_dirty = true;
        break;
    }
}

pub fn render(
    p: &mut ChildBuilder,
    career: &Career,
    f: &UiFonts,
    a: &PixelArtAssets,
    _: &mut Assets<PersonaUiMaterial>,
) {
    use super::title_and_draft::*;
    spawn_backdrop_layer(p, a.bg_title_stadium.clone(), 0.);
    p.spawn(stage()).with_children(|c| {
        // A light contract sheet keeps the right side open to the stadium.
        c.spawn((area(58., 28., 808., 846.), BackgroundColor(Color::srgb(0.86, 0.93, 1.)),
            BorderRadius::all(Val::Px(18.)), PickingBehavior::IGNORE));
        c.spawn((area(58., 28., 808., 167.), BackgroundColor(NAVY),
            BorderRadius::all(Val::Px(16.)), PickingBehavior::IGNORE));
        c.spawn((area(91., 129., 84., 6.), BackgroundColor(ACCENT_GOLD), PickingBehavior::IGNORE));
        label(
            c,
            &f.display,
            "NEW SEASON",
            66.,
            Color::WHITE,
            area(87., 39., 770., 102.),
        );
        label(
            c,
            &f.bold,
            "Win 5 of 8 matches to qualify, then win all three playoff rounds to lift the cup.",
            23.,
            PAPER_BG,
            area(91., 147., 850., 49.),
        );
        label(
            c,
            &f.display,
            "DIVISION",
            28.,
            NAVY,
            area(91., 227., 300., 48.),
        );
        label(
            c,
            &f.bold,
            if career.division == 0 {
                "Base rival stats".to_string()
            } else {
                format!("Rivals gain +{} to each stat", career.division * 4)
            },
            20.,
            NAVY,
            area(312., 235., 519., 35.),
        );
        for d in 0..5 {
            let rect = area(91. + d as f32 * 151., 290., 140., 53.);
            if d <= career.max_division() {
                action(
                    c,
                    f,
                    Action::Division(d),
                    &format!("DIV {}", d + 1),
                    21.,
                    rect,
                    if career.division == d { PINK } else { PAPER_BG },
                );
            } else {
                c.spawn((rect, BackgroundColor(NAVY), BorderRadius::all(Val::Px(9.))))
                    .with_child((
                        Text::new(format!("    DIV {}   /   LOCKED", d + 1)),
                        txt(&f.bold, 16.),
                        TextColor(AHTEN_INK_SOFT),
                    ));
            }
        }
        label(
            c,
            &f.display,
            "OPENING CONTRACT",
            28.,
            NAVY,
            area(91., 374., 638., 53.),
        );
        for (i, (name, desc)) in SPONSORS.iter().enumerate() {
            let selected = career.sponsor == i;
            let live = i < career.available();
            let color = if selected {
                Color::WHITE
            } else if live {
                NAVY
            } else {
                AHTEN_INK_SOFT
            };
            let mut e = c.spawn((
                area(91., 440. + i as f32 * 75., 742., 64.),
                BorderRadius::all(Val::Px(9.)),
            ));
            if live {
                e.insert((
                    Button,
                    Action::Sponsor(i),
                    state_color(if selected { AHTEN_CARD } else { PAPER_BG }),
                ));
            } else {
                e.insert(BackgroundColor(NAVY));
            }
            let hint = if live {
                *desc
            } else if i == 2 {
                "Finish a season to unlock."
            } else {
                "Win a championship to unlock."
            };
            e.with_children(|line| {
                if selected {
                    line.spawn((
                        area(0., 6., 7., 52.),
                        BackgroundColor(PINK),
                        PickingBehavior::IGNORE,
                    ));
                }
                label(
                    line,
                    &f.display,
                    *name,
                    19.,
                    color,
                    area(21., 19., 211., 38.),
                );
                label(line, &f.bold, hint, 18., color, area(234., 18., 488., 46.));
            });
        }
        action(
            c,
            f,
            Action::Back,
            "BACK",
            21.,
            area(91., 778., 144., 66.),
            NAVY,
        );
        action(
            c,
            f,
            Action::Sign,
            if career.replacing {
                "CONFIRM REPLACING ACTIVE RUN"
            } else {
                "DRAFT SQUAD"
            },
            27.,
            area(250., 778., 583., 66.),
            PINK,
        );
        let rows = career.records().len().min(3);
        let base: f32 = 669. - rows as f32 * 73.;
        let portrait_size = (base - 28.).min(520.);
        art_at(
            c,
            a.coach_bust_hd(os_core::TeamSide::Player, os_core::CoachGender::Female),
            1222. - portrait_size * 0.5,
            base - portrait_size + 18.,
            portrait_size,
        );
        c.spawn((
            area(937., base, 570., 844. - base),
            BackgroundColor(NAVY),
            BorderRadius::all(Val::Px(10.)),
        ))
        .with_children(|plate| {
            label(
                plate,
                &f.display,
                "COACH RECORD",
                30.,
                ACCENT_GOLD,
                area(24., 12., 510., 54.),
            );
            label(
                plate,
                &f.bold,
                format!(
                    "{} SEASON{}     /     {} TITLE{}",
                    career.records().len(),
                    if career.records().len() == 1 { "" } else { "S" },
                    career.titles(),
                    if career.titles() == 1 { "" } else { "S" }
                ),
                22.,
                PAPER_BG,
                area(26., 65., 516., 35.),
            );
            for (i, r) in career.records().iter().rev().take(3).enumerate() {
                let result = match r.result {
                    RunOutcome::Champion => "CHAMPION",
                    RunOutcome::EliminatedPlayoffs { round: 2 } => "FINALIST",
                    RunOutcome::EliminatedPlayoffs { round: 1 } => "SEMIFINAL",
                    RunOutcome::EliminatedPlayoffs { .. } => "QUARTERFINAL",
                    _ => "REGULAR SEASON",
                };
                let y = 105. + i as f32 * 73.;
                for (j, id) in r.lineup.into_iter().enumerate() {
                    art_at(plate, a.striker_bust_hd(id), 25. + j as f32 * 57., y, 57.);
                }
                label(
                    plate,
                    &f.bold,
                    format!(
                        "DIV {}   /   {}   /   {}-{}\n{} GOALS    {} KOs",
                        r.division + 1,
                        result,
                        r.wins,
                        r.losses,
                        r.goals,
                        r.kos
                    ),
                    18.,
                    PAPER_BG,
                    area(221., y, 335., 65.),
                );
            }
            label(
                plate,
                &f.regular,
                "Autosave is on. Press F10 in a match to save and exit.",
                19.,
                ACCENT_CLUB,
                area(26., 116. + rows as f32 * 73., 520., 42.),
            );
        });
    });
}
