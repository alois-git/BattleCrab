//! Make a Sewing Kit (36) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00036_MakeASewingKit/Q00036_MakeASewingKit.java`.
//!
//! One of the four Formal Wear sub-quests: it only opens while
//! `Q00037_MakeFormalWear` is at cond 6.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const FERRIS: i32 = 30847;

// Monster
const IRON_GOLEM: i32 = 20566;

// Items
const REINFORCED_STEEL: i32 = 7163;
const ARTISANS_FRAME: i32 = 1891;
const ORIHARUKON: i32 = 1893;

// Reward
const SEWING_KIT: i32 = 7078;

pub struct Q00036MakeASewingKit;

impl QuestScript for Q00036MakeASewingKit {
    fn id(&self) -> i32 {
        36
    }

    fn name(&self) -> &'static str {
        "Q00036_MakeASewingKit"
    }

    fn description(&self) -> &'static str {
        "Make a Sewing Kit"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00036_MakeASewingKit"
    }

    fn start_npcs(&self) -> &[i32] {
        &[FERRIS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[FERRIS]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[IRON_GOLEM]
    }

    fn quest_items(&self) -> &[i32] {
        &[REINFORCED_STEEL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30847-1.htm" => {
                if ctx.is_created() && ctx.player_level() >= 60 {
                    ctx.start_quest();
                }
            }
            "30847-3.htm" => {
                if ctx.is_cond(2) && ctx.quest_items_count(REINFORCED_STEEL) >= 5 {
                    ctx.set_cond(3, true);
                    ctx.take_items(REINFORCED_STEEL, 5);
                }
            }
            "30847-5.htm" => {
                if ctx.is_cond(3) {
                    if ctx.quest_items_count(ORIHARUKON) >= 10
                        && ctx.quest_items_count(ARTISANS_FRAME) >= 10
                    {
                        ctx.take_items(ARTISANS_FRAME, 10);
                        ctx.take_items(ORIHARUKON, 10);
                        ctx.give_items(SEWING_KIT, 1);
                        ctx.exit_quest(false, true);
                    } else {
                        htmltext = "30847-4a.htm".into();
                    }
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
                htmltext = if ctx.player_level() >= 60 {
                    if ctx.other_quest_cond("Q00037_MakeFormalWear") == 6 {
                        "30847-0.htm"
                    } else {
                        "30847-0a.htm"
                    }
                } else {
                    "30847-0b.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                if cond == 1 {
                    htmltext = "30847-1a.htm".into();
                } else if cond == 2 {
                    htmltext = "30847-2.htm".into();
                } else if cond == 3 {
                    htmltext = if ctx.quest_items_count(ORIHARUKON) < 10
                        || ctx.quest_items_count(ARTISANS_FRAME) < 10
                    {
                        "30847-4a.htm"
                    } else {
                        "30847-4.htm"
                    }
                    .into();
                }
            }
            state::COMPLETED => {
                htmltext = ctx.already_completed_html();
            }
            _ => {}
        }

        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        // getRandomPartyMember(player, 1)
        let Some(member) = ctx.random_party_member_cond(1) else {
            return;
        };
        if ctx.roll_bool() {
            ctx.retarget(member);
            ctx.give_items(REINFORCED_STEEL, 1);
            if ctx.quest_items_count(REINFORCED_STEEL) >= 5 {
                ctx.set_cond(2, true);
            } else {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        }
    }
}
