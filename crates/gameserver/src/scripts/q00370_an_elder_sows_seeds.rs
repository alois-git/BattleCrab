//! An Elder Sows Seeds (370) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00370_AnElderSowsSeeds/Q00370_AnElderSowsSeeds.java`.
//!
//! Reference port for `giveItemRandomly` + the two party pickers (see
//! `docs/pure-interlude/quest_port_brief.md`): `getRandomPartyMemberState(
//! player, -1, 3, npc)` gates the kill on "someone in the party has the quest
//! STARTED"; the integer-chance mobs then pick the lucky looter with
//! `getRandomPartyMember(player, npc)` (any member near the mob, quest or
//! not), the fractional-chance mobs credit the state holder through
//! `giveItemRandomly`. Unlimited collection (limit 0), repeatable.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPC
const CASIAN: i32 = 30612;

// Items
const SPELLBOOK_PAGE: i32 = 5916;
const CHAPTER_OF_FIRE: i32 = 5917;
const CHAPTER_OF_WATER: i32 = 5918;
const CHAPTER_OF_WIND: i32 = 5919;
const CHAPTER_OF_EARTH: i32 = 5920;

const MONSTERS: [i32; 5] = [20082, 20084, 20086, 20089, 20090];

/// `MOBS1` — `getRandom(100) <` chance, then `giveItemRandomly(…, 1.0)`.
fn mobs1_chance(npc_id: i32) -> Option<i32> {
    match npc_id {
        20082 => Some(9),  // ant_recruit
        20086 => Some(9),  // ant_guard
        20090 => Some(22), // noble_ant_leader
        _ => None,
    }
}

/// `MOBS2` — the `giveItemRandomly` chance itself.
fn mobs2_chance(npc_id: i32) -> f64 {
    match npc_id {
        20084 => 0.101, // ant_patrol
        20089 => 0.100, // noble_ant
        _ => 0.0,
    }
}

pub struct Q00370AnElderSowsSeeds;

impl QuestScript for Q00370AnElderSowsSeeds {
    fn id(&self) -> i32 {
        370
    }

    fn name(&self) -> &'static str {
        "Q00370_AnElderSowsSeeds"
    }

    fn description(&self) -> &'static str {
        "An Elder Sows Seeds"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00370_AnElderSowsSeeds"
    }

    fn start_npcs(&self) -> &[i32] {
        &[CASIAN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[CASIAN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &MONSTERS
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30612-3.htm" => {
                if ctx.is_created() && ctx.player_level() >= 28 {
                    ctx.start_quest();
                }
            }
            "30612-6.htm" => {
                if ctx.has_quest_items(&[
                    CHAPTER_OF_FIRE,
                    CHAPTER_OF_WATER,
                    CHAPTER_OF_WIND,
                    CHAPTER_OF_EARTH,
                ]) {
                    htmltext = "30612-8.htm".into();
                    ctx.take_items(CHAPTER_OF_FIRE, 1);
                    ctx.take_items(CHAPTER_OF_WATER, 1);
                    ctx.take_items(CHAPTER_OF_WIND, 1);
                    ctx.take_items(CHAPTER_OF_EARTH, 1);
                    ctx.give_adena(3600, true);
                }
            }
            "30612-9.htm" => {
                if ctx.is_started() {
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
                htmltext = if ctx.player_level() < 28 {
                    "30612-0a.htm"
                } else {
                    "30612-0.htm"
                }
                .into();
            }
            state::STARTED => htmltext = "30612-4.htm".into(),
            _ => {}
        }

        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(holder) = ctx.random_party_member_state(-1, 3) else {
            return;
        };
        if let Some(chance) = mobs1_chance(ctx.npc_id) {
            if ctx.roll(100) < chance
                && let Some(lucky) = ctx.random_party_member_near_npc()
            {
                ctx.retarget(lucky);
                ctx.give_item_randomly(SPELLBOOK_PAGE, 1, 0, 1.0, true);
            }
        } else {
            ctx.retarget(holder);
            ctx.give_item_randomly(SPELLBOOK_PAGE, 1, 0, mobs2_chance(ctx.npc_id), true);
        }
    }
}
