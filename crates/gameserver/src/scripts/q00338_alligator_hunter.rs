//! Quest 338: Alligator Hunter.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const ENVERUN: i32 = 30892;
// Monster
const ALLIGATOR: i32 = 20135;
// Item
const ALLIGATOR_PELT: i32 = 4337;
const MIN_LEVEL: i32 = 40;

pub struct Q00338AlligatorHunter;

impl QuestScript for Q00338AlligatorHunter {
    fn id(&self) -> i32 {
        338
    }

    fn name(&self) -> &'static str {
        "Q00338_AlligatorHunter"
    }

    fn description(&self) -> &'static str {
        "Alligator Hunter"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00338_AlligatorHunter"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ENVERUN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ENVERUN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[ALLIGATOR]
    }

    fn quest_items(&self) -> &[i32] {
        &[ALLIGATOR_PELT]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        match event {
            "30892-02.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30892-05.htm" => {
                let pelts = ctx.quest_items_count(ALLIGATOR_PELT);
                let mut reward = pelts * 60;
                if pelts >= 10 {
                    reward += 3430;
                }
                ctx.take_items(ALLIGATOR_PELT, -1);
                ctx.give_adena(reward, true);
            }
            "30892-08.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30892-00.htm"
                } else {
                    "30892-01.htm"
                }
                .into();
            }
            state::STARTED => {
                htmltext = if ctx.has_quest_items(&[ALLIGATOR_PELT]) {
                    "30892-03.htm"
                } else {
                    "30892-04.htm"
                }
                .into();
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_cond(1) else {
            return;
        };
        ctx.retarget(member);
        ctx.give_items(ALLIGATOR_PELT, 1);
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}
