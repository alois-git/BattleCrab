//! Quest 171: Acts of Evil.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const ALVAH: i32 = 30381;
const ARODIN: i32 = 30207;
const TYRA: i32 = 30420;
const ROLENTO: i32 = 30437;
const NETI: i32 = 30425;
const BURAI: i32 = 30617;
// Items
const BLADE_MOLD: i32 = 4239;
const TYRA_BILL: i32 = 4240;
const RANGER_REPORT_1: i32 = 4241;
const RANGER_REPORT_2: i32 = 4242;
const RANGER_REPORT_3: i32 = 4243;
const RANGER_REPORT_4: i32 = 4244;
const WEAPON_TRADE_CONTRACT: i32 = 4245;
const ATTACK_DIRECTIVES: i32 = 4246;
const CERTIFICATE: i32 = 4247;
const CARGO_BOX: i32 = 4248;
const OL_MAHUM_HEAD: i32 = 4249;
/// Ol Mahum Support Troop.
const SUPPORT_TROOP: i32 = 27190;

/// Turek Orcs drop chances.
fn chances(npc_id: i32) -> i32 {
    match npc_id {
        20496 => 530000,
        20497 => 550000,
        20498 => 510000,
        20499 => 500000,
        _ => 0,
    }
}

const SUPPORT_TROOP_STAY_MS: u64 = 200_000;

pub struct Q00171ActsOfEvil;

impl QuestScript for Q00171ActsOfEvil {
    fn id(&self) -> i32 {
        171
    }
    fn name(&self) -> &'static str {
        "Q00171_ActsOfEvil"
    }
    fn description(&self) -> &'static str {
        "Acts of Evil"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00171_ActsOfEvil"
    }
    fn start_npcs(&self) -> &[i32] {
        &[ALVAH]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[ALVAH, ARODIN, TYRA, ROLENTO, NETI, BURAI]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[20496, 20497, 20498, 20499, 20062, 20064, 20066, 20438]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            BLADE_MOLD,
            TYRA_BILL,
            RANGER_REPORT_1,
            RANGER_REPORT_2,
            RANGER_REPORT_3,
            RANGER_REPORT_4,
            WEAPON_TRADE_CONTRACT,
            ATTACK_DIRECTIVES,
            CERTIFICATE,
            CARGO_BOX,
            OL_MAHUM_HEAD,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30381-02.htm" => {
                if ctx.is_created() && ctx.player_level() >= 27 {
                    ctx.start_quest();
                }
            }
            "30207-02.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                }
            }
            "30381-04.htm" => {
                if ctx.is_cond(4) {
                    ctx.set_cond(5, true);
                }
            }
            "30381-07.htm" => {
                if ctx.is_cond(6) && ctx.has_quest_items(&[WEAPON_TRADE_CONTRACT]) {
                    ctx.set_cond(7, true);
                    ctx.take_items(WEAPON_TRADE_CONTRACT, -1);
                }
            }
            "30437-03.htm" => {
                if ctx.is_cond(8) {
                    ctx.set_cond(9, true);
                    ctx.give_items(CARGO_BOX, 1);
                    ctx.give_items(CERTIFICATE, 1);
                }
            }
            "30617-04.htm" => {
                if ctx.is_cond(9)
                    && ctx.has_quest_items(&[ATTACK_DIRECTIVES, CARGO_BOX, CERTIFICATE])
                {
                    ctx.set_cond(10, true);
                    ctx.take_items(ATTACK_DIRECTIVES, -1);
                    ctx.take_items(CARGO_BOX, -1);
                    ctx.take_items(CERTIFICATE, -1);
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
            state::CREATED => {
                htmltext = if ctx.player_level() < 27 {
                    "30381-01a.htm"
                } else {
                    "30381-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    ALVAH => {
                        if cond < 4 {
                            htmltext = "30381-02a.htm".into();
                        } else if cond == 4 {
                            htmltext = "30381-03.htm".into();
                        } else if cond == 5 {
                            if ctx.has_quest_items(&[
                                RANGER_REPORT_1,
                                RANGER_REPORT_2,
                                RANGER_REPORT_3,
                                RANGER_REPORT_4,
                            ]) {
                                htmltext = "30381-05.htm".into();
                                ctx.set_cond(6, true);
                                ctx.take_items(RANGER_REPORT_1, -1);
                                ctx.take_items(RANGER_REPORT_2, -1);
                                ctx.take_items(RANGER_REPORT_3, -1);
                                ctx.take_items(RANGER_REPORT_4, -1);
                            } else {
                                htmltext = "30381-04a.htm".into();
                            }
                        } else if cond == 6 {
                            htmltext = if ctx
                                .has_quest_items(&[WEAPON_TRADE_CONTRACT, ATTACK_DIRECTIVES])
                            {
                                "30381-06.htm"
                            } else {
                                "30381-05a.htm"
                            }
                            .into();
                        } else if cond > 6 && cond < 11 {
                            htmltext = "30381-07a.htm".into();
                        } else if cond == 11 {
                            htmltext = "30381-08.htm".into();
                            ctx.give_adena(90000, true);
                            ctx.exit_quest(false, true);
                        }
                    }
                    ARODIN => {
                        if cond == 1 {
                            htmltext = "30207-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "30207-01a.htm".into();
                        } else if cond == 3 {
                            if ctx.has_quest_items(&[TYRA_BILL]) {
                                htmltext = "30207-03.htm".into();
                                ctx.set_cond(4, true);
                                ctx.take_items(TYRA_BILL, -1);
                            } else {
                                htmltext = "30207-01a.htm".into();
                            }
                        } else if cond > 3 {
                            htmltext = "30207-03a.htm".into();
                        }
                    }
                    TYRA => {
                        if cond == 2 {
                            if ctx.quest_items_count(BLADE_MOLD) >= 20 {
                                htmltext = "30420-01.htm".into();
                                ctx.set_cond(3, true);
                                ctx.take_items(BLADE_MOLD, -1);
                                ctx.give_items(TYRA_BILL, 1);
                            } else {
                                htmltext = "30420-01b.htm".into();
                            }
                        } else if cond == 3 {
                            htmltext = "30420-01a.htm".into();
                        } else if cond > 3 {
                            htmltext = "30420-02.htm".into();
                        }
                    }
                    NETI => {
                        if cond == 7 {
                            htmltext = "30425-01.htm".into();
                            ctx.set_cond(8, true);
                        } else if cond > 7 {
                            htmltext = "30425-02.htm".into();
                        }
                    }
                    ROLENTO => {
                        if cond == 8 {
                            htmltext = "30437-01.htm".into();
                        } else if cond > 8 {
                            htmltext = "30437-03a.htm".into();
                        }
                    }
                    BURAI => {
                        if cond == 9
                            && ctx.has_quest_items(&[CERTIFICATE, CARGO_BOX, ATTACK_DIRECTIVES])
                        {
                            htmltext = "30617-01.htm".into();
                        } else if cond == 10 {
                            if ctx.quest_items_count(OL_MAHUM_HEAD) >= 30 {
                                htmltext = "30617-05.htm".into();
                                ctx.set_cond(11, true);
                                ctx.take_items(OL_MAHUM_HEAD, -1);
                                ctx.give_adena(8000, true);
                            } else {
                                htmltext = "30617-04a.htm".into();
                            }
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
        let npc_id = ctx.npc_id;
        match npc_id {
            20496..=20499 => {
                // Quest items go to a random party member at the matching step.
                let Some(member) = ctx.random_party_member_cond(2) else {
                    return;
                };
                if ctx.roll(1_000_000) < chances(npc_id) {
                    ctx.retarget(member);
                    let count = ctx.quest_items_count(BLADE_MOLD);
                    if count < 20 {
                        ctx.give_items(BLADE_MOLD, 1);
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        // Support troops arrive with the fifth mold and now and then from the tenth on.
                        if count + 1 == 5 || (count + 1 >= 10 && ctx.roll(100) < 25) {
                            let npc = ctx.npc;
                            if let Some(troop) = ctx.add_spawn_at_object(
                                SUPPORT_TROOP,
                                npc,
                                false,
                                SUPPORT_TROOP_STAY_MS,
                            ) {
                                ctx.npc_set_running(troop);
                                ctx.npc_attack(troop, member);
                            }
                        }
                    }
                }
            }
            20062 | 20064 => {
                if !ctx.has_qs() || !ctx.is_cond(5) {
                    return;
                }
                if !ctx.has_quest_items(&[RANGER_REPORT_1]) {
                    ctx.give_items(RANGER_REPORT_1, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                } else if ctx.roll(100) < 20 {
                    if !ctx.has_quest_items(&[RANGER_REPORT_2]) {
                        ctx.give_items(RANGER_REPORT_2, 1);
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    } else if !ctx.has_quest_items(&[RANGER_REPORT_3]) {
                        ctx.give_items(RANGER_REPORT_3, 1);
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    } else if !ctx.has_quest_items(&[RANGER_REPORT_4]) {
                        ctx.give_items(RANGER_REPORT_4, 1);
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            20438 => {
                if !ctx.has_qs() || !ctx.is_cond(6) {
                    return;
                }
                if ctx.roll(100) < 10
                    && !ctx.has_quest_items(&[WEAPON_TRADE_CONTRACT, ATTACK_DIRECTIVES])
                {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(WEAPON_TRADE_CONTRACT, 1);
                    ctx.give_items(ATTACK_DIRECTIVES, 1);
                }
            }
            20066 => {
                let Some(member) = ctx.random_party_member_cond(10) else {
                    return;
                };
                ctx.retarget(member);
                if ctx.quest_items_count(OL_MAHUM_HEAD) < 30 && ctx.roll_bool() {
                    ctx.give_items(OL_MAHUM_HEAD, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
            _ => {}
        }
    }
}
