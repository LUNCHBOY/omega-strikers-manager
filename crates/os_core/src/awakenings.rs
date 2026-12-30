use serde::{Deserialize, Serialize};

use crate::roster::StrikerId;

/// Persistent season passive upgrades ("Awakenings") that reinforce a Striker's archetypes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AwakeningId {
    // Juliette & Burn / Combo / Mobility
    SparkOfIgnition,
    WildfireCatalyst,
    RelentlessTempo,
    IronFootwork,
    MirageDrive,
    CoreOverclock,
    // Kai & Shot Caller / Close Berserker
    CaptainPresence,
    CloseQuartersFury,
    // X & Berserker / Slayer / Nemesis
    DeathlessRage,
    Headhunter,
    MarkedForVengeance,
    // Estelle & Sniper / Freeze / Core Master
    DeadeyeScope,
    AbsoluteZero,
    CurvedTrajectory,
    // Dubu & Master Chef / Iron Wall / Rolly
    FiveStarChef,
    ImmovableObject,
    PerpetualRoll,
    // Era & Buffer / Swarm / Dark Magicks
    FaeBlessing,
    KaleidoscopeSwarm,
    CursedGround,
}

#[derive(Debug, Clone, Copy)]
pub struct AwakeningDef {
    pub id: AwakeningId,
    pub name: &'static str,
    pub badge: &'static str,
    pub summary: &'static str,
}

pub fn awakening_def(id: AwakeningId) -> AwakeningDef {
    match id {
        AwakeningId::SparkOfIgnition => AwakeningDef {
            id,
            name: "Spark of Ignition",
            badge: "IGNITE",
            summary: "Hits apply +1 Burn; hitting Burning foes restores +4 Stamina.",
        },
        AwakeningId::WildfireCatalyst => AwakeningDef {
            id,
            name: "Wildfire Catalyst",
            badge: "WILDFIRE",
            summary: "Burn DOT +40%; Staggering a Burning foe triggers 130px AoE Burn splash.",
        },
        AwakeningId::RelentlessTempo => AwakeningDef {
            id,
            name: "Relentless Tempo",
            badge: "TEMPO",
            summary: "Every 3rd Combo hit grants +55 Guard and +1 Card draw next step.",
        },
        AwakeningId::IronFootwork => AwakeningDef {
            id,
            name: "Iron Footwork",
            badge: "FOOTWORK",
            summary: "Mobility/Combo cards grant +40 Guard; Dodging refunds +6 extra Stamina.",
        },
        AwakeningId::MirageDrive => AwakeningDef {
            id,
            name: "Mirage Drive",
            badge: "MIRAGE",
            summary: "Gain +15% mobility range and start each step with 1 Dodge if empty.",
        },
        AwakeningId::CoreOverclock => AwakeningDef {
            id,
            name: "Core Overclock",
            badge: "OVERCLOCK",
            summary: "Core strikes gain +15% Core velocity and apply 2s SpinBoost.",
        },
        AwakeningId::CaptainPresence => AwakeningDef {
            id,
            name: "Captain's Presence",
            badge: "CAPTAIN",
            summary: "+12% Power & +10% Speed per buffed ally; ally buffs last +35% longer.",
        },
        AwakeningId::CloseQuartersFury => AwakeningDef {
            id,
            name: "Close-Quarters Fury",
            badge: "BRAWL",
            summary: "Hits within 230px deal +30% dmg/KB & grant 1 Dodge if empty.",
        },
        AwakeningId::DeathlessRage => AwakeningDef {
            id,
            name: "Deathless Rage",
            badge: "RAGE",
            summary: "Gain up to +55% Power & +25% Stagger Lifesteal as Stagger drops.",
        },
        AwakeningId::Headhunter => AwakeningDef {
            id,
            name: "Headhunter",
            badge: "SLAYER",
            summary: "Scoring a KO grants +1 Slayer stack (+Power/+Speed) & heals 35% Stagger.",
        },
        AwakeningId::MarkedForVengeance => AwakeningDef {
            id,
            name: "Marked for Vengeance",
            badge: "NEMESIS",
            summary: "+30% dmg/KB vs Nemesis/Marked/Hexed foes & take -25% dmg from them.",
        },
        AwakeningId::DeadeyeScope => AwakeningDef {
            id,
            name: "Deadeye Scope",
            badge: "SNIPER",
            summary: "Hits from 340px+ deal +32% dmg/KB and apply +1 Chill.",
        },
        AwakeningId::AbsoluteZero => AwakeningDef {
            id,
            name: "Absolute Zero",
            badge: "FREEZE",
            summary: "Chill Freezes at 3 stacks (instead of 4); Frozen shatter deals +140 dmg.",
        },
        AwakeningId::CurvedTrajectory => AwakeningDef {
            id,
            name: "Curved Trajectory",
            badge: "CURVE",
            summary: "Core strikes impart lateral CurveSpin around Goalie & 1.5s Acceleration.",
        },
        AwakeningId::FiveStarChef => AwakeningDef {
            id,
            name: "Five-Star Chef",
            badge: "CHEF",
            summary: "Spawns a free Tofu Dish at kickoff; Tofu Dishes heal +40% & Supercharge.",
        },
        AwakeningId::ImmovableObject => AwakeningDef {
            id,
            name: "Unstoppable Wall",
            badge: "WALL",
            summary: "+65% Knockback Resist, +18% body size & +110 Guard every step start.",
        },
        AwakeningId::PerpetualRoll => AwakeningDef {
            id,
            name: "Perpetual Roll",
            badge: "ROLLY",
            summary: "[Mobility] moves cost -6 Stamina (min 4) and grant +1 Roll Momentum.",
        },
        AwakeningId::FaeBlessing => AwakeningDef {
            id,
            name: "Fae Blessing",
            badge: "BUFFER",
            summary: "Buffing an ally grants both caster and ally +55 Guard & +8 Stamina.",
        },
        AwakeningId::KaleidoscopeSwarm => AwakeningDef {
            id,
            name: "Kaleidoscope Swarm",
            badge: "SWARM",
            summary: "Every 2nd card played spawns a homing Mystic Butterfly projectile.",
        },
        AwakeningId::CursedGround => AwakeningDef {
            id,
            name: "Cursed Ground",
            badge: "HEX",
            summary: "Shrunk/Hexed last +40% longer; hitting Hexed foes drains 6 extra Stamina.",
        },
    }
}

pub fn awakening_pool_for_striker(id: StrikerId) -> &'static [AwakeningId] {
    match id {
        StrikerId::Juno => &[
            AwakeningId::CoreOverclock,
            AwakeningId::MirageDrive,
            AwakeningId::AbsoluteZero,
            AwakeningId::FaeBlessing,
            AwakeningId::CaptainPresence,
            AwakeningId::DeadeyeScope,
        ],
        StrikerId::Asher => &[
            AwakeningId::ImmovableObject,
            AwakeningId::IronFootwork,
            AwakeningId::SparkOfIgnition,
            AwakeningId::CloseQuartersFury,
            AwakeningId::CoreOverclock,
            AwakeningId::WildfireCatalyst,
        ],
        StrikerId::Atlas => &[
            AwakeningId::CloseQuartersFury,
            AwakeningId::FaeBlessing,
            AwakeningId::CurvedTrajectory,
            AwakeningId::CaptainPresence,
            AwakeningId::ImmovableObject,
            AwakeningId::CoreOverclock,
        ],
        StrikerId::Luna => &[
            AwakeningId::DeadeyeScope,
            AwakeningId::MirageDrive,
            AwakeningId::SparkOfIgnition,
            AwakeningId::CoreOverclock,
            AwakeningId::IronFootwork,
            AwakeningId::WildfireCatalyst,
        ],
        StrikerId::Drekar => &[
            AwakeningId::CloseQuartersFury,
            AwakeningId::MirageDrive,
            AwakeningId::MarkedForVengeance,
            AwakeningId::Headhunter,
            AwakeningId::IronFootwork,
            AwakeningId::CoreOverclock,
        ],
        StrikerId::AiMi => &[
            AwakeningId::CoreOverclock,
            AwakeningId::MirageDrive,
            AwakeningId::FaeBlessing,
            AwakeningId::CaptainPresence,
            AwakeningId::IronFootwork,
            AwakeningId::DeadeyeScope,
        ],
        StrikerId::Rune => &[
            AwakeningId::MirageDrive,
            AwakeningId::CursedGround,
            AwakeningId::DeadeyeScope,
            AwakeningId::CoreOverclock,
            AwakeningId::IronFootwork,
            AwakeningId::MarkedForVengeance,
        ],
        StrikerId::Zentaro => &[
            AwakeningId::MirageDrive,
            AwakeningId::IronFootwork,
            AwakeningId::DeadeyeScope,
            AwakeningId::CloseQuartersFury,
            AwakeningId::CoreOverclock,
            AwakeningId::Headhunter,
        ],
        StrikerId::Rasmus => &[
            AwakeningId::CloseQuartersFury,
            AwakeningId::Headhunter,
            AwakeningId::MarkedForVengeance,
            AwakeningId::DeathlessRage,
            AwakeningId::MirageDrive,
            AwakeningId::CoreOverclock,
        ],
        StrikerId::Finii => &[
            AwakeningId::DeadeyeScope,
            AwakeningId::CursedGround,
            AwakeningId::MarkedForVengeance,
            AwakeningId::CoreOverclock,
            AwakeningId::CurvedTrajectory,
            AwakeningId::CloseQuartersFury,
        ],
        StrikerId::Kazan => &[
            AwakeningId::CloseQuartersFury,
            AwakeningId::ImmovableObject,
            AwakeningId::IronFootwork,
            AwakeningId::MirageDrive,
            AwakeningId::CoreOverclock,
            AwakeningId::DeathlessRage,
        ],
        StrikerId::Mako => &[
            AwakeningId::CoreOverclock,
            AwakeningId::CaptainPresence,
            AwakeningId::ImmovableObject,
            AwakeningId::CloseQuartersFury,
            AwakeningId::FaeBlessing,
            AwakeningId::CurvedTrajectory,
        ],
        StrikerId::Nao => &[
            AwakeningId::MarkedForVengeance,
            AwakeningId::FaeBlessing,
            AwakeningId::DeadeyeScope,
            AwakeningId::CoreOverclock,
            AwakeningId::CaptainPresence,
            AwakeningId::CurvedTrajectory,
        ],
        StrikerId::Octavia => &[
            AwakeningId::CoreOverclock,
            AwakeningId::IronFootwork,
            AwakeningId::CloseQuartersFury,
            AwakeningId::CurvedTrajectory,
            AwakeningId::MirageDrive,
            AwakeningId::Headhunter,
        ],
        StrikerId::Vyce => &[
            AwakeningId::DeadeyeScope,
            AwakeningId::MirageDrive,
            AwakeningId::DeathlessRage,
            AwakeningId::CoreOverclock,
            AwakeningId::IronFootwork,
            AwakeningId::CloseQuartersFury,
        ],
        StrikerId::Juliette => &[
            AwakeningId::SparkOfIgnition,
            AwakeningId::WildfireCatalyst,
            AwakeningId::RelentlessTempo,
            AwakeningId::IronFootwork,
            AwakeningId::MirageDrive,
            AwakeningId::CloseQuartersFury,
        ],
        StrikerId::Kai => &[
            AwakeningId::SparkOfIgnition,
            AwakeningId::WildfireCatalyst,
            AwakeningId::CaptainPresence,
            AwakeningId::CloseQuartersFury,
            AwakeningId::CoreOverclock,
            AwakeningId::MirageDrive,
        ],
        StrikerId::X => &[
            AwakeningId::DeathlessRage,
            AwakeningId::Headhunter,
            AwakeningId::MarkedForVengeance,
            AwakeningId::CloseQuartersFury,
            AwakeningId::ImmovableObject,
            AwakeningId::RelentlessTempo,
        ],
        StrikerId::Estelle => &[
            AwakeningId::DeadeyeScope,
            AwakeningId::AbsoluteZero,
            AwakeningId::CurvedTrajectory,
            AwakeningId::CoreOverclock,
            AwakeningId::MirageDrive,
            AwakeningId::KaleidoscopeSwarm,
        ],
        StrikerId::Dubu => &[
            AwakeningId::FiveStarChef,
            AwakeningId::ImmovableObject,
            AwakeningId::PerpetualRoll,
            AwakeningId::FaeBlessing,
            AwakeningId::CoreOverclock,
            AwakeningId::IronFootwork,
        ],
        StrikerId::Era => &[
            AwakeningId::FaeBlessing,
            AwakeningId::KaleidoscopeSwarm,
            AwakeningId::CursedGround,
            AwakeningId::CaptainPresence,
            AwakeningId::CurvedTrajectory,
            AwakeningId::AbsoluteZero,
        ],
    }
}
