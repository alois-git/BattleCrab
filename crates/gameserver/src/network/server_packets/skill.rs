//! Skill-cast packets: magic-skill use/launch/cancel, the cast gauge, and the
//! reuse cooldown list.

use commons::network::PacketWriter;

use super::opcodes;
use crate::model::Player;

/// A creature starts to cast a skill (0x48). `hit_time` is the cast time that the client
/// shows. If a creature casts on itself, it is also the target. The flag for a critical hit
/// is always 0.
#[allow(clippy::too_many_arguments)]
pub fn magic_skill_use(
    caster: &Player,
    caster_pos: &crate::model::components::space::Position,
    target: (i32, i32, i32, i32), // (object_id, x, y, z) — player or NPC
    skill_id: i32,
    skill_level: i32,
    hit_time: i32,
    reuse_delay: i32,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::MAGIC_SKILL_USE);
    w.write_i32(caster.object_id);
    w.write_i32(target.0);
    w.write_i32(skill_id);
    w.write_i32(skill_level);
    w.write_i32(hit_time);
    w.write_i32(reuse_delay);
    w.write_i32(caster_pos.x);
    w.write_i32(caster_pos.y);
    w.write_i32(caster_pos.z);
    w.write_i32(0); // not critical
    w.write_i32(target.1);
    w.write_i32(target.2);
    w.write_i32(target.3);
    w.into_bytes()
}

/// The skill is released after the cast (0x76), with all its targets.
pub fn magic_skill_launched(
    caster_object_id: i32,
    skill_id: i32,
    skill_level: i32,
    targets: &[i32],
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::MAGIC_SKILL_LAUNCHED);
    w.write_i32(caster_object_id);
    w.write_i32(skill_id);
    w.write_i32(skill_level);
    w.write_i32(targets.len() as i32);
    for &t in targets {
        w.write_i32(t);
    }
    w.into_bytes()
}

/// Stops the animation of a cast that was cancelled (0x49).
pub fn magic_skill_canceld(object_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::MAGIC_SKILL_CANCELD);
    w.write_i32(object_id);
    w.into_bytes()
}

/// Shows the bar for a cast (0x6D). `color` is 0 blue, 1 red, 2 cyan or 3 green. The object
/// id is not sent.
pub fn setup_gauge(object_id: i32, color: i32, time_ms: i32) -> Vec<u8> {
    setup_gauge_range(object_id, color, time_ms, time_ms)
}

/// A bar that does not start full, such as the food of a mount. Color 3 is green.
pub fn setup_gauge_range(_object_id: i32, color: i32, current_ms: i32, max_ms: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SETUP_GAUGE);
    w.write_i32(color);
    w.write_i32(current_ms);
    w.write_i32(max_ms);
    w.into_bytes()
}

/// The small icon of a potion above the HP bar (0xF4): skill, level and remaining seconds.
/// If all are 0, it disappears.
pub fn short_buff_status_update(skill_id: i32, skill_level: i32, remaining_secs: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SHORT_BUFF_STATUS_UPDATE);
    w.write_i32(skill_id);
    w.write_i32(skill_level);
    w.write_i32(remaining_secs);
    w.into_bytes()
}

/// All skills that cannot be used again yet (0xC1): the skill, its level, the whole reuse
/// time and the remaining time, both in seconds. The remaining time is at least 1. Sent
/// when entering the world and when the client asks for it.
pub fn skill_cool_time(
    reuses: &crate::model::components::skills::Reuses,
    now_tick: u64,
) -> Vec<u8> {
    let entries: Vec<(i32, i32, i32, i32)> = reuses
        .0
        .iter()
        .filter_map(|(&reuse_key, r)| {
            let remaining_ticks = r.until_tick.checked_sub(now_tick)?;
            if remaining_ticks == 0 {
                return None;
            }
            let remaining_ms = (remaining_ticks * 100) as i32;
            let total_ms = if r.total_ms > 0 {
                r.total_ms
            } else {
                remaining_ms
            };
            Some((
                reuse_key,
                r.skill_level,
                total_ms / 1000,
                (remaining_ms / 1000).max(1),
            ))
        })
        .collect();
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SKILL_COOL_TIME);
    w.write_i32(entries.len() as i32);
    for (skill_id, level, total_secs, remaining_secs) in entries {
        w.write_i32(skill_id);
        w.write_i32(level);
        w.write_i32(total_secs);
        w.write_i32(remaining_secs);
    }
    w.into_bytes()
}

/// A skill was learned (0x8E). It has no content.
pub fn acquire_skill_done() -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::ACQUIRE_SKILL_DONE);
    w.into_bytes()
}

/// What learning a skill costs (0x8B): SP and items. For a clan skill, `sp_cost` is the
/// clan reputation. Each item is written as 99, item id, count and 50.
pub fn acquire_skill_info(
    skill_id: i32,
    skill_level: i32,
    sp_cost: i32,
    type_id: i32,
    required_items: &[(i32, i64)],
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::ACQUIRE_SKILL_INFO);
    w.write_i32(skill_id);
    w.write_i32(skill_level);
    w.write_i32(sp_cost);
    w.write_i32(type_id);
    w.write_i32(required_items.len() as i32);
    for &(item_id, count) in required_items {
        w.write_i32(99);
        w.write_i32(item_id);
        w.write_i32(count.clamp(0, i64::from(i32::MAX)) as i32);
        w.write_i32(50);
    }
    w.into_bytes()
}

/// One row of [`ex_enchant_skill_list`]: skill id, the enchant level it would
/// reach, and that step's SP and XP price.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnchantSkillOffer {
    pub skill_id: i32,
    pub next_level: i32,
    pub sp: i32,
    pub exp: i32,
}

/// The skills that can be enchanted (0xFE 0x17), each with its next level and the cost in
/// SP and XP.
pub fn ex_enchant_skill_list(offers: &[EnchantSkillOffer]) -> Vec<u8> {
    let mut w = super::ex(opcodes::EX_ENCHANT_SKILL_LIST);
    w.write_i32(offers.len() as i32);
    for o in offers {
        w.write_i32(o.skill_id);
        w.write_i32(o.next_level);
        w.write_i32(o.sp);
        w.write_i64(o.exp as i64);
    }
    w.into_bytes()
}

/// The details of one enchant step (0xFE 0x18): skill, level, SP, XP, the chance, and the
/// items it costs. Only the first step of a route costs one, a Giant's Codex (6622).
pub fn ex_enchant_skill_info(
    skill_id: i32,
    level: i32,
    sp: i32,
    exp: i32,
    rate: i32,
    requirements: &[(i32, i32, i32, i32)],
) -> Vec<u8> {
    let mut w = super::ex(opcodes::EX_ENCHANT_SKILL_INFO);
    w.write_i32(skill_id);
    w.write_i32(level);
    w.write_i32(sp);
    w.write_i64(exp as i64);
    w.write_i32(rate);
    w.write_i32(requirements.len() as i32);
    for &(kind, item_id, count, unk) in requirements {
        w.write_i32(kind);
        w.write_i32(item_id);
        w.write_i32(count);
        w.write_i32(unk);
    }
    w.into_bytes()
}
