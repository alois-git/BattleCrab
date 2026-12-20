//! Hunting for Wild Beasts (341) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00341_HuntingForWildBeasts/Q00341_HuntingForWildBeasts.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const PANO: i32 = 30078;
// Monsters
const RED_BEAR: i32 = 20021;
const DION_GRIZZLY: i32 = 20203;
const BROWN_BEAR: i32 = 20310;
const GRIZZLY_BEAR: i32 = 20335;
// Item
const BEAR_SKIN: i32 = 4259;
const MIN_LEVEL: i32 = 20;

/// Drop chances, of 1,000,000.
fn chance(npc_id: i32) -> i32 {
    match npc_id {
        DION_GRIZZLY => 900_000,
        GRIZZLY_BEAR => 700_000,
        _ => 500_000,
    }
}

pub struct Q00341HuntingForWildBeasts;

impl QuestScript for Q00341HuntingForWildBeasts {
    fn id(&self) -> i32 {
        341
    }

    fn name(&self) -> &'static str {
        "Q00341_HuntingForWildBeasts"
    }

    fn description(&self) -> &'static str {
        "Hunting for Wild Beasts"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00341_HuntingForWildBeasts"
    }

    fn start_npcs(&self) -> &[i32] {
        &[PANO]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[PANO]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[RED_BEAR, DION_GRIZZLY, BROWN_BEAR, GRIZZLY_BEAR]
    }

    fn quest_items(&self) -> &[i32] {
        &[BEAR_SKIN]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.has_qs() && event == "30078-02.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL { "30078-00.htm" } else { "30078-01.htm" }.into();
            }
            state::STARTED => {
                if ctx.quest_items_count(BEAR_SKIN) < 20 {
                    htmltext = "30078-03.htm".into();
                } else {
                    htmltext = "30078-04.htm".into();
                    ctx.take_items(BEAR_SKIN, -1);
                    ctx.give_adena(3710, true);
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_cond(1) else {
            return;
        };
        let chance = chance(ctx.npc_id);
        ctx.retarget(member);
        if ctx.quest_items_count(BEAR_SKIN) < 20 && ctx.roll(1_000_000) < chance {
            ctx.give_items(BEAR_SKIN, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
