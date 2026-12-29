//! Quest 333: Hunt of the Black Lion.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const SOPHYA: i32 = 30735;
const REDFOOT: i32 = 30736;
const RUPIO: i32 = 30471;
const UNDRIAS: i32 = 30130;
const LOCKIRIN: i32 = 30531;
const MORGAN: i32 = 30737;
// Needed to start
const BLACK_LION_MARK: i32 = 1369;
// Quest items
const LION_CLAW: i32 = 3675;
const LION_EYE: i32 = 3676;
const GUILD_COIN: i32 = 3677;
const UNDEAD_ASH: i32 = 3848;
const BLOODY_AXE_INSIGNIA: i32 = 3849;
const DELU_FANG: i32 = 3850;
const STAKATO_TALON: i32 = 3851;
const SOPHYA_LETTER_1: i32 = 3671;
const SOPHYA_LETTER_2: i32 = 3672;
const SOPHYA_LETTER_3: i32 = 3673;
const SOPHYA_LETTER_4: i32 = 3674;
const CARGO_BOX_1: i32 = 3440;
const CARGO_BOX_2: i32 = 3441;
const CARGO_BOX_3: i32 = 3442;
const CARGO_BOX_4: i32 = 3443;
const GLUDIO_APPLE: i32 = 3444;
const CORN_MEAL: i32 = 3445;
const WOLF_PELTS: i32 = 3446;
const MOONSTONE: i32 = 3447;
const GLUDIO_WHEAT_FLOWER: i32 = 3448;
const SPIDERSILK_ROPE: i32 = 3449;
const ALEXANDRITE: i32 = 3450;
const SILVER_TEA: i32 = 3451;
const GOLEM_PART: i32 = 3452;
const FIRE_EMERALD: i32 = 3453;
const SILK_FROCK: i32 = 3454;
const PORCELAN_URN: i32 = 3455;
const IMPERIAL_DIAMOND: i32 = 3456;
const STATUE_SHILIEN_HEAD: i32 = 3457;
const STATUE_SHILIEN_TORSO: i32 = 3458;
const STATUE_SHILIEN_ARM: i32 = 3459;
const STATUE_SHILIEN_LEG: i32 = 3460;
const COMPLETE_STATUE: i32 = 3461;
const TABLET_FRAGMENT_1: i32 = 3462;
const TABLET_FRAGMENT_2: i32 = 3463;
const TABLET_FRAGMENT_3: i32 = 3464;
const TABLET_FRAGMENT_4: i32 = 3465;
const COMPLETE_TABLET: i32 = 3466;
// Neutral items
const ADENA: i32 = 57;
const SWIFT_ATTACK_POTION: i32 = 735;
const SCROLL_OF_ESCAPE: i32 = 736;
const HEALING_POTION: i32 = 1061;
const SOULSHOT_D: i32 = 1463;
const SPIRITSHOT_D: i32 = 2510;
const MIN_LEVEL: i32 = 25;
const MAX_LION_EYES: i64 = 8;

const LETTERS: [i32; 4] = [
    SOPHYA_LETTER_1,
    SOPHYA_LETTER_2,
    SOPHYA_LETTER_3,
    SOPHYA_LETTER_4,
];
const CARGO_BOXES: [i32; 4] = [CARGO_BOX_1, CARGO_BOX_2, CARGO_BOX_3, CARGO_BOX_4];
const TROPHIES: [i32; 4] = [UNDEAD_ASH, BLOODY_AXE_INSIGNIA, DELU_FANG, STAKATO_TALON];
const STATUE: [i32; 4] = [
    STATUE_SHILIEN_HEAD,
    STATUE_SHILIEN_TORSO,
    STATUE_SHILIEN_ARM,
    STATUE_SHILIEN_LEG,
];
const TABLET: [i32; 4] = [
    TABLET_FRAGMENT_1,
    TABLET_FRAGMENT_2,
    TABLET_FRAGMENT_3,
    TABLET_FRAGMENT_4,
];

/// Per hunting ground: the letter it needs, the monster, the trophy and its
/// chance, the cargo box and its chance (chances of 1,000,000).
struct Drop {
    letter: i32,
    npc_id: i32,
    item: i32,
    item_chance: i32,
    box_id: i32,
    box_chance: i32,
}

const fn drop(letter: i32, npc_id: i32, item: i32, box_id: i32, box_chance: i32) -> Drop {
    Drop {
        letter,
        npc_id,
        item,
        item_chance: 500_000,
        box_id,
        box_chance,
    }
}

const DROPLIST: [Drop; 18] = [
    // Part #1 - Execution Ground
    drop(SOPHYA_LETTER_1, 20160, UNDEAD_ASH, CARGO_BOX_1, 90_000), // Neer Crawler
    drop(SOPHYA_LETTER_1, 20171, UNDEAD_ASH, CARGO_BOX_1, 60_000), // Specter
    drop(SOPHYA_LETTER_1, 20197, UNDEAD_ASH, CARGO_BOX_1, 70_000), // Sorrow Maiden
    drop(SOPHYA_LETTER_1, 20198, UNDEAD_ASH, CARGO_BOX_1, 80_000), // Neer Ghoul Berserker
    drop(SOPHYA_LETTER_1, 20200, UNDEAD_ASH, CARGO_BOX_1, 100_000), // Strain
    drop(SOPHYA_LETTER_1, 20201, UNDEAD_ASH, CARGO_BOX_1, 110_000), // Ghoul
    // Part #2 - Partisan Hideaway
    drop(
        SOPHYA_LETTER_2,
        20207,
        BLOODY_AXE_INSIGNIA,
        CARGO_BOX_2,
        60_000,
    ), // Ol Mahum Guerilla
    drop(
        SOPHYA_LETTER_2,
        20208,
        BLOODY_AXE_INSIGNIA,
        CARGO_BOX_2,
        70_000,
    ), // Ol Mahum Raider
    drop(
        SOPHYA_LETTER_2,
        20209,
        BLOODY_AXE_INSIGNIA,
        CARGO_BOX_2,
        80_000,
    ), // Ol Mahum Marksman
    drop(
        SOPHYA_LETTER_2,
        20210,
        BLOODY_AXE_INSIGNIA,
        CARGO_BOX_2,
        90_000,
    ), // Ol Mahum Sergeant
    drop(
        SOPHYA_LETTER_2,
        20211,
        BLOODY_AXE_INSIGNIA,
        CARGO_BOX_2,
        100_000,
    ), // Ol Mahum Captain
    // Part #3 - Near Giran Town
    drop(SOPHYA_LETTER_3, 20251, DELU_FANG, CARGO_BOX_3, 100_000), // Delu Lizardman
    drop(SOPHYA_LETTER_3, 20252, DELU_FANG, CARGO_BOX_3, 110_000), // Delu Lizardman Scout
    drop(SOPHYA_LETTER_3, 20253, DELU_FANG, CARGO_BOX_3, 120_000), // Delu Lizardman Warrior
    // Part #4 - Cruma Area
    drop(SOPHYA_LETTER_4, 20157, STAKATO_TALON, CARGO_BOX_4, 100_000), // Marsh Stakato
    drop(SOPHYA_LETTER_4, 20230, STAKATO_TALON, CARGO_BOX_4, 110_000), // Marsh Stakato Worker
    drop(SOPHYA_LETTER_4, 20232, STAKATO_TALON, CARGO_BOX_4, 120_000), // Marsh Stakato Soldier
    drop(SOPHYA_LETTER_4, 20234, STAKATO_TALON, CARGO_BOX_4, 130_000), // Marsh Stakato Drone
];

const DELU_HEADHUNTER: i32 = 27151;
const STAKATO_MARQUESS: i32 = 27152;

const KILL_NPCS: [i32; 20] = {
    let mut ids = [0; 20];
    let mut i = 0;
    while i < 18 {
        ids[i] = DROPLIST[i].npc_id;
        i += 1;
    }
    ids[18] = DELU_HEADHUNTER;
    ids[19] = STAKATO_MARQUESS;
    ids
};

/// Redfoot's tips: one page per 5 points of a roll of 100.
const TIP_PAGES: [&str; 20] = [
    "30736-08a.htm",
    "30736-08b.htm",
    "30736-08c.htm",
    "30736-08d.htm",
    "30736-08e.htm",
    "30736-08f.htm",
    "30736-08g.htm",
    "30736-08h.htm",
    "30736-08i.htm",
    "30736-08j.htm",
    "30736-08k.htm",
    "30736-08l.htm",
    "30736-08m.htm",
    "30736-08n.htm",
    "30736-08o.htm",
    "30736-08p.htm",
    "30736-08q.htm",
    "30736-08r.htm",
    "30736-08s.htm",
    "30736-08t.htm",
];

/// The first cargo box held, in box order.
fn first_cargo_box(ctx: &QuestCtx) -> Option<i32> {
    CARGO_BOXES.into_iter().find(|&b| ctx.has_quest_items(&[b]))
}

/// Gives one item from the bucket a roll of 100 lands in: under 33, under
/// 66, or the rest.
fn give_third(ctx: &mut QuestCtx, roll: i32, items: [(i32, &'static str); 3]) -> &'static str {
    let (item, page) = if roll < 33 {
        items[0]
    } else if roll < 66 {
        items[1]
    } else {
        items[2]
    };
    ctx.give_items(item, 1);
    page
}

/// One of four pieces by quarters of a roll of 100.
fn quarter(roll: i32, pieces: [i32; 4]) -> i32 {
    pieces[(roll / 25).clamp(0, 3) as usize]
}

/// Sophya's prize for 10 claws: a lion eye (up to 8), and a supply bundle
/// that grows with the eyes already held. `amounts` are healing potions,
/// spiritshots, soulshots, escape scrolls and swift attack potions.
fn claw_prize(ctx: &mut QuestCtx, amounts: [i64; 5]) {
    let [healing, spirit, soul, escape, swift] = amounts;
    let random = ctx.roll(100);
    if random < 25 {
        ctx.give_items(HEALING_POTION, healing);
    } else if random < 50 {
        if ctx.is_mage_class() {
            ctx.give_items(SPIRITSHOT_D, spirit);
        } else {
            ctx.give_items(SOULSHOT_D, soul);
        }
    } else if random < 75 {
        ctx.give_items(SCROLL_OF_ESCAPE, escape);
    } else {
        ctx.give_items(SWIFT_ATTACK_POTION, swift);
    }
}

pub struct Q00333HuntOfTheBlackLion;

impl QuestScript for Q00333HuntOfTheBlackLion {
    fn id(&self) -> i32 {
        333
    }

    fn name(&self) -> &'static str {
        "Q00333_HuntOfTheBlackLion"
    }

    fn description(&self) -> &'static str {
        "Hunt of the Black Lion"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00333_HuntOfTheBlackLion"
    }

    fn start_npcs(&self) -> &[i32] {
        &[SOPHYA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[SOPHYA, REDFOOT, RUPIO, UNDRIAS, LOCKIRIN, MORGAN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[
            LION_CLAW,
            LION_EYE,
            GUILD_COIN,
            UNDEAD_ASH,
            BLOODY_AXE_INSIGNIA,
            DELU_FANG,
            STAKATO_TALON,
            SOPHYA_LETTER_1,
            SOPHYA_LETTER_2,
            SOPHYA_LETTER_3,
            SOPHYA_LETTER_4,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30735-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30735-10.htm" | "30735-11.htm" | "30735-12.htm" | "30735-13.htm" => {
                let letter = match event {
                    "30735-10.htm" => SOPHYA_LETTER_1,
                    "30735-11.htm" => SOPHYA_LETTER_2,
                    "30735-12.htm" => SOPHYA_LETTER_3,
                    _ => SOPHYA_LETTER_4,
                };
                if !ctx.has_quest_items(&[letter]) {
                    ctx.give_items(letter, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
            "30735-16.htm" => {
                if ctx.quest_items_count(LION_CLAW) > 9 {
                    ctx.take_items(LION_CLAW, 10);
                    let eyes = ctx.quest_items_count(LION_EYE);
                    if eyes < 4 {
                        htmltext = "30735-17a.htm".into();
                        ctx.give_items(LION_EYE, 1);
                        claw_prize(ctx, [20, 50, 100, 20, 3]);
                    } else if eyes < MAX_LION_EYES {
                        htmltext = "30735-18b.htm".into();
                        ctx.give_items(LION_EYE, 1);
                        claw_prize(ctx, [25, 100, 200, 20, 3]);
                    } else {
                        htmltext = "30735-19b.htm".into();
                        if eyes > MAX_LION_EYES {
                            ctx.take_items(LION_EYE, eyes - MAX_LION_EYES);
                        }
                        claw_prize(ctx, [50, 200, 400, 30, 4]);
                    }
                }
            }
            "30735-20.htm" => {
                if ctx.is_started() {
                    for letter in LETTERS {
                        ctx.take_items(letter, -1);
                    }
                }
            }
            "30735-26.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[BLACK_LION_MARK]) {
                    for item in [LION_CLAW, LION_EYE, GUILD_COIN, BLACK_LION_MARK] {
                        ctx.take_items(item, -1);
                    }
                    for letter in LETTERS {
                        ctx.take_items(letter, -1);
                    }
                    ctx.give_items(ADENA, 12400);
                    ctx.exit_quest(true, true);
                }
            }
            "30736-03.htm" => {
                // Redfoot opens a box for 650 adena.
                match first_cargo_box(ctx) {
                    Some(cargo) if ctx.quest_items_count(ADENA) > 649 => {
                        ctx.take_items(ADENA, 650);
                        ctx.take_items(cargo, 1);
                        let i0 = ctx.roll(100);
                        let i1 = ctx.roll(100);
                        let page = if i0 < 40 {
                            give_third(
                                ctx,
                                i1,
                                [
                                    (GLUDIO_APPLE, "30736-04a.htm"),
                                    (CORN_MEAL, "30736-04b.htm"),
                                    (WOLF_PELTS, "30736-04c.htm"),
                                ],
                            )
                        } else if i0 < 60 {
                            give_third(
                                ctx,
                                i1,
                                [
                                    (MOONSTONE, "30736-04d.htm"),
                                    (GLUDIO_WHEAT_FLOWER, "30736-04e.htm"),
                                    (SPIDERSILK_ROPE, "30736-04f.htm"),
                                ],
                            )
                        } else if i0 < 70 {
                            give_third(
                                ctx,
                                i1,
                                [
                                    (ALEXANDRITE, "30736-04g.htm"),
                                    (SILVER_TEA, "30736-04h.htm"),
                                    (GOLEM_PART, "30736-04i.htm"),
                                ],
                            )
                        } else if i0 < 75 {
                            give_third(
                                ctx,
                                i1,
                                [
                                    (FIRE_EMERALD, "30736-04j.htm"),
                                    (SILK_FROCK, "30736-04k.htm"),
                                    (PORCELAN_URN, "30736-04l.htm"),
                                ],
                            )
                        } else if i0 < 76 {
                            ctx.give_items(IMPERIAL_DIAMOND, 1);
                            "30736-04m.htm"
                        } else if ctx.roll_bool() {
                            ctx.give_items(quarter(i1, STATUE), 1);
                            "30736-04n.htm"
                        } else {
                            ctx.give_items(quarter(i1, TABLET), 1);
                            "30736-04o.htm"
                        };
                        htmltext = page.into();
                    }
                    _ => htmltext = "30736-05.htm".into(),
                }
            }
            "30736-07.htm" => {
                // Redfoot sells up to three tips, each 200 adena dearer, until the
                // player brings Sophya new trophies.
                let tips = ctx.get_int("state");
                let price = i64::from(200 + tips * 200);
                if ctx.quest_items_count(ADENA) > price {
                    if tips < 3 {
                        let i0 = ctx.roll(100);
                        htmltext = TIP_PAGES[(i0 / 5).clamp(0, 19) as usize].into();
                        ctx.take_items(ADENA, price);
                        ctx.set_var("state", (tips + 1).to_string());
                    } else {
                        htmltext = "30736-08.htm".into();
                    }
                }
            }
            "30471-03.htm" => {
                if ctx.has_quest_items(&STATUE) {
                    for piece in STATUE {
                        ctx.take_items(piece, 1);
                    }
                    if ctx.roll_bool() {
                        htmltext = "30471-04.htm".into();
                        ctx.give_items(COMPLETE_STATUE, 1);
                    } else {
                        htmltext = "30471-05.htm".into();
                    }
                }
            }
            "30471-06.htm" => {
                if ctx.has_quest_items(&TABLET) {
                    for piece in TABLET {
                        ctx.take_items(piece, 1);
                    }
                    if ctx.roll_bool() {
                        htmltext = "30471-07.htm".into();
                        ctx.give_items(COMPLETE_TABLET, 1);
                    } else {
                        htmltext = "30471-08.htm".into();
                    }
                }
            }
            "30130-04.htm" => {
                if ctx.has_quest_items(&[COMPLETE_STATUE]) {
                    ctx.take_items(COMPLETE_STATUE, 1);
                    ctx.give_items(ADENA, 30000);
                }
            }
            "30531-04.htm" => {
                if ctx.has_quest_items(&[COMPLETE_TABLET]) {
                    ctx.take_items(COMPLETE_TABLET, 1);
                    ctx.give_items(ADENA, 30000);
                }
            }
            "30737-06.htm" => {
                // Morgan pays for a box, more as the guild coins pile up.
                if let Some(cargo) = first_cargo_box(ctx) {
                    ctx.take_items(cargo, 1);
                    let coins = ctx.quest_items_count(GUILD_COIN);
                    let (page, adena) = if coins < 40 {
                        ("30737-03.htm", 100)
                    } else if coins < 80 {
                        ("30737-04.htm", 200)
                    } else {
                        ("30737-05.htm", 300)
                    };
                    htmltext = page.into();
                    ctx.give_items(ADENA, adena);
                    if coins < 80 {
                        ctx.give_items(GUILD_COIN, 1);
                    }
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
                    "30735-01.htm"
                } else if !ctx.has_quest_items(&[BLACK_LION_MARK]) {
                    "30735-02.htm"
                } else {
                    "30735-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let has_box = ctx.has_at_least_one_quest_item(&CARGO_BOXES);
                let page = match ctx.npc_id {
                    SOPHYA => {
                        if !ctx.has_at_least_one_quest_item(&LETTERS) {
                            "30735-14.htm"
                        } else if !ctx.has_at_least_one_quest_item(&TROPHIES) {
                            if has_box {
                                "30735-15a.htm"
                            } else {
                                "30735-15.htm"
                            }
                        } else {
                            let count: i64 =
                                TROPHIES.iter().map(|&t| ctx.quest_items_count(t)).sum();
                            for trophy in TROPHIES {
                                ctx.take_items(trophy, -1);
                            }
                            ctx.give_items(ADENA, count * 35);
                            ctx.unset("state");
                            let claws = match count {
                                20..50 => 1,
                                50..100 => 2,
                                100.. => 3,
                                _ => 0,
                            };
                            if claws > 0 {
                                ctx.give_items(LION_CLAW, claws);
                            }
                            if has_box {
                                "30735-23.htm"
                            } else {
                                "30735-22.htm"
                            }
                        }
                    }
                    REDFOOT => {
                        if has_box {
                            "30736-02.htm"
                        } else {
                            "30736-01.htm"
                        }
                    }
                    RUPIO => {
                        if ctx.has_quest_items(&STATUE) || ctx.has_quest_items(&TABLET) {
                            "30471-02.htm"
                        } else {
                            "30471-01.htm"
                        }
                    }
                    UNDRIAS => {
                        if ctx.has_quest_items(&[COMPLETE_STATUE]) {
                            "30130-03.htm"
                        } else if ctx.has_quest_items(&STATUE) {
                            "30130-02.htm"
                        } else {
                            "30130-01.htm"
                        }
                    }
                    LOCKIRIN => {
                        if ctx.has_quest_items(&[COMPLETE_TABLET]) {
                            "30531-03.htm"
                        } else if ctx.has_quest_items(&TABLET) {
                            "30531-02.htm"
                        } else {
                            "30531-01.htm"
                        }
                    }
                    MORGAN => {
                        if has_box {
                            "30737-02.htm"
                        } else {
                            "30737-01.htm"
                        }
                    }
                    _ => return Some(htmltext),
                };
                htmltext = page.into();
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        let npc_id = ctx.npc_id;
        if npc_id == DELU_HEADHUNTER || npc_id == STAKATO_MARQUESS {
            let (letter, trophy, count) = if npc_id == DELU_HEADHUNTER {
                (SOPHYA_LETTER_3, DELU_FANG, 4)
            } else {
                (SOPHYA_LETTER_4, STAKATO_TALON, 8)
            };
            if ctx.has_quest_items(&[letter]) {
                ctx.give_items(trophy, count);
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
            return;
        }
        let Some(info) = DROPLIST
            .iter()
            .find(|d| ctx.has_quest_items(&[d.letter]) && d.npc_id == npc_id)
        else {
            return;
        };
        let mut play_sound = false;
        if ctx.roll(1_000_000) < info.item_chance {
            ctx.give_items(info.item, 1);
            play_sound = true;
        }
        if ctx.roll(1_000_000) < info.box_chance {
            ctx.give_items(info.box_id, 1);
            play_sound = true;
        }
        if play_sound {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
        match info.letter {
            SOPHYA_LETTER_3 if ctx.roll(100) < 3 => {
                ctx.spawn_attacker(DELU_HEADHUNTER, true);
                ctx.spawn_attacker(DELU_HEADHUNTER, true);
            }
            SOPHYA_LETTER_4 if ctx.roll(100) < 2 => {
                ctx.spawn_attacker(STAKATO_MARQUESS, true);
            }
            _ => {}
        }
    }
}
