//! Resurrection of an Old Manager (114) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00114_ResurrectionOfAnOldManager/Q00114_ResurrectionOfAnOldManager.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const NEWYEAR: i32 = 31961;
const YUMI: i32 = 32041;
const STONE: i32 = 32046;
const WENDY: i32 = 32047;
const BOX: i32 = 32050;
// Monsters
const GOLEM: i32 = 27318;
// Items
const LETTER: i32 = 8288;
const DETECTOR: i32 = 8090;
const DETECTOR_2: i32 = 8091;
const STARSTONE: i32 = 8287;
const STARSTONE_2: i32 = 8289;
/// Adena.
const ADENA: i32 = 57;

/// `Q00121_PavelTheGiant.class.getSimpleName()`.
const Q00121_PAVEL_THE_GIANT: &str = "Q00121_PavelTheGiant";
/// `ExShowScreenMessage.TOP_CENTER`.
const TOP_CENTER: i32 = 2;

pub struct Q00114ResurrectionOfAnOldManager;

impl QuestScript for Q00114ResurrectionOfAnOldManager {
    fn id(&self) -> i32 {
        114
    }

    fn name(&self) -> &'static str {
        "Q00114_ResurrectionOfAnOldManager"
    }

    fn description(&self) -> &'static str {
        "Resurrection of an Old Manager"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00114_ResurrectionOfAnOldManager"
    }

    fn start_npcs(&self) -> &[i32] {
        &[YUMI]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[YUMI, WENDY, BOX, STONE, NEWYEAR]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[GOLEM]
    }

    fn quest_items(&self) -> &[i32] {
        &[LETTER, DETECTOR, DETECTOR_2, STARSTONE, STARSTONE_2]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "32041-02.htm" => {
                if ctx.is_created() && ctx.player_level() >= 49 {
                    ctx.start_quest();
                    ctx.set_var("golemSpawned", "0");
                }
            }
            "32041-06.htm" => {
                ctx.set_var("talk", "1");
            }
            "32041-07.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                    ctx.set_var("talk", "0");
                }
            }
            "32041-10.htm" => {
                let choice = ctx.get_int("choice");
                if choice == 1 {
                    htmltext = "32041-10.htm".into();
                } else if choice == 2 {
                    htmltext = "32041-10a.htm".into();
                } else if choice == 3 {
                    htmltext = "32041-10b.htm".into();
                }
            }
            "32041-11.htm" => {
                ctx.set_var("talk", "1");
            }
            "32041-18.htm" => {
                ctx.set_var("talk", "2");
            }
            "32041-20.htm" => {
                if ctx.cond() >= 3 && ctx.cond() <= 5 {
                    ctx.set_cond(6, true);
                    ctx.set_var("talk", "0");
                }
            }
            "32041-25.htm" => {
                if ctx.is_cond(16) {
                    ctx.set_cond(17, true);
                    ctx.give_items(DETECTOR, 1);
                }
            }
            "32041-28.htm" => {
                if ctx.is_cond(19) && ctx.has_quest_items(&[DETECTOR_2]) {
                    ctx.set_var("talk", "1");
                    ctx.take_items(DETECTOR_2, -1);
                }
            }
            "32041-31.htm" => {
                if ctx.get_int("choice") > 1 {
                    htmltext = "32041-37.htm".into();
                }
            }
            "32041-32.htm" => {
                if ctx.is_cond(20) {
                    ctx.set_cond(21, true);
                    ctx.give_items(LETTER, 1);
                }
            }
            "32041-36.htm" => {
                if ctx.is_cond(19) {
                    ctx.set_cond(20, true);
                }
            }
            "32046-02.htm" => {
                if ctx.is_cond(18) {
                    ctx.set_cond(19, true);
                }
            }
            "32046-06.htm" => {
                if ctx.is_cond(27) {
                    ctx.add_exp_and_sp(410358, 32060);
                    ctx.exit_quest(false, true);
                }
            }
            "32047-01.htm" => {
                let talk = ctx.get_int("talk");
                let talk1 = ctx.get_int("talk1");
                if talk == 1 && talk1 == 1 {
                    htmltext = "32047-04.htm".into();
                } else if talk == 2 && talk1 == 2 && ctx.get_int("talk2") == 2 {
                    htmltext = "32047-08.htm".into();
                }
            }
            "32047-02.htm" => {
                if ctx.get_int("talk") == 0 {
                    ctx.set_var("talk", "1");
                }
            }
            "32047-03.htm" => {
                if ctx.get_int("talk1") == 0 {
                    ctx.set_var("talk1", "1");
                }
            }
            "32047-05.htm" => {
                if ctx.is_cond(2) {
                    ctx.set_cond(3, true);
                    ctx.set_var("talk", "0");
                    ctx.set_var("choice", "1");
                    ctx.unset("talk1");
                }
            }
            "32047-06.htm" => {
                if ctx.is_cond(2) {
                    ctx.set_cond(4, true);
                    ctx.set_var("talk", "0");
                    ctx.set_var("choice", "2");
                    ctx.unset("talk1");
                }
            }
            "32047-07.htm" => {
                if ctx.is_cond(2) {
                    ctx.set_cond(5, true);
                    ctx.set_var("talk", "0");
                    ctx.set_var("choice", "3");
                    ctx.unset("talk1");
                }
            }
            "32047-13.htm" => {
                if ctx.is_cond(6) {
                    ctx.set_cond(7, true);
                }
            }
            "32047-13a.htm" => {
                if ctx.is_cond(6) {
                    ctx.set_cond(10, true);
                }
            }
            "32047-15.htm" => {
                if ctx.get_int("talk") == 0 {
                    ctx.set_var("talk", "1");
                }
            }
            "32047-15a.htm" => {
                if ctx.get_int("golemSpawned") == 0 {
                    // Java dereferences the spawn unchecked; a refused spawn
                    // (no template) is skipped here.
                    if let Some(golem) = ctx.add_spawn(GOLEM, 96977, -110625, -3322, 0, true, 0) {
                        let name = ctx.player_name();
                        ctx.broadcast_npc_text(
                            golem,
                            &format!("You, {name}, you attacked Wendy. Prepare to die!"),
                        );
                        let player = ctx.player;
                        ctx.npc_attack(golem, player);
                        ctx.set_var("golemSpawned", "1");
                        ctx.start_script_timer("golemDespawn", 900000, golem, player, false);
                    }
                } else {
                    htmltext = "32047-19a.htm".into();
                }
            }
            "32047-17a.htm" => {
                if ctx.is_cond(11) {
                    ctx.set_cond(12, true);
                }
            }
            "32047-20.htm" => {
                ctx.set_var("talk", "2");
            }
            "32047-23.htm" => {
                if ctx.is_cond(12) {
                    ctx.set_cond(13, true);
                    ctx.set_var("talk", "0");
                }
            }
            "32047-25.htm" => {
                if ctx.is_cond(14) && ctx.has_quest_items(&[STARSTONE]) {
                    ctx.set_cond(15, true);
                    ctx.take_items(STARSTONE, -1);
                }
            }
            "32047-30.htm" => {
                ctx.set_var("talk", "2");
            }
            "32047-33.htm" => {
                let cond = ctx.cond();
                if cond == 7 {
                    ctx.set_cond(8, true);
                    ctx.set_var("talk", "0");
                } else if cond == 8 {
                    ctx.set_cond(9, true);
                    htmltext = "32047-34.htm".into();
                }
            }
            "32047-34.htm" => {
                if ctx.is_cond(8) {
                    ctx.set_cond(9, true);
                }
            }
            "32047-38.htm" => {
                if ctx.is_started() {
                    if ctx.quest_items_count(ADENA) >= 3000 {
                        ctx.set_cond(26, true);
                        ctx.take_items(ADENA, 3000);
                        ctx.give_items(STARSTONE_2, 1);
                    } else {
                        htmltext = "32047-39.htm".into();
                    }
                }
            }
            "32050-02.htm" => {
                ctx.set_var("talk", "1");
                ctx.play_sound(QuestSound::ITEMSOUND_ARMOR_WOOD);
            }
            "32050-04.htm" => {
                if ctx.is_cond(13) {
                    ctx.set_cond(14, true);
                    ctx.set_var("talk", "0");
                    ctx.give_items(STARSTONE, 1);
                }
            }
            "31961-02.htm" => {
                if ctx.is_cond(21) && ctx.has_quest_items(&[LETTER]) {
                    ctx.set_cond(22, true);
                    ctx.take_items(LETTER, -1);
                    ctx.give_items(STARSTONE_2, 1);
                }
            }
            _ => {}
        }

        Some(htmltext)
    }

    fn on_timer(&self, ctx: &mut QuestCtx, event: &str) {
        if !ctx.has_qs() {
            return;
        }
        if event == "golemDespawn" {
            ctx.unset("golemSpawned");
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                htmltext = if !ctx.other_quest_completed(Q00121_PAVEL_THE_GIANT)
                    || ctx.player_level() < 49
                {
                    "32041-00.htm"
                } else {
                    "32041-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                let talk = ctx.get_int("talk");
                match ctx.npc_id {
                    YUMI => {
                        if cond == 1 {
                            htmltext = if talk == 0 {
                                "32041-02.htm"
                            } else {
                                "32041-06.htm"
                            }
                            .into();
                        } else if cond == 2 {
                            htmltext = "32041-08.htm".into();
                        } else if cond > 2 && cond < 6 {
                            htmltext = if talk == 0 {
                                "32041-09.htm"
                            } else if talk == 1 {
                                "32041-11.htm"
                            } else {
                                "32041-18.htm"
                            }
                            .into();
                        } else if cond == 6 {
                            htmltext = "32041-21.htm".into();
                        } else if cond == 9 || cond == 12 || cond == 16 {
                            htmltext = "32041-22.htm".into();
                        } else if cond == 17 {
                            htmltext = "32041-26.htm".into();
                        } else if cond == 19 {
                            htmltext = if talk == 0 {
                                "32041-27.htm"
                            } else {
                                "32041-28.htm"
                            }
                            .into();
                        } else if cond == 20 {
                            htmltext = "32041-36.htm".into();
                        } else if cond == 21 {
                            htmltext = "32041-33.htm".into();
                        } else if cond == 22 || cond == 26 {
                            htmltext = "32041-34.htm".into();
                            ctx.set_cond(27, true);
                        } else if cond == 27 {
                            htmltext = "32041-35.htm".into();
                        }
                    }
                    WENDY => {
                        if cond == 2 {
                            if talk == 0 && ctx.get_int("talk1") == 0 {
                                htmltext = "32047-01.htm".into();
                            } else if talk == 1 && ctx.get_int("talk1") == 1 {
                                htmltext = "32047-04.htm".into();
                            }
                        } else if cond == 3 {
                            htmltext = "32047-09.htm".into();
                        } else if cond == 4 || cond == 5 {
                            htmltext = "32047-09a.htm".into();
                        } else if cond == 6 {
                            let choice = ctx.get_int("choice");
                            if choice == 1 {
                                if talk == 0 {
                                    htmltext = "32047-10.htm".into();
                                } else if talk == 1 {
                                    htmltext = "32047-20.htm".into();
                                }
                            } else if choice == 2 {
                                htmltext = "32047-10a.htm".into();
                            } else if choice == 3 {
                                htmltext = if talk == 0 {
                                    "32047-14.htm"
                                } else if talk == 1 {
                                    "32047-15.htm"
                                } else {
                                    "32047-20.htm"
                                }
                                .into();
                            }
                        } else if cond == 7 {
                            htmltext = if talk == 0 {
                                "32047-14.htm"
                            } else if talk == 1 {
                                "32047-15.htm"
                            } else {
                                "32047-20.htm"
                            }
                            .into();
                        } else if cond == 8 {
                            htmltext = "32047-30.htm".into();
                        } else if cond == 9 {
                            htmltext = "32047-27.htm".into();
                        } else if cond == 10 {
                            htmltext = "32047-14a.htm".into();
                        } else if cond == 11 {
                            htmltext = "32047-16a.htm".into();
                        } else if cond == 12 {
                            htmltext = "32047-18a.htm".into();
                        } else if cond == 13 {
                            htmltext = "32047-23.htm".into();
                        } else if cond == 14 {
                            htmltext = "32047-24.htm".into();
                        } else if cond == 15 {
                            htmltext = "32047-26.htm".into();
                            ctx.set_cond(16, true);
                        } else if cond == 16 {
                            htmltext = "32047-27.htm".into();
                        } else if cond == 20 {
                            htmltext = "32047-35.htm".into();
                        } else if cond == 26 {
                            htmltext = "32047-40.htm".into();
                        }
                    }
                    BOX => {
                        if cond == 13 {
                            htmltext = if talk == 0 {
                                "32050-01.htm"
                            } else {
                                "32050-03.htm"
                            }
                            .into();
                        } else if cond == 14 {
                            htmltext = "32050-05.htm".into();
                        }
                    }
                    STONE => {
                        if cond == 17 {
                            ctx.set_cond(18, true);
                            ctx.take_items(DETECTOR, -1);
                            ctx.give_items(DETECTOR_2, 1);
                            ctx.show_screen_message(
                                "The radio signal detector is responding. # A suspicious pile of stones catches your eye.",
                                TOP_CENTER,
                                4500,
                            );
                            return None;
                        } else if cond == 18 {
                            htmltext = "32046-01.htm".into();
                        } else if cond == 19 {
                            htmltext = "32046-02.htm".into();
                        } else if cond == 27 {
                            htmltext = "32046-03.htm".into();
                        }
                    }
                    NEWYEAR => {
                        if cond == 21 {
                            htmltext = "31961-01.htm".into();
                        } else if cond == 22 {
                            htmltext = "31961-03.htm".into();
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
        if !ctx.has_qs() || !ctx.is_cond(10) {
            return;
        }
        ctx.npc_say_text("This enemy is far too powerful for me to fight. I must withdraw!");
        ctx.set_cond(11, true);
        ctx.unset("golemSpawned");
    }
}
