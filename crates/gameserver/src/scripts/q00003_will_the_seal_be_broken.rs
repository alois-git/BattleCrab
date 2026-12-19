//! Will the Seal be Broken? (3) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00003_WillTheSealBeBroken/Q00003_WillTheSealBeBroken.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const TALLOTH: i32 = 30141;
// Monsters
const OMEN_BEAST: i32 = 20031;
const TAINTED_ZOMBIE: i32 = 20041;
const STINK_ZOMBIE: i32 = 20046;
const LESSER_SUCCUBUS: i32 = 20048;
const LESSER_SUCCUBUS_TUREN: i32 = 20052;
const LESSER_SUCCUBUS_TILFO: i32 = 20057;
// Items
const OMEN_BEAST_EYE: i32 = 1081;
const TAINT_STONE: i32 = 1082;
const SUCCUBUS_BLOOD: i32 = 1083;
const ENCHANT: i32 = 956;
// Misc
const MIN_LEVEL: i32 = 16;
const DARK_ELF: i32 = 2; // Race.DARK_ELF

pub struct Q00003WillTheSealBeBroken;

impl QuestScript for Q00003WillTheSealBeBroken {
    fn id(&self) -> i32 {
        3
    }

    fn name(&self) -> &'static str {
        "Q00003_WillTheSealBeBroken"
    }

    fn description(&self) -> &'static str {
        "Will the Seal be Broken?"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00003_WillTheSealBeBroken"
    }

    fn start_npcs(&self) -> &[i32] {
        &[TALLOTH]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[TALLOTH]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            OMEN_BEAST,
            TAINTED_ZOMBIE,
            STINK_ZOMBIE,
            LESSER_SUCCUBUS,
            LESSER_SUCCUBUS_TILFO,
            LESSER_SUCCUBUS_TUREN,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[OMEN_BEAST_EYE, TAINT_STONE, SUCCUBUS_BLOOD]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return None;
        }
        let mut htmltext = Some(event.to_string());
        match event {
            "30141-03.htm" => {
                if ctx.is_created()
                    && ctx.player_race() == DARK_ELF
                    && ctx.player_level() >= MIN_LEVEL
                {
                    ctx.start_quest();
                }
            }
            "30141-05.html" => {}
            _ => htmltext = None,
        }
        htmltext
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != DARK_ELF {
                    "30141-00.htm"
                } else if ctx.player_level() >= MIN_LEVEL {
                    "30141-02.htm"
                } else {
                    "30141-01.html"
                }
                .into();
            }
            state::STARTED => {
                if ctx.is_cond(1) {
                    htmltext = "30141-04.html".into();
                } else {
                    ctx.give_items(ENCHANT, 1);
                    ctx.exit_quest(false, true);
                    htmltext = "30141-06.html".into();
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        // getRandomPartyMember(player, 1)
        let Some(member) = ctx.random_party_member_cond(1) else {
            return;
        };
        let item = match ctx.npc_id {
            OMEN_BEAST => OMEN_BEAST_EYE,
            STINK_ZOMBIE | TAINTED_ZOMBIE => TAINT_STONE,
            LESSER_SUCCUBUS | LESSER_SUCCUBUS_TILFO | LESSER_SUCCUBUS_TUREN => SUCCUBUS_BLOOD,
            _ => return,
        };
        ctx.retarget(member);
        give_item(ctx, item);
    }
}

/// `giveItem(player, qs, item, getRegisteredItemIds())`.
fn give_item(ctx: &mut QuestCtx, item: i32) {
    if !ctx.has_quest_items(&[item]) {
        ctx.give_items(item, 1);
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        if ctx.has_quest_items(&[OMEN_BEAST_EYE, TAINT_STONE, SUCCUBUS_BLOOD]) {
            ctx.set_cond(2, true);
        }
    }
}
