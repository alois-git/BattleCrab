//! Quest 646: Signs of Revolt.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const TORRANT: i32 = 32016;
// Item
const ITEM: i32 = 8087;
const GOAL: i64 = 180;
const MIN_LEVEL: i32 = 40;
/// Reward bypass "0".."3": item and count.
const REWARDS: [(i32, i64); 4] = [(1880, 9), (1881, 12), (1882, 20), (57, 21600)];
/// Monster and its drop chance per mille.
const MOBS: [(i32, i32); 19] = [
    (22029, 722),
    (22030, 755),
    (22031, 695),
    (22032, 874),
    (22033, 119),
    (22034, 26),
    (22035, 119),
    (22036, 788),
    (22037, 868),
    (22038, 40),
    (22039, 86),
    (22040, 834),
    (22041, 391),
    (22042, 272),
    (22043, 391),
    (22044, 980),
    (22045, 298),
    (22047, 285),
    (22049, 371),
];
const KILL_NPCS: [i32; 19] = {
    let mut ids = [0; 19];
    let mut i = 0;
    while i < 19 {
        ids[i] = MOBS[i].0;
        i += 1;
    }
    ids
};

fn chance_of(npc_id: i32) -> i32 {
    MOBS.iter().find(|m| m.0 == npc_id).map_or(0, |m| m.1)
}

pub struct Q00646SignsOfRevolt;

impl QuestScript for Q00646SignsOfRevolt {
    fn id(&self) -> i32 {
        646
    }

    fn name(&self) -> &'static str {
        "Q00646_SignsOfRevolt"
    }

    fn description(&self) -> &'static str {
        "Signs of Revolt"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00646_SignsOfRevolt"
    }

    fn start_npcs(&self) -> &[i32] {
        &[TORRANT]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[TORRANT]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[ITEM]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let reward = event
            .parse::<usize>()
            .ok()
            .and_then(|i| REWARDS.get(i))
            .copied();
        if event == "32016-03.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if let Some((item, count)) = reward
            && ctx.is_cond(2)
        {
            htmltext = "32016-07.htm".into();
            ctx.take_items(ITEM, -1);
            ctx.give_items(item, count);
            ctx.exit_quest(true, true);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "32016-02.htm"
                } else {
                    "32016-01.htm"
                }
                .into()
            }
            state::STARTED => match ctx.cond() {
                1 => htmltext = "32016-04.htm".into(),
                2 => htmltext = "32016-05.htm".into(),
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
