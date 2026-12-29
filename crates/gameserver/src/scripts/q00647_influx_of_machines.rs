//! Quest 647: Influx of Machines.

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
const REWARDS: [(i32, i32); 9] = [
    (10, 4967),
    (20, 4968),
    (30, 4970),
    (40, 4971),
    (50, 4963),
    (60, 4966),
    (70, 8310),
    (80, 8322),
    (89, 4965),
];
/// Shards come in twos (C4). In a party every member has a roll, with half the chance.
const SHARDS_PER_DROP: i64 = 2;
const SOLO_CHANCE: i32 = 40;
const PARTY_CHANCE: i32 = 20;
#[rustfmt::skip]
const KILL_NPCS: [i32; 27] = [
    22050, 22052, 22053, 22054, 22055, 22056, 22058, 22059, 22060, 22061,
    22062, 22063, 22064, 22065, 22066, 22067, 22068, 22069, 22070, 22071,
    22072, 22073, 22074, 22075, 22076, 22077, 22078,
];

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
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "32069-03.htm"
                } else {
                    "32069-01.htm"
                }
                .into()
            }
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
        let killer = ctx.player;
        let is_in_party = ctx.party_members_of(killer).is_some();
        let chance = if is_in_party {
            PARTY_CHANCE
        } else {
            SOLO_CHANCE
        };
        for member in ctx.party_near_npc_where(|ctx| ctx.is_cond(1)) {
            ctx.retarget(member);
            if ctx.roll(100) >= chance {
                continue;
            }
            ctx.give_items(ITEM, SHARDS_PER_DROP);
            if ctx.quest_items_count(ITEM) < GOAL {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
        ctx.retarget(killer);
    }
}
