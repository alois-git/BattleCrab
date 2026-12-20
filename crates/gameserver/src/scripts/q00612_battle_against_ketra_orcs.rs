//! War with Ketra Orcs (612) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00612_BattleAgainstKetraOrcs/Q00612_BattleAgainstKetraOrcs.java`.
//!
//! Ketra molars buy Seeds, 20 for every 100. The logic is shared with its mirror in
//! [`ketra_varka_quests`](super::ketra_varka_quests).

use super::ketra_varka_quests::*;

/// The enemy monsters and their trophy chance of 1000.
const DROPS: [(i32, i32); 15] = [
    (21324, 500), // Ketra Orc Footman
    (21327, 510), // Ketra Orc Raider
    (21328, 522), // Ketra Orc Scout
    (21329, 519), // Ketra Orc Shaman
    (21331, 529), // Ketra Orc Warrior
    (21332, 529), // Ketra Orc Lieutenant
    (21334, 539), // Ketra Orc Medium
    (21336, 548), // Ketra Orc White Captain
    (21338, 558), // Ketra Orc Seer
    (21339, 568), // Ketra Orc General
    (21340, 568), // Ketra Orc Battalion Commander
    (21342, 578), // Ketra Orc Grand Seer
    (21343, 664), // Ketra Commander
    (21345, 713), // Ketra's Head Shaman
    (21347, 738), // Ketra Prophet
];
const KILL_NPCS: [i32; 15] = {
    let mut ids = [0; 15];
    let mut i = 0;
    while i < DROPS.len() {
        ids[i] = DROPS[i].0;
        i += 1;
    }
    ids
};

pub const QUEST: BattleQuest = BattleQuest {
    info: QuestInfo {
        id: 612,
        name: "Q00612_BattleAgainstKetraOrcs",
        title: "War with Ketra Orcs",
        html_dir: "quests/Q00612_BattleAgainstKetraOrcs",
    },
    npc: 31377,
    drops: &DROPS,
    kill_npcs: &KILL_NPCS,
    trophy: 7234,
    reward: 7187,
};
