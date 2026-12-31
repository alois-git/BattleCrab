//! `admin/character.rs`, `admin/editchar.rs`, `admin/vitals.rs`,
//! `admin/points.rs` — editing one character's level, class, stats and vitals.

use super::*;

#[test]
fn admin_editchar_info_commands_use_html() {
    let (mut world, ..) = admin_world();
    world.data.root = crate::data::DIST_GAME.to_string();
    let mut rx = ingame_player_access(&mut world, 1, 6432, 100);
    drain(&mut rx);

    // //show_characters → charlist.htm (with the caller's own row).
    on_packet(
        &mut world,
        1,
        [
            vec![cop::SEND_BYPASS_BUILD_CMD],
            build_cmd_body("show_characters"),
        ]
        .concat(),
    );
    let pkts = drain(&mut rx);
    let list = pkts
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("charlist html");
    assert!(!list.contains("My text is missing"), "charlist.htm found");
    assert!(list.contains("Character Selection"), "charlist body");
    assert!(
        list.contains("admin_character_info P6432"),
        "roster links to character_info"
    );
    assert!(
        !has_opcode(&pkts, server_packets::opcodes::SYSTEM_MESSAGE),
        "no sysmessage fallback"
    );

    // //character_info (self via target) → charinfo.htm filled with the name.
    world.objects.add_components(&6432, TargetRef(Some(6432)));
    on_packet(
        &mut world,
        1,
        [
            vec![cop::SEND_BYPASS_BUILD_CMD],
            build_cmd_body("character_info"),
        ]
        .concat(),
    );
    let info = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("charinfo html");
    assert!(!info.contains("My text is missing"), "charinfo.htm found");
    assert!(info.contains("P6432"), "charinfo shows the character name");
    assert!(
        !info.contains("%name%") && !info.contains("%level%"),
        "charinfo tokens replaced"
    );
    assert!(
        info.contains("127.0.0.1"),
        "charinfo shows the client IP, got: {info}"
    );
    assert!(
        info.contains("admin_find_ip 127.0.0.1"),
        "the IP is a working find_ip link"
    );
    world.protocol_versions.insert(1, 746);
    on_packet(
        &mut world,
        1,
        [
            vec![cop::SEND_BYPASS_BUILD_CMD],
            build_cmd_body("character_info"),
        ]
        .concat(),
    );
    let info = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("charinfo html");
    assert!(
        info.contains("746"),
        "charinfo shows the client protocol version, got: {info}"
    );
}

/// `//heal` on a targeted, damaged player fully restores HP/MP/CP and pushes a
/// StatusUpdate to that player.
#[test]
fn admin_heal_restores_targeted_player() {
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 7001, 100);
    let mut victim_rx = ingame_player_access(&mut world, 2, 7002, 0);
    drain(&mut gm_rx);
    drain(&mut victim_rx);

    if let Some(v) = world.objects.get_component_mut::<Vitals>(&7002) {
        v.cur_hp = 1.0;
    }
    world.objects.add_components(&7001, TargetRef(Some(7002)));

    on_packet(
        &mut world,
        1,
        [vec![cop::SEND_BYPASS_BUILD_CMD], build_cmd_body("heal")].concat(),
    );

    let v = pvit(&world, 7002);
    assert_eq!(v.cur_hp, v.max_hp as f64, "victim fully healed");
    assert!(
        drain(&mut victim_rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::STATUS_UPDATE),
        "victim got a StatusUpdate"
    );
}

#[test]
fn admin_set_hp_changes_a_selected_monster_and_not_the_gm() {
    const MONSTER: i32 = 9001;
    let (mut world, ..) = admin_world();
    let _gm_rx = ingame_player_access(&mut world, 1, 7001, 100);
    add_test_npc(&mut world, MONSTER, 20002, "Monster", 20, 100, 0, 0);
    world
        .objects
        .get_component_mut::<Vitals>(&MONSTER)
        .unwrap()
        .max_hp = 500;
    world
        .objects
        .add_components(&7001, TargetRef(Some(MONSTER)));
    let gm_hp = pvit(&world, 7001).cur_hp;
    let monster_hp = |world: &World| {
        world
            .objects
            .get_component::<Vitals>(&MONSTER)
            .unwrap()
            .cur_hp
    };

    on_packet(&mut world, 1, build_admin("set_hp 120"));
    assert_eq!(monster_hp(&world), 120.0);
    assert_eq!(pvit(&world, 7001).cur_hp, gm_hp);

    on_packet(&mut world, 1, build_admin("set_hp 0"));
    assert_eq!(monster_hp(&world), 1.0, "only //kill kills a monster");

    let vitals = world.objects.get_component_mut::<Vitals>(&MONSTER).unwrap();
    (vitals.cur_hp, vitals.dead) = (0.0, true);
    on_packet(&mut world, 1, build_admin("set_hp 120"));
    let vitals = world.objects.get_component::<Vitals>(&MONSTER).unwrap();
    assert!(vitals.dead, "a corpse stays dead");
    assert_eq!(vitals.cur_hp, 0.0);
}

/// `//res` revives a dead targeted player and fully restores them.
#[test]
fn admin_res_revives_and_restores_target() {
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 7101, 100);
    let mut victim_rx = ingame_player_access(&mut world, 2, 7102, 0);
    drain(&mut gm_rx);
    drain(&mut victim_rx);

    if let Some(v) = world.objects.get_component_mut::<Vitals>(&7102) {
        v.cur_hp = 0.0;
        v.dead = true;
    }
    world.objects.add_components(&7101, TargetRef(Some(7102)));
    on_packet(&mut world, 1, build_admin("res"));

    let v = pvit(&world, 7102);
    assert!(!v.dead, "victim revived");
    assert_eq!(v.cur_hp, v.max_hp as f64, "victim fully restored");
}

/// A player gets back the XP that the death cost.
#[test]
fn admin_res_gives_back_the_lost_experience() {
    let (mut world, ..) = admin_world();
    let _gm_rx = ingame_player_access(&mut world, 1, 7101, 100);
    let _victim_rx = ingame_player_access(&mut world, 2, 7102, 0);
    let player = world.objects.get_component_mut::<Player>(&7102).unwrap();
    let exp_before_death = player.exp + 500;
    player.lost_exp_on_death = 500;
    world
        .objects
        .get_component_mut::<Vitals>(&7102)
        .unwrap()
        .dead = true;

    world.objects.add_components(&7101, TargetRef(Some(7102)));
    on_packet(&mut world, 1, build_admin("res"));

    let player = world.objects.get_component::<Player>(&7102).unwrap();
    assert_eq!(player.exp, exp_before_death);
}

/// `//heal` leaves the dead as they are.
#[test]
fn admin_heal_does_not_fill_the_hp_of_the_dead() {
    let (mut world, ..) = admin_world();
    let _gm_rx = ingame_player_access(&mut world, 1, 7101, 100);
    let _victim_rx = ingame_player_access(&mut world, 2, 7102, 0);
    let vitals = world.objects.get_component_mut::<Vitals>(&7102).unwrap();
    (vitals.dead, vitals.cur_hp) = (true, 0.0);

    world.objects.add_components(&7101, TargetRef(Some(7102)));
    on_packet(&mut world, 1, build_admin("heal"));

    assert_eq!(pvit(&world, 7102).cur_hp, 0.0);
}

/// `//kick <name>` persists + despawns the target and drops their session.
#[test]
fn admin_kick_disconnects_target() {
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 7202, 100);
    let mut victim_rx = ingame_player_access(&mut world, 2, 7203, 0);
    drain(&mut gm_rx);
    drain(&mut victim_rx);

    // admin_kick carries confirmDlg="true", so it prompts first; answer "yes".
    on_packet(&mut world, 1, build_admin("kick P7203"));
    assert!(world.clients.contains_key(&2), "not kicked until confirmed");
    on_packet(
        &mut world,
        1,
        [
            vec![cop::DLG_ANSWER],
            dlg_answer_body(server_packets::S1_3_MESSAGE_ID, 1, 0),
        ]
        .concat(),
    );
    assert!(
        !world.clients.contains_key(&2),
        "victim session removed after confirm"
    );
    assert!(
        world.objects.get_component::<Player>(&7203).is_none(),
        "victim despawned"
    );
}

#[test]
fn admin_add_exp_sp_grants_to_target() {
    let (mut world, ..) = admin_world();
    world.data.experience = crate::data::ExperienceData::load_from(crate::data::DIST_GAME);
    let mut gm_rx = ingame_player_access(&mut world, 1, 7301, 100);
    world.objects.add_components(&7301, TargetRef(Some(7301)));
    drain(&mut gm_rx);

    on_packet(&mut world, 1, build_admin("add_exp_sp 1000 500"));
    let p = world.objects.get_component::<Player>(&7301).unwrap();
    assert!(p.exp >= 1000, "exp granted");
    assert_eq!(p.sp, 500, "sp granted");
}

/// The buttons of `charinfo.htm` act on the target, so picking a name from the list must
/// select that character.
#[test]
fn admin_character_info_by_name_sets_target() {
    let (mut world, ..) = admin_world();
    world.data.root = crate::data::DIST_GAME.to_string();
    let mut gm_rx = ingame_player_access(&mut world, 1, 7311, 100);
    let _victim_rx = ingame_player_access(&mut world, 2, 7312, 0);
    if let Some(p) = world.objects.get_component_mut::<Player>(&7312) {
        p.level = 33;
        p.exp = 555111;
        p.sp = 4242;
    }
    drain(&mut gm_rx);

    // The roster link — `admin_character_info P7312` — with nothing targeted.
    on_packet(&mut world, 1, build_admin("character_info P7312"));
    assert_eq!(
        world
            .objects
            .get_component::<TargetRef>(&7311)
            .and_then(|t| t.0),
        Some(7312),
        "the listed character becomes the GM's target"
    );
    drain(&mut gm_rx);

    // The `Lv/Exp/Sp` button on charinfo.htm: no name argument, target only.
    on_packet(&mut world, 1, build_admin("add_exp_sp_to_character"));
    let pkts = drain(&mut gm_rx);
    assert!(
        !pkts
            .iter()
            .any(|p| p[0] == server_packets::opcodes::SYSTEM_MESSAGE
                && sm_id(p) == server_packets::sm_ids::INVALID_TARGET),
        "no INVALID_TARGET after picking the character from the list"
    );
    let html = pkts
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("expsp.htm sent for the listed character");
    assert!(
        html.contains("555111") && html.contains("4242"),
        "the menu carries the listed character's xp/sp, not the GM's"
    );
}

#[test]
fn admin_add_exp_sp_without_target_is_invalid() {
    let (mut world, ..) = admin_world();
    world.data.experience = crate::data::ExperienceData::load_from(crate::data::DIST_GAME);
    let mut gm_rx = ingame_player_access(&mut world, 1, 7301, 100);
    let exp_before = world.objects.get_component::<Player>(&7301).unwrap().exp;
    drain(&mut gm_rx);

    on_packet(&mut world, 1, build_admin("add_exp_sp 1000 500"));
    assert_eq!(
        world.objects.get_component::<Player>(&7301).unwrap().exp,
        exp_before,
        "no self-grant without a target"
    );
    let pkts = drain(&mut gm_rx);
    assert!(
        pkts.iter()
            .any(|p| p[0] == server_packets::opcodes::SYSTEM_MESSAGE
                && sm_id(p) == server_packets::sm_ids::INVALID_TARGET),
        "INVALID_TARGET sent",
    );
}

/// `//set_level N` sets the target's level; `//add_level N` adds to it.
#[test]
fn admin_set_and_add_level() {
    let (mut world, ..) = admin_world();
    world.data.experience = crate::data::ExperienceData::load_from(crate::data::DIST_GAME);
    let mut gm_rx = ingame_player_access(&mut world, 1, 7305, 100);
    drain(&mut gm_rx);

    on_packet(&mut world, 1, build_admin("set_level 20"));
    assert_eq!(
        world.objects.get_component::<Player>(&7305).unwrap().level,
        20,
        "set to 20"
    );

    on_packet(&mut world, 1, build_admin("add_level 5"));
    assert_eq!(
        world.objects.get_component::<Player>(&7305).unwrap().level,
        25,
        "added 5"
    );
}

/// The accepted range is 1 to 81, or up to `MaxSubclassLevel` while a subclass is active.
/// Level 81 becomes 80.
#[test]
fn admin_set_level_refuses_past_the_cap_and_clamps_at_it() {
    let (mut world, ..) = admin_world();
    world.data.experience = crate::data::ExperienceData::load_from(crate::data::DIST_GAME);
    let mut gm_rx = ingame_player_access(&mut world, 1, 7306, 100);
    on_packet(&mut world, 1, build_admin("set_level 20"));
    drain(&mut gm_rx);

    on_packet(&mut world, 1, build_admin("set_level 999"));
    assert_eq!(
        world.objects.get_component::<Player>(&7306).unwrap().level,
        20,
        "out of range: refused outright, not clamped"
    );
    assert!(
        has_system_message(&drain(&mut gm_rx), server_packets::sm_ids::S1_2),
        "…and said so"
    );

    on_packet(&mut world, 1, build_admin("set_level 81"));
    let p = world.objects.get_component::<Player>(&7306).unwrap();
    assert_eq!(
        p.level, 80,
        "the top of the range is accepted, then clamped by setLevel"
    );
    assert_eq!(
        p.exp,
        world.data.experience.exp_for_level(80),
        "and the exp that goes with the level it settled on, not the one asked for"
    );

    // A subclass lowers the range itself, so the same value is now refused.
    world.cfg.character.max_subclass_level = 75;
    world
        .objects
        .get_component_mut::<Player>(&7306)
        .unwrap()
        .class_index = 1;
    drain(&mut gm_rx);
    on_packet(&mut world, 1, build_admin("set_level 80"));
    assert_eq!(
        world.objects.get_component::<Player>(&7306).unwrap().level,
        80,
        "refused: 80 is past MaxSubclassLevel"
    );
    on_packet(&mut world, 1, build_admin("set_level 70"));
    assert_eq!(
        world.objects.get_component::<Player>(&7306).unwrap().level,
        70,
        "inside the narrowed range"
    );
}

/// `//changelvl` to an undefined level is refused and changes nothing.
#[test]
fn admin_changelvl_rejects_unknown_level() {
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 7404, 100);
    drain(&mut gm_rx);

    on_packet(&mut world, 1, build_admin("changelvl 55"));
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&7404)
            .unwrap()
            .access_level,
        100,
        "unchanged"
    );
}

/// `//character_disconnect` disconnects the targeted player.
#[test]
fn admin_character_disconnect_kicks_target() {
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 7504, 100);
    let mut victim_rx = ingame_player_access(&mut world, 2, 7505, 0);
    drain(&mut gm_rx);
    drain(&mut victim_rx);

    world.objects.add_components(&7504, TargetRef(Some(7505)));
    on_packet(&mut world, 1, build_admin("character_disconnect"));
    assert!(!world.clients.contains_key(&2), "victim disconnected");
    assert!(
        world.objects.get_component::<Player>(&7505).is_none(),
        "victim despawned"
    );
}

/// `//target <name>` selects that player (MyTargetSelected + TargetRef set).
#[test]
fn admin_target_selects_named_player() {
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 7701, 100);
    let mut victim_rx = ingame_player_access(&mut world, 2, 7702, 0);
    drain(&mut gm_rx);
    drain(&mut victim_rx);

    on_packet(&mut world, 1, build_admin("target P7702"));
    assert_eq!(
        world
            .objects
            .get_component::<TargetRef>(&7701)
            .and_then(|t| t.0),
        Some(7702),
        "GM now targets the named player"
    );
    assert!(
        drain(&mut gm_rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::MY_TARGET_SELECTED),
        "GM got MyTargetSelected"
    );
}

/// `//invul` toggles invulnerability; incoming damage is ignored while on.
#[test]
fn admin_invul_blocks_damage() {
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 7801, 100);
    drain(&mut gm_rx);
    // The synthetic template has no HP table; give the player real HP.
    if let Some(v) = world.objects.get_component_mut::<Vitals>(&7801) {
        v.max_hp = 1000;
        v.cur_hp = 1000.0;
        v.dead = false;
    }

    on_packet(&mut world, 1, build_admin("invul"));
    assert!(
        world
            .objects
            .get_component::<AdminFlags>(&7801)
            .unwrap()
            .invul
    );

    let hp_before = pvit(&world, 7801).cur_hp;
    combat::player_receive_damage(&mut world, 7801, 12345, 50.0);
    assert_eq!(
        pvit(&world, 7801).cur_hp,
        hp_before,
        "invul: no damage taken"
    );

    // Toggle off → damage lands.
    on_packet(&mut world, 1, build_admin("invul"));
    combat::player_receive_damage(&mut world, 7801, 12345, 50.0);
    assert!(
        pvit(&world, 7801).cur_hp < hp_before,
        "damage applies once invul is off"
    );
}

/// `//undying` lets damage apply but never kills — HP floors at 1.
#[test]
fn admin_undying_floors_hp_at_one() {
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 7802, 100);
    drain(&mut gm_rx);
    if let Some(v) = world.objects.get_component_mut::<Vitals>(&7802) {
        v.max_hp = 1000;
        v.cur_hp = 1000.0;
        v.dead = false;
    }

    on_packet(&mut world, 1, build_admin("undying"));
    combat::player_receive_damage(&mut world, 7802, 12345, 100_000.0);
    let v = pvit(&world, 7802);
    assert_eq!(v.cur_hp, 1.0, "undying floors HP at 1");
    assert!(!v.dead, "undying player does not die");
}

/// `//setinvul` toggles invulnerability on the targeted player.
#[test]
fn admin_setinvul_targets_a_player() {
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 7803, 100);
    let mut other_rx = ingame_player_access(&mut world, 2, 7804, 0);
    drain(&mut gm_rx);
    drain(&mut other_rx);

    world.objects.add_components(&7803, TargetRef(Some(7804)));
    on_packet(&mut world, 1, build_admin("setinvul"));
    assert!(
        world
            .objects
            .get_component::<AdminFlags>(&7804)
            .unwrap()
            .invul
    );
}

/// The `//editchar` field setters mutate the targeted player and broadcast.
#[test]
fn admin_editchar_field_setters() {
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8301, 100);
    let mut victim_rx = ingame_player_access(&mut world, 2, 8302, 0);
    drain(&mut gm_rx);
    drain(&mut victim_rx);
    world.objects.add_components(&8301, TargetRef(Some(8302)));

    let p = |w: &World| w.objects.get_component::<Player>(&8302).unwrap().clone();

    on_packet(&mut world, 1, build_admin("setkarma 500"));
    assert_eq!(p(&world).karma, 500);
    on_packet(&mut world, 1, build_admin("setkarma -5"));
    assert_eq!(p(&world).karma, 500);
    on_packet(&mut world, 1, build_admin("nokarma"));
    assert_eq!(p(&world).karma, 0);
    on_packet(&mut world, 1, build_admin("setpk 7"));
    assert_eq!(p(&world).pk_kills, 7);
    on_packet(&mut world, 1, build_admin("setpvp 9"));
    assert_eq!(p(&world).pvp_kills, 9);
    on_packet(&mut world, 1, build_admin("settitle Hello World"));
    assert_eq!(p(&world).title, "Hello World");
    on_packet(&mut world, 1, build_admin("setcolor FF0000"));
    assert_eq!(p(&world).name_color, 0xFF_0000);
    assert!(!p(&world).is_female);
    on_packet(&mut world, 1, build_admin("setsex"));
    assert!(p(&world).is_female, "gender flipped");
}

/// `//set_hp <n>` sets the caster's current HP (clamped to max).
#[test]
fn admin_set_hp_sets_current_hp() {
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8303, 100);
    drain(&mut gm_rx);
    if let Some(v) = world.objects.get_component_mut::<Vitals>(&8303) {
        v.max_hp = 500;
        v.cur_hp = 500.0;
        v.dead = false;
    }

    on_packet(&mut world, 1, build_admin("set_hp 100"));
    assert_eq!(pvit(&world, 8303).cur_hp, 100.0, "HP set to 100");
    // Clamps above max.
    on_packet(&mut world, 1, build_admin("set_hp 99999"));
    assert_eq!(pvit(&world, 8303).cur_hp, 500.0, "clamped to max");
}

/// `//setclass <id>` changes the target's class and recomputes their template.
#[test]
fn admin_setclass_changes_class() {
    let (mut world, ..) = admin_world();
    world.data.player_templates = dist::player_templates_owned();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8701, 100);
    drain(&mut gm_rx);
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&8701)
            .unwrap()
            .class_id,
        0
    );

    on_packet(&mut world, 1, build_admin("setclass 1"));
    let p = world.objects.get_component::<Player>(&8701).unwrap();
    assert_eq!(p.class_id, 1, "class changed to 1");
    assert_eq!(p.base_class_id, 1);
}

/// With `AutoLearnSkills` the target also gets the skills of the earlier classes and the
/// common ones.
#[test]
fn admin_setclass_grants_advanced_class_skills() {
    let (mut world, ..) = admin_world();
    world.data.player_templates = dist::player_templates_owned();
    world.data.skill_trees = dist::skill_trees_owned();
    world.cfg.character.auto_learn_skills = true;
    let mut gm_rx = ingame_player_access(&mut world, 1, 8703, 100);
    drain(&mut gm_rx);
    // Warlord's 2nd-class skills gate at getLevel 40.
    set_level(&mut world, 8703, 40);

    on_packet(&mut world, 1, build_admin("setclass 3")); // Warlord (2nd class)

    let p = world.objects.get_component::<Player>(&8703).unwrap();
    assert_eq!(p.class_id, 3);
    let book = world.objects.get_component::<SkillBook>(&8703).unwrap();
    assert!(book.0.contains_key(&36), "gained Warlord's Whirlwind (36)");
    assert!(
        book.0.contains_key(&239),
        "gained common Expertise (239) via the complete tree"
    );
}

/// `//setclass` with an unknown class id is refused.
#[test]
fn admin_setclass_rejects_unknown() {
    let (mut world, ..) = admin_world();
    world.data.player_templates = dist::player_templates_owned();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8702, 100);
    drain(&mut gm_rx);

    on_packet(&mut world, 1, build_admin("setclass 99999"));
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&8702)
            .unwrap()
            .class_id,
        0,
        "unchanged"
    );
}

#[test]
fn admin_remove_exp_sp_reduces() {
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8901, 100);
    world.objects.add_components(&8901, TargetRef(Some(8901)));
    drain(&mut gm_rx);
    if let Some(p) = world.objects.get_component_mut::<Player>(&8901) {
        p.exp = 1000;
        p.sp = 500;
    }
    on_packet(&mut world, 1, build_admin("remove_exp_sp 400 200"));
    let p = world.objects.get_component::<Player>(&8901).unwrap();
    assert_eq!(p.exp, 600, "exp reduced");
    assert_eq!(p.sp, 300, "sp reduced");
}

/// `//changename` renames the targeted player and saves the name. The name of an offline
/// character is refused.
#[test]
fn admin_changename_renames_target() {
    let (mut world, _db_tx, mut db_rx, _link_rx) = admin_world();
    world.char_ids_by_name.insert("offline".into(), 9999);
    let mut gm_rx = ingame_player_access(&mut world, 1, 8903, 100);
    let mut victim_rx = ingame_player_access(&mut world, 2, 8904, 0);
    drain(&mut gm_rx);
    drain(&mut victim_rx);
    world.objects.add_components(&8903, TargetRef(Some(8904)));
    on_packet(&mut world, 1, build_admin("changename Renamed"));
    assert_eq!(
        world.objects.get_component::<Player>(&8904).unwrap().name,
        "Renamed"
    );
    assert!(drain_db(&mut db_rx).iter().any(|c| matches!(
        c,
        db::DbCommand::RenameCharacter { char_id: 8904, name } if name == "Renamed"
    )));

    on_packet(&mut world, 1, build_admin("changename Offline"));
    assert_eq!(
        world.objects.get_component::<Player>(&8904).unwrap().name,
        "Renamed"
    );
}

/// `//kick_non_gm` disconnects every non-GM but leaves the GM connected.
#[test]
fn admin_kick_non_gm_disconnects_players() {
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8905, 100);
    let mut victim_rx = ingame_player_access(&mut world, 2, 8906, 0);
    drain(&mut gm_rx);
    drain(&mut victim_rx);
    on_packet(&mut world, 1, build_admin("kick_non_gm"));
    assert!(!world.clients.contains_key(&2), "non-GM disconnected");
    assert!(world.clients.contains_key(&1), "GM stays connected");
}

/// `//setparam` fixes the final value of a stat. `//unsetparam` returns to the computed
/// one.
#[test]
fn admin_setparam_fixes_and_clears_a_stat() {
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8950, 100);
    let mut victim_rx = ingame_player_access(&mut world, 2, 8951, 0);
    drain(&mut gm_rx);
    drain(&mut victim_rx);
    world.objects.add_components(&8950, TargetRef(Some(8951)));
    let base_p_atk = world
        .objects
        .get_component::<CombatStats>(&8951)
        .unwrap()
        .p_atk;

    on_packet(&mut world, 1, build_admin("setparam pAtk 9999"));
    assert_eq!(
        world
            .objects
            .get_component::<CombatStats>(&8951)
            .unwrap()
            .p_atk,
        9999.0,
        "P.Atk fixed"
    );
    assert_eq!(
        world
            .objects
            .get_component::<model::components::stats::StatModifiers>(&8951)
            .unwrap()
            .fixed
            .get(&Stat::PhysicalAttack),
        Some(&9999.0)
    );

    on_packet(&mut world, 1, build_admin("unsetparam pAtk"));
    assert_eq!(
        world
            .objects
            .get_component::<CombatStats>(&8951)
            .unwrap()
            .p_atk,
        base_p_atk,
        "P.Atk restored"
    );

    // An unknown stat name is rejected without touching the overrides.
    on_packet(&mut world, 1, build_admin("setparam bogus 5"));
    assert!(
        world
            .objects
            .get_component::<model::components::stats::StatModifiers>(&8951)
            .unwrap()
            .fixed
            .is_empty()
    );
}

/// A dye that the new class may not wear is removed without a refund.
#[test]
fn setclass_drops_a_dye_the_new_class_cannot_wear() {
    use model::components::skills::HennaSlots;
    let (mut world, ..) = admin_world();
    world.data.hennas = crate::data::HennaData::load_from(crate::data::DIST_GAME);
    world.data.player_templates = dist::player_templates_owned();
    let _rx = ingame_player_access(&mut world, 1, 7140, 100);

    // Finds a dye that some class may not wear.
    let (dye_id, forbidden_class) = (0..88)
        .filter(|c| world.data.player_templates.get(*c).is_some())
        .find_map(|allowed_class| {
            let dye = world
                .data
                .hennas
                .list_for_class(allowed_class)
                .first()?
                .dye_id;
            let h = world.data.hennas.get(dye)?;
            let bad = (0..88).find(|c| {
                world.data.player_templates.get(*c).is_some() && !h.is_allowed_class(*c)
            })?;
            Some((dye, bad))
        })
        .expect("some dye is class-restricted on this dist");

    world
        .objects
        .add_components(&7140, HennaSlots([Some(dye_id), None, None]));
    on_packet(
        &mut world,
        1,
        build_admin(&format!("setclass {forbidden_class}")),
    );
    assert_eq!(
        world.objects.get_component::<HennaSlots>(&7140).unwrap().0[0],
        None,
        "the dye the new class cannot wear came off"
    );
}

// ---------------------------------------------------------------------------
// `//zone_visual` / `//zone_visual_clear` (measured-gaps row 16)
// ---------------------------------------------------------------------------

#[test]
fn rec_clamps_to_the_java_range() {
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 7401, 100);
    let _victim = ingame_player_access(&mut world, 2, 7402, 0);
    drain(&mut gm_rx);
    world.objects.add_components(&7401, TargetRef(Some(7402)));

    for (typed, expected) in [("99999", 255), ("-5", 0), ("42", 42)] {
        on_packet(
            &mut world,
            1,
            [
                vec![cop::SEND_BYPASS_BUILD_CMD],
                build_cmd_body(&format!("rec {typed}")),
            ]
            .concat(),
        );
        assert_eq!(
            world
                .objects
                .get_component::<Player>(&7402)
                .expect("victim")
                .rec_have,
            expected,
            "//rec {typed}"
        );
    }
}

#[test]
fn find_character_with_an_empty_quick_box_uses_the_target() {
    let (mut world, ..) = admin_world();
    world.data.root = crate::data::DIST_GAME.to_string();
    let mut gm_rx = ingame_player_access(&mut world, 1, 7310, 100);
    let _victim_rx = ingame_player_access(&mut world, 2, 7311, 0);
    set_target(&mut world, 1, 7310, Some(7311));
    assert_eq!(current(&world, 7310), Some(7311), "target selected");
    drain(&mut gm_rx);

    on_packet(
        &mut world,
        1,
        [
            vec![cop::SEND_BYPASS_BUILD_CMD],
            build_cmd_body("find_character"),
        ]
        .concat(),
    );

    let html = last_admin_html(&drain(&mut gm_rx)).expect("charfind page");
    assert!(
        html.contains("P7311"),
        "the targeted player is the search result: {html}"
    );
    assert!(
        !html.contains("P7310"),
        "and only them — not the whole roster: {html}"
    );
}
