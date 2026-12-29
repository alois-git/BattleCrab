//! The game server for Lineage 2 Interlude.
//!
//! One game thread owns the [`world::World`]. The network, the database and other services
//! run on their own threads and talk to it through channels. See `docs/THREADING_MODEL.md`
//! for the design and `docs/PROJECT_LAYOUT.md` for where things are.

pub mod config;
pub mod data;
pub mod db;
pub mod enums;
pub mod events;
pub mod game_loop;
pub mod geo;
pub mod loginlink;
pub mod model;
pub mod network;
pub mod scheduler;
pub mod scripts;
pub mod session;
pub mod store;
pub mod world;
