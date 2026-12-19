//! An Obvious Lie (32) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00032_AnObviousLie/Q00032_AnObviousLie.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const GENTLER: i32 = 30094;
const MAXIMILIAN: i32 = 30120;
const MIKI_THE_CAT: i32 = 31706;

// Monster
const ALLIGATOR: i32 = 20135;

// Items
const SUEDE: i32 = 1866;
const THREAD: i32 = 1868;
const SPIRIT_ORE: i32 = 3031;
const MAP: i32 = 7165;
const MEDICINAL_HERB: i32 = 7166;

// Rewards
const CAT_EARS: i32 = 6843;
const RACOON_EARS: i32 = 7680;
const RABBIT_EARS: i32 = 7683;

pub struct Q00032AnObviousLie;

impl Q00032AnObviousLie {
    /// The shared body of the `cat` / `racoon` / `rabbit` events.
    fn ears(ctx: &mut QuestCtx, reward: i32) -> Option<String> {
        if (ctx.quest_items_count(THREAD) < 1000) || (ctx.quest_items_count(SUEDE) < 500) {
            Some("30094-11.htm".into())
        } else {
            ctx.take_items(SUEDE, 500);
            ctx.take_items(THREAD, 1000);
            ctx.give_items(reward, 1);
            ctx.exit_quest(false, true);
            Some("30094-14.htm".into())
        }
    }
}

impl QuestScript for Q00032AnObviousLie {
    fn id(&self) -> i32 {
        32
    }

    fn name(&self) -> &'static str {
        "Q00032_AnObviousLie"
    }

    fn description(&self) -> &'static str {
        "An Obvious Lie"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00032_AnObviousLie"
    }

    fn start_npcs(&self) -> &[i32] {
        &[MAXIMILIAN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[MAXIMILIAN, GENTLER, MIKI_THE_CAT]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[ALLIGATOR]
    }

    fn quest_items(&self) -> &[i32] {
        &[MAP, MEDICINAL_HERB]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30120-1.htm" => {
                if ctx.is_created() && ctx.player_level() >= 45 {
                    ctx.start_quest();
                }
            }
            "30094-1.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                    ctx.give_items(MAP, 1);
                }
            }
            "31706-1.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[MAP]) {
                    ctx.set_cond(3, true);
                    ctx.take_items(MAP, -1);
                }
            }
            "30094-4.htm" => {
                if ctx.is_cond(4) && ctx.quest_items_count(MEDICINAL_HERB) >= 20 {
                    ctx.set_cond(5, true);
                    ctx.take_items(MEDICINAL_HERB, 20);
                }
            }
            "30094-7.htm" => {
                if ctx.is_cond(5) {
                    if ctx.quest_items_count(SPIRIT_ORE) < 500 {
                        htmltext = "30094-5.htm".into();
                    } else {
                        ctx.set_cond(6, true);
                        ctx.take_items(SPIRIT_ORE, 500);
                    }
                }
            }
            "31706-4.htm" => {
                if ctx.is_cond(6) {
                    ctx.set_cond(7, true);
                }
            }
            "30094-10.htm" => {
                if ctx.is_cond(7) {
                    ctx.set_cond(8, true);
                }
            }
            "30094-13.htm" => {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
            }
            "cat" => {
                if ctx.is_cond(8) {
                    return Self::ears(ctx, CAT_EARS);
                }
            }
            "racoon" => {
                if ctx.is_cond(8) {
                    return Self::ears(ctx, RACOON_EARS);
                }
            }
            "rabbit" => {
                if ctx.is_cond(8) {
                    return Self::ears(ctx, RABBIT_EARS);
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
                htmltext = if ctx.player_level() < 45 {
                    "30120-0a.htm"
                } else {
                    "30120-0.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    MAXIMILIAN => {
                        htmltext = "30120-2.htm".into();
                    }
                    GENTLER => {
                        if cond == 1 {
                            htmltext = "30094-0.htm".into();
                        } else if cond == 2 || cond == 3 {
                            htmltext = "30094-2.htm".into();
                        } else if cond == 4 {
                            htmltext = "30094-3.htm".into();
                        } else if cond == 5 {
                            htmltext = if ctx.quest_items_count(SPIRIT_ORE) < 500 {
                                "30094-5.htm"
                            } else {
                                "30094-6.htm"
                            }
                            .into();
                        } else if cond == 6 {
                            htmltext = "30094-8.htm".into();
                        } else if cond == 7 {
                            htmltext = "30094-9.htm".into();
                        } else if cond == 8 {
                            htmltext = if (ctx.quest_items_count(THREAD) < 1000)
                                || (ctx.quest_items_count(SUEDE) < 500)
                            {
                                "30094-11.htm"
                            } else {
                                "30094-12.htm"
                            }
                            .into();
                        }
                    }
                    MIKI_THE_CAT => {
                        if cond == 2 {
                            htmltext = "31706-0.htm".into();
                        } else if cond > 2 && cond < 6 {
                            htmltext = "31706-2.htm".into();
                        } else if cond == 6 {
                            htmltext = "31706-3.htm".into();
                        } else if cond > 6 {
                            htmltext = "31706-5.htm".into();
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
        // getRandomPartyMemberState(killer, 3, 3, npc)
        let Some(member) = ctx.random_party_member_state(3, 3) else {
            return;
        };
        ctx.retarget(member);
        if ctx.give_item_randomly(MEDICINAL_HERB, 1, 20, 1.0, true) {
            ctx.set_cond(4, true);
        }
    }
}
