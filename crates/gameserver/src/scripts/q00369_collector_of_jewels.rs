//! Quest 369: Collector of Jewels.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const NELL: i32 = 30376;
// Monsters
const LAKIN_SALAMANDER: i32 = 20609;
const SALAMANDER_ROWIN: i32 = 20612;
const DEATH_FIRE: i32 = 20749;
const LAKIN_UNDINE: i32 = 20616;
const ROWIN_UNDINE: i32 = 20619;
const ROXIDE: i32 = 20747;
// Items
const FLARE_SHARD: i32 = 5882;
const FREEZING_SHARD: i32 = 5883;
const ADENA: i32 = 57;
const MIN_LEVEL: i32 = 25;
/// Monster, shard, chance.
const MOBS_DROP_CHANCES: [(i32, i32, f64); 6] = [
    (LAKIN_SALAMANDER, FLARE_SHARD, 0.63),
    (SALAMANDER_ROWIN, FLARE_SHARD, 0.77),
    (DEATH_FIRE, FLARE_SHARD, 0.85),
    (LAKIN_UNDINE, FREEZING_SHARD, 0.6),
    (ROWIN_UNDINE, FREEZING_SHARD, 0.73),
    (ROXIDE, FREEZING_SHARD, 0.85),
];

pub struct Q00369CollectorOfJewels;

impl QuestScript for Q00369CollectorOfJewels {
    fn id(&self) -> i32 {
        369
    }

    fn name(&self) -> &'static str {
        "Q00369_CollectorOfJewels"
    }

    fn description(&self) -> &'static str {
        "Collector of Jewels"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00369_CollectorOfJewels"
    }

    fn start_npcs(&self) -> &[i32] {
        &[NELL]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[NELL]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            LAKIN_SALAMANDER,
            SALAMANDER_ROWIN,
            DEATH_FIRE,
            LAKIN_UNDINE,
            ROWIN_UNDINE,
            ROXIDE,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[FLARE_SHARD, FREEZING_SHARD]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        match event {
            "30376-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30376-07.htm" => ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET),
            "30376-08.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30376-01.htm"
                } else {
                    "30376-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                let flare = ctx.quest_items_count(FLARE_SHARD);
                let freezing = ctx.quest_items_count(FREEZING_SHARD);
                if cond == 1 {
                    htmltext = "30376-04.htm".into();
                } else if cond == 2 && flare >= 50 && freezing >= 50 {
                    htmltext = "30376-05.htm".into();
                    ctx.set_cond(3, true);
                    ctx.take_items(FLARE_SHARD, -1);
                    ctx.take_items(FREEZING_SHARD, -1);
                    ctx.reward_items(ADENA, 12500);
                } else if cond == 3 {
                    htmltext = "30376-09.htm".into();
                } else if cond == 4 && flare >= 200 && freezing >= 200 {
                    htmltext = "30376-10.htm".into();
                    ctx.take_items(FLARE_SHARD, -1);
                    ctx.take_items(FREEZING_SHARD, -1);
                    ctx.reward_items(ADENA, 63500);
                    ctx.exit_quest(true, true);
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
        let Some(&(_, shard, chance)) = MOBS_DROP_CHANCES.iter().find(|m| m.0 == npc_id) else {
            return;
        };
        ctx.retarget(member);
        let (shards_needed, next_cond) = match ctx.cond() {
            1 => (50, 2),
            3 => (200, 4),
            _ => return,
        };
        ctx.give_item_randomly(shard, 1, shards_needed, chance, true);
        if [FLARE_SHARD, FREEZING_SHARD]
            .iter()
            .all(|&shard| ctx.quest_items_count(shard) >= shards_needed)
        {
            ctx.set_cond(next_cond, false);
        }
    }
}
