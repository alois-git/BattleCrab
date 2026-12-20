//! Magical Power of Water - Part 1 (609) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00609_MagicalPowerOfWaterPart1/Q00609_MagicalPowerOfWaterPart1.java`.
//!
//! The green totem is stolen from Udan's box, if no enemy saw you first. The logic is shared with its mirror in
//! [`ketra_varka_quests`](super::ketra_varka_quests).

use super::ketra_varka_quests::*;

/// The enemy monsters: attacking one at cond 2 draws Udan's eye.
const ENEMIES: [i32; 21] = [
    21350, // Varka Silenos Recruit
    21351, // Varka Silenos Footman
    21353, // Varka Silenos Scout
    21354, // Varka Silenos Hunter
    21355, // Varka Silenos Shaman
    21357, // Varka Silenos Priest
    21358, // Varka Silenos Warrior
    21360, // Varka Silenos Medium
    21361, // Varka Silenos Magus
    21362, // Varka Silenos Officer
    21364, // Varka Silenos Seer
    21365, // Varka Silenos Great Magus
    21366, // Varka Silenos General
    21368, // Varka Silenos Great Seer
    21369, // Varka's Commander
    21370, // Varka's Elite Guard
    21371, // Varka's Head Magus
    21372, // Varka's Head Guard
    21373, // Varka's Prophet
    21374, // Prophet's Guard
    21375, // Disciple of Prophet
];

pub const QUEST: StolenTotemQuest = StolenTotemQuest {
    info: QuestInfo {
        id: 609,
        name: "Q00609_MagicalPowerOfWaterPart1",
        title: "Magical Power of Water - Part 1",
        html_dir: "quests/Q00609_MagicalPowerOfWaterPart1",
    },
    starter: 31371,
    shaman: 31372,
    box_npc: 31561,
    eye: 31684,
    attack_npcs: &ENEMIES,
    stolen_totem: 7237,
    totem: 7238,
    marks: [7212, 7213, 7214, 7215],
    talk_npcs: [31372, 31371, 31561],
    seen_text: "Udan has already seen your face!",
    eye_text: "You can't avoid the eyes of Udan!",
};
