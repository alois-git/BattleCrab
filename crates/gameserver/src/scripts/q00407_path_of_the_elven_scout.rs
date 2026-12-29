//! Path to an Elven Scout (407) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00407_PathOfTheElvenScout/Q00407_PathOfTheElvenScout.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::npc::FirstAttackerMark;
use crate::model::quest::state;

// NPCs
const REISA: i32 = 30328;
const BABENCO: i32 = 30334;
const MORETTI: i32 = 30337;
const PRIAS: i32 = 30426;
// Items
const REISA_LETTER: i32 = 1207;
const PRIAS_TORN_LETTER_1: i32 = 1208;
const PRIAS_TORN_LETTER_2: i32 = 1209;
const PRIAS_TORN_LETTER_3: i32 = 1210;
const PRIAS_TORN_LETTER_4: i32 = 1211;
const MORETTI_HERB: i32 = 1212;
const MORETTI_LETTER: i32 = 1214;
const PRIAS_LETTER: i32 = 1215;
const HONORARY_GUARD: i32 = 1216;
const REISA_RECOMMENDATION: i32 = 1217;
const RUSTED_KEY: i32 = 1293;

/// `PlayerClass.ELVEN_FIGHTER` / `PlayerClass.ELVEN_SCOUT`.
const ELVEN_FIGHTER: i32 = 18;
const ELVEN_SCOUT: i32 = 22;

pub struct Q00407PathOfTheElvenScout;

impl QuestScript for Q00407PathOfTheElvenScout {
    fn id(&self) -> i32 {
        407
    }

    fn name(&self) -> &'static str {
        "Q00407_PathOfTheElvenScout"
    }

    fn description(&self) -> &'static str {
        "Path to an Elven Scout"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00407_PathOfTheElvenScout"
    }

    fn start_npcs(&self) -> &[i32] {
        &[REISA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[REISA, MORETTI, BABENCO, PRIAS]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[20053, 27031]
    }

    fn attack_npcs(&self) -> &[i32] {
        self.kill_npcs()
    }

    fn quest_items(&self) -> &[i32] {
        &[
            REISA_LETTER,
            PRIAS_TORN_LETTER_1,
            PRIAS_TORN_LETTER_2,
            PRIAS_TORN_LETTER_3,
            PRIAS_TORN_LETTER_4,
            MORETTI_HERB,
            MORETTI_LETTER,
            PRIAS_LETTER,
            HONORARY_GUARD,
            RUSTED_KEY,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "30328-05.htm" {
            if ctx.player_class_id() != ELVEN_FIGHTER {
                htmltext = if ctx.player_class_id() == ELVEN_SCOUT {
                    "30328-02a.htm"
                } else {
                    "30328-02.htm"
                }
                .into();
            } else if ctx.player_level() < 19 {
                htmltext = "30328-03.htm".into();
            } else if ctx.has_quest_items(&[REISA_RECOMMENDATION]) {
                htmltext = "30328-04.htm".into();
            } else {
                // CT_0 checks no state here: the button starts the quest again.
                ctx.start_quest();
                ctx.give_items(REISA_LETTER, 1);
            }
        } else if event == "30337-03.htm"
            && ctx.is_cond(1)
            && ctx.has_quest_items(&[REISA_LETTER])
        {
            ctx.set_cond(2, true);
            ctx.take_items(REISA_LETTER, -1);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => htmltext = "30328-01.htm".into(),
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    REISA => {
                        if cond == 1 {
                            htmltext = "30328-06.htm".into();
                        } else if cond > 1 && cond < 8 {
                            htmltext = "30328-08.htm".into();
                        } else if cond == 8 {
                            htmltext = "30328-07.htm".into();
                            ctx.take_items(HONORARY_GUARD, -1);
                            ctx.give_items(REISA_RECOMMENDATION, 1);
                            ctx.add_exp_and_sp(3200, 1000);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(true, true);
                        }
                    }
                    MORETTI => {
                        if cond == 1 {
                            htmltext = "30337-01.htm".into();
                        } else if cond == 2 {
                            htmltext = if !ctx.has_quest_items(&[PRIAS_TORN_LETTER_1]) {
                                "30337-04.htm"
                            } else {
                                "30337-05.htm"
                            }
                            .into();
                        } else if cond == 3 {
                            htmltext = "30337-06.htm".into();
                            ctx.set_cond(4, true);
                            ctx.take_items(PRIAS_TORN_LETTER_1, -1);
                            ctx.take_items(PRIAS_TORN_LETTER_2, -1);
                            ctx.take_items(PRIAS_TORN_LETTER_3, -1);
                            ctx.take_items(PRIAS_TORN_LETTER_4, -1);
                            ctx.give_items(MORETTI_HERB, 1);
                            ctx.give_items(MORETTI_LETTER, 1);
                        } else if cond > 3 && cond < 7 {
                            htmltext = "30337-09.htm".into();
                        } else if cond == 7 && ctx.has_quest_items(&[PRIAS_LETTER]) {
                            htmltext = "30337-07.htm".into();
                            ctx.set_cond(8, true);
                            ctx.take_items(PRIAS_LETTER, -1);
                            ctx.give_items(HONORARY_GUARD, 1);
                        } else if cond == 8 {
                            htmltext = "30337-08.htm".into();
                        }
                    }
                    BABENCO => {
                        if cond == 2 {
                            htmltext = "30334-01.htm".into();
                        }
                    }
                    PRIAS => {
                        if cond == 4 {
                            htmltext = "30426-01.htm".into();
                            ctx.set_cond(5, true);
                        } else if cond == 5 {
                            htmltext = "30426-01.htm".into();
                        } else if cond == 6 {
                            htmltext = "30426-02.htm".into();
                            ctx.set_cond(7, true);
                            ctx.take_items(RUSTED_KEY, -1);
                            ctx.take_items(MORETTI_HERB, -1);
                            ctx.take_items(MORETTI_LETTER, -1);
                            ctx.give_items(PRIAS_LETTER, 1);
                        } else if cond == 7 {
                            htmltext = "30426-04.htm".into();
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
        let cond = ctx.cond();
        if ctx.npc_id == 20053 {
            if cond == 2 {
                if !ctx.has_quest_items(&[PRIAS_TORN_LETTER_1]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(PRIAS_TORN_LETTER_1, 1);
                } else if !ctx.has_quest_items(&[PRIAS_TORN_LETTER_2]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(PRIAS_TORN_LETTER_2, 1);
                } else if !ctx.has_quest_items(&[PRIAS_TORN_LETTER_3]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(PRIAS_TORN_LETTER_3, 1);
                } else if !ctx.has_quest_items(&[PRIAS_TORN_LETTER_4]) {
                    ctx.set_cond(3, true);
                    ctx.give_items(PRIAS_TORN_LETTER_4, 1);
                }
            }
        } else if (cond == 4 || cond == 5) && ctx.roll(10) < 6 {
            ctx.give_items(RUSTED_KEY, 1);
            ctx.set_cond(6, true);
        }
    }
}
