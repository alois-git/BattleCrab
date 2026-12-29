//! Chains of Slavery (265) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00265_BondsOfSlavery/Q00265_BondsOfSlavery.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const KRISTIN: i32 = 30357;
// Monsters
const IMP: i32 = 20004;
const IMP_ELDER: i32 = 20005;
// Item
const SHACKLE: i32 = 1368;
// Newbie Items
const RACE_DARK_ELF: i32 = 2;
const MIN_LEVEL: i32 = 6;

pub struct Q00265BondsOfSlavery;

impl QuestScript for Q00265BondsOfSlavery {
    fn id(&self) -> i32 {
        265
    }

    fn name(&self) -> &'static str {
        "Q00265_BondsOfSlavery"
    }

    fn description(&self) -> &'static str {
        "Chains of Slavery"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00265_BondsOfSlavery"
    }

    fn start_npcs(&self) -> &[i32] {
        &[KRISTIN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[KRISTIN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[IMP, IMP_ELDER]
    }

    fn quest_items(&self) -> &[i32] {
        &[SHACKLE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30357-03.htm"
            && ctx.is_created()
            && ctx.player_race() == RACE_DARK_ELF
            && ctx.player_level() >= MIN_LEVEL
        {
            ctx.start_quest();
        } else if event == "30357-06.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != RACE_DARK_ELF {
                    "30357-00.htm"
                } else if ctx.player_level() < MIN_LEVEL {
                    "30357-01.htm"
                } else {
                    "30357-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let shackles = ctx.quest_items_count(SHACKLE);
                if shackles == 0 {
                    htmltext = "30357-04.htm".into();
                } else {
                    htmltext = "30357-05.htm".into();
                    let mut reward = 12 * shackles;
                    if !ctx.alt_villages_rep_quest_reward() && shackles >= 10 {
                        reward += 500;
                    }
                    ctx.take_items(SHACKLE, -1);
                    ctx.give_adena(reward, true);
                    ctx.reward_beginner_shots(6000, 3000);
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
        let chance = if ctx.npc_id == IMP { 5 } else { 6 };
        if ctx.roll(10) < chance {
            ctx.give_items(SHACKLE, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
