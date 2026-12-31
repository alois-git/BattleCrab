//! Combat and skill packets: skill use, action and attack requests, the
//! target/restart follow-ups, the social/sit/run toggles, and the duel
//! invites.

use commons::network::PacketReader;

/// Uses a skill (0x2F). With Shift pressed, the character does not walk into range, and the
/// cast is cancelled if the target is too far away.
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

/// Uses a skill on a point on the ground (0xD0 0x2F).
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

/// Learns a skill from a trainer (0x6C) or asks what it costs (0x6B). The type is 0 for a
/// class skill, 1 for fishing and 2 for a clan skill.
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

/// A click on something (0x04). The client also sends its own position, which is not used.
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

/// A click on something that can be attacked (0x0A). With Shift pressed, the character does
/// not run after it (see `start_attack_intent`). The client also sends its own position,
/// which is not used.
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

/// Where a dead player wants to continue (0x6D). 0 is the town.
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

/// Escape or a click on nothing (0x37). `unselect` 0 first cancels a cast, if that is
/// possible, and otherwise clears the target. Any other value clears the target.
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

/// Challenges a player to a duel (0xD0 0x27): the name, and 1 for a duel of whole parties.
pub fn read_duel_start(body: &[u8]) -> Option<(String, i32)> {
    let mut r = PacketReader::new(body);
    let name = r.read_string()?;
    let party_duel = r.read_i32()?;
    Some((name, party_duel))
}

/// Answers a challenge (0xD0 0x28): the kind of duel, a number without use, and the answer.
/// 1 accepts it.
pub fn read_duel_answer(body: &[u8]) -> Option<(i32, i32)> {
    let mut r = PacketReader::new(body);
    let party_duel = r.read_i32()?;
    let _unused = r.read_i32()?;
    Some((party_duel, r.read_i32()?))
}

/// The single-`int` toggles: `RequestSocialAction` (action id),
/// `ChangeWaitType2` (1 = stand, 0 = sit) and `ChangeMoveType2` (1 = run,
/// 0 = walk).
pub fn read_single_int(body: &[u8]) -> Option<i32> {
    PacketReader::new(body).read_i32()
}

/// The buttons for actions that are not skills (0x45): sitting down, gestures, and orders
/// for a servitor.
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
