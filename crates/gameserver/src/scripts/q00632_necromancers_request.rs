//! Quest 632: Necromancer's Request.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const MYSTERIOUS_WIZARD: i32 = 31522;
/// Monster and its drop chance of 1000 (C4): vampires give hearts, undead brains.
const HEARTS: [(i32, i32); 15] = [
    (21568, 377),
    (21569, 359),
    (21573, 389),
    (21582, 408),
    (21585, 407),
    (21586, 486),
    (21587, 401),
    (21588, 410),
    (21589, 410),
    (21590, 410),
    (21591, 491),
    (21592, 410),
    (21593, 413),
    (21594, 433),
    (21595, 410),
];
const BRAINS: [(i32, i32); 13] = [
    (21547, 471),
    (21548, 396),
    (21549, 488),
    (21550, 498),
    (21551, 442),
    (21552, 532),
    (21555, 448),
    (21556, 473),
    (21562, 464),
    (21571, 547),
    (21576, 499),
    (21577, 499),
    (21579, 514),
];
const KILL_NPCS: [i32; HEARTS.len() + BRAINS.len()] = {
    let mut ids = [0; HEARTS.len() + BRAINS.len()];
    let mut i = 0;
    while i < ids.len() {
        ids[i] = if i < HEARTS.len() {
            HEARTS[i].0
        } else {
            BRAINS[i - HEARTS.len()].0
        };
        i += 1;
    }
    ids
};
// Items
const VAMPIRE_HEART: i32 = 7542;
const ZOMBIE_BRAIN: i32 = 7543;
const MIN_LEVEL: i32 = 63;

pub struct Q00632NecromancersRequest;

impl QuestScript for Q00632NecromancersRequest {
    fn id(&self) -> i32 {
        632
    }

    fn name(&self) -> &'static str {
        "Q00632_NecromancersRequest"
    }

    fn description(&self) -> &'static str {
        "Necromancer's Request"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00632_NecromancersRequest"
    }

    fn start_npcs(&self) -> &[i32] {
        &[MYSTERIOUS_WIZARD]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[MYSTERIOUS_WIZARD]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[VAMPIRE_HEART]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "31522-03.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "31522-06.htm" {
            if ctx.quest_items_count(VAMPIRE_HEART) >= 200 {
                ctx.set_cond(1, true);
                ctx.take_items(VAMPIRE_HEART, -1);
                ctx.give_adena(120000, true);
            } else {
                htmltext = "31522-09.htm".into();
            }
        } else if event == "31522-08.htm" && ctx.is_started() {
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
                    "31522-01.htm"
                } else {
                    "31522-02.htm"
                }
                .into()
            }
            state::STARTED => {
                htmltext = if ctx.quest_items_count(VAMPIRE_HEART) >= 200 {
                    "31522-05.htm"
                } else {
                    "31522-04.htm"
                }
                .into()
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc_id = ctx.npc_id;
        if let Some(&(_, chance)) = BRAINS.iter().find(|m| m.0 == npc_id) {
            let Some(member) = ctx.random_party_member_state(-1, 3) else {
                return;
            };
            ctx.retarget(member);
            if ctx.is_started() && ctx.roll(1000) < chance {
                ctx.give_items(ZOMBIE_BRAIN, 1);
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        } else if let Some(&(_, chance)) = HEARTS.iter().find(|m| m.0 == npc_id) {
            let Some(member) = ctx.random_party_member_state(1, 3) else {
                return;
            };
            ctx.retarget(member);
            if ctx.roll(1000) < chance {
                ctx.give_items(VAMPIRE_HEART, 1);
                if ctx.quest_items_count(VAMPIRE_HEART) < 200 {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                } else {
                    ctx.set_cond(2, true);
                }
            }
        }
    }
}
