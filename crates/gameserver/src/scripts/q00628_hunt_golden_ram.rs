//! Quest 628: Hunt of the Golden Ram Mercenary Force.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const KAHMAN: i32 = 31554;
// Items
const SPLINTER_STAKATO_CHITIN: i32 = 7248;
const NEEDLE_STAKATO_CHITIN: i32 = 7249;
const GOLDEN_RAM_BADGE_RECRUIT: i32 = 7246;
const GOLDEN_RAM_BADGE_SOLDIER: i32 = 7247;
const MIN_LEVEL: i32 = 66;
/// Monster and its drop chance of 1,000,000.
const CHANCES: [(i32, i32); 10] = [
    (21508, 500000),
    (21509, 430000),
    (21510, 521000),
    (21511, 575000),
    (21512, 746000),
    (21513, 500000),
    (21514, 430000),
    (21515, 520000),
    (21516, 531000),
    (21517, 744000),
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

pub struct Q00628HuntGoldenRam;

impl QuestScript for Q00628HuntGoldenRam {
    fn id(&self) -> i32 {
        628
    }

    fn name(&self) -> &'static str {
        "Q00628_HuntGoldenRam"
    }

    fn description(&self) -> &'static str {
        "Hunt of the Golden Ram Mercenary Force"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00628_HuntGoldenRam"
    }

    fn start_npcs(&self) -> &[i32] {
        &[KAHMAN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[KAHMAN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[
            SPLINTER_STAKATO_CHITIN,
            NEEDLE_STAKATO_CHITIN,
            GOLDEN_RAM_BADGE_RECRUIT,
            GOLDEN_RAM_BADGE_SOLDIER,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "31554-02.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "31554-03a.htm" => {
                if ctx.quest_items_count(SPLINTER_STAKATO_CHITIN) >= 100 && ctx.is_cond(1) {
                    htmltext = "31554-04.htm".into();
                    ctx.set_cond(2, true);
                    ctx.take_items(SPLINTER_STAKATO_CHITIN, -1);
                    ctx.give_items(GOLDEN_RAM_BADGE_RECRUIT, 1);
                }
            }
            "31554-07.htm" => {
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
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "31554-01a.htm"
                } else {
                    "31554-01.htm"
                }
                .into()
            }
            state::STARTED => {
                let splinter = ctx.quest_items_count(SPLINTER_STAKATO_CHITIN);
                let needle = ctx.quest_items_count(NEEDLE_STAKATO_CHITIN);
                match ctx.cond() {
                    1 => {
                        htmltext = if splinter >= 100 {
                            "31554-03.htm"
                        } else {
                            "31554-03a.htm"
                        }
                        .into()
                    }
                    2 => {
                        if splinter >= 100 && needle >= 100 {
                            htmltext = "31554-05.htm".into();
                            ctx.set_cond(3, false);
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_FINISH);
                            ctx.take_items(SPLINTER_STAKATO_CHITIN, -1);
                            ctx.take_items(NEEDLE_STAKATO_CHITIN, -1);
                            ctx.take_items(GOLDEN_RAM_BADGE_RECRUIT, -1);
                            ctx.give_items(GOLDEN_RAM_BADGE_SOLDIER, 1);
                        } else if splinter == 0 && needle == 0 {
                            htmltext = "31554-04b.htm".into();
                        } else {
                            htmltext = "31554-04a.htm".into();
                        }
                    }
                    3 => htmltext = "31554-05a.htm".into(),
                    _ => {}
                }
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
        let cond = ctx.cond();
        let npc_id = ctx.npc_id;
        let item = match npc_id {
            21508..=21512 if cond == 1 || cond == 2 => SPLINTER_STAKATO_CHITIN,
            21513..=21517 if cond == 2 => NEEDLE_STAKATO_CHITIN,
            _ => return,
        };
        if ctx.quest_items_count(item) < 100 && ctx.roll(1_000_000) < chance_of(npc_id) {
            ctx.give_items(item, 1);
            ctx.play_sound(if ctx.quest_items_count(item) < 100 {
                QuestSound::ITEMSOUND_QUEST_ITEMGET
            } else {
                QuestSound::ITEMSOUND_QUEST_MIDDLE
            });
        }
    }
}
