//! In Search of Cloth (34) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00034_InSearchOfCloth/Q00034_InSearchOfCloth.java`.
//!
//! One of the four Formal Wear sub-quests: it only opens while
//! `Q00037_MakeFormalWear` is at cond 6.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const RADIA: i32 = 30088;
const RALFORD: i32 = 30165;
const VARAN: i32 = 30294;

// Monsters
const TRISALIM_SPIDER: i32 = 20560;
const TRISALIM_TARANTULA: i32 = 20561;

// Items
const SPINNERET: i32 = 7528;
const SUEDE: i32 = 1866;
const THREAD: i32 = 1868;
const SPIDERSILK: i32 = 7161;

// Rewards
const MYSTERIOUS_CLOTH: i32 = 7076;

pub struct Q00034InSearchOfCloth;

impl QuestScript for Q00034InSearchOfCloth {
    fn id(&self) -> i32 {
        34
    }

    fn name(&self) -> &'static str {
        "Q00034_InSearchOfCloth"
    }

    fn description(&self) -> &'static str {
        "In Search of Cloth"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00034_InSearchOfCloth"
    }

    fn start_npcs(&self) -> &[i32] {
        &[RADIA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[RADIA, RALFORD, VARAN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[TRISALIM_SPIDER, TRISALIM_TARANTULA]
    }

    fn quest_items(&self) -> &[i32] {
        &[SPINNERET, SPIDERSILK]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30088-1.htm" => {
                if ctx.is_created() && ctx.player_level() >= 60 {
                    ctx.start_quest();
                }
            }
            "30294-1.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                }
            }
            "30088-3.htm" => {
                if ctx.is_cond(2) {
                    ctx.set_cond(3, true);
                }
            }
            "30165-1.htm" => {
                if ctx.is_cond(3) {
                    ctx.set_cond(4, true);
                }
            }
            "30165-3.htm" => {
                if ctx.is_cond(5) && ctx.quest_items_count(SPINNERET) >= 10 {
                    ctx.set_cond(6, true);
                    ctx.take_items(SPINNERET, 10);
                    ctx.give_items(SPIDERSILK, 1);
                }
            }
            "30088-5.htm" => {
                if ctx.is_cond(6) {
                    if ctx.quest_items_count(SUEDE) >= 3000
                        && ctx.quest_items_count(THREAD) >= 5000
                        && ctx.has_quest_items(&[SPIDERSILK])
                    {
                        ctx.take_items(SPIDERSILK, -1);
                        ctx.take_items(SUEDE, 3000);
                        ctx.take_items(THREAD, 5000);
                        ctx.give_items(MYSTERIOUS_CLOTH, 1);
                        ctx.exit_quest(false, true);
                    } else {
                        htmltext = "30088-4a.htm".into();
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
                        "30088-0.htm"
                    } else {
                        "30088-0a.htm"
                    }
                } else {
                    "30088-0b.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    RADIA => {
                        if cond == 1 {
                            htmltext = "30088-1a.htm".into();
                        } else if cond == 2 {
                            htmltext = "30088-2.htm".into();
                        } else if cond == 3 {
                            htmltext = "30088-3a.htm".into();
                        } else if cond == 6 {
                            htmltext = if ctx.quest_items_count(SUEDE) < 3000
                                || ctx.quest_items_count(THREAD) < 5000
                                || !ctx.has_quest_items(&[SPIDERSILK])
                            {
                                "30088-4a.htm"
                            } else {
                                "30088-4.htm"
                            }
                            .into();
                        }
                    }
                    VARAN => {
                        if cond == 1 {
                            htmltext = "30294-0.htm".into();
                        } else if cond > 1 {
                            htmltext = "30294-1a.htm".into();
                        }
                    }
                    RALFORD => {
                        if cond == 3 {
                            htmltext = "30165-0.htm".into();
                        } else if cond == 4 && ctx.quest_items_count(SPINNERET) < 10 {
                            htmltext = "30165-1a.htm".into();
                        } else if cond == 5 {
                            htmltext = "30165-2.htm".into();
                        } else if cond > 5 {
                            htmltext = "30165-3a.htm".into();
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
        // getRandomPartyMember(player, 4)
        let Some(member) = ctx.random_party_member_cond(4) else {
            return;
        };
        if ctx.roll_bool() {
            ctx.retarget(member);
            ctx.give_items(SPINNERET, 1);
            if ctx.quest_items_count(SPINNERET) >= 10 {
                ctx.set_cond(5, true);
            } else {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        }
    }
}
