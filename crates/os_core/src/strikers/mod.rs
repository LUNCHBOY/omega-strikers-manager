pub mod dubu;
pub mod era;
pub mod estelle;
pub mod juliette;
pub mod kai;
pub mod x;
pub mod expansion;
mod juno;
mod asher;
mod atlas;
mod luna;
mod drekar;
mod aimi;
mod rune;
mod zentaro;
mod rasmus;
mod finii;
mod kazan;
mod mako;
mod nao;
mod octavia;
mod vyce;

use crate::cards::{CardDef, CardId, CardOwner};
use crate::roster::{StrikerId, StrikerTemplate};

pub fn striker_slug(id: StrikerId) -> &'static str {
    match id {
        StrikerId::Juliette => "juliette",
        StrikerId::Dubu => "dubu",
        StrikerId::Kai => "kai",
        StrikerId::Estelle => "estelle",
        StrikerId::Era => "era",
        StrikerId::X => "x",
        StrikerId::Juno => "juno",
        StrikerId::Asher => "asher",
        StrikerId::Atlas => "atlas",
        StrikerId::Luna => "luna",
        StrikerId::Drekar => "drekar",
        StrikerId::AiMi => "aimi",
        StrikerId::Rune => "rune",
        StrikerId::Zentaro => "zentaro",
        StrikerId::Rasmus => "rasmus",
        StrikerId::Finii => "finii",
        StrikerId::Kazan => "kazan",
        StrikerId::Mako => "mako",
        StrikerId::Nao => "nao",
        StrikerId::Octavia => "octavia",
        StrikerId::Vyce => "vyce",
    }
}

pub fn striker_from_slug(slug: &str) -> Option<StrikerId> {
    match slug.trim().to_ascii_lowercase().as_str() {
        "juliette" => Some(StrikerId::Juliette),
        "dubu" => Some(StrikerId::Dubu),
        "kai" => Some(StrikerId::Kai),
        "estelle" => Some(StrikerId::Estelle),
        "era" => Some(StrikerId::Era),
        "x" => Some(StrikerId::X),
        "juno" => Some(StrikerId::Juno),
        "asher" => Some(StrikerId::Asher),
        "atlas" => Some(StrikerId::Atlas),
        "luna" => Some(StrikerId::Luna),
        "drekar" => Some(StrikerId::Drekar),
        "aimi" => Some(StrikerId::AiMi),
        "rune" => Some(StrikerId::Rune),
        "zentaro" => Some(StrikerId::Zentaro),
        "rasmus" => Some(StrikerId::Rasmus),
        "finii" => Some(StrikerId::Finii),
        "kazan" => Some(StrikerId::Kazan),
        "mako" => Some(StrikerId::Mako),
        "nao" => Some(StrikerId::Nao),
        "octavia" => Some(StrikerId::Octavia),
        "vyce" => Some(StrikerId::Vyce),
        _ => None,
    }
}

pub fn archetype_names(id: StrikerId) -> [&'static str; 3] {
    match id {
        StrikerId::Juliette => juliette::ARCHETYPE_NAMES,
        StrikerId::Dubu => dubu::ARCHETYPE_NAMES,
        StrikerId::Kai => kai::ARCHETYPE_NAMES,
        StrikerId::Estelle => estelle::ARCHETYPE_NAMES,
        StrikerId::Era => era::ARCHETYPE_NAMES,
        StrikerId::X => x::ARCHETYPE_NAMES,
        _ => expansion::kit(id).paths,
    }
}

pub fn path_unlock_tiers(id: StrikerId, path_idx: usize) -> &'static [(u32, CardId)] {
    match id {
        StrikerId::Juliette => juliette::path_unlock_tiers(path_idx),
        StrikerId::Dubu => dubu::path_unlock_tiers(path_idx),
        StrikerId::Kai => kai::path_unlock_tiers(path_idx),
        StrikerId::Estelle => estelle::path_unlock_tiers(path_idx),
        StrikerId::Era => era::path_unlock_tiers(path_idx),
        StrikerId::X => x::path_unlock_tiers(path_idx),
        _ => {
            let start = path_idx % 3 * 4;
            &expansion::kit(id).unlocks[start..start + 4]
        }
    }
}

pub fn unlock_tiers(id: StrikerId) -> &'static [(u32, CardId)] {
    match id {
        StrikerId::Juliette => juliette::UNLOCK_TIERS,
        StrikerId::Dubu => dubu::UNLOCK_TIERS,
        StrikerId::Kai => kai::UNLOCK_TIERS,
        StrikerId::Estelle => estelle::UNLOCK_TIERS,
        StrikerId::Era => era::UNLOCK_TIERS,
        StrikerId::X => x::UNLOCK_TIERS,
        _ => &expansion::kit(id).unlocks,
    }
}

pub fn striker_card_ids(id: StrikerId) -> &'static [CardId] {
    match id {
        StrikerId::Juliette => juliette::CARD_IDS,
        StrikerId::Dubu => dubu::CARD_IDS,
        StrikerId::Kai => kai::CARD_IDS,
        StrikerId::Estelle => estelle::CARD_IDS,
        StrikerId::Era => era::CARD_IDS,
        StrikerId::X => x::CARD_IDS,
        _ => &expansion::kit(id).ids,
    }
}

pub fn builtin_template(id: StrikerId) -> StrikerTemplate {
    match id {
        StrikerId::Juliette => juliette::builtin_template(),
        StrikerId::Dubu => dubu::builtin_template(),
        StrikerId::Kai => kai::builtin_template(),
        StrikerId::Estelle => estelle::builtin_template(),
        StrikerId::Era => era::builtin_template(),
        StrikerId::X => x::builtin_template(),
        _ => expansion::builtin_template(id),
    }
}

pub fn builtin_card_def(id: CardId, owner: CardOwner) -> Option<CardDef> {
    juliette::builtin_card_def(id, owner)
        .or_else(|| dubu::builtin_card_def(id, owner))
        .or_else(|| kai::builtin_card_def(id, owner))
        .or_else(|| estelle::builtin_card_def(id, owner))
        .or_else(|| era::builtin_card_def(id, owner))
        .or_else(|| x::builtin_card_def(id, owner))
        .or_else(|| expansion::builtin_card_def(id, owner))
}

pub fn build_ten_card_from_path(p: &[CardId]) -> Vec<CardId> {
    if p.len() == 4 {
        vec![p[0], p[0], p[0], p[1], p[1], p[1], p[2], p[2], p[3], p[3]]
    } else {
        vec![p[0], p[0], p[0], p[1], p[1], p[2], p[2], p[3], p[3], p[4]]
    }
}
