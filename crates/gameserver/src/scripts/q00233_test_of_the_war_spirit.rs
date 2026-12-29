//! Quest 233: Test of the War Spirit.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_39, killer_is_in_range};

// NPCs
const VIVYAN: i32 = 30030;
const SARIEN: i32 = 30436;
const RACOY: i32 = 30507;
const SOMAK: i32 = 30510;
const MANAKIA: i32 = 30515;
const ORIM: i32 = 30630;
const ANCESTOR_MARTANKUS: i32 = 30649;
const PEKIRON: i32 = 30682;
// Monsters
const NOBLE_ANT: i32 = 20089;
const NOBLE_ANT_LEADER: i32 = 20090;
const MEDUSA: i32 = 20158;
const PORTA: i32 = 20213;
const EXCURO: i32 = 20214;
const MORDEO: i32 = 20215;
const LETO_LIZARDMAN_SHAMAN: i32 = 20581;
const LETO_LIZARDMAN_OVERLORD: i32 = 20582;
const TAMLIN_ORC: i32 = 20601;
const TAMLIN_ORC_ARCHER: i32 = 20602;
const STENOA_GORGON_QUEEN: i32 = 27108;
// Items
const VENDETTA_TOTEM: i32 = 2880;
const TAMLIN_ORC_HEAD: i32 = 2881;
const WARSPIRIT_TOTEM: i32 = 2882;
const ORIM_CONTRACT: i32 = 2883;
const PORTA_EYE: i32 = 2884;
const EXCURO_SCALE: i32 = 2885;
const MORDEO_TALON: i32 = 2886;
const BRAKI_REMAINS_1: i32 = 2887;
const PEKIRON_TOTEM: i32 = 2888;
const TONAR_SKULL: i32 = 2889;
const TONAR_RIBBONE: i32 = 2890;
const TONAR_SPINE: i32 = 2891;
const TONAR_ARMBONE: i32 = 2892;
const TONAR_THIGHBONE: i32 = 2893;
const TONAR_REMAINS_1: i32 = 2894;
const MANAKIA_TOTEM: i32 = 2895;
const HERMODT_SKULL: i32 = 2896;
const HERMODT_RIBBONE: i32 = 2897;
const HERMODT_SPINE: i32 = 2898;
const HERMODT_ARMBONE: i32 = 2899;
const HERMODT_THIGHBONE: i32 = 2900;
const HERMODT_REMAINS_1: i32 = 2901;
const RACOY_TOTEM: i32 = 2902;
const VIVYAN_LETTER: i32 = 2903;
const INSECT_DIAGRAM_BOOK: i32 = 2904;
const KIRUNA_SKULL: i32 = 2905;
const KIRUNA_RIBBONE: i32 = 2906;
const KIRUNA_SPINE: i32 = 2907;
const KIRUNA_ARMBONE: i32 = 2908;
const KIRUNA_THIGHBONE: i32 = 2909;
const KIRUNA_REMAINS_1: i32 = 2910;
const BRAKI_REMAINS_2: i32 = 2911;
const TONAR_REMAINS_2: i32 = 2912;
const HERMODT_REMAINS_2: i32 = 2913;
const KIRUNA_REMAINS_2: i32 = 2914;
// Rewards
const MARK_OF_WARSPIRIT: i32 = 2879;
// Race / PlayerClass ordinals
const ORC: i32 = 3;
const ORC_SHAMAN: i32 = 50;

pub struct Q00233TestOfTheWarSpirit;

/// A first remains handed over: cond 2 once the other three are in hand.
fn remains(ctx: &mut QuestCtx, item: i32) {
    ctx.give_items(item, 1);
    let others: Vec<i32> = [
        BRAKI_REMAINS_1,
        HERMODT_REMAINS_1,
        KIRUNA_REMAINS_1,
        TONAR_REMAINS_1,
    ]
    .into_iter()
    .filter(|&r| r != item)
    .collect();
    if ctx.has_quest_items(&others) {
        ctx.set_cond(2, true);
    } else {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

/// A totem handed out once by its giver.
fn totem(ctx: &mut QuestCtx, item: i32) {
    if ctx.is_started() && !ctx.has_quest_items(&[item]) {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        ctx.give_items(item, 1);
    }
}

/// The first of `bones` not yet held.
fn next_bone(ctx: &mut QuestCtx, bones: &[i32]) {
    if let Some(&bone) = bones.iter().find(|&&b| !ctx.has_quest_items(&[b])) {
        ctx.give_items(bone, 1);
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

/// Orim's contract trophies, below 10.
fn trophy(ctx: &mut QuestCtx, item: i32) {
    if ctx.has_quest_items(&[ORIM_CONTRACT]) && ctx.quest_items_count(item) < 10 {
        ctx.give_items(item, 1);
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

impl QuestScript for Q00233TestOfTheWarSpirit {
    fn id(&self) -> i32 {
        233
    }
    fn name(&self) -> &'static str {
        "Q00233_TestOfTheWarSpirit"
    }
    fn description(&self) -> &'static str {
        "Test of the War Spirit"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00233_TestOfTheWarSpirit"
    }
    fn start_npcs(&self) -> &[i32] {
        &[SOMAK]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[
            SOMAK,
            VIVYAN,
            SARIEN,
            RACOY,
            MANAKIA,
            ORIM,
            ANCESTOR_MARTANKUS,
            PEKIRON,
        ]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            NOBLE_ANT,
            NOBLE_ANT_LEADER,
            MEDUSA,
            PORTA,
            EXCURO,
            MORDEO,
            LETO_LIZARDMAN_SHAMAN,
            LETO_LIZARDMAN_OVERLORD,
            TAMLIN_ORC,
            TAMLIN_ORC_ARCHER,
            STENOA_GORGON_QUEEN,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        const ITEMS: [i32; 35] = {
            let mut items = [0; 35];
            let mut i = 0;
            while i < 35 {
                items[i] = VENDETTA_TOTEM + i as i32; // 2880..=2914
                i += 1;
            }
            items
        };
        &ITEMS
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30510-05.htm" => {
                if ctx.is_created() && ctx.player_level() >= 39 {
                    ctx.start_quest();
                    if give_diamonds_of_level_39(ctx) {
                        htmltext = "30510-05e.htm".into();
                    }
                }
            }
            "30630-04.htm" => totem(ctx, ORIM_CONTRACT),
            "30507-02.htm" => totem(ctx, RACOY_TOTEM),
            "30030-04.htm" => totem(ctx, VIVYAN_LETTER),
            "30682-02.htm" => totem(ctx, PEKIRON_TOTEM),
            "30515-02.htm" => totem(ctx, MANAKIA_TOTEM),
            "30649-03.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[WARSPIRIT_TOTEM]) {
                    ctx.take_items(TAMLIN_ORC_HEAD, -1);
                    ctx.take_items(WARSPIRIT_TOTEM, -1);
                    ctx.take_items(BRAKI_REMAINS_2, -1);
                    ctx.take_items(HERMODT_REMAINS_2, -1);
                    ctx.take_items(KIRUNA_REMAINS_2, -1);
                    ctx.take_items(TONAR_REMAINS_2, -1);
                    ctx.give_items(MARK_OF_WARSPIRIT, 1);
                    ctx.add_exp_and_sp(63483, 17500);
                    let player = ctx.player;
                    ctx.broadcast_social_action(player, 3);
                    ctx.exit_quest(false, true);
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
                htmltext = if ctx.player_class_id() == ORC_SHAMAN {
                    if ctx.player_level() < 39 {
                        "30510-03.htm"
                    } else {
                        "30510-04.htm"
                    }
                } else if ctx.player_race() == ORC {
                    "30510-02.htm"
                } else {
                    "30510-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    SOMAK => {
                        if cond == 1 {
                            htmltext = "30510-06.htm".into();
                        } else if cond == 2 {
                            htmltext = "30510-07.htm".into();
                            ctx.set_cond(3, true);
                            ctx.take_items(BRAKI_REMAINS_1, -1);
                            ctx.take_items(HERMODT_REMAINS_1, -1);
                            ctx.take_items(KIRUNA_REMAINS_1, -1);
                            ctx.take_items(TONAR_REMAINS_1, -1);
                            ctx.give_items(VENDETTA_TOTEM, 1);
                        } else if cond == 3 {
                            htmltext = "30510-08.htm".into();
                        } else if cond == 4 {
                            htmltext = "30510-09.htm".into();
                            ctx.set_cond(5, true);
                            ctx.take_items(VENDETTA_TOTEM, -1);
                            ctx.give_items(BRAKI_REMAINS_2, 1);
                            ctx.give_items(HERMODT_REMAINS_2, 1);
                            ctx.give_items(KIRUNA_REMAINS_2, 1);
                            ctx.give_items(TONAR_REMAINS_2, 1);
                            ctx.give_items(WARSPIRIT_TOTEM, 1);
                        } else if cond == 5 {
                            htmltext = "30510-10.htm".into();
                        }
                    }
                    ORIM => {
                        if cond == 1 && !ctx.has_quest_items(&[BRAKI_REMAINS_1]) {
                            if !ctx.has_quest_items(&[ORIM_CONTRACT]) {
                                htmltext = "30630-01.htm".into();
                            } else if ctx.quest_items_count_sum(&[
                                PORTA_EYE,
                                EXCURO_SCALE,
                                MORDEO_TALON,
                            ]) >= 30
                            {
                                htmltext = "30630-06.htm".into();
                                ctx.take_items(EXCURO_SCALE, 10);
                                ctx.take_items(MORDEO_TALON, 10);
                                ctx.take_items(PORTA_EYE, 10);
                                ctx.take_items(ORIM_CONTRACT, -1);
                                remains(ctx, BRAKI_REMAINS_1);
                            } else {
                                htmltext = "30630-05.htm".into();
                            }
                        } else {
                            htmltext = "30630-07.htm".into();
                        }
                    }
                    RACOY => {
                        if cond == 1 && !ctx.has_quest_items(&[KIRUNA_REMAINS_1]) {
                            if !ctx.has_quest_items(&[RACOY_TOTEM]) {
                                htmltext = "30507-01.htm".into();
                            } else if ctx.has_quest_items(&[VIVYAN_LETTER]) {
                                htmltext = "30507-04.htm".into();
                            } else if ctx.has_quest_items(&[INSECT_DIAGRAM_BOOK]) {
                                let bones = [
                                    KIRUNA_ARMBONE,
                                    KIRUNA_RIBBONE,
                                    KIRUNA_SKULL,
                                    KIRUNA_SPINE,
                                    KIRUNA_THIGHBONE,
                                ];
                                if ctx.has_quest_items(&bones) {
                                    htmltext = "30507-06.htm".into();
                                    ctx.take_items(INSECT_DIAGRAM_BOOK, -1);
                                    ctx.take_items(RACOY_TOTEM, -1);
                                    for bone in bones {
                                        ctx.take_items(bone, -1);
                                    }
                                    remains(ctx, KIRUNA_REMAINS_1);
                                } else {
                                    htmltext = "30507-05.htm".into();
                                }
                            } else {
                                htmltext = "30507-03.htm".into();
                            }
                        } else {
                            htmltext = "30507-07.htm".into();
                        }
                    }
                    VIVYAN => {
                        if cond == 1 && ctx.has_quest_items(&[RACOY_TOTEM]) {
                            htmltext = if ctx.has_quest_items(&[VIVYAN_LETTER]) {
                                "30030-05.htm"
                            } else if ctx.has_quest_items(&[INSECT_DIAGRAM_BOOK]) {
                                "30030-06.htm"
                            } else {
                                "30030-01.htm"
                            }
                            .into();
                        } else {
                            htmltext = "30030-07.htm".into();
                        }
                    }
                    SARIEN => {
                        if cond == 1 && ctx.has_quest_items(&[RACOY_TOTEM]) {
                            if ctx.has_quest_items(&[VIVYAN_LETTER]) {
                                htmltext = "30436-01.htm".into();
                                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                                ctx.take_items(VIVYAN_LETTER, -1);
                                ctx.give_items(INSECT_DIAGRAM_BOOK, 1);
                            } else if ctx.has_quest_items(&[INSECT_DIAGRAM_BOOK]) {
                                htmltext = "30436-02.htm".into();
                            }
                        } else {
                            htmltext = "30436-03.htm".into();
                        }
                    }
                    PEKIRON => {
                        if cond == 1 && !ctx.has_quest_items(&[TONAR_REMAINS_1]) {
                            let bones = [
                                TONAR_ARMBONE,
                                TONAR_RIBBONE,
                                TONAR_SKULL,
                                TONAR_SPINE,
                                TONAR_THIGHBONE,
                            ];
                            if !ctx.has_quest_items(&[PEKIRON_TOTEM]) {
                                htmltext = "30682-01.htm".into();
                            } else if ctx.has_quest_items(&bones) {
                                htmltext = "30682-04.htm".into();
                                ctx.take_items(PEKIRON_TOTEM, -1);
                                for bone in bones {
                                    ctx.take_items(bone, -1);
                                }
                                remains(ctx, TONAR_REMAINS_1);
                            } else {
                                htmltext = "30682-03.htm".into();
                            }
                        } else {
                            htmltext = "30682-05.htm".into();
                        }
                    }
                    MANAKIA => {
                        if cond == 1 && !ctx.has_quest_items(&[HERMODT_REMAINS_1]) {
                            let bones = [
                                HERMODT_ARMBONE,
                                HERMODT_RIBBONE,
                                HERMODT_SKULL,
                                HERMODT_SPINE,
                                HERMODT_THIGHBONE,
                            ];
                            if !ctx.has_quest_items(&[MANAKIA_TOTEM]) {
                                htmltext = "30515-01.htm".into();
                            } else if ctx.has_quest_items(&bones) {
                                htmltext = "30515-04.htm".into();
                                ctx.take_items(MANAKIA_TOTEM, -1);
                                for bone in bones {
                                    ctx.take_items(bone, -1);
                                }
                                remains(ctx, HERMODT_REMAINS_1);
                            } else {
                                htmltext = "30515-03.htm".into();
                            }
                        } else {
                            htmltext = "30515-05.htm".into();
                        }
                    }
                    ANCESTOR_MARTANKUS => {
                        if cond == 5 {
                            htmltext = "30649-01.htm".into();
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

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() || !killer_is_in_range(ctx) {
            return;
        }
        match ctx.npc_id {
            PORTA => trophy(ctx, PORTA_EYE),
            EXCURO => trophy(ctx, EXCURO_SCALE),
            MORDEO => trophy(ctx, MORDEO_TALON),
            NOBLE_ANT | NOBLE_ANT_LEADER => {
                if ctx.has_quest_items(&[INSECT_DIAGRAM_BOOK]) {
                    let rnd_ant = ctx.roll(100);
                    if rnd_ant > 70 {
                        next_bone(ctx, &[KIRUNA_THIGHBONE, KIRUNA_ARMBONE]);
                    } else if rnd_ant > 40 {
                        next_bone(ctx, &[KIRUNA_SPINE, KIRUNA_RIBBONE]);
                    } else if rnd_ant > 10 {
                        next_bone(ctx, &[KIRUNA_SKULL]);
                    }
                }
            }
            LETO_LIZARDMAN_SHAMAN | LETO_LIZARDMAN_OVERLORD => {
                if ctx.has_quest_items(&[PEKIRON_TOTEM]) && ctx.roll_bool() {
                    next_bone(
                        ctx,
                        &[
                            TONAR_SKULL,
                            TONAR_RIBBONE,
                            TONAR_SPINE,
                            TONAR_ARMBONE,
                            TONAR_THIGHBONE,
                        ],
                    );
                }
            }
            MEDUSA => {
                if ctx.has_quest_items(&[MANAKIA_TOTEM]) && ctx.roll_bool() {
                    next_bone(
                        ctx,
                        &[
                            HERMODT_RIBBONE,
                            HERMODT_SPINE,
                            HERMODT_ARMBONE,
                            HERMODT_THIGHBONE,
                        ],
                    );
                }
            }
            STENOA_GORGON_QUEEN => {
                if ctx.has_quest_items(&[MANAKIA_TOTEM]) {
                    next_bone(ctx, &[HERMODT_SKULL]);
                }
            }
            TAMLIN_ORC | TAMLIN_ORC_ARCHER => {
                if ctx.has_quest_items(&[VENDETTA_TOTEM])
                    && !ctx.is_cond(4)
                    && ctx.roll_bool()
                    && ctx.quest_items_count(TAMLIN_ORC_HEAD) < 13
                {
                    ctx.give_items(TAMLIN_ORC_HEAD, 1);
                    if ctx.quest_items_count(TAMLIN_ORC_HEAD) >= 13 {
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
