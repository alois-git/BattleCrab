//! Attack Sailren! (641) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00641_AttackSailren/Q00641_AttackSailren.java`.
//!
//! Reference port for: another quest's state as a start gate (`Q00126`
//! completed), a 5 % party drop credited through `getRandomPartyMemberState`,
//! and a visual `MagicSkillUse` broadcast by the NPC at the turn-in.
//! Repeatable; the Gazkh is the Sailren raid key.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const STATUE: i32 = 32109;

// Quest Item
const GAZKH_FRAGMENT: i32 = 8782;
const GAZKH: i32 = 8784;

/// `Q00126_TheNameOfEvil2.class.getSimpleName()`.
const NAME_OF_EVIL_2: &str = "Q00126_TheNameOfEvil2";

pub struct Q00641AttackSailren;

impl QuestScript for Q00641AttackSailren {
    fn id(&self) -> i32 {
        641
    }

    fn name(&self) -> &'static str {
        "Q00641_AttackSailren"
    }

    fn description(&self) -> &'static str {
        "Attack Sailren!"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00641_AttackSailren"
    }

    fn start_npcs(&self) -> &[i32] {
        &[STATUE]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[STATUE]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[22196, 22197, 22198, 22199, 22218, 22223]
    }

    fn quest_items(&self) -> &[i32] {
        &[GAZKH_FRAGMENT]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        // `player.getQuestState(getName()) == null → return null` (not the
        // event: this script shows nothing to a player without a state).
        if !ctx.has_qs() {
            return None;
        }

        let mut htmltext = event.to_string();

        if event == "32109-5.htm" && ctx.is_created() {
            ctx.start_quest();
        } else if event == "32109-8.htm" {
            if ctx.quest_items_count(GAZKH_FRAGMENT) >= 30 {
                let (npc, player) = (ctx.npc, ctx.player);
                ctx.cast_visual_at(npc, player, 5089, 1, 3000);
                ctx.take_items(GAZKH_FRAGMENT, -1);
                ctx.give_items(GAZKH, 1);
                ctx.exit_quest(true, true);
            } else {
                htmltext = "32109-6.htm".into();
                ctx.set_cond(1, false);
            }
        }

        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 77 {
                    "32109-3.htm"
                } else if ctx.other_quest_completed(NAME_OF_EVIL_2) {
                    "32109-1.htm"
                } else {
                    "32109-2.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                if cond == 1 {
                    htmltext = "32109-5.htm".into();
                } else if cond == 2 {
                    htmltext = "32109-7.htm".into();
                }
            }
            _ => {}
        }

        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(1, 3) else {
            return;
        };
        ctx.retarget(member);
        if !ctx.has_qs() {
            return;
        }

        if ctx.roll(100) < 5 {
            ctx.give_items(GAZKH_FRAGMENT, 1);
            if ctx.quest_items_count(GAZKH_FRAGMENT) < 30 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
