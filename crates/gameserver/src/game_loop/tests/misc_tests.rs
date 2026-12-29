use super::*;

/// `Link <file>` serves only the pages on its whitelist. Any other page gives an empty
/// window or nothing.
#[test]
fn link_bypass_serves_whitelisted_html_only() {
    let (mut world, ..) = quest_test_world();
    add_test_npc(&mut world, NPC_OID, 30001, "Folk", 5, 100, 0, 0);
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    world.objects.add_components(&3001, LastFolkNpc(NPC_OID));

    bypass_from_open_page(&mut world, 1, "Link common/weapon_sa_01.htm");
    let html = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("html window");
    assert!(
        html.contains("so you wish to enhance your weapon"),
        "served the real page: {html}"
    );

    // Non-whitelisted page: empty html window, not the file.
    bypass_from_open_page(&mut world, 1, "Link merchant/30001.htm");
    let html = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("empty html window");
    assert!(html.is_empty());

    // Path traversal: dropped outright.
    bypass_from_open_page(&mut world, 1, "Link ../config/Server.ini");
    assert!(drain(&mut rx).is_empty());
}

#[test]
fn stored_cp_is_restored_on_login() {
    let (mut world, ..) = test_world();
    // The test template has no CP, so level 1 gets some here.
    let mut t = human_fighter_template();
    t.cp_table = vec![0.0; 90];
    t.cp_table[1] = 100.0;
    world.data.player_templates = crate::data::PlayerTemplateData::from_vec(vec![t]);

    let mut chr = dummy_char(3101, "Restored");
    chr.cur_cp = 42.0;
    let bundle = Player::from_char(&world.data, &chr);
    assert!(
        bundle.player_vitals.max_cp >= 100,
        "template CP pool is live, so the assertion below is not vacuous"
    );
    assert_eq!(
        bundle.player_vitals.cur_cp, 42.0,
        "stored curCp comes back on login"
    );

    // Max CP is computed again at login, so a stored value above it is reduced.
    chr.cur_cp = 10_000.0;
    let bundle = Player::from_char(&world.data, &chr);
    assert!(
        (bundle.player_vitals.cur_cp - f64::from(bundle.player_vitals.max_cp)).abs() < 1.0,
        "over-max curCp is clamped, got {} vs max {}",
        bundle.player_vitals.cur_cp,
        bundle.player_vitals.max_cp
    );
}
