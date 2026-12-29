//! System messages: the ids the server sends and the values it sends with them.
//!
//! The packet carries only an id and typed parameters. The client looks up the wording and
//! the colour in its own `SystemMsg*.dat`. Changing a string in [`generated::ALL`]
//! therefore changes nothing until the client file is rebuilt with `l2r-tools client-dat
//! sync-messages`.
//!
//! [`generated`] is written by `l2r-tools gen-messages` (`tools::msg_gen`). A message with
//! parameters is a type whose constructor takes the right number of arguments. The others
//! are constants.
//!
//! ```ignore
//! use commons::system_messages::generated::*;
//!
//! send(C1_HAS_INFLICTED_S3_DAMAGE_ON_C2::new(attacker, victim, damage));
//! send(YOU_CANNOT_MOVE_WHILE_CASTING);
//! ```
//!
//! The compiler checks the number of parameters but not their types. The same `$s1` can be
//! a number in one call and an item in the next, so an `S` position takes any [`SmValue`].
//! A `C` position is always a name and takes a [`Subject`].

pub mod generated;

/// One parameter of a system message. The numbers are the client's `TYPE_*` values and are
/// written to the packet.
#[derive(Clone, Debug, PartialEq)]
pub enum SmParam {
    Text(String),
    Int(i32),
    /// The id of an NPC. The writer adds the 1000000 that the client expects.
    NpcName(i32),
    ItemName(i32),
    SkillName {
        id: i32,
        level: i32,
    },
    CastleName(i32),
    Long(i64),
    /// A place. The client finds its name from the coordinates.
    ZoneName {
        x: i32,
        y: i32,
        z: i32,
    },
    /// A player's name. It is sent as `TYPE_TEXT` (0), because the Interlude client has no
    /// separate type for player names.
    PlayerName(String),
    /// An id in the client's file `SysString*.dat`.
    SysString(i32),
}

/// The name for a `$c<n>` position. A plain name is sent as [`SmParam::Text`].
#[derive(Clone, Debug)]
pub enum Subject {
    /// A name as text, which is the usual case.
    Name(String),
    /// For the few messages that need the type for player names.
    Player(String),
    /// The id of an NPC, whose name the client knows.
    Npc(i32),
}

impl Subject {
    pub fn into_param(self) -> SmParam {
        match self {
            Subject::Name(name) => SmParam::Text(name),
            Subject::Player(name) => SmParam::PlayerName(name),
            Subject::Npc(id) => SmParam::NpcName(id),
        }
    }
}

impl From<&str> for Subject {
    fn from(name: &str) -> Self {
        Subject::Name(name.to_string())
    }
}

impl From<String> for Subject {
    fn from(name: String) -> Self {
        Subject::Name(name)
    }
}

/// A `$s<n>` slot. The client renders whatever it is sent, so this is a choice
/// the caller makes rather than something the message dictates.
#[derive(Clone, Debug)]
pub enum SmValue {
    Text(String),
    Int(i32),
    Long(i64),
    Item(i32),
    Skill { id: i32, level: i32 },
    Castle(i32),
    SysString(i32),
    Zone { x: i32, y: i32, z: i32 },
}

impl SmValue {
    pub fn into_param(self) -> SmParam {
        match self {
            SmValue::Text(s) => SmParam::Text(s),
            SmValue::Int(v) => SmParam::Int(v),
            SmValue::Long(v) => SmParam::Long(v),
            SmValue::Item(id) => SmParam::ItemName(id),
            SmValue::Skill { id, level } => SmParam::SkillName { id, level },
            SmValue::Castle(id) => SmParam::CastleName(id),
            SmValue::SysString(id) => SmParam::SysString(id),
            SmValue::Zone { x, y, z } => SmParam::ZoneName { x, y, z },
        }
    }
}

impl From<&str> for SmValue {
    fn from(s: &str) -> Self {
        SmValue::Text(s.to_string())
    }
}

impl From<String> for SmValue {
    fn from(s: String) -> Self {
        SmValue::Text(s)
    }
}

impl From<i32> for SmValue {
    fn from(v: i32) -> Self {
        SmValue::Int(v)
    }
}

impl From<i64> for SmValue {
    fn from(v: i64) -> Self {
        SmValue::Long(v)
    }
}

/// A message ready to send: an id and its parameters.
#[derive(Clone, Debug)]
pub struct SystemMessage {
    pub id: i32,
    pub params: Vec<SmParam>,
}

impl SystemMessage {
    pub fn new(id: i32, params: Vec<SmParam>) -> Self {
        SystemMessage { id, params }
    }
}

/// A message that takes no parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SystemMessageId(pub i32);

impl SystemMessageId {
    pub const fn new(id: i32) -> Self {
        SystemMessageId(id)
    }
}

impl From<SystemMessageId> for SystemMessage {
    fn from(id: SystemMessageId) -> Self {
        SystemMessage::new(id.0, Vec::new())
    }
}

/// A row of the client table, for rebuilding `SystemMsg*.dat`.
pub struct MessageInfo {
    pub id: i32,
    pub name: &'static str,
    pub text: &'static str,
    /// `RRGGBBAA`. The client file stores the channels as B, G, R, A. They are swapped only
    /// where the file is read or written.
    pub color: &'static str,
    /// How many parameters the name implies.
    pub params: usize,
    /// Added by this server rather than shipped by the client.
    pub custom: bool,
    /// The `group` column of the client file, if this message needs a certain one.
    ///
    /// Together with [`Self::msg_type`] it decides how the client draws the line. A row
    /// with `[none]` and `0` is always grey, whatever its colour column says.
    pub group: Option<i32>,
    /// `type` column (`[damage]`, `[server]`, `[none]`, …), when dictated.
    pub msg_type: Option<&'static str>,
}

/// The `C<n>` and `S<n>` tokens in a message name, as the letter (`b'C'` or `b'S'`) and its
/// number. They come in the order of the name, so the numbers are not always sorted.
pub fn param_tokens(name: &str) -> impl Iterator<Item = (u8, usize)> {
    let bytes = name.as_bytes();
    (0..bytes.len().saturating_sub(1)).filter_map(move |i| {
        let (kind, digit) = (bytes[i], bytes[i + 1]);
        ((kind == b'C' || kind == b'S') && digit.is_ascii_digit())
            .then(|| (kind, (digit - b'0') as usize))
    })
}

/// How many parameters the message has, from the highest `C<n>` or `S<n>` in its name.
pub fn arity(name: &str) -> usize {
    param_tokens(name).map(|(_, pos)| pos).max().unwrap_or(0)
}

/// Finds a message by its id, for tools.
pub fn by_id(id: i32) -> Option<&'static MessageInfo> {
    generated::ALL.iter().find(|m| m.id == id)
}

/// Look a message up by its generated name.
pub fn by_name(name: &str) -> Option<&'static MessageInfo> {
    generated::ALL.iter().find(|m| m.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // The Interlude client has 2083 system messages.
    fn the_table_is_populated_and_ids_are_unique() {
        assert!(generated::ALL.len() > 2000, "{}", generated::ALL.len());
        let mut ids: Vec<i32> = generated::ALL.iter().map(|m| m.id).collect();
        ids.sort_unstable();
        let before = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), before, "duplicate message ids in the table");
    }

    #[test]
    fn names_are_unique_too() {
        let mut names: Vec<&str> = generated::ALL.iter().map(|m| m.name).collect();
        names.sort_unstable();
        let before = names.len();
        names.dedup();
        assert_eq!(names.len(), before, "duplicate message names");
    }

    /// The count in the table must match what the name implies, since that is
    /// what the generated constructors enforce.
    #[test]
    fn declared_param_counts_match_the_names() {
        for m in generated::ALL {
            assert_eq!(m.params, arity(m.name), "{}", m.name);
        }
    }

    /// The bug this guards: `$c1` sent as `PlayerName` rather than `Text`
    /// stopped the line rendering, which looked like a colour problem.
    #[test]
    fn a_bare_name_goes_as_text_the_way_java_sends_it() {
        assert_eq!(
            Subject::from("Test Gremlin").into_param(),
            SmParam::Text("Test Gremlin".to_string())
        );
        // The specific types stay available for messages that want them.
        assert_eq!(
            Subject::Player("Bob".into()).into_param(),
            SmParam::PlayerName("Bob".to_string())
        );
        assert_eq!(Subject::Npc(20001).into_param(), SmParam::NpcName(20001));
    }

    #[test]
    fn a_zero_param_constant_becomes_a_sendable_message() {
        let sm: SystemMessage = generated::YOU_CANNOT_MOVE_WHILE_CASTING.into();
        assert!(sm.params.is_empty());
        assert_eq!(sm.id, generated::YOU_CANNOT_MOVE_WHILE_CASTING.0);
    }

    /// A literal percent sign is written `%%`. A single `%` starts a format code, and the
    /// client then shows the line wrong. Only our own messages are checked, because one of
    /// the original ones breaks this rule.
    #[test]
    fn a_literal_percent_is_doubled_in_messages_we_author() {
        for m in generated::ALL.iter().filter(|m| m.custom) {
            let bytes = m.text.as_bytes();
            let mut i = 0;
            while i < bytes.len() {
                if bytes[i] == b'%' {
                    assert_eq!(
                        bytes.get(i + 1),
                        Some(&b'%'),
                        "{}: lone `%` in {:?}",
                        m.name,
                        m.text
                    );
                    i += 2;
                } else {
                    i += 1;
                }
            }
        }
    }
}
