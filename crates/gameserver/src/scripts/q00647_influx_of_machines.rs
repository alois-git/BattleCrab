//! Influx of Machines (647) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00647_InfluxOfMachines/Q00647_InfluxOfMachines.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const GUTENHAGEN: i32 = 32069;
// Item
const ITEM: i32 = 8100;
const GOAL: i64 = 500;
const MIN_LEVEL: i32 = 46;
/// A 60% weapon recipe: the first row whose bound a roll of 90 is at or
/// under.
const REWARDS: [(i32, i32); 9] = [(10, 4967), (20, 4968), (30, 4970), (40, 4971), (50, 4963), (60, 4966), (70, 8310), (80, 8322), (89, 4965)];
/// Monster and its drop chance per mille.
const MOBS: [(i32, i32); 26] = [
    (22052, 338),
    (22053, 331),
    (22054, 342),
    (22055, 369),
    (22056, 331),
    (22058, 400),
    (22059, 1000),
    (22060, 929),
    (22061, 592),
    (22062, 860),
    (22063, 1000),
    (22064, 1000),
    (22065, 1000),
    (22066, 619),
    (22067, 619),
    (22068, 619),
    (22069, 619),
    (22070, 619),
    (22071, 619),
    (22072, 619),
    (22073, 619),
    (22074, 967),
    (22075, 617),
    (22076, 1000),
    (22077, 1000),
    (22078, 1000),
];
const KILL_NPCS: [i32; 26] = {
    let mut ids = [0; 26];
    let mut i = 0;
    while i < 26 {
        ids[i] = MOBS[i].0;
        i += 1;
    }
    ids
};

fn chance_of(npc_id: i32) -> i32 {
    MOBS.iter().find(|m| m.0 == npc_id).map_or(0, |m| m.1)
}

pub struct Q00647InfluxOfMachines;

impl QuestScript for Q00647InfluxOfMachines {
    fn id(&self) -> i32 {
        647
    }

    fn name(&self) -> &'static str {
        "Q00647_InfluxOfMachines"
    }

    fn description(&self) -> &'static str {
        "Influx of Machines"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00647_InfluxOfMachines"
    }

    fn start_npcs(&self) -> &[i32] {
        &[GUTENHAGEN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[GUTENHAGEN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[ITEM]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "32069-02.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "32069-06.htm" && ctx.is_cond(2) {
            ctx.take_items(ITEM, -1);
            let roll = ctx.roll(90);
            if let Some(&(_, recipe)) = REWARDS.iter().find(|r| roll <= r.0) {
                ctx.give_items(recipe, 1);
            }
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => htmltext = if ctx.player_level() < MIN_LEVEL { "32069-03.htm" } else { "32069-01.htm" }.into(),
            state::STARTED => match ctx.cond() {
                1 => htmltext = "32069-04.htm".into(),
                2 => htmltext = "32069-05.htm".into(),
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(1, 3) else {
            return;
        };
        ctx.retarget(member);
        if ctx.roll(1000) < chance_of(ctx.npc_id) {
            ctx.give_items(ITEM, 1);
            if ctx.quest_items_count(ITEM) < GOAL {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
