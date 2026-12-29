//! The game data for tests, loaded once per process.
//!
//! Reading the XML takes up to a second, so tests share the loaded data. A test that only
//! reads borrows it, and one that changes it takes a clone. nextest runs every test in its
//! own process, so the first load goes through [`snapshot`](snapshot), which reads a file
//! saved by an earlier process.

use crate::data::snapshot;
use std::sync::LazyLock;

const DIST: &str = crate::data::DIST_GAME;

/// Defines a function that borrows the data and, if a second name is given, one that clones
/// it.
macro_rules! cached {
    ($borrow:ident, $ty:ty) => {
        /// One copy for all tests that only read.
        pub fn $borrow() -> &'static $ty {
            static CELL: LazyLock<$ty> = LazyLock::new(|| {
                snapshot::cached(stringify!($borrow), DIST, || <$ty>::load_from(DIST))
            });
            &CELL
        }
    };
    ($borrow:ident, $owned:ident, $ty:ty) => {
        cached!($borrow, $ty);

        /// A copy of its own, for tests that change it or move it into a world.
        pub fn $owned() -> $ty {
            $borrow().clone()
        }
    };
}

cached!(game_data, game_data_owned, crate::data::GameData);
cached!(items, items_owned, crate::data::ItemData);
cached!(skills, skills_owned, crate::data::SkillData);
cached!(npcs, npcs_owned, crate::data::NpcData);
cached!(pets, pets_owned, crate::data::pet_data::PetData);
cached!(skill_trees, skill_trees_owned, crate::data::SkillTreeData);
cached!(
    player_templates,
    player_templates_owned,
    crate::data::PlayerTemplateData
);
cached!(spawns, crate::data::spawn_data::SpawnData);
cached!(karma, crate::data::karma_data::KarmaData);
