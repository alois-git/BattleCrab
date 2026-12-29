//! Subclasses: adding, switching and replacing them, and what each class keeps for itself.

use super::*;

use std::collections::HashMap;

use crate::game_loop::character::subclass::{AddError, add_subclass, set_active_class};
use crate::model::Player;

const PLAYER: i32 = 2001;
const CID: u32 = 1;

fn sub_world() -> (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>) {
    let (mut world, db, l) = combat_test_world();
    // A handful of extra class templates so `add_subclass` has real targets.
    let base = world.data.player_templates.get(0).unwrap().clone();
    let mut all = vec![base.clone()];
    for id in 1..=6 {
        let mut t = base.clone();
        t.class_id = id;
        all.push(t);
    }
    world.data.player_templates = crate::data::PlayerTemplateData::from_vec(all);
    (world, db, l)
}

fn p(world: &World) -> &Player {
    world.objects.get_component::<Player>(&PLAYER).unwrap()
}

// ---------------------------------------------------------------------------

#[test]
fn a_new_character_has_no_subclasses_and_is_on_index_zero() {
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);

    assert_eq!(p(&world).class_index, 0);
    assert!(p(&world).subclasses.is_empty());
}

#[test]
fn adding_a_subclass_takes_the_first_slot_at_the_base_level() {
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);

    let index = add_subclass(&mut world, PLAYER, 3).expect("added");

    assert_eq!(index, 1, "slots are dense, starting at 1");
    let sub = p(&world).subclasses[0];
    assert_eq!(sub.class_id, 3);
    assert_eq!(
        sub.level, world.cfg.character.base_subclass_level,
        "a subclass starts at 40"
    );
    assert_eq!(p(&world).class_index, 0, "adding does not switch to it");
}

#[test]
fn the_base_class_cannot_be_taken_as_a_subclass() {
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    let base = p(&world).base_class_id;

    assert_eq!(
        add_subclass(&mut world, PLAYER, base),
        Err(AddError::AlreadyHave)
    );
}

#[test]
fn the_same_subclass_cannot_be_taken_twice() {
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_subclass(&mut world, PLAYER, 3).unwrap();

    assert_eq!(
        add_subclass(&mut world, PLAYER, 3),
        Err(AddError::AlreadyHave)
    );
}

#[test]
fn slots_are_capped_by_max_subclass() {
    let (mut world, _db, _l) = sub_world();
    world.cfg.character.max_subclass = 2;
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_subclass(&mut world, PLAYER, 3).unwrap();
    add_subclass(&mut world, PLAYER, 4).unwrap();

    assert_eq!(
        add_subclass(&mut world, PLAYER, 5),
        Err(AddError::SlotsFull)
    );
}

#[test]
fn an_unknown_class_is_refused() {
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);

    assert_eq!(
        add_subclass(&mut world, PLAYER, 9999),
        Err(AddError::UnknownClass)
    );
}

#[test]
fn switching_to_a_subclass_swaps_class_and_level() {
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_subclass(&mut world, PLAYER, 3).unwrap();

    assert!(set_active_class(&mut world, PLAYER, 1));

    assert_eq!(p(&world).class_index, 1);
    assert_eq!(p(&world).class_id, 3, "now playing the subclass");
    assert_eq!(p(&world).level, world.cfg.character.base_subclass_level);
}

#[test]
fn switching_back_restores_the_base_class_progress() {
    // The point of banking: the base class's level must survive a round trip
    // through a level-40 subclass.
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    let base_class = p(&world).base_class_id;
    // Put the base class on a distinctive level.
    crate::game_loop::death::set_level(&mut world, PLAYER, 7);
    let base_level = p(&world).level;
    add_subclass(&mut world, PLAYER, 3).unwrap();

    set_active_class(&mut world, PLAYER, 1);
    assert_eq!(p(&world).level, world.cfg.character.base_subclass_level);
    set_active_class(&mut world, PLAYER, 0);

    assert_eq!(p(&world).class_index, 0);
    assert_eq!(p(&world).class_id, base_class);
    assert_eq!(p(&world).level, base_level, "the base level came back");
}

#[test]
fn subclass_progress_is_banked_across_a_switch() {
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_subclass(&mut world, PLAYER, 3).unwrap();
    add_subclass(&mut world, PLAYER, 4).unwrap();
    set_active_class(&mut world, PLAYER, 1);
    // Level the subclass up while it is active.
    crate::game_loop::death::set_level(&mut world, PLAYER, 45);

    set_active_class(&mut world, PLAYER, 2); // away
    set_active_class(&mut world, PLAYER, 1); // and back

    assert_eq!(p(&world).level, 45, "slot 1 kept its own level");
}

#[test]
fn switching_to_a_slot_that_does_not_exist_fails() {
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);

    assert!(!set_active_class(&mut world, PLAYER, 3), "no such slot");
    assert_eq!(
        p(&world).class_index,
        0,
        "and the active class is untouched"
    );
}

#[test]
fn switching_to_the_already_active_class_is_a_no_op() {
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);

    assert!(!set_active_class(&mut world, PLAYER, 0));
}

#[test]
fn adding_a_subclass_is_persisted() {
    let (mut world, mut db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    let _ = drain_db(&mut db);

    add_subclass(&mut world, PLAYER, 3).unwrap();

    let cmds = drain_db(&mut db);
    assert!(
        cmds.iter().any(|c| matches!(
            c,
            db::DbCommand::StoreSubClass { class_id: 3, class_index: 1, level, .. }
                if *level == world.cfg.character.base_subclass_level
        )),
        "the new slot must reach the DB"
    );
}

// Every class has its own skills.

use crate::model::components::skills::SkillBook;

/// Put a skill in the book that the class tree would never grant, standing in
/// for one learned by hand from a trainer.
fn learn_by_hand(world: &mut World, skill_id: i32) {
    world
        .objects
        .get_component_mut::<SkillBook>(&PLAYER)
        .unwrap()
        .0
        .insert(skill_id, 3);
}

#[test]
fn a_hand_learned_skill_survives_a_switch_away_and_back() {
    // Skills learned from a trainer must come back too, not only those that a class gets
    // for free.
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_subclass(&mut world, PLAYER, 3).unwrap();
    learn_by_hand(&mut world, 7777);

    set_active_class(&mut world, PLAYER, 1);
    assert!(
        !knows(&world, 7777, PLAYER),
        "the subclass has its own, empty book"
    );
    set_active_class(&mut world, PLAYER, 0);

    assert!(
        knows(&world, 7777, PLAYER),
        "the base class got its hand-learned skill back"
    );
}

#[test]
fn each_slot_keeps_its_own_skills() {
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_subclass(&mut world, PLAYER, 3).unwrap();
    add_subclass(&mut world, PLAYER, 4).unwrap();

    set_active_class(&mut world, PLAYER, 1);
    learn_by_hand(&mut world, 8001);
    set_active_class(&mut world, PLAYER, 2);
    learn_by_hand(&mut world, 8002);

    assert!(knows(&world, 8002, PLAYER), "slot 2's own skill");
    assert!(!knows(&world, 8001, PLAYER), "and not slot 1's");

    set_active_class(&mut world, PLAYER, 1);
    assert!(knows(&world, 8001, PLAYER));
    assert!(!knows(&world, 8002, PLAYER));
}

#[test]
fn the_save_carries_every_slots_book() {
    let (mut world, mut db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_subclass(&mut world, PLAYER, 3).unwrap();
    set_active_class(&mut world, PLAYER, 1);
    learn_by_hand(&mut world, 8001);
    let _ = drain_db(&mut db);

    save_all_players(&mut world);

    let cmds = drain_db(&mut db);
    let save = cmds.iter().find_map(|c| match c {
        db::DbCommand::StorePlayer { save } => Some(save),
        _ => None,
    });
    let save = save.expect("a save went out");
    assert_eq!(save.class_index, 1, "the active index is recorded");
    assert!(
        save.skills.iter().any(|(id, _, _)| *id == 8001),
        "the active book carries the new skill"
    );
    assert!(
        save.skills_by_index.contains_key(&0),
        "and the base slot's book is banked alongside"
    );
}

// Every class has its own dyes and shortcuts.

use crate::model::components::player::Shortcuts;
use crate::model::components::skills::HennaSlots;

fn set_henna(world: &mut World, slot: usize, dye: i32) {
    world
        .objects
        .get_component_mut::<HennaSlots>(&PLAYER)
        .unwrap()
        .0[slot] = Some(dye);
}

fn henna(world: &World, slot: usize) -> Option<i32> {
    world
        .objects
        .get_component::<HennaSlots>(&PLAYER)
        .unwrap()
        .0[slot]
}

fn add_shortcut(world: &mut World, slot: i32, id: i32) {
    let sc = Shortcut {
        slot,
        page: 0,
        kind: ShortcutType::Skill,
        id,
        level: 1,
        character_type: 1,
        shared_reuse_group: -1,
    };
    world
        .objects
        .get_component_mut::<Shortcuts>(&PLAYER)
        .unwrap()
        .0
        .insert(slot, sc);
}

fn shortcut_ids(world: &World) -> Vec<i32> {
    world
        .objects
        .get_component::<Shortcuts>(&PLAYER)
        .map(|s| s.0.values().map(|sc| sc.id).collect())
        .unwrap_or_default()
}

#[test]
fn hennas_are_per_subclass() {
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_subclass(&mut world, PLAYER, 3).unwrap();
    set_henna(&mut world, 0, 111);

    set_active_class(&mut world, PLAYER, 1);
    assert_eq!(
        henna(&world, 0),
        None,
        "the subclass starts with bare slots"
    );
    set_active_class(&mut world, PLAYER, 0);

    assert_eq!(
        henna(&world, 0),
        Some(111),
        "the base class's dye came back"
    );
}

#[test]
fn shortcuts_are_per_subclass() {
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_subclass(&mut world, PLAYER, 3).unwrap();
    add_shortcut(&mut world, 1, 1001);

    set_active_class(&mut world, PLAYER, 1);
    assert!(
        !shortcut_ids(&world).contains(&1001),
        "the subclass has its own bar"
    );
    add_shortcut(&mut world, 1, 2002);
    set_active_class(&mut world, PLAYER, 0);

    let ids = shortcut_ids(&world);
    assert!(ids.contains(&1001), "the base bar came back");
    assert!(!ids.contains(&2002), "and did not inherit the subclass's");
}

#[test]
fn the_save_carries_hennas_and_shortcuts_for_every_slot() {
    let (mut world, mut db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_subclass(&mut world, PLAYER, 3).unwrap();
    set_henna(&mut world, 0, 111);
    add_shortcut(&mut world, 1, 1001);
    set_active_class(&mut world, PLAYER, 1);
    let _ = drain_db(&mut db);

    save_all_players(&mut world);

    let cmds = drain_db(&mut db);
    let save = cmds
        .iter()
        .find_map(|c| match c {
            db::DbCommand::StorePlayer { save } => Some(save),
            _ => None,
        })
        .expect("a save went out");
    assert!(
        save.hennas_by_index.contains_key(&0),
        "the base slot's dyes are banked"
    );
    assert!(
        save.shortcuts_by_index.contains_key(&0),
        "and its shortcut bar"
    );
}

// Subclasses at the village master.

use crate::game_loop::character::subclass::SUBCLASS_MIN_LEVEL;

const FIGHTER_MASTER: i32 = 30026; // Bitz, Talking Island (human)
const MASTER_OID: i32 = 9100;

/// A level 75 Gladiator next to a human fighter master, with the real data.
fn guild_master_world() -> (World, tokio::sync::mpsc::UnboundedReceiver<bytes::Bytes>) {
    let (mut world, _db, _l) = combat_test_world();
    world.data = dist::game_data_owned();
    // With `AltSubclassEverywhere` off, each master offers only the classes of his own
    // kind.
    world.cfg.character.alt_game_subclass_everywhere = false;
    world.cfg.character.alt_sub_class_without_quests = true;
    let mut rx = ingame_player(&mut world, 1, PLAYER, 0, 0, 0);
    {
        let p = world.objects.get_component_mut::<Player>(&PLAYER).unwrap();
        p.class_id = 2;
        p.base_class_id = 2;
    }
    crate::game_loop::death::set_level(&mut world, PLAYER, SUBCLASS_MIN_LEVEL);
    add_test_npc(
        &mut world,
        MASTER_OID,
        FIGHTER_MASTER,
        "VillageMaster",
        70,
        20,
        0,
        0,
    );
    world
        .objects
        .add_components(&PLAYER, LastFolkNpc(MASTER_OID));
    drain(&mut rx);
    (world, rx)
}

fn guild_master(
    world: &mut World,
    rx: &mut tokio::sync::mpsc::UnboundedReceiver<bytes::Bytes>,
    args: &str,
) -> Option<String> {
    drain(rx);
    bypass_from_open_page(world, 1, &format!("Script GuildMaster Subclass {args}"));
    drain(rx).iter().rev().find_map(|p| decode_npc_html(p))
}

#[test]
fn guild_master_offers_its_own_kind_and_adds_the_subclass() {
    let (mut world, mut rx) = guild_master_world();
    let html = guild_master(&mut world, &mut rx, "1").expect("add list");
    // A human fighter master offers Human/Elf fighter third classes only…
    assert!(html.contains("Subclass 4 3\""), "Warlord: {html}");
    assert!(html.contains("Subclass 4 20\""), "Temple Knight: {html}");
    assert!(
        !html.contains("Subclass 4 2\""),
        "not the base class: {html}"
    );
    assert!(!html.contains("Subclass 4 12\""), "no mystics: {html}");
    assert!(!html.contains("Subclass 4 33\""), "no dark elves: {html}");
    assert!(!html.contains("Subclass 4 57\""), "never Warsmith: {html}");

    // …and adding one switches to it.
    let html = guild_master(&mut world, &mut rx, "4 3").expect("added");
    assert!(
        html.contains("Congratulations"),
        "SubClass_AddOk.htm: {html}"
    );
    let p = world.objects.get_component::<Player>(&PLAYER).unwrap();
    assert_eq!(p.subclasses.len(), 1);
    assert_eq!(p.class_id, 3);
    assert_eq!(p.class_index, 1);
}

#[test]
fn guild_master_refuses_below_level_75_and_switches_back() {
    let (mut world, mut rx) = guild_master_world();
    crate::game_loop::death::set_level(&mut world, PLAYER, SUBCLASS_MIN_LEVEL - 1);
    guild_master(&mut world, &mut rx, "4 3");
    assert!(
        world
            .objects
            .get_component::<Player>(&PLAYER)
            .unwrap()
            .subclasses
            .is_empty(),
        "74 is not enough"
    );

    crate::game_loop::death::set_level(&mut world, PLAYER, SUBCLASS_MIN_LEVEL);
    guild_master(&mut world, &mut rx, "4 3");
    guild_master(&mut world, &mut rx, "5 0");
    let p = world.objects.get_component::<Player>(&PLAYER).unwrap();
    assert_eq!(
        (p.class_id, p.class_index),
        (2, 0),
        "back on the base class"
    );
}

/// A Gladiator who is past his third class change gets the same list: no similar
/// class, and never his own.
#[test]
fn a_third_occupation_is_offered_the_subclasses_of_its_second_one() {
    let (mut world, mut rx) = guild_master_world();
    let offered_to = |world: &mut World, rx: &mut _, class_id: i32| {
        let player = world.objects.get_component_mut::<Player>(&PLAYER).unwrap();
        (player.class_id, player.base_class_id) = (class_id, class_id);
        guild_master(world, rx, "1").expect("add list")
    };
    for (second, third, never_offered) in [(2, 88, 2), (5, 90, 20), (5, 90, 5)] {
        let list = offered_to(&mut world, &mut rx, second);
        assert_eq!(offered_to(&mut world, &mut rx, third), list);
        assert!(
            !list.contains(&format!("Subclass 4 {never_offered}\"")),
            "{list}"
        );
    }
}

/// Hand-made messages asking a fighter master for a mystic class.
#[test]
fn a_master_adds_and_replaces_only_with_classes_he_teaches() {
    const SORCERER: i32 = 12;
    let (mut world, mut rx) = guild_master_world();
    guild_master(&mut world, &mut rx, &format!("4 {SORCERER}"));
    assert!(p(&world).subclasses.is_empty());

    add_subclass(&mut world, PLAYER, 3).unwrap();
    guild_master(&mut world, &mut rx, &format!("7 1 {SORCERER}"));
    assert_eq!(p(&world).subclasses[0].class_id, 3);
}

#[test]
fn a_master_switches_only_to_classes_he_teaches() {
    const SORCERER: i32 = 12;
    let (mut world, mut rx) = guild_master_world();
    add_subclass(&mut world, PLAYER, SORCERER).unwrap();
    add_subclass(&mut world, PLAYER, 3).unwrap();
    let list = guild_master(&mut world, &mut rx, "2").expect("change list");
    assert!(
        list.contains("Subclass 5 0\"") && list.contains("Subclass 5 2\""),
        "{list}"
    );
    assert!(!list.contains("Subclass 5 1\""), "no Sorcerer here: {list}");

    for sorcerer_or_no_slot in ["5 1", "5 3"] {
        drain(&mut rx);
        bypass_from_open_page(
            &mut world,
            1,
            &format!("Script GuildMaster Subclass {sorcerer_or_no_slot}"),
        );
        let transfer_completed =
            crate::network::server_packets::sm_ids::THE_TRANSFER_OF_SUB_CLASS_HAS_BEEN_COMPLETED;
        assert!(!has_system_message(&drain(&mut rx), transfer_completed));
        assert_eq!(p(&world).class_index, 0);
    }
    world.tick += 1_000;
    guild_master(&mut world, &mut rx, "5 2");
    assert_eq!(p(&world).class_id, 3);
}

/// A mystic with only mystic classes finds nothing to switch to at a fighter
/// master.
#[test]
fn a_master_of_none_of_the_held_classes_sends_the_player_away() {
    let (mut world, mut rx) = guild_master_world();
    let player = world.objects.get_component_mut::<Player>(&PLAYER).unwrap();
    (player.class_id, player.base_class_id) = (12, 12);
    add_subclass(&mut world, PLAYER, 16).unwrap();
    let html = guild_master(&mut world, &mut rx, "2").unwrap();
    assert!(html.contains("find a Master of your Sub Class"), "{html}");
}

/// The level reached since the last switch counts for the next subclass.
#[test]
fn a_subclass_just_raised_to_75_allows_the_next_one() {
    let (mut world, mut rx) = guild_master_world();
    guild_master(&mut world, &mut rx, "4 3");
    guild_master(&mut world, &mut rx, "4 5");
    assert_eq!(p(&world).subclasses.len(), 1, "level 40 is too low");
    crate::game_loop::death::set_level(&mut world, PLAYER, SUBCLASS_MIN_LEVEL);
    world.tick += 1_000;
    guild_master(&mut world, &mut rx, "4 5");
    assert_eq!(p(&world).subclasses.len(), 2);
}

// ---------------------------------------------------------------------------
// The skills a subclass starts with (aCis `Player.addSubClass`).

/// Every skill of `class_id` up to level 40, at its highest level.
fn class_skills_at_40(world: &World, class_id: i32) -> Vec<(i32, i32)> {
    let mut skills =
        world
            .data
            .skill_trees
            .all_available_skills(class_id, 40, &HashMap::new(), true, true);
    skills.sort_unstable();
    assert!(skills.len() > 10, "a real skill tree");
    skills
}

fn knows_all(world: &World, skills: &[(i32, i32)]) -> bool {
    let book = &world.objects.get_component::<SkillBook>(&PLAYER).unwrap().0;
    skills.iter().all(|(id, level)| book.get(id) == Some(level))
}

#[test]
fn a_new_and_a_replaced_subclass_start_with_their_class_skills() {
    let (mut world, mut rx) = guild_master_world();
    guild_master(&mut world, &mut rx, "4 3");
    assert_eq!(p(&world).class_id, 3);
    assert!(knows_all(&world, &class_skills_at_40(&world, 3)));

    world.tick += 1_000;
    guild_master(&mut world, &mut rx, "7 1 5");
    assert_eq!(p(&world).class_id, 5);
    assert!(knows_all(&world, &class_skills_at_40(&world, 5)));
    let warlord_only = class_skills_at_40(&world, 3).into_iter().find(|(id, _)| {
        class_skills_at_40(&world, 5)
            .iter()
            .all(|(other, _)| other != id)
    });
    assert!(
        !knows(&world, warlord_only.unwrap().0, PLAYER),
        "the old subclass is gone"
    );
}

/// A Gladiator with a Warlord and a Sorcerer from before the start skills. He
/// plays the Warlord.
fn character_with_old_subclasses() -> db::CharData {
    let old_subclass = |class_id, class_index| crate::model::SubClass {
        class_id,
        class_index,
        level: 45,
        exp: 0,
        sp: 0,
    };
    let mut chr = dummy_char(PLAYER, "Old");
    (chr.base_class_id, chr.class_id, chr.level) = (2, 3, 45);
    chr.subclasses = vec![old_subclass(3, 1), old_subclass(12, 2)];
    chr
}

#[test]
fn old_subclasses_get_their_start_skills_once_at_login() {
    use crate::game_loop::character::subclass::give_missing_start_skills;
    let (mut world, _db, _l) = combat_test_world();
    world.data = dist::game_data_owned();
    let (raised, start_level) = class_skills_at_40(&world, 3)
        .into_iter()
        .find(|&(_, level)| level > 1)
        .unwrap();
    let (enchanted, _) = class_skills_at_40(&world, 3)
        .into_iter()
        .find(|&(id, _)| id != raised)
        .unwrap();
    let mut chr = character_with_old_subclasses();
    let base_skills = vec![(raised, 1, 0)];
    chr.skills_by_index.insert(0, base_skills.clone());
    chr.skills = vec![(raised, 1, 0), (enchanted, 60, 5), (7777, 3, 0)];

    give_missing_start_skills(&world, &mut chr);

    assert!(
        chr.skills.contains(&(raised, start_level, 0)),
        "a lower level is raised"
    );
    assert!(
        chr.skills.contains(&(enchanted, 60, 5)),
        "a higher or enchanted level stays"
    );
    assert!(chr.skills.contains(&(7777, 3, 0)), "other skills stay");
    let given = |skills: &[(i32, i32, i32)], (id, level): (i32, i32)| {
        skills.iter().any(|s| s.0 == id && s.1 >= level)
    };
    assert!(
        class_skills_at_40(&world, 3)
            .into_iter()
            .all(|skill| given(&chr.skills, skill))
    );
    assert!(
        class_skills_at_40(&world, 12)
            .into_iter()
            .all(|skill| given(&chr.skills_by_index[&2], skill))
    );
    assert_eq!(
        chr.skills_by_index[&0], base_skills,
        "the base class is not touched"
    );

    // Only once: a skill lost later does not come back.
    chr.skills.clear();
    chr.skills_by_index.insert(2, Vec::new());
    give_missing_start_skills(&world, &mut chr);
    assert!(chr.skills.is_empty() && chr.skills_by_index[&2].is_empty());
}

/// The whole way in: character select, then the world, then the next save.
#[test]
fn an_old_subclass_logs_in_with_its_start_skills_and_saves_them() {
    let (mut world, _db, _l) = combat_test_world();
    world.data = dist::game_data_owned();
    let (out_tx, _out_rx) = tokio::sync::mpsc::unbounded_channel();
    let session = lobby_session(CID, out_tx, "bob", vec![character_with_old_subclasses()]);
    world.clients.insert(CID, ClientSession::InLobby(session));
    let mut first_slot = PacketWriter::new();
    first_slot.write_i32(0);
    handle_character_select(&mut world, CID, &first_slot.into_bytes());
    handle_enter_world(&mut world, CID);

    let warlord_skills = class_skills_at_40(&world, 3);
    let book = &world.objects.get_component::<SkillBook>(&PLAYER).unwrap().0;
    // Level 45 brings some of them higher by itself.
    assert!(
        warlord_skills
            .iter()
            .all(|(id, level)| book.get(id) >= Some(level))
    );
    let save = crate::game_loop::net::build_save_data(&world, PLAYER).unwrap();
    assert!(save.skills.len() >= warlord_skills.len());
    assert!(save.skills_by_index[&2].len() >= class_skills_at_40(&world, 12).len());
    assert_eq!(
        save.variables
            .iter()
            .filter(|(var, _)| var.starts_with("SUBCLASS_START_SKILLS_GIVEN_"))
            .count(),
        2
    );
}

// Class changes.

use crate::game_loop::character::subclass::set_class_id;

#[test]
fn a_class_change_on_the_base_slot_moves_the_base_class() {
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);

    assert!(set_class_id(&mut world, PLAYER, 5));

    assert_eq!(p(&world).class_id, 5);
    assert_eq!(
        p(&world).base_class_id,
        5,
        "advancing on the base slot changes what you are"
    );
}

#[test]
fn a_class_change_on_a_subclass_leaves_the_base_class_alone() {
    // A class change on a subclass must not touch the base class.
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    let base = p(&world).base_class_id;
    add_subclass(&mut world, PLAYER, 3).unwrap();
    set_active_class(&mut world, PLAYER, 1);

    assert!(set_class_id(&mut world, PLAYER, 5));

    assert_eq!(p(&world).class_id, 5, "the active class advanced");
    assert_eq!(
        p(&world).base_class_id,
        base,
        "the BASE class must not move"
    );
    assert_eq!(
        p(&world)
            .subclasses
            .iter()
            .find(|s| s.class_index == 1)
            .unwrap()
            .class_id,
        5,
        "the slot itself records the new class"
    );
}

#[test]
fn the_subclass_slots_new_class_survives_a_switch_away_and_back() {
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_subclass(&mut world, PLAYER, 3).unwrap();
    set_active_class(&mut world, PLAYER, 1);
    set_class_id(&mut world, PLAYER, 5);

    set_active_class(&mut world, PLAYER, 0);
    set_active_class(&mut world, PLAYER, 1);

    assert_eq!(p(&world).class_id, 5, "the advanced slot kept its class");
}

#[test]
fn an_unknown_class_is_rejected() {
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    let before = p(&world).class_id;

    assert!(!set_class_id(&mut world, PLAYER, 9999));

    assert_eq!(p(&world).class_id, before, "nothing moved");
}

#[test]
fn a_class_change_broadcasts_the_visual_effect() {
    let (mut world, _db, _l) = sub_world();
    let mut out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    let _ = drain(&mut out);

    set_class_id(&mut world, PLAYER, 5);

    let packets = drain(&mut out);
    assert!(
        packets
            .iter()
            .any(|p| p.first() == Some(&server_packets::opcodes::MAGIC_SKILL_USE)),
        "onlookers (and the player) should see the class-change flash"
    );
}

// Reuse times when the class changes.

#[test]
fn a_class_switch_clears_skill_cooldowns() {
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_subclass(&mut world, PLAYER, 3).unwrap();
    let until_tick = world.tick + 100_000;
    arm_reuse(
        &mut world,
        PLAYER,
        1234,
        model::SkillReuse {
            skill_level: 1,
            until_tick,
            total_ms: 600_000,
        },
    );

    set_active_class(&mut world, PLAYER, 1);

    assert!(
        world
            .objects
            .get_component::<Reuses>(&PLAYER)
            .unwrap()
            .0
            .is_empty(),
        "the subclass does not inherit the base class's cooldowns"
    );

    set_active_class(&mut world, PLAYER, 0);
    assert!(
        has_cooldown(&world, 1234),
        "and leaving the class does not reset them"
    );
}

fn has_cooldown(world: &World, reuse_key: i32) -> bool {
    world
        .objects
        .get_component::<Reuses>(&PLAYER)
        .unwrap()
        .0
        .contains_key(&reuse_key)
}

#[test]
fn cooldowns_are_saved_under_the_active_class_index() {
    let (mut world, mut db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_subclass(&mut world, PLAYER, 3).unwrap();
    set_active_class(&mut world, PLAYER, 1);
    let until_tick = world.tick + 100_000;
    arm_reuse(
        &mut world,
        PLAYER,
        1234,
        model::SkillReuse {
            skill_level: 1,
            until_tick,
            total_ms: 600_000,
        },
    );
    let _ = drain_db(&mut db);

    save_all_players(&mut world);

    let cmds = drain_db(&mut db);
    let save = cmds
        .iter()
        .find_map(|c| match c {
            db::DbCommand::StorePlayer { save } => Some(save),
            _ => None,
        })
        .expect("a save went out");
    assert_eq!(
        save.class_index, 1,
        "the reuse rows go under the active slot, not index 0"
    );
    assert!(!save.skill_reuses.is_empty(), "and the cooldown is in them");
}

/// The old subclass is deleted with its skills, dyes and shortcuts, and the player switches
/// to the new one. If the new class is refused, the old one is still lost and the player
/// returns to the base class.
#[test]
fn modify_subclass_wipes_the_slot_and_replaces_it() {
    use crate::game_loop::character::subclass::modify_subclass;
    let (mut world, mut db_rx, _l) = sub_world();
    let _rx = ingame_player(&mut world, 1, PLAYER, 0, 0, 0);
    add_subclass(&mut world, PLAYER, 3).unwrap();
    // Bank something under index 1 so the wipe is observable.
    {
        let p = world.objects.get_component_mut::<Player>(&PLAYER).unwrap();
        p.hennas_by_index.insert(1, vec![(1, 42)]);
        p.skills_by_index.insert(1, vec![(56, 1, 0)]);
    }
    drain_db(&mut db_rx);

    assert!(modify_subclass(&mut world, PLAYER, 1, 4), "replaced");
    let pl = p(&world);
    assert_eq!(pl.subclasses.len(), 1, "still one slot");
    assert_eq!(pl.subclasses[0].class_id, 4, "the new class holds it");
    assert_eq!(pl.subclasses[0].class_index, 1, "in the freed index");
    assert_eq!(pl.class_index, 1, "and the player switched onto it");
    assert!(
        !pl.hennas_by_index.contains_key(&1) || pl.hennas_by_index[&1].is_empty(),
        "the old slot's banked hennas are gone"
    );
    assert!(
        pl.skills_by_index.get(&1).is_none_or(|v| v.is_empty()),
        "…and its banked skills"
    );
    assert!(
        drain_db(&mut db_rx)
            .iter()
            .any(|c| matches!(c, db::DbCommand::WipeSubclassSlot { class_index: 1, .. })),
        "the slot's DB rows are wiped"
    );

    // An unknown class costs the old subclass too.
    assert!(!modify_subclass(&mut world, PLAYER, 1, 9999), "refused");
    let pl = p(&world);
    assert!(pl.subclasses.is_empty(), "the slot is gone even on failure");
    assert_eq!(pl.class_index, 0, "reverted to the base class");
}

// What a class change ends and what it restores.

use crate::model::components::stats::{PlayerVitals, Vitals};
use crate::model::skill::effects::{SkillEffect, StatModifierEffect};
use crate::model::skill::target::OperateType;

const BASE_PASSIVE: i32 = 9201;
const SUB_PASSIVE: i32 = 9202;

fn learn_passive(world: &mut World, skill_id: i32, stat: Stat, amount: f64) {
    let passive = Skill {
        id: skill_id,
        level: 1,
        operate_type: OperateType::Passive,
        effects: vec![SkillEffect::StatModifier(StatModifierEffect {
            stat,
            amount,
            ..Default::default()
        })],
        ..Default::default()
    };
    learn_skill(world, PLAYER, &passive);
    crate::game_loop::stats::passive_skills::recompute_conditioned_passives(world, PLAYER);
}

#[test]
fn passive_bonuses_stay_with_their_class() {
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    let bonus =
        |world: &World| crate::game_loop::helpers::stat_add(world, PLAYER, Stat::PhysicalDefence);
    learn_passive(&mut world, BASE_PASSIVE, Stat::PhysicalDefence, 10.0);
    add_subclass(&mut world, PLAYER, 3).unwrap();
    assert_eq!(bonus(&world), 10.0);

    set_active_class(&mut world, PLAYER, 1);
    assert_eq!(bonus(&world), 0.0);
    learn_passive(&mut world, SUB_PASSIVE, Stat::PhysicalDefence, 300.0);
    assert_eq!(bonus(&world), 300.0);

    for _ in 0..2 {
        set_active_class(&mut world, PLAYER, 0);
        assert_eq!(bonus(&world), 10.0);
        set_active_class(&mut world, PLAYER, 1);
        assert_eq!(bonus(&world), 300.0);
    }
}

#[test]
fn a_switch_ends_buffs_charges_and_the_exp_owed_to_a_resurrection() {
    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_subclass(&mut world, PLAYER, 3).unwrap();
    give_flag_buff(&mut world, PLAYER, 9300, 0);
    let player = world.objects.get_component_mut::<Player>(&PLAYER).unwrap();
    player.charges = 5;
    player.lost_exp_on_death = 1_000;

    set_active_class(&mut world, PLAYER, 1);

    assert!(!all_buff_ids(&world, PLAYER).contains(&9300));
    assert_eq!((p(&world).charges, p(&world).lost_exp_on_death), (0, 0));
}

#[test]
fn noble_skills_follow_the_character_and_hero_skills_the_base_class() {
    const NOBLE_SKILL: i32 = 1323;
    const HERO_SKILL: i32 = 395;
    let (mut world, _db, _l) = sub_world();
    world
        .data
        .skill_trees
        .set_noble_skills_for_test(vec![(NOBLE_SKILL, 1)]);
    world
        .data
        .skill_trees
        .set_hero_skills_for_test(vec![(HERO_SKILL, 1)]);
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    crate::game_loop::admin::hero::set_noble(&mut world, PLAYER, true);
    crate::game_loop::admin::hero::set_hero(&mut world, PLAYER, true);
    add_subclass(&mut world, PLAYER, 3).unwrap();
    for key in [NOBLE_SKILL, 1234] {
        let until_tick = world.tick + 100_000;
        arm_reuse(
            &mut world,
            PLAYER,
            key,
            model::SkillReuse {
                skill_level: 1,
                until_tick,
                total_ms: 600_000,
            },
        );
    }

    set_active_class(&mut world, PLAYER, 1);
    assert!(knows(&world, NOBLE_SKILL, PLAYER));
    assert!(!knows(&world, HERO_SKILL, PLAYER));
    assert!(
        has_cooldown(&world, NOBLE_SKILL),
        "a noble skill keeps its cooldown"
    );
    assert!(!has_cooldown(&world, 1234));

    // Nobility lost on the subclass must not come back with the base class.
    crate::game_loop::admin::hero::set_noble(&mut world, PLAYER, false);
    set_active_class(&mut world, PLAYER, 0);
    assert!(knows(&world, HERO_SKILL, PLAYER));
    assert!(!knows(&world, NOBLE_SKILL, PLAYER));
}

#[test]
fn a_switch_neither_heals_nor_hurts() {
    let (mut world, _db, _l) = sub_world();
    let mut templates = Vec::new();
    for class_id in [0, 3] {
        let mut template = world.data.player_templates.get(class_id).unwrap().clone();
        template.hp_table = (0..90).map(|level| f64::from(level) * 20.0).collect();
        templates.push(template);
    }
    world.data.player_templates = crate::data::PlayerTemplateData::from_vec(templates);
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    crate::game_loop::death::set_level(&mut world, PLAYER, 7);
    learn_passive(&mut world, BASE_PASSIVE, Stat::MaxHp, 5_000.0);
    add_subclass(&mut world, PLAYER, 3).unwrap();
    let set_hp = |world: &mut World, hp: f64| {
        world
            .objects
            .get_component_mut::<Vitals>(&PLAYER)
            .unwrap()
            .cur_hp = hp;
    };
    world
        .objects
        .get_component_mut::<PlayerVitals>(&PLAYER)
        .unwrap()
        .cur_cp = 1.0;

    set_hp(&mut world, 11.0);
    set_active_class(&mut world, PLAYER, 1);
    assert_eq!(hp_of(&world, PLAYER), 11.0, "up to level 40");
    assert_eq!(pcp(&world, PLAYER).cur_cp, 1.0);
    set_active_class(&mut world, PLAYER, 0);
    assert_eq!(hp_of(&world, PLAYER), 11.0, "and back down");

    set_hp(&mut world, 4_000.0);
    set_active_class(&mut world, PLAYER, 1);
    let max_hp = f64::from(pvit(&world, PLAYER).max_hp);
    assert!(max_hp < 4_000.0);
    assert_eq!(hp_of(&world, PLAYER), max_hp, "limited to the new maximum");
}

// ---------------------------------------------------------------------------
// Progress across a relog.

/// Saves the player to the database and loads them back, as a logout followed
/// by a login does.
async fn relog(world: &mut World, conn: &models::sea_orm::DatabaseConnection) -> db::CharData {
    let save = crate::game_loop::net::build_save_data(world, PLAYER).unwrap();
    db::store_player(conn, &save).await;
    let (event_tx, event_rx) = std::sync::mpsc::channel();
    db::reload(conn, &db::EventTx(event_tx), CID, "bob".into(), false).await;
    let crate::events::GameEvent::Db(db::DbEvent::CharactersLoaded { mut chars, .. }) =
        event_rx.recv().unwrap()
    else {
        panic!("expected the character list");
    };
    let chr = chars.remove(0);
    world.objects.despawn(&PLAYER);
    let _ = ingame_bundle(world, CID, vec![], Player::from_char(&world.data, &chr));
    chr
}

fn set_progress(world: &mut World, level: i32, exp: i64, sp: i64) {
    let player = world.objects.get_component_mut::<Player>(&PLAYER).unwrap();
    (player.level, player.exp, player.sp) = (level, exp, sp);
}

fn progress(world: &World) -> (i32, i32, i64, i64) {
    let player = p(world);
    (player.class_id, player.level, player.exp, player.sp)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_class_keeps_its_own_progress_across_relogs() {
    use models::sea_orm::{ConnectionTrait, Statement};
    let test_db = migrated_db("subclass_progress").await;
    let conn = commons::db::connect(&test_db.url, 1).await.unwrap();
    conn.execute_raw(Statement::from_string(
        conn.get_database_backend(),
        format!(
            "INSERT INTO characters (account_name, \"charId\", char_name) VALUES ('bob', {PLAYER}, 'Bob')"
        ),
    ))
    .await
    .unwrap();

    let (mut world, _db, _l) = sub_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    set_progress(&mut world, 78, 7_800, 780);
    add_subclass(&mut world, PLAYER, 3).unwrap();
    set_active_class(&mut world, PLAYER, 1);
    set_progress(&mut world, 45, 4_500, 450);
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .lost_exp_on_death = 100;

    let lobby = relog(&mut world, &conn).await;
    assert_eq!(
        (lobby.class_id, lobby.level),
        (3, 45),
        "the lobby shows the class played"
    );
    assert_eq!(p(&world).class_index, 1);
    assert_eq!(progress(&world), (3, 45, 4_500, 450));
    assert_eq!(p(&world).lost_exp_on_death, 100);

    // A second relog without switching must not lose the base class either.
    relog(&mut world, &conn).await;

    // A class transfer moves the slot to the new class.
    set_class_id(&mut world, PLAYER, 5);
    set_progress(&mut world, 46, 4_600, 460);
    relog(&mut world, &conn).await;
    assert_eq!(progress(&world), (5, 46, 4_600, 460));
    assert_eq!(
        p(&world).subclasses.len(),
        1,
        "the old class left no row behind"
    );

    set_active_class(&mut world, PLAYER, 0);
    assert_eq!(
        progress(&world),
        (0, 78, 7_800, 780),
        "the base class is intact"
    );
    relog(&mut world, &conn).await;
    assert_eq!(progress(&world), (0, 78, 7_800, 780));
    set_active_class(&mut world, PLAYER, 1);
    assert_eq!(progress(&world), (5, 46, 4_600, 460));
}
