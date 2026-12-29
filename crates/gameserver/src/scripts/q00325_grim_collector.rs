//! Quest 325: Grim Collector.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const CURTIS: i32 = 30336;
const VARSAK: i32 = 30342;
const SAMED: i32 = 30434;
// Items
const ANATOMY_DIAGRAM: i32 = 1349;
const ZOMBIE_HEAD: i32 = 1350;
const ZOMBIE_HEART: i32 = 1351;
const ZOMBIE_LIVER: i32 = 1352;
const SKULL: i32 = 1353;
const RIB_BONE: i32 = 1354;
const SPINE: i32 = 1355;
const ARM_BONE: i32 = 1356;
const THIGH_BONE: i32 = 1357;
const COMPLETE_SKELETON: i32 = 1358;
const MIN_LEVEL: i32 = 15;
/// Drops: per monster, the first `(item, under)` whose `under` beats one
/// roll of 100.
const DROPLIST: [(i32, &[(i32, i32)]); 10] = [
    (
        20026,
        &[(ZOMBIE_HEAD, 30), (ZOMBIE_HEART, 50), (ZOMBIE_LIVER, 75)],
    ),
    (
        20029,
        &[(ZOMBIE_HEAD, 30), (ZOMBIE_HEART, 52), (ZOMBIE_LIVER, 75)],
    ),
    (
        20035,
        &[(SKULL, 5), (RIB_BONE, 15), (SPINE, 29), (THIGH_BONE, 79)],
    ),
    (
        20042,
        &[(SKULL, 6), (RIB_BONE, 19), (ARM_BONE, 69), (THIGH_BONE, 86)],
    ),
    (
        20045,
        &[(SKULL, 9), (SPINE, 59), (ARM_BONE, 77), (THIGH_BONE, 97)],
    ),
    (
        20051,
        &[(SKULL, 9), (RIB_BONE, 59), (SPINE, 79), (ARM_BONE, 100)],
    ),
    (
        20457,
        &[(ZOMBIE_HEAD, 40), (ZOMBIE_HEART, 60), (ZOMBIE_LIVER, 80)],
    ),
    (
        20458,
        &[(ZOMBIE_HEAD, 40), (ZOMBIE_HEART, 70), (ZOMBIE_LIVER, 100)],
    ),
    (
        20514,
        &[
            (SKULL, 6),
            (RIB_BONE, 21),
            (SPINE, 30),
            (ARM_BONE, 31),
            (THIGH_BONE, 64),
        ],
    ),
    (
        20515,
        &[
            (SKULL, 5),
            (RIB_BONE, 20),
            (SPINE, 31),
            (ARM_BONE, 33),
            (THIGH_BONE, 69),
        ],
    ),
];
const PIECES: [i32; 9] = [
    ZOMBIE_HEAD,
    SPINE,
    ARM_BONE,
    ZOMBIE_HEART,
    ZOMBIE_LIVER,
    SKULL,
    RIB_BONE,
    THIGH_BONE,
    COMPLETE_SKELETON,
];

pub struct Q00325GrimCollector;

fn number_of_pieces(ctx: &QuestCtx) -> i64 {
    PIECES.iter().map(|&p| ctx.quest_items_count(p)).sum()
}

/// Samed buys every piece: per-piece prices, a bonus over 10 pieces and
/// another with a complete skeleton.
fn payback(ctx: &mut QuestCtx) {
    let count = number_of_pieces(ctx);
    if count == 0 {
        return;
    }
    let prices = [
        (ZOMBIE_HEAD, 30),
        (ZOMBIE_HEART, 20),
        (ZOMBIE_LIVER, 20),
        (SKULL, 100),
        (RIB_BONE, 40),
        (SPINE, 14),
        (ARM_BONE, 14),
        (THIGH_BONE, 14),
        (COMPLETE_SKELETON, 341),
    ];
    let mut reward: i64 = prices
        .iter()
        .map(|&(item, price)| price * ctx.quest_items_count(item))
        .sum();
    if count > 10 {
        reward += 1629;
    }
    if ctx.has_quest_items(&[COMPLETE_SKELETON]) {
        reward += 543;
    }
    for (item, _) in prices {
        ctx.take_items(item, -1);
    }
    ctx.give_adena(reward, true);
}

impl QuestScript for Q00325GrimCollector {
    fn id(&self) -> i32 {
        325
    }

    fn name(&self) -> &'static str {
        "Q00325_GrimCollector"
    }

    fn description(&self) -> &'static str {
        "Grim Collector"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00325_GrimCollector"
    }

    fn start_npcs(&self) -> &[i32] {
        &[CURTIS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[CURTIS, VARSAK, SAMED]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            20026, 20029, 20035, 20042, 20045, 20051, 20457, 20458, 20514, 20515,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            ZOMBIE_HEAD,
            ZOMBIE_HEART,
            ZOMBIE_LIVER,
            SKULL,
            RIB_BONE,
            SPINE,
            ARM_BONE,
            THIGH_BONE,
            COMPLETE_SKELETON,
            ANATOMY_DIAGRAM,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30336-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30434-03.htm" => {
                if ctx.is_started() && !ctx.has_quest_items(&[ANATOMY_DIAGRAM]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(ANATOMY_DIAGRAM, 1);
                }
            }
            "30434-06.htm" => {
                if ctx.is_started() {
                    ctx.take_items(ANATOMY_DIAGRAM, -1);
                    payback(ctx);
                    ctx.exit_quest(true, true);
                }
            }
            "30434-07.htm" => {
                if ctx.is_started() {
                    payback(ctx);
                }
            }
            "30434-09.htm" => {
                if ctx.is_started() {
                    let skeletons = ctx.quest_items_count(COMPLETE_SKELETON);
                    if skeletons > 0 {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                        ctx.take_items(COMPLETE_SKELETON, -1);
                        ctx.give_adena(543 + 341 * skeletons, true);
                    }
                }
            }
            "30342-03.htm" => {
                if !ctx.has_quest_items(&[SPINE, ARM_BONE, SKULL, RIB_BONE, THIGH_BONE]) {
                    htmltext = "30342-02.htm".into();
                } else {
                    for bone in [SPINE, SKULL, ARM_BONE, RIB_BONE, THIGH_BONE] {
                        ctx.take_items(bone, 1);
                    }
                    if ctx.roll(10) < 9 {
                        ctx.give_items(COMPLETE_SKELETON, 1);
                    } else {
                        htmltext = "30342-04.htm".into();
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
                    "30336-01.htm"
                } else {
                    "30336-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let diagram = ctx.has_quest_items(&[ANATOMY_DIAGRAM]);
                let page = match ctx.npc_id {
                    CURTIS => Some(if diagram {
                        "30336-05.htm"
                    } else {
                        "30336-04.htm"
                    }),
                    SAMED => Some(if !diagram {
                        "30434-01.htm"
                    } else if number_of_pieces(ctx) == 0 {
                        "30434-04.htm"
                    } else if !ctx.has_quest_items(&[COMPLETE_SKELETON]) {
                        "30434-05.htm"
                    } else {
                        "30434-08.htm"
                    }),
                    VARSAK => Some("30342-01.htm"),
                    _ => None,
                };
                if let Some(page) = page {
                    htmltext = page.into();
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() || !ctx.has_quest_items(&[ANATOMY_DIAGRAM]) {
            return;
        }
        let chance = ctx.roll(100);
        let Some((_, drops)) = DROPLIST.iter().find(|d| d.0 == ctx.npc_id) else {
            return;
        };
        if let Some(&(item, _)) = drops.iter().find(|&&(_, under)| chance < under) {
            ctx.give_items(item, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
