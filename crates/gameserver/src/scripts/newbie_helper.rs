//! Newbie Helper AI — CT_0 port of
//! `dist/game/data/scripts/ai/others/NewbieHelper/NewbieHelper.java`.
//!
//! The five starter-village Newbie Guides (30598–30602). Their chat window
//! is the default `html/default/<id>.htm` menu; the first talk after the
//! tutorial's grand master (Q255 `Ex` 4) also hands out the second batch of
//! newbie shots, 12 Newbie Travel Tokens and 2 scrolls, once per character.
//! `Script NewbieHelper advice` opens the advice page for the guide's own
//! race while the player is a level 20 or lower first-class character.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;
use crate::scripts::tutorial::QUEST_NAME as TUTORIAL;

const NEWBIE_GUIDES: [i32; 5] = [30598, 30599, 30600, 30601, 30602];

// Items
const SOULSHOT_NOVICE: i32 = 5789;
const SPIRITSHOT_NOVICE: i32 = 5790;
const TOKEN: i32 = 8542;
const SCROLL: i32 = 8594;
/// Of 100; 0 disables the scrolls (old C6 had 50).
const SCROLL_REWARD_CHANCE: i32 = 100;
const ORC_MYSTIC: i32 = 49;
const MAX_REWARD_LEVEL: i32 = 18;
const MAX_ADVICE_LEVEL: i32 = 20;

pub struct NewbieHelper;

impl QuestScript for NewbieHelper {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "NewbieHelper"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/NewbieHelper"
    }
    fn start_npcs(&self) -> &[i32] {
        &NEWBIE_GUIDES
    }
    fn talk_npcs(&self) -> &[i32] {
        &NEWBIE_GUIDES
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &NEWBIE_GUIDES
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        if !ctx.world.cfg.character.disable_tutorial {
            ctx.ensure_qs();
            if !ctx.is_completed() && ctx.player_level() < MAX_REWARD_LEVEL && ctx.other_quest_int(TUTORIAL, "Ex") == 4 {
                let mystic = ctx.is_mage_class() && ctx.player_class_id() != ORC_MYSTIC;
                ctx.play_tutorial_voice(if mystic { "tutorial_voice_027" } else { "tutorial_voice_026" });
                if mystic {
                    ctx.give_items(SPIRITSHOT_NOVICE, 100);
                } else {
                    ctx.give_items(SOULSHOT_NOVICE, 200);
                }
                ctx.give_items(TOKEN, 12);
                if ctx.roll(100) < SCROLL_REWARD_CHANCE {
                    ctx.give_items(SCROLL, 2);
                }
                ctx.set_state(state::COMPLETED);
            }
        }
        ctx.show_npc_chat_window();
        None
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if event != "advice" || ctx.npc == 0 {
            return None;
        }
        let npc_id = ctx.npc_id;
        if ctx.npc_race() != Some(ctx.player_race()) {
            return Some(format!("{npc_id}-003.htm"));
        }
        if ctx.player_level() > MAX_ADVICE_LEVEL || ctx.player_class_level() != 0 {
            return Some(format!("{npc_id}-002.htm"));
        }
        // `html/default/<id>-1.htm`, the guide's advice page.
        ctx.show_npc_chat_page(1);
        None
    }
}
