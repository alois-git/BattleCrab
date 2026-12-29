//! Quest 355: Family Honor.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const GALIBREDO: i32 = 30181;
const PATRIN: i32 = 30929;
// Monsters
const TIMAK_ORC_TROOP_LEADER: i32 = 20767;
const TIMAK_ORC_TROOP_SHAMAN: i32 = 20768;
const TIMAK_ORC_TROOP_WARRIOR: i32 = 20769;
const TIMAK_ORC_TROOP_ARCHER: i32 = 20770;
// Items
const GALIBREDO_BUST: i32 = 4252;
const WORK_OF_BERONA: i32 = 4350;
const STATUE_PROTOTYPE: i32 = 4351;
const STATUE_ORIGINAL: i32 = 4352;
const STATUE_REPLICA: i32 = 4353;
const STATUE_FORGERY: i32 = 4354;
const MIN_LEVEL: i32 = 36;
const ADENA_PER_BUST: i64 = 120;
/// Of 100: below the first a bust, below the second Berona's work.
const MOBS: [(i32, i32, i32); 4] = [
    (TIMAK_ORC_TROOP_LEADER, 44, 54),
    (TIMAK_ORC_TROOP_SHAMAN, 36, 45),
    (TIMAK_ORC_TROOP_WARRIOR, 35, 43),
    (TIMAK_ORC_TROOP_ARCHER, 32, 42),
];

pub struct Q00355FamilyHonor;

impl QuestScript for Q00355FamilyHonor {
    fn id(&self) -> i32 {
        355
    }

    fn name(&self) -> &'static str {
        "Q00355_FamilyHonor"
    }

    fn description(&self) -> &'static str {
        "Family Honor"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00355_FamilyHonor"
    }

    fn start_npcs(&self) -> &[i32] {
        &[GALIBREDO]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[GALIBREDO, PATRIN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            TIMAK_ORC_TROOP_LEADER,
            TIMAK_ORC_TROOP_SHAMAN,
            TIMAK_ORC_TROOP_WARRIOR,
            TIMAK_ORC_TROOP_ARCHER,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[GALIBREDO_BUST]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30181-2.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30181-4b.htm" => {
                let count = ctx.quest_items_count(GALIBREDO_BUST);
                if count > 0 {
                    htmltext = "30181-4.htm".into();
                    let mut reward = 2800 + count * ADENA_PER_BUST;
                    if count >= 100 {
                        htmltext = "30181-4a.htm".into();
                        reward += 5000;
                    }
                    ctx.take_items(GALIBREDO_BUST, count);
                    ctx.give_adena(reward, true);
                }
            }
            "30929-7.htm" => {
                if ctx.has_quest_items(&[WORK_OF_BERONA]) {
                    ctx.take_items(WORK_OF_BERONA, 1);
                    let appraising = ctx.roll(100);
                    let (page, statue) = if appraising < 20 {
                        ("30929-2.htm", None)
                    } else if appraising < 40 {
                        ("30929-3.htm", Some(STATUE_REPLICA))
                    } else if appraising < 60 {
                        ("30929-4.htm", Some(STATUE_ORIGINAL))
                    } else if appraising < 80 {
                        ("30929-5.htm", Some(STATUE_FORGERY))
                    } else {
                        ("30929-6.htm", Some(STATUE_PROTOTYPE))
                    };
                    if let Some(statue) = statue {
                        ctx.give_items(statue, 1);
                    }
                    htmltext = page.into();
                }
            }
            "30181-6.htm" => {
                if ctx.is_started() {
                    let busts = ctx.quest_items_count(GALIBREDO_BUST);
                    if busts > 0 {
                        ctx.give_adena(busts * ADENA_PER_BUST, true);
                    }
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30181-0a.htm"
                } else {
                    "30181-0.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                GALIBREDO => {
                    htmltext = if ctx.has_quest_items(&[GALIBREDO_BUST]) {
                        "30181-3a.htm"
                    } else {
                        "30181-3.htm"
                    }
                    .into();
                }
                PATRIN => htmltext = "30929-0.htm".into(),
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(-1, 1) else {
            return;
        };
        let npc_id = ctx.npc_id;
        let Some(&(_, first, second)) = MOBS.iter().find(|m| m.0 == npc_id) else {
            return;
        };
        let random = ctx.roll(100);
        ctx.retarget(member);
        if random < first {
            ctx.give_item_randomly(GALIBREDO_BUST, 1, 0, 1.0, true);
        } else if random < second {
            ctx.give_item_randomly(WORK_OF_BERONA, 1, 0, 1.0, true);
        }
    }
}
