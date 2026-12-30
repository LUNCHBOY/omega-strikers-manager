use super::ccg_card::{spawn_ccg_card, striker_move_ccg_spec};
use super::*;
use crate::interactions::UiHoverColors;
use os_core::{card_def, CardOwner, TeamSide};

pub(super) const NAVY: Color = Color::srgb(0.084, 0.095, 0.235);
pub(super) const PINK: Color = Color::srgb(0.96, 0.075, 0.36);

pub(super) fn area(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(x),
        top: Val::Px(y),
        width: Val::Px(w),
        height: Val::Px(h),
        align_items: AlignItems::Center,
        ..default()
    }
}
pub(super) fn label(
    p: &mut ChildBuilder,
    font: &Handle<Font>,
    title: impl Into<String>,
    size: f32,
    color: Color,
    node: Node,
) {
    p.spawn((
        Text::new(title.into()),
        txt(font, size),
        TextColor(color),
        node,
        PickingBehavior::IGNORE,
    ));
}
pub(super) fn art_at(p: &mut ChildBuilder, img: Handle<Image>, x: f32, y: f32, size: f32) {
    p.spawn((
        ImageNode::new(img),
        area(x, y, size, size),
        PickingBehavior::IGNORE,
    ));
}
pub(super) fn state_color(bg: Color) -> (BackgroundColor, UiHoverColors) {
    (
        BackgroundColor(bg),
        UiHoverColors {
            base_bg: bg,
            hover_bg: if bg == PAPER_BG {
                ACCENT_CLUB
            } else if bg == PINK {
                Color::srgb(1., 0.25, 0.46)
            } else {
                AHTEN_CARD_HOVER
            },
            base_border: bg,
            hover_border: ACCENT_GOLD,
        },
    )
}
pub(super) fn action(
    p: &mut ChildBuilder,
    f: &UiFonts,
    tag: impl Component,
    name: &str,
    size: f32,
    mut node: Node,
    bg: Color,
) {
    node.justify_content = JustifyContent::Center;
    p.spawn((
        Button,
        tag,
        node,
        state_color(bg),
        BorderRadius::all(Val::Px(9.)),
    ))
    .with_child((
        Text::new(name),
        txt(&f.display, size),
        TextColor(if bg == PAPER_BG { NAVY } else { Color::WHITE }),
        PickingBehavior::IGNORE,
    ));
}
pub(super) fn stage() -> Node {
    Node {
        width: Val::Px(1600.),
        height: Val::Px(900.),
        align_self: AlignSelf::Center,
        margin: UiRect::vertical(Val::Auto),
        ..default()
    }
}

pub fn render_title_menu(
    root:&mut ChildBuilder, career:&crate::career::Career, f:&UiFonts,
    a:&PixelArtAssets, _mats:&mut Assets<PersonaUiMaterial>,
) {
    // Keep the entire ensemble visible. The wordmark sits below the central face.
    root.spawn((Node { position_type:PositionType::Absolute,width:Val::Percent(100.),height:Val::Percent(100.),..default() }, BackgroundColor(NAVY),PickingBehavior::IGNORE));
    root.spawn(stage()).with_children(|p|{
        p.spawn((ImageNode::new(a.bg_ensemble.clone()),area(0.,0.,1600.,900.),PickingBehavior::IGNORE));
        p.spawn((ImageNode::new(a.season_logo.clone()),area(504.,385.,592.,377.),PickingBehavior::IGNORE));
        if let Some(err)=&career.error {
           p.spawn((area(0.,0.,1600.,45.),BackgroundColor(NAVY))).with_child((Text::new(err),txt(&f.bold,20.),TextColor(ACCENT_GOLD)));
        }
        let resume=career.saved().is_some();
        p.spawn((area(0.,786.,1600.,114.),BackgroundColor(NAVY.with_alpha(0.96)))).with_children(|bar|{
           let primary=area(600.,12.,400.,86.);
           if resume {
              action(bar,f,RlTitleContinueBtn,&career.continue_label(),27.,primary,PINK);
              action(bar,f,RlTitleNewRunBtn,"NEW SEASON",23.,area(301.,23.,258.,63.),NAVY);
           } else{
              action(bar,f,RlTitleNewRunBtn,"START CAREER",34.,primary,PINK);
           }
           action(bar,f,RlTitleExhibitionBtn,"EXHIBITION",23.,area(61.,23.,219.,63.),NAVY);
           action(bar,f,RlTitleMoveLabBtn,"MOVE LAB",23.,area(1078.,23.,201.,63.),NAVY);
           action(bar,f,RlTitleQuitBtn,"QUIT",20.,area(1380.,23.,134.,63.),NAVY);
        });
    });
}

// Reserve three rows for the roster. Center partial rows independently and
// fit every column inside the card, even as the roster grows.
fn portrait_cell(index: usize, count: usize) -> (f32, f32, f32) {
    let columns = count.div_ceil(3).max(1);
    let row = index / columns;
    let visible = (count - row * columns).min(columns);
    let step = (488. / columns as f32).floor().min(69.);
    let size = step - 6.;
    let x = 662. - (visible as f32 * step - 6.) / 2. + (index % columns) as f32 * step;
    let y = 745. - (3. * step - 6.) / 2. + row as f32 * step;
    (x.round(), y.round(), size)
}

// Two starting moves per build. Keep the pair in one column so the selection
// tab clears the next row and the action indices still match the unlock list.
fn signature_cell(i: usize) -> (f32, f32, f32, f32) {
    (950. + (i / 2) as f32 * 200., 198. + (i % 2) as f32 * 344., 192., 295.)
}

pub fn render_squad_draft(
    p: &mut ChildBuilder,
    s: &MatchResource,
    f: &UiFonts,
    a: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    spawn_backdrop_layer(p, a.bg_clubhouse_lounge.clone(), 0.);
    let role = s.deck_builder_slot;
    let ps = &s.club.strikers[role.index()];
    let arena_st = s.match_state.arena.striker(TeamSide::Player, role);
    p.spawn(stage()).with_children(|c| {
        for rect in [
            area(0., 26., 536., 87.),
            area(60., 141., 341., 46.),
            area(950., 141., 592., 46.),
            area(408., 602., 508., 284.),
        ] {
            c.spawn((rect, BackgroundColor(NAVY), BorderRadius::all(Val::Px(9.)), PickingBehavior::IGNORE));
        }
        c.spawn((area(0., 26., 16., 87.), BackgroundColor(PINK), PickingBehavior::IGNORE));
        label(
            c,
            &f.display,
            "PICK YOUR SQUAD",
            49.,
            Color::WHITE,
            area(62., 34., 640., 78.),
        );
        action(
            c,
            f,
            RlReturnTitleBtn,
            "BACK",
            21.,
            area(979., 54., 113., 52.),
            NAVY,
        );
        action(
            c,
            f,
            RlToggleCoachGenderBtn,
            &format!("COACH  /  {}", s.club.coach_gender.label().to_uppercase()),
            18.,
            area(1104., 54., 179., 52.),
            PAPER_BG,
        );
        action(
            c,
            f,
            RlEnterClubhouseBtn,
            "START SEASON",
            24.,
            area(1295., 46., 249., 67.),
            PINK,
        );

        label(
            c,
            &f.bold,
            "01    /    SELECT A ROLE",
            22.,
            ACCENT_GOLD,
            area(79., 149., 310., 34.),
        );
        for (i, slot) in RoleSlot::ALL.into_iter().rev().enumerate() {
            let id = s.club.strikers[slot.index()].id;
            let current = slot == role;
            let fill = if current { PINK } else { PAPER_BG };
            let ink = if current { Color::WHITE } else { NAVY };
            let card = card_def(s.week1_starter_card(slot), CardOwner::Striker(slot));
            c.spawn((
                Button,
                RlDeckTabStrikerBtn(slot),
                area(60., 198. + 152. * i as f32, 341., 137.),
                state_color(fill),
                BorderRadius::all(Val::Px(12.)),
            ))
            .with_children(|button| {
                art_at(button, a.striker_bust_hd(id), 0., 4., 133.);
                label(
                    button,
                    &f.bold,
                    slot.display_role_name().to_uppercase(),
                    18.,
                    ink,
                    area(144., 17., 193., 26.),
                );
                label(
                    button,
                    &f.display,
                    os_core::striker_template(id).name.to_uppercase(),
                    30.,
                    ink,
                    area(142., 38., 194., 52.),
                );
                label(
                    button,
                    &f.bold,
                    card.name.to_string(),
                    17.,
                    ink,
                    area(144., 87., 193., 38.),
                );
            });
        }
        label(
            c,
            &f.bold,
            "02    /    CHOOSE A STRIKER",
            22.,
            ACCENT_GOLD,
            area(429., 606., 450., 34.),
        );
        label(
            c,
            &f.regular,
            "Picking a teammate swaps roles.",
            20.,
            PAPER_BG,
            area(429., 853., 480., 33.),
        );
        art_at(c, a.striker_bust_hd(ps.id), 438., 95., 448.);
        c.spawn((
            area(408., 478., 508., 117.),
            BackgroundColor(NAVY),
            BorderRadius::all(Val::Px(9.)),
        ))
        .with_children(|banner| {
            label(
                banner,
                &f.display,
                os_core::striker_template(ps.id).name.to_uppercase(),
                35.,
                Color::WHITE,
                area(21., 2., 461., 59.),
            );
            for (i, (stat, v)) in [
                ("PWR", ps.stats.power),
                ("SPD", ps.stats.speed),
                ("RES", ps.stats.resilience),
                ("END", ps.stats.endurance),
                ("WIT", ps.stats.wit),
            ]
            .into_iter()
            .enumerate()
            {
                label(
                    banner,
                    &f.bold,
                    format!("{stat}  {v:.0}"),
                    20.,
                    ACCENT_GOLD,
                    area(23. + i as f32 * 96., 65., 97., 33.),
                );
            }
        });
        let roster = os_core::all_strikers();
        let count = roster.len();
        for (i, id) in roster.into_iter().enumerate() {
            let (x, y, size) = portrait_cell(i, count);
            c.spawn((
                Button,
                RlSelectDraftStrikerBtn {
                    slot: role,
                    striker: id,
                },
                area(x, y, size, size),
                state_color(if id == ps.id { PINK } else { PAPER_BG }),
                BorderRadius::all(Val::Px(8.)),
            ))
            .with_children(|btn| {
                art_at(btn, a.striker_bust_hd(id), 1., 1., size - 2.);
            });
        }
        label(
            c,
            &f.bold,
            "03    /    CHOOSE A SIGNATURE",
            22.,
            ACCENT_GOLD,
            area(970., 149., 555., 34.),
        );
        let paths = os_core::striker_archetype_names(ps.id);
        let starter = s.week1_starter_card(role);
        for (choice_idx, cid) in crate::state::week1_starter_choices(ps.id)
            .into_iter()
            .enumerate()
        {
            let selected = cid == starter;
            let path = (0..3)
                .find(|&i| os_core::archetype_cards_for_path(ps.id, i).contains(&cid))
                .unwrap_or(0);
            let (x, top, width, height) = signature_cell(choice_idx);
            let path_color = if selected { ACCENT_GOLD } else { PAPER_BG };
            let spec = striker_move_ccg_spec(
                a,
                cid,
                CardOwner::Striker(role),
                Some(arena_st),
                width,
                height,
                true,
                false,
                1,
                Some((paths[path].to_uppercase(), path_color)),
                false,
            );
            if selected {
                c.spawn((
                    area(x - 3., top - 3., width + 6., height + 37.),
                    BackgroundColor(PINK),
                    BorderRadius::all(Val::Px(14.)),
                    PickingBehavior::IGNORE,
                ))
                .with_children(|frame| {
                    frame.spawn((
                        Node {
                            justify_content: JustifyContent::Center,
                            ..area(3., height + 3., width, 34.)
                        },
                        PickingBehavior::IGNORE,
                    ))
                    .with_child((
                        Text::new("SELECTED"),
                        txt(&f.display, 18.),
                        TextColor(Color::WHITE),
                        PickingBehavior::IGNORE,
                    ));
                });
            }
            c.spawn(area(x, top, width, height)).with_children(|slot| {
                spawn_ccg_card(
                    slot,
                    f,
                    a,
                    ui_mats,
                    spec,
                    RlSelectStarterCardBtn {
                        slot: role,
                        choice_idx,
                    },
                );
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{portrait_cell, signature_cell};

    #[test]
    fn every_starter_and_its_selection_tab_fit_on_the_stage() {
        for striker in os_core::all_strikers() {
            let ids = crate::state::week1_starter_choices(striker);
            for i in 0..ids.len() {
                let (x, y, w, h) = signature_cell(i);
                assert!(x >= 950. && x+w <= 1542. && y > 190. && y+h+34. < 900.,
                        "{striker:?} signature {i}");
                for j in 0..i {
                    let (x0, y0, _, _) = signature_cell(j);
                    assert!((x0-x).abs() >= w+6. || (y0-y).abs() >= h+37.);
                }
            }
        }
    }

    #[test]
    fn draft_buttons_clear_the_heading_hint_and_other_portraits() {
        for count in [15, os_core::all_strikers().len(), 22] {
            let mut cells: Vec<(f32, f32)> = Vec::new();
            for i in 0..count {
                let (x, y, size) = portrait_cell(i, count);
                assert!(x >= 418. && x + size <= 906.);
                assert!(y >= 640. && y + size <= 853.);
                assert!(size * 0.8 >= 44., "small touch target at 720p");
                for &(left, top) in &cells {
                    assert!((x - left).abs() > size || (y - top).abs() > size);
                }
                cells.push((x, y));
            }
        }
    }
}
