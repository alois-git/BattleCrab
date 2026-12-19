//! Lizardmen's Conspiracy (298) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00298_LizardmensConspiracy/Q00298_LizardmensConspiracy.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const PRAGA: i32 = 30333;
const ROHMER: i32 = 30344;
// Monsters
const MAILLE_LIZARDMAN_WARRIOR: i32 = 20922;
const MAILLE_LIZARDMAN_SHAMAN: i32 = 20923;
const MAILLE_LIZARDMAN_MATRIARCH: i32 = 20924;
const POISON_ARANEID: i32 = 20926;
const KING_OF_THE_ARANEID: i32 = 20927;
// Items
const PATROL_REPORT: i32 = 7182;
const WHITE_GEM: i32 = 7183;
const RED_GEM: i32 = 7184;
const MIN_LEVEL: i32 = 25;

pub struct Q00298LizardmensConspiracy;

impl QuestScript for Q00298LizardmensConspiracy {
    fn id(&self) -> i32 {
        298
    }

    fn name(&self) -> &'static str {
        "Q00298_LizardmensConspiracy"
    }

    fn description(&self) -> &'static str {
        "Lizardmen's Conspiracy"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00298_LizardmensConspiracy"
    }

    fn start_npcs(&self) -> &[i32] {
        &[PRAGA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[PRAGA, ROHMER]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            POISON_ARANEID,
            KING_OF_THE_ARANEID,
            MAILLE_LIZARDMAN_WARRIOR,
            MAILLE_LIZARDMAN_SHAMAN,
            MAILLE_LIZARDMAN_MATRIARCH,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[PATROL_REPORT, WHITE_GEM, RED_GEM]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30333-1.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                    ctx.give_items(PATROL_REPORT, 1);
                }
            }
            "30344-1.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[PATROL_REPORT]) {
                    ctx.set_cond(2, true);
                    ctx.take_items(PATROL_REPORT, -1);
                }
            }
            "30344-4.htm" => {
                if ctx.is_cond(3) {
                    htmltext = "30344-3.htm".into();
                    ctx.take_items(WHITE_GEM, -1);
                    ctx.take_items(RED_GEM, -1);
                    ctx.add_exp_and_sp(0, 42000);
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
                htmltext = if ctx.player_level() < MIN_LEVEL { "30333-0b.htm" } else { "30333-0a.htm" }.into();
            }
            state::STARTED => match ctx.npc_id {
                PRAGA => htmltext = "30333-2.htm".into(),
                ROHMER => {
                    htmltext = if !ctx.is_cond(1) {
                        "30344-2.htm"
                    } else if ctx.has_quest_items(&[PATROL_REPORT]) {
                        "30344-0.htm"
                    } else {
                        "30344-0a.htm"
                    }
                    .into();
                }
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    /// CT_0 picks a party member at cond 2 but gives the gems to the killer
    /// (`giveItems(player, …)`), and sets cond 3 on the member when the
    /// killer's counts are full. Solo it is the same player.
    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(2, 3) else {
            return;
        };
        let (gem, other_gem, chance) = match ctx.npc_id {
            MAILLE_LIZARDMAN_WARRIOR => (WHITE_GEM, RED_GEM, 40),
            MAILLE_LIZARDMAN_SHAMAN => (WHITE_GEM, RED_GEM, 45),
            MAILLE_LIZARDMAN_MATRIARCH => (WHITE_GEM, RED_GEM, 35),
            POISON_ARANEID | KING_OF_THE_ARANEID => (RED_GEM, WHITE_GEM, 40),
            _ => return,
        };
        if ctx.roll(100) >= chance {
            return;
        }
        ctx.give_items(gem, 1);
        if ctx.quest_items_count(gem) < 50 {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        } else if ctx.quest_items_count(other_gem) >= 50 {
            let killer = ctx.retarget(member);
            ctx.set_cond(3, true);
            ctx.retarget(killer);
        }
    }
}
