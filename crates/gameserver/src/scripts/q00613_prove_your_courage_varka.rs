//! Quest 613: Prove your courage!
//!
//! The head of Ketra's Hekaton buys the Valor Feather. The rules are shared with another
//! quest in [`ketra_varka_quests`](super::ketra_varka_quests).

use super::ketra_varka_quests::*;

pub const QUEST: BossHeadQuest = BossHeadQuest {
    info: QuestInfo {
        id: 613,
        name: "Q00613_ProveYourCourageVarka",
        title: "Prove your courage!",
        html_dir: "quests/Q00613_ProveYourCourageVarka",
    },
    npc: 31377,
    boss: 25299,
    head: 7240,
    reward: 7229,
    mark: 7223,
};
