//! Which monsters follow the shared C4 monster scripts (`warrior`, `wizard`,
//! `party_leader`, `party_private`).

use super::minions::{self, MinionOf};
use super::npc_template;
use crate::data::npc_data::NpcTemplate;
use crate::game_loop::servitor;
use crate::game_loop::seven_signs::festival;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::model::mob_group::Controllable;
use crate::model::npc::MonsterMemory;
use crate::world::World;
use commons::util::rnd;

/// Four Sepulchers and other event monsters, which have scripts of their own.
const EVENT_MONSTER_IDS: std::ops::Range<i32> = 18000..19000;
/// Minions and helpers that the script of a grand boss leads.
const GRAND_BOSS_HELPER_IDS: std::ops::Range<i32> = 29000..30000;
const SIEGE_MONSTER_IDS: std::ops::Range<i32> = 35000..36000;

const SIGHT_RANGE: i32 = 450;

fn has_own_script(template: &NpcTemplate) -> bool {
    EVENT_MONSTER_IDS.contains(&template.id)
        || GRAND_BOSS_HELPER_IDS.contains(&template.id)
        || SIEGE_MONSTER_IDS.contains(&template.id)
}

fn has_shared_script(template: &NpcTemplate) -> bool {
    template.type_name == "Monster" && !has_own_script(template)
}

/// How far a monster looks for players to attack. As in C4 and aCis the
/// `aggroRange` of the data counts only for bosses and scripted monsters.
/// Example: a Ketra Orc Footman (300) and a Giant Spider (1000) both see 450 far.
pub(super) fn sight_range(template: &NpcTemplate) -> i32 {
    if template.is_raid() {
        template.aggro_range.max(SIGHT_RANGE)
    } else if has_own_script(template) {
        template.aggro_range
    } else {
        SIGHT_RANGE
    }
}

/// False for raid bosses and their minions, for guards, siege and festival
/// monsters, for summons, and for monsters that a script or a GM controls.
pub(crate) fn is_ordinary_monster(world: &World, npc_oid: i32) -> bool {
    let Some(npc) = world
        .objects
        .get_component::<crate::model::npc::Npc>(&npc_oid)
    else {
        return false;
    };
    !npc.core_ai_disabled
        && npc_template(world, npc_oid).is_some_and(has_shared_script)
        && !minions::is_raid_minion(world, npc_oid)
        && !world.objects.has_component::<Controllable>(&npc_oid)
        && servitor::owner_of(world, npc_oid).is_none()
        && !festival::monsters::is_festival_monster(world, npc_oid)
}

/// The leader of an ordinary pack, dead or alive.
pub(crate) fn leader_of_ordinary_pack(world: &World, npc_oid: i32) -> Option<i32> {
    let &MinionOf(leader) = world.objects.get_component::<MinionOf>(&npc_oid)?;
    is_ordinary_monster(world, npc_oid).then_some(leader)
}

/// `SetAggressiveTime`: a fresh monster picks no target by sight for a few
/// seconds, 3 to 7 when the script names no time.
pub(super) fn newborn_memory(now: u64, template: &NpcTemplate) -> MonsterMemory {
    let calm_seconds = match template.ai_param_i32("SetAggressiveTime", -1) {
        0 => 0,
        seconds if seconds > 0 => seconds + rnd::get(4),
        _ => 3 + rnd::get(5),
    };
    let is_covered = has_shared_script(template);
    MonsterMemory {
        spawned_at_tick: Some(now),
        calm_until_tick: is_covered.then_some(now + calm_seconds as u64 * TICKS_PER_SECOND),
        ..MonsterMemory::default()
    }
}
