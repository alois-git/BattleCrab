//! Castle sieges — Java `model/siege/Siege`, the registration/state slice. Each
//! castle has a `Siege` holding the clans registered as attackers / defenders /
//! pending defenders and an in-progress flag. Loaded from `siege_clans` at boot.
//!
//! Scope: the registration/state slice — add/remove siege clans and the
//! start/stop transition. The siege combat this header once listed as "a later
//! milestone" landed with G24 and lives in `game_loop::siege`: control and
//! flame towers, siege flags, siege guards, the siege zone and its PvP,
//! teleport-to-siege, the scheduled window, and ownership-on-victory.

use enum_ordinalize::Ordinalize;

const MILLIS_PER_TICK: i64 = 100;

/// Java `Siege`'s `byte` type constants (the `siege_clans.type` column). These
/// are hand-numbered constants rather than an ordinal — `OWNER` is `-1` — so
/// the numbers live on the discriminants and `Ordinalize` derives the pair of
/// conversions from them (see `enums::Race`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Ordinalize)]
#[repr(i32)]
#[ordinalize(ordinal(pub const fn as_db, doc = "The `siege_clans.type` column value."))]
#[ordinalize(from_ordinal(pub const fn from_db, doc = "Inverse of [`SiegeClanType::as_db`] — `None` for a value no type has."))]
pub enum SiegeClanType {
    Owner = -1,
    Defender = 0,
    Attacker = 1,
    /// Java `DEFENDER_NOT_APPROVED` — a defender awaiting the owner's approval.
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

/// A battlefield NPC spawn point — a siege guard (`castle_siege_guards`) or a
/// control/flame tower (`SiegeManager` config).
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

/// A castle's siege (Java `Castle.getSiege()`).
#[derive(Debug, Clone)]
pub struct Siege {
    pub castle_id: i32,
    pub clans: Vec<SiegeClan>,
    /// Java `isInProgress()` — runtime only, not persisted in `siege_clans`.
    pub in_progress: bool,
    /// Java `_firstOwnerClanId` — the castle owner captured at siege start, so
    /// `endSiege` can tell "defender held" from "attacker captured" (0 = NPC).
    pub first_owner_clan_id: i32,
    /// Object ids of the NPCs (siege guards / towers) spawned for this siege,
    /// despawned at `endSiege`.
    pub spawned_npcs: Vec<i32>,
    /// The towers, guards and mercenaries of the battle, fallen ones included.
    pub battlefield_npcs: Vec<BattlefieldNpc>,
    /// Where the owner's mercenaries stood up for this siege.
    pub mercenaries: Vec<SiegeSpawn>,
    /// Java `_controlTowerCount` — live control towers. Set on spawn,
    /// decremented as attackers destroy them.
    ///
    /// Two things read it. Defenders can only be resurrected while two towers
    /// stand, and the castle mass gatekeeper stretches its evacuation timer
    /// from 30 s to **8 minutes** once the count hits 0.
    ///
    /// It does **not** gate the restart-point respawn.
    pub control_tower_count: i32,
    /// The castle's traps that work now.
    pub active_trap_zone_ids: Vec<i32>,
    /// Java attacker `SiegeClan.getFlag()` — HQ flags planted during the siege
    /// (owning clan id + flag npc oid). A flag is an attacker's respawn point
    /// (`getTeleToLocation(SIEGEFLAG)`) until a defender destroys it.
    pub flags: Vec<(i32, i32)>,
    /// Identifies the one timer this siege listens to: the next hop towards the
    /// start, or the end of the running battle. Arming a timer makes the
    /// previous one stale, because the scheduler cannot cancel a task.
    pub timer_seq: u64,
    pub battle_ends_at_tick: u64,
    pub last_capture_tick: Option<u64>,
    /// Whether everyone was told that the registration for the next siege has ended.
    pub is_registration_closed: bool,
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
            interrupted: None,
        }
    }

    pub fn time_left_ms(&self, tick: u64) -> i64 {
        self.battle_ends_at_tick.saturating_sub(tick) as i64 * MILLIS_PER_TICK
    }

    /// How many HQ flags a clan has planted (`SiegeClan.getNumFlags`).
    pub fn flag_count(&self, clan_id: i32) -> i32 {
        self.flags.iter().filter(|&&(c, _)| c == clan_id).count() as i32
    }

    /// A clan's HQ flag oid, if it has one (`getFlag(clan)` — the respawn point).
    pub fn flag_of(&self, clan_id: i32) -> Option<i32> {
        self.flags
            .iter()
            .find(|&&(c, _)| c == clan_id)
            .map(|&(_, oid)| oid)
    }

    pub fn add_flag(&mut self, clan_id: i32, npc_oid: i32) {
        self.flags.push((clan_id, npc_oid));
    }

    /// Drop a destroyed flag (`Siege.killedFlag`); returns whether one was removed.
    pub fn remove_flag(&mut self, npc_oid: i32) -> bool {
        let before = self.flags.len();
        self.flags.retain(|&(_, oid)| oid != npc_oid);
        self.flags.len() != before
    }

    /// Java `checkIsDefender(clan)` — registered as OWNER or DEFENDER. The
    /// *pending* defenders are deliberately not counted: Java's
    /// `getDefenderClans()` holds only approved ones, and an unapproved
    /// applicant is a spectator on the field, not a side.
    pub fn is_defender(&self, clan_id: i32) -> bool {
        self.clans.iter().any(|c| {
            c.clan_id == clan_id && matches!(c.kind, SiegeClanType::Owner | SiegeClanType::Defender)
        })
    }

    /// Java `checkIsAttacker(clan)`.
    pub fn is_attacker(&self, clan_id: i32) -> bool {
        self.clans
            .iter()
            .any(|c| c.clan_id == clan_id && c.kind == SiegeClanType::Attacker)
    }

    /// Java `Player.getSiegeState()` for a member of `clan_id`: 1 attacker,
    /// 2 defender, 0 uninvolved.
    pub fn side_of(&self, clan_id: i32) -> u8 {
        if self.is_attacker(clan_id) {
            1
        } else if self.is_defender(clan_id) {
            2
        } else {
            0
        }
    }

    /// Any clan registered as an ATTACKER (`getAttackerClans().isEmpty()`).
    pub fn has_attackers(&self) -> bool {
        self.clans.iter().any(|c| c.kind == SiegeClanType::Attacker)
    }

    /// Whether `clan_id` is registered for this siege in any role
    /// (`SiegeManager.checkIsRegistered`, narrowed to this castle).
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

    /// The `siege_clans.type` column: `OWNER` is `-1`, not an ordinal, so the
    /// numbers are pinned here — renumbering would silently re-side every
    /// registered clan in an existing database.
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
