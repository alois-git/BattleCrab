//! Quest 352: Help Rood Raise A New Pet!

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const ROOD: i32 = 31067;
// Monsters
const LIENRIK: i32 = 20786;
const LIENRIK_LAD: i32 = 20787;
const LIENRIK_2: i32 = 21644;
const LIENRIK_LAD_2: i32 = 21645;
// Items
const LIENRIK_EGG_1: i32 = 5860;
const LIENRIK_EGG_2: i32 = 5861;
const MIN_LEVEL: i32 = 39;

pub struct Q00352HelpRoodRaiseANewPet;

impl QuestScript for Q00352HelpRoodRaiseANewPet {
    fn id(&self) -> i32 {
        352
    }

    fn name(&self) -> &'static str {
        "Q00352_HelpRoodRaiseANewPet"
    }

    fn description(&self) -> &'static str {
        "Help Rood Raise A New Pet!"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00352_HelpRoodRaiseANewPet"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ROOD]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ROOD]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[LIENRIK, LIENRIK_LAD, LIENRIK_2, LIENRIK_LAD_2]
    }

    fn quest_items(&self) -> &[i32] {
        &[LIENRIK_EGG_1, LIENRIK_EGG_2]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "31067-04.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "31067-09.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "31067-00.htm"
                } else {
                    "31067-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let eggs1 = ctx.quest_items_count(LIENRIK_EGG_1);
                let eggs2 = ctx.quest_items_count(LIENRIK_EGG_2);
                let reward = 2000;
                if eggs1 + eggs2 == 0 {
                    htmltext = "31067-05.htm".into();
                } else if eggs2 == 0 {
                    htmltext = "31067-06.htm".into();
                    ctx.take_items(LIENRIK_EGG_1, -1);
                    ctx.give_adena(reward + eggs1 * 34, true);
                } else if eggs1 == 0 {
                    htmltext = "31067-08.htm".into();
                    ctx.take_items(LIENRIK_EGG_2, -1);
                    ctx.give_adena(reward + eggs2 * 1025, true);
                } else {
                    htmltext = "31067-08.htm".into();
                    ctx.take_items(LIENRIK_EGG_1, -1);
                    ctx.take_items(LIENRIK_EGG_2, -1);
                    ctx.give_adena(reward + eggs1 * 34 + eggs2 * 1025 + 2000, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        let random = ctx.roll(100);
        let chance = if matches!(ctx.npc_id, LIENRIK | LIENRIK_2) {
            44
        } else {
            58
        };
        if random < chance {
            ctx.give_items(LIENRIK_EGG_1, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        } else if random < chance + 4 {
            ctx.give_items(LIENRIK_EGG_2, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
