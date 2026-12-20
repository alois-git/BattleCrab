//! Slay the enemy commander! (608) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00608_SlayTheEnemyCommanderKetra/Q00608_SlayTheEnemyCommanderKetra.java`.
//!
//! Varka's Mos's head buys the Wisdom Totem. The logic is shared with its mirror in
//! [`ketra_varka_quests`](super::ketra_varka_quests).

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
