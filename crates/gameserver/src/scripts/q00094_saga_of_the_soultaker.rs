//! Saga of the Soultaker (94) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00094_SagaOfTheSoultaker/Q00094_SagaOfTheSoultaker.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 94,
        name: "Q00094_SagaOfTheSoultaker",
        description: "Saga of the Soultaker",
        html_dir: "quests/Q00094_SagaOfTheSoultaker",
        npc: [30832, 31623, 31279, 31279, 31645, 31646, 31648, 31650, 31654, 31655, 31657, 31279],
        items: [7080, 7533, 7081, 7509, 7292, 7323, 7354, 7385, 7416, 7447, 7085, 0],
        mob: [27257, 27243, 27265],
        guardian: 27215,
        class_id: 95,
        prev_class: 13,
        x: [191046, 46066, 46087],
        y: [-40640, -36396, -36372],
        z: [-3042, -1685, -1685],
        text: [
            "You're PLAYERNAME? I won't be like Hindemith!",
            "You're feistier than I thought! I'll stop here for today.",
            "Aargh! I can't believe I lost...",
            "Are you the one who is bothering my minions, PLAYERNAME?",
            "Yikes! You're tough!",
            "Mind your own business!",
            "I'll stop here for today.",
            "I can't let you commune with Tablet of Vision! Give me the Resonance Amulet!",
            "Dammit! I can't do this alone, PLAYERNAME! Give me a hand!",
            "PLAYERNAME! Hurry or we'll miss him.",
            "PLAYERNAME! Please hurry!",
            "I must follow him now.",
            "Are you running? Stop!",
            "See you next time.",
            "Are you betraying me? I thought something was wrong...I'll stop here.",
            "I gotta' go now.",
            "You're PLAYERNAME? Even two of you can't stop me!",
            "Dammit! My Resonance Amulet...PLAYERNAME, I'll never forget to pay you back.",
        ],
    }
}
