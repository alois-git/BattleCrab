//! Legacy of Insolence (372) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00372_LegacyOfInsolence/Q00372_LegacyOfInsolence.java`.
//!
//! Ancient parchments drop; full sets of the numbered texts buy armor parts
//! and recipes: the 13 blueprints from Walderal (pick the armor set), the
//! genealogies from Holly, the epics from Patrin, the revelations from
//! Claudia or Desmond.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const WALDERAL: i32 = 30844;
const PATRIN: i32 = 30929;
const HOLLY: i32 = 30839;
const CLAUDIA: i32 = 31001;
const DESMOND: i32 = 30855;
// Monsters
const CORRUPT_SAGE: i32 = 20817;
const ERIN_EDIUNCE: i32 = 20821;
const HALLATES_INSPECTOR: i32 = 20825;
const PLATINUM_TRIBE_OVERLORD: i32 = 20829;
const PLATINUM_GUARDIAN_PREFECT: i32 = 21069;
const MESSENGER_ANGEL: i32 = 21063;
// The numbered texts, first to last.
const BLUEPRINTS: (i32, i32) = (5989, 6001);
const IMPERIAL_GENEALOGIES: (i32, i32) = (5984, 5988);
const ANCIENT_EPICS: (i32, i32) = (5979, 5983);
const REVELATIONS_OF_THE_SEALS: (i32, i32) = (5972, 5978);
const ADENA_REWARD: i64 = 4000;
const MIN_LEVEL: i32 = 59;

/// Monster, parchment (red, blue, black, white), chance of 1,000,000.
const MONSTERS_DROPS: [(i32, i32, i32); 6] = [
    (CORRUPT_SAGE, 5966, 300_000),
    (ERIN_EDIUNCE, 5966, 400_000),
    (HALLATES_INSPECTOR, 5966, 460_000),
    (PLATINUM_TRIBE_OVERLORD, 5967, 400_000),
    (PLATINUM_GUARDIAN_PREFECT, 5968, 250_000),
    (MESSENGER_ANGEL, 5969, 250_000),
];

/// An armor set's three parts (boots lining, gloves, helmet) and three
/// recipes.
struct ArmorSet {
    parts: [i32; 3],
    recipes: [i32; 3],
}

const DARK_CRYSTAL: ArmorSet = ArmorSet { parts: [5496, 5508, 5525], recipes: [5368, 5392, 5426] };
const TALLUM: ArmorSet = ArmorSet { parts: [5497, 5509, 5526], recipes: [5370, 5394, 5428] };
const NIGHTMARE: ArmorSet = ArmorSet { parts: [5502, 5514, 5527], recipes: [5380, 5404, 5430] };
const MAJESTIC: ArmorSet = ArmorSet { parts: [5503, 5515, 5528], recipes: [5382, 5406, 5432] };

fn has_set(ctx: &QuestCtx, (first, last): (i32, i32)) -> bool {
    (first..=last).all(|item| ctx.has_quest_items(&[item]))
}

fn take_set(ctx: &mut QuestCtx, (first, last): (i32, i32)) {
    for item in first..=last {
        ctx.take_items(item, 1);
    }
}

fn reward_all(ctx: &mut QuestCtx, items: &[i32]) {
    for &item in items {
        ctx.reward_items(item, 1);
    }
}

/// Walderal's reward for the blueprints: below the cuts (of 100) one part
/// each, then all three parts, then one recipe each, else all three recipes.
fn reward_blueprints(ctx: &mut QuestCtx, set: &ArmorSet, cuts: [i32; 7]) {
    let chance = ctx.roll(100);
    match cuts.iter().position(|&cut| chance < cut) {
        Some(i @ 0..=2) => reward_all(ctx, &[set.parts[i]]),
        Some(3) => reward_all(ctx, &set.parts),
        Some(i @ 4..=6) => reward_all(ctx, &[set.recipes[i - 4]]),
        _ => reward_all(ctx, &set.recipes),
    }
}

/// Holly's, Patrin's, Claudia's or Desmond's reward: one part each below
/// the first three cuts, all three below the fourth, else 4000 adena.
fn reward_texts(ctx: &mut QuestCtx, set: &ArmorSet, cuts: [i32; 4]) {
    let chance = ctx.roll(100);
    match cuts.iter().position(|&cut| chance < cut) {
        Some(i @ 0..=2) => reward_all(ctx, &[set.parts[i]]),
        Some(_) => reward_all(ctx, &set.parts),
        None => ctx.give_adena(ADENA_REWARD, true),
    }
}

pub struct Q00372LegacyOfInsolence;

impl QuestScript for Q00372LegacyOfInsolence {
    fn id(&self) -> i32 {
        372
    }

    fn name(&self) -> &'static str {
        "Q00372_LegacyOfInsolence"
    }

    fn description(&self) -> &'static str {
        "Legacy of Insolence"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00372_LegacyOfInsolence"
    }

    fn start_npcs(&self) -> &[i32] {
        &[WALDERAL]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[WALDERAL, PATRIN, HOLLY, CLAUDIA, DESMOND]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[CORRUPT_SAGE, ERIN_EDIUNCE, HALLATES_INSPECTOR, PLATINUM_TRIBE_OVERLORD, PLATINUM_GUARDIAN_PREFECT, MESSENGER_ANGEL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let armor_choice = event.parse::<i32>().ok().filter(|n| (0..4).contains(n));
        if event == "30844-04.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "30844-05b.htm" {
            if ctx.is_cond(1) {
                ctx.set_cond(2, true);
            }
        } else if event == "30844-07.htm" {
            if !has_set(ctx, BLUEPRINTS) {
                htmltext = "30844-06.htm".into();
            }
        } else if let Some(choice) = armor_choice
            && ctx.is_started()
        {
            if !has_set(ctx, BLUEPRINTS) {
                htmltext = "30844-07a.htm".into();
            } else {
                take_set(ctx, BLUEPRINTS);
                match choice {
                    0 => reward_blueprints(ctx, &DARK_CRYSTAL, [10, 20, 30, 40, 51, 62, 79]),
                    1 => reward_blueprints(ctx, &TALLUM, [10, 20, 30, 40, 51, 62, 79]),
                    2 => reward_blueprints(ctx, &NIGHTMARE, [17, 34, 49, 58, 70, 82, 92]),
                    _ => reward_blueprints(ctx, &MAJESTIC, [17, 34, 49, 58, 70, 82, 92]),
                }
                htmltext = format!("30844-07-{event}.htm");
            }
        } else if event == "30844-09.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL { "30844-01.htm" } else { "30844-02.htm" }.into();
            }
            state::STARTED => {
                let npc_id = ctx.npc_id;
                let trade = match npc_id {
                    WALDERAL => {
                        htmltext = "30844-05.htm".into();
                        None
                    }
                    HOLLY => Some((IMPERIAL_GENEALOGIES, &DARK_CRYSTAL, [30, 60, 80, 90])),
                    PATRIN => Some((ANCIENT_EPICS, &TALLUM, [30, 60, 80, 90])),
                    CLAUDIA => Some((REVELATIONS_OF_THE_SEALS, &NIGHTMARE, [31, 62, 75, 83])),
                    DESMOND => Some((REVELATIONS_OF_THE_SEALS, &MAJESTIC, [31, 62, 75, 83])),
                    _ => None,
                };
                if let Some((texts, set, cuts)) = trade {
                    if has_set(ctx, texts) {
                        take_set(ctx, texts);
                        reward_texts(ctx, set, cuts);
                        htmltext = format!("{npc_id}-02.htm");
                    } else {
                        htmltext = format!("{npc_id}-01.htm");
                    }
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc_id = ctx.npc_id;
        let member = if npc_id == HALLATES_INSPECTOR || npc_id == PLATINUM_TRIBE_OVERLORD {
            (ctx.has_qs() && ctx.is_started()).then_some(ctx.player)
        } else {
            ctx.random_party_member_state(-1, 1)
        };
        let Some(member) = member else {
            return;
        };
        let Some(&(_, parchment, chance)) = MONSTERS_DROPS.iter().find(|d| d.0 == npc_id) else {
            return;
        };
        if ctx.roll(1_000_000) < chance {
            ctx.retarget(member);
            ctx.give_items(parchment, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
