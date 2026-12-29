//! Quest 368: Trespassing into the Sacred Area.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const RESTINA: i32 = 30926;
// Monsters
const BLADE_STAKATO: i32 = 20794;
const BLADE_STAKATO_WORKER: i32 = 20795;
const BLADE_STAKATO_WARRIOR: i32 = 20796;
const BLADE_STAKATO_DRONE: i32 = 20797;
// Item
const FANG: i32 = 5881;
const MIN_LEVEL: i32 = 36;
/// Of 1,000,000.
const CHANCES: [(i32, i32); 4] = [
    (BLADE_STAKATO, 500_000),
    (BLADE_STAKATO_WORKER, 770_000),
    (BLADE_STAKATO_WARRIOR, 500_000),
    (BLADE_STAKATO_DRONE, 480_000),
];

pub struct Q00368TrespassingIntoTheHolyGround;

impl QuestScript for Q00368TrespassingIntoTheHolyGround {
    fn id(&self) -> i32 {
        368
    }

    fn name(&self) -> &'static str {
        "Q00368_TrespassingIntoTheHolyGround"
    }

    fn description(&self) -> &'static str {
        "Trespassing into the Sacred Area"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00368_TrespassingIntoTheHolyGround"
    }

    fn start_npcs(&self) -> &[i32] {
        &[RESTINA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[RESTINA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            BLADE_STAKATO,
            BLADE_STAKATO_WORKER,
            BLADE_STAKATO_WARRIOR,
            BLADE_STAKATO_DRONE,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[FANG]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30926-02.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "30926-05.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30926-01a.htm"
                } else {
                    "30926-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let fangs = ctx.quest_items_count(FANG);
                if fangs == 0 {
                    htmltext = "30926-03.htm".into();
                } else {
                    let reward = 250 * fangs + if fangs >= 10 { 5730 } else { 2000 };
                    htmltext = "30926-04.htm".into();
                    ctx.take_items(FANG, -1);
                    ctx.give_adena(reward, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(-1, 1) else {
            return;
        };
        let npc_id = ctx.npc_id;
        let chance = CHANCES.iter().find(|c| c.0 == npc_id).map_or(0, |c| c.1);
        if ctx.roll(1_000_000) < chance {
            ctx.retarget(member);
            ctx.give_items(FANG, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
