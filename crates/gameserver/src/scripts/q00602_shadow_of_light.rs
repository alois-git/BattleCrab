//! Shadow of Light (602) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00602_ShadowOfLight/Q00602_ShadowOfLight.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const EYE_OF_ARGOS: i32 = 31683;
// Monsters
const BUFFALO_SLAVE: i32 = 21299;
const GRENDEL_SLAVE: i32 = 21304;
// Items
const EYE_OF_DARKNESS: i32 = 7189;
const MIN_LEVEL: i32 = 68;
/// Reward item (0 = none), adena, exp, sp, and the roll (of 100) it is
/// below.
const REWARDS: [(i32, i64, i64, i64, i32); 4] = [
    (6699, 40000, 120000, 20000, 20),
    (6698, 60000, 110000, 15000, 40),
    (6700, 40000, 150000, 10000, 50),
    (0, 100000, 140000, 11250, 100),
];

pub struct Q00602ShadowOfLight;

impl QuestScript for Q00602ShadowOfLight {
    fn id(&self) -> i32 {
        602
    }

    fn name(&self) -> &'static str {
        "Q00602_ShadowOfLight"
    }

    fn description(&self) -> &'static str {
        "Shadow of Light"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00602_ShadowOfLight"
    }

    fn start_npcs(&self) -> &[i32] {
        &[EYE_OF_ARGOS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[EYE_OF_ARGOS]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[BUFFALO_SLAVE, GRENDEL_SLAVE]
    }

    fn quest_items(&self) -> &[i32] {
        &[EYE_OF_DARKNESS]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "31683-02.htm" && ctx.is_created() {
            if ctx.player_level() < MIN_LEVEL {
                htmltext = "31683-02a.htm".into();
            } else {
                ctx.start_quest();
            }
        } else if event == "31683-05.htm" && ctx.is_cond(2) {
            ctx.take_items(EYE_OF_DARKNESS, -1);
            let random = ctx.roll(100);
            if let Some(&(item, adena, exp, sp, _)) = REWARDS.iter().find(|r| random < r.4) {
                ctx.give_adena(adena, true);
                if item != 0 {
                    ctx.give_items(item, 3);
                }
                ctx.add_exp_and_sp(exp, sp);
            }
            ctx.exit_quest(true, true);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => htmltext = "31683-01.htm".into(),
            state::STARTED => match ctx.cond() {
                1 => htmltext = "31683-03.htm".into(),
                2 => htmltext = "31683-04.htm".into(),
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
        let chance = if ctx.npc_id == BUFFALO_SLAVE { 45 } else { 50 };
        if ctx.roll(100) < chance {
            ctx.retarget(member);
            ctx.give_items(EYE_OF_DARKNESS, 1);
            if ctx.quest_items_count(EYE_OF_DARKNESS) < 100 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
