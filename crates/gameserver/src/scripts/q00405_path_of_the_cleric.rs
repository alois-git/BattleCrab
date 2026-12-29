//! Path to a Cleric (405) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00405_PathOfTheCleric/Q00405_PathOfTheCleric.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::npc::FirstAttackerMark;
use crate::model::quest::state;

// NPCs
const GALLINT: i32 = 30017;
const ZIGAUNT: i32 = 30022;
const VIVYAN: i32 = 30030;
const PRAGA: i32 = 30333;
const SIMPLON: i32 = 30253;
const LIONEL: i32 = 30408;
// Items
const LETTER_OF_ORDER_1: i32 = 1191;
const LETTER_OF_ORDER_2: i32 = 1192;
const LIONEL_BOOK: i32 = 1193;
const BOOK_OF_VIVYAN: i32 = 1194;
const BOOK_OF_SIMPLON: i32 = 1195;
const BOOK_OF_PRAGA: i32 = 1196;
const CERTIFICATE_OF_GALLINT: i32 = 1197;
const PENDANT_OF_MOTHER: i32 = 1198;
const NECKLACE_OF_MOTHER: i32 = 1199;
const LIONEL_COVENANT: i32 = 1200;
// Reward
const MARK_OF_FATE: i32 = 1201;

/// `PlayerClass.MAGE` / `PlayerClass.CLERIC`.
const MAGE: i32 = 10;
const CLERIC: i32 = 15;

pub struct Q00405PathOfTheCleric;

impl QuestScript for Q00405PathOfTheCleric {
    fn id(&self) -> i32 {
        405
    }

    fn name(&self) -> &'static str {
        "Q00405_PathOfTheCleric"
    }

    fn description(&self) -> &'static str {
        "Path to a Cleric"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00405_PathOfTheCleric"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ZIGAUNT]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ZIGAUNT, SIMPLON, PRAGA, VIVYAN, LIONEL, GALLINT]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[20029, 20026]
    }

    fn attack_npcs(&self) -> &[i32] {
        self.kill_npcs()
    }

    fn quest_items(&self) -> &[i32] {
        &[
            LETTER_OF_ORDER_1,
            BOOK_OF_SIMPLON,
            BOOK_OF_PRAGA,
            BOOK_OF_VIVYAN,
            NECKLACE_OF_MOTHER,
            PENDANT_OF_MOTHER,
            LETTER_OF_ORDER_2,
            LIONEL_BOOK,
            CERTIFICATE_OF_GALLINT,
            LIONEL_COVENANT,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "30022-05.htm"
            && ctx.is_created()
            && ctx.player_class_id() == MAGE
            && ctx.player_level() >= 19
        {
            ctx.start_quest();
            ctx.give_items(LETTER_OF_ORDER_1, 1);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_class_id() != MAGE {
                    if ctx.player_class_id() == CLERIC {
                        "30022-02a.htm"
                    } else {
                        "30022-02.htm"
                    }
                } else if ctx.player_level() < 19 {
                    "30022-03.htm"
                } else if ctx.has_quest_items(&[MARK_OF_FATE]) {
                    "30022-04.htm"
                } else {
                    "30022-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    ZIGAUNT => {
                        if cond == 1 {
                            htmltext = "30022-06.htm".into();
                        } else if cond == 2 {
                            htmltext = "30022-08.htm".into();
                            ctx.set_cond(3, true);
                            ctx.take_items(BOOK_OF_PRAGA, -1);
                            ctx.take_items(BOOK_OF_VIVYAN, -1);
                            ctx.take_items(BOOK_OF_SIMPLON, 3);
                            ctx.take_items(LETTER_OF_ORDER_1, -1);
                            ctx.give_items(LETTER_OF_ORDER_2, 1);
                        } else if cond > 2 && cond < 6 {
                            htmltext = "30022-07.htm".into();
                        } else if cond == 6 {
                            htmltext = "30022-09.htm".into();
                            ctx.take_items(LETTER_OF_ORDER_2, -1);
                            ctx.take_items(LIONEL_COVENANT, -1);
                            ctx.give_items(MARK_OF_FATE, 1);
                            ctx.add_exp_and_sp(3200, 5610);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(true, true);
                        }
                    }
                    SIMPLON => {
                        if cond == 1 && !ctx.has_quest_items(&[BOOK_OF_SIMPLON]) {
                            htmltext = "30253-01.htm".into();
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                            ctx.give_items(BOOK_OF_SIMPLON, 3);
                        } else if cond > 1 || ctx.has_quest_items(&[BOOK_OF_SIMPLON]) {
                            htmltext = "30253-02.htm".into();
                        }
                    }
                    PRAGA => {
                        if cond == 1 {
                            if !ctx.has_quest_items(&[BOOK_OF_PRAGA])
                                && !ctx.has_quest_items(&[NECKLACE_OF_MOTHER])
                                && ctx.has_quest_items(&[BOOK_OF_SIMPLON])
                            {
                                htmltext = "30333-01.htm".into();
                                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                                ctx.give_items(NECKLACE_OF_MOTHER, 1);
                            } else if !ctx.has_quest_items(&[PENDANT_OF_MOTHER]) {
                                htmltext = "30333-02.htm".into();
                            } else {
                                htmltext = "30333-03.htm".into();
                                ctx.take_items(NECKLACE_OF_MOTHER, -1);
                                ctx.take_items(PENDANT_OF_MOTHER, -1);
                                ctx.give_items(BOOK_OF_PRAGA, 1);
                                if ctx.has_quest_items(&[BOOK_OF_VIVYAN]) {
                                    ctx.set_cond(2, true);
                                } else {
                                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                                }
                            }
                        } else if cond > 1 || ctx.has_quest_items(&[BOOK_OF_PRAGA]) {
                            htmltext = "30333-04.htm".into();
                        }
                    }
                    VIVYAN => {
                        if cond == 1
                            && !ctx.has_quest_items(&[BOOK_OF_VIVYAN])
                            && ctx.has_quest_items(&[BOOK_OF_SIMPLON])
                        {
                            htmltext = "30030-01.htm".into();
                            ctx.give_items(BOOK_OF_VIVYAN, 1);
                            if ctx.has_quest_items(&[BOOK_OF_PRAGA]) {
                                ctx.set_cond(2, true);
                            } else {
                                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                            }
                        } else if cond > 1 || ctx.has_quest_items(&[BOOK_OF_VIVYAN]) {
                            htmltext = "30030-02.htm".into();
                        }
                    }
                    LIONEL => {
                        if cond < 3 {
                            htmltext = "30408-02.htm".into();
                        } else if cond == 3 {
                            htmltext = "30408-01.htm".into();
                            ctx.set_cond(4, true);
                            ctx.give_items(LIONEL_BOOK, 1);
                        } else if cond == 4 {
                            htmltext = "30408-03.htm".into();
                        } else if cond == 5 {
                            htmltext = "30408-04.htm".into();
                            ctx.set_cond(6, true);
                            ctx.take_items(CERTIFICATE_OF_GALLINT, -1);
                            ctx.give_items(LIONEL_COVENANT, 1);
                        } else if cond == 6 {
                            htmltext = "30408-05.htm".into();
                        }
                    }
                    GALLINT => {
                        if cond == 4 {
                            htmltext = "30017-01.htm".into();
                            ctx.set_cond(5, true);
                            ctx.take_items(LIONEL_BOOK, -1);
                            ctx.give_items(CERTIFICATE_OF_GALLINT, 1);
                        } else if cond > 4 {
                            htmltext = "30017-02.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        ctx.mark_first_attacker();
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.retarget_to_first_attacker(FirstAttackerMark::Shared) || !ctx.is_cond(1) {
            return;
        }
        if ctx.has_quest_items(&[NECKLACE_OF_MOTHER]) && !ctx.has_quest_items(&[PENDANT_OF_MOTHER]) {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
            ctx.give_items(PENDANT_OF_MOTHER, 1);
        }
    }
}
