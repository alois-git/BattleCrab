//! Protect the Water Source (159) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00159_ProtectTheWaterSource/Q00159_ProtectTheWaterSource.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

/// Asterios.
const ASTERIOS: i32 = 30154;
/// Plague Zombie.
const PLAGUE_ZOMBIE: i32 = 27017;
// Items
const PLAGUE_DUST: i32 = 1035;
const HYACINTH_CHARM_1: i32 = 1071;
const HYACINTH_CHARM_2: i32 = 1072;
/// `Race.ELF`.
const ELF: i32 = 1;

pub struct Q00159ProtectTheWaterSource;

impl QuestScript for Q00159ProtectTheWaterSource {
    fn id(&self) -> i32 {
        159
    }
    fn name(&self) -> &'static str {
        "Q00159_ProtectTheWaterSource"
    }
    fn description(&self) -> &'static str {
        "Protect the Water Source"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00159_ProtectTheWaterSource"
    }
    fn start_npcs(&self) -> &[i32] {
        &[ASTERIOS]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[ASTERIOS]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[PLAGUE_ZOMBIE]
    }
    fn quest_items(&self) -> &[i32] {
        &[PLAGUE_DUST, HYACINTH_CHARM_1, HYACINTH_CHARM_2]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30154-04.htm"
            && ctx.is_created()
            && ctx.player_race() == ELF
            && ctx.player_level() >= 12
        {
            ctx.start_quest();
            ctx.give_items(HYACINTH_CHARM_1, 1);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != ELF {
                    "30154-00.htm"
                } else if ctx.player_level() < 12 {
                    "30154-02.htm"
                } else {
                    "30154-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                if cond == 1 {
                    htmltext = "30154-05.htm".into();
                } else if cond == 2 {
                    htmltext = "30154-06.htm".into();
                    ctx.set_cond(3, true);
                    ctx.take_items(PLAGUE_DUST, -1);
                    ctx.take_items(HYACINTH_CHARM_1, -1);
                    ctx.give_items(HYACINTH_CHARM_2, 1);
                } else if cond == 3 {
                    htmltext = "30154-07.htm".into();
                } else if cond == 4 {
                    htmltext = "30154-08.htm".into();
                    ctx.take_items(HYACINTH_CHARM_2, -1);
                    ctx.take_items(PLAGUE_DUST, -1);
                    ctx.give_adena(18250, true);
                    ctx.exit_quest(false, true);
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() {
            return;
        }
        match ctx.cond() {
            1 => {
                if ctx.roll(100) < 40
                    && ctx.has_quest_items(&[HYACINTH_CHARM_1])
                    && !ctx.has_quest_items(&[PLAGUE_DUST])
                {
                    ctx.give_items(PLAGUE_DUST, 1);
                    ctx.set_cond(2, true);
                }
            }
            3 => {
                let mut dust = ctx.quest_items_count(PLAGUE_DUST);
                if ctx.roll(100) < 40 && dust < 5 && ctx.has_quest_items(&[HYACINTH_CHARM_2]) {
                    ctx.give_items(PLAGUE_DUST, 1);
                    dust += 1;
                    if dust >= 5 {
                        ctx.set_cond(4, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            _ => {}
        }
    }
}
