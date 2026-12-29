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
            "PLAYERNAME! Pursued to here! However, I jumped out of the Banshouren boundaries! You look at the giant as the sign of power!",
            "... Oh ... good! So it was ... let's begin!",
            "I do not have the patience ..! I have been a giant force ...! Cough chatter ah ah ah!",
            "Paying homage to those who disrupt the orderly will be PLAYERNAME's death!",
            "Now, my soul freed from the shackles of the millennium, Halixia, to the back side I come ...",
            "Why do you interfere others' battles?",
            "This is a waste of time.. Say goodbye...!",
            "...That is the enemy",
            "...Goodness! PLAYERNAME you are still looking?",
            "PLAYERNAME ... Not just to whom the victory. Only personnel involved in the fighting are eligible to share in the victory.",
            "Your sword is not an ornament. Don't you think, PLAYERNAME?",
            "Goodness! I no longer sense a battle there now.",
            "let...",
            "Only engaged in the battle to bar their choice. Perhaps you should regret.",
            "The human nation was foolish to try and fight a giant's strength.",
            "Must...Retreat... Too...Strong.",
            "PLAYERNAME. Defeat...by...retaining...and...Mo...Hacker",
            "....! Fight...Defeat...It...Fight...Defeat...It...",
        ],
    }
}
