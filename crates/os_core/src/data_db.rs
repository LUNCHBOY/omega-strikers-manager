use std::path::Path;
use std::sync::{LazyLock, RwLock};

use serde::{Deserialize, Serialize};

use crate::cards::{
    builtin_card_def, CardCategory, CardDef, CardEffect, CardId, CardOrigin, CardOwner, MoveTag,
    TargetRule,
};
use crate::roster::{all_strikers, builtin_striker_template, StrikerId, StrikerTemplate};
use crate::stats::RoleSlot;

/// Global physics, knockback, Burn, Goalie, and presentation timing parameters (editable via `physics.json` & Editor).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PhysicsConfig {
    pub ko_speed_threshold: f32,
    pub staggered_ko_threshold: f32,
    pub staggered_duration: f32,
    pub ko_respawn_time: f32,
    pub max_core_speed: f32,
    pub kb_resist_per_resilience: f32,
    pub kb_missing_stag_linear: f32,
    pub kb_missing_stag_quad: f32,
    pub staggered_kb_mult: f32,
    pub kb_drag_normal: f32,
    pub kb_drag_staggered: f32,
    pub max_kb_speed_base: f32,
    pub max_kb_speed_staggered: f32,
    pub guard_max_kb_reduction: f32,
    pub burn_max_hp_pct_per_stack: f32,
    pub burn_max_stacks: f32,
    pub burn_regen_mult: f32,
    pub wildfire_splash_damage: f32,
    pub wildfire_splash_radius: f32,
    pub goalie_strike_cooldown_mult: f32,
    pub hitstop_light_secs: f32,
    pub hitstop_heavy_secs: f32,
    pub hitstop_ko_secs: f32,
    pub hitstop_cooldown_secs: f32,
    pub hitstun_light_secs: f32,
    pub hitstun_heavy_secs: f32,
    pub evade_stamina_cost: f32,
    pub evade_cooldown_secs: f32,
    pub stamina_base_pool: f32,
    pub stamina_per_endurance: f32,
    pub stamina_regen_base: f32,
    pub stamina_regen_per_endurance: f32,
    pub kickoff_stamina_recovery_ratio: f32,
}

impl Default for PhysicsConfig {
    fn default() -> Self {
        Self {
            ko_speed_threshold: 225.0,
            staggered_ko_threshold: 150.0,
            staggered_duration: 2.4,
            ko_respawn_time: 20.0,
            max_core_speed: 1350.0,
            kb_resist_per_resilience: 0.0048,
            kb_missing_stag_linear: 0.14,
            kb_missing_stag_quad: 0.65,
            staggered_kb_mult: 2.25,
            kb_drag_normal: 2.85,
            kb_drag_staggered: 2.15,
            max_kb_speed_base: 860.0,
            max_kb_speed_staggered: 1250.0,
            guard_max_kb_reduction: 0.55,
            burn_max_hp_pct_per_stack: 2.0,
            burn_max_stacks: 6.0,
            burn_regen_mult: 0.0,
            wildfire_splash_damage: 20.0,
            wildfire_splash_radius: 135.0,
            goalie_strike_cooldown_mult: 1.0,
            hitstop_light_secs: 0.025,
            hitstop_heavy_secs: 0.105,
            hitstop_ko_secs: 0.58,
            hitstop_cooldown_secs: 0.38,
            hitstun_light_secs: 0.26,
            hitstun_heavy_secs: 0.44,
            evade_stamina_cost: 25.0,
            evade_cooldown_secs: 3.0,
            stamina_base_pool: 50.0,
            stamina_per_endurance: 0.25,
            stamina_regen_base: 3.0,
            stamina_regen_per_endurance: 0.06875,
            kickoff_stamina_recovery_ratio: 0.15,
        }
    }
}

/// Complete live-editable game database serialized to `assets/data/*.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GameDatabase {
    pub strikers: Vec<StrikerTemplate>,
    pub cards: Vec<CardDef>,
    pub physics: PhysicsConfig,
    pub next_custom_card_id: u32,
}

impl Default for GameDatabase {
    fn default() -> Self {
        Self::builtin_defaults()
    }
}

impl GameDatabase {
    pub fn builtin_defaults() -> Self {
        let strikers = all_strikers()
            .into_iter()
            .map(builtin_striker_template)
            .collect();
        let cards = CardId::ALL_BUILTINS
            .iter()
            .map(|&id| {
                let owner = if id.is_coach_card() {
                    CardOwner::Manager
                } else {
                    CardOwner::Striker(RoleSlot::Striker)
                };
                builtin_card_def(id, owner)
            })
            .collect();
        Self {
            strikers,
            cards,
            physics: PhysicsConfig::default(),
            next_custom_card_id: 1,
        }
    }
}

static GLOBAL_DB: LazyLock<RwLock<GameDatabase>> =
    LazyLock::new(|| RwLock::new(GameDatabase::builtin_defaults()));

pub fn read_db<R>(f: impl FnOnce(&GameDatabase) -> R) -> R {
    let guard = GLOBAL_DB.read().expect("GLOBAL_DB read lock");
    f(&guard)
}

pub fn write_db<R>(f: impl FnOnce(&mut GameDatabase) -> R) -> R {
    let mut guard = GLOBAL_DB.write().expect("GLOBAL_DB write lock");
    f(&mut guard)
}

pub fn physics_config() -> PhysicsConfig {
    read_db(|db| db.physics.clone())
}

pub fn lookup_striker_template(id: StrikerId) -> StrikerTemplate {
    read_db(|db| {
        db.strikers
            .iter()
            .find(|s| s.id == id)
            .cloned()
            .unwrap_or_else(|| builtin_striker_template(id))
    })
}

pub fn lookup_card_def(id: CardId, owner: CardOwner) -> CardDef {
    read_db(|db| {
        if let Some(mut c) = db.cards.iter().find(|c| c.id == id).cloned() {
            c.owner = owner;
            c
        } else {
            builtin_card_def(id, owner)
        }
    })
}

pub fn reset_db_to_defaults() {
    write_db(|db| {
        *db = GameDatabase::builtin_defaults();
    });
}

/// Allocates a new `CardId::Custom(n)` move inside `GLOBAL_DB`, returning the created `CardId`.
pub fn create_custom_move(template: Option<CardId>) -> CardId {
    write_db(|db| {
        let mut num = db.next_custom_card_id.max(1);
        while db.cards.iter().any(|c| c.id == CardId::Custom(num)) {
            num += 1;
        }
        db.next_custom_card_id = num + 1;
        let new_id = CardId::Custom(num);

        let def = if let Some(src_id) = template {
            if let Some(mut existing) = db.cards.iter().find(|c| c.id == src_id).cloned() {
                existing.id = new_id;
                existing.name = format!("{} (Copy)", existing.name);
                existing
            } else {
                blank_custom_card(new_id)
            }
        } else {
            blank_custom_card(new_id)
        };
        db.cards.push(def);
        new_id
    })
}

fn blank_custom_card(id: CardId) -> CardDef {
    let num = match id {
        CardId::Custom(n) => n,
        _ => 0,
    };
    CardDef {
        id,
        name: format!("Custom Move {}", num),
        owner: CardOwner::Striker(RoleSlot::Striker),
        striker_hint: None,
        origin: CardOrigin::Generic,
        category: CardCategory::StrikePlay,
        tags: vec![MoveTag::Strike],
        target_rule: TargetRule::CoreOrCharacter,
        stamina_cost: 20.0,
        take_aim: false,
        min_tempo_to_cast: 0,
        draw_on_play: 0,
        effects: vec![CardEffect::MeleeStrike {
            range: 165.0,
            half_width: 60.0,
            damage: 145.0,
            knockback: 340.0,
            core_speed: 840.0,
            is_radial: false,
            strike_mod: Default::default(),
        }],
        exhausts: false,
        summary: "Custom move created in Editor.".to_string(),
    }
}

/// Per-Striker isolated JSON bundle stored at `assets/data/strikers/<slug>.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StrikerDataBundle {
    pub striker: StrikerTemplate,
    pub cards: Vec<CardDef>,
}

/// Syncs a single Striker's template and ability cards into `dir/strikers/<slug>.json` without touching other Strikers.
pub fn sync_striker_data_file(dir: &Path, id: StrikerId) -> Result<(), String> {
    let strikers_dir = dir.join("strikers");
    std::fs::create_dir_all(&strikers_dir)
        .map_err(|e| format!("create strikers data dir failed: {}", e))?;
    let striker = builtin_striker_template(id);
    let owner = CardOwner::Striker(striker.preferred_role);
    let cards: Vec<CardDef> = crate::strikers::striker_card_ids(id)
        .iter()
        .copied()
        .map(|cid| builtin_card_def(cid, owner))
        .collect();
    let bundle = StrikerDataBundle { striker, cards };
    let slug = crate::strikers::striker_slug(id);
    let json = serde_json::to_string_pretty(&bundle)
        .map_err(|e| format!("serialize strikers/{}.json: {}", slug, e))?;
    std::fs::write(strikers_dir.join(format!("{}.json", slug)), json)
        .map_err(|e| format!("write strikers/{}.json: {}", slug, e))?;
    Ok(())
}

fn is_builtin_striker_card(id: CardId) -> bool {
    all_strikers()
        .into_iter()
        .any(|sid| crate::strikers::striker_card_ids(sid).contains(&id))
}

fn file_mtime(p: &Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

fn is_newer(candidate: &Path, baseline: &Path) -> bool {
    match (file_mtime(candidate), file_mtime(baseline)) {
        (Some(tc), Some(tb)) => tc > tb,
        (Some(_), None) => true,
        _ => false,
    }
}

fn upsert_card(cards: &mut Vec<CardDef>, incoming: CardDef) {
    if let Some(slot) = cards.iter_mut().find(|c| c.id == incoming.id) {
        *slot = incoming;
    } else {
        cards.push(incoming);
    }
}

fn parse_cards_resilient(raw: &str) -> Result<(Vec<CardDef>, bool), String> {
    let vals: Vec<serde_json::Value> =
        serde_json::from_str(raw).map_err(|e| format!("parse cards JSON array: {}", e))?;
    let mut cards = Vec::with_capacity(vals.len());
    let mut skipped_legacy = false;
    for v in vals {
        if let Ok(c) = serde_json::from_value::<CardDef>(v) {
            cards.push(c);
        } else {
            skipped_legacy = true;
        }
    }
    Ok((cards, skipped_legacy))
}

fn parse_strikers_resilient(raw: &str) -> Result<(Vec<StrikerTemplate>, bool), String> {
    let vals: Vec<serde_json::Value> =
        serde_json::from_str(raw).map_err(|e| format!("parse strikers JSON array: {}", e))?;
    let mut strikers = Vec::with_capacity(vals.len());
    let mut skipped_legacy = false;
    for v in vals {
        if let Ok(s) = serde_json::from_value::<StrikerTemplate>(v) {
            strikers.push(s);
        } else {
            skipped_legacy = true;
        }
    }
    Ok((strikers, skipped_legacy))
}

fn parse_striker_bundle_resilient(raw: &str) -> Option<(StrikerTemplate, Vec<CardDef>, bool)> {
    let val: serde_json::Value = serde_json::from_str(raw).ok()?;
    let obj = val.as_object()?;
    let striker: StrikerTemplate = serde_json::from_value(obj.get("striker")?.clone()).ok()?;
    let cards_val = obj.get("cards")?.as_array()?;
    let mut cards = Vec::with_capacity(cards_val.len());
    let mut skipped_legacy = false;
    for cv in cards_val {
        if let Ok(c) = serde_json::from_value::<CardDef>(cv.clone()) {
            cards.push(c);
        } else {
            skipped_legacy = true;
        }
    }
    Some((striker, cards, skipped_legacy))
}

/// Loads `strikers.json`, `cards.json`, `common_cards.json`, `strikers/<slug>.json`, and `physics.json` from `dir`,
/// preserving existing user edits while only initializing missing files or appending newly added IDs.
pub fn load_or_init_data_dir(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("create data dir failed: {}", e))?;
    let defaults = GameDatabase::builtin_defaults();

    let strikers_path = dir.join("strikers.json");
    let strikers_existed = strikers_path.exists();
    let strikers_dir = dir.join("strikers");
    std::fs::create_dir_all(&strikers_dir)
        .map_err(|e| format!("create strikers data dir failed: {}", e))?;

    let (mut strikers, mut strikers_skipped_legacy): (Vec<StrikerTemplate>, bool) =
        if strikers_existed {
            let raw = std::fs::read_to_string(&strikers_path)
                .map_err(|e| format!("read strikers.json: {}", e))?;
            parse_strikers_resilient(&raw)?
        } else {
            (Vec::new(), false)
        };
    let mut strikers_updated_from_bundles = false;
    for sid in all_strikers() {
        let slug = crate::strikers::striker_slug(sid);
        let bundle_path = strikers_dir.join(format!("{}.json", slug));
        // A newly installed kit can be older than an edited six-player mirror.
        if bundle_path.exists()
            && (!strikers.iter().any(|s| s.id == sid) || is_newer(&bundle_path, &strikers_path))
        {
            if let Ok(raw) = std::fs::read_to_string(&bundle_path) {
                if let Some((striker, _cards, skipped)) = parse_striker_bundle_resilient(&raw) {
                    if let Some(slot) = strikers.iter_mut().find(|s| s.id == striker.id) {
                        *slot = striker;
                    } else {
                        strikers.push(striker);
                    }
                    if skipped {
                        strikers_skipped_legacy = true;
                    }
                    strikers_updated_from_bundles = true;
                } else {
                    strikers_skipped_legacy = true;
                }
            }
        }
    }
    let mut strikers_added = false;
    for def_s in &defaults.strikers {
        if !strikers.iter().any(|s| s.id == def_s.id) {
            strikers.push(def_s.clone());
            strikers_added = true;
        }
    }
    if !strikers_existed
        || strikers_added
        || strikers_updated_from_bundles
        || strikers_skipped_legacy
    {
        let json = serde_json::to_string_pretty(&strikers)
            .map_err(|e| format!("serialize strikers.json: {}", e))?;
        std::fs::write(&strikers_path, json)
            .map_err(|e| format!("write strikers.json: {}", e))?;
    }

    let cards_path = dir.join("cards.json");
    let cards_existed = cards_path.exists();
    let common_cards_path = dir.join("common_cards.json");
    let common_existed = common_cards_path.exists();

    let (mut cards, mut cards_skipped_legacy): (Vec<CardDef>, bool) = if cards_existed {
        let raw = std::fs::read_to_string(&cards_path)
            .map_err(|e| format!("read cards.json: {}", e))?;
        parse_cards_resilient(&raw)?
    } else {
        (Vec::new(), false)
    };
    let mut cards_dirty_on_disk = false;
    if common_existed && (!cards_existed || is_newer(&common_cards_path, &cards_path)) {
        if let Ok(raw) = std::fs::read_to_string(&common_cards_path) {
            if let Ok((common_loaded, skipped)) = parse_cards_resilient(&raw) {
                for c in common_loaded {
                    upsert_card(&mut cards, c);
                }
                if skipped {
                    cards_skipped_legacy = true;
                }
                cards_dirty_on_disk = true;
            }
        }
    }
    for sid in all_strikers() {
        let slug = crate::strikers::striker_slug(sid);
        let bundle_path = strikers_dir.join(format!("{}.json", slug));
        let prefer_bundle = !cards_existed || is_newer(&bundle_path, &cards_path);
        let missing = crate::strikers::striker_card_ids(sid)
            .iter()
            .any(|id| !cards.iter().any(|card| card.id == *id));
        if bundle_path.exists() && (prefer_bundle || missing) {
            if let Ok(raw) = std::fs::read_to_string(&bundle_path) {
                if let Some((_striker, b_cards, skipped)) = parse_striker_bundle_resilient(&raw) {
                    for c in b_cards {
                        if prefer_bundle || !cards.iter().any(|existing| existing.id == c.id) {
                            upsert_card(&mut cards, c);
                        }
                    }
                    if skipped {
                        cards_skipped_legacy = true;
                    }
                    cards_dirty_on_disk = true;
                } else {
                    cards_skipped_legacy = true;
                }
            }
        }
    }
    let mut cards_added = false;
    for def_c in &defaults.cards {
        if !cards.iter().any(|c| c.id == def_c.id) {
            cards.push(def_c.clone());
            cards_added = true;
        }
    }
    if !cards_existed || cards_added || cards_dirty_on_disk || cards_skipped_legacy {
        let json = serde_json::to_string_pretty(&cards)
            .map_err(|e| format!("serialize cards.json: {}", e))?;
        std::fs::write(&cards_path, json).map_err(|e| format!("write cards.json: {}", e))?;
    }
    if !common_existed || cards_added || cards_dirty_on_disk || cards_skipped_legacy {
        let common_cards: Vec<CardDef> = cards
            .iter()
            .filter(|c| !is_builtin_striker_card(c.id))
            .cloned()
            .collect();
        let common_json = serde_json::to_string_pretty(&common_cards)
            .map_err(|e| format!("serialize common_cards.json: {}", e))?;
        std::fs::write(&common_cards_path, common_json)
            .map_err(|e| format!("write common_cards.json: {}", e))?;
    }

    for s in &strikers {
        let slug = crate::strikers::striker_slug(s.id);
        let bundle_path = strikers_dir.join(format!("{}.json", slug));
        if !bundle_path.exists()
            || cards_added
            || strikers_added
            || strikers_skipped_legacy
            || cards_skipped_legacy
        {
            let striker_cards = crate::strikers::striker_card_ids(s.id);
            let bundle = StrikerDataBundle {
                striker: s.clone(),
                cards: cards
                    .iter()
                    .filter(|c| striker_cards.contains(&c.id))
                    .cloned()
                    .collect(),
            };
            let json = serde_json::to_string_pretty(&bundle)
                .map_err(|e| format!("serialize strikers/{}.json: {}", slug, e))?;
            std::fs::write(&bundle_path, json)
                .map_err(|e| format!("write strikers/{}.json: {}", slug, e))?;
        }
    }

    let physics_path = dir.join("physics.json");
    let physics: PhysicsConfig = if physics_path.exists() {
        let raw = std::fs::read_to_string(&physics_path)
            .map_err(|e| format!("read physics.json: {}", e))?;
        let parsed: PhysicsConfig =
            serde_json::from_str(&raw).map_err(|e| format!("parse physics.json: {}", e))?;
        if !raw.contains("burn_max_hp_pct_per_stack") {
            if let Ok(json) = serde_json::to_string_pretty(&parsed) {
                let _ = std::fs::write(&physics_path, json);
            }
        }
        parsed
    } else {
        let json = serde_json::to_string_pretty(&defaults.physics)
            .map_err(|e| format!("serialize physics.json: {}", e))?;
        std::fs::write(&physics_path, json).map_err(|e| format!("write physics.json: {}", e))?;
        defaults.physics
    };

    let max_custom = cards
        .iter()
        .filter_map(|c| match c.id {
            CardId::Custom(n) => Some(n),
            _ => None,
        })
        .max()
        .unwrap_or(0);

    write_db(|db| {
        db.strikers = strikers;
        db.cards = cards;
        db.physics = physics;
        db.next_custom_card_id = max_custom + 1;
    });
    Ok(())
}

/// Writes the live `GameDatabase` back out to `common_cards.json`, `strikers/<slug>.json`, `physics.json`,
/// `strikers.json`, and `cards.json` (canonical mirrors written last so their mtime >= split bundles).
pub fn save_data_dir(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("create data dir failed: {}", e))?;
    let snapshot = read_db(|db| db.clone());

    let common_cards: Vec<CardDef> = snapshot
        .cards
        .iter()
        .filter(|c| !is_builtin_striker_card(c.id))
        .cloned()
        .collect();
    let common_cards_json = serde_json::to_string_pretty(&common_cards)
        .map_err(|e| format!("serialize common_cards.json: {}", e))?;
    std::fs::write(dir.join("common_cards.json"), common_cards_json)
        .map_err(|e| format!("write common_cards.json: {}", e))?;

    let strikers_dir = dir.join("strikers");
    std::fs::create_dir_all(&strikers_dir)
        .map_err(|e| format!("create strikers data dir failed: {}", e))?;
    for s in &snapshot.strikers {
        let striker_cards = crate::strikers::striker_card_ids(s.id);
        let bundle = StrikerDataBundle {
            striker: s.clone(),
            cards: snapshot
                .cards
                .iter()
                .filter(|c| striker_cards.contains(&c.id))
                .cloned()
                .collect(),
        };
        let slug = crate::strikers::striker_slug(s.id);
        let json = serde_json::to_string_pretty(&bundle)
            .map_err(|e| format!("serialize strikers/{}.json: {}", slug, e))?;
        std::fs::write(strikers_dir.join(format!("{}.json", slug)), json)
            .map_err(|e| format!("write strikers/{}.json: {}", slug, e))?;
    }

    let physics_json = serde_json::to_string_pretty(&snapshot.physics)
        .map_err(|e| format!("serialize physics.json: {}", e))?;
    std::fs::write(dir.join("physics.json"), physics_json)
        .map_err(|e| format!("write physics.json: {}", e))?;

    let strikers_json = serde_json::to_string_pretty(&snapshot.strikers)
        .map_err(|e| format!("serialize strikers.json: {}", e))?;
    std::fs::write(dir.join("strikers.json"), strikers_json)
        .map_err(|e| format!("write strikers.json: {}", e))?;

    let cards_json = serde_json::to_string_pretty(&snapshot.cards)
        .map_err(|e| format!("serialize cards.json: {}", e))?;
    std::fs::write(dir.join("cards.json"), cards_json)
        .map_err(|e| format!("write cards.json: {}", e))?;

    Ok(())
}
