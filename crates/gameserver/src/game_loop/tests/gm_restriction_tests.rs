//! The settings of `General.ini` that restrict GMs. `GMSkillRestriction` and
//! `GMItemRestriction` take exceptions away from GMs when they are on.

use super::*;
use crate::game_loop::skills::conditions;
use crate::model::skill::condition::SkillCondition;
use crate::model::skill::{AffectType, Skill};

/// A GM access level from the real table.
const GM_LEVEL: i32 = 100;

/// A skill no character in these fixtures can satisfy: level 99+.
fn level_gated_skill() -> Skill {
    let mut skill = Skill::default();
    skill.conditions.push(SkillCondition::CheckLevel {
        min: 99,
        max: i32::MAX,
        affect: AffectType::Caster,
    });
    skill
}

/// Darin's Letter cannot be dropped and is a quest item too, so it tests both checks.
const BOUND_QUEST_ITEM: i32 = 687;

/// `RequestDropItem` for `item_oid` at an explicit location.
fn drop_packet(item_oid: i32, count: i64, x: i32, y: i32, z: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(cop::REQUEST_DROP_ITEM);
    w.write_i32(item_oid);
    w.write_i64(count);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.into_bytes()
}

/// The `S1_2` payload of a `SystemMessage`, or `None` for any other shape.
fn sm_text(pkt: &[u8]) -> Option<String> {
    sysmsg_text(pkt)
}

fn gm_world() -> World {
    let (mut world, ..) = test_world();
    world.data.admin = crate::data::AdminData::load_from(crate::data::DIST_GAME);
    world
}

/// With `GMSkillRestriction` on, a GM needs to meet the conditions of a skill like any
/// player.
#[test]
fn gm_skill_restriction_true_binds_a_gm_to_skill_conditions() {
    for (key, expect_allowed) in [(true, false), (false, true)] {
        let mut world = gm_world();
        world.cfg.general.gm_skill_restriction = key;
        let _rx = ingame_player_access(&mut world, 1, 7301, GM_LEVEL);
        let _t = ingame_player(&mut world, 2, 7302, 0, 0, 0);

        // A condition no character can satisfy here: level 99 or above.
        let skill = level_gated_skill();

        let allowed = conditions::check_cast(&world, 7301, &skill, 7302).is_ok();
        assert_eq!(
            allowed,
            expect_allowed,
            "GMSkillRestriction = {key}: the GM should {} cast",
            if expect_allowed { "" } else { "not" }
        );
    }
}

/// The exception decides and not the access level. `//set_exception 2` removes it from the
/// GM.
#[test]
fn the_exemption_follows_the_override_not_the_access_level() {
    let mut world = gm_world();
    world.cfg.general.gm_skill_restriction = false;
    let _rx = ingame_player_access(&mut world, 1, 7303, GM_LEVEL);
    let _t = ingame_player(&mut world, 2, 7304, 0, 0, 0);
    let skill = level_gated_skill();
    assert!(
        conditions::check_cast(&world, 7303, &skill, 7304).is_ok(),
        "exempt while the override is held"
    );

    // Drop just the SKILL_CONDITIONS bit.
    if let Some(p) = world.objects.get_component_mut::<Player>(&7303) {
        p.cond_overrides &= !(1u64 << crate::game_loop::admin::SKILL_CONDITIONS_ORDINAL);
    }
    assert!(
        conditions::check_cast(&world, 7303, &skill, 7304).is_err(),
        "and bound once it is cleared, though the access level never changed"
    );
}

/// With `GMRestartFighting` on, a GM may leave the game during a fight.
#[test]
fn gm_restart_fighting_exempts_only_a_gm_and_only_while_set() {
    for (key, access, expect_can_logout) in [
        (true, GM_LEVEL, true),
        (false, GM_LEVEL, false),
        (true, 0, false),
        (false, 0, false),
    ] {
        let mut world = gm_world();
        world.cfg.general.gm_restart_fighting = key;
        let mut rx = ingame_player_access(&mut world, 1, 7305, access);
        crate::game_loop::combat::refresh_attack_stance(&mut world, 7305);
        drain(&mut rx);

        on_packet(&mut world, 1, vec![cop::REQUEST_RESTART]);
        // The client gets a `RestartResponse` in both cases, so the test checks whether the
        // character left the world.
        let still_in_world = world.objects.has_component::<Player>(&7305);
        assert_eq!(
            !still_in_world, expect_can_logout,
            "GMRestartFighting = {key}, access {access}"
        );
    }
}

/// With `GMTradeRestrictedItems` on, a GM can drop bound items and quest items.
#[test]
fn gm_trade_restricted_items_gates_dropping_bound_and_quest_items() {
    for key in [false, true] {
        let mut world = gm_world();
        world.cfg.general.gm_trade_restricted_items = key;
        world.data.item_data = crate::data::dist::items_owned();
        let mut rx = ingame_player_access(&mut world, 1, 7306, GM_LEVEL);
        let bound = 90_001;
        give_item(&mut world, 7306, bound, BOUND_QUEST_ITEM, 1);
        drain(&mut rx);

        let pos = *world
            .objects
            .get_component::<crate::model::components::space::Position>(&7306)
            .unwrap();
        on_packet(&mut world, 1, drop_packet(bound, 1, pos.x, pos.y, pos.z));
        let dropped = world
            .objects
            .get_component::<crate::model::inventory::Inventory>(&7306)
            .map(|i| i.by_object_id(bound).is_none())
            .unwrap_or(false);
        assert_eq!(
            dropped,
            key,
            "GMTradeRestrictedItems = {key}: the bound item should {} leave the inventory",
            if key { "" } else { "not" }
        );
    }
}

/// `GMShowAnnouncerName` adds the name to `//announce`, but never to `//announce_screen`.
#[test]
fn the_announcer_name_is_appended_only_when_set_and_never_on_screen() {
    let mut world = gm_world();
    world.cfg.general.gm_announcer_name = true;
    let mut gm_rx = ingame_player_access(&mut world, 1, 7307, GM_LEVEL);
    let mut other_rx = ingame_player(&mut world, 2, 7308, 0, 0, 0);
    drain(&mut gm_rx);
    drain(&mut other_rx);

    on_packet(&mut world, 1, build_admin("announce hello"));
    let saw = drain(&mut other_rx)
        .iter()
        .filter_map(|p| sm_text(p))
        .any(|t| t.contains("[P7307]"));
    assert!(saw, "the announcer's name rides along");

    // …and the screen variant does not carry it.
    drain(&mut other_rx);
    on_packet(&mut world, 1, build_admin("announce_screen hello"));
    let screen_named = drain(&mut other_rx)
        .iter()
        .any(|p| String::from_utf8_lossy(p).contains("P7307"));
    assert!(!screen_named, "announce_screen is exempt in Java");
}

/// With `UseSuperHasteAsGMSpeed` on, `//gmspeed <n>` works like `//superhaste <n>` and uses
/// the skill instead of the speed multiplier.
#[test]
fn use_super_haste_as_gm_speed_redirects_the_command() {
    // Off: the multiplier moves.
    let mut world = gm_world();
    let _rx = ingame_player_access(&mut world, 1, 7309, GM_LEVEL);
    on_packet(&mut world, 1, build_admin("gmspeed 3"));
    assert_eq!(
        world
            .objects
            .get_component::<crate::model::components::stats::Speeds>(&7309)
            .map(|s| s.move_multiplier),
        Some(3.0),
        "the speed multiplier is what //gmspeed changes"
    );

    // On: it forwards, so the multiplier is untouched and a buff lands instead.
    let mut world = gm_world();
    world.cfg.general.use_super_haste_as_gm_speed = true;
    let _rx = ingame_player_access(&mut world, 1, 7310, GM_LEVEL);
    on_packet(&mut world, 1, build_admin("gmspeed 3"));
    assert_eq!(
        world
            .objects
            .get_component::<crate::model::components::stats::Speeds>(&7310)
            .map(|s| s.move_multiplier),
        Some(1.0),
        "forwarded — the multiplier never moves"
    );
}

/// With `GMDebugHtmlPaths` on, a GM sees the path of every page, without the leading
/// `data/`.
#[test]
fn a_gm_is_shown_the_path_of_every_html_served_to_them() {
    for (access, expect_line) in [(GM_LEVEL, true), (0, false)] {
        let mut world = gm_world();
        world.data.root = crate::data::DIST_GAME.to_string();
        // The test world has this off, because the additional chat line would disturb other
        // tests.
        world.cfg.general.gm_debug_html_paths = true;
        let mut rx = ingame_player_access(&mut world, 1, 7311, access);
        drain(&mut rx);

        let _ = crate::data::htm_cache::read_htm_for(
            &world,
            7311,
            format!("{}data/html/npcdefault.htm", world.data.root),
        );
        let saw = drain(&mut rx)
            .iter()
            .filter_map(|p| sm_text(p))
            .any(|t| t == "html/npcdefault.htm");
        assert_eq!(saw, expect_line, "access {access}");
    }
}

/// The key still gates it with a GM present.
#[test]
fn the_html_path_line_is_off_when_the_key_is() {
    let mut world = gm_world();
    world.data.root = crate::data::DIST_GAME.to_string();
    world.cfg.general.gm_debug_html_paths = false;
    let mut rx = ingame_player_access(&mut world, 1, 7312, GM_LEVEL);
    drain(&mut rx);
    let _ = crate::data::htm_cache::read_htm_for(
        &world,
        7312,
        format!("{}data/html/npcdefault.htm", world.data.root),
    );
    assert!(drain(&mut rx).is_empty());
}

/// A default access level of 0 changes nobody. A level that does not exist counts as 0.
#[test]
fn default_access_level_promotes_only_when_above_zero_and_defined() {
    let admin = crate::data::AdminData::load_from(crate::data::DIST_GAME);
    assert_eq!(admin.effective_access_level(0, 0), 0, "the dist's inert 0");
    assert_eq!(
        admin.effective_access_level(0, GM_LEVEL),
        GM_LEVEL,
        "a level-0 character is promoted"
    );
    assert_eq!(
        admin.effective_access_level(GM_LEVEL, 1),
        GM_LEVEL,
        "an already-privileged character is left alone"
    );
    assert_eq!(
        admin.effective_access_level(0, 999_999),
        0,
        "an undefined default falls back to 0"
    );
    // Every negative level means banned, so a default of -1 would ban every character
    // without this check.
    assert_eq!(
        admin.effective_access_level(0, -1),
        0,
        "a negative default is ignored, not resolved to the banned tier"
    );
    assert!(
        admin.access_level(-1).level < 0,
        "sanity: -1 really is a defined, negative tier"
    );
}
