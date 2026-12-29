//! Quest 328: Sense for Business.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const SARIEN: i32 = 30436;
// Items
const MONSTER_EYE_LENS: i32 = 1366;
const MONSTER_EYE_CARCASS: i32 = 1347;
const BASILISK_GIZZARD: i32 = 1348;
const MIN_LEVEL: i32 = 21;

/// Drop chances: of 100 for the monster eyes (ids under 20069, where one
/// more point gives a lens), of 1,000,000 for the basilisks.
fn chance(npc_id: i32) -> i32 {
    match npc_id {
        20055 => 48,
        20059 => 52,
        20067 => 68,
        20068 => 76,
        20070 => 500_000,
        _ => 510_000,
    }
}

pub struct Q00328SenseForBusiness;

impl QuestScript for Q00328SenseForBusiness {
    fn id(&self) -> i32 {
        328
    }

    fn name(&self) -> &'static str {
        "Q00328_SenseForBusiness"
    }

    fn description(&self) -> &'static str {
        "Sense for Business"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00328_SenseForBusiness"
    }

    fn start_npcs(&self) -> &[i32] {
        &[SARIEN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[SARIEN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[20055, 20059, 20067, 20068, 20070, 20072]
    }

    fn quest_items(&self) -> &[i32] {
        &[MONSTER_EYE_LENS, MONSTER_EYE_CARCASS, BASILISK_GIZZARD]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30436-03.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "30436-06.htm" && ctx.is_started() {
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
                    "30436-01.htm"
                } else {
                    "30436-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let carcasses = ctx.quest_items_count(MONSTER_EYE_CARCASS);
                let lenses = ctx.quest_items_count(MONSTER_EYE_LENS);
                let gizzards = ctx.quest_items_count(BASILISK_GIZZARD);
                let all = carcasses + lenses + gizzards;
                if all == 0 {
                    htmltext = "30436-04.htm".into();
                } else {
                    htmltext = "30436-05.htm".into();
                    ctx.take_items(MONSTER_EYE_CARCASS, -1);
                    ctx.take_items(MONSTER_EYE_LENS, -1);
                    ctx.take_items(BASILISK_GIZZARD, -1);
                    let bonus = if all >= 10 { 618 } else { 0 };
                    ctx.give_adena(25 * carcasses + 1000 * lenses + 60 * gizzards + bonus, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        let chance = chance(ctx.npc_id);
        if ctx.npc_id < 20069 {
            let rnd = ctx.roll(100);
            if rnd < chance + 1 {
                ctx.give_items(
                    if rnd < chance {
                        MONSTER_EYE_CARCASS
                    } else {
                        MONSTER_EYE_LENS
                    },
                    1,
                );
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        } else if ctx.roll(1_000_000) < chance {
            ctx.give_items(BASILISK_GIZZARD, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
