//! Quest 232: Test of the Lord.
//!
//! There is one first orc for all players.

use std::sync::atomic::AtomicI32;

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_39, killer_is_in_range};

// NPCs
const SOMAK: i32 = 30510;
const MANAKIA: i32 = 30515;
const JAKAL: i32 = 30558;
const SUMARI: i32 = 30564;
const KAKAI: i32 = 30565;
const VARKEES: i32 = 30566;
const TANTUS: i32 = 30567;
const HATOS: i32 = 30568;
const TAKUNA: i32 = 30641;
const CHIANTA: i32 = 30642;
const FIRST_ORC: i32 = 30643;
const ANCESTOR_MARTANKUS: i32 = 30649;
// Items
const ORDEAL_NECKLACE: i32 = 3391;
const VARKEES_CHARM: i32 = 3392;
const TANTUS_CHARM: i32 = 3393;
const HATOS_CHARM: i32 = 3394;
const TAKUNA_CHARM: i32 = 3395;
const CHIANTA_CHARM: i32 = 3396;
const MANAKIAS_ORDERS: i32 = 3397;
const BREKA_ORC_FANG: i32 = 3398;
const MANAKIAS_AMULET: i32 = 3399;
const HUGE_ORC_FANG: i32 = 3400;
const SUMARIS_LETTER: i32 = 3401;
const URUTU_BLADE: i32 = 3402;
const TIMAK_ORC_SKULL: i32 = 3403;
const SWORD_INTO_SKULL: i32 = 3404;
const NERUGA_AXE_BLADE: i32 = 3405;
const AXE_OF_CEREMONY: i32 = 3406;
const MARSH_SPIDER_FEELER: i32 = 3407;
const MARSH_SPIDER_FEET: i32 = 3408;
const HANDIWORK_SPIDER_BROOCH: i32 = 3409;
const MONSTEREYE_CORNEA: i32 = 3410;
const MONSTEREYE_WOODCARVING: i32 = 3411;
const BEAR_FANG_NECKLACE: i32 = 3412;
const MARTANKUS_CHARM: i32 = 3413;
const RAGNA_ORC_HEAD: i32 = 3414;
const RAGNA_CHIEF_NOTICE: i32 = 3415;
const BONE_ARROW: i32 = 1341;
const IMMORTAL_FLAME: i32 = 3416;
const ADENA: i32 = 57;
// Rewards
const MARK_LORD: i32 = 3390;
// Race / PlayerClass ordinals
const ORC: i32 = 3;
const ORC_SHAMAN: i32 = 50;

/// The six tokens Kakai wants back at cond 2.
const TOKENS: [i32; 6] = [
    SWORD_INTO_SKULL,
    AXE_OF_CEREMONY,
    MONSTEREYE_WOODCARVING,
    HANDIWORK_SPIDER_BROOCH,
    ORDEAL_NECKLACE,
    HUGE_ORC_FANG,
];

pub struct Q00232TestOfTheLord {
    /// Used to avoid to spawn multiple instances.
    first_orc: AtomicI32,
}

impl Q00232TestOfTheLord {
    pub fn new() -> Self {
        Self {
            first_orc: AtomicI32::new(0),
        }
    }
}

impl Default for Q00232TestOfTheLord {
    fn default() -> Self {
        Self::new()
    }
}

/// A token earned: cond 2 once the other five are in hand.
fn token(ctx: &mut QuestCtx, item: i32) {
    ctx.give_items(item, 1);
    let others: Vec<i32> = TOKENS.into_iter().filter(|&t| t != item).collect();
    if ctx.has_quest_items(&others) {
        ctx.set_cond(2, true);
    } else {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

/// A charm handed out once by its giver.
fn charm(ctx: &mut QuestCtx, item: i32) {
    if ctx.is_started() && !ctx.has_quest_items(&[item]) {
        ctx.give_items(item, 1);
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

/// Gives one item, up to `cap`, to a player who holds `needed`. The chance is out of 100.
fn loot(ctx: &mut QuestCtx, needed: i32, chance: i32, item: i32, cap: i64) {
    if ctx.has_quest_items(&[needed])
        && (chance >= 100 || ctx.roll(100) < chance)
        && ctx.quest_items_count(item) < cap
    {
        ctx.give_items(item, 1);
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

impl Q00232TestOfTheLord {
    fn spawn_first_orc(&self, ctx: &mut QuestCtx) {
        ctx.spawn_unless_alive(&self.first_orc, FIRST_ORC, (21036, -107690, -3038), 200_000);
    }
}

impl QuestScript for Q00232TestOfTheLord {
    fn id(&self) -> i32 {
        232
    }
    fn name(&self) -> &'static str {
        "Q00232_TestOfTheLord"
    }
    fn description(&self) -> &'static str {
        "Test of the Lord"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00232_TestOfTheLord"
    }
    fn start_npcs(&self) -> &[i32] {
        &[KAKAI]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[
            KAKAI,
            CHIANTA,
            HATOS,
            SOMAK,
            SUMARI,
            TAKUNA,
            TANTUS,
            JAKAL,
            VARKEES,
            MANAKIA,
            ANCESTOR_MARTANKUS,
            FIRST_ORC,
        ]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            20233, 20269, 20270, 20564, 20583, 20584, 20585, 20586, 20587, 20588, 20778, 20779,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            ORDEAL_NECKLACE,
            VARKEES_CHARM,
            TANTUS_CHARM,
            HATOS_CHARM,
            TAKUNA_CHARM,
            CHIANTA_CHARM,
            MANAKIAS_ORDERS,
            BREKA_ORC_FANG,
            MANAKIAS_AMULET,
            HUGE_ORC_FANG,
            SUMARIS_LETTER,
            URUTU_BLADE,
            TIMAK_ORC_SKULL,
            SWORD_INTO_SKULL,
            NERUGA_AXE_BLADE,
            AXE_OF_CEREMONY,
            MARSH_SPIDER_FEELER,
            MARSH_SPIDER_FEET,
            HANDIWORK_SPIDER_BROOCH,
            MONSTEREYE_CORNEA,
            MONSTEREYE_WOODCARVING,
            BEAR_FANG_NECKLACE,
            MARTANKUS_CHARM,
            RAGNA_ORC_HEAD,
            RAGNA_CHIEF_NOTICE,
            IMMORTAL_FLAME,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30565-05.htm" => {
                if ctx.is_created() && ctx.player_level() >= 39 {
                    ctx.start_quest();
                    if give_diamonds_of_level_39(ctx) {
                        htmltext = "30565-05b.htm".into();
                    }
                    ctx.give_items(ORDEAL_NECKLACE, 1);
                }
            }
            "30565-08.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&TOKENS) {
                    ctx.set_cond(3, true);
                    for item in TOKENS {
                        ctx.take_items(item, -1);
                    }
                    ctx.give_items(BEAR_FANG_NECKLACE, 1);
                }
            }
            "30566-02.htm" => charm(ctx, VARKEES_CHARM),
            "30567-02.htm" => charm(ctx, TANTUS_CHARM),
            "30558-02.htm" => {
                if ctx.is_started()
                    && ctx.quest_items_count(ADENA) >= 1000
                    && !ctx.has_quest_items(&[NERUGA_AXE_BLADE])
                {
                    ctx.take_items(ADENA, 1000);
                    ctx.give_items(NERUGA_AXE_BLADE, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
            "30568-02.htm" => charm(ctx, HATOS_CHARM),
            "30641-02.htm" => charm(ctx, TAKUNA_CHARM),
            "30642-02.htm" => charm(ctx, CHIANTA_CHARM),
            "30643-02.htm" => {
                if ctx.is_cond(6) {
                    ctx.set_cond(7, true);
                    let first_orc = ctx.npc;
                    ctx.schedule_despawn(first_orc, 10_000);
                }
            }
            "30649-04.htm" => {
                if ctx.is_cond(3) && ctx.has_quest_items(&[BEAR_FANG_NECKLACE]) {
                    ctx.set_cond(4, true);
                    ctx.take_items(BEAR_FANG_NECKLACE, -1);
                    ctx.give_items(MARTANKUS_CHARM, 1);
                }
            }
            "30649-07.htm" => {
                self.spawn_first_orc(ctx);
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
                    "30565-01.htm"
                } else if ctx.player_class_id() != ORC_SHAMAN {
                    "30565-02.htm"
                } else if ctx.player_level() < 39 {
                    "30565-03.htm"
                } else {
                    "30565-04.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    VARKEES => {
                        if ctx.has_quest_items(&[HUGE_ORC_FANG]) {
                            htmltext = "30566-05.htm".into();
                        } else if ctx.has_quest_items(&[VARKEES_CHARM]) {
                            if ctx.has_quest_items(&[MANAKIAS_AMULET]) {
                                htmltext = "30566-04.htm".into();
                                ctx.take_items(VARKEES_CHARM, -1);
                                ctx.take_items(MANAKIAS_AMULET, -1);
                                token(ctx, HUGE_ORC_FANG);
                            } else {
                                htmltext = "30566-03.htm".into();
                            }
                        } else {
                            htmltext = "30566-01.htm".into();
                        }
                    }
                    MANAKIA => {
                        if ctx.has_quest_items(&[HUGE_ORC_FANG]) {
                            htmltext = "30515-05.htm".into();
                        } else if ctx.has_quest_items(&[MANAKIAS_AMULET]) {
                            htmltext = "30515-04.htm".into();
                        } else if ctx.has_quest_items(&[MANAKIAS_ORDERS]) {
                            if ctx.quest_items_count(BREKA_ORC_FANG) >= 20 {
                                htmltext = "30515-03.htm".into();
                                ctx.take_items(MANAKIAS_ORDERS, -1);
                                ctx.take_items(BREKA_ORC_FANG, -1);
                                ctx.give_items(MANAKIAS_AMULET, 1);
                                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                            } else {
                                htmltext = "30515-02.htm".into();
                            }
                        } else {
                            htmltext = "30515-01.htm".into();
                            ctx.give_items(MANAKIAS_ORDERS, 1);
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        }
                    }
                    TANTUS => {
                        if ctx.has_quest_items(&[AXE_OF_CEREMONY]) {
                            htmltext = "30567-05.htm".into();
                        } else if ctx.has_quest_items(&[TANTUS_CHARM]) {
                            if ctx.quest_items_count(BONE_ARROW) >= 1000
                                && ctx.has_quest_items(&[NERUGA_AXE_BLADE])
                            {
                                htmltext = "30567-04.htm".into();
                                ctx.take_items(BONE_ARROW, 1000);
                                ctx.take_items(NERUGA_AXE_BLADE, -1);
                                ctx.take_items(TANTUS_CHARM, -1);
                                token(ctx, AXE_OF_CEREMONY);
                            } else {
                                htmltext = "30567-03.htm".into();
                            }
                        } else {
                            htmltext = "30567-01.htm".into();
                        }
                    }
                    JAKAL => {
                        if ctx.has_quest_items(&[AXE_OF_CEREMONY]) {
                            htmltext = "30558-05.htm".into();
                        } else if ctx.has_quest_items(&[NERUGA_AXE_BLADE]) {
                            htmltext = "30558-04.htm".into();
                        } else if ctx.has_quest_items(&[TANTUS_CHARM]) {
                            htmltext = if ctx.quest_items_count(ADENA) >= 1000 {
                                "30558-01.htm"
                            } else {
                                "30558-03.htm"
                            }
                            .into();
                        }
                    }
                    HATOS => {
                        if ctx.has_quest_items(&[SWORD_INTO_SKULL]) {
                            htmltext = "30568-05.htm".into();
                        } else if ctx.has_quest_items(&[HATOS_CHARM]) {
                            if ctx.has_quest_items(&[URUTU_BLADE])
                                && ctx.quest_items_count(TIMAK_ORC_SKULL) >= 10
                            {
                                htmltext = "30568-04.htm".into();
                                ctx.take_items(HATOS_CHARM, -1);
                                ctx.take_items(URUTU_BLADE, -1);
                                ctx.take_items(TIMAK_ORC_SKULL, -1);
                                token(ctx, SWORD_INTO_SKULL);
                            } else {
                                htmltext = "30568-03.htm".into();
                            }
                        } else {
                            htmltext = "30568-01.htm".into();
                        }
                    }
                    SUMARI => {
                        if ctx.has_quest_items(&[URUTU_BLADE]) {
                            htmltext = "30564-03.htm".into();
                        } else if ctx.has_quest_items(&[SUMARIS_LETTER]) {
                            htmltext = "30564-02.htm".into();
                        } else if ctx.has_quest_items(&[HATOS_CHARM]) {
                            htmltext = "30564-01.htm".into();
                            ctx.give_items(SUMARIS_LETTER, 1);
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        }
                    }
                    SOMAK => {
                        if ctx.has_quest_items(&[SWORD_INTO_SKULL]) {
                            htmltext = "30510-03.htm".into();
                        } else if ctx.has_quest_items(&[URUTU_BLADE]) {
                            htmltext = "30510-02.htm".into();
                        } else if ctx.has_quest_items(&[SUMARIS_LETTER]) {
                            htmltext = "30510-01.htm".into();
                            ctx.take_items(SUMARIS_LETTER, -1);
                            ctx.give_items(URUTU_BLADE, 1);
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        }
                    }
                    TAKUNA => {
                        if ctx.has_quest_items(&[HANDIWORK_SPIDER_BROOCH]) {
                            htmltext = "30641-05.htm".into();
                        } else if ctx.has_quest_items(&[TAKUNA_CHARM]) {
                            if ctx.quest_items_count(MARSH_SPIDER_FEELER) >= 10
                                && ctx.quest_items_count(MARSH_SPIDER_FEET) >= 10
                            {
                                htmltext = "30641-04.htm".into();
                                ctx.take_items(MARSH_SPIDER_FEELER, -1);
                                ctx.take_items(MARSH_SPIDER_FEET, -1);
                                ctx.take_items(TAKUNA_CHARM, -1);
                                token(ctx, HANDIWORK_SPIDER_BROOCH);
                            } else {
                                htmltext = "30641-03.htm".into();
                            }
                        } else {
                            htmltext = "30641-01.htm".into();
                        }
                    }
                    CHIANTA => {
                        if ctx.has_quest_items(&[MONSTEREYE_WOODCARVING]) {
                            htmltext = "30642-05.htm".into();
                        } else if ctx.has_quest_items(&[CHIANTA_CHARM]) {
                            if ctx.quest_items_count(MONSTEREYE_CORNEA) >= 20 {
                                htmltext = "30642-04.htm".into();
                                ctx.take_items(MONSTEREYE_CORNEA, -1);
                                ctx.take_items(CHIANTA_CHARM, -1);
                                token(ctx, MONSTEREYE_WOODCARVING);
                            } else {
                                htmltext = "30642-03.htm".into();
                            }
                        } else {
                            htmltext = "30642-01.htm".into();
                        }
                    }
                    KAKAI => {
                        if cond == 1 {
                            htmltext = "30565-06.htm".into();
                        } else if cond == 2 {
                            htmltext = "30565-07.htm".into();
                        } else if cond == 3 {
                            htmltext = "30565-09.htm".into();
                        } else if cond > 3 && !ctx.has_quest_items(&[IMMORTAL_FLAME]) {
                            htmltext = "30565-10.htm".into();
                        } else if cond == 6 || cond == 7 {
                            htmltext = "30565-11.htm".into();
                            ctx.take_items(IMMORTAL_FLAME, -1);
                            ctx.give_items(MARK_LORD, 1);
                            ctx.add_exp_and_sp(92955, 16250);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(false, true);
                        }
                    }
                    ANCESTOR_MARTANKUS => {
                        if cond == 3 {
                            htmltext = "30649-01.htm".into();
                        } else if cond == 4 {
                            htmltext = "30649-05.htm".into();
                        } else if cond == 5 {
                            htmltext = "30649-06.htm".into();
                            ctx.set_cond(6, true);
                            ctx.take_items(MARTANKUS_CHARM, -1);
                            ctx.take_items(RAGNA_ORC_HEAD, -1);
                            ctx.take_items(RAGNA_CHIEF_NOTICE, -1);
                            ctx.give_items(IMMORTAL_FLAME, 1);
                        } else if cond == 6 {
                            htmltext = "30649-07.htm".into();
                            self.spawn_first_orc(ctx);
                        } else if cond == 7 {
                            htmltext = "30649-08.htm".into();
                        }
                    }
                    FIRST_ORC => {
                        if cond == 6 {
                            htmltext = "30643-01.htm".into();
                        } else if cond == 7 {
                            htmltext = "30643-03.htm".into();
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
            20564 => loot(ctx, CHIANTA_CHARM, 100, MONSTEREYE_CORNEA, 20),
            20583..=20585 => loot(ctx, HATOS_CHARM, 71, TIMAK_ORC_SKULL, 10),
            20586 => loot(ctx, HATOS_CHARM, 81, TIMAK_ORC_SKULL, 10),
            20587 | 20588 => loot(ctx, HATOS_CHARM, 100, TIMAK_ORC_SKULL, 10),
            20233 => {
                let has_all_feelers = ctx.quest_items_count(MARSH_SPIDER_FEELER) >= 10;
                let part = if has_all_feelers {
                    MARSH_SPIDER_FEET
                } else {
                    MARSH_SPIDER_FEELER
                };
                loot(ctx, TAKUNA_CHARM, 100, part, 10);
            }
            20269 => loot(ctx, MANAKIAS_ORDERS, 41, BREKA_ORC_FANG, 20),
            20270 => loot(ctx, MANAKIAS_ORDERS, 51, BREKA_ORC_FANG, 20),
            20778 | 20779 => {
                if ctx.has_quest_items(&[MARTANKUS_CHARM]) {
                    if !ctx.has_quest_items(&[RAGNA_CHIEF_NOTICE]) {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                        ctx.give_items(RAGNA_CHIEF_NOTICE, 1);
                    } else if !ctx.has_quest_items(&[RAGNA_ORC_HEAD]) {
                        ctx.set_cond(5, true);
                        ctx.give_items(RAGNA_ORC_HEAD, 1);
                    }
                }
            }
            _ => {}
        }
    }
}
