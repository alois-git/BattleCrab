//! Quest 263: Orc Subjugation.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// Items
const ORC_AMULET: i32 = 1116;
const ORC_NECKLACE: i32 = 1117;

const KAYLEEN: i32 = 30346;
const MONSTERS: [i32; 4] = [20385, 20386, 20387, 20388];
const RACE_DARK_ELF: i32 = 2;

pub struct Q00263OrcSubjugation;

impl QuestScript for Q00263OrcSubjugation {
    fn id(&self) -> i32 {
        263
    }
    fn name(&self) -> &'static str {
        "Q00263_OrcSubjugation"
    }
    fn description(&self) -> &'static str {
        "Orc Subjugation"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00263_OrcSubjugation"
    }
    fn start_npcs(&self) -> &[i32] {
        &[KAYLEEN]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[KAYLEEN]
    }
    fn kill_npcs(&self) -> &[i32] {
        &MONSTERS
    }
    fn quest_items(&self) -> &[i32] {
        &[ORC_AMULET, ORC_NECKLACE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30346-03.htm"
            && ctx.is_created()
            && ctx.player_race() == RACE_DARK_ELF
            && ctx.player_level() >= 8
        {
            ctx.start_quest();
        } else if event == "30346-06.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != RACE_DARK_ELF {
                    "30346-00.htm"
                } else if ctx.player_level() < 8 {
                    "30346-01.htm"
                } else {
                    "30346-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let amulet = ctx.quest_items_count(ORC_AMULET);
                let necklace = ctx.quest_items_count(ORC_NECKLACE);
                if amulet == 0 && necklace == 0 {
                    htmltext = "30346-04.htm".into();
                } else {
                    htmltext = "30346-05.htm".into();
                    ctx.take_items(ORC_AMULET, -1);
                    ctx.take_items(ORC_NECKLACE, -1);
                    let mut reward = amulet * 20 + necklace * 30;
                    if !ctx.alt_villages_rep_quest_reward() && amulet + necklace >= 10 {
                        reward += 1100;
                    }
                    ctx.give_adena(reward, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) {
            return;
        }
        if ctx.roll_bool() {
            ctx.give_items(
                if ctx.npc_id == 20385 {
                    ORC_AMULET
                } else {
                    ORC_NECKLACE
                },
                1,
            );
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
