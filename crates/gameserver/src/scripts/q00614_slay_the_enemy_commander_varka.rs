//! Slay the enemy commander! (614) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00614_SlayTheEnemyCommanderVarka/Q00614_SlayTheEnemyCommanderVarka.java`.
//!
//! Ketra's Tayr's head buys the Wisdom Feather. The logic is shared with its mirror in
//! [`ketra_varka_quests`](super::ketra_varka_quests).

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
