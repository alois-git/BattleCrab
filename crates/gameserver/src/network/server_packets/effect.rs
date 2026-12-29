//! Environment / GM-effect broadcast packets: the atmosphere and screen-shake
//! effects the `AdminEffects` handler fires. Ported 1:1 from
//! `serverpackets/{Earthquake,SunRise,SunSet,ExRedSky,PlaySound}`.

use commons::network::PacketWriter;

use super::opcodes;

/// Port of `serverpackets/Earthquake` — a localised screen-shake centred on
/// `(x, y, z)`. Broadcast to the caster's surrounding regions.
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

/// Port of `serverpackets/SunRise` (day) — a bodyless static packet.
pub fn sun_rise() -> Vec<u8> {
    vec![opcodes::SUNRISE]
}

/// Port of `serverpackets/SunSet` (night) — a bodyless static packet.
pub fn sun_set() -> Vec<u8> {
    vec![opcodes::SUNSET]
}

/// Port of `serverpackets/ExRedSky` — the blood-red sky, `duration` seconds.
pub fn ex_red_sky(duration: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_RED_SKY);
    w.write_i32(duration);
    w.into_bytes()
}

/// `ExShowScreenMessage(String text, int position, int time)` — an on-screen
/// banner of free text for `time` ms at `position` (`TOP_CENTER = 2`).
///
/// The `MULTILANG_ENABLE` localisation branch is skipped (off by default), so
/// this is the plain `writeImpl` with the free-text constructor's defaults:
/// `type = 1`, `sysMessageId = -1`, `unk1`/`size`/`textColor` 0, `effect` and
/// `fade` false. CT_0 writes the text, then — because `sysMessageId == -1` —
/// the same text a second time.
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
    w.write_i32(0); // textColor (CT_0 writes it twice)
    w.write_i32(0); // effect (false)
    w.write_i32(time);
    w.write_i32(0); // fade (false)
    w
}

/// `ExShowScreenMessage(SystemMessageId, int position, int time, String...
/// params)` — the banner text comes from the client's system-message table
/// (`type = 2`). Interlude has no NpcString table: the id written here is a
/// **SystemMessage** id. CT_0 writes the (null → empty) text field, then the
/// parameter strings.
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

// `PlaySound` for the GM `//play_sound` reuses the quest-sound builder
// (`server_packets::play_sound`) — identical wire form.

/// A raw `MagicSkillUse` for the `//effect` / `//npc_use_skill` admin command,
/// where the animation source (`caster`) may be an NPC — so the
/// [`super::magic_skill_use`] builder, which takes a `&Player`, does not apply.
/// Java calls `new MagicSkillUse(target, activeChar, skill, level, hittime, 0)`:
/// the GM's *target* creature plays the animation and the *GM* is the packet's
/// target. Reuse delay 0, not critical. Same CT_0 layout as
/// [`super::magic_skill_use`].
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
