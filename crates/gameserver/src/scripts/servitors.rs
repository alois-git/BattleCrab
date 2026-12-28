//! `ai/others/Servitors/Servitors`: a servitor killed by its opponent in the
//! Test of the Summoner (quest 230) costs its master the duel's crystals.

use crate::game_loop::npc::npc_id_of;
use crate::game_loop::quests::QuestCtx;
use crate::game_loop::servitor;
use crate::geo::distance;
use crate::scripts::q00230_test_of_the_summoner;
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

pub(crate) fn on_killed(world: &mut World, servitor: i32, killer: i32) {
    if !npc_id_of(world, servitor).is_some_and(|id| SERVITORS.contains(&id)) {
        return;
    }
    let Some(opponent_npc_id) = npc_id_of(world, killer) else {
        return;
    };
    if !distance::within_3d_collision(world, killer, servitor, KILLER_RANGE) {
        return;
    }
    let Some(master) = servitor::owner_of(world, servitor) else {
        return;
    };
    if let Some(mut ctx) = QuestCtx::for_player(world, master, TEST_OF_THE_SUMMONER) {
        q00230_test_of_the_summoner::on_servitor_killed(&mut ctx, opponent_npc_id);
    }
}
