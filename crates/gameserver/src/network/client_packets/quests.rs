//! Quest and tutorial packets.

use commons::network::PacketReader;

/// Port of CT_0 `clientpackets/RequestTutorialLinkHtml` (`S`): a `link` click
/// in the tutorial window — just the bypass string.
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

/// Port of CT_0 `clientpackets/RequestTutorialPassCmdToServer` (`S`): a
/// `bypass` press in the tutorial window.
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

/// Port of CT_0 `clientpackets/RequestTutorialQuestionMark` (`d`): the mark id.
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

/// Port of CT_0 `clientpackets/RequestTutorialClientEvent` (`d`): the event
/// id the server enabled with `TutorialEnableClientEvent`.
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

/// Port of CT_0 `clientpackets/RequestQuestAbort` — the quest UI's Abandon
/// button.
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
