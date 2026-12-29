//! Quest 608: Slay the enemy commander!
//!
//! The head of Varka's Mos buys the Wisdom Totem. The rules are shared with another quest
//! in [`ketra_varka_quests`](super::ketra_varka_quests).

use super::ketra_varka_quests::*;

pub const QUEST: BossHeadQuest = BossHeadQuest {
    info: QuestInfo {
        id: 608,
        name: "Q00608_SlayTheEnemyCommanderKetra",
        title: "Slay the enemy commander!",
        html_dir: "quests/Q00608_SlayTheEnemyCommanderKetra",
    },
    npc: 31370,
    boss: 25312,
    head: 7236,
    reward: 7220,
    mark: 7214,
};
