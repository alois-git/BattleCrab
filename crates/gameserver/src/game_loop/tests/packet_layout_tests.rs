//! The layout of packets that the test client cannot check: the sizes and fields that the
//! original C4 server and aCis send.

use super::*;
use crate::model::components::social::Quests;
use crate::model::inventory::PaperdollSlot;
use crate::model::quest::{QuestState, state};

fn i32_at(packet: &[u8], offset: usize) -> i32 {
    i32::from_le_bytes(packet[offset..offset + 4].try_into().unwrap())
}

#[test]
fn a_skill_requirement_has_four_numbers() {
    let packet = server_packets::acquire_skill_info(1, 2, 3, 0, &[(57, 1000), (1666, 5)]);
    let first = 1 + 5 * 4;
    let second = first + 4 * 4;
    assert_eq!(packet.len(), second + 4 * 4);
    assert_eq!(i32_at(&packet, first + 8), 1000);
    assert_eq!(i32_at(&packet, second + 4), 1666);
}

#[test]
fn a_tried_on_two_handed_weapon_appears_twice() {
    let slots = [(PaperdollSlot::Head, 11), (PaperdollSlot::RHand, 22)].into();
    let packet = server_packets::shop_preview_info(&slots, 22);
    assert_eq!(packet.len(), 1 + 16 * 4);
    let item_at = |index: usize| i32_at(&packet, 1 + index * 4);
    assert_eq!(item_at(0), 0, "no underwear");
    assert_eq!((item_at(6), item_at(7), item_at(14)), (11, 22, 22));
}

#[test]
fn the_quest_list_marks_completed_quests() {
    let (world, ..) = test_world();
    let mut quests = Quests::default();
    let finished = "Q00001_LettersOfLove";
    quests.0.insert(
        finished.to_string(),
        QuestState {
            state: state::COMPLETED,
            ..Default::default()
        },
    );
    let quest_id = world.quests.quest_id(finished).unwrap() as usize;
    let packet = crate::network::enter_world::quest_list(&quests, &world.quests);
    assert_eq!(packet.len(), 1 + 2 + 128, "no started quest");
    assert_eq!(packet[3 + quest_id / 8], 1 << (quest_id % 8));
}
