//! Saga of the Maestro (100) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00100_SagaOfTheMaestro/Q00100_SagaOfTheMaestro.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 100,
        name: "Q00100_SagaOfTheMaestro",
        description: "Saga of the Maestro",
        html_dir: "quests/Q00100_SagaOfTheMaestro",
        npc: [31592, 31273, 31597, 31597, 31596, 31646, 31648, 31653, 31654, 31655, 31656, 31597],
        items: [7080, 7607, 7081, 7515, 7298, 7329, 7360, 7391, 7422, 7453, 7108, 0],
        mob: [27259, 27249, 27308],
        guardian: 27215,
        class_id: 118,
        prev_class: 57,
        x: [162268, 47429, 47391],
        y: [-76107, -56923, -56929],
        z: [-3192, -2383, -2370],
        text: [
            "PLAYERNAME? You have an affinity for bad ideas. Are you ready to die?",
            "My time is up...",
            "I can't believe I must kneel before a Human!",
            "You dare to disturb the order of the shrine! Die, PLAYERNAME!",
            "My spirit is released from this shell. I'm getting close to Halisha...",
            "Mind your own business!",
            "This is a waste of time. Goodbye!",
            "You thief! Give me the Resonance Amulet!",
            "Ugh! PLAYERNAME, Help me!",
            "PLAYERNAME. Please, help me! Together we can beat him.",
            "PLAYERNAME! Are you going to let a guild member die?",
            "I'm sorry, but I gotta' go first!",
            "Aaaah! I couldn't get the Resonance Amulet.",
            "Take care! I gotta' go now~!",
            "I'm sorry, but it's my job to kill you now!",
            "What a waste of time!",
            "PLAYERNAME! How could you do this? I'll kill you!",
            "PLAYERNAME! I'll pay you back!",
        ],
    }
}
