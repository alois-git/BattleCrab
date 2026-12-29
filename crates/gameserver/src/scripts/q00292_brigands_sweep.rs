//! Quest 292: Brigands Sweep.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const SPIRON: i32 = 30532;
const BALANKI: i32 = 30533;
// Monsters
const GOBLIN_BRIGAND: i32 = 20322;
const GOBLIN_BRIGAND_LEADER: i32 = 20323;
const GOBLIN_BRIGAND_LIEUTENANT: i32 = 20324;
const GOBLIN_SNOOPER: i32 = 20327;
const GOBLIN_LORD: i32 = 20528;
// Items
const GOBLIN_NECKLACE: i32 = 1483;
const GOBLIN_PENDANT: i32 = 1484;
const GOBLIN_LORD_PENDANT: i32 = 1485;
const SUSPICIOUS_MEMO: i32 = 1486;
const SUSPICIOUS_CONTRACT: i32 = 1487;
const RACE_DWARF: i32 = 4;
const MIN_LEVEL: i32 = 5;

pub struct Q00292BrigandsSweep;

impl QuestScript for Q00292BrigandsSweep {
    fn id(&self) -> i32 {
        292
    }

    fn name(&self) -> &'static str {
        "Q00292_BrigandsSweep"
    }

    fn description(&self) -> &'static str {
        "Brigands Sweep"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00292_BrigandsSweep"
    }

    fn start_npcs(&self) -> &[i32] {
        &[SPIRON]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[SPIRON, BALANKI]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            GOBLIN_BRIGAND,
            GOBLIN_BRIGAND_LEADER,
            GOBLIN_BRIGAND_LIEUTENANT,
            GOBLIN_SNOOPER,
            GOBLIN_LORD,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            GOBLIN_NECKLACE,
            GOBLIN_PENDANT,
            GOBLIN_LORD_PENDANT,
            SUSPICIOUS_MEMO,
            SUSPICIOUS_CONTRACT,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30532-03.htm"
            && ctx.is_created()
            && ctx.player_race() == RACE_DWARF
            && ctx.player_level() >= MIN_LEVEL
        {
            ctx.start_quest();
        } else if event == "30532-06.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != RACE_DWARF {
                    "30532-00.htm"
                } else if ctx.player_level() < MIN_LEVEL {
                    "30532-01.htm"
                } else {
                    "30532-02.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                SPIRON => htmltext = spiron_talk(ctx).into(),
                BALANKI => {
                    if !ctx.has_quest_items(&[SUSPICIOUS_CONTRACT]) {
                        htmltext = "30533-01.htm".into();
                    } else {
                        htmltext = "30533-02.htm".into();
                        ctx.set_cond(1, false);
                        ctx.take_items(SUSPICIOUS_CONTRACT, -1);
                        ctx.give_adena(1500, true);
                    }
                }
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        let chance = ctx.roll(10);
        if chance > 5 {
            let item = match ctx.npc_id {
                GOBLIN_BRIGAND | GOBLIN_SNOOPER | GOBLIN_BRIGAND_LIEUTENANT => GOBLIN_NECKLACE,
                GOBLIN_BRIGAND_LEADER => GOBLIN_PENDANT,
                GOBLIN_LORD => GOBLIN_LORD_PENDANT,
                _ => return,
            };
            ctx.give_items(item, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        } else if chance > 4 && ctx.is_cond(1) {
            ctx.give_items(SUSPICIOUS_MEMO, 1);
            if ctx.quest_items_count(SUSPICIOUS_MEMO) < 3 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.take_items(SUSPICIOUS_MEMO, -1);
                ctx.give_items(SUSPICIOUS_CONTRACT, 1);
                ctx.set_cond(2, true);
            }
        }
    }
}

/// Spiron pays for the goblin trinkets, and for the contract if there is one.
fn spiron_talk(ctx: &mut QuestCtx) -> &'static str {
    let goblin_necklaces = ctx.quest_items_count(GOBLIN_NECKLACE);
    let goblin_pendants = ctx.quest_items_count(GOBLIN_PENDANT);
    let goblin_lord_pendants = ctx.quest_items_count(GOBLIN_LORD_PENDANT);
    let suspicious_memos = ctx.quest_items_count(SUSPICIOUS_MEMO);
    let count_all = goblin_necklaces + goblin_pendants + goblin_lord_pendants;
    let has_contract = ctx.has_quest_items(&[SUSPICIOUS_CONTRACT]);
    if count_all == 0 && suspicious_memos == 0 && !has_contract {
        return "30532-04.htm";
    }
    let page = if has_contract {
        "30532-10.htm"
    } else if suspicious_memos > 1 {
        "30532-09.htm"
    } else if suspicious_memos > 0 {
        "30532-08.htm"
    } else {
        "30532-05.htm"
    };
    ctx.take_items(GOBLIN_NECKLACE, -1);
    ctx.take_items(GOBLIN_PENDANT, -1);
    ctx.take_items(GOBLIN_LORD_PENDANT, -1);
    if has_contract {
        ctx.set_cond(1, false);
        ctx.take_items(SUSPICIOUS_CONTRACT, -1);
    }
    let mut reward = 12 * goblin_necklaces
        + 36 * goblin_pendants
        + 33 * goblin_lord_pendants
        + if has_contract { 1120 } else { 0 };
    if !ctx.alt_villages_rep_quest_reward() && count_all >= 10 {
        reward += 1000;
    }
    if reward > 0 {
        ctx.give_adena(reward, true);
    }
    page
}
