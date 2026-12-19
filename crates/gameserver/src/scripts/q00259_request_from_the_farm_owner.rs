//! Rancher's Plea (259) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00259_RequestFromTheFarmOwner/Q00259_RequestFromTheFarmOwner.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const EDMOND: i32 = 30497;
const MARIUS: i32 = 30405;
// Monsters
const GIANT_SPIDER: i32 = 20103;
const TALON_SPIDER: i32 = 20106;
const BLADE_SPIDER: i32 = 20108;
// Items
const GIANT_SPIDER_SKIN: i32 = 1495;
// Rewards
const ADENA: i32 = 57;
const HEALING_POTION: i32 = 1061;
const WOODEN_ARROW: i32 = 17;
const SOULSHOT_NO_GRADE: i32 = 1835;
const SPIRITSHOT_NO_GRADE: i32 = 2509;

const INCORRECT_ITEM_COUNT: &str = "<html><body>Incorrect item count</body></html>";

pub struct Q00259RequestFromTheFarmOwner;

/// Marius' trade: 10 skins for `reward`, or the inline "Incorrect item
/// count" page.
fn trade_skins(ctx: &mut QuestCtx, event: &str, reward: i32, count: i64) -> String {
    if ctx.quest_items_count(GIANT_SPIDER_SKIN) >= 10 {
        ctx.take_items(GIANT_SPIDER_SKIN, 10);
        ctx.reward_items(reward, count);
        event.into()
    } else {
        INCORRECT_ITEM_COUNT.into()
    }
}

impl QuestScript for Q00259RequestFromTheFarmOwner {
    fn id(&self) -> i32 {
        259
    }
    fn name(&self) -> &'static str {
        "Q00259_RequestFromTheFarmOwner"
    }
    fn description(&self) -> &'static str {
        "Rancher's Plea"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00259_RequestFromTheFarmOwner"
    }
    fn start_npcs(&self) -> &[i32] {
        &[EDMOND]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[EDMOND, MARIUS]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[GIANT_SPIDER, TALON_SPIDER, BLADE_SPIDER]
    }
    fn quest_items(&self) -> &[i32] {
        &[GIANT_SPIDER_SKIN]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30497-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= 15 {
                    ctx.start_quest();
                }
            }
            "30497-06.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
                }
            }
            "30405-04.htm" => htmltext = trade_skins(ctx, event, HEALING_POTION, 2),
            "30405-05.htm" => htmltext = trade_skins(ctx, event, WOODEN_ARROW, 250),
            "30405-05a.htm" => htmltext = trade_skins(ctx, event, SOULSHOT_NO_GRADE, 60),
            "30405-05c.htm" => htmltext = trade_skins(ctx, event, SPIRITSHOT_NO_GRADE, 30),
            "30405-07.htm" => {
                if ctx.quest_items_count(GIANT_SPIDER_SKIN) >= 10 {
                    htmltext = "30405-06.htm".into();
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 15 { "30497-01.htm" } else { "30497-02.htm" }.into();
            }
            state::STARTED => {
                let count = ctx.quest_items_count(GIANT_SPIDER_SKIN);
                match ctx.npc_id {
                    EDMOND => {
                        if count == 0 {
                            htmltext = "30497-04.htm".into();
                        } else {
                            htmltext = "30497-05.htm".into();
                            ctx.take_items(GIANT_SPIDER_SKIN, -1);
                            let mut reward = count * 25;
                            if !ctx.alt_villages_rep_quest_reward() && count >= 10 {
                                reward += 250;
                            }
                            ctx.reward_items(ADENA, reward);
                        }
                    }
                    MARIUS => {
                        htmltext = if count < 10 { "30405-01.htm" } else { "30405-02.htm" }.into();
                    }
                    _ => {}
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
        ctx.give_items(GIANT_SPIDER_SKIN, 1);
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}
