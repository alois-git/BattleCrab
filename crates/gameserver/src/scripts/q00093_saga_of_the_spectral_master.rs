//! Saga of the Spectral Master (93) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00093_SagaOfTheSpectralMaster/Q00093_SagaOfTheSpectralMaster.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 93,
        name: "Q00093_SagaOfTheSpectralMaster",
        description: "Saga of the Spectral Master",
        html_dir: "quests/Q00093_SagaOfTheSpectralMaster",
        npc: [30175, 31287, 31613, 30175, 31632, 31646, 31649, 31653, 31654, 31655, 31656, 31613],
        items: [7080, 7606, 7081, 7508, 7291, 7322, 7353, 7384, 7415, 7446, 7112, 0],
        mob: [27315, 27242, 27312],
        guardian: 27216,
        class_id: 111,
        prev_class: 41,
        x: [162268, 47429, 47391],
        y: [-76107, -56923, -56929],
        z: [-3192, -2383, -2370],
        text: [
            "You carouse with evil spirits, PLAYERNAME! You're not worthy of the holy wisdom!",
            "You're stubborn as a mule! I guess I can't boss you around any more!",
            "Could it be...? Defeated by a Dark Elf!",
            "You dare to disturb the order of the shrine! Die, PLAYERNAME!",
            "My spirit is released from this shell. I'm getting close to Halisha...",
            "Mind your own business!",
            "This is a waste of time. Goodbye!",
            "Shadow Summoner, I came here to help you.",
            "Shadow Summoner, PLAYERNAME! Fight with me!",
            "PLAYERNAME, You'll die if you don't kill him!",
            "Hurry, PLAYERNAME! Don't miss him!",
            "I can't hold on any longer...",
            "After all that...I missed him...",
            "Shadow summoner! May you be blessed!",
            "My master sent me here to kill you!",
            "The shadow is calling me...",
            "PLAYERNAME, you want to die early? I'll send you to the darkness!",
            "You deal in darkness, PLAYERNAME! I'll pay you back.",
        ],
    }
}
