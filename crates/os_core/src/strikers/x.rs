use crate::blueprint::{
    BlueprintDashSpec, BlueprintLeapSpec, BlueprintMeleeSpec, MoveBlueprint,
};
use crate::cards::{
    CardCategory, CardDef, CardEffect, CardId, CardOrigin, CardOwner, MoveTag, TargetRule,
};
use crate::roster::{StrikerId, StrikerTemplate};
use crate::stats::{BaseStats, RoleSlot};

pub const ARCHETYPE_NAMES: [&str; 3] = ["Berserker", "Slayer", "Iron Brawler"];

pub const UNLOCK_TIERS: &[(u32, CardId)] = &[
    // Berserker (Blood Rage)
    (1, CardId::XFuriousPunch),
    (1, CardId::BellRinger),
    (2, CardId::XBullLunge),
    (3, CardId::XBloodGod),
    // Slayer (Headhunter)
    (1, CardId::XChainWhip),
    (1, CardId::XDeathringer),
    (2, CardId::XDeathcharge),
    (3, CardId::XSlayer),
    // Iron Brawler (Unstoppable)
    (1, CardId::XPull),
    (1, CardId::XPound),
    (2, CardId::XLeap),
    (3, CardId::XIronWall),
];

pub const CARD_IDS: &[CardId] = &[
    CardId::XFuriousPunch,
    CardId::BellRinger,
    CardId::XBullLunge,
    CardId::XBloodGod,
    CardId::XChainWhip,
    CardId::XDeathringer,
    CardId::XDeathcharge,
    CardId::XSlayer,
    CardId::XPull,
    CardId::XPound,
    CardId::XLeap,
    CardId::XIronWall,
];

pub fn path_unlock_tiers(path_idx: usize) -> &'static [(u32, CardId)] {
    match path_idx % 3 {
        0 => &[
            (1, CardId::XFuriousPunch),
            (1, CardId::BellRinger),
            (2, CardId::XBullLunge),
            (3, CardId::XBloodGod),
        ],
        1 => &[
            (1, CardId::XChainWhip),
            (1, CardId::XDeathringer),
            (2, CardId::XDeathcharge),
            (3, CardId::XSlayer),
        ],
        _ => &[
            (1, CardId::XPull),
            (1, CardId::XPound),
            (2, CardId::XLeap),
            (3, CardId::XIronWall),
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
    let p2_deck = vec![
        p2[0], p2[0],
        p2[1], p2[1], p2[1], p2[1],
        p2[2], p2[2], p2[2],
        p2[3],
    ];
    let archetype_decks = [
        super::build_ten_card_from_path(&p0),
        super::build_ten_card_from_path(&p1),
        p2_deck,
    ];
    StrikerTemplate {
        id: StrikerId::X,
        name: "X".to_string(),
        title: "The Eccentric Brawler".to_string(),
        archetype: "Heavy Forward".to_string(),
        preferred_role: RoleSlot::Striker,
        base_stats: BaseStats {
            resilience: 69.0,
            power: 76.0,
            endurance: 44.0,
            speed: 48.0,
            wit: 32.0,
            radius: 34.0,
        },
        color_rgb: [228, 38, 108],
        starter_cards,
        archetype_names: ARCHETYPE_NAMES.map(|s| s.to_string()),
        archetype_decks,
    }
}

pub fn builtin_card_def(id: CardId, owner: CardOwner) -> Option<CardDef> {
    let def = match id {
        // === Berserker (Blood Rage: scales stronger at lower HP) ===
        CardId::XFuriousPunch => CardDef {
            id,
            name: "Furious Punch".to_string(),
            owner,
            striker_hint: Some(StrikerId::X),
            origin: CardOrigin::Signature,
            category: CardCategory::StrikePlay,
            tags: vec![MoveTag::Berserker, MoveTag::Strike],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 10.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                melee: Some(BlueprintMeleeSpec {
                    range: 175.0,
                    half_width: 78.0,
                    damage: 174.0,
                    knockback: 340.0,
                    core_speed: 955.0,
                    blood_rage_lifesteal_max: 0.65,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Short-range punch. Blood Rage: gains scaling Lifesteal as HP drops.".to_string(),
        },
        CardId::BellRinger => CardDef {
            id,
            name: "Bell Ringer".to_string(),
            owner,
            striker_hint: Some(StrikerId::X),
            origin: CardOrigin::Signature,
            category: CardCategory::StrikePlay,
            tags: vec![MoveTag::Berserker, MoveTag::Strike],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                melee: Some(BlueprintMeleeSpec {
                    range: 150.0,
                    half_width: 150.0,
                    damage: 164.0,
                    knockback: 385.0,
                    core_speed: 890.0,
                    is_radial: true,
                    edge_sweetspot_dmg_mult: 1.48,
                    blood_rage_kb_mult: 0.84,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Circular swing dealing extra edge damage. Blood Rage: knockback scales with missing HP.".to_string(),
        },
        CardId::XBullLunge => CardDef {
            id,
            name: "Bull Lunge".to_string(),
            owner,
            striker_hint: Some(StrikerId::X),
            origin: CardOrigin::Signature,
            category: CardCategory::RushPlay,
            tags: vec![MoveTag::Berserker, MoveTag::Mobility],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                dash: Some(BlueprintDashSpec {
                    distance: 235.0,
                    speed: 840.0,
                    damage: 155.0,
                    knockback: 370.0,
                    core_speed: 900.0,
                    drag_targets: true,
                    blood_rage_range_mult: 0.84,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Short dash dragging hit targets along. Blood Rage: bonus dash range when low HP.".to_string(),
        },
        CardId::XBloodGod => CardDef {
            id,
            name: "Blood God".to_string(),
            owner,
            striker_hint: Some(StrikerId::X),
            origin: CardOrigin::Signature,
            category: CardCategory::TempoPlay,
            tags: vec![MoveTag::Berserker, MoveTag::Support],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 30.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                self_hp_drain_max_pct: 0.80,
                refill_stamina: true,
                draw_cards: 4,
                ..Default::default()
            })],
            exhausts: false,
            summary: "Drain 80% max HP (clamped to 1 HP), refill Stamina to full, and draw 4 cards.".to_string(),
        },
        // === Slayer (Headhunter: scales with KOs, lost on self-KO) ===
        CardId::XChainWhip => CardDef {
            id,
            name: "Chain Whip".to_string(),
            owner,
            striker_hint: Some(StrikerId::X),
            origin: CardOrigin::Signature,
            category: CardCategory::StrikePlay,
            tags: vec![MoveTag::Slayer, MoveTag::Strike],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 10.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                melee: Some(BlueprintMeleeSpec {
                    swings: 2,
                    swing_interval: 0.18,
                    range: 245.0,
                    half_width: 56.0,
                    damage: 74.0,
                    knockback: 178.0,
                    core_speed: 765.0,
                    alternating_lateral_offset: 26.0,
                    headhunter_range_per_ko: 26.0,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Twin sequential left/right chain snaps. Headhunter: range increases with KOs.".to_string(),
        },
        CardId::XDeathringer => CardDef {
            id,
            name: "Deathringer".to_string(),
            owner,
            striker_hint: Some(StrikerId::X),
            origin: CardOrigin::Signature,
            category: CardCategory::StrikePlay,
            tags: vec![MoveTag::Slayer, MoveTag::Strike],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                melee: Some(BlueprintMeleeSpec {
                    range: 150.0,
                    half_width: 150.0,
                    damage: 164.0,
                    knockback: 385.0,
                    core_speed: 890.0,
                    is_radial: true,
                    edge_sweetspot_dmg_mult: 1.10,
                    headhunter_windup_speed_per_ko: 0.24,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Circular cleave dealing extra edge damage. Headhunter: cast speed scales with KOs.".to_string(),
        },
        CardId::XDeathcharge => CardDef {
            id,
            name: "Deathcharge".to_string(),
            owner,
            striker_hint: Some(StrikerId::X),
            origin: CardOrigin::Signature,
            category: CardCategory::RushPlay,
            tags: vec![MoveTag::Slayer, MoveTag::Mobility],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                dash: Some(BlueprintDashSpec {
                    distance: 235.0,
                    speed: 840.0,
                    damage: 155.0,
                    knockback: 370.0,
                    core_speed: 900.0,
                    drag_targets: true,
                    headhunter_speed_per_ko: 165.0,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Short dash dragging hit targets along. Headhunter: dash speed scales with KOs.".to_string(),
        },
        CardId::XSlayer => CardDef {
            id,
            name: "Slayer".to_string(),
            owner,
            striker_hint: Some(StrikerId::X),
            origin: CardOrigin::Signature,
            category: CardCategory::TempoPlay,
            tags: vec![MoveTag::Slayer, MoveTag::Support],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 30.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                headhunter_stat_buff_secs: 15.0,
                ..Default::default()
            })],
            exhausts: false,
            summary: "Gain temporary all-stat boosts for 15s scaling with Headhunter KOs.".to_string(),
        },
        // === Iron Brawler (Unstoppable stacks) ===
        CardId::XPull => CardDef {
            id,
            name: "Pull".to_string(),
            owner,
            striker_hint: Some(StrikerId::X),
            origin: CardOrigin::Signature,
            category: CardCategory::StrikePlay,
            tags: vec![MoveTag::Wall, MoveTag::CoreCtrl],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 10.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                melee: Some(BlueprintMeleeSpec {
                    range: 255.0,
                    half_width: 66.0,
                    damage: 140.0,
                    knockback: 90.0,
                    core_speed: 0.0,
                    stun_secs: 0.68,
                    pull_first_target: true,
                    unbreakable_on_any_hit: 1,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Grab first target and pull to X (stops Core dead). Hit grants +1 Unstoppable stack.".to_string(),
        },
        CardId::XPound => CardDef {
            id,
            name: "Pound".to_string(),
            owner,
            striker_hint: Some(StrikerId::X),
            origin: CardOrigin::Signature,
            category: CardCategory::StrikePlay,
            tags: vec![MoveTag::Wall, MoveTag::Strike],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                melee: Some(BlueprintMeleeSpec {
                    range: 200.0,
                    half_width: 80.0,
                    damage: 188.0,
                    knockback: 345.0,
                    core_speed: 935.0,
                    close_sweetspot_dist: 148.0,
                    close_sweetspot_kb_mult: 1.52,
                    unbreakable_on_close_sweetspot: 1,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Brutal punch with 1.52x knockback at point-blank; sweetspot grants +1 Unstoppable stack.".to_string(),
        },
        CardId::XLeap => CardDef {
            id,
            name: "Leap".to_string(),
            owner,
            striker_hint: Some(StrikerId::X),
            origin: CardOrigin::Signature,
            category: CardCategory::RushPlay,
            tags: vec![MoveTag::Wall, MoveTag::Mobility],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                leap: Some(BlueprintLeapSpec {
                    range: 325.0,
                    radius: 125.0,
                    apex_height: 112.0,
                    damage: 188.0,
                    knockback: 358.0,
                    core_speed: 950.0,
                    stun_secs: 1.10,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Leap into the air and slam down, stunning targets hit for 1.35s.".to_string(),
        },
        CardId::XIronWall => CardDef {
            id,
            name: "Iron Wall".to_string(),
            owner,
            striker_hint: Some(StrikerId::X),
            origin: CardOrigin::Signature,
            category: CardCategory::DefensePlay,
            tags: vec![MoveTag::Wall, MoveTag::Defense],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 30.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                unbreakable_stacks: 3,
                giant_growth_secs: 15.0,
                guard_gain: 225.0,
                ..Default::default()
            })],
            exhausts: false,
            summary: "Gain 3 Unstoppable stacks and grow +30% in size for 15s, plus 240 Guard.".to_string(),
        },
        _ => return None,
    };
    Some(def)
}
