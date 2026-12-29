//! Saga of the Titan (75) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00075_SagaOfTheTitan/Q00075_SagaOfTheTitan.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 75,
        name: "Q00075_SagaOfTheTitan",
        description: "Saga of the Titan",
        html_dir: "quests/Q00075_SagaOfTheTitan",
        npc: [31327, 31624, 31289, 31290, 31607, 31646, 31649, 31651, 31654, 31655, 31658, 31290],
        items: [7080, 7539, 7081, 7490, 7273, 7304, 7335, 7366, 7397, 7428, 7098, 0],
        mob: [27292, 27224, 27283],
        guardian: 27216,
        class_id: 113,
        prev_class: 46,
        x: [119518, 181215, 181227],
        y: [-28658, 36676, 36703],
        z: [-3811, -4812, -4816],
        text: [
            "PLAYERNAME! You may follow me, but an Orc is no match for my giant's strength!",
            "Kuh...My body fails..This is the end!",
            "How could I lose with the powers of a giant? Aargh!!!",
            "You dare to disturb the order of the shrine! Die, PLAYERNAME!",
            "My spirit is released from this shell. I'm getting close to Halisha...",
            "Mind your own business!",
            "This is a waste of time. Goodbye!",
            "That's the enemy.",
            "PLAYERNAME! Why are you staring?",
            "PLAYERNAME. Nothing risked, nothing gained. Only those who fight enjoy the spoils of victory.",
            "A sword isn't jewelry, PLAYERNAME. Don't you agree?",
            "With no fight, I have no reason to stay.",
            "Miss...",
            "Pick your battles wisely, or you'll regret it.",
            "What a fool to challenge the giant of the Oroka tribe!",
            "Running low on steam. I must withdraw.",
            "PLAYERNAME. You're the one who defeated Guardian Muhark!",
            "PLAYERNAME....! I must succeed...",
        ],
    }
}
