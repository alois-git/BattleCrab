//! Combat and skill packets: skill use, action and attack requests, the
//! target/restart follow-ups, the social/sit/run toggles, and the duel
//! invites.

use commons::network::PacketReader;

/// Port of `clientpackets/RequestMagicSkillUse` (`cddc`): skill id, ctrl
/// (int), shift (byte). `shift_pressed` is Java's `dontMove`: an
/// out-of-range shift-cast is cancelled instead of walking into range.
pub struct RequestMagicSkillUse {
    pub magic_id: i32,
    pub ctrl_pressed: bool,
    pub shift_pressed: bool,
}

impl RequestMagicSkillUse {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let magic_id = r.read_i32()?;
        let ctrl_pressed = r.read_i32()? != 0;
        let shift_pressed = r.read_u8().is_some_and(|b| b != 0);
        Some(Self {
            magic_id,
            ctrl_pressed,
            shift_pressed,
        })
    }
}

/// Port of `clientpackets/RequestExMagicSkillUseGround` (ex 0x2F) — a
/// `targetType GROUND` cast aimed at a world position (format `dddddc`).
pub struct RequestExMagicSkillUseGround {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub skill_id: i32,
    pub ctrl_pressed: bool,
    pub shift_pressed: bool,
}

impl RequestExMagicSkillUseGround {
    pub fn read(ex_body: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(ex_body);
        let x = r.read_i32()?;
        let y = r.read_i32()?;
        let z = r.read_i32()?;
        let skill_id = r.read_i32()?;
        let ctrl_pressed = r.read_i32()? != 0;
        let shift_pressed = r.read_u8().is_some_and(|b| b != 0);
        Some(Self {
            x,
            y,
            z,
            skill_id,
            ctrl_pressed,
            shift_pressed,
        })
    }
}

/// Port of `clientpackets/RequestAcquireSkill` / `RequestAcquireSkillInfo`
/// (`cddd`): skill id, level, `AcquireSkillType` ordinal (Interlude has only
/// CLASS 0, FISHING 1 and PLEDGE 2).
pub struct RequestAcquireSkill {
    pub skill_id: i32,
    pub skill_level: i32,
    pub acquire_type: i32,
}

impl RequestAcquireSkill {
    pub const CLASS: i32 = 0;
    pub const FISHING: i32 = 1;
    pub const PLEDGE: i32 = 2;

    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let skill_id = r.read_i32()?;
        let skill_level = r.read_i32()?;
        let acquire_type = r.read_i32()?;
        Some(Self {
            skill_id,
            skill_level,
            acquire_type,
        })
    }
}

/// Port of `clientpackets/Action` (`cdddc`). Origin x/y/z are the client's own
/// echoed position — Java reads them but never uses them (`@SuppressWarnings
/// ("unused")` on all three), so they're dropped here too.
pub struct Action {
    pub object_id: i32,
    pub action_id: u8,
}

impl Action {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let object_id = r.read_i32()?;
        r.read_i32()?; // origin_x — unused
        r.read_i32()?; // origin_y — unused
        r.read_i32()?; // origin_z — unused
        let action_id = r.read_u8()?;
        Some(Self {
            object_id,
            action_id,
        })
    }
}

/// Port of `clientpackets/AttackRequest` (`cddddc`) — the client clicking an
/// attackable creature. The origin coordinates are read and discarded like
/// Java's unused fields; the trailing `attackId` byte (`0` = simple click, `1`
/// = shift-click) — Java ignores it, but the port honours it so a
/// shift-attack refuses to chase (see `start_attack_intent`).
pub struct AttackRequest {
    pub object_id: i32,
    pub shift: bool,
}

impl AttackRequest {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let object_id = r.read_i32()?;
        r.read_i32()?; // origin_x — unused
        r.read_i32()?; // origin_y — unused
        r.read_i32()?; // origin_z — unused
        let shift = r.read_u8()? == 1;
        Some(Self { object_id, shift })
    }
}

/// Port of `clientpackets/RequestRestartPoint` (`cd`) — the death dialog's
/// revive choice (0 = to village; the clan-hall/castle/fixed variants need
/// systems that don't exist yet).
pub struct RequestRestartPoint {
    pub point_type: i32,
}

impl RequestRestartPoint {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let point_type = r.read_i32()?;
        Some(Self { point_type })
    }
}

/// Port of `clientpackets/RequestTargetCanceld` (`ch`): Java's `_unselect`
/// short. 0 (Esc) aborts an abortable cast first, else clears the target;
/// any other value just clears the target.
pub struct RequestTargetCanceld {
    pub unselect: i16,
}

impl RequestTargetCanceld {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let unselect = r.read_i16()?;
        Some(Self { unselect })
    }
}

/// The single-int henna packets (`RequestHennaEquip`/`Remove`/`ItemInfo`/
/// `ItemRemoveInfo`): one int `symbolId`.
pub fn read_symbol_id(body: &[u8]) -> Option<i32> {
    PacketReader::new(body).read_i32()
}

/// `RequestDuelStart` (`Sd`) — the challenged player's name and the
/// party-duel flag.
pub fn read_duel_start(body: &[u8]) -> Option<(String, i32)> {
    let mut r = PacketReader::new(body);
    let name = r.read_string()?;
    let party_duel = r.read_i32()?;
    Some((name, party_duel))
}

/// `RequestDuelAnswerStart` (`ddd`) — reads `partyDuel`, an unused field, then
/// the response (1 accepts, anything else declines).
pub fn read_duel_answer(body: &[u8]) -> Option<i32> {
    let mut r = PacketReader::new(body);
    let _party_duel = r.read_i32()?;
    let _unused = r.read_i32()?;
    r.read_i32()
}

/// The single-`int` toggles: `RequestSocialAction` (action id),
/// `ChangeWaitType2` (1 = stand, 0 = sit) and `ChangeMoveType2` (1 = run,
/// 0 = walk).
pub fn read_single_int(body: &[u8]) -> Option<i32> {
    PacketReader::new(body).read_i32()
}

/// Port of `clientpackets/RequestActionUse` — the action bar's non-skill
/// buttons (sit/stand, socials, and the servitor commands).
#[derive(Debug, Clone, Copy)]
pub struct RequestActionUse {
    pub action_id: i32,
    pub ctrl_pressed: bool,
    pub shift_pressed: bool,
}

impl RequestActionUse {
    pub fn read(body: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body);
        let action_id = r.read_i32()?;
        let ctrl_pressed = r.read_i32()? == 1;
        let shift_pressed = r.read_u8()? == 1;
        Some(Self {
            action_id,
            ctrl_pressed,
            shift_pressed,
        })
    }
}
