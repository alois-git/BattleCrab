//! Magical Power of Fire - Part 1 (615) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00615_MagicalPowerOfFirePart1/Q00615_MagicalPowerOfFirePart1.java`.
//!
//! The red totem is stolen from Asefa's box, if no enemy saw you first. The logic is shared with its mirror in
//! [`ketra_varka_quests`](super::ketra_varka_quests).

use super::ketra_varka_quests::*;

/// The enemy monsters: attacking one at cond 2 draws Asefa's eye.
const ENEMIES: [i32; 21] = [
    21324, // Ketra Orc Footman
    21325, // Ketra's War Hound
    21327, // Ketra Orc Raider
    21328, // Ketra Orc Scout
    21329, // Ketra Orc Shaman
    21331, // Ketra Orc Warrior
    21332, // Ketra Orc Lieutenant
    21334, // Ketra Orc Medium
    21335, // Ketra Orc Elite Soldier
    21336, // Ketra Orc White Captain
    21338, // Ketra Orc Seer
    21339, // Ketra Orc General
    21340, // Ketra Orc Battalion Commander
    21342, // Ketra Orc Grand Seer
    21343, // Ketra Commander
    21344, // Ketra Elite Guard
    21345, // Ketra's Head Shaman
    21346, // Ketra's Head Guard
    21347, // Ketra Prophet
    21348, // Prophet's Guard
    21349, // Prophet's Aide
];

pub const QUEST: StolenTotemQuest = StolenTotemQuest {
    info: QuestInfo {
        id: 615,
        name: "Q00615_MagicalPowerOfFirePart1",
        title: "Magical Power of Fire - Part 1",
        html_dir: "quests/Q00615_MagicalPowerOfFirePart1",
    },
    starter: 31378,
    shaman: 31379,
    box_npc: 31559,
    eye: 31684,
    attack_npcs: &ENEMIES,
    stolen_totem: 7242,
    totem: 7243,
    marks: [7222, 7223, 7224, 7225],
    talk_npcs: [31379, 31378, 31559],
    seen_text: "Asefa has already seen your face!",
    eye_text: "You can't avoid the eyes of Asefa!",
};
