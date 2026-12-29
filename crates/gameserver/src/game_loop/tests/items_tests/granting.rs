//! Items that produce other items: extractable packs and the `GiveItem` /
//! `GiveItemRandom` item skills, including the weighted groups and the
//! enchant rolled onto what they create.

use super::*;

#[test]
fn item_skill_give_item_grants_reward_and_consumes_pack() {
    use crate::data::item_data::kinds::{ItemHandler, ItemKind};
    use crate::data::item_data::template::ItemTemplate;
    use crate::model::inventory::Inventory;
    use crate::model::skill::effects::SkillEffect;

    let (mut world, _db_tx, _db_rx, _link_rx) = test_world();
    world.id_pool = 0x4000_0000..0x4000_0100;
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);

    world.data.skill_data.insert_for_test(Skill {
        id: 22490,
        level: 5,
        name: "Mysterious Spiritshot d 5000".into(),
        magic_type: 2,
        effects: vec![SkillEffect::GiveItem {
            item_id: 21852,
            item_count: 5000,
            item_enchant_level: 0,
        }],
        ..Default::default()
    });
    world.data.item_data.insert_for_test(ItemTemplate {
        trade_flags: Default::default(),
        pre_conditions: Vec::new(),
        is_oly_restricted: false,
        for_npc: false,
        duration: -1,
        immediate_effect: true,
        ex_immediate_effect: false,
        default_action: crate::data::item_data::kinds::ActionType::SkillReduce,
        item_id: 22599,
        name: "Mysterious Blessed Spiritshot Pack (5000) (D-grade)".into(),
        kind: ItemKind::Etc,
        body_part: 0,
        weight: 1000,
        is_stackable: true,
        type1: 4,
        type2: 5,
        is_quest_item: false,
        is_sellable: true,
        price: 0,
        handler: ItemHandler::ItemSkills,
        crystal_type: crate::data::item_data::kinds::CrystalType::None,
        crystal_count: 0,
        attack_radius: 40,
        attack_angle: 0,
        mp_consume: 0,
        reduced_mp_consume: 0,
        reduced_mp_consume_chance: 0,
        reuse_delay: 0,
        item_skills: vec![(22490, 5)],
        etc_item_type: crate::data::item_data::kinds::EtcItemType::Other,
        enchant_enabled: false,
        is_magic_weapon: false,
    });
    world.data.item_data.insert_for_test(ItemTemplate {
        trade_flags: Default::default(),
        pre_conditions: Vec::new(),
        is_oly_restricted: false,
        for_npc: false,
        duration: -1,
        immediate_effect: false,
        ex_immediate_effect: false,
        default_action: crate::data::item_data::kinds::ActionType::Other,
        item_id: 21852,
        name: "Blessed Spiritshot: D-grade".into(),
        kind: ItemKind::Etc,
        body_part: 0,
        weight: 0,
        is_stackable: true,
        type1: 4,
        type2: 5,
        is_quest_item: false,
        is_sellable: true,
        price: 0,
        handler: ItemHandler::None,
        crystal_type: crate::data::item_data::kinds::CrystalType::None,
        crystal_count: 0,
        attack_radius: 40,
        attack_angle: 0,
        mp_consume: 0,
        reduced_mp_consume: 0,
        reduced_mp_consume_chance: 0,
        reuse_delay: 0,
        item_skills: Vec::new(),
        etc_item_type: crate::data::item_data::kinds::EtcItemType::Other,
        enchant_enabled: false,
        is_magic_weapon: false,
    });
    {
        let World { objects, data, .. } = &mut world;
        let inv = objects.get_component_mut::<Inventory>(&3001).unwrap();
        inv.add_item(&data.item_data, 9001, 22599, 1);
    }

    items::handle_use_item(&mut world, 1, &use_item_body(9001));

    let inv = world.objects.get_component::<Inventory>(&3001).unwrap();
    assert!(
        inv.items().iter().all(|i| i.item_id != 22599),
        "pack consumed"
    );
    let shots = inv
        .items()
        .iter()
        .find(|i| i.item_id == 21852)
        .expect("5000 Blessed Spiritshots granted, not lost");
    assert_eq!(shots.count, 5000);

    let packets = drain(&mut rx);
    assert!(
        ids_after_opcode(&packets, server_packets::opcodes::SYSTEM_MESSAGE)
            .into_iter()
            .any(|id| id == server_packets::sm_ids::YOU_HAVE_OBTAINED_S2_S1),
        "reward message sent"
    );
}

/// One group is chosen by its chance, and all its items are given together.
#[test]
fn item_skill_give_item_random_grants_one_weighted_group() {
    use crate::data::item_data::kinds::{ItemHandler, ItemKind};
    use crate::data::item_data::template::ItemTemplate;
    use crate::model::inventory::Inventory;
    use crate::model::skill::effects::{RestorationGroup, RestorationItem, SkillEffect};

    let (mut world, _db_tx, _db_rx, _link_rx) = test_world();
    world.id_pool = 0x4000_0000..0x4000_0100;
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    // The first roll is the unused critical roll. The second one chooses the group: 600,000
    // stands for 60 %, which lies in the second group (30 to 80).
    world.force_roll(0);
    world.force_roll(600_000);

    world.data.skill_data.insert_for_test(Skill {
        id: 323,
        name: "Quiver of Arrow".into(),
        magic_type: 2,
        effects: vec![SkillEffect::GiveItemRandom {
            groups: vec![
                RestorationGroup {
                    chance: 30.0,
                    items: vec![RestorationItem {
                        item_id: 1344,
                        count: 700,
                        min_enchant: 0,
                        max_enchant: 0,
                    }],
                },
                RestorationGroup {
                    chance: 50.0,
                    items: vec![RestorationItem {
                        item_id: 1344,
                        count: 1400,
                        min_enchant: 0,
                        max_enchant: 0,
                    }],
                },
                RestorationGroup {
                    chance: 20.0,
                    items: vec![RestorationItem {
                        item_id: 1344,
                        count: 2800,
                        min_enchant: 0,
                        max_enchant: 0,
                    }],
                },
            ],
        }],
        ..Default::default()
    });
    world.data.item_data.insert_for_test(ItemTemplate {
        trade_flags: Default::default(),
        pre_conditions: Vec::new(),
        is_oly_restricted: false,
        for_npc: false,
        duration: -1,
        immediate_effect: false,
        ex_immediate_effect: false,
        default_action: crate::data::item_data::kinds::ActionType::Other,
        item_id: 1344,
        name: "Mithril Arrow".into(),
        kind: ItemKind::Etc,
        body_part: 0,
        weight: 0,
        is_stackable: true,
        type1: 4,
        type2: 5,
        is_quest_item: false,
        is_sellable: true,
        price: 0,
        handler: ItemHandler::None,
        crystal_type: crate::data::item_data::kinds::CrystalType::None,
        crystal_count: 0,
        attack_radius: 40,
        attack_angle: 0,
        mp_consume: 0,
        reduced_mp_consume: 0,
        reduced_mp_consume_chance: 0,
        reuse_delay: 0,
        item_skills: Vec::new(),
        etc_item_type: crate::data::item_data::kinds::EtcItemType::Other,
        enchant_enabled: false,
        is_magic_weapon: false,
    });
    world.data.item_data.insert_for_test(ItemTemplate {
        trade_flags: Default::default(),
        pre_conditions: Vec::new(),
        is_oly_restricted: false,
        for_npc: false,
        duration: -1,
        immediate_effect: true,
        ex_immediate_effect: false,
        default_action: crate::data::item_data::kinds::ActionType::SkillReduce,
        item_id: 9999,
        name: "Quiver of Arrow scroll".into(),
        kind: ItemKind::Etc,
        body_part: 0,
        weight: 0,
        is_stackable: true,
        type1: 4,
        type2: 5,
        is_quest_item: false,
        is_sellable: true,
        price: 0,
        handler: ItemHandler::ItemSkills,
        crystal_type: crate::data::item_data::kinds::CrystalType::None,
        crystal_count: 0,
        attack_radius: 40,
        attack_angle: 0,
        mp_consume: 0,
        reduced_mp_consume: 0,
        reduced_mp_consume_chance: 0,
        reuse_delay: 0,
        item_skills: vec![(323, 1)],
        etc_item_type: crate::data::item_data::kinds::EtcItemType::Other,
        enchant_enabled: false,
        is_magic_weapon: false,
    });
    {
        let World { objects, data, .. } = &mut world;
        let inv = objects.get_component_mut::<Inventory>(&3001).unwrap();
        inv.add_item(&data.item_data, 9001, 9999, 1);
    }

    items::handle_use_item(&mut world, 1, &use_item_body(9001));

    let inv = world.objects.get_component::<Inventory>(&3001).unwrap();
    let arrows = inv
        .items()
        .iter()
        .find(|i| i.item_id == 1344)
        .expect("arrows granted");
    assert_eq!(
        arrows.count, 1400,
        "roll 60 lands in the 30..80 (second) slice"
    );
    let _ = &mut rx;
}

/// The enchant level is rolled between the two limits, both included.
#[test]
fn item_skill_give_item_random_rolls_enchant_on_created_item() {
    use crate::data::item_data::kinds::{ItemHandler, ItemKind};
    use crate::data::item_data::template::ItemTemplate;
    use crate::model::inventory::Inventory;
    use crate::model::skill::effects::{RestorationGroup, RestorationItem, SkillEffect};

    let (mut world, _db_tx, _db_rx, _link_rx) = test_world();
    world.id_pool = 0x4000_0000..0x4000_0100;
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    drain(&mut rx);
    // Three rolls are used in this order: the unused critical roll, the group (500,000
    // stands for 50 %) and the enchant level. The last one gives 3 + 1 = 4.
    world.force_roll(0);
    world.force_roll(500_000);
    world.force_roll(1);

    world.data.skill_data.insert_for_test(Skill {
        id: 324,
        name: "Enchanted Reward".into(),
        magic_type: 2,
        effects: vec![SkillEffect::GiveItemRandom {
            groups: vec![RestorationGroup {
                chance: 100.0,
                items: vec![RestorationItem {
                    item_id: 6001,
                    count: 1,
                    min_enchant: 3,
                    max_enchant: 5,
                }],
            }],
        }],
        ..Default::default()
    });
    // The reward is a non-stackable weapon so it carries an enchant.
    world.data.item_data.insert_for_test(ItemTemplate {
        trade_flags: Default::default(),
        pre_conditions: Vec::new(),
        is_oly_restricted: false,
        for_npc: false,
        duration: -1,
        immediate_effect: false,
        ex_immediate_effect: false,
        default_action: crate::data::item_data::kinds::ActionType::Other,
        item_id: 6001,
        name: "Enchanted Blade".into(),
        kind: ItemKind::Weapon,
        body_part: 0,
        weight: 0,
        is_stackable: false,
        type1: 0,
        type2: 0,
        is_quest_item: false,
        is_sellable: true,
        price: 0,
        handler: ItemHandler::None,
        crystal_type: crate::data::item_data::kinds::CrystalType::None,
        crystal_count: 0,
        attack_radius: 40,
        attack_angle: 0,
        mp_consume: 0,
        reduced_mp_consume: 0,
        reduced_mp_consume_chance: 0,
        reuse_delay: 0,
        item_skills: Vec::new(),
        etc_item_type: crate::data::item_data::kinds::EtcItemType::Other,
        enchant_enabled: false,
        is_magic_weapon: false,
    });
    world.data.item_data.insert_for_test(ItemTemplate {
        trade_flags: Default::default(),
        pre_conditions: Vec::new(),
        is_oly_restricted: false,
        for_npc: false,
        duration: -1,
        immediate_effect: true,
        ex_immediate_effect: false,
        default_action: crate::data::item_data::kinds::ActionType::SkillReduce,
        item_id: 9998,
        name: "Enchanted Reward scroll".into(),
        kind: ItemKind::Etc,
        body_part: 0,
        weight: 0,
        is_stackable: true,
        type1: 4,
        type2: 5,
        is_quest_item: false,
        is_sellable: true,
        price: 0,
        handler: ItemHandler::ItemSkills,
        crystal_type: crate::data::item_data::kinds::CrystalType::None,
        crystal_count: 0,
        attack_radius: 40,
        attack_angle: 0,
        mp_consume: 0,
        reduced_mp_consume: 0,
        reduced_mp_consume_chance: 0,
        reuse_delay: 0,
        item_skills: vec![(324, 1)],
        etc_item_type: crate::data::item_data::kinds::EtcItemType::Other,
        enchant_enabled: false,
        is_magic_weapon: false,
    });
    {
        let World { objects, data, .. } = &mut world;
        let inv = objects.get_component_mut::<Inventory>(&3001).unwrap();
        inv.add_item(&data.item_data, 9001, 9998, 1);
    }

    items::handle_use_item(&mut world, 1, &use_item_body(9001));

    let inv = world.objects.get_component::<Inventory>(&3001).unwrap();
    let blade = inv
        .items()
        .iter()
        .find(|i| i.item_id == 6001)
        .expect("blade granted");
    assert_eq!(
        blade.enchant_level, 4,
        "Rnd.get(3, 5) with forced roll 1 -> +4"
    );
    assert!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::YOU_HAVE_OBTAINED_A_S1_S2),
        "enchanted single grant uses the +S1 S2 message",
    );
}
