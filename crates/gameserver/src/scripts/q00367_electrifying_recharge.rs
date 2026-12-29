//! Quest 367: Electrifying Recharge!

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
const FULL_LAMP: i32 = 5879;
const BROKEN_LAMP: i32 = 5880;
const MIN_LEVEL: i32 = 37;
const LIGHTNING_SKILL: i32 = 4072;
/// Dyes, one of 14 at random: the last one twice as often.
const REWARD: [i32; 14] = [
    4553, 4554, 4555, 4556, 4557, 4558, 4559, 4560, 4561, 4562, 4563, 4564, 4445, 4445,
];
/// The lamp from empty to full.
const LAMP_STAGES: [i32; 5] = [
    LORAIN_LAMP,
    TITAN_LAMP_1,
    TITAN_LAMP_2,
    TITAN_LAMP_3,
    FULL_LAMP,
];
/// Of 37 hits on Catherok, one charges the lamp and one breaks it.
const HITS_PER_LAMP_EVENT: i32 = 37;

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
        &[
            LORAIN_LAMP,
            TITAN_LAMP_1,
            TITAN_LAMP_2,
            TITAN_LAMP_3,
            FULL_LAMP,
            BROKEN_LAMP,
        ]
    }

    fn attack_npcs(&self) -> &[i32] {
        &[CATHEROK]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        match event {
            "30673-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                    ctx.give_items(LORAIN_LAMP, 1);
                }
            }
            "30673-08.htm" => {
                if ctx.is_started() {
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
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30673-02.htm"
                } else {
                    "30673-01.htm"
                }
                .into();
            }
            state::STARTED => {
                htmltext = if ctx.has_quest_items(&[FULL_LAMP]) {
                    ctx.take_items(FULL_LAMP, -1);
                    let reward = REWARD[ctx.roll(REWARD.len() as i32) as usize];
                    ctx.reward_items(reward, 1);
                    give_empty_lamp(ctx);
                    "30673-06.htm"
                } else if ctx.has_quest_items(&[BROKEN_LAMP]) {
                    ctx.take_items(BROKEN_LAMP, -1);
                    give_empty_lamp(ctx);
                    "30673-05.htm"
                } else if ctx.has_at_least_one_quest_item(&[
                    TITAN_LAMP_1,
                    TITAN_LAMP_2,
                    TITAN_LAMP_3,
                ]) {
                    "30673-04.htm"
                } else {
                    if !ctx.has_quest_items(&[LORAIN_LAMP]) {
                        give_empty_lamp(ctx);
                    }
                    "30673-03.htm"
                }
                .into();
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let (catherok, attacker) = (ctx.npc, ctx.player);
        let Some(member) = ctx.random_party_member_state(1, 1) else {
            return;
        };
        ctx.npc_cast(catherok, attacker, LIGHTNING_SKILL, 1);
        ctx.retarget(member);
        match ctx.roll(HITS_PER_LAMP_EVENT) {
            0 => charge_lamp(ctx),
            1 => break_lamp(ctx),
            _ => {}
        }
    }
}

fn give_empty_lamp(ctx: &mut QuestCtx) {
    ctx.set_cond(1, false);
    ctx.give_items(LORAIN_LAMP, 1);
    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ACCEPT);
}

fn charge_lamp(ctx: &mut QuestCtx) {
    let next_stage = LAMP_STAGES
        .windows(2)
        .find(|stages| ctx.has_quest_items(&[stages[0]]));
    let Some(&[lamp, brighter_lamp]) = next_stage else {
        return;
    };
    ctx.take_items(lamp, -1);
    ctx.give_items(brighter_lamp, 1);
    if brighter_lamp == FULL_LAMP {
        ctx.set_cond(2, true);
    } else {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

fn break_lamp(ctx: &mut QuestCtx) {
    if ctx.has_quest_items(&[BROKEN_LAMP]) {
        return;
    }
    for lamp in LAMP_STAGES {
        ctx.take_items(lamp, -1);
    }
    ctx.give_items(BROKEN_LAMP, 1);
    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
}
