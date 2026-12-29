//! Quest 618: Into the Flame.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const KLEIN: i32 = 31540;
const HILDA: i32 = 31271;
// Monsters
const KILL_NPCS: [i32; 12] = [
    21274, 21275, 21276, 21277, 21282, 21283, 21284, 21285, 21290, 21291, 21292, 21293,
];
// Items
const VACUALITE_ORE: i32 = 7265;
const VACUALITE: i32 = 7266;
const FLOATING_STONE: i32 = 7267;
const MIN_LEVEL: i32 = 60;

pub struct Q00618IntoTheFlame;

impl QuestScript for Q00618IntoTheFlame {
    fn id(&self) -> i32 {
        618
    }

    fn name(&self) -> &'static str {
        "Q00618_IntoTheFlame"
    }

    fn description(&self) -> &'static str {
        "Into the Flame"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00618_IntoTheFlame"
    }

    fn start_npcs(&self) -> &[i32] {
        &[KLEIN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[KLEIN, HILDA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[VACUALITE_ORE, VACUALITE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        match event {
            "31540-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "31540-05.htm" => {
                if ctx.is_cond(4) && ctx.has_quest_items(&[VACUALITE]) {
                    ctx.take_items(VACUALITE, -1);
                    ctx.give_items(FLOATING_STONE, 1);
                    ctx.exit_quest(true, true);
                }
            }
            "31271-02.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                }
            }
            "31271-05.htm" => {
                if ctx.is_cond(3) {
                    ctx.set_cond(4, true);
                    ctx.take_items(VACUALITE_ORE, -1);
                    ctx.give_items(VACUALITE, 1);
                }
            }
            _ => {}
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "31540-01.htm"
                } else {
                    "31540-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    KLEIN => {
                        htmltext = if cond == 4 {
                            "31540-04.htm"
                        } else {
                            "31540-03.htm"
                        }
                        .into()
                    }
                    HILDA => match cond {
                        1 => htmltext = "31271-01.htm".into(),
                        2 => htmltext = "31271-03.htm".into(),
                        3 => htmltext = "31271-04.htm".into(),
                        4 => htmltext = "31271-06.htm".into(),
                        _ => {}
                    },
                    _ => {}
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(2, 3) else {
            return;
        };
        if ctx.roll_bool() {
            ctx.retarget(member);
            ctx.give_items(VACUALITE_ORE, 1);
            if ctx.quest_items_count(VACUALITE_ORE) < 50 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(3, true);
            }
        }
    }
}
