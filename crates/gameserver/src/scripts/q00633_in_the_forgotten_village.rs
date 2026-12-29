//! Quest 633: In the Forgotten Village.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const MINA: i32 = 31388;
// Items
const RIB_BONE: i32 = 7544;
const ZOMBIE_LIVER: i32 = 7545;
const MIN_LEVEL: i32 = 65;
/// Bone monsters: a rib bone, chance of 1,000,000.
const MOBS: [(i32, i32); 18] = [
    (21557, 328000),
    (21558, 328000),
    (21559, 337000),
    (21560, 337000),
    (21563, 342000),
    (21564, 348000),
    (21565, 351000),
    (21566, 359000),
    (21567, 359000),
    (21572, 365000),
    (21574, 383000),
    (21575, 383000),
    (21580, 385000),
    (21581, 395000),
    (21583, 397000),
    (21584, 401000),
    (21596, 359000),
    (21599, 395000),
];
/// Undead: a zombie liver, chance of 1,000,000.
const UNDEADS: [(i32, i32); 9] = [
    (21553, 347000),
    (21554, 347000),
    (21561, 450000),
    (21570, 405000),
    (21578, 501000),
    (21597, 370000),
    (21598, 441000),
    (21600, 408000),
    (21601, 411000),
];
const KILL_NPCS: [i32; 27] = {
    let mut ids = [0; 27];
    let mut i = 0;
    while i < 18 {
        ids[i] = MOBS[i].0;
        i += 1;
    }
    while i < 27 {
        ids[i] = UNDEADS[i - 18].0;
        i += 1;
    }
    ids
};

pub struct Q00633InTheForgottenVillage;

impl QuestScript for Q00633InTheForgottenVillage {
    fn id(&self) -> i32 {
        633
    }

    fn name(&self) -> &'static str {
        "Q00633_InTheForgottenVillage"
    }

    fn description(&self) -> &'static str {
        "In the Forgotten Village"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00633_InTheForgottenVillage"
    }

    fn start_npcs(&self) -> &[i32] {
        &[MINA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[MINA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[RIB_BONE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "31388-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "31388-10.htm" => {
                if ctx.is_started() {
                    ctx.take_items(RIB_BONE, -1);
                    ctx.exit_quest(true, true);
                }
            }
            "31388-09.htm" => {
                if ctx.quest_items_count(RIB_BONE) >= 200 {
                    htmltext = "31388-08.htm".into();
                    ctx.take_items(RIB_BONE, 200);
                    ctx.give_adena(25000, true);
                    ctx.add_exp_and_sp(305235, 0);
                }
                ctx.set_cond(1, true);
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
                    "31388-03.htm"
                } else {
                    "31388-01.htm"
                }
                .into()
            }
            state::STARTED => match ctx.cond() {
                1 => htmltext = "31388-06.htm".into(),
                2 => htmltext = "31388-05.htm".into(),
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc_id = ctx.npc_id;
        if let Some(&(_, chance)) = UNDEADS.iter().find(|u| u.0 == npc_id) {
            let Some(member) = ctx.random_party_member_state(-1, 3) else {
                return;
            };
            ctx.retarget(member);
            if ctx.is_started() && ctx.roll(1_000_000) < chance {
                ctx.give_items(ZOMBIE_LIVER, 1);
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        } else if let Some(&(_, chance)) = MOBS.iter().find(|m| m.0 == npc_id) {
            let Some(member) = ctx.random_party_member_cond(1) else {
                return;
            };
            ctx.retarget(member);
            if ctx.roll(1_000_000) < chance {
                ctx.give_items(RIB_BONE, 1);
                if ctx.quest_items_count(RIB_BONE) < 200 {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                } else {
                    ctx.set_cond(2, true);
                }
            }
        }
    }
}
