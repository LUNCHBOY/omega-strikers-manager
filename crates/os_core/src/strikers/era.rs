use crate::blueprint::{BlueprintMeleeSpec, BlueprintProjectileSpec, MoveBlueprint};
use crate::cards::{
    CardCategory, CardDef, CardEffect, CardId, CardOrigin, CardOwner, MoveTag, TargetRule,
};
use crate::roster::{StrikerId, StrikerTemplate};
use crate::stats::{BaseStats, RoleSlot};

pub const ARCHETYPE_NAMES: [&str; 3] = ["Dark Magicks", "Treasured Ally", "Butterfly Master"];

pub const UNLOCK_TIERS: &[(u32, CardId)] = &[
    // Dark Magicks (Curse)
    (1, CardId::BewitchingBeam),
    (1, CardId::EraBewitchingPulse),
    (2, CardId::EraDarkPotents),
    (3, CardId::EraEvilVortex),
    // Treasured Ally (Empowered)
    (1, CardId::EraEnchantingBeam),
    (1, CardId::EraEnchantingPulse),
    (2, CardId::EraBrightPotents),
    (3, CardId::EraSacredVortex),
    // Butterfly Master (Swarm)
    (1, CardId::EraButterfly),
    (1, CardId::EraSwarmRelease),
    (2, CardId::EraSwarmFlight),
    (3, CardId::EraSwarmDestruction),
];

pub const CARD_IDS: &[CardId] = &[
    CardId::BewitchingBeam,
    CardId::EraBewitchingPulse,
    CardId::EraDarkPotents,
    CardId::EraEvilVortex,
    CardId::EraEnchantingBeam,
    CardId::EraEnchantingPulse,
    CardId::EraBrightPotents,
    CardId::EraSacredVortex,
    CardId::EraButterfly,
    CardId::EraSwarmRelease,
    CardId::EraSwarmFlight,
    CardId::EraSwarmDestruction,
];

pub fn path_unlock_tiers(path_idx: usize) -> &'static [(u32, CardId)] {
    match path_idx % 3 {
        0 => &[
            (1, CardId::BewitchingBeam),
            (1, CardId::EraBewitchingPulse),
            (2, CardId::EraDarkPotents),
            (3, CardId::EraEvilVortex),
        ],
        1 => &[
            (1, CardId::EraEnchantingBeam),
            (1, CardId::EraEnchantingPulse),
            (2, CardId::EraBrightPotents),
            (3, CardId::EraSacredVortex),
        ],
        _ => &[
            (1, CardId::EraButterfly),
            (1, CardId::EraSwarmRelease),
            (2, CardId::EraSwarmFlight),
            (3, CardId::EraSwarmDestruction),
        ],
    }
}

pub fn builtin_template() -> StrikerTemplate {
    let p0: Vec<CardId> = path_unlock_tiers(0).iter().map(|(_, c)| *c).collect();
    let p1: Vec<CardId> = path_unlock_tiers(1).iter().map(|(_, c)| *c).collect();
    let p2: Vec<CardId> = path_unlock_tiers(2).iter().map(|(_, c)| *c).collect();
    let starter_cards = vec![
        p0[0], p0[0], p0[0], p0[1], p0[1], p0[2], p0[2], p0[3], p1[0], p2[0],
    ];
    let archetype_decks = [
        super::build_ten_card_from_path(&p0),
        super::build_ten_card_from_path(&p1),
        super::build_ten_card_from_path(&p2),
    ];
    StrikerTemplate {
        id: StrikerId::Era,
        name: "Era".to_string(),
        title: "The Empowering Enchanter".to_string(),
        archetype: "Mystic Goalie".to_string(),
        preferred_role: RoleSlot::Goalie,
        base_stats: BaseStats {
            resilience: 53.0,
            power: 59.0,
            endurance: 48.0,
            speed: 59.0,
            wit: 70.0,
            radius: 26.0,
        },
        color_rgb: [196, 78, 236],
        starter_cards,
        archetype_names: ARCHETYPE_NAMES.map(|s| s.to_string()),
        archetype_decks,
    }
}

pub fn builtin_card_def(id: CardId, owner: CardOwner) -> Option<CardDef> {
    let def = match id {
        // === Dark Magicks (Curse: -10% random unique stat up to 5 stacks; blocks buffs at 5) ===
        CardId::BewitchingBeam => CardDef {
            id,
            name: "Bewitching Beam".to_string(),
            owner,
            striker_hint: Some(StrikerId::Era),
            origin: CardOrigin::Signature,
            category: CardCategory::RangedPlay,
            tags: vec![MoveTag::Hex],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 10.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                melee: Some(BlueprintMeleeSpec {
                    range: 460.0,
                    half_width: 28.0,
                    damage: 80.0,
                    knockback: 170.0,
                    core_speed: 835.0,
                    is_beam: true,
                    shrink_secs: 4.6,
                    curse_stacks_on_hit: 1,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Medium-range beam: light knockback, Shrinks target, and applies 1 Curse.".to_string(),
        },
        CardId::EraBewitchingPulse => CardDef {
            id,
            name: "Bewitching Pulse".to_string(),
            owner,
            striker_hint: Some(StrikerId::Era),
            origin: CardOrigin::Signature,
            category: CardCategory::StrikePlay,
            tags: vec![MoveTag::Hex],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                melee: Some(BlueprintMeleeSpec {
                    swings: 2,
                    swing_interval: 0.24,
                    range: 185.0,
                    half_width: 185.0,
                    damage: 69.0,
                    knockback: 200.0,
                    core_speed: 825.0,
                    is_radial: true,
                    curse_stacks_on_hit: 1,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Pulse twice around Era, knocking back foes and applying 1 Curse each.".to_string(),
        },
        CardId::EraDarkPotents => CardDef {
            id,
            name: "Dark Potents".to_string(),
            owner,
            striker_hint: Some(StrikerId::Era),
            origin: CardOrigin::Signature,
            category: CardCategory::TempoPlay,
            tags: vec![MoveTag::Hex, MoveTag::CoreCtrl],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                channel_windup_secs: 0.54,
                stop_core_on_cast: true,
                curse_all_enemies: 1,
                ..Default::default()
            })],
            exhausts: false,
            summary: "Channel to halt the Core dead and apply 1 Curse to every enemy.".to_string(),
        },
        CardId::EraEvilVortex => CardDef {
            id,
            name: "Evil Vortex".to_string(),
            owner,
            striker_hint: Some(StrikerId::Era),
            origin: CardOrigin::Signature,
            category: CardCategory::RangedPlay,
            tags: vec![MoveTag::Hex],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 30.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                channel_windup_secs: 0.54,
                projectile: Some(BlueprintProjectileSpec {
                    speed: 1020.0,
                    radius: 58.0,
                    lifetime: 1.55,
                    damage: 132.0,
                    knockback: 298.0,
                    core_speed: 875.0,
                    pierce_players: true,
                    pierce_core: true,
                    curse_stacks_on_hit: 1,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Channel and unleash a cross-map storm that knocks back & Curses all hit.".to_string(),
        },
        // === Treasured Ally (Empowered: 1=+size, 2=+speed, 3=refill stamina; >3 refreshes) ===
        CardId::EraEnchantingBeam => CardDef {
            id,
            name: "Enchanting Beam".to_string(),
            owner,
            striker_hint: Some(StrikerId::Era),
            origin: CardOrigin::Signature,
            category: CardCategory::RangedPlay,
            tags: vec![MoveTag::Support],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 10.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                melee: Some(BlueprintMeleeSpec {
                    range: 460.0,
                    half_width: 28.0,
                    damage: 80.0,
                    knockback: 170.0,
                    core_speed: 835.0,
                    is_beam: true,
                    ally_empower_on_hit: 1,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Medium-range beam: light knockback and grants 1 Empowered to passed allies.".to_string(),
        },
        CardId::EraEnchantingPulse => CardDef {
            id,
            name: "Enchanting Pulse".to_string(),
            owner,
            striker_hint: Some(StrikerId::Era),
            origin: CardOrigin::Signature,
            category: CardCategory::StrikePlay,
            tags: vec![MoveTag::Support],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                melee: Some(BlueprintMeleeSpec {
                    swings: 2,
                    swing_interval: 0.24,
                    range: 185.0,
                    half_width: 185.0,
                    damage: 69.0,
                    knockback: 200.0,
                    core_speed: 825.0,
                    is_radial: true,
                    ally_empower_on_hit: 1,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Pulse twice around Era, knocking back foes and granting Era & nearby allies +1 Empowered each.".to_string(),
        },
        CardId::EraBrightPotents => CardDef {
            id,
            name: "Bright Potents".to_string(),
            owner,
            striker_hint: Some(StrikerId::Era),
            origin: CardOrigin::Signature,
            category: CardCategory::TempoPlay,
            tags: vec![MoveTag::Support, MoveTag::CoreCtrl],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                channel_windup_secs: 0.50,
                stop_core_on_cast: true,
                empower_all_allies: 1,
                ..Default::default()
            })],
            exhausts: false,
            summary: "Channel to halt the Core dead and grant 1 Empowered to all allies (including Era).".to_string(),
        },
        CardId::EraSacredVortex => CardDef {
            id,
            name: "Sacred Vortex".to_string(),
            owner,
            striker_hint: Some(StrikerId::Era),
            origin: CardOrigin::Signature,
            category: CardCategory::RangedPlay,
            tags: vec![MoveTag::Support],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 30.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                channel_windup_secs: 0.54,
                projectile: Some(BlueprintProjectileSpec {
                    speed: 1020.0,
                    radius: 58.0,
                    lifetime: 1.55,
                    damage: 132.0,
                    knockback: 298.0,
                    core_speed: 875.0,
                    pierce_players: true,
                    pierce_core: true,
                    ally_empower_on_pass: 1,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Channel and unleash a cross-map storm that knocks back foes & Empowers passed allies.".to_string(),
        },
        // === Butterfly Master (Swarm stacks boost Swarm Release, Flight & Destruction) ===
        CardId::EraButterfly => CardDef {
            id,
            name: "Butterfly".to_string(),
            owner,
            striker_hint: Some(StrikerId::Era),
            origin: CardOrigin::Signature,
            category: CardCategory::StrikePlay,
            tags: vec![MoveTag::Swarm],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 10.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                melee: Some(BlueprintMeleeSpec {
                    swings: 1,
                    range: 208.0,
                    half_width: 208.0,
                    damage: 92.0,
                    knockback: 225.0,
                    core_speed: 935.0,
                    is_radial: true,
                    ..Default::default()
                }),
                add_self_swarm: 1,
                ..Default::default()
            })],
            exhausts: false,
            summary: "Small light AoE knockback around Era and gain +1 Swarm stack.".to_string(),
        },
        CardId::EraSwarmRelease => CardDef {
            id,
            name: "Swarm Release".to_string(),
            owner,
            striker_hint: Some(StrikerId::Era),
            origin: CardOrigin::Signature,
            category: CardCategory::RangedPlay,
            tags: vec![MoveTag::Swarm],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                swarm_release_aoe_radius: 590.0,
                swarm_release_damage: 112.0,
                swarm_release_knockback: 290.0,
                swarm_release_core_speed: 960.0,
                ..Default::default()
            })],
            exhausts: false,
            summary: "Consume all Swarm: send 1+Swarm butterflies sequentially at enemies in a large AoE.".to_string(),
        },
        CardId::EraSwarmFlight => CardDef {
            id,
            name: "Swarm Flight".to_string(),
            owner,
            striker_hint: Some(StrikerId::Era),
            origin: CardOrigin::Signature,
            category: CardCategory::DefensePlay,
            tags: vec![MoveTag::Swarm, MoveTag::Defense],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                swarm_flight_base_secs: 1.65,
                swarm_flight_per_stack_secs: 0.42,
                ..Default::default()
            })],
            exhausts: false,
            summary: "Fly intangible while still casting abilities (+0.42s per Swarm); +1 Swarm on landing.".to_string(),
        },
        CardId::EraSwarmDestruction => CardDef {
            id,
            name: "Swarm Destruction".to_string(),
            owner,
            striker_hint: Some(StrikerId::Era),
            origin: CardOrigin::Signature,
            category: CardCategory::RangedPlay,
            tags: vec![MoveTag::Swarm],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 30.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                channel_windup_secs: 0.54,
                projectile: Some(BlueprintProjectileSpec {
                    speed: 1020.0,
                    radius: 58.0,
                    lifetime: 1.55,
                    damage: 132.0,
                    knockback: 298.0,
                    core_speed: 875.0,
                    pierce_players: true,
                    pierce_core: true,
                    scale_radius_per_swarm: 16.0,
                    scale_dmg_pct_per_swarm: 0.25,
                    consume_all_swarm: true,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Channel and unleash a cross-map storm whose size and damage scale with Swarm stacks (consumes Swarm).".to_string(),
        },
        _ => return None,
    };
    Some(def)
}
