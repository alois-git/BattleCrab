//! The two cursed weapons, Demonic Sword Zariche (8190) and Blood Sword Akamanah (8689).
//! Their settings come from `CursedWeapons.xml`, and their owner is saved in the database.
//! What they do is in `game_loop::items::cursed_weapon`.

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CursedWeapon {
    // Settings from `CursedWeapons.xml`
    pub item_id: i32,
    pub skill_id: i32,
    pub name: String,
    /// The chance in percent that the weapon disappears when its owner dies.
    pub disappear_chance: i32,
    /// The chance that a monster drops the weapon. 100000 is 100 %.
    pub drop_rate: i32,
    /// `duration` in minutes: how long a fresh activation lasts.
    pub duration: i32,
    /// `durationLost` in minutes: the "hungry" decay step (deferred task).
    pub duration_lost: i32,
    /// `stageKills`: kills per skill-level step.
    pub stage_kills: i32,
    /// The highest level of the weapon's skill.
    pub skill_max_level: i32,

    // Current state, saved in the table `cursed_weapons`
    pub is_activated: bool,
    pub is_dropped: bool,
    /// 0 when nobody has the weapon.
    pub player_id: i32,
    /// The wielder's saved karma/pk-kills, restored on end-of-life.
    pub player_karma: i32,
    pub player_pk_kills: i32,
    pub nb_kills: i32,
    /// When the weapon disappears, in Unix milliseconds. This also counts while it lies on
    /// the ground.
    pub end_time: i64,
    /// The object id of the weapon while it lies on the ground, otherwise 0.
    pub dropped_item_oid: i32,
}

impl CursedWeapon {
    /// Whether somebody has the weapon or it lies on the ground.
    pub fn is_active(&self) -> bool {
        self.is_activated || self.is_dropped
    }

    /// The level of the weapon's skill, which rises with the kills. 0 when nobody has it.
    pub fn level(&self) -> i32 {
        if self.is_activated {
            (1 + self.nb_kills / self.stage_kills.max(1)).min(self.skill_max_level.max(1))
        } else {
            0
        }
    }

    pub fn time_left(&self, now_ms: i64) -> i64 {
        (self.end_time - now_ms).max(0)
    }

    /// Takes the weapon out of the world.
    pub fn reset(&mut self) {
        self.is_activated = false;
        self.is_dropped = false;
        self.player_id = 0;
        self.nb_kills = 0;
        self.end_time = 0;
        self.dropped_item_oid = 0;
    }
}
