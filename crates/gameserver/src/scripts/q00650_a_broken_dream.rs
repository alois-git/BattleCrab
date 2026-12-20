//! A Broken Dream (650) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00650_ABrokenDream/Q00650_ABrokenDream.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const GHOST: i32 = 32054;
// Monsters
const CREWMAN: i32 = 22027;
const VAGABOND: i32 = 22028;
/// Per mille.
const CREWMAN_CHANCE: i32 = 575;
const VAGABOND_CHANCE: i32 = 515;
// Item
const DREAM_FRAGMENT: i32 = 8514;
const MIN_LEVEL: i32 = 39;
const THE_OCEAN_OF_DISTANT_STARS: &str = "Q00117_TheOceanOfDistantStars";

pub struct Q00650ABrokenDream;

impl QuestScript for Q00650ABrokenDream {
    fn id(&self) -> i32 {
        650
    }

    fn name(&self) -> &'static str {
        "Q00650_ABrokenDream"
    }

    fn description(&self) -> &'static str {
        "A Broken Dream"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00650_ABrokenDream"
    }

    fn start_npcs(&self) -> &[i32] {
        &[GHOST]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[GHOST]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[CREWMAN, VAGABOND]
    }

    fn quest_items(&self) -> &[i32] {
        &[DREAM_FRAGMENT]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "32054-01a.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "32054-03.htm" => {
                if !ctx.has_quest_items(&[DREAM_FRAGMENT]) {
                    htmltext = "32054-04.htm".into();
                }
            }
            "32054-05.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
                }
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
                if ctx.other_quest_completed(THE_OCEAN_OF_DISTANT_STARS) && ctx.player_level() >= MIN_LEVEL {
                    htmltext = "32054-01.htm".into();
                } else {
                    htmltext = "32054-00.htm".into();
                    ctx.exit_quest(true, false);
                }
            }
            state::STARTED => htmltext = "32054-02.htm".into(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(-1, 3) else {
            return;
        };
        let chance = if ctx.npc_id == CREWMAN { CREWMAN_CHANCE } else { VAGABOND_CHANCE };
        if ctx.roll(1000) < chance {
            ctx.retarget(member);
            ctx.give_items(DREAM_FRAGMENT, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
