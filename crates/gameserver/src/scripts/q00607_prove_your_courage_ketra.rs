//! Quest 607: Prove your courage!
//!
//! The head of Varka's Shadith buys the Valor Totem. The rules are shared with another
//! quest in [`ketra_varka_quests`](super::ketra_varka_quests).

use super::ketra_varka_quests::*;

pub const QUEST: BossHeadQuest = BossHeadQuest {
    info: QuestInfo {
        id: 607,
        name: "Q00607_ProveYourCourageKetra",
        title: "Prove your courage!",
        html_dir: "quests/Q00607_ProveYourCourageKetra",
    },
    npc: 31370,
    boss: 25309,
    head: 7235,
    reward: 7219,
    mark: 7213,
};
