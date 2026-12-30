//! Pure deterministic simulation core for the Omega Strikers club-manager roguelite.

pub mod ai;
pub mod archetype_cards;
pub mod arena;
pub mod awakenings;
pub mod blueprint;
pub mod campaign;
pub mod cards;
pub mod data_db;
pub mod match_sim;
pub mod physics;
pub mod roguelite;
pub mod roster;
pub mod stats;
pub mod strikers;
pub mod venue;
pub use venue::Venue;

pub use ai::{card_windup_tier_and_secs, execute_striker_card_in_lab, is_signature_special};
pub use arena::{
    nearest_safe_corner, player_coach_rail_point, project_player_coach_rail, ActivePointTactic,
    ArenaState, ArmedCard, BeamFlash, BeamStyle, CoachCommandKind, CoachEmote, CoreState, Creation,
    DashMotion, EventTag, FireRingZone, FireTrailPatch, FireWallLine, GoalBarrier,
    GoalCelebrationInfo, IgnitionZone, KoCelebrationInfo, LeapMotion, MarkedTargetId,
    PendingBurstShot, PendingLandingShot, PendingMeleeSwing, PowerOrb, Projectile, QueuedCard,
    ReflectionPrism, SidelineCoach, SimEvent, StealthMine, StrikerEntity, TofuDish,
    ARENA_HALF_H, ARENA_HALF_W, COACH_CARD_INTERVAL_SECS, COACH_OPENING_INTERVAL_SECS,
    COACH_TACTIC_DURATION_SECS, CORE_RADIUS, GOAL_GATE_SLIDE_DURATION, GOAL_GATE_UNLOCK_DELAY,
    GOAL_HALF_H, SAFE_CORNERS,
};
pub use awakenings::{awakening_def, awakening_pool_for_striker, AwakeningDef, AwakeningId};
pub use archetype_cards::{
    archetype_cards_for_path, build_archetype_preset_deck, striker_archetype_names,
    striker_unlock_tiers,
};
pub use campaign::{
    apply_match_xp_and_growth, apply_striker_training, apply_team_bonding, ClubRoster, CoachGender,
    PersistentStriker, PlayoffBracket, SeasonPhase, SeasonState, TrainingActivity,
};
pub use blueprint::{
    BlueprintDashSpec, BlueprintMeleeSpec, BlueprintProjectileSpec, BlueprintSpawnSpec,
    MoveBlueprint,
};
pub use cards::{
    aerial_salvo_lateral_offset, build_coach_deck, build_striker_personal_deck, build_team_deck,
    build_team_deck_with_overrides, builtin_card_def, card_def, default_pre_draft_deck,
    juliette_draft_pool, CardCategory, CardDef, CardEffect, CardId, CardInstance, CardOrigin,
    CardOwner, DashMod, DeckState, MoveTag, MoveTarget, SoondubuKind, StrikeMod, TargetRule,
    STARTER_DEFAULT_CARDS,
};
pub use data_db::{
    create_custom_move, load_or_init_data_dir, lookup_card_def, lookup_striker_template,
    physics_config, read_db, reset_db_to_defaults, save_data_dir, sync_striker_data_file,
    write_db, GameDatabase, PhysicsConfig, StrikerDataBundle,
};
pub use match_sim::{
    CardPlayOutcome, CoachHuddleState, MatchConfig, MatchPhase, MatchState, TeamTurnState,
};
pub use physics::compute_impact_hitstop_and_hitstun;
pub use roster::{
    all_strikers, builtin_striker_template, striker_template, StrikerId, StrikerTemplate,
};
pub use roguelite::{
    award_pair_bond_xp, bond_level_for_xp, canonical_striker_pair, duo_card_for_pair,
    generate_canonical_rival, init_squad_bonds, max_turn_rerolls_for_club, new_season_run,
    roll_coach_draft_choices, roll_hybrid_draft_choices, sync_bonds_for_lineup, turns_for_stage,
    ClubEventCategory, ClubEventId, ClubEventOffer, ClubEventTargetMode, CoachRelicId, PairBond,
    RivalClubSpec, RunOutcome, SeasonRunState, TurnBonusDraft, WeeklyShopState, DUO_COMBO_CARDS,
    PAIR_BOND_LV1_XP, PAIR_BOND_LV2_XP, PAIR_BOND_LV3_XP, POSTSEASON_TURNS, REGULAR_SEASON_TURNS,
};
pub use stats::{
    stat_grade, BaseStats, DerivedStats, EffectiveStats, FocusOrder, MatchContribution, RoleSlot,
    StatModifier, StatusEffect, StatusKind, TeamSide, TraitId,
};
