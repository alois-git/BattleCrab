//! The settings of `General.ini` that load the `custom` folders of the data, and those that
//! change html files when they are read.

use crate::data::htm_cache::{HtmlSettings, strip_htm_with};

/// The manager of the TvT event, defined only in `stats/npcs/custom/tvt_event.xml`.
const TVT_MANAGER: i32 = 70010;
/// Kadmos the Noblesse Master, defined only in `stats/npcs/custom/`.
const NOBLESS_MASTER: i32 = 1_003_000;

/// Both NPCs are defined only in the `custom` folder.
#[test]
fn the_custom_npc_directory_is_loaded() {
    let npcs = crate::data::dist::npcs();
    assert!(
        npcs.get(TVT_MANAGER).is_some(),
        "the TvT event manager must have a template, or the event spawns nothing"
    );
    assert!(
        npcs.get(NOBLESS_MASTER).is_some(),
        "Kadmos must be reachable through //spawn"
    );
    // …and the main tree is still there.
    assert!(npcs.get(31324).is_some(), "a retail NPC still loads");
}

/// `CustomNpcData = False` leaves the retail tree intact and drops only the
/// overlay — the two halves are separate directories, not a merged read.
#[test]
fn custom_npc_data_off_drops_only_the_overlay() {
    let off = crate::data::NpcData::load_from_with(crate::data::DIST_GAME, false);
    assert!(
        off.get(TVT_MANAGER).is_none(),
        "the overlay is gone with the key off"
    );
    assert!(off.get(31324).is_some(), "the retail tree is untouched");
}

/// `CustomSkillsLoad` — one file here, and it belongs to the same event as the
/// NPC above: Ghost Walking (100000) is TvT's spawn-protection buff.
#[test]
fn the_custom_skill_directory_is_loaded() {
    let skills = crate::data::dist::skills();
    assert!(
        skills.get(100_000, 1).is_some(),
        "Ghost Walking is TvT's spawn protection and lives in skills/custom/"
    );
}

/// The setting removes `-h` from three commands only. The flag tells the client to hide the
/// command in the chat, and the server never sees it.
#[test]
fn hide_bypass_removal_strips_only_the_three_named_bypasses() {
    let on = HtmlSettings {
        hide_bypass_removal: true,
        check_encoding: false,
    };
    let html = "<a action=\"bypass -h npc_%objectId%_Chat 1\">a</a>\
                <a action=\"bypass -h npc_%objectId%_Quest\">b</a>\
                <a action=\"bypass -h npc_%objectId%_showTeleports\">c</a>\
                <a action=\"bypass -h npc_%objectId%_Buy 3\">d</a>\
                <a action=\"bypass -h admin_help\">e</a>";
    let out = strip_htm_with(html, on, "");
    assert!(out.contains("bypass npc_%objectId%_Chat 1"));
    assert!(out.contains("bypass npc_%objectId%_Quest\""));
    assert!(out.contains("bypass npc_%objectId%_showTeleports"));
    assert!(
        out.contains("bypass -h npc_%objectId%_Buy 3"),
        "an unlisted npc bypass keeps its -h"
    );
    assert!(
        out.contains("bypass -h admin_help"),
        "an admin bypass keeps its -h"
    );

    // Off: nothing is touched.
    let off = HtmlSettings {
        hide_bypass_removal: false,
        check_encoding: false,
    };
    let out = strip_htm_with(html, off, "");
    assert_eq!(
        out.matches("bypass -h ").count(),
        5,
        "with the key off every -h survives"
    );
}

/// Line breaks are removed first. A command that is split over two lines is therefore
/// joined before the replacement looks for it.
#[test]
fn the_bypass_replacement_runs_after_the_whitespace_strip() {
    let on = HtmlSettings {
        hide_bypass_removal: true,
        check_encoding: false,
    };
    let wrapped = "<a action=\"bypass -h npc_%objectId%_Chat\n 1\">ask</a>";
    let out = strip_htm_with(wrapped, on, "");
    assert_eq!(
        out, "<a action=\"bypass npc_%objectId%_Chat 1\">ask</a>",
        "the newline is removed first, so the joined text matches and loses -h"
    );

    // And the plainer property: a commented-out link is gone entirely.
    let out = strip_htm_with(
        "<!-- <a action=\"bypass -h npc_%objectId%_Chat 9\">hidden</a> -->keep",
        on,
        "",
    );
    assert_eq!(out, "keep");
}

/// A file with other characters than ASCII is only reported and is still shown.
#[test]
fn the_encoding_check_does_not_change_the_content() {
    let on = HtmlSettings {
        hide_bypass_removal: false,
        check_encoding: true,
    };
    let html = "<html><body>Grüße</body></html>";
    assert_eq!(
        strip_htm_with(html, on, "dist/game/data/html/x.htm"),
        html,
        "the file is served unchanged; the key only logs"
    );
}
