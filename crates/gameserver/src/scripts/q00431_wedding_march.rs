//! Wedding March (431) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00431_WeddingMarch/Q00431_WeddingMarch.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const KANTABILON: i32 = 31042;
// Monsters
const LIENRIK: i32 = 20786;
const LIENRIK_LAD: i32 = 20787;
// Items
const SILVER_CRYSTAL: i32 = 7540;
const WEDDING_ECHO_CRYSTAL: i32 = 7062;
const MIN_LEVEL: i32 = 38;
const CRYSTALS_NEEDED: i64 = 50;

pub struct Q00431WeddingMarch;

impl QuestScript for Q00431WeddingMarch {
    fn id(&self) -> i32 {
        431
    }

    fn name(&self) -> &'static str {
        "Q00431_WeddingMarch"
    }

    fn description(&self) -> &'static str {
        "Wedding March"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00431_WeddingMarch"
    }

    fn start_npcs(&self) -> &[i32] {
        &[KANTABILON]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[KANTABILON]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[LIENRIK, LIENRIK_LAD]
    }

    fn quest_items(&self) -> &[i32] {
        &[SILVER_CRYSTAL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "31042-02.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "31042-05.htm" {
            if ctx.quest_items_count(SILVER_CRYSTAL) < CRYSTALS_NEEDED {
                htmltext = "31042-03.htm".into();
            } else {
                ctx.take_items(SILVER_CRYSTAL, -1);
                ctx.give_items(WEDDING_ECHO_CRYSTAL, 25);
                ctx.exit_quest(true, true);
            }
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL { "31042-00.htm" } else { "31042-01.htm" }.into();
            }
            state::STARTED => match ctx.cond() {
                1 => htmltext = "31042-02.htm".into(),
                2 => {
                    htmltext = if ctx.quest_items_count(SILVER_CRYSTAL) < CRYSTALS_NEEDED {
                        "31042-03.htm"
                    } else {
                        "31042-04.htm"
                    }
                    .into();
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
        if ctx.roll_bool() {
            ctx.retarget(member);
            ctx.give_items(SILVER_CRYSTAL, 1);
            if ctx.quest_items_count(SILVER_CRYSTAL) < CRYSTALS_NEEDED {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
