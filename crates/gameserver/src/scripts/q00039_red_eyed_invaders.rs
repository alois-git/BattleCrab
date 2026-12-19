//! Red-Eyed Invaders (39) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00039_RedEyedInvaders/Q00039_RedEyedInvaders.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const BABENCO: i32 = 30334;
const BATHIS: i32 = 30332;

// Monsters
const MAILLE_LIZARDMAN: i32 = 20919;
const MAILLE_LIZARDMAN_SCOUT: i32 = 20920;
const MAILLE_LIZARDMAN_GUARD: i32 = 20921;
const ARANEID: i32 = 20925;

// Items
const BLACK_BONE_NECKLACE: i32 = 7178;
const RED_BONE_NECKLACE: i32 = 7179;
const INCENSE_POUCH: i32 = 7180;
const GEM_OF_MAILLE: i32 = 7181;

/// First droplist: npc → { item, other item, chance (of 1,000,000) }.
fn first_dp(npc_id: i32) -> Option<[i32; 3]> {
    match npc_id {
        MAILLE_LIZARDMAN_GUARD => Some([RED_BONE_NECKLACE, BLACK_BONE_NECKLACE, 1_000_000]),
        MAILLE_LIZARDMAN => Some([BLACK_BONE_NECKLACE, RED_BONE_NECKLACE, 1_000_000]),
        MAILLE_LIZARDMAN_SCOUT => Some([BLACK_BONE_NECKLACE, RED_BONE_NECKLACE, 1_000_000]),
        _ => None,
    }
}

/// Second droplist: npc → { item, other item, chance (of 1,000,000) }.
fn second_dp(npc_id: i32) -> Option<[i32; 3]> {
    match npc_id {
        ARANEID => Some([GEM_OF_MAILLE, INCENSE_POUCH, 500_000]),
        MAILLE_LIZARDMAN_GUARD => Some([INCENSE_POUCH, GEM_OF_MAILLE, 300_000]),
        MAILLE_LIZARDMAN_SCOUT => Some([INCENSE_POUCH, GEM_OF_MAILLE, 250_000]),
        _ => None,
    }
}

// Rewards
const GREEN_COLORED_LURE_HG: i32 = 6521;
const BABY_DUCK_RODE: i32 = 6529;
const FISHING_SHOT_NG: i32 = 6535;

pub struct Q00039RedEyedInvaders;

impl QuestScript for Q00039RedEyedInvaders {
    fn id(&self) -> i32 {
        39
    }

    fn name(&self) -> &'static str {
        "Q00039_RedEyedInvaders"
    }

    fn description(&self) -> &'static str {
        "Red-Eyed Invaders"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00039_RedEyedInvaders"
    }

    fn start_npcs(&self) -> &[i32] {
        &[BABENCO]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[BABENCO, BATHIS]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            MAILLE_LIZARDMAN,
            MAILLE_LIZARDMAN_SCOUT,
            MAILLE_LIZARDMAN_GUARD,
            ARANEID,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            BLACK_BONE_NECKLACE,
            RED_BONE_NECKLACE,
            INCENSE_POUCH,
            GEM_OF_MAILLE,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30334-1.htm" => {
                if ctx.is_created() && ctx.player_level() >= 20 {
                    ctx.start_quest();
                }
            }
            "30332-1.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                }
            }
            "30332-3.htm" => {
                if ctx.is_cond(3) {
                    ctx.set_cond(4, true);
                    ctx.take_items(BLACK_BONE_NECKLACE, -1);
                    ctx.take_items(RED_BONE_NECKLACE, -1);
                }
            }
            "30332-5.htm" => {
                if ctx.is_cond(5) {
                    ctx.take_items(INCENSE_POUCH, -1);
                    ctx.take_items(GEM_OF_MAILLE, -1);
                    ctx.give_items(GREEN_COLORED_LURE_HG, 60);
                    ctx.give_items(BABY_DUCK_RODE, 1);
                    ctx.give_items(FISHING_SHOT_NG, 500);
                    ctx.exit_quest(false, true);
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
                htmltext = if ctx.player_level() < 20 {
                    "30334-2.htm"
                } else {
                    "30334-0.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    BABENCO => {
                        htmltext = "30334-3.htm".into();
                    }
                    BATHIS => {
                        if cond == 1 {
                            htmltext = "30332-0.htm".into();
                        } else if cond == 2 {
                            htmltext = "30332-2a.htm".into();
                        } else if cond == 3 {
                            htmltext = "30332-2.htm".into();
                        } else if cond == 4 {
                            htmltext = "30332-3a.htm".into();
                        } else if cond == 5 {
                            htmltext = "30332-4.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            state::COMPLETED => {
                htmltext = ctx.already_completed_html();
            }
            _ => {}
        }

        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc_id = ctx.npc_id;
        // QuestState qs = getRandomPartyMemberState(player, 2, 3, npc);
        let first = ctx.random_party_member_state(2, 3);
        if let Some(member) = first
            && npc_id != ARANEID
        {
            let Some(list) = first_dp(npc_id) else {
                return;
            };
            ctx.retarget(member);
            if ctx.give_item_randomly(list[0], 1, 100, f64::from(list[2]) / 1_000_000.0, true)
                && ctx.quest_items_count(list[1]) == 100
            {
                ctx.set_cond(3, true);
            }
        } else {
            // qs = getRandomPartyMemberState(player, 4, 3, npc);
            if let Some(member) = ctx.random_party_member_state(4, 3)
                && npc_id != MAILLE_LIZARDMAN
            {
                let Some(list) = second_dp(npc_id) else {
                    return;
                };
                ctx.retarget(member);
                if ctx.give_item_randomly(list[0], 1, 30, f64::from(list[2]) / 1_000_000.0, true)
                    && ctx.quest_items_count(list[1]) == 30
                {
                    ctx.set_cond(5, true);
                }
            }
        }
    }
}
