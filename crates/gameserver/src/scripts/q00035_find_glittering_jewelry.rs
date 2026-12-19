//! Find Glittering Jewelry (35) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00035_FindGlitteringJewelry/Q00035_FindGlitteringJewelry.java`.
//!
//! One of the four Formal Wear sub-quests: it only opens while
//! `Q00037_MakeFormalWear` is at cond 6.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const ELLIE: i32 = 30091;
const FELTON: i32 = 30879;

// Monster
const ALLIGATOR: i32 = 20135;

// Items
const ROUGH_JEWEL: i32 = 7162;
const ORIHARUKON: i32 = 1893;
const SILVER_NUGGET: i32 = 1873;
const THONS: i32 = 4044;

// Reward
const JEWEL_BOX: i32 = 7077;

pub struct Q00035FindGlitteringJewelry;

impl QuestScript for Q00035FindGlitteringJewelry {
    fn id(&self) -> i32 {
        35
    }

    fn name(&self) -> &'static str {
        "Q00035_FindGlitteringJewelry"
    }

    fn description(&self) -> &'static str {
        "Find Glittering Jewelry"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00035_FindGlitteringJewelry"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ELLIE]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ELLIE, FELTON]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[ALLIGATOR]
    }

    fn quest_items(&self) -> &[i32] {
        &[ROUGH_JEWEL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30091-1.htm" => {
                if ctx.is_created() && ctx.player_level() >= 60 {
                    ctx.start_quest();
                }
            }
            "30879-1.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                }
            }
            "30091-3.htm" => {
                if ctx.is_cond(3) && ctx.quest_items_count(ROUGH_JEWEL) >= 10 {
                    ctx.set_cond(4, true);
                    ctx.take_items(ROUGH_JEWEL, 10);
                }
            }
            "30091-5.htm" => {
                if ctx.is_cond(4) {
                    if ctx.quest_items_count(ORIHARUKON) >= 5
                        && ctx.quest_items_count(SILVER_NUGGET) >= 500
                        && ctx.quest_items_count(THONS) >= 150
                    {
                        ctx.take_items(ORIHARUKON, 5);
                        ctx.take_items(SILVER_NUGGET, 500);
                        ctx.take_items(THONS, 150);
                        ctx.give_items(JEWEL_BOX, 1);
                        ctx.exit_quest(false, true);
                    } else {
                        htmltext = "30091-4a.htm".into();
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
                        "30091-0.htm"
                    } else {
                        "30091-0a.htm"
                    }
                } else {
                    "30091-0b.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    ELLIE => {
                        if cond == 1 || cond == 2 {
                            htmltext = "30091-1a.htm".into();
                        } else if cond == 3 {
                            htmltext = "30091-2.htm".into();
                        } else if cond == 4 {
                            htmltext = if ctx.quest_items_count(ORIHARUKON) >= 5
                                && ctx.quest_items_count(SILVER_NUGGET) >= 500
                                && ctx.quest_items_count(THONS) >= 150
                            {
                                "30091-4.htm"
                            } else {
                                "30091-4a.htm"
                            }
                            .into();
                        }
                    }
                    FELTON => {
                        if cond == 1 {
                            htmltext = "30879-0.htm".into();
                        } else if cond > 1 {
                            htmltext = "30879-1a.htm".into();
                        }
                    }
                    _ => {}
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
        // getRandomPartyMember(player, 2)
        let Some(member) = ctx.random_party_member_cond(2) else {
            return;
        };
        if ctx.roll_bool() {
            ctx.retarget(member);
            ctx.give_items(ROUGH_JEWEL, 1);
            if ctx.quest_items_count(ROUGH_JEWEL) >= 10 {
                ctx.set_cond(3, true);
            } else {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        }
    }
}
