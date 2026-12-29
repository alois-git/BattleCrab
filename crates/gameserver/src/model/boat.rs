//! Ferries. A boat is a world object, but neither a player nor an NPC. Its route comes from
//! `BoatData.xml`: [`Boat::holder`] is an index into `world.data.boats.boats`.

use bevy_ecs::component::Component;

/// A ferry: its `BoatRoute` progress along its `BoatHolder`'s stations and the
/// `Vehicle` movement it is making toward the next one.
#[derive(Debug, Clone, Copy, Component)]
pub struct Boat {
    pub holder: usize,
    /// The station the boat is at, or on its way to.
    pub station: usize,
    /// The next announcement of that station.
    pub action: usize,
    /// Set at departure and cleared when the station takes over.
    pub arriving: bool,
    pub waited_depart_delay: bool,
    /// How often the boat found the dock taken since its last announcement.
    pub shout_count: i32,
    /// The dock this boat holds, 0 for none. At departure it takes the dock of the next
    /// station and frees the old one, so it never holds two.
    pub dock: i32,
    /// Players can only board or leave while this is `false`.
    pub moving: bool,
    /// `VehicleStat` move speed, set from the station the boat departed.
    pub move_speed: i32,
    /// `VehicleStat` rotation speed, set from the station the boat departed.
    pub rotation_speed: i32,
    /// Where the current leg started, and the tick it started at.
    pub origin: (i32, i32, i32),
    pub depart_tick: u64,
    /// The current leg's destination (`getX/Y/Zdestination`), and the tick the
    /// boat reaches it.
    pub destination: (i32, i32, i32),
    pub arrive_tick: u64,
}

impl Boat {
    /// A boat moored at station 0 of `holder`, holding `dock`.
    pub fn moored(holder: usize, dock: i32) -> Self {
        Self {
            holder,
            station: 0,
            action: 0,
            arriving: false,
            waited_depart_delay: false,
            shout_count: 0,
            dock,
            moving: false,
            move_speed: 0,
            rotation_speed: 0,
            origin: (0, 0, 0),
            depart_tick: 0,
            destination: (0, 0, 0),
            arrive_tick: 0,
        }
    }

    /// Where the boat is at `tick` on its current leg (linear, as the client
    /// animates a `VehicleDeparture`).
    pub fn position_at(&self, tick: u64) -> (i32, i32, i32) {
        if !self.moving || tick >= self.arrive_tick {
            return self.destination;
        }
        let span = (self.arrive_tick - self.depart_tick).max(1) as f64;
        let t = tick.saturating_sub(self.depart_tick) as f64 / span;
        let lerp = |a: i32, b: i32| a + ((b - a) as f64 * t).round() as i32;
        (
            lerp(self.origin.0, self.destination.0),
            lerp(self.origin.1, self.destination.1),
            lerp(self.origin.2, self.destination.2),
        )
    }
}

/// A player on board a boat. The seat is the player's place on the deck, relative to the
/// boat. The position in the world is that of the boat.
#[derive(Debug, Clone, Copy, Component)]
pub struct InVehicle {
    pub boat_object_id: i32,
    pub seat_x: i32,
    pub seat_y: i32,
    pub seat_z: i32,
    /// Set when the player has paid and the boat leaves. Only passengers are carried along.
    /// Stepping on board is not enough.
    pub passenger: bool,
}
