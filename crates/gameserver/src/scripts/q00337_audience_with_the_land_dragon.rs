//! Quest 337: Audience with the Land Dragon.
//!
//! The player collects the marks of four watchmen (condition 1), then two fragments of the
//! abyssal jewels (condition 2). Gilmore then gives a jewel (condition 4) for Theodric's
//! portal stone. The `dropN` variables keep each request open until the player has its
//! mark.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const GABRIELLE: i32 = 30753;
const ORVEN: i32 = 30857;
const KENDRA: i32 = 30851;
const CHAKIRIS: i32 = 30705;
const KAIENA: i32 = 30720;
const MOKE: i32 = 30498;
const HELTON: i32 = 30678;
const GILMORE: i32 = 30754;
const THEODRIC: i32 = 30755;
// Monsters
const BLOOD_QUEEN: i32 = 18001;
const SACRIFICE_OF_THE_SACRIFICED: i32 = 27171;
const HARIT_LIZARDMAN_SHAMAN: i32 = 20644;
const HARIT_LIZARDMAN_MATRIARCH: i32 = 20645;
const HARIT_LIZARDMAN_ZEALOT: i32 = 27172;
const KRANROT: i32 = 20650;
const HAMRUT: i32 = 20649;
const MARSH_DRAKE: i32 = 20680;
const MARSH_STALKER: i32 = 20679;
const ABYSSAL_JEWEL_1: i32 = 27165;
const JEWEL_GUARDIAN_MARA: i32 = 27168;
const ABYSSAL_JEWEL_2: i32 = 27166;
const JEWEL_GUARDIAN_MUSFEL: i32 = 27169;
const CAVE_MAIDEN_1: i32 = 20134;
const CAVE_MAIDEN_2: i32 = 20287;
const CAVE_KEEPER_1: i32 = 20246;
const CAVE_KEEPER_2: i32 = 20277;
const ABYSSAL_JEWEL_3: i32 = 27167;
const JEWEL_GUARDIAN_PYTON: i32 = 27170;
// Items
const FEATHER_OF_GABRIELLE: i32 = 3852;
const MARK_OF_WATCHMAN: i32 = 3864;
const REMAINS_OF_SACRIFIED: i32 = 3857;
const TOTEM_OF_LAND_DRAGON: i32 = 3858;
const KRANROT_SKIN: i32 = 3855;
const HAMRUT_LEG: i32 = 3856;
const MARSH_DRAKE_TALONS: i32 = 3854;
const MARSH_STALKER_HORN: i32 = 3853;
const FIRST_FRAGMENT_OF_ABYSS_JEWEL: i32 = 3859;
const MARA_FANG: i32 = 3862;
const SECOND_FRAGMENT_OF_ABYSS_JEWEL: i32 = 3860;
const MUSFEL_FANG: i32 = 3863;
const HERALD_OF_SLAYER: i32 = 3890;
const THIRD_FRAGMENT_OF_ABYSS_JEWEL: i32 = 3861;
const PORTAL_STONE: i32 = 3865;
const MIN_LEVEL: i32 = 50;
const SPAWN_DESPAWN_MS: u64 = 180_000;

/// Whether each jewel may call its guardians again. Set when the jewel is back above 90 %
/// HP, cleared when the guardians come. All players and all copies of a jewel share these.
static JEWEL_1_READY: AtomicBool = AtomicBool::new(false);
static JEWEL_2_READY: AtomicBool = AtomicBool::new(false);
static JEWEL_3_READY: AtomicBool = AtomicBool::new(false);

fn jewel_ready(npc_id: i32) -> &'static AtomicBool {
    match npc_id {
        ABYSSAL_JEWEL_3 => &JEWEL_3_READY,
        ABYSSAL_JEWEL_2 => &JEWEL_2_READY,
        _ => &JEWEL_1_READY,
    }
}

/// Kill drops: monster, cond, the `dropN` var it needs, item.
const DROPS_ON_KILL: [(i32, i32, i32, i32); 8] = [
    (SACRIFICE_OF_THE_SACRIFICED, 1, 1, REMAINS_OF_SACRIFIED),
    (HARIT_LIZARDMAN_ZEALOT, 1, 2, TOTEM_OF_LAND_DRAGON),
    (KRANROT, 1, 3, KRANROT_SKIN),
    (HAMRUT, 1, 3, HAMRUT_LEG),
    (MARSH_DRAKE, 1, 4, MARSH_DRAKE_TALONS),
    (MARSH_STALKER, 1, 4, MARSH_STALKER_HORN),
    (JEWEL_GUARDIAN_MARA, 2, 5, MARA_FANG),
    (JEWEL_GUARDIAN_MUSFEL, 2, 6, MUSFEL_FANG),
];

/// Jewels struck: jewel, cond, `dropN` var, fragment, guardians, guardian.
const DROP_ON_ATTACK: [(i32, i32, i32, i32, i32, i32); 3] = [
    (
        ABYSSAL_JEWEL_1,
        2,
        5,
        FIRST_FRAGMENT_OF_ABYSS_JEWEL,
        20,
        JEWEL_GUARDIAN_MARA,
    ),
    (
        ABYSSAL_JEWEL_2,
        2,
        6,
        SECOND_FRAGMENT_OF_ABYSS_JEWEL,
        20,
        JEWEL_GUARDIAN_MUSFEL,
    ),
    (
        ABYSSAL_JEWEL_3,
        4,
        7,
        THIRD_FRAGMENT_OF_ABYSS_JEWEL,
        3,
        JEWEL_GUARDIAN_PYTON,
    ),
];

fn drop_var(n: i32) -> String {
    format!("drop{n}")
}

/// A watchman of cond 1: hands a mark for `wanted` while `dropN` is open.
fn watchman_talk(ctx: &mut QuestCtx, n: i32, wanted: &[i32], npc_id: i32) -> String {
    let page = |number: &str| format!("{npc_id}-{number}.htm");
    if ctx.get_int(&drop_var(n)) == 1 {
        if ctx.has_quest_items(wanted) {
            ctx.unset(&drop_var(n));
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
            for &item in wanted {
                ctx.take_items(item, 1);
            }
            ctx.give_items(MARK_OF_WATCHMAN, 1);
            page("02")
        } else {
            page("01")
        }
    } else if ctx.quest_items_count(MARK_OF_WATCHMAN) < 4 {
        page("03")
    } else {
        page("04")
    }
}

/// Moke or Helton at condition 2. `dropN` 2 becomes 1 and opens the request. At 1, they
/// give a mark for the fragment and the guardian's fang. 0 means done.
fn abyssal_talk(ctx: &mut QuestCtx, n: i32, wanted: [i32; 2], npc_id: i32) -> String {
    let page = |number: &str| format!("{npc_id}-{number}.htm");
    match ctx.get_int(&drop_var(n)) {
        2 => {
            ctx.set_var(&drop_var(n), "1");
            page("01")
        }
        1 => {
            if ctx.has_quest_items(&wanted) {
                ctx.unset(&drop_var(n));
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                for item in wanted {
                    ctx.take_items(item, 1);
                }
                ctx.give_items(MARK_OF_WATCHMAN, 1);
                page("03")
            } else {
                page("02")
            }
        }
        0 => page(if ctx.quest_items_count(MARK_OF_WATCHMAN) < 2 {
            "04"
        } else {
            "05"
        }),
        _ => ctx.no_quest_html(),
    }
}

/// Spawns the NPC for 3 minutes, up to `spread` units away on each axis.
fn spawn_near(ctx: &mut QuestCtx, npc_id: i32, spread: i32) -> Option<i32> {
    let npc = ctx.npc;
    let (x, y, z) = ctx.npc_xyz(npc)?;
    let heading = ctx.npc_heading(npc);
    let dx = ctx.roll_range(-spread, spread);
    let dy = ctx.roll_range(-spread, spread);
    ctx.add_spawn(npc_id, x + dx, y + dy, z, heading, true, SPAWN_DESPAWN_MS)
}

pub struct Q00337AudienceWithTheLandDragon;

impl QuestScript for Q00337AudienceWithTheLandDragon {
    fn id(&self) -> i32 {
        337
    }

    fn name(&self) -> &'static str {
        "Q00337_AudienceWithTheLandDragon"
    }

    fn description(&self) -> &'static str {
        "Audience with the Land Dragon"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00337_AudienceWithTheLandDragon"
    }

    fn start_npcs(&self) -> &[i32] {
        &[GABRIELLE]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[
            GABRIELLE, ORVEN, KENDRA, CHAKIRIS, KAIENA, MOKE, HELTON, GILMORE, THEODRIC,
        ]
    }

    fn attack_npcs(&self) -> &[i32] {
        &[ABYSSAL_JEWEL_1, ABYSSAL_JEWEL_2, ABYSSAL_JEWEL_3]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            BLOOD_QUEEN,
            SACRIFICE_OF_THE_SACRIFICED,
            HARIT_LIZARDMAN_SHAMAN,
            HARIT_LIZARDMAN_MATRIARCH,
            HARIT_LIZARDMAN_ZEALOT,
            KRANROT,
            HAMRUT,
            MARSH_DRAKE,
            MARSH_STALKER,
            JEWEL_GUARDIAN_MARA,
            JEWEL_GUARDIAN_MUSFEL,
            CAVE_MAIDEN_1,
            CAVE_MAIDEN_2,
            CAVE_KEEPER_1,
            CAVE_KEEPER_2,
            JEWEL_GUARDIAN_PYTON,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            FEATHER_OF_GABRIELLE,
            MARK_OF_WATCHMAN,
            REMAINS_OF_SACRIFIED,
            TOTEM_OF_LAND_DRAGON,
            KRANROT_SKIN,
            HAMRUT_LEG,
            MARSH_DRAKE_TALONS,
            MARSH_STALKER_HORN,
            FIRST_FRAGMENT_OF_ABYSS_JEWEL,
            MARA_FANG,
            SECOND_FRAGMENT_OF_ABYSS_JEWEL,
            MUSFEL_FANG,
            HERALD_OF_SLAYER,
            THIRD_FRAGMENT_OF_ABYSS_JEWEL,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        match event {
            "30753-05.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                    for n in 1..=4 {
                        ctx.set_var(&drop_var(n), "1");
                    }
                    ctx.give_items(FEATHER_OF_GABRIELLE, 1);
                }
            }
            "30753-09.htm" => {
                if ctx.quest_items_count(MARK_OF_WATCHMAN) < 4 {
                    return None;
                }
                ctx.set_cond(2, false);
                ctx.set_var("drop5", "2");
                ctx.set_var("drop6", "2");
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                ctx.take_items(MARK_OF_WATCHMAN, 4);
            }
            "30755-05.htm" => {
                if !ctx.has_quest_items(&[THIRD_FRAGMENT_OF_ABYSS_JEWEL]) {
                    return None;
                }
                ctx.take_items(THIRD_FRAGMENT_OF_ABYSS_JEWEL, 1);
                ctx.take_items(HERALD_OF_SLAYER, -1);
                ctx.give_items(PORTAL_STONE, 1);
                ctx.exit_quest(true, true);
            }
            _ => {}
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30753-02.htm"
                } else {
                    "30753-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                let npc_id = ctx.npc_id;
                let page: Option<String> = match npc_id {
                    GABRIELLE => match cond {
                        1 => Some(
                            if ctx.quest_items_count(MARK_OF_WATCHMAN) < 4 {
                                "30753-06.htm"
                            } else {
                                "30753-08.htm"
                            }
                            .into(),
                        ),
                        2 => {
                            if ctx.quest_items_count(MARK_OF_WATCHMAN) < 2 {
                                Some("30753-10.htm".into())
                            } else {
                                ctx.set_cond(3, true);
                                ctx.take_items(FEATHER_OF_GABRIELLE, -1);
                                ctx.take_items(MARK_OF_WATCHMAN, 1);
                                ctx.give_items(HERALD_OF_SLAYER, 1);
                                Some("30753-11.htm".into())
                            }
                        }
                        3 => Some("30753-12.htm".into()),
                        4 => Some("30753-13.htm".into()),
                        _ => None,
                    },
                    ORVEN if cond == 1 => {
                        Some(watchman_talk(ctx, 1, &[REMAINS_OF_SACRIFIED], npc_id))
                    }
                    KENDRA if cond == 1 => {
                        Some(watchman_talk(ctx, 2, &[TOTEM_OF_LAND_DRAGON], npc_id))
                    }
                    CHAKIRIS if cond == 1 => {
                        Some(watchman_talk(ctx, 3, &[KRANROT_SKIN, HAMRUT_LEG], npc_id))
                    }
                    KAIENA if cond == 1 => Some(watchman_talk(
                        ctx,
                        4,
                        &[MARSH_DRAKE_TALONS, MARSH_STALKER_HORN],
                        npc_id,
                    )),
                    MOKE if cond == 2 => Some(abyssal_talk(
                        ctx,
                        5,
                        [FIRST_FRAGMENT_OF_ABYSS_JEWEL, MARA_FANG],
                        npc_id,
                    )),
                    HELTON if cond == 2 => Some(abyssal_talk(
                        ctx,
                        6,
                        [SECOND_FRAGMENT_OF_ABYSS_JEWEL, MUSFEL_FANG],
                        npc_id,
                    )),
                    GILMORE => match cond {
                        1 | 2 => Some("30754-01.htm".into()),
                        3 => {
                            ctx.set_cond(4, true);
                            ctx.set_var("drop7", "1");
                            Some("30754-02.htm".into())
                        }
                        4 => Some(
                            if ctx.has_quest_items(&[THIRD_FRAGMENT_OF_ABYSS_JEWEL]) {
                                "30754-05.htm"
                            } else {
                                "30754-04.htm"
                            }
                            .into(),
                        ),
                        _ => None,
                    },
                    THEODRIC => match cond {
                        1 | 2 => Some("30755-01.htm".into()),
                        3 => Some("30755-02.htm".into()),
                        4 => Some(
                            if ctx.has_quest_items(&[THIRD_FRAGMENT_OF_ABYSS_JEWEL]) {
                                "30755-04.htm"
                            } else {
                                "30755-03.htm"
                            }
                            .into(),
                        ),
                        _ => None,
                    },
                    _ => None,
                };
                if let Some(page) = page {
                    htmltext = page;
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        let npc_id = ctx.npc_id;
        let Some(&(_, cond, n, fragment, guardians, guardian)) =
            DROP_ON_ATTACK.iter().find(|d| d.0 == npc_id)
        else {
            return;
        };
        if cond != ctx.cond() {
            return;
        }
        let npc = ctx.npc;
        let percent_hp =
            (ctx.npc_current_hp(npc) + ctx.attack_damage()) * 100.0 / ctx.npc_max_hp(npc);
        if percent_hp < 33.0 {
            if ctx.roll(100) < 33
                && ctx.get_int(&drop_var(n)) == 1
                && !ctx.has_quest_items(&[fragment])
            {
                ctx.give_items(fragment, 1);
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        } else if percent_hp < 66.0 {
            if ctx.roll(100) < 33
                && ctx.get_int(&drop_var(n)) == 1
                && jewel_ready(npc_id).load(Ordering::Relaxed)
            {
                let attacker = ctx.player;
                for _ in 0..guardians {
                    if let Some(mob) = spawn_near(ctx, guardian, 150) {
                        ctx.npc_set_running(mob);
                        ctx.npc_attack(mob, attacker);
                    }
                }
                jewel_ready(npc_id).store(false, Ordering::Relaxed);
            }
        } else if percent_hp > 90.0 {
            jewel_ready(npc_id).store(true, Ordering::Relaxed);
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        let cond = ctx.cond();
        let npc_id = ctx.npc_id;
        match npc_id {
            BLOOD_QUEEN => {
                if cond == 1
                    && ctx.get_int("drop1") == 1
                    && !ctx.has_quest_items(&[REMAINS_OF_SACRIFIED])
                {
                    for _ in 0..8 {
                        spawn_near(ctx, SACRIFICE_OF_THE_SACRIFICED, 100);
                    }
                }
            }
            HARIT_LIZARDMAN_SHAMAN | HARIT_LIZARDMAN_MATRIARCH => {
                if cond == 1
                    && ctx.roll(5) == 0
                    && ctx.get_int("drop2") == 1
                    && !ctx.has_quest_items(&[TOTEM_OF_LAND_DRAGON])
                {
                    for _ in 0..3 {
                        spawn_near(ctx, HARIT_LIZARDMAN_ZEALOT, 50);
                    }
                }
            }
            CAVE_MAIDEN_1 | CAVE_MAIDEN_2 | CAVE_KEEPER_1 | CAVE_KEEPER_2 => {
                if cond == 4
                    && ctx.roll(5) == 0
                    && !ctx.has_quest_items(&[THIRD_FRAGMENT_OF_ABYSS_JEWEL])
                {
                    spawn_near(ctx, ABYSSAL_JEWEL_3, 50);
                }
            }
            _ => {
                if let Some(&(_, need_cond, n, item)) = DROPS_ON_KILL.iter().find(|d| d.0 == npc_id)
                    && need_cond == cond
                    && ctx.get_int(&drop_var(n)) == 1
                    && !ctx.has_quest_items(&[item])
                {
                    ctx.give_items(item, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
        }
    }
}
