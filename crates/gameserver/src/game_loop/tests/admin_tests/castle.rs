//! `admin/castle.rs`, `admin/pledge.rs`, `admin/grand_boss.rs` — the
//! residence, clan and grand-boss management panels.

use super::*;

/// `//grandboss` opens the boss menu; `//grandboss <id>` shows one boss's live
/// status/respawn from `world.grand_bosses`.
#[test]
fn admin_grandboss_status_panel_and_actions() {
    use model::grand_boss::GrandBoss;
    let (mut world, ..) = admin_world();
    world.data.root = crate::data::DIST_GAME.to_string();
    // Queen Ant alive (status 0); Antharas dead (status 3) with a known respawn.
    world.grand_bosses.insert(
        29001,
        GrandBoss {
            boss_id: 29001,
            loc_x: 0,
            loc_y: 0,
            loc_z: 0,
            heading: 0,
            respawn_time: 0,
            current_hp: 1.0,
            current_mp: 1.0,
            status: 0,
        },
    );
    world.grand_bosses.insert(
        29019,
        GrandBoss {
            boss_id: 29019,
            loc_x: 0,
            loc_y: 0,
            loc_z: 0,
            heading: 0,
            respawn_time: 1_700_000_000_000,
            current_hp: 1.0,
            current_mp: 1.0,
            status: 3,
        },
    );
    let mut rx = ingame_player_access(&mut world, 1, 6440, 100);
    drain(&mut rx);

    // Menu: the six-boss list.
    on_packet(
        &mut world,
        1,
        [
            vec![cop::SEND_BYPASS_BUILD_CMD],
            build_cmd_body("grandboss"),
        ]
        .concat(),
    );
    let menu = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("grandboss menu html");
    assert!(!menu.contains("My text is missing"), "grandboss.htm found");
    assert!(
        menu.contains("admin_grandboss 29001"),
        "menu links to each boss"
    );

    // Queen Ant: alive → green, not-yet-respawned label.
    on_packet(
        &mut world,
        1,
        [
            vec![cop::SEND_BYPASS_BUILD_CMD],
            build_cmd_body("grandboss 29001"),
        ]
        .concat(),
    );
    let qa = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("queenant html");
    assert!(
        qa.contains("Alive") && qa.contains("00FF00"),
        "alive status + green color"
    );
    assert!(
        qa.contains("Already respawned!"),
        "alive boss is not awaiting respawn"
    );

    // Antharas: dead → red, formatted respawn date (UTC), zone count unported.
    on_packet(
        &mut world,
        1,
        [
            vec![cop::SEND_BYPASS_BUILD_CMD],
            build_cmd_body("grandboss 29019"),
        ]
        .concat(),
    );
    let an = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("antharas html");
    assert!(
        an.contains("Dead") && an.contains("FF0000"),
        "dead status + red color"
    );
    assert!(an.contains("2023-11-14 22:13:20"), "formatted respawn time");
    // Antharas has a nest zone, so the panel shows the number of players in it. Bosses
    // without a zone show "Zone not found!".
    assert!(
        an.contains("<font color=FF9900>0</font>") || an.contains(">0<"),
        "the nest's occupancy is counted, not stubbed"
    );
    assert!(
        !an.contains("Zone not found!"),
        "…and the not-found fallback is gone for a boss that has a zone"
    );

    // Action buttons: no arg → Usage; unsupported id → Wrong ID.
    on_packet(
        &mut world,
        1,
        [
            vec![cop::SEND_BYPASS_BUILD_CMD],
            build_cmd_body("grandboss_skip"),
        ]
        .concat(),
    );
    let m = drain(&mut rx);
    assert!(
        m.iter()
            .filter_map(|p| sysmsg_text(p))
            .any(|t| t == "Usage: //grandboss_skip Id")
    );

    on_packet(
        &mut world,
        1,
        [
            vec![cop::SEND_BYPASS_BUILD_CMD],
            build_cmd_body("grandboss_skip 29014"),
        ]
        .concat(),
    );
    let m = drain(&mut rx);
    assert!(
        m.iter()
            .filter_map(|p| sysmsg_text(p))
            .any(|t| t == "Wrong ID!"),
        "skip is Antharas-only"
    );
}

#[test]
fn clan_changeleader_swaps_leader() {
    use model::components::combat::TargetRef;
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 7601, 100);
    let mut old_rx = ingame_player_access(&mut world, 2, 7602, 0);
    let mut new_rx = ingame_player_access(&mut world, 3, 7603, 0);
    // Clan 600: 7602 leads, 7603 is a member.
    world.clans.insert(
        600,
        Clan {
            id: 600,
            name: "Swap".into(),
            leader_id: 7602,
            level: 3,
            reputation_score: 0,
            castle_id: 0,
            members: Vec::new(),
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
    for oid in [7602, 7603] {
        world
            .objects
            .get_component_mut::<Player>(&oid)
            .unwrap()
            .clan_id = 600;
    }
    world
        .objects
        .get_component_mut::<Player>(&7602)
        .unwrap()
        .clan_leader = true;
    world.objects.add_components(&7601, TargetRef(Some(7603)));
    drain(&mut gm_rx);
    drain(&mut old_rx);
    drain(&mut new_rx);

    // `admin_clan_changeleader` is confirmDlg-gated — answer "yes".
    on_packet(&mut world, 1, build_admin("clan_changeleader"));
    on_packet(
        &mut world,
        1,
        [
            vec![cop::DLG_ANSWER],
            dlg_answer_body(server_packets::S1_3_MESSAGE_ID, 1, 0),
        ]
        .concat(),
    );
    assert_eq!(
        world.clans.get(&600).unwrap().leader_id,
        7603,
        "clan record"
    );
    assert!(
        world
            .objects
            .get_component::<Player>(&7603)
            .unwrap()
            .clan_leader,
        "new leader flagged"
    );
    assert!(
        !world
            .objects
            .get_component::<Player>(&7602)
            .unwrap()
            .clan_leader,
        "old leader unflagged"
    );
}

/// Insert a minimal clan led by `leader_id` and enrol every `members` player.
fn seed_clan(world: &mut World, clan_id: i32, leader_id: i32, members: &[i32]) {
    world.clans.insert(
        clan_id,
        Clan {
            id: clan_id,
            name: "Tail".into(),
            leader_id,
            level: 3,
            reputation_score: 0,
            castle_id: 0,
            members: Vec::new(),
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
    for oid in members {
        world
            .objects
            .get_component_mut::<Player>(oid)
            .unwrap()
            .clan_id = clan_id;
    }
}

#[test]
fn pledge_setlevel_reopens_the_panel_except_when_the_parse_throws() {
    use model::components::combat::TargetRef;
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 7801, 100);
    let _member_rx = ingame_player_access(&mut world, 2, 7802, 0);
    seed_clan(&mut world, 700, 7802, &[7802]);
    world.objects.add_components(&7801, TargetRef(Some(7802)));
    drain(&mut gm_rx);

    // A level that is not a number prints a message and does not open the panel again.
    on_packet(&mut world, 1, build_admin("pledge setlevel abc"));
    let pkts = drain(&mut gm_rx);
    assert!(
        count_system_messages(&pkts) >= 1,
        "the exception line is printed"
    );
    assert!(
        !has_admin_html(&pkts),
        "the throw unwinds past showMainPage — no Game panel"
    );

    // Numeric but out of range → ordinary refusal: message AND the panel.
    on_packet(&mut world, 1, build_admin("pledge setlevel 99"));
    let pkts = drain(&mut gm_rx);
    assert!(
        count_system_messages(&pkts) >= 1,
        "\"Level incorrect.\" is printed"
    );
    assert!(
        has_admin_html(&pkts),
        "an ordinary refusal still re-opens the Game panel"
    );
    assert_eq!(
        world.clans.get(&700).unwrap().level,
        3,
        "neither refusal changed the clan"
    );
}
