//! Covert Business (294) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00294_CovertBusiness/Q00294_CovertBusiness.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const KEEF: i32 = 30534;
// Monsters
const BARDED_BAT: i32 = 20370;
const BLADE_BAT: i32 = 20480;
// Item
const BAT_FANG: i32 = 1491;
// Reward
const RING_OF_RACCOON: i32 = 1508;
const RACE_DWARF: i32 = 4;
const MIN_LEVEL: i32 = 10;

pub struct Q00294CovertBusiness;

impl QuestScript for Q00294CovertBusiness {
    fn id(&self) -> i32 {
        294
    }

    fn name(&self) -> &'static str {
        "Q00294_CovertBusiness"
    }

    fn description(&self) -> &'static str {
        "Covert Business"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00294_CovertBusiness"
    }

    fn start_npcs(&self) -> &[i32] {
        &[KEEF]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[KEEF]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[BARDED_BAT, BLADE_BAT]
    }

    fn quest_items(&self) -> &[i32] {
        &[BAT_FANG]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.has_qs()
            && event == "30534-03.htm"
            && ctx.is_created()
            && ctx.player_race() == RACE_DWARF
            && ctx.player_level() >= MIN_LEVEL
        {
            ctx.start_quest();
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != RACE_DWARF {
                    "30534-00.htm"
                } else if ctx.player_level() < MIN_LEVEL {
                    "30534-01.htm"
                } else {
                    "30534-02.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.is_cond(1) {
                    htmltext = "30534-04.htm".into();
                } else {
                    ctx.take_items(BAT_FANG, -1);
                    if !ctx.has_quest_items(&[RING_OF_RACCOON]) {
                        htmltext = "30534-05.htm".into();
                        ctx.give_items(RING_OF_RACCOON, 1);
                    } else {
                        htmltext = "30534-06.htm".into();
                        ctx.give_adena(2400, true);
                    }
                    ctx.add_exp_and_sp(0, 600);
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) {
            return;
        }
        let mut count = 1;
        let chance = ctx.roll(10);
        let is_barded = ctx.npc_id == BARDED_BAT;
        if chance < 3 {
            count += 1;
        } else if chance < if is_barded { 5 } else { 6 } {
            count += 2;
        } else if is_barded && chance < 7 {
            count += 3;
        }
        ctx.give_items(BAT_FANG, count);
        if ctx.quest_items_count(BAT_FANG) < 100 {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        } else {
            ctx.set_cond(2, true);
        }
    }
}
