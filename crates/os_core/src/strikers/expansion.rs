//! Shared registration for the additional roster. Each module owns its twelve moves.
use crate::blueprint::MoveBlueprint;
use crate::cards::{CardCategory, CardDef, CardEffect, CardId, CardOrigin, CardOwner, MoveTag, TargetRule};
use crate::roster::{StrikerId, StrikerTemplate};
use crate::stats::{BaseStats, RoleSlot};

use super::juno;
use super::asher;
use super::atlas;
use super::luna;
use super::drekar;
use super::aimi;
use super::rune;
use super::zentaro;
use super::rasmus;
use super::finii;
use super::kazan;
use super::mako;
use super::nao;
use super::octavia;
use super::vyce;

pub(super) struct Kit {
    id: StrikerId,
    name: &'static str,
    title: &'static str,
    archetype: &'static str,
    role: RoleSlot,
    stats: [f32; 6],
    color: [u8; 3],
    pub(super) paths: [&'static str; 3],
    pub(super) ids: [CardId; 12],
    pub(super) unlocks: [(u32, CardId); 12],
    moves: [Move; 12],
}

type Move = (CardId, &'static str, f32, &'static str, fn() -> MoveBlueprint);

impl Kit {
    pub(super) const fn new(
        id: StrikerId,
        name: &'static str,
        title: &'static str,
        archetype: &'static str,
        role: RoleSlot,
        stats: [f32; 6],
        color: [u8; 3],
        paths: [&'static str; 3],
        moves: [Move; 12],
    ) -> Self {
        let mut ids = [moves[0].0; 12];
        let mut unlocks = [(1, ids[0]); 12];
        let mut i = 0;
        while i < 12 {
            ids[i] = moves[i].0;
            unlocks[i] = ([1, 1, 2, 3][i % 4], ids[i]);
            i += 1;
        }
        Self { id, name, title, archetype, role, stats, color, paths, ids, unlocks, moves }
    }
}

static KITS: [&Kit; 15] = [
    &juno::KIT,
    &asher::KIT,
    &atlas::KIT,
    &luna::KIT,
    &drekar::KIT,
    &aimi::KIT,
    &rune::KIT,
    &zentaro::KIT,
    &rasmus::KIT,
    &finii::KIT,
    &kazan::KIT,
    &mako::KIT,
    &nao::KIT,
    &octavia::KIT,
    &vyce::KIT,
];

pub(super) fn kit(id: StrikerId) -> &'static Kit {
    KITS.iter().copied().find(|k| k.id == id).expect("registered expansion kit")
}

/// Zero-based position within a kit, in path and unlock order.
pub fn card_index(id: CardId) -> Option<(StrikerId, usize)> {
    KITS.iter().find_map(|k| k.ids.iter().position(|&c| c == id).map(|i| (k.id, i)))
}

pub(super) fn builtin_template(id: StrikerId) -> StrikerTemplate {
    let k = kit(id);
    let [resilience, power, endurance, speed, wit, radius] = k.stats;
    StrikerTemplate {
        id,
        name: k.name.into(),
        title: k.title.into(),
        archetype: k.archetype.into(),
        preferred_role: k.role,
        base_stats: BaseStats { resilience, power, endurance, speed, wit, radius },
        color_rgb: k.color,
        starter_cards: [0, 0, 0, 1, 1, 2, 2, 3, 4, 8].map(|i| k.ids[i]).to_vec(),
        archetype_names: k.paths.map(String::from),
        archetype_decks: std::array::from_fn(|i| super::build_ten_card_from_path(&k.ids[i*4..i*4+4])),
    }
}

pub(super) fn builtin_card_def(id: CardId, owner: CardOwner) -> Option<CardDef> {
    let (sid, index) = card_index(id)?;
    let (_, name, stamina_cost, summary, make_effect) = kit(sid).moves[index];
    let mut bp = make_effect();
    let (category, mut tags, target_rule) = if bp.dash.is_some() || bp.leap.is_some() {
        (CardCategory::RushPlay, vec![MoveTag::Mobility], TargetRule::CoreOrCharacter)
    } else if let Some(p) = &bp.projectile {
        let mut tags = vec![MoveTag::CoreCtrl];
        if p.burn_stacks > 0.0 { tags.push(MoveTag::Burn); }
        if p.chill_stacks > 0.0 { tags.push(MoveTag::Freeze); }
        if p.apply_mark_secs > 0.0 || p.seek_marked { tags.push(MoveTag::Marked); }
        (CardCategory::RangedPlay, tags, TargetRule::CoreOrCharacter)
    } else if let Some(m) = &bp.melee {
        let mut tags = vec![MoveTag::Strike];
        if m.burn_stacks > 0.0 { tags.push(MoveTag::Burn); }
        if m.chill_stacks > 0.0 { tags.push(MoveTag::Freeze); }
        if m.shrink_secs > 0.0 { tags.push(MoveTag::Hex); }
        if m.swings > 1 { tags.push(MoveTag::Combo); }
        let category = if m.is_beam { CardCategory::RangedPlay } else { CardCategory::StrikePlay };
        (category, tags, TargetRule::CoreOrCharacter)
    } else if bp.ally_status.is_some() {
        (CardCategory::TempoPlay, vec![MoveTag::Support], TargetRule::AllyCharacter)
    } else {
        (CardCategory::DefensePlay, vec![MoveTag::Defense], TargetRule::Untargeted)
    };
    if bp.ally_status.is_some() && !tags.contains(&MoveTag::Support) {
        tags.push(MoveTag::Support);
    }
    // The standard ally effect resolves Fae Blessing and Captain's Presence.
    // Keep attack geometry first for prediction, telegraphs and the Move Lab.
    let ally = bp.ally_status.take().map(|(status, duration, potency, all_allies)| {
        CardEffect::ApplyAllyStatus { status, duration, potency, all_allies }
    });
    let mut effects = Vec::with_capacity(1 + usize::from(ally.is_some()));
    if target_rule == TargetRule::AllyCharacter {
        effects.extend(ally);
        if bp.guard_gain > 0.0 {
            effects.push(CardEffect::GainGuard { base: bp.guard_gain, per_combo: 0.0 });
        }
    } else {
        effects.push(CardEffect::Blueprint(bp));
        effects.extend(ally);
    }
    Some(CardDef {
        id, name: name.into(), owner, striker_hint: Some(sid), origin: CardOrigin::Signature,
        category, tags, target_rule, stamina_cost, take_aim: false, min_tempo_to_cast: 0,
        draw_on_play: 0, effects, exhausts: false,
        summary: summary.into(),
    })
}
