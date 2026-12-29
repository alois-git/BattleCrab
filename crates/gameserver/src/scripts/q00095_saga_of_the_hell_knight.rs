//! Saga of the Hell Knight (95) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00095_SagaOfTheHellKnight/Q00095_SagaOfTheHellKnight.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 95,
        name: "Q00095_SagaOfTheHellKnight",
        description: "Saga of the Hell Knight",
        html_dir: "quests/Q00095_SagaOfTheHellKnight",
        npc: [31582, 31623, 31297, 31297, 31599, 31646, 31647, 31653, 31654, 31655, 31656, 31297],
        items: [7080, 7532, 7081, 7510, 7293, 7324, 7355, 7386, 7417, 7448, 7086, 0],
        mob: [27258, 27244, 27263],
        guardian: 27214,
        class_id: 91,
        prev_class: 6,
        x: [162268, 47391, 47429],
        y: [-76107, -56929, -56923],
        z: [-3192, -2370, -2383],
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
