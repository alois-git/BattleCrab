//! Quest 220: Testimony of Glory.
//!
//! The three groups of monsters that the quest spawns exist once for the whole server.

use std::sync::Mutex;

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_37, killer_is_in_range};

// NPCs
const KASMAN: i32 = 30501;
const VOKIAN: i32 = 30514;
const MANAKIA: i32 = 30515;
const KAKAI: i32 = 30565;
const TANAPI: i32 = 30571;
const VOLTAR: i32 = 30615;
const KEPRA: i32 = 30616;
const BURAI: i32 = 30617;
const HARAK: i32 = 30618;
const DRIKO: i32 = 30619;
const CHIANTA: i32 = 30642;
// Monsters
const TYRANT: i32 = 20192;
const TYRANT_KINGPIN: i32 = 20193;
const MARSH_STAKATO_DRONE: i32 = 20234;
const GUARDIAN_BASILISK: i32 = 20550;
const MANASHEN_GARGOYLE: i32 = 20563;
const TIMAK_ORC: i32 = 20583;
const TIMAK_ORC_ARCHER: i32 = 20584;
const TIMAK_ORC_SOLDIER: i32 = 20585;
const TIMAK_ORC_WARRIOR: i32 = 20586;
const TIMAK_ORC_SHAMAN: i32 = 20587;
const TIMAK_ORC_OVERLORD: i32 = 20588;
const TAMLIN_ORC: i32 = 20601;
const TAMLIN_ORC_ARCHER: i32 = 20602;
const RAGNA_ORC_OVERLORD: i32 = 20778;
const RAGNA_ORC_SEER: i32 = 20779;
const PASHIKA_SON_OF_VOLTAR: i32 = 27080;
const VULTUS_SON_OF_VOLTAR: i32 = 27081;
const ENKU_ORC_OVERLORD: i32 = 27082;
const MAKUM_BUGBEAR_THUG: i32 = 27083;
const REVENANT_OF_TANTOS_CHIEF: i32 = 27086;
// Items
const VOKIAN_ORDER_1: i32 = 3204;
const MANASHEN_SHARD: i32 = 3205;
const TYRANT_TALON: i32 = 3206;
const GUARDIAN_BASILISK_FANG: i32 = 3207;
const VOKIAN_ORDER_2: i32 = 3208;
const NECKLACE_OF_AUTHORITY: i32 = 3209;
const CHIANTA_ORDER_1: i32 = 3210;
const SCEPTER_OF_BREKA: i32 = 3211;
const SCEPTER_OF_ENKU: i32 = 3212;
const SCEPTER_OF_VUKU: i32 = 3213;
const SCEPTER_OF_TUREK: i32 = 3214;
const SCEPTER_OF_TUNATH: i32 = 3215;
const CHIANTA_ORDER_2: i32 = 3216;
const CHIANTA_ORDER_3: i32 = 3217;
const TAMLIN_ORC_SKULL: i32 = 3218;
const TIMAK_ORC_HEAD: i32 = 3219;
const SCEPTER_BOX: i32 = 3220;
const PASHIKA_HEAD: i32 = 3221;
const VULTUS_HEAD: i32 = 3222;
const GLOVE_OF_VOLTAR: i32 = 3223;
const ENKU_OVERLORD_HEAD: i32 = 3224;
const GLOVE_OF_KEPRA: i32 = 3225;
const MAKUM_BUGBEAR_HEAD: i32 = 3226;
const GLOVE_OF_BURAI: i32 = 3227;
const MANAKIA_LETTER_1: i32 = 3228;
const MANAKIA_LETTER_2: i32 = 3229;
const KASMAN_LETTER_1: i32 = 3230;
const KASMAN_LETTER_2: i32 = 3231;
const KASMAN_LETTER_3: i32 = 3232;
const DRIKO_CONTRACT: i32 = 3233;
const STAKATO_DRONE_HUSK: i32 = 3234;
const TANAPI_ORDER: i32 = 3235;
const SCEPTER_OF_TANTOS: i32 = 3236;
const RITUAL_BOX: i32 = 3237;
// Rewards
const MARK_OF_GLORY: i32 = 3203;
const ORC: i32 = 3;

const SONS_OF_VOLTAR: [(i32, i32, i32, i32); 2] = [
    (PASHIKA_SON_OF_VOLTAR, 80117, 120039, -2259),
    (VULTUS_SON_OF_VOLTAR, 80058, 120038, -2259),
];
const ENKU_ORC_OVERLORDS: [(i32, i32, i32, i32); 4] = [
    (ENKU_ORC_OVERLORD, 19894, 189743, -3074),
    (ENKU_ORC_OVERLORD, 19869, 189800, -3059),
    (ENKU_ORC_OVERLORD, 19818, 189818, -3047),
    (ENKU_ORC_OVERLORD, 19753, 189837, -3027),
];
const MAKUM_BUGBEAR_THUGS: [(i32, i32, i32, i32); 2] = [
    (MAKUM_BUGBEAR_THUG, -94292, 110781, -3701),
    (MAKUM_BUGBEAR_THUG, -94293, 110861, -3701),
];

const CHIANTA_SECOND_TASK_MIN_LEVEL: i32 = 38;

#[derive(Default)]
pub struct Q00220TestimonyOfGlory {
    sons_of_voltar: Mutex<Vec<i32>>,
    enku_orc_overlords: Mutex<Vec<i32>>,
    makum_bugbear_thugs: Mutex<Vec<i32>>,
}

impl Q00220TestimonyOfGlory {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Spawns the group for 200 seconds, unless one of its members is still alive.
fn spawn_group(ctx: &mut QuestCtx, group: &Mutex<Vec<i32>>, members: &[(i32, i32, i32, i32)]) {
    let mut group = group.lock().unwrap_or_else(|e| e.into_inner());
    if group.iter().any(|&oid| !ctx.is_oid_dead(oid)) {
        return;
    }
    group.clear();
    for &(npc_id, x, y, z) in members {
        if let Some(oid) = ctx.add_spawn(npc_id, x, y, z, 0, false, 200000) {
            group.push(oid);
        }
    }
}

/// Called when a scepter is handed over. With the other four, the quest goes to condition
/// 5.
fn scepter_given(ctx: &mut QuestCtx, others: &[i32]) {
    if ctx.has_quest_items(others) {
        ctx.set_cond(5, true);
    } else {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

/// Gives one of Vokian's trophies. With ten of it and twenty of the other two together, the
/// quest moves to condition 2. The caller has already checked the condition, the count and
/// the chance (`hit`).
fn vokian_trophy(ctx: &mut QuestCtx, item: i32, others: [i32; 2], hit: bool) {
    if hit {
        ctx.give_items(item, 1);
        if ctx.quest_items_count(item) >= 10
            && ctx.quest_items_count(others[0]) + ctx.quest_items_count(others[1]) >= 20
        {
            ctx.set_cond(2, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

/// Gives one of Chianta's trophies, up to 20, with a chance out of 1,000,000. With 20 of
/// both, the quest moves to condition 7.
fn chianta_trophy(ctx: &mut QuestCtx, item: i32, other: i32, chance: i32) {
    if ctx.is_cond(6) && ctx.quest_items_count(item) < 20 && ctx.roll(1_000_000) < chance {
        ctx.give_items(item, 1);
        if ctx.quest_items_count(item) >= 20 && ctx.quest_items_count(other) >= 20 {
            ctx.set_cond(7, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

/// A champion's head, only while the player has the glove. After `count` heads the glove is
/// taken.
fn champion_head(ctx: &mut QuestCtx, glove: i32, head: i32, count: i64) {
    if ctx.has_quest_items(&[glove]) {
        ctx.give_items(head, 1);
        if ctx.quest_items_count(head) >= count {
            ctx.take_items(glove, -1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

/// The head of a son of Voltar, only one of each and only with the glove. After both heads
/// the glove is taken.
fn son_of_voltar_head(ctx: &mut QuestCtx, head: i32, other: i32) {
    if ctx.has_quest_items(&[GLOVE_OF_VOLTAR]) && !ctx.has_quest_items(&[head]) {
        ctx.give_items(head, 1);
        if ctx.has_quest_items(&[other]) {
            ctx.take_items(GLOVE_OF_VOLTAR, -1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

/// The Kasman / Manakia letter events: without the scepter, hand out the
/// letter once (`given` page) or repeat (`again` page), and mark the chief.
fn letter_event(
    ctx: &mut QuestCtx,
    htmltext: &mut String,
    (scepter, letter): (i32, i32),
    (again, given): (&str, &str),
    (x, y, z): (i32, i32, i32),
) {
    if !ctx.has_quest_items(&[scepter]) {
        if ctx.has_quest_items(&[letter]) {
            *htmltext = again.into();
        } else {
            *htmltext = given.into();
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            ctx.give_items(letter, 1);
        }
        ctx.add_radar(x, y, z);
    }
}

impl QuestScript for Q00220TestimonyOfGlory {
    fn id(&self) -> i32 {
        220
    }
    fn name(&self) -> &'static str {
        "Q00220_TestimonyOfGlory"
    }
    fn description(&self) -> &'static str {
        "Testimony of Glory"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00220_TestimonyOfGlory"
    }
    fn start_npcs(&self) -> &[i32] {
        &[VOKIAN]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[
            KASMAN, VOKIAN, MANAKIA, KAKAI, TANAPI, VOLTAR, KEPRA, BURAI, HARAK, DRIKO, CHIANTA,
        ]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[RAGNA_ORC_OVERLORD, RAGNA_ORC_SEER, REVENANT_OF_TANTOS_CHIEF]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            TYRANT,
            TYRANT_KINGPIN,
            MARSH_STAKATO_DRONE,
            GUARDIAN_BASILISK,
            MANASHEN_GARGOYLE,
            TIMAK_ORC,
            TIMAK_ORC_ARCHER,
            TIMAK_ORC_SOLDIER,
            TIMAK_ORC_WARRIOR,
            TIMAK_ORC_SHAMAN,
            TIMAK_ORC_OVERLORD,
            TAMLIN_ORC,
            TAMLIN_ORC_ARCHER,
            RAGNA_ORC_OVERLORD,
            RAGNA_ORC_SEER,
            PASHIKA_SON_OF_VOLTAR,
            VULTUS_SON_OF_VOLTAR,
            ENKU_ORC_OVERLORD,
            MAKUM_BUGBEAR_THUG,
            REVENANT_OF_TANTOS_CHIEF,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            VOKIAN_ORDER_1,
            MANASHEN_SHARD,
            TYRANT_TALON,
            GUARDIAN_BASILISK_FANG,
            VOKIAN_ORDER_2,
            NECKLACE_OF_AUTHORITY,
            CHIANTA_ORDER_1,
            SCEPTER_OF_BREKA,
            SCEPTER_OF_ENKU,
            SCEPTER_OF_VUKU,
            SCEPTER_OF_TUREK,
            SCEPTER_OF_TUNATH,
            CHIANTA_ORDER_2,
            CHIANTA_ORDER_3,
            TAMLIN_ORC_SKULL,
            TIMAK_ORC_HEAD,
            SCEPTER_BOX,
            PASHIKA_HEAD,
            VULTUS_HEAD,
            GLOVE_OF_VOLTAR,
            ENKU_OVERLORD_HEAD,
            GLOVE_OF_KEPRA,
            MAKUM_BUGBEAR_HEAD,
            GLOVE_OF_BURAI,
            MANAKIA_LETTER_1,
            MANAKIA_LETTER_2,
            KASMAN_LETTER_1,
            KASMAN_LETTER_2,
            KASMAN_LETTER_3,
            DRIKO_CONTRACT,
            STAKATO_DRONE_HUSK,
            TANAPI_ORDER,
            SCEPTER_OF_TANTOS,
            RITUAL_BOX,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30514-05.htm" => {
                if ctx.is_created() && ctx.player_level() >= 37 {
                    ctx.start_quest();
                    if give_diamonds_of_level_37(ctx) {
                        htmltext = "30514-05a.htm".into();
                    }
                    ctx.give_items(VOKIAN_ORDER_1, 1);
                }
            }
            "30642-03.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[VOKIAN_ORDER_2]) {
                    ctx.set_cond(4, true);
                    ctx.take_items(VOKIAN_ORDER_2, -1);
                    ctx.give_items(CHIANTA_ORDER_1, 1);
                }
            }
            "30642-07.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[CHIANTA_ORDER_1]) {
                    for id in [
                        CHIANTA_ORDER_1,
                        KASMAN_LETTER_1,
                        MANAKIA_LETTER_1,
                        MANAKIA_LETTER_2,
                        SCEPTER_OF_BREKA,
                        SCEPTER_OF_ENKU,
                        SCEPTER_OF_TUNATH,
                        SCEPTER_OF_TUREK,
                        SCEPTER_OF_VUKU,
                    ] {
                        ctx.take_items(id, -1);
                    }
                    if ctx.player_level() >= CHIANTA_SECOND_TASK_MIN_LEVEL {
                        ctx.set_cond(6, true);
                        ctx.give_items(CHIANTA_ORDER_3, 1);
                    } else {
                        htmltext = "30642-06.htm".into();
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        ctx.give_items(CHIANTA_ORDER_2, 1);
                    }
                }
            }
            "30501-02.htm" => letter_event(
                ctx,
                &mut htmltext,
                (SCEPTER_OF_VUKU, KASMAN_LETTER_1),
                ("30501-04.htm", "30501-03.htm"),
                (-2150, 124443, -3724),
            ),
            "30501-05.htm" => letter_event(
                ctx,
                &mut htmltext,
                (SCEPTER_OF_TUREK, KASMAN_LETTER_2),
                ("30501-07.htm", "30501-06.htm"),
                (-94294, 110818, -3563),
            ),
            "30501-08.htm" => letter_event(
                ctx,
                &mut htmltext,
                (SCEPTER_OF_TUNATH, KASMAN_LETTER_3),
                ("30501-10.htm", "30501-09.htm"),
                (-55217, 200628, -3724),
            ),
            "30515-02.htm" => letter_event(
                ctx,
                &mut htmltext,
                (SCEPTER_OF_BREKA, MANAKIA_LETTER_1),
                ("30515-04.htm", "30515-03.htm"),
                (80100, 119991, -2264),
            ),
            "30515-05.htm" => letter_event(
                ctx,
                &mut htmltext,
                (SCEPTER_OF_ENKU, MANAKIA_LETTER_2),
                ("30515-07.htm", "30515-06.htm"),
                (19815, 189703, -3032),
            ),
            "30615-04.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[MANAKIA_LETTER_1]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.take_items(MANAKIA_LETTER_1, -1);
                    ctx.give_items(GLOVE_OF_VOLTAR, 1);
                    spawn_group(ctx, &self.sons_of_voltar, &SONS_OF_VOLTAR);
                }
            }
            "30616-05.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[MANAKIA_LETTER_2]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.take_items(MANAKIA_LETTER_2, -1);
                    ctx.give_items(GLOVE_OF_KEPRA, 1);
                    spawn_group(ctx, &self.enku_orc_overlords, &ENKU_ORC_OVERLORDS);
                }
            }
            "30617-04.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[KASMAN_LETTER_2]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.take_items(KASMAN_LETTER_2, -1);
                    ctx.give_items(GLOVE_OF_BURAI, 1);
                    spawn_group(ctx, &self.makum_bugbear_thugs, &MAKUM_BUGBEAR_THUGS);
                }
            }
            "30618-03.htm" => {
                // Neither the quest's progress nor the letter is checked here.
                ctx.take_items(KASMAN_LETTER_3, -1);
                ctx.give_items(SCEPTER_OF_TUNATH, 1);
                scepter_given(
                    ctx,
                    &[
                        SCEPTER_OF_BREKA,
                        SCEPTER_OF_ENKU,
                        SCEPTER_OF_VUKU,
                        SCEPTER_OF_TUREK,
                    ],
                );
            }
            "30619-03.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[KASMAN_LETTER_1]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.take_items(KASMAN_LETTER_1, -1);
                    ctx.give_items(DRIKO_CONTRACT, 1);
                }
            }
            "30571-03.htm" => {
                if ctx.is_cond(8) && ctx.has_quest_items(&[SCEPTER_BOX]) {
                    ctx.set_cond(9, true);
                    ctx.take_items(SCEPTER_BOX, -1);
                    ctx.give_items(TANAPI_ORDER, 1);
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
                htmltext = if ctx.player_race() != ORC {
                    "30514-01.htm"
                } else if ctx.player_level() < 37 {
                    "30514-02.htm"
                } else if ctx.player_class_level() != 1 {
                    "30514-01a.htm"
                } else {
                    "30514-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    VOKIAN => {
                        if cond == 1 {
                            htmltext = "30514-06.htm".into();
                        } else if cond == 2 {
                            htmltext = "30514-08.htm".into();
                            ctx.set_cond(3, true);
                            ctx.take_items(GUARDIAN_BASILISK_FANG, 10);
                            ctx.take_items(MANASHEN_SHARD, 10);
                            ctx.take_items(TYRANT_TALON, 10);
                            ctx.take_items(VOKIAN_ORDER_1, -1);
                            ctx.give_items(NECKLACE_OF_AUTHORITY, 1);
                            ctx.give_items(VOKIAN_ORDER_2, 1);
                        } else if cond == 3 {
                            htmltext = "30514-09.htm".into();
                        } else if cond == 8 {
                            htmltext = "30514-10.htm".into();
                        }
                    }
                    CHIANTA => {
                        if cond == 3 {
                            htmltext = "30642-01.htm".into();
                        } else if cond == 4 {
                            htmltext = "30642-04.htm".into();
                        } else if cond == 5 {
                            if ctx.has_quest_items(&[CHIANTA_ORDER_2]) {
                                if ctx.player_level() >= CHIANTA_SECOND_TASK_MIN_LEVEL {
                                    htmltext = "30642-09.htm".into();
                                    ctx.set_cond(6, true);
                                    ctx.take_items(CHIANTA_ORDER_2, -1);
                                    ctx.give_items(CHIANTA_ORDER_3, 1);
                                } else {
                                    htmltext = "30642-08.htm".into();
                                }
                            } else {
                                htmltext = "30642-05.htm".into();
                            }
                        } else if cond == 6 {
                            htmltext = "30642-10.htm".into();
                        } else if cond == 7 {
                            htmltext = "30642-11.htm".into();
                            ctx.set_cond(8, true);
                            ctx.take_items(CHIANTA_ORDER_3, -1);
                            ctx.take_items(NECKLACE_OF_AUTHORITY, -1);
                            ctx.take_items(TAMLIN_ORC_SKULL, 20);
                            ctx.take_items(TIMAK_ORC_HEAD, 20);
                            ctx.give_items(SCEPTER_BOX, 1);
                        } else if cond == 8 {
                            htmltext = "30642-12.htm".into();
                        } else if cond > 8 {
                            htmltext = "30642-13.htm".into();
                        }
                    }
                    KASMAN => {
                        if ctx.has_quest_items(&[CHIANTA_ORDER_1]) {
                            htmltext = "30501-01.htm".into();
                        } else if cond > 4 {
                            htmltext = "30501-11.htm".into();
                        }
                    }
                    MANAKIA => {
                        if ctx.has_quest_items(&[CHIANTA_ORDER_1]) {
                            htmltext = "30515-01.htm".into();
                        } else if cond > 4 {
                            htmltext = "30515-08.htm".into();
                        }
                    }
                    VOLTAR => {
                        if cond > 3 {
                            if ctx.has_quest_items(&[PASHIKA_HEAD, VULTUS_HEAD]) {
                                htmltext = "30615-06.htm".into();
                                ctx.take_items(PASHIKA_HEAD, -1);
                                ctx.take_items(VULTUS_HEAD, -1);
                                ctx.take_items(GLOVE_OF_VOLTAR, -1);
                                ctx.take_items(MANAKIA_LETTER_1, -1);
                                ctx.give_items(SCEPTER_OF_BREKA, 1);
                                scepter_given(
                                    ctx,
                                    &[
                                        SCEPTER_OF_ENKU,
                                        SCEPTER_OF_VUKU,
                                        SCEPTER_OF_TUREK,
                                        SCEPTER_OF_TUNATH,
                                    ],
                                );
                            } else if ctx.has_quest_items(&[MANAKIA_LETTER_1]) {
                                htmltext = "30615-02.htm".into();
                                ctx.remove_radar(80100, 119991, -2264);
                            } else if ctx.has_quest_items(&[GLOVE_OF_VOLTAR]) {
                                htmltext = "30615-05.htm".into();
                                spawn_group(ctx, &self.sons_of_voltar, &SONS_OF_VOLTAR);
                            } else if ctx.has_quest_items(&[SCEPTER_OF_BREKA]) {
                                htmltext = "30615-07.htm".into();
                            } else if ctx.has_quest_items(&[CHIANTA_ORDER_1]) {
                                htmltext = "30615-01.htm".into();
                            } else if cond < 9 {
                                htmltext = "30615-08.htm".into();
                            }
                        }
                    }
                    KEPRA => {
                        if cond > 3 {
                            if ctx.has_quest_items(&[MANAKIA_LETTER_2]) {
                                htmltext = "30616-02.htm".into();
                                ctx.remove_radar(19815, 189703, -3032);
                            } else if ctx.has_quest_items(&[GLOVE_OF_KEPRA]) {
                                htmltext = "30616-05.htm".into();
                                spawn_group(ctx, &self.enku_orc_overlords, &ENKU_ORC_OVERLORDS);
                            } else if ctx.quest_items_count(ENKU_OVERLORD_HEAD) >= 4 {
                                htmltext = "30616-06.htm".into();
                                ctx.take_items(ENKU_OVERLORD_HEAD, -1);
                                ctx.give_items(SCEPTER_OF_ENKU, 1);
                                scepter_given(
                                    ctx,
                                    &[
                                        SCEPTER_OF_BREKA,
                                        SCEPTER_OF_VUKU,
                                        SCEPTER_OF_TUREK,
                                        SCEPTER_OF_TUNATH,
                                    ],
                                );
                            } else if ctx.has_quest_items(&[SCEPTER_OF_ENKU]) {
                                htmltext = "30616-07.htm".into();
                            } else if ctx.has_quest_items(&[CHIANTA_ORDER_1]) {
                                htmltext = "30616-01.htm".into();
                            } else if cond < 9 {
                                htmltext = "30616-08.htm".into();
                            }
                        }
                    }
                    BURAI => {
                        if cond > 3 {
                            if ctx.has_quest_items(&[KASMAN_LETTER_2]) {
                                htmltext = "30617-02.htm".into();
                                ctx.remove_radar(-94294, 110818, -3563);
                            } else if ctx.has_quest_items(&[GLOVE_OF_BURAI]) {
                                htmltext = "30617-04.htm".into();
                                spawn_group(ctx, &self.makum_bugbear_thugs, &MAKUM_BUGBEAR_THUGS);
                            } else if ctx.quest_items_count(MAKUM_BUGBEAR_HEAD) >= 2 {
                                htmltext = "30617-05.htm".into();
                                ctx.take_items(MAKUM_BUGBEAR_HEAD, 2);
                                ctx.give_items(SCEPTER_OF_TUREK, 1);
                                scepter_given(
                                    ctx,
                                    &[
                                        SCEPTER_OF_BREKA,
                                        SCEPTER_OF_VUKU,
                                        SCEPTER_OF_ENKU,
                                        SCEPTER_OF_TUNATH,
                                    ],
                                );
                            } else if ctx.has_quest_items(&[SCEPTER_OF_TUREK]) {
                                htmltext = "30617-06.htm".into();
                            } else if ctx.has_quest_items(&[CHIANTA_ORDER_1]) {
                                htmltext = "30617-01.htm".into();
                            } else if cond < 8 {
                                htmltext = "30617-07.htm".into();
                            }
                        }
                    }
                    HARAK => {
                        if cond > 3 {
                            if ctx.has_quest_items(&[KASMAN_LETTER_3]) {
                                htmltext = "30618-02.htm".into();
                                ctx.remove_radar(-55217, 200628, -3724);
                            } else if ctx.has_quest_items(&[SCEPTER_OF_TUNATH]) {
                                htmltext = "30618-04.htm".into();
                            } else if ctx.has_quest_items(&[CHIANTA_ORDER_1]) {
                                htmltext = "30618-01.htm".into();
                            } else if cond < 9 {
                                htmltext = "30618-05.htm".into();
                            }
                        }
                    }
                    DRIKO => {
                        if cond > 3 {
                            if ctx.has_quest_items(&[KASMAN_LETTER_1]) {
                                htmltext = "30619-02.htm".into();
                                ctx.remove_radar(-2150, 124443, -3724);
                            } else if ctx.has_quest_items(&[DRIKO_CONTRACT]) {
                                if ctx.quest_items_count(STAKATO_DRONE_HUSK) >= 30 {
                                    htmltext = "30619-05.htm".into();
                                    ctx.take_items(DRIKO_CONTRACT, -1);
                                    ctx.take_items(STAKATO_DRONE_HUSK, 30);
                                    ctx.give_items(SCEPTER_OF_VUKU, 1);
                                    scepter_given(
                                        ctx,
                                        &[
                                            SCEPTER_OF_BREKA,
                                            SCEPTER_OF_TUREK,
                                            SCEPTER_OF_ENKU,
                                            SCEPTER_OF_TUNATH,
                                        ],
                                    );
                                } else {
                                    htmltext = "30619-04.htm".into();
                                }
                            } else if ctx.has_quest_items(&[SCEPTER_OF_VUKU]) {
                                htmltext = "30619-06.htm".into();
                            } else if ctx.has_quest_items(&[CHIANTA_ORDER_1]) {
                                htmltext = "30619-01.htm".into();
                            } else if cond < 8 {
                                htmltext = "30619-07.htm".into();
                            }
                        }
                    }
                    TANAPI => {
                        if cond == 8 {
                            htmltext = "30571-01.htm".into();
                        } else if cond == 9 {
                            htmltext = "30571-04.htm".into();
                        } else if cond == 10 {
                            htmltext = "30571-05.htm".into();
                            ctx.set_cond(11, true);
                            ctx.take_items(SCEPTER_OF_TANTOS, -1);
                            ctx.take_items(TANAPI_ORDER, -1);
                            ctx.give_items(RITUAL_BOX, 1);
                        } else if cond == 11 {
                            htmltext = "30571-06.htm".into();
                        }
                    }
                    KAKAI => {
                        if cond > 7 && cond < 11 {
                            htmltext = "30565-01.htm".into();
                        } else if cond == 11 {
                            htmltext = "30565-02.htm".into();
                            ctx.take_items(RITUAL_BOX, -1);
                            ctx.give_items(MARK_OF_GLORY, 1);
                            ctx.add_exp_and_sp(91457, 2500);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(false, true);
                        }
                    }
                    _ => {}
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() {
            return;
        }
        match ctx.npc_id {
            RAGNA_ORC_OVERLORD | RAGNA_ORC_SEER => {
                if ctx.is_cond(9) && ctx.npc_script_value() == 0 {
                    ctx.npc_say_text("Is it a lackey of Kakai?!");
                    ctx.set_npc_script_value(1);
                }
            }
            REVENANT_OF_TANTOS_CHIEF => {
                if ctx.is_cond(9) {
                    if ctx.npc_script_value() == 0 {
                        ctx.npc_say_text("How regretful! Unjust dishonor!");
                        ctx.set_npc_script_value(1);
                    } else if ctx.npc_script_value() == 1 && ctx.npc_hp_ratio() < 0.33 {
                        ctx.npc_say_text("Indignant and unfair death!");
                        ctx.set_npc_script_value(2);
                    }
                }
            }
            _ => {}
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() || !killer_is_in_range(ctx) {
            return;
        }
        match ctx.npc_id {
            TYRANT | TYRANT_KINGPIN => {
                let hit =
                    ctx.is_cond(1) && ctx.quest_items_count(TYRANT_TALON) < 10 && ctx.roll(10) < 5;
                vokian_trophy(
                    ctx,
                    TYRANT_TALON,
                    [GUARDIAN_BASILISK_FANG, MANASHEN_SHARD],
                    hit,
                );
            }
            GUARDIAN_BASILISK => {
                let hit = ctx.is_cond(1)
                    && ctx.quest_items_count(GUARDIAN_BASILISK_FANG) < 10
                    && ctx.roll(10) < 5;
                vokian_trophy(
                    ctx,
                    GUARDIAN_BASILISK_FANG,
                    [TYRANT_TALON, MANASHEN_SHARD],
                    hit,
                );
            }
            MANASHEN_GARGOYLE => {
                let hit = ctx.is_cond(1)
                    && ctx.quest_items_count(MANASHEN_SHARD) < 10
                    && ctx.roll(100) < 75;
                vokian_trophy(
                    ctx,
                    MANASHEN_SHARD,
                    [TYRANT_TALON, GUARDIAN_BASILISK_FANG],
                    hit,
                );
            }
            MARSH_STAKATO_DRONE => {
                if ctx.has_quest_items(&[DRIKO_CONTRACT])
                    && ctx.quest_items_count(STAKATO_DRONE_HUSK) < 30
                    && ctx.roll(100) < 75
                {
                    ctx.give_items(STAKATO_DRONE_HUSK, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
            PASHIKA_SON_OF_VOLTAR => son_of_voltar_head(ctx, PASHIKA_HEAD, VULTUS_HEAD),
            VULTUS_SON_OF_VOLTAR => son_of_voltar_head(ctx, VULTUS_HEAD, PASHIKA_HEAD),
            ENKU_ORC_OVERLORD => champion_head(ctx, GLOVE_OF_KEPRA, ENKU_OVERLORD_HEAD, 4),
            MAKUM_BUGBEAR_THUG => champion_head(ctx, GLOVE_OF_BURAI, MAKUM_BUGBEAR_HEAD, 2),
            TIMAK_ORC | TIMAK_ORC_ARCHER | TIMAK_ORC_SOLDIER | TIMAK_ORC_WARRIOR
            | TIMAK_ORC_SHAMAN | TIMAK_ORC_OVERLORD => {
                let chance = 500000 + (ctx.npc_id - 20583) * 100000;
                chianta_trophy(ctx, TIMAK_ORC_HEAD, TAMLIN_ORC_SKULL, chance);
            }
            TAMLIN_ORC => chianta_trophy(ctx, TAMLIN_ORC_SKULL, TIMAK_ORC_HEAD, 500000),
            TAMLIN_ORC_ARCHER => chianta_trophy(ctx, TAMLIN_ORC_SKULL, TIMAK_ORC_HEAD, 600000),
            RAGNA_ORC_OVERLORD | RAGNA_ORC_SEER => {
                if ctx.is_cond(9) {
                    ctx.npc_say_text("Too late!");
                    let npc = ctx.npc;
                    ctx.add_spawn_at_object(REVENANT_OF_TANTOS_CHIEF, npc, true, 200000);
                }
            }
            REVENANT_OF_TANTOS_CHIEF => {
                if ctx.is_cond(9) {
                    ctx.set_cond(10, true);
                    ctx.give_items(SCEPTER_OF_TANTOS, 1);
                    ctx.npc_say_text("I'll get revenge someday!!");
                }
            }
            _ => {}
        }
    }
}
