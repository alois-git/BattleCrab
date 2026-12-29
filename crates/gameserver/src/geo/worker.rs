//! Searches paths on its own thread, so that the game thread does not wait. The game thread
//! sends a [`PathRequest`] and gets the result as a [`PathEvent`] later.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};
use std::thread::JoinHandle;

use tracing::info;

use super::GeoEngine;
use super::path::{PathConfig, find_path};

/// A request for one path. The game thread raises `seq` with every request of an object and
/// ignores older answers, because the player may have clicked elsewhere in the meantime.
#[derive(Debug)]
pub struct PathRequest {
    pub seq: u64,
    pub client_id: u32,
    pub object_id: i32,
    pub from: (i32, i32, i32),
    /// The destination that was asked for, before any wall shortened it.
    pub to: (i32, i32, i32),
    /// A player or summon gets a smoother path than a monster.
    pub playable: bool,
}

/// The reply: the request context echoed back plus the route (world
/// coordinates), `None` when no path exists.
#[derive(Debug)]
pub struct PathEvent {
    pub seq: u64,
    pub client_id: u32,
    pub object_id: i32,
    pub to: (i32, i32, i32),
    pub path: Option<Vec<(i32, i32, i32)>>,
}

pub type PathReqTx = Sender<PathRequest>;
pub type PathReqRx = Receiver<PathRequest>;

/// Sends the paths of the worker to the game thread and wakes it, so that the mover gets
/// the way at once. See [`crate::events::GameEvent`].
#[derive(Clone)]
pub struct PathEventTx(pub crate::events::GameEventTx);

impl PathEventTx {
    /// An error means that the game thread is gone, and the worker then stops.
    pub fn send(&self, event: PathEvent) -> Result<(), std::sync::mpsc::SendError<()>> {
        self.0
            .send(crate::events::GameEvent::Path(event))
            .map_err(|_| std::sync::mpsc::SendError(()))
    }
}

/// Spawn the path-worker thread. It exits when every request sender is gone
/// (the game thread dropping `World` on shutdown closes the channel); replies
/// to an already-stopped game thread are silently dropped.
pub fn spawn(
    geo: Arc<GeoEngine>,
    cfg: PathConfig,
    req_rx: PathReqRx,
    event_tx: PathEventTx,
) -> JoinHandle<()> {
    std::thread::Builder::new()
        .name("path-worker".to_string())
        .spawn(move || {
            info!("PathWorker: started.");
            while let Ok(req) = req_rx.recv() {
                let PathRequest {
                    seq,
                    client_id,
                    object_id,
                    from,
                    to,
                    playable,
                } = req;
                let path = find_path(&geo, &cfg, from, to, playable);
                if event_tx
                    .send(PathEvent {
                        seq,
                        client_id,
                        object_id,
                        to,
                        path,
                    })
                    .is_err()
                {
                    break;
                }
            }
            info!("PathWorker: stopped.");
        })
        .expect("failed to spawn path worker")
}
