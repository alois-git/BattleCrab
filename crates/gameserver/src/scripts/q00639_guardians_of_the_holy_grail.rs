//! Quest 639: Guardians of the Holy Grail.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const DOMINIC: i32 = 31350;
const GREMORY: i32 = 32008;
const HOLY_GRAIL: i32 = 32028;
// Items
const SCRIPTURE: i32 = 8069;
const WATER_BOTTLE: i32 = 8070;
const HOLY_WATER_BOTTLE: i32 = 8071;
// Monsters: the Monastery of Silence.
const MONSTERS: [i32; 12] = [
    22122, 22123, 22124, 22125, 22126, 22127, 22128, 22129, 22132, 22133, 22134, 22135,
];
const DROP_CHANCE: i32 = 52;
const MIN_LEVEL: i32 = 73;
const DROP_RADIUS: i32 = 1500;

pub struct Q00639GuardiansOfTheHolyGrail;

impl QuestScript for Q00639GuardiansOfTheHolyGrail {
    fn id(&self) -> i32 {
        639
    }

    fn name(&self) -> &'static str {
        "Q00639_GuardiansOfTheHolyGrail"
    }

    fn description(&self) -> &'static str {
        "Guardians of the Holy Grail"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00639_GuardiansOfTheHolyGrail"
    }

    fn start_npcs(&self) -> &[i32] {
        &[DOMINIC]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[DOMINIC, GREMORY, HOLY_GRAIL]
    }

    fn kill_npcs(&self) -> &[i32] {
        &MONSTERS
    }

    fn quest_items(&self) -> &[i32] {
        &[SCRIPTURE, WATER_BOTTLE, HOLY_WATER_BOTTLE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return None;
        }
        let page = Some(event.to_string());
        match event {
            "31350-03.htm" | "31350-07.htm" | "32008-02.htm" | "32008-03.htm" | "32008-04.htm" => {
                page
            }
            "31350-04.htm" => {
                if !ctx.is_created() || ctx.player_level() < MIN_LEVEL {
                    return None;
                }
                ctx.start_quest();
                page
            }
            "31350-08.htm" => {
                let count = ctx.quest_items_count(SCRIPTURE);
                ctx.take_items(SCRIPTURE, -1);
                ctx.give_adena(1625 * count + if count >= 10 { 33940 } else { 0 }, true);
                page
            }
            "31350-09.htm" => {
                if !ctx.is_started() {
                    return None;
                }
                ctx.exit_quest(true, true);
                page
            }
            "32008-05.htm" => {
                if !ctx.is_cond(1) {
                    return None;
                }
                ctx.set_cond(2, true);
                ctx.give_items(WATER_BOTTLE, 1);
                page
            }
            "32008-09.htm" => {
                if !ctx.is_cond(3) || !ctx.has_quest_items(&[HOLY_WATER_BOTTLE]) {
                    return None;
                }
                ctx.set_cond(4, true);
                ctx.take_items(HOLY_WATER_BOTTLE, -1);
                page
            }
            "32008-12.htm" => {
                if ctx.quest_items_count(SCRIPTURE) >= 4000 {
                    ctx.take_items(SCRIPTURE, 4000);
                    ctx.reward_items(959, 1);
                    return Some("32008-11.htm".into());
                }
                page
            }
            "32008-14.htm" => {
                if ctx.quest_items_count(SCRIPTURE) >= 400 {
                    ctx.take_items(SCRIPTURE, 400);
                    ctx.reward_items(960, 1);
                    return Some("32008-13.htm".into());
                }
                page
            }
            "32028-02.htm" => {
                if !ctx.is_cond(2) || !ctx.has_quest_items(&[WATER_BOTTLE]) {
                    return None;
                }
                ctx.set_cond(3, true);
                ctx.take_items(WATER_BOTTLE, -1);
                ctx.give_items(HOLY_WATER_BOTTLE, 1);
                page
            }
            _ => None,
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "31350-02.htm"
                } else {
                    "31350-01.htm"
                }
                .into()
            }
            state::STARTED => match ctx.npc_id {
                DOMINIC => {
                    htmltext = if ctx.has_quest_items(&[SCRIPTURE]) {
                        "31350-05.htm"
                    } else {
                        "31350-06.htm"
                    }
                    .into()
                }
                GREMORY => match ctx.cond() {
                    1 => htmltext = "32008-01.htm".into(),
                    2 => htmltext = "32008-06.htm".into(),
                    3 => htmltext = "32008-08.htm".into(),
                    4 => htmltext = "32008-10.htm".into(),
                    _ => {}
                },
                HOLY_GRAIL => {
                    if ctx.is_cond(2) {
                        htmltext = "32028-01.htm".into();
                    } else if ctx.cond() > 2 {
                        htmltext = "32028-03.htm".into();
                    }
                }
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let killer = ctx.player;
        for member in ctx.party_or_self() {
            ctx.retarget(member);
            if ctx.has_qs()
                && ctx.is_started()
                && ctx.within_3d_of_npc(member, DROP_RADIUS)
                && ctx.roll(100) < DROP_CHANCE
            {
                ctx.give_item_randomly(SCRIPTURE, 1, 0, 1.0, true);
            }
        }
        ctx.retarget(killer);
    }
}
