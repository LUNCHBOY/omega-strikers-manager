pub mod dubu;
pub mod era;
pub mod estelle;
pub mod juliette;
pub mod kai;
pub mod x;
mod expansion;

use super::vfx::{MoveChoreography, TelegraphStyle};
use os_core::CardId;

pub fn move_choreography(card_id: CardId) -> Option<MoveChoreography> {
    juliette::move_choreography(card_id)
        .or_else(|| dubu::move_choreography(card_id))
        .or_else(|| kai::move_choreography(card_id))
        .or_else(|| estelle::move_choreography(card_id))
        .or_else(|| era::move_choreography(card_id))
        .or_else(|| x::move_choreography(card_id))
        .or_else(|| expansion::move_choreography(card_id))
}

pub fn telegraph_style(card_id: CardId) -> Option<TelegraphStyle> {
    juliette::telegraph_style(card_id)
        .or_else(|| dubu::telegraph_style(card_id))
        .or_else(|| kai::telegraph_style(card_id))
        .or_else(|| estelle::telegraph_style(card_id))
        .or_else(|| era::telegraph_style(card_id))
        .or_else(|| x::telegraph_style(card_id))
        .or_else(|| expansion::telegraph_style(card_id))
}
