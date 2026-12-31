//! The Black Judge (30981) removes levels of Death Penalty (skill 5076) for adena. The
//! price depends on the player's expertise grade.

use crate::game_loop::combat::death::death_penalty;
use crate::game_loop::quests::{QuestCtx, QuestScript};

const BLACK_JUDGE: i32 = 30981;
/// Adena per level, indexed by expertise level (none, D, C, B, A, S).
const COSTS: [i64; 6] = [3600, 8640, 25200, 50400, 86400, 144000];
/// The level of this skill is the character's grade of expertise.
const EXPERTISE_SKILL: i32 = 239;
const ADENA: i32 = 57;

pub struct BlackJudge;

impl QuestScript for BlackJudge {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "BlackJudge"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/BlackJudge"
    }
    fn start_npcs(&self) -> &[i32] {
        &[BLACK_JUDGE]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[BLACK_JUDGE]
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[BLACK_JUDGE]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        Some(format!("{BLACK_JUDGE}.html"))
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let level = ctx
            .world
            .objects
            .get_component::<crate::model::components::skills::SkillBook>(&ctx.player)
            .and_then(|b| b.0.get(&EXPERTISE_SKILL).copied())
            .unwrap_or(0)
            .clamp(0, 5);
        match event {
            "remove_info" => Some(format!("30981-0{}.html", level + 1)),
            "remove_dp" => {
                if death_penalty::level(ctx.world, ctx.player) <= 0 {
                    return Some("30981-08.html".into());
                }
                let cost = COSTS[level as usize];
                if ctx.quest_items_count(ADENA) < cost {
                    return Some("30981-07.html".into());
                }
                ctx.take_items(ADENA, cost);
                death_penalty::decrease(ctx.world, ctx.player);
                None
            }
            _ => None,
        }
    }
}
