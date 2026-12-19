//! Collector's Dream (261) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00261_CollectorsDream/Q00261_CollectorsDream.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// Items
const GIANT_SPIDER_LEG: i32 = 1087;

const ALSHUPES: i32 = 30222;
const MONSTERS: [i32; 3] = [20308, 20460, 20466];

pub struct Q00261CollectorsDream;

impl QuestScript for Q00261CollectorsDream {
    fn id(&self) -> i32 {
        261
    }
    fn name(&self) -> &'static str {
        "Q00261_CollectorsDream"
    }
    fn description(&self) -> &'static str {
        "Collector's Dream"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00261_CollectorsDream"
    }
    fn start_npcs(&self) -> &[i32] {
        &[ALSHUPES]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[ALSHUPES]
    }
    fn kill_npcs(&self) -> &[i32] {
        &MONSTERS
    }
    fn quest_items(&self) -> &[i32] {
        &[GIANT_SPIDER_LEG]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.has_qs() && event == "30222-03.htm" && ctx.is_created() && ctx.player_level() >= 15 {
            ctx.start_quest();
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 15 { "30222-01.htm" } else { "30222-02.htm" }.into();
            }
            state::STARTED => {
                if ctx.is_cond(2) {
                    htmltext = "30222-05.htm".into();
                    ctx.take_items(GIANT_SPIDER_LEG, -1);
                    ctx.give_adena(1000, true);
                    ctx.add_exp_and_sp(2000, 0);
                    ctx.exit_quest(true, true);
                } else {
                    htmltext = "30222-04.htm".into();
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) {
            return;
        }
        ctx.give_items(GIANT_SPIDER_LEG, 1);
        if ctx.quest_items_count(GIANT_SPIDER_LEG) >= 8 {
            ctx.set_cond(2, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

// --- Classic leftover for Q276 (see `give_newbie_reward`) ---

/// `GUIDE_MISSION` — the bit-packed newbie-guide progress variable. Java packs
/// several missions into one integer; this quest owns the ten-millions digit.
const GUIDE_MISSION: &str = "GUIDE_MISSION";
/// This quest's digit within `GUIDE_MISSION` (`/ 10000000 % 10`).
const GUIDE_MISSION_STEP: i32 = 10_000_000;
/// The value Java seeds the variable with on first award.
const GUIDE_MISSION_INITIAL: i32 = 100_000;
/// `NpcStringId.LAST_DUTY_COMPLETE_N_GO_FIND_THE_NEWBIE_HELPER` (4155).
const LAST_DUTY_COMPLETE: i32 = 4155;
/// `ExShowScreenMessage` position 2 = top centre, for 5000 ms — Java's
/// `MESSAGE` constant.
const MESSAGE_POSITION: i32 = 2;
const MESSAGE_TIME: i32 = 5_000;

/// Classic leftover, not CT_0: the Classic `Q00261_CollectorsDream` had a
/// static `giveNewbieReward(Player)` that Classic Q276 still calls. CT_0 has no
/// such method. It stays here, unchanged, only so that Q276 (batch 2) keeps
/// building; delete it once Q276 is ported to CT_0.
///
/// Awards the newbie-guide mission credit once (the `GUIDE_MISSION` player
/// variable) and shows the "last duty complete" banner.
pub fn give_newbie_reward(ctx: &mut QuestCtx) {
    // Java tests `getString(key, null) == null`, so an *absent* variable and a
    // stored 0 take different branches. Read the raw value to keep that.
    let next = match ctx.player_var(GUIDE_MISSION) {
        None => GUIDE_MISSION_INITIAL,
        Some(raw) => {
            let v: i32 = raw.parse().unwrap_or(0);
            // Java: `((vars % 100000000) / 10000000) != 1` — this quest's digit.
            if (v % 100_000_000) / GUIDE_MISSION_STEP == 1 {
                return; // already credited; Java sends no message either
            }
            v + GUIDE_MISSION_STEP
        }
    };
    ctx.set_player_var_int(GUIDE_MISSION, next);
    ctx.send_screen_message_npc_string(LAST_DUTY_COMPLETE, MESSAGE_POSITION, MESSAGE_TIME);
}
