//! Necromancer's Request (632) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00632_NecromancersRequest/Q00632_NecromancersRequest.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const MYSTERIOUS_WIZARD: i32 = 31522;
// Monsters
const VAMPIRES: [i32; 14] = [21568, 21573, 21582, 21585, 21586, 21587, 21588, 21589, 21590, 21591, 21592, 21593, 21594, 21595];
const UNDEADS: [i32; 12] = [21547, 21548, 21549, 21551, 21552, 21555, 21556, 21562, 21571, 21576, 21577, 21579];
const KILL_NPCS: [i32; 26] = {
    let mut ids = [0; 26];
    let mut i = 0;
    while i < 14 {
        ids[i] = VAMPIRES[i];
        i += 1;
    }
    while i < 26 {
        ids[i] = UNDEADS[i - 14];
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
            state::CREATED => htmltext = if ctx.player_level() < MIN_LEVEL { "31522-01.htm" } else { "31522-02.htm" }.into(),
            state::STARTED => htmltext = if ctx.quest_items_count(VAMPIRE_HEART) >= 200 { "31522-05.htm" } else { "31522-04.htm" }.into(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(-1, 3) else {
            return;
        };
        ctx.retarget(member);
        if !ctx.is_started() {
            return;
        }
        // An undead gives a zombie brain 1 in 3; failing that it can still
        // give a vampire heart, as in Java.
        if UNDEADS.contains(&ctx.npc_id) && ctx.roll(100) < 33 {
            ctx.give_items(ZOMBIE_BRAIN, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            return;
        }
        if ctx.is_cond(1) && ctx.roll_bool() {
            ctx.give_items(VAMPIRE_HEART, 1);
            if ctx.quest_items_count(VAMPIRE_HEART) < 200 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
