//! Accepts connections from game clients, with one task for each connection.
//!
//! The task reads and decrypts the packets. It answers the first one, `ProtocolVersion`,
//! itself and passes all others to the game thread. It also encrypts and sends the packets
//! that the game thread queues.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use commons::monitor::clients::ConnectionStats;
use commons::network::{HEADER_SIZE, read_frame, write_frame};
use tokio::io::{AsyncWrite, AsyncWriteExt};
use tokio::net::TcpListener;
use tracing::{debug, info, warn};

use crate::config::SecurityConfig;

use super::client_packets::opcodes as cop;
use super::client_packets::session::ProtocolVersion;
use super::game_client::GameClient;
use super::server_packets::key_packet;
use super::{
    ConnectionState, NetEvent, NetEventTx, note_connection_opened, note_inbound_frame,
    note_outbound_batch,
};

/// Frame payloads never exceed the 16-bit length header.
const MAX_PAYLOAD: usize = u16::MAX as usize;

/// Once this many bytes are collected, they are sent, and the rest of the queue waits for
/// the next round. This limits the memory of one connection. The packets of a normal tick
/// need far less.
const OUT_BATCH_SOFT_LIMIT: usize = 32 * 1024;

/// Capacity the outbound batch buffer is allowed to retain between wakeups.
/// Anything larger was a one-off burst and is released rather than held per
/// connection for the rest of the session.
const OUT_BATCH_KEEP_CAPACITY: usize = 8 * 1024;

/// The handshake-relevant config, resolved once from `ServerConfig`.
pub struct NetworkConfig {
    pub packet_encryption: bool,
    pub protocol_list: Vec<i32>,
    pub server_id: i32,
    pub is_classic: bool,
    /// The limits of `Security.ini` against floods.
    pub security: SecurityConfig,
    /// `DropPackets` of `Network.ini`: whether packets can be thrown away when the client
    /// is too slow.
    pub drop_packets: bool,
    /// `DropPacketThreshold` of `Network.ini`: above this many waiting packets, the less
    /// important ones are thrown away.
    pub drop_packet_threshold: usize,
}

/// How many packets of one connection may wait for the game thread. When there are more,
/// the socket is not read until some are done, and the client has to wait. Without this
/// limit the queue would keep growing while the game thread is busy. A real client never
/// gets near it, so it is not a setting.
const MAX_PACKETS_IN_FLIGHT: usize = 256;

/// The connections from one address.
struct ForeignConnection {
    /// Live connections from this address.
    connection_number: i32,
    last_connection: Instant,
    /// Set while connections are being refused, so that only the start and the end are
    /// logged.
    is_flooding: bool,
}

/// Accepts connections and starts a task for each.
///
/// Too many connections from one address are refused, and so are addresses in the table
/// `ip_bans`, which `bans` reads for each new connection. A ban made on the dashboard or by
/// `game_loop::net::auth_guard` therefore works at once. With `None` bans are not checked.
///
/// Only this task uses the table of addresses. The others report a closed connection
/// through a channel, so no lock is needed.
pub async fn accept_loop(
    listener: TcpListener,
    net_tx: NetEventTx,
    cfg: Arc<NetworkConfig>,
    bans: Option<models::sea_orm::DatabaseConnection>,
) {
    static NEXT_ID: AtomicU32 = AtomicU32::new(1);
    let (closed_tx, mut closed_rx) = tokio::sync::mpsc::unbounded_channel::<IpAddr>();
    let mut per_ip: HashMap<IpAddr, ForeignConnection> = HashMap::new();

    loop {
        tokio::select! {
            // Forget an address when its last connection is closed.
            Some(ip) = closed_rx.recv() => {
                if let Some(entry) = per_ip.get_mut(&ip) {
                    entry.connection_number -= 1;
                    if entry.connection_number <= 0 {
                        per_ip.remove(&ip);
                    }
                }
            }
            accepted = listener.accept() => match accepted {
                Ok((stream, addr)) => {
                    if cfg.security.enable_connection_flood_protection
                        && refuse_connection(&mut per_ip, addr.ip(), &cfg.security, Instant::now())
                    {
                        // Dropping the stream closes the connection.
                        continue;
                    }
                    let client_id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
                    let net_tx = net_tx.clone();
                    let cfg = cfg.clone();
                    let closed_tx = closed_tx.clone();
                    let bans = bans.clone();
                    tokio::spawn(async move {
                        // In the connection's own task, so a slow lookup
                        // holds up this connection and not the acceptor.
                        if let Some(db) = &bans
                            && is_banned(db, addr.ip()).await
                        {
                            debug!("GameServer: refused {addr} — the address is banned");
                            let _ = closed_tx.send(addr.ip());
                            return;
                        }
                        let _open_slot = note_connection_opened();
                        if let Err(e) = handle(stream, addr, client_id, net_tx, cfg).await {
                            debug!("client {client_id} ({addr}) ended: {e}");
                        }
                        let _ = closed_tx.send(addr.ip());
                    });
                }
                Err(e) => {
                    warn!("GameServer: accept error: {e}");
                }
            },
        }
    }
}

/// Whether `ip_bans` covers `ip` right now. A database error lets the client
/// through, as on the login server: the ban list is not worth refusing every
/// player over.
async fn is_banned(db: &models::sea_orm::DatabaseConnection, ip: IpAddr) -> bool {
    match models::repo::ip_bans::active_for(db, &ip.to_string(), commons::util::now_millis()).await
    {
        Ok(ban) => ban.is_some(),
        Err(e) => {
            warn!("GameServer: could not check {ip} against ip_bans: {e}");
            false
        }
    }
}

/// Returns true if the connection must be refused. It is counted first, and any of the
/// three rules is enough to refuse it.
fn refuse_connection(
    per_ip: &mut HashMap<IpAddr, ForeignConnection>,
    ip: IpAddr,
    cfg: &SecurityConfig,
    now: Instant,
) -> bool {
    let Some(entry) = per_ip.get_mut(&ip) else {
        per_ip.insert(
            ip,
            ForeignConnection {
                connection_number: 1,
                last_connection: now,
                is_flooding: false,
            },
        );
        return false;
    };

    entry.connection_number += 1;
    let since_last = now.duration_since(entry.last_connection);
    let too_many_too_fast = entry.connection_number > cfg.fast_connection_limit
        && since_last < Duration::from_millis(cfg.normal_connection_time.max(0) as u64);
    let too_fast = since_last < Duration::from_millis(cfg.fast_connection_time.max(0) as u64);
    let too_many = entry.connection_number > cfg.max_connections_per_ip;

    if too_many_too_fast || too_fast || too_many {
        // A refused connection also counts as the last one, so a client that keeps trying
        // keeps being refused.
        entry.last_connection = now;
        entry.connection_number -= 1;
        if !entry.is_flooding {
            warn!("GameServer: potential connection flood from {ip}");
        }
        entry.is_flooding = true;
        return true;
    }

    if entry.is_flooding {
        entry.is_flooding = false;
        info!("GameServer: {ip} is not considered as flooding anymore.");
    }
    entry.last_connection = now;
    false
}

/// Counts the packets of one connection per second.
///
/// Without it, one client could send the game thread any number of packets between two
/// ticks. The limit is far above what a real client sends. A connection above it is closed,
/// because dropping single packets would confuse the client. Limits for single actions are
/// in `FloodProtector.ini`.
struct PacketRateLimiter {
    window_start: Instant,
    count: u32,
    max_per_second: u32,
}

impl PacketRateLimiter {
    fn new(max_per_second: u32) -> Self {
        Self {
            window_start: Instant::now(),
            count: 0,
            max_per_second,
        }
    }

    /// `true` when this packet is over the limit and the connection should die.
    fn is_over_limit(&mut self, now: Instant) -> bool {
        if now.duration_since(self.window_start) >= Duration::from_secs(1) {
            self.window_start = now;
            self.count = 0;
        }
        self.count += 1;
        self.count > self.max_per_second
    }
}

async fn handle(
    stream: tokio::net::TcpStream,
    addr: SocketAddr,
    client_id: u32,
    net_tx: NetEventTx,
    cfg: Arc<NetworkConfig>,
) -> std::io::Result<()> {
    stream.set_nodelay(true).ok();
    let (mut read, mut write) = stream.into_split();

    let (out_tx, mut out_rx) = tokio::sync::mpsc::unbounded_channel::<bytes::Bytes>();
    let out = super::OutboundTx::new(out_tx, cfg.drop_packets, cfg.drop_packet_threshold);
    // The decrement side of the queue-depth estimate; the game thread's sends
    // increment it inside `OutboundTx::send`.
    let out_depth = out.depth_handle();
    let stats = out.stats_handle();
    // The inbound in-flight bound (`MAX_PACKETS_IN_FLIGHT`): each forwarded
    // packet carries a permit the game thread releases by dropping the event.
    let in_flight = Arc::new(tokio::sync::Semaphore::new(MAX_PACKETS_IN_FLIGHT));
    // Tell the game thread this client exists (registry, later broadcast).
    if net_tx
        .send(NetEvent::Connected {
            client_id,
            out,
            addr,
        })
        .is_err()
    {
        return Ok(()); // game thread gone
    }

    let mut client = GameClient::new(client_id, cfg.packet_encryption);
    // Reused across wakeups so the steady state allocates nothing to send.
    let mut out_batch: Vec<u8> = Vec::with_capacity(OUT_BATCH_KEEP_CAPACITY);
    let mut rate = cfg
        .security
        .enable_packet_rate_limit
        .then(|| PacketRateLimiter::new(cfg.security.max_packets_per_second));

    let result = loop {
        tokio::select! {
            frame = read_frame(&mut read, MAX_PAYLOAD) => {
                match frame {
                    Ok(Some(payload)) => {
                        // Counted before the limit is checked, so this is everything that
                        // arrived. `game_loop::net::packets_handled` counts what was
                        // handled.
                        note_inbound_frame(&stats, payload.len());
                        // Charged before decryption: the cost this bounds is
                        // the work the frame is about to create, and a frame
                        // that fails to decode has already consumed a read.
                        if let Some(rate) = rate.as_mut()
                            && rate.is_over_limit(Instant::now())
                        {
                            warn!(
                                "GameServer: client {client_id} ({addr}) exceeded \
                                 {} packets/s — closing.",
                                cfg.security.max_packets_per_second
                            );
                            break Ok(());
                        }
                        let mut body = payload;
                        client.decrypt(&mut body);
                        if body.is_empty() {
                            continue;
                        }
                        // Errors break the loop (not `?`) so the Disconnected
                        // cleanup below always runs.
                        match on_packet(&mut client, &mut write, &stats, &net_tx, &cfg, &in_flight, body).await {
                            Ok(true) => {}
                            Ok(false) => break Ok(()), // clean close requested by a handler
                            Err(e) => break Err(e),
                        }
                    }
                    Ok(None) => break Ok(()),          // clean EOF
                    Err(e) => break Err(e),            // framing/IO error
                }
            }
            out = out_rx.recv() => {
                match out {
                    Some(first) => {
                        out_depth.fetch_sub(1, Ordering::Relaxed);
                        // Send all waiting packets in one write, because a tick often has
                        // several for the same player and each write costs a system call.
                        //
                        // They must be encrypted in the order of the queue, because the key
                        // changes with each one.
                        out_batch.clear();
                        let mut batched: u64 = 0;
                        let mut waiting = Some(first);
                        while let Some(body) = waiting {
                            batched += 1;
                            append_packet(&mut client, &mut out_batch, &body);
                            // Sends what is there and continues, so that the buffer cannot
                            // grow without limit.
                            if out_batch.len() >= OUT_BATCH_SOFT_LIMIT {
                                break;
                            }
                            waiting = out_rx.try_recv().ok();
                            if waiting.is_some() {
                                out_depth.fetch_sub(1, Ordering::Relaxed);
                            }
                        }
                        if let Err(e) = write.write_all(&out_batch).await {
                            break Err(e);
                        }
                        if let Err(e) = write.flush().await {
                            break Err(e);
                        }
                        // One add per socket write, not per packet: `batched`
                        // packets rode this one write_all.
                        note_outbound_batch(&stats, batched, out_batch.len());
                        // Keep the steady-state buffer small: only a burst
                        // should hold a large allocation, and only until the
                        // next one.
                        if out_batch.capacity() > OUT_BATCH_KEEP_CAPACITY {
                            out_batch = Vec::with_capacity(OUT_BATCH_KEEP_CAPACITY);
                        }
                    }
                    None => break Ok(()),              // all senders dropped
                }
            }
        }
    };

    let _ = net_tx.send(NetEvent::Disconnected { client_id });
    result
}

/// Encrypts a packet and adds it with its length to `out_batch`. The packet itself is not
/// changed, because several connections share it. This happens here and not on the game
/// thread.
///
/// A packet that is too long for the 16-bit length is left out. With a wrong length the
/// client could not read anything that follows.
fn append_packet(client: &mut GameClient, out_batch: &mut Vec<u8>, body: &[u8]) {
    let Ok(total) = u16::try_from(body.len() + HEADER_SIZE) else {
        warn!(
            "GameServer: dropped a packet of {} bytes, opcode {:#04x}",
            body.len(),
            body[0]
        );
        return;
    };
    out_batch.extend_from_slice(&total.to_le_bytes());
    let body_at = out_batch.len();
    out_batch.extend_from_slice(body);
    client.encrypt(&mut out_batch[body_at..]);
}

/// Handles one decrypted packet. Only the first packets of a connection are handled here,
/// and all others go to the game thread. Returns `Ok(false)` if the connection should be
/// closed.
async fn on_packet<W: AsyncWrite + Unpin>(
    client: &mut GameClient,
    write: &mut W,
    stats: &ConnectionStats,
    net_tx: &NetEventTx,
    cfg: &NetworkConfig,
    in_flight: &Arc<tokio::sync::Semaphore>,
    body: Vec<u8>,
) -> std::io::Result<bool> {
    let opcode = body[0];
    match (client.state, opcode) {
        // The first packet, which is never encrypted.
        (ConnectionState::Connected, cop::PROTOCOL_VERSION) => {
            let pv = ProtocolVersion::read(&body[1..]);
            if pv.version == -2 {
                // Only a ping, so the connection is closed.
                return Ok(false);
            }
            if !cfg.protocol_list.contains(&pv.version) {
                warn!(
                    "Wrong protocol version {} from client {}",
                    pv.version, client.client_id
                );
                client.protocol_ok = false;
                let key = client.enable_crypt();
                send(
                    client,
                    write,
                    stats,
                    key_packet(
                        key8(&key),
                        0,
                        cfg.packet_encryption,
                        cfg.server_id,
                        cfg.is_classic,
                    ),
                )
                .await?;
                return Ok(false);
            }
            client.protocol_version = pv.version;
            client.protocol_ok = true;
            let key = client.enable_crypt();
            send(
                client,
                write,
                stats,
                key_packet(
                    key8(&key),
                    1,
                    cfg.packet_encryption,
                    cfg.server_id,
                    cfg.is_classic,
                ),
            )
            .await?;
            info!(
                "Client {} accepted protocol {}.",
                client.client_id, pv.version
            );
            Ok(true)
        }
        // Past the handshake: hand the decrypted body to the game thread.
        _ => {
            // Waits if `MAX_PACKETS_IN_FLIGHT` packets are already queued. The socket is
            // not read meanwhile, so the client has to wait. The permit is released when
            // the game thread drops the handled event.
            let permit = in_flight
                .clone()
                .acquire_owned()
                .await
                .expect("the in-flight semaphore is never closed");
            // A closed channel means the game thread is gone: stop reading.
            Ok(net_tx
                .send(NetEvent::Received {
                    client_id: client.client_id,
                    data: body,
                    permit,
                })
                .is_ok())
        }
    }
}

/// Encrypt (first call = pass-through) and frame one packet body.
async fn send<W: AsyncWrite + Unpin>(
    client: &mut GameClient,
    write: &mut W,
    stats: &ConnectionStats,
    mut body: Vec<u8>,
) -> std::io::Result<()> {
    client.encrypt(&mut body);
    write_frame(write, &body).await?;
    // This packet is not sent with the others, so it is counted here.
    note_outbound_batch(stats, 1, body.len() + HEADER_SIZE);
    Ok(())
}

fn key8(key: &[u8; 16]) -> &[u8; 8] {
    key[..8].try_into().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(last: u8) -> IpAddr {
        IpAddr::from([10, 0, 0, last])
    }

    fn cfg() -> SecurityConfig {
        SecurityConfig::default()
    }

    /// The first connection from an address is always allowed, because there is no earlier
    /// one to compare it with.
    #[test]
    fn the_first_connection_from_an_address_is_allowed() {
        let mut per_ip = HashMap::new();
        let t = Instant::now();
        assert!(!refuse_connection(&mut per_ip, ip(1), &cfg(), t));
        assert_eq!(per_ip[&ip(1)].connection_number, 1);
    }

    /// `FastConnectionTime`: two connections closer together than 350 ms are
    /// refused outright, and the refusal does not leak a connection slot.
    #[test]
    fn a_second_connection_within_the_fast_window_is_refused() {
        let mut per_ip = HashMap::new();
        let t = Instant::now();
        assert!(!refuse_connection(&mut per_ip, ip(1), &cfg(), t));
        assert!(refuse_connection(
            &mut per_ip,
            ip(1),
            &cfg(),
            t + Duration::from_millis(100)
        ));
        assert_eq!(
            per_ip[&ip(1)].connection_number,
            1,
            "a refused attempt must not count as a live connection"
        );
        // Past the window it is allowed again.
        assert!(!refuse_connection(
            &mut per_ip,
            ip(1),
            &cfg(),
            t + Duration::from_millis(1_000)
        ));
        assert_eq!(per_ip[&ip(1)].connection_number, 2);
    }

    /// `MaxConnectionsPerIP` is the hard ceiling: even perfectly paced
    /// connections stop at the cap.
    #[test]
    fn the_per_ip_ceiling_holds_however_slowly_they_arrive() {
        let mut per_ip = HashMap::new();
        let cfg = cfg();
        let mut t = Instant::now();
        for i in 0..cfg.max_connections_per_ip {
            assert!(
                !refuse_connection(&mut per_ip, ip(1), &cfg, t),
                "connection {i} is under the cap"
            );
            t += Duration::from_secs(10);
        }
        assert!(
            refuse_connection(&mut per_ip, ip(1), &cfg, t),
            "one connection above the limit is refused"
        );
    }

    /// `FastConnectionLimit` + `NormalConnectionTime`: past 15 live
    /// connections, an address must also slow down to one per 700 ms.
    #[test]
    fn past_the_fast_limit_the_pace_requirement_tightens() {
        let mut per_ip = HashMap::new();
        let cfg = cfg();
        let mut t = Instant::now();
        // Build up to exactly the fast limit, paced past the *fast* window
        // (350 ms) but inside the *normal* one (700 ms).
        for _ in 0..cfg.fast_connection_limit {
            assert!(!refuse_connection(&mut per_ip, ip(2), &cfg, t));
            t += Duration::from_millis(400);
        }
        assert!(
            refuse_connection(&mut per_ip, ip(2), &cfg, t),
            "over the fast limit, 400 ms apart is no longer fast enough"
        );
        assert!(
            !refuse_connection(&mut per_ip, ip(2), &cfg, t + Duration::from_millis(800)),
            "…but 800 ms apart is"
        );
    }

    /// Each address has its own limit, so one that floods the server locks out nobody else.
    #[test]
    fn addresses_do_not_share_a_budget() {
        let mut per_ip = HashMap::new();
        let t = Instant::now();
        assert!(!refuse_connection(&mut per_ip, ip(1), &cfg(), t));
        assert!(refuse_connection(&mut per_ip, ip(1), &cfg(), t));
        assert!(
            !refuse_connection(&mut per_ip, ip(2), &cfg(), t),
            "a different address is unaffected"
        );
    }

    /// The packet limiter counts within a one-second window and resets after.
    #[test]
    fn the_packet_rate_limiter_trips_only_over_the_limit() {
        let mut rl = PacketRateLimiter::new(3);
        let t = rl.window_start;
        assert!(!rl.is_over_limit(t));
        assert!(!rl.is_over_limit(t));
        assert!(!rl.is_over_limit(t), "the third is still at the limit");
        assert!(rl.is_over_limit(t), "the fourth is over");
        assert!(
            !rl.is_over_limit(t + Duration::from_secs(1)),
            "a new window starts clean"
        );
    }

    #[test]
    fn a_packet_that_is_too_long_is_left_out() {
        let mut client = GameClient::new(1, false);
        let mut out_batch = Vec::new();
        append_packet(&mut client, &mut out_batch, &[0x1b; 70_000]);
        assert!(out_batch.is_empty());
        append_packet(&mut client, &mut out_batch, &[0x1b, 1, 2]);
        assert_eq!(out_batch.len(), 3 + HEADER_SIZE);
        assert_eq!(out_batch[..2], 5u16.to_le_bytes());
    }
}
