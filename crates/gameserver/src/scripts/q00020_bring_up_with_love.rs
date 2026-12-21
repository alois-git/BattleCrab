//! Bring Up With Love (20) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00020_BringUpWithLove/Q00020_BringUpWithLove.java`.
//!
//! The Jewel of Innocence (and cond 2) comes from taming a beast:
//! `ai/areas/BeastFarm/FeedableBeasts.java` gives it (5 %) to a feeder who
//! has this quest; `Tunatun.java` also hands his whip to anyone holding it.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;
use crate::world::World;

// NPC
const TUNATUN: i32 = 31537;
// Item
const JEWEL_OF_INNOCENCE: i32 = 7185;

/// Taming a beast may give the jewel to a player who has the quest.
pub(crate) fn on_beast_tamed(world: &mut World, player: i32) {
    let Some(mut ctx) = QuestCtx::for_player(world, player, Q00020BringUpWithLove.name()) else {
        return;
    };
    if ctx.has_qs() && ctx.roll(100) < 5 && ctx.quest_items_count(JEWEL_OF_INNOCENCE) == 0 {
        ctx.give_items(JEWEL_OF_INNOCENCE, 1);
        ctx.set_cond(2, false);
    }
}

pub struct Q00020BringUpWithLove;

impl QuestScript for Q00020BringUpWithLove {
    fn id(&self) -> i32 {
        20
    }

    fn name(&self) -> &'static str {
        "Q00020_BringUpWithLove"
    }

    fn description(&self) -> &'static str {
        "Bring Up With Love"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00020_BringUpWithLove"
    }

    fn start_npcs(&self) -> &[i32] {
        &[TUNATUN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[TUNATUN]
    }

    fn quest_items(&self) -> &[i32] {
        &[JEWEL_OF_INNOCENCE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "31537-09.htm" && ctx.is_created() && ctx.player_level() >= 65 {
            ctx.start_quest();
        } else if event == "31537-12.htm"
            && ctx.is_cond(2)
            && ctx.has_quest_items(&[JEWEL_OF_INNOCENCE])
        {
            ctx.take_items(JEWEL_OF_INNOCENCE, -1);
            ctx.give_adena(68500, true);
            ctx.exit_quest(false, true);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 65 {
                    "31537-02.htm"
                } else {
                    "31537-01.htm"
                }
                .into();
            }
            state::STARTED => {
                htmltext = if ctx.is_cond(2) {
                    "31537-11.htm"
                } else {
                    "31537-10.htm"
                }
                .into();
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }
}
