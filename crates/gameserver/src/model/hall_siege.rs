//! Clan-hall sieges: CT_0 `SiegableHall` (the siege half; ownership stays on
//! [`crate::model::clan_hall::ClanHall`]) plus the state its
//! `ClanHallSiegeEngine` script keeps.

use std::collections::{BTreeMap, BTreeSet};

/// CT_0 `ClanHallSiegeEngine` hall ids.
pub const FORTRESS_OF_RESISTANCE: i32 = 21;
pub const DEVASTATED_CASTLE: i32 = 34;
pub const BANDIT_STRONGHOLD: i32 = 35;
pub const RAINBOW_SPRINGS: i32 = 62;
pub const BEAST_FARM: i32 = 63;
pub const FORTRESS_OF_THE_DEAD: i32 = 64;

/// CT_0 `SiegeStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HallSiegeStatus {
    #[default]
    Registering,
    WaitingBattle,
    Running,
}

/// One `clanhall_siege_guards` row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HallGuardSpawn {
    pub npc_id: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub heading: i32,
    pub respawn_delay_seconds: i32,
}

/// The next step a hall's siege timer runs (CT_0's `PrepareOwner`,
/// `SiegeStarts` and `SiegeEnds` runnables).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HallSiegeStep {
    PrepareOwner,
    Start,
    End,
}

/// A siegable hall's siege.
#[derive(Debug, Clone, Default)]
pub struct HallSiege {
    pub hall_id: i32,
    /// `siegeLength` in milliseconds.
    pub siege_length_ms: i64,
    /// `schedule_config` "days;months;years;hour;minute": the next siege is
    /// that many days, months and years from now, at that time of day.
    pub schedule: [i32; 5],
    /// `nextSiege`, epoch milliseconds.
    pub next_siege_ms: i64,
    pub status: HallSiegeStatus,
    /// CT_0 `SiegeZone.isActive()`: the battlefield is a combat zone. Set when
    /// the siege starts and cleared at the beginning of its end.
    pub zone_active: bool,
    /// Whether a script runs this hall's siege (CT_0 `SiegableHall.getSiege()`
    /// is not null). Without one the hall is never besieged and refuses
    /// registration.
    pub has_engine: bool,
    /// The registered attacker clans.
    pub attackers: BTreeSet<i32>,
    /// The attacker clans' headquarters: clan id → flag object ids.
    pub flags: BTreeMap<i32, Vec<i32>>,
    /// CT_0 `_missionAccomplished`: the script won the siege for someone.
    pub mission_accomplished: bool,
    /// The damage each clan dealt to the hall's boss, which picks the winner.
    pub boss_damage: BTreeMap<i32, i64>,
    pub guards: Vec<HallGuardSpawn>,
    /// The bosses a hall script spawned itself (Fortress of Resistance's
    /// Nurka), standing now.
    pub boss_oids: Vec<i32>,
    /// The guards standing now: object id and index into [`Self::guards`].
    pub spawned_guards: Vec<(i32, usize)>,
    /// Bumped whenever the siege timer is rescheduled, so a stale timer finds
    /// a different generation and does nothing (CT_0 `cancelSiegeTask`).
    pub timer_generation: u64,
}

impl HallSiege {
    pub fn new(hall_id: i32) -> Self {
        Self {
            hall_id,
            schedule: [7, 0, 0, 12, 0],
            ..Self::default()
        }
    }

    pub fn is_registering(&self) -> bool {
        self.status == HallSiegeStatus::Registering
    }

    pub fn is_waiting_battle(&self) -> bool {
        self.status == HallSiegeStatus::WaitingBattle
    }

    pub fn is_in_siege(&self) -> bool {
        self.status == HallSiegeStatus::Running
    }

    /// CT_0 `checkIsAttacker`, which answers false while no script runs the
    /// hall.
    pub fn is_attacker(&self, clan_id: i32) -> bool {
        self.has_engine && clan_id != 0 && self.attackers.contains(&clan_id)
    }

    pub fn flag_count(&self, clan_id: i32) -> usize {
        self.flags.get(&clan_id).map_or(0, Vec::len)
    }

    /// Forgets a flag; returns the clan that owned it.
    pub fn remove_flag(&mut self, flag_oid: i32) -> Option<i32> {
        let clan_id = self
            .flags
            .iter()
            .find(|(_, oids)| oids.contains(&flag_oid))
            .map(|(&clan_id, _)| clan_id)?;
        if let Some(oids) = self.flags.get_mut(&clan_id) {
            oids.retain(|&oid| oid != flag_oid);
            if oids.is_empty() {
                self.flags.remove(&clan_id);
            }
        }
        Some(clan_id)
    }
}

/// Parses `schedule_config`; CT_0 keeps the default for a value it cannot
/// read.
pub fn parse_schedule(raw: &str) -> [i32; 5] {
    let mut schedule = [7, 0, 0, 12, 0];
    let parts: Vec<&str> = raw.split(';').collect();
    if parts.len() == 5 {
        for (slot, part) in schedule.iter_mut().zip(parts) {
            if let Ok(value) = part.trim().parse() {
                *slot = value;
            }
        }
    }
    schedule
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedule_config_keeps_the_defaults_it_cannot_read() {
        assert_eq!(parse_schedule("14;0;0;12;00"), [14, 0, 0, 12, 0]);
        assert_eq!(parse_schedule("14;x;0;20;30"), [14, 0, 0, 20, 30]);
        assert_eq!(parse_schedule("14;0;0"), [7, 0, 0, 12, 0]);
    }
}
