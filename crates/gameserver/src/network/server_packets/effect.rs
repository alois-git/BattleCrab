//! Packets for effects on the screen, such as an earthquake, the sunrise or a red sky.

use commons::network::PacketWriter;

use super::opcodes;

/// Shakes the screen of everyone near `(x, y, z)` (0xC4).
pub fn earthquake(x: i32, y: i32, z: i32, intensity: i32, duration: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EARTHQUAKE);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.write_i32(intensity);
    w.write_i32(duration);
    w.write_i32(0); // Unknown
    w.into_bytes()
}

/// The day begins (0x1C). It has no content.
pub fn sun_rise() -> Vec<u8> {
    vec![opcodes::SUNRISE]
}

/// The night begins (0x1D). It has no content.
pub fn sun_set() -> Vec<u8> {
    vec![opcodes::SUNSET]
}

/// The colour of the sky during the Seven Signs (0xF8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i16)]
pub enum SignsSky {
    Regular = 256,
    Dusk = 257,
    Dawn = 258,
}

pub fn signs_sky(sky: SignsSky) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SIGNS_SKY);
    w.write_i16(sky as i16);
    w.into_bytes()
}

/// Makes the sky red for `duration` seconds (0xFE 0x40).
pub fn ex_red_sky(duration: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_RED_SKY);
    w.write_i32(duration);
    w.into_bytes()
}

/// Shows a text on the screen for `time` ms (0xFE 0x38). `position` 2 is at the top center.
/// The text is written twice, because the packet has no message id.
pub fn ex_show_screen_message(text: &str, position: i32, time: i32) -> Vec<u8> {
    let mut w = screen_message_header(1, -1, position, time);
    w.write_string(text);
    w.write_string(text);
    w.into_bytes()
}

/// The fixed ten-int block shared by every `ExShowScreenMessage` form:
/// type, sysMessageId, position, unk1, size, textColor (twice), effect,
/// time, fade.
fn screen_message_header(kind: i32, sys_message_id: i32, position: i32, time: i32) -> PacketWriter {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_SHOW_SCREEN_MESSAGE);
    w.write_i32(kind);
    w.write_i32(sys_message_id);
    w.write_i32(position);
    w.write_i32(0); // unk1
    w.write_i32(0); // size
    w.write_i32(0); // textColor
    w.write_i32(0); // textColor
    w.write_i32(0); // effect (false)
    w.write_i32(time);
    w.write_i32(0); // fade (false)
    w
}

/// Shows a system message on the screen (0xFE 0x38). The client has its text. The packet
/// has an empty text, followed by the parameters.
pub fn ex_show_screen_message_npc_string(
    sys_message_id: i32,
    position: i32,
    time: i32,
    params: &[&str],
) -> Vec<u8> {
    let mut w = screen_message_header(2, sys_message_id, position, time);
    w.write_string(""); // _text is null in this form
    for p in params {
        w.write_string(p);
    }
    w.into_bytes()
}

// `//play_sound` uses `server_packets::play_sound`, like the sounds of quests.

/// The animation of a skill (0x48) that an NPC may play, for `//effect` and
/// `//npc_use_skill`. The caster is what the GM has targeted, and the target is the GM.
pub fn magic_skill_use_raw(
    caster: (i32, i32, i32, i32), // animation source: (object_id, x, y, z)
    target: (i32, i32, i32, i32), // packet target: (object_id, x, y, z)
    skill_id: i32,
    skill_level: i32,
    hit_time: i32,
) -> Vec<u8> {
    magic_skill_use_on_ground(caster, target, skill_id, skill_level, hit_time, &[])
}

/// [`magic_skill_use_raw`] for a skill that strikes several places on the ground.
pub fn magic_skill_use_on_ground(
    caster: (i32, i32, i32, i32),
    target: (i32, i32, i32, i32),
    skill_id: i32,
    skill_level: i32,
    hit_time: i32,
    ground_places: &[(i32, i32, i32)],
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::MAGIC_SKILL_USE);
    w.write_i32(caster.0);
    w.write_i32(target.0);
    w.write_i32(skill_id);
    w.write_i32(skill_level);
    w.write_i32(hit_time);
    w.write_i32(0); // reuse delay
    w.write_i32(caster.1);
    w.write_i32(caster.2);
    w.write_i32(caster.3);
    w.write_i16(0); // not critical (no trailing short)
    w.write_i16(ground_places.len() as i16);
    for &(x, y, z) in ground_places {
        w.write_i32(x);
        w.write_i32(y);
        w.write_i32(z);
    }
    w.write_i32(target.1);
    w.write_i32(target.2);
    w.write_i32(target.3);
    w.into_bytes()
}
