//! Saga of the Wind Rider (80) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00080_SagaOfTheWindRider/Q00080_SagaOfTheWindRider.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 80,
        name: "Q00080_SagaOfTheWindRider",
        description: "Saga of the Wind Rider",
        html_dir: "quests/Q00080_SagaOfTheWindRider",
        npc: [31603, 31624, 31284, 31615, 31612, 31646, 31648, 31652, 31654, 31655, 31659, 31616],
        items: [7080, 7517, 7081, 7495, 7278, 7309, 7340, 7371, 7402, 7433, 7103, 0],
        mob: [27300, 27229, 27303],
        guardian: 27215,
        class_id: 101,
        prev_class: 23,
        x: [161719, 124314, 124355],
        y: [-92823, 82155, 82155],
        z: [-1893, -2803, -2803],
        text: [
            "PLAYERNAME! How could you desecrate a holy place?",
            "Leave before you are severely punished!",
            "Einhasad, don't give up on me!",
            "PLAYERNAME, so you're the one who's looking for me?",
            "A mere mortal has defeated me!",
            "How cowardly to intrude in other people's business.",
            "Time is up.",
            "I'll kill you with my sword!",
            "Help me!",
            "Don't miss!",
            "Keep pushing!",
            "I'll get him. You'll have your revenge.",
            "I missed him again. I'll kill you.",
            "I must follow him.",
            "Curse those who defy the gods!",
            "Einhasad is calling me.",
            "You would fight me, a messenger of the gods?",
            "PLAYERNAME! I won't forget you.",
        ],
    }
}
