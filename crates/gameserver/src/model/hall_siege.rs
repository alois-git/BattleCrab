//! The sieges of clan halls. The owner of a hall is stored in
//! [`crate::model::clan_hall::ClanHall`].

use std::collections::{BTreeMap, BTreeSet};

pub const FORTRESS_OF_RESISTANCE: i32 = 21;
pub const DEVASTATED_CASTLE: i32 = 34;
pub const BANDIT_STRONGHOLD: i32 = 35;
pub const RAINBOW_SPRINGS: i32 = 62;
pub const BEAST_FARM: i32 = 63;
pub const FORTRESS_OF_THE_DEAD: i32 = 64;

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

/// What happens when the siege timer of a hall runs out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HallSiegeStep {
    PrepareOwner,
    Start,
    End,
    /// A flag-war hall's battle, five minutes after `Start` opened the outer
    /// doors.
    Engage,
    /// A flag-war hall's final round against the owner, five minutes after
    /// the first round ended.
    FinalRound,
    /// Ends the game of Rainbow Springs, 58 minutes after it started.
    FinishGame,
}

/// A clan that takes part in the siege of a flag-war hall.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FlagWarClan {
    /// The clan's flag NPC: a colour flag for a challenger, the winner's flag
    /// for the owner.
    pub flag: i32,
    /// The warrior NPC the leader chose, 0 until chosen.
    pub npc: i32,
    /// The registered members (at most 18), the leader first.
    pub players: Vec<i32>,
    /// The flag and warrior standing now.
    pub flag_oid: Option<i32>,
    pub warrior_oid: Option<i32>,
    /// The warrior runs away until this tick, 0 if it does not.
    pub warrior_flees_until_tick: u64,
}

/// The state of a flag-war hall's script (Bandit Stronghold, Wild Beast
/// Reserve).
#[derive(Debug, Clone, Default)]
pub struct FlagWar {
    /// The registered clans by clan id.
    pub clans: BTreeMap<i32, FlagWarClan>,
    /// Whether the first round is running, in which the challengers fight each other.
    pub first_phase: bool,
    /// The clan that has won so far. At first this is the owner.
    pub winner: i32,
    /// The hall teleport zones whose 30-second teleport is pending.
    pub resting_teleporters: BTreeSet<i32>,
}

/// A treasure box or a mimic in an arena of Rainbow Springs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RainbowChest {
    pub oid: i32,
    pub npc_id: i32,
    pub arena: usize,
}

/// The game of Rainbow Springs Château.
#[derive(Debug, Clone, Default)]
pub struct RainbowSprings {
    /// The War Decrees each clan handed in, by clan id.
    pub war_decrees: BTreeMap<i32, i64>,
    /// The clans selected for the game; a clan's index is its arena.
    pub accepted: Vec<i32>,
    /// The clan that owned the hall before the game, 0 for none.
    pub former_owner: i32,
    pub winner: i32,
    /// The index of the word to spell, `None` until one is called.
    pub word: Option<usize>,
    /// Each arena's gourd and yeti, by arena.
    pub gourds: [Option<i32>; 4],
    pub yetis: [Option<i32>; 4],
    pub chests: Vec<RainbowChest>,
    pub enraged_yetis: Vec<i32>,
    pub sweepers: Vec<i32>,
    /// Bumped at the start and at the end of a game, so that the events of an old
    /// game do nothing.
    pub game_generation: u64,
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
    /// Whether the battlefield is a combat zone. This ends a little before the siege does.
    pub zone_active: bool,
    /// Whether this hall can be besieged at all. If not, clans cannot register.
    pub has_engine: bool,
    /// The registered attacker clans.
    pub attackers: BTreeSet<i32>,
    /// The attacker clans' headquarters: clan id → flag object ids.
    pub flags: BTreeMap<i32, Vec<i32>>,
    /// Whether a clan has won the siege.
    pub mission_accomplished: bool,
    /// The damage each clan dealt to the hall's boss, which picks the winner.
    pub boss_damage: BTreeMap<i32, i64>,
    pub guards: Vec<HallGuardSpawn>,
    /// The bosses a hall script spawned itself (Fortress of Resistance's
    /// Nurka), standing now.
    pub boss_oids: Vec<i32>,
    /// The guards standing now: object id and index into [`Self::guards`].
    pub spawned_guards: Vec<(i32, usize)>,
    /// Raised whenever the siege timer changes, so that an older timer does nothing.
    pub timer_generation: u64,
    /// Bandit Stronghold's and Wild Beast Reserve's script state.
    pub flag_war: FlagWar,
    /// Rainbow Springs Château's script state.
    pub rainbow: RainbowSprings,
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

    /// Always false for a hall that cannot be besieged.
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

/// Reads `schedule_config`. A value that cannot be read keeps its default.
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
