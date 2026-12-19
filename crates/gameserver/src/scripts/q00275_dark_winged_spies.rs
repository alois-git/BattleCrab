//! Dark Winged Spies (275) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00275_DarkWingedSpies/Q00275_DarkWingedSpies.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const TANTUS: i32 = 30567;
// Monsters
const DARKWING_BAT: i32 = 20316;
const VARANGKA_TRACKER: i32 = 27043;
// Items
const DARKWING_BAT_FANG: i32 = 1478;
const VARANGKA_PARASITE: i32 = 1479;
const RACE_ORC: i32 = 3;
const MIN_LEVEL: i32 = 11;

pub struct Q00275DarkWingedSpies;

impl QuestScript for Q00275DarkWingedSpies {
    fn id(&self) -> i32 {
        275
    }

    fn name(&self) -> &'static str {
        "Q00275_DarkWingedSpies"
    }

    fn description(&self) -> &'static str {
        "Dark Winged Spies"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00275_DarkWingedSpies"
    }

    fn start_npcs(&self) -> &[i32] {
        &[TANTUS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[TANTUS]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[DARKWING_BAT, VARANGKA_TRACKER]
    }

    fn quest_items(&self) -> &[i32] {
        &[DARKWING_BAT_FANG, VARANGKA_PARASITE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.has_qs()
            && event == "30567-03.htm"
            && ctx.is_created()
            && ctx.player_race() == RACE_ORC
            && ctx.player_level() >= MIN_LEVEL
        {
            ctx.start_quest();
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != RACE_ORC {
                    "30567-00.htm"
                } else if ctx.player_level() < MIN_LEVEL {
                    "30567-01.htm"
                } else {
                    "30567-02.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.is_cond(1) {
                    htmltext = "30567-04.htm".into();
                } else {
                    htmltext = "30567-05.htm".into();
                    ctx.take_items(DARKWING_BAT_FANG, -1);
                    ctx.take_items(VARANGKA_PARASITE, -1);
                    ctx.give_adena(4200, true);
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) {
            return;
        }
        match ctx.npc_id {
            DARKWING_BAT => {
                ctx.give_items(DARKWING_BAT_FANG, 1);
                if ctx.quest_items_count(DARKWING_BAT_FANG) < 70 {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                } else {
                    ctx.set_cond(2, true);
                }
                let fangs = ctx.quest_items_count(DARKWING_BAT_FANG);
                if ctx.roll(100) < 10 && fangs > 10 && fangs < 66 {
                    // Spawn of Varangka Tracker on the npc position.
                    let npc = ctx.npc;
                    if let Some((x, y, z)) = ctx.npc_xyz(npc) {
                        let heading = ctx.npc_heading(npc);
                        ctx.add_spawn(VARANGKA_TRACKER, x, y, z, heading, true, 0);
                    }
                    ctx.give_items(VARANGKA_PARASITE, 1);
                }
            }
            VARANGKA_TRACKER => {
                if ctx.has_quest_items(&[VARANGKA_PARASITE]) {
                    ctx.take_items(VARANGKA_PARASITE, -1);
                    if ctx.quest_items_count(DARKWING_BAT_FANG) < 70 {
                        ctx.give_items(DARKWING_BAT_FANG, 5);
                        if ctx.quest_items_count(DARKWING_BAT_FANG) < 70 {
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        } else {
                            ctx.set_cond(2, true);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}
