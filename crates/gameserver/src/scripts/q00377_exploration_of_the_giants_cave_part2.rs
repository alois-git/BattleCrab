//! Quest 377: Exploration of the Giants Cave, Part 2.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPC
const SOBLING: i32 = 31147;
// Monsters
const LESSER_GIANT_SOLDIER: i32 = 20654;
const LESSER_GIANT_SCOUT: i32 = 20656;
const LESSER_GIANT_MAGE: i32 = 20657;
const LESSER_GIANT_ELDER: i32 = 20658;
// Items
const ANCIENT_BOOK: i32 = 5955;
const DICTIONARY_INTERMEDIATE: i32 = 5892;
const MIN_LEVEL: i32 = 57;
/// The two five-volume sets of books, and the two recipes each may buy.
const BOOKS: [[i32; 5]; 2] = [
    [5945, 5946, 5947, 5948, 5949],
    [5950, 5951, 5952, 5953, 5954],
];
const RECIPES: [[i32; 2]; 2] = [[5338, 5336], [5420, 5422]];

fn check_items(ctx: &mut QuestCtx) -> String {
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

pub struct Q00377ExplorationOfTheGiantsCavePart2;

impl QuestScript for Q00377ExplorationOfTheGiantsCavePart2 {
    fn id(&self) -> i32 {
        377
    }

    fn name(&self) -> &'static str {
        "Q00377_ExplorationOfTheGiantsCavePart2"
    }

    fn description(&self) -> &'static str {
        "Exploration of the Giants Cave, Part 2"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00377_ExplorationOfTheGiantsCavePart2"
    }

    fn start_npcs(&self) -> &[i32] {
        &[SOBLING]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[SOBLING]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            LESSER_GIANT_SOLDIER,
            LESSER_GIANT_SCOUT,
            LESSER_GIANT_MAGE,
            LESSER_GIANT_ELDER,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "31147-03.htm" => {
                if ctx.is_created()
                    && ctx.player_level() >= MIN_LEVEL
                    && ctx.has_quest_items(&[DICTIONARY_INTERMEDIATE])
                {
                    ctx.start_quest();
                }
            }
            "31147-04.htm" => htmltext = check_items(ctx),
            "31147-07.htm" => {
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
                htmltext = if ctx.player_level() < MIN_LEVEL
                    || !ctx.has_quest_items(&[DICTIONARY_INTERMEDIATE])
                {
                    "31147-01.htm"
                } else {
                    "31147-02.htm"
                }
                .into();
            }
            state::STARTED => htmltext = check_items(ctx),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let chance = match ctx.npc_id {
            LESSER_GIANT_SOLDIER => 0.025,
            LESSER_GIANT_SCOUT => 0.022,
            LESSER_GIANT_MAGE => 0.016,
            _ => 0.015,
        };
        if let Some(member) = ctx.random_party_member_with_state(state::STARTED) {
            ctx.retarget(member);
            ctx.give_item_randomly(ANCIENT_BOOK, 1, 0, chance, true);
        }
    }
}
