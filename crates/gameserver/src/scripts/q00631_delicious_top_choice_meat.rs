//! Delicious Top Choice Meat (631) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00631_DeliciousTopChoiceMeat/Q00631_DeliciousTopChoiceMeat.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const TUNATUN: i32 = 31537;
// Item
const TOP_QUALITY_MEAT: i32 = 7546;
const MIN_LEVEL: i32 = 65;
/// Reward bypass "0".."5": item and count.
const REWARDS: [(i32, i64); 6] = [(4039, 15), (4043, 15), (4044, 15), (4040, 10), (4042, 10), (4041, 5)];
/// Monster and its drop chance of 1,000,000.
const CHANCES: [(i32, i32); 24] = [
    (21460, 601000),
    (21461, 480000),
    (21462, 447000),
    (21463, 808000),
    (21464, 447000),
    (21465, 808000),
    (21466, 447000),
    (21467, 808000),
    (21479, 477000),
    (21480, 863000),
    (21481, 477000),
    (21482, 863000),
    (21483, 477000),
    (21484, 863000),
    (21485, 477000),
    (21486, 863000),
    (21498, 509000),
    (21499, 920000),
    (21500, 509000),
    (21501, 920000),
    (21502, 509000),
    (21503, 920000),
    (21504, 509000),
    (21505, 920000),
];
const KILL_NPCS: [i32; 24] = {
    let mut ids = [0; 24];
    let mut i = 0;
    while i < ids.len() {
        ids[i] = CHANCES[i].0;
        i += 1;
    }
    ids
};

fn chance_of(npc_id: i32) -> i32 {
    CHANCES.iter().find(|c| c.0 == npc_id).map_or(0, |c| c.1)
}

pub struct Q00631DeliciousTopChoiceMeat;

impl QuestScript for Q00631DeliciousTopChoiceMeat {
    fn id(&self) -> i32 {
        631
    }

    fn name(&self) -> &'static str {
        "Q00631_DeliciousTopChoiceMeat"
    }

    fn description(&self) -> &'static str {
        "Delicious Top Choice Meat"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00631_DeliciousTopChoiceMeat"
    }

    fn start_npcs(&self) -> &[i32] {
        &[TUNATUN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[TUNATUN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[TOP_QUALITY_MEAT]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let reward = event.parse::<usize>().ok().and_then(|i| REWARDS.get(i)).copied();
        if event == "31537-03.htm" && ctx.is_created() {
            if ctx.player_level() >= MIN_LEVEL {
                ctx.start_quest();
            } else {
                htmltext = "31537-02.htm".into();
                ctx.exit_quest(true, false);
            }
        } else if let Some((item, count)) = reward
            && ctx.is_started()
        {
            if ctx.quest_items_count(TOP_QUALITY_MEAT) >= 120 {
                htmltext = "31537-06.htm".into();
                ctx.take_items(TOP_QUALITY_MEAT, -1);
                ctx.reward_items(item, count);
                ctx.exit_quest(true, true);
            } else {
                ctx.set_cond(1, false);
                htmltext = "31537-07.htm".into();
            }
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => htmltext = "31537-01.htm".into(),
            state::STARTED => match ctx.cond() {
                1 => htmltext = "31537-03a.htm".into(),
                2 => {
                    if ctx.quest_items_count(TOP_QUALITY_MEAT) >= 120 {
                        htmltext = "31537-04.htm".into();
                    } else {
                        ctx.set_cond(1, false);
                        htmltext = "31537-03a.htm".into();
                    }
                }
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
        if ctx.roll(1_000_000) < chance_of(ctx.npc_id) {
            ctx.give_items(TOP_QUALITY_MEAT, 1);
            if ctx.quest_items_count(TOP_QUALITY_MEAT) < 120 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
