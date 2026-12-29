//! Quest 605: Alliance with Ketra Orcs.
//!
//! Badges of the enemy raise the alliance with Ketra from level 1 to 5. The rules are
//! shared with another quest in [`ketra_varka_quests`](super::ketra_varka_quests).

use super::ketra_varka_quests::*;

/// The enemy monsters: badge chance (of 1000) and the first cond they drop at.
const DROPS: [BadgeDrop; 21] = [
    BadgeDrop {
        npc_id: 21350,
        chance: 500,
        min_cond: 1,
    }, // Varka Silenos Recruit
    BadgeDrop {
        npc_id: 21351,
        chance: 500,
        min_cond: 1,
    }, // Varka Silenos Footman
    BadgeDrop {
        npc_id: 21353,
        chance: 509,
        min_cond: 1,
    }, // Varka Silenos Scout
    BadgeDrop {
        npc_id: 21354,
        chance: 521,
        min_cond: 1,
    }, // Varka Silenos Hunter
    BadgeDrop {
        npc_id: 21355,
        chance: 519,
        min_cond: 1,
    }, // Varka Silenos Shaman
    BadgeDrop {
        npc_id: 21357,
        chance: 500,
        min_cond: 2,
    }, // Varka Silenos Priest
    BadgeDrop {
        npc_id: 21358,
        chance: 500,
        min_cond: 2,
    }, // Varka Silenos Warrior
    BadgeDrop {
        npc_id: 21360,
        chance: 509,
        min_cond: 2,
    }, // Varka Silenos Medium
    BadgeDrop {
        npc_id: 21361,
        chance: 518,
        min_cond: 2,
    }, // Varka Silenos Magus
    BadgeDrop {
        npc_id: 21362,
        chance: 518,
        min_cond: 2,
    }, // Varka Silenos Officer
    BadgeDrop {
        npc_id: 21364,
        chance: 527,
        min_cond: 2,
    }, // Varka Silenos Seer
    BadgeDrop {
        npc_id: 21365,
        chance: 500,
        min_cond: 3,
    }, // Varka Silenos Great Magus
    BadgeDrop {
        npc_id: 21366,
        chance: 500,
        min_cond: 3,
    }, // Varka Silenos General
    BadgeDrop {
        npc_id: 21368,
        chance: 508,
        min_cond: 3,
    }, // Varka Silenos Great Seer
    BadgeDrop {
        npc_id: 21369,
        chance: 628,
        min_cond: 2,
    }, // Varka's Commander
    BadgeDrop {
        npc_id: 21370,
        chance: 604,
        min_cond: 2,
    }, // Varka's Elite Guard
    BadgeDrop {
        npc_id: 21371,
        chance: 627,
        min_cond: 3,
    }, // Varka's Head Magus
    BadgeDrop {
        npc_id: 21372,
        chance: 604,
        min_cond: 3,
    }, // Varka's Head Guard
    BadgeDrop {
        npc_id: 21373,
        chance: 649,
        min_cond: 3,
    }, // Varka's Prophet
    BadgeDrop {
        npc_id: 21374,
        chance: 626,
        min_cond: 3,
    }, // Prophet's Guard
    BadgeDrop {
        npc_id: 21375,
        chance: 626,
        min_cond: 3,
    }, // Disciple of Prophet
];
const KILL_NPCS: [i32; 21] = {
    let mut ids = [0; 21];
    let mut i = 0;
    while i < DROPS.len() {
        ids[i] = DROPS[i].npc_id;
        i += 1;
    }
    ids
};

pub const QUEST: AllianceQuest = AllianceQuest {
    info: QuestInfo {
        id: 605,
        name: "Q00605_AllianceWithKetraOrcs",
        title: "Alliance with Ketra Orcs",
        html_dir: "quests/Q00605_AllianceWithKetraOrcs",
    },
    npc: 31371,
    drops: &DROPS,
    kill_npcs: &KILL_NPCS,
    war: &super::q00606_battle_against_varka_silenos::QUEST,
    badges: [7216, 7217, 7218],
    valor: 7219,
    wisdom: 7220,
    marks: [7211, 7212, 7213, 7214, 7215],
    enemy_marks: [7221, 7222, 7223, 7224, 7225],
};
