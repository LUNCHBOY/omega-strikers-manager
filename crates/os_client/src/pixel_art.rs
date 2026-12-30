pub(crate) mod illustrations;
use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::prelude::*;
use os_core::{CardCategory, CoachGender, StrikerId, TeamSide};

#[derive(Clone)]
struct StrikerArt {
    use_portrait: bool,
    sheet: Handle<Image>,
    portrait: Handle<Image>,
    bust: Handle<Image>,
}

fn load_additional_strikers(
    portraits: &illustrations::Portraits,
    server: &AssetServer,
    data_dir: &std::path::Path,
) -> std::collections::HashMap<StrikerId, StrikerArt> {
    os_core::all_strikers()
        .into_iter()
        .filter_map(|id| {
            // The original roster keeps its named handles and dedicated pixel portraits.
            if matches!(
                id,
                StrikerId::Juliette
                    | StrikerId::Dubu
                    | StrikerId::Kai
                    | StrikerId::Estelle
                    | StrikerId::Era
                    | StrikerId::X
            ) {
                return None;
            }
            let slug = os_core::strikers::striker_slug(id);
            let path = format!("sprites/{slug}_sheet.png");
            let use_portrait = !data_dir.parent().is_some_and(|root| root.join(&path).is_file());
            let portrait = portraits.get(slug).map(|art| art.0.clone()).unwrap_or_default();
            let art = StrikerArt {
                use_portrait,
                sheet: if use_portrait {
                    portrait.clone()
                } else { server.load(path) },
                portrait: portrait.clone(),
                bust: portrait.clone(),
            };
            Some((id, art))
        })
        .collect()
}

#[derive(Resource, Clone)]
#[allow(dead_code)]
pub struct PixelArtAssets {
    additional_strikers: std::collections::HashMap<StrikerId, StrikerArt>,
    pub skylines: [Handle<Image>;3],
    pub perks: std::collections::HashMap<os_core::AwakeningId,Handle<Image>>,
    pub cards: std::collections::HashMap<os_core::CardId,Handle<Image>>,
    pub plays: std::collections::HashMap<os_core::CardId, crate::roguelite_ui::plays::PlayArt>,
    pub relics: std::collections::HashMap<os_core::CoachRelicId,Handle<Image>>,
    pub ahten_pitch: Handle<Image>,
    pub ahten_outer_deck: Handle<Image>,
    pub arena_markers_sheet: Handle<Image>,
    pub arena_markers_layout: Handle<TextureAtlasLayout>,
    pub core_sheet: Handle<Image>,
    pub core_layout: Handle<TextureAtlasLayout>,
    pub orb_sheet: Handle<Image>,
    pub orb_layout: Handle<TextureAtlasLayout>,
    pub barrier_sheet: Handle<Image>,
    pub barrier_layout: Handle<TextureAtlasLayout>,
    pub creation_sheet: Handle<Image>,
    pub creation_layout: Handle<TextureAtlasLayout>,
    pub projectiles_sheet: Handle<Image>,
    pub projectiles_layout: Handle<TextureAtlasLayout>,
    pub vfx_sheet: Handle<Image>,
    pub vfx_layout: Handle<TextureAtlasLayout>,
    pub vfx_slashes_sheet: Handle<Image>,
    pub vfx_elements_sheet: Handle<Image>,
    pub vfx_ceremony_sheet: Handle<Image>,
    pub vfx_grid4_layout: Handle<TextureAtlasLayout>,
    pub striker_layout: Handle<TextureAtlasLayout>,
    pub coach_layout: Handle<TextureAtlasLayout>,
    pub coach_emote_bubble_layout: Handle<TextureAtlasLayout>,
    pub card_frame_9slice: Handle<Image>,
    pub panel_frame_9slice: Handle<Image>,
    pub juliette_sheet: Handle<Image>,
    pub dubu_sheet: Handle<Image>,
    pub kai_sheet: Handle<Image>,
    pub estelle_sheet: Handle<Image>,
    pub era_sheet: Handle<Image>,
    pub x_sheet: Handle<Image>,
    pub coach_male_sheet: Handle<Image>,
    pub coach_female_sheet: Handle<Image>,
    pub coach_enemy_sheet: Handle<Image>,
    pub coach_emote_bubbles: Handle<Image>,
    pub juliette_portrait: Handle<Image>,
    pub dubu_portrait: Handle<Image>,
    pub kai_portrait: Handle<Image>,
    pub estelle_portrait: Handle<Image>,
    pub era_portrait: Handle<Image>,
    pub x_portrait: Handle<Image>,
    pub juliette_portrait_hd: Handle<Image>,
    pub dubu_portrait_hd: Handle<Image>,
    pub kai_portrait_hd: Handle<Image>,
    pub estelle_portrait_hd: Handle<Image>,
    pub era_portrait_hd: Handle<Image>,
    pub x_portrait_hd: Handle<Image>,
    pub juliette_bust_hd: Handle<Image>,
    pub dubu_bust_hd: Handle<Image>,
    pub kai_bust_hd: Handle<Image>,
    pub estelle_bust_hd: Handle<Image>,
    pub era_bust_hd: Handle<Image>,
    pub x_bust_hd: Handle<Image>,
    pub coach_male_bust_hd: Handle<Image>,
    pub coach_female_bust_hd: Handle<Image>,
    pub coach_enemy_bust_hd: Handle<Image>,
    pub bg_ensemble: Handle<Image>,
    pub season_logo: Handle<Image>,
    pub bg_title_stadium: Handle<Image>,
    pub bg_clubhouse_lounge: Handle<Image>,
    pub bg_pro_shop: Handle<Image>,
    pub bg_vs_stage: Handle<Image>,
    pub scorebug_plate: Handle<Image>,
    pub wing_left_plate: Handle<Image>,
    pub wing_right_plate: Handle<Image>,
    pub slash_cyan_plate: Handle<Image>,
    pub slash_crimson_plate: Handle<Image>,
    pub card_cyan_plate: Handle<Image>,
    pub card_violet_plate: Handle<Image>,
    pub hcard_cyan_plate: Handle<Image>,
    pub hcard_emerald_plate: Handle<Image>,
    pub stat_pwr_icon: Handle<Image>,
    pub stat_spd_icon: Handle<Image>,
    pub stat_res_icon: Handle<Image>,
    pub stat_end_icon: Handle<Image>,
    pub stat_wit_icon: Handle<Image>,
    pub cat_strike_icon: Handle<Image>,
    pub cat_rush_icon: Handle<Image>,
    pub cat_ranged_icon: Handle<Image>,
    pub cat_defense_icon: Handle<Image>,
    pub cat_tempo_icon: Handle<Image>,
    pub cat_coach_icon: Handle<Image>,
    pub ko_burst_icon: Handle<Image>,
    pub goal_crest_icon: Handle<Image>,
    pub barrier_hex_icon: Handle<Image>,
    pub mvp_crown_icon: Handle<Image>,
    pub role_goalie_icon: Handle<Image>,
    pub role_midfield_icon: Handle<Image>,
    pub role_striker_icon: Handle<Image>,
    pub stamina_bolt_icon: Handle<Image>,
    pub status_slot_bg: Handle<Image>,
    pub status_icons: std::collections::HashMap<os_core::StatusKind, Handle<Image>>,
    pub prop_sprites: std::collections::HashMap<String, Handle<Image>>,
}

impl PixelArtAssets {
    pub fn status_icon(&self, kind: os_core::StatusKind) -> Handle<Image> {
        self.status_icons
            .get(&kind)
            .cloned()
            .unwrap_or_else(|| self.status_slot_bg.clone())
    }

    pub fn prop_sprite(&self, slug: &str) -> Option<Handle<Image>> {
        self.prop_sprites.get(slug).cloned()
    }

    pub fn uses_portrait_marker(&self, id: StrikerId) -> bool {
        self.additional_strikers.get(&id).is_some_and(|a| a.use_portrait)
    }

    pub fn striker_sheet(&self, id: StrikerId) -> Handle<Image> {
        match id {
            StrikerId::Juliette => self.juliette_sheet.clone(),
            StrikerId::Dubu => self.dubu_sheet.clone(),
            StrikerId::Kai => self.kai_sheet.clone(),
            StrikerId::Estelle => self.estelle_sheet.clone(),
            StrikerId::Era => self.era_sheet.clone(),
            StrikerId::X => self.x_sheet.clone(),
            id => self.additional_strikers[&id].sheet.clone(),
        }
    }

    pub fn striker_portrait(&self, id: StrikerId) -> Handle<Image> {
        match id {
            StrikerId::Juliette => self.juliette_portrait.clone(),
            StrikerId::Dubu => self.dubu_portrait.clone(),
            StrikerId::Kai => self.kai_portrait.clone(),
            StrikerId::Estelle => self.estelle_portrait.clone(),
            StrikerId::Era => self.era_portrait.clone(),
            StrikerId::X => self.x_portrait.clone(),
            id => self.additional_strikers[&id].portrait.clone(),
        }
    }

    pub fn striker_portrait_hd(&self, id: StrikerId) -> Handle<Image> {
        match id {
            StrikerId::Juliette => self.juliette_portrait_hd.clone(),
            StrikerId::Dubu => self.dubu_portrait_hd.clone(),
            StrikerId::Kai => self.kai_portrait_hd.clone(),
            StrikerId::Estelle => self.estelle_portrait_hd.clone(),
            StrikerId::Era => self.era_portrait_hd.clone(),
            StrikerId::X => self.x_portrait_hd.clone(),
            id => self.additional_strikers[&id].portrait.clone(),
        }
    }

    pub fn striker_bust_hd(&self, id: StrikerId) -> Handle<Image> {
        match id {
            StrikerId::Juliette => self.juliette_bust_hd.clone(),
            StrikerId::Dubu => self.dubu_bust_hd.clone(),
            StrikerId::Kai => self.kai_bust_hd.clone(),
            StrikerId::Estelle => self.estelle_bust_hd.clone(),
            StrikerId::Era => self.era_bust_hd.clone(),
            StrikerId::X => self.x_bust_hd.clone(),
            id => self.additional_strikers[&id].bust.clone(),
        }
    }

    pub fn coach_sheet(&self, team: TeamSide, gender: CoachGender) -> Handle<Image> {
        match team {
            TeamSide::Opponent => self.coach_enemy_sheet.clone(),
            TeamSide::Player => match gender {
                CoachGender::Male => self.coach_male_sheet.clone(),
                CoachGender::Female => self.coach_female_sheet.clone(),
            },
        }
    }

    pub fn coach_bust_hd(&self, team: TeamSide, gender: CoachGender) -> Handle<Image> {
        match team {
            TeamSide::Opponent => self.coach_enemy_bust_hd.clone(),
            TeamSide::Player => match gender {
                CoachGender::Male => self.coach_male_bust_hd.clone(),
                CoachGender::Female => self.coach_female_bust_hd.clone(),
            },
        }
    }

    pub fn card_category_icon(&self, cat: CardCategory, is_coach: bool) -> Handle<Image> {
        if is_coach {
            return self.cat_coach_icon.clone();
        }
        match cat {
            CardCategory::StrikePlay => self.cat_strike_icon.clone(),
            CardCategory::RushPlay => self.cat_rush_icon.clone(),
            CardCategory::RangedPlay => self.cat_ranged_icon.clone(),
            CardCategory::DefensePlay => self.cat_defense_icon.clone(),
            CardCategory::TempoPlay => self.cat_tempo_icon.clone(),
            CardCategory::CoachTactic => self.cat_coach_icon.clone(),
        }
    }

    pub fn role_icon(&self, role: os_core::RoleSlot) -> Handle<Image> {
        match role {
            os_core::RoleSlot::Goalie => self.role_goalie_icon.clone(),
            os_core::RoleSlot::Midfield => self.role_midfield_icon.clone(),
            os_core::RoleSlot::Striker => self.role_striker_icon.clone(),
        }
    }
}

fn load_linear_ui_image(asset_server: &AssetServer, path: &str) -> Handle<Image> {
    asset_server.load_with_settings(path, |s: &mut ImageLoaderSettings| {
        s.sampler = ImageSampler::linear();
    })
}

fn load_linear(asset_server: &AssetServer, path: &str) -> Handle<Image> {
    load_linear_ui_image(asset_server, path)
}

pub fn load_pixel_art_assets(
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    data_dir: Res<crate::editor::DataDirResource>,
) {
    let striker_layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(128),
        4,
        10,
        None,
        None,
    ));
    let coach_layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(128),
        4,
        7,
        None,
        None,
    ));
    let coach_emote_bubble_layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(128),
        4,
        1,
        None,
        None,
    ));
    let core_layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(128),
        4,
        4,
        None,
        None,
    ));
    let orb_layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(256),
        4,
        1,
        None,
        None,
    ));
    let barrier_layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(128),
        3,
        1,
        None,
        None,
    ));
    let creation_layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(256),
        6,
        1,
        None,
        None,
    ));
    let projectiles_layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(256),
        4,
        4,
        None,
        None,
    ));
    let vfx_layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(256),
        4,
        3,
        None,
        None,
    ));
    let vfx_grid4_layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(256),
        4,
        4,
        None,
        None,
    ));
    let arena_markers_layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(256),
        4,
        2,
        None,
        None,
    ));

    let context = crate::roguelite_ui::art::ArtCtx::new(&asset_server, &data_dir.0);
    let portraits = illustrations::portraits(&context.assets_root, &mut images);
    let portrait = |slug: &str| portraits.get(slug).map(|art| art.0.clone()).unwrap_or_default();
    let assets = PixelArtAssets {
        additional_strikers: load_additional_strikers(&portraits, &asset_server, &data_dir.0),
        plays: context.plays(&mut images),
        skylines: ["lagoon","alpine","midnight"].map(|name|asset_server.load(format!("arena/{name}.png"))),
        perks: os_core::all_strikers().into_iter().flat_map(os_core::awakening_pool_for_striker).copied().map(|id|{
            let slug=crate::roguelite_ui::art::snake_case(&format!("{id:?}"));
            (id,asset_server.load(format!("ui/art/awakenings/{slug}.png")))
        }).collect(),
        cards: os_core::CardId::ALL_BUILTINS.iter().filter_map(|&id|
            crate::roguelite_ui::art::ArtCtx::new(&asset_server,&data_dir.0).card(id).map(|img|(id,img))).collect(),
        relics: os_core::CoachRelicId::ALL.into_iter().filter_map(|id|
            crate::roguelite_ui::art::ArtCtx::new(&asset_server,&data_dir.0).relic(id).map(|img|(id,img))).collect(),
        ahten_pitch: asset_server.load("arena/ahten_pitch.png"),
        ahten_outer_deck: asset_server.load("arena/ahten_outer_deck.png"),
        arena_markers_sheet: asset_server.load("sprites/arena_markers_sheet.png"),
        arena_markers_layout,
        core_sheet: asset_server.load("sprites/core_sheet.png"),
        core_layout,
        orb_sheet: asset_server.load("sprites/orb_sheet.png"),
        orb_layout,
        barrier_sheet: asset_server.load("sprites/barrier_sheet.png"),
        barrier_layout,
        creation_sheet: asset_server.load("sprites/creation_sheet.png"),
        creation_layout,
        projectiles_sheet: asset_server.load("sprites/projectiles_sheet.png"),
        projectiles_layout,
        vfx_sheet: asset_server.load("sprites/vfx_sheet.png"),
        vfx_layout,
        vfx_slashes_sheet: asset_server.load("sprites/vfx_slashes_impacts.png"),
        vfx_elements_sheet: asset_server.load("sprites/vfx_elements_beams.png"),
        vfx_ceremony_sheet: asset_server.load("sprites/vfx_ceremony_telegraphs.png"),
        vfx_grid4_layout,
        striker_layout,
        coach_layout,
        coach_emote_bubble_layout,
        card_frame_9slice: asset_server.load("ui/card_frame_9slice.png"),
        panel_frame_9slice: asset_server.load("ui/panel_frame_9slice.png"),
        juliette_sheet: asset_server.load("sprites/juliette_sheet.png"),
        dubu_sheet: asset_server.load("sprites/dubu_sheet.png"),
        kai_sheet: asset_server.load("sprites/kai_sheet.png"),
        estelle_sheet: asset_server.load("sprites/estelle_sheet.png"),
        era_sheet: asset_server.load("sprites/era_sheet.png"),
        x_sheet: asset_server.load("sprites/x_sheet.png"),
        coach_male_sheet: asset_server.load("sprites/coach_male_sheet.png"),
        coach_female_sheet: asset_server.load("sprites/coach_female_sheet.png"),
        coach_enemy_sheet: asset_server.load("sprites/coach_enemy_sheet.png"),
        coach_emote_bubbles: asset_server.load("sprites/coach_emote_bubbles.png"),
        juliette_portrait: asset_server.load("portraits/juliette.png"),
        dubu_portrait: asset_server.load("portraits/dubu.png"),
        kai_portrait: asset_server.load("portraits/kai.png"),
        estelle_portrait: asset_server.load("portraits/estelle.png"),
        era_portrait: asset_server.load("portraits/era.png"),
        x_portrait: asset_server.load("portraits/x.png"),
        juliette_portrait_hd: portrait("juliette"),
        dubu_portrait_hd: portrait("dubu"),
        kai_portrait_hd: portrait("kai"),
        estelle_portrait_hd: portrait("estelle"),
        era_portrait_hd: portrait("era"),
        x_portrait_hd: portrait("x"),
        juliette_bust_hd: portrait("juliette"),
        dubu_bust_hd: portrait("dubu"),
        kai_bust_hd: portrait("kai"),
        estelle_bust_hd: portrait("estelle"),
        era_bust_hd: portrait("era"),
        x_bust_hd: portrait("x"),
        coach_male_bust_hd: load_linear(&asset_server, "ui/busts_hd/coach_male.png"),
        coach_female_bust_hd: load_linear(&asset_server, "ui/busts_hd/coach_female.png"),
        coach_enemy_bust_hd: load_linear(&asset_server, "ui/busts_hd/coach_enemy.png"),
        season_logo: load_linear_ui_image(&asset_server, "ui/season/logo.png"),
        bg_ensemble: load_linear_ui_image(&asset_server, "ui/season/ensemble.png"),
        bg_title_stadium: load_linear_ui_image(&asset_server, "ui/season/terrace.png"),
        bg_clubhouse_lounge: load_linear_ui_image(&asset_server, "ui/season/lounge.png"),
        bg_pro_shop: load_linear_ui_image(&asset_server, "ui/season/shop.png"),
        bg_vs_stage: load_linear_ui_image(&asset_server, "ui/season/pitch.png"),
        scorebug_plate: load_linear(&asset_server, "ui/plates/scorebug_os.png"),
        wing_left_plate: load_linear(&asset_server, "ui/plates/wing_left_cyan.png"),
        wing_right_plate: load_linear(&asset_server, "ui/plates/wing_right_crimson.png"),
        slash_cyan_plate: load_linear(&asset_server, "ui/plates/slash_cyan.png"),
        slash_crimson_plate: load_linear(&asset_server, "ui/plates/slash_crimson.png"),
        card_cyan_plate: load_linear(&asset_server, "ui/plates/card_cyan.png"),
        card_violet_plate: load_linear(&asset_server, "ui/plates/card_violet.png"),
        hcard_cyan_plate: load_linear(&asset_server, "ui/plates/hcard_cyan.png"),
        hcard_emerald_plate: load_linear(&asset_server, "ui/plates/hcard_emerald.png"),
        stat_pwr_icon: load_linear(&asset_server, "ui/icons/stat_pwr.png"),
        stat_spd_icon: load_linear(&asset_server, "ui/icons/stat_spd.png"),
        stat_res_icon: load_linear(&asset_server, "ui/icons/stat_res.png"),
        stat_end_icon: load_linear(&asset_server, "ui/icons/stat_end.png"),
        stat_wit_icon: load_linear(&asset_server, "ui/icons/stat_wit.png"),
        cat_strike_icon: load_linear(&asset_server, "ui/icons/cat_strike.png"),
        cat_rush_icon: load_linear(&asset_server, "ui/icons/cat_rush.png"),
        cat_ranged_icon: load_linear(&asset_server, "ui/icons/cat_ranged.png"),
        cat_defense_icon: load_linear(&asset_server, "ui/icons/cat_defense.png"),
        cat_tempo_icon: load_linear(&asset_server, "ui/icons/cat_tempo.png"),
        cat_coach_icon: load_linear(&asset_server, "ui/icons/cat_coach.png"),
        ko_burst_icon: load_linear(&asset_server, "ui/icons/ko_burst.png"),
        goal_crest_icon: load_linear(&asset_server, "ui/icons/goal_crest.png"),
        barrier_hex_icon: load_linear(&asset_server, "ui/icons/barrier_hex.png"),
        mvp_crown_icon: load_linear(&asset_server, "ui/icons/mvp_crown.png"),
        role_goalie_icon: load_linear(&asset_server, "ui/icons/role_goalie.png"),
        role_midfield_icon: load_linear(&asset_server, "ui/icons/role_midfield.png"),
        role_striker_icon: load_linear(&asset_server, "ui/icons/role_striker.png"),
        stamina_bolt_icon: load_linear(&asset_server, "ui/icons/stamina_bolt.png"),
        status_slot_bg: asset_server.load("ui/icons/status_slot_bg.png"),
        status_icons: os_core::StatusKind::ALL
            .into_iter()
            .map(|k| (k, asset_server.load(format!("ui/icons/status_{}.png", k.icon_slug()))))
            .collect(),
        prop_sprites: {
            let mut map = std::collections::HashMap::new();
            let props_dir = data_dir
                .0
                .parent()
                .map(|p| p.join("sprites").join("props"))
                .unwrap_or_else(|| std::path::PathBuf::from("assets/sprites/props"));
            if let Ok(entries) = std::fs::read_dir(&props_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|e| e.to_str()) == Some("png") {
                        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                            map.insert(
                                stem.to_string(),
                                asset_server.load(format!("sprites/props/{}.png", stem)),
                            );
                        }
                    }
                }
            }
            map
        },
    };

    commands.insert_resource(assets);
}
