//! Quest 336: Coins of Magic.
//!
//! Sorint sends the player to get Kaldis's gold dragon coin (memo 1 and 2, with Bernard in
//! between). He then grants membership in the coin collectors' club (memo 3), from rank 3
//! up to rank 1. Members trade coins with nine collectors.
//!
//! The collectors also play a guessing game: three coins at a time, each of one of three
//! kinds, with hints after a wrong guess. Sorint exchanges sets of coins for equipment.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const PANO: i32 = 30078;
const COLLOB: i32 = 30092;
const RAPIN: i32 = 30165;
const HAGGER: i32 = 30183;
const STAN: i32 = 30200;
const WAREHOUSE_KEEPER_SORINT: i32 = 30232;
const RESEARCHER_LORAIN: i32 = 30673;
const BLACKSMITH_DUNING: i32 = 30688;
const MAGISTER_PAGE: i32 = 30696;
const UNION_PRESIDENT_BERNARD: i32 = 30702;
const HEAD_BLACKSMITH_FERRIS: i32 = 30847;
// Coins
const Q_BLOOD_MEDUSA: i32 = 3472;
const Q_BLOOD_WEREWOLF: i32 = 3473;
const Q_BLOOD_BASILISK: i32 = 3474;
const Q_BLOOD_DREVANUL: i32 = 3475;
const Q_BLOOD_SUCCUBUS: i32 = 3476;
const Q_BLOOD_DRAGON: i32 = 3477;
const Q_BERETHS_BLOOD_DRAGON: i32 = 3478;
const Q_MANAKS_BLOOD_WEREWOLF: i32 = 3479;
const Q_NIAS_BLOOD_MEDUSA: i32 = 3480;
const Q_GOLD_DRAGON: i32 = 3481;
const Q_GOLD_WYVERN: i32 = 3482;
const Q_GOLD_KNIGHT: i32 = 3483;
const Q_GOLD_GIANT: i32 = 3484;
const Q_GOLD_DRAKE: i32 = 3485;
const Q_GOLD_WYRM: i32 = 3486;
const Q_BERETHS_GOLD_DRAGON: i32 = 3487;
const Q_MANAKS_GOLD_GIANT: i32 = 3488;
const Q_NIAS_GOLD_WYVERN: i32 = 3489;
const Q_SILVER_UNICORN: i32 = 3490;
const Q_SILVER_FAIRY: i32 = 3491;
const Q_SILVER_DRYAD: i32 = 3492;
const Q_SILVER_DRAGON: i32 = 3493;
const Q_SILVER_GOLEM: i32 = 3494;
const Q_SILVER_UNDINE: i32 = 3495;
const Q_BERETHS_SILVER_DRAGON: i32 = 3496;
const Q_MANAKS_SILVER_DRYAD: i32 = 3497;
const Q_NIAS_SILVER_FAIRY: i32 = 3498;
// Quest items
const Q_COIN_DIAGRAM: i32 = 3811;
const Q_KALDIS_GOLD_DRAGON: i32 = 3812;
const Q_CC_MEMBERSHIP_1: i32 = 3813;
const Q_CC_MEMBERSHIP_2: i32 = 3814;
const Q_CC_MEMBERSHIP_3: i32 = 3815;
// Monsters
const HARIT_LIZARDMAN_SHAMAN: i32 = 20644;
const HARIT_LIZARDM_MATRIARCH: i32 = 20645;
// Rewards
const DEMON_STAFF: i32 = 206;
const DARK_SCREAMER: i32 = 233;
const WIDOW_MAKER: i32 = 303;
const SWORD_OF_LIMIT: i32 = 132;
const DEMONS_BOOTS: i32 = 2435;
const DEMONS_HOSE: i32 = 472;
const DEMONS_GLOVES: i32 = 2459;
const FULL_PLATE_HELMET: i32 = 2414;
const MOONSTONE_EARING: i32 = 852;
const NASSENS_EARING: i32 = 855;
const RING_OF_BINDING: i32 = 886;
const NECKLACE_OF_PROTECTION: i32 = 916;
// Quest vars
const WEIGHT_POINT: &str = "weight_point";
const PARAM_1: &str = "param1";
const PARAM_2: &str = "param2";
const PARAM_3: &str = "param3";
const FLAG: &str = "flag";
const MIN_LEVEL: i32 = 40;

/// Each monster's coin, which it drops half of the time. The Harit lizardmen drop
/// Kaldis's coin and are handled apart.
const KILL_DROPS: [(i32, i32); 49] = [
    (20235, Q_GOLD_WYVERN),    // Shackle
    (20279, Q_GOLD_WYVERN),    // Shackle (hold)
    (20146, Q_GOLD_WYVERN),    // Headless Knight
    (20583, Q_GOLD_WYVERN),    // Timak Orc
    (20280, Q_GOLD_WYVERN),    // Headless Knight (hold)
    (20240, Q_GOLD_WYVERN),    // Royal Cave Servant
    (20245, Q_GOLD_WYVERN),    // Malruk Succubus Turen
    (20276, Q_GOLD_WYVERN),    // Royal Cave Servant (hold)
    (21276, Q_GOLD_WYVERN),    // Kukaburo B
    (21278, Q_GOLD_WYVERN),    // Antelope
    (21279, Q_GOLD_WYVERN),    // Antelope A
    (21280, Q_GOLD_WYVERN),    // Antelope B
    (20284, Q_GOLD_WYVERN),    // Malruk Succubus Turen (hold)
    (21286, Q_GOLD_WYVERN),    // Buffalo
    (21287, Q_GOLD_WYVERN),    // Buffalo A
    (21288, Q_GOLD_WYVERN),    // Buffalo B
    (21274, Q_GOLD_WYVERN),    // Kukaburo
    (21275, Q_GOLD_WYVERN),    // Kukaburo A
    (21006, Q_GOLD_WYVERN),    // Doom Servant
    (20674, Q_GOLD_WYVERN),    // Doom Knight
    (20685, Q_SILVER_UNICORN), // Vanor Silenos Shaman
    (20960, Q_SILVER_UNICORN), // Bloody Ghost
    (20572, Q_SILVER_UNICORN), // Tarlk Bugbear Boss
    (20161, Q_SILVER_UNICORN), // Oel Mahum
    (20575, Q_SILVER_UNICORN), // Oel Mahum Warrior
    (20954, Q_SILVER_UNICORN), // Hungry Corpse
    (20568, Q_SILVER_UNICORN), // Byfoot
    (20569, Q_SILVER_UNICORN), // Byfoot Sigel
    (20959, Q_SILVER_UNICORN), // Dark Guard
    (21521, Q_SILVER_UNICORN), // Brilliant Claw
    (21522, Q_SILVER_UNICORN), // Brilliant Claw
    (20576, Q_SILVER_UNICORN), // Oel Mahum Witch Doctor
    (21539, Q_SILVER_UNICORN), // Brilliant Anguish
    (21540, Q_SILVER_UNICORN), // Brilliant Anguish
    (20604, Q_BLOOD_MEDUSA),   // Lakin
    (20663, Q_BLOOD_MEDUSA),   // Hatar Hanishee
    (20678, Q_BLOOD_MEDUSA),   // Punishment of Undead
    (21003, Q_BLOOD_MEDUSA),   // Float of Grave
    (21283, Q_BLOOD_MEDUSA),   // Bandersnatch A
    (21284, Q_BLOOD_MEDUSA),   // Bandersnatch B
    (21282, Q_BLOOD_MEDUSA),   // Bandersnatch
    (20957, Q_BLOOD_MEDUSA),   // Nihil Invader
    (20587, Q_BLOOD_MEDUSA),   // Timak Orc Shaman
    (20584, Q_BLOOD_MEDUSA),   // Timak Orc Archer
    (20585, Q_BLOOD_MEDUSA),   // Timak Orc Soldier
    (21008, Q_BLOOD_MEDUSA),   // Doom Archer
    (21526, Q_BLOOD_MEDUSA),   // Brilliant Wisdom
    (21531, Q_BLOOD_MEDUSA),   // Brilliant Vengeance
    (21658, Q_BLOOD_MEDUSA),   // Brilliant Vengeance
];

const KILL_NPCS: [i32; 51] = {
    let mut ids = [0; 51];
    let mut i = 0;
    while i < 49 {
        ids[i] = KILL_DROPS[i].0;
        i += 1;
    }
    ids[49] = HARIT_LIZARDMAN_SHAMAN;
    ids[50] = HARIT_LIZARDM_MATRIARCH;
    ids
};

/// The coin trade a collector offers at the four `param2` choices, in the
/// order 42, 31, 21, 11.
enum Exchange {
    /// Two coins in for one: 10×mul of each for choice 42, 5×mul for the
    /// others. `(in_a, in_b, out)`.
    Two([(i32, i32, i32); 4]),
    /// One coin in for one: 10×mul (times `first_mul` for choice 42).
    /// `(in, out)`.
    One {
        first_mul: i64,
        trades: [(i32, i32); 4],
    },
}

/// One of the nine collectors.
struct Collector {
    npc_id: i32,
    page_prefix: &'static str,
    /// Stakes for events 6, 7 and 8 (weight points 1, 2 and 3).
    bases: [i64; 3],
    /// What a guessing game costs at choice 42: `first_a` × `first_mul`
    /// plus `first_b` (0 = none); at choices 31, 21 and 11 one coin each.
    first_a: i32,
    first_b: i32,
    first_mul: i64,
    stakes: [i32; 3],
    exchange: Exchange,
    /// The game's prize per choice, in the order 42, 31, 21, 11.
    prizes: [i32; 4],
}

const COLLECTORS: [Collector; 9] = [
    Collector {
        npc_id: PANO,
        page_prefix: "pano_q0336_",
        bases: [4, 8, 9],
        first_a: Q_SILVER_DRYAD,
        first_b: Q_SILVER_UNDINE,
        first_mul: 1,
        stakes: [Q_GOLD_GIANT, Q_SILVER_DRYAD, Q_BLOOD_BASILISK],
        exchange: Exchange::Two([
            (Q_SILVER_DRYAD, Q_SILVER_UNDINE, Q_BERETHS_SILVER_DRAGON),
            (Q_GOLD_GIANT, Q_GOLD_WYRM, Q_GOLD_DRAGON),
            (Q_SILVER_DRYAD, Q_SILVER_UNDINE, Q_SILVER_DRAGON),
            (Q_BLOOD_BASILISK, Q_BLOOD_SUCCUBUS, Q_BLOOD_DRAGON),
        ]),
        prizes: [
            Q_BERETHS_SILVER_DRAGON,
            Q_GOLD_DRAGON,
            Q_SILVER_DRAGON,
            Q_BLOOD_DRAGON,
        ],
    },
    Collector {
        npc_id: COLLOB,
        page_prefix: "collob_q0336_",
        bases: [4, 8, 9],
        first_a: Q_GOLD_WYRM,
        first_b: Q_GOLD_GIANT,
        first_mul: 1,
        stakes: [Q_GOLD_WYRM, Q_SILVER_UNDINE, Q_BLOOD_SUCCUBUS],
        exchange: Exchange::Two([
            (Q_GOLD_GIANT, Q_GOLD_WYRM, Q_BERETHS_GOLD_DRAGON),
            (Q_GOLD_GIANT, Q_GOLD_WYRM, Q_GOLD_DRAGON),
            (Q_SILVER_DRYAD, Q_SILVER_UNDINE, Q_SILVER_DRAGON),
            (Q_BLOOD_BASILISK, Q_BLOOD_SUCCUBUS, Q_BLOOD_DRAGON),
        ]),
        prizes: [
            Q_BERETHS_GOLD_DRAGON,
            Q_GOLD_DRAGON,
            Q_SILVER_DRAGON,
            Q_BLOOD_DRAGON,
        ],
    },
    Collector {
        npc_id: RAPIN,
        page_prefix: "rapin_q0336_",
        bases: [3, 7, 9],
        first_a: Q_BLOOD_WEREWOLF,
        first_b: Q_BLOOD_DREVANUL,
        first_mul: 1,
        stakes: [Q_SILVER_GOLEM, Q_SILVER_FAIRY, Q_GOLD_DRAKE],
        exchange: Exchange::Two([
            (Q_BLOOD_WEREWOLF, Q_BLOOD_DREVANUL, Q_MANAKS_BLOOD_WEREWOLF),
            (Q_SILVER_GOLEM, Q_SILVER_FAIRY, Q_SILVER_UNDINE),
            (Q_SILVER_GOLEM, Q_SILVER_FAIRY, Q_SILVER_DRYAD),
            (Q_GOLD_DRAKE, Q_GOLD_KNIGHT, Q_GOLD_WYRM),
        ]),
        prizes: [
            Q_MANAKS_BLOOD_WEREWOLF,
            Q_SILVER_UNDINE,
            Q_SILVER_DRYAD,
            Q_GOLD_WYRM,
        ],
    },
    Collector {
        npc_id: HAGGER,
        page_prefix: "hagger_q0336_",
        bases: [4, 8, 9],
        first_a: Q_SILVER_UNICORN,
        first_b: 0,
        first_mul: 2,
        stakes: [Q_BLOOD_MEDUSA, Q_SILVER_UNICORN, Q_GOLD_WYVERN],
        exchange: Exchange::One {
            first_mul: 2,
            trades: [
                (Q_SILVER_UNICORN, Q_NIAS_SILVER_FAIRY),
                (Q_BLOOD_MEDUSA, Q_BLOOD_WEREWOLF),
                (Q_SILVER_UNICORN, Q_SILVER_GOLEM),
                (Q_GOLD_WYVERN, Q_GOLD_DRAKE),
            ],
        },
        prizes: [
            Q_NIAS_SILVER_FAIRY,
            Q_BLOOD_WEREWOLF,
            Q_SILVER_GOLEM,
            Q_GOLD_DRAKE,
        ],
    },
    Collector {
        npc_id: STAN,
        page_prefix: "stan_q0336_",
        bases: [3, 7, 9],
        first_a: Q_SILVER_FAIRY,
        first_b: Q_SILVER_GOLEM,
        first_mul: 1,
        stakes: [Q_SILVER_FAIRY, Q_BLOOD_WEREWOLF, Q_GOLD_KNIGHT],
        exchange: Exchange::Two([
            (Q_SILVER_FAIRY, Q_SILVER_GOLEM, Q_MANAKS_SILVER_DRYAD),
            (Q_SILVER_FAIRY, Q_SILVER_GOLEM, Q_SILVER_DRYAD),
            (Q_BLOOD_WEREWOLF, Q_BLOOD_DREVANUL, Q_BLOOD_BASILISK),
            (Q_GOLD_KNIGHT, Q_GOLD_DRAKE, Q_GOLD_GIANT),
        ]),
        prizes: [
            Q_MANAKS_SILVER_DRYAD,
            Q_SILVER_DRYAD,
            Q_BLOOD_BASILISK,
            Q_GOLD_GIANT,
        ],
    },
    Collector {
        npc_id: RESEARCHER_LORAIN,
        page_prefix: "researcher_lorain_q0336_",
        bases: [4, 8, 9],
        first_a: Q_GOLD_WYVERN,
        first_b: 0,
        first_mul: 2,
        stakes: [Q_BLOOD_MEDUSA, Q_SILVER_UNICORN, Q_GOLD_WYVERN],
        exchange: Exchange::One {
            first_mul: 2,
            trades: [
                (Q_GOLD_WYVERN, Q_NIAS_GOLD_WYVERN),
                (Q_BLOOD_MEDUSA, Q_BLOOD_DREVANUL),
                (Q_SILVER_UNICORN, Q_SILVER_GOLEM),
                (Q_GOLD_WYVERN, Q_GOLD_KNIGHT),
            ],
        },
        prizes: [
            Q_NIAS_GOLD_WYVERN,
            Q_BLOOD_DREVANUL,
            Q_SILVER_GOLEM,
            Q_GOLD_KNIGHT,
        ],
    },
    Collector {
        npc_id: BLACKSMITH_DUNING,
        page_prefix: "blacksmith_duning_q0336_",
        bases: [3, 7, 9],
        first_a: Q_GOLD_DRAKE,
        first_b: Q_GOLD_KNIGHT,
        first_mul: 1,
        stakes: [Q_SILVER_GOLEM, Q_BLOOD_DREVANUL, Q_GOLD_DRAKE],
        exchange: Exchange::Two([
            (Q_GOLD_KNIGHT, Q_GOLD_DRAKE, Q_MANAKS_GOLD_GIANT),
            (Q_SILVER_GOLEM, Q_SILVER_FAIRY, Q_SILVER_UNDINE),
            (Q_BLOOD_DREVANUL, Q_BLOOD_WEREWOLF, Q_BLOOD_SUCCUBUS),
            (Q_GOLD_DRAKE, Q_GOLD_KNIGHT, Q_GOLD_GIANT),
        ]),
        prizes: [
            Q_MANAKS_GOLD_GIANT,
            Q_SILVER_UNDINE,
            Q_BLOOD_SUCCUBUS,
            Q_GOLD_GIANT,
        ],
    },
    Collector {
        npc_id: MAGISTER_PAGE,
        page_prefix: "magister_page_q0336_",
        bases: [4, 8, 9],
        first_a: Q_BLOOD_MEDUSA,
        first_b: 0,
        first_mul: 2,
        stakes: [Q_BLOOD_MEDUSA, Q_SILVER_UNICORN, Q_GOLD_WYVERN],
        exchange: Exchange::One {
            first_mul: 2,
            trades: [
                (Q_BLOOD_MEDUSA, Q_NIAS_BLOOD_MEDUSA),
                (Q_BLOOD_MEDUSA, Q_BLOOD_WEREWOLF),
                (Q_SILVER_UNICORN, Q_SILVER_FAIRY),
                (Q_GOLD_WYVERN, Q_GOLD_KNIGHT),
            ],
        },
        prizes: [
            Q_NIAS_BLOOD_MEDUSA,
            Q_BLOOD_WEREWOLF,
            Q_SILVER_FAIRY,
            Q_GOLD_KNIGHT,
        ],
    },
    Collector {
        npc_id: HEAD_BLACKSMITH_FERRIS,
        page_prefix: "head_blacksmith_ferris_q0336_",
        bases: [4, 8, 9],
        first_a: Q_BLOOD_BASILISK,
        first_b: Q_BLOOD_SUCCUBUS,
        first_mul: 1,
        stakes: [Q_GOLD_GIANT, Q_SILVER_DRYAD, Q_BLOOD_BASILISK],
        exchange: Exchange::Two([
            (Q_BLOOD_BASILISK, Q_BLOOD_SUCCUBUS, Q_BERETHS_BLOOD_DRAGON),
            (Q_GOLD_GIANT, Q_GOLD_WYRM, Q_GOLD_DRAGON),
            (Q_SILVER_DRYAD, Q_SILVER_UNDINE, Q_SILVER_DRAGON),
            (Q_BLOOD_BASILISK, Q_BLOOD_SUCCUBUS, Q_BLOOD_DRAGON),
        ]),
        prizes: [
            Q_BERETHS_BLOOD_DRAGON,
            Q_GOLD_DRAGON,
            Q_SILVER_DRAGON,
            Q_BLOOD_DRAGON,
        ],
    },
];

/// Sorint's equipment for coins: event, coins taken in order, reward, page.
const SORINT_TRADES: [(i32, &[(i32, i64)], i32, &str); 12] = [
    (
        20,
        &[
            (Q_BERETHS_BLOOD_DRAGON, 1),
            (Q_SILVER_DRAGON, 1),
            (Q_GOLD_WYRM, 13),
        ],
        DEMON_STAFF,
        "24a",
    ),
    (
        21,
        &[
            (Q_BERETHS_GOLD_DRAGON, 1),
            (Q_BLOOD_DRAGON, 1),
            (Q_SILVER_DRYAD, 1),
            (Q_GOLD_GIANT, 1),
        ],
        DARK_SCREAMER,
        "24b",
    ),
    (
        22,
        &[
            (Q_BERETHS_SILVER_DRAGON, 1),
            (Q_GOLD_DRAGON, 1),
            (Q_BLOOD_SUCCUBUS, 1),
            (Q_BLOOD_BASILISK, 2),
        ],
        WIDOW_MAKER,
        "24c",
    ),
    (
        23,
        &[
            (Q_GOLD_DRAGON, 1),
            (Q_SILVER_DRAGON, 1),
            (Q_BLOOD_DRAGON, 1),
            (Q_SILVER_UNDINE, 1),
        ],
        SWORD_OF_LIMIT,
        "24d",
    ),
    (24, &[(Q_MANAKS_GOLD_GIANT, 1)], DEMONS_BOOTS, "24e"),
    (
        25,
        &[(Q_MANAKS_SILVER_DRYAD, 1), (Q_SILVER_DRYAD, 1)],
        DEMONS_HOSE,
        "24f",
    ),
    (26, &[(Q_MANAKS_GOLD_GIANT, 1)], DEMONS_GLOVES, "24g"),
    (
        27,
        &[
            (Q_MANAKS_BLOOD_WEREWOLF, 1),
            (Q_GOLD_GIANT, 1),
            (Q_GOLD_WYRM, 1),
        ],
        FULL_PLATE_HELMET,
        "24h",
    ),
    (
        28,
        &[
            (Q_NIAS_BLOOD_MEDUSA, 2),
            (Q_GOLD_DRAKE, 2),
            (Q_BLOOD_DREVANUL, 2),
            (Q_GOLD_KNIGHT, 3),
        ],
        MOONSTONE_EARING,
        "24i",
    ),
    (
        29,
        &[
            (Q_NIAS_BLOOD_MEDUSA, 7),
            (Q_GOLD_KNIGHT, 5),
            (Q_BLOOD_DREVANUL, 5),
            (Q_SILVER_GOLEM, 5),
        ],
        NASSENS_EARING,
        "24j",
    ),
    (
        30,
        &[
            (Q_NIAS_GOLD_WYVERN, 5),
            (Q_SILVER_GOLEM, 4),
            (Q_GOLD_DRAKE, 4),
            (Q_BLOOD_DREVANUL, 4),
        ],
        RING_OF_BINDING,
        "24k",
    ),
    (
        31,
        &[
            (Q_NIAS_SILVER_FAIRY, 5),
            (Q_SILVER_FAIRY, 3),
            (Q_GOLD_KNIGHT, 3),
            (Q_BLOOD_DREVANUL, 3),
        ],
        NECKLACE_OF_PROTECTION,
        "24l",
    ),
];

/// Hint pages after a game is lost (weight point 0), by the hidden answer.
const HINT_PAGES: [(i32, i32); 27] = [
    (21, 23),
    (25, 24),
    (37, 25),
    (41, 26),
    (61, 27),
    (29, 28),
    (45, 29),
    (53, 30),
    (57, 31),
    (22, 32),
    (26, 33),
    (38, 34),
    (42, 35),
    (62, 36),
    (30, 37),
    (46, 38),
    (54, 39),
    (58, 40),
    (23, 41),
    (27, 42),
    (39, 43),
    (43, 44),
    (63, 45),
    (31, 46),
    (47, 47),
    (55, 48),
    (59, 49),
];

fn collector(npc_id: i32) -> Option<&'static Collector> {
    COLLECTORS.iter().find(|c| c.npc_id == npc_id)
}

fn page(c: &Collector, number: &str) -> Option<String> {
    Some(format!("{}{number}.html", c.page_prefix))
}

/// The choice (`param2`) as an index into the per-choice tables.
fn choice_index(param2: i32) -> Option<usize> {
    match param2 {
        42 => Some(0),
        31 => Some(1),
        21 => Some(2),
        11 => Some(3),
        _ => None,
    }
}

fn reset_params(ctx: &mut QuestCtx) {
    for var in [WEIGHT_POINT, PARAM_1, PARAM_2, PARAM_3, FLAG] {
        ctx.set_var(var, "0");
    }
}

fn add_to_var(ctx: &mut QuestCtx, var: &str, amount: i32) {
    let value = ctx.get_int(var) + amount;
    ctx.set_var(var, value.to_string());
}

/// Pays a game's stake and draws its hidden answer: three coins, each 1–3,
/// packed two bits apiece.
fn short_first_steps(
    ctx: &mut QuestCtx,
    c: &Collector,
    weight_point: i32,
    base: i64,
) -> Option<String> {
    let paid = match ctx.get_int(PARAM_2) {
        42 => {
            let enough_a = ctx.quest_items_count(c.first_a) >= base * c.first_mul;
            let enough_b = c.first_b == 0 || ctx.quest_items_count(c.first_b) >= base;
            if enough_a && enough_b {
                ctx.set_var(FLAG, "1");
                ctx.take_items(c.first_a, base * c.first_mul);
                if c.first_b > 0 {
                    ctx.take_items(c.first_b, base);
                }
                true
            } else {
                false
            }
        }
        param2 @ (31 | 21 | 11) => {
            let stake = c.stakes[choice_index(param2).unwrap_or(1) - 1];
            if ctx.quest_items_count(stake) >= base {
                ctx.set_var(FLAG, "1");
                ctx.take_items(stake, base);
                true
            } else {
                false
            }
        }
        _ => false,
    };
    if !paid {
        return page(c, "10");
    }
    ctx.set_var(WEIGHT_POINT, weight_point.to_string());
    let mut param1 = ctx.roll(3) + 1;
    param1 += (ctx.roll(3) + 1) * 4;
    param1 += (ctx.roll(3) + 1) * 16;
    ctx.set_var(PARAM_1, param1.to_string());
    page(c, "11")
}

/// A plain coin exchange, `mul` times over.
fn short_second_step(ctx: &mut QuestCtx, c: &Collector, mul: i64) -> Option<String> {
    let Some(index) = choice_index(ctx.get_int(PARAM_2)) else {
        return page(c, "10");
    };
    let traded = match &c.exchange {
        Exchange::Two(trades) => {
            let (a, b, out) = trades[index];
            let need = if index == 0 { 10 * mul } else { 5 * mul };
            if ctx.quest_items_count(a) >= need && ctx.quest_items_count(b) >= need {
                ctx.take_items(a, need);
                ctx.take_items(b, need);
                ctx.give_items(out, mul);
                true
            } else {
                false
            }
        }
        Exchange::One { first_mul, trades } => {
            let (coin, out) = trades[index];
            let need = if index == 0 {
                10 * mul * first_mul
            } else {
                10 * mul
            };
            if ctx.quest_items_count(coin) >= need {
                ctx.take_items(coin, need);
                ctx.give_items(out, mul);
                true
            } else {
                false
            }
        }
    };
    if !traded {
        return page(c, "10");
    }
    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
    page(c, "07")
}

/// The player's last coin of a guess (worth `flag` 1–3 in the low bits):
/// right wins the prize; wrong shows how many coins were right while
/// guesses remain, and a hint once they run out.
fn short_third_step(ctx: &mut QuestCtx, c: &Collector, flag: i32) -> Option<String> {
    ctx.set_var(PARAM_3, "0");
    add_to_var(ctx, FLAG, flag);
    let answer = ctx.get_int(PARAM_1);
    let guess = ctx.get_int(FLAG);
    let weight = ctx.get_int(WEIGHT_POINT);
    if answer == guess && weight >= 0 {
        ctx.set_var(WEIGHT_POINT, "0");
        if let Some(index) = choice_index(ctx.get_int(PARAM_2)) {
            ctx.give_items(c.prizes[index], 1);
        }
        ctx.set_var(PARAM_1, "0");
        return page(c, "20");
    }
    if weight == 0 {
        if let Some(&(_, number)) = HINT_PAGES.iter().find(|h| h.0 == answer) {
            return page(c, &number.to_string());
        }
        ctx.set_var(PARAM_1, "0");
        return None;
    }
    let right = [
        (answer % 4, guess % 4),
        (answer / 4 % 4, guess / 4 % 4),
        (answer / 16, guess / 16),
    ]
    .into_iter()
    .filter(|(a, g)| a == g)
    .count();
    ctx.set_var(PARAM_3, right.to_string());
    ctx.set_var(FLAG, "1");
    ctx.set_var(WEIGHT_POINT, (weight - 1).to_string());
    match right {
        0 => page(c, "52"),
        1 => page(c, "50"),
        2 => page(c, "51"),
        _ => None,
    }
}

/// The events every collector shares: choosing a coin kind (1–4), the menus
/// and the coins of a guess (13–18).
fn collector_common_event(
    ctx: &mut QuestCtx,
    c: &Collector,
    event_id: i32,
) -> Option<Option<String>> {
    let choose = |ctx: &mut QuestCtx, param2: i32, number: &str| {
        ctx.set_var(PARAM_2, param2.to_string());
        Some(page(c, number))
    };
    let first_coin = |ctx: &mut QuestCtx, value: i32, number: &str| {
        if ctx.get_int(FLAG) == 1 {
            ctx.set_var(FLAG, value.to_string());
            Some(page(c, number))
        } else {
            None
        }
    };
    match event_id {
        1 => choose(ctx, 11, "02"),
        2 => choose(ctx, 21, "03"),
        3 => choose(ctx, 31, "04"),
        4 => choose(ctx, 42, "05"),
        5 => Some(page(c, "06")),
        9 => Some(page(c, "53")),
        13 => first_coin(ctx, 16, "14"),
        14 => first_coin(ctx, 32, "15"),
        15 => first_coin(ctx, 48, "16"),
        16 => {
            add_to_var(ctx, FLAG, 4);
            Some(page(c, "17"))
        }
        17 => {
            add_to_var(ctx, FLAG, 8);
            Some(page(c, "18"))
        }
        18 => {
            add_to_var(ctx, FLAG, 12);
            Some(page(c, "19"))
        }
        22 => Some(page(c, "01")),
        _ => None,
    }
}

fn collector_event(ctx: &mut QuestCtx, c: &Collector, event_id: i32) -> Option<String> {
    if let Some(result) = collector_common_event(ctx, c, event_id) {
        return result;
    }
    match event_id {
        6..=8 => {
            let index = (event_id - 6) as usize;
            short_first_steps(ctx, c, event_id - 5, c.bases[index])
        }
        10 => short_second_step(ctx, c, 1),
        11 => short_second_step(ctx, c, 5),
        12 => short_second_step(ctx, c, 10),
        19..=21 => short_third_step(ctx, c, event_id - 18),
        _ => None,
    }
}

fn sorint_event(ctx: &mut QuestCtx, event_id: i32) -> Option<String> {
    let page = |name: &str| Some(format!("warehouse_keeper_sorint_q0336_{name}.html"));
    match event_id {
        1 => page("03"),
        2 => page("04"),
        3 => page("08"),
        4 => page("09"),
        5 => {
            // Moving up a rank costs one of each of six coins.
            let ranks = [
                (
                    Q_CC_MEMBERSHIP_3,
                    [
                        Q_BLOOD_DREVANUL,
                        Q_BLOOD_WEREWOLF,
                        Q_GOLD_KNIGHT,
                        Q_GOLD_DRAKE,
                        Q_SILVER_FAIRY,
                        Q_SILVER_GOLEM,
                    ],
                    Q_CC_MEMBERSHIP_2,
                    (9, "16"),
                    (8, "13"),
                ),
                (
                    Q_CC_MEMBERSHIP_2,
                    [
                        Q_BLOOD_BASILISK,
                        Q_BLOOD_SUCCUBUS,
                        Q_GOLD_GIANT,
                        Q_GOLD_WYRM,
                        Q_SILVER_UNDINE,
                        Q_SILVER_DRYAD,
                    ],
                    Q_CC_MEMBERSHIP_1,
                    (11, "17"),
                    (10, "14"),
                ),
            ];
            for (membership, coins, next, (done_cond, done_page), (short_cond, short_page)) in ranks
            {
                if !ctx.has_quest_items(&[membership]) {
                    continue;
                }
                if ctx.has_quest_items(&coins) {
                    ctx.set_cond(done_cond, false);
                    ctx.take_items(membership, -1);
                    for coin in coins {
                        ctx.take_items(coin, 1);
                    }
                    ctx.give_items(next, 1);
                    return page(done_page);
                }
                ctx.set_cond(short_cond, false);
                return page(short_page);
            }
            if ctx.has_quest_items(&[Q_CC_MEMBERSHIP_1]) {
                return page("15");
            }
            None
        }
        6 => page("18"),
        7 => page("19"),
        8 => page("20"),
        9 => page("21"),
        10 => {
            if ctx.cond() < 6 {
                ctx.set_cond(6, false);
            }
            page("22")
        }
        11 => {
            if ctx.cond() < 5 {
                ctx.set_cond(5, false);
            }
            page("23")
        }
        100 => {
            ctx.take_items(Q_CC_MEMBERSHIP_1, -1);
            ctx.take_items(Q_CC_MEMBERSHIP_2, -1);
            ctx.take_items(Q_CC_MEMBERSHIP_3, -1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_FINISH);
            ctx.exit_quest(true, false);
            page("18a")
        }
        _ => {
            let &(_, coins, reward, name) = SORINT_TRADES.iter().find(|t| t.0 == event_id)?;
            if !coins
                .iter()
                .all(|&(coin, count)| ctx.quest_items_count(coin) >= count)
            {
                return page("24");
            }
            for &(coin, count) in coins {
                ctx.take_items(coin, count);
            }
            ctx.give_items(reward, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
            page(name)
        }
    }
}

fn bernard_event(ctx: &mut QuestCtx, event_id: i32) -> Option<String> {
    let page = |name: &str| Some(format!("union_president_bernard_q0336_{name}.html"));
    match event_id {
        1 => page("02"),
        2 | 3 => {
            ctx.set_memo_state(2);
            ctx.set_cond(2, false);
            page(if event_id == 2 { "03" } else { "04" })
        }
        4 => {
            ctx.set_cond(7, false);
            page("06")
        }
        _ => None,
    }
}

pub struct Q00336CoinsOfMagic;

impl QuestScript for Q00336CoinsOfMagic {
    fn id(&self) -> i32 {
        336
    }

    fn name(&self) -> &'static str {
        "Q00336_CoinsOfMagic"
    }

    fn description(&self) -> &'static str {
        "Coins of Magic"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00336_CoinsOfMagic"
    }

    fn start_npcs(&self) -> &[i32] {
        &[WAREHOUSE_KEEPER_SORINT]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[
            PANO,
            COLLOB,
            RAPIN,
            HAGGER,
            STAN,
            RESEARCHER_LORAIN,
            BLACKSMITH_DUNING,
            MAGISTER_PAGE,
            UNION_PRESIDENT_BERNARD,
            HEAD_BLACKSMITH_FERRIS,
        ]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[
            Q_COIN_DIAGRAM,
            Q_KALDIS_GOLD_DRAGON,
            Q_CC_MEMBERSHIP_1,
            Q_CC_MEMBERSHIP_2,
            Q_CC_MEMBERSHIP_3,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return None;
        }
        if event == "QUEST_ACCEPTED" {
            if !ctx.is_created() {
                return None;
            }
            if !ctx.has_quest_items(&[Q_COIN_DIAGRAM]) {
                ctx.give_items(Q_COIN_DIAGRAM, 1);
            }
            ctx.set_memo_state(1);
            ctx.start_quest();
            return Some("warehouse_keeper_sorint_q0336_05.htm".into());
        }
        if event.contains(".htm") {
            return Some(event.to_string());
        }
        // Any other event has no page.
        let event_id: i32 = event.parse().ok()?;
        match ctx.npc_id {
            UNION_PRESIDENT_BERNARD => bernard_event(ctx, event_id),
            WAREHOUSE_KEEPER_SORINT => sorint_event(ctx, event_id),
            npc_id => collector(npc_id).and_then(|c| collector_event(ctx, c, event_id)),
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        let m1 = ctx.has_quest_items(&[Q_CC_MEMBERSHIP_1]);
        let m2 = ctx.has_quest_items(&[Q_CC_MEMBERSHIP_2]);
        let m3 = ctx.has_quest_items(&[Q_CC_MEMBERSHIP_3]);
        let npc_id = ctx.npc_id;
        // Which ranks each collector deals with, and which get the
        // "not yet" page.
        let (deals, refuses) = match npc_id {
            PANO | COLLOB | HEAD_BLACKSMITH_FERRIS => (m1, m2 || m3),
            RAPIN | STAN | BLACKSMITH_DUNING => (m1 || m2, m3),
            HAGGER | MAGISTER_PAGE | RESEARCHER_LORAIN => (m1 || m2 || m3, false),
            _ => (false, false),
        };
        if let Some(c) = collector(npc_id) {
            if deals {
                reset_params(ctx);
                return page(c, "01");
            }
            if refuses {
                return page(c, "54");
            }
            return Some(htmltext);
        }
        let memo = ctx.memo_state();
        match npc_id {
            UNION_PRESIDENT_BERNARD => {
                if memo == 1 && ctx.has_quest_items(&[Q_COIN_DIAGRAM]) {
                    return Some("union_president_bernard_q0336_01.html".into());
                }
                if memo >= 3 {
                    return Some("union_president_bernard_q0336_05.html".into());
                }
                if memo == 2 {
                    return Some("union_president_bernard_q0336_02a.html".into());
                }
            }
            WAREHOUSE_KEEPER_SORINT => {
                if ctx.is_created() {
                    let page = if ctx.player_level() < MIN_LEVEL {
                        "01"
                    } else {
                        "02"
                    };
                    return Some(format!("warehouse_keeper_sorint_q0336_{page}.htm"));
                }
                if ctx.state() == state::STARTED {
                    let kaldis = ctx.has_quest_items(&[Q_KALDIS_GOLD_DRAGON]);
                    let early = memo == 1 || memo == 2;
                    if !kaldis && early {
                        return Some("warehouse_keeper_sorint_q0336_06.html".into());
                    }
                    if kaldis && early {
                        ctx.give_items(Q_CC_MEMBERSHIP_3, 1);
                        ctx.take_items(Q_COIN_DIAGRAM, -1);
                        ctx.take_items(Q_KALDIS_GOLD_DRAGON, -1);
                        ctx.set_memo_state(3);
                        ctx.set_cond(4, false);
                        return Some("warehouse_keeper_sorint_q0336_07.html".into());
                    }
                    if memo == 3 {
                        let page = if m3 {
                            "10"
                        } else if m2 {
                            "11"
                        } else if m1 {
                            "12"
                        } else {
                            return Some(htmltext);
                        };
                        return Some(format!("warehouse_keeper_sorint_q0336_{page}.html"));
                    }
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc_id = ctx.npc_id;
        if npc_id == HARIT_LIZARDMAN_SHAMAN || npc_id == HARIT_LIZARDM_MATRIARCH {
            if let Some(oid) = ctx.random_party_member_memo_weighted(2, Some(Q_KALDIS_GOLD_DRAGON))
                && ctx.roll_bool()
            {
                ctx.retarget(oid);
                ctx.give_item_randomly(Q_KALDIS_GOLD_DRAGON, 1, 0, 1.0, true);
                ctx.set_cond(3, false);
            }
            return;
        }
        let Some(oid) = ctx.random_party_member_memo_weighted(3, None) else {
            return;
        };
        if let Some(&(_, coin)) = KILL_DROPS.iter().find(|d| d.0 == npc_id)
            && ctx.roll_bool()
        {
            ctx.retarget(oid);
            ctx.give_item_randomly(coin, 1, 0, 1.0, true);
        }
    }
}
