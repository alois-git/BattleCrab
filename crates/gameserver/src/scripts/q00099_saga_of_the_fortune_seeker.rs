//! Saga of the Fortune Seeker (99) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00099_SagaOfTheFortuneSeeker/Q00099_SagaOfTheFortuneSeeker.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 99,
        name: "Q00099_SagaOfTheFortuneSeeker",
        description: "Saga of the Fortune Seeker",
        html_dir: "quests/Q00099_SagaOfTheFortuneSeeker",
        npc: [31594, 31623, 31600, 31600, 31601, 31646, 31649, 31650, 31654, 31655, 31657, 31600],
        items: [7080, 7608, 7081, 7514, 7297, 7328, 7359, 7390, 7421, 7452, 7109, 0],
        mob: [27260, 27248, 27309],
        guardian: 27216,
        class_id: 117,
        prev_class: 55,
        x: [191046, 46066, 46087],
        y: [-40640, -36396, -36372],
        z: [-3042, -1685, -1685],
        text: [
            "PLAYERNAME, You have an affinity for dangerous ideas. Are you ready to die?",
            "My time is up...",
            "I can't believe I must kneel to a Human!",
            "You dare to disturb the order of the shrine! Die, PLAYERNAME!",
            "My spirit is released from this shell. I'm getting close to Halisha...",
            "Mind your own business!",
            "This is a waste of time. Goodbye!",
            "Minervia! What's the matter?",
            "The princess is in danger. Why are you staring?",
            "Master PLAYERNAME! Come on, Hurry up!",
            "We can't fail! Master PLAYERNAME, Pull yourself together!",
            "What am I doing... I gotta' go! Goodbye.",
            "Dammit! I missed...!",
            "Sorry, but I must say goodbye again... Good luck to you!",
            "I can't yield the secret of the tablet!",
            "I'll stop here for now...",
            "PLAYERNAME, you dared to leave scar on my face! I'll kill you!!!",
            "PLAYERNAME, I won't forget your name...Ha!",
        ],
    }
}
