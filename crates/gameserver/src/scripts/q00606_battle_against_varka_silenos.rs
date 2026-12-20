//! War with Varka Silenos (606) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00606_BattleAgainstVarkaSilenos/Q00606_BattleAgainstVarkaSilenos.java`.
//!
//! Varka manes buy Buffalo Horns, 20 for every 100. The logic is shared with its mirror in
//! [`ketra_varka_quests`](super::ketra_varka_quests).

use super::ketra_varka_quests::*;

/// The enemy monsters and their trophy chance of 1000.
const DROPS: [(i32, i32); 15] = [
    (21350, 500), // Varka Silenos Recruit
    (21353, 510), // Varka Silenos Scout
    (21354, 522), // Varka Silenos Hunter
    (21355, 519), // Varka Silenos Shaman
    (21357, 529), // Varka Silenos Priest
    (21358, 529), // Varka Silenos Warrior
    (21360, 539), // Varka Silenos Medium
    (21362, 539), // Varka Silenos Officer
    (21364, 558), // Varka Silenos Seer
    (21365, 568), // Varka Silenos Great Magus
    (21366, 568), // Varka Silenos General
    (21368, 568), // Varka Silenos Great Seer
    (21369, 664), // Varka's Commander
    (21371, 713), // Varka's Head Magus
    (21373, 738), // Varka's Prophet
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
        id: 606,
        name: "Q00606_BattleAgainstVarkaSilenos",
        title: "War with Varka Silenos",
        html_dir: "quests/Q00606_BattleAgainstVarkaSilenos",
    },
    npc: 31370,
    drops: &DROPS,
    kill_npcs: &KILL_NPCS,
    trophy: 7233,
    reward: 7186,
};
