use crate::blueprint::{
    BlueprintDashSpec, BlueprintLeapSpec, BlueprintMeleeSpec, BlueprintSpawnSpec, MoveBlueprint,
};
use crate::cards::{
    CardCategory, CardDef, CardEffect, CardId, CardOrigin, CardOwner, MoveTag, SoondubuKind,
    TargetRule,
};
use crate::roster::{StrikerId, StrikerTemplate};
use crate::stats::{BaseStats, RoleSlot};

pub const ARCHETYPE_NAMES: [&str; 3] = ["Master Chef", "Iron Wall", "Rolly Poly"];

pub const UNLOCK_TIERS: &[(u32, CardId)] = &[
    // Master Chef
    (1, CardId::DubuSpicySoondubu),
    (1, CardId::DubuSoupySoondubu),
    (2, CardId::DubuTofuSmash),
    (3, CardId::DubuWallOfTofu),
    // Iron Wall
    (1, CardId::DubuIronStance),
    (1, CardId::DubuGrapple),
    (2, CardId::DubuHomerun),
    (3, CardId::DubuTofuFortress),
    // Rolly Poly
    (1, CardId::DubuRoll),
    (1, CardId::DubuButtBounce),
    (2, CardId::DubuRollyUnstoppable),
    (3, CardId::DubuPinball),
];

pub const CARD_IDS: &[CardId] = &[
    CardId::DubuSpicySoondubu,
    CardId::DubuSoupySoondubu,
    CardId::DubuTofuSmash,
    CardId::DubuWallOfTofu,
    CardId::DubuIronStance,
    CardId::DubuGrapple,
    CardId::DubuHomerun,
    CardId::DubuTofuFortress,
    CardId::DubuRoll,
    CardId::DubuButtBounce,
    CardId::DubuRollyUnstoppable,
    CardId::DubuPinball,
];

pub fn path_unlock_tiers(path_idx: usize) -> &'static [(u32, CardId)] {
    match path_idx % 3 {
        0 => &[
            (1, CardId::DubuSpicySoondubu),
            (1, CardId::DubuSoupySoondubu),
            (2, CardId::DubuTofuSmash),
            (3, CardId::DubuWallOfTofu),
        ],
        1 => &[
            (1, CardId::DubuIronStance),
            (1, CardId::DubuGrapple),
            (2, CardId::DubuHomerun),
            (3, CardId::DubuTofuFortress),
        ],
        _ => &[
            (1, CardId::DubuRoll),
            (1, CardId::DubuButtBounce),
            (2, CardId::DubuRollyUnstoppable),
            (3, CardId::DubuPinball),
        ],
    }
}

pub fn builtin_template() -> StrikerTemplate {
    let p0_deck = vec![
        CardId::DubuSpicySoondubu,
        CardId::DubuSpicySoondubu,
        CardId::DubuSpicySoondubu,
        CardId::DubuSoupySoondubu,
        CardId::DubuSoupySoondubu,
        CardId::DubuTofuSmash,
        CardId::DubuTofuSmash,
        CardId::DubuTofuSmash,
        CardId::DubuWallOfTofu,
        CardId::DubuWallOfTofu,
    ];
    let p1: Vec<CardId> = path_unlock_tiers(1).iter().map(|(_, c)| *c).collect();
    let p2: Vec<CardId> = path_unlock_tiers(2).iter().map(|(_, c)| *c).collect();
    let starter_cards = vec![
        CardId::DubuSpicySoondubu,
        CardId::DubuSpicySoondubu,
        CardId::DubuSpicySoondubu,
        CardId::DubuSoupySoondubu,
        CardId::DubuSoupySoondubu,
        CardId::DubuTofuSmash,
        CardId::DubuTofuSmash,
        CardId::DubuWallOfTofu,
        p1[0],
        p2[0],
    ];
    let p1_deck = vec![
        CardId::DubuIronStance,
        CardId::DubuIronStance,
        CardId::DubuIronStance,
        CardId::DubuGrapple,
        CardId::DubuGrapple,
        CardId::DubuHomerun,
        CardId::DubuHomerun,
        CardId::DubuHomerun,
        CardId::DubuTofuFortress,
        CardId::DubuTofuFortress,
    ];
    let p2_deck = vec![
        CardId::DubuRoll,
        CardId::DubuRoll,
        CardId::DubuRoll,
        CardId::DubuButtBounce,
        CardId::DubuButtBounce,
        CardId::DubuButtBounce,
        CardId::DubuButtBounce,
        CardId::DubuRollyUnstoppable,
        CardId::DubuPinball,
        CardId::DubuPinball,
    ];
    let archetype_decks = [
        p0_deck,
        p1_deck,
        p2_deck,
    ];
    StrikerTemplate {
        id: StrikerId::Dubu,
        name: "Dubu".to_string(),
        title: "The Endearing Defender".to_string(),
        archetype: "Wall Goalie".to_string(),
        preferred_role: RoleSlot::Goalie,
        base_stats: BaseStats {
            resilience: 94.0,
            power: 69.0,
            endurance: 78.0,
            speed: 60.0,
            wit: 77.0,
            radius: 37.0,
        },
        color_rgb: [245, 138, 44],
        starter_cards,
        archetype_names: ARCHETYPE_NAMES.map(|s| s.to_string()),
        archetype_decks,
    }
}

pub fn builtin_card_def(id: CardId, owner: CardOwner) -> Option<CardDef> {
    let def = match id {
        CardId::DubuSpicySoondubu => CardDef {
            id,
            name: "Spicy Soondubu".to_string(),
            owner,
            striker_hint: Some(StrikerId::Dubu),
            origin: CardOrigin::Signature,
            category: CardCategory::DefensePlay,
            tags: vec![MoveTag::Chef, MoveTag::Burn, MoveTag::Support],
            target_rule: TargetRule::AllyCharacter,
            stamina_cost: 10.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::ThrowSoondubu {
                range: 780.0,
                bowl_radius: 36.0,
                duration: 10.0,
                kind: SoondubuKind::Spicy,
            }],
            exhausts: false,
            summary: "Throw Spicy Soondubu. Eater takes 1 Burn but deals +1 Burn on attacks for 5s.".to_string(),
        },
        CardId::DubuSoupySoondubu => CardDef {
            id,
            name: "Soupy Soondubu".to_string(),
            owner,
            striker_hint: Some(StrikerId::Dubu),
            origin: CardOrigin::Signature,
            category: CardCategory::DefensePlay,
            tags: vec![MoveTag::Chef, MoveTag::Support],
            target_rule: TargetRule::AllyCharacter,
            stamina_cost: 10.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::ThrowSoondubu {
                range: 780.0,
                bowl_radius: 36.0,
                duration: 10.0,
                kind: SoondubuKind::Soupy,
            }],
            exhausts: false,
            summary: "Throw Soupy Soondubu. Eater has Evade Stamina cost halved for 5s.".to_string(),
        },
        CardId::DubuWallOfTofu => CardDef {
            id,
            name: "Wall of Tofu".to_string(),
            owner,
            striker_hint: Some(StrikerId::Dubu),
            origin: CardOrigin::Signature,
            category: CardCategory::DefensePlay,
            tags: vec![MoveTag::Chef, MoveTag::Wall, MoveTag::Defense],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 30.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::SpawnTofuWall {
                range: 520.0,
                block_count: 5,
                block_radius: 33.0,
                spacing: 56.0,
                duration: 5.4,
                heal_amount: 94.0,
            }],
            exhausts: false,
            summary: "Drop a wall of giant Tofu blocks blocking movement & Core; allies can eat blocks to heal.".to_string(),
        },
        CardId::DubuTofuSmash => CardDef {
            id,
            name: "Tofu Smash".to_string(),
            owner,
            striker_hint: Some(StrikerId::Dubu),
            origin: CardOrigin::Signature,
            category: CardCategory::StrikePlay,
            tags: vec![MoveTag::Chef, MoveTag::Strike],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::TofuSmashDouble {
                range: 192.0,
                half_width: 72.0,
                first_damage: 76.0,
                first_knockback: 280.0,
                second_damage: 84.0,
                second_knockback: 380.0,
                second_delay: 0.18,
                core_speed: 975.0,
            }],
            exhausts: false,
            summary: "Whack back and forth 2 times in front of Dubu, knocking opponents back.".to_string(),
        },
        CardId::DubuIronStance => CardDef {
            id,
            name: "Iron Stance".to_string(),
            owner,
            striker_hint: Some(StrikerId::Dubu),
            origin: CardOrigin::Signature,
            category: CardCategory::DefensePlay,
            tags: vec![MoveTag::Wall, MoveTag::Defense],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 10.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                unbreakable_stacks: 1,
                guard_gain: 88.0,
                ..Default::default()
            })],
            exhausts: false,
            summary: "Sumo leg slam gaining 1 stack of Unbreakable (negates an incoming attack; max 3)."
                .to_string(),
        },
        CardId::DubuGrapple => CardDef {
            id,
            name: "Grapple".to_string(),
            owner,
            striker_hint: Some(StrikerId::Dubu),
            origin: CardOrigin::Signature,
            category: CardCategory::RushPlay,
            tags: vec![MoveTag::Wall, MoveTag::CoreCtrl],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                dash: Some(BlueprintDashSpec {
                    distance: 275.0,
                    speed: 910.0,
                    damage: 132.0,
                    knockback: 90.0,
                    core_speed: 0.0,
                    stop_on_first_hit: true,
                    stop_core_dead: true,
                    grapple_stun_secs: 2.7,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Short-range lunge grappling first foe for a 3s Stun, or stopping the Core dead."
                .to_string(),
        },
        CardId::DubuHomerun => CardDef {
            id,
            name: "Homerun".to_string(),
            owner,
            striker_hint: Some(StrikerId::Dubu),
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
                    swings: 1,
                    swing_interval: 0.16,
                    range: 226.0,
                    half_width: 98.0,
                    damage: 248.0,
                    knockback: 468.0,
                    core_speed: 1510.0,
                    windup_charge_max: 0.90,
                    max_charge_dmg_mult: 1.90,
                    max_charge_kb_mult: 1.85,
                    max_charge_core_mult: 1.65,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Wind up a charged tofu-paddle swing; longer windup hits harder up to max charge."
                .to_string(),
        },
        CardId::DubuTofuFortress => CardDef {
            id,
            name: "Tofu Fortress".to_string(),
            owner,
            striker_hint: Some(StrikerId::Dubu),
            origin: CardOrigin::Signature,
            category: CardCategory::DefensePlay,
            tags: vec![MoveTag::Wall, MoveTag::Defense],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 30.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                spawn: Some(BlueprintSpawnSpec {
                    range: 150.0,
                    count: 7,
                    line_spacing: 58.0,
                    radius: 36.0,
                    duration: 8.2,
                    blocks_players: true,
                    blocks_core: true,
                    ally_eat_heal: 0.0,
                    soondubu_kind: None,
                    bracket_fortress: true,
                    rock_hard: true,
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Drop a `[`-shaped wall of rock-hard inedible Tofu centered around Dubu blocking movement and the Core."
                .to_string(),
        },
        CardId::DubuRoll => CardDef {
            id,
            name: "Roll".to_string(),
            owner,
            striker_hint: Some(StrikerId::Dubu),
            origin: CardOrigin::Signature,
            category: CardCategory::RushPlay,
            tags: vec![MoveTag::Mobility, MoveTag::Tempo],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 10.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                dash: Some(BlueprintDashSpec {
                    distance: 315.0,
                    speed: 940.0,
                    damage: 50.0,
                    knockback: 140.0,
                    core_speed: 890.0,
                    stop_on_first_hit: true,
                    tempo_gain_on_hit: 1,
                    tempo_self_draw_req: 4,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Curl into a ball and roll, stopping at max range or first hit (+1 Tempo on hit; Tempo cost 4)."
                .to_string(),
        },
        CardId::DubuButtBounce => CardDef {
            id,
            name: "Butt Bounce".to_string(),
            owner,
            striker_hint: Some(StrikerId::Dubu),
            origin: CardOrigin::Signature,
            category: CardCategory::RushPlay,
            tags: vec![MoveTag::Mobility, MoveTag::Tempo],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                leap: Some(BlueprintLeapSpec {
                    range: 295.0,
                    radius: 112.0,
                    apex_height: 82.0,
                    damage: 66.0,
                    knockback: 170.0,
                    core_speed: 900.0,
                    tempo_per_hit: 1,
                    tempo_self_draw_req: 4,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Bounce into the air and slam target area; each target hit adds +1 Tempo (Tempo cost 4)."
                .to_string(),
        },
        CardId::DubuRollyUnstoppable => CardDef {
            id,
            name: "Unstoppable".to_string(),
            owner,
            striker_hint: Some(StrikerId::Dubu),
            origin: CardOrigin::Signature,
            category: CardCategory::DefensePlay,
            tags: vec![MoveTag::Mobility, MoveTag::Support],
            target_rule: TargetRule::Untargeted,
            stamina_cost: 20.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                cleanse_status_immune_secs: 6.0,
                refill_stamina: true,
                requires_ko_ally: true,
                ..Default::default()
            })],
            exhausts: false,
            summary: "Only castable when an ally is KO'd: cleanse all statuses, become Status Immune, and refill Stamina."
                .to_string(),
        },
        CardId::DubuPinball => CardDef {
            id,
            name: "Pinball".to_string(),
            owner,
            striker_hint: Some(StrikerId::Dubu),
            origin: CardOrigin::Signature,
            category: CardCategory::RushPlay,
            tags: vec![MoveTag::Mobility, MoveTag::Tempo],
            target_rule: TargetRule::CoreOrCharacter,
            stamina_cost: 30.0,
            take_aim: false,
            min_tempo_to_cast: 0,
            draw_on_play: 0,
            effects: vec![CardEffect::Blueprint(MoveBlueprint {
                dash: Some(BlueprintDashSpec {
                    distance: 1250.0,
                    speed: 950.0,
                    damage: 66.0,
                    knockback: 165.0,
                    core_speed: 920.0,
                    tempo_gain_on_hit: 1,
                    pinball_max_bounces: 3,
                    pinball_duration: 1.65,
                    ..Default::default()
                }),
                ..Default::default()
            })],
            exhausts: false,
            summary: "Full-map ball roll bouncing off up to 3 targets or walls; +1 Tempo per hit."
                .to_string(),
        },
        _ => return None,
    };
    Some(def)
}
