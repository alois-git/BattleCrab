//! The Dimensional Rift (CT_0 `DimensionalRiftManager`, `DimensionalRift`
//! and `DimensionalRiftRoom`): six areas of nine rooms beside a waiting room.
//! A party pays Dimensional Fragments to enter an area and is moved from room
//! to room until its jumps are used up.

use std::collections::{BTreeMap, BTreeSet, HashMap};

/// The area that holds the waiting room (room 0) and the bounds of the
/// whole rift (room 1).
pub const WAITING_AREA: u8 = 0;
pub const WAITING_ROOM: u8 = 0;
pub const WHOLE_RIFT: u8 = 1;
/// Dimensional Fragment, the entry fee.
pub const DIMENSIONAL_FRAGMENT: i32 = 7079;

/// A `dimensional_rift` row: one room's bounds, where a party lands in it,
/// and the monsters it holds.
#[derive(Debug, Clone)]
pub struct RiftRoom {
    pub area: u8,
    pub id: u8,
    pub x_min: i32,
    pub x_max: i32,
    pub y_min: i32,
    pub y_max: i32,
    pub z_min: i32,
    pub z_max: i32,
    pub teleport: (i32, i32, i32),
    pub is_boss_room: bool,
    pub spawns: Vec<RoomSpawn>,
    pub party_inside: bool,
    /// Bumped when the room empties, so its pending respawns lapse.
    pub generation: u32,
}

impl RiftRoom {
    /// CT_0 `checkIfInZone`: the room's rectangle as a `java.awt.Polygon`,
    /// which holds its left and top edges but not its right and bottom ones.
    pub fn contains(&self, x: i32, y: i32, z: i32) -> bool {
        (self.x_min..self.x_max).contains(&x)
            && (self.y_min..self.y_max).contains(&y)
            && (self.z_min..=self.z_max).contains(&z)
    }
}

/// A monster spot of a room (one CT_0 `Spawn` of amount 1). The place is
/// drawn once, at load.
#[derive(Debug, Clone)]
pub struct RoomSpawn {
    pub npc_id: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub respawn_ms: i64,
    pub oid: Option<i32>,
}

/// One party's passage through the rift (CT_0 `DimensionalRift`).
#[derive(Debug, Clone, Default)]
pub struct RiftRun {
    pub area: u8,
    /// The room the party is in; `None` between two rooms.
    pub room: Option<u8>,
    pub completed_rooms: Vec<u8>,
    /// Rooms entered so far, the first included.
    pub jumps: u8,
    /// Members who died in the rift and were not revived inside it.
    pub dead_members: BTreeSet<i32>,
    /// CT_0 `isBossRoom`: set on each jump, never for the first room.
    pub in_boss_room: bool,
    /// The pending spawn timer's generation; an older one lapses.
    pub spawn_generation: u32,
    /// The pending jump's generation, shared by its earthquake.
    pub jump_generation: u32,
}

/// The rift's timers (CT_0 `DimensionalRift`'s spawn timer, teleporter timer
/// and earthquake task).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiftTimer {
    /// The monsters of this room appear.
    Spawn { room: u8 },
    /// The automatic jump to the next room, or back to the waiting room.
    Jump,
    /// The earthquake that announces the jump.
    Earthquake,
}

#[derive(Debug, Default)]
pub struct RiftState {
    /// By area, then room.
    pub rooms: BTreeMap<u8, BTreeMap<u8, RiftRoom>>,
    /// By party id.
    pub runs: HashMap<u32, RiftRun>,
    /// A room monster's object id to its area, room and spot.
    pub monster_spots: HashMap<i32, (u8, u8, usize)>,
    pub next_generation: u32,
}

impl RiftState {
    pub fn room(&self, area: u8, room: u8) -> Option<&RiftRoom> {
        self.rooms.get(&area)?.get(&room)
    }

    pub fn room_mut(&mut self, area: u8, room: u8) -> Option<&mut RiftRoom> {
        self.rooms.get_mut(&area)?.get_mut(&room)
    }

    pub fn new_generation(&mut self) -> u32 {
        self.next_generation = self.next_generation.wrapping_add(1);
        self.next_generation
    }
}
