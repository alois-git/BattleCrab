//! Spirit of Mirrors (104) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00104_SpiritOfMirrors/Q00104_SpiritOfMirrors.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const GALLINT: i32 = 30017;
const ARNOLD: i32 = 30041;
const JOHNSTONE: i32 = 30043;
const KENYOS: i32 = 30045;
// Items
const GALLINS_OAK_WAND: i32 = 748;
const WAND_SPIRITBOUND_1: i32 = 1135;
const WAND_SPIRITBOUND_2: i32 = 1136;
const WAND_SPIRITBOUND_3: i32 = 1137;
// Rewards
const SPIRITSHOT_NO_GRADE: i32 = 2509;
const SOULSHOT_NO_GRADE: i32 = 1835;
const WAND_OF_ADEPT: i32 = 747;
const SPIRITSHOT_FOR_BEGINNERS: i32 = 5790;
const SOULSHOT_FOR_BEGINNERS: i32 = 5789;
const LESSER_HEALING_POT: i32 = 1060;
const ECHO_BATTLE: i32 = 4412;
const ECHO_LOVE: i32 = 4413;
const ECHO_SOLITUDE: i32 = 4414;
const ECHO_FEAST: i32 = 4415;
const ECHO_CELEBRATION: i32 = 4416;

/// `PlayerVariables.NEWBIE_SHOTS_RECEIVED`.
const NEWBIE_SHOTS_RECEIVED: &str = "NEWBIE_SHOTS_RECEIVED";
/// `Race.HUMAN`.
const HUMAN: i32 = 0;

pub struct Q00104SpiritOfMirrors;

impl QuestScript for Q00104SpiritOfMirrors {
    fn id(&self) -> i32 {
        104
    }

    fn name(&self) -> &'static str {
        "Q00104_SpiritOfMirrors"
    }

    fn description(&self) -> &'static str {
        "Spirit of Mirrors"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00104_SpiritOfMirrors"
    }

    fn start_npcs(&self) -> &[i32] {
        &[GALLINT]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[GALLINT, ARNOLD, JOHNSTONE, KENYOS]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[27003, 27004, 27005]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            GALLINS_OAK_WAND,
            WAND_SPIRITBOUND_1,
            WAND_SPIRITBOUND_2,
            WAND_SPIRITBOUND_3,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "30017-03.htm"
            && ctx.is_created()
            && ctx.player_race() == HUMAN
            && ctx.player_level() >= 10
        {
            ctx.start_quest();
            ctx.give_items(GALLINS_OAK_WAND, 1);
            ctx.give_items(GALLINS_OAK_WAND, 1);
            ctx.give_items(GALLINS_OAK_WAND, 1);
        }

        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != HUMAN {
                    "30017-00.htm"
                } else if ctx.player_level() < 10 {
                    "30017-01.htm"
                } else {
                    "30017-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    GALLINT => {
                        if cond == 1 || cond == 2 {
                            htmltext = "30017-04.htm".into();
                        } else if cond == 3 {
                            htmltext = "30017-05.htm".into();
                            ctx.take_items(WAND_SPIRITBOUND_1, -1);
                            ctx.take_items(WAND_SPIRITBOUND_2, -1);
                            ctx.take_items(WAND_SPIRITBOUND_3, -1);
                            ctx.give_items(WAND_OF_ADEPT, 1);
                            ctx.reward_items(LESSER_HEALING_POT, 100);
                            if ctx.is_mage_class() {
                                ctx.give_items(SPIRITSHOT_NO_GRADE, 500);
                            } else {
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
                    KENYOS | JOHNSTONE | ARNOLD => {
                        htmltext = format!("{}-01.htm", ctx.npc_id);
                        if cond == 1 {
                            ctx.set_cond(2, true);
                        }
                    }
                    _ => {}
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

        // player.getInventory().getPaperdollItemId(Inventory.PAPERDOLL_RHAND)
        if ctx.equipped_weapon_id() == GALLINS_OAK_WAND {
            let (own, others) = match ctx.npc_id {
                27003 => (WAND_SPIRITBOUND_1, [WAND_SPIRITBOUND_2, WAND_SPIRITBOUND_3]),
                27004 => (WAND_SPIRITBOUND_2, [WAND_SPIRITBOUND_1, WAND_SPIRITBOUND_3]),
                27005 => (WAND_SPIRITBOUND_3, [WAND_SPIRITBOUND_1, WAND_SPIRITBOUND_2]),
                _ => return,
            };
            if !ctx.has_quest_items(&[own]) {
                ctx.take_items(GALLINS_OAK_WAND, 1);
                ctx.give_items(own, 1);
                if ctx.has_quest_items(&others) {
                    ctx.set_cond(3, true);
                } else {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
        }
    }
}
