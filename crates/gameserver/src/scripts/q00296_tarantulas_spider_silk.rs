//! Tarantula's Spider Silk (296) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00296_TarantulasSpiderSilk/Q00296_TarantulasSpiderSilk.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const MION: i32 = 30519;
const DEFENDER_NATHAN: i32 = 30548;
// Monsters
const CRIMSON_TARANTULA: i32 = 20394;
const HUNTER_TARANTULA: i32 = 20403;
const PLUNDER_TARANTULA: i32 = 20508;
// Quest Items
const TARANTULA_SPIDER_SILK: i32 = 1493;
const TARANTULA_SPINNERETTE: i32 = 1494;
// Items
const RING_OF_RACCOON: i32 = 1508;
const RING_OF_FIREFLY: i32 = 1509;
const MIN_LEVEL: i32 = 15;

pub struct Q00296TarantulasSpiderSilk;

impl QuestScript for Q00296TarantulasSpiderSilk {
    fn id(&self) -> i32 {
        296
    }

    fn name(&self) -> &'static str {
        "Q00296_TarantulasSpiderSilk"
    }

    fn description(&self) -> &'static str {
        "Tarantula's Spider Silk"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00296_TarantulasSpiderSilk"
    }

    fn start_npcs(&self) -> &[i32] {
        &[MION]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[MION, DEFENDER_NATHAN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[CRIMSON_TARANTULA, HUNTER_TARANTULA, PLUNDER_TARANTULA]
    }

    fn quest_items(&self) -> &[i32] {
        &[TARANTULA_SPIDER_SILK, TARANTULA_SPINNERETTE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30519-03.htm" => {
                if ctx.has_at_least_one_quest_item(&[RING_OF_RACCOON, RING_OF_FIREFLY]) {
                    ctx.start_quest();
                } else {
                    htmltext = "30519-03a.htm".into();
                }
            }
            "30519-06.htm" => {
                if ctx.is_started() {
                    ctx.take_items(TARANTULA_SPIDER_SILK, -1);
                    ctx.take_items(TARANTULA_SPINNERETTE, -1);
                    ctx.exit_quest(true, true);
                }
            }
            "30548-02.htm" => {
                let count = ctx.quest_items_count(TARANTULA_SPINNERETTE);
                if count > 0 {
                    htmltext = "30548-03.htm".into();
                    ctx.take_items(TARANTULA_SPINNERETTE, -1);
                    let silk = count * i64::from(15 + ctx.roll(10));
                    ctx.give_items(TARANTULA_SPIDER_SILK, silk);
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
                htmltext = if ctx.player_level() < MIN_LEVEL { "30519-01.htm" } else { "30519-02.htm" }.into();
            }
            state::STARTED => match ctx.npc_id {
                MION => {
                    let count = ctx.quest_items_count(TARANTULA_SPIDER_SILK);
                    if count == 0 {
                        htmltext = "30519-04.htm".into();
                    } else {
                        htmltext = "30519-05.htm".into();
                        ctx.take_items(TARANTULA_SPIDER_SILK, -1);
                        let mut reward = count * 20;
                        if !ctx.alt_villages_rep_quest_reward() && count >= 10 {
                            reward += 2000;
                        }
                        ctx.give_adena(reward, true);
                    }
                }
                DEFENDER_NATHAN => htmltext = "30548-01.htm".into(),
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        let rnd = ctx.roll(100);
        if rnd > 95 {
            ctx.give_items(TARANTULA_SPINNERETTE, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        } else if rnd > 45 {
            ctx.give_items(TARANTULA_SPIDER_SILK, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
