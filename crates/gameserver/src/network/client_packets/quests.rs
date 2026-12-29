//! Quest and tutorial packets.

use commons::network::PacketReader;

/// A click on a link in the tutorial window (0x7B).
pub struct RequestTutorialLinkHtml {
    pub bypass: String,
}

impl RequestTutorialLinkHtml {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        Some(Self {
            bypass: r.read_string()?,
        })
    }
}

/// A click on a button in the tutorial window (0x7C).
pub struct RequestTutorialPassCmd {
    pub bypass: String,
}

impl RequestTutorialPassCmd {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        Some(Self {
            bypass: r.read_string()?,
        })
    }
}

/// A click on a question mark of the tutorial (0x7D).
pub struct RequestTutorialQuestionMark {
    pub number: i32,
}

impl RequestTutorialQuestionMark {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        Some(Self {
            number: r.read_i32()?,
        })
    }
}

/// Something happened in the client that the server asked about with
/// `TutorialEnableClientEvent` (0x7E).
pub struct RequestTutorialClientEvent {
    pub event_id: i32,
}

impl RequestTutorialClientEvent {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        Some(Self {
            event_id: r.read_i32()?,
        })
    }
}

/// Gives up a quest (0x64).
pub struct RequestQuestAbort {
    pub quest_id: i32,
}

impl RequestQuestAbort {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        Some(Self {
            quest_id: r.read_i32()?,
        })
    }
}
