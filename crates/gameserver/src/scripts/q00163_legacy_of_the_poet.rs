//! Legacy of the Poet (163) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00163_LegacyOfThePoet/Q00163_LegacyOfThePoet.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const STARDEN: i32 = 30220;
// Monsters
const MONSTERS: [i32; 2] = [
    20372, // Baraq Orc Fighter
    20373, // Baraq Orc Warrior Leader
];
// Items
const RUMIELS_1ST_POEM: i32 = 1038;
const RUMIELS_2ND_POEM: i32 = 1039;
const RUMIELS_3RD_POEM: i32 = 1040;
const RUMIELS_4TH_POEM: i32 = 1041;
// Misc
const MIN_LEVEL: i32 = 11;
/// `Race.DARK_ELF`.
const DARK_ELF: i32 = 2;

pub struct Q00163LegacyOfThePoet;

impl Q00163LegacyOfThePoet {
    /// One of the four `if (roll && !has(poem)) { give; cond 2 or ITEMGET }` blocks.
    fn poem(ctx: &mut QuestCtx, hit: bool, poem: i32, others: [i32; 3]) {
        if hit && !ctx.has_quest_items(&[poem]) {
            ctx.give_items(poem, 1);
            if ctx.has_quest_items(&others) {
                ctx.set_cond(2, true);
            } else {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        }
    }
}

impl QuestScript for Q00163LegacyOfThePoet {
    fn id(&self) -> i32 {
        163
    }
    fn name(&self) -> &'static str {
        "Q00163_LegacyOfThePoet"
    }
    fn description(&self) -> &'static str {
        "Legacy of the Poet"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00163_LegacyOfThePoet"
    }
    fn start_npcs(&self) -> &[i32] {
        &[STARDEN]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[STARDEN]
    }
    fn kill_npcs(&self) -> &[i32] {
        &MONSTERS
    }
    fn quest_items(&self) -> &[i32] {
        &[
            RUMIELS_1ST_POEM,
            RUMIELS_2ND_POEM,
            RUMIELS_3RD_POEM,
            RUMIELS_4TH_POEM,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = None;
        if ctx.has_qs() {
            match event {
                "30220-03.html" | "30220-04.html" => htmltext = Some(event.to_string()),
                "30220-05.htm" => {
                    if ctx.is_created()
                        && ctx.player_race() != DARK_ELF
                        && ctx.player_level() >= MIN_LEVEL
                    {
                        ctx.start_quest();
                        htmltext = Some(event.to_string());
                    }
                }
                _ => {}
            }
        }
        htmltext
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != DARK_ELF {
                    if ctx.player_level() >= MIN_LEVEL {
                        "30220-02.htm"
                    } else {
                        "30220-01.htm"
                    }
                } else {
                    "30220-00.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.has_quest_items(&[
                    RUMIELS_1ST_POEM,
                    RUMIELS_2ND_POEM,
                    RUMIELS_3RD_POEM,
                    RUMIELS_4TH_POEM,
                ]) {
                    ctx.give_adena(13890, true);
                    ctx.exit_quest(false, true);
                    htmltext = "30220-07.html".into();
                } else {
                    htmltext = "30220-06.html".into();
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) {
            return;
        }
        let hit = ctx.roll(10) == 0;
        Self::poem(
            ctx,
            hit,
            RUMIELS_1ST_POEM,
            [RUMIELS_2ND_POEM, RUMIELS_3RD_POEM, RUMIELS_4TH_POEM],
        );
        let hit = ctx.roll(10) > 7;
        Self::poem(
            ctx,
            hit,
            RUMIELS_2ND_POEM,
            [RUMIELS_1ST_POEM, RUMIELS_3RD_POEM, RUMIELS_4TH_POEM],
        );
        let hit = ctx.roll(10) > 7;
        Self::poem(
            ctx,
            hit,
            RUMIELS_3RD_POEM,
            [RUMIELS_1ST_POEM, RUMIELS_2ND_POEM, RUMIELS_4TH_POEM],
        );
        let hit = ctx.roll(10) > 5;
        Self::poem(
            ctx,
            hit,
            RUMIELS_4TH_POEM,
            [RUMIELS_1ST_POEM, RUMIELS_2ND_POEM, RUMIELS_3RD_POEM],
        );
    }
}
