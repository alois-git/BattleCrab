//! Quest 645: Ghosts of Batur.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const KARUDA: i32 = 32017;
// Not registered as a quest item, so the player keeps it after abandoning the quest
const ITEM: i32 = 8089;
const GOAL: i64 = 180;
const MIN_LEVEL: i32 = 23;
/// Reward bypass "0".."5": item and count.
const REWARDS: [(i32, i64); 6] = [
    (1878, 18),
    (1879, 7),
    (1880, 4),
    (1881, 6),
    (1882, 10),
    (1883, 2),
];
const KILL_NPCS: [i32; 9] = [
    22007, 22009, 22010, 22011, 22012, 22013, 22014, 22015, 22016,
];

pub struct Q00645GhostsOfBatur;

impl QuestScript for Q00645GhostsOfBatur {
    fn id(&self) -> i32 {
        645
    }

    fn name(&self) -> &'static str {
        "Q00645_GhostsOfBatur"
    }

    fn description(&self) -> &'static str {
        "Ghosts of Batur"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00645_GhostsOfBatur"
    }

    fn start_npcs(&self) -> &[i32] {
        &[KARUDA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[KARUDA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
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
        if event == "32017-03.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if let Some((item, count)) = reward
            && ctx.is_cond(2)
        {
            htmltext = "32017-07.htm".into();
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
                    "32017-02.htm"
                } else {
                    "32017-01.htm"
                }
                .into()
            }
            state::STARTED => match ctx.cond() {
                1 => htmltext = "32017-04.htm".into(),
                2 => htmltext = "32017-05.htm".into(),
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_where(|ctx| ctx.is_cond(1)) else {
            return;
        };
        ctx.retarget(member);
        if ctx.roll(100) < 75 {
            ctx.give_items(ITEM, 1);
            if ctx.quest_items_count(ITEM) < GOAL {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
