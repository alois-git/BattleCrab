//! Echo Crystals: the musicians Kantabilon and Octavia put a music score into
//! a crystal for 200 adena. The player keeps the score.

use crate::game_loop::quests::{QuestCtx, QuestScript};

const KANTABILON: i32 = 31042;
const OCTAVIA: i32 = 31043;
const ADENA: i32 = 57;
const CRYSTAL_PRICE: i64 = 200;

struct Theme {
    score: i32,
    crystal: i32,
    done_page: &'static str,
    no_adena_page: &'static str,
    no_score_page: &'static str,
}

const fn theme(
    score: i32,
    crystal: i32,
    done_page: &'static str,
    no_adena_page: &'static str,
    no_score_page: &'static str,
) -> Theme {
    Theme {
        score,
        crystal,
        done_page,
        no_adena_page,
        no_score_page,
    }
}

const THEMES: [Theme; 7] = [
    theme(4410, 4411, "01", "02", "03"), // Travel
    theme(4409, 4412, "04", "05", "06"), // Battle
    theme(4408, 4413, "07", "08", "09"), // Love
    theme(4420, 4414, "10", "11", "12"), // Solitude
    theme(4421, 4415, "13", "14", "15"), // Feast
    theme(4419, 4417, "16", "05", "06"), // Comedy
    theme(4418, 4416, "17", "05", "06"), // Celebration
];

pub struct EchoCrystals;

impl QuestScript for EchoCrystals {
    fn id(&self) -> i32 {
        -1
    }

    fn name(&self) -> &'static str {
        "EchoCrystals"
    }

    fn html_dir(&self) -> &'static str {
        "custom/EchoCrystals"
    }

    fn start_npcs(&self) -> &[i32] {
        &[KANTABILON, OCTAVIA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[KANTABILON, OCTAVIA]
    }

    /// The event is the id of the score.
    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let score: i32 = event.parse().ok()?;
        let theme = THEMES.iter().find(|theme| theme.score == score)?;
        let page = if !ctx.has_quest_items(&[theme.score]) {
            theme.no_score_page
        } else if ctx.quest_items_count(ADENA) < CRYSTAL_PRICE {
            theme.no_adena_page
        } else {
            ctx.take_items(ADENA, CRYSTAL_PRICE);
            ctx.give_items(theme.crystal, 1);
            theme.done_page
        };
        Some(format!("{}-{page}.htm", ctx.npc_id))
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        Some("1.htm".into())
    }
}
