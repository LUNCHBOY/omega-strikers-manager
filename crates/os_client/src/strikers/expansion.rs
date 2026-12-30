use crate::vfx::{
    choreo, striker_visual_identity, vfx_spec, BodyMotion, CeremonyPlacement,
    MoveChoreography, TelegraphStyle, VfxAtlasKind,
};
use os_core::{card_def, strikers::expansion::card_index, CardEffect, CardId, CardOwner, RoleSlot};

pub fn telegraph_style(id: CardId) -> Option<TelegraphStyle> {
    card_index(id)?;
    let def = card_def(id, CardOwner::Striker(RoleSlot::Striker));
    let Some(CardEffect::Blueprint(bp)) = def.effects.first() else {
        return Some(TelegraphStyle::HeavyBrawl);
    };
    Some(if bp.dash.is_some() || bp.leap.is_some() {
        TelegraphStyle::TempoWind
    } else if bp.projectile.is_some() || bp.melee.as_ref().is_some_and(|m| m.is_beam) {
        TelegraphStyle::Sniper
    } else if let Some(hit) = &bp.melee {
        if hit.is_radial { TelegraphStyle::ArcaneHex } else { TelegraphStyle::HeavyBrawl }
    } else {
        TelegraphStyle::CommandAura
    })
}

pub fn move_choreography(id: CardId) -> Option<MoveChoreography> {
    use BodyMotion::*;
    use CeremonyPlacement::*;
    use VfxAtlasKind::*;
    let (sid, index) = card_index(id)?;
    let palette = striker_visual_identity(sid);
    let style = telegraph_style(id)?;
    let (motion, atlas, start, placement, beam, telegraph) = match style {
        TelegraphStyle::Sniper => (RecoilShot, ElementsBeams, 0, MuzzleShot, 13, 8),
        TelegraphStyle::TempoWind => (ShadowGlide, SlashesImpacts, 15, DashTrail, 12, 9),
        TelegraphStyle::ArcaneHex => (SpinCyclone, ElementsBeams, 4, GroundNova, 14, 10),
        TelegraphStyle::CommandAura => (GuardBrace, Emblems, 11, OverheadCrest, 15, 11),
        _ => (HeavyLunge, SlashesImpacts, 12, DirectionalFront, 12, 8),
    };
    let row = 6 + (index % 4) as u8;
    let frames = match index / 4 {
        0 => [(row, 0), (row, 1), (row, 2), (row, 3)],
        1 => [(2, 0), (row, 1), (row, 2), (row, 3)],
        _ => [(row, 0), (row, 1), (row, 2), (0, 0)],
    };
    let special = index % 4 == 3;
    Some(choreo(
        frames,
        if special { 0.62 } else { 0.44 },
        motion,
        vfx_spec(atlas, start, 1, placement, if special { 1.15 } else { 0.9 }, true,
            matches!(placement, DirectionalFront | MuzzleShot)),
        None, 14, beam, telegraph, palette.primary, palette.secondary,
    ))
}
