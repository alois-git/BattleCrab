//! The Hidden Veins (293) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00293_TheHiddenVeins/Q00293_TheHiddenVeins.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const FILAUR: i32 = 30535;
const CHINCHIRIN: i32 = 30539;
// Monsters
const UTUKU_ORC: i32 = 20446;
const UTUKU_ARCHER: i32 = 20447;
const UTUKU_GRUNT: i32 = 20448;
// Items
const CHRYSOLITE_ORE: i32 = 1488;
const TORN_MAP_FRAGMENT: i32 = 1489;
const HIDDEN_VEIN_MAP: i32 = 1490;
// Reward
const SOULSHOT_FOR_BEGINNERS: i32 = 5789;
const RACE_DWARF: i32 = 4;
const MIN_LEVEL: i32 = 6;
/// `PlayerVariables.NEWBIE_SHOTS_RECEIVED`.
const NEWBIE_SHOTS_RECEIVED: &str = "NEWBIE_SHOTS_RECEIVED";

pub struct Q00293TheHiddenVeins;

impl QuestScript for Q00293TheHiddenVeins {
    fn id(&self) -> i32 {
        293
    }

    fn name(&self) -> &'static str {
        "Q00293_TheHiddenVeins"
    }

    fn description(&self) -> &'static str {
        "The Hidden Veins"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00293_TheHiddenVeins"
    }

    fn start_npcs(&self) -> &[i32] {
        &[FILAUR]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[FILAUR, CHINCHIRIN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[UTUKU_ORC, UTUKU_ARCHER, UTUKU_GRUNT]
    }

    fn quest_items(&self) -> &[i32] {
        &[CHRYSOLITE_ORE, TORN_MAP_FRAGMENT, HIDDEN_VEIN_MAP]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30535-03.htm" => {
                if ctx.is_created() && ctx.player_race() == RACE_DWARF && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30535-06.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
                }
            }
            "30539-02.htm" => {
                if ctx.quest_items_count(TORN_MAP_FRAGMENT) >= 4 {
                    htmltext = "30539-03.htm".into();
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.take_items(TORN_MAP_FRAGMENT, 4);
                    ctx.give_items(HIDDEN_VEIN_MAP, 1);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != RACE_DWARF {
                    "30535-00.htm"
                } else if ctx.player_level() < MIN_LEVEL {
                    "30535-01.htm"
                } else {
                    "30535-02.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                FILAUR => htmltext = filaur_talk(ctx).into(),
                CHINCHIRIN => htmltext = "30539-01.htm".into(),
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        let chance = ctx.roll(100);
        if chance > 50 {
            ctx.give_items(CHRYSOLITE_ORE, 1);
        } else if chance < 5 {
            ctx.give_items(TORN_MAP_FRAGMENT, 1);
        }
    }
}

fn filaur_talk(ctx: &mut QuestCtx) -> &'static str {
    let chrysolite_ores = ctx.quest_items_count(CHRYSOLITE_ORE);
    let hidden_vein_maps = ctx.quest_items_count(HIDDEN_VEIN_MAP);
    if chrysolite_ores + hidden_vein_maps == 0 {
        return "30535-04.htm";
    }
    let page = if hidden_vein_maps > 0 {
        if chrysolite_ores > 0 { "30535-09.htm" } else { "30535-08.htm" }
    } else {
        "30535-05.htm"
    };
    let mut reward = chrysolite_ores * 5 + hidden_vein_maps * 500;
    if !ctx.alt_villages_rep_quest_reward() {
        if chrysolite_ores >= 10 {
            reward += 2000;
        }
        if hidden_vein_maps >= 10 {
            reward += 2000;
        }
    }
    ctx.take_items(CHRYSOLITE_ORE, -1);
    ctx.take_items(HIDDEN_VEIN_MAP, -1);
    ctx.give_adena(reward, true);
    // Give newbie reward if player is eligible.
    if ctx.is_newbie() && ctx.get_int("Reward") == 0 {
        let received = ctx.player_var_int(NEWBIE_SHOTS_RECEIVED, 0);
        if received < 1 {
            ctx.give_items(SOULSHOT_FOR_BEGINNERS, 6000);
            ctx.play_tutorial_voice("tutorial_voice_026");
            ctx.set_var("Reward", "1");
            ctx.set_player_var_int(NEWBIE_SHOTS_RECEIVED, received + 1);
        }
    }
    page
}
