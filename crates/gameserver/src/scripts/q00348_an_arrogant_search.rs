//! Quest 348: An Arrogant Search.
//!
//! Hanellin's three letters lead to the three holy arks and their relics (memo 5 to 8).
//! Then the white fabric must be soaked in the blood of the Platinum tribe or of the angels
//! (memo 9 to 19).
//!
//! Memo state ex 1 packs the progress. The tens, hundreds and thousands digits first track
//! the three arks. Later the value counts the soaking points, and at memo 18 its low bits
//! record the three deliveries.

use std::sync::atomic::{AtomicI32, Ordering};

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};

// NPCs
const HANELLIN: i32 = 30864;
const CLAUDIA_ATHEBALDT: i32 = 31001;
const MARTIEN: i32 = 30645;
const HARNE: i32 = 30144;
const ARK_GUARDIAN_CORPSE: i32 = 30980;
const HOLY_ARK_OF_SECRECY_1: i32 = 30977;
const HOLY_ARK_OF_SECRECY_2: i32 = 30978;
const HOLY_ARK_OF_SECRECY_3: i32 = 30979;
const GUSTAV_ATHEBALDT: i32 = 30760;
const HARDIN: i32 = 30832;
const IASON_HEINE: i32 = 30969;
// Monsters
const LESSER_GIANT_MAGE: i32 = 20657;
const PLATINUM_TRIBE_SHAMAN: i32 = 20828;
const PLATINUM_TRIBE_OVERLORD: i32 = 20829;
const GUARDIAN_ANGEL: i32 = 20830;
const SEAL_ANGEL: i32 = 20831;
const SEAL_ANGEL_2: i32 = 20860;
const ANGEL_KILLER: i32 = 27184;
const ARK_GUARDIAN_ELBEROTH: i32 = 27182;
const ARK_GUARDIAN_SHADOW_FANG: i32 = 27183;
// Items
const TITAN_POWERSTONE: i32 = 4287;
const HANELLIN_FIRST_LETTER: i32 = 4288;
const HANELLIN_SECOND_LETTER: i32 = 4289;
const HANELLIN_THIRD_LETTER: i32 = 4290;
const FIRST_KEY_OF_ARK: i32 = 4291;
const SECOND_KEY_OF_ARK: i32 = 4292;
const THIRD_KEY_OF_ARK: i32 = 4293;
const WHITE_FABRIC: i32 = 4294;
const BLOODED_FABRIC: i32 = 4295;
const BOOK_OF_SAINT: i32 = 4397;
const BLOOD_OF_SAINT: i32 = 4398;
const BOUGH_OF_SAINT: i32 = 4399;
const ANTIDOTE: i32 = 1831;
const HEALING_POTION: i32 = 1061;
const MIN_LEVEL: i32 = 60;
const GUARDIAN_DESPAWN_MS: u64 = 600_000;
/// How near a party member must be to the soaking of the fabric.
const FABRIC_RANGE: f64 = 1500.0;

const DAGGER_CLASSES: [i32; 6] = [8, 23, 36, 93, 101, 108];
const SWORD_CLASSES: [i32; 16] = [
    5, 6, 17, 20, 21, 33, 34, 43, 90, 91, 98, 99, 100, 106, 107, 112,
];
const BOW_CLASSES: [i32; 6] = [9, 24, 37, 92, 102, 109];
const AXE_CLASSES: [i32; 6] = [2, 16, 30, 88, 97, 105];
const LANCE_CLASSES: [i32; 6] = [3, 55, 57, 89, 117, 118];
const STAFF_CLASSES: [i32; 6] = [12, 27, 51, 94, 103, 115];
const KNIFE_CLASSES: [i32; 4] = [13, 40, 95, 110];
const SUMMONER_CLASSES: [i32; 4] = [28, 41, 104, 111];

/// The object ids of the three guardians, 0 for none. There is one of each at a time for
/// all players.
static ELBEROTH: AtomicI32 = AtomicI32::new(0);
static SHADOW_FANG: AtomicI32 = AtomicI32::new(0);
static ANGEL_KILLER_OID: AtomicI32 = AtomicI32::new(0);

/// Whether the guardian in `slot` is still in the world (a stale id reads as
/// gone and is cleared).
fn is_spawned(ctx: &QuestCtx, slot: &AtomicI32) -> bool {
    let oid = slot.load(Ordering::Relaxed);
    if oid != 0 && ctx.object_pos(oid).is_none() {
        slot.store(0, Ordering::Relaxed);
        return false;
    }
    oid != 0
}

/// Spawn the guardian of `slot` at the talked-to NPC unless one is about.
fn spawn_guardian(ctx: &mut QuestCtx, slot: &AtomicI32, npc_id: i32) {
    if !is_spawned(ctx, slot)
        && let Some(oid) = ctx.add_spawn_at_object(npc_id, ctx.npc, false, GUARDIAN_DESPAWN_MS)
    {
        slot.store(oid, Ordering::Relaxed);
    }
}

/// The digit of memo state ex 1 at `unit` (10, 100 or 1000): an ark's step.
fn ark_progress(memo_state_ex: i32, unit: i32) -> i32 {
    (memo_state_ex % (unit * 10)) / unit
}

fn give_letters(ctx: &mut QuestCtx) -> String {
    ctx.give_items(HANELLIN_FIRST_LETTER, 1);
    ctx.give_items(HANELLIN_SECOND_LETTER, 1);
    ctx.give_items(HANELLIN_THIRD_LETTER, 1);
    ctx.set_memo_state(5);
    ctx.set_cond(5, true);
    "30864-17.htm".into()
}

fn open_ark(ctx: &mut QuestCtx, key: i32, relic: i32, progress: i32, page: &str) -> String {
    ctx.take_items(key, -1);
    ctx.give_items(relic, 1);
    let ex = ctx.memo_state_ex(1);
    ctx.set_memo_state_ex(1, ex - progress);
    let memo = ctx.memo_state();
    ctx.set_memo_state(memo + 1);
    if ctx.has_quest_items(&[BOOK_OF_SAINT, BLOOD_OF_SAINT, BOUGH_OF_SAINT]) {
        ctx.set_cond(21, true);
    } else {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
    page.into()
}

fn give_angel_fabric(ctx: &mut QuestCtx) -> String {
    let count = if ctx.has_quest_items(&[BLOODED_FABRIC]) {
        9
    } else {
        10
    };
    ctx.give_items(WHITE_FABRIC, count);
    ctx.set_memo_state(17);
    ctx.set_memo_state_ex(1, 0);
    ctx.set_cond(26, true);
    "30864-51.htm".into()
}

/// Gustav, Hardin or Iason takes `count` blooded fabrics once; `flag` is
/// their bit in memo state ex 1.
fn deliver_blooded_fabric(ctx: &mut QuestCtx, flag: i32, count: i64) -> String {
    let npc_id = ctx.npc_id;
    let ex = ctx.memo_state_ex(1);
    if (ex % (flag * 2)) / flag == 1 {
        return format!("{npc_id}-02.htm");
    }
    if ctx.quest_items_count(BLOODED_FABRIC) < count {
        return format!("{npc_id}-03.htm");
    }
    ctx.take_items(BLOODED_FABRIC, count);
    ctx.set_memo_state_ex(1, ex + flag);
    format!("{npc_id}-01.htm")
}

fn finish_deliveries(ctx: &mut QuestCtx, deliveries: i32) -> String {
    if deliveries == 7 {
        give_class_reward(ctx);
        ctx.set_memo_state(19);
        ctx.set_cond(28, true);
        return "30864-60.htm".into();
    }
    let mut spent = 0;
    let mut delivered = 0;
    for (bit, cost) in [(4, 6), (2, 1), (1, 3)] {
        if deliveries & bit != 0 {
            spent += cost;
            delivered += 1;
        }
    }
    if ctx.quest_items_count(BLOODED_FABRIC) + spent >= 10 {
        return "30864-59.htm".into();
    }
    if delivered > 0 {
        ctx.give_adena(delivered * 12000, true);
    }
    ctx.exit_quest(true, true);
    "30864-61.htm".into()
}

fn give_class_reward(ctx: &mut QuestCtx) {
    let class_id = ctx.player_class_id();
    let level = ctx.player_level();
    let high_level = level >= 69;
    let rewards: Vec<(i32, i64)> = if DAGGER_CLASSES.contains(&class_id) {
        // Demon Dagger Edge / Kris Edge, Cokes / Synthetic Cokes
        vec![
            (if high_level { 4119 } else { 4109 }, 1),
            (if high_level { 1879 } else { 1888 }, 2),
        ]
    } else if class_id == 48 || class_id == 114 {
        if high_level {
            vec![(4120, 1), (1874, 2)] // Bellion Cestus Edge, Oriharukon Ore
        } else {
            vec![(4111, 1), (1888, 2), (1879, 1)] // Arthro Nail Blade, Synthetic Cokes, Cokes
        }
    } else if SWORD_CLASSES.contains(&class_id) {
        // Sword of Damascus Blade / Keshanberk Blade, Oriharukon Ore / Synthetic Cokes
        vec![
            (if high_level { 4114 } else { 4107 }, 1),
            (if high_level { 1874 } else { 1888 }, 2),
        ]
    } else if BOW_CLASSES.contains(&class_id) {
        if high_level {
            vec![(4121, 1), (1881, 9)] // Bow of Peril Shaft, Coarse Bone Powder
        } else {
            vec![(4112, 1), (1888, 2)] // Dark Elven Longbow Shaft, Synthetic Cokes
        }
    } else if AXE_CLASSES.contains(&class_id) {
        if high_level {
            vec![(4117, 1), (1874, 2)] // Art of Battle Axe Blade, Oriharukon Ore
        } else {
            vec![(4105, 1), (1888, 2), (1879, 1)] // Heavy War Axe Head, Synthetic Cokes, Cokes
        }
    } else if LANCE_CLASSES.contains(&class_id) {
        if level >= 63 {
            vec![(4115, 1), (1874, 2)] // Lance Blade, Oriharukon Ore
        } else {
            vec![(4113, 1), (4042, 1), (1879, 1)] // Great Axe Head, Enria, Cokes
        }
    } else if STAFF_CLASSES.contains(&class_id) {
        if level >= 63 {
            vec![(4118, 1), (1872, 5)] // Evil Spirit Head, Animal Bone
        } else {
            vec![(4106, 1), (1874, 4), (1881, 1)] // Sprite's Staff Head, Oriharukon Ore, Coarse Bone Powder
        }
    } else if KNIFE_CLASSES.contains(&class_id) {
        vec![(4110, 1), (1888, 2), (1872, 2)] // Hell Knife Edge, Synthetic Cokes, Animal Bone
    } else if class_id == 46 || class_id == 113 {
        vec![(4104, 1), (1887, 2), (1888, 2)] // Great Sword Blade, Varnish of Purity, Synthetic Cokes
    } else if SUMMONER_CLASSES.contains(&class_id) {
        vec![(4114, 1), (4042, 1)] // Sword of Damascus Blade, Enria
    } else if class_id == 52 || class_id == 116 {
        vec![(4108, 1), (1874, 1), (1887, 1)] // Sword of Valhalla Blade, Oriharukon Ore, Varnish of Purity
    } else if class_id == 14 || class_id == 96 {
        vec![(4117, 1), (4042, 1)] // Art of Battle Axe Blade, Enria
    } else {
        ctx.give_adena(49000, true);
        return;
    };
    for (item, count) in rewards {
        ctx.give_items(item, count);
    }
}

pub struct Q00348AnArrogantSearch;

impl Q00348AnArrogantSearch {
    fn talk_hanellin(ctx: &mut QuestCtx, memo_state: i32, memo_state_ex: i32) -> Option<String> {
        let page = match memo_state {
            1 => {
                if !ctx.has_quest_items(&[TITAN_POWERSTONE]) {
                    return Some("30864-06.htm".into());
                }
                ctx.take_items(TITAN_POWERSTONE, 1);
                ctx.set_memo_state(2);
                "30864-07.htm"
            }
            2 => "30864-07.htm",
            4 => return (memo_state_ex == 0).then(|| give_letters(ctx)),
            5 => return (memo_state_ex % 10 == 0).then(|| "30864-24.htm".into()),
            6 | 7 => "30864-28.htm",
            8 => {
                if !ctx.has_quest_items(&[BOOK_OF_SAINT, BLOOD_OF_SAINT, BOUGH_OF_SAINT]) {
                    return Some("30864-29t.htm".into());
                }
                ctx.take_items(BOOK_OF_SAINT, 1);
                ctx.take_items(BLOOD_OF_SAINT, 1);
                ctx.take_items(BOUGH_OF_SAINT, 1);
                ctx.set_memo_state(9);
                ctx.set_cond(22, true);
                "30864-29.htm"
            }
            9 => {
                if ctx.quest_items_count(ANTIDOTE) < 5 || !ctx.has_quest_items(&[HEALING_POTION]) {
                    return Some("30864-30.htm".into());
                }
                ctx.take_items(ANTIDOTE, 5);
                ctx.take_items(HEALING_POTION, 1);
                ctx.give_items(WHITE_FABRIC, 1);
                ctx.set_memo_state(10);
                "30864-31.htm"
            }
            10..=13 => {
                if !ctx.has_quest_items(&[WHITE_FABRIC]) {
                    return None;
                }
                [
                    "30864-32.htm",
                    "30864-35.htm",
                    "30864-38.htm",
                    "30864-39.htm",
                ][(memo_state - 10) as usize]
            }
            14 => {
                give_class_reward(ctx);
                ctx.set_memo_state(15);
                "30864-49.htm"
            }
            15 => "30864-50.htm",
            16 => return Some(give_angel_fabric(ctx)),
            17 => {
                let blooded_fabrics = ctx.quest_items_count(BLOODED_FABRIC);
                if blooded_fabrics >= 10 {
                    return Some("30864-53.htm".into());
                }
                if ctx.has_quest_items(&[WHITE_FABRIC]) {
                    return Some("30864-52.htm".into());
                }
                ctx.take_items(BLOODED_FABRIC, -1);
                ctx.give_adena(blooded_fabrics * 1000 + 4000, true);
                ctx.exit_quest(true, true);
                "30864-54.htm"
            }
            18 => return Some(finish_deliveries(ctx, memo_state_ex % 10)),
            19 => "30864-55.htm",
            _ => return None,
        };
        Some(page.into())
    }

    /// A guardian of the second or third ark dies: its killer gets the key.
    fn drop_ark_key(ctx: &mut QuestCtx, unit: i32, key: i32, relic: i32, message: &str) {
        if !ctx.has_qs()
            || !ctx.is_started()
            || ctx.memo_state() >= 8
            || ctx.has_at_least_one_quest_item(&[key, relic])
        {
            return;
        }
        let ex = ctx.memo_state_ex(1);
        if ark_progress(ex, unit) != 1 {
            return;
        }
        ctx.set_memo_state_ex(1, ex + unit);
        ctx.give_items(key, 1);
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        ctx.npc_say_text(message);
    }

    /// The Platinum tribe's blood soaks a white fabric of memo 12 (sold back
    /// to Hanellin, the quest ends) or memo 13 (the class reward).
    fn soak_white_fabric(ctx: &mut QuestCtx, points: i32) {
        let Some(member) =
            ctx.random_party_member_memo_holding(&[12, 13], WHITE_FABRIC, FABRIC_RANGE)
        else {
            return;
        };
        ctx.retarget(member);
        let ex = ctx.memo_state_ex(1) + points;
        ctx.set_memo_state_ex(1, ex);
        if ctx.is_memo_state(12) {
            if ex + points > 80_000 {
                ctx.take_items(WHITE_FABRIC, 1);
                ctx.give_items(BLOODED_FABRIC, 1);
                ctx.exit_quest(true, true);
            }
        } else if ex + points > 100_000 {
            ctx.take_items(WHITE_FABRIC, 1);
            ctx.give_items(BLOODED_FABRIC, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
            ctx.set_memo_state(14);
        }
    }
}

impl QuestScript for Q00348AnArrogantSearch {
    fn id(&self) -> i32 {
        348
    }

    fn name(&self) -> &'static str {
        "Q00348_AnArrogantSearch"
    }

    fn description(&self) -> &'static str {
        "An Arrogant Search"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00348_AnArrogantSearch"
    }

    fn start_npcs(&self) -> &[i32] {
        &[HANELLIN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[
            HANELLIN,
            CLAUDIA_ATHEBALDT,
            MARTIEN,
            HARNE,
            HOLY_ARK_OF_SECRECY_1,
            HOLY_ARK_OF_SECRECY_2,
            HOLY_ARK_OF_SECRECY_3,
            ARK_GUARDIAN_CORPSE,
            GUSTAV_ATHEBALDT,
            HARDIN,
            IASON_HEINE,
        ]
    }

    fn spawn_npcs(&self) -> &[i32] {
        &[
            ARK_GUARDIAN_ELBEROTH,
            ARK_GUARDIAN_SHADOW_FANG,
            ANGEL_KILLER,
        ]
    }

    fn attack_npcs(&self) -> &[i32] {
        &[
            ARK_GUARDIAN_ELBEROTH,
            ARK_GUARDIAN_SHADOW_FANG,
            ANGEL_KILLER,
            PLATINUM_TRIBE_SHAMAN,
            PLATINUM_TRIBE_OVERLORD,
        ]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            LESSER_GIANT_MAGE,
            ARK_GUARDIAN_ELBEROTH,
            ARK_GUARDIAN_SHADOW_FANG,
            PLATINUM_TRIBE_SHAMAN,
            PLATINUM_TRIBE_OVERLORD,
            SEAL_ANGEL,
            GUARDIAN_ANGEL,
            SEAL_ANGEL_2,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            TITAN_POWERSTONE,
            HANELLIN_FIRST_LETTER,
            HANELLIN_SECOND_LETTER,
            HANELLIN_THIRD_LETTER,
            FIRST_KEY_OF_ARK,
            SECOND_KEY_OF_ARK,
            THIRD_KEY_OF_ARK,
            WHITE_FABRIC,
            BOOK_OF_SAINT,
            BLOOD_OF_SAINT,
            BOUGH_OF_SAINT,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return None;
        }
        let started = ctx.is_started();
        let can_start = ctx.is_created() && ctx.player_level() >= MIN_LEVEL;
        let shown = match event {
            "30864-03.htm" | "30864-04.htm" => can_start,
            "30864-05.htm" => {
                if can_start {
                    ctx.start_quest();
                    ctx.set_cond(2, false);
                    ctx.set_memo_state(1);
                }
                can_start
            }
            "30864-09.htm" => {
                let ok = started
                    && (ctx.is_memo_state(2)
                        || (ctx.is_memo_state(1) && ctx.has_quest_items(&[TITAN_POWERSTONE])));
                if ok {
                    ctx.set_memo_state(4);
                    ctx.set_memo_state_ex(1, 0);
                    ctx.set_cond(4, true);
                }
                ok
            }
            "30864-17.htm" => {
                if started && ctx.is_memo_state(4) && ctx.is_memo_state_ex(1, 0) {
                    return Some(give_letters(ctx));
                }
                false
            }
            "30864-21.htm" | "30864-22.htm" | "30864-23.htm" | "30864-32.htm" | "30144-02.htm"
            | "30645-02.htm" | "31001-02.htm" => started,
            "30864-33.htm" => {
                let ok = started && ctx.is_memo_state(10) && ctx.has_quest_items(&[WHITE_FABRIC]);
                if ok {
                    ctx.set_memo_state(11);
                }
                ok
            }
            "30864-35.htm" => started && ctx.is_memo_state(11),
            "30864-36.htm" | "30864-37.htm" => {
                let ok = started
                    && ctx.is_memo_state(11)
                    && ctx.is_memo_state_ex(1, 0)
                    && ctx.has_quest_items(&[WHITE_FABRIC]);
                if ok {
                    if event == "30864-36.htm" {
                        ctx.give_adena(49000, true);
                        ctx.set_memo_state(12);
                        ctx.set_cond(24, true);
                    } else {
                        ctx.set_memo_state(13);
                        ctx.set_cond(25, true);
                    }
                    ctx.set_memo_state_ex(1, 20000);
                }
                ok
            }
            "30864-50.htm" => {
                let ok = started && ctx.is_memo_state(15);
                if ok {
                    ctx.set_memo_state(16);
                }
                ok
            }
            "30864-51.htm" => {
                if started && (ctx.is_memo_state(15) || ctx.is_memo_state(16)) {
                    return Some(give_angel_fabric(ctx));
                }
                false
            }
            "30864-56.htm" => {
                let ok = started && ctx.is_memo_state(19);
                if ok {
                    ctx.give_items(WHITE_FABRIC, 10);
                    ctx.set_memo_state(17);
                    ctx.set_memo_state_ex(1, 0);
                    ctx.set_cond(29, true);
                }
                ok
            }
            "30864-57.htm" => {
                if started {
                    ctx.exit_quest(true, true);
                }
                started
            }
            "30864-58.htm" => {
                let ok =
                    started && ctx.is_memo_state(17) && ctx.quest_items_count(BLOODED_FABRIC) >= 10;
                if ok {
                    ctx.set_memo_state(18);
                    ctx.set_cond(27, true);
                }
                ok
            }
            _ => false,
        };
        shown.then(|| event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        if ctx.is_completed() {
            return Some(ctx.no_quest_html());
        }
        let npc_id = ctx.npc_id;
        if ctx.is_created() {
            if npc_id == HANELLIN {
                return Some(
                    if ctx.player_level() < MIN_LEVEL {
                        "30864-01.htm"
                    } else {
                        "30864-02.htm"
                    }
                    .into(),
                );
            }
            return Some(ctx.no_quest_html());
        }
        let memo_state = ctx.memo_state();
        let ex = ctx.memo_state_ex(1);
        let htmltext: Option<String> = match npc_id {
            HANELLIN => Self::talk_hanellin(ctx, memo_state, ex),
            HARNE => {
                if ctx.has_quest_items(&[HANELLIN_FIRST_LETTER]) {
                    ctx.take_items(HANELLIN_FIRST_LETTER, -1);
                    ctx.set_memo_state_ex(1, ex + 10);
                    ctx.add_radar(-2908, 44128, -2712);
                    Some("30144-01.htm".into())
                } else if memo_state < 8
                    && ark_progress(ex, 10) == 1
                    && !ctx.has_quest_items(&[FIRST_KEY_OF_ARK])
                {
                    ctx.add_radar(-2908, 44128, -2712);
                    Some("30144-03.htm".into())
                } else if ctx.has_quest_items(&[FIRST_KEY_OF_ARK]) {
                    ctx.add_radar(-2908, 44128, -2712);
                    Some("30144-04.htm".into())
                } else if ctx.has_quest_items(&[BLOOD_OF_SAINT]) {
                    Some("30144-05.htm".into())
                } else {
                    None
                }
            }
            ARK_GUARDIAN_CORPSE => {
                if ctx.has_at_least_one_quest_item(&[FIRST_KEY_OF_ARK, BLOOD_OF_SAINT]) {
                    Some("30980-03.htm".into())
                } else if memo_state < 8 {
                    match ark_progress(ex, 10) {
                        1 => {
                            spawn_guardian(ctx, &ANGEL_KILLER_OID, ANGEL_KILLER);
                            Some("30980-01.htm".into())
                        }
                        2 => {
                            ctx.give_items(FIRST_KEY_OF_ARK, 1);
                            ctx.add_radar(-418, 44174, -3568);
                            Some("30980-02.htm".into())
                        }
                        _ => None,
                    }
                } else {
                    None
                }
            }
            HOLY_ARK_OF_SECRECY_1 => {
                if ctx.has_quest_items(&[FIRST_KEY_OF_ARK]) {
                    Some(open_ark(
                        ctx,
                        FIRST_KEY_OF_ARK,
                        BLOOD_OF_SAINT,
                        20,
                        "30977-02.htm",
                    ))
                } else if memo_state <= 8
                    && ark_progress(ex, 10) == 0
                    && ctx.has_quest_items(&[BLOOD_OF_SAINT])
                {
                    Some("30977-03.htm".into())
                } else if memo_state < 8
                    && ark_progress(ex, 10) == 1
                    && !ctx.has_quest_items(&[BLOOD_OF_SAINT])
                {
                    Some("30977-04.htm".into())
                } else {
                    None
                }
            }
            CLAUDIA_ATHEBALDT => {
                if ctx.has_quest_items(&[HANELLIN_SECOND_LETTER]) {
                    ctx.take_items(HANELLIN_SECOND_LETTER, -1);
                    ctx.set_memo_state_ex(1, ex + 100);
                    ctx.add_radar(181472, 7158, -2725);
                    Some("31001-01.htm".into())
                } else if memo_state < 8
                    && ark_progress(ex, 100) == 1
                    && !ctx.has_quest_items(&[SECOND_KEY_OF_ARK])
                {
                    ctx.add_radar(181472, 7158, -2725);
                    Some("31001-03.htm".into())
                } else if ctx.has_quest_items(&[SECOND_KEY_OF_ARK]) {
                    ctx.add_radar(181472, 7158, -2725);
                    Some("31001-04.htm".into())
                } else if ctx.has_quest_items(&[BOOK_OF_SAINT]) {
                    Some("31001-05.htm".into())
                } else {
                    None
                }
            }
            HOLY_ARK_OF_SECRECY_2 => {
                if memo_state < 8
                    && ark_progress(ex, 100) == 1
                    && !ctx.has_quest_items(&[SECOND_KEY_OF_ARK])
                {
                    spawn_guardian(ctx, &ELBEROTH, ARK_GUARDIAN_ELBEROTH);
                    Some("30978-01.htm".into())
                } else if ctx.has_quest_items(&[SECOND_KEY_OF_ARK]) {
                    Some(open_ark(
                        ctx,
                        SECOND_KEY_OF_ARK,
                        BOOK_OF_SAINT,
                        200,
                        "30978-02.htm",
                    ))
                } else if memo_state <= 8
                    && ark_progress(ex, 100) == 0
                    && ctx.has_quest_items(&[BOOK_OF_SAINT])
                {
                    Some("30978-03.htm".into())
                } else {
                    None
                }
            }
            MARTIEN => {
                if ctx.has_quest_items(&[HANELLIN_THIRD_LETTER]) {
                    ctx.take_items(HANELLIN_THIRD_LETTER, -1);
                    ctx.set_memo_state_ex(1, ex + 1000);
                    ctx.add_radar(50693, 158674, 376);
                    Some("30645-01.htm".into())
                } else if memo_state < 8
                    && ark_progress(ex, 1000) == 1
                    && !ctx.has_quest_items(&[THIRD_KEY_OF_ARK])
                {
                    ctx.add_radar(50693, 158674, 376);
                    Some("30645-03.htm".into())
                } else if ctx.has_quest_items(&[THIRD_KEY_OF_ARK]) {
                    ctx.add_radar(50693, 158674, 376);
                    Some("30645-04.htm".into())
                } else if ctx.has_quest_items(&[BOUGH_OF_SAINT]) {
                    Some("30645-05.htm".into())
                } else {
                    None
                }
            }
            HOLY_ARK_OF_SECRECY_3 => {
                if memo_state < 8
                    && ark_progress(ex, 1000) == 1
                    && !ctx.has_quest_items(&[THIRD_KEY_OF_ARK])
                {
                    spawn_guardian(ctx, &SHADOW_FANG, ARK_GUARDIAN_SHADOW_FANG);
                    Some("30979-01.htm".into())
                } else if ctx.has_quest_items(&[THIRD_KEY_OF_ARK]) {
                    Some(open_ark(
                        ctx,
                        THIRD_KEY_OF_ARK,
                        BOUGH_OF_SAINT,
                        2000,
                        "30979-02.htm",
                    ))
                } else if memo_state <= 8
                    && ark_progress(ex, 1000) == 0
                    && ctx.has_quest_items(&[BOUGH_OF_SAINT])
                {
                    Some("30979-03.htm".into())
                } else {
                    None
                }
            }
            GUSTAV_ATHEBALDT if memo_state == 18 => Some(deliver_blooded_fabric(ctx, 1, 3)),
            HARDIN if memo_state == 18 => Some(deliver_blooded_fabric(ctx, 2, 1)),
            IASON_HEINE if memo_state == 18 => Some(deliver_blooded_fabric(ctx, 4, 6)),
            _ => None,
        };
        Some(htmltext.unwrap_or_else(|| ctx.no_quest_html()))
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        match ctx.npc_id {
            ARK_GUARDIAN_ELBEROTH => {
                ctx.npc_say_text("That doesn't belong to you. Don't touch it!")
            }
            ARK_GUARDIAN_SHADOW_FANG => ctx.npc_say_text("Get out of my sight, you infidels!"),
            ANGEL_KILLER => ctx.npc_say_text("I have the key. Why don't you come and take it?"),
            _ => {}
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        match ctx.npc_id {
            ARK_GUARDIAN_ELBEROTH | ARK_GUARDIAN_SHADOW_FANG => {
                if ctx.npc_script_value() == 0 {
                    ctx.npc_say_text(if ctx.npc_id == ARK_GUARDIAN_ELBEROTH {
                        "Sorry about this, but I must kill you now."
                    } else {
                        "I shall drench this mountain with your blood!"
                    });
                    ctx.set_npc_script_value(1);
                }
            }
            ANGEL_KILLER => {
                if !ctx.has_qs() || !ctx.is_started() {
                    return;
                }
                const KEY_TAUNT: &str = "We don't have any further business to discuss... Have you searched the corpse for the key?";
                if ctx.has_at_least_one_quest_item(&[FIRST_KEY_OF_ARK, BLOOD_OF_SAINT])
                    || ctx.memo_state() >= 8
                {
                    ctx.npc_say_text(KEY_TAUNT);
                    return;
                }
                let ex = ctx.memo_state_ex(1);
                let progress = ark_progress(ex, 10);
                let npc = ctx.npc;
                if progress == 2 {
                    ctx.npc_say_text(KEY_TAUNT);
                } else if progress == 1 && ctx.npc_current_hp(npc) < ctx.npc_max_hp(npc) * 0.3 {
                    ctx.set_memo_state_ex(1, ex + 10);
                    ctx.add_radar(-2908, 44128, -2712);
                    ctx.npc_say_text(
                        "Ha, that was fun! If you wish to find the key, search the corpse.",
                    );
                    ctx.delete_npc();
                    ANGEL_KILLER_OID.store(0, Ordering::Relaxed);
                }
            }
            PLATINUM_TRIBE_SHAMAN => Self::soak_white_fabric(ctx, 60),
            PLATINUM_TRIBE_OVERLORD => Self::soak_white_fabric(ctx, 70),
            _ => {}
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        match ctx.npc_id {
            LESSER_GIANT_MAGE => {
                if ctx.has_qs()
                    && ctx.is_started()
                    && ctx.is_memo_state(1)
                    && !ctx.has_quest_items(&[TITAN_POWERSTONE])
                    && ctx.roll(100) < 64
                {
                    ctx.give_items(TITAN_POWERSTONE, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
            ARK_GUARDIAN_ELBEROTH => {
                ELBEROTH.store(0, Ordering::Relaxed);
                Self::drop_ark_key(
                    ctx,
                    100,
                    SECOND_KEY_OF_ARK,
                    BOOK_OF_SAINT,
                    "You fools will get what's coming to you!",
                );
            }
            ARK_GUARDIAN_SHADOW_FANG => {
                SHADOW_FANG.store(0, Ordering::Relaxed);
                Self::drop_ark_key(
                    ctx,
                    1000,
                    THIRD_KEY_OF_ARK,
                    BOUGH_OF_SAINT,
                    "You guys wouldn't know... the seven seals are... Arrrgh!",
                );
            }
            PLATINUM_TRIBE_SHAMAN => Self::soak_white_fabric(ctx, 600),
            PLATINUM_TRIBE_OVERLORD => Self::soak_white_fabric(ctx, 700),
            _ => {
                // The angels soak the fabrics of memo 17.
                let Some(member) =
                    ctx.random_party_member_memo_holding(&[17], WHITE_FABRIC, FABRIC_RANGE)
                else {
                    return;
                };
                ctx.retarget(member);
                let value = ctx.memo_state_ex(1) + ctx.roll(100) + 100;
                ctx.set_memo_state_ex(1, value);
                // The value counts twice here, as in the original script.
                if value + value > 750 {
                    ctx.take_items(WHITE_FABRIC, 1);
                    ctx.give_items(BLOODED_FABRIC, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                    ctx.set_memo_state_ex(1, 0);
                }
            }
        }
    }
}
