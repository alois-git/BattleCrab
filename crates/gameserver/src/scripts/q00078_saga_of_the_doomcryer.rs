//! Saga of the Doomcryer (78) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00078_SagaOfTheDoomcryer/Q00078_SagaOfTheDoomcryer.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 78,
        name: "Q00078_SagaOfTheDoomcryer",
        description: "Saga of the Doomcryer",
        html_dir: "quests/Q00078_SagaOfTheDoomcryer",
        npc: [31336, 31624, 31589, 31290, 31642, 31646, 31649, 31650, 31654, 31655, 31657, 31290],
        items: [7080, 7539, 7081, 7493, 7276, 7307, 7338, 7369, 7400, 7431, 7101, 0],
        mob: [27295, 27227, 27285],
        guardian: 27216,
        class_id: 116,
        prev_class: 52,
        x: [191046, 46087, 46066],
        y: [-40640, -36372, -36396],
        z: [-3042, -1685, -1685],
        text: [
            "Tejakar Sharuhi! PLAYERNAME, I'll show you the power of Sharuhi Mouth Mudaha!",
            "Aaargh! My soul won't keep quiet. Now I must take my leave.",
            "No, Sharuhi. You're soul is mine!",
            "You dare to disturb the order of the shrine! Die, PLAYERNAME!",
            "My spirit is released from this shell. I'm getting close to Halisha...",
            "Mind your own business!",
            "This is a waste of time. Goodbye!",
            "Tejakar Oroca! Tejakar Duda-Mara!",
            "PLAYERNAME, we must fight this soul together to prevent an everlasting winter!",
            "PLAYERNAME! The soul responds to you. May your attack quiet him!",
            "PLAYERNAME! Calm Sharuhi! He doesn't listen to me anymore.",
            "It's time to go! May the eternal flame bless you!",
            "He left...That's too bad..Too bad...",
            "Don't forget your strong will now!",
            "Ha! Nobody will rule over me anymore!",
            "Freedom... freedom... freedom!",
            "PLAYERNAME, You released me, but you also want to catch me. Ha!",
            "...PLAYERNAME...Me?....All right...I'll help you.",
        ],
    }
}
