//! Quest 626: A Dark Twilight.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const HIERARCH: i32 = 31517;
// Item
const BLOOD_OF_SAINT: i32 = 7169;
const MIN_LEVEL: i32 = 60;
/// Monster and its drop chance of 1,000,000.
const CHANCES: [(i32, i32); 14] = [
    (21520, 533000),
    (21523, 566000),
    (21524, 603000),
    (21525, 603000),
    (21526, 587000),
    (21529, 606000),
    (21530, 560000),
    (21531, 669000),
    (21532, 651000),
    (21535, 672000),
    (21536, 597000),
    (21539, 739000),
    (21540, 739000),
    (21658, 669000),
];
const KILL_NPCS: [i32; 14] = {
    let mut ids = [0; 14];
    let mut i = 0;
    while i < ids.len() {
        ids[i] = CHANCES[i].0;
        i += 1;
    }
    ids
};

fn chance_of(npc_id: i32) -> i32 {
    CHANCES.iter().find(|c| c.0 == npc_id).map_or(0, |c| c.1)
}

pub struct Q00626ADarkTwilight;

impl QuestScript for Q00626ADarkTwilight {
    fn id(&self) -> i32 {
        626
    }

    fn name(&self) -> &'static str {
        "Q00626_ADarkTwilight"
    }

    fn description(&self) -> &'static str {
        "A Dark Twilight"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00626_ADarkTwilight"
    }

    fn start_npcs(&self) -> &[i32] {
        &[HIERARCH]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[HIERARCH]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[BLOOD_OF_SAINT]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "31517-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "reward1" | "reward2" => {
                if ctx.quest_items_count(BLOOD_OF_SAINT) >= 300 {
                    htmltext = "31517-07.htm".into();
                    ctx.take_items(BLOOD_OF_SAINT, 300);
                    if event == "reward1" {
                        ctx.add_exp_and_sp(162773, 12500);
                    } else {
                        ctx.give_adena(100000, true);
                    }
                    ctx.exit_quest(true, true);
                } else {
                    htmltext = "31517-08.htm".into();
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
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "31517-02.htm"
                } else {
                    "31517-01.htm"
                }
                .into()
            }
            state::STARTED => {
                htmltext = if ctx.cond() == 1 {
                    "31517-05.htm"
                } else {
                    "31517-04.htm"
                }
                .into()
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_cond(1) else {
            return;
        };
        ctx.retarget(member);
        if !ctx.is_cond(1) {
            return;
        }
        if ctx.roll(1_000_000) < chance_of(ctx.npc_id) {
            ctx.give_items(BLOOD_OF_SAINT, 1);
            if ctx.quest_items_count(BLOOD_OF_SAINT) < 300 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
