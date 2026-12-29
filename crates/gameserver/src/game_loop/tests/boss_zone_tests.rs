//! `ScriptZone` support — the groundwork every `ai/bosses` script needs.

const DIST: &str = crate::data::DIST_GAME;
/// The lair of Queen Ant.
const QUEEN_ANT_ZONE: i32 = 12012;

#[test]
fn the_real_script_zones_load_and_are_addressable() {
    let zones = crate::data::zone_data::ZoneData::load_from(DIST);
    let queen = zones
        .by_id(QUEEN_ANT_ZONE)
        .expect("zone 12012 (Queen Ant Boss) is addressable by id");
    assert_eq!(queen.name, "Queen Ant Boss");
    assert_eq!(queen.kind, crate::data::zone_data::ZoneKind::Script);
}

#[test]
fn script_zone_containment_matches_the_polygon() {
    let zones = crate::data::zone_data::ZoneData::load_from(DIST);
    let queen = zones.by_id(QUEEN_ANT_ZONE).unwrap();

    // Queen Ant's spawn point.
    assert!(
        queen.contains(-21610, 181594, -5734),
        "the boss's own spawn point is inside its zone"
    );
    // Far outside, and outside the Z band.
    assert!(!queen.contains(0, 0, -5734), "a distant point is outside");
    assert!(
        !queen.contains(-21610, 181594, 5000),
        "above the zone's maxZ is outside"
    );
}

#[test]
fn a_script_zone_claims_no_membership_bit() {
    assert_eq!(crate::data::zone_data::ZoneKind::Script.bit(), 0);
}

/// An unknown id finds nothing rather than silently returning the first zone.
#[test]
fn an_unknown_zone_id_finds_nothing() {
    let zones = crate::data::zone_data::ZoneData::load_from(DIST);
    assert!(zones.by_id(-1).is_none());
}
