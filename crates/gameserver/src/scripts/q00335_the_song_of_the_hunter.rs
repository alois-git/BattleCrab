//! Quest 335: Song of the Hunter.
//!
//! Tor's hunting requests. The quest state is created on the first talk.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const GREY: i32 = 30744;
const TOR: i32 = 30745;
const CYBELLIN: i32 = 30746;
// Monsters
const BREKA_ORC_WARRIOR: i32 = 20271;
const WINDSUS: i32 = 20553;
const TARLK_BUGBEAR_WARRIOR: i32 = 20571;
const BREKA_OVERLORD_HAKA: i32 = 27140;
const BREKA_OVERLORD_JAKA: i32 = 27141;
const BREKA_OVERLORD_MARKA: i32 = 27142;
const WINDSUS_ALEPH: i32 = 27143;
const TARLK_RAIDER_ATHU: i32 = 27144;
const TARLK_RAIDER_LANKA: i32 = 27145;
const TARLK_RAIDER_TRISKA: i32 = 27146;
const TARLK_RAIDER_MOTURA: i32 = 27147;
const TARLK_RAIDER_KALATH: i32 = 27148;
const GREMLIN_FILCHER: i32 = 27149;
const ANCIENT_EMPIRE_ROBBER: i32 = 27150;
// Items
const CYBELLINS_DAGGER: i32 = 3471;
const CIRCLE_HUNTER_LICENSE1: i32 = 3692;
const CIRCLE_HUNTER_LICENSE2: i32 = 3693;
const LAUREL_LEAF_PIN: i32 = 3694;
const TEST_INSTRUCTIONS1: i32 = 3695;
const TEST_INSTRUCTIONS2: i32 = 3696;
const CYBELLINS_REQUEST: i32 = 3697;
const GUARDIAN_BASILISK_SCALE: i32 = 3709;
const KARUT_WEED: i32 = 3710;
const HAKAS_HEAD: i32 = 3711;
const JAKAS_HEAD: i32 = 3712;
const MARKAS_HEAD: i32 = 3713;
const WINDSUS_ALEPH_SKIN: i32 = 3714;
const INDIGO_RUNESTONE: i32 = 3715;
const SPORESEA_SEED: i32 = 3716;
const TIMAK_ORC_TOTEM: i32 = 3717;
const TRISALIM_SILK: i32 = 3718;
const AMBROSIUS_FRUIT: i32 = 3719;
const BALEFIRE_CRYSTAL: i32 = 3720;
const IMPERIAL_ARROWHEAD: i32 = 3721;
const ATHUS_HEAD: i32 = 3722;
const LANKAS_HEAD: i32 = 3723;
const TRISKAS_HEAD: i32 = 3724;
const MOTURAS_HEAD: i32 = 3725;
const KALATHS_HEAD: i32 = 3726;
const SPAWN_DESPAWN_MS: u64 = 300_000;

/// Cybellin's blood crystals, by level 0 (broken) to 10.
const BLOOD_CRYSTALS: [i32; 11] = [
    3708, 3698, 3699, 3700, 3701, 3702, 3703, 3704, 3705, 3706, 3707,
];
const BLOOD_CRYSTAL_LIZARDMEN: [i32; 7] = [20578, 20579, 20581, 20582, 20641, 20642, 20643];

/// A test goal: the items counted together, how many are needed, and the
/// monsters that drop the first item with their chance of 100.
struct Goal {
    items: &'static [i32],
    needed: i64,
    drops: &'static [(i32, i32)],
}

const FIRST_CIRCLE: [Goal; 6] = [
    Goal {
        items: &[GUARDIAN_BASILISK_SCALE],
        needed: 40,
        drops: &[(20550, 75)],
    },
    Goal {
        items: &[KARUT_WEED],
        needed: 20,
        drops: &[(20581, 50)],
    },
    Goal {
        items: &[HAKAS_HEAD, JAKAS_HEAD, MARKAS_HEAD],
        needed: 3,
        drops: &[],
    },
    Goal {
        items: &[WINDSUS_ALEPH_SKIN],
        needed: 1,
        drops: &[(WINDSUS_ALEPH, 100)],
    },
    Goal {
        items: &[INDIGO_RUNESTONE],
        needed: 20,
        drops: &[(20563, 50), (20565, 50)],
    },
    Goal {
        items: &[SPORESEA_SEED],
        needed: 30,
        drops: &[(20555, 70)],
    },
];
const SECOND_CIRCLE: [Goal; 6] = [
    Goal {
        items: &[TIMAK_ORC_TOTEM],
        needed: 20,
        drops: &[(20586, 50)],
    },
    Goal {
        items: &[TRISALIM_SILK],
        needed: 20,
        drops: &[(20560, 50), (20561, 50)],
    },
    Goal {
        items: &[AMBROSIUS_FRUIT],
        needed: 30,
        drops: &[(20591, 75), (20597, 75)],
    },
    Goal {
        items: &[BALEFIRE_CRYSTAL],
        needed: 20,
        drops: &[(20675, 50)],
    },
    Goal {
        items: &[IMPERIAL_ARROWHEAD],
        needed: 20,
        drops: &[(20660, 50)],
    },
    Goal {
        items: &[
            ATHUS_HEAD,
            LANKAS_HEAD,
            TRISKAS_HEAD,
            MOTURAS_HEAD,
            KALATHS_HEAD,
        ],
        needed: 5,
        drops: &[],
    },
];

/// One of Tor's hunting requests: the paper, the item he wants and how many, the adena he
/// pays, the text in the list, the drops (monster and chance) and the spawns (killed
/// monster, spawned monster, chance). Chances are out of 100. A drop chance of 150 gives
/// one item for sure and a second one half of the time.
struct Request {
    id: i32,
    item: i32,
    count: i64,
    reward_adena: i64,
    text: &'static str,
    drops: &'static [(i32, i32)],
    spawns: &'static [(i32, i32, i32)],
}

const fn req(
    id: i32,
    item: i32,
    count: i64,
    reward_adena: i64,
    text: &'static str,
    drops: &'static [(i32, i32)],
    spawns: &'static [(i32, i32, i32)],
) -> Request {
    Request {
        id,
        item,
        count,
        reward_adena,
        text,
        drops,
        spawns,
    }
}

const REQUESTS1: [Request; 21] = [
    req(
        3727,
        3769,
        40,
        2090,
        "C: 40 Totems of Kadesh",
        &[(20578, 80), (20579, 83)],
        &[],
    ),
    req(
        3728,
        3770,
        50,
        6340,
        "C: 50 Jade Necklaces of Timak",
        &[(20586, 89), (20588, 100)],
        &[],
    ),
    req(
        3729,
        3771,
        50,
        9480,
        "C: 50 Enchanted Golem Shards",
        &[(20565, 100)],
        &[],
    ),
    req(
        3730,
        3772,
        30,
        9110,
        "C: 30 Pieces Monster Eye Meat",
        &[(20556, 50)],
        &[],
    ),
    req(
        3731,
        3773,
        40,
        8690,
        "C: 40 Eggs of Dire Wyrm",
        &[(20557, 80)],
        &[],
    ),
    req(
        3732,
        3774,
        100,
        9480,
        "C: 100 Claws of Guardian Basilisk",
        &[(20550, 150)],
        &[],
    ),
    req(
        3733,
        3775,
        50,
        11280,
        "C: 50 Revenant Chains",
        &[(20552, 100)],
        &[],
    ),
    req(
        3734,
        3776,
        30,
        9640,
        "C: 30 Windsus Tusks",
        &[(WINDSUS, 50)],
        &[],
    ),
    req(
        3735,
        3777,
        100,
        9180,
        "C: 100 Skulls of Grandis",
        &[(20554, 200)],
        &[],
    ),
    req(
        3736,
        3778,
        50,
        5160,
        "C: 50 Taik Obsidian Amulets",
        &[(20631, 100), (20632, 93)],
        &[],
    ),
    req(
        3737,
        3779,
        30,
        3140,
        "C: 30 Heads of Karul Bugbear",
        &[(20600, 50)],
        &[],
    ),
    req(
        3738,
        3780,
        40,
        3160,
        "C: 40 Ivory Charms of Tamlin",
        &[(20601, 62), (20602, 80)],
        &[],
    ),
    req(
        3739,
        3781,
        1,
        6370,
        "B: Situation Preparation - Leto Chief",
        &[(27157, 100)],
        &[(20582, 27157, 10)],
    ),
    req(
        3740,
        3782,
        50,
        19080,
        "B: 50 Enchanted Gargoyle Horns",
        &[(20567, 50)],
        &[],
    ),
    req(
        3741,
        3783,
        50,
        17730,
        "B: 50 Coiled Serpent Totems",
        &[(20269, 93), (BREKA_ORC_WARRIOR, 100)],
        &[],
    ),
    req(
        3742,
        3784,
        1,
        5790,
        "B: Situation Preparation - Sorcerer Catch of Leto",
        &[(27156, 100)],
        &[(20581, 27156, 10)],
    ),
    req(
        3743,
        3785,
        1,
        8560,
        "B: Situation Preparation - Timak Raider Kaikee",
        &[(27158, 100)],
        &[(20586, 27158, 10)],
    ),
    req(
        3744,
        3786,
        30,
        8320,
        "B: 30 Kronbe Venom Sacs",
        &[(20603, 50)],
        &[],
    ),
    req(
        3745,
        3787,
        30,
        30310,
        "A: 30 Eva's Charm",
        &[(20562, 50)],
        &[],
    ),
    req(
        3746,
        3788,
        1,
        27540,
        "A: Titan's Tablet",
        &[(27160, 100)],
        &[(20554, 27160, 10)],
    ),
    req(
        3747,
        3789,
        1,
        20560,
        "A: Book of Shunaiman",
        &[(27164, 100)],
        &[(20600, 27164, 10)],
    ),
];
const REQUESTS2: [Request; 21] = [
    req(
        3748,
        3790,
        40,
        6850,
        "C: 40 Rotting Tree Spores",
        &[(20558, 67)],
        &[],
    ),
    req(
        3749,
        3791,
        40,
        7250,
        "C: 40 Trisalim Venom Sacs",
        &[(20560, 66), (20561, 75)],
        &[],
    ),
    req(
        3750,
        3792,
        50,
        7160,
        "C: 50 Totems of Taik Orc",
        &[(20633, 53), (20634, 99)],
        &[],
    ),
    req(
        3751,
        3793,
        40,
        6580,
        "C: 40 Harit Barbed Necklaces",
        &[(20641, 88), (20642, 88), (20643, 91)],
        &[],
    ),
    req(
        3752,
        3794,
        20,
        10100,
        "C: 20 Coins of Ancient Empire",
        &[(20661, 50), (20662, 52), (GREMLIN_FILCHER, 300)],
        &[(20661, GREMLIN_FILCHER, 5), (20662, GREMLIN_FILCHER, 5)],
    ),
    req(
        3753,
        3795,
        30,
        13000,
        "C: 30 Skins of Farkran",
        &[(20667, 90)],
        &[],
    ),
    req(
        3754,
        3796,
        40,
        7660,
        "C: 40 Tempest Shards",
        &[(20589, 49), (GREMLIN_FILCHER, 500)],
        &[(20589, GREMLIN_FILCHER, 5)],
    ),
    req(
        3755,
        3797,
        40,
        7660,
        "C: 40 Tsunami Shards",
        &[(20590, 51), (GREMLIN_FILCHER, 500)],
        &[(20590, GREMLIN_FILCHER, 5)],
    ),
    req(
        3756,
        3798,
        40,
        11260,
        "C: 40 Manes of Pan Ruem",
        &[(20592, 80), (20598, 100)],
        &[],
    ),
    req(
        3757,
        3799,
        40,
        7660,
        "C: 40 Hamadryad Shard",
        &[(20594, 64), (GREMLIN_FILCHER, 500)],
        &[(20594, GREMLIN_FILCHER, 5)],
    ),
    req(
        3758,
        3800,
        30,
        8810,
        "C: 30 Manes of Vanor Silenos",
        &[(20682, 70), (20683, 85), (20684, 90)],
        &[],
    ),
    req(
        3759,
        3801,
        30,
        7350,
        "C: 30 Totems of Tarlk Bugbears",
        &[(TARLK_BUGBEAR_WARRIOR, 63)],
        &[],
    ),
    req(
        3760,
        3802,
        1,
        8760,
        "B: Situation Preparation - Overlord Okun of Timak",
        &[(27159, 100)],
        &[(20588, 27159, 10)],
    ),
    req(
        3761,
        3803,
        1,
        9380,
        "B: Situation Preparation - Overlord Kakran of Taik",
        &[(27161, 100)],
        &[(20634, 27161, 10)],
    ),
    req(
        3762,
        3804,
        40,
        17820,
        "B: 40 Narcissus Soulstones",
        &[(20639, 86), (GREMLIN_FILCHER, 500)],
        &[(20639, GREMLIN_FILCHER, 5)],
    ),
    req(
        3763,
        3805,
        20,
        17540,
        "B: 20 Eyes of Deprived",
        &[(20664, 77)],
        &[],
    ),
    req(
        3764,
        3806,
        20,
        14160,
        "B: 20 Unicorn Horns",
        &[(20593, 68), (20599, 86)],
        &[],
    ),
    req(
        3765,
        3807,
        1,
        15960,
        "B: Golden Mane of Silenos",
        &[(27163, 100)],
        &[(20686, 27163, 10)],
    ),
    req(
        3766,
        3808,
        20,
        39100,
        "A: 20 Skulls of Executed Person",
        &[(20659, 73)],
        &[],
    ),
    req(
        3767,
        3809,
        1,
        39550,
        "A: Bust of Travis",
        &[(27162, 100)],
        &[(20662, 27162, 10)],
    ),
    req(
        3768,
        3810,
        10,
        41200,
        "A: 10 Swords of Cadmus",
        &[(20676, 64)],
        &[],
    ),
];

/// Every monster any part of the quest listens to, built once.
fn kill_ids() -> &'static [i32] {
    static IDS: std::sync::OnceLock<Vec<i32>> = std::sync::OnceLock::new();
    IDS.get_or_init(|| {
        let mut ids = vec![
            BREKA_OVERLORD_HAKA,
            BREKA_OVERLORD_JAKA,
            BREKA_OVERLORD_MARKA,
            TARLK_RAIDER_ATHU,
            TARLK_RAIDER_LANKA,
            TARLK_RAIDER_TRISKA,
            TARLK_RAIDER_MOTURA,
            TARLK_RAIDER_KALATH,
        ];
        ids.extend(BLOOD_CRYSTAL_LIZARDMEN);
        for goal in FIRST_CIRCLE.iter().chain(&SECOND_CIRCLE) {
            ids.extend(goal.drops.iter().map(|d| d.0));
        }
        for r in REQUESTS1.iter().chain(&REQUESTS2) {
            ids.extend(r.drops.iter().map(|d| d.0));
            ids.extend(r.spawns.iter().map(|s| s.0));
        }
        ids.sort_unstable();
        ids.dedup();
        ids
    })
}

fn quest_item_ids() -> &'static [i32] {
    static IDS: std::sync::OnceLock<Vec<i32>> = std::sync::OnceLock::new();
    IDS.get_or_init(|| {
        let mut ids = Vec::new();
        for goal in FIRST_CIRCLE.iter().chain(&SECOND_CIRCLE) {
            ids.extend(goal.items);
        }
        for r in REQUESTS1.iter().chain(&REQUESTS2) {
            ids.push(r.id);
            ids.push(r.item);
        }
        ids.extend([
            CIRCLE_HUNTER_LICENSE1,
            CIRCLE_HUNTER_LICENSE2,
            LAUREL_LEAF_PIN,
            TEST_INSTRUCTIONS1,
            TEST_INSTRUCTIONS2,
            CYBELLINS_REQUEST,
            CYBELLINS_DAGGER,
        ]);
        ids.extend(BLOOD_CRYSTALS);
        ids
    })
}

fn has(ctx: &QuestCtx, item: i32) -> bool {
    ctx.quest_items_count(item) > 0
}

/// How many goals of a circle are met.
fn goals_met(ctx: &QuestCtx, goals: &[Goal]) -> usize {
    goals
        .iter()
        .filter(|g| {
            g.items
                .iter()
                .map(|&i| ctx.quest_items_count(i))
                .sum::<i64>()
                >= g.needed
        })
        .count()
}

fn take_goal_items(ctx: &mut QuestCtx, goals: &[Goal]) {
    for goal in goals {
        for &item in goal.items {
            ctx.take_items(item, -1);
        }
    }
}

/// The highest blood crystal held, `None` without any.
fn blood_crystal_level(ctx: &QuestCtx) -> Option<usize> {
    (0..BLOOD_CRYSTALS.len())
        .rev()
        .find(|&i| has(ctx, BLOOD_CRYSTALS[i]))
}

fn take_blood_crystals(ctx: &mut QuestCtx) {
    for crystal in BLOOD_CRYSTALS {
        ctx.take_items(crystal, -1);
    }
}

/// Cybellin buys a crystal of level 2 or more: 3400 adena, doubled per
/// level above 2.
fn blood_crystal_to_adena(ctx: &mut QuestCtx, level: Option<usize>) -> bool {
    let Some(level) = level.filter(|&l| l >= 2) else {
        return false;
    };
    take_blood_crystals(ctx);
    ctx.give_adena(3400 * (1 << (level - 2)), true);
    true
}

/// Packs up to six values of 5 bits each. The first is in the highest bits.
fn pack_list(list: &[i32; 5]) -> i32 {
    list.iter()
        .chain(&[0])
        .fold(0, |packed, &v| (packed << 5) + v)
}

fn unpack_list(packed: i32) -> [usize; 6] {
    let mut out = [0; 6];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = ((packed >> (5 * (5 - i))) & 31) as usize;
    }
    out
}

/// Draws Tor's five offers, unless a list is already drawn: request indexes
/// 0–11 are grade C, 12–17 grade B, 18–20 grade A. More laurel pins bring
/// better offers.
fn gen_list(ctx: &mut QuestCtx) {
    if ctx.get_var("list").is_some_and(|l| !l.is_empty()) {
        return;
    }
    let pins = ctx.quest_items_count(LAUREL_LEAF_PIN);
    let mut list = loop {
        let offers = draw_offers(ctx, pins);
        let is_repeated = (1..offers.len()).any(|i| offers[..i].contains(&offers[i]));
        if !is_repeated {
            break offers;
        }
    };
    list.sort_unstable();
    ctx.set_var("list", pack_list(&list).to_string());
}

fn draw_offers(ctx: &mut QuestCtx, pins: i64) -> [i32; 5] {
    let mut list = [0; 5];
    if pins < 4 {
        if pins == 0 || ctx.roll(100) < 80 {
            for slot in &mut list {
                *slot = ctx.roll(12);
            }
        } else {
            list[0] = 12 + ctx.roll(6);
            list[1] = ctx.roll(12);
            list[2] = ctx.roll(6);
            list[3] = 6 + ctx.roll(6);
            list[4] = ctx.roll(12);
        }
    } else {
        list[0] = if ctx.roll(100) < 20 {
            12 + ctx.roll(6)
        } else {
            ctx.roll(12)
        };
        list[1] = if ctx.roll(100) < 5 {
            18 + ctx.roll(3)
        } else {
            ctx.roll(12)
        };
        list[2] = ctx.roll(6);
        list[3] = 6 + ctx.roll(6);
        list[4] = ctx.roll(12);
    }
    list
}

/// Tor's page with the five requests.
fn format_list(ctx: &QuestCtx, requests: &[Request]) -> String {
    let mut result = String::from(
        "<html><head><body>Guild Member Tor:<br>%reply%<br>%reply%<br>%reply%<br>%reply%<br>%reply%<br></body></html>",
    );
    for index in unpack_list(ctx.get_int("list")) {
        let r = &requests[index];
        let link = format!(
            "<a action=\"bypass Script Q00335_TheSongOfTheHunter 30745-request-{}\">{}</a>",
            r.id, r.text
        );
        result = result.replacen("%reply%", &link, 1);
    }
    result
}

fn current_request(ctx: &QuestCtx, requests: &'static [Request]) -> Option<&'static Request> {
    requests.iter().find(|r| has(ctx, r.id))
}

fn is_valid_request(id: i32) -> bool {
    REQUESTS1.iter().chain(&REQUESTS2).any(|r| r.id == id)
}

/// Pays a finished request: a laurel pin and the adena, and a fresh list.
fn complete(ctx: &mut QuestCtx, r: &Request) -> bool {
    if ctx.quest_items_count(r.item) < r.count {
        return false;
    }
    ctx.take_items(r.id, -1);
    ctx.take_items(r.item, -1);
    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
    ctx.give_items(LAUREL_LEAF_PIN, 1);
    ctx.give_adena(r.reward_adena, true);
    ctx.unset("list");
    true
}

/// Spawns the NPC for 5 minutes at the killed monster.
fn spawn_at_npc(ctx: &mut QuestCtx, npc_id: i32) {
    let npc = ctx.npc;
    if let Some((x, y, z)) = ctx.npc_xyz(npc) {
        let heading = ctx.npc_heading(npc);
        ctx.add_spawn(npc_id, x, y, z, heading, true, SPAWN_DESPAWN_MS);
    }
}

/// The first head not yet held whose 10% roll passes spawns its leader.
fn spawn_leader(ctx: &mut QuestCtx, leaders: &[(i32, i32)]) {
    for &(head, leader) in leaders {
        if !has(ctx, head) && ctx.roll(100) < 10 {
            spawn_at_npc(ctx, leader);
            return;
        }
    }
}

const BREKA_LEADERS: [(i32, i32); 3] = [
    (HAKAS_HEAD, BREKA_OVERLORD_HAKA),
    (JAKAS_HEAD, BREKA_OVERLORD_JAKA),
    (MARKAS_HEAD, BREKA_OVERLORD_MARKA),
];
const TARLK_LEADERS: [(i32, i32); 5] = [
    (ATHUS_HEAD, TARLK_RAIDER_ATHU),
    (LANKAS_HEAD, TARLK_RAIDER_LANKA),
    (TRISKAS_HEAD, TARLK_RAIDER_TRISKA),
    (MOTURAS_HEAD, TARLK_RAIDER_MOTURA),
    (KALATHS_HEAD, TARLK_RAIDER_KALATH),
];

pub struct Q00335TheSongOfTheHunter;

impl QuestScript for Q00335TheSongOfTheHunter {
    fn id(&self) -> i32 {
        335
    }

    fn name(&self) -> &'static str {
        "Q00335_TheSongOfTheHunter"
    }

    fn description(&self) -> &'static str {
        "Song of the Hunter"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00335_TheSongOfTheHunter"
    }

    fn start_npcs(&self) -> &[i32] {
        &[GREY]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[GREY, CYBELLIN, TOR]
    }

    fn kill_npcs(&self) -> &[i32] {
        kill_ids()
    }

    fn quest_items(&self) -> &[i32] {
        quest_item_ids()
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        let mut htmltext = event.to_string();
        let qs_state = ctx.state();
        let level2 = qs_state == state::STARTED;
        match event {
            "30744_03.htm" => {
                if qs_state == state::CREATED {
                    if !has(ctx, TEST_INSTRUCTIONS1) {
                        ctx.give_items(TEST_INSTRUCTIONS1, 1);
                    }
                    ctx.start_quest();
                }
            }
            "30744_09.htm" => {
                if level2 {
                    if current_request(ctx, &REQUESTS1).is_some() {
                        return Some("30744_09a.htm".into());
                    }
                    if !has(ctx, TEST_INSTRUCTIONS2) {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                        ctx.give_items(TEST_INSTRUCTIONS2, 1);
                    }
                }
            }
            "30744_16.htm" => {
                if level2 {
                    if ctx.quest_items_count(LAUREL_LEAF_PIN) >= 20 {
                        ctx.give_adena(20000, true);
                        htmltext = "30744_17.htm".into();
                    }
                    ctx.exit_quest(true, true);
                }
            }
            "30746_03.htm" => {
                if level2 {
                    if !has(ctx, CIRCLE_HUNTER_LICENSE1) && !has(ctx, CIRCLE_HUNTER_LICENSE2) {
                        return None;
                    }
                    for item in [CYBELLINS_DAGGER, CYBELLINS_REQUEST] {
                        if !has(ctx, item) {
                            ctx.give_items(item, 1);
                        }
                    }
                    take_blood_crystals(ctx);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                    ctx.give_items(BLOOD_CRYSTALS[1], 1);
                }
            }
            "30746_06.htm" => {
                let level = blood_crystal_level(ctx);
                if level2 && !blood_crystal_to_adena(ctx, level) {
                    return None;
                }
            }
            "30746_10.htm" => {
                if level2 {
                    ctx.take_items(CYBELLINS_DAGGER, -1);
                    ctx.take_items(CYBELLINS_REQUEST, -1);
                    take_blood_crystals(ctx);
                }
            }
            "30745_02.htm" => {
                if level2 && has(ctx, TEST_INSTRUCTIONS2) {
                    return Some("30745_03.htm".into());
                }
            }
            "30745_05b.htm" => {
                if level2 {
                    if has(ctx, LAUREL_LEAF_PIN) {
                        ctx.take_items(LAUREL_LEAF_PIN, 1);
                    }
                    for r in REQUESTS1.iter().chain(&REQUESTS2) {
                        ctx.take_items(r.id, -1);
                        ctx.take_items(r.item, -1);
                    }
                }
            }
            _ if level2 => {
                if event == "30745-list1" {
                    gen_list(ctx);
                    return Some(format_list(ctx, &REQUESTS1));
                }
                if event == "30745-list2" {
                    gen_list(ctx);
                    return Some(format_list(ctx, &REQUESTS2));
                }
                if let Some(id) = event.strip_prefix("30745-request-") {
                    // Any request is handed out, even one that is not on the list, and as
                    // often as the player asks.
                    let request_id = id.parse::<i32>().ok().filter(|&id| is_valid_request(id))?;
                    ctx.give_items(request_id, 1);
                    return Some(format!("30745-{request_id}.htm"));
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        let qs_state = ctx.state();
        let npc_id = ctx.npc_id;
        if qs_state == state::CREATED {
            if npc_id != GREY {
                return Some(htmltext);
            }
            if ctx.player_level() < 35 {
                ctx.exit_quest(true, false);
                return Some("30744_01.htm".into());
            }
            ctx.set_cond(0, false);
            ctx.unset("list");
            return Some("30744_02.htm".into());
        }
        if qs_state != state::STARTED {
            return Some(htmltext);
        }
        let license1 = has(ctx, CIRCLE_HUNTER_LICENSE1);
        let license2 = has(ctx, CIRCLE_HUNTER_LICENSE2);
        match npc_id {
            GREY => {
                if has(ctx, TEST_INSTRUCTIONS1) {
                    if goals_met(ctx, &FIRST_CIRCLE) < 3 {
                        return Some("30744_05.htm".into());
                    }
                    take_goal_items(ctx, &FIRST_CIRCLE);
                    ctx.take_items(TEST_INSTRUCTIONS1, -1);
                    ctx.give_items(CIRCLE_HUNTER_LICENSE1, 1);
                    ctx.set_cond(2, true);
                    return Some("30744_06.htm".into());
                }
                if license1 {
                    if ctx.player_level() < 45 {
                        return Some("30744_07.htm".into());
                    }
                    if !has(ctx, TEST_INSTRUCTIONS2) {
                        return Some("30744_08.htm".into());
                    }
                }
                if has(ctx, TEST_INSTRUCTIONS2) {
                    if goals_met(ctx, &SECOND_CIRCLE) < 3 {
                        return Some("30744_11.htm".into());
                    }
                    take_goal_items(ctx, &SECOND_CIRCLE);
                    ctx.take_items(TEST_INSTRUCTIONS2, -1);
                    ctx.take_items(CIRCLE_HUNTER_LICENSE1, -1);
                    ctx.give_items(CIRCLE_HUNTER_LICENSE2, 1);
                    ctx.set_cond(3, true);
                    return Some("30744_12.htm".into());
                } else if license2 {
                    return Some("30744_14.htm".into());
                }
            }
            CYBELLIN => {
                if !license1 && !license2 {
                    return Some("30746_01.htm".into());
                }
                if !has(ctx, CYBELLINS_REQUEST) {
                    return Some("30746_02.htm".into());
                }
                let level = blood_crystal_level(ctx);
                match level {
                    None => return Some("30746_08.htm".into()),
                    Some(0) => return Some("30746_09.htm".into()),
                    Some(1) => return Some("30746_04.htm".into()),
                    Some(2..10) => return Some("30746_05.htm".into()),
                    _ => {
                        if blood_crystal_to_adena(ctx, level) {
                            return Some("30746_05a.htm".into());
                        }
                    }
                }
            }
            TOR => {
                if !license1 && !license2 {
                    return Some("30745_01a.htm".into());
                }
                if license1 {
                    if let Some(r) = current_request(ctx, &REQUESTS1) {
                        return Some(
                            if complete(ctx, r) {
                                "30745_06a.htm"
                            } else {
                                "30745_05.htm"
                            }
                            .into(),
                        );
                    }
                    if ctx.player_level() < 45 {
                        return Some("30745_01b.htm".into());
                    }
                    return Some(
                        if has(ctx, TEST_INSTRUCTIONS2) {
                            "30745_03.htm"
                        } else {
                            "30745_03a.htm"
                        }
                        .into(),
                    );
                } else if license2 {
                    let Some(r) = current_request(ctx, &REQUESTS2) else {
                        return Some("30745_03b.htm".into());
                    };
                    return Some(
                        if complete(ctx, r) {
                            "30745_06b.htm"
                        } else {
                            "30745_05.htm"
                        }
                        .into(),
                    );
                }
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
        let circle: Option<&[Goal]> = if has(ctx, TEST_INSTRUCTIONS1) {
            Some(&FIRST_CIRCLE)
        } else if has(ctx, TEST_INSTRUCTIONS2) {
            Some(&SECOND_CIRCLE)
        } else {
            None
        };
        if let Some(goals) = circle {
            for goal in goals {
                for &(monster, chance) in goal.drops {
                    if npc_id == monster
                        && ctx.roll(100) < chance
                        && ctx.quest_items_count(goal.items[0]) < goal.needed
                    {
                        ctx.give_items(goal.items[0], 1);
                    }
                }
            }
            if has(ctx, TEST_INSTRUCTIONS1) {
                match npc_id {
                    BREKA_ORC_WARRIOR => spawn_leader(ctx, &BREKA_LEADERS),
                    WINDSUS => {
                        if !has(ctx, WINDSUS_ALEPH_SKIN) && ctx.roll(100) < 10 {
                            spawn_at_npc(ctx, WINDSUS_ALEPH);
                        }
                    }
                    _ => {
                        if let Some(&(head, _)) = BREKA_LEADERS.iter().find(|l| l.1 == npc_id)
                            && !has(ctx, head)
                        {
                            ctx.give_items(head, 1);
                        }
                    }
                }
            } else if has(ctx, TEST_INSTRUCTIONS2) {
                if npc_id == TARLK_BUGBEAR_WARRIOR {
                    spawn_leader(ctx, &TARLK_LEADERS);
                } else if let Some(&(head, _)) = TARLK_LEADERS.iter().find(|l| l.1 == npc_id)
                    && !has(ctx, head)
                {
                    ctx.give_items(head, 1);
                }
            }
        }
        if has(ctx, CIRCLE_HUNTER_LICENSE1) || has(ctx, CIRCLE_HUNTER_LICENSE2) {
            if has(ctx, CYBELLINS_REQUEST) && ctx.equipped_weapon_id() == CYBELLINS_DAGGER {
                let level = blood_crystal_level(ctx).unwrap_or(0);
                if (1..10).contains(&level) && BLOOD_CRYSTAL_LIZARDMEN.contains(&npc_id) {
                    if ctx.roll(100) < 50 {
                        ctx.take_items(BLOOD_CRYSTALS[level], -1);
                        let sound = if level < 6 {
                            QuestSound::ITEMSOUND_QUEST_MIDDLE
                        } else {
                            QuestSound::ITEMSOUND_QUEST_JACKPOT
                        };
                        ctx.play_sound(sound);
                        ctx.give_items(BLOOD_CRYSTALS[level + 1], 1);
                    } else {
                        take_blood_crystals(ctx);
                        ctx.give_items(BLOOD_CRYSTALS[0], 1);
                    }
                }
            }
            let request =
                current_request(ctx, &REQUESTS1).or_else(|| current_request(ctx, &REQUESTS2));
            if let Some(r) = request {
                if let Some(&(_, chance)) = r.drops.iter().find(|d| d.0 == npc_id)
                    && ctx.quest_items_count(r.item) < r.count
                {
                    let extra = i64::from(ctx.roll(100) < chance % 100);
                    let dropped = i64::from(chance / 100) + extra;
                    let missing = r.count - ctx.quest_items_count(r.item);
                    if dropped > 0 {
                        ctx.give_items(r.item, dropped.min(missing));
                    }
                }
                if let Some(&(_, spawned, chance)) = r.spawns.iter().find(|s| s.0 == npc_id)
                    && ctx.quest_items_count(r.item) < r.count
                    && ctx.roll(100) < chance
                {
                    spawn_at_npc(ctx, spawned);
                    if spawned == GREMLIN_FILCHER {
                        ctx.npc_say_text("Show me the pretty sparkling things! They're all mine!");
                    }
                }
            }
        }
        if matches!(npc_id, 27160 | 27162 | 27164) && ctx.roll(100) < 50 {
            ctx.npc_say_text("We'll take the property of the ancient empire!");
            spawn_at_npc(ctx, ANCIENT_EMPIRE_ROBBER);
            spawn_at_npc(ctx, ANCIENT_EMPIRE_ROBBER);
        }
    }
}
