//! Saga of the Duelist (73) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00073_SagaOfTheDuelist/Q00073_SagaOfTheDuelist.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 73,
        name: "Q00073_SagaOfTheDuelist",
        description: "Saga of the Duelist",
        html_dir: "quests/Q00073_SagaOfTheDuelist",
        npc: [30849, 31624, 31226, 31331, 31639, 31646, 31647, 31653, 31654, 31655, 31656, 31277],
        items: [7080, 7537, 7081, 7488, 7271, 7302, 7333, 7364, 7395, 7426, 7096, 7546],
        mob: [27289, 27222, 27281],
        guardian: 27214,
        class_id: 88,
        prev_class: 2,
        x: [162268, 47429, 47391],
        y: [-76107, -56923, -56929],
        z: [-3192, -2383, -2370],
        text: [
            "PLAYERNAME! Attack me? I'm immortal! I'm unrivaled!",
            "Ha! I'm immortal. This scar will soon heal. You'll die next time.",
            "Metellus! You promised me an immortal life! How could I, Swordmaster Iron, lose?",
            "You dare to disturb the order of the shrine! Die, PLAYERNAME!",
            "My spirit is released from this shell. I'm getting close to Halisha...",
            "Mind your own business!",
            "This is a waste of time... Goodbye!",
            "Fallen Angel? It's worth trying.",
            "Hey PLAYERNAME! Why don't you join? It's your best shot!",
            "Are you interested in immortal life, PLAYERNAME? It's too boring for me.",
            "Excellent, PLAYERNAME! Show me what you learned when your life was on the line!",
            "I have to go take a break.",
            "You missed?! What a fool you are!",
            "Fighting without risk, training without danger and growing without hardship will only lead to an inflated ego. Don't forget.",
            "Do you want an immortal life?",
            "Think it over. An immortal life and assured victory...",
            "That's good, PLAYERNAME! Do you want my blessing to improve your skills?",
            "PLAYERNAME! Why do you reject guaranteed victory?",
        ],
    }
}
