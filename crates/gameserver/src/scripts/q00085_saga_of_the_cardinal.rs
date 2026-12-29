//! Saga of the Cardinal (85) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00085_SagaOfTheCardinal/Q00085_SagaOfTheCardinal.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 85,
        name: "Q00085_SagaOfTheCardinal",
        description: "Saga of the Cardinal",
        html_dir: "quests/Q00085_SagaOfTheCardinal",
        npc: [30191, 31626, 31588, 31280, 31644, 31646, 31647, 31651, 31654, 31655, 31658, 31280],
        items: [7080, 7522, 7081, 7500, 7283, 7314, 7345, 7376, 7407, 7438, 7087, 0],
        mob: [27267, 27234, 27274],
        guardian: 27214,
        class_id: 97,
        prev_class: 16,
        x: [119518, 181215, 181227],
        y: [-28658, 36676, 36703],
        z: [-3811, -4812, -4816],
        text: [
            "PLAYERNAME! Bishop, how foolish to go against the will of god!",
            "Your faith is stronger than I thought. I'll pay you back next time.",
            "Tanakia! Forgive me. I couldn't fulfill your dream!",
            "PLAYERNAME, you are the won who's been bothering my minions?",
            "Damn! You've beaten me.",
            "Who are you? This isn't your business, coward.",
            "How weak. I'll forgive you this time because you made me laugh.",
            "You are stronger than I thought, but I'm no weakling!",
            "He's got a tough shell. PLAYERNAME! Let's fight together and crack his skull!",
            "PLAYERNAME! Pull yourself together.",
            "PLAYERNAME! We won't beat him unless we give it our all. Come on!",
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
