//! The NPCs that appear because of the Seven Signs. This is checked at boot and at every
//! change of the period.
//!
//! After the competition the winning side brings some of them. With the Seal of Gnosis
//! these are the two Blacksmiths of Mammon, the orators and the preachers. With the Seal of
//! Avarice these are the two Merchants of Mammon and the raid boss, Lilith for Dawn and Anakim
//! for Dusk. The crest of the winners stands at the dungeons of the seals they own.
//!
//! The monsters of the catacombs follow the owner of the Seal of Gnosis, those of the
//! necropolises the owner of the Seal of Avarice.

use crate::game_loop::auto_spawn;
use crate::game_loop::npc::spawn_scripts;
use crate::model::auto_spawn::AutoSpawnGroup;
use crate::model::seven_signs::{Cabal, Seal};
use crate::world::World;

pub(crate) const MAMMON_MERCHANT: i32 = 31113;
pub(crate) const MAMMON_BLACKSMITH: i32 = 31126;
pub(crate) const MAMMON_MARKETEER: i32 = 31092;
pub(crate) const PREACHER_OF_DOOM: i32 = 31093;
pub(crate) const ORATOR_OF_REVELATIONS: i32 = 31094;
pub(crate) const CREST_OF_DAWN: i32 = 31170;
pub(crate) const CREST_OF_DUSK: i32 = 31171;
/// The crests at the entrances of the six catacombs. The others are at necropolises.
const CATACOMB_CRESTS: [(i32, i32); 6] = [
    (-22594, 13760),
    (43074, 170560),
    (39872, 144193),
    (74561, 78656),
    (110784, 84800),
    (137278, 79936),
];
/// Names of their groups in `RaidbossSpawns.xml`.
const LILITH_GROUP: &str = "necropolis_lilith";
const ANAKIM_GROUP: &str = "necropolis_anakim";

/// Names of the monster groups in `spawns/Catacombs`. During the competition the monsters of
/// both sides stand there. In the seal validation only those of the owner of the seal do,
/// next to undead and beasts.
const COMPETITION_MONSTERS: &str = "ssq_event";

fn monsters_of_owner(seal: Seal, owner: Cabal) -> &'static str {
    match (seal, owner) {
        (Seal::Gnosis, Cabal::Dawn) => "ssq_seal2_dawn",
        (Seal::Gnosis, Cabal::Dusk) => "ssq_seal2_twilight",
        (Seal::Gnosis, Cabal::None) => "ssq_seal2_none",
        (_, Cabal::Dawn) => "ssq_seal1_dawn",
        (_, Cabal::Dusk) => "ssq_seal1_twilight",
        (_, Cabal::None) => "ssq_seal1_none",
    }
}

/// The dungeons are empty for the quarter of an hour between two periods.
fn wanted_monster_groups(world: &World) -> Vec<&'static str> {
    let state = &world.seven_signs;
    if state.is_competition() {
        return vec![COMPETITION_MONSTERS];
    }
    if !state.is_seal_validation() {
        return Vec::new();
    }
    [Seal::Avarice, Seal::Gnosis]
        .map(|seal| monsters_of_owner(seal, state.seal_owner(seal)))
        .to_vec()
}

/// Exchanges the monsters of the catacombs and necropolises when others belong there.
fn exchange_dungeon_monsters(world: &mut World) {
    let wanted = wanted_monster_groups(world);
    let standing = std::mem::replace(&mut world.seven_signs_monster_groups, wanted.clone());
    for name in standing.iter().filter(|name| !wanted.contains(name)) {
        spawn_scripts::despawn_many_groups_named(world, name);
    }
    for name in wanted.iter().filter(|name| !standing.contains(name)) {
        let placed = spawn_scripts::spawn_group_named(world, name).len();
        tracing::info!("SevenSigns: {placed} monsters of {name} appear in the dungeons.");
    }
}

/// Runs once both the Seven Signs state and the spawn groups have loaded.
pub(crate) fn update(world: &mut World) {
    if !world.seven_signs.loaded || !world.auto_spawns.loaded {
        return;
    }
    exchange_dungeon_monsters(world);
    let groups = |world: &World, npc_id| world.auto_spawns.groups_of(npc_id);
    let merchants = groups(world, MAMMON_MERCHANT);
    let blacksmiths = groups(world, MAMMON_BLACKSMITH);
    let dawn_crests = groups(world, CREST_OF_DAWN);
    let dusk_crests = groups(world, CREST_OF_DUSK);
    let orators = groups(world, ORATOR_OF_REVELATIONS);
    let preachers = groups(world, PREACHER_OF_DOOM);
    // No `random_spawn` row has the marketeer: they are ordinary spawns.
    let marketeers = groups(world, MAMMON_MARKETEER);

    let state = &world.seven_signs;
    let after_competition = state.is_seal_validation() || state.is_results();
    let winner = state.leading_cabal();
    let gnosis_owner = state.seal_owner(Seal::Gnosis);
    let avarice_owner = state.seal_owner(Seal::Avarice);
    if !after_competition {
        for list in [
            &merchants,
            &blacksmiths,
            &dawn_crests,
            &dusk_crests,
            &orators,
            &preachers,
            &marketeers,
        ] {
            switch(world, list, false);
        }
        set_necropolis_boss(world, None);
        return;
    }
    for &index in &marketeers {
        auto_spawn::set_active(world, index, true);
    }
    if gnosis_owner == winner && gnosis_owner != Cabal::None {
        quiet_unless_configured(world, &blacksmiths);
        for list in [&blacksmiths, &orators, &preachers] {
            switch_on_if_off(world, list);
        }
    } else {
        for list in [&blacksmiths, &orators, &preachers] {
            switch(world, list, false);
        }
    }
    if avarice_owner == winner && avarice_owner != Cabal::None {
        quiet_unless_configured(world, &merchants);
        switch_on_if_off(world, &merchants);
        set_necropolis_boss(world, Some(winner));
    } else {
        switch(world, &merchants, false);
        set_necropolis_boss(world, None);
    }
    for (crests, cabal) in [(dawn_crests, Cabal::Dawn), (dusk_crests, Cabal::Dusk)] {
        for index in crests {
            let owner = match seal_of_crest(&world.auto_spawns.groups[index]) {
                Seal::Gnosis => gnosis_owner,
                _ => avarice_owner,
            };
            if cabal == winner && owner == winner {
                switch_on_if_off(world, &[index]);
            } else {
                switch(world, &[index], false);
            }
        }
    }
}

fn seal_of_crest(crest: &AutoSpawnGroup) -> Seal {
    let is_at_catacomb = crest
        .locations
        .iter()
        .any(|&(x, y, _, _)| CATACOMB_CRESTS.contains(&(x, y)));
    if is_at_catacomb {
        Seal::Gnosis
    } else {
        Seal::Avarice
    }
}

/// Lilith waits for the winners when Dawn owns the Seal of Avarice, Anakim when
/// Dusk does. A killed one returns after 12 to 60 hours like other raid bosses,
/// also in a later period.
fn set_necropolis_boss(world: &mut World, avarice_owner: Option<Cabal>) {
    for (group, cabal) in [(LILITH_GROUP, Cabal::Dawn), (ANAKIM_GROUP, Cabal::Dusk)] {
        if avarice_owner == Some(cabal) {
            spawn_scripts::spawn_group_named(world, group);
        } else {
            spawn_scripts::despawn_group_named(world, group);
        }
    }
}

/// Without `AnnounceMammonSpawn` the Mammon NPCs appear without a message.
fn quiet_unless_configured(world: &mut World, groups: &[usize]) {
    if world.cfg.npc.announce_mammon_spawn {
        return;
    }
    for &index in groups {
        world.auto_spawns.groups[index].announce = false;
    }
}

fn switch(world: &mut World, groups: &[usize], active: bool) {
    for &index in groups {
        auto_spawn::set_active(world, index, active);
    }
}

fn switch_on_if_off(world: &mut World, groups: &[usize]) {
    for &index in groups {
        if !auto_spawn::is_active(world, index) {
            auto_spawn::set_active(world, index, true);
        }
    }
}
