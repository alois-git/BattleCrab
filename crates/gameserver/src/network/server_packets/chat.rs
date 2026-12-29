//! Chat packet (`CreatureSay`).

use commons::network::PacketWriter;

use super::opcodes;

/// A chat line (0x4A): the object id of the speaker or 0, the channel, the name and the
/// text.
pub fn creature_say(
    sender_object_id: i32,
    chat_type: crate::enums::ChatType,
    sender_name: &str,
    text: &str,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::CREATURE_SAY);
    w.write_i32(sender_object_id);
    w.write_i32(chat_type.client_id());
    w.write_string(sender_name);
    w.write_string(text);
    w.into_bytes()
}

/// Shows a GM a chat line of a player who is being watched (0xD5): that player, the
/// channel, the speaker and the text. In a whisper the speaker can be someone else.
pub fn snoop(
    snooped_object_id: i32,
    snooped_name: &str,
    chat_type: crate::enums::ChatType,
    speaker_name: &str,
    text: &str,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SNOOP);
    w.write_i32(snooped_object_id);
    w.write_string(snooped_name);
    w.write_i32(0);
    w.write_i32(chat_type.client_id());
    w.write_string(speaker_name);
    w.write_string(text);
    w.into_bytes()
}

/// A chat line whose text is a system message (0x4A), used when a ferry arrives or leaves.
/// The sender is a number instead of a name.
pub fn creature_say_system(
    chat_type: crate::enums::ChatType,
    char_id: i32,
    message_id: i32,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::CREATURE_SAY);
    w.write_i32(0); // sender object id — no Creature sender
    w.write_i32(chat_type.client_id());
    w.write_i32(char_id); // name slot written as an int (senderName == null)
    w.write_i32(message_id); // NpcString / system-message id, no trailing text
    w.into_bytes()
}
