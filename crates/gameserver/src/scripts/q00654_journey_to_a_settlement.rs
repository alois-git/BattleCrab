//! Journey to a Settlement (654) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00654_JourneyToASettlement/Q00654_JourneyToASettlement.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPC
const NAMELESS_SPIRIT: i32 = 31453;
// Monsters
const CANYON_ANTELOPE: i32 = 21294;
const CANYON_ANTELOPE_SLAVE: i32 = 21295;
// Items
const ANTELOPE_SKIN: i32 = 8072;
const FORCE_FIELD_REMOVAL_SCROLL: i32 = 8073;
const DROP_CHANCE: i32 = 20;
const DROP_RADIUS: i32 = 1500;
const MIN_LEVEL: i32 = 74;
const LAST_IMPERIAL_PRINCE: &str = "Q00119_LastImperialPrince";

pub struct Q00654JourneyToASettlement;

impl QuestScript for Q00654JourneyToASettlement {
    fn id(&self) -> i32 {
        654
    }

    fn name(&self) -> &'static str {
        "Q00654_JourneyToASettlement"
    }

    fn description(&self) -> &'static str {
        "Journey to a Settlement"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00654_JourneyToASettlement"
    }

    fn start_npcs(&self) -> &[i32] {
        &[NAMELESS_SPIRIT]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[NAMELESS_SPIRIT]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[CANYON_ANTELOPE, CANYON_ANTELOPE_SLAVE]
    }

    fn quest_items(&self) -> &[i32] {
        &[ANTELOPE_SKIN]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        match event {
            "31453-02.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "31453-03.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                }
            }
            "31453-06.htm" => {
                if ctx.is_cond(3) {
                    ctx.take_items(ANTELOPE_SKIN, -1);
                    ctx.give_items(FORCE_FIELD_REMOVAL_SCROLL, 1);
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if !ctx.other_quest_completed(LAST_IMPERIAL_PRINCE) || ctx.player_level() < MIN_LEVEL {
                    "31453-00.htm"
                } else {
                    "31453-01.htm"
                }
                .into();
            }
            state::STARTED => match ctx.cond() {
                1 => htmltext = "31453-02.htm".into(),
                2 => htmltext = "31453-04.htm".into(),
                3 => htmltext = "31453-05.htm".into(),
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
            if ctx.has_qs() && ctx.is_cond(2) && ctx.within_3d_of_npc(member, DROP_RADIUS) && ctx.roll(100) < DROP_CHANCE {
                ctx.give_items(ANTELOPE_SKIN, 1);
                ctx.set_cond(3, true);
            }
        }
        ctx.retarget(killer);
    }
}
