//! Saga of Eva's Saint (87) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00087_SagaOfEvasSaint/Q00087_SagaOfEvasSaint.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 87,
        name: "Q00087_SagaOfEvasSaint",
        description: "Saga of Eva's Saint",
        html_dir: "quests/Q00087_SagaOfEvasSaint",
        npc: [30191, 31626, 31588, 31280, 31620, 31646, 31649, 31653, 31654, 31655, 31657, 31280],
        items: [7080, 7524, 7081, 7502, 7285, 7316, 7347, 7378, 7409, 7440, 7088, 0],
        mob: [27266, 27236, 27276],
        guardian: 27216,
        class_id: 105,
        prev_class: 30,
        x: [162268, 46087, 46066],
        y: [-76107, -36372, -36396],
        z: [-3192, -1685, -1685],
        text: [
            "PLAYERNAME! Elder, it's foolish of you to go against the will of the gods.",
            "Your faith is stronger than I thought. I'll pay you back next time.",
            "Tanakia! Forgive me. I couldn't fulfill your dream!",
            "Are you the one who's been bothering my minions, PLAYERNAME?",
            "Damn! I can't believe I've been beaten by you.",
            "Who are you? This is none of your business, coward.",
            "How weak. I'll forgive you this time because you made me laugh.",
            "You're stronger than I thought, but I'm no weakling either!",
            "He's got a tough shell. PLAYERNAME! Let's fight together and crack his skull!",
            "PLAYERNAME! Pull yourself together.",
            "PLAYERNAME! We'll never win unless we give it our all. Come on!",
            "I'll follow him.",
            "I missed again! He's hard to follow.",
            "We'll see what the future brings.",
            "For Shilen!",
            "I'll be back. I'll deal with you then.",
            "PLAYERNAME! Are you going to fight me?",
            "PLAYERNAME! I'll pay you back. I won't forget you.",
        ],
    }
}
