//! Curse of the Underground Fortress (162) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00162_CurseOfTheUndergroundFortress/Q00162_CurseOfTheUndergroundFortress.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

/// Unoren.
const UNOREN: i32 = 30147;
// Items
const BONE_FRAGMENT: i32 = 1158;
const ELF_SKULL: i32 = 1159;
// Rewards
const BONE_SHIELD: i32 = 625;
/// `Race.DARK_ELF`.
const DARK_ELF: i32 = 2;

// Drop chances
fn monsters_skulls(npc_id: i32) -> Option<i32> {
    match npc_id {
        20033 => Some(25), // Shade Horror
        20345 => Some(26), // Dark Terror
        20371 => Some(23), // Mist Terror
        _ => None,
    }
}

fn monsters_bones(npc_id: i32) -> Option<i32> {
    match npc_id {
        20463 => Some(25), // Dungeon Skeleton Archer
        20464 => Some(23), // Dungeon Skeleton
        20504 => Some(26), // Dread Soldier
        _ => None,
    }
}

pub struct Q00162CurseOfTheUndergroundFortress;

impl QuestScript for Q00162CurseOfTheUndergroundFortress {
    fn id(&self) -> i32 {
        162
    }
    fn name(&self) -> &'static str {
        "Q00162_CurseOfTheUndergroundFortress"
    }
    fn description(&self) -> &'static str {
        "Curse of the Underground Fortress"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00162_CurseOfTheUndergroundFortress"
    }
    fn start_npcs(&self) -> &[i32] {
        &[UNOREN]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[UNOREN]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[20033, 20345, 20371, 20463, 20464, 20504]
    }
    fn quest_items(&self) -> &[i32] {
        &[BONE_FRAGMENT, ELF_SKULL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30147-04.htm"
            && ctx.is_created()
            && ctx.player_race() != DARK_ELF
            && ctx.player_level() >= 12
        {
            ctx.start_quest();
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() == DARK_ELF {
                    "30147-00.htm"
                } else if ctx.player_level() < 12 {
                    "30147-01.htm"
                } else {
                    "30147-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                if cond == 1 {
                    htmltext = "30147-05.htm".into();
                } else if cond == 2 {
                    htmltext = "30147-06.htm".into();
                    ctx.take_items(ELF_SKULL, -1);
                    ctx.take_items(BONE_FRAGMENT, -1);
                    ctx.give_items(BONE_SHIELD, 1);
                    ctx.give_adena(24000, true);
                    ctx.exit_quest(false, true);
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) {
            return;
        }
        if let Some(chance) = monsters_skulls(ctx.npc_id) {
            if ctx.roll(100) < chance {
                let mut skulls = ctx.quest_items_count(ELF_SKULL);
                if skulls < 3 {
                    ctx.give_items(ELF_SKULL, 1);
                    skulls += 1;
                    if skulls >= 3 && ctx.quest_items_count(BONE_FRAGMENT) >= 10 {
                        ctx.set_cond(2, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
        } else if let Some(chance) = monsters_bones(ctx.npc_id)
            && ctx.roll(100) < chance
        {
            let mut bones = ctx.quest_items_count(BONE_FRAGMENT);
            if bones < 10 {
                ctx.give_items(BONE_FRAGMENT, 1);
                bones += 1;
                if bones >= 10 && ctx.quest_items_count(ELF_SKULL) >= 3 {
                    ctx.set_cond(2, true);
                } else {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
        }
    }
}
