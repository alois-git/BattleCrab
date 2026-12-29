//! Quest 345: Method to Raise the Dead.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const XENOVIA: i32 = 30912;
const DOROTHY: i32 = 30970;
const ORPHEUS: i32 = 30971;
const MEDIUM_JAR: i32 = 30973;
// Monsters
const CROKIAN: i32 = 20789;
const CROKIAN_WARRIOR: i32 = 20791;
// Items
const VICTIM_ARM_BONE: i32 = 4274;
const VICTIM_THIGH_BONE: i32 = 4275;
const VICTIM_SKULL: i32 = 4276;
const VICTIM_RIB_BONE: i32 = 4277;
const VICTIM_SPINE: i32 = 4278;
const USELESS_BONE_PIECES: i32 = 4280;
const POWDER_TO_SUMMON_DEAD_SOULS: i32 = 4281;
const BILL_OF_IASON_HEINE: i32 = 4407;
const IMPERIAL_DIAMOND: i32 = 3456;
const ADENA: i32 = 57;
const MIN_LEVEL: i32 = 35;
const BONES: [i32; 5] = [
    VICTIM_ARM_BONE,
    VICTIM_THIGH_BONE,
    VICTIM_SKULL,
    VICTIM_RIB_BONE,
    VICTIM_SPINE,
];

pub struct Q00345MethodToRaiseTheDead;

impl QuestScript for Q00345MethodToRaiseTheDead {
    fn id(&self) -> i32 {
        345
    }

    fn name(&self) -> &'static str {
        "Q00345_MethodToRaiseTheDead"
    }

    fn description(&self) -> &'static str {
        "Method to Raise the Dead"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00345_MethodToRaiseTheDead"
    }

    fn start_npcs(&self) -> &[i32] {
        &[DOROTHY]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[DOROTHY, XENOVIA, MEDIUM_JAR, ORPHEUS]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[CROKIAN, CROKIAN_WARRIOR]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            VICTIM_ARM_BONE,
            VICTIM_THIGH_BONE,
            VICTIM_SKULL,
            VICTIM_RIB_BONE,
            VICTIM_SPINE,
            POWDER_TO_SUMMON_DEAD_SOULS,
            USELESS_BONE_PIECES,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30970-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30970-06.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                }
            }
            "30912-04.htm" => {
                if ctx.is_cond(2) && ctx.quest_items_count(ADENA) >= 1000 {
                    htmltext = "30912-03.htm".into();
                    ctx.set_cond(3, true);
                    ctx.take_items(ADENA, 1000);
                    ctx.give_items(POWDER_TO_SUMMON_DEAD_SOULS, 1);
                }
            }
            "30973-04.htm" => {
                if ctx.is_cond(3) {
                    let (cond, page) = match ctx.roll(100) {
                        ..40 => (6, "30973-02a.htm"),
                        40..80 => (6, "30973-02b.htm"),
                        _ => (7, "30973-02c.htm"),
                    };
                    ctx.set_cond(cond, true);
                    htmltext = page.into();
                    ctx.take_items(POWDER_TO_SUMMON_DEAD_SOULS, -1);
                    for bone in BONES {
                        ctx.take_items(bone, -1);
                    }
                }
            }
            "30971-02a.htm" => {
                if ctx.has_quest_items(&[USELESS_BONE_PIECES]) {
                    htmltext = "30971-02.htm".into();
                }
            }
            "30971-03.htm" => {
                if ctx.has_quest_items(&[USELESS_BONE_PIECES]) {
                    let amount = ctx.quest_items_count(USELESS_BONE_PIECES) * 104;
                    ctx.take_items(USELESS_BONE_PIECES, -1);
                    ctx.give_adena(amount, true);
                } else {
                    htmltext = "30971-02a.htm".into();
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
                    "30970-00.htm"
                } else {
                    "30970-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    DOROTHY => {
                        if cond == 1 {
                            htmltext = if ctx.has_quest_items(&BONES) {
                                "30970-05.htm"
                            } else {
                                "30970-04.htm"
                            }
                            .into();
                        } else if cond == 2 {
                            htmltext = "30970-07.htm".into();
                        } else if cond > 2 && cond < 6 {
                            htmltext = "30970-08.htm".into();
                        } else {
                            let amount = ctx.quest_items_count(USELESS_BONE_PIECES) * 70;
                            ctx.take_items(USELESS_BONE_PIECES, -1);
                            if cond == 7 {
                                htmltext = "30970-10.htm".into();
                                ctx.give_adena(3040 + amount, true);
                                if ctx.roll(100) < 7 {
                                    ctx.give_items(IMPERIAL_DIAMOND, 1);
                                } else {
                                    ctx.give_items(BILL_OF_IASON_HEINE, 5);
                                }
                            } else {
                                htmltext = "30970-09.htm".into();
                                ctx.give_adena(5390 + amount, true);
                                ctx.give_items(BILL_OF_IASON_HEINE, 3);
                            }
                            ctx.exit_quest(true, true);
                        }
                    }
                    XENOVIA => {
                        if cond == 2 {
                            htmltext = "30912-01.htm".into();
                        } else if cond > 2 {
                            htmltext = "30912-06.htm".into();
                        }
                    }
                    MEDIUM_JAR => htmltext = "30973-01.htm".into(),
                    ORPHEUS => htmltext = "30971-01.htm".into(),
                    _ => {}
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
        let chance = ctx.roll(100);
        if chance < 25 {
            let bone = VICTIM_ARM_BONE + chance / 5;
            let is_new_bone = !ctx.has_quest_items(&[bone]);
            ctx.give_items(
                if is_new_bone {
                    bone
                } else {
                    USELESS_BONE_PIECES
                },
                1,
            );
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        } else if chance < 50 {
            ctx.give_items(USELESS_BONE_PIECES, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
