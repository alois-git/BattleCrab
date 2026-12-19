//! Hiding Behind the Truth (25) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00025_HidingBehindTheTruth/Q00025_HidingBehindTheTruth.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const AGRIPEL: i32 = 31348;
const BENEDICT: i32 = 31349;
const WIZARD: i32 = 31522;
const TOMBSTONE: i32 = 31531;
const LIDIA: i32 = 31532;
const BOOKSHELF: i32 = 31533;
const BOOKSHELF2: i32 = 31534;
const BOOKSHELF3: i32 = 31535;
const COFFIN: i32 = 31536;
const TRIOL: i32 = 27218;

// Items
const EARRING_OF_BLESSING: i32 = 874;
const RING_OF_BLESSING: i32 = 905;
const NECKLACE_OF_BLESSING: i32 = 936;
const MAP_FOREST_OF_THE_DEAD: i32 = 7063;
const CONTRACT: i32 = 7066;
const DRESS: i32 = 7155;
const SUSPICIOUS_TOTEM: i32 = 7156;
const GEMSTONE_KEY: i32 = 7157;
const TOTEM_DOLL: i32 = 7158;

pub struct Q00025HidingBehindTheTruth;

impl QuestScript for Q00025HidingBehindTheTruth {
    fn id(&self) -> i32 {
        25
    }

    fn name(&self) -> &'static str {
        "Q00025_HidingBehindTheTruth"
    }

    fn description(&self) -> &'static str {
        "Hiding Behind the Truth"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00025_HidingBehindTheTruth"
    }

    fn start_npcs(&self) -> &[i32] {
        &[BENEDICT]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[
            AGRIPEL, BENEDICT, BOOKSHELF, BOOKSHELF2, BOOKSHELF3, WIZARD, LIDIA, TOMBSTONE, COFFIN,
        ]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[TRIOL]
    }

    fn quest_items(&self) -> &[i32] {
        &[SUSPICIOUS_TOTEM, GEMSTONE_KEY, TOTEM_DOLL, DRESS]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "31349-02.htm" => {
                if ctx.is_created() && ctx.player_level() >= 66 {
                    ctx.start_quest();
                }
            }
            "31349-03.htm" => {
                if ctx.quest_items_count(SUSPICIOUS_TOTEM) > 0 {
                    htmltext = "31349-05.htm".into();
                } else {
                    ctx.set_cond(2, true);
                }
            }
            "31349-10.htm" => {
                if ctx.is_cond(3) {
                    ctx.set_cond(4, true);
                }
            }
            "31348-02.htm" => {
                if ctx.is_cond(4) && ctx.has_quest_items(&[SUSPICIOUS_TOTEM]) {
                    ctx.take_items(SUSPICIOUS_TOTEM, -1);
                }
            }
            "31348-07.htm" => {
                if ctx.is_cond(4) {
                    ctx.set_cond(5, true);
                    ctx.give_items(GEMSTONE_KEY, 1);
                }
            }
            "31522-04.htm" => {
                if ctx.is_cond(5) {
                    ctx.set_cond(6, true);
                }
            }
            "31535-03.htm" => {
                if ctx.get_int("step") == 0 {
                    ctx.set_var("step", "1");
                    if let Some(triol) = ctx.add_spawn(TRIOL, 59712, -47568, -2712, -1, false, 300000) {
                        ctx.broadcast_npc_text(
                            triol,
                            "That box was sealed by my master. Don't touch it!",
                        );
                        ctx.npc_set_running(triol);
                        // addDamageHate(player, 0, 999) + setIntentionAttack(player)
                        let player = ctx.player;
                        ctx.npc_attack(triol, player);
                    }
                    ctx.set_cond(7, true);
                } else if ctx.get_int("step") == 2 {
                    htmltext = "31535-04.htm".into();
                }
            }
            "31535-05.htm" => {
                if ctx.is_cond(8) && ctx.has_quest_items(&[GEMSTONE_KEY]) {
                    ctx.give_items(CONTRACT, 1);
                    ctx.take_items(GEMSTONE_KEY, -1);
                    ctx.set_cond(9, true);
                }
            }
            "31532-02.htm" => {
                if ctx.is_cond(10) && ctx.has_quest_items(&[CONTRACT]) {
                    ctx.take_items(CONTRACT, -1);
                }
            }
            "31532-06.htm" => {
                if ctx.is_cond(10) {
                    ctx.set_cond(11, true);
                }
            }
            "31531-02.htm" => {
                if ctx.is_cond(11) {
                    ctx.set_cond(12, true);
                    ctx.add_spawn(COFFIN, 60104, -35820, -664, -1, false, 20000);
                }
            }
            "31532-18.htm" => {
                if ctx.is_cond(14) {
                    ctx.set_cond(15, true);
                }
            }
            "31522-12.htm" => {
                if ctx.is_cond(15) {
                    ctx.set_cond(16, true);
                }
            }
            "31348-10.htm" => {
                if ctx.is_cond(16) && ctx.has_quest_items(&[TOTEM_DOLL]) {
                    ctx.take_items(TOTEM_DOLL, -1);
                }
            }
            "31348-15.htm" => {
                if ctx.is_cond(16) {
                    ctx.set_cond(17, true);
                }
            }
            "31348-16.htm" => {
                if ctx.is_cond(17) {
                    ctx.set_cond(18, true);
                }
            }
            "31532-20.htm" => {
                if ctx.is_cond(18) {
                    ctx.give_items(EARRING_OF_BLESSING, 1);
                    ctx.give_items(RING_OF_BLESSING, 2);
                    ctx.take_items(MAP_FOREST_OF_THE_DEAD, -1);
                    ctx.add_exp_and_sp(572277, 53750);
                    ctx.unset("cond");
                    ctx.exit_quest(false, true);
                }
            }
            "31522-15.htm" => {
                if ctx.is_cond(18) {
                    ctx.give_items(EARRING_OF_BLESSING, 1);
                    ctx.give_items(NECKLACE_OF_BLESSING, 1);
                    ctx.take_items(MAP_FOREST_OF_THE_DEAD, -1);
                    ctx.add_exp_and_sp(572277, 53750);
                    ctx.unset("cond");
                    ctx.exit_quest(false, true);
                }
            }
            _ => {}
        }

        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        let npc_id = ctx.npc_id;
        let id = ctx.state();
        let cond = ctx.cond();
        if id == state::COMPLETED {
            htmltext = ctx.already_completed_html();
        } else if id == state::CREATED {
            if npc_id == BENEDICT {
                htmltext = if ctx.other_quest_completed("Q00024_InhabitantsOfTheForestOfTheDead")
                    && ctx.player_level() >= 66
                {
                    "31349-01.htm"
                } else {
                    "31349-00.htm"
                }
                .into();
            }
        } else if id == state::STARTED {
            if npc_id == BENEDICT {
                if cond == 1 {
                    htmltext = "31349-02.htm".into();
                } else if cond == 2 || cond == 3 {
                    htmltext = "31349-04.htm".into();
                } else if cond == 4 {
                    htmltext = "31349-10.htm".into();
                }
            } else if npc_id == WIZARD {
                if cond == 2 {
                    htmltext = "31522-01.htm".into();
                    ctx.set_cond(3, true);
                    ctx.give_items(SUSPICIOUS_TOTEM, 1);
                } else if cond == 3 {
                    htmltext = "31522-02.htm".into();
                } else if cond == 5 {
                    htmltext = "31522-03.htm".into();
                } else if cond == 6 {
                    htmltext = "31522-04.htm".into();
                } else if cond == 9 {
                    htmltext = "31522-05.htm".into();
                    ctx.set_cond(10, true);
                } else if cond == 10 {
                    htmltext = "31522-05.htm".into();
                } else if cond == 15 {
                    htmltext = "31522-06.htm".into();
                } else if cond == 16 {
                    htmltext = "31522-13.htm".into();
                } else if cond == 17 {
                    htmltext = "31522-16.htm".into();
                } else if cond == 18 {
                    htmltext = "31522-14.htm".into();
                }
            } else if npc_id == AGRIPEL {
                if cond == 4 {
                    htmltext = "31348-01.htm".into();
                } else if cond == 5 {
                    htmltext = "31348-08.htm".into();
                } else if cond == 16 {
                    htmltext = "31348-09.htm".into();
                } else if cond == 17 {
                    htmltext = "31348-17.htm".into();
                } else if cond == 18 {
                    htmltext = "31348-18.htm".into();
                }
            } else if npc_id == BOOKSHELF {
                if cond == 6 {
                    htmltext = "31533-01.htm".into();
                }
            } else if npc_id == BOOKSHELF2 {
                if cond == 6 {
                    htmltext = "31534-01.htm".into();
                }
            } else if npc_id == BOOKSHELF3 {
                if (6..=8).contains(&cond) {
                    htmltext = "31535-01.htm".into();
                } else if cond == 9 {
                    htmltext = "31535-06.htm".into();
                }
            } else if npc_id == LIDIA {
                if cond == 10 {
                    htmltext = "31532-01.htm".into();
                } else if cond == 11 || cond == 12 {
                    htmltext = "31532-06.htm".into();
                } else if cond == 13 {
                    htmltext = "31532-07.htm".into();
                    ctx.set_cond(14, false);
                    ctx.take_items(DRESS, -1);
                } else if cond == 14 {
                    htmltext = "31532-08.htm".into();
                } else if cond == 15 {
                    htmltext = "31532-18.htm".into();
                } else if cond == 17 {
                    htmltext = "31532-19.htm".into();
                } else if cond == 18 {
                    htmltext = "31532-21.htm".into();
                }
            } else if npc_id == TOMBSTONE {
                if cond == 11 || cond == 12 {
                    htmltext = "31531-01.htm".into();
                } else if cond == 13 {
                    htmltext = "31531-03.htm".into();
                }
            } else if npc_id == COFFIN && cond == 12 {
                htmltext = "31536-01.htm".into();
                ctx.give_items(DRESS, 1);
                ctx.set_cond(13, true);
                ctx.delete_npc();
            }
        }

        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }

        if ctx.is_cond(7) {
            ctx.set_cond(8, true);
            ctx.npc_say_text(
                "You've ended my immortal life! You've protected by the feudal lord, aren't you?",
            );
            ctx.give_items(TOTEM_DOLL, 1);
            ctx.set_var("step", "2");
        }
    }
}
