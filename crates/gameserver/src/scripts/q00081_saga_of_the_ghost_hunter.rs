//! Saga of the Ghost Hunter (81) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00081_SagaOfTheGhostHunter/Q00081_SagaOfTheGhostHunter.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 81,
        name: "Q00081_SagaOfTheGhostHunter",
        description: "Saga of the Ghost Hunter",
        html_dir: "quests/Q00081_SagaOfTheGhostHunter",
        npc: [31603, 31624, 31286, 31615, 31617, 31646, 31649, 31653, 31654, 31655, 31656, 31616],
        items: [7080, 7518, 7081, 7496, 7279, 7310, 7341, 7372, 7403, 7434, 7104, 0],
        mob: [27301, 27230, 27304],
        guardian: 27216,
        class_id: 108,
        prev_class: 36,
        x: [162268, 47391, 47429],
        y: [-76107, -56929, -56923],
        z: [-3192, -2370, -2383],
        text: [
            "PLAYERNAME, you should leave if you fear god's wrath!",
            "What's going on?",
            "I'll see you again!",
            "Who are you? Why are you bothering my minions?",
            "No way!!!",
            "Why are you sticking your nose in our business?",
            "Who are you? How can a creature from the netherworld be so powerful?",
            "Is this the end?",
            "Show me what you're made of. Kill him!",
            "You think you can get him with that?",
            "Pull yourself together! He's trying to get away.",
            "Tell the Black Cat that I got his paid back.",
            "Black Cat, he'll blame me.",
            "I gotta' go now.",
            "Curse those who defy the gods!",
            "Einhasad is calling me.",
            "I'll kill you in the name of god.",
            "PLAYERNAME! See you later.",
        ],
    }
}
