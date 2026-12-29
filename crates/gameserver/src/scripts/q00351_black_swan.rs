//! Quest 351: Black Swan.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const GOSTA: i32 = 30916;
const IASON_HEINE: i32 = 30969;
const ROMAN: i32 = 30897;
// Monsters
const TASABA_LIZARDMAN: i32 = 20784;
const TASABA_LIZARDMAN_SHAMAN: i32 = 20785;
const TASABA_LIZARDMAN_2: i32 = 21639;
const TASABA_LIZARDMAN_SHAMAN_2: i32 = 21640;
// Items
const ORDER_OF_GOSTA: i32 = 4296;
const LIZARD_FANG: i32 = 4297;
const BARREL_OF_LEAGUE: i32 = 4298;
const BILL_OF_IASON_HEINE: i32 = 4407;
const MIN_LEVEL: i32 = 32;

/// What Iason Heine pays for fangs or barrels.
fn goods_price(count: i64) -> i64 {
    count * 20 + if count >= 10 { 3880 } else { 0 }
}

pub struct Q00351BlackSwan;

impl QuestScript for Q00351BlackSwan {
    fn id(&self) -> i32 {
        351
    }

    fn name(&self) -> &'static str {
        "Q00351_BlackSwan"
    }

    fn description(&self) -> &'static str {
        "Black Swan"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00351_BlackSwan"
    }

    fn start_npcs(&self) -> &[i32] {
        &[GOSTA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[GOSTA, IASON_HEINE, ROMAN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            TASABA_LIZARDMAN,
            TASABA_LIZARDMAN_SHAMAN,
            TASABA_LIZARDMAN_2,
            TASABA_LIZARDMAN_SHAMAN_2,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[ORDER_OF_GOSTA, BARREL_OF_LEAGUE, LIZARD_FANG]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30916-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                    ctx.give_items(ORDER_OF_GOSTA, 1);
                }
            }
            "30969-02a.htm" => {
                let lizard_fangs = ctx.quest_items_count(LIZARD_FANG);
                if lizard_fangs > 0 {
                    htmltext = "30969-02.htm".into();
                    ctx.take_items(LIZARD_FANG, -1);
                    ctx.give_adena(goods_price(lizard_fangs), true);
                }
            }
            "30969-03a.htm" => {
                let barrels = ctx.quest_items_count(BARREL_OF_LEAGUE);
                if barrels > 0 {
                    htmltext = "30969-03.htm".into();
                    ctx.take_items(BARREL_OF_LEAGUE, -1);
                    ctx.reward_items(BILL_OF_IASON_HEINE, barrels);
                    ctx.give_adena(goods_price(barrels), true);
                    if ctx.is_cond(1) {
                        ctx.set_cond(2, true);
                    }
                }
            }
            "30969-06.htm" => {
                if !ctx.has_quest_items(&[BARREL_OF_LEAGUE, LIZARD_FANG]) {
                    htmltext = "30969-07.htm".into();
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
                    "30916-00.htm"
                } else {
                    "30916-01.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                GOSTA => htmltext = "30916-04.htm".into(),
                IASON_HEINE => htmltext = "30969-01.htm".into(),
                ROMAN => {
                    htmltext = if ctx.has_quest_items(&[BILL_OF_IASON_HEINE]) {
                        "30897-01.htm"
                    } else {
                        "30897-02.htm"
                    }
                    .into();
                }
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
        let random = ctx.roll(4);
        if random < 3 {
            ctx.give_items(LIZARD_FANG, if random < 2 { 1 } else { 2 });
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            if ctx.roll(100) < 5 {
                ctx.give_items(BARREL_OF_LEAGUE, 1);
            }
        } else if ctx.roll(100)
            < if matches!(
                ctx.npc_id,
                TASABA_LIZARDMAN_SHAMAN | TASABA_LIZARDMAN_SHAMAN_2
            ) {
                3
            } else {
                4
            }
        {
            ctx.give_items(BARREL_OF_LEAGUE, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
