/// How far a connection has come. It decides which packets are accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Connected,
    Disconnected,
    Closing,
    Authenticated,
    Entering,
    InGame,
}
