//! `ai/others/Servitors/Servitors`: a servitor killed by its opponent in the
//! Test of the Summoner (quest 230) costs its master the duel's crystals.

use crate::game_loop::npc::npc_id_of;
use crate::game_loop::quests::{QuestCtx, QuestSound};
use crate::game_loop::{helpers, servitor};
use crate::geo::distance;
use crate::world::World;

const TEST_OF_THE_SUMMONER: &str = "Q00230_TestOfTheSummoner";
const KILLER_RANGE: f64 = 1500.0;

const SERVITORS: [i32; 24] = [
    14111, 14112, 14113, 14114, // Kat the Cat
    14159, 14160, 14161, 14162, // Mew the Cat
    14295, 14296, 14297, 14298, // Boxer the Unicorn
    14343, 14344, 14345, 14346, // Mirage the Unicorn
    14479, 14480, 14481, 14482, // Shadow
    14527, 14528, 14529, 14530, // Silhouette
];

/// The crystal of starting of each opponent's duel. The crystals of progress
/// and of defeat are 1 and 3 above it.
///
/// CT_0 bug, kept: the quest pairs the opponents and the crystals differently.
fn starting_crystal_of(opponent: i32) -> Option<i32> {
    Some(match opponent {
        27102 => 3360, // Pako the Cat
        27103 => 3370, // Unicorn Racer
        27104 => 3380, // Shadow Turen
        27105 => 3365, // Mimi the Cat
        27106 => 3375, // Unicorn Phantasm
        27107 => 3385, // Silhouette Tilfo
        _ => return None,
    })
}

/// CT_0 bug, kept: the master loses only while holding this crystal, whatever
/// duel is being fought.
const CRYSTAL_OF_INPROGRESS_3RD: i32 = 3371;

pub(crate) fn on_killed(world: &mut World, servitor: i32, killer: i32) {
    if !npc_id_of(world, servitor).is_some_and(|id| SERVITORS.contains(&id)) {
        return;
    }
    let Some(starting) = npc_id_of(world, killer).and_then(starting_crystal_of) else {
        return;
    };
    if !distance::within_3d_collision(world, killer, servitor, KILLER_RANGE) {
        return;
    }
    let Some(master) = servitor::owner_of(world, servitor) else {
        return;
    };
    let Some(client_id) = helpers::client_for_player(world, master) else {
        return;
    };
    let Some(quest) = world.quests.by_name(TEST_OF_THE_SUMMONER) else {
        return;
    };
    let (in_progress, defeat) = (starting + 1, starting + 3);
    let mut ctx = QuestCtx::new(world, client_id, master, killer, quest);
    if !ctx.has_qs() || ctx.quest_items_count(CRYSTAL_OF_INPROGRESS_3RD) == 0 {
        return;
    }
    ctx.give_items(defeat, 1);
    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    ctx.take_items(in_progress, -1);
    ctx.take_items(starting, -1);
}
