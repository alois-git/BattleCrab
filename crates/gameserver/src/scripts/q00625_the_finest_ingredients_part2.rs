//! The Finest Ingredients - Part 2 (625) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00625_TheFinestIngredientsPart2/Q00625_TheFinestIngredientsPart2.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};

// NPCs
const JEREMY: i32 = 31521;
const YETIS_TABLE: i32 = 31542;
// Raid boss
const ICICLE_EMPEROR_BUMBALUMP: i32 = 25296;
// Items
const SOY_SOURCE_JAR: i32 = 7205;
const FOOD_FOR_BUMBALUMP: i32 = 7209;
const SPECIAL_YETI_MEAT: i32 = 7210;
/// Five of one Greater Dye, each about 1 in 6 (cut of 1000, dye).
const DYES: [(i32, i32); 6] = [(167, 4589), (334, 4590), (501, 4591), (668, 4592), (835, 4593), (1000, 4594)];
const BUMBALUMP_LOC: (i32, i32, i32) = (158240, -121536, -2222);
const BUMBALUMP_RESPAWN_TIME: &str = "ICICLE_EMPEROR_BUMBALUMP_RESPAWN_TIME";
const NPC_TALK_DELAY_MS: u64 = 1000 * 1200;
const MIN_LEVEL: i32 = 73;

fn bumbalump_present(ctx: &QuestCtx) -> bool {
    ctx.quest_raid_present(ICICLE_EMPEROR_BUMBALUMP, BUMBALUMP_RESPAWN_TIME)
}

/// Lay the food on the table: the Icicle Emperor comes for it.
fn summon_bumbalump(ctx: &mut QuestCtx) {
    ctx.take_items(FOOD_FOR_BUMBALUMP, 1);
    let (x, y, z) = BUMBALUMP_LOC;
    ctx.add_spawn(ICICLE_EMPEROR_BUMBALUMP, x, y, z, 0, false, 0);
}

pub struct Q00625TheFinestIngredientsPart2;

impl QuestScript for Q00625TheFinestIngredientsPart2 {
    fn id(&self) -> i32 {
        625
    }

    fn name(&self) -> &'static str {
        "Q00625_TheFinestIngredientsPart2"
    }

    fn description(&self) -> &'static str {
        "The Finest Ingredients - Part 2"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00625_TheFinestIngredientsPart2"
    }

    fn start_npcs(&self) -> &[i32] {
        &[JEREMY]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[JEREMY, YETIS_TABLE]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[ICICLE_EMPEROR_BUMBALUMP]
    }

    fn quest_items(&self) -> &[i32] {
        &[FOOD_FOR_BUMBALUMP, SPECIAL_YETI_MEAT]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return None;
        }
        match event {
            "31521-04.htm" => {
                if ctx.is_created() {
                    ctx.start_quest();
                    ctx.take_items(SOY_SOURCE_JAR, 1);
                    ctx.give_items(FOOD_FOR_BUMBALUMP, 1);
                    return Some(event.into());
                }
            }
            "31521-08.html" => {
                if ctx.is_cond(3) {
                    if ctx.has_quest_items(&[SPECIAL_YETI_MEAT]) {
                        let roll = ctx.roll(1000);
                        if let Some(&(_, dye)) = DYES.iter().find(|d| roll < d.0) {
                            ctx.reward_items(dye, 5);
                        }
                        ctx.exit_quest(true, true);
                        return Some(event.into());
                    }
                    return Some("31521-09.html".into());
                }
            }
            "31542-02.html" => {
                if ctx.is_cond(1) {
                    if !ctx.has_quest_items(&[FOOD_FOR_BUMBALUMP]) {
                        return Some("31542-04.html".into());
                    }
                    ctx.set_cond(2, true);
                    if bumbalump_present(ctx) {
                        return Some("31542-03.html".into());
                    }
                    summon_bumbalump(ctx);
                    return Some(event.into());
                } else if ctx.is_cond(2) && ctx.has_quest_items(&[FOOD_FOR_BUMBALUMP]) {
                    if bumbalump_present(ctx) {
                        return Some("31542-03.html".into());
                    }
                    summon_bumbalump(ctx);
                    return Some(event.into());
                }
            }
            _ => {}
        }
        None
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        if name == "NPC_TALK" && bumbalump_present(ctx) {
            ctx.npc_say_text("Oooh!");
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        match ctx.npc_id {
            JEREMY => {
                if ctx.is_created() {
                    htmltext = if ctx.player_level() < MIN_LEVEL {
                        "31521-03.htm".into()
                    } else if ctx.has_quest_items(&[SOY_SOURCE_JAR]) {
                        "31521-01.htm".into()
                    } else {
                        "31521-02.htm".into()
                    };
                } else if ctx.is_started() {
                    match ctx.cond() {
                        1 => htmltext = "31521-05.html".into(),
                        2 => htmltext = "31521-06.html".into(),
                        3 => htmltext = "31521-07.html".into(),
                        _ => {}
                    }
                } else if ctx.is_completed() {
                    htmltext = ctx.already_completed_html();
                }
            }
            YETIS_TABLE => match ctx.cond() {
                1 => htmltext = if bumbalump_present(ctx) { "31542-05.html" } else { "31542-01.html" }.into(),
                2 => {
                    htmltext = if bumbalump_present(ctx) {
                        "31542-03.html".into()
                    } else if ctx.has_quest_items(&[FOOD_FOR_BUMBALUMP]) {
                        summon_bumbalump(ctx);
                        "31542-02.html".into()
                    } else {
                        "31542-04.html".into()
                    };
                }
                3 => htmltext = "31542-05.html".into(),
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        ctx.start_script_timer("NPC_TALK", NPC_TALK_DELAY_MS, npc, 0, false);
        ctx.npc_say_text("I smell something delicious...");
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let killer = ctx.player;
        for player in ctx.for_each_player_targets(true, false) {
            ctx.retarget(player);
            if ctx.has_qs() && ctx.is_cond(2) && ctx.in_party_range(player, true) {
                ctx.set_cond(3, true);
                ctx.give_items(SPECIAL_YETI_MEAT, 1);
            }
        }
        ctx.retarget(killer);
        ctx.set_quest_raid_respawn(BUMBALUMP_RESPAWN_TIME, 43_200_000, 129_600_000);
    }
}
