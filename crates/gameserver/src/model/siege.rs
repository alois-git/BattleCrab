//! The siege of a castle: the clans that take part, the flags, the towers and the running
//! battle. The table `siege_clans` stores the registered clans, and `game_loop::siege` runs
//! the battle.

use enum_ordinalize::Ordinalize;

const MILLIS_PER_TICK: i64 = 100;

/// The role of a clan. The number is stored in `siege_clans.type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Ordinalize)]
#[repr(i32)]
#[ordinalize(ordinal(pub const fn as_db, doc = "The `siege_clans.type` column value."))]
#[ordinalize(from_ordinal(pub const fn from_db, doc = "Inverse of [`SiegeClanType::as_db`] — `None` for a value no type has."))]
pub enum SiegeClanType {
    Owner = -1,
    Defender = 0,
    Attacker = 1,
    /// Waits for the owner of the castle to accept.
    DefenderPending = 2,
}

/// Who hears an announcement of the siege.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiegeSide {
    Attackers,
    Defenders,
    Both,
}

impl SiegeSide {
    pub fn includes(self, kind: SiegeClanType) -> bool {
        match kind {
            SiegeClanType::Attacker => self != Self::Defenders,
            SiegeClanType::Owner | SiegeClanType::Defender => self != Self::Attackers,
            SiegeClanType::DefenderPending => false,
        }
    }
}

/// One `siege_clans` row.
#[derive(Debug, Clone, Copy)]
pub struct SiegeClan {
    pub clan_id: i32,
    pub kind: SiegeClanType,
}

/// Where a guard or a tower of the siege appears.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SiegeSpawn {
    pub npc_id: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub heading: i32,
}

/// A mercenary the castle's owner has posted for the next siege. Its ticket lies
/// on the ground.
#[derive(Debug, Clone, Copy)]
pub struct Mercenary {
    pub item_id: i32,
    pub spot: SiegeSpawn,
    pub ticket_oid: i32,
}

/// A tower, guard or mercenary of the battle. `npc_oid` is `None` when it had
/// already fallen before the server restarted.
#[derive(Debug, Clone, Copy)]
pub struct BattlefieldNpc {
    pub spawn: SiegeSpawn,
    pub npc_oid: Option<i32>,
}

/// The `running_castle_sieges.battlefield` column, as JSON: what differs from a
/// battlefield where nothing has been damaged yet. 0 HP is a broken door or a
/// fallen NPC.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct SavedBattlefield {
    #[serde(default)]
    pub mercenaries: Vec<SiegeSpawn>,
    pub doors: Vec<SavedDoorDamage>,
    pub npcs: Vec<SavedNpcDamage>,
    pub headquarters: Vec<SavedHeadquarters>,
}

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct SavedDoorDamage {
    pub door_id: i32,
    pub hp: i32,
}

/// Several towers share one NPC id, so the spawn point tells them apart.
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct SavedNpcDamage {
    pub npc_id: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub hp: i32,
}

impl SavedNpcDamage {
    pub fn is_of(&self, spawn: &SiegeSpawn) -> bool {
        (self.npc_id, self.x, self.y, self.z) == (spawn.npc_id, spawn.x, spawn.y, spawn.z)
    }
}

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct SavedHeadquarters {
    pub clan_id: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub heading: i32,
    pub advanced: bool,
    pub hp: i32,
}

#[derive(Debug, Clone)]
pub struct Siege {
    pub castle_id: i32,
    pub clans: Vec<SiegeClan>,
    /// Only in memory, not saved.
    pub in_progress: bool,
    /// The clan that owned the castle when the siege began, 0 for none. At the end this
    /// tells whether the castle was held or captured.
    pub first_owner_clan_id: i32,
    /// Object ids of the NPCs (siege guards / towers) spawned for this siege,
    /// despawned at `endSiege`.
    pub spawned_npcs: Vec<i32>,
    /// The towers, guards and mercenaries of the battle, fallen ones included.
    pub battlefield_npcs: Vec<BattlefieldNpc>,
    /// Where the owner's mercenaries stood up for this siege.
    pub mercenaries: Vec<SiegeSpawn>,
    /// How many control towers stand. The defenders can only be resurrected in the field
    /// while at least two stand. Without any, the gatekeeper in the castle takes 8 minutes
    /// instead of 30 seconds.
    pub control_tower_count: i32,
    /// The castle's traps that work now.
    pub active_trap_zone_ids: Vec<i32>,
    /// The headquarters of the attackers, as `(clan id, object id of the flag)`. The clan
    /// can return there after death until the flag is destroyed.
    pub flags: Vec<(i32, i32)>,
    /// Identifies the one timer this siege listens to: the next hop towards the
    /// start, or the end of the running battle. Arming a timer makes the
    /// previous one stale, because the scheduler cannot cancel a task.
    pub timer_seq: u64,
    pub battle_ends_at_tick: u64,
    pub last_capture_tick: Option<u64>,
    /// Whether everyone was told that the registration for the next siege has ended.
    pub is_registration_closed: bool,
    /// How many players each clan has killed and lost in this battle, by clan id.
    pub kills_and_deaths: std::collections::HashMap<i32, (u32, u32)>,
    /// This siege was under way when the server stopped. Only set during the
    /// boot, until the clans are loaded.
    pub interrupted: Option<models::entity::running_castle_sieges::Model>,
}

impl Siege {
    pub fn new(castle_id: i32) -> Self {
        Self {
            castle_id,
            clans: Vec::new(),
            in_progress: false,
            first_owner_clan_id: 0,
            spawned_npcs: Vec::new(),
            battlefield_npcs: Vec::new(),
            mercenaries: Vec::new(),
            control_tower_count: 0,
            active_trap_zone_ids: Vec::new(),
            flags: Vec::new(),
            timer_seq: 0,
            battle_ends_at_tick: 0,
            last_capture_tick: None,
            is_registration_closed: false,
            kills_and_deaths: Default::default(),
            interrupted: None,
        }
    }

    pub fn time_left_ms(&self, tick: u64) -> i64 {
        self.battle_ends_at_tick.saturating_sub(tick) as i64 * MILLIS_PER_TICK
    }

    /// How many headquarters the clan has placed.
    pub fn flag_count(&self, clan_id: i32) -> i32 {
        self.flags.iter().filter(|&&(c, _)| c == clan_id).count() as i32
    }

    pub fn flag_of(&self, clan_id: i32) -> Option<i32> {
        self.flags
            .iter()
            .find(|&&(c, _)| c == clan_id)
            .map(|&(_, oid)| oid)
    }

    pub fn add_flag(&mut self, clan_id: i32, npc_oid: i32) {
        self.flags.push((clan_id, npc_oid));
    }

    /// Removes a destroyed headquarters. Returns whether it was there.
    pub fn remove_flag(&mut self, npc_oid: i32) -> bool {
        let before = self.flags.len();
        self.flags.retain(|&(_, oid)| oid != npc_oid);
        self.flags.len() != before
    }

    /// Whether the clan is the owner or an accepted defender. A clan that still waits does
    /// not count.
    pub fn is_defender(&self, clan_id: i32) -> bool {
        self.clans.iter().any(|c| {
            c.clan_id == clan_id && matches!(c.kind, SiegeClanType::Owner | SiegeClanType::Defender)
        })
    }

    pub fn is_attacker(&self, clan_id: i32) -> bool {
        self.clans
            .iter()
            .any(|c| c.clan_id == clan_id && c.kind == SiegeClanType::Attacker)
    }

    /// 1 for an attacker, 2 for a defender, 0 for everyone else.
    pub fn side_of(&self, clan_id: i32) -> u8 {
        if self.is_attacker(clan_id) {
            1
        } else if self.is_defender(clan_id) {
            2
        } else {
            0
        }
    }

    /// Whether one of the clans attacks and the other one defends, or has asked to.
    pub fn are_opponents(&self, clan_a: i32, clan_b: i32) -> bool {
        let is_defending_or_waiting = |id: i32| self.is_registered(id) && !self.is_attacker(id);
        self.is_attacker(clan_a) && is_defending_or_waiting(clan_b)
            || self.is_attacker(clan_b) && is_defending_or_waiting(clan_a)
    }

    pub fn has_attackers(&self) -> bool {
        self.clans.iter().any(|c| c.kind == SiegeClanType::Attacker)
    }

    /// Whether the clan takes part in this siege in any role.
    pub fn is_registered(&self, clan_id: i32) -> bool {
        self.clans.iter().any(|c| c.clan_id == clan_id)
    }

    pub fn add_clan(&mut self, clan_id: i32, kind: SiegeClanType) {
        self.clans.push(SiegeClan { clan_id, kind });
    }

    /// Puts the castle's owner at the head of the defenders. The owner does not
    /// register, so it is only listed once the battle begins.
    pub fn enlist_owner(&mut self, owner_clan_id: i32) {
        self.clans
            .retain(|c| c.clan_id != owner_clan_id && c.kind != SiegeClanType::Owner);
        self.clans.insert(
            0,
            SiegeClan {
                clan_id: owner_clan_id,
                kind: SiegeClanType::Owner,
            },
        );
    }

    /// Remove a clan from the siege; returns whether anything was removed.
    pub fn remove_clan(&mut self, clan_id: i32) -> bool {
        let before = self.clans.len();
        self.clans.retain(|c| c.clan_id != clan_id);
        self.clans.len() != before
    }

    /// A human-readable roster for the (unported) registration window.
    pub fn summary(&self) -> String {
        let count = |k: SiegeClanType| self.clans.iter().filter(|c| c.kind == k).count();
        format!(
            "attackers: {}, defenders: {}, pending defenders: {}",
            count(SiegeClanType::Attacker),
            count(SiegeClanType::Defender),
            count(SiegeClanType::DefenderPending),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// These numbers are saved in the database, so they must not change.
    #[test]
    fn siege_clan_type_db_values_round_trip() {
        let expected = [
            (SiegeClanType::Owner, -1),
            (SiegeClanType::Defender, 0),
            (SiegeClanType::Attacker, 1),
            (SiegeClanType::DefenderPending, 2),
        ];
        for (kind, db) in expected {
            assert_eq!(kind.as_db(), db, "{kind:?}");
            assert_eq!(SiegeClanType::from_db(db), Some(kind));
        }
        for db in [i32::MIN, -2, 3, i32::MAX] {
            assert_eq!(SiegeClanType::from_db(db), None, "{db}");
        }
    }
}
