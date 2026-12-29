//! Varka/Ketra alliance AI — CT_0 port of
//! `dist/game/data/scripts/ai/others/VarkaKetra.java`.
//!
//! A tribe does not aggro its allies. An ally (or an allied party member within
//! 1500) who kills one of the tribe's warriors loses a mark level and all of that
//! tribe's quests, and with them the alliance: he is an enemy until he takes the
//! alliance quest again (aCis `KetraOrcSupport.testKetraDemote`). The raid bosses
//! leave their allies alone too, but killing one costs nothing.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::components::space::Position;
use crate::model::quest::state;

const KETRA: [i32; 25] = [
    21324, 21325, 21327, 21328, 21329, 21331, 21332, 21334, 21335, 21336, 21338, 21339, 21340, 21342, 21343, 21344, 21345,
    21346, 21347, 21348, 21349, 25299, 25302, 25305, 25306,
];
const VARKA: [i32; 25] = [
    21350, 21351, 21353, 21354, 21355, 21357, 21358, 21360, 21361, 21362, 21364, 21365, 21366, 21368, 21369, 21370, 21371,
    21372, 21373, 21374, 21375, 25309, 25312, 25315, 25316,
];
const TRIBES: [i32; 50] = {
    let mut all = [0; 50];
    let mut i = 0;
    while i < 25 {
        all[i] = KETRA[i];
        all[i + 25] = VARKA[i];
        i += 1;
    }
    all
};
/// Mark of Ketra's Alliance, levels 1 to 5.
const KETRA_MARKS: [i32; 5] = [7211, 7212, 7213, 7214, 7215];
/// Mark of Varka's Alliance, levels 1 to 5.
const VARKA_MARKS: [i32; 5] = [7221, 7222, 7223, 7224, 7225];
const KETRA_QUESTS: [&str; 6] = [
    "Q00605_AllianceWithKetraOrcs",
    "Q00606_BattleAgainstVarkaSilenos",
    "Q00607_ProveYourCourageKetra",
    "Q00608_SlayTheEnemyCommanderKetra",
    "Q00609_MagicalPowerOfWaterPart1",
    "Q00610_MagicalPowerOfWaterPart2",
];
const VARKA_QUESTS: [&str; 6] = [
    "Q00611_AllianceWithVarkaSilenos",
    "Q00612_BattleAgainstKetraOrcs",
    "Q00613_ProveYourCourageVarka",
    "Q00614_SlayTheEnemyCommanderVarka",
    "Q00615_MagicalPowerOfFirePart1",
    "Q00616_MagicalPowerOfFirePart2",
];
/// The last four of each tribe are its raid bosses.
const WARRIORS_PER_TRIBE: usize = 21;
const WARRIORS: [i32; 2 * WARRIORS_PER_TRIBE] = {
    let mut all = [0; 2 * WARRIORS_PER_TRIBE];
    let mut i = 0;
    while i < WARRIORS_PER_TRIBE {
        all[i] = KETRA[i];
        all[i + WARRIORS_PER_TRIBE] = VARKA[i];
        i += 1;
    }
    all
};
const PENALTY_RANGE: f64 = 1500.0;

pub struct VarkaKetra;

/// An alliance holds while its quest (Q605, Q611) runs and has earned a mark.
pub fn is_ally(ctx: &QuestCtx, alliance_quest: &str, marks: &[i32; 5]) -> bool {
    ctx.other_quest_state(alliance_quest) == Some(state::STARTED) && ctx.has_at_least_one_quest_item(marks)
}

fn npc_id_of(ctx: &QuestCtx, npc: i32) -> i32 {
    ctx.world.objects.get_component::<crate::model::npc::Npc>(&npc).map_or(0, |n| n.npc_id)
}

fn within_2d(ctx: &QuestCtx, a: i32, b: i32, range: f64) -> bool {
    let pos = |oid| ctx.world.objects.get_component::<Position>(&oid).map(|p| (f64::from(p.x), f64::from(p.y)));
    match (pos(a), pos(b)) {
        (Some((ax, ay)), Some((bx, by))) => (ax - bx).hypot(ay - by) <= range,
        _ => false,
    }
}

/// `decreaseAlliance`: the first mark held goes, and the level below it comes
/// back (nothing below level 1).
fn decrease_alliance(ctx: &mut QuestCtx, marks: &[i32; 5]) {
    for (i, &mark) in marks.iter().enumerate() {
        if ctx.quest_items_count(mark) > 0 {
            ctx.take_items(mark, -1);
            if i > 0 {
                ctx.give_items(marks[i - 1], 1);
            }
            return;
        }
    }
}

impl QuestScript for VarkaKetra {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "VarkaKetra"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/VarkaKetra"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn kill_npcs(&self) -> &[i32] {
        &WARRIORS
    }
    fn npc_hate_npcs(&self) -> &[i32] {
        &TRIBES
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        let npc_id = npc_id_of(ctx, npc);
        let killer = ctx.player;
        for player in ctx.for_each_player_targets(true, false) {
            if !within_2d(ctx, player, npc, PENALTY_RANGE) {
                continue;
            }
            ctx.retarget(player);
            if KETRA.contains(&npc_id) && is_ally(ctx, KETRA_QUESTS[0], &KETRA_MARKS) {
                decrease_alliance(ctx, &KETRA_MARKS);
                for quest in KETRA_QUESTS {
                    ctx.exit_other_quest(quest, true);
                }
            } else if VARKA.contains(&npc_id) && is_ally(ctx, VARKA_QUESTS[0], &VARKA_MARKS) {
                decrease_alliance(ctx, &VARKA_MARKS);
                for quest in VARKA_QUESTS {
                    ctx.exit_other_quest(quest, true);
                }
            }
        }
        ctx.retarget(killer);
    }

    fn on_npc_hate(&self, ctx: &mut QuestCtx) -> bool {
        if KETRA.contains(&npc_id_of(ctx, ctx.npc)) {
            !is_ally(ctx, KETRA_QUESTS[0], &KETRA_MARKS)
        } else {
            !is_ally(ctx, VARKA_QUESTS[0], &VARKA_MARKS)
        }
    }
}
