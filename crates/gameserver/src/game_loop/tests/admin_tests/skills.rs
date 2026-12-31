//! `admin/skills.rs` and `admin/hero.rs` — granting and removing skills and
//! buffs, and the hero status toggle.

use super::*;

#[test]
fn hero_aura_resolves_from_gm_config() {
    let (mut world, ..) = admin_world();
    world.data.gm.hero_aura = true;

    // Master GM (level 100) with the aura on → hero glow.
    let _gm = ingame_player_access(&mut world, 1, 6401, 100);
    assert!(
        world
            .objects
            .get_component::<Player>(&6401)
            .unwrap()
            .hero_aura
    );

    // Normal player, aura on → still no glow (not a GM).
    let _user = ingame_player_access(&mut world, 2, 6402, 0);
    assert!(
        !world
            .objects
            .get_component::<Player>(&6402)
            .unwrap()
            .hero_aura
    );

    // Same GM with the aura off → no glow.
    world.data.gm.hero_aura = false;
    let _gm2 = ingame_player_access(&mut world, 3, 6403, 100);
    assert!(
        !world
            .objects
            .get_component::<Player>(&6403)
            .unwrap()
            .hero_aura
    );
}

/// These skills last for the session only and must never be saved.
#[test]
fn gm_special_skills_are_granted_but_never_persisted() {
    /// Super Haste, the first row of `gameMasterSkillTree.xml`.
    const SUPER_HASTE: i32 = 7029;

    let (mut world, ..) = admin_world();
    world.data.skill_trees = dist::skill_trees_owned();
    assert!(
        world.data.skill_trees.gm_skills(false).len() > 1
            && !world.data.skill_trees.gm_skills(true).is_empty(),
        "sanity: both GM trees really loaded from the dist"
    );

    // Off by default: no kit.
    let mut rx = ingame_player_access(&mut world, 1, 6431, 100);
    drain(&mut rx);
    admin::apply_gm_startup(&mut world, 1, 6431);
    assert!(
        !world
            .objects
            .get_component::<SkillBook>(&6431)
            .unwrap()
            .0
            .contains_key(&SUPER_HASTE),
        "no kit while the config is off"
    );

    // On: the kit lands in the live book.
    world.data.gm.give_special_skills = true;
    world.data.gm.give_special_aura_skills = true;
    let mut rx = ingame_player_access(&mut world, 2, 6432, 100);
    drain(&mut rx);
    admin::apply_gm_startup(&mut world, 2, 6432);
    let book = world
        .objects
        .get_component::<SkillBook>(&6432)
        .unwrap()
        .0
        .clone();
    assert!(book.contains_key(&SUPER_HASTE), "the kit is granted");

    // Checks the data that would really be saved.
    let saved = build_save_data(&world, 6432).expect("save data");
    for (id, ..) in &saved.skills {
        assert!(
            !world.data.skill_trees.is_gm_skill(*id),
            "GM skill {id} must never become a learned row"
        );
    }
    assert!(
        book.contains_key(&SUPER_HASTE) && !saved.skills.iter().any(|(id, ..)| *id == SUPER_HASTE),
        "granted in the live book, absent from the save — the whole point"
    );
}

/// `//add_skill <id> <lvl>` puts the skill in the target's book and refreshes
/// their SkillList; `//remove_skill` takes it back out.
#[test]
fn admin_add_and_remove_skill() {
    let (mut world, ..) = admin_world();
    world.data.skill_data = dist::skills_owned();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8001, 100);
    drain(&mut gm_rx);

    on_packet(&mut world, 1, build_admin("add_skill 1177 1"));
    assert_eq!(
        world
            .objects
            .get_component::<SkillBook>(&8001)
            .unwrap()
            .0
            .get(&1177),
        Some(&1),
        "skill added to the book"
    );
    assert!(
        drain(&mut gm_rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::SKILL_LIST),
        "SkillList refresh sent"
    );

    on_packet(&mut world, 1, build_admin("remove_skill 1177"));
    assert!(
        !world
            .objects
            .get_component::<SkillBook>(&8001)
            .unwrap()
            .0
            .contains_key(&1177),
        "skill removed"
    );
}

/// `//add_skill` with an unknown id is refused.
#[test]
fn admin_add_skill_rejects_unknown() {
    let (mut world, ..) = admin_world();
    world.data.skill_data = dist::skills_owned();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8002, 100);
    drain(&mut gm_rx);

    on_packet(&mut world, 1, build_admin("add_skill 99999999 1"));
    assert_eq!(
        count_system_messages(&drain(&mut gm_rx)),
        1,
        "does-not-exist line"
    );
}

/// `//buff <id>` applies the skill's effects (a buff) to the GM.
#[test]
fn admin_buff_applies_skill_to_self() {
    let (mut world, ..) = admin_world();
    world.data.skill_data = dist::skills_owned();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8201, 100);
    drain(&mut gm_rx);

    let before = pbuffs(&world, 8201);
    on_packet(&mut world, 1, build_admin("buff 1068 1")); // Might
    assert!(pbuffs(&world, 8201) > before, "//buff applied a buff");
}

/// `//buff` with an unknown skill is refused.
#[test]
fn admin_buff_rejects_unknown_skill() {
    let (mut world, ..) = admin_world();
    world.data.skill_data = dist::skills_owned();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8202, 100);
    drain(&mut gm_rx);

    on_packet(&mut world, 1, build_admin("buff 99999999 1"));
    assert_eq!(
        count_system_messages(&drain(&mut gm_rx)),
        1,
        "does-not-exist line"
    );
}

/// `//getbuffs` lists the target's active buffs (header + one line per buff).
#[test]
fn admin_getbuffs_lists_active_buffs() {
    let (mut world, ..) = admin_world();
    world.data.skill_data = dist::skills_owned();
    world.data.root = crate::data::DIST_GAME.to_string();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8401, 100);
    drain(&mut gm_rx);

    on_packet(&mut world, 1, build_admin("buff 1068 1")); // Might
    drain(&mut gm_rx);
    on_packet(&mut world, 1, build_admin("getbuffs"));
    let html = drain(&mut gm_rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("getbuffs html");
    assert!(!html.contains("My text is missing"), "getbuffs.htm found");
    assert!(
        html.contains("admin_stopbuff 8401 1068"),
        "buff row carries a cancel button"
    );
    // One buff needs no page buttons.
    assert!(
        !html.contains("admin_getbuffs "),
        "no pager for a single page: {html}"
    );
}

/// The page links carry the target's name, so they work without a selection.
#[test]
fn admin_getbuffs_pages_at_three() {
    let (mut world, ..) = admin_world();
    world.data.skill_data = dist::skills_owned();
    world.data.root = crate::data::DIST_GAME.to_string();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8402, 100);
    drain(&mut gm_rx);

    // Four buffs → two pages.
    for id in [1068, 1204, 1085, 1077] {
        on_packet(&mut world, 1, build_admin(&format!("buff {id} 1")));
    }
    drain(&mut gm_rx);

    let page = |world: &mut World, rx: &mut _, arg: &str| -> String {
        on_packet(world, 1, build_admin(arg));
        drain(rx)
            .iter()
            .find_map(|p| decode_npc_html(p))
            .expect("getbuffs html")
    };

    let first = page(&mut world, &mut gm_rx, "getbuffs");
    let rows = |h: &str| h.matches("admin_stopbuff").count();
    assert_eq!(rows(&first), 3, "page one holds three buffs: {first}");
    assert!(
        first.contains("admin_getbuffs "),
        "a pager appears past one page"
    );

    // Page two holds the remainder. The link the pager builds is what a GM
    // would click, so drive it rather than a hand-made command.
    let second = page(&mut world, &mut gm_rx, "getbuffs 8402 1");
    assert_eq!(rows(&second), 1, "page two holds the fourth: {second}");
}

/// `//stopbuff <id>` removes that one buff.
#[test]
fn admin_stopbuff_removes_one() {
    let (mut world, ..) = admin_world();
    world.data.skill_data = dist::skills_owned();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8501, 100);
    drain(&mut gm_rx);

    on_packet(&mut world, 1, build_admin("buff 1068 1"));
    let has = |w: &World| {
        w.objects
            .get_component::<Buffs>(&8501)
            .is_some_and(|b| b.0.iter().any(|x| x.skill_id == 1068))
    };
    assert!(has(&world), "Might applied");
    on_packet(&mut world, 1, build_admin("stopbuff 1068"));
    assert!(!has(&world), "Might removed by //stopbuff");
}

/// `//stopallbuffs` prompts (confirmDlg) and clears every buff on confirm.
#[test]
fn admin_stopallbuffs_clears_after_confirm() {
    let (mut world, ..) = admin_world();
    world.data.skill_data = dist::skills_owned();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8502, 100);
    drain(&mut gm_rx);

    on_packet(&mut world, 1, build_admin("buff 1068 1"));
    assert!(pbuffs(&world, 8502) >= 1, "a buff is active");

    // confirmDlg="true": prompts first, no clear yet.
    on_packet(&mut world, 1, build_admin("stopallbuffs"));
    assert!(pbuffs(&world, 8502) >= 1, "not cleared until confirmed");

    on_packet(
        &mut world,
        1,
        [
            vec![cop::DLG_ANSWER],
            dlg_answer_body(server_packets::S1_3_MESSAGE_ID, 1, 0),
        ]
        .concat(),
    );
    assert_eq!(pbuffs(&world, 8502), 0, "all buffs cleared after confirm");
}

/// `//setskill <id> <lvl>` grants the skill to the GM themselves.
#[test]
fn admin_setskill_adds_to_self() {
    let (mut world, ..) = admin_world();
    world.data.skill_data = dist::skills_owned();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8902, 100);
    drain(&mut gm_rx);
    on_packet(&mut world, 1, build_admin("setskill 1177 1"));
    assert_eq!(
        world
            .objects
            .get_component::<SkillBook>(&8902)
            .unwrap()
            .0
            .get(&1177),
        Some(&1),
        "skill added to the GM"
    );
}

/// `//sethero` toggles hero status on the target: grants/removes the hero skill
/// tree and flips the aura; `//givehero` can't claim without an Olympiad-crowned
/// hero list. Port of AdminAdmin's hero commands.
#[test]
fn admin_sethero_toggles_status_skills_and_aura() {
    const ROOT: &str = crate::data::DIST_GAME;
    let (mut world, ..) = admin_world();
    world.data.root = ROOT.to_string();
    world.data.skill_trees = dist::skill_trees_owned();
    let mut rx = ingame_player_access(&mut world, 1, 7301, 100);
    drain(&mut rx);
    // Target self (a player) so sethero applies to the GM.
    world.objects.add_components(&7301, TargetRef(Some(7301)));
    assert!(
        !world.data.skill_trees.hero_skills().is_empty(),
        "hero skill tree loaded from XML"
    );

    // //sethero → hero on: flag, aura, and the hero skills granted.
    on_packet(
        &mut world,
        1,
        [vec![cop::SEND_BYPASS_BUILD_CMD], build_cmd_body("sethero")].concat(),
    );
    let p = world.objects.get_component::<Player>(&7301).unwrap();
    assert!(p.is_hero && p.hero_aura, "hero status + aura on");
    assert!(
        world
            .objects
            .get_component::<SkillBook>(&7301)
            .unwrap()
            .0
            .contains_key(&395),
        "Heroic Miracle granted"
    );

    // //sethero again → hero off, skills removed.
    on_packet(
        &mut world,
        1,
        [vec![cop::SEND_BYPASS_BUILD_CMD], build_cmd_body("sethero")].concat(),
    );
    let p = world.objects.get_component::<Player>(&7301).unwrap();
    assert!(!p.is_hero, "hero status off");
    assert!(
        !world
            .objects
            .get_component::<SkillBook>(&7301)
            .unwrap()
            .0
            .contains_key(&395),
        "hero skill removed"
    );

    // //givehero (confirmDlg) → yes → cannot claim (no Olympiad hero list).
    drain(&mut rx);
    on_packet(
        &mut world,
        1,
        [vec![cop::SEND_BYPASS_BUILD_CMD], build_cmd_body("givehero")].concat(),
    );
    on_packet(
        &mut world,
        1,
        [
            vec![cop::DLG_ANSWER],
            dlg_answer_body(server_packets::S1_3_MESSAGE_ID, 1, 0),
        ]
        .concat(),
    );
    let msgs: Vec<String> = drain(&mut rx)
        .iter()
        .filter_map(|p| sysmsg_text(p))
        .collect();
    assert!(
        msgs.iter()
            .any(|t| t.contains("cannot claim the hero status")),
        "givehero blocked without a crowned hero"
    );
}

#[test]
fn admin_give_clan_skills_command_grants_targeted_clan() {
    use crate::data::pledge_skill_tree::PledgeSkillLearn;
    use model::clan::{Clan, ClanMember};
    use model::components::combat::TargetRef;

    let (mut world, _tx, mut db_rx, _link) = admin_world();
    world
        .data
        .skill_data
        .insert_for_test(passive_clan_test_skill(370));
    world.data.pledge_skill_trees.insert_for_test(
        PledgeSkillLearn {
            skill_id: 370,
            skill_level: 1,
            get_level: 3,
            social_class: Some(3),
            level_up_sp: 0,
            required_items: Vec::new(),
        },
        false,
    );

    let mut rx = ingame_player_access(&mut world, 1, 6500, 100);
    let clan_id = 0x3000_0077;
    world.clans.insert(
        clan_id,
        Clan {
            id: clan_id,
            name: "GmClan".into(),
            leader_id: 6500,
            level: 8,
            reputation_score: 1,
            castle_id: 0,
            members: vec![ClanMember {
                level: 80,
                ..clan_member_p(6500)
            }],
            skills: Default::default(),
            warehouse: Default::default(),
            char_penalty_expiry_time: 0,
            dissolving_expiry_time: 0,
            rank_privs: Default::default(),
            new_leader_id: 0,
            sub_pledges: Default::default(),
            ally_id: 0,
            ally_name: String::new(),
            ally_penalty_expiry_time: 0,
            ally_penalty_type: 0,
            crest_id: 0,
            crest_large_id: 0,
            ally_crest_id: 0,
        },
    );
    world
        .objects
        .get_component_mut::<Player>(&6500)
        .unwrap()
        .clan_id = clan_id;
    world.objects.add_components(&6500, TargetRef(Some(6500)));
    drain(&mut rx);
    drain_db(&mut db_rx);

    admin::use_admin_command(&mut world, 1, "admin_give_clan_skills", false);

    assert_eq!(
        world.clans[&clan_id].skills.get(&370),
        Some(&1),
        "clan learned the pledge skill"
    );
    assert!(
        has_clan_skill(&world, 6500, 370),
        "skill applied to the online leader"
    );
    assert!(
        drain_db(&mut db_rx)
            .iter()
            .any(|c| matches!(c, db::DbCommand::SaveClanSkill { skill_id: 370, .. })),
        "clan skill persisted"
    );
}

#[test]
fn getbuffs_follows_an_npc_target_and_a_name_argument() {
    let (mut world, ..) = admin_world();
    world.data.skill_data = dist::skills_owned();
    world.data.root = crate::data::DIST_GAME.to_string();
    let mut t = crate::data::npc_data::default_template(30001);
    t.name = "Buffed Mob".into();
    t.type_name = "Monster".into();
    world.data.npc_data.insert_for_test(t);
    add_test_npc(&mut world, NPC_OID, 30001, "Monster", 5, 100, 0, 0);
    let mut gm_rx = ingame_player_access(&mut world, 1, 8410, 100);
    // A buff on the GM (so a self-resolution would be visibly wrong) and one
    // on the mob.
    on_packet(&mut world, 1, build_admin("buff 1068 1")); // Might, on self
    world.objects.add_components(
        &NPC_OID,
        Buffs(vec![model::skill::active_buff::ActiveBuff {
            skill_id: 1204, // Wind Walk
            abnormal_type: "WIND_WALK".into(),
            abnormal_level: 1,
            expires_at_tick: world.tick + 1000,
            ..test_buff()
        }]),
    );
    handle_action(&mut world, 1, &action_body(NPC_OID, 0)); // target the mob
    drain(&mut gm_rx);

    on_packet(&mut world, 1, build_admin("getbuffs"));

    let html = drain(&mut gm_rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("getbuffs html");
    assert!(
        html.contains("Buffed Mob"),
        "the window names the NPC target, got: {html}"
    );
    assert!(
        html.contains(&format!("admin_stopbuff {NPC_OID} 1204")),
        "the NPC's buff is listed with its cancel button, got: {html}"
    );
    assert!(
        !html.contains("admin_stopbuff 8410 1068"),
        "the GM's own buffs must not be what an NPC target shows"
    );

    let gm_name = world
        .objects
        .get_component::<Player>(&8410)
        .unwrap()
        .name
        .clone();
    on_packet(&mut world, 1, build_admin(&format!("getbuffs {gm_name}")));
    let html = drain(&mut gm_rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("getbuffs by name");
    assert!(
        html.contains("admin_stopbuff 8410 1068"),
        "the named player's buffs, not the target's, got: {html}"
    );
}

#[test]
fn give_clan_skills_refuses_with_javas_two_distinct_messages() {
    use model::components::combat::TargetRef;
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 7821, 100);
    let _clanless_rx = ingame_player_access(&mut world, 2, 7822, 0);
    drain(&mut gm_rx);

    // Nothing targeted → INVALID_TARGET.
    on_packet(&mut world, 1, build_admin("give_clan_skills"));
    let pkts = drain(&mut gm_rx);
    assert!(
        has_system_message(&pkts, server_packets::sm_ids::INVALID_TARGET),
        "no target → INVALID_TARGET"
    );
    assert!(
        !has_system_message(
            &pkts,
            server_packets::sm_ids::THE_TARGET_MUST_BE_A_CLAN_MEMBER
        ),
        "and NOT the clan-member message"
    );

    // A targeted player with no clan → THE_TARGET_MUST_BE_A_CLAN_MEMBER.
    world.objects.add_components(&7821, TargetRef(Some(7822)));
    on_packet(&mut world, 1, build_admin("give_clan_skills"));
    let pkts = drain(&mut gm_rx);
    assert!(
        has_system_message(
            &pkts,
            server_packets::sm_ids::THE_TARGET_MUST_BE_A_CLAN_MEMBER
        ),
        "clanless target → THE_TARGET_MUST_BE_A_CLAN_MEMBER"
    );
    assert!(
        !has_system_message(&pkts, server_packets::sm_ids::INVALID_TARGET),
        "and NOT INVALID_TARGET — a resolved player is a valid target"
    );
}

/// Passive skills carry grade penalties and clan bonuses, so they must stay.
#[test]
fn stop_all_buffs_clears_timed_buffs_and_keeps_passives() {
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 7831, 100);
    let entry = |skill_id: i32, passive: bool| model::skill::active_buff::ActiveBuff {
        displayed: !passive,
        skill_id,
        abnormal_type: format!("T{skill_id}"),
        abnormal_level: 1,
        expires_at_tick: world.tick + 1000,
        passive,
        ..test_buff()
    };
    world.objects.add_components(
        &7831,
        Buffs(vec![
            entry(1204, false), // Wind Walk — timed
            entry(1078, false), // Concentration — timed
            entry(313, true),   // a passive, must survive
        ]),
    );
    drain(&mut gm_rx);

    // The command has `confirmDlg="true"`, so it only runs after the answer.
    on_packet(&mut world, 1, build_admin("stopallbuffs"));
    on_packet(
        &mut world,
        1,
        [
            vec![cop::DLG_ANSWER],
            dlg_answer_body(server_packets::S1_3_MESSAGE_ID, 1, 0),
        ]
        .concat(),
    );

    let left: Vec<(i32, bool)> = world
        .objects
        .get_component::<Buffs>(&7831)
        .map(|b| b.0.iter().map(|x| (x.skill_id, x.passive)).collect())
        .unwrap_or_default();
    assert_eq!(
        left,
        vec![(313, true)],
        "only the passive survives //stopallbuffs"
    );
}

#[test]
fn admin_remove_skills_generates_the_targets_own_skill_list() {
    use model::components::combat::TargetRef;
    use model::components::skills::SkillBook;
    let (mut world, ..) = admin_world();
    world.data.skill_data = dist::skills_owned();
    let mut gm_rx = ingame_player_access(&mut world, 1, 7130, 100);
    let _victim_rx = ingame_player(&mut world, 2, 7131, 0, 0, 0);
    world.objects.add_components(&7130, TargetRef(Some(7131)));
    if let Some(book) = world.objects.get_component_mut::<SkillBook>(&7131) {
        book.0.clear();
        book.0.insert(1177, 1); // Wind Strike
    }
    drain(&mut gm_rx);

    on_packet(&mut world, 1, build_admin("remove_skills"));
    let html = raw_html(&mut gm_rx).expect("an html page was sent");
    assert!(
        html.contains("admin_remove_skill 1177"),
        "the page offers the skill the target actually knows: {html:.400}"
    );
    assert!(
        html.contains("Wind Strike"),
        "and names it, so the GM can tell what they are clicking"
    );
}

#[test]
fn admin_skill_test_plays_the_animation_at_the_gm() {
    let (mut world, ..) = admin_world();
    let mut rx = ingame_player_access(&mut world, 1, 7405, 100);
    add_test_npc(&mut world, NPC_OID, 20002, "Monster", 20, 100, 0, 0);
    // The animation needs a real skill to read `hitTime` off.
    world.data.skill_data.insert_for_test(Skill {
        id: 1177,
        level: 1,
        hit_time: 1500,
        ..Skill::default()
    });
    drain(&mut rx);

    // No target: the usage line, no packet.
    on_packet(&mut world, 1, build_admin("skill_test 1177"));
    let pkts = drain(&mut rx);
    assert_eq!(count_system_messages(&pkts), 1, "usage line");
    assert!(!has_opcode(&pkts, server_packets::opcodes::MAGIC_SKILL_USE));

    world
        .objects
        .add_components(&7405, TargetRef(Some(NPC_OID)));
    on_packet(&mut world, 1, build_admin("skill_test 1177"));
    assert!(
        has_opcode(&drain(&mut rx), server_packets::opcodes::MAGIC_SKILL_USE),
        "the targeted NPC casts it at the GM"
    );

    // An unknown skill id is the usage line again, not a packet.
    on_packet(&mut world, 1, build_admin("skill_test 999999"));
    let pkts = drain(&mut rx);
    assert!(!has_opcode(&pkts, server_packets::opcodes::MAGIC_SKILL_USE));
    assert_eq!(count_system_messages(&pkts), 1);
}

/// The command also gives the skills that a trainer sells, although `AutoLearnSkills` is off.
#[test]
fn give_all_skills_gives_the_skills_of_the_trainer() {
    let (mut world, ..) = admin_world();
    let _gm_rx = ingame_player_access(&mut world, 1, 7841, 100);
    let _target_rx = ingame_player_access(&mut world, 2, 7842, 0);
    assert!(!world.cfg.character.auto_learn_skills);
    let class_id = world
        .objects
        .get_component::<Player>(&7842)
        .unwrap()
        .class_id;
    world
        .data
        .skill_trees
        .insert_for_test(class_id, skill_learn(91, 1, "Sold by a trainer", 1, 100));
    world
        .objects
        .add_components(&7841, model::components::combat::TargetRef(Some(7842)));

    on_packet(&mut world, 1, build_admin("give_all_skills"));

    let book = world.objects.get_component::<SkillBook>(&7842).unwrap();
    assert_eq!(book.0.get(&91), Some(&1));
}

/// Boost HP counts at once, not only after the next login.
#[test]
fn a_passive_skill_from_give_all_skills_works_at_once() {
    const BOOST_HP: i32 = 211;
    let (mut world, ..) = admin_world();
    world.data.skill_data = dist::skills_owned();
    let _gm_rx = ingame_player_access(&mut world, 1, 7841, 100);
    let _target_rx = ingame_player_access(&mut world, 2, 7842, 0);
    world
        .data
        .skill_trees
        .insert_for_test(0, skill_learn(BOOST_HP, 1, "Boost HP", 1, 100));
    world
        .objects
        .add_components(&7841, model::components::combat::TargetRef(Some(7842)));
    crate::game_loop::skills::effects::recompute_max_vitals(&mut world, 7842);
    let max_hp = |world: &World| world.objects.get_component::<Vitals>(&7842).unwrap().max_hp;
    let before = max_hp(&world);

    on_packet(&mut world, 1, build_admin("give_all_skills"));

    assert!(max_hp(&world) > before, "{} > {before}", max_hp(&world));
}

/// `//player` shows the selected player, and its buttons give and remove buffs and the
/// Death Penalty.
#[test]
fn player_page_changes_buffs_and_the_death_penalty() {
    use crate::game_loop::combat::death::death_penalty;
    const PLAYER: i32 = 8602;

    let (mut world, ..) = admin_world();
    world.data.skill_data = dist::skills_owned();
    world.data.root = crate::data::DIST_GAME.to_string();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8601, 100);
    let mut player_rx = ingame_player_access(&mut world, 2, PLAYER, 0);
    for _ in 0..3 {
        death_penalty::increase(&mut world, PLAYER);
    }
    drain(&mut gm_rx);
    drain(&mut player_rx);
    let mut page = |world: &mut World, arg: &str| -> String {
        on_packet(world, 1, build_admin(arg));
        let page = community_board_tests::filter_show_board_html(&mut gm_rx);
        assert!(!page.is_empty(), "{arg} shows a page");
        page
    };

    let first = page(&mut world, "player P8602");
    assert!(first.contains("level 3"), "the penalty is shown: {first}");
    for value in [
        "name", "oid", "level", "class", "weight", "effects", "pages",
    ] {
        assert!(!first.contains(&format!("%{value}%")), "{value}: {first}");
    }
    assert_eq!(
        crate::game_loop::combat::target::current(&world, 8601),
        Some(PLAYER)
    );

    // Without a name it is the selected player.
    page(&mut world, "player 8602 penalty_down");
    assert_eq!(death_penalty::level(&world, PLAYER), 2);
    assert!(page(&mut world, "player 8602 penalty_off").contains("none"));
    assert_eq!(death_penalty::level(&world, PLAYER), 0);

    let buffed = page(&mut world, "player 8602 fighter");
    assert_eq!(pbuffs(&world, PLAYER), 12);
    assert!(buffed.contains("Might 3"), "{buffed}");
    assert!(buffed.contains("icon.skill1068"), "{buffed}");
    page(&mut world, "player 8602 remove 1068");
    assert_eq!(pbuffs(&world, PLAYER), 11);

    world.force_rolls([0; 10]); // Otherwise the player sometimes resists.
    on_packet(&mut world, 1, build_admin("buff 1069 1")); // Sleep
    let with_debuff = page(&mut world, "player");
    assert!(with_debuff.contains("FF6060"), "{with_debuff}");
    page(&mut world, "player 8602 remove_debuffs");
    assert_eq!(pbuffs(&world, PLAYER), 11, "the buffs stay");

    page(&mut world, "player 8602 remove_all");
    assert_eq!(pbuffs(&world, PLAYER), 0);
    page(&mut world, "player 8602 buff wind walk");
    assert_eq!(pbuffs(&world, PLAYER), 1);

    let choice = page(&mut world, "player 8602 buff resist");
    assert!(choice.contains("Resist Shock"), "{choice}");
    assert_eq!(pbuffs(&world, PLAYER), 1, "a choice gives nothing yet");

    // The buttons of the page work as well, not only the typed command.
    on_packet(&mut world, 1, build_admin("player 8602"));
    let button = bypass_body("admin_player 8602 mage");
    on_packet(
        &mut world,
        1,
        [vec![cop::REQUEST_BYPASS_TO_SERVER], button].concat(),
    );
    assert_eq!(pbuffs(&world, PLAYER), 10);
}
