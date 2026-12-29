//! Saga of the Sword Muse (72) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00072_SagaOfTheSwordMuse/Q00072_SagaOfTheSwordMuse.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 72,
        name: "Q00072_SagaOfTheSwordMuse",
        description: "Saga of the Sword Muse",
        html_dir: "quests/Q00072_SagaOfTheSwordMuse",
        npc: [30853, 31624, 31583, 31537, 31618, 31646, 31649, 31652, 31654, 31655, 31659, 31281],
        items: [7080, 7536, 7081, 7487, 7270, 7301, 7332, 7363, 7394, 7425, 7095, 6482],
        mob: [27288, 27221, 27280],
        guardian: 27216,
        class_id: 100,
        prev_class: 21,
        x: [161719, 124355, 124376],
        y: [-92823, 82155, 82127],
        z: [-1893, -2803, -2796],
        text: [
            "PLAYERNAME, You'd better listen.",
            "Huh? It's curtain time! I won't get any money.",
            "Ugh...It can't be...!",
            "You dare to disturb the order of the shrine! Die, PLAYERNAME!",
            "My spirit is released from this shell. I'm getting close to Halisha...",
            "Mind your own business!",
            "This is a waste of time. Goodbye!",
            "You won't get away this time, Narcissus!",
            "PLAYERNAME! Help me!",
            "You must be aware of your audience when singing, PLAYERNAME!",
            "You must work harder to be victorious, PLAYERNAME.",
            "My song is over, I must go. Goodbye!",
            "How could I miss!",
            "Don't forget. Song comes with harmony.",
            "Sing. Everyone will listen.",
            "You don't deserve my blessing.",
            "Do you reject my blessing, PLAYERNAME?",
            "But why, PLAYERNAME. Everyone would praise you!",
        ],
    }
}
