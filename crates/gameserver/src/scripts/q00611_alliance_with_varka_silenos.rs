//! Quest 611: Alliance with Varka Silenos.
//!
//! Badges of the enemy raise the alliance with Varka from level 1 to 5. The rules are
//! shared with another quest in [`ketra_varka_quests`](super::ketra_varka_quests).

use super::ketra_varka_quests::*;

/// The enemy monsters: badge chance (of 1000) and the first cond they drop at.
const DROPS: [BadgeDrop; 21] = [
    BadgeDrop {
        npc_id: 21324,
        chance: 500,
        min_cond: 1,
    }, // Ketra Orc Footman
    BadgeDrop {
        npc_id: 21325,
        chance: 500,
        min_cond: 1,
    }, // Ketra's War Hound
    BadgeDrop {
        npc_id: 21327,
        chance: 509,
        min_cond: 1,
    }, // Ketra Orc Raider
    BadgeDrop {
        npc_id: 21328,
        chance: 521,
        min_cond: 1,
    }, // Ketra Orc Scout
    BadgeDrop {
        npc_id: 21329,
        chance: 519,
        min_cond: 1,
    }, // Ketra Orc Shaman
    BadgeDrop {
        npc_id: 21331,
        chance: 500,
        min_cond: 2,
    }, // Ketra Orc Warrior
    BadgeDrop {
        npc_id: 21332,
        chance: 500,
        min_cond: 2,
    }, // Ketra Orc Lieutenant
    BadgeDrop {
        npc_id: 21334,
        chance: 509,
        min_cond: 2,
    }, // Ketra Orc Medium
    BadgeDrop {
        npc_id: 21335,
        chance: 518,
        min_cond: 2,
    }, // Ketra Orc Elite Soldier
    BadgeDrop {
        npc_id: 21336,
        chance: 518,
        min_cond: 2,
    }, // Ketra Orc White Captain
    BadgeDrop {
        npc_id: 21338,
        chance: 527,
        min_cond: 2,
    }, // Ketra Orc Seer
    BadgeDrop {
        npc_id: 21339,
        chance: 500,
        min_cond: 3,
    }, // Ketra Orc General
    BadgeDrop {
        npc_id: 21340,
        chance: 500,
        min_cond: 3,
    }, // Ketra Orc Battalion Commander
    BadgeDrop {
        npc_id: 21342,
        chance: 508,
        min_cond: 3,
    }, // Ketra Orc Grand Seer
    BadgeDrop {
        npc_id: 21343,
        chance: 628,
        min_cond: 2,
    }, // Ketra Commander
    BadgeDrop {
        npc_id: 21344,
        chance: 604,
        min_cond: 2,
    }, // Ketra Elite Guard
    BadgeDrop {
        npc_id: 21345,
        chance: 627,
        min_cond: 3,
    }, // Ketra's Head Shaman
    BadgeDrop {
        npc_id: 21346,
        chance: 604,
        min_cond: 3,
    }, // Ketra's Head Guard
    BadgeDrop {
        npc_id: 21347,
        chance: 649,
        min_cond: 3,
    }, // Ketra Prophet
    BadgeDrop {
        npc_id: 21348,
        chance: 626,
        min_cond: 3,
    }, // Prophet's Guard
    BadgeDrop {
        npc_id: 21349,
        chance: 626,
        min_cond: 3,
    }, // Prophet's Aide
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
        id: 611,
        name: "Q00611_AllianceWithVarkaSilenos",
        title: "Alliance with Varka Silenos",
        html_dir: "quests/Q00611_AllianceWithVarkaSilenos",
    },
    npc: 31378,
    drops: &DROPS,
    kill_npcs: &KILL_NPCS,
    war: &super::q00612_battle_against_ketra_orcs::QUEST,
    badges: [7226, 7227, 7228],
    valor: 7229,
    wisdom: 7230,
    marks: [7221, 7222, 7223, 7224, 7225],
    enemy_marks: [7211, 7212, 7213, 7214, 7215],
};
