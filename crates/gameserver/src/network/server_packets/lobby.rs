//! Lobby / enter-world lifecycle packets: the protocol handshake reply, the
//! character-selection screen, character create/delete acks, and the
//! select/restart/logout transitions.

use commons::network::PacketWriter;

use super::opcodes;
use crate::model::inventory::PaperdollSlot;

/// Port of `serverpackets/KeyPacket` — the reply to `ProtocolVersion`. Hands the
/// client the first 8 bytes of the cipher key and the crypt/server flags.
///
/// * `key8` — first 8 bytes of the 16-byte cipher key (the static tail is
///   hard-coded in the client).
/// * `result` — 1 = protocol ok, 0 = wrong protocol.
pub fn key_packet(
    key8: &[u8; 8],
    result: u8,
    packet_encryption: bool,
    server_id: i32,
    is_classic: bool,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::KEY_PACKET);
    w.write_u8(result); // 0 - wrong protocol, 1 - protocol ok
    for b in key8 {
        w.write_u8(*b);
    }
    w.write_i32(packet_encryption as i32); // use blowfish encryption
    w.write_i32(server_id);
    w.write_u8(1);
    w.write_i32(0); // obfuscation key
    let _ = is_classic; // CT_0 `KeyPacket` ends at the obfuscation key.
    w.into_bytes()
}

/// Port of `serverpackets/LoginFail`. `LoginFail.LOGIN_SUCCESS` = `(-1, 0)`.
pub fn login_fail(success: i32, reason: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::LOGIN_FAIL);
    w.write_i32(success);
    w.write_i32(reason);
    w.into_bytes()
}

/// `LoginFail.LOGIN_SUCCESS`.
pub fn login_success() -> Vec<u8> {
    login_fail(-1, 0)
}

/// CT_0 `CharSelectionInfo` paperdoll order (object ids, then item ids).
/// `RHand` repeats for the two-handed slot; `Hair2` is the face accessory.
const CHAR_SELECT_PAPERDOLL_ORDER: [PaperdollSlot; 17] = [
    PaperdollSlot::Under,
    PaperdollSlot::REar,
    PaperdollSlot::LEar,
    PaperdollSlot::Neck,
    PaperdollSlot::RFinger,
    PaperdollSlot::LFinger,
    PaperdollSlot::Head,
    PaperdollSlot::RHand,
    PaperdollSlot::LHand,
    PaperdollSlot::Gloves,
    PaperdollSlot::Chest,
    PaperdollSlot::Legs,
    PaperdollSlot::Feet,
    PaperdollSlot::Cloak,
    PaperdollSlot::RHand,
    PaperdollSlot::Hair,
    PaperdollSlot::Hair2,
];

/// The lobby slot to highlight: the most-recently-accessed character.
/// Characters marked for deletion never become active; if every character is
/// marked (or the list is empty), none is highlighted (-1).
fn lobby_active_id(chars: &[crate::db::CharData]) -> i32 {
    chars
        .iter()
        .enumerate()
        .filter(|(_, c)| c.delete_time == 0)
        .max_by_key(|(_, c)| c.last_access)
        .map(|(i, _)| i as i32)
        .unwrap_or(-1)
}

/// Port of CT_0 `serverpackets/CharSelectionInfo`.
pub fn char_selection_info(
    login_name: &str,
    session_id: i32,
    chars: &[crate::db::CharData],
    active_id: i32,
    max_characters: i32,
    exp: &crate::data::ExperienceData,
    cursed_weapons: &[crate::model::cursed_weapon::CursedWeapon],
) -> Vec<u8> {
    let _ = (max_characters, exp, cursed_weapons);
    let now = commons::util::now_millis();
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::CHAR_SELECT_INFO);
    w.write_i32(chars.len() as i32);

    // If no active id was given, the most-recently-accessed character is active.
    let active_id = if active_id == -1 {
        lobby_active_id(chars)
    } else {
        active_id
    };

    for (i, c) in chars.iter().enumerate() {
        w.write_string(&c.name);
        w.write_i32(c.object_id);
        w.write_string(login_name);
        w.write_i32(session_id);
        w.write_i32(c.clan_id);
        w.write_i32(0); // builder level
        w.write_i32(c.sex);
        w.write_i32(c.race);
        w.write_i32(c.base_class_id);
        w.write_i32(1); // game server name
        w.write_i32(0);
        w.write_i32(0);
        w.write_i32(0);
        w.write_f64(c.cur_hp);
        w.write_f64(c.cur_mp);
        w.write_i32(c.sp as i32);
        w.write_i64(c.exp);
        w.write_i32(c.level);
        w.write_i32((-c.reputation).max(0)); // karma
        for _ in 0..9 {
            w.write_i32(0);
        }
        // Per-character paperdoll, read from the `items` rows loaded alongside
        // the character.
        let inv = crate::model::inventory::Inventory::from_rows(&c.items);
        for slot in CHAR_SELECT_PAPERDOLL_ORDER {
            w.write_i32(inv.paperdoll_object_id(slot));
        }
        for slot in CHAR_SELECT_PAPERDOLL_ORDER {
            w.write_i32(inv.paperdoll_item_id(slot));
        }
        w.write_i32(c.hair_style);
        w.write_i32(c.hair_color);
        w.write_i32(c.face);
        w.write_f64(c.max_hp as f64);
        w.write_f64(c.max_mp as f64);
        // Banned (`accesslevel < 0`) → -1; marked for deletion → seconds left.
        w.write_i32(if c.access_level < 0 {
            -1
        } else if c.delete_time > 0 {
            ((c.delete_time - now) / 1000) as i32
        } else {
            0
        });
        w.write_i32(c.class_id);
        w.write_i32((i as i32 == active_id) as i32);
        w.write_u8(inv.paperdoll_enchant_level(PaperdollSlot::RHand).min(127) as u8);
        w.write_i32(super::augmentation_id(&inv, PaperdollSlot::RHand));
    }
    w.into_bytes()
}

/// `serverpackets/NewCharacterSuccess` — the base-stat table for the creation
/// screen (one entry per offered template).
pub fn new_character_success(
    templates: &[(
        i32,
        crate::enums::Race,
        &crate::data::player_template::PlayerTemplate,
    )],
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::CHAR_TEMPLATES);
    w.write_i32(templates.len() as i32);
    for (class_id, race, t) in templates {
        w.write_i32(race.ordinal());
        w.write_i32(*class_id);
        for stat in [
            t.base_str, t.base_dex, t.base_con, t.base_int, t.base_wit, t.base_men,
        ] {
            w.write_i32(0x46);
            w.write_i32(stat);
            w.write_i32(0x0A);
        }
    }
    w.into_bytes()
}

/// `serverpackets/CharCreateOk`.
pub fn char_create_ok() -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::CHAR_CREATE_OK);
    w.write_i32(1);
    w.into_bytes()
}

/// `serverpackets/CharCreateFail` (`CharCreateFail.REASON_*`).
pub fn char_create_fail(reason: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::CHAR_CREATE_FAIL);
    w.write_i32(reason);
    w.into_bytes()
}

/// `serverpackets/CharDeleteSuccess`.
pub fn char_delete_success() -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::CHAR_DELETE_OK);
    w.into_bytes()
}

/// `serverpackets/CharDeleteFail` (`CharacterDeleteFailType`).
pub fn char_delete_fail(reason: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::CHAR_DELETE_FAIL);
    w.write_i32(reason);
    w.into_bytes()
}

/// Port of `serverpackets/CharSelected` — the reply to `CharacterSelect` that
/// starts the enter-world loading screen. `game_time` is game-minutes of the
/// in-game day (`game_time::game_time_minutes`, G33; the client self-advances
/// from it).
pub fn char_selected(v: &crate::model::PlayerView, session_id: i32, game_time: i32) -> Vec<u8> {
    let crate::model::PlayerView {
        p,
        pos,
        vitals,
        base,
        ..
    } = v;
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::CHAR_SELECTED);
    w.write_string(&p.name);
    w.write_i32(p.object_id);
    w.write_string(&p.title);
    w.write_i32(session_id);
    w.write_i32(p.clan_id);
    w.write_i32(0);
    w.write_i32(p.is_female as i32);
    w.write_i32(p.race);
    w.write_i32(p.class_id);
    w.write_i32(1); // active
    w.write_i32(pos.x);
    w.write_i32(pos.y);
    w.write_i32(pos.z);
    w.write_f64(vitals.cur_hp);
    w.write_f64(vitals.cur_mp);
    w.write_i32(p.sp as i32);
    w.write_i64(p.exp);
    w.write_i32(p.level);
    w.write_i32(p.karma());
    w.write_i32(p.pk_kills);
    w.write_i32(base.int_);
    w.write_i32(base.str_);
    w.write_i32(base.con);
    w.write_i32(base.men);
    w.write_i32(base.dex);
    w.write_i32(base.wit);
    for _ in 0..32 {
        w.write_i32(0);
    }
    w.write_i32(game_time % (24 * 60));
    w.write_i32(0);
    w.write_i32(p.class_id);
    for _ in 0..12 {
        w.write_i32(0);
    }
    w.into_bytes()
}

/// Port of `serverpackets/RestartResponse` (`TRUE`/`FALSE` statics): whether
/// the `RequestRestart` was accepted — `true` sends the client back to the
/// character-selection screen (a `CharSelectionInfo` must follow).
pub fn restart_response(result: bool) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::RESTART_RESPONSE);
    w.write_i32(result as i32);
    w.into_bytes()
}

/// Port of `serverpackets/LeaveWorld` (`LOG_OUT_OK`): the "safe to quit"
/// acknowledgement for the client's `Logout`; the server closes the connection
/// right after it.
pub fn leave_world() -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::LEAVE_WORLD);
    w.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::lobby_active_id;
    use crate::db::CharData;

    fn chr(last_access: i64, delete_time: i64) -> CharData {
        CharData {
            last_access,
            delete_time,
            ..Default::default()
        }
    }

    #[test]
    fn active_id_is_most_recently_accessed_non_deleted() {
        let chars = [
            chr(100, 0),
            chr(300, commons::util::now_millis()),
            chr(200, 0),
        ];
        assert_eq!(lobby_active_id(&chars), 2);
    }

    #[test]
    fn active_id_is_none_when_all_marked_for_deletion() {
        let now = commons::util::now_millis();
        let chars = [chr(100, now), chr(300, now)];
        assert_eq!(lobby_active_id(&chars), -1);
    }

    #[test]
    fn active_id_is_none_for_empty_list() {
        assert_eq!(lobby_active_id(&[]), -1);
    }
}
