//! Per-player state with no system sweep of its own: the persisted variable
//! bag, client settings, UI layout, and the GM/admin flags.

use bevy_ecs::component::Component;
use std::collections::HashMap;

/// Values stored under a name for one character, saved in `character_variables`.
#[derive(Component, Debug, Clone, Default)]
pub struct PlayerVariables(pub HashMap<String, String>);

impl PlayerVariables {
    /// Returns the default if the value is missing or not a number.
    pub fn get_int(&self, key: &str, default: i32) -> i32 {
        self.0
            .get(key)
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    }

    pub fn set_int(&mut self, key: &str, value: i32) {
        self.0.insert(key.to_string(), value.to_string());
    }
}

/// The settings of the `.play` window for automatic hunting. They are saved at logout.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutoPlaySettings {
    /// The loop is running.
    pub active: bool,
    /// Whether the player attacks. Without it, the player only selects targets.
    pub auto_attack: bool,
    /// Picks up items nearby.
    pub pickup: bool,
    /// Leaves monsters alone that already fight somebody else.
    pub respectful_hunting: bool,
    /// Searches within 600 units instead of 1400.
    pub short_range: bool,
    /// 0 any / 1 monster / 2 characters / 3 npc.
    pub next_target_mode: i32,
    /// Drinks a potion below this percentage of HP.
    pub potion_percent: i32,
}

impl Default for AutoPlaySettings {
    fn default() -> Self {
        Self {
            active: false,
            auto_attack: true,
            pickup: false,
            respectful_hunting: false,
            short_range: false,
            next_target_mode: 0,
            potion_percent: 0,
        }
    }
}

/// What is used automatically: buffs, attack skills, items and one healing potion. Saved
/// like [`AutoPlaySettings`].
#[derive(Component, Debug, Clone, Default, PartialEq, Eq)]
pub struct AutoUseSettings {
    /// Used on the player, also in towns.
    pub buffs: Vec<i32>,
    /// Offensive skills, cast at the current target outside a peace zone.
    pub skills: Vec<i32>,
    /// Shots, scrolls and the like, used outside a peace zone.
    pub supply_items: Vec<i32>,
    /// The single healing potion slot (`0` = none).
    pub potion_item: i32,
}

/// The shortcut bars. The key is `slot + page * 12`.
#[derive(Component, Debug, Clone, Default)]
pub struct Shortcuts(pub std::collections::BTreeMap<i32, crate::model::shortcut::Shortcut>);

/// The macros of a player, in the order in which they were created. `next_id` starts at
/// 1000. `revision` is sent with every macro list and rises with each change.
#[derive(Component, Debug, Clone)]
pub struct Macros {
    pub next_id: i32,
    pub revision: i32,
    pub entries: Vec<crate::model::shortcut::Macro>,
}

/// Visual effects that a GM has put on this creature with `//ave_abnormal`. They do not
/// depend on any buff.
#[derive(Component, Debug, Clone, Default)]
pub struct AdminVisuals(pub Vec<i16>);

/// What a GM has switched on for a creature. Without this component, everything is off.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct AdminFlags {
    /// The creature takes no damage.
    pub invul: bool,
    /// The creature takes damage, but its HP never fall below 1.
    pub undying: bool,
    /// Other players cannot see the GM (`//hide`).
    pub hidden: bool,
    /// The GM gets no whispers. The sender is told so.
    pub silence: bool,
    /// The weight of the inventory has no effect.
    pub diet: bool,
    /// The creature cannot act or move (`//para`). This also works on NPCs.
    pub paralyzed: bool,
    /// The creature cannot be selected.
    pub untargetable: bool,
}

/// The five numbers from 1 to 20 that the player has picked for a lottery ticket. 0 is an
/// empty place.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct LotoPicks(pub [i32; 5]);

/// The lane (1 to 8) and the price (1 to 8) that the player has picked for a Monster Race
/// ticket. 0 is not chosen.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct RaceTicket(pub [i32; 2]);

/// The last NPC the player talked to. Links without an NPC id run at this one if it is
/// still near.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct LastFolkNpc(pub i32);

/// The player watches through a Broadcasting Tower. `return_pos` is where they stood
/// before. Watching the Olympiad uses [`OlympiadObserver`], because it has other packets.
#[derive(Component, Debug, Clone, Copy)]
pub struct Observing {
    pub return_pos: (i32, i32, i32),
}

/// The player watches an Olympiad match in this arena. `return_pos` is where they stood
/// before.
#[derive(Component, Debug, Clone, Copy)]
pub struct OlympiadObserver {
    pub return_pos: (i32, i32, i32),
    pub arena: i32,
    /// The GM flags from before, given back at the end.
    pub was_invul: bool,
    pub was_hidden: bool,
}

/// A headquarters built with Build Advanced Headquarters (skill 326). It takes only half
/// the damage.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdvancedHeadquarter;

/// When the clan was last told that this headquarters is under attack.
#[derive(Component, Debug, Clone, Copy)]
pub struct HeadquartersAttackWarning {
    pub sent_at_tick: u64,
}

/// A Charm of Courage works: the next death in a siege costs no exp.
#[derive(Component, Debug, Clone, Copy)]
pub struct CharmOfCourage;

/// The throne on which the player sits.
#[derive(Component, Debug, Clone, Copy)]
pub struct ThroneSeat(pub i32);

/// The player pressed Sit while walking and sits down on arrival. `target` was selected at
/// that moment. Another move drops it.
#[derive(Component, Debug, Clone, Copy)]
pub struct SitOnArrival {
    pub target: Option<i32>,
}
