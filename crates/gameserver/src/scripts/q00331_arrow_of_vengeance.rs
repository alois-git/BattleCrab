//! Arrow of Vengeance (331) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00331_ArrowOfVengeance/Q00331_ArrowOfVengeance.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const BELTON: i32 = 30125;
// Monsters
const HARPY: i32 = 20145;
const MEDUSA: i32 = 20158;
const WYRM: i32 = 20176;
// Items
const HARPY_FEATHER: i32 = 1452;
const MEDUSA_VENOM: i32 = 1453;
const WYRM_TOOTH: i32 = 1454;
const MIN_LEVEL: i32 = 32;

pub struct Q00331ArrowOfVengeance;

impl QuestScript for Q00331ArrowOfVengeance {
    fn id(&self) -> i32 {
        331
    }

    fn name(&self) -> &'static str {
        "Q00331_ArrowOfVengeance"
    }

    fn description(&self) -> &'static str {
        "Arrow of Vengeance"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00331_ArrowOfVengeance"
    }

    fn start_npcs(&self) -> &[i32] {
        &[BELTON]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[BELTON]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[HARPY, MEDUSA, WYRM]
    }

    fn quest_items(&self) -> &[i32] {
        &[HARPY_FEATHER, MEDUSA_VENOM, WYRM_TOOTH]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30125-03.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "30125-06.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL { "30125-01.htm" } else { "30125-02.htm" }.into();
            }
            state::STARTED => {
                let harpy_feather = ctx.quest_items_count(HARPY_FEATHER);
                let medusa_venom = ctx.quest_items_count(MEDUSA_VENOM);
                let wyrm_tooth = ctx.quest_items_count(WYRM_TOOTH);
                let all = harpy_feather + medusa_venom + wyrm_tooth;
                if all > 0 {
                    htmltext = "30125-05.htm".into();
                    ctx.take_items(HARPY_FEATHER, -1);
                    ctx.take_items(MEDUSA_VENOM, -1);
                    ctx.take_items(WYRM_TOOTH, -1);
                    let mut reward = harpy_feather * 80 + medusa_venom * 90 + wyrm_tooth * 100;
                    if all > 10 {
                        reward += 3100;
                    }
                    ctx.give_adena(reward, true);
                } else {
                    htmltext = "30125-04.htm".into();
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() || !ctx.roll_bool() {
            return;
        }
        let item = match ctx.npc_id {
            HARPY => HARPY_FEATHER,
            MEDUSA => MEDUSA_VENOM,
            WYRM => WYRM_TOOTH,
            _ => return,
        };
        ctx.give_items(item, 1);
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}
