//! Destroy Plague Carriers (316) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00316_DestroyPlagueCarriers/Q00316_DestroyPlagueCarriers.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const ELLENIA: i32 = 30155;
// Monsters
const SUKAR_WERERAT: i32 = 20040;
const SUKAR_WERERAT_LEADER: i32 = 20047;
const VAROOL_FOULCLAW: i32 = 27020;
// Items
const WERERAT_FANG: i32 = 1042;
const VAROOL_FOULCLAW_FANG: i32 = 1043;
const RACE_ELF: i32 = 1;
const MIN_LEVEL: i32 = 18;

pub struct Q00316DestroyPlagueCarriers;

impl QuestScript for Q00316DestroyPlagueCarriers {
    fn id(&self) -> i32 {
        316
    }

    fn name(&self) -> &'static str {
        "Q00316_DestroyPlagueCarriers"
    }

    fn description(&self) -> &'static str {
        "Destroy Plague Carriers"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00316_DestroyPlagueCarriers"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ELLENIA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ELLENIA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[SUKAR_WERERAT, SUKAR_WERERAT_LEADER, VAROOL_FOULCLAW]
    }

    fn quest_items(&self) -> &[i32] {
        &[WERERAT_FANG, VAROOL_FOULCLAW_FANG]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30155-04.htm"
            && ctx.is_created()
            && ctx.player_race() == RACE_ELF
            && ctx.player_level() >= MIN_LEVEL
        {
            ctx.start_quest();
        } else if event == "30155-08.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != RACE_ELF {
                    "30155-00.htm"
                } else if ctx.player_level() < MIN_LEVEL {
                    "30155-02.htm"
                } else {
                    "30155-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let rat_fangs = ctx.quest_items_count(WERERAT_FANG);
                let varool_fangs = ctx.quest_items_count(VAROOL_FOULCLAW_FANG);
                if rat_fangs + varool_fangs == 0 {
                    htmltext = "30155-05.htm".into();
                } else {
                    htmltext = "30155-07.htm".into();
                    ctx.take_items(WERERAT_FANG, -1);
                    ctx.take_items(VAROOL_FOULCLAW_FANG, -1);
                    let mut reward = rat_fangs * 30 + varool_fangs * 10000;
                    if !ctx.alt_villages_rep_quest_reward() && rat_fangs >= 10 {
                        reward += 5000;
                    }
                    ctx.give_adena(reward, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        match ctx.npc_id {
            SUKAR_WERERAT | SUKAR_WERERAT_LEADER => {
                if ctx.roll(10) < 4 {
                    ctx.give_items(WERERAT_FANG, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
            VAROOL_FOULCLAW => {
                if !ctx.has_quest_items(&[VAROOL_FOULCLAW_FANG]) && ctx.roll(10) < 2 {
                    ctx.give_items(VAROOL_FOULCLAW_FANG, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
            _ => {}
        }
    }
}
