//! Skirmish with the Werewolves (274) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00274_SkirmishWithTheWerewolves/Q00274_SkirmishWithTheWerewolves.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const BRUKURSE: i32 = 30569;
// Monsters
const MARAKU_WEREWOLF: i32 = 20363;
const MARAKU_WEREWOLF_CHIEFTAIN: i32 = 20364;
// Needed items
const NECKLACE_OF_VALOR: i32 = 1507;
const NECKLACE_OF_COURAGE: i32 = 1506;
// Items
const MARAKU_WEREWOLF_HEAD: i32 = 1477;
const MARAKU_WOLFMEN_TOTEM: i32 = 1501;
const RACE_ORC: i32 = 3;
const MIN_LEVEL: i32 = 9;

pub struct Q00274SkirmishWithTheWerewolves;

impl QuestScript for Q00274SkirmishWithTheWerewolves {
    fn id(&self) -> i32 {
        274
    }

    fn name(&self) -> &'static str {
        "Q00274_SkirmishWithTheWerewolves"
    }

    fn description(&self) -> &'static str {
        "Skirmish with the Werewolves"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00274_SkirmishWithTheWerewolves"
    }

    fn start_npcs(&self) -> &[i32] {
        &[BRUKURSE]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[BRUKURSE]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[MARAKU_WEREWOLF, MARAKU_WEREWOLF_CHIEFTAIN]
    }

    fn quest_items(&self) -> &[i32] {
        &[MARAKU_WEREWOLF_HEAD, MARAKU_WOLFMEN_TOTEM]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if ctx.has_qs()
            && event == "30569-03.htm"
            && ctx.is_created()
            && ctx.player_race() == RACE_ORC
            && ctx.player_level() >= MIN_LEVEL
        {
            ctx.start_quest();
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != RACE_ORC {
                    "30569-00.htm"
                } else if ctx.player_level() < MIN_LEVEL {
                    "30569-01.htm"
                } else if ctx.has_at_least_one_quest_item(&[NECKLACE_OF_COURAGE, NECKLACE_OF_VALOR]) {
                    "30569-02.htm"
                } else {
                    "30569-07.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.is_cond(1) {
                    htmltext = "30569-04.htm".into();
                } else {
                    htmltext = "30569-05.htm".into();
                    let amount = 3500 + ctx.quest_items_count(MARAKU_WOLFMEN_TOTEM) * 600;
                    ctx.take_items(MARAKU_WEREWOLF_HEAD, -1);
                    ctx.take_items(MARAKU_WOLFMEN_TOTEM, -1);
                    ctx.give_adena(amount, true);
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) {
            return;
        }
        ctx.give_items(MARAKU_WEREWOLF_HEAD, 1);
        if ctx.quest_items_count(MARAKU_WEREWOLF_HEAD) < 40 {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        } else {
            ctx.set_cond(2, true);
        }
        if ctx.roll(100) < 6 {
            ctx.give_items(MARAKU_WOLFMEN_TOTEM, 1);
        }
    }
}
