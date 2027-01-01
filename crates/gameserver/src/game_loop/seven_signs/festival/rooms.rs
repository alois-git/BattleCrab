//! The ten halls of the Festival of Darkness. Every position, exit and monster
//! id comes from the parameters of the guides and witches in the NPC files.
//! Only the outline of each hall is written here.

use crate::data::npc_data::{NpcData, NpcTemplate};
use crate::model::festival::{FESTIVAL_COUNT, RoomKey};
use crate::model::npc::Npc;
use crate::model::seven_signs::Cabal;
use crate::world::World;

const FIRST_DAWN_GUIDE: i32 = 31127;
const FIRST_DUSK_GUIDE: i32 = 31137;
pub(crate) const CORNER_COUNT: usize = 4;

type Point2d = (i32, i32);
type Point3d = (i32, i32, i32);

/// The ground of a hall and the heights it covers.
struct Hall {
    corners: [Point2d; 4],
    z_min: i32,
    z_max: i32,
}

impl Hall {
    const fn new(corners: [Point2d; 4], z_min: i32) -> Self {
        Self {
            corners,
            z_min,
            z_max: z_min + 200,
        }
    }

    fn contains(&self, (x, y, z): Point3d) -> bool {
        (self.z_min..=self.z_max).contains(&z) && self.is_within_walls(x, y)
    }

    /// Every hall is convex, so a point inside is on the same side of all four
    /// walls.
    fn is_within_walls(&self, x: i32, y: i32) -> bool {
        (0..self.corners.len()).all(|index| {
            let (from_x, from_y) = self.corners[index];
            let (to_x, to_y) = self.corners[(index + 1) % self.corners.len()];
            let side = i64::from(to_x - from_x) * i64::from(y - from_y)
                - i64::from(to_y - from_y) * i64::from(x - from_x);
            side >= 0
        })
    }
}

const DAWN_HALLS: [Hall; FESTIVAL_COUNT] = [
    Hall::new(
        [
            (-80270, 112110),
            (-78103, 112104),
            (-78102, 114242),
            (-80244, 114241),
        ],
        -4944,
    ),
    Hall::new(
        [
            (-77253, 112709),
            (-75111, 112708),
            (-75105, 114849),
            (-77243, 114846),
        ],
        -4936,
    ),
    Hall::new(
        [
            (-74924, 110871),
            (-72691, 110878),
            (-72680, 113134),
            (-74917, 113137),
        ],
        -4942,
    ),
    Hall::new(
        [
            (-77019, 109073),
            (-74876, 109073),
            (-74877, 111213),
            (-77022, 111240),
        ],
        -4930,
    ),
    Hall::new(
        [
            (-79959, 108433),
            (-77835, 108438),
            (-77781, 110609),
            (-79968, 110586),
        ],
        -4940,
    ),
];
const DUSK_HALLS: [Hall; FESTIVAL_COUNT] = [
    Hall::new(
        [
            (-81238, 87263),
            (-79149, 87266),
            (-79153, 89422),
            (-81239, 89412),
        ],
        -5188,
    ),
    Hall::new(
        [
            (-78234, 87871),
            (-76168, 87870),
            (-76153, 89989),
            (-78224, 89997),
        ],
        -5194,
    ),
    Hall::new(
        [
            (-75913, 86060),
            (-73841, 86086),
            (-73802, 88185),
            (-75910, 88182),
        ],
        -5195,
    ),
    Hall::new(
        [
            (-77995, 84262),
            (-75893, 84260),
            (-75903, 86366),
            (-77992, 86384),
        ],
        -5204,
    ),
    Hall::new(
        [
            (-81025, 83608),
            (-78909, 83606),
            (-78914, 85780),
            (-81036, 85777),
        ],
        -5195,
    ),
];

fn hall(key: RoomKey) -> &'static Hall {
    let halls = if key.side == Cabal::Dawn {
        &DAWN_HALLS
    } else {
        &DUSK_HALLS
    };
    &halls[key.festival_id]
}

pub(crate) fn is_inside(key: RoomKey, position: Point3d) -> bool {
    hall(key).contains(position)
}

/// The room whose hall holds this position.
pub(crate) fn room_at(position: Point3d) -> Option<RoomKey> {
    RoomKey::all().find(|&key| is_inside(key, position))
}

/// Where a creature stands, when that is inside a festival hall.
pub(crate) fn room_around(world: &World, creature: i32) -> Option<RoomKey> {
    room_at(crate::game_loop::space::position::pos_of(world, creature)?)
}

/// The NPC ids of the monsters of one room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RoomMonsters {
    pub corner_leader: i32,
    pub corner_archer: i32,
    pub middle_archer: i32,
    pub weak_heavy: i32,
    pub strong_heavy: i32,
    pub weak_light: i32,
    pub strong_light: i32,
    pub weak_supporter: i32,
    pub strong_supporter: i32,
    pub chest: i32,
    pub flame: i32,
    pub spirit: i32,
}

/// One room as its guide and witch describe it.
#[derive(Clone, Debug)]
pub(crate) struct Room {
    pub witch_id: i32,
    pub witch: Point3d,
    /// Beside the guide, outside the hall.
    pub exit: Point3d,
    pub floor_z: i32,
    pub corner_leaders: [Point2d; CORNER_COUNT],
    /// The two places of each corner's archers.
    pub corner_archers: [[Point2d; 2]; CORNER_COUNT],
    pub middle_archers: [Point2d; 4],
    /// Where the heavy and the light troops appear.
    pub troops: [Point2d; 4],
    pub monsters: RoomMonsters,
}

fn guide_id(key: RoomKey) -> i32 {
    let first = if key.side == Cabal::Dawn {
        FIRST_DAWN_GUIDE
    } else {
        FIRST_DUSK_GUIDE
    };
    first + key.festival_id as i32
}

fn number(template: &NpcTemplate, name: &str) -> Option<i32> {
    template.ai_params.get(name)?.parse().ok()
}

fn point(template: &NpcTemplate, name: &str) -> Option<Point2d> {
    Some((
        number(template, &format!("{name}x"))?,
        number(template, &format!("{name}y"))?,
    ))
}

fn four_points(template: &NpcTemplate, prefix: &str) -> Option<[Point2d; 4]> {
    let at = |index: usize| point(template, &format!("{prefix}{index}"));
    Some([at(1)?, at(2)?, at(3)?, at(4)?])
}

/// The room, or `None` when the NPC files miss one of its parameters.
pub(crate) fn room(npc_data: &NpcData, key: RoomKey) -> Option<Room> {
    let guide = npc_data.get(guide_id(key))?;
    let witch_id = number(guide, "SibylSilhouette")?;
    let witch = npc_data.get(witch_id)?;
    let floor_z = number(witch, "coord_z")?;
    let archers_of = |corner: usize| {
        Some([
            point(witch, &format!("battle1_{corner}1"))?,
            point(witch, &format!("battle1_{corner}2"))?,
        ])
    };
    let weak_light = number(witch, "battle_fast_type_name")?;
    Some(Room {
        witch_id,
        witch: (
            number(guide, "SibylPosX")?,
            number(guide, "SibylPosY")?,
            number(guide, "SibylPosZ")?,
        ),
        exit: (
            number(witch, "escape_x")?,
            number(witch, "escape_y")?,
            floor_z,
        ),
        floor_z,
        corner_leaders: four_points(witch, "battle1_")?,
        corner_archers: [
            archers_of(1)?,
            archers_of(2)?,
            archers_of(3)?,
            archers_of(4)?,
        ],
        middle_archers: four_points(witch, "stair_")?,
        troops: four_points(witch, "battle2_")?,
        monsters: RoomMonsters {
            corner_leader: number(witch, "battle1_npc_name")?,
            corner_archer: number(witch, "battle1_archer_name")?,
            middle_archer: number(witch, "battle_sniper_name")?,
            weak_heavy: number(witch, "battle_slow_type_name")?,
            strong_heavy: number(witch, "battle_slow_type_name_ex")?,
            weak_light,
            strong_light: number(witch, "battle_fast_type_name_ex")?,
            weak_supporter: number(witch, "battle_supporter_name")?,
            strong_supporter: number(witch, "battle_supporter_name_ex")?,
            chest: number(witch, "battle_present_name")?,
            flame: number(witch, "battle_bomb_man_name")?,
            spirit: number(npc_data.get(weak_light)?, "private_name")?,
        },
    })
}

/// The room a guide or a witch serves.
pub(crate) fn room_served_by(template: &NpcTemplate) -> Option<RoomKey> {
    if template.type_name != "FestivalGuide" {
        return None;
    }
    let side = match template.ai_params.get("part_type")?.as_str() {
        "DAWN" => Cabal::Dawn,
        "TWILIGHT" => Cabal::Dusk,
        _ => return None,
    };
    let room_number = number(template, "RoomIndex").or_else(|| number(template, "room_index"))?;
    let festival_id = usize::try_from(room_number - 1).ok()?;
    (festival_id < FESTIVAL_COUNT).then_some(RoomKey { side, festival_id })
}

pub(crate) fn room_of_npc(world: &World, npc: i32) -> Option<RoomKey> {
    room_served_by(world.objects.get_component::<Npc>(&npc)?.template(world)?)
}

/// The spawned guide of a room.
pub(crate) fn guide_of(world: &World, key: RoomKey) -> Option<i32> {
    world.npcs_by_id.get(&guide_id(key))?.last().copied()
}
