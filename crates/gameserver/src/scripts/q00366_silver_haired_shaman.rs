//! Silver Haired Shaman (366) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00366_SilverHairedShaman/Q00366_SilverHairedShaman.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPC
const DIETER: i32 = 30111;
// Monsters
const SAIRON: i32 = 20986;
const SAIRONS_DOLL: i32 = 20987;
const SAIRONS_PUPPET: i32 = 20988;
// Item
const SAIRONS_SILVER_HAIR: i32 = 5874;
const MIN_LEVEL: i32 = 48;
/// Of 100.
const CHANCES: [(i32, i32); 3] = [(SAIRON, 56), (SAIRONS_DOLL, 66), (SAIRONS_PUPPET, 62)];

pub struct Q00366SilverHairedShaman;

impl QuestScript for Q00366SilverHairedShaman {
    fn id(&self) -> i32 {
        366
    }

    fn name(&self) -> &'static str {
        "Q00366_SilverHairedShaman"
    }

    fn description(&self) -> &'static str {
        "Silver Haired Shaman"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00366_SilverHairedShaman"
    }

    fn start_npcs(&self) -> &[i32] {
        &[DIETER]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[DIETER]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[SAIRON, SAIRONS_DOLL, SAIRONS_PUPPET]
    }

    fn quest_items(&self) -> &[i32] {
        &[SAIRONS_SILVER_HAIR]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30111-2.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "30111-6.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL { "30111-0.htm" } else { "30111-1.htm" }.into();
            }
            state::STARTED => {
                let count = ctx.quest_items_count(SAIRONS_SILVER_HAIR);
                if count == 0 {
                    htmltext = "30111-3.htm".into();
                } else {
                    htmltext = "30111-4.htm".into();
                    ctx.take_items(SAIRONS_SILVER_HAIR, -1);
                    ctx.give_adena(12070 + 500 * count, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(1, 3) else {
            return;
        };
        let npc_id = ctx.npc_id;
        let chance = CHANCES.iter().find(|c| c.0 == npc_id).map_or(0, |c| c.1);
        if ctx.roll(100) < chance {
            ctx.retarget(member);
            ctx.give_item_randomly(SAIRONS_SILVER_HAIR, 1, 0, 1.0, true);
        }
    }
}
