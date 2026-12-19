//! Seed of Evil (158) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00158_SeedOfEvil/Q00158_SeedOfEvil.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

/// Biotin.
const BIOTIN: i32 = 30031;
/// Nerkas.
const NERKAS: i32 = 27016;
// Item
const CLAY_TABLET: i32 = 1025;
// Reward
const ENCHANT_ARMOR_D: i32 = 956;

pub struct Q00158SeedOfEvil;

impl QuestScript for Q00158SeedOfEvil {
    fn id(&self) -> i32 {
        158
    }
    fn name(&self) -> &'static str {
        "Q00158_SeedOfEvil"
    }
    fn description(&self) -> &'static str {
        "Seed of Evil"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00158_SeedOfEvil"
    }
    fn start_npcs(&self) -> &[i32] {
        &[BIOTIN]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[BIOTIN]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[NERKAS]
    }
    fn quest_items(&self) -> &[i32] {
        &[CLAY_TABLET]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30031-04.htm" && ctx.is_created() && ctx.player_level() >= 21 {
            ctx.start_quest();
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 21 {
                    "30031-02.htm"
                } else {
                    "30031-03.htm"
                }
                .into();
            }
            state::STARTED => {
                if !ctx.has_quest_items(&[CLAY_TABLET]) {
                    htmltext = "30031-05.htm".into();
                } else {
                    htmltext = "30031-06.htm".into();
                    ctx.take_items(CLAY_TABLET, -1);
                    ctx.give_items(ENCHANT_ARMOR_D, 1);
                    ctx.exit_quest(false, true);
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        // `qs != null` only: the Java does not check the state.
        if ctx.has_qs() && !ctx.has_quest_items(&[CLAY_TABLET]) {
            ctx.give_items(CLAY_TABLET, 1);
            ctx.set_cond(2, true);
        }
        ctx.npc_say_text("The power of Lord Beleth rules the whole world...!");
    }
}
