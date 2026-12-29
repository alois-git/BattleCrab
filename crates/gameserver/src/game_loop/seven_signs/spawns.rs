//! CT_0 `SevenSigns.spawnSevenSignsNPC`: which `random_spawn` groups are
//! switched on, run at boot and at every period change.
//!
//! During the results and the seal validation, when the winning side holds
//! the Seal of Gnosis, the Blacksmith of Mammon, the orators and preachers
//! appear; when it holds the Seal of Avarice, the Merchant of Mammon, the
//! winner's crests and its raid boss (Lilith for Dawn, Anakim for Dusk).

use crate::game_loop::auto_spawn;
use crate::game_loop::npc::spawn_scripts;
use crate::model::seven_signs::{Cabal, Seal};
use crate::world::World;

pub(crate) const MAMMON_MERCHANT: i32 = 31113;
pub(crate) const MAMMON_BLACKSMITH: i32 = 31126;
pub(crate) const MAMMON_MARKETEER: i32 = 31092;
pub(crate) const PREACHER_OF_DOOM: i32 = 31093;
pub(crate) const ORATOR_OF_REVELATIONS: i32 = 31094;
pub(crate) const CREST_OF_DUSK: i32 = 31170;
pub(crate) const CREST_OF_DAWN: i32 = 31171;
/// Names of their groups in `RaidbossSpawns.xml`.
const LILITH_GROUP: &str = "necropolis_lilith";
const ANAKIM_GROUP: &str = "necropolis_anakim";

/// Runs once both the Seven Signs state and the spawn groups have loaded.
pub(crate) fn update(world: &mut World) {
    if !world.seven_signs.loaded || !world.auto_spawns.loaded {
        return;
    }
    let groups = |world: &World, npc_id| world.auto_spawns.groups_of(npc_id);
    // Java looks the Mammon groups up one by one: the first of each.
    let first = |world: &World, npc_id| {
        groups(world, npc_id)
            .into_iter()
            .take(1)
            .collect::<Vec<_>>()
    };
    let merchant = first(world, MAMMON_MERCHANT);
    let blacksmith = first(world, MAMMON_BLACKSMITH);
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
            &merchant,
            &blacksmith,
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
    // Java switches the marketeers on again even when they are on, which arms
    // a second spawn timer.
    for &index in &marketeers {
        auto_spawn::set_active(world, index, true);
    }
    if gnosis_owner == winner && gnosis_owner != Cabal::None {
        quiet_unless_configured(world, &blacksmith);
        for list in [&blacksmith, &orators, &preachers] {
            switch_on_if_off(world, list);
        }
    } else {
        for list in [&blacksmith, &orators, &preachers] {
            switch(world, list, false);
        }
    }
    if avarice_owner == winner && avarice_owner != Cabal::None {
        quiet_unless_configured(world, &merchant);
        switch_on_if_off(world, &merchant);
        let (crests_on, crests_off) = if winner == Cabal::Dawn {
            (&dawn_crests, &dusk_crests)
        } else {
            (&dusk_crests, &dawn_crests)
        };
        set_necropolis_boss(world, Some(winner));
        switch_on_if_off(world, crests_on);
        switch(world, crests_off, false);
    } else {
        for list in [&merchant, &dawn_crests, &dusk_crests] {
            switch(world, list, false);
        }
        set_necropolis_boss(world, None);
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

/// `AnnounceMammonSpawn` can only silence a Mammon (`setBroadcast(false)`).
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
