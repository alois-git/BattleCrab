//! Hunting Leto Lizardman (300) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00300_HuntingLetoLizardman/Q00300_HuntingLetoLizardman.java`.
//!
//! Reference port for the repeatable party kill-collect shape (see
//! `docs/pure-interlude/quest_port_brief.md`): `random_nearby_party_member(
//! Some(1))` picks who is credited, the ctx is retargeted onto
//! them, then 60 bracelets → cond 2 → a random turn-in reward and a
//! repeatable exit.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const RATH: i32 = 30126;

// Monsters
const LETO_LIZARDMAN: i32 = 20577;
const LETO_LIZARDMAN_ARCHER: i32 = 20578;
const LETO_LIZARDMAN_SOLDIER: i32 = 20579;
const LETO_LIZARDMAN_WARRIOR: i32 = 20580;
const LETO_LIZARDMAN_OVERLORD: i32 = 20582;
const MONSTERS: [i32; 5] = [
    LETO_LIZARDMAN,
    LETO_LIZARDMAN_ARCHER,
    LETO_LIZARDMAN_SOLDIER,
    LETO_LIZARDMAN_WARRIOR,
    LETO_LIZARDMAN_OVERLORD,
];

// Item
const BRACELET: i32 = 7139;

/// `CHANCES` — drop chance out of 1,000,000.
fn chance(npc_id: i32) -> i32 {
    match npc_id {
        LETO_LIZARDMAN => 300_000,
        LETO_LIZARDMAN_ARCHER => 320_000,
        LETO_LIZARDMAN_SOLDIER => 350_000,
        LETO_LIZARDMAN_WARRIOR => 650_000,
        LETO_LIZARDMAN_OVERLORD => 700_000,
        _ => 0,
    }
}

pub struct Q00300HuntingLetoLizardman;

impl QuestScript for Q00300HuntingLetoLizardman {
    fn id(&self) -> i32 {
        300
    }

    fn name(&self) -> &'static str {
        "Q00300_HuntingLetoLizardman"
    }

    fn description(&self) -> &'static str {
        "Hunting Leto Lizardman"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00300_HuntingLetoLizardman"
    }

    fn start_npcs(&self) -> &[i32] {
        &[RATH]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[RATH]
    }

    fn kill_npcs(&self) -> &[i32] {
        &MONSTERS
    }

    fn quest_items(&self) -> &[i32] {
        &[BRACELET]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "30126-03.htm" && ctx.is_created() && ctx.player_level() >= 34 {
            ctx.start_quest();
        } else if event == "30126-05.htm" && ctx.quest_items_count(BRACELET) >= 60 {
            htmltext = "30126-06.htm".into();
            ctx.take_items(BRACELET, -1);

            match ctx.roll(100) {
                ..50 => ctx.give_adena(30000, true),
                50..75 => ctx.reward_items(1867, 50),
                _ => ctx.reward_items(1872, 50),
            }

            ctx.exit_quest(true, true);
        }

        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 34 {
                    "30126-01.htm"
                } else {
                    "30126-02.htm"
                }
                .into();
            }
            state::STARTED => {
                htmltext = if ctx.is_cond(1) {
                    "30126-04a.htm"
                } else {
                    "30126-04.htm"
                }
                .into();
            }
            _ => {}
        }

        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_nearby_party_member(Some(1)) else {
            return;
        };

        if ctx.roll(1_000_000) < chance(ctx.npc_id) {
            ctx.retarget(member);
            ctx.give_items(BRACELET, 1);
            if ctx.quest_items_count(BRACELET) < 60 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
