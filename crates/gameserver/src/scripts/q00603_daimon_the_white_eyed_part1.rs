//! Quest 603: Daimon the White-Eyed - Part 1.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const EYE_OF_ARGOS: i32 = 31683;
const MYSTERIOUS_TABLET_1: i32 = 31548;
const MYSTERIOUS_TABLET_2: i32 = 31549;
const MYSTERIOUS_TABLET_3: i32 = 31550;
const MYSTERIOUS_TABLET_4: i32 = 31551;
const MYSTERIOUS_TABLET_5: i32 = 31552;
// Monsters
const CANYON_BANDERSNATCH_SLAVE: i32 = 21297;
const BUFFALO_SLAVE: i32 = 21299;
const GRENDEL_SLAVE: i32 = 21304;
// Items
const EVIL_SPIRIT_BEADS: i32 = 7190;
const BROKEN_CRYSTAL: i32 = 7191;
const UNFINISHED_SUMMON_CRYSTAL: i32 = 7192;
const MIN_LEVEL: i32 = 73;
/// The five tablets in order: the one at cond `n` is `TABLETS[n - 1]`.
const TABLETS: [i32; 5] = [
    MYSTERIOUS_TABLET_1,
    MYSTERIOUS_TABLET_2,
    MYSTERIOUS_TABLET_3,
    MYSTERIOUS_TABLET_4,
    MYSTERIOUS_TABLET_5,
];

pub struct Q00603DaimonTheWhiteEyedPart1;

impl QuestScript for Q00603DaimonTheWhiteEyedPart1 {
    fn id(&self) -> i32 {
        603
    }

    fn name(&self) -> &'static str {
        "Q00603_DaimonTheWhiteEyedPart1"
    }

    fn description(&self) -> &'static str {
        "Daimon the White-Eyed - Part 1"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00603_DaimonTheWhiteEyedPart1"
    }

    fn start_npcs(&self) -> &[i32] {
        &[EYE_OF_ARGOS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[
            EYE_OF_ARGOS,
            MYSTERIOUS_TABLET_1,
            MYSTERIOUS_TABLET_2,
            MYSTERIOUS_TABLET_3,
            MYSTERIOUS_TABLET_4,
            MYSTERIOUS_TABLET_5,
        ]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[BUFFALO_SLAVE, GRENDEL_SLAVE, CANYON_BANDERSNATCH_SLAVE]
    }

    fn quest_items(&self) -> &[i32] {
        &[EVIL_SPIRIT_BEADS, BROKEN_CRYSTAL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let tablet = TABLETS.iter().position(|t| event == format!("{t}-02.htm"));
        match event {
            "31683-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "31683-06.htm" => {
                if ctx.quest_items_count(BROKEN_CRYSTAL) > 4 {
                    ctx.set_cond(7, true);
                    ctx.take_items(BROKEN_CRYSTAL, -1);
                } else {
                    htmltext = "31683-07.htm".into();
                }
            }
            "31683-10.htm" => {
                if ctx.quest_items_count(EVIL_SPIRIT_BEADS) > 199 {
                    ctx.take_items(EVIL_SPIRIT_BEADS, -1);
                    ctx.give_items(UNFINISHED_SUMMON_CRYSTAL, 1);
                    ctx.exit_quest(true, true);
                } else {
                    ctx.set_cond(7, false);
                    htmltext = "31683-11.htm".into();
                }
            }
            _ => {
                if let Some(index) = tablet {
                    let cond = index as i32 + 1;
                    if ctx.is_cond(cond) {
                        ctx.set_cond(cond + 1, true);
                        ctx.give_items(BROKEN_CRYSTAL, 1);
                    }
                }
            }
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "31683-02.htm"
                } else {
                    "31683-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                let npc_id = ctx.npc_id;
                if npc_id == EYE_OF_ARGOS {
                    match cond {
                        ..6 => htmltext = "31683-04.htm".into(),
                        6 => htmltext = "31683-05.htm".into(),
                        7 => htmltext = "31683-08.htm".into(),
                        8 => htmltext = "31683-09.htm".into(),
                        _ => {}
                    }
                } else if let Some(index) = TABLETS.iter().position(|&t| t == npc_id) {
                    let own = index as i32 + 1;
                    if cond == own {
                        htmltext = format!("{npc_id}-01.htm");
                    } else if cond > own || npc_id == MYSTERIOUS_TABLET_1 {
                        // The first tablet answers -03 at any other cond.
                        htmltext = format!("{npc_id}-03.htm");
                    }
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_cond(7) else {
            return;
        };
        let chance = match ctx.npc_id {
            CANYON_BANDERSNATCH_SLAVE => 500_000,
            BUFFALO_SLAVE => 519_000,
            _ => 673_000,
        };
        if ctx.roll(1_000_000) < chance {
            ctx.retarget(member);
            ctx.give_items(EVIL_SPIRIT_BEADS, 1);
            if ctx.quest_items_count(EVIL_SPIRIT_BEADS) < 200 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(8, true);
            }
        }
    }
}
