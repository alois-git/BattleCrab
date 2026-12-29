//! Quest 649: A Looter and a Railroad Man.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const OBI: i32 = 32052;
// Item
const THIEF_GUILD_MARK: i32 = 8099;
const MIN_LEVEL: i32 = 30;
/// Bandits and their mark chance per mille.
const MONSTERS: [(i32, i32); 8] = [
    (22017, 529),
    (22018, 452),
    (22019, 606),
    (22021, 615),
    (22022, 721),
    (22023, 827),
    (22024, 779),
    (22026, 1000),
];
const KILL_NPCS: [i32; 8] = [22017, 22018, 22019, 22021, 22022, 22023, 22024, 22026];

pub struct Q00649ALooterAndARailroadMan;

impl QuestScript for Q00649ALooterAndARailroadMan {
    fn id(&self) -> i32 {
        649
    }

    fn name(&self) -> &'static str {
        "Q00649_ALooterAndARailroadMan"
    }

    fn description(&self) -> &'static str {
        "A Looter and a Railroad Man"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00649_ALooterAndARailroadMan"
    }

    fn start_npcs(&self) -> &[i32] {
        &[OBI]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[OBI]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[THIEF_GUILD_MARK]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "32052-1.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "32052-3.htm" {
            if ctx.quest_items_count(THIEF_GUILD_MARK) < 200 {
                htmltext = "32052-3a.htm".into();
            } else {
                ctx.take_items(THIEF_GUILD_MARK, -1);
                ctx.give_adena(21698, true);
                ctx.exit_quest(true, true);
            }
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "32052-0a.htm"
                } else {
                    "32052-0.htm"
                }
                .into()
            }
            state::STARTED => match ctx.cond() {
                1 => htmltext = "32052-2a.htm".into(),
                2 => htmltext = "32052-2.htm".into(),
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(1, 3) else {
            return;
        };
        ctx.retarget(member);
        let chance = MONSTERS
            .iter()
            .find(|m| m.0 == ctx.npc_id)
            .map_or(0, |m| m.1);
        if ctx.roll(1000) < chance {
            ctx.give_items(THIEF_GUILD_MARK, 1);
            if ctx.quest_items_count(THIEF_GUILD_MARK) < 200 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
