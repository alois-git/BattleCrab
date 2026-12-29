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
