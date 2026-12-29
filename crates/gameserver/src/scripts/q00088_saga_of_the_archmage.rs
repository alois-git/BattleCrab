//! Saga of the Archmage (88) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00088_SagaOfTheArchmage/Q00088_SagaOfTheArchmage.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 88,
        name: "Q00088_SagaOfTheArchmage",
        description: "Saga of the Archmage",
        html_dir: "quests/Q00088_SagaOfTheArchmage",
        npc: [30176, 31627, 31282, 31282, 31590, 31646, 31647, 31650, 31654, 31655, 31657, 31282],
        items: [7080, 7529, 7081, 7503, 7286, 7317, 7348, 7379, 7410, 7441, 7082, 0],
        mob: [27250, 27237, 27254],
        guardian: 27214,
        class_id: 94,
        prev_class: 12,
        x: [191046, 46066, 46087],
        y: [-40640, -36396, -36372],
        z: [-3042, -1685, -1685],
        text: [
            "Are you PLAYERNAME? Oh! I have the Resonance Amulet!",
            "You're feistier than I thought! I'll quit here for today.",
            "Aaargh! I can't believe I lost...",
            "Are you the one who's been bothering my minions, PLAYERNAME?",
            "Yikes! You're tough!",
            "Why do you interfere in other people's business...",
            "I'll stop here for today.",
            "I won't miss you this time!",
            "Dammit! This is too hard by myself... PLAYERNAME! Give me a hand!",
            "PLAYERNAME! Hurry up, we'll miss him.",
            "PLAYERNAME! Come on. Hurry up!",
            "I gotta' go follow him.",
            "Hey, quit running! Stop!",
            "See you next time~",
            "What? Think you can get in my way?",
            "You are so weak. I gotta' go now!",
            "PLAYERNAME! Good. I'll help you.",
            "PLAYERNAME, you're stronger than I thought. See you next time.",
        ],
    }
}
