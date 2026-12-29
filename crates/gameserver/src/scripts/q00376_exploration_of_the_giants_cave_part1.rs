//! Exploration of the Giants Cave, Part 1 (376) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00376_ExplorationOfTheGiantsCavePart1/Q00376_ExplorationOfTheGiantsCavePart1.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const SOBLING: i32 = 31147;
const CLIFF: i32 = 30182;
// Monsters
const YINTZU: i32 = 20647;
const PALIOTE: i32 = 20648;
const HAMRUT: i32 = 20649;
const KRANROT: i32 = 20650;
// Items
const PARCHMENT: i32 = 5944;
const DICTIONARY_BASIC: i32 = 5891;
const MYSTERIOUS_BOOK: i32 = 5890;
const DICTIONARY_INTERMEDIATE: i32 = 5892;
const MIN_LEVEL: i32 = 51;
/// The four five-volume sets of ancient books, and the two recipes each
/// set may buy.
const BOOKS: [[i32; 5]; 4] = [
    [5937, 5938, 5939, 5940, 5941],
    [5932, 5933, 5934, 5935, 5936],
    [5922, 5923, 5924, 5925, 5926],
    [5927, 5928, 5929, 5930, 5931],
];
const RECIPES: [[i32; 2]; 4] = [[5346, 5354], [5332, 5334], [5416, 5418], [5424, 5340]];

/// Sobling: the mysterious book moves the quest on; else a full set of
/// books buys a recipe.
fn check_items(ctx: &mut QuestCtx) -> String {
    if ctx.has_quest_items(&[MYSTERIOUS_BOOK]) {
        if ctx.cond() == 1 {
            ctx.set_cond(2, true);
            return "31147-07.htm".into();
        }
        return "31147-08.htm".into();
    }
    for (set, recipes) in BOOKS.iter().zip(RECIPES) {
        if ctx.has_quest_items(set) {
            for &book in set {
                ctx.take_items(book, 1);
            }
            let recipe = recipes[ctx.roll(recipes.len() as i32) as usize];
            ctx.give_items(recipe, 1);
            return "31147-04.htm".into();
        }
    }
    "31147-05.htm".into()
}

pub struct Q00376ExplorationOfTheGiantsCavePart1;

impl QuestScript for Q00376ExplorationOfTheGiantsCavePart1 {
    fn id(&self) -> i32 {
        376
    }

    fn name(&self) -> &'static str {
        "Q00376_ExplorationOfTheGiantsCavePart1"
    }

    fn description(&self) -> &'static str {
        "Exploration of the Giants Cave, Part 1"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00376_ExplorationOfTheGiantsCavePart1"
    }

    fn start_npcs(&self) -> &[i32] {
        &[SOBLING]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[SOBLING, CLIFF]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[YINTZU, PALIOTE, HAMRUT, KRANROT]
    }

    fn quest_items(&self) -> &[i32] {
        &[DICTIONARY_BASIC, MYSTERIOUS_BOOK]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "31147-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                    ctx.set_var("condBook", "1");
                    ctx.give_items(DICTIONARY_BASIC, 1);
                }
            }
            "31147-04.htm" => htmltext = check_items(ctx),
            "31147-09.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
                }
            }
            "30182-02.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[MYSTERIOUS_BOOK]) {
                    ctx.set_cond(3, true);
                    ctx.take_items(MYSTERIOUS_BOOK, -1);
                    ctx.give_items(DICTIONARY_INTERMEDIATE, 1);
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
                htmltext = if ctx.player_level() < MIN_LEVEL { "31147-01.htm" } else { "31147-02.htm" }.into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    SOBLING => htmltext = check_items(ctx),
                    CLIFF => {
                        if cond == 2 && ctx.has_quest_items(&[MYSTERIOUS_BOOK]) {
                            htmltext = "30182-01.htm".into();
                        } else if cond == 3 {
                            htmltext = "30182-03.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_with_state(state::STARTED) else {
            return;
        };
        ctx.retarget(member);
        if ctx.get_var("condBook").as_deref() == Some("1") && ctx.roll(1000) < 2 {
            ctx.give_items(MYSTERIOUS_BOOK, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            ctx.unset("condBook");
        }
        let parchment_chance = match ctx.npc_id {
            YINTZU => 0.026,
            PALIOTE => 0.028,
            HAMRUT => 0.03,
            _ => 0.032,
        };
        ctx.give_item_randomly(PARCHMENT, 1, 0, parchment_chance, true);
    }
}
