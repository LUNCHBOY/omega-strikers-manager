use crate::cards::{CardDef, CardId, CardOwner};
use crate::roster::StrikerId;

/// Returns per-path unlock tiers `(required_level, CardId)` for one of a Striker's 3 archetypes.
pub fn striker_path_unlock_tiers(id: StrikerId, path_idx: usize) -> &'static [(u32, CardId)] {
    crate::strikers::path_unlock_tiers(id, path_idx)
}

/// Returns all character-authentic archetype moves across a Striker's 3 paths.
pub fn striker_unlock_tiers(id: StrikerId) -> &'static [(u32, CardId)] {
    crate::strikers::unlock_tiers(id)
}

pub fn builtin_archetype_names(id: StrikerId) -> [&'static str; 3] {
    crate::strikers::archetype_names(id)
}

pub fn striker_archetype_names(id: StrikerId) -> [String; 3] {
    crate::roster::striker_template(id).archetype_names
}

pub fn archetype_cards_for_path(id: StrikerId, path_idx: usize) -> Vec<CardId> {
    striker_path_unlock_tiers(id, path_idx)
        .iter()
        .map(|(_, cid)| *cid)
        .collect()
}

/// Builds a Striker archetype preset deck (read from active `GameDatabase`).
pub fn build_archetype_preset_deck(id: StrikerId, path_idx: usize) -> Vec<CardId> {
    crate::roster::striker_template(id).archetype_decks[path_idx % 3].clone()
}

pub fn archetype_card_def(id: CardId, owner: CardOwner) -> Option<CardDef> {
    crate::strikers::builtin_card_def(id, owner)
}
