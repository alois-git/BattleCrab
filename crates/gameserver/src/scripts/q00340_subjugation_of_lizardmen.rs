//! Quest 340: Subjugation of Lizardmen.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const WEISZ: i32 = 30385;
const ADONIUS: i32 = 30375;
const LEVIAN: i32 = 30037;
const CHEST: i32 = 30989;
// Monsters
const FELIM_LIZARDMAN: i32 = 20008;
const FELIM_LIZARDMAN_SCOUT: i32 = 20010;
const FELIM_LIZARDMAN_WARRIOR: i32 = 20014;
const LANGK_LIZARDMAN_WARRIOR: i32 = 20024;
const LANGK_LIZARDMAN_SCOUT: i32 = 20027;
const LANGK_LIZARDMAN: i32 = 20030;
const SERPENT_DEMON_BIFRONS: i32 = 25146;
// Items
const CARGO: i32 = 4255;
const HOLY: i32 = 4256;
const ROSARY: i32 = 4257;
const TOTEM: i32 = 4258;
const MIN_LEVEL: i32 = 17;
const CHEST_DESPAWN_MS: u64 = 30_000;

pub struct Q00340SubjugationOfLizardmen;

impl QuestScript for Q00340SubjugationOfLizardmen {
    fn id(&self) -> i32 {
        340
    }

    fn name(&self) -> &'static str {
        "Q00340_SubjugationOfLizardmen"
    }

    fn description(&self) -> &'static str {
        "Subjugation of Lizardmen"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00340_SubjugationOfLizardmen"
    }

    fn start_npcs(&self) -> &[i32] {
        &[WEISZ]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[WEISZ, ADONIUS, LEVIAN, CHEST]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            FELIM_LIZARDMAN_WARRIOR,
            FELIM_LIZARDMAN_SCOUT,
            FELIM_LIZARDMAN,
            LANGK_LIZARDMAN,
            LANGK_LIZARDMAN_SCOUT,
            LANGK_LIZARDMAN_WARRIOR,
            SERPENT_DEMON_BIFRONS,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[CARGO, HOLY, ROSARY, TOTEM]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        match event {
            "30385-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30385-07.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                    ctx.take_items(CARGO, -1);
                }
            }
            "30385-09.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[CARGO]) {
                    ctx.take_items(CARGO, -1);
                    ctx.give_adena(4090, true);
                }
            }
            "30385-10.htm" => {
                if ctx.is_started() {
                    ctx.take_items(CARGO, -1);
                    ctx.give_adena(4090, true);
                    ctx.exit_quest(true, false);
                }
            }
            "30375-02.htm" => {
                if ctx.is_cond(2) {
                    ctx.set_cond(3, true);
                }
            }
            "30037-02.htm" => {
                if ctx.is_cond(4) {
                    ctx.set_cond(5, true);
                }
            }
            "30989-02.htm" => {
                if ctx.is_cond(5) {
                    ctx.set_cond(6, true);
                    ctx.give_items(TOTEM, 1);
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
                    "30385-01.htm"
                } else {
                    "30385-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                let page = match (ctx.npc_id, cond) {
                    (WEISZ, 1) => Some(if ctx.quest_items_count(CARGO) < 30 {
                        "30385-05.htm"
                    } else {
                        "30385-06.htm"
                    }),
                    (WEISZ, 2) => Some("30385-11.htm"),
                    (WEISZ, 7) => {
                        ctx.give_adena(14700, true);
                        ctx.exit_quest(false, true);
                        Some("30385-13.htm")
                    }
                    (ADONIUS, 2) => Some("30375-01.htm"),
                    (ADONIUS, 3) => {
                        if ctx.has_quest_items(&[ROSARY, HOLY]) {
                            ctx.set_cond(4, true);
                            ctx.take_items(HOLY, -1);
                            ctx.take_items(ROSARY, -1);
                            Some("30375-04.htm")
                        } else {
                            Some("30375-03.htm")
                        }
                    }
                    (ADONIUS, 4) => Some("30375-05.htm"),
                    (LEVIAN, 4) => Some("30037-01.htm"),
                    (LEVIAN, 5) => Some("30037-03.htm"),
                    (LEVIAN, 6) => {
                        ctx.set_cond(7, true);
                        ctx.take_items(TOTEM, -1);
                        Some("30037-04.htm")
                    }
                    (LEVIAN, 7) => Some("30037-05.htm"),
                    (CHEST, 5) => Some("30989-01.htm"),
                    (CHEST, _) => Some("30989-03.htm"),
                    _ => None,
                };
                if let Some(page) = page {
                    htmltext = page.into();
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        match ctx.npc_id {
            FELIM_LIZARDMAN_WARRIOR | FELIM_LIZARDMAN_SCOUT | FELIM_LIZARDMAN => {
                if !ctx.has_qs() || !ctx.is_cond(1) {
                    return;
                }
                let chance = match ctx.npc_id {
                    FELIM_LIZARDMAN => 50,
                    FELIM_LIZARDMAN_SCOUT => 52,
                    _ => 55,
                };
                if ctx.quest_items_count(CARGO) < 30 && ctx.roll(100) < chance {
                    ctx.give_items(CARGO, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
            LANGK_LIZARDMAN | LANGK_LIZARDMAN_SCOUT | LANGK_LIZARDMAN_WARRIOR => {
                if !ctx.has_qs() || !ctx.is_cond(3) {
                    return;
                }
                let holy = ctx.has_quest_items(&[HOLY]);
                if !holy && ctx.roll(100) < 10 {
                    ctx.give_items(HOLY, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                } else if holy && !ctx.has_quest_items(&[ROSARY]) && ctx.roll(100) < 10 {
                    ctx.give_items(ROSARY, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
            SERPENT_DEMON_BIFRONS => {
                if ctx.random_party_member_with_state(state::STARTED).is_some() {
                    let npc = ctx.npc;
                    ctx.add_spawn_at_object(CHEST, npc, false, CHEST_DESPAWN_MS);
                }
            }
            _ => {}
        }
    }
}
