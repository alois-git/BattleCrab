//! Quest 642: A Powerful Primeval Creature.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const DINN: i32 = 32105;
// Monsters
const ANCIENT_EGG: i32 = 18344;
const KILL_NPCS: [i32; 17] = [
    22196,
    22197,
    22198,
    22199,
    22200,
    22201,
    22202,
    22203,
    22204,
    22205,
    22218,
    22219,
    22220,
    22223,
    22224,
    22225,
    ANCIENT_EGG,
];
// Items
const DINOSAUR_TISSUE: i32 = 8774;
const DINOSAUR_EGG: i32 = 8775;
const MIN_LEVEL: i32 = 75;
/// `event_N`: the N-th recipe.
const REWARDS: [i32; 11] = [
    8690, 8692, 8694, 8696, 8698, 8700, 8702, 8704, 8706, 8708, 8710,
];

fn has_egg_and_tissues(ctx: &QuestCtx) -> bool {
    ctx.quest_items_count(DINOSAUR_TISSUE) >= 150 && ctx.has_quest_items(&[DINOSAUR_EGG])
}

pub struct Q00642APowerfulPrimevalCreature;

impl QuestScript for Q00642APowerfulPrimevalCreature {
    fn id(&self) -> i32 {
        642
    }

    fn name(&self) -> &'static str {
        "Q00642_APowerfulPrimevalCreature"
    }

    fn description(&self) -> &'static str {
        "A Powerful Primeval Creature"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00642_APowerfulPrimevalCreature"
    }

    fn start_npcs(&self) -> &[i32] {
        &[DINN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[DINN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[DINOSAUR_TISSUE, DINOSAUR_EGG]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "32105-04.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "32105-08.htm" {
            if has_egg_and_tissues(ctx) {
                htmltext = "32105-06.htm".into();
            }
        } else if event == "32105-07.htm" {
            let tissues = ctx.quest_items_count(DINOSAUR_TISSUE);
            if tissues > 0 {
                ctx.take_items(DINOSAUR_TISSUE, -1);
                ctx.give_adena(tissues * 5000, true);
            } else {
                htmltext = "32105-08.htm".into();
            }
        } else if event.contains("event_") {
            if has_egg_and_tissues(ctx) {
                // The reward is looked up before the items are taken, so a wrong number
                // costs nothing.
                let recipe = event
                    .split('_')
                    .nth(1)
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|n| REWARDS.get(n).copied())?;
                htmltext = "32105-07.htm".into();
                ctx.take_items(DINOSAUR_TISSUE, 150);
                ctx.take_items(DINOSAUR_EGG, 1);
                ctx.give_adena(44000, true);
                ctx.give_items(recipe, 1);
            } else {
                htmltext = "32105-08.htm".into();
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
                    "32105-00.htm"
                } else {
                    "32105-01.htm"
                }
                .into()
            }
            state::STARTED => {
                htmltext = if ctx.has_quest_items(&[DINOSAUR_TISSUE]) {
                    "32105-05.htm"
                } else {
                    "32105-08.htm"
                }
                .into()
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() || !ctx.in_party_range(ctx.player, true) {
            return;
        }
        if ctx.npc_id == ANCIENT_EGG {
            if ctx.roll(100) < 1 {
                ctx.give_items(DINOSAUR_EGG, 1);
                ctx.play_sound(if ctx.quest_items_count(DINOSAUR_TISSUE) >= 150 {
                    QuestSound::ITEMSOUND_QUEST_MIDDLE
                } else {
                    QuestSound::ITEMSOUND_QUEST_ITEMGET
                });
            }
        } else if ctx.roll(100) < 33 {
            ctx.reward_items(DINOSAUR_TISSUE, 1);
            ctx.play_sound(if has_egg_and_tissues(ctx) {
                QuestSound::ITEMSOUND_QUEST_MIDDLE
            } else {
                QuestSound::ITEMSOUND_QUEST_ITEMGET
            });
        }
    }
}
