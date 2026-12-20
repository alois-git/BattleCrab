//! Grave Robber Annihilation (644) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00644_GraveRobberAnnihilation/Q00644_GraveRobberAnnihilation.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const KARUDA: i32 = 32017;
// Item
const ORC_GRAVE_GOODS: i32 = 8088;
const MIN_LEVEL: i32 = 20;
/// Grave robbers and their drop chance per mille.
const MOBS: [(i32, i32); 5] = [(22003, 714), (22004, 841), (22005, 746), (22006, 778), (22008, 810)];
const KILL_NPCS: [i32; 5] = [22003, 22004, 22005, 22006, 22008];
/// Reward bypass "0".."5": item and count.
const REWARDS: [(i32, i64); 6] = [(1865, 30), (1867, 40), (1872, 40), (1871, 30), (1870, 30), (1869, 30)];

pub struct Q00644GraveRobberAnnihilation;

impl QuestScript for Q00644GraveRobberAnnihilation {
    fn id(&self) -> i32 {
        644
    }

    fn name(&self) -> &'static str {
        "Q00644_GraveRobberAnnihilation"
    }

    fn description(&self) -> &'static str {
        "Grave Robber Annihilation"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00644_GraveRobberAnnihilation"
    }

    fn start_npcs(&self) -> &[i32] {
        &[KARUDA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[KARUDA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[ORC_GRAVE_GOODS]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let reward = event.parse::<usize>().ok().and_then(|i| REWARDS.get(i)).copied();
        if event == "32017-02.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if let Some((item, count)) = reward
            && ctx.is_cond(2)
        {
            htmltext = "32017-04.htm".into();
            ctx.take_items(ORC_GRAVE_GOODS, -1);
            ctx.reward_items(item, count);
            ctx.exit_quest(true, true);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => htmltext = if ctx.player_level() < MIN_LEVEL { "32017-06.htm" } else { "32017-01.htm" }.into(),
            state::STARTED => match ctx.cond() {
                1 => htmltext = "32017-05.htm".into(),
                2 => htmltext = "32017-07.htm".into(),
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
        let chance = MOBS.iter().find(|m| m.0 == ctx.npc_id).map_or(0, |m| m.1);
        if ctx.roll(1000) < chance {
            ctx.give_items(ORC_GRAVE_GOODS, 1);
            if ctx.quest_items_count(ORC_GRAVE_GOODS) < 120 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
