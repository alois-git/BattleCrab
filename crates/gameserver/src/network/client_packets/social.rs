//! Chat, friends and the html-driven commands (bypass, community
//! board, `//` build commands, user commands).

use commons::network::PacketReader;

/// Says something in the chat (0x38): the text, the channel and, only for a whisper, the
/// name of the target.
pub struct Say2 {
    pub text: String,
    pub chat_type: i32,
    pub target: Option<String>,
}

impl Say2 {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let text = r.read_string()?;
        let chat_type = r.read_i32()?;
        let target = if chat_type == crate::enums::ChatType::Whisper.client_id() {
            Some(r.read_string()?)
        } else {
            None
        };
        Some(Self {
            text,
            chat_type,
            target,
        })
    }
}

/// A click on a link in a dialog (0x21). The client removes the `bypass -h ` in front of
/// the command.
pub fn read_bypass_command(body_after_opcode: &[u8]) -> Option<String> {
    PacketReader::new(body_after_opcode).read_string()
}

/// Submits a form of the community board (0x22): the `url` (`Topic`, `Post`, `Region` or
/// `Notice`) and five texts.
pub fn read_bbs_write(body_after_opcode: &[u8]) -> Option<[String; 6]> {
    let mut r = PacketReader::new(body_after_opcode);
    Some([
        r.read_string()?, // url
        r.read_string()?, // arg1
        r.read_string()?, // arg2
        r.read_string()?, // arg3
        r.read_string()?, // arg4
        r.read_string()?, // arg5
    ])
}

/// A GM command typed as `//command` (0x5B), without spaces around it. The caller puts
/// `admin_` in front.
pub fn read_build_command(body_after_opcode: &[u8]) -> Option<String> {
    PacketReader::new(body_after_opcode)
        .read_string()
        .map(|s| s.trim().to_string())
}

/// A command such as `/loc`, as a number (0xAA).
pub fn read_user_command(body_after_opcode: &[u8]) -> Option<i32> {
    PacketReader::new(body_after_opcode).read_i32()
}

/// The answer to a `ConfirmDlg` (0xC5): the id of its message, 1 for yes or 0 for no, and
/// the requester.
pub struct DlgAnswer {
    pub message_id: i32,
    pub answer: i32,
    pub requester_id: i32,
}

impl DlgAnswer {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let message_id = r.read_i32()?;
        let answer = r.read_i32()?;
        let requester_id = r.read_i32()?;
        Some(Self {
            message_id,
            answer,
            requester_id,
        })
    }
}

/// Reads a packet that has only a name.
pub fn read_name(body_after_opcode: &[u8]) -> Option<String> {
    PacketReader::new(body_after_opcode).read_string()
}

/// The answer to a friend invitation. 1 accepts it.
pub fn read_friend_answer(body_after_opcode: &[u8]) -> Option<i32> {
    PacketReader::new(body_after_opcode).read_i32()
}

/// Sends a message to a friend (0xCC).
pub struct RequestSendFriendMsg {
    pub message: String,
    pub receiver: String,
}

impl RequestSendFriendMsg {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let message = r.read_string()?;
        let receiver = r.read_string()?;
        Some(Self { message, receiver })
    }
}
