//! Quest 637: Through the Gate Once More.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const FLAURON: i32 = 32010;
// Monsters
const KILL_NPCS: [i32; 3] = [21565, 21566, 21567];
// Items
const FADED_VISITOR_MARK: i32 = 8065;
const NECROMANCER_HEART: i32 = 8066;
const PAGAN_MARK: i32 = 8067;
const MARK_OF_HELLFIRE: i32 = 8273;
/// Per mille.
const DROP_CHANCE: i32 = 351;
const MIN_LEVEL: i32 = 73;
const DROP_RADIUS: i32 = 1500;

pub struct Q00637ThroughOnceMore;

impl QuestScript for Q00637ThroughOnceMore {
    fn id(&self) -> i32 {
        637
    }

    fn name(&self) -> &'static str {
        "Q00637_ThroughOnceMore"
    }

    fn description(&self) -> &'static str {
        "Through the Gate Once More"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00637_ThroughOnceMore"
    }

    fn start_npcs(&self) -> &[i32] {
        &[FLAURON]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[FLAURON]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[NECROMANCER_HEART]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "32010-04.htm"
            && ctx.is_created()
            && ctx.player_level() >= MIN_LEVEL
            && ctx.has_quest_items(&[FADED_VISITOR_MARK])
        {
            ctx.start_quest();
        } else if event == "32010-10.htm" && ctx.is_started() {
            ctx.exit_quest(true, false);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL
                    || !ctx.has_quest_items(&[FADED_VISITOR_MARK])
                {
                    "32010-01a.htm"
                } else if ctx.has_quest_items(&[PAGAN_MARK]) {
                    "32010-00.htm"
                } else {
                    "32010-01.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.is_cond(2) {
                    if ctx.quest_items_count(NECROMANCER_HEART) >= 10 {
                        htmltext = "32010-06.htm".into();
                        ctx.take_items(FADED_VISITOR_MARK, 1);
                        ctx.take_items(NECROMANCER_HEART, -1);
                        ctx.give_items(PAGAN_MARK, 1);
                        ctx.give_items(MARK_OF_HELLFIRE, 10);
                        ctx.exit_quest(true, true);
                    } else {
                        ctx.set_cond(1, false);
                    }
                } else {
                    htmltext = "32010-05.htm".into();
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let killer = ctx.player;
        for member in ctx.party_or_self() {
            ctx.retarget(member);
            if !ctx.has_qs()
                || !ctx.is_cond(1)
                || !ctx.within_3d_of_npc(member, DROP_RADIUS)
                || ctx.roll(1000) >= DROP_CHANCE
            {
                continue;
            }
            ctx.give_items(NECROMANCER_HEART, 1);
            if ctx.quest_items_count(NECROMANCER_HEART) < 10 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
        ctx.retarget(killer);
    }
}
