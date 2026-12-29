//! The channel that carries everything the services send to the game thread: the
//! connections, the login link, the database thread and the path worker.
//!
//! They share one channel because the game thread sleeps on it between ticks, and it can
//! only wait for one. Any event wakes it at once.
//!
//! Each service has its own typed sender ([`crate::network::NetEventTx`],
//! [`crate::db::EventTx`], [`crate::loginlink::EventTx`],
//! [`crate::geo::worker::PathEventTx`]).

use crate::db::DbEvent;
use crate::geo::worker::PathEvent;
use crate::loginlink::LoginLinkEvent;
use crate::network::NetEvent;

/// An event from any service. `game_loop::net::handle_game_event` handles them.
pub enum GameEvent {
    Net(NetEvent),
    Login(LoginLinkEvent),
    Db(DbEvent),
    Path(PathEvent),
    /// The monitor asks for the list of clients or wants to kick one. Only the game thread
    /// has the sessions (see `docs/MONITORING.md`).
    Monitor(MonitorRequest),
}

/// What the monitor channel asks of the game thread.
pub enum MonitorRequest {
    Clients(tokio::sync::oneshot::Sender<Vec<commons::monitor::clients::ClientRecord>>),
    /// Close client `id` if it is the connection that opened at
    /// `connected_ms`; answers whether it did.
    Kick {
        id: u64,
        connected_ms: u64,
        reply: tokio::sync::oneshot::Sender<bool>,
    },
}

/// Sends to the game thread and never waits. An error means that the game thread is gone,
/// and every service then stops.
pub type GameEventTx = std::sync::mpsc::Sender<GameEvent>;
/// Receiver side, owned by the game loop, which drains it at the tick
/// boundary and sleeps on it (`recv_timeout`) in between.
pub type GameEventRx = std::sync::mpsc::Receiver<GameEvent>;
