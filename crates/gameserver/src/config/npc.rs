//! `NPC.ini`, with a few keys from `General.ini` and `Player.ini`.

use super::character::PLAYER_CONFIG_FILE;
use crate::config::common::parse_tuples_separated_by_semicolon;
use commons::config::PropertiesParser;

pub const NPC_CONFIG_FILE: &str = "config/NPC.ini";
/// The times between random animations are in this file.
pub const GENERAL_CONFIG_FILE: &str = "config/General.ini";

#[derive(Debug, Clone)]
pub struct NpcConfig {
    /// `DefaultCorpseTime`: how many seconds a corpse stays if the template has no value.
    pub default_corpse_time: i32,
    /// `MaxDriftRange`: how far a monster may be from its spawn point before it walks back.
    pub max_drift_range: i32,
    /// The seconds between random animations of NPCs that cannot be attacked. A maximum of
    /// 0 turns them off.
    pub min_npc_animation: i32,
    pub max_npc_animation: i32,
    /// `Min/MaxMonsterAnimation` (seconds) — same, for attackable NPCs.
    pub min_monster_animation: i32,
    pub max_monster_animation: i32,
    /// A player who shift-clicks an NPC sees its information window. GMs always do.
    pub alt_game_view_npc: bool,
    /// NPCs in a castle's tax zone always show the crest of the owning clan. Otherwise the
    /// castle decides it.
    pub show_crest_without_quest: bool,
    /// Shows the level in the title of every monster.
    pub show_npc_level: bool,
    /// Shows `[A]` in the title of aggressive monsters and `[G]` for those that call their
    /// clan for help.
    pub show_npc_aggression: bool,
    /// Gives the weapon of every NPC a random glow, without any other effect. If false, the
    /// NPC's template decides it.
    pub enable_random_enchant_effect: bool,
    /// A monster that is lured too far from its spawn point gives up and goes home.
    pub aggro_distance_check_enabled: bool,
    /// `AggroDistanceCheckRange`: how far a monster may chase a player. A spawn can have
    /// its own value, see [`crate::model::npc::Npc`].
    pub aggro_distance_check_range: i32,
    /// `AggroDistanceCheckRaids`: raid bosses have such a limit too.
    pub aggro_distance_check_raids: bool,
    /// `AggroDistanceCheckRaidRange`: the limit for raid bosses.
    pub aggro_distance_check_raid_range: i32,
    /// Whether this also applies inside instances.
    pub aggro_distance_check_instances: bool,
    /// `AggroDistanceCheckRestoreLife` — heal to full HP/MP on returning home.
    pub aggro_distance_check_restore_life: bool,
    /// `GrandChaosTime`: think ticks a grand boss spends in combat before
    /// `thinkAttack`'s target-chaos block starts rolling to switch target.
    pub grand_chaos_time: i32,
    /// `MinionChaosTime`: seconds between a raid minion's target-switch
    /// checks.
    pub minion_chaos_time: i32,
    /// How long the minion of a raid boss stays dead, in milliseconds. Other minions do not
    /// come back unless the next setting says so.
    pub raid_minion_respawn_time: i32,
    /// The respawn time in seconds for the minions of certain NPCs. 0 means that they never
    /// come back.
    pub custom_minions_respawn_time: std::collections::HashMap<i32, i32>,
    /// `ForceDeleteMinions`: minions disappear when their leader dies, even without a raid
    /// boss.
    pub force_delete_minions: bool,
    /// 1.0 is 100 %.
    pub raid_hp_regen_multiplier: f64,
    pub raid_mp_regen_multiplier: f64,
    /// From `Player.ini`. They apply to players and to all NPCs except raid bosses.
    pub hp_regen_multiplier: f64,
    /// Turns off the curse for players whose level is too high for a raid boss.
    pub disable_raid_curse: bool,
    pub raid_drop_protection_seconds: u64,
    pub pet_hp_regen_multiplier: f64,
    pub pet_mp_regen_multiplier: f64,
    pub mp_regen_multiplier: f64,
    pub cp_regen_multiplier: f64,
    /// `AnnounceMammonSpawn`: tells everyone which town the Merchant or the Blacksmith of
    /// Mammon is close to.
    pub announce_mammon_spawn: bool,

    pub inventory_maximum_pet: usize,
    /// 1.0 is 100 %. The ini file has percent.
    pub raid_p_atk_multiplier: f64,
    pub raid_m_atk_multiplier: f64,
    pub raid_m_def_multiplier: f64,
    /// `RaidMinRespawnMultiplier` / `RaidMaxRespawnMultiplier` — scale a raid
    /// boss's respawn window. Both 1.0 here.
    pub raid_min_respawn_multiplier: f64,
    pub raid_max_respawn_multiplier: f64,
    /// `SpoiledCorpseExtendTime` (seconds) — a spoiled corpse lingers this
    /// much longer before decaying, so the sweeper has time to reach it.
    pub spoiled_corpse_extend_time: i32,
    /// `CorpseConsumeSkillAllowedTimeBeforeDecay` (ms) — a corpse this close
    /// to decaying is too old to sweep or harvest.
    pub corpse_consume_skill_allowed_time_before_decay: i32,
    /// Whether players can force an attack (Ctrl) on NPCs that are not monsters. Skills do
    /// not check it.
    pub alt_attackable_npcs: bool,
}

impl Default for NpcConfig {
    fn default() -> Self {
        Self {
            default_corpse_time: 7,
            max_drift_range: 300,
            min_npc_animation: 5,
            max_npc_animation: 60,
            min_monster_animation: 5,
            max_monster_animation: 60,
            alt_game_view_npc: false,
            show_crest_without_quest: false,
            show_npc_level: false,
            show_npc_aggression: false,
            enable_random_enchant_effect: false,
            aggro_distance_check_enabled: true,
            aggro_distance_check_range: 1500,
            aggro_distance_check_raids: false,
            aggro_distance_check_raid_range: 3000,
            aggro_distance_check_instances: false,
            aggro_distance_check_restore_life: true,
            grand_chaos_time: 10,
            minion_chaos_time: 10,
            raid_minion_respawn_time: 300_000,
            custom_minions_respawn_time: std::collections::HashMap::new(),
            force_delete_minions: false,
            disable_raid_curse: false,
            raid_drop_protection_seconds: 300,
            pet_hp_regen_multiplier: 1.0,
            pet_mp_regen_multiplier: 1.0,
            raid_hp_regen_multiplier: 1.0,
            raid_mp_regen_multiplier: 1.0,
            cp_regen_multiplier: 1.0,
            hp_regen_multiplier: 1.0,
            mp_regen_multiplier: 1.0,
            announce_mammon_spawn: false,
            inventory_maximum_pet: 12,
            raid_p_atk_multiplier: 1.0,
            raid_m_atk_multiplier: 1.0,
            raid_m_def_multiplier: 1.0,
            raid_min_respawn_multiplier: 1.0,
            raid_max_respawn_multiplier: 1.0,
            spoiled_corpse_extend_time: 10,
            corpse_consume_skill_allowed_time_before_decay: 2000,
            alt_attackable_npcs: true,
        }
    }
}

impl NpcConfig {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(root: &str) -> Self {
        let p = PropertiesParser::load_rel(root, NPC_CONFIG_FILE);
        let g = PropertiesParser::load_rel(root, GENERAL_CONFIG_FILE);
        let c = PropertiesParser::load_rel(root, PLAYER_CONFIG_FILE);
        let d = Self::default();
        Self {
            default_corpse_time: p.get_int("DefaultCorpseTime", d.default_corpse_time),
            max_drift_range: p.get_int("MaxDriftRange", d.max_drift_range),
            min_npc_animation: g.get_int("MinNpcAnimation", d.min_npc_animation),
            max_npc_animation: g.get_int("MaxNpcAnimation", d.max_npc_animation),
            min_monster_animation: g.get_int("MinMonsterAnimation", d.min_monster_animation),
            max_monster_animation: g.get_int("MaxMonsterAnimation", d.max_monster_animation),
            alt_game_view_npc: p.get_bool("AltGameViewNpc", d.alt_game_view_npc),
            show_crest_without_quest: p
                .get_bool("ShowCrestWithoutQuest", d.show_crest_without_quest),
            show_npc_level: p.get_bool("ShowNpcLevel", d.show_npc_level),
            show_npc_aggression: p.get_bool("ShowNpcAggression", d.show_npc_aggression),
            enable_random_enchant_effect: p
                .get_bool("EnableRandomEnchantEffect", d.enable_random_enchant_effect),
            aggro_distance_check_enabled: p
                .get_bool("AggroDistanceCheckEnabled", false),
            aggro_distance_check_range: p
                .get_int("AggroDistanceCheckRange", 2000),
            aggro_distance_check_raids: p
                .get_bool("AggroDistanceCheckRaids", d.aggro_distance_check_raids),
            aggro_distance_check_raid_range: p.get_int(
                "AggroDistanceCheckRaidRange",
                4000),
            aggro_distance_check_instances: p.get_bool(
                "AggroDistanceCheckInstances",
                d.aggro_distance_check_instances,
            ),
            aggro_distance_check_restore_life: p.get_bool(
                "AggroDistanceCheckRestoreLife",
                d.aggro_distance_check_restore_life,
            ),
            grand_chaos_time: p.get_int("GrandChaosTime", 30),
            minion_chaos_time: p.get_int("MinionChaosTime", 60),
            raid_minion_respawn_time: p
                .get_int("RaidMinionRespawnTime", d.raid_minion_respawn_time),
            custom_minions_respawn_time: parse_tuples_separated_by_semicolon(
                &p.get_string("CustomMinionsRespawnTime", "22450,30;22371,120;22543,0;25545,0;22424,30;22425,30;22426,30;22427,30;22428,30;22429,30;22430,30;22432,30;22433,30;22434,30;22435,30;22436,30;22437,30;22438,30;25596,30;25605,0;25606,0;25607,0;25608,0"),
            ),
            force_delete_minions: p.get_bool("ForceDeleteMinions", d.force_delete_minions),
            disable_raid_curse: p.get_bool("DisableRaidCurse", false),
            raid_drop_protection_seconds: p
                .get_int(
                    "RaidDropProtectionTime",
                    d.raid_drop_protection_seconds as i32,
                )
                .max(0) as u64,
            pet_hp_regen_multiplier: p.get_int("PetHpRegenMultiplier", 100) as f64 / 100.0,
            pet_mp_regen_multiplier: p.get_int("PetMpRegenMultiplier", 100) as f64 / 100.0,
            raid_hp_regen_multiplier: p.get_int("RaidHpRegenMultiplier", 100) as f64 / 100.0,
            raid_mp_regen_multiplier: p.get_int("RaidMpRegenMultiplier", 100) as f64 / 100.0,
            hp_regen_multiplier: c.get_int("HpRegenMultiplier", 100) as f64 / 100.0,
            mp_regen_multiplier: c.get_int("MpRegenMultiplier", 100) as f64 / 100.0,
            cp_regen_multiplier: c.get_int("CpRegenMultiplier", 100) as f64 / 100.0,
            announce_mammon_spawn: p.get_bool("AnnounceMammonSpawn", d.announce_mammon_spawn),
            inventory_maximum_pet: p
                .get_int("MaximumSlotsForPet", d.inventory_maximum_pet as i32)
                .max(0) as usize,
            // The ini file has percent.
            raid_p_atk_multiplier: f64::from(p.get_float("RaidPAttackMultiplier", 100.0)) / 100.0,
            raid_m_atk_multiplier: f64::from(p.get_float("RaidMAttackMultiplier", 100.0)) / 100.0,
            raid_m_def_multiplier: f64::from(p.get_float("RaidMDefenceMultiplier", 100.0)) / 100.0,
            raid_min_respawn_multiplier: f64::from(p.get_float(
                "RaidMinRespawnMultiplier",
                d.raid_min_respawn_multiplier as f32,
            )),
            raid_max_respawn_multiplier: f64::from(p.get_float(
                "RaidMaxRespawnMultiplier",
                d.raid_max_respawn_multiplier as f32,
            )),
            spoiled_corpse_extend_time: p
                .get_int("SpoiledCorpseExtendTime", d.spoiled_corpse_extend_time),
            corpse_consume_skill_allowed_time_before_decay: p.get_int(
                "CorpseConsumeSkillAllowedTimeBeforeDecay",
                d.corpse_consume_skill_allowed_time_before_decay,
            ),
            alt_attackable_npcs: p.get_bool("AltAttackableNpcs", d.alt_attackable_npcs),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_dist_random_enchant_effect() {
        let root = crate::data::DIST_GAME;
        let cfg = NpcConfig::load_from(root);
        assert!(
            !cfg.enable_random_enchant_effect,
            "EnableRandomEnchantEffect=False"
        );
        assert!(!cfg.show_npc_level, "ShowNpcLevel=False");
        assert!(!cfg.show_npc_aggression, "ShowNpcAggression=False");
    }
}
