pub mod dubu;
pub mod era;
pub mod estelle;
pub mod juliette;
pub mod kai;
pub mod x;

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
    }
}

pub fn builtin_card_def(id: CardId, owner: CardOwner) -> Option<CardDef> {
    juliette::builtin_card_def(id, owner)
        .or_else(|| dubu::builtin_card_def(id, owner))
        .or_else(|| kai::builtin_card_def(id, owner))
        .or_else(|| estelle::builtin_card_def(id, owner))
        .or_else(|| era::builtin_card_def(id, owner))
        .or_else(|| x::builtin_card_def(id, owner))
}

/// Optional per-Striker override hook for AI enemy target scoring.
/// Returning `Some(score)` short-circuits `ai::score_enemy_candidate_for_striker`.
pub fn score_enemy_candidate_hook(
    arena: &crate::arena::ArenaState,
    caster: &crate::arena::StrikerEntity,
    def: &CardDef,
    target: &crate::arena::StrikerEntity,
    take_aim_charge: f32,
) -> Option<Option<f32>> {
    match caster.id {
        StrikerId::Juliette => {
            juliette::score_enemy_candidate_hook(arena, caster, def, target, take_aim_charge)
        }
        StrikerId::Dubu => {
            dubu::score_enemy_candidate_hook(arena, caster, def, target, take_aim_charge)
        }
        StrikerId::Kai => {
            kai::score_enemy_candidate_hook(arena, caster, def, target, take_aim_charge)
        }
        StrikerId::Estelle => {
            estelle::score_enemy_candidate_hook(arena, caster, def, target, take_aim_charge)
        }
        StrikerId::Era => {
            era::score_enemy_candidate_hook(arena, caster, def, target, take_aim_charge)
        }
        StrikerId::X => x::score_enemy_candidate_hook(arena, caster, def, target, take_aim_charge),
    }
}

pub fn build_ten_card_from_path(p: &[CardId]) -> Vec<CardId> {
    if p.len() == 4 {
        vec![p[0], p[0], p[0], p[1], p[1], p[1], p[2], p[2], p[3], p[3]]
    } else {
        vec![p[0], p[0], p[0], p[1], p[1], p[2], p[2], p[3], p[3], p[4]]
    }
}
