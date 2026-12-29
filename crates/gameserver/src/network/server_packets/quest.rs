//! Quest packets and quest sounds.

use commons::network::PacketWriter;

use super::opcodes;

/// Plays a sound of a quest (0x98).
pub fn play_sound(sound_file: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PLAY_SOUND);
    w.write_i32(0); // 0 for quest sounds
    w.write_string(sound_file);
    w.write_i32(0); // 1 for ship sounds
    w.write_i32(0); // ship object id
    w.write_i32(0); // x
    w.write_i32(0); // y
    w.write_i32(0); // z
    w.write_i32(0);
    w.into_bytes()
}

/// Plays music (0x98), such as in the lairs of bosses. It is equally loud everywhere. The
/// type is 1 here, while [`play_sound`] uses 0 for the sounds of quests.
pub fn play_music(sound_file: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PLAY_SOUND);
    w.write_i32(1);
    w.write_string(sound_file);
    w.write_i32(0);
    w.write_i32(0);
    w.write_i32(0);
    w.write_i32(0);
    w.write_i32(0);
    w.write_i32(0);
    w.into_bytes()
}

/// Plays a sound that comes from a creature (0x98), such as the roar of a boss. It gets
/// quieter with the distance.
pub fn play_sound_at(sound_file: &str, object_id: i32, x: i32, y: i32, z: i32) -> Vec<u8> {
    play_sound_of_type_at(1, sound_file, object_id, x, y, z)
}

/// Like [`play_sound_at`], with the given type of sound.
pub fn play_sound_of_type_at(
    sound_type: i32,
    sound_file: &str,
    object_id: i32,
    x: i32,
    y: i32,
    z: i32,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PLAY_SOUND);
    w.write_i32(sound_type);
    w.write_string(sound_file);
    w.write_i32(1);
    w.write_i32(object_id);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.write_i32(0);
    w.into_bytes()
}

/// The sounds of quests.
pub mod quest_sounds {
    pub const ACCEPT: &str = "ItemSound.quest_accept";
    pub const MIDDLE: &str = "ItemSound.quest_middle";
    pub const FINISH: &str = "ItemSound.quest_finish";
    pub const ITEMGET: &str = "ItemSound.quest_itemget";
    pub const JACKPOT: &str = "ItemSound.quest_jackpot";
    /// Played when a quest calls an enemy, such as the Durka Spirit of quest 416.
    pub const BEFORE_BATTLE: &str = "ItemSound.quest_before_battle";
    /// The flute of quest 111. The client really spells it "elcroki".
    pub const ELROKI_SONG_FULL: &str = "EtcSound.elcroki_song_full";
}

/// Plays a voice of the tutorial at the player's position (0x98).
pub fn play_tutorial_voice(voice: &str, x: i32, y: i32, z: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PLAY_SOUND);
    w.write_i32(2);
    w.write_string(voice);
    w.write_i32(0);
    w.write_i32(0);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.write_i32(0);
    w.into_bytes()
}

/// Opens the tutorial window (0xA0).
pub fn tutorial_show_html(html: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::TUTORIAL_SHOW_HTML);
    w.write_string(super::npc::clip_html(html));
    w.into_bytes()
}

/// Shows the blinking question mark of the tutorial (0xA1).
pub fn tutorial_show_question_mark(mark_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::TUTORIAL_SHOW_QUESTION_MARK);
    w.write_i32(mark_id);
    w.into_bytes()
}

/// Asks the client to report when something happens (0xA2). It answers with
/// `RequestTutorialClientEvent`.
pub fn tutorial_enable_client_event(event_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::TUTORIAL_ENABLE_CLIENT_EVENT);
    w.write_i32(event_id);
    w.into_bytes()
}

/// Closes the tutorial window (0xA3). It has no content.
pub fn tutorial_close_html() -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::TUTORIAL_CLOSE_HTML);
    w.into_bytes()
}

/// Opens the client's own list of quests (0xFE 0x19). It has no content.
pub fn ex_show_quest_info() -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_QUEST_INFO);
    w.into_bytes()
}

/// Shows the mark of a quest on the screen (0xFE 0x1A), after every progress in the quest.
pub fn ex_show_quest_mark(quest_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_SHOW_QUEST_MARK);
    w.write_i32(quest_id);
    w.into_bytes()
}
