//! The buffs of the Newbie Helpers and Newbie Guides, and the Blessing of
//! Protection of the gatekeepers (aCis `NewbieHelper` and `newbieBuffs.xml`).

use crate::game_loop::helpers::{class_level, send_npc_html};
use crate::game_loop::net::broadcast;
use crate::game_loop::skills::effects::apply_skill_effects;
use crate::game_loop::skills::skill_by_id;
use crate::game_loop::space::position::maybe_position;
use crate::model::{Player, player_class};
use crate::network::server_packets;
use crate::world::World;
use std::ops::RangeInclusive;
use tracing::warn;

struct NewbieBuff {
    skill_id: i32,
    levels: RangeInclusive<i32>,
}

const fn buff(skill_id: i32, first_level: i32, last_level: i32) -> NewbieBuff {
    NewbieBuff {
        skill_id,
        levels: first_level..=last_level,
    }
}

const FIGHTER_BUFFS: &[NewbieBuff] = &[
    buff(4322, 8, 24),  // Wind Walk
    buff(4323, 11, 23), // Shield
    buff(4324, 12, 22), // Bless the Body
    buff(4325, 13, 21), // Vampiric Rage
    buff(4326, 14, 20), // Regeneration
    buff(4327, 15, 19), // Haste
    buff(4338, 16, 19), // Life Cubic
];
const MAGE_BUFFS: &[NewbieBuff] = &[
    buff(4322, 8, 24),  // Wind Walk
    buff(4323, 11, 23), // Shield
    buff(4328, 12, 22), // Bless the Soul
    buff(4329, 13, 21), // Acumen
    buff(4330, 14, 20), // Concentration
    buff(4331, 15, 19), // Empower
    buff(4338, 16, 19), // Life Cubic
];
const LOWEST_BUFF_LEVEL: i32 = 8;
const HIGHEST_NEWBIE_LEVEL: i32 = 25;

const ORC_MYSTIC: i32 = 49;
const ORC_SHAMAN: i32 = 50;

const BLESSING_OF_PROTECTION: (i32, i32) = (5182, 1);

/// `bypasshandlers/SupportBlessing.useBypass`: Blessing of Protection, gated on
/// level ≤ 39 and not-yet-2nd-class.
pub(crate) fn give_blessing(world: &mut World, client_id: u32, object_id: i32, npc_object_id: i32) {
    let Some(player) = world.objects.get_component::<Player>(&object_id) else {
        return;
    };
    let level = player.level;
    let class_id = player.class_id;
    if level > 39 || class_level(world, class_id) >= 2 {
        send_default_html(
            world,
            client_id,
            npc_object_id,
            "SupportBlessingHighLevel.htm",
        );
        return;
    }
    cast_from_npc(world, npc_object_id, object_id, BLESSING_OF_PROTECTION);
}

/// Casts the buffs of the player's level on a character of level 8 to 25 that
/// has not done the second class change.
pub(crate) fn support_magic(world: &mut World, client_id: u32, object_id: i32, npc_object_id: i32) {
    let Some(player) = world.objects.get_component::<Player>(&object_id) else {
        return;
    };
    if player.cursed_weapon_equipped_id != 0 {
        return;
    }
    let level = player.level;
    let class_id = player.class_id;
    if level < LOWEST_BUFF_LEVEL {
        send_default_html(world, client_id, npc_object_id, "SupportMagicLowLevel.htm");
        return;
    }
    if level > HIGHEST_NEWBIE_LEVEL || class_level(world, class_id) > 1 {
        send_default_html(world, client_id, npc_object_id, "SupportMagicNovice.htm");
        return;
    }
    // Orc mystics fight hand to hand at these levels, so they get the fighter buffs.
    let gets_mage_buffs =
        player_class::is_mage(class_id) && !matches!(class_id, ORC_MYSTIC | ORC_SHAMAN);
    let buffs = if gets_mage_buffs {
        MAGE_BUFFS
    } else {
        FIGHTER_BUFFS
    };
    for buff in buffs.iter().filter(|buff| buff.levels.contains(&level)) {
        cast_from_npc(world, npc_object_id, object_id, (buff.skill_id, 1));
    }
}

/// Java `npc.setTarget(target); SkillCaster.triggerCast(npc, target, skill)`:
/// broadcast the NPC's cast animation, then apply the skill's effects on the
/// target (no cast bar, no MP cost — the trigger-cast path).
pub(crate) fn cast_from_npc(
    world: &mut World,
    npc_object_id: i32,
    target_oid: i32,
    (skill_id, skill_level): (i32, i32),
) {
    let Some(skill) = skill_by_id(world, skill_id, skill_level) else {
        warn!("SupportMagic: skill {skill_id}/{skill_level} missing from skill data.");
        return;
    };
    // Animation: MagicSkillUse from the NPC onto the target (Java's
    // `broadcastPacket(new MagicSkillUse(...))` inside triggerCast).
    let npc_pos = maybe_position(world, npc_object_id);
    let target_pos = maybe_position(world, target_oid);
    if let (Some(np), Some(tp)) = (npc_pos, target_pos) {
        let pkt = server_packets::magic_skill_use_raw(
            (npc_object_id, np.x, np.y, np.z),
            (target_oid, tp.x, tp.y, tp.z),
            skill_id,
            skill_level,
            skill.hit_time,
        );
        broadcast::broadcast_including_self(world, target_oid, &pkt);
    }
    apply_skill_effects(world, npc_object_id, target_oid, &skill);
}

/// Serve a `data/html/default/<file>` window through the clicked NPC (Java
/// `npc.showChatWindow(player, "data/html/default/...")`).
fn send_default_html(world: &World, client_id: u32, npc_object_id: i32, file: &str) {
    let html = crate::data::htm_cache::read_htm_for_client(
        world,
        client_id,
        format!("{}data/html/default/{file}", world.data.root),
    )
    .unwrap_or_else(|| "<html><body>My Text is missing:<br></body></html>".to_string())
    .replace("%objectId%", &npc_object_id.to_string());
    send_npc_html(world, client_id, npc_object_id, &html);
}
