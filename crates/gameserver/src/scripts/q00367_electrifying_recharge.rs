//! Electrifying Recharge! (367) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00367_ElectrifyingRecharge/Q00367_ElectrifyingRecharge.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const LORAIN: i32 = 30673;
// Monster
const CATHEROK: i32 = 21035;
// Items
const LORAIN_LAMP: i32 = 5875;
const TITAN_LAMP_1: i32 = 5876;
const TITAN_LAMP_2: i32 = 5877;
const TITAN_LAMP_3: i32 = 5878;
const TITAN_LAMP_4: i32 = 5879;
const TITAN_LAMP_5: i32 = 5880;
const MIN_LEVEL: i32 = 37;
/// Catherok's lightning that charges the lamp.
const CHARGE_SKILL: i32 = 4072;
/// Recipes, one at random.
const REWARD: [i32; 12] = [4553, 4554, 4555, 4556, 4557, 4558, 4559, 4560, 4561, 4562, 4563, 4564];

pub struct Q00367ElectrifyingRecharge;

impl QuestScript for Q00367ElectrifyingRecharge {
    fn id(&self) -> i32 {
        367
    }

    fn name(&self) -> &'static str {
        "Q00367_ElectrifyingRecharge"
    }

    fn description(&self) -> &'static str {
        "Electrifying Recharge!"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00367_ElectrifyingRecharge"
    }

    fn start_npcs(&self) -> &[i32] {
        &[LORAIN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[LORAIN]
    }

    fn quest_items(&self) -> &[i32] {
        &[LORAIN_LAMP, TITAN_LAMP_1, TITAN_LAMP_2, TITAN_LAMP_3, TITAN_LAMP_4, TITAN_LAMP_5]
    }

    fn spell_finished_npcs(&self) -> &[i32] {
        &[CATHEROK]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        let started = ctx.is_started();
        match event {
            "30673-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                    ctx.give_items(LORAIN_LAMP, 1);
                }
            }
            "30673-09.htm" | "30673-07.htm" => {
                if started && !ctx.has_quest_items(&[LORAIN_LAMP]) {
                    if event == "30673-07.htm" {
                        ctx.set_cond(1, false);
                    }
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ACCEPT);
                    ctx.give_items(LORAIN_LAMP, 1);
                }
            }
            "30673-08.htm" => {
                if started {
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL { "30673-02.htm" } else { "30673-01.htm" }.into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                if cond == 1 {
                    if ctx.has_quest_items(&[TITAN_LAMP_5]) {
                        htmltext = "30673-05.htm".into();
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ACCEPT);
                        ctx.take_items(TITAN_LAMP_5, 1);
                        ctx.give_items(LORAIN_LAMP, 1);
                    } else if let Some(&lamp) =
                        [TITAN_LAMP_1, TITAN_LAMP_2, TITAN_LAMP_3].iter().find(|&&l| ctx.has_quest_items(&[l]))
                    {
                        htmltext = "30673-04.htm".into();
                        ctx.take_items(lamp, 1);
                    } else {
                        htmltext = "30673-03.htm".into();
                    }
                } else if cond == 2 && ctx.has_quest_items(&[TITAN_LAMP_4]) {
                    htmltext = "30673-06.htm".into();
                    ctx.take_items(TITAN_LAMP_4, 1);
                    let reward = REWARD[ctx.roll(REWARD.len() as i32) as usize];
                    ctx.reward_items(reward, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_FINISH);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_spell_finished(&self, ctx: &mut QuestCtx, skill_id: i32) {
        if !ctx.has_qs() || !ctx.is_cond(1) {
            return;
        }
        if skill_id == CHARGE_SKILL && ctx.has_quest_items(&[LORAIN_LAMP]) {
            let lamp = ctx.roll_range(TITAN_LAMP_1, TITAN_LAMP_5);
            ctx.take_items(LORAIN_LAMP, -1);
            ctx.give_items(lamp, 1);
            if lamp == TITAN_LAMP_4 {
                ctx.set_cond(2, true);
            } else {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        }
    }
}
