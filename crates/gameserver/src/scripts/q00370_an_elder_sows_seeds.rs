//! Quest 370: An Elder Sows Seeds.
//!
//! A kill counts if someone in the party has started the quest. Monsters with a
//! whole-number chance give their item to any random party member nearby, even one without
//! the quest. Monsters with a fractional chance give it to the member who has the quest.
//! There is no limit, and the quest can be repeated.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPC
const CASIAN: i32 = 30612;

// Items
const SPELLBOOK_PAGE: i32 = 5916;
const CHAPTER_OF_FIRE: i32 = 5917;
const CHAPTER_OF_WATER: i32 = 5918;
const CHAPTER_OF_WIND: i32 = 5919;
const CHAPTER_OF_EARTH: i32 = 5920;

const MONSTERS: [i32; 5] = [20082, 20084, 20086, 20089, 20090];

fn page_chance(npc_id: i32) -> f64 {
    match npc_id {
        20082 => 0.086, // ant_recruit
        20084 => 0.094, // ant_patrol
        20086 => 0.09,  // ant_guard
        20089 => 0.1,   // noble_ant
        20090 => 0.202, // noble_ant_leader
        _ => 0.0,
    }
}

pub struct Q00370AnElderSowsSeeds;

impl QuestScript for Q00370AnElderSowsSeeds {
    fn id(&self) -> i32 {
        370
    }

    fn name(&self) -> &'static str {
        "Q00370_AnElderSowsSeeds"
    }

    fn description(&self) -> &'static str {
        "An Elder Sows Seeds"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00370_AnElderSowsSeeds"
    }

    fn start_npcs(&self) -> &[i32] {
        &[CASIAN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[CASIAN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &MONSTERS
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30612-3.htm" => {
                if ctx.is_created() && ctx.player_level() >= 28 {
                    ctx.start_quest();
                }
            }
            "30612-6.htm" => {
                if ctx.has_quest_items(&[
                    CHAPTER_OF_FIRE,
                    CHAPTER_OF_WATER,
                    CHAPTER_OF_WIND,
                    CHAPTER_OF_EARTH,
                ]) {
                    htmltext = "30612-8.htm".into();
                    ctx.take_items(CHAPTER_OF_FIRE, 1);
                    ctx.take_items(CHAPTER_OF_WATER, 1);
                    ctx.take_items(CHAPTER_OF_WIND, 1);
                    ctx.take_items(CHAPTER_OF_EARTH, 1);
                    ctx.give_adena(3600, true);
                }
            }
            "30612-9.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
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
                htmltext = if ctx.player_level() < 28 {
                    "30612-0a.htm"
                } else {
                    "30612-0.htm"
                }
                .into();
            }
            state::STARTED => htmltext = "30612-4.htm".into(),
            _ => {}
        }

        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(-1, 1) else {
            return;
        };
        ctx.retarget(member);
        ctx.give_item_randomly(SPELLBOOK_PAGE, 1, 0, page_chance(ctx.npc_id), true);
    }
}
