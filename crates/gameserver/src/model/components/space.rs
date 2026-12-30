//! Where a creature is and how it moves.

use bevy_ecs::component::Component;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub heading: i32,
}

impl Position {
    /// 2D center-to-center distance (the shape every range/reach check uses).
    pub fn distance_2d(&self, other: &Position) -> f64 {
        (((other.x - self.x) as f64).powi(2) + ((other.y - self.y) as f64).powi(2)).sqrt()
    }
}

/// The instance an object is in. An object without this component is in the normal world.
/// Objects only see each other in the same instance.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstanceId(pub i32);

/// Whether a door inside an instance is open. Each instance has its own doors, while the
/// normal ones are in the shared collision grid.
#[derive(Component, Debug, Clone, Copy)]
pub struct InstanceDoorOpen(pub bool);

/// The region of the world map in which this object is registered. It decides who can see
/// it. It is updated whenever the position moves into another region.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegionCell(pub (i32, i32));

/// The creatures that this NPC has already noticed, so that it reacts to each one only
/// once.
#[derive(Component, Debug, Default)]
pub struct SeenCreatures(pub rustc_hash::FxHashSet<i32>);

/// The size of the creature. It counts for every distance between creatures.
#[derive(Component, Debug, Clone, Copy)]
pub struct Collision {
    pub radius: f64,
    pub height: f64,
}

/// A movement in progress. Only present while moving, so the movement tick can skip
/// everything that stands still.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct Movement(pub crate::model::movement::MoveData);

/// A movement that waits for its path. An answer with an older `seq` belongs to an earlier
/// click and is ignored.
#[derive(Component, Debug, Clone, Copy)]
pub struct PathWait {
    pub seq: u64,
}

/// The position that the client reported last.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct ClientPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub heading: i32,
}

/// The creature follows its target to attack it. `offset` is the distance chosen when this
/// began, and it does not change while the creature follows.
///
/// While this is present, the attack range is 100 larger. The attacker therefore does not
/// start and stop all the time.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Following {
    pub target_object_id: i32,
    pub offset: i32,
}

/// A following creature has walked for 2 seconds. Its next step checks the attack range,
/// although the walk has not ended.
#[derive(Component, Debug, Clone, Copy)]
pub struct FollowRevalidate;

/// What the last `MoveToPawn` packet said. The same packet is sent at most once a second.
#[derive(Component, Debug, Clone, Copy)]
pub struct MoveToPawnState {
    pub target_object_id: i32,
    pub offset: i32,
    /// Tick at which a re-path at the *same* offset is allowed again.
    pub timeout_tick: u64,
    /// A wall or a closed door stopped the walk, so nothing moves until the
    /// next try at `timeout_tick`.
    pub is_blocked: bool,
}

/// Where the meteors of the Meteor Storm that Valakas casts fall.
#[derive(Component, Debug, Clone)]
pub struct MeteorPlaces(pub Vec<(i32, i32, i32)>);

/// Where the charge ends that the creature is casting.
#[derive(Component, Debug, Clone, Copy)]
pub struct ChargeDestination(pub (i32, i32, i32));

/// The place on the ground at which the player aimed a skill. It is never cleared, only
/// replaced by the next one.
#[derive(Component, Debug, Clone, Copy)]
pub struct GroundSkillTarget {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

/// The zones in which a player stands. Pets and servitors do not have it:
/// `zones::has_zone_flag` looks up their position.
#[derive(Component, Debug, Clone, Copy)]
pub struct ZoneFlags {
    /// The kinds of zones the player is in, as bits of `ZoneKind::bit()`.
    pub mask: u8,
    /// Where the zones were last checked. They are only checked again after 100 units.
    pub last_validate: (i32, i32, i32),
    /// The last value sent with `ExSetCompassZoneCode`. It starts at 0, which is no valid
    /// value, so the first one is always sent. Without it, the client does not open the
    /// world map.
    pub last_compass: i32,
    /// Whether the player stands in the zone of a running siege. When this changes, the
    /// player is told about the combat zone.
    pub in_active_siege: bool,
    /// The zone of a quest script in which the player stood last, or 0. The script runs
    /// when this changes.
    pub quest_zone: i32,
    /// Whether the player stood in an Olympiad stadium at the last check.
    pub in_olympiad_stadium: bool,
}

impl Default for ZoneFlags {
    fn default() -> Self {
        // `i32::MIN` is far from everything, so the first check always runs.
        Self {
            mask: 0,
            last_validate: (i32::MIN, i32::MIN, i32::MIN),
            last_compass: 0,
            in_active_siege: false,
            quest_zone: 0,
            in_olympiad_stadium: false,
        }
    }
}

impl ZoneFlags {
    pub fn contains(&self, kind: crate::data::zone_data::ZoneKind) -> bool {
        self.mask & kind.bit() != 0
    }
}

/// Only present while the player is in water. It says when the player next takes damage
/// from drowning.
#[derive(Component, Debug, Clone, Copy)]
pub struct WaterTask {
    /// The tick of the next damage from drowning. It starts when the breath runs out and
    /// comes once per second.
    pub next_damage_tick: u64,
}

/// How far down a player went in the last steps, see
/// [`game_loop::space::falling`](crate::game_loop::space::falling).
#[derive(Component, Debug, Clone, Copy)]
pub struct RecentDescent {
    /// Negative when the player went up.
    pub height: i32,
    pub window_end_tick: u64,
}

/// What a GM currently sees with `//debug`: doors, geodata or movement. The drawing is
/// repeated after moving more than 15 units.
#[derive(Component, Debug, Clone, Default)]
pub struct DebugDraw {
    pub doors: bool,
    pub geo: bool,
    pub movement: bool,
    pub shown_doors: Vec<i32>,
    pub door_anchor: (i32, i32, i32),
    pub geo_anchor: (i32, i32, i32),
    pub move_anchor: (i32, i32, i32),
    pub last_dest: Option<(i32, i32, i32)>,
    pub last_path: Option<Vec<(i32, i32, i32)>>,
}
