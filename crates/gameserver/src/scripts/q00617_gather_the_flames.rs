//! Quest 617: Gather the Flames.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const HILDA: i32 = 31271;
const VULCAN: i32 = 31539;
const ROONEY: i32 = 32049;
// Items
const TORCH: i32 = 7264;
const MIN_LEVEL: i32 = 74;
/// Recipes: a random one from Vulcan for 1000 torches, a chosen one from
/// Rooney for 1200.
const REWARD: [i32; 10] = [6881, 6883, 6885, 6887, 6891, 6893, 6895, 6897, 6899, 7580];
/// Monster and its torch chance of 1,000,000.
const CHANCES: [(i32, i32); 26] = [
    (21381, 510_000),
    (21653, 510_000),
    (21387, 530_000),
    (21655, 530_000),
    (21390, 560_000),
    (21656, 690_000),
    (21389, 550_000),
    (21388, 530_000),
    (21383, 510_000),
    (21392, 560_000),
    (21382, 600_000),
    (21654, 520_000),
    (21384, 640_000),
    (21394, 510_000),
    (21395, 560_000),
    (21385, 520_000),
    (21391, 550_000),
    (21393, 580_000),
    (21657, 570_000),
    (21386, 520_000),
    (21652, 490_000),
    (21378, 490_000),
    (21376, 480_000),
    (21377, 480_000),
    (21379, 590_000),
    (21380, 490_000),
];
const KILL_NPCS: [i32; 26] = {
    let mut ids = [0; 26];
    let mut i = 0;
    while i < CHANCES.len() {
        ids[i] = CHANCES[i].0;
        i += 1;
    }
    ids
};

pub struct Q00617GatherTheFlames;

impl QuestScript for Q00617GatherTheFlames {
    fn id(&self) -> i32 {
        617
    }

    fn name(&self) -> &'static str {
        "Q00617_GatherTheFlames"
    }

    fn description(&self) -> &'static str {
        "Gather the Flames"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00617_GatherTheFlames"
    }

    fn start_npcs(&self) -> &[i32] {
        &[VULCAN, HILDA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[VULCAN, HILDA, ROONEY]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[TORCH]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let chosen = event.parse::<i32>().ok().filter(|id| REWARD.contains(id));
        if (event == "31539-03.htm" || event == "31271-03.htm")
            && ctx.is_created()
            && ctx.player_level() >= MIN_LEVEL
        {
            ctx.start_quest();
        } else if event == "31539-05.htm" {
            if ctx.quest_items_count(TORCH) >= 1000 {
                htmltext = "31539-07.htm".into();
                ctx.take_items(TORCH, 1000);
                let recipe = REWARD[ctx.roll(REWARD.len() as i32) as usize];
                ctx.give_items(recipe, 1);
            }
        } else if event == "31539-08.htm" && ctx.is_started() {
            ctx.take_items(TORCH, -1);
            ctx.exit_quest(true, true);
        } else if let Some(recipe) = chosen
            && ctx.is_started()
        {
            if ctx.quest_items_count(TORCH) >= 1200 {
                htmltext = "32049-03.htm".into();
                ctx.take_items(TORCH, 1200);
                ctx.give_items(recipe, 1);
            } else {
                htmltext = "32049-02.htm".into();
            }
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        let npc_id = ctx.npc_id;
        match ctx.state() {
            state::CREATED => {
                htmltext = format!(
                    "{npc_id}{}",
                    if ctx.player_level() >= MIN_LEVEL {
                        "-01.htm"
                    } else {
                        "-02.htm"
                    }
                );
            }
            state::STARTED => {
                let torches = ctx.quest_items_count(TORCH);
                match npc_id {
                    VULCAN => {
                        htmltext = if torches >= 1000 {
                            "31539-04.htm"
                        } else {
                            "31539-05.htm"
                        }
                        .into()
                    }
                    HILDA => htmltext = "31271-04.htm".into(),
                    ROONEY => {
                        htmltext = if torches >= 1200 {
                            "32049-01.htm"
                        } else {
                            "32049-02.htm"
                        }
                        .into()
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_with_state(state::STARTED) else {
            return;
        };
        let Some(&(_, chance)) = CHANCES.iter().find(|c| c.0 == ctx.npc_id) else {
            return;
        };
        if ctx.roll(1_000_000) < chance {
            ctx.retarget(member);
            ctx.give_item_randomly(TORCH, 1, 0, 1.0, true);
        }
    }
}
