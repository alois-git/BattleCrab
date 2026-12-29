//! In Search of Fragments of Dimension (634) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00634_InSearchOfFragmentsOfDimension/Q00634_InSearchOfFragmentsOfDimension.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// Item
const DIMENSION_FRAGMENT: i32 = 7079;
const MIN_LEVEL: i32 = 20;
const fn id_range<const N: usize>(first: i32) -> [i32; N] {
    let mut ids = [0; N];
    let mut i = 0;
    while i < N {
        ids[i] = first + i as i32;
        i += 1;
    }
    ids
}
/// The necropolis and catacomb gatekeepers 31494–31507.
const GATEKEEPERS: [i32; 14] = id_range(31494);
/// The catacomb and necropolis monsters that carry fragments.
#[rustfmt::skip]
const KILL_NPCS: [i32; 43] = [
    21144, 21156, 21208, 21209, 21210, 21211, 21213, 21214, 21215, 21217,
    21218, 21219, 21221, 21222, 21223, 21224, 21225, 21226, 21227, 21228,
    21229, 21230, 21231, 21236, 21237, 21238, 21239, 21240, 21241, 21242,
    21243, 21244, 21245, 21246, 21247, 21248, 21249, 21250, 21251, 21252,
    21253, 21254, 21255,
];

pub struct Q00634InSearchOfFragmentsOfDimension;

impl QuestScript for Q00634InSearchOfFragmentsOfDimension {
    fn id(&self) -> i32 {
        634
    }

    fn name(&self) -> &'static str {
        "Q00634_InSearchOfFragmentsOfDimension"
    }

    fn description(&self) -> &'static str {
        "In Search of Fragments of Dimension"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00634_InSearchOfFragmentsOfDimension"
    }

    fn start_npcs(&self) -> &[i32] {
        &GATEKEEPERS
    }

    fn talk_npcs(&self) -> &[i32] {
        &GATEKEEPERS
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "02.htm" && ctx.is_created() {
            ctx.start_quest();
        } else if event == "05.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => htmltext = if ctx.player_level() < MIN_LEVEL { "01a.htm" } else { "01.htm" }.into(),
            state::STARTED => htmltext = "03.htm".into(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(-1, 3) else {
            return;
        };
        ctx.retarget(member);
        if !ctx.is_started() {
            return;
        }
        if ctx.roll(100) < 10 {
            let count = (f64::from(ctx.npc_level()) * 0.15 + 1.6) as i64;
            ctx.give_items(DIMENSION_FRAGMENT, count);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
