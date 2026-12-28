//! Which monsters follow the shared C4 monster scripts (`warrior`, `wizard`,
//! `party_leader`, `party_private`).

use super::minions;
use super::npc_template;
use crate::data::npc_data::NpcTemplate;
use crate::game_loop::servitor;
use crate::game_loop::seven_signs::festival;
use crate::model::mob_group::Controllable;
use crate::world::World;

/// Four Sepulchers and other event monsters, which have scripts of their own.
const EVENT_MONSTER_IDS: std::ops::Range<i32> = 18000..19000;
/// Minions and helpers that the script of a grand boss leads.
const GRAND_BOSS_HELPER_IDS: std::ops::Range<i32> = 29000..30000;
const SIEGE_MONSTER_IDS: std::ops::Range<i32> = 35000..36000;

fn has_shared_script(template: &NpcTemplate) -> bool {
    template.type_name == "Monster"
        && !EVENT_MONSTER_IDS.contains(&template.id)
        && !GRAND_BOSS_HELPER_IDS.contains(&template.id)
        && !SIEGE_MONSTER_IDS.contains(&template.id)
}

/// False for raid bosses and their minions, for guards, siege and festival
/// monsters, for summons, and for monsters that a script or a GM controls.
pub(crate) fn is_ordinary_monster(world: &World, npc_oid: i32) -> bool {
    let Some(npc) = world.objects.get_component::<crate::model::npc::Npc>(&npc_oid) else {
        return false;
    };
    !npc.core_ai_disabled
        && npc_template(world, npc_oid).is_some_and(has_shared_script)
        && !minions::is_raid_minion(world, npc_oid)
        && !world.objects.has_component::<Controllable>(&npc_oid)
        && servitor::owner_of(world, npc_oid).is_none()
        && !festival::monsters::is_festival_monster(world, npc_oid)
}
