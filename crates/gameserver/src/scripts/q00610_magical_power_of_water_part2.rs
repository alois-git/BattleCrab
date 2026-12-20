//! Magical Power of Water - Part 2 (610) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00610_MagicalPowerOfWaterPart2/Q00610_MagicalPowerOfWaterPart2.java`.
//!
//! The green totem summons Varka's guardian Ashutar at the Varka totem; his heart ends the quest. The logic is shared with its mirror in
//! [`ketra_varka_quests`](super::ketra_varka_quests).

use super::ketra_varka_quests::*;

pub const QUEST: GuardianHeartQuest = GuardianHeartQuest {
    info: QuestInfo {
        id: 610,
        name: "Q00610_MagicalPowerOfWaterPart2",
        title: "Magical Power of Water - Part 2",
        html_dir: "quests/Q00610_MagicalPowerOfWaterPart2",
    },
    shaman: 31372,
    enemy_totem: 31560,
    enemy_totem_loc: (105452, -36775, -1050, 34000),
    guardian: 25316,
    guardian_loc: (104825, -36926, -1136),
    totem: 7238,
    heart: 7239,
    talk_npcs: [31372, 31560],
    quest_items: [7238, 7239],
    summon_text: "The magical power of water comes from the power of storm and hail! If you dare to confront it, only death will await you!",
    respawn_var: "Q00610_respawn",
    despawn_timer: "despawn_ashutar",
};
