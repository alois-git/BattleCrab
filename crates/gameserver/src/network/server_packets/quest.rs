//! Quest packets and quest sounds.

use commons::network::PacketWriter;

use super::opcodes;

/// Port of `serverpackets/PlaySound`'s quest-sound shape (`new
/// PlaySound(soundFile)`): every non-string field 0.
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

/// `new PlaySound(1, soundFile, 0, 0, 0, 0, 0)` — the **music** shape: type 1
/// like the positioned roars, but with the ship/position fields left at zero
/// so the track plays flat rather than attenuating with distance. The boss
/// lair themes use it.
///
/// Distinct from [`play_sound`], which writes type **0** — the quest-sound
/// form. The client treats the two differently, so a lair theme sent as a
/// quest sound is not the same packet with a cosmetic difference.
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

/// Port of the positioned `PlaySound` shape (`new PlaySound(1, soundFile, 1,
/// objectId, x, y, z)`) — the grand-boss roars are anchored to the boss so the
/// client attenuates them by distance instead of playing them flat.
pub fn play_sound_at(sound_file: &str, object_id: i32, x: i32, y: i32, z: i32) -> Vec<u8> {
    play_sound_of_type_at(1, sound_file, object_id, x, y, z)
}

/// [`play_sound_at`] with the sound type Java passes first (`new
/// PlaySound(type, soundFile, 1, objectId, x, y, z)`).
pub fn play_sound_of_type_at(sound_type: i32, sound_file: &str, object_id: i32, x: i32, y: i32, z: i32) -> Vec<u8> {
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

/// The `QuestSound` file names this slice plays.
pub mod quest_sounds {
    pub const ACCEPT: &str = "ItemSound.quest_accept";
    pub const MIDDLE: &str = "ItemSound.quest_middle";
    pub const FINISH: &str = "ItemSound.quest_finish";
    pub const ITEMGET: &str = "ItemSound.quest_itemget";
    pub const JACKPOT: &str = "ItemSound.quest_jackpot";
    /// `QuestSound.ITEMSOUND_QUEST_BEFORE_BATTLE` — played when a quest
    /// conjures something hostile (quest 416's Durka Spirit).
    pub const BEFORE_BATTLE: &str = "ItemSound.quest_before_battle";
    /// `QuestSound.ETCSOUND_ELROKI_SONG_FULL` — the Elroki flute cue (quest
    /// 111). The client sound name has the "elcroki" spelling; keep it.
    pub const ELROKI_SONG_FULL: &str = "EtcSound.elcroki_song_full";
}

/// Port of the tutorial-voice `PlaySound` shape (`new PlaySound(2, voice, 0,
/// 0, x, y, z)` — Java `AbstractScript.playTutorialVoice` anchors the voice
/// line at the player's own position).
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

/// Port of CT_0 `serverpackets/TutorialShowHtml`: the tutorial window — just
/// the html.
pub fn tutorial_show_html(html: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::TUTORIAL_SHOW_HTML);
    w.write_string(super::npc::clip_html(html));
    w.into_bytes()
}

/// Port of CT_0 `serverpackets/TutorialShowQuestionMark`: the blinking "?"
/// with its mark id.
pub fn tutorial_show_question_mark(mark_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::TUTORIAL_SHOW_QUESTION_MARK);
    w.write_i32(mark_id);
    w.into_bytes()
}

/// Port of CT_0 `serverpackets/TutorialEnableClientEvent`: ask the client
/// to report `event_id` back (`RequestTutorialClientEvent`) when it happens.
pub fn tutorial_enable_client_event(event_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::TUTORIAL_ENABLE_CLIENT_EVENT);
    w.write_i32(event_id);
    w.into_bytes()
}

/// Port of CT_0 `serverpackets/TutorialCloseHtml`. No body.
pub fn tutorial_close_html() -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::TUTORIAL_CLOSE_HTML);
    w.into_bytes()
}

/// Port of CT_0 `serverpackets/ExShowQuestInfo`: opens the client's own list of
/// quests. It has no body.
pub fn ex_show_quest_info() -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_QUEST_INFO);
    w.into_bytes()
}

/// Port of CT_0 `serverpackets/ExShowQuestMark` — the on-screen quest marker,
/// sent after every cond change (Java `QuestState.setCond`). Interlude carries
/// only the quest id.
pub fn ex_show_quest_mark(quest_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_SHOW_QUEST_MARK);
    w.write_i32(quest_id);
    w.into_bytes()
}
