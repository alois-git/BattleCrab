//! Quest 638: Seekers of the Holy Grail.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const INNOCENTIN: i32 = 31328;
// Item
const PAGAN_TOTEM: i32 = 8068;
const DROP_CHANCE: i32 = 52;
const MIN_LEVEL: i32 = 73;
const DROP_RADIUS: i32 = 1500;
const fn id_range<const N: usize>(first: i32) -> [i32; N] {
    let mut ids = [0; N];
    let mut i = 0;
    while i < N {
        ids[i] = first + i as i32;
        i += 1;
    }
    ids
}
/// The Pagan Temple monsters 22138–22174.
const KILL_NPCS: [i32; 37] = id_range(22138);

pub struct Q00638SeekersOfTheHolyGrail;

impl QuestScript for Q00638SeekersOfTheHolyGrail {
    fn id(&self) -> i32 {
        638
    }

    fn name(&self) -> &'static str {
        "Q00638_SeekersOfTheHolyGrail"
    }

    fn description(&self) -> &'static str {
        "Seekers of the Holy Grail"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00638_SeekersOfTheHolyGrail"
    }

    fn start_npcs(&self) -> &[i32] {
        &[INNOCENTIN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[INNOCENTIN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[PAGAN_TOTEM]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "31328-02.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "31328-06.htm" && ctx.is_started() {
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
                    "31328-00.htm"
                } else {
                    "31328-01.htm"
                }
                .into()
            }
            state::STARTED => {
                if ctx.quest_items_count(PAGAN_TOTEM) >= 2000 {
                    htmltext = "31328-03.htm".into();
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                    ctx.take_items(PAGAN_TOTEM, 2000);
                    match ctx.roll(3) {
                        0 => ctx.reward_items(959, 1),
                        1 => ctx.reward_items(960, 1),
                        _ => ctx.give_adena(3600000, true),
                    }
                } else {
                    htmltext = "31328-04.htm".into();
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let killer = ctx.player;
        for member in ctx.party_or_self() {
            ctx.retarget(member);
            if ctx.has_qs()
                && ctx.is_started()
                && ctx.within_3d_of_npc(member, DROP_RADIUS)
                && ctx.roll(100) < DROP_CHANCE
            {
                ctx.give_item_randomly(PAGAN_TOTEM, 1, 0, 1.0, true);
            }
        }
        ctx.retarget(killer);
    }
}
