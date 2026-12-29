//! Path to a Shillien Oracle (413) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00413_PathOfTheShillienOracle/Q00413_PathOfTheShillienOracle.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::npc::FirstAttackerMark;
use crate::model::quest::state;

// NPCs
const SIDRA: i32 = 30330;
const ADONIUS: i32 = 30375;
const TALBOT: i32 = 30377;
// Items
const SIDRA_LETTER: i32 = 1262;
const BLANK_SHEET: i32 = 1263;
const BLOODY_RUNE: i32 = 1264;
const GARMIEL_BOOK: i32 = 1265;
const PRAYER_OF_ADONIUS: i32 = 1266;
const PENITENT_MARK: i32 = 1267;
const ASHEN_BONES: i32 = 1268;
const ANDARIEL_BOOK: i32 = 1269;
const ORB_OF_ABYSS: i32 = 1270;

/// `PlayerClass.DARK_MAGE` / `PlayerClass.SHILLIEN_ORACLE`.
const DARK_MAGE: i32 = 38;
const SHILLIEN_ORACLE: i32 = 42;

pub struct Q00413PathOfTheShillienOracle;

impl QuestScript for Q00413PathOfTheShillienOracle {
    fn id(&self) -> i32 {
        413
    }

    fn name(&self) -> &'static str {
        "Q00413_PathOfTheShillienOracle"
    }

    fn description(&self) -> &'static str {
        "Path to a Shillien Oracle"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00413_PathOfTheShillienOracle"
    }

    fn start_npcs(&self) -> &[i32] {
        &[SIDRA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[SIDRA, ADONIUS, TALBOT]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[20776, 20457, 20458, 20514, 20515]
    }

    fn attack_npcs(&self) -> &[i32] {
        self.kill_npcs()
    }

    fn quest_items(&self) -> &[i32] {
        &[
            SIDRA_LETTER,
            BLANK_SHEET,
            BLOODY_RUNE,
            GARMIEL_BOOK,
            PRAYER_OF_ADONIUS,
            PENITENT_MARK,
            ASHEN_BONES,
            ANDARIEL_BOOK,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30330-05.htm" => {
                if ctx.player_class_id() != DARK_MAGE {
                    htmltext = if ctx.player_class_id() == SHILLIEN_ORACLE {
                        "30330-02a.htm"
                    } else {
                        "30330-03.htm"
                    }
                    .into();
                } else if ctx.player_level() < 19 {
                    htmltext = "30330-02.htm".into();
                } else if ctx.has_quest_items(&[ORB_OF_ABYSS]) {
                    htmltext = "30330-04.htm".into();
                }
            }
            "30330-06.htm" => {
                if ctx.is_created() && ctx.player_class_id() == DARK_MAGE && ctx.player_level() >= 19 {
                    ctx.start_quest();
                    ctx.give_items(SIDRA_LETTER, 1);
                }
            }
            "30377-02.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[SIDRA_LETTER]) {
                    ctx.set_cond(2, true);
                    ctx.take_items(SIDRA_LETTER, -1);
                    ctx.give_items(BLANK_SHEET, 5);
                }
            }
            "30375-04.htm" => {
                if ctx.is_cond(4) && ctx.has_quest_items(&[PRAYER_OF_ADONIUS]) {
                    ctx.set_cond(5, true);
                    ctx.take_items(PRAYER_OF_ADONIUS, -1);
                    ctx.give_items(PENITENT_MARK, 1);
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
            state::CREATED => htmltext = "30330-01.htm".into(),
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    SIDRA => {
                        if cond == 1 {
                            htmltext = "30330-07.htm".into();
                        } else if cond > 1 && cond < 4 {
                            htmltext = "30330-08.htm".into();
                        } else if cond > 3 && cond < 7 {
                            htmltext = "30330-09.htm".into();
                        } else if cond == 7 {
                            htmltext = "30330-10.htm".into();
                            ctx.take_items(ANDARIEL_BOOK, -1);
                            ctx.take_items(GARMIEL_BOOK, -1);
                            ctx.give_items(ORB_OF_ABYSS, 1);
                            ctx.add_exp_and_sp(3200, 3120);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(true, true);
                        }
                    }
                    TALBOT => {
                        if cond == 1 {
                            htmltext = "30377-01.htm".into();
                        } else if cond == 2 {
                            htmltext = if ctx.has_quest_items(&[BLOODY_RUNE]) {
                                "30377-04.htm"
                            } else {
                                "30377-03.htm"
                            }
                            .into();
                        } else if cond == 3 {
                            htmltext = "30377-05.htm".into();
                            ctx.set_cond(4, true);
                            ctx.take_items(BLOODY_RUNE, -1);
                            ctx.give_items(GARMIEL_BOOK, 1);
                            ctx.give_items(PRAYER_OF_ADONIUS, 1);
                        } else if cond > 3 && cond < 7 {
                            htmltext = "30377-06.htm".into();
                        } else if cond == 7 {
                            htmltext = "30377-07.htm".into();
                        }
                    }
                    ADONIUS => {
                        if cond == 4 {
                            htmltext = "30375-01.htm".into();
                        } else if cond == 5 {
                            htmltext = if ctx.has_quest_items(&[ASHEN_BONES]) {
                                "30375-05.htm"
                            } else {
                                "30375-06.htm"
                            }
                            .into();
                        } else if cond == 6 {
                            htmltext = "30375-07.htm".into();
                            ctx.set_cond(7, true);
                            ctx.take_items(ASHEN_BONES, -1);
                            ctx.take_items(PENITENT_MARK, -1);
                            ctx.give_items(ANDARIEL_BOOK, 1);
                        } else if cond == 7 {
                            htmltext = "30375-08.htm".into();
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
        if ctx.npc_id == 20776 {
            if ctx.is_cond(2) && ctx.quest_items_count(BLOODY_RUNE) < 5 {
                ctx.take_items(BLANK_SHEET, 1);
                ctx.give_items(BLOODY_RUNE, 1);
                if ctx.quest_items_count(BLOODY_RUNE) >= 5 {
                    ctx.set_cond(3, true);
                } else {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
        } else if ctx.is_cond(5) && ctx.quest_items_count(ASHEN_BONES) < 10 {
            ctx.give_items(ASHEN_BONES, 1);
            if ctx.quest_items_count(ASHEN_BONES) >= 10 {
                ctx.set_cond(6, true);
            } else {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        }
    }
}
