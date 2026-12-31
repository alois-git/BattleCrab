//! NPCs that appear and disappear at fixed intervals, from the `random_spawn` tables. These
//! are the NPCs of the Seven Signs, such as Mammon and Lilith, and the three Tantan NPCs of
//! the quest Aged Ex-Adventurer.

/// `DEFAULT_INITIAL_SPAWN`, `DEFAULT_RESPAWN` and `DEFAULT_DESPAWN`, used
/// where a row gives a negative delay.
pub const DEFAULT_INITIAL_DELAY_MS: i64 = 30_000;
pub const DEFAULT_RESPAWN_DELAY_MS: i64 = 3_600_000;
pub const DEFAULT_DESPAWN_DELAY_MS: i64 = 3_600_000;

/// One `random_spawn` row and the NPCs it has placed.
#[derive(Debug, Clone, Default)]
pub struct AutoSpawnGroup {
    pub group_id: i32,
    pub npc_id: i32,
    pub count: i32,
    pub initial_delay_ms: i64,
    /// Between two spawns, when the group despawns on a timer.
    pub respawn_delay_ms: i64,
    /// How long a spawn stays; 0 spawns once and keeps the NPCs.
    pub despawn_delay_ms: i64,
    pub announce: bool,
    /// Pick a random location each time, rather than the next one in turn.
    pub random_location: bool,
    /// `(x, y, z, heading)`; a heading of -1 is random.
    pub locations: Vec<(i32, i32, i32, i32)>,
    pub last_location_index: i32,
    pub active: bool,
    /// Raised when the group is switched on or off, so that timers from before are ignored.
    pub generation: u32,
    pub npcs: Vec<i32>,
    /// When the group appears next, or did for the last time.
    pub next_spawn_tick: u64,
}

impl AutoSpawnGroup {
    /// Negative delays take the defaults.
    pub fn new(
        group_id: i32,
        npc_id: i32,
        initial_ms: i32,
        respawn_ms: i32,
        despawn_ms: i32,
    ) -> Self {
        let or_default = |ms: i32, default: i64| if ms < 0 { default } else { i64::from(ms) };
        AutoSpawnGroup {
            group_id,
            npc_id,
            count: 1,
            initial_delay_ms: or_default(initial_ms, DEFAULT_INITIAL_DELAY_MS),
            respawn_delay_ms: or_default(respawn_ms, DEFAULT_RESPAWN_DELAY_MS),
            despawn_delay_ms: or_default(despawn_ms, DEFAULT_DESPAWN_DELAY_MS),
            last_location_index: -1,
            ..Default::default()
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct AutoSpawns {
    pub loaded: bool,
    /// Sorted by `groupId`.
    pub groups: Vec<AutoSpawnGroup>,
}

impl AutoSpawns {
    /// The indexes of all groups of an NPC.
    pub fn groups_of(&self, npc_id: i32) -> Vec<usize> {
        (0..self.groups.len())
            .filter(|&i| self.groups[i].npc_id == npc_id)
            .collect()
    }
}
