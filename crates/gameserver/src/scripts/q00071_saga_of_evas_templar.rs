//! Saga of Eva's Templar (71) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00071_SagaOfEvasTemplar/Q00071_SagaOfEvasTemplar.java`: the per-class
//! data of one saga; the quest itself is [`AbstractSagaQuest`](super::saga::SagaQuest).

use super::saga::SagaData;

pub fn saga() -> SagaData {
    SagaData {
        id: 71,
        name: "Q00071_SagaOfEvasTemplar",
        description: "Saga of Eva's Templar",
        html_dir: "quests/Q00071_SagaOfEvasTemplar",
        npc: [30852, 31624, 31278, 30852, 31638, 31646, 31648, 31651, 31654, 31655, 31658, 31281],
        items: [7080, 7535, 7081, 7486, 7269, 7300, 7331, 7362, 7393, 7424, 7094, 6482],
        mob: [27287, 27220, 27279],
        guardian: 27215,
        class_id: 99,
        prev_class: 20,
        x: [119518, 181215, 181227],
        y: [-28658, 36676, 36703],
        z: [-3811, -4812, -4816],
        text: [
            "A temple knight guards the Mother Tree! PLAYERNAME! Has Human contact made you forget that?",
            "I must stop. Remember, the ones you're protecting will someday defeat the Elves.",
            "What! That will just strengthen the enemy!",
            "You dare to disturb the order of the shrine! Die, PLAYERNAME!",
            "My spirit is releasing from this shell. I'm getting close to Halisha...",
            "Mind your own business!",
            "This is a waste of time. Goodbye!",
            "I'm not like my brother Panacea. Ghost of the past, begone!",
            "The Elves no longer rule! Help me, PLAYERNAME!",
            "Don't give up, PLAYERNAME! He' a demon from the past!",
            "Be proud, PLAYERNAME. We protect this world together.",
            "I have to go. I've got some business to take care of.",
            "Ugh! Don't let him get away!",
            "Don't forget your pride. You're protecting the world!",
            "Ha, ha, ha!...",
            "Kuh, huh...",
            "Aah! Kuh...PLAYERNAME!...Kuh, huh...",
            "PLAYERNAME!...Re... mem... Ugh...Uh...",
        ],
    }
}
