//! Saga of the Hierophant (86) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00086_SagaOfTheHierophant/Q00086_SagaOfTheHierophant.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 86,
        name: "Q00086_SagaOfTheHierophant",
        description: "Saga of the Hierophant",
        html_dir: "quests/Q00086_SagaOfTheHierophant",
        npc: [30191, 31626, 31588, 31280, 31591, 31646, 31648, 31652, 31654, 31655, 31659, 31280],
        items: [7080, 7523, 7081, 7501, 7284, 7315, 7346, 7377, 7408, 7439, 7089, 0],
        mob: [27269, 27235, 27275],
        guardian: 27215,
        class_id: 98,
        prev_class: 17,
        x: [161719, 124355, 124376],
        y: [-92823, 82155, 82127],
        z: [-1893, -2803, -2796],
        text: [
            "PLAYERNAME! Prophet, how foolish to go against the will of god!",
            "Your faith is stronger than I thought. I'll deal with you next time.",
            "Tanakia! Forgive me. I couldn't fulfill your dream!",
            "Are you the one who's been bothering my minions, PLAYERNAME?",
            "Damn! I can't believe I've been beaten by you!",
            "Who are you? This is none of your business, coward.",
            "How weak. I'll forgive you this time because you made me laugh.",
            "I'll destroy the darkness surrounding the world with the power of light!",
            "PLAYERNAME! Fight the Fallen Angel with me. Show the true power of light!",
            "PLAYERNAME! Go! We must stop fighting here.",
            "We mustn't lose, PLAYERNAME! Pull yourself together!",
            "We'll meet again if fate wills it.",
            "I'll follow the cowardly devil.",
            "We'll meet again if fate wills it.",
            "For Shilen!",
            "I'll be back. I'll deal with you then.",
            "PLAYERNAME! Are you going to fight me?",
            "PLAYERNAME! I'll pay you back. I won't forget you.",
        ],
    }
}
