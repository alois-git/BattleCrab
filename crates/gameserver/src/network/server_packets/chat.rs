//! Chat packet (`CreatureSay`).

use commons::network::PacketWriter;

use super::opcodes;

/// Port of `serverpackets/CreatureSay` (the text branch): sender object id
/// (0 for no `Creature` sender), chat channel, sender name, text.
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

/// Port of `Snoop` — one eavesdropped chat line delivered to a snooping
/// GM: the snooped player's id + name, the channel, and the actual speaker +
/// text (for whispers the speaker differs from the snooped player).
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
    w.write_i32(0); // Java writes an unknown 0 here
    w.write_i32(chat_type.client_id());
    w.write_string(speaker_name);
    w.write_string(text);
    w.into_bytes()
}

/// Port of `CreatureSay(ChatType, int charId, SystemMessageId)` — the
/// system-message branch (no `Creature` sender, no literal text). Java writes
/// the sender-name slot as the raw `charId` int (the `_senderName == null`
/// branch), then the message id. Used for the ferry
/// boarding/departure announcements (`charId` 801, `ChatType::Boat`).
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
