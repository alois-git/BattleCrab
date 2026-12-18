//! Boat (vehicle) model — CT_0 `entity/actor/instance/Boat` + `Vehicle` and
//! the per-boat route state of `managers/BoatManager.BoatRoute`. The boat is a
//! world object (position + heading) but neither a player nor an NPC, so it
//! carries only this component and does not appear in NPC/player queries.
//!
//! The route itself is CT_0 data: [`Boat::holder`] indexes
//! `world.data.boats.boats` (`BoatData.xml`), the station list the engine in
//! `game_loop/space/boats.rs` walks.

use bevy_ecs::component::Component;

/// A ferry: its `BoatRoute` progress along its `BoatHolder`'s stations and the
/// `Vehicle` movement it is making toward the next one.
#[derive(Debug, Clone, Copy, Component)]
pub struct Boat {
    /// Index of this boat's `BoatHolder` in `world.data.boats.boats`.
    pub holder: usize,
    /// `BoatRoute._station` — the station the boat is at, or sailing to.
    pub station: usize,
    /// `BoatRoute._action` — the next announcement action of that station.
    pub action: usize,
    /// `BoatRoute._arriving` — set on departure, cleared when the station runs.
    pub arriving: bool,
    /// `BoatRoute._waitedDepartDelay`.
    pub waited_depart_delay: bool,
    /// `BoatRoute._shoutCount` — busy-dock retries since the last shout.
    pub shout_count: i32,
    /// The dock this boat holds in `BoatManager._docks` (0 for none). A boat
    /// holds at most one: it claims the next station's dock as it departs and
    /// frees the current one in the same step.
    pub dock: i32,
    /// `Vehicle.isMoving()`. Boarding and leaving are only allowed while
    /// `false`.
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

/// A player aboard a boat (Java `Player._vehicle` + `_inVehiclePosition`): the
/// boat they are on and where they stand on its deck, **relative to** the
/// boat. Their world position is the boat's own (`Vehicle.updatePosition`).
#[derive(Debug, Clone, Copy, Component)]
pub struct InVehicle {
    pub boat_object_id: i32,
    pub seat_x: i32,
    pub seat_y: i32,
    pub seat_z: i32,
    /// In `Vehicle._passengers`: registered by `payForRide` when the boat
    /// leaves a station, and only passengers are carried along as it sails.
    /// Boarding alone (`setVehicle`) does not make one.
    pub passenger: bool,
}
