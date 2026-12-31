//! The buttons on the pages of the game masters.

use super::*;

use crate::data::DIST_GAME;
use crate::game_loop::combat::target;

const GM: i32 = 6500;
const OTHER: i32 = 6501;

fn world_with_gm() -> (World, UnboundedReceiver<bytes::Bytes>, db::CmdRx) {
    let (mut world, _tx, db, _link) = admin_world();
    world.data.root = DIST_GAME.to_string();
    let gm = ingame_player_access(&mut world, 1, GM, 100);
    (world, gm, db)
}

fn run(world: &mut World, gm: &mut UnboundedReceiver<bytes::Bytes>, command: &str) -> String {
    drain(gm);
    admin::use_admin_command(world, 1, &format!("admin_{command}"), false);
    last_admin_html(&drain(gm)).unwrap_or_default()
}

fn html_files(folder: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            html_files(&path, files);
        } else if path.extension().is_some_and(|e| e == "htm") {
            files.push(path);
        }
    }
}

#[test]
fn every_button_of_the_admin_pages_has_a_command() {
    let source = include_str!("../../admin/mod.rs");
    let mut files = Vec::new();
    html_files(
        std::path::Path::new(&format!("{DIST_GAME}data/html/admin")),
        &mut files,
    );
    assert!(!files.is_empty());
    let mut dead = std::collections::BTreeSet::new();
    for file in files {
        let bytes = std::fs::read(&file).unwrap();
        let page = String::from_utf8_lossy(&bytes);
        for rest in page.split("admin_").skip(1) {
            let end = rest.find(|c: char| !c.is_ascii_alphanumeric() && c != '_');
            let command = rest[..end.unwrap_or(rest.len())].to_ascii_lowercase();
            if !source.contains(&format!("\"admin_{command}\"")) {
                dead.insert(format!("{command} ({})", file.display()));
            }
        }
    }
    assert!(dead.is_empty(), "buttons without a command: {dead:#?}");
}

#[test]
fn a_game_master_draws_a_zone_with_clicks() {
    let (mut world, mut gm, _db) = world_with_gm();
    let page = run(&mut world, &mut gm, "zone_build_toggle");
    assert!(page.contains("Stop clicking"), "{page}");
    for corner in [(0, 0, 0), (100, 0, 0), (100, 100, 0)] {
        admin::zone_builder::add_corner(&mut world, 1, GM, corner);
    }
    let page = run(&mut world, &mut gm, "zone_build_delete 1");
    assert!(
        page.contains("100 100 0") && !page.contains("100 0 0"),
        "{page}"
    );
    run(&mut world, &mut gm, "zone_build_clear");
    assert!(!world.zone_corners.contains_key(&GM));
}

#[test]
fn champion_settings_change_until_the_next_start() {
    let (mut world, mut gm, _db) = world_with_gm();
    run(&mut world, &mut gm, "set_mod ChampionEnable=true");
    run(&mut world, &mut gm, "set_mod ChampionHp=12");
    run(&mut world, &mut gm, "set_mod ChampionHp=many");
    assert!(world.cfg.champion.enable);
    assert_eq!(world.cfg.champion.hp, 12);
}

#[test]
fn an_automatic_announcement_comes_as_often_as_it_should() {
    use crate::data::announcements::{Announcement, Repeat};
    let (mut world, mut gm, _db) = world_with_gm();
    world.announcements.list.push(Announcement {
        message: "Vote".into(),
        is_critical: true,
        repeat: Some(Repeat {
            initial_delay_seconds: 0,
            delay_seconds: 10,
            times: 2,
        }),
    });
    drain(&mut gm);
    admin::announcements::repeat(&mut world, 0, 2, 0);
    assert_eq!(drain(&mut gm).len(), 1);
    // A timer from before the last change.
    admin::announcements::repeat(&mut world, 0, 2, 7);
    assert!(drain(&mut gm).is_empty());
}

#[test]
fn the_fight_calculator_hurts_nobody() {
    let (mut world, mut gm, _db) = world_with_gm();
    let _other = ingame_player_access(&mut world, 2, OTHER, 0);
    target::set_ref(&mut world, GM, Some(OTHER));
    let hp = |world: &World| {
        crate::game_loop::combat::vitals_of(world, OTHER)
            .unwrap()
            .cur_hp
    };
    let before = hp(&world);
    let page = run(&mut world, &mut gm, "fight_calculator_show");
    assert!(page.contains("Damage per second"), "{page}");
    assert_eq!(hp(&world), before);
}

#[test]
fn information_pages_open() {
    let (mut world, mut gm, _db) = world_with_gm();
    for (command, expected) in [
        ("help", "Admin Help"),
        ("commands", "Page 1"),
        ("search", "html"),
        ("reload_menu", "reload multisell"),
        ("checkolympiad", "End of the season"),
        ("list_announcements", "Announcements Menu"),
        ("list_critannouncements", "critannouncement"),
        ("list_autoannouncements", "autoann"),
    ] {
        let page = run(&mut world, &mut gm, command);
        assert!(page.contains(expected), "{command}: {page}");
    }
}

#[test]
fn minus_one_repeats_an_announcement_forever() {
    let (mut world, mut gm, _db) = world_with_gm();
    // Nothing may be written into the real data folder.
    world.data.root = "/folder/that/does/not/exist/".to_string();
    run(&mut world, &mut gm, "add_autoann 5 60 -1 false Vote");
    let repeat = world.announcements.list[0].repeat.as_ref().unwrap();
    assert_eq!(repeat.times, 0);
}
