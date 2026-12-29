//! Quest 364: Jovial Accordion.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const BARBADO: i32 = 30959;
const SWAN: i32 = 30957;
const SABRIN: i32 = 30060;
const XABER: i32 = 30075;
const CLOTH_CHEST: i32 = 30961;
const BEER_CHEST: i32 = 30960;
// Items
const KEY_1: i32 = 4323;
const KEY_2: i32 = 4324;
const STOLEN_BEER: i32 = 4321;
const STOLEN_CLOTHES: i32 = 4322;
const ECHO: i32 = 4421;
const MIN_LEVEL: i32 = 15;

pub struct Q00364JovialAccordion;

impl QuestScript for Q00364JovialAccordion {
    fn id(&self) -> i32 {
        364
    }

    fn name(&self) -> &'static str {
        "Q00364_JovialAccordion"
    }

    fn description(&self) -> &'static str {
        "Jovial Accordion"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00364_JovialAccordion"
    }

    fn start_npcs(&self) -> &[i32] {
        &[BARBADO]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[BARBADO, SWAN, SABRIN, XABER, CLOTH_CHEST, BEER_CHEST]
    }

    fn quest_items(&self) -> &[i32] {
        &[KEY_1, KEY_2, STOLEN_BEER, STOLEN_CLOTHES]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30959-02.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                    ctx.set_var("items", "0");
                }
            }
            "30957-02.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                    ctx.give_items(KEY_1, 1);
                    ctx.give_items(KEY_2, 1);
                }
            }
            "30960-04.htm" | "30961-04.htm" => {
                let (key, loot, found) = if event == "30960-04.htm" {
                    (KEY_2, STOLEN_BEER, "30960-02.htm")
                } else {
                    (KEY_1, STOLEN_CLOTHES, "30961-02.htm")
                };
                if ctx.has_quest_items(&[key]) {
                    ctx.take_items(key, -1);
                    if ctx.roll_bool() {
                        htmltext = found.into();
                        ctx.give_items(loot, 1);
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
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
                    "30959-00.htm"
                } else {
                    "30959-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                let stolen_items = ctx.get_int("items");
                match ctx.npc_id {
                    BARBADO => {
                        if cond == 1 || cond == 2 {
                            htmltext = "30959-03.htm".into();
                        } else if cond == 3 {
                            htmltext = "30959-04.htm".into();
                            ctx.give_items(ECHO, 1);
                            ctx.exit_quest(true, true);
                        }
                    }
                    SWAN => match cond {
                        1 => htmltext = "30957-01.htm".into(),
                        2 => {
                            let has_errands_left = ctx.has_at_least_one_quest_item(&[
                                KEY_1,
                                KEY_2,
                                STOLEN_BEER,
                                STOLEN_CLOTHES,
                            ]);
                            if has_errands_left {
                                htmltext = "30957-03.htm".into();
                            } else if stolen_items > 0 {
                                ctx.set_cond(3, true);
                                if stolen_items == 2 {
                                    htmltext = "30957-04.htm".into();
                                    ctx.give_adena(100, true);
                                } else {
                                    htmltext = "30957-05.htm".into();
                                }
                            } else {
                                htmltext = "30957-06.htm".into();
                                ctx.exit_quest(true, true);
                            }
                        }
                        3 => htmltext = "30957-07.htm".into(),
                        _ => {}
                    },
                    BEER_CHEST => {
                        htmltext = if cond == 2 && ctx.has_quest_items(&[KEY_2]) {
                            "30960-01.htm"
                        } else {
                            "30960-03.htm"
                        }
                        .into();
                    }
                    CLOTH_CHEST => {
                        htmltext = if cond == 2 && ctx.has_quest_items(&[KEY_1]) {
                            "30961-01.htm"
                        } else {
                            "30961-03.htm"
                        }
                        .into();
                    }
                    SABRIN | XABER => {
                        let (loot, found, empty) = if ctx.npc_id == SABRIN {
                            (STOLEN_BEER, "30060-01.htm", "30060-02.htm")
                        } else {
                            (STOLEN_CLOTHES, "30075-01.htm", "30075-02.htm")
                        };
                        if ctx.has_quest_items(&[loot]) {
                            htmltext = found.into();
                            ctx.set_var("items", (stolen_items + 1).to_string());
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                            ctx.take_items(loot, -1);
                        } else {
                            htmltext = empty.into();
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Some(htmltext)
    }
}
