//! The connections to the game clients.
//!
//! The connection task encrypts packets and answers the first one of a client. It passes
//! the decrypted packets to the game thread as [`NetEvent::Received`].

pub mod cipher;
pub mod client_packets;
pub mod connection;
pub mod connection_state;
pub mod enter_world;
pub mod game_client;
pub mod masks;
pub mod server_packets;
pub mod trade;
pub mod user_info;

pub use connection_state::ConnectionState;

/// The game thread's end of the queue of packets for one connection. The packets are not
/// encrypted yet. The connection task does that.
///
/// The packets are [`bytes::Bytes`], so one packet for many players is not copied for each
/// of them.
///
/// The queue has no limit, because the game thread must never wait. If the client reads too
/// slowly and more than `drop_threshold` packets are waiting, those that [`can_be_dropped`]
/// allows are thrown away. The settings are `DropPackets` and `DropPacketThreshold` in
/// `Network.ini`.
#[derive(Clone)]
pub struct OutboundTx {
    tx: tokio::sync::mpsc::UnboundedSender<bytes::Bytes>,
    /// How many packets are waiting. The connection task lowers it.
    depth: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    /// The traffic and start time of this connection, for the list of clients on the
    /// dashboard (`docs/MONITORING.md` §10).
    stats: std::sync::Arc<commons::monitor::clients::ConnectionStats>,
    drop_packets: bool,
    drop_threshold: usize,
}

/// How many packets were thrown away. Without this number, a missing movement packet would
/// look like a network problem.
fn packets_dropped() -> &'static commons::metrics::Counter {
    static C: std::sync::OnceLock<commons::metrics::Counter> = std::sync::OnceLock::new();
    C.get_or_init(|| commons::metrics::counter("packets_dropped"))
}

pub(crate) use traffic::{note_connection_opened, note_inbound_frame, note_outbound_batch};

/// Counts the traffic. `connection.rs` calls these functions and does not use the counters
/// directly.
mod traffic {
    use commons::monitor::clients::ConnectionStats;
    use commons::network::HEADER_SIZE;
    use commons::network::traffic::{
        bytes_in, bytes_out, connections_accepted, connections_open, packets_in, packets_out,
    };

    /// Counts a packet that arrived, before it is decrypted or limited.
    pub(crate) fn note_inbound_frame(conn: &ConnectionStats, payload_len: usize) {
        let wire = (payload_len + HEADER_SIZE) as u64;
        packets_in().incr();
        bytes_in().add(wire);
        conn.note_in(wire);
    }

    /// Counts one write to the socket, with `packet_count` packets and `wire_bytes` bytes.
    pub(crate) fn note_outbound_batch(
        conn: &ConnectionStats,
        packet_count: u64,
        wire_bytes: usize,
    ) {
        packets_out().add(packet_count);
        bytes_out().add(wire_bytes as u64);
        conn.note_out(packet_count, wire_bytes as u64);
    }

    /// The returned guard is the connection's slot in `connections_open`;
    /// the connection task owns it, so the count drops when the task ends
    /// however it ends, including by panic.
    pub(crate) fn note_connection_opened() -> commons::metrics::GaugeHold {
        connections_accepted().incr();
        connections_open().hold()
    }
}

/// Registered at boot so every series reads `0` from the first snapshot
/// instead of being *absent* until first traffic.
pub fn register_metrics() {
    use commons::network::traffic::{
        bytes_in, bytes_out, connections_accepted, connections_open, packets_in, packets_out,
    };
    packets_dropped();
    packets_in();
    bytes_in();
    packets_out();
    bytes_out();
    connections_accepted();
    connections_open().set(0);
}

impl OutboundTx {
    pub fn new(
        tx: tokio::sync::mpsc::UnboundedSender<bytes::Bytes>,
        drop_packets: bool,
        drop_threshold: usize,
    ) -> Self {
        Self {
            tx,
            depth: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            stats: std::sync::Arc::default(),
            drop_packets,
            drop_threshold,
        }
    }

    /// The counter the connection task decrements as it dequeues.
    pub fn depth_handle(&self) -> std::sync::Arc<std::sync::atomic::AtomicUsize> {
        self.depth.clone()
    }

    /// The connection's traffic counters, which the connection task bumps.
    pub fn stats_handle(&self) -> std::sync::Arc<commons::monitor::clients::ConnectionStats> {
        self.stats.clone()
    }

    pub fn stats(&self) -> &commons::monitor::clients::ConnectionStats {
        &self.stats
    }

    /// Puts a packet into the queue. It can be thrown away if too many are waiting. If the
    /// connection is already closed, nothing happens.
    pub fn send(&self, body: bytes::Bytes) {
        use std::sync::atomic::Ordering;
        if self.drop_packets
            && self.depth.load(Ordering::Relaxed) > self.drop_threshold
            && can_be_dropped(body.first().copied().unwrap_or(0))
        {
            packets_dropped().incr();
            return;
        }
        if self.tx.send(body).is_ok() {
            self.depth.fetch_add(1, Ordering::Relaxed);
        }
    }
}

pub type OutboundRx = tokio::sync::mpsc::UnboundedReceiver<bytes::Bytes>;

/// For tests: a queue that never throws packets away. The server must choose with
/// [`OutboundTx::new`], so this only exists for tests.
#[cfg(test)]
impl From<tokio::sync::mpsc::UnboundedSender<bytes::Bytes>> for OutboundTx {
    fn from(tx: tokio::sync::mpsc::UnboundedSender<bytes::Bytes>) -> Self {
        Self::new(tx, false, 0)
    }
}

/// The packets that may be thrown away when a client reads too slowly. They are sent often,
/// and the next one of the same kind corrects the loss. All others, such as changes to the
/// inventory, must never be lost.
pub fn can_be_dropped(opcode: u8) -> bool {
    use server_packets::opcodes as op;
    matches!(
        opcode,
        op::STATUS_UPDATE
            | op::AUTO_ATTACK_START
            | op::AUTO_ATTACK_STOP
            | op::SOCIAL_ACTION
            | op::MOVE_TO_PAWN
            | op::CHAR_MOVE_TO_LOCATION
    )
}

/// Sends events from the connections to the game thread, which sleeps between two ticks and
/// wakes up for them ([`crate::events::GameEvent`]).
#[derive(Clone)]
pub struct NetEventTx(pub crate::events::GameEventTx);

impl NetEventTx {
    /// An error means that the game thread has ended, so the server is shutting down.
    pub fn send(&self, event: NetEvent) -> Result<(), std::sync::mpsc::SendError<()>> {
        self.0
            .send(crate::events::GameEvent::Net(event))
            .map_err(|_| std::sync::mpsc::SendError(()))
    }
}

/// Events the network layer reports to the game thread.
pub enum NetEvent {
    /// A client finished connecting; carries the handle the game thread uses to
    /// send packets back and identify the client.
    Connected {
        client_id: u32,
        out: OutboundTx,
        addr: std::net::SocketAddr,
    },
    /// A decrypted packet: its number and its content.
    Received {
        client_id: u32,
        data: Vec<u8>,
        /// The connection's in-flight slot; dropping the handled event
        /// releases it, letting the read task pull the next frame
        /// (`connection::MAX_PACKETS_IN_FLIGHT`).
        permit: tokio::sync::OwnedSemaphorePermit,
    },
    /// The version that the client reported. The connection task has already accepted it.
    /// The game thread only needs it to show it in `//charinfo`.
    ProtocolVersion { client_id: u32, version: i32 },
    /// The connection closed (EOF, IO error, or server-side close).
    Disconnected { client_id: u32 },
}

#[cfg(test)]
mod outbound_tests {
    use super::*;

    fn body(opcode: u8) -> bytes::Bytes {
        bytes::Bytes::from(vec![opcode, 0, 0, 0, 0])
    }

    /// Without this packet the client would not see the player at all, so it is never
    /// thrown away.
    const NOT_DROPPABLE: u8 = server_packets::opcodes::CHAR_INFO;

    /// The six `canBeDropped` overrides, and nothing else nearby.
    #[test]
    fn the_droppable_set_matches_javas_overrides() {
        use server_packets::opcodes as op;
        for op in [
            op::STATUS_UPDATE,
            op::AUTO_ATTACK_START,
            op::AUTO_ATTACK_STOP,
            op::SOCIAL_ACTION,
            op::MOVE_TO_PAWN,
            op::CHAR_MOVE_TO_LOCATION,
        ] {
            assert!(can_be_dropped(op), "0x{op:02x} overrides canBeDropped");
        }
        assert!(!can_be_dropped(NOT_DROPPABLE));
        assert!(!can_be_dropped(server_packets::opcodes::ACTION_FAIL));
    }

    /// Packets are only thrown away above the limit, and only those that may be lost.
    #[test]
    fn past_the_threshold_only_droppable_packets_are_discarded() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let out = OutboundTx::new(tx, true, 2);
        use server_packets::opcodes as op;
        // 0, 1 and 2 packets are waiting. None of these is above 2, so all are kept.
        out.send(body(op::CHAR_MOVE_TO_LOCATION));
        out.send(body(op::CHAR_MOVE_TO_LOCATION));
        out.send(body(op::CHAR_MOVE_TO_LOCATION));
        // Depth 3 > 2: the droppable is discarded, the state-bearing queues.
        out.send(body(op::STATUS_UPDATE));
        out.send(body(NOT_DROPPABLE));
        let mut queued = Vec::new();
        while let Ok(b) = rx.try_recv() {
            queued.push(b[0]);
        }
        assert_eq!(
            queued,
            vec![
                op::CHAR_MOVE_TO_LOCATION,
                op::CHAR_MOVE_TO_LOCATION,
                op::CHAR_MOVE_TO_LOCATION,
                NOT_DROPPABLE
            ],
            "one StatusUpdate dropped, everything else in order"
        );
    }

    /// When the client has caught up, such packets are sent again.
    #[test]
    fn draining_the_queue_lets_droppable_packets_flow_again() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let out = OutboundTx::new(tx, true, 0);
        use server_packets::opcodes as op;
        use std::sync::atomic::Ordering;
        out.send(body(op::CHAR_MOVE_TO_LOCATION)); // depth 0 → queues
        out.send(body(op::CHAR_MOVE_TO_LOCATION)); // depth 1 > 0 → dropped
        // The connection task dequeues (as its write loop does)…
        assert!(rx.try_recv().is_ok());
        out.depth_handle().fetch_sub(1, Ordering::Relaxed);
        // …and the next droppable queues again.
        out.send(body(op::CHAR_MOVE_TO_LOCATION));
        assert!(rx.try_recv().is_ok());
    }

    /// With `DropPackets = False` no packet is thrown away.
    #[test]
    fn with_the_policy_off_nothing_is_ever_dropped() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let out = OutboundTx::new(tx, false, 0);
        for _ in 0..10 {
            out.send(body(server_packets::opcodes::STATUS_UPDATE));
        }
        let mut n = 0;
        while rx.try_recv().is_ok() {
            n += 1;
        }
        assert_eq!(n, 10);
    }
}
