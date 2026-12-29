//! Quest 614: Slay the enemy commander!
//!
//! The head of Ketra's Tayr buys the Wisdom Feather. The rules are shared with another
//! quest in [`ketra_varka_quests`](super::ketra_varka_quests).

use super::ketra_varka_quests::*;

pub const QUEST: BossHeadQuest = BossHeadQuest {
    info: QuestInfo {
        id: 614,
        name: "Q00614_SlayTheEnemyCommanderVarka",
        title: "Slay the enemy commander!",
        html_dir: "quests/Q00614_SlayTheEnemyCommanderVarka",
    },
    npc: 31377,
    boss: 25302,
    head: 7241,
    reward: 7230,
    mark: 7224,
};
