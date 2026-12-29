//! Quest 629: Clean up the Swamp of Screams.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const PIERCE: i32 = 31553;
// Items
const TALON_OF_STAKATO: i32 = 7250;
const GOLDEN_RAM_COIN: i32 = 7251;
/// Q628's Golden Ram badges: Pierce only talks to the mercenaries.
const GOLDEN_RAM_BADGES: [i32; 2] = [7246, 7247];
const MIN_LEVEL: i32 = 66;
/// Monster and its drop chance of 1,000,000.
const CHANCES: [(i32, i32); 10] = [
    (21508, 500000),
    (21509, 431000),
    (21510, 521000),
    (21511, 576000),
    (21512, 746000),
    (21513, 530000),
    (21514, 538000),
    (21515, 545000),
    (21516, 553000),
    (21517, 560000),
];
const KILL_NPCS: [i32; 10] = {
    let mut ids = [0; 10];
    let mut i = 0;
    while i < ids.len() {
        ids[i] = CHANCES[i].0;
        i += 1;
    }
    ids
};

fn chance_of(npc_id: i32) -> i32 {
    CHANCES.iter().find(|c| c.0 == npc_id).map_or(0, |c| c.1)
}

pub struct Q00629CleanUpTheSwampOfScreams;

impl QuestScript for Q00629CleanUpTheSwampOfScreams {
    fn id(&self) -> i32 {
        629
    }

    fn name(&self) -> &'static str {
        "Q00629_CleanUpTheSwampOfScreams"
    }

    fn description(&self) -> &'static str {
        "Clean up the Swamp of Screams"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00629_CleanUpTheSwampOfScreams"
    }

    fn start_npcs(&self) -> &[i32] {
        &[PIERCE]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[PIERCE]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[TALON_OF_STAKATO]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "31553-1.htm" => {
                if ctx.is_created() {
                    if ctx.player_level() >= MIN_LEVEL {
                        ctx.start_quest();
                    } else {
                        htmltext = "31553-0a.htm".into();
                        ctx.exit_quest(true, false);
                    }
                }
            }
            "31553-3.htm" => {
                if ctx.quest_items_count(TALON_OF_STAKATO) >= 100 {
                    ctx.take_items(TALON_OF_STAKATO, 100);
                    ctx.give_items(GOLDEN_RAM_COIN, 20);
                } else {
                    htmltext = "31553-3a.htm".into();
                }
            }
            "31553-5.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        if !ctx.has_at_least_one_quest_item(&GOLDEN_RAM_BADGES) {
            return Some("31553-6.htm".into());
        }
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "31553-0a.htm"
                } else {
                    "31553-0.htm"
                }
                .into()
            }
            state::STARTED => {
                htmltext = if ctx.quest_items_count(TALON_OF_STAKATO) >= 100 {
                    "31553-2.htm"
                } else {
                    "31553-1a.htm"
                }
                .into()
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(-1, 3) else {
            return;
        };
        ctx.retarget(member);
        if !ctx.is_started() {
            return;
        }
        if ctx.roll(1_000_000) < chance_of(ctx.npc_id) {
            ctx.give_items(TALON_OF_STAKATO, 1);
            if ctx.quest_items_count(TALON_OF_STAKATO) < 100 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
