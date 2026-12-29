//! Quest 999: Tutorial NPCs.
//!
//! The NPCs of the tutorial. The tutorial window is quest 255
//! ([`crate::scripts::tutorial`]).
//!
//! The newbie helpers of each race (NPC type 1) give the first newbie shots and a
//! recommendation for the Blue Gemstone that the Tutorial Gremlin drops. The grand masters
//! (NPC type 0) trade the recommendation for a little SP and a gift for the class. Both
//! read and write the `Ex` and `ucMemo` of quest 255. This script's own state only keeps
//! `step` and `onlyone`.
//!
//! It never shows in the quest list.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;
use crate::scripts::tutorial::QUEST_NAME as TUTORIAL;

// Items
const RECOMMENDATION_01: i32 = 1067;
const RECOMMENDATION_02: i32 = 1068;
const LEAF_OF_MOTHERTREE: i32 = 1069;
const BLOOD_OF_JUNDIN: i32 = 1070;
const LICENSE_OF_MINER: i32 = 1498;
const VOUCHER_OF_FLAME: i32 = 1496;
const SOULSHOT_NOVICE: i32 = 5789;
const SPIRITSHOT_NOVICE: i32 = 5790;
const BLUE_GEM: i32 = 6353;
// Monster
const TUTORIAL_GREMLIN: i32 = 18342;

const TUTORIAL_SOUND: &str = "ItemSound.quest_tutorial";
const HELPER_TIMER_MS: u64 = 30000;
const GRAND_MASTER_TIMER_MS: u64 = 60000;
const MAX_LEVEL: i32 = 10;
const ORC: i32 = 3;

const NPCS: [i32; 16] = [
    30008, 30009, 30017, 30019, 30129, 30131, 30573, 30575, 30370, 30528, 30530, 30400, 30401,
    30402, 30403, 30404,
];

/// A grand master's trade: event, page, radar target, the item taken, then
/// up to two `(class id, gift, count)` class gifts (a 0 gift gives nothing).
struct Trade {
    event: &'static str,
    page: &'static str,
    radar: (i32, i32, i32),
    item: i32,
    gifts: [(i32, i32, i64); 2],
}

const TRADES: [Trade; 12] = [
    Trade {
        event: "30008_02",
        page: "30008-03.htm",
        radar: (-84058, 243239, -3730),
        item: RECOMMENDATION_01,
        gifts: [(0x00, SOULSHOT_NOVICE, 200), (0x00, 0, 0)],
    },
    Trade {
        event: "30008_04",
        page: "30008-04.htm",
        radar: (-84058, 243239, -3730),
        item: 0,
        gifts: [(0x00, 0, 0), (0x00, 0, 0)],
    },
    Trade {
        event: "30017_02",
        page: "30017-03.htm",
        radar: (-84058, 243239, -3730),
        item: RECOMMENDATION_02,
        gifts: [(0x0a, SPIRITSHOT_NOVICE, 100), (0x00, 0, 0)],
    },
    Trade {
        event: "30017_04",
        page: "30017-04.htm",
        radar: (-84058, 243239, -3730),
        item: 0,
        gifts: [(0x0a, 0, 0), (0x00, 0, 0)],
    },
    Trade {
        event: "30370_02",
        page: "30370-03.htm",
        radar: (45491, 48359, -3086),
        item: LEAF_OF_MOTHERTREE,
        gifts: [(0x19, SPIRITSHOT_NOVICE, 100), (0x12, SOULSHOT_NOVICE, 200)],
    },
    Trade {
        event: "30370_04",
        page: "30370-04.htm",
        radar: (45491, 48359, -3086),
        item: 0,
        gifts: [(0x19, 0, 0), (0x12, 0, 0)],
    },
    Trade {
        event: "30129_02",
        page: "30129-03.htm",
        radar: (12116, 16666, -4610),
        item: BLOOD_OF_JUNDIN,
        gifts: [(0x26, SPIRITSHOT_NOVICE, 100), (0x1f, SOULSHOT_NOVICE, 200)],
    },
    Trade {
        event: "30129_04",
        page: "30129-04.htm",
        radar: (12116, 16666, -4610),
        item: 0,
        gifts: [(0x26, 0, 0), (0x1f, 0, 0)],
    },
    Trade {
        event: "30528_02",
        page: "30528-03.htm",
        radar: (115642, -178046, -941),
        item: LICENSE_OF_MINER,
        gifts: [(0x35, SOULSHOT_NOVICE, 200), (0x00, 0, 0)],
    },
    Trade {
        event: "30528_04",
        page: "30528-04.htm",
        radar: (115642, -178046, -941),
        item: 0,
        gifts: [(0x35, 0, 0), (0x00, 0, 0)],
    },
    Trade {
        event: "30573_02",
        page: "30573-03.htm",
        radar: (-45067, -113549, -235),
        item: VOUCHER_OF_FLAME,
        gifts: [(0x31, SPIRITSHOT_NOVICE, 100), (0x2c, SOULSHOT_NOVICE, 200)],
    },
    Trade {
        event: "30573_04",
        page: "30573-04.htm",
        radar: (-45067, -113549, -235),
        item: 0,
        gifts: [(0x31, 0, 0), (0x2c, 0, 0)],
    },
];

/// An NPC's pages: race, pages, NPC type (0 grand master, 1 newbie helper) and the
/// recommendation of the helper. The pages of a grand master are for steps 1 to 3. Those of
/// a helper are the greeting, the fighter page, the mystic page (empty if the helper only
/// helps the other kind) and the page of step 2.
struct Talk {
    npc: i32,
    race: i32,
    pages: [&'static str; 4],
    npc_type: i32,
    item: i32,
}

const TALKS: [Talk; 16] = [
    Talk {
        npc: 30017,
        race: 0,
        pages: ["30017-01.htm", "30017-02.htm", "30017-04.htm", ""],
        npc_type: 0,
        item: 0,
    },
    Talk {
        npc: 30008,
        race: 0,
        pages: ["30008-01.htm", "30008-02.htm", "30008-04.htm", ""],
        npc_type: 0,
        item: 0,
    },
    Talk {
        npc: 30370,
        race: 1,
        pages: ["30370-01.htm", "30370-02.htm", "30370-04.htm", ""],
        npc_type: 0,
        item: 0,
    },
    Talk {
        npc: 30129,
        race: 2,
        pages: ["30129-01.htm", "30129-02.htm", "30129-04.htm", ""],
        npc_type: 0,
        item: 0,
    },
    Talk {
        npc: 30573,
        race: 3,
        pages: ["30573-01.htm", "30573-02.htm", "30573-04.htm", ""],
        npc_type: 0,
        item: 0,
    },
    Talk {
        npc: 30528,
        race: 4,
        pages: ["30528-01.htm", "30528-02.htm", "30528-04.htm", ""],
        npc_type: 0,
        item: 0,
    },
    Talk {
        npc: 30019,
        race: 0,
        pages: ["30131-01.htm", "", "30019-03a.htm", "30019-04.htm"],
        npc_type: 1,
        item: RECOMMENDATION_02,
    },
    Talk {
        npc: 30009,
        race: 0,
        pages: ["30530-01.htm", "30009-03.htm", "", "30009-04.htm"],
        npc_type: 1,
        item: RECOMMENDATION_01,
    },
    Talk {
        npc: 30400,
        race: 1,
        pages: [
            "30131-01.htm",
            "30400-03.htm",
            "30400-03a.htm",
            "30400-04.htm",
        ],
        npc_type: 1,
        item: LEAF_OF_MOTHERTREE,
    },
    Talk {
        npc: 30401,
        race: 1,
        pages: [
            "30131-01.htm",
            "30400-03.htm",
            "30400-03a.htm",
            "30400-04.htm",
        ],
        npc_type: 1,
        item: LEAF_OF_MOTHERTREE,
    },
    Talk {
        npc: 30402,
        race: 1,
        pages: [
            "30131-01.htm",
            "30400-03.htm",
            "30400-03a.htm",
            "30400-04.htm",
        ],
        npc_type: 1,
        item: LEAF_OF_MOTHERTREE,
    },
    Talk {
        npc: 30403,
        race: 1,
        pages: [
            "30131-01.htm",
            "30400-03.htm",
            "30400-03a.htm",
            "30400-04.htm",
        ],
        npc_type: 1,
        item: LEAF_OF_MOTHERTREE,
    },
    Talk {
        npc: 30131,
        race: 2,
        pages: [
            "30131-01.htm",
            "30131-03.htm",
            "30131-03a.htm",
            "30131-04.htm",
        ],
        npc_type: 1,
        item: BLOOD_OF_JUNDIN,
    },
    Talk {
        npc: 30404,
        race: 2,
        pages: [
            "30131-01.htm",
            "30131-03.htm",
            "30131-03a.htm",
            "30131-04.htm",
        ],
        npc_type: 1,
        item: BLOOD_OF_JUNDIN,
    },
    Talk {
        npc: 30575,
        race: 3,
        pages: [
            "30575-01.htm",
            "30575-03.htm",
            "30575-03a.htm",
            "30575-04.htm",
        ],
        npc_type: 1,
        item: VOUCHER_OF_FLAME,
    },
    Talk {
        npc: 30530,
        race: 4,
        pages: ["30530-01.htm", "30530-03.htm", "", "30530-04.htm"],
        npc_type: 1,
        item: LICENSE_OF_MINER,
    },
];

/// Q255's `Ex` (0 without its state).
fn tutorial_ex(ctx: &QuestCtx) -> i32 {
    ctx.other_quest_int(TUTORIAL, "Ex")
}

fn set_tutorial_var(ctx: &mut QuestCtx, var: &str, value: i32) {
    ctx.set_other_quest_var(TUTORIAL, var, value.to_string());
}

pub struct Q00999Tutorial;

impl QuestScript for Q00999Tutorial {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Q00999_Tutorial"
    }
    fn description(&self) -> &'static str {
        "Tutorial"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00999_Tutorial"
    }
    fn start_npcs(&self) -> &[i32] {
        &NPCS
    }
    fn talk_npcs(&self) -> &[i32] {
        &NPCS
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &NPCS
    }
    fn kill_npcs(&self) -> &[i32] {
        &[TUTORIAL_GREMLIN]
    }

    /// The script never shows in the quest list.
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.world.cfg.character.disable_tutorial {
            return None;
        }
        if !ctx.has_other_quest_state(TUTORIAL) {
            return Some(event.to_string());
        }
        let ex = tutorial_ex(ctx);
        // Any other event does nothing.
        let trade = TRADES.iter().find(|t| t.event == event)?;
        let (x, y, z) = trade.radar;
        if x != 0 {
            ctx.add_radar(x, y, z);
        }
        if ctx.quest_items_count(trade.item) > 0 && ctx.get_int("onlyone") == 0 {
            ctx.add_exp_and_sp(0, 50);
            let (npc, player) = (ctx.npc, ctx.player);
            ctx.start_script_timer(
                "TimerEx_GrandMaster",
                GRAND_MASTER_TIMER_MS,
                npc,
                player,
                false,
            );
            ctx.take_items(trade.item, 1);
            ctx.set_var("step", "3");
            if ex <= 3 {
                set_tutorial_var(ctx, "Ex", 4);
            }
            let class_id = ctx.player_class_id();
            let [(class1, gift1, count1), (class2, gift2, count2)] = trade.gifts;
            if class_id == class1 {
                ctx.give_items(gift1, count1);
                ctx.play_tutorial_voice(if gift1 == SPIRITSHOT_NOVICE {
                    "tutorial_voice_027"
                } else {
                    "tutorial_voice_026"
                });
            } else if class_id == class2 && gift2 != 0 {
                ctx.give_items(gift2, count2);
                ctx.play_tutorial_voice("tutorial_voice_026");
            }
            ctx.set_var("step", "4");
            ctx.set_var("onlyone", "1");
        }
        Some(trade.page.to_string())
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        if ctx.world.cfg.character.disable_tutorial || !ctx.has_other_quest_state(TUTORIAL) {
            return;
        }
        let ex = tutorial_ex(ctx);
        if name.eq_ignore_ascii_case("TimerEx_NewbieHelper") {
            if ex == 0 {
                ctx.play_tutorial_voice(if ctx.is_mage_class() {
                    "tutorial_voice_009b"
                } else {
                    "tutorial_voice_009a"
                });
                set_tutorial_var(ctx, "Ex", 1);
            } else if ex == 3 {
                ctx.play_tutorial_voice("tutorial_voice_010a");
                set_tutorial_var(ctx, "Ex", 4);
            }
        } else if name.eq_ignore_ascii_case("TimerEx_GrandMaster") && ex >= 4 {
            ctx.tutorial_show_question_mark(7);
            ctx.play_sound(TUTORIAL_SOUND);
            ctx.play_tutorial_voice("tutorial_voice_025");
        }
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        if ctx.world.cfg.character.disable_tutorial {
            return None;
        }
        ctx.ensure_qs();
        if !ctx.has_other_quest_state(TUTORIAL) || ctx.other_quest_completed(TUTORIAL) {
            ctx.show_npc_chat_window();
            return None;
        }
        let onlyone = ctx.get_int("onlyone");
        let ex = tutorial_ex(ctx);
        let step = ctx.get_int("step");
        let level = ctx.player_level();
        let npc_id = ctx.npc_id;
        let talk = TALKS.iter().find(|t| t.npc == npc_id)?;
        let mut htmltext = String::new();
        if (level >= MAX_LEVEL || onlyone != 0) && talk.npc_type == 1 {
            htmltext = "30575-05.htm".into();
        } else if onlyone == 0 && level < MAX_LEVEL {
            if ctx.player_race() == talk.race {
                htmltext = talk.pages[0].into();
                if talk.npc_type == 1 {
                    if step == 0 && ex < 0 {
                        set_tutorial_var(ctx, "Ex", 0);
                        let (npc, player) = (ctx.npc, ctx.player);
                        ctx.start_script_timer(
                            "TimerEx_NewbieHelper",
                            HELPER_TIMER_MS,
                            npc,
                            player,
                            false,
                        );
                        if !ctx.is_mage_class() {
                            htmltext = "30530-01.htm".into();
                        }
                        ctx.set_var("step", "1");
                        ctx.set_state(state::STARTED);
                    } else if step == 1 && !ctx.has_quest_items(&[talk.item]) && ex <= 2 {
                        if ctx.has_quest_items(&[BLUE_GEM]) {
                            ctx.take_items(BLUE_GEM, -1);
                            ctx.give_items(talk.item, 1);
                            ctx.set_var("step", "2");
                            set_tutorial_var(ctx, "Ex", 3);
                            let (npc, player) = (ctx.npc, ctx.player);
                            ctx.start_script_timer(
                                "TimerEx_NewbieHelper",
                                HELPER_TIMER_MS,
                                npc,
                                player,
                                false,
                            );
                            set_tutorial_var(ctx, "ucMemo", 3);
                            if ctx.is_mage_class() {
                                ctx.play_tutorial_voice("tutorial_voice_027");
                                ctx.give_items(SPIRITSHOT_NOVICE, 100);
                                htmltext = talk.pages[2].into();
                                if htmltext.is_empty() {
                                    htmltext = "<html><body>I`m sorry. I only help warriors. Please go to another Newbie Helper who may assist you.</body></html>".into();
                                }
                            } else {
                                ctx.play_tutorial_voice("tutorial_voice_026");
                                ctx.give_items(SOULSHOT_NOVICE, 200);
                                htmltext = talk.pages[1].into();
                                if htmltext.is_empty() {
                                    htmltext = "<html><body>I`m sorry. I only help mystics. Please go to another Newbie Helper who may assist you.</body></html>".into();
                                }
                            }
                        } else if ctx.is_mage_class() {
                            htmltext = if ctx.player_race() == ORC {
                                "30575-02.htm"
                            } else {
                                "30131-02.htm"
                            }
                            .into();
                        } else {
                            htmltext = "30530-02.htm".into();
                        }
                    } else if step == 2 {
                        htmltext = talk.pages[3].into();
                    }
                } else if (1..=3).contains(&step) {
                    htmltext = talk.pages[step as usize - 1].into();
                }
            }
        } else if step == 4 && level < MAX_LEVEL {
            htmltext = format!("{npc_id}-04.htm");
        }
        if htmltext.is_empty() {
            ctx.show_npc_chat_window();
            return None;
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.has_other_quest_state(TUTORIAL) {
            return;
        }
        let ex = tutorial_ex(ctx);
        if ex <= 1 {
            ctx.play_tutorial_voice("tutorial_voice_011");
            ctx.tutorial_show_question_mark(3);
            set_tutorial_var(ctx, "Ex", 2);
        }
        // This uses the value from before the change above, so the first kill never drops
        // the gem as well.
        if ex == 2 && !ctx.has_quest_items(&[BLUE_GEM]) && ctx.roll(2) == 0 {
            ctx.drop_item_from_npc(BLUE_GEM, 1);
            ctx.play_sound(TUTORIAL_SOUND);
            ctx.set_var("step", "1");
        }
    }
}
