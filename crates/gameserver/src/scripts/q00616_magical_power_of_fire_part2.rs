//! Magical Power of Fire - Part 2 (616) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00616_MagicalPowerOfFirePart2/Q00616_MagicalPowerOfFirePart2.java`.
//!
//! The red totem summons Ketra's guardian Nastron at the Ketra totem; his heart ends the quest. The logic is shared with its mirror in
//! [`ketra_varka_quests`](super::ketra_varka_quests).

use super::ketra_varka_quests::*;

pub const QUEST: GuardianHeartQuest = GuardianHeartQuest {
    info: QuestInfo {
        id: 616,
        name: "Q00616_MagicalPowerOfFirePart2",
        title: "Magical Power of Fire - Part 2",
        html_dir: "quests/Q00616_MagicalPowerOfFirePart2",
    },
    shaman: 31379,
    enemy_totem: 31558,
    enemy_totem_loc: (142368, -82512, -6487, 58000),
    guardian: 25306,
    guardian_loc: (142528, -82528, -6496),
    totem: 7243,
    heart: 7244,
    talk_npcs: [31379, 31558],
    quest_items: [7243, 7244],
    summon_text: "The magical power of fire is also the power of flames and lava! If you dare to confront it, only death will await you!",
    respawn_var: "Q00616_respawn",
    despawn_timer: "despawn_nastron",
};
