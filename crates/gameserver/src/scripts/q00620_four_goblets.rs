//! Quest 620: Four Goblets.
//!
//! The four goblets from the Four Sepulchers buy the Antique Brooch, which gives free
//! passage. The sealed boxes from the chests hold a random reward, and 1000 relics buy a
//! recipe of the player's choice from Wigoth.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};

const NAME: &str = "Q00620_FourGoblets";
// NPCs
const GHOST_OF_WIGOTH_1: i32 = 31452;
const NAMELESS_SPIRIT: i32 = 31453;
const GHOST_OF_WIGOTH_2: i32 = 31454;
const GHOST_CHAMBERLAIN_1: i32 = 31919;
const GHOST_CHAMBERLAIN_2: i32 = 31920;
const CONQUERORS_SEPULCHER_MANAGER: i32 = 31921;
const EMPERORS_SEPULCHER_MANAGER: i32 = 31922;
const GREAT_SAGES_SEPULCHER_MANAGER: i32 = 31923;
const JUDGES_SEPULCHER_MANAGER: i32 = 31924;
// Items
const RELIC: i32 = 7254;
const SEALED_BOX: i32 = 7255;
const GOBLET_OF_ALECTIA: i32 = 7256;
const GOBLET_OF_TISHAS: i32 = 7257;
const GOBLET_OF_MEKARA: i32 = 7258;
const GOBLET_OF_MORIGUL: i32 = 7259;
const USED_GRAVE_PASS: i32 = 7261;
const ANTIQUE_BROOCH: i32 = 7262;
const GOBLETS: [i32; 4] = [
    GOBLET_OF_ALECTIA,
    GOBLET_OF_TISHAS,
    GOBLET_OF_MEKARA,
    GOBLET_OF_MORIGUL,
];
const MIN_LEVEL: i32 = 74;
const RCP_REWARDS: [i32; 10] = [6881, 6883, 6885, 6887, 6891, 6893, 6895, 6897, 6899, 7580];
const PILGRIMS_TEMPLE: (i32, i32, i32) = (169590, -90218, -2914);
const FOUR_SEPULCHERS: (i32, i32, i32) = (178298, -84574, -7216);
const IMPERIAL_TOMB: (i32, i32, i32) = (186942, -75602, -2834);
/// Monster and how many sealed boxes 100 of them drop: 151 is one box and, 51 times
/// in 100, a second.
const BOXES_PER_100_KILLS: [(i32, i32); 79] = [
    (18120, 151),
    (18121, 144),
    (18122, 110),
    (18123, 151),
    (18124, 144),
    (18125, 110),
    (18126, 151),
    (18127, 144),
    (18128, 110),
    (18129, 151),
    (18130, 144),
    (18131, 110),
    (18132, 154),
    (18133, 142),
    (18134, 107),
    (18135, 142),
    (18136, 142),
    (18137, 106),
    (18138, 141),
    (18139, 139),
    (18140, 141),
    (18141, 90),
    (18142, 90),
    (18143, 90),
    (18144, 90),
    (18145, 76),
    (18146, 78),
    (18147, 73),
    (18148, 85),
    (18149, 75),
    (18166, 108),
    (18167, 107),
    (18168, 110),
    (18169, 106),
    (18170, 107),
    (18171, 111),
    (18172, 106),
    (18173, 117),
    (18174, 145),
    (18175, 110),
    (18176, 117),
    (18177, 145),
    (18178, 110),
    (18179, 117),
    (18180, 145),
    (18181, 110),
    (18182, 117),
    (18183, 145),
    (18184, 110),
    (18185, 146),
    (18186, 147),
    (18187, 142),
    (18188, 107),
    (18189, 142),
    (18190, 142),
    (18191, 106),
    (18192, 141),
    (18193, 139),
    (18194, 141),
    (18195, 108),
    (18212, 450),
    (18213, 450),
    (18214, 450),
    (18215, 450),
    (18216, 450),
    (18217, 450),
    (18218, 450),
    (18219, 450),
    (18220, 147),
    (18221, 151),
    (18222, 143),
    (18223, 107),
    (18224, 144),
    (18225, 143),
    (18226, 106),
    (18227, 182),
    (18228, 136),
    (18229, 141),
    (18230, 58),
];
const KILL_NPCS: [i32; 79] = {
    let mut ids = [0; 79];
    let mut i = 0;
    while i < 79 {
        ids[i] = BOXES_PER_100_KILLS[i].0;
        i += 1;
    }
    ids
};
/// Quest variable: the Shadow of Halisha has died in this visit to the sepulchers.
const HALISHA_DEFEATED: &str = "halisha_defeated";

/// Sets or clears it for the player of `ctx`, whatever script `ctx` belongs to.
pub(super) fn set_halisha_defeated(ctx: &mut QuestCtx, defeated: bool) {
    ctx.set_other_quest_var(NAME, HALISHA_DEFEATED, i32::from(defeated).to_string());
}

/// One draw from a sealed box: below `chance` of 1000 it pays; another roll
/// of 1000 then picks the first row it is below (cut, item, count).
struct BoxDraw {
    chance: i32,
    rows: &'static [(i32, i32, i64)],
}

/// What a box can hold on a roll of 1 to 4. A roll of 0 gives 10,000 adena.
const BOX_DRAWS: [[BoxDraw; 2]; 4] = [
    [
        BoxDraw {
            chance: 848,
            rows: &[
                (43, 1884, 42),
                (66, 1895, 36),
                (184, 1876, 4),
                (250, 1881, 6),
                (287, 5549, 8),
                (484, 1874, 1),
                (681, 1889, 1),
                (799, 1877, 1),
                (902, 1894, 1),
                (1000, 4043, 1),
            ],
        },
        BoxDraw {
            chance: 323,
            rows: &[
                (335, 1888, 1),
                (556, 4040, 1),
                (725, 1890, 1),
                (872, 5550, 1),
                (962, 1893, 1),
                (986, 4046, 1),
                (1000, 4048, 1),
            ],
        },
    ],
    [
        BoxDraw {
            chance: 847,
            rows: &[
                (148, 1878, 8),
                (175, 1882, 24),
                (273, 1879, 4),
                (322, 1880, 6),
                (357, 1885, 6),
                (554, 1875, 1),
                (685, 1883, 1),
                (803, 5220, 1),
                (901, 4039, 1),
                (1000, 4044, 1),
            ],
        },
        BoxDraw {
            chance: 251,
            rows: &[
                (350, 1887, 1),
                (587, 4042, 1),
                (798, 1886, 1),
                (922, 4041, 1),
                (966, 1892, 1),
                (996, 1891, 1),
                (1000, 4047, 1),
            ],
        },
    ],
    [
        BoxDraw {
            chance: 31,
            rows: &[(223, 730, 1), (893, 948, 1), (1000, 960, 1)],
        },
        BoxDraw {
            chance: 5,
            rows: &[(202, 729, 1), (928, 947, 1), (1000, 959, 1)],
        },
    ],
    [
        BoxDraw {
            chance: 329,
            rows: &[
                (88, 6698, 1),
                (185, 6699, 1),
                (238, 6700, 1),
                (262, 6701, 1),
                (292, 6702, 1),
                (356, 6703, 1),
                (420, 6704, 1),
                (482, 6705, 1),
                (554, 6706, 1),
                (576, 6707, 1),
                (640, 6708, 1),
                (704, 6709, 1),
                (777, 6710, 1),
                (799, 6711, 1),
                (863, 6712, 1),
                (927, 6713, 1),
                (1000, 6714, 1),
            ],
        },
        BoxDraw {
            chance: 54,
            rows: &[
                (100, 6688, 1),
                (198, 6689, 1),
                (298, 6690, 1),
                (398, 6691, 1),
                (499, 7579, 1),
                (601, 6693, 1),
                (703, 6694, 1),
                (801, 6695, 1),
                (902, 6696, 1),
                (1000, 6697, 1),
            ],
        },
    ],
];

/// Whether the box gave anything.
fn open_box(ctx: &mut QuestCtx) -> bool {
    let kind = ctx.roll(5);
    if kind == 0 {
        ctx.give_adena(10000, true);
        return true;
    }
    let mut reward = false;
    for draw in &BOX_DRAWS[kind as usize - 1] {
        if ctx.roll(1000) < draw.chance {
            reward = true;
            let i = ctx.roll(1000);
            if let Some(&(_, item, count)) = draw.rows.iter().find(|row| i < row.0) {
                ctx.give_items(item, count);
            }
        }
    }
    reward
}

/// `TELEPORT_TO_4S` / `TELEPORT_TO_IT`: the brooch passes for free, a used
/// grave pass is spent; without either, the NPC's `-00` page.
fn pass_through(ctx: &mut QuestCtx, (x, y, z): (i32, i32, i32)) -> Option<String> {
    if ctx.has_quest_items(&[ANTIQUE_BROOCH]) {
        ctx.teleport_to(x, y, z);
        return None;
    }
    if ctx.has_quest_items(&[USED_GRAVE_PASS]) {
        ctx.take_items(USED_GRAVE_PASS, 1);
        ctx.teleport_to(x, y, z);
        return None;
    }
    Some(format!("{}-00.htm", ctx.npc_id))
}

pub struct Q00620FourGoblets;

impl QuestScript for Q00620FourGoblets {
    fn id(&self) -> i32 {
        620
    }

    fn name(&self) -> &'static str {
        NAME
    }

    fn description(&self) -> &'static str {
        "Four Goblets"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00620_FourGoblets"
    }

    fn start_npcs(&self) -> &[i32] {
        &[
            NAMELESS_SPIRIT,
            CONQUERORS_SEPULCHER_MANAGER,
            EMPERORS_SEPULCHER_MANAGER,
            GREAT_SAGES_SEPULCHER_MANAGER,
            JUDGES_SEPULCHER_MANAGER,
            GHOST_CHAMBERLAIN_1,
            GHOST_CHAMBERLAIN_2,
        ]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[
            NAMELESS_SPIRIT,
            CONQUERORS_SEPULCHER_MANAGER,
            EMPERORS_SEPULCHER_MANAGER,
            GREAT_SAGES_SEPULCHER_MANAGER,
            JUDGES_SEPULCHER_MANAGER,
            GHOST_CHAMBERLAIN_1,
            GHOST_CHAMBERLAIN_2,
            GHOST_OF_WIGOTH_1,
            GHOST_OF_WIGOTH_2,
        ]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[SEALED_BOX, USED_GRAVE_PASS]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        // The ghosts bring everyone with a used pass, even without the quest.
        match event {
            "TELEPORT_TO_4S" => return pass_through(ctx, FOUR_SEPULCHERS),
            "TELEPORT_TO_IT" => return pass_through(ctx, IMPERIAL_TOMB),
            _ => {}
        }
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "31452-05.htm" => {
                if ctx.roll_bool() {
                    htmltext = if ctx.roll_bool() {
                        "31452-03.htm"
                    } else {
                        "31452-04.htm"
                    }
                    .into();
                }
            }
            "EXIT" => {
                let (x, y, z) = PILGRIMS_TEMPLE;
                ctx.teleport_to(x, y, z);
            }
            "31453-13.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                    if ctx.has_quest_items(&[ANTIQUE_BROOCH]) {
                        ctx.set_cond(2, false);
                        htmltext = "31453-19.htm".into();
                    }
                }
            }
            "31453-16.htm" => {
                if ctx.has_quest_items(&GOBLETS) {
                    ctx.set_cond(2, true);
                    for goblet in GOBLETS {
                        ctx.take_items(goblet, -1);
                    }
                    ctx.give_items(ANTIQUE_BROOCH, 1);
                } else {
                    htmltext = "31453-14.htm".into();
                }
            }
            "31453-18.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
                }
            }
            "boxes" => {
                if ctx.has_quest_items(&[SEALED_BOX]) {
                    ctx.take_items(SEALED_BOX, 1);
                    htmltext = if open_box(ctx) {
                        "31454-08.htm"
                    } else if ctx.roll_bool() {
                        "31454-09.htm"
                    } else {
                        "31454-10.htm"
                    }
                    .into();
                }
            }
            "31919-06.htm" => {
                if ctx.has_quest_items(&[SEALED_BOX]) {
                    ctx.take_items(SEALED_BOX, 1);
                    let box_crumbles = ctx.roll_bool();
                    htmltext = if box_crumbles {
                        "31919-05.htm"
                    } else if open_box(ctx) {
                        "31919-03.htm"
                    } else {
                        "31919-04.htm"
                    }
                    .into();
                }
            }
            _ => {
                if let Ok(id) = event.parse::<i32>() {
                    if RCP_REWARDS.contains(&id) && ctx.quest_items_count(RELIC) >= 1000 {
                        ctx.take_items(RELIC, 1000);
                        ctx.give_items(id, 1);
                    }
                    htmltext = "31454-12.htm".into();
                }
            }
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let npc_id = ctx.npc_id;
        let cond = ctx.cond();
        let mut htmltext = ctx.no_quest_html();
        match npc_id {
            GHOST_OF_WIGOTH_1 => match cond {
                1 => htmltext = "31452-01.htm".into(),
                2 => htmltext = "31452-02.htm".into(),
                _ => {}
            },
            NAMELESS_SPIRIT => match cond {
                0 => {
                    htmltext = if ctx.player_level() >= MIN_LEVEL {
                        "31453-01.htm"
                    } else {
                        "31453-12.htm"
                    }
                    .into()
                }
                1 => {
                    htmltext = if ctx.has_quest_items(&GOBLETS) {
                        "31453-15.htm"
                    } else {
                        "31453-14.htm"
                    }
                    .into()
                }
                2 => htmltext = "31453-17.htm".into(),
                _ => {}
            },
            GHOST_OF_WIGOTH_2 if ctx.get_int(HALISHA_DEFEATED) == 1 => {
                let mut index = if ctx.has_quest_items(&GOBLETS) { 4 } else { 0 };
                let boxes = ctx.has_quest_items(&[SEALED_BOX]);
                let relics = ctx.quest_items_count(RELIC) >= 1000;
                index += match (boxes, relics) {
                    (true, true) => 3,
                    (false, true) => 2,
                    (true, false) => 1,
                    (false, false) => 0,
                };
                htmltext = format!("31454-0{index}.htm");
            }
            GHOST_OF_WIGOTH_2 => {}
            _ => htmltext = format!("{npc_id}-01.htm"),
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(-1, 3) else {
            return;
        };
        let Some(&(_, per_100_kills)) = BOXES_PER_100_KILLS.iter().find(|m| m.0 == ctx.npc_id)
        else {
            return;
        };
        let has_one_more = ctx.roll(100) < per_100_kills % 100;
        let count = i64::from(per_100_kills / 100 + i32::from(has_one_more));
        if count > 0 {
            ctx.retarget(member);
            ctx.give_items(SEALED_BOX, count);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
