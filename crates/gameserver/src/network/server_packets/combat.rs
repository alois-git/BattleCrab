//! Attack, death/revive, combat-stance and social-action packets.

use commons::network::PacketWriter;

use super::opcodes;

/// One hit of an attack.
#[derive(Debug, Clone, Copy)]
pub struct AttackHit {
    pub target_object_id: i32,
    pub damage: i32,
    pub miss: bool,
    pub crit: bool,
    /// The target blocked with its shield.
    pub blocked: bool,
    /// A charged soulshot was spent on this hit (`SHOT_USED`): the client
    /// plays the soulshot swing animation.
    pub soulshot: bool,
    /// The grade of the weapon. Only used together with a soulshot.
    pub ss_grade: i32,
}

/// The flags of a hit: 0x80 alone for a miss. Otherwise 0x10 plus the grade for a soulshot,
/// 0x20 for a critical hit and 0x40 for a shield block.
fn hit_flags(hit: &AttackHit) -> u8 {
    if hit.miss {
        return 0x80;
    }
    let mut flags = 0;
    if hit.soulshot {
        flags = 0x10 | (hit.ss_grade as u8 & 0x0F);
    }
    if hit.crit {
        flags |= 0x20;
    }
    if hit.blocked {
        flags |= 0x40;
    }
    flags
}

fn write_hit(w: &mut PacketWriter, hit: &AttackHit) {
    w.write_i32(hit.target_object_id);
    w.write_i32(hit.damage);
    w.write_u8(hit_flags(hit));
}

/// One attack (0x05). It can have several hits: a dual weapon hits twice, and a pole hits
/// several targets. `hits` must not be empty. The first hit comes right after the attacker,
/// followed by the attacker's position, the number of other hits, these hits, and the
/// target's position.
#[allow(clippy::too_many_arguments)]
pub fn attack(
    attacker_object_id: i32,
    hits: &[AttackHit],
    ax: i32,
    ay: i32,
    az: i32,
    tx: i32,
    ty: i32,
    tz: i32,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    let Some(first) = hits.first() else {
        return Vec::new();
    };
    w.write_u8(opcodes::ATTACK);
    w.write_i32(attacker_object_id);
    write_hit(&mut w, first);
    w.write_i32(ax);
    w.write_i32(ay);
    w.write_i32(az);
    w.write_i16((hits.len() - 1) as i16);
    for hit in &hits[1..] {
        write_hit(&mut w, hit);
    }
    w.write_i32(tx);
    w.write_i32(ty);
    w.write_i32(tz);
    w.into_bytes()
}

/// Which buttons the death window has. The client only sends a `RequestRestartPoint` for a
/// button that it was shown, so a missing flag here makes that choice impossible.
#[derive(Debug, Clone, Copy, Default)]
pub struct DieOptions {
    /// The player can go to a town. Not while someone offers to resurrect them.
    pub to_village: bool,
    /// The player's clan owns a clan hall.
    pub to_clan_hall: bool,
    /// The player's clan owns a castle, or the player defends one.
    pub to_castle: bool,
    /// The player's clan attacks and has a headquarters.
    pub to_outpost: bool,
    /// The monster was spoiled, and its corpse can be swept.
    pub sweepable: bool,
    /// Coming back to life on the spot, which only GMs can do.
    pub fixed_res: bool,
}

/// A creature died (0x06): where the player can restart, whether the corpse can be swept,
/// and whether the player can revive on the spot. The clan hall, castle and headquarters
/// only count together with `to_village`.
pub fn die(object_id: i32, opts: DieOptions) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::DIE);
    w.write_i32(object_id);
    w.write_i32(opts.to_village as i32);
    w.write_i32((opts.to_village && opts.to_clan_hall) as i32);
    w.write_i32((opts.to_village && opts.to_castle) as i32);
    w.write_i32((opts.to_village && opts.to_outpost) as i32); // siege HQ
    w.write_i32(opts.sweepable as i32);
    w.write_i32(opts.fixed_res as i32);
    w.into_bytes()
}

/// `ChangeWaitType`'s `newMoveType` constants. Only the fake-death pair is
/// used here; the sitting/standing pair is sent by `game_loop::character::sit_stand`.
pub mod wait_type {
    pub const _SITTING: i32 = 0;
    pub const _STANDING: i32 = 1;
    pub const START_FAKEDEATH: i32 = 2;
    pub const STOP_FAKEDEATH: i32 = 3;
}

/// A character sits down, stands up, feigns death or gets up again (0x2F). It has the
/// position, so that players who arrive later see it in the right place.
pub fn change_wait_type(object_id: i32, move_type: i32, x: i32, y: i32, z: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::CHANGE_WAIT_TYPE);
    w.write_i32(object_id);
    w.write_i32(move_type);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.into_bytes()
}

/// A creature is alive again (0x07).
pub fn revive(object_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::REVIVE);
    w.write_i32(object_id);
    w.into_bytes()
}

/// A creature starts to fight (0x2B).
pub fn auto_attack_start(object_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::AUTO_ATTACK_START);
    w.write_i32(object_id);
    w.into_bytes()
}

/// A creature stops fighting (0x2C), 15 seconds after the last attack.
pub fn auto_attack_stop(object_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::AUTO_ATTACK_STOP);
    w.write_i32(object_id);
    w.into_bytes()
}

/// A die lands at `(x, y, z)` and shows `number` (0xD4). The player and everyone nearby see
/// it.
pub fn dice(object_id: i32, item_id: i32, number: i32, x: i32, y: i32, z: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::DICE);
    w.write_i32(object_id);
    w.write_i32(item_id);
    w.write_i32(number);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.into_bytes()
}

/// A player sits down on a throne (0xE1). `static_object_id` is its id in
/// `StaticObjects.xml`.
pub fn chair_sit(object_id: i32, static_object_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::CHAIR_SIT);
    w.write_i32(object_id);
    w.write_i32(static_object_id);
    w.into_bytes()
}

/// The gesture that shows a new level.
pub const SOCIAL_ACTION_LEVEL_UP: i32 = 15;
pub fn social_action(object_id: i32, action_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SOCIAL_ACTION);
    w.write_i32(object_id);
    w.write_i32(action_id);
    w.into_bytes()
}

/// The raid points of the player (0xFE 0x33). `bosses` has the boss, the points and a 0 for
/// each. `None` means that the player has no record.
pub fn ex_get_boss_record(
    ranking: i32,
    total_points: i32,
    bosses: Option<&[(i32, i32)]>,
) -> Vec<u8> {
    let mut w = ex(opcodes::EX_GET_BOSS_RECORD);
    w.write_i32(ranking);
    w.write_i32(total_points);
    match bosses {
        None => {
            for _ in 0..4 {
                w.write_i32(0);
            }
        }
        Some(list) => {
            w.write_i32(list.len() as i32);
            for &(boss_id, points) in list {
                w.write_i32(boss_id);
                w.write_i32(points);
                w.write_i32(0);
            }
        }
    }
    w.into_bytes()
}

fn ex(opcode: i16) -> PacketWriter {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcode);
    w
}

/// Asks a player whether they accept a duel (0xFE 0x4B).
pub fn ex_duel_ask_start(requestor_name: &str, party_duel: i32) -> Vec<u8> {
    let mut w = ex(opcodes::EX_DUEL_ASK_START);
    w.write_string(requestor_name);
    w.write_i32(party_duel);
    w.into_bytes()
}

/// The countdown of the duel is over (0xFE 0x4C).
pub fn ex_duel_ready(party_duel: i32) -> Vec<u8> {
    let mut w = ex(opcodes::EX_DUEL_READY);
    w.write_i32(party_duel);
    w.into_bytes()
}

/// The duel starts (0xFE 0x4D).
pub fn ex_duel_start(party_duel: i32) -> Vec<u8> {
    let mut w = ex(opcodes::EX_DUEL_START);
    w.write_i32(party_duel);
    w.into_bytes()
}

/// The duel is over (0xFE 0x4E).
pub fn ex_duel_end(party_duel: i32) -> Vec<u8> {
    let mut w = ex(opcodes::EX_DUEL_END);
    w.write_i32(party_duel);
    w.into_bytes()
}

/// The HP, MP and CP of an opponent in the duel (0xFE 0x4F).
#[allow(clippy::too_many_arguments)]
pub fn ex_duel_update_user_info(
    name: &str,
    object_id: i32,
    class_id: i32,
    cur_hp: i32,
    max_hp: i32,
    cur_mp: i32,
    max_mp: i32,
    cur_cp: i32,
    max_cp: i32,
    level: i32,
) -> Vec<u8> {
    let mut w = ex(opcodes::EX_DUEL_UPDATE_USER_INFO);
    w.write_string(name);
    w.write_i32(object_id);
    w.write_i32(class_id);
    w.write_i32(level);
    w.write_i32(cur_hp);
    w.write_i32(max_hp);
    w.write_i32(cur_mp);
    w.write_i32(max_mp);
    w.write_i32(cur_cp);
    w.write_i32(max_cp);
    w.into_bytes()
}
