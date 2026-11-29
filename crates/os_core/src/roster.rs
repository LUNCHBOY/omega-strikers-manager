use serde::{Deserialize, Serialize};

use crate::cards::CardId;
use crate::stats::{BaseStats, RoleSlot};

/// Playable Strikers from the Omega Strikers universe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StrikerId {
    Juliette,
    Dubu,
    Kai,
    Estelle,
    Era,
    X,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StrikerTemplate {
    pub id: StrikerId,
    pub name: String,
    pub title: String,
    pub archetype: String,
    pub preferred_role: RoleSlot,
    pub base_stats: BaseStats,
    /// RGB tint for rendering `[r, g, b]` in `0..=255`.
    pub color_rgb: [u8; 3],
    /// Default striker deck (Signatures + Generic moves).
    pub starter_cards: Vec<CardId>,
    /// Display names for the 3 selectable Archetype paths.
    pub archetype_names: [String; 3],
    /// Preset 10-card decks for each of the 3 Archetype paths.
    pub archetype_decks: [Vec<CardId>; 3],
}

pub fn all_strikers() -> [StrikerId; 6] {
    [
        StrikerId::Juliette,
        StrikerId::Dubu,
        StrikerId::Kai,
        StrikerId::Estelle,
        StrikerId::Era,
        StrikerId::X,
    ]
}

/// Looks up a Striker template from the active `GameDatabase` (applying live editor/JSON overrides).
pub fn striker_template(id: StrikerId) -> StrikerTemplate {
    crate::data_db::lookup_striker_template(id)
}

/// Returns the compiled baseline Striker template before any JSON or editor edits.
pub fn builtin_striker_template(id: StrikerId) -> StrikerTemplate {
    crate::strikers::builtin_template(id)
}
