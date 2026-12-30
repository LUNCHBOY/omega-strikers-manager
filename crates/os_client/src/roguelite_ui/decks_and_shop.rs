use bevy::prelude::*;
use os_core::{awakening_def, stat_grade, CardId, CardOwner, RoleSlot, RunOutcome, TeamSide};

use crate::interactions::UiHoverMat;
use crate::pixel_art::PixelArtAssets;
use crate::state::MatchResource;
use crate::theme::{
    txt, UiFonts, ACCENT_CLUB, ACCENT_EMERALD, ACCENT_GOLD, ACCENT_VIOLET,
    AHTEN_BORDER, AHTEN_CARD, AHTEN_CARD_HOVER, AHTEN_INK, AHTEN_INK_SOFT, AHTEN_SHELL,
    AHTEN_SURFACE, COL_END, COL_PWR, COL_RES, COL_SPD, COL_WIT, PAPER_BG,
};
use crate::ui_style::{
    stat_gauge_material, strike_btn_material, sub_panel_material, PersonaUiMaterial,
};

use super::ccg_card::{
    coach_card_ccg_spec, relic_ccg_spec, spawn_ccg_card, striker_move_ccg_spec,
};
use super::{
    grade_color, spawn_backdrop_layer, spawn_season_top_nav, striker_accent_color,
    RlBuyCoachCardBtn, RlBuyRelicBtn, RlDeckTabCoachBtn, RlDeckTabStrikerBtn, RlShopCutBasicBtn,
    RlShopSlotBtn, RlShopUpgradeCardBtn, RlToggleCoachGenderBtn, DARK_TEXT,
};

#[derive(Component)]
struct InertDeckCardMarker;

const SHOP_CORAL: Color = Color::srgb(1.0, 0.62, 0.69);

pub fn render_squad_decks(
    parent: &mut ChildBuilder,
    match_res: &MatchResource,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    spawn_backdrop_layer(parent, pixel_assets.bg_clubhouse_lounge.clone(), 0.14);
    spawn_season_top_nav(parent, match_res, fonts, pixel_assets, ui_mats);

    let club = &match_res.club;
    let viewing_coach = match_res.deck_view_coach;
    let active_slot = match_res.deck_builder_slot;

    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_grow: 1.0,
            flex_basis: Val::Px(0.0),
            min_height: Val::Px(0.0),
            padding: UiRect::new(Val::Px(18.0), Val::Px(18.0), Val::Px(10.0), Val::Px(12.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(10.0),
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|body| {
            // Sub-Selector Strip: 3 Strikers + Coach Playbook
            body.spawn(Node {
                width: Val::Percent(100.0),
                height: Val::Px(38.0),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|sub| {
                for role in RoleSlot::ALL {
                    let ps = &club.strikers[role.index()];
                    let sname = os_core::striker_template(ps.id).name.to_uppercase();
                    let is_sel = !viewing_coach && active_slot == role;
                    let s_acc = striker_accent_color(ps.id);
                    let fill = if is_sel { s_acc } else { AHTEN_CARD };
                    let border = if is_sel { PAPER_BG } else { AHTEN_BORDER };
                    sub.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(fill, s_acc, border))),
                        Node {
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: fill,
                            hover_fill: if is_sel { s_acc } else { AHTEN_CARD_HOVER },
                            base_border: border,
                            hover_border: PAPER_BG,
                        },
                        RlDeckTabStrikerBtn(role),
                    ))
                    .with_child((
                        Text::new(format!("{} ({})", sname, ps.deck.len())),
                        txt(&fonts.display, 17.0),
                        TextColor(if is_sel { DARK_TEXT } else { AHTEN_INK }),
                    ));
                }

                let coach_sel = viewing_coach;
                let c_fill = if coach_sel { ACCENT_GOLD } else { AHTEN_CARD };
                let c_border = if coach_sel { PAPER_BG } else { AHTEN_BORDER };
                sub.spawn((
                    Button,
                    MaterialNode(ui_mats.add(strike_btn_material(
                        c_fill,
                        ACCENT_VIOLET,
                        c_border,
                    ))),
                    Node {
                        padding: UiRect::axes(Val::Px(16.0), Val::Px(7.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    UiHoverMat {
                        base_fill: c_fill,
                        hover_fill: if coach_sel {
                            ACCENT_GOLD
                        } else {
                            AHTEN_CARD_HOVER
                        },
                        base_border: c_border,
                        hover_border: PAPER_BG,
                    },
                    RlDeckTabCoachBtn,
                ))
                .with_child((
                    Text::new(format!("COACH ({})", club.manager_deck.len())),
                    txt(&fonts.display, 17.0),
                    TextColor(if coach_sel { DARK_TEXT } else { ACCENT_GOLD }),
                ));
            });

            // Split Showcase + CCG Card Gallery
            body.spawn(Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                min_height: Val::Px(0.0),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(14.0),
                overflow: Overflow::clip(),
                ..default()
            })
            .with_children(|split| {
                if viewing_coach {
                    render_coach_showcase_left(split, match_res, fonts, pixel_assets, ui_mats);
                    render_coach_playbook_gallery(split, match_res, fonts, pixel_assets, ui_mats);
                } else {
                    render_striker_showcase_left(
                        split,
                        match_res,
                        active_slot,
                        fonts,
                        pixel_assets,
                        ui_mats,
                    );
                    render_striker_deck_gallery(
                        split,
                        match_res,
                        active_slot,
                        fonts,
                        pixel_assets,
                        ui_mats,
                    );
                }
            });
        });
}

fn render_striker_showcase_left(
    parent: &mut ChildBuilder,
    match_res: &MatchResource,
    slot: RoleSlot,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    let ps = &match_res.club.strikers[slot.index()];
    let tpl = os_core::striker_template(ps.id);
    let s_accent = striker_accent_color(ps.id);
    let xp_ratio = (ps.career_xp as f32 / ps.xp_for_next_level().max(1) as f32).clamp(0.05, 1.0);

    parent
        .spawn((
            MaterialNode(ui_mats.add(sub_panel_material(
                AHTEN_SHELL,
                s_accent,
                AHTEN_BORDER,
                5.0,
            ))),
            Node {
                width: Val::Px(336.0),
                flex_shrink: 0.0,
                height: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(16.0), Val::Px(14.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(32.),
                overflow: Overflow::clip(),
                ..default()
            },
        ))
        .with_children(|col| {
            // Hero Bust + Identity
            col.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(12.0),
                ..default()
            })
            .with_children(|top| {
                top.spawn((
                    ImageNode::new(pixel_assets.striker_bust_hd(ps.id)),
                    Node {
                        width: Val::Px(138.0),
                        height: Val::Px(138.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                ));
                top.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: Val::Px(0.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    ..default()
                })
                .with_children(|meta| {
                    meta.spawn((
                        Text::new(slot.display_role_name().to_uppercase()),
                        txt(&fonts.display, 14.0),
                        TextColor(s_accent),
                    ));
                    meta.spawn((
                        Text::new(tpl.name.to_uppercase()),
                        txt(&fonts.display, 24.0),
                        TextColor(AHTEN_INK),
                    ));
                    meta.spawn((
                        Text::new(format!(
                            "LV {} · {}/{} XP",
                            ps.level,
                            ps.career_xp,
                            ps.xp_for_next_level()
                        )),
                        txt(&fonts.display, 14.0),
                        TextColor(ACCENT_GOLD),
                    ));
                    meta.spawn((
                        MaterialNode(ui_mats.add(stat_gauge_material(s_accent, 1.0, xp_ratio))),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(6.0),
                            ..default()
                        },
                    ));
                });
            });

            // 5 Segmented Stat Gauges
            let stat_rows = [
                ("POWER", ps.stats.power, COL_PWR, pixel_assets.stat_pwr_icon.clone()),
                ("SPEED", ps.stats.speed, COL_SPD, pixel_assets.stat_spd_icon.clone()),
                (
                    "RESILIENCE",
                    ps.stats.resilience,
                    COL_RES,
                    pixel_assets.stat_res_icon.clone(),
                ),
                (
                    "ENDURANCE",
                    ps.stats.endurance,
                    COL_END,
                    pixel_assets.stat_end_icon.clone(),
                ),
                ("WIT", ps.stats.wit, COL_WIT, pixel_assets.stat_wit_icon.clone()),
            ];
            col.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(7.0),
                ..default()
            })
            .with_children(|bars| {
                for (name, val, col_bar, icon) in stat_rows {
                    let gr = stat_grade(val);
                    let ratio = (val / 120.0).clamp(0.08, 1.0);
                    bars.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(3.0),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|lbl| {
                            lbl.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(5.0),
                                ..default()
                            })
                            .with_children(|l| {
                                l.spawn((
                                    ImageNode::new(icon),
                                    Node {
                                        width: Val::Px(13.0),
                                        height: Val::Px(13.0),
                                        ..default()
                                    },
                                ));
                                l.spawn((
                                    Text::new(name),
                                    txt(&fonts.bold, 17.0),
                                    TextColor(AHTEN_INK),
                                ));
                            });
                            lbl.spawn((
                                Text::new(format!("{:.0} ({})", val, gr)),
                                txt(&fonts.display, 17.0),
                                TextColor(grade_color(gr)),
                            ));
                        });

                        row.spawn((
                            MaterialNode(ui_mats.add(stat_gauge_material(col_bar, 6.0, ratio))),
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(7.0),
                                ..default()
                            },
                        ));
                    });
                }
            });

            // Awakenings & Active Pair Bonds
            col.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|bot| {
                bot.spawn((
                    Text::new("AWAKENINGS & BONDS"),
                    txt(&fonts.display, 14.0),
                    TextColor(ACCENT_CLUB),
                ));
                for &aid in &ps.awakenings {
                    let def = awakening_def(aid);
                    bot.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                            border: UiRect::left(Val::Px(3.0)),
                            ..default()
                        },
                        BackgroundColor(AHTEN_SURFACE),
                        BorderColor(ACCENT_VIOLET),
                    ))
                    .with_child((
                        Text::new(format!("{}: {}", def.name.to_uppercase(), def.summary)),
                        txt(&fonts.bold, 14.0),
                        TextLayout::new_with_linebreak(LineBreak::WordBoundary),
                        TextColor(AHTEN_INK),
                    ));
                }

                for bond in match_res
                    .club
                    .bonds
                    .iter()
                    .filter(|b| b.a == ps.id || b.b == ps.id)
                {
                    let partner = if bond.a == ps.id { bond.b } else { bond.a };
                    let pname = os_core::striker_template(partner).name.to_uppercase();
                    bot.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        },
                        BackgroundColor(AHTEN_SURFACE),
                    ))
                    .with_children(|br| {
                        br.spawn((
                            Text::new(pname),
                            txt(&fonts.bold, 14.0),
                            TextColor(AHTEN_INK),
                        ));
                        br.spawn((
                            Text::new(format!("LV {}/3", bond.level)),
                            txt(&fonts.display, 14.0),
                            TextColor(if bond.level >= 3 {
                                ACCENT_GOLD
                            } else {
                                ACCENT_EMERALD
                            }),
                        ));
                    });
                }
            });
        });
}

fn render_striker_deck_gallery(
    parent: &mut ChildBuilder,
    match_res: &MatchResource,
    slot: RoleSlot,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    let ps = &match_res.club.strikers[slot.index()];
    let arena_st = match_res.match_state.arena.striker(TeamSide::Player, slot);

    let mut groups: Vec<(CardId, bool, usize)> = Vec::new();
    let mut add=|id,upgraded|{
        if let Some(g)=groups.iter_mut().find(|g|g.0==id && g.1==upgraded){g.2+=1;}else{groups.push((id,upgraded,1));}
    };
    if match_res.reserve_open {
        for &(id, upgraded) in &ps.reserve {add(id,upgraded);}
    } else {
        for (i,&id) in ps.deck.iter().enumerate(){
            let n=ps.deck[..i].iter().filter(|&&c|c==id).count();
            add(id,ps.is_copy_upgraded(id,n));
        }
        groups.sort_by_key(|g|g.0.is_starter_default());
    }
    let pages=groups.len().div_ceil(10).max(1);
    let page=match_res.deck_page.min(pages-1);
    parent
        .spawn((
            MaterialNode(ui_mats.add(sub_panel_material(
                AHTEN_SHELL,
                ACCENT_CLUB,
                AHTEN_BORDER,
                4.0,
            ))),
            Node {
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                min_width: Val::Px(0.0),
                height: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                overflow: Overflow::clip(),
                ..default()
            },
        ))
        .with_children(|gal| {
            gal.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|hdr| {
                hdr.spawn((Text::new(format!("ACTIVE  {}/14     RESERVE  {}",ps.deck.len(),ps.reserve.len())),txt(&fonts.display,16.),TextColor(PAPER_BG)));
                for (i,path) in os_core::striker_archetype_names(ps.id).iter().enumerate(){
                    deck_button(hdr,fonts,&path.to_uppercase(),DeckAction::Path(i),i==ps.path);
                }
                if pages>1 {deck_button(hdr,fonts,&format!("PAGE  {}/{}  >",page+1,pages),DeckAction::Page((page+1)%pages),false);}
                deck_button(hdr,fonts,if match_res.reserve_open{"VIEW ACTIVE"}else{"VIEW RESERVE"},DeckAction::Toggle,false);
            });
            gal.spawn((
                Text::new(if match_res.reserve_open {"Select a reserve card to return it to play. You can field up to four copies."}
                    else {"Your selected path guides the first reward pick. Select a signature card to bench it. Cut basics at the shop."}),
                txt(&fonts.bold,18.),TextColor(AHTEN_INK_SOFT),
            ));
            if groups.is_empty(){
                gal.spawn((Text::new("No cards in reserve yet."),txt(&fonts.display,22.),TextColor(ACCENT_GOLD)));
            }
            gal.spawn(Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                min_height: Val::Px(0.0),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                align_content: AlignContent::FlexStart,
                column_gap: Val::Px(12.0),
                row_gap: Val::Px(10.0),
                overflow: Overflow::clip(),
                ..default()
            })
            .with_children(|grid| {
                // Five columns and two rows fit the full ten-card page. Give
                // a single row more room for descriptions and artwork.
                let card_height = if groups.len() <= 5 { 360.0 } else { 298.0 };
                for (cid, upg, cnt) in groups.into_iter().skip(page*10).take(10) {
                    let mut spec = striker_move_ccg_spec(
                        pixel_assets,
                        cid,
                        CardOwner::Striker(slot),
                        Some(arena_st),
                        224.0,
                        card_height,
                        !cid.is_starter_default(),
                        upg,
                        cnt,
                        None,
                        false,
                    );
                    spec.interactive = if match_res.reserve_open {
                        ps.deck.len()<14 && ps.deck.iter().filter(|&&id|id==cid).count()<4
                    }else{!cid.is_starter_default() && ps.deck.len()>5};
                    spec.disabled=match_res.reserve_open && !spec.interactive;
                    spawn_ccg_card(
                        grid,
                        fonts,
                        pixel_assets,
                        ui_mats,
                        spec,
                        DeckAction::Move(cid,upg),
                    );
                }
            });
        });
}

fn render_coach_showcase_left(
    parent: &mut ChildBuilder,
    match_res: &MatchResource,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    let club = &match_res.club;
    let hand_sz = match_res.match_state.player_coach.deck.hand_limit;

    parent
        .spawn((
            MaterialNode(ui_mats.add(sub_panel_material(
                AHTEN_SHELL,
                ACCENT_GOLD,
                AHTEN_BORDER,
                5.0,
            ))),
            Node {
                width: Val::Px(336.0),
                flex_shrink: 0.0,
                height: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(16.0), Val::Px(14.0)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                overflow: Overflow::clip(),
                ..default()
            },
        ))
        .with_children(|col| {
            col.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(12.0),
                ..default()
            })
            .with_children(|top| {
                top.spawn((
                    ImageNode::new(pixel_assets.coach_bust_hd(TeamSide::Player, club.coach_gender)),
                    Node {
                        width: Val::Px(132.0),
                        height: Val::Px(132.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                ));
                top.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: Val::Px(0.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|meta| {
                    meta.spawn((
                        Text::new("HEAD COACH"),
                        txt(&fonts.display, 23.0),
                        TextColor(AHTEN_INK),
                    ));
                    meta.spawn((
                        Text::new(format!(
                            "PLAYBOOK: {} · HAND: {}",
                            club.manager_deck.len(),
                            hand_sz
                        )),
                        txt(&fonts.bold, 11.0),
                        TextColor(ACCENT_CLUB),
                    ));
                    meta.spawn((
                        Button,
                        MaterialNode(ui_mats.add(strike_btn_material(
                            AHTEN_CARD,
                            ACCENT_GOLD,
                            AHTEN_BORDER,
                        ))),
                        Node {
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                            align_self: AlignSelf::FlexStart,
                            ..default()
                        },
                        UiHoverMat {
                            base_fill: AHTEN_CARD,
                            hover_fill: ACCENT_CLUB,
                            base_border: AHTEN_BORDER,
                            hover_border: PAPER_BG,
                        },
                        RlToggleCoachGenderBtn,
                    ))
                    .with_child((
                        Text::new(format!(
                            "COACH: {}",
                            club.coach_gender.label().to_uppercase()
                        )),
                        txt(&fonts.bold, 10.0),
                        TextColor(AHTEN_INK),
                    ));
                });
            });

            // Owned Coach Relics List
            col.spawn(Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                min_height: Val::Px(0.0),
                padding: UiRect::top(Val::Px(10.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                overflow: Overflow::clip(),
                ..default()
            })
            .with_children(|rel| {
                rel.spawn((
                    Text::new(format!("RELICS ({})", club.relics.len())),
                    txt(&fonts.display, 12.5),
                    TextColor(ACCENT_GOLD),
                ));
                if club.relics.is_empty() {
                    rel.spawn((
                        Text::new("NONE"),
                        txt(&fonts.bold, 11.0),
                        TextColor(AHTEN_INK_SOFT),
                    ));
                } else {
                    for &r in &club.relics {
                        rel.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                                border: UiRect::left(Val::Px(3.0)),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(2.0),
                                ..default()
                            },
                            BackgroundColor(AHTEN_SURFACE),
                            BorderColor(ACCENT_GOLD),
                        ))
                        .with_children(|item| {
                            item.spawn((
                                Text::new(r.name().to_uppercase()),
                                txt(&fonts.display, 11.0),
                                TextColor(ACCENT_GOLD),
                            ));
                            item.spawn((
                                Text::new(r.short_desc()),
                                txt(&fonts.regular, 9.8),
                                TextLayout::new_with_linebreak(LineBreak::WordBoundary),
                                TextColor(AHTEN_INK_SOFT),
                            ));
                        });
                    }
                }
            });
        });
}

fn render_coach_playbook_gallery(
    parent: &mut ChildBuilder,
    match_res: &MatchResource,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    let club = &match_res.club;
    let mut distinct: Vec<(CardId, usize)> = Vec::new();
    for &cid in &club.manager_deck {
        if let Some(entry) = distinct.iter_mut().find(|(c, _)| *c == cid) {
            entry.1 += 1;
        } else {
            distinct.push((cid, 1));
        }
    }

    parent
        .spawn((
            MaterialNode(ui_mats.add(sub_panel_material(
                AHTEN_SHELL,
                ACCENT_VIOLET,
                AHTEN_BORDER,
                4.0,
            ))),
            Node {
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                min_width: Val::Px(0.0),
                height: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                overflow: Overflow::clip(),
                ..default()
            },
        ))
        .with_children(|gal| {
            gal.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|hdr| {
                hdr.spawn((
                    Text::new(format!("PLAYBOOK · {} CARDS", club.manager_deck.len())),
                    txt(&fonts.display, 16.0),
                    TextColor(AHTEN_INK),
                ));
            });

            gal.spawn(Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                min_height: Val::Px(0.0),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                align_content: AlignContent::FlexStart,
                column_gap: Val::Px(14.0),
                row_gap: Val::Px(12.0),
                overflow: Overflow::clip(),
                ..default()
            })
            .with_children(|grid| {
                let (w, h) = match distinct.len() {
                    0..=4 => (280.0, 360.0),
                    5..=10 => (222.0, 300.0),
                    _ => (180.0, 214.0),
                };
                for (cid, cnt) in distinct {
                    let mut spec = coach_card_ccg_spec(
                        pixel_assets,
                        cid,
                        w,
                        h,
                        true,
                        cnt,
                        None,
                        false,
                    );
                    spec.interactive = false;
                    spawn_ccg_card(
                        grid,
                        fonts,
                        pixel_assets,
                        ui_mats,
                        spec,
                        InertDeckCardMarker,
                    );
                }
            });
        });
}

pub fn render_club_shop(
    parent: &mut ChildBuilder,
    match_res: &MatchResource,
    fonts: &UiFonts,
    pixel_assets: &PixelArtAssets,
    ui_mats: &mut Assets<PersonaUiMaterial>,
) {
    spawn_backdrop_layer(parent, pixel_assets.bg_pro_shop.clone(), 0.12);
    spawn_season_top_nav(parent, match_res, fonts, pixel_assets, ui_mats);

    let Some(ref run) = match_res.season_run else {
        return;
    };
    let club = &match_res.club;
    let shop = &run.shop;
    let in_progress = run.outcome == RunOutcome::InProgress;

    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_grow: 1.0,
            flex_basis: Val::Px(0.0),
            min_height: Val::Px(0.0),
            padding: UiRect::new(Val::Px(18.0), Val::Px(18.0), Val::Px(8.0), Val::Px(10.0)),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            row_gap: Val::Px(8.0),
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|body| {
            if let Some(ref msg) = match_res.season_banner_msg {
                body.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(24.0),
                        flex_shrink: 0.0,
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(2.0)),
                        border: UiRect::left(Val::Px(3.0)),
                        align_items: AlignItems::Center,
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.05, 0.14, 0.14, 0.94)),
                    BorderColor(ACCENT_GOLD),
                ))
                .with_child((
                    Text::new(msg.clone()),
                    txt(&fonts.bold, 16.0),
                    TextColor(ACCENT_GOLD),
                ));
            }

            // 1. Top Counter: 2 Coach Relic CCG Cards + 2 Coach Tactic CCG Cards (340px tall)
            body.spawn((
                MaterialNode(ui_mats.add(sub_panel_material(
                    AHTEN_SHELL,
                    ACCENT_GOLD,
                    AHTEN_BORDER,
                    4.5,
                ))),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(340.0),
                    flex_shrink: 0.0,
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .with_children(|top| {
                top.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn((
                        Text::new("PRO SHOP"),
                        txt(&fonts.display, 21.0),
                        TextColor(ACCENT_GOLD),
                    ));
                    hdr.spawn((
                        Text::new(format!("{} CR", club.club_funds)),
                        txt(&fonts.display, 19.0),
                        TextColor(ACCENT_EMERALD),
                    ));
                });

                top.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_grow: 1.0,
                    flex_basis: Val::Px(0.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(16.0),
                    ..default()
                })
                .with_children(|row| {
                    for (idx, &(relic, price, sold)) in shop.relics.iter().enumerate() {
                        let sold = sold || club.relics.contains(&relic);
                        let afford = in_progress && !sold && club.club_funds >= price;
                        let spec = relic_ccg_spec(
                            pixel_assets,
                            relic,
                            price,
                            sold,
                            afford,
                            344.0,
                            278.0,
                        );
                        spawn_ccg_card(
                            row,
                            fonts,
                            pixel_assets,
                            ui_mats,
                            spec,
                            RlBuyRelicBtn(idx),
                        );
                    }

                    for (idx, &(cid, price, sold)) in shop.coach_cards.iter().enumerate() {
                        let afford = in_progress && !sold && club.club_funds >= price;
                        let footer = if sold {
                            ("SOLD".to_string(), AHTEN_INK_SOFT)
                        } else if afford {
                            (format!("BUY {} CR", price), ACCENT_CLUB)
                        } else {
                            (format!("{} CR", price), SHOP_CORAL)
                        };
                        let mut spec = coach_card_ccg_spec(
                            pixel_assets,
                            cid,
                            344.0,
                            278.0,
                            false,
                            1,
                            Some(footer),
                            sold || !afford,
                        );
                        spec.cost_label = if sold {
                            "SOLD".to_string()
                        } else {
                            format!("{} CR", price)
                        };
                        spec.interactive = !sold;
                        spawn_ccg_card(
                            row,
                            fonts,
                            pixel_assets,
                            ui_mats,
                            spec,
                            RlBuyCoachCardBtn(idx),
                        );
                    }
                });
            });

            // 2. Bottom Striker Forge: Upgrade (+) & Cut Basic Vertical CCG Cards
            let forge_slot = match_res.shop_target_slot;
            let ps = &club.strikers[forge_slot.index()];
            let arena_st = match_res
                .match_state
                .arena
                .striker(TeamSide::Player, forge_slot);

            body.spawn((
                MaterialNode(ui_mats.add(sub_panel_material(
                    AHTEN_SHELL,
                    ACCENT_CLUB,
                    AHTEN_BORDER,
                    4.5,
                ))),
                Node {
                    width: Val::Percent(100.0),
                    flex_grow: 1.0,
                    flex_basis: Val::Px(0.0),
                    min_height: Val::Px(0.0),
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    row_gap: Val::Px(6.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .with_children(|forge| {
                // Forge Header + Striker Switcher
                forge
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(32.0),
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
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|left| {
                            left.spawn((
                                Text::new("FORGE"),
                                txt(&fonts.display, 19.0),
                                TextColor(ACCENT_EMERALD),
                            ));
                            for role in RoleSlot::ALL {
                                let st = &club.strikers[role.index()];
                                let sname = os_core::striker_template(st.id).name.to_uppercase();
                                let sel = role == forge_slot;
                                let fill = if sel { ACCENT_CLUB } else { AHTEN_CARD };
                                left.spawn((
                                    Button,
                                    MaterialNode(ui_mats.add(strike_btn_material(
                                        fill,
                                        ACCENT_GOLD,
                                        if sel { PAPER_BG } else { AHTEN_BORDER },
                                    ))),
                                    Node {
                                        padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)),
                                        ..default()
                                    },
                                    UiHoverMat {
                                        base_fill: fill,
                                        hover_fill: if sel {
                                            ACCENT_CLUB
                                        } else {
                                            AHTEN_CARD_HOVER
                                        },
                                        base_border: if sel { PAPER_BG } else { AHTEN_BORDER },
                                        hover_border: PAPER_BG,
                                    },
                                    RlShopSlotBtn(role),
                                ))
                                .with_child((
                                    Text::new(format!("{} ({})", sname, st.deck.len())),
                                    txt(&fonts.display, 16.0),
                                    TextColor(if sel { DARK_TEXT } else { AHTEN_INK }),
                                ));
                            }
                        });
                    });

                // Split Row: Left Upgradable CCG Cards | Right Cuttable Basic CCG Cards
                forge
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        min_height: Val::Px(0.0),
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(16.0),
                        align_items: AlignItems::Center,
                        overflow: Overflow::clip(),
                        ..default()
                    })
                    .with_children(|cols| {
                        let mut upg_cands: Vec<CardId> = Vec::new();
                        for &cid in &ps.deck {
                            if !upg_cands.contains(&cid) {
                                let total = ps.deck.iter().filter(|&&c| c == cid).count();
                                if ps.upgraded_count(cid) < total {
                                    upg_cands.push(cid);
                                }
                            }
                        }
                        upg_cands.sort_by_key(|c| if c.is_starter_default() { 1 } else { 0 });

                        cols.spawn(Node {
                            flex_grow: 1.35,
                            flex_basis: Val::Px(0.0),
                            height: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::SpaceBetween,
                            row_gap: Val::Px(6.0),
                            overflow: Overflow::clip(),
                            ..default()
                        })
                        .with_children(|ucol| {
                            let pages=upg_cands.len().div_ceil(4).max(1);
                            let page=match_res.shop_page.min(pages-1);
                            ucol.spawn(Node{height:Val::Px(31.),align_items:AlignItems::Center,column_gap:Val::Px(14.),..default()}).with_children(|hdr|{
                                hdr.spawn((Text::new("UPGRADE MOVE   /   ONCE PER WEEK"),txt(&fonts.display,18.),TextColor(ACCENT_GOLD)));
                                if pages>1 && !shop.upgrade_used {
                                    for i in 0..pages{deck_button(hdr,fonts,&format!("{}",i+1),DeckAction::Page(i),page==i);}
                                }
                            });
                            ucol.spawn(Node {
                                width: Val::Percent(100.0),
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(12.0),
                                overflow: Overflow::clip(),
                                ..default()
                            })
                            .with_children(|urow| {
                                if shop.upgrade_used {
                                    urow.spawn((
                                        Node {
                                            width: Val::Percent(100.0),
                                            height: Val::Px(260.0),
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        },
                                        BackgroundColor(AHTEN_SURFACE),
                                    ))
                                    .with_child((
                                        Text::new("UPGRADE USED"),
                                        txt(&fonts.display, 15.0),
                                        TextColor(ACCENT_EMERALD),
                                    ));
                                } else {
                                    for &cid in upg_cands.iter().skip(page * 4).take(4) {
                                        let can_upg =
                                            in_progress && club.club_funds >= shop.upgrade_price;
                                        let footer = if can_upg {
                                            (
                                                format!("UPGRADE  {} CR", shop.upgrade_price),
                                                ACCENT_GOLD,
                                            )
                                        } else {
                                            (format!("{} CR", shop.upgrade_price), SHOP_CORAL)
                                        };
                                        let spec = striker_move_ccg_spec(
                                            pixel_assets,
                                            cid,
                                            CardOwner::Striker(forge_slot),
                                            Some(arena_st),
                                            192.0,
                                            282.0,
                                            false,
                                            false,
                                            1,
                                            Some(footer),
                                            !can_upg,
                                        );
                                        spawn_ccg_card(
                                            urow,
                                            fonts,
                                            pixel_assets,
                                            ui_mats,
                                            spec,
                                            RlShopUpgradeCardBtn(cid),
                                        );
                                    }
                                }
                            });
                        });

                        let mut basic_cands: Vec<(CardId, usize)> = Vec::new();
                        for &cid in &[CardId::BasicSmack, CardId::BasicDash, CardId::BasicBlock] {
                            let cnt = ps.deck.iter().filter(|&&c| c == cid).count();
                            if cnt > 0 {
                                basic_cands.push((cid, cnt));
                            }
                        }

                        cols.spawn((
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                height: Val::Percent(100.0),
                                padding: UiRect::left(Val::Px(14.0)),
                                border: UiRect::left(Val::Px(2.0)),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::SpaceBetween,
                                row_gap: Val::Px(6.0),
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BorderColor(AHTEN_BORDER),
                        ))
                        .with_children(|ccol| {
                            ccol.spawn(Node {
                                height: Val::Px(31.0),
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_child((
                                Text::new("REMOVE BASIC CARD"),
                                txt(&fonts.display, 18.0),
                                TextColor(SHOP_CORAL),
                            ));
                            ccol.spawn(Node {
                                width: Val::Percent(100.0),
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(12.0),
                                overflow: Overflow::clip(),
                                ..default()
                            })
                            .with_children(|crow| {
                                if basic_cands.is_empty() || ps.deck.len() <= 6 {
                                    crow.spawn((
                                        Text::new("MIN 6 CARDS"),
                                        txt(&fonts.display, 13.0),
                                        TextColor(AHTEN_INK_SOFT),
                                    ));
                                } else {
                                    for (cid, cnt) in basic_cands {
                                        let can_cut = in_progress
                                            && ps.deck.len() > 6
                                            && club.club_funds >= shop.cut_base_price;
                                        let footer = if can_cut {
                                            (format!("CUT {} CR", shop.cut_base_price), SHOP_CORAL)
                                        } else {
                                            (format!("{} CR", shop.cut_base_price), AHTEN_INK_SOFT)
                                        };
                                        let spec = striker_move_ccg_spec(
                                            pixel_assets,
                                            cid,
                                            CardOwner::Striker(forge_slot),
                                            Some(arena_st),
                                            176.0,
                                            282.0,
                                            false,
                                            false,
                                            cnt,
                                            Some(footer),
                                            !can_cut,
                                        );
                                        spawn_ccg_card(
                                            crow,
                                            fonts,
                                            pixel_assets,
                                            ui_mats,
                                            spec,
                                            RlShopCutBasicBtn(cid),
                                        );
                                    }
                                }
                            });
                        });
                    });
            });
        });
}

#[derive(Component,Clone,Copy)]
pub enum DeckAction { Path(usize), Toggle, Move(CardId,bool), Page(usize) }

fn deck_button(parent:&mut ChildBuilder,f:&UiFonts,label:&str,action:DeckAction,active:bool){
    parent.spawn((Button,action,Node{padding:UiRect::axes(Val::Px(12.),Val::Px(8.)),..default()},
        BackgroundColor(if active{ACCENT_CLUB}else{AHTEN_SURFACE})))
        .with_child((Text::new(label),txt(&f.display,16.),TextColor(if active{DARK_TEXT}else{PAPER_BG})));
}

pub fn handle_deck(mut s:ResMut<MatchResource>,q:Query<(&Interaction,&DeckAction),Changed<Interaction>>){
    if s.app_screen == crate::state::AppScreen::ClubShop {
        for (interaction, action) in &q {
            if *interaction==Interaction::Pressed {
                if let DeckAction::Page(page) = *action {s.shop_page=page; s.screen_dirty=true;}
            }
        }
        return;
    }
    if s.app_screen!=crate::state::AppScreen::SquadDecks || s.deck_view_coach {return;}
    for (interaction,a) in &q {
        if *interaction!=Interaction::Pressed {continue;}
        let slot=s.deck_builder_slot;
        match *a{
            DeckAction::Path(i)=>s.club.striker_mut(slot).path=i,
            DeckAction::Toggle=>{s.reserve_open=!s.reserve_open;s.deck_page=0;}
            DeckAction::Page(i)=>s.deck_page=i,
            DeckAction::Move(id,upgrade)=>{
                let reserve=s.reserve_open;
                let ps=s.club.striker_mut(slot);
                let changed=if reserve{
                    ps.reserve.iter().position(|v|*v==(id,upgrade)).is_some_and(|i|ps.field_copy(i))
                }else{ps.bench(id,upgrade)};
                if changed{s.sync_season_match_from_club();}
            }
        }
        s.screen_dirty=true;
        break;
    }
}
