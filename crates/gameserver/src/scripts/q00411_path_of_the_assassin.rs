//! Path to an Assassin (411) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00411_PathOfTheAssassin/Q00411_PathOfTheAssassin.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::npc::FirstAttackerMark;
use crate::model::quest::state;

// NPCs
const TRISKEL: i32 = 30416;
const ARKENIA: i32 = 30419;
const LEIKAN: i32 = 30382;
// Items
const SHILEN_CALL: i32 = 1245;
const ARKENIA_LETTER: i32 = 1246;
const LEIKAN_NOTE: i32 = 1247;
const MOONSTONE_BEAST_MOLAR: i32 = 1248;
const SHILEN_TEARS: i32 = 1250;
const ARKENIA_RECOMMENDATION: i32 = 1251;
const IRON_HEART: i32 = 1252;

/// `PlayerClass.DARK_FIGHTER` / `PlayerClass.ASSASSIN`.
const DARK_FIGHTER: i32 = 31;
const ASSASSIN: i32 = 35;

pub struct Q00411PathOfTheAssassin;

impl QuestScript for Q00411PathOfTheAssassin {
    fn id(&self) -> i32 {
        411
    }

    fn name(&self) -> &'static str {
        "Q00411_PathOfTheAssassin"
    }

    fn description(&self) -> &'static str {
        "Path to an Assassin"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00411_PathOfTheAssassin"
    }

    fn start_npcs(&self) -> &[i32] {
        &[TRISKEL]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[TRISKEL, ARKENIA, LEIKAN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[27036, 20369]
    }

    fn attack_npcs(&self) -> &[i32] {
        self.kill_npcs()
    }

    fn quest_items(&self) -> &[i32] {
        &[
            SHILEN_CALL,
            ARKENIA_LETTER,
            LEIKAN_NOTE,
            MOONSTONE_BEAST_MOLAR,
            SHILEN_TEARS,
            ARKENIA_RECOMMENDATION,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30416-05.htm" => {
                if ctx.player_class_id() != DARK_FIGHTER {
                    htmltext = if ctx.player_class_id() == ASSASSIN {
                        "30416-02a.htm"
                    } else {
                        "30416-02.htm"
                    }
                    .into();
                } else if ctx.player_level() < 19 {
                    htmltext = "30416-03.htm".into();
                } else if ctx.has_quest_items(&[IRON_HEART]) {
                    htmltext = "30416-04.htm".into();
                } else {
                    ctx.start_quest();
                    ctx.give_items(SHILEN_CALL, 1);
                }
            }
            "30419-05.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[SHILEN_CALL]) {
                    ctx.set_cond(2, true);
                    ctx.take_items(SHILEN_CALL, -1);
                    ctx.give_items(ARKENIA_LETTER, 1);
                }
            }
            "30382-03.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[ARKENIA_LETTER]) {
                    ctx.set_cond(3, true);
                    ctx.take_items(ARKENIA_LETTER, -1);
                    ctx.give_items(LEIKAN_NOTE, 1);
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
            state::CREATED => htmltext = "30416-01.htm".into(),
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    TRISKEL => {
                        if cond == 1 {
                            htmltext = "30416-11.htm".into();
                        } else if cond == 2 {
                            htmltext = "30416-07.htm".into();
                        } else if cond == 3 || cond == 4 {
                            htmltext = "30416-08.htm".into();
                        } else if cond == 5 {
                            htmltext = "30416-09.htm".into();
                        } else if cond == 6 {
                            htmltext = "30416-10.htm".into();
                        } else if cond == 7 {
                            htmltext = "30416-06.htm".into();
                            ctx.take_items(ARKENIA_RECOMMENDATION, -1);
                            ctx.give_items(IRON_HEART, 1);
                            ctx.add_exp_and_sp(3200, 3930);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(true, true);
                        }
                    }
                    ARKENIA => {
                        if cond == 1 {
                            htmltext = "30419-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "30419-07.htm".into();
                        } else if cond == 3 || cond == 4 {
                            htmltext = "30419-10.htm".into();
                        } else if cond == 5 {
                            htmltext = "30419-11.htm".into();
                        } else if cond == 6 {
                            htmltext = "30419-08.htm".into();
                            ctx.set_cond(7, true);
                            ctx.take_items(SHILEN_TEARS, -1);
                            ctx.give_items(ARKENIA_RECOMMENDATION, 1);
                        } else if cond == 7 {
                            htmltext = "30419-09.htm".into();
                        }
                    }
                    LEIKAN => {
                        if cond == 2 {
                            htmltext = "30382-01.htm".into();
                        } else if cond == 3 {
                            htmltext = if !ctx.has_quest_items(&[MOONSTONE_BEAST_MOLAR]) {
                                "30382-05.htm"
                            } else {
                                "30382-06.htm"
                            }
                            .into();
                        } else if cond == 4 {
                            htmltext = "30382-07.htm".into();
                            ctx.set_cond(5, true);
                            ctx.take_items(MOONSTONE_BEAST_MOLAR, -1);
                            ctx.take_items(LEIKAN_NOTE, -1);
                        } else if cond == 5 {
                            htmltext = "30382-09.htm".into();
                        } else if cond > 5 {
                            htmltext = "30382-08.htm".into();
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
        if !ctx.retarget_to_first_attacker(FirstAttackerMark::Shared) {
            return;
        }
        if ctx.npc_id == 20369 {
            if ctx.is_cond(3) && ctx.quest_items_count(MOONSTONE_BEAST_MOLAR) < 10 {
                ctx.give_items(MOONSTONE_BEAST_MOLAR, 1);
                if ctx.quest_items_count(MOONSTONE_BEAST_MOLAR) >= 10 {
                    ctx.set_cond(4, true);
                } else {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
        } else if ctx.is_cond(5) {
            ctx.set_cond(6, true);
            ctx.give_items(SHILEN_TEARS, 1);
        }
    }
}
