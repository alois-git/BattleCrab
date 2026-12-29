//! Saga of the Spectral Dancer (96) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00096_SagaOfTheSpectralDancer/Q00096_SagaOfTheSpectralDancer.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 96,
        name: "Q00096_SagaOfTheSpectralDancer",
        description: "Saga of the Spectral Dancer",
        html_dir: "quests/Q00096_SagaOfTheSpectralDancer",
        npc: [31582, 31623, 31284, 31284, 31611, 31646, 31649, 31653, 31654, 31655, 31656, 31284],
        items: [7080, 7527, 7081, 7511, 7294, 7325, 7356, 7387, 7418, 7449, 7092, 0],
        mob: [27272, 27245, 27264],
        guardian: 27216,
        class_id: 107,
        prev_class: 34,
        x: [162268, 47429, 47391],
        y: [-76107, -56923, -56929],
        z: [-3192, -2383, -2370],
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
