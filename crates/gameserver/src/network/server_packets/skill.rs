//! Skill-cast packets: magic-skill use/launch/cancel, the cast gauge, and the
//! reuse cooldown list.

use commons::network::PacketWriter;

use super::opcodes;
use crate::model::Player;

/// Port of `serverpackets/MagicSkillUse`. Interlude layout: caster, target,
/// skill id/level, `hit_time` (the client-displayed cast time), reuse delay,
/// caster x/y/z, the critical flag (`int 0`; CT_0's `critical` ctor argument
/// is never set by any caller, so the `int 1 + short 0` form is not needed),
/// target x/y/z. Self-casts pass the caster as `target`.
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

/// Port of `serverpackets/MagicSkillLaunched`: the launch flourish, broadcast
/// with the resolved target list (`SkillCaster._targets`).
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

/// Port of `serverpackets/MagicSkillCanceled` — stops the cast animation
/// client-side. Broadcast (self included) by `stopCasting(aborted == true)`;
/// never sent on a quiet stop (finish-phase failures, natural end).
pub fn magic_skill_canceld(object_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::MAGIC_SKILL_CANCELD);
    w.write_i32(object_id);
    w.into_bytes()
}

/// Port of `serverpackets/SetupGauge` (the cast-bar packet). `color`: 0 =
/// blue, 1 = red, 2 = cyan, 3 = green. Like Java's constructor this takes the
/// owner's object id, but the Interlude layout does not put it on the wire:
/// color, current time, max time.
pub fn setup_gauge(object_id: i32, color: i32, time_ms: i32) -> Vec<u8> {
    setup_gauge_range(object_id, color, time_ms, time_ms)
}

/// `SetupGauge(objectId, color, currentTime, maxTime)` — the four-argument form,
/// for a bar that starts part-full (the mount's feed gauge, `color` 3 = green).
pub fn setup_gauge_range(_object_id: i32, color: i32, current_ms: i32, max_ms: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SETUP_GAUGE);
    w.write_i32(color);
    w.write_i32(current_ms);
    w.write_i32(max_ms);
    w.into_bytes()
}

/// Port of `serverpackets/SkillCoolTime`: every skill still on reuse
/// (`Player.reuses` entries with time remaining). Per entry: skill id, level,
/// total reuse in seconds (`reuse > 0 ? reuse : remaining`), remaining
/// seconds floored at 1. The id written is the map key. Sent on enter-world
/// and on `RequestSkillCoolTime`.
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

/// Port of `serverpackets/AcquireSkillDone` — no body.
pub fn acquire_skill_done() -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::ACQUIRE_SKILL_DONE);
    w.into_bytes()
}

/// Port of `serverpackets/AcquireSkillInfo` — the cost detail the client asks
/// for (`RequestAcquireSkillInfo`) before confirming a learn. Interlude
/// layout: id, level, spCost (int), `AcquireSkillType` ordinal, then the
/// required items, each written as Java's `Req(99, itemId, count, 50)`:
/// type, itemId, count (long), unk. For pledge skills `sp_cost` is the
/// clan-reputation price.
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
        w.write_i64(count);
        w.write_i32(50);
    }
    w.into_bytes()
}
