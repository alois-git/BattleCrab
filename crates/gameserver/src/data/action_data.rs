//! The action-id → handler table `RequestActionUse` dispatches on (Classic's
//! `data/xml/ActionData` / `ActionDataHolder`).
//!
//! **CT_0 Interlude ships no `ActionData.xml`.** Its `RequestActionUse.runImpl`
//! is one hard-coded `switch (_actionId)`; this module transcribes that switch
//! into the same `(handler, option)` rows the Classic file carried, so the
//! dispatcher in `game_loop/client/actions.rs` (Java's `PlayerActionHandler`
//! registry) keeps working unchanged. [`CT0_ACTIONS`] is the whole table, one
//! row per `case` of the CT_0 switch, in its order.
//!
//! Where the CT_0 case resolves a summon skill **by AI parameter name**
//! (`useSkill(player, "DDMagic", …)` → `summon.getTemplate().getParameters()
//! .getSkillHolder(name)`), the row names the skill id that parameter carries
//! on every CT_0 summon offering the action (`stats/npcs/12xxx`, `14xxx`: e.g.
//! Merrow's `DDMagic` is Hydro Screw 4137, Mew's is Mega Storm Strike 4261);
//! the level comes from the summon's own skill list, as the existing
//! `ServitorSkillUse`/`PetSkillUse` handlers already do. The ids are the ones
//! the Classic file also used.
//!
//! Cases with no row: 51 (General Manufacture) is the dispatcher's own
//! fallback branch, and every id the switch does not name falls through it
//! silently in Java — the dispatcher logs those instead.

use std::collections::HashMap;
use tracing::info;

/// CT_0 `RequestActionUse` — `(action id, handler, option)`.
pub const CT0_ACTIONS: &[(i32, &str, i32)] = &[
    (0, "SitStand", 0),
    (1, "RunWalk", 0),
    (10, "PrivateStore", 1), // tryOpenPrivateSellStore(false)
    (15, "PetHold", 0),      // Change Movement Mode (Pets)
    (16, "PetAttack", 0),
    (17, "PetStop", 0),
    (19, "UnsummonPet", 0),
    (21, "ServitorHold", 0), // Change Movement Mode (Servitors)
    (22, "ServitorAttack", 0),
    (23, "ServitorStop", 0),
    (28, "PrivateStore", 3), // tryOpenPrivateBuyStore()
    // 32 Wild Hog Cannon - Mode Change: `summon.asServitor().switchSiegeMode()`
    // — a siege-mode toggle this port has no state for, so the press does
    // nothing (as an unregistered handler does in Java).
    (32, "None", 0),
    (36, "ServitorSkillUse", 4259), // Soulless - Toxic Smoke ("RangeDebuff")
    (37, "PrivateStore", 5),        // Dwarven Manufacture
    (38, "Ride", 0),                // Mount/Dismount
    (39, "ServitorSkillUse", 4138), // Soulless - Parasite Burst ("RangeDD")
    (41, "ServitorSkillUse", 4230), // Wild Hog Cannon - Attack
    (42, "ServitorSkillUse", 4378), // Kai the Cat - Self Damage Shield ("HealMagic")
    (43, "ServitorSkillUse", 4137), // Merrow the Unicorn - Hydro Screw ("DDMagic")
    (44, "ServitorSkillUse", 4139), // Big Boom - Boom Attack ("DDMagic")
    (45, "ServitorSkillUse", 4025), // Boxer the Unicorn - Master Recharge ("HealMagic")
    (46, "ServitorSkillUse", 4261), // Mew the Cat - Mega Storm Strike ("DDMagic")
    (47, "ServitorSkillUse", 4260), // Silhouette - Steal Blood ("DDMagic")
    (48, "ServitorSkillUse", 4068), // Mechanic Golem - Mech. Cannon ("DDMagic")
    (52, "UnsummonServitor", 0),
    (53, "ServitorMove", 0),
    (54, "PetMove", 0),
    (1000, "ServitorSkillUse", 4079), // Siege Golem - Siege Hammer
    // 1001 Sin Eater - Ultimate Bombastic Buster: an `NpcSay` only.
    (1001, "None", 0),
    (1003, "PetSkillUse", 4710), // Wind Hatchling/Strider - Wild Stun ("PhysicalSpecial")
    (1004, "PetSkillUse", 4711), // Wind Hatchling/Strider - Wild Defense ("Buff")
    (1005, "PetSkillUse", 4712), // Star Hatchling/Strider - Bright Burst ("DDMagic")
    (1006, "PetSkillUse", 4713), // Star Hatchling/Strider - Bright Heal ("Heal")
    (1007, "ServitorSkillUse", 4699), // Feline Queen - Blessing of Queen ("Buff1")
    (1008, "ServitorSkillUse", 4700), // Feline Queen - Gift of Queen ("Buff2")
    (1009, "ServitorSkillUse", 4701), // Feline Queen - Cure of Queen ("DDMagic")
    (1010, "ServitorSkillUse", 4702), // Unicorn Seraphim - Blessing of Seraphim ("Buff1")
    (1011, "ServitorSkillUse", 4703), // Unicorn Seraphim - Gift of Seraphim ("Buff2")
    (1012, "ServitorSkillUse", 4704), // Unicorn Seraphim - Cure of Seraphim ("DDMagic")
    (1013, "ServitorSkillUse", 4705), // Nightshade - Curse of Shade ("DeBuff1")
    (1014, "ServitorSkillUse", 4706), // Nightshade - Mass Curse of Shade ("DeBuff2")
    (1015, "ServitorSkillUse", 4707), // Nightshade - Shade Sacrifice ("Heal")
    (1016, "ServitorSkillUse", 4709), // Cursed Man - Cursed Blow ("PhysicalSpecial1")
    (1017, "ServitorSkillUse", 4708), // Cursed Man - Cursed Strike ("PhysicalSpecial2")
    (1031, "ServitorSkillUse", 5135), // Feline King - Slash
    (1032, "ServitorSkillUse", 5136), // Feline King - Spinning Slash
    (1033, "ServitorSkillUse", 5137), // Feline King - Hold of King
    (1034, "ServitorSkillUse", 5138), // Magnus the Unicorn - Whiplash
    (1035, "ServitorSkillUse", 5139), // Magnus the Unicorn - Tidal Wave
    (1036, "ServitorSkillUse", 5142), // Spectral Lord - Corpse Kaboom
    (1037, "ServitorSkillUse", 5141), // Spectral Lord - Dicing Death
    (1038, "ServitorSkillUse", 5140), // Spectral Lord - Dark Curse
    (1039, "ServitorSkillUse", 5110), // Swoop Cannon - Cannon Fodder
    (1040, "ServitorSkillUse", 5111), // Swoop Cannon - Big Bang
    // Social packets — `tryBroadcastSocial(player, id)`.
    (12, "SocialAction", 2),  // Greeting
    (13, "SocialAction", 3),  // Victory
    (14, "SocialAction", 4),  // Advance
    (24, "SocialAction", 6),  // Yes
    (25, "SocialAction", 5),  // No
    (26, "SocialAction", 7),  // Bow
    (29, "SocialAction", 8),  // Unaware
    (30, "SocialAction", 9),  // Social Waiting
    (31, "SocialAction", 10), // Laugh
    (33, "SocialAction", 11), // Applaud
    (34, "SocialAction", 12), // Dance
    (35, "SocialAction", 13), // Sorrow
    (62, "SocialAction", 14), // Charm
    (66, "SocialAction", 15), // Shyness
];

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct ActionRow {
    /// The handler name. **`None` is a real value** (two CT_0 cases whose Java
    /// body has no counterpart here); the dispatcher does nothing for it.
    pub handler: String,
    /// Java's `ActionDataHolder.getOptionId()`; 0 when the handler takes none.
    /// Its meaning is the handler's: a social id for `SocialAction`, a skill id
    /// for `ServitorSkillUse`/`PetSkillUse`, a store type for `PrivateStore`.
    pub option: i32,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct ActionData {
    action_ids: Vec<i32>,
    rows: HashMap<i32, ActionRow>,
}

impl ActionData {
    pub fn load() -> Self {
        Self::load_from("")
    }
    /// The table is compiled in (see the module header); `_file_path` is kept
    /// so the loader sits in `GameData::load_from_with` like every other.
    pub fn load_from(_file_path: &str) -> Self {
        let mut action_ids = Vec::new();
        let mut rows: HashMap<i32, ActionRow> = HashMap::new();
        for &(id, handler, option) in CT0_ACTIONS {
            action_ids.push(id);
            rows.insert(
                id,
                ActionRow {
                    handler: handler.to_string(),
                    option,
                },
            );
        }
        info!(
            "ActionData: Loaded {} action ids ({} servitor skills).",
            action_ids.len(),
            rows.values()
                .filter(|r| r.handler == "ServitorSkillUse")
                .count()
        );
        Self { action_ids, rows }
    }

    pub fn action_ids(&self) -> &[i32] {
        &self.action_ids
    }

    /// The row an action id dispatches through, if the file declares one.
    /// `None` for an id the CT_0 switch does not name.
    pub fn row(&self, action_id: i32) -> Option<&ActionRow> {
        self.rows.get(&action_id)
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self {
            action_ids: Vec::new(),
            rows: HashMap::new(),
        }
    }

    /// The skill an action id tells the servitor to cast, if it is one of the
    /// `ServitorSkillUse` bindings.
    pub fn servitor_skill(&self, action_id: i32) -> Option<i32> {
        self.row(action_id)
            .filter(|r| r.handler == "ServitorSkillUse")
            .map(|r| r.option)
    }

    /// The skill an action id tells the **pet** to cast (`PetSkillUse`, the
    /// four hatchling/strider rows). Unlike the servitor bindings the option is a skill id whose
    /// *level* comes from the pet's own `PetData`, not from the row.
    pub fn pet_skill(&self, action_id: i32) -> Option<i32> {
        self.row(action_id)
            .filter(|r| r.handler == "PetSkillUse")
            .map(|r| r.option)
    }

    #[cfg(test)]
    pub fn insert_row_for_test(&mut self, action_id: i32, handler: &str, option: i32) {
        self.action_ids.push(action_id);
        self.rows.insert(
            action_id,
            ActionRow {
                handler: handler.to_string(),
                option,
            },
        );
    }

    #[cfg(test)]
    pub fn insert_servitor_skill_for_test(&mut self, action_id: i32, skill_id: i32) {
        self.insert_row_for_test(action_id, "ServitorSkillUse", skill_id);
    }
}
