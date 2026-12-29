//! Quest 221: Testimony of Prosperity.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_37, killer_is_in_range};

// NPCs
const WILFORD: i32 = 30005;
const PARMAN: i32 = 30104;
const LILITH: i32 = 30368;
const BRIGHT: i32 = 30466;
const SHARI: i32 = 30517;
const MION: i32 = 30519;
const LOCKIRIN: i32 = 30531;
const SPIRON: i32 = 30532;
const BALANKI: i32 = 30533;
const KEEF: i32 = 30534;
const FILAUR: i32 = 30535;
const ARIN: i32 = 30536;
const MARYSE_REDBONNET: i32 = 30553;
const BOLTER: i32 = 30554;
const TOROCCO: i32 = 30555;
const TOMA: i32 = 30556;
const PIOTUR: i32 = 30597;
const EMILY: i32 = 30620;
const NIKOLA: i32 = 30621;
const BOX_OF_TITAN: i32 = 30622;
// Monsters
const MANDRAGORA_SPROUT_1: i32 = 20223;
const MANDRAGORA_SPROUT_2: i32 = 20154;
const MANDRAGORA_SAPLING: i32 = 20155;
const MANDRAGORA_BLOSSOM: i32 = 20156;
const MARSH_STAKATO: i32 = 20157;
const GIANT_CRIMSON_ANT: i32 = 20228;
const MARSH_STAKATO_WORKER: i32 = 20230;
const TOAD_LORD: i32 = 20231;
const MARSH_STAKATO_SOLDIER: i32 = 20232;
const MARSH_SPIDER: i32 = 20233;
const MARSH_STAKATO_DRONE: i32 = 20234;
// Items
const ADENA: i32 = 57;
const ANIMAL_SKIN: i32 = 1867;
const RECIPE_TITAN_KEY: i32 = 3023;
const KEY_OF_TITAN: i32 = 3030;
const RING_OF_TESTIMONY_1: i32 = 3239;
const RING_OF_TESTIMONY_2: i32 = 3240;
const OLD_ACCOUNT_BOOK: i32 = 3241;
const BLESSED_SEED: i32 = 3242;
const EMILY_RECIPE: i32 = 3243;
const LILITH_ELVEN_WAFER: i32 = 3244;
const MAPHR_TABLET_FRAGMENT: i32 = 3245;
const COLLECTION_LICENSE: i32 = 3246;
const LOCKIRIN_NOTICE_1: i32 = 3247;
const LOCKIRIN_NOTICE_2: i32 = 3248;
const LOCKIRIN_NOTICE_3: i32 = 3249;
const LOCKIRIN_NOTICE_4: i32 = 3250;
const LOCKIRIN_NOTICE_5: i32 = 3251;
const CONTRIBUTION_OF_SHARI: i32 = 3252;
const CONTRIBUTION_OF_MION: i32 = 3253;
const CONTRIBUTION_OF_MARYSE: i32 = 3254;
const MARYSE_REQUEST: i32 = 3255;
const CONTRIBUTION_OF_TOMA: i32 = 3256;
const RECEIPT_OF_BOLTER: i32 = 3257;
const RECEIPT_OF_CONTRIBUTION_1: i32 = 3258;
const RECEIPT_OF_CONTRIBUTION_2: i32 = 3259;
const RECEIPT_OF_CONTRIBUTION_3: i32 = 3260;
const RECEIPT_OF_CONTRIBUTION_4: i32 = 3261;
const RECEIPT_OF_CONTRIBUTION_5: i32 = 3262;
const PROCURATION_OF_TOROCCO: i32 = 3263;
const BRIGHT_LIST: i32 = 3264;
const MANDRAGORA_PETAL: i32 = 3265;
const CRIMSON_MOSS: i32 = 3266;
const MANDRAGORA_BOUQUET: i32 = 3267;
const PARMAN_INSTRUCTIONS: i32 = 3268;
const PARMAN_LETTER: i32 = 3269;
const CLAY_DOUGH: i32 = 3270;
const PATTERN_OF_KEYHOLE: i32 = 3271;
const NIKOLAS_LIST: i32 = 3272;
const STAKATO_SHELL: i32 = 3273;
const TOAD_LORD_SAC: i32 = 3274;
const SPIDER_THORN: i32 = 3275;
const CRYSTAL_BROOCH: i32 = 3428;
// Rewards
const MARK_OF_PROSPERITY: i32 = 3238;
const DWARF: i32 = 4;

pub struct Q00221TestimonyOfProsperity;

/// Called when one of Parman's four proofs is handed over. With the other three, the quest
/// goes to condition 2.
fn parman_proof(ctx: &mut QuestCtx, others: &[i32]) {
    if ctx.has_quest_items(others) {
        ctx.set_cond(2, true);
    } else {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

/// Bright's list drops: below `cap`, on the roll (`chance` of 10; 10 = always).
fn bright_drop(ctx: &mut QuestCtx, item: i32, cap: i64, chance: i32) {
    if ctx.has_quest_items(&[BRIGHT_LIST])
        && ctx.quest_items_count(item) < cap
        && (chance >= 10 || ctx.roll(10) < chance)
    {
        ctx.give_items(item, 1);
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

/// Gives one item of Nikola's list, up to `cap`, with a chance out of 10. With `cap` of it
/// and `others_total` of the other two together, the quest moves to condition 8.
fn nikola_drop(
    ctx: &mut QuestCtx,
    item: i32,
    cap: i64,
    others: [i32; 2],
    others_total: i64,
    chance: i32,
) {
    if ctx.is_cond(7) && ctx.quest_items_count(item) < cap && ctx.roll(10) < chance {
        ctx.give_items(item, 1);
        if ctx.quest_items_count(item) >= cap
            && ctx.quest_items_count(others[0]) + ctx.quest_items_count(others[1]) >= others_total
        {
            ctx.set_cond(8, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

/// Lockirin's collectors (Spiron, Balanki, Filaur, Arin): the notice first,
/// then the contribution(s) for a receipt.
fn collector(
    ctx: &mut QuestCtx,
    cond: i32,
    notice: i32,
    contributions: &[i32],
    receipt: i32,
    pages: [&str; 4],
) -> Option<String> {
    if cond != 1 || !ctx.has_quest_items(&[COLLECTION_LICENSE]) {
        return None;
    }
    Some(
        if ctx.has_quest_items(&[notice]) {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            ctx.take_items(notice, -1);
            pages[0]
        } else if ctx.has_quest_items(contributions) {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            for &id in contributions {
                ctx.take_items(id, -1);
            }
            ctx.give_items(receipt, 1);
            pages[2]
        } else if ctx.has_quest_items(&[receipt]) {
            pages[3]
        } else {
            pages[1]
        }
        .into(),
    )
}

/// The contributors (Shari, Mion, Bolter, Toma): one contribution once the
/// collector's notice is read and before the receipt.
fn contributor(
    ctx: &mut QuestCtx,
    cond: i32,
    item: i32,
    notice: i32,
    receipt: i32,
    (given, again): (&str, &str),
) -> Option<String> {
    if cond != 1 || !ctx.has_quest_items(&[COLLECTION_LICENSE]) {
        return None;
    }
    if ctx.has_quest_items(&[item]) {
        Some(again.into())
    } else if !ctx.has_at_least_one_quest_item(&[notice, receipt]) {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        ctx.give_items(item, 1);
        Some(given.into())
    } else {
        None
    }
}

impl QuestScript for Q00221TestimonyOfProsperity {
    fn id(&self) -> i32 {
        221
    }
    fn name(&self) -> &'static str {
        "Q00221_TestimonyOfProsperity"
    }
    fn description(&self) -> &'static str {
        "Testimony of Prosperity"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00221_TestimonyOfProsperity"
    }
    fn start_npcs(&self) -> &[i32] {
        &[PARMAN]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[
            WILFORD,
            PARMAN,
            LILITH,
            BRIGHT,
            SHARI,
            MION,
            LOCKIRIN,
            SPIRON,
            BALANKI,
            KEEF,
            FILAUR,
            ARIN,
            MARYSE_REDBONNET,
            BOLTER,
            TOROCCO,
            TOMA,
            PIOTUR,
            EMILY,
            NIKOLA,
            BOX_OF_TITAN,
        ]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            MANDRAGORA_SPROUT_1,
            MANDRAGORA_SAPLING,
            MANDRAGORA_BLOSSOM,
            MARSH_STAKATO,
            MANDRAGORA_SPROUT_2,
            GIANT_CRIMSON_ANT,
            MARSH_STAKATO_WORKER,
            TOAD_LORD,
            MARSH_STAKATO_SOLDIER,
            MARSH_SPIDER,
            MARSH_STAKATO_DRONE,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            RING_OF_TESTIMONY_1,
            RING_OF_TESTIMONY_2,
            OLD_ACCOUNT_BOOK,
            BLESSED_SEED,
            EMILY_RECIPE,
            LILITH_ELVEN_WAFER,
            MAPHR_TABLET_FRAGMENT,
            COLLECTION_LICENSE,
            LOCKIRIN_NOTICE_1,
            LOCKIRIN_NOTICE_2,
            LOCKIRIN_NOTICE_3,
            LOCKIRIN_NOTICE_4,
            LOCKIRIN_NOTICE_5,
            CONTRIBUTION_OF_SHARI,
            CONTRIBUTION_OF_MION,
            CONTRIBUTION_OF_MARYSE,
            MARYSE_REQUEST,
            CONTRIBUTION_OF_TOMA,
            RECEIPT_OF_BOLTER,
            RECEIPT_OF_CONTRIBUTION_1,
            RECEIPT_OF_CONTRIBUTION_2,
            RECEIPT_OF_CONTRIBUTION_3,
            RECEIPT_OF_CONTRIBUTION_4,
            RECEIPT_OF_CONTRIBUTION_5,
            PROCURATION_OF_TOROCCO,
            BRIGHT_LIST,
            MANDRAGORA_PETAL,
            CRIMSON_MOSS,
            MANDRAGORA_BOUQUET,
            PARMAN_INSTRUCTIONS,
            PARMAN_LETTER,
            CLAY_DOUGH,
            PATTERN_OF_KEYHOLE,
            NIKOLAS_LIST,
            STAKATO_SHELL,
            TOAD_LORD_SAC,
            SPIDER_THORN,
            CRYSTAL_BROOCH,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30104-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= 37 {
                    ctx.start_quest();
                    if give_diamonds_of_level_37(ctx) {
                        htmltext = "30104-04e.htm".into();
                    }
                    ctx.give_items(RING_OF_TESTIMONY_1, 1);
                }
            }
            "30104-07.htm" => {
                if ctx.is_started()
                    && ctx.has_quest_items(&[
                        BLESSED_SEED,
                        EMILY_RECIPE,
                        LILITH_ELVEN_WAFER,
                        OLD_ACCOUNT_BOOK,
                        RING_OF_TESTIMONY_1,
                    ])
                {
                    ctx.take_items(BLESSED_SEED, -1);
                    ctx.take_items(EMILY_RECIPE, -1);
                    ctx.take_items(LILITH_ELVEN_WAFER, -1);
                    ctx.take_items(OLD_ACCOUNT_BOOK, -1);
                    ctx.take_items(RING_OF_TESTIMONY_1, -1);
                    if ctx.player_level() < 38 {
                        ctx.set_cond(3, true);
                        ctx.give_items(PARMAN_INSTRUCTIONS, 1);
                    } else {
                        htmltext = "30104-08.htm".into();
                        ctx.set_cond(4, true);
                        ctx.give_items(PARMAN_LETTER, 1);
                        ctx.give_items(RING_OF_TESTIMONY_2, 1);
                    }
                }
            }
            "30531-02.htm" => {
                if ctx.has_quest_items(&[COLLECTION_LICENSE]) {
                    htmltext = "30531-04.htm".into();
                }
            }
            "30531-03.htm" => {
                if ctx.is_started() && !ctx.has_quest_items(&[COLLECTION_LICENSE]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    for id in [
                        COLLECTION_LICENSE,
                        LOCKIRIN_NOTICE_1,
                        LOCKIRIN_NOTICE_2,
                        LOCKIRIN_NOTICE_3,
                        LOCKIRIN_NOTICE_4,
                        LOCKIRIN_NOTICE_5,
                    ] {
                        ctx.give_items(id, 1);
                    }
                }
            }
            "30534-03a.htm" => {
                if ctx.quest_items_count(ADENA) >= 5000 {
                    htmltext = "30534-03b.htm".into();
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.take_items(ADENA, 5000);
                    ctx.take_items(PROCURATION_OF_TOROCCO, -1);
                    ctx.give_items(RECEIPT_OF_CONTRIBUTION_3, 1);
                }
            }
            "30005-04.htm" => {
                if ctx.is_started() && !ctx.has_quest_items(&[CRYSTAL_BROOCH]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(CRYSTAL_BROOCH, 1);
                }
            }
            "30466-03.htm" => {
                if ctx.is_started() && !ctx.has_quest_items(&[BRIGHT_LIST]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(BRIGHT_LIST, 1);
                }
            }
            "30555-02.htm" => {
                if ctx.is_started() && !ctx.has_quest_items(&[PROCURATION_OF_TOROCCO]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(PROCURATION_OF_TOROCCO, 1);
                }
            }
            // The next three pages check nothing.
            "30368-03.htm" => {
                ctx.take_items(CRYSTAL_BROOCH, -1);
                ctx.give_items(LILITH_ELVEN_WAFER, 1);
                parman_proof(ctx, &[BLESSED_SEED, OLD_ACCOUNT_BOOK, EMILY_RECIPE]);
            }
            "30597-02.htm" => {
                ctx.give_items(BLESSED_SEED, 1);
                parman_proof(ctx, &[OLD_ACCOUNT_BOOK, EMILY_RECIPE, LILITH_ELVEN_WAFER]);
            }
            "30620-03.htm" => {
                ctx.take_items(MANDRAGORA_BOUQUET, -1);
                ctx.give_items(EMILY_RECIPE, 1);
                parman_proof(ctx, &[BLESSED_SEED, OLD_ACCOUNT_BOOK, LILITH_ELVEN_WAFER]);
            }
            "30621-04.htm" => {
                if ctx.is_cond(4) && !ctx.has_quest_items(&[CLAY_DOUGH]) {
                    ctx.set_cond(5, true);
                    ctx.give_items(CLAY_DOUGH, 1);
                }
            }
            "30622-02.htm" => {
                if ctx.is_cond(5) && ctx.has_quest_items(&[CLAY_DOUGH]) {
                    ctx.set_cond(6, true);
                    ctx.take_items(CLAY_DOUGH, -1);
                    ctx.give_items(PATTERN_OF_KEYHOLE, 1);
                }
            }
            "30622-04.htm" => {
                if ctx.is_cond(8) && ctx.has_quest_items(&[KEY_OF_TITAN, NIKOLAS_LIST]) {
                    ctx.set_cond(9, true);
                    ctx.take_items(KEY_OF_TITAN, 1);
                    ctx.take_items(NIKOLAS_LIST, -1);
                    ctx.take_items(RECIPE_TITAN_KEY, 1);
                    ctx.take_items(STAKATO_SHELL, 20);
                    ctx.take_items(SPIDER_THORN, 10);
                    ctx.take_items(TOAD_LORD_SAC, 10);
                    ctx.give_items(MAPHR_TABLET_FRAGMENT, 1);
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
                htmltext = if ctx.player_race() != DWARF {
                    "30104-01.htm"
                } else if ctx.player_level() < 37 {
                    "30104-02.htm"
                } else if ctx.player_class_level() != 1 {
                    "30104-01a.htm"
                } else {
                    "30104-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                let early = cond == 1 || cond == 2;
                let page: Option<&str> = match ctx.npc_id {
                    PARMAN => {
                        if cond == 1 {
                            Some("30104-05.htm")
                        } else if cond == 2 {
                            Some("30104-06.htm")
                        } else if cond == 3 {
                            if ctx.player_level() < 38 {
                                Some("30104-09.htm")
                            } else {
                                ctx.set_cond(4, true);
                                ctx.take_items(PARMAN_INSTRUCTIONS, -1);
                                ctx.give_items(PARMAN_LETTER, 1);
                                ctx.give_items(RING_OF_TESTIMONY_2, 1);
                                Some("30104-10.htm")
                            }
                        } else if cond > 3 && cond < 7 {
                            Some("30104-11.htm")
                        } else if cond == 7 || cond == 8 {
                            Some("30104-12.htm")
                        } else if cond == 9 {
                            ctx.take_items(MAPHR_TABLET_FRAGMENT, -1);
                            ctx.take_items(RING_OF_TESTIMONY_2, -1);
                            ctx.give_items(MARK_OF_PROSPERITY, 1);
                            ctx.add_exp_and_sp(12969, 1000);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(false, true);
                            Some("30104-13.htm")
                        } else {
                            None
                        }
                    }
                    LOCKIRIN => {
                        if early {
                            if ctx.has_quest_items(&[COLLECTION_LICENSE]) {
                                if ctx.has_quest_items(&[
                                    RECEIPT_OF_CONTRIBUTION_1,
                                    RECEIPT_OF_CONTRIBUTION_2,
                                    RECEIPT_OF_CONTRIBUTION_3,
                                    RECEIPT_OF_CONTRIBUTION_4,
                                    RECEIPT_OF_CONTRIBUTION_5,
                                ]) {
                                    for id in [
                                        COLLECTION_LICENSE,
                                        RECEIPT_OF_CONTRIBUTION_1,
                                        RECEIPT_OF_CONTRIBUTION_2,
                                        RECEIPT_OF_CONTRIBUTION_3,
                                        RECEIPT_OF_CONTRIBUTION_4,
                                        RECEIPT_OF_CONTRIBUTION_5,
                                    ] {
                                        ctx.take_items(id, -1);
                                    }
                                    ctx.give_items(OLD_ACCOUNT_BOOK, 1);
                                    parman_proof(
                                        ctx,
                                        &[BLESSED_SEED, EMILY_RECIPE, LILITH_ELVEN_WAFER],
                                    );
                                    Some("30531-05.htm")
                                } else {
                                    Some("30531-04.htm")
                                }
                            } else if ctx.has_quest_items(&[OLD_ACCOUNT_BOOK]) {
                                Some("30531-06.htm")
                            } else {
                                Some("30531-01.htm")
                            }
                        } else if cond >= 4 {
                            Some("30531-07.htm")
                        } else {
                            None
                        }
                    }
                    SPIRON => {
                        return Some(
                            collector(
                                ctx,
                                cond,
                                LOCKIRIN_NOTICE_1,
                                &[CONTRIBUTION_OF_SHARI],
                                RECEIPT_OF_CONTRIBUTION_1,
                                [
                                    "30532-01.htm",
                                    "30532-02.htm",
                                    "30532-03.htm",
                                    "30532-04.htm",
                                ],
                            )
                            .unwrap_or(htmltext),
                        );
                    }
                    BALANKI => {
                        return Some(
                            collector(
                                ctx,
                                cond,
                                LOCKIRIN_NOTICE_2,
                                &[CONTRIBUTION_OF_MARYSE, CONTRIBUTION_OF_MION],
                                RECEIPT_OF_CONTRIBUTION_2,
                                [
                                    "30533-01.htm",
                                    "30533-02.htm",
                                    "30533-03.htm",
                                    "30533-04.htm",
                                ],
                            )
                            .unwrap_or(htmltext),
                        );
                    }
                    KEEF => {
                        if cond == 1 && ctx.has_quest_items(&[COLLECTION_LICENSE]) {
                            if ctx.has_quest_items(&[LOCKIRIN_NOTICE_3]) {
                                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                                ctx.take_items(LOCKIRIN_NOTICE_3, -1);
                                Some("30534-01.htm")
                            } else if ctx.has_quest_items(&[PROCURATION_OF_TOROCCO]) {
                                Some("30534-03.htm")
                            } else if ctx.has_quest_items(&[RECEIPT_OF_CONTRIBUTION_3]) {
                                Some("30534-04.htm")
                            } else {
                                Some("30534-02.htm")
                            }
                        } else {
                            None
                        }
                    }
                    FILAUR => {
                        return Some(
                            collector(
                                ctx,
                                cond,
                                LOCKIRIN_NOTICE_4,
                                &[RECEIPT_OF_BOLTER],
                                RECEIPT_OF_CONTRIBUTION_4,
                                [
                                    "30535-01.htm",
                                    "30535-02.htm",
                                    "30535-03.htm",
                                    "30535-04.htm",
                                ],
                            )
                            .unwrap_or(htmltext),
                        );
                    }
                    ARIN => {
                        return Some(
                            collector(
                                ctx,
                                cond,
                                LOCKIRIN_NOTICE_5,
                                &[CONTRIBUTION_OF_TOMA],
                                RECEIPT_OF_CONTRIBUTION_5,
                                [
                                    "30536-01.htm",
                                    "30536-02.htm",
                                    "30536-03.htm",
                                    "30536-04.htm",
                                ],
                            )
                            .unwrap_or(htmltext),
                        );
                    }
                    SHARI => {
                        return Some(
                            contributor(
                                ctx,
                                cond,
                                CONTRIBUTION_OF_SHARI,
                                LOCKIRIN_NOTICE_1,
                                RECEIPT_OF_CONTRIBUTION_1,
                                ("30517-01.htm", "30517-02.htm"),
                            )
                            .unwrap_or(htmltext),
                        );
                    }
                    MION => {
                        return Some(
                            contributor(
                                ctx,
                                cond,
                                CONTRIBUTION_OF_MION,
                                LOCKIRIN_NOTICE_2,
                                RECEIPT_OF_CONTRIBUTION_2,
                                ("30519-01.htm", "30519-02.htm"),
                            )
                            .unwrap_or(htmltext),
                        );
                    }
                    MARYSE_REDBONNET => {
                        if cond == 1 && ctx.has_quest_items(&[COLLECTION_LICENSE]) {
                            if ctx.has_quest_items(&[MARYSE_REQUEST]) {
                                if ctx.quest_items_count(ANIMAL_SKIN) < 100 {
                                    Some("30553-02.htm")
                                } else {
                                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                                    ctx.take_items(ANIMAL_SKIN, 100);
                                    ctx.take_items(MARYSE_REQUEST, -1);
                                    ctx.give_items(CONTRIBUTION_OF_MARYSE, 1);
                                    Some("30553-03.htm")
                                }
                            } else if ctx.has_quest_items(&[CONTRIBUTION_OF_MARYSE]) {
                                Some("30553-04.htm")
                            } else if !ctx.has_at_least_one_quest_item(&[
                                LOCKIRIN_NOTICE_2,
                                RECEIPT_OF_CONTRIBUTION_2,
                            ]) {
                                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                                ctx.give_items(MARYSE_REQUEST, 1);
                                Some("30553-01.htm")
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    }
                    TOROCCO => {
                        if cond == 1 && ctx.has_quest_items(&[COLLECTION_LICENSE]) {
                            if ctx.has_quest_items(&[PROCURATION_OF_TOROCCO]) {
                                Some("30555-03.htm")
                            } else if !ctx.has_at_least_one_quest_item(&[
                                LOCKIRIN_NOTICE_3,
                                RECEIPT_OF_CONTRIBUTION_3,
                            ]) {
                                Some("30555-01.htm")
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    }
                    BOLTER => {
                        return Some(
                            contributor(
                                ctx,
                                cond,
                                RECEIPT_OF_BOLTER,
                                LOCKIRIN_NOTICE_4,
                                RECEIPT_OF_CONTRIBUTION_4,
                                ("30554-01.htm", "30554-02.htm"),
                            )
                            .unwrap_or(htmltext),
                        );
                    }
                    TOMA => {
                        return Some(
                            contributor(
                                ctx,
                                cond,
                                CONTRIBUTION_OF_TOMA,
                                LOCKIRIN_NOTICE_5,
                                RECEIPT_OF_CONTRIBUTION_5,
                                ("30556-01.htm", "30556-02.htm"),
                            )
                            .unwrap_or(htmltext),
                        );
                    }
                    PIOTUR => {
                        if early {
                            Some(if ctx.has_quest_items(&[BLESSED_SEED]) {
                                "30597-03.htm"
                            } else {
                                "30597-01.htm"
                            })
                        } else if cond >= 4 {
                            Some("30597-04.htm")
                        } else {
                            None
                        }
                    }
                    WILFORD => {
                        if early {
                            Some(if ctx.has_quest_items(&[LILITH_ELVEN_WAFER]) {
                                "30005-06.htm"
                            } else if ctx.has_quest_items(&[CRYSTAL_BROOCH]) {
                                "30005-05.htm"
                            } else {
                                "30005-01.htm"
                            })
                        } else if cond >= 4 {
                            Some("30005-07.htm")
                        } else {
                            None
                        }
                    }
                    LILITH => {
                        if early {
                            if ctx.has_quest_items(&[CRYSTAL_BROOCH]) {
                                Some("30368-01.htm")
                            } else if ctx.has_quest_items(&[LILITH_ELVEN_WAFER]) {
                                Some("30368-04.htm")
                            } else {
                                None
                            }
                        } else if cond >= 4 {
                            Some("30368-05.htm")
                        } else {
                            None
                        }
                    }
                    BRIGHT => {
                        if early {
                            if ctx.has_quest_items(&[EMILY_RECIPE]) {
                                Some("30466-07.htm")
                            } else if ctx.has_quest_items(&[MANDRAGORA_BOUQUET]) {
                                Some("30466-06.htm")
                            } else if ctx.has_quest_items(&[BRIGHT_LIST]) {
                                if ctx.quest_items_count(CRIMSON_MOSS)
                                    + ctx.quest_items_count(MANDRAGORA_PETAL)
                                    < 30
                                {
                                    Some("30466-04.htm")
                                } else {
                                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                                    ctx.take_items(BRIGHT_LIST, -1);
                                    ctx.take_items(CRIMSON_MOSS, 10);
                                    ctx.take_items(MANDRAGORA_PETAL, 20);
                                    ctx.give_items(MANDRAGORA_BOUQUET, 1);
                                    Some("30466-05.htm")
                                }
                            } else {
                                Some("30466-01.htm")
                            }
                        } else if cond >= 4 {
                            Some("30466-08.htm")
                        } else {
                            None
                        }
                    }
                    EMILY => {
                        if early {
                            if ctx.has_quest_items(&[EMILY_RECIPE]) {
                                Some("30620-04.htm")
                            } else if ctx.has_quest_items(&[MANDRAGORA_BOUQUET]) {
                                Some("30620-01.htm")
                            } else {
                                None
                            }
                        } else if cond >= 4 {
                            Some("30620-05.htm")
                        } else {
                            None
                        }
                    }
                    NIKOLA => {
                        if cond == 4 {
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                            ctx.take_items(PARMAN_LETTER, -1);
                            Some("30621-01.htm")
                        } else if cond == 5 {
                            Some("30621-05.htm")
                        } else if cond == 6 {
                            ctx.set_cond(7, true);
                            ctx.take_items(PATTERN_OF_KEYHOLE, -1);
                            ctx.give_items(NIKOLAS_LIST, 1);
                            ctx.give_items(RECIPE_TITAN_KEY, 1);
                            Some("30621-06.htm")
                        } else if cond == 7 || cond == 8 {
                            Some(if ctx.has_quest_items(&[KEY_OF_TITAN]) {
                                "30621-08.htm"
                            } else {
                                "30621-07.htm"
                            })
                        } else if cond == 9 {
                            Some("30621-09.htm")
                        } else {
                            None
                        }
                    }
                    BOX_OF_TITAN => Some(if cond == 5 {
                        "30622-01.htm"
                    } else if cond == 8 && ctx.has_quest_items(&[KEY_OF_TITAN]) {
                        "30622-03.htm"
                    } else {
                        "30622-05.htm"
                    }),
                    _ => None,
                };
                if let Some(page) = page {
                    htmltext = page.into();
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
            MANDRAGORA_SPROUT_1 => bright_drop(ctx, MANDRAGORA_PETAL, 20, 3),
            MANDRAGORA_SPROUT_2 => bright_drop(ctx, MANDRAGORA_PETAL, 20, 6),
            MANDRAGORA_SAPLING => bright_drop(ctx, MANDRAGORA_PETAL, 20, 8),
            MANDRAGORA_BLOSSOM => bright_drop(ctx, MANDRAGORA_PETAL, 20, 10),
            GIANT_CRIMSON_ANT => bright_drop(ctx, CRIMSON_MOSS, 10, 10),
            MARSH_STAKATO => {
                nikola_drop(ctx, STAKATO_SHELL, 20, [TOAD_LORD_SAC, SPIDER_THORN], 20, 2)
            }
            MARSH_STAKATO_WORKER => {
                nikola_drop(ctx, STAKATO_SHELL, 20, [TOAD_LORD_SAC, SPIDER_THORN], 20, 3)
            }
            MARSH_STAKATO_SOLDIER => {
                nikola_drop(ctx, STAKATO_SHELL, 20, [TOAD_LORD_SAC, SPIDER_THORN], 20, 5)
            }
            MARSH_STAKATO_DRONE => {
                nikola_drop(ctx, STAKATO_SHELL, 20, [TOAD_LORD_SAC, SPIDER_THORN], 20, 6)
            }
            TOAD_LORD => nikola_drop(ctx, TOAD_LORD_SAC, 10, [STAKATO_SHELL, SPIDER_THORN], 30, 2),
            MARSH_SPIDER => {
                nikola_drop(ctx, SPIDER_THORN, 10, [STAKATO_SHELL, TOAD_LORD_SAC], 30, 2)
            }
            _ => {}
        }
    }
}
