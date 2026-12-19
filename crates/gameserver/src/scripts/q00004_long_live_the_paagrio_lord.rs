//! Long live the Pa'agrio Lord! (4) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00004_LongLiveThePaagrioLord/Q00004_LongLiveThePaagrioLord.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

const NAKUSIN: i32 = 30578;
/// `NPC_GIFTS`: NPC id → the gift that NPC hands out.
const NPC_GIFTS: [(i32, i32); 6] = [
    (30585, 1542),
    (30566, 1541),
    (30562, 1543),
    (30560, 1544),
    (30559, 1545),
    (30587, 1546),
];
const ORC: i32 = 3; // Race.ORC

pub struct Q00004LongLiveThePaagrioLord;

impl QuestScript for Q00004LongLiveThePaagrioLord {
    fn id(&self) -> i32 {
        4
    }

    fn name(&self) -> &'static str {
        "Q00004_LongLiveThePaagrioLord"
    }

    fn description(&self) -> &'static str {
        "Long live the Pa'agrio Lord!"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00004_LongLiveThePaagrioLord"
    }

    fn start_npcs(&self) -> &[i32] {
        &[NAKUSIN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[30578, 30585, 30566, 30562, 30560, 30559, 30587]
    }

    fn quest_items(&self) -> &[i32] {
        &[1541, 1542, 1543, 1544, 1545, 1546]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30578-03.htm"
            && ctx.is_created()
            && ctx.player_race() == ORC
            && ctx.player_level() >= 2
        {
            ctx.start_quest();
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != ORC {
                    "30578-00.htm"
                } else if ctx.player_level() < 2 {
                    "30578-01.htm"
                } else {
                    "30578-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                let npc_id = ctx.npc_id;
                if npc_id == NAKUSIN {
                    if cond == 1 {
                        htmltext = "30578-04.htm".into();
                    } else if cond == 2 {
                        htmltext = "30578-06.htm".into();
                        ctx.give_items(4, 1);
                        for (_, item) in NPC_GIFTS {
                            ctx.take_items(item, -1);
                        }
                        ctx.exit_quest(false, true);
                    }
                } else if let Some(&(_, i)) = NPC_GIFTS.iter().find(|(n, _)| *n == npc_id) {
                    if ctx.has_quest_items(&[i]) {
                        htmltext = "30585-02.htm".into();
                    } else {
                        ctx.give_items(i, 1);
                        htmltext = "30585-01.htm".into();
                        let count: i64 = NPC_GIFTS
                            .iter()
                            .map(|&(_, item)| ctx.quest_items_count(item))
                            .sum();
                        if count == 6 {
                            ctx.set_cond(2, true);
                        } else {
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        }
                    }
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }
}
