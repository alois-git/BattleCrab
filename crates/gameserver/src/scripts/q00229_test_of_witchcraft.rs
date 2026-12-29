//! Quest 229: Test of Witchcraft.
//!
//! All players share Evert's Zeruel and the Sword of Binding.

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_39, killer_is_in_range};

// NPCs
const LARA: i32 = 30063;
const ALEXANDRIA: i32 = 30098;
const IKER: i32 = 30110;
const VADIN: i32 = 30188;
const NESTLE: i32 = 30314;
const SIR_KLAUS_VASPER: i32 = 30417;
const LEOPOLD: i32 = 30435;
const KAIRA: i32 = 30476;
const ORIM: i32 = 30630;
const RODERIK: i32 = 30631;
const ENDRIGO: i32 = 30632;
const EVERT: i32 = 30633;
// Monsters
const DIRE_WYRM: i32 = 20557;
const ENCHANTED_STONE_GOLEM: i32 = 20565;
const LETO_LIZARDMAN: i32 = 20577;
const LETO_LIZARDMAN_ARCHER: i32 = 20578;
const LETO_LIZARDMAN_SOLDIER: i32 = 20579;
const LETO_LIZARDMAN_WARRIOR: i32 = 20580;
const LETO_LIZARDMAN_SHAMAN: i32 = 20581;
const LETO_LIZARDMAN_OVERLORD: i32 = 20582;
const TAMLIN_ORC: i32 = 20601;
const TAMLIN_ORC_ARCHER: i32 = 20602;
const NAMELESS_REVENANT: i32 = 27099;
const SKELETAL_MERCENARY: i32 = 27100;
const DREVANUL_PRINCE_ZERUEL: i32 = 27101;
// Items
const ORIM_DIAGRAM: i32 = 3308;
const ALEXANDRIA_BOOK: i32 = 3309;
const IKER_LIST: i32 = 3310;
const DIRE_WYRM_FANG: i32 = 3311;
const LETO_LIZARDMAN_CHARM: i32 = 3312;
const EN_GOLEM_HEARTSTONE: i32 = 3313;
const LARA_MEMO: i32 = 3314;
const NESTLE_MEMO: i32 = 3315;
const LEOPOLD_JOURNAL: i32 = 3316;
const AKLANTOTH_GEM_1: i32 = 3317;
const AKLANTOTH_GEM_2: i32 = 3318;
const AKLANTOTH_GEM_3: i32 = 3319;
const AKLANTOTH_GEM_4: i32 = 3320;
const AKLANTOTH_GEM_5: i32 = 3321;
const AKLANTOTH_GEM_6: i32 = 3322;
const BRIMSTONE_1: i32 = 3323;
const ORIM_INSTRUCTIONS: i32 = 3324;
const ORIM_LETTER_1: i32 = 3325;
const ORIM_LETTER_2: i32 = 3326;
const SIR_VASPER_LETTER: i32 = 3327;
const VADIN_CRUCIFIX: i32 = 3328;
const TAMLIN_ORC_AMULET: i32 = 3329;
const VADIN_SANCTIONS: i32 = 3330;
const IKER_AMULET: i32 = 3331;
const SOULTRAP_CRYSTAL: i32 = 3332;
const PURGATORY_KEY: i32 = 3333;
const ZERUEL_BIND_CRYSTAL: i32 = 3334;
const BRIMSTONE_2: i32 = 3335;
const SWORD_OF_BINDING: i32 = 3029;
// Rewards
const MARK_OF_WITCHCRAFT: i32 = 3307;
// PlayerClass ordinals
const KNIGHT: i32 = 4;
const WIZARD: i32 = 11;
const PALUS_KNIGHT: i32 = 32;

pub struct Q00229TestOfWitchcraft {
    /// The object id of the Zeruel that Evert called, 0 for none.
    evert_zeruel: AtomicI32,
    sword_of_binding: AtomicBool,
}

impl Q00229TestOfWitchcraft {
    pub fn new() -> Self {
        Self {
            evert_zeruel: AtomicI32::new(0),
            sword_of_binding: AtomicBool::new(false),
        }
    }

    fn spawn_evert_zeruel(&self, ctx: &mut QuestCtx) {
        ctx.spawn_unless_alive(
            &self.evert_zeruel,
            DREVANUL_PRINCE_ZERUEL,
            (13395, 169807, -3708),
            299_000,
        );
    }
}

impl Default for Q00229TestOfWitchcraft {
    fn default() -> Self {
        Self::new()
    }
}

/// Gives one item of Iker's list, up to 20. The chance is out of 10.
fn iker_drop(ctx: &mut QuestCtx, chance: i32, item: i32) {
    if ctx.has_quest_items(&[IKER_LIST])
        && (chance >= 10 || ctx.roll(10) < chance)
        && ctx.quest_items_count(item) < 20
    {
        ctx.give_items(item, 1);
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

impl QuestScript for Q00229TestOfWitchcraft {
    fn id(&self) -> i32 {
        229
    }
    fn name(&self) -> &'static str {
        "Q00229_TestOfWitchcraft"
    }
    fn description(&self) -> &'static str {
        "Test of Witchcraft"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00229_TestOfWitchcraft"
    }
    fn start_npcs(&self) -> &[i32] {
        &[ORIM]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[
            LARA,
            ALEXANDRIA,
            IKER,
            VADIN,
            NESTLE,
            SIR_KLAUS_VASPER,
            LEOPOLD,
            KAIRA,
            ORIM,
            RODERIK,
            ENDRIGO,
            EVERT,
        ]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[
            NAMELESS_REVENANT,
            SKELETAL_MERCENARY,
            DREVANUL_PRINCE_ZERUEL,
        ]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            DIRE_WYRM,
            ENCHANTED_STONE_GOLEM,
            LETO_LIZARDMAN,
            LETO_LIZARDMAN_ARCHER,
            LETO_LIZARDMAN_SOLDIER,
            LETO_LIZARDMAN_WARRIOR,
            LETO_LIZARDMAN_SHAMAN,
            LETO_LIZARDMAN_OVERLORD,
            TAMLIN_ORC,
            TAMLIN_ORC_ARCHER,
            NAMELESS_REVENANT,
            SKELETAL_MERCENARY,
            DREVANUL_PRINCE_ZERUEL,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            ORIM_DIAGRAM,
            ALEXANDRIA_BOOK,
            IKER_LIST,
            DIRE_WYRM_FANG,
            LETO_LIZARDMAN_CHARM,
            EN_GOLEM_HEARTSTONE,
            LARA_MEMO,
            NESTLE_MEMO,
            LEOPOLD_JOURNAL,
            AKLANTOTH_GEM_1,
            AKLANTOTH_GEM_2,
            AKLANTOTH_GEM_3,
            AKLANTOTH_GEM_4,
            AKLANTOTH_GEM_5,
            AKLANTOTH_GEM_6,
            BRIMSTONE_1,
            ORIM_INSTRUCTIONS,
            ORIM_LETTER_1,
            ORIM_LETTER_2,
            SIR_VASPER_LETTER,
            VADIN_CRUCIFIX,
            TAMLIN_ORC_AMULET,
            VADIN_SANCTIONS,
            IKER_AMULET,
            SOULTRAP_CRYSTAL,
            PURGATORY_KEY,
            ZERUEL_BIND_CRYSTAL,
            BRIMSTONE_2,
            SWORD_OF_BINDING,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30630-08.htm" => {
                if ctx.is_created() && ctx.player_level() >= 39 {
                    ctx.start_quest();
                    if give_diamonds_of_level_39(ctx) {
                        htmltext = "30630-08a.htm".into();
                    }
                    ctx.give_items(ORIM_DIAGRAM, 1);
                }
            }
            "30630-14.htm" => {
                if ctx.is_cond(3)
                    && ctx.has_quest_items(&[
                        AKLANTOTH_GEM_1,
                        AKLANTOTH_GEM_2,
                        AKLANTOTH_GEM_3,
                        AKLANTOTH_GEM_4,
                        AKLANTOTH_GEM_5,
                        AKLANTOTH_GEM_6,
                        ALEXANDRIA_BOOK,
                    ])
                {
                    ctx.set_cond(4, true);
                    ctx.unset("gem456");
                    for id in [
                        AKLANTOTH_GEM_1,
                        AKLANTOTH_GEM_2,
                        AKLANTOTH_GEM_3,
                        AKLANTOTH_GEM_4,
                        AKLANTOTH_GEM_5,
                        AKLANTOTH_GEM_6,
                        ALEXANDRIA_BOOK,
                    ] {
                        ctx.take_items(id, -1);
                    }
                    ctx.give_items(BRIMSTONE_1, 1);
                    ctx.add_spawn(
                        DREVANUL_PRINCE_ZERUEL,
                        70381,
                        109638,
                        -3726,
                        0,
                        false,
                        120_000,
                    );
                }
            }
            "30630-16.htm" => {
                if (ctx.is_cond(4) || ctx.is_cond(5)) && ctx.has_quest_items(&[BRIMSTONE_1]) {
                    ctx.set_cond(6, true);
                    ctx.take_items(BRIMSTONE_1, -1);
                    ctx.give_items(ORIM_INSTRUCTIONS, 1);
                    ctx.give_items(ORIM_LETTER_1, 1);
                    ctx.give_items(ORIM_LETTER_2, 1);
                }
            }
            "30630-22.htm" => {
                if ctx.is_started()
                    && ctx.has_quest_items(&[
                        IKER_AMULET,
                        ORIM_INSTRUCTIONS,
                        PURGATORY_KEY,
                        SWORD_OF_BINDING,
                        ZERUEL_BIND_CRYSTAL,
                    ])
                {
                    ctx.take_items(IKER_AMULET, -1);
                    ctx.take_items(ORIM_INSTRUCTIONS, -1);
                    ctx.take_items(PURGATORY_KEY, -1);
                    ctx.take_items(SWORD_OF_BINDING, 1);
                    ctx.take_items(ZERUEL_BIND_CRYSTAL, -1);
                    ctx.give_items(MARK_OF_WITCHCRAFT, 1);
                    ctx.add_exp_and_sp(139796, 40000);
                    let player = ctx.player;
                    ctx.broadcast_social_action(player, 3);
                    ctx.exit_quest(false, true);
                }
            }
            "30098-03.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[ORIM_DIAGRAM]) {
                    ctx.set_cond(2, true);
                    ctx.set_var("gem456", "1");
                    ctx.take_items(ORIM_DIAGRAM, -1);
                    ctx.give_items(ALEXANDRIA_BOOK, 1);
                }
            }
            "30110-03.htm" => {
                if ctx.is_started() && !ctx.has_quest_items(&[IKER_LIST]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(IKER_LIST, 1);
                }
            }
            // The next two pages check nothing.
            "30110-08.htm" => {
                ctx.take_items(ORIM_LETTER_2, -1);
                ctx.give_items(IKER_AMULET, 1);
                ctx.give_items(SOULTRAP_CRYSTAL, 1);
                if ctx.has_quest_items(&[SWORD_OF_BINDING]) {
                    ctx.set_cond(7, true);
                } else {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
            "30476-02.htm" => {
                ctx.give_items(AKLANTOTH_GEM_2, 1);
                if ctx.has_quest_items(&[AKLANTOTH_GEM_1, AKLANTOTH_GEM_3])
                    && ctx.get_int("gem456") == 6
                {
                    ctx.set_cond(3, true);
                } else {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
            "30063-02.htm" => {
                if ctx.is_started() && !ctx.has_quest_items(&[LARA_MEMO]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(LARA_MEMO, 1);
                }
            }
            "30314-02.htm" => {
                if ctx.is_started() && !ctx.has_quest_items(&[NESTLE_MEMO]) {
                    ctx.set_var("gem456", "2");
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(NESTLE_MEMO, 1);
                }
            }
            "30435-02.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[NESTLE_MEMO]) {
                    ctx.set_var("gem456", "3");
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.take_items(NESTLE_MEMO, -1);
                    ctx.give_items(LEOPOLD_JOURNAL, 1);
                }
            }
            "30417-03.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[ORIM_LETTER_1]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.take_items(ORIM_LETTER_1, -1);
                    ctx.give_items(SIR_VASPER_LETTER, 1);
                }
            }
            "30633-02.htm" => {
                if (ctx.is_cond(7) || ctx.is_cond(8)) && !ctx.has_quest_items(&[BRIMSTONE_2]) {
                    ctx.set_cond(9, true);
                    ctx.give_items(BRIMSTONE_2, 1);
                    self.spawn_evert_zeruel(ctx);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        if name == "zeruel_despawn" {
            let npc = ctx.npc;
            ctx.abort_attack_of(npc);
            ctx.delete_npc_oid(npc);
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                let class_id = ctx.player_class_id();
                htmltext =
                    if class_id != KNIGHT && class_id != WIZARD && class_id != PALUS_KNIGHT {
                        "30630-01.htm"
                    } else if ctx.player_level() < 39 {
                        "30630-02.htm"
                    } else if class_id == WIZARD {
                        "30630-03.htm"
                    } else {
                        "30630-05.htm"
                    }
                    .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                let gem456 = ctx.get_int("gem456");
                match ctx.npc_id {
                    ORIM => {
                        if cond == 1 {
                            htmltext = "30630-09.htm".into();
                        } else if cond == 2 {
                            htmltext = "30630-10.htm".into();
                        } else if cond == 3 {
                            htmltext = "30630-11.htm".into();
                        } else if cond == 4 || cond == 5 {
                            htmltext = "30630-15.htm".into();
                        } else if cond == 6 {
                            htmltext = "30630-17.htm".into();
                        } else if cond == 7 {
                            htmltext = "30630-18.htm".into();
                            ctx.set_cond(8, true);
                        } else if cond == 8 || cond == 9 {
                            htmltext = "30630-18.htm".into();
                        } else if cond == 10 {
                            htmltext = "30630-19.htm".into();
                        }
                    }
                    ALEXANDRIA => {
                        htmltext = if cond == 1 {
                            "30098-01.htm"
                        } else if cond == 2 {
                            "30098-04.htm"
                        } else {
                            "30098-05.htm"
                        }
                        .into();
                    }
                    KAIRA => {
                        if ctx.has_quest_items(&[AKLANTOTH_GEM_2]) {
                            htmltext = "30476-03.htm".into();
                        } else if cond == 2 {
                            htmltext = "30476-01.htm".into();
                        } else if cond > 3 {
                            htmltext = "30476-04.htm".into();
                        }
                    }
                    IKER => {
                        if ctx.has_quest_items(&[AKLANTOTH_GEM_1]) {
                            htmltext = "30110-06.htm".into();
                        } else if ctx.has_quest_items(&[IKER_LIST]) {
                            if ctx.quest_items_count_sum(&[
                                DIRE_WYRM_FANG,
                                LETO_LIZARDMAN_CHARM,
                                EN_GOLEM_HEARTSTONE,
                            ]) < 60
                            {
                                htmltext = "30110-04.htm".into();
                            } else {
                                htmltext = "30110-05.htm".into();
                                ctx.take_items(IKER_LIST, -1);
                                ctx.take_items(DIRE_WYRM_FANG, -1);
                                ctx.take_items(EN_GOLEM_HEARTSTONE, -1);
                                ctx.take_items(LETO_LIZARDMAN_CHARM, -1);
                                ctx.give_items(AKLANTOTH_GEM_1, 1);
                                if ctx.has_quest_items(&[AKLANTOTH_GEM_2, AKLANTOTH_GEM_3])
                                    && gem456 == 6
                                {
                                    ctx.set_cond(3, true);
                                } else {
                                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                                }
                            }
                        } else if cond == 2 {
                            htmltext = "30110-01.htm".into();
                        } else if cond == 6 && !ctx.has_quest_items(&[SOULTRAP_CRYSTAL]) {
                            htmltext = "30110-07.htm".into();
                        } else if (6..10).contains(&cond) {
                            htmltext = "30110-09.htm".into();
                        } else if cond == 10 {
                            htmltext = "30110-10.htm".into();
                        }
                    }
                    LARA => {
                        if ctx.has_quest_items(&[AKLANTOTH_GEM_3]) {
                            htmltext = "30063-04.htm".into();
                        } else if ctx.has_quest_items(&[LARA_MEMO]) {
                            htmltext = "30063-03.htm".into();
                        } else if cond == 2 {
                            htmltext = "30063-01.htm".into();
                        } else if cond > 2 {
                            htmltext = "30063-05.htm".into();
                        }
                    }
                    RODERIK | ENDRIGO => {
                        if ctx.has_at_least_one_quest_item(&[LARA_MEMO, AKLANTOTH_GEM_3]) {
                            htmltext = format!("{}-01.htm", ctx.npc_id);
                        }
                    }
                    NESTLE => {
                        if gem456 == 1 {
                            htmltext = "30314-01.htm".into();
                        } else if gem456 == 2 {
                            htmltext = "30314-03.htm".into();
                        } else if gem456 > 2 {
                            htmltext = "30314-04.htm".into();
                        }
                    }
                    LEOPOLD => {
                        if gem456 == 2 {
                            htmltext = "30435-01.htm".into();
                        } else if gem456 > 2 && gem456 < 6 {
                            htmltext = "30435-03.htm".into();
                        } else if gem456 == 6 {
                            htmltext = "30435-04.htm".into();
                        } else if cond > 3 {
                            htmltext = "30435-05.htm".into();
                        }
                    }
                    SIR_KLAUS_VASPER => {
                        if ctx.has_at_least_one_quest_item(&[SIR_VASPER_LETTER, VADIN_CRUCIFIX]) {
                            htmltext = "30417-04.htm".into();
                        } else if ctx.has_quest_items(&[VADIN_SANCTIONS]) {
                            htmltext = "30417-05.htm".into();
                            ctx.take_items(VADIN_SANCTIONS, -1);
                            ctx.give_items(SWORD_OF_BINDING, 1);
                            if ctx.has_quest_items(&[SOULTRAP_CRYSTAL]) {
                                ctx.set_cond(7, true);
                            } else {
                                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                            }
                        } else if cond == 6 {
                            htmltext = "30417-01.htm".into();
                        } else if cond > 6 {
                            htmltext = "30417-06.htm".into();
                        }
                    }
                    VADIN => {
                        if ctx.has_quest_items(&[SIR_VASPER_LETTER]) {
                            htmltext = "30188-01.htm".into();
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                            ctx.take_items(SIR_VASPER_LETTER, -1);
                            ctx.give_items(VADIN_CRUCIFIX, 1);
                        } else if ctx.has_quest_items(&[VADIN_CRUCIFIX]) {
                            if ctx.quest_items_count(TAMLIN_ORC_AMULET) < 20 {
                                htmltext = "30188-02.htm".into();
                            } else {
                                htmltext = "30188-03.htm".into();
                                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                                ctx.take_items(TAMLIN_ORC_AMULET, -1);
                                ctx.take_items(VADIN_CRUCIFIX, -1);
                                ctx.give_items(VADIN_SANCTIONS, 1);
                            }
                        } else if ctx.has_quest_items(&[VADIN_SANCTIONS]) {
                            htmltext = "30188-04.htm".into();
                        } else if cond > 6 {
                            htmltext = "30188-05.htm".into();
                        }
                    }
                    EVERT => {
                        if cond == 7 || cond == 8 {
                            htmltext = "30633-01.htm".into();
                        } else if cond == 9 {
                            htmltext = "30633-02.htm".into();
                            self.spawn_evert_zeruel(ctx);
                        } else if cond == 10 {
                            htmltext = "30633-03.htm".into();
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
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        match ctx.npc_id {
            NAMELESS_REVENANT => {
                if ctx.has_quest_items(&[LARA_MEMO]) && ctx.npc_script_value() != 1 {
                    ctx.set_npc_script_value(1);
                    ctx.npc_say_text(
                        "I absolutely cannot give it to you! It is my precious jewel!",
                    );
                }
            }
            SKELETAL_MERCENARY => {
                let gem456 = ctx.get_int("gem456");
                if gem456 > 2 && gem456 < 6 && ctx.npc_script_value() != 1 {
                    ctx.set_npc_script_value(1);
                    ctx.npc_say_text(
                        "I absolutely cannot give it to you! It is my precious jewel!",
                    );
                }
            }
            DREVANUL_PRINCE_ZERUEL => {
                if ctx.is_cond(4) && ctx.npc_script_value() != 1 {
                    ctx.set_cond(5, true);
                    ctx.set_npc_script_value(1);
                    ctx.npc_say_text("I'll take your lives later!!");
                    let npc = ctx.npc;
                    ctx.start_script_timer("zeruel_despawn", 1000, npc, 0, false);
                } else if ctx.is_cond(9) && ctx.npc == self.evert_zeruel.load(Ordering::Relaxed) {
                    if ctx.equipped_weapon_id() == SWORD_OF_BINDING {
                        self.sword_of_binding.store(true, Ordering::Relaxed);
                        if ctx.npc_script_value() != 1 {
                            ctx.set_npc_script_value(1);
                            ctx.npc_say_text("That sword is really...!");
                        }
                    } else {
                        self.sword_of_binding.store(false, Ordering::Relaxed);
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
            DIRE_WYRM => iker_drop(ctx, 10, DIRE_WYRM_FANG),
            ENCHANTED_STONE_GOLEM => iker_drop(ctx, 10, EN_GOLEM_HEARTSTONE),
            LETO_LIZARDMAN | LETO_LIZARDMAN_ARCHER => iker_drop(ctx, 5, LETO_LIZARDMAN_CHARM),
            LETO_LIZARDMAN_SOLDIER | LETO_LIZARDMAN_WARRIOR => {
                iker_drop(ctx, 6, LETO_LIZARDMAN_CHARM)
            }
            LETO_LIZARDMAN_SHAMAN | LETO_LIZARDMAN_OVERLORD => {
                iker_drop(ctx, 7, LETO_LIZARDMAN_CHARM)
            }
            NAMELESS_REVENANT => {
                if ctx.has_quest_items(&[LARA_MEMO]) {
                    ctx.take_items(LARA_MEMO, -1);
                    ctx.give_items(AKLANTOTH_GEM_3, 1);
                    if ctx.has_quest_items(&[AKLANTOTH_GEM_1, AKLANTOTH_GEM_2])
                        && ctx.get_int("gem456") == 6
                    {
                        ctx.set_cond(3, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            SKELETAL_MERCENARY => {
                let gem456 = ctx.get_int("gem456");
                if gem456 == 3 {
                    ctx.set_var("gem456", "4");
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(AKLANTOTH_GEM_4, 1);
                } else if gem456 == 4 {
                    ctx.set_var("gem456", "5");
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(AKLANTOTH_GEM_5, 1);
                } else if gem456 == 5 {
                    ctx.set_var("gem456", "6");
                    ctx.take_items(LEOPOLD_JOURNAL, -1);
                    ctx.give_items(AKLANTOTH_GEM_6, 1);
                    if ctx.has_quest_items(&[AKLANTOTH_GEM_1, AKLANTOTH_GEM_2, AKLANTOTH_GEM_3]) {
                        ctx.set_cond(3, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            TAMLIN_ORC | TAMLIN_ORC_ARCHER => {
                if ctx.has_quest_items(&[VADIN_CRUCIFIX])
                    && ctx.roll(10) < 5
                    && ctx.quest_items_count(TAMLIN_ORC_AMULET) < 20
                {
                    ctx.give_items(TAMLIN_ORC_AMULET, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
            DREVANUL_PRINCE_ZERUEL => {
                if ctx.is_cond(9)
                    && ctx.npc == self.evert_zeruel.load(Ordering::Relaxed)
                    && self.sword_of_binding.load(Ordering::Relaxed)
                {
                    ctx.set_cond(10, false);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.take_items(BRIMSTONE_2, -1);
                    ctx.take_items(SOULTRAP_CRYSTAL, -1);
                    ctx.give_items(PURGATORY_KEY, 1);
                    ctx.give_items(ZERUEL_BIND_CRYSTAL, 1);
                    ctx.npc_say_text("No! I haven't completely finished the command for destruction and slaughter yet!!!");
                }
            }
            _ => {}
        }
    }
}
