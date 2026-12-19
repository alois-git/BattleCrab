//! Skirmish with the Orcs (105) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00105_SkirmishWithOrcs/Q00105_SkirmishWithOrcs.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPC
const KENDELL: i32 = 30218;
// Monster
const KABOO_CHIEF_UOPH: i32 = 27059;
const KABOO_CHIEF_KRACHA: i32 = 27060;
const KABOO_CHIEF_BATOH: i32 = 27061;
const KABOO_CHIEF_TANUKIA: i32 = 27062;
const KABOO_CHIEF_TUREL: i32 = 27064;
const KABOO_CHIEF_ROKO: i32 = 27065;
const KABOO_CHIEF_KAMUT: i32 = 27067;
const KABOO_CHIEF_MURTIKA: i32 = 27068;
// Item
const KENDELL_ORDER_1: i32 = 1836;
const KENDELL_ORDER_2: i32 = 1837;
const KENDELL_ORDER_3: i32 = 1838;
const KENDELL_ORDER_4: i32 = 1839;
const KENDELL_ORDER_5: i32 = 1840;
const KENDELL_ORDER_6: i32 = 1841;
const KENDELL_ORDER_7: i32 = 1842;
const KENDELL_ORDER_8: i32 = 1843;
const KABOO_CHIEF_TORC_1: i32 = 1844;
const KABOO_CHIEF_TORC_2: i32 = 1845;
// Rewards
const SPIRITSHOT_FOR_BEGINNERS: i32 = 5790;
const SOULSHOT_NO_GRADE: i32 = 1835;
const SPIRITSHOT_NO_GRADE: i32 = 2509;
const SOULSHOT_FOR_BEGINNERS: i32 = 5789;
const RED_SUNSET_STAFF: i32 = 754;
const RED_SUNSET_SWORD: i32 = 981;
const LESSER_HEALING_POT: i32 = 1060;
const ECHO_BATTLE: i32 = 4412;
const ECHO_LOVE: i32 = 4413;
const ECHO_SOLITUDE: i32 = 4414;
const ECHO_FEAST: i32 = 4415;
const ECHO_CELEBRATION: i32 = 4416;

/// `PlayerVariables.NEWBIE_SHOTS_RECEIVED`.
const NEWBIE_SHOTS_RECEIVED: &str = "NEWBIE_SHOTS_RECEIVED";
/// `Race.ELF`.
const ELF: i32 = 1;

pub struct Q00105SkirmishWithOrcs;

impl QuestScript for Q00105SkirmishWithOrcs {
    fn id(&self) -> i32 {
        105
    }

    fn name(&self) -> &'static str {
        "Q00105_SkirmishWithOrcs"
    }

    fn description(&self) -> &'static str {
        "Skirmish with the Orcs"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00105_SkirmishWithOrcs"
    }

    fn start_npcs(&self) -> &[i32] {
        &[KENDELL]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[KENDELL]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            KABOO_CHIEF_UOPH,
            KABOO_CHIEF_KRACHA,
            KABOO_CHIEF_BATOH,
            KABOO_CHIEF_TANUKIA,
            KABOO_CHIEF_TUREL,
            KABOO_CHIEF_ROKO,
            KABOO_CHIEF_KAMUT,
            KABOO_CHIEF_MURTIKA,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            KENDELL_ORDER_1,
            KENDELL_ORDER_2,
            KENDELL_ORDER_3,
            KENDELL_ORDER_4,
            KENDELL_ORDER_5,
            KENDELL_ORDER_6,
            KENDELL_ORDER_7,
            KENDELL_ORDER_8,
            KABOO_CHIEF_TORC_1,
            KABOO_CHIEF_TORC_2,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "30218-03.htm"
            && ctx.is_created()
            && ctx.player_race() == ELF
            && ctx.player_level() >= 10
        {
            ctx.start_quest();
            let order = ctx.roll_range(1836, 1839); // Kendell's orders 1 to 4.
            ctx.give_items(order, 1);
        }

        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != ELF {
                    "30218-00.htm"
                } else if ctx.player_level() < 10 {
                    "30218-01.htm"
                } else {
                    "30218-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                if cond == 1 {
                    htmltext = "30218-05.htm".into();
                } else if cond == 2 {
                    htmltext = "30218-06.htm".into();
                    ctx.set_cond(3, true);
                    ctx.take_items(KABOO_CHIEF_TORC_1, -1);
                    ctx.take_items(KENDELL_ORDER_1, 1);
                    ctx.take_items(KENDELL_ORDER_2, 1);
                    ctx.take_items(KENDELL_ORDER_3, 1);
                    ctx.take_items(KENDELL_ORDER_4, 1);
                    let order = ctx.roll_range(1840, 1843); // Kendell's orders 5 to 8.
                    ctx.give_items(order, 1);
                } else if cond == 3 {
                    htmltext = "30218-07.htm".into();
                } else if cond == 4 {
                    htmltext = "30218-08.htm".into();
                    ctx.take_items(KABOO_CHIEF_TORC_2, -1);
                    ctx.take_items(KENDELL_ORDER_5, 1);
                    ctx.take_items(KENDELL_ORDER_6, 1);
                    ctx.take_items(KENDELL_ORDER_7, 1);
                    ctx.take_items(KENDELL_ORDER_8, 1);
                    if ctx.is_mage_class() {
                        ctx.give_items(RED_SUNSET_STAFF, 1);
                        ctx.give_items(SPIRITSHOT_NO_GRADE, 500);
                    } else {
                        ctx.give_items(RED_SUNSET_SWORD, 1);
                        ctx.give_items(SOULSHOT_NO_GRADE, 1000);
                    }

                    // Give newbie reward if player is eligible
                    if ctx.is_newbie() {
                        let mut new_player_rewards_received =
                            ctx.player_var_int(NEWBIE_SHOTS_RECEIVED, 0);
                        if new_player_rewards_received < 2 {
                            ctx.tutorial_show_question_mark(26);
                            if ctx.is_mage_class() {
                                ctx.play_tutorial_voice("tutorial_voice_027");
                                ctx.give_items(SPIRITSHOT_FOR_BEGINNERS, 3000);
                                new_player_rewards_received += 1;
                                ctx.set_player_var_int(
                                    NEWBIE_SHOTS_RECEIVED,
                                    new_player_rewards_received,
                                );
                            } else {
                                ctx.play_tutorial_voice("tutorial_voice_026");
                                ctx.give_items(SOULSHOT_FOR_BEGINNERS, 7000);
                                new_player_rewards_received += 1;
                                ctx.set_player_var_int(
                                    NEWBIE_SHOTS_RECEIVED,
                                    new_player_rewards_received,
                                );
                            }
                        }
                    }

                    ctx.reward_items(LESSER_HEALING_POT, 100);
                    ctx.give_items(ECHO_BATTLE, 10);
                    ctx.give_items(ECHO_LOVE, 10);
                    ctx.give_items(ECHO_SOLITUDE, 10);
                    ctx.give_items(ECHO_FEAST, 10);
                    ctx.give_items(ECHO_CELEBRATION, 10);
                    let player = ctx.player;
                    ctx.broadcast_social_action(player, 3);
                    ctx.exit_quest(false, true);
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }

        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }

        let npc_id = ctx.npc_id;
        match npc_id {
            KABOO_CHIEF_UOPH | KABOO_CHIEF_KRACHA | KABOO_CHIEF_BATOH | KABOO_CHIEF_TANUKIA => {
                // npcId - 25223 = itemId to verify.
                if ctx.is_cond(1) && ctx.has_quest_items(&[npc_id - 25223]) {
                    ctx.set_cond(2, true);
                    ctx.give_items(KABOO_CHIEF_TORC_1, 1);
                }
            }
            KABOO_CHIEF_TUREL | KABOO_CHIEF_ROKO => {
                // npcId - 25224 = itemId to verify.
                if ctx.is_cond(3) && ctx.has_quest_items(&[npc_id - 25224]) {
                    ctx.set_cond(4, true);
                    ctx.give_items(KABOO_CHIEF_TORC_2, 1);
                }
            }
            KABOO_CHIEF_KAMUT | KABOO_CHIEF_MURTIKA => {
                // npcId - 25225 = itemId to verify.
                if ctx.is_cond(3) && ctx.has_quest_items(&[npc_id - 25225]) {
                    ctx.set_cond(4, true);
                    ctx.give_items(KABOO_CHIEF_TORC_2, 1);
                }
            }
            _ => {}
        }
    }
}
