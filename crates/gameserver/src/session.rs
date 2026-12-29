//! The state of one connected client.
//!
//! `Session<S>` has different methods for each state `S`, so using one in the wrong state
//! does not compile. A change of state consumes the session. [`ClientSession`] wraps the
//! states, so that incoming packets can be handled by state.

use std::net::SocketAddr;

use crate::db::CharData;
use crate::game_loop::client::flood::FloodProtectors;
use crate::game_loop::client::probes::ProbeLog;
use crate::network::OutboundTx;

/// The two pairs of keys from the login server. The client sends them back in `AuthLogin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionKey {
    pub login_ok1: i32,
    pub login_ok2: i32,
    pub play_ok1: i32,
    pub play_ok2: i32,
}

impl SessionKey {
    pub fn new(login_ok1: i32, login_ok2: i32, play_ok1: i32, play_ok2: i32) -> Self {
        Self {
            login_ok1,
            login_ok2,
            play_ok1,
            play_ok2,
        }
    }
}

/// Common per-connection data, present in every state.
pub struct Session<S> {
    pub client_id: u32,
    pub out: OutboundTx,
    pub addr: SocketAddr,
    /// The flood protection belongs to the connection and stays through every state.
    /// Otherwise a client could reset it by going back to the character selection.
    pub flood: FloodProtectors,
    /// Which unrecognised opcodes / bypasses this connection has already been
    /// logged for. On the connection for the same reason `flood` is: the cap
    /// must survive a bounce to character select and back, or it is not a cap.
    pub probes: ProbeLog,
    pub state: S,
}

impl<S> Session<S> {
    /// Sends a packet body to this client. The connection task encrypts it. Nothing happens
    /// if the connection is gone.
    ///
    /// A packet for many clients can be passed as `Bytes`, which is cheap to clone.
    pub fn send(&self, body: impl Into<bytes::Bytes>) {
        let body = body.into();
        tracing::trace!(
            "client {} ← opcode 0x{:02x}{} ({} B)",
            self.client_id,
            body.first().copied().unwrap_or(0),
            if body.first() == Some(&0xFE) && body.len() >= 3 {
                format!(":0x{:04x}", u16::from_le_bytes([body[1], body[2]]))
            } else {
                String::new()
            },
            body.len()
        );
        self.out.send(body);
    }
}

/// State: just connected (post-`ProtocolVersion`); no account yet.
pub struct Connecting;

/// State: `AuthLogin` session key validated; character list not yet loaded.
pub struct Authenticated {
    pub account: String,
    pub session_key: SessionKey,
}

/// The client is at the character selection.
pub struct InLobby {
    pub account: String,
    pub session_key: SessionKey,
    /// The characters as last sent in `CharSelectionInfo`; slot = list index.
    pub chars: Vec<CharData>,
}

impl Session<Connecting> {
    /// `impl Into<OutboundTx>` so tests can pass a bare channel sender (the
    /// `#[cfg(test)]` `From` impl wraps it without a drop policy); production
    /// passes the connection task's policy-carrying `OutboundTx` through.
    pub fn new(client_id: u32, out: impl Into<OutboundTx>, addr: SocketAddr) -> Self {
        Self {
            client_id,
            out: out.into(),
            addr,
            flood: FloodProtectors::new(),
            probes: ProbeLog::default(),
            state: Connecting,
        }
    }

    /// The login server has accepted the player.
    pub fn into_authenticated(
        self,
        account: String,
        session_key: SessionKey,
    ) -> Session<Authenticated> {
        Session {
            client_id: self.client_id,
            out: self.out,
            addr: self.addr,
            flood: self.flood,
            probes: self.probes,
            state: Authenticated {
                account,
                session_key,
            },
        }
    }
}

impl Session<Authenticated> {
    pub fn account(&self) -> &str {
        &self.state.account
    }

    /// The list of characters is loaded.
    pub fn into_lobby(self, chars: Vec<CharData>) -> Session<InLobby> {
        Session {
            client_id: self.client_id,
            out: self.out,
            addr: self.addr,
            flood: self.flood,
            probes: self.probes,
            state: InLobby {
                account: self.state.account,
                session_key: self.state.session_key,
                chars,
            },
        }
    }
}

impl Session<InLobby> {
    pub fn account(&self) -> &str {
        &self.state.account
    }

    /// The session id for `CharSelectionInfo`.
    pub fn play_ok1(&self) -> i32 {
        self.state.session_key.play_ok1
    }

    /// The character at a client-supplied slot (list index).
    pub fn char_at(&self, slot: i32) -> Option<&CharData> {
        usize::try_from(slot)
            .ok()
            .and_then(|i| self.state.chars.get(i))
    }

    /// Replace the cached character list after a reload.
    pub fn set_chars(&mut self, chars: Vec<CharData>) {
        self.state.chars = chars;
    }

    /// `CharacterSelect`: a character was chosen, and the client shows the loading screen.
    pub fn into_entering(self, player: crate::model::PlayerData) -> Session<Entering> {
        // Freight can be sent to the other characters of the account.
        let selected = player.player.object_id;
        let account_chars = self
            .state
            .chars
            .iter()
            .filter(|c| c.object_id != selected)
            .map(|c| (c.object_id, c.name.clone()))
            .collect();
        Session {
            client_id: self.client_id,
            out: self.out,
            addr: self.addr,
            flood: self.flood,
            probes: self.probes,
            state: Entering {
                account: self.state.account,
                session_key: self.state.session_key,
                player,
                account_chars,
            },
        }
    }
}

/// The client is loading the world. The player joins the `World` when `EnterWorld` arrives.
pub struct Entering {
    pub account: String,
    pub session_key: SessionKey,
    pub player: crate::model::PlayerData,
    /// The other characters of the account (id, name), to whom freight can be sent.
    pub account_chars: Vec<(i32, String)>,
}

/// The client's player is in the world. The `Player` itself is in the `World`, and this
/// holds its object id.
pub struct InGame {
    pub account: String,
    pub session_key: SessionKey,
    pub player_object_id: i32,
    /// The other characters of the account (id, name), to whom freight can be sent.
    pub account_chars: Vec<(i32, String)>,
    /// An admin command that waits for the "yes" to a `ConfirmDlg`.
    pub pending_admin_confirm: Option<String>,
    /// The links of the pages sent to this player. The `RefCell` is needed because pages
    /// are sent with `&World`. The `Box` keeps `ClientSession` small.
    pub html_actions: Box<std::cell::RefCell<crate::model::html_actions::HtmlActionCache>>,
}

impl Session<Entering> {
    pub fn account(&self) -> &str {
        &self.state.account
    }
    pub fn play_ok1(&self) -> i32 {
        self.state.session_key.play_ok1
    }
    pub fn player(&self) -> &crate::model::PlayerData {
        &self.state.player
    }

    /// `EnterWorld`: hand the `Player` to the world and move to `InGame`.
    pub fn into_ingame(self) -> (Session<InGame>, crate::model::PlayerData) {
        let object_id = self.state.player.player.object_id;
        let session = Session {
            client_id: self.client_id,
            out: self.out,
            addr: self.addr,
            flood: self.flood,
            probes: self.probes,
            state: InGame {
                account: self.state.account,
                session_key: self.state.session_key,
                player_object_id: object_id,
                account_chars: self.state.account_chars,
                pending_admin_confirm: None,
                html_actions: Default::default(),
            },
        };
        (session, self.state.player)
    }
}

impl Session<InGame> {
    pub fn account(&self) -> &str {
        &self.state.account
    }
    pub fn player_object_id(&self) -> i32 {
        self.state.player_object_id
    }

    /// The other characters of the account (id, name).
    pub fn account_chars(&self) -> &[(i32, String)] {
        &self.state.account_chars
    }

    /// Keeps an admin command until it is confirmed.
    pub fn set_admin_confirm(&mut self, command: String) {
        self.state.pending_admin_confirm = Some(command);
    }

    /// Returns the admin command that waits for confirmation and forgets it.
    pub fn take_admin_confirm(&mut self) -> Option<String> {
        self.state.pending_admin_confirm.take()
    }

    /// `RequestRestart`: back to the character selection. The list of characters is then
    /// loaded again, as after the login.
    pub fn into_authenticated(self) -> Session<Authenticated> {
        Session {
            client_id: self.client_id,
            out: self.out,
            addr: self.addr,
            flood: self.flood,
            probes: self.probes,
            state: Authenticated {
                account: self.state.account,
                session_key: self.state.session_key,
            },
        }
    }
}

/// A client's session in any state.
///
/// `Entering` is boxed because it holds the whole character and is much larger than the
/// other states, but lasts only for a moment.
pub enum ClientSession {
    Connecting(Session<Connecting>),
    Authenticated(Session<Authenticated>),
    InLobby(Session<InLobby>),
    Entering(Box<Session<Entering>>),
    InGame(Session<InGame>),
}

impl ClientSession {
    pub fn client_id(&self) -> u32 {
        match self {
            ClientSession::Connecting(s) => s.client_id,
            ClientSession::Authenticated(s) => s.client_id,
            ClientSession::InLobby(s) => s.client_id,
            ClientSession::Entering(s) => s.client_id,
            ClientSession::InGame(s) => s.client_id,
        }
    }

    pub fn addr(&self) -> SocketAddr {
        match self {
            ClientSession::Connecting(s) => s.addr,
            ClientSession::Authenticated(s) => s.addr,
            ClientSession::InLobby(s) => s.addr,
            ClientSession::Entering(s) => s.addr,
            ClientSession::InGame(s) => s.addr,
        }
    }

    /// The connection's outbound handle, which also carries its traffic
    /// counters.
    pub fn out(&self) -> &OutboundTx {
        match self {
            ClientSession::Connecting(s) => &s.out,
            ClientSession::Authenticated(s) => &s.out,
            ClientSession::InLobby(s) => &s.out,
            ClientSession::Entering(s) => &s.out,
            ClientSession::InGame(s) => &s.out,
        }
    }

    /// The flood protection of the connection, in any state.
    pub fn flood_mut(&mut self) -> &mut FloodProtectors {
        match self {
            ClientSession::Connecting(s) => &mut s.flood,
            ClientSession::Authenticated(s) => &mut s.flood,
            ClientSession::InLobby(s) => &mut s.flood,
            ClientSession::Entering(s) => &mut s.flood,
            ClientSession::InGame(s) => &mut s.flood,
        }
    }

    /// The unknown packets of this connection (`game_loop::client::probes`). It exists in
    /// every state, because they can arrive before there is a player.
    pub fn probes_mut(&mut self) -> &mut ProbeLog {
        match self {
            ClientSession::Connecting(s) => &mut s.probes,
            ClientSession::Authenticated(s) => &mut s.probes,
            ClientSession::InLobby(s) => &mut s.probes,
            ClientSession::Entering(s) => &mut s.probes,
            ClientSession::InGame(s) => &mut s.probes,
        }
    }

    /// The account name, `None` before the client has logged in.
    pub fn account(&self) -> Option<&str> {
        match self {
            ClientSession::Connecting(_) => None,
            ClientSession::Authenticated(s) => Some(s.account()),
            ClientSession::InLobby(s) => Some(s.account()),
            ClientSession::Entering(s) => Some(s.account()),
            ClientSession::InGame(s) => Some(s.account()),
        }
    }

    /// Queue a packet regardless of state.
    pub fn send(&self, body: impl Into<bytes::Bytes>) {
        let body = body.into();
        match self {
            ClientSession::Connecting(s) => s.send(body),
            ClientSession::Authenticated(s) => s.send(body),
            ClientSession::InLobby(s) => s.send(body),
            ClientSession::Entering(s) => s.send(body),
            ClientSession::InGame(s) => s.send(body),
        }
    }

    /// The html action cache of an in-game client, `None` in every other state.
    pub fn html_actions(
        &self,
    ) -> Option<&std::cell::RefCell<crate::model::html_actions::HtmlActionCache>> {
        match self {
            ClientSession::InGame(s) => Some(&*s.state.html_actions),
            _ => None,
        }
    }

    /// A copy of the client's send queue, for a worker thread that reports to one client
    /// (`//geosaveall`).
    pub fn outbound(&self) -> OutboundTx {
        match self {
            ClientSession::Connecting(s) => s.out.clone(),
            ClientSession::Authenticated(s) => s.out.clone(),
            ClientSession::InLobby(s) => s.out.clone(),
            ClientSession::Entering(s) => s.out.clone(),
            ClientSession::InGame(s) => s.out.clone(),
        }
    }
}

/// The sessions by client id, with an index from a player's object id to the client id.
///
/// Only [`insert`](Self::insert) and [`remove`](Self::remove) change it, so the two always
/// match.
#[derive(Default)]
pub struct ClientTable {
    // A fast hash is safe here, because clients cannot choose the ids. `by_player` is read
    // for every receiver of a broadcast.
    by_client: rustc_hash::FxHashMap<u32, ClientSession>,
    by_player: rustc_hash::FxHashMap<i32, u32>,
}

impl ClientTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// The player object id an in-game session drives; `None` for every other
    /// state (no player is attached yet).
    fn player_of(session: &ClientSession) -> Option<i32> {
        match session {
            ClientSession::InGame(s) => Some(s.player_object_id()),
            _ => None,
        }
    }

    /// The client id of a player, `None` if the player has disconnected.
    pub fn client_of_player(&self, player_object_id: i32) -> Option<u32> {
        self.by_player.get(&player_object_id).copied()
    }

    /// The session of a player, `None` if the player has disconnected.
    pub fn session_of_player(&self, player_object_id: i32) -> Option<&ClientSession> {
        self.client_of_player(player_object_id)
            .and_then(|cid| self.get(&cid))
    }

    pub fn insert(&mut self, client_id: u32, session: ClientSession) -> Option<ClientSession> {
        let new_player = Self::player_of(&session);
        let previous = self.by_client.insert(client_id, session);
        // Removes the old entry first, so that a change of state or session leaves no wrong
        // one behind.
        if let Some(old_player) = previous.as_ref().and_then(Self::player_of)
            && Some(old_player) != new_player
        {
            self.unindex(old_player, client_id);
        }
        if let Some(player) = new_player {
            self.by_player.insert(player, client_id);
        }
        previous
    }

    pub fn remove(&mut self, client_id: &u32) -> Option<ClientSession> {
        let removed = self.by_client.remove(client_id);
        if let Some(player) = removed.as_ref().and_then(Self::player_of) {
            self.unindex(player, *client_id);
        }
        removed
    }

    /// Removes the player from the index, but only if the index still names this client.
    /// After a quick new login, the new connection can be registered before the old one is
    /// removed.
    fn unindex(&mut self, player: i32, client_id: u32) {
        if self.by_player.get(&player) == Some(&client_id) {
            self.by_player.remove(&player);
        }
    }

    pub fn get(&self, client_id: &u32) -> Option<&ClientSession> {
        self.by_client.get(client_id)
    }

    /// Do not change the player of the session through this. Use `remove` and `insert` for
    /// that.
    pub fn get_mut(&mut self, client_id: &u32) -> Option<&mut ClientSession> {
        self.by_client.get_mut(client_id)
    }

    pub fn contains_key(&self, client_id: &u32) -> bool {
        self.by_client.contains_key(client_id)
    }

    pub fn values(&self) -> std::collections::hash_map::Values<'_, u32, ClientSession> {
        self.by_client.values()
    }

    pub fn iter(&self) -> std::collections::hash_map::Iter<'_, u32, ClientSession> {
        self.by_client.iter()
    }

    pub fn len(&self) -> usize {
        self.by_client.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_client.is_empty()
    }

    pub fn clear(&mut self) {
        self.by_client.clear();
        self.by_player.clear();
    }
}

impl<'a> IntoIterator for &'a ClientTable {
    type Item = (&'a u32, &'a ClientSession);
    type IntoIter = std::collections::hash_map::Iter<'a, u32, ClientSession>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod client_table_tests {
    use super::*;

    fn in_game(client_id: u32, player_object_id: i32) -> ClientSession {
        let (out, _rx) = tokio::sync::mpsc::unbounded_channel();
        ClientSession::InGame(Session {
            client_id,
            out: out.into(),
            addr: "127.0.0.1:0".parse().unwrap(),
            flood: FloodProtectors::new(),
            probes: ProbeLog::default(),
            state: InGame {
                account: String::new(),
                session_key: SessionKey::new(0, 0, 0, 0),
                player_object_id,
                account_chars: Vec::new(),
                pending_admin_confirm: None,
                html_actions: Default::default(),
            },
        })
    }

    fn connecting(client_id: u32) -> ClientSession {
        let (out, _rx) = tokio::sync::mpsc::unbounded_channel();
        ClientSession::Connecting(Session::new(client_id, out, "127.0.0.1:0".parse().unwrap()))
    }

    /// The reverse index tracks in-game sessions and only in-game sessions —
    /// a connection that has not reached `InGame` drives no player yet.
    #[test]
    fn indexes_in_game_sessions_and_clears_on_remove() {
        let mut t = ClientTable::new();
        t.insert(1, in_game(1, 100));
        t.insert(2, connecting(2));
        assert_eq!(t.client_of_player(100), Some(1));
        assert_eq!(t.client_of_player(999), None);
        assert_eq!(t.len(), 2);

        t.remove(&1);
        assert_eq!(
            t.client_of_player(100),
            None,
            "index drops with the session"
        );
        assert!(t.get(&1).is_none());
    }

    /// A state transition on the same connection replaces the entry rather
    /// than stranding the old player id.
    #[test]
    fn a_transition_on_one_connection_moves_the_index() {
        let mut t = ClientTable::new();
        t.insert(7, connecting(7));
        assert_eq!(t.client_of_player(100), None);
        t.insert(7, in_game(7, 100));
        assert_eq!(t.client_of_player(100), Some(7));
        // Back out of the world: the player id must not survive.
        t.insert(7, connecting(7));
        assert_eq!(t.client_of_player(100), None);
    }

    /// After a quick new login, the new connection can be registered before the old one is
    /// removed.
    #[test]
    fn tearing_down_a_replaced_connection_keeps_the_live_mapping() {
        let mut t = ClientTable::new();
        t.insert(1, in_game(1, 100)); // original connection
        t.insert(2, in_game(2, 100)); // relog, same character
        assert_eq!(t.client_of_player(100), Some(2));

        t.remove(&1); // the old connection finally drops
        assert_eq!(
            t.client_of_player(100),
            Some(2),
            "the live connection keeps the mapping"
        );

        t.remove(&2);
        assert_eq!(t.client_of_player(100), None);
    }
}

#[cfg(test)]
mod size_guards {
    use super::*;

    /// The size of the enum is that of its largest state, and there is one per client. This
    /// test finds a large new field that should be boxed.
    #[test]
    fn client_session_stays_small() {
        let size = size_of::<ClientSession>();
        assert!(
            size <= 512,
            "ClientSession grew to {size} B — an enum costs its largest \
             variant on every entry in `World::clients`. If a state gained a \
             big field, box that variant like `Entering`."
        );
    }
}
