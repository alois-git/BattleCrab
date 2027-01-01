//! The ten festival halls, read from the parameters of their guides and
//! witches.

use super::*;
use crate::game_loop::seven_signs::festival::rooms;
use crate::model::festival::RoomKey;
use crate::model::seven_signs::Cabal;

fn key(side: Cabal, room_number: usize) -> RoomKey {
    RoomKey {
        side,
        festival_id: room_number - 1,
    }
}

/// Room, guide, witch, witch position, exit, first monster id.
type ExpectedRoom = (RoomKey, i32, i32, (i32, i32), (i32, i32), i32);

fn expected_rooms() -> [ExpectedRoom; 10] {
    use Cabal::{Dawn, Dusk};
    [
        (
            key(Dawn, 1),
            31127,
            31136,
            (-79182, 113194),
            (-78936, 111274),
            18059,
        ),
        (
            key(Dawn, 2),
            31128,
            31135,
            (-76175, 113801),
            (-75936, 111887),
            18069,
        ),
        (
            key(Dawn, 3),
            31129,
            31134,
            (-73829, 111967),
            (-75267, 111968),
            18079,
        ),
        (
            key(Dawn, 4),
            31130,
            31133,
            (-75920, 110134),
            (-76178, 112053),
            18089,
        ),
        (
            key(Dawn, 5),
            31131,
            31132,
            (-78930, 109525),
            (-79179, 111450),
            18099,
        ),
        (
            key(Dusk, 1),
            31137,
            31146,
            (-80208, 88355),
            (-79946, 86443),
            18009,
        ),
        (
            key(Dusk, 2),
            31138,
            31145,
            (-77199, 88969),
            (-76944, 87050),
            18019,
        ),
        (
            key(Dusk, 3),
            31139,
            31144,
            (-74862, 87136),
            (-76290, 87136),
            18029,
        ),
        (
            key(Dusk, 4),
            31140,
            31143,
            (-76944, 85309),
            (-77208, 87220),
            18039,
        ),
        (
            key(Dusk, 5),
            31141,
            31142,
            (-79957, 84699),
            (-80208, 86615),
            18049,
        ),
    ]
}

#[test]
fn every_room_has_its_own_witch_exit_and_monsters() {
    let npcs = dist::npcs_owned();
    for (key, guide_id, witch_id, witch, exit, first_monster) in expected_rooms() {
        let room = rooms::room(&npcs, key).unwrap_or_else(|| panic!("{key:?} is complete"));
        assert_eq!(
            rooms::room_served_by(npcs.get(guide_id).unwrap()),
            Some(key)
        );
        assert_eq!(
            rooms::room_served_by(npcs.get(witch_id).unwrap()),
            Some(key)
        );
        assert_eq!(room.witch_id, witch_id, "{key:?}");
        assert_eq!((room.witch.0, room.witch.1), witch, "{key:?}");
        assert_eq!((room.exit.0, room.exit.1), exit, "{key:?}");

        let room_number = key.festival_id as i32 + 1;
        let (chest, flame) = match key.side {
            Cabal::Dawn => (18113 + room_number, 18307 + 2 * room_number),
            _ => (18108 + room_number, 18297 + 2 * room_number),
        };
        let monsters = &room.monsters;
        assert_eq!(
            [
                monsters.corner_leader,
                monsters.corner_archer,
                monsters.weak_heavy,
                monsters.weak_light,
                monsters.strong_heavy,
                monsters.strong_light,
                monsters.middle_archer,
                monsters.weak_supporter,
                monsters.strong_supporter,
                monsters.chest,
                monsters.flame,
                monsters.spirit,
            ],
            [
                first_monster,
                first_monster + 2,
                first_monster + 3,
                first_monster + 4,
                first_monster + 5,
                first_monster + 6,
                first_monster + 7,
                first_monster + 8,
                first_monster + 9,
                chest,
                flame,
                flame + 1,
            ],
            "{key:?}"
        );
    }
}

#[test]
fn everything_spawns_inside_the_hall_and_the_exit_is_outside() {
    let npcs = dist::npcs_owned();
    for key in RoomKey::all() {
        let room = rooms::room(&npcs, key).unwrap();
        assert_eq!(
            rooms::room_at(room.witch),
            Some(key),
            "the witch of {key:?}"
        );
        assert_eq!(rooms::room_at(room.exit), None, "the exit of {key:?}");
        let places = room
            .corner_leaders
            .iter()
            .chain(room.corner_archers.iter().flatten())
            .chain(&room.middle_archers)
            .chain(&room.troops);
        for &(x, y) in places {
            assert_eq!(
                rooms::room_at((x, y, room.floor_z)),
                Some(key),
                "{key:?} ({x}, {y})"
            );
        }
    }
}

#[test]
fn flames_and_evoked_spirits_can_be_attacked() {
    let npcs = dist::npcs_owned();
    for npc_id in 18299..=18318 {
        assert!(npcs.get(npc_id).unwrap().is_monster(), "{npc_id}");
    }
}
