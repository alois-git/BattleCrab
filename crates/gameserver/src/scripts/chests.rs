//! Treasure chests — CT_0 port of `dist/game/data/scripts/ai/others/Chests.java`.
//!
//! A real box (18265–18298) blows up the first time it is hit or a skill is
//! cast on it, except an unlock (`DOOR_TREASURE`) skill, and vanishes once
//! the blast is cast. The other chest ids are mimics, which this script
//! leaves to the monster AI.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::skill::target::TargetType;

const TREASURE_CHESTS: [i32; 62] = [
    18265, 18266, 18267, 18268, 18269, 18270, 18271, 18272, 18273, 18274, 18275, 18276, 18277, 18278, 18279, 18280, 18281,
    18282, 18283, 18284, 18285, 18286, 18287, 18288, 18289, 18290, 18291, 18292, 18293, 18294, 18295, 18296, 18297, 18298,
    21671, 21694, 21717, 21740, 21763, 21786, 21801, 21802, 21803, 21804, 21805, 21806, 21807, 21808, 21809, 21810, 21811,
    21812, 21813, 21814, 21815, 21816, 21817, 21818, 21819, 21820, 21821, 21822,
];
/// `Chest.BOXES`: the ids that are real boxes.
const FIRST_BOX: i32 = 18265;
const LAST_BOX: i32 = 18298;
const TREASURE_BOMB: i32 = 4143;
const INTERACTED: &str = "interacted";

pub struct Chests;

fn is_box(ctx: &QuestCtx) -> bool {
    let is_chest = crate::game_loop::npc::is_chest(ctx.world, ctx.npc);
    is_chest && (FIRST_BOX..=LAST_BOX).contains(&ctx.npc_id)
}

/// `chest.setInteracted(); chest.treasureBomb()` on the first touch: the box
/// casts Treasure Bomb at level `level / 10`, kept within 1..=10.
fn first_touch(ctx: &mut QuestCtx) {
    if !is_box(ctx) || ctx.npc_var_int(INTERACTED) != 0 {
        return;
    }
    ctx.set_npc_var_int(INTERACTED, 1);
    let level = (ctx.npc_level() as f32 / 10.0).round().clamp(1.0, 10.0) as i32;
    let npc = ctx.npc;
    ctx.npc_cast(npc, npc, TREASURE_BOMB, level);
}

impl QuestScript for Chests {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Chests"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/Chests"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn attack_npcs(&self) -> &[i32] {
        &TREASURE_CHESTS
    }
    fn skill_see_npcs(&self) -> &[i32] {
        &TREASURE_CHESTS
    }
    fn spell_finished_npcs(&self) -> &[i32] {
        &TREASURE_CHESTS
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_skill_see(&self, ctx: &mut QuestCtx, skill_id: i32) {
        if !ctx.skill_see_targeted() {
            return;
        }
        let unlocks = crate::game_loop::skills::skill_by_id(ctx.world, skill_id, 1)
            .is_some_and(|s| s.target_type == TargetType::DoorTreasure);
        if !unlocks {
            first_touch(ctx);
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        first_touch(ctx);
    }

    fn on_spell_finished(&self, ctx: &mut QuestCtx, _skill_id: i32) {
        if is_box(ctx) {
            ctx.delete_npc();
        }
    }
}
