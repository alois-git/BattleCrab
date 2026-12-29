//! Tests the handshake (`ProtocolVersion`, then `KeyPacket`) with a TCP client, and that an
//! encrypted packet reaches the game thread unchanged.

use std::sync::Arc;
use std::time::Duration;

use commons::network::{PacketReader, PacketWriter, read_frame, write_frame};
use gameserver::events::GameEvent;
use gameserver::network::cipher::Encryption;
use gameserver::network::connection::{NetworkConfig, accept_loop};
use gameserver::network::{NetEvent, NetEventTx};
use tokio::net::TcpStream;

/// The Interlude protocol version.
const PROTOCOL: i32 = 746;

async fn start_server(
    cfg: NetworkConfig,
) -> (std::net::SocketAddr, std::sync::mpsc::Receiver<GameEvent>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (net_tx, net_rx) = std::sync::mpsc::channel::<GameEvent>();
    tokio::spawn(accept_loop(
        listener,
        NetEventTx(net_tx),
        Arc::new(cfg),
        None,
    ));
    (addr, net_rx)
}

fn cfg() -> NetworkConfig {
    NetworkConfig {
        packet_encryption: true,
        protocol_list: vec![PROTOCOL],
        server_id: 1,
        is_classic: false,
        // The defaults of `Security.ini`, so that these tests also run with the connection
        // limits.
        security: gameserver::config::SecurityConfig::default(),
        drop_packets: false,
        drop_packet_threshold: 0,
    }
}

fn protocol_version_body(version: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(0x00);
    w.write_i32(version);
    w.into_bytes()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn accepts_protocol_and_sends_keypacket() {
    let (addr, net_rx) = start_server(cfg()).await;
    let mut stream = TcpStream::connect(addr).await.unwrap();

    write_frame(&mut stream, &protocol_version_body(PROTOCOL))
        .await
        .unwrap();
    let reply = read_frame(&mut stream, 65535)
        .await
        .unwrap()
        .expect("KeyPacket");

    // `KeyPacket` is the first packet of the server and is not encrypted.
    let mut r = PacketReader::new(&reply);
    assert_eq!(r.read_u8().unwrap(), 0x00, "KEY_PACKET opcode");
    assert_eq!(r.read_u8().unwrap(), 1, "result = protocol ok");
    let mut key8 = [0u8; 8];
    for b in &mut key8 {
        *b = r.read_u8().unwrap();
    }
    assert_eq!(r.read_i32().unwrap(), 1, "packet encryption flag");
    assert_eq!(r.read_i32().unwrap(), 1, "server id");
    assert_eq!(r.read_u8().unwrap(), 1);
    assert_eq!(r.read_i32().unwrap(), 0, "obfuscation key");
    assert_eq!(r.remaining(), 0, "KeyPacket ends at the obfuscation key");

    // The game thread must have been told the client connected.
    let ev = net_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    assert!(matches!(ev, GameEvent::Net(NetEvent::Connected { .. })));

    // Only the server sends its first packet unencrypted. The client encrypts from its
    // first packet on (`AuthLogin`), so its cipher starts enabled with a new key.
    let key = Encryption::key_from_random(&key8);
    let mut client = Encryption::new();
    client.set_key(&key);
    client.encrypt(&mut Vec::new()); // consume the pass-through (no key shift)

    let mut w = PacketWriter::new();
    w.write_u8(0x08);
    w.write_i32(0xCAFE);
    let plain = w.into_bytes();
    let mut wire = plain.clone();
    client.encrypt(&mut wire);
    assert_ne!(wire, plain, "client body must be encrypted");
    write_frame(&mut stream, &wire).await.unwrap();

    // The server must decrypt it back to the original bytes and forward it.
    let ev = net_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    match ev {
        GameEvent::Net(NetEvent::Received { data, .. }) => {
            assert_eq!(data, plain, "server decrypt must match client plaintext")
        }
        _ => panic!("expected Received"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rejects_wrong_protocol_and_closes() {
    let (addr, _net_rx) = start_server(cfg()).await;
    let mut stream = TcpStream::connect(addr).await.unwrap();

    write_frame(&mut stream, &protocol_version_body(999))
        .await
        .unwrap();
    let reply = read_frame(&mut stream, 65535)
        .await
        .unwrap()
        .expect("KeyPacket");
    let mut r = PacketReader::new(&reply);
    assert_eq!(r.read_u8().unwrap(), 0x00);
    assert_eq!(r.read_u8().unwrap(), 0, "result = wrong protocol");

    // Server closes after the rejection: the next read hits EOF.
    let eof = read_frame(&mut stream, 65535).await.unwrap();
    assert!(
        eof.is_none(),
        "connection should be closed after wrong protocol"
    );
}

/// A banned address is closed on accept, before the game thread hears of it;
/// anyone else gets through as usual.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_banned_address_is_refused_on_accept() {
    use migration::MigratorTrait;
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    let db = models::sea_orm::SqlxSqliteConnector::from_sqlx_sqlite_pool(pool.clone());
    migration::Migrator::up(&db, None).await.unwrap();

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (net_tx, net_rx) = std::sync::mpsc::channel::<GameEvent>();
    tokio::spawn(accept_loop(
        listener,
        NetEventTx(net_tx),
        Arc::new(cfg()),
        Some(db),
    ));

    // Not banned: connected as usual.
    let _ok = TcpStream::connect(addr).await.unwrap();
    let ev = net_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    assert!(matches!(ev, GameEvent::Net(NetEvent::Connected { .. })));

    // `127.0.0.0` covers 127.*: refused and closed.
    sqlx::query("INSERT INTO ip_bans (ip, expires_at) VALUES ('127.0.0.0', 0)")
        .execute(&pool)
        .await
        .unwrap();
    // Past `FastConnectionTime`, so the flood rule is not what refuses it.
    tokio::time::sleep(Duration::from_millis(400)).await;
    let mut refused = TcpStream::connect(addr).await.unwrap();
    let closed = tokio::time::timeout(Duration::from_secs(2), read_frame(&mut refused, 65535))
        .await
        .expect("the server should close a banned connection");
    assert!(
        matches!(closed, Ok(None) | Err(_)),
        "closed without a frame"
    );
    assert!(
        net_rx.recv_timeout(Duration::from_millis(300)).is_err(),
        "the game thread never hears of it"
    );
}
