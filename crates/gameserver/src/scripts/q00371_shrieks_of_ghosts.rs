//! Shriek of Ghosts (371) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00371_ShrieksOfGhosts/Q00371_ShrieksOfGhosts.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const REVA: i32 = 30867;
const PATRIN: i32 = 30929;
// Monsters
const HALLATES_WARRIOR: i32 = 20818;
const HALLATES_KNIGHT: i32 = 20820;
const HALLATES_COMMANDER: i32 = 20824;
// Items
const URN: i32 = 5903;
const PORCELAIN: i32 = 6002;
const MIN_LEVEL: i32 = 59;
/// Of 1000: below the first an urn, below the second a porcelain.
const MOBS: [(i32, i32, i32); 3] = [(HALLATES_WARRIOR, 380, 430), (HALLATES_KNIGHT, 480, 560), (HALLATES_COMMANDER, 500, 580)];

pub struct Q00371ShrieksOfGhosts;

impl QuestScript for Q00371ShrieksOfGhosts {
    fn id(&self) -> i32 {
        371
    }

    fn name(&self) -> &'static str {
        "Q00371_ShrieksOfGhosts"
    }

    fn description(&self) -> &'static str {
        "Shriek of Ghosts"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00371_ShrieksOfGhosts"
    }

    fn start_npcs(&self) -> &[i32] {
        &[REVA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[REVA, PATRIN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[HALLATES_WARRIOR, HALLATES_KNIGHT, HALLATES_COMMANDER]
    }

    fn quest_items(&self) -> &[i32] {
        &[URN, PORCELAIN]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30867-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30867-07.htm" => {
                let mut urns = ctx.quest_items_count(URN);
                if urns > 0 {
                    ctx.take_items(URN, urns);
                    if urns >= 100 {
                        urns += 13;
                        htmltext = "30867-08.htm".into();
                    } else {
                        urns += 7;
                    }
                    ctx.give_adena(urns * 1000, true);
                }
            }
            "30867-10.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
                }
            }
            "APPR" => {
                if ctx.has_quest_items(&[PORCELAIN]) {
                    let chance = ctx.roll(100);
                    ctx.take_items(PORCELAIN, 1);
                    let (item, page) = match chance {
                        ..2 => (Some(6003), "30929-03.htm"),
                        2..32 => (Some(6004), "30929-04.htm"),
                        32..62 => (Some(6005), "30929-05.htm"),
                        62..77 => (Some(6006), "30929-06.htm"),
                        _ => (None, "30929-07.htm"),
                    };
                    if let Some(item) = item {
                        ctx.give_items(item, 1);
                    }
                    htmltext = page.into();
                } else {
                    htmltext = "30929-02.htm".into();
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
                htmltext = if ctx.player_level() < MIN_LEVEL { "30867-01.htm" } else { "30867-02.htm" }.into();
            }
            state::STARTED => match ctx.npc_id {
                REVA => {
                    htmltext = if !ctx.has_quest_items(&[URN]) {
                        "30867-06.htm"
                    } else if ctx.has_quest_items(&[PORCELAIN]) {
                        "30867-05.htm"
                    } else {
                        "30867-04.htm"
                    }
                    .into();
                }
                PATRIN => htmltext = "30929-01.htm".into(),
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc_id = ctx.npc_id;
        let killer = ctx.player;
        let member = if npc_id == HALLATES_COMMANDER {
            (ctx.has_qs() && ctx.is_started()).then_some(killer)
        } else {
            ctx.random_party_member_state(-1, 1)
        };
        let Some(member) = member else {
            return;
        };
        if !ctx.in_party_range(killer, true) {
            return;
        }
        let Some(&(_, first, second)) = MOBS.iter().find(|m| m.0 == npc_id) else {
            return;
        };
        let random = ctx.roll(1000);
        ctx.retarget(member);
        if random < first {
            ctx.give_item_randomly(URN, 1, 0, 1.0, true);
        } else if random < second {
            ctx.give_item_randomly(PORCELAIN, 1, 0, 1.0, true);
        }
    }
}
