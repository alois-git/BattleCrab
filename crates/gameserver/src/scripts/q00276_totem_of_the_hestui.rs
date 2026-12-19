//! Totem of the Hestui (276) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00276_TotemOfTheHestui/Q00276_TotemOfTheHestui.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const TANAPI: i32 = 30571;
// Monsters
const KASHA_BEAR: i32 = 20479;
const KASHA_BEAR_TOTEM_SPIRIT: i32 = 27044;
// Items
const KASHA_PARASITE: i32 = 1480;
const KASHA_CRYSTAL: i32 = 1481;
// Rewards
const HESTUI_TOTEM: i32 = 1500;
const LEATHER_PANTS: i32 = 29;
const RACE_ORC: i32 = 3;
const MIN_LEVEL: i32 = 15;

pub struct Q00276TotemOfTheHestui;

impl QuestScript for Q00276TotemOfTheHestui {
    fn id(&self) -> i32 {
        276
    }

    fn name(&self) -> &'static str {
        "Q00276_TotemOfTheHestui"
    }

    fn description(&self) -> &'static str {
        "Totem of the Hestui"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00276_TotemOfTheHestui"
    }

    fn start_npcs(&self) -> &[i32] {
        &[TANAPI]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[TANAPI]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[KASHA_BEAR, KASHA_BEAR_TOTEM_SPIRIT]
    }

    fn quest_items(&self) -> &[i32] {
        &[KASHA_PARASITE, KASHA_CRYSTAL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.has_qs()
            && event == "30571-03.htm"
            && ctx.is_created()
            && ctx.player_race() == RACE_ORC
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
                htmltext = if ctx.player_race() != RACE_ORC {
                    "30571-00.htm"
                } else if ctx.player_level() < MIN_LEVEL {
                    "30571-01.htm"
                } else {
                    "30571-02.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.is_cond(1) {
                    htmltext = "30571-04.htm".into();
                } else {
                    htmltext = "30571-05.htm".into();
                    ctx.take_items(KASHA_CRYSTAL, -1);
                    ctx.take_items(KASHA_PARASITE, -1);
                    ctx.give_items(HESTUI_TOTEM, 1);
                    ctx.give_items(LEATHER_PANTS, 1);
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) || ctx.has_quest_items(&[KASHA_CRYSTAL]) {
            return;
        }
        match ctx.npc_id {
            KASHA_BEAR => {
                let count = ctx.quest_items_count(KASHA_PARASITE);
                let random = ctx.roll(100);
                // The more parasites, the likelier the totem spirit comes.
                if count >= 79
                    || (count >= 69 && random <= 20)
                    || (count >= 59 && random <= 15)
                    || (count >= 49 && random <= 10)
                    || (count >= 39 && random < 2)
                {
                    let npc = ctx.npc;
                    if let Some((x, y, z)) = ctx.npc_xyz(npc) {
                        let heading = ctx.npc_heading(npc);
                        ctx.add_spawn(KASHA_BEAR_TOTEM_SPIRIT, x, y, z, heading, true, 0);
                    }
                    ctx.take_items(KASHA_PARASITE, count);
                } else {
                    ctx.give_items(KASHA_PARASITE, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
            KASHA_BEAR_TOTEM_SPIRIT => {
                ctx.set_cond(2, true);
                ctx.give_items(KASHA_CRYSTAL, 1);
            }
            _ => {}
        }
    }
}
