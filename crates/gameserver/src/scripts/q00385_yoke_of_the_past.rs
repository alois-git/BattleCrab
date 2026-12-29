//! Quest 385: Yoke of the Past.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const GATEKEEPER_ZIGGURAT: [i32; 28] = [
    31095, 31096, 31097, 31098, 31099, 31100, 31101, 31102, 31103, 31104, 31105, 31106, 31107,
    31108, 31109, 31110, 31114, 31115, 31116, 31117, 31118, 31119, 31120, 31121, 31122, 31123,
    31124, 31125,
];
// Items
const ANCIENT_SCROLL: i32 = 5902;
const BLANK_SCROLL: i32 = 5965;
const MIN_LEVEL: i32 = 20;
/// Necropolis and catacomb monsters, and their scroll chance of 1,000,000.
const CHANCES: [(i32, i32); 43] = [
    (21144, 160_000),
    (21156, 530_000),
    (21208, 70_000),
    (21209, 80_000),
    (21210, 110_000),
    (21211, 110_000),
    (21213, 140_000),
    (21214, 190_000),
    (21215, 190_000),
    (21217, 240_000),
    (21218, 300_000),
    (21219, 300_000),
    (21221, 370_000),
    (21222, 460_000),
    (21223, 450_000),
    (21224, 500_000),
    (21225, 540_000),
    (21226, 660_000),
    (21227, 640_000),
    (21228, 700_000),
    (21229, 750_000),
    (21230, 910_000),
    (21231, 860_000),
    (21236, 120_000),
    (21237, 140_000),
    (21238, 190_000),
    (21239, 190_000),
    (21240, 220_000),
    (21241, 240_000),
    (21242, 300_000),
    (21243, 300_000),
    (21244, 340_000),
    (21245, 370_000),
    (21246, 460_000),
    (21247, 450_000),
    (21248, 500_000),
    (21249, 540_000),
    (21250, 660_000),
    (21251, 640_000),
    (21252, 700_000),
    (21253, 750_000),
    (21254, 910_000),
    (21255, 860_000),
];
const KILL_NPCS: [i32; 43] = {
    let mut ids = [0; 43];
    let mut i = 0;
    while i < CHANCES.len() {
        ids[i] = CHANCES[i].0;
        i += 1;
    }
    ids
};

pub struct Q00385YokeOfThePast;

impl QuestScript for Q00385YokeOfThePast {
    fn id(&self) -> i32 {
        385
    }

    fn name(&self) -> &'static str {
        "Q00385_YokeOfThePast"
    }

    fn description(&self) -> &'static str {
        "Yoke of the Past"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00385_YokeOfThePast"
    }

    fn start_npcs(&self) -> &[i32] {
        &GATEKEEPER_ZIGGURAT
    }

    fn talk_npcs(&self) -> &[i32] {
        &GATEKEEPER_ZIGGURAT
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[ANCIENT_SCROLL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "05.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "10.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "02.htm"
                } else {
                    "01.htm"
                }
                .into()
            }
            state::STARTED => {
                if !ctx.has_quest_items(&[ANCIENT_SCROLL]) {
                    htmltext = "08.htm".into();
                } else {
                    htmltext = "09.htm".into();
                    let count = ctx.quest_items_count(ANCIENT_SCROLL);
                    ctx.take_items(ANCIENT_SCROLL, -1);
                    ctx.reward_items(BLANK_SCROLL, count);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(-1, 1) else {
            return;
        };
        let Some(&(_, chance)) = CHANCES.iter().find(|c| c.0 == ctx.npc_id) else {
            return;
        };
        if ctx.roll(1_000_000) < chance {
            ctx.retarget(member);
            ctx.give_items(ANCIENT_SCROLL, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
