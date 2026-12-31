use crate::data::npc_data::NpcTemplate;
use crate::data::spawn_data::{NpcSpawnDef, SpawnGroup, SpawnTemplate, Territory};
use crate::game_loop::combat::death::calculate_rewards;
use crate::game_loop::combat::{pvp, target};
use crate::game_loop::helpers::instance_of;
use crate::game_loop::items::cursed_weapon;
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::{
    maybe_position, region_cell_of, set_position, set_position_heading,
};
use crate::game_loop::space::visibility;
use crate::game_loop::{boss_respawn, grand_boss, quests, servitor, siege};
use crate::model::Player;
use crate::model::components::space::{Movement, RegionCell};
use crate::model::components::stats::Vitals;
use crate::model::formulas::magic::base_magic_crit_per_mille;
use crate::model::npc::{AggroList, Npc, NpcAi};
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::scripts::{antharas, baium};
use crate::world::{World, region_of};
use commons::util::rnd;

pub(crate) mod ai;
pub(crate) mod area;
pub(crate) mod bosses;
pub(crate) mod cast;
pub(crate) mod clan_hall;
pub(crate) mod doorman;
pub(crate) mod doors;
pub(crate) mod minions;
pub(crate) mod ordinary;
pub(crate) mod raid_points;
pub(crate) mod say;
pub(crate) mod shots;
pub(crate) mod spawn_scripts;
pub(crate) mod support_magic;
pub(crate) mod teleporter;
pub mod view;
pub(crate) mod walkers;

/// The first object id for NPCs. It is far above the ids of characters and items, which
/// come from the database.
pub const FIRST_NPC_OBJECT_ID: i32 = 0x4000_0000;
/// A random heading is below this number.
const RANDOM_HEADING_BOUND: i32 = 61794;

/// Computes the stats of an NPC again from its template and its buffs. Does nothing if the
/// NPC is gone.
///
/// The caller chooses `template` and `mods`, because the minion of a raid boss gets the
/// multipliers of a raid.
pub(crate) fn recompute_npc_stats(
    objects: &mut crate::store::EntityStore,
    data: &crate::data::GameData,
    npc_oid: i32,
    template: &crate::data::npc_data::NpcTemplate,
    mods: crate::model::npc_stats::NpcStatMods,
) {
    if let Some((buffs, mut combat, mut speeds, mut vitals)) = objects.get_many_mut::<(
        &crate::model::components::skills::Buffs,
        &mut crate::model::components::stats::CombatStats,
        &mut crate::model::components::stats::Speeds,
        &mut crate::model::components::stats::Vitals,
    )>(&npc_oid)
    {
        crate::model::npc_stats::recompute_npc_stats_from_buffs(
            data,
            template,
            buffs,
            mods,
            &mut combat,
            &mut speeds,
            &mut vitals,
        );
    }
}

/// The stats of an NPC before its passive skills and buffs:
///
/// - P. Atk.: base × STR bonus × level bonus
/// - M. Atk.: base × INT bonus² × level bonus²
/// - P. Def.: base × level bonus. M. Def. is also multiplied by the MEN bonus.
/// - attack speed: base × DEX bonus
/// - casting speed: base × WIT bonus, as on the official C4 server
/// - critical rate: base × DEX bonus × 10. For magic see [`base_magic_crit_per_mille`].
/// - accuracy and evasion: √DEX × 6 + level, with more above level 69
///
/// The template's own accuracy bonus counts. Its evasion (-18 on most raid bosses) is
/// ignored, as in aCis.
pub fn npc_combat_stats(
    t: &NpcTemplate,
    sb: &crate::data::stat_bonus::StatBonus,
) -> crate::model::components::stats::CombatStats {
    use crate::model::stats::BaseStat;
    let level_mod = (t.level as f64 + 89.0) / 100.0;
    let level = t.level as f64;
    let mut accuracy = (t.base_dex as f64).sqrt() * 6.0 + level + t.accuracy_bonus;
    if t.level > 77 {
        accuracy += (t.level - 76) as f64;
    }
    if t.level > 69 {
        accuracy += (t.level - 69) as f64;
    }
    let accuracy = accuracy.round() as i32;
    let mut evasion = (t.base_dex as f64).sqrt() * 6.0 + level;
    if t.level > 69 {
        evasion += (t.level - 69) as f64 + 2.0;
    }
    let evasion = evasion.round() as i32;
    let int_bonus = sb.bonus(BaseStat::Int, t.base_int);
    crate::model::components::stats::CombatStats {
        // No stat falls below 1.
        p_atk: (t.base_p_atk * sb.bonus(BaseStat::Str, t.base_str) * level_mod).max(1.0),
        m_atk: (t.base_m_atk * (int_bonus * int_bonus) * (level_mod * level_mod)).max(1.0),
        p_def: (t.base_p_def * level_mod).max(1.0),
        m_def: (t.base_m_def * sb.bonus(BaseStat::Men, t.base_men) * level_mod).max(1.0),
        p_atk_spd: ((t.base_p_atk_spd as f64 * sb.bonus(BaseStat::Dex, t.base_dex)).round() as i32)
            .max(1),
        m_atk_spd: ((t.base_m_atk_spd as f64 * sb.bonus(BaseStat::Wit, t.base_wit)).round() as i32)
            .max(1),
        crit_hit: t.base_crit_rate * sb.bonus(BaseStat::Dex, t.base_dex) * 10.0,
        m_crit_hit: base_magic_crit_per_mille(sb.bonus(BaseStat::Wit, t.base_wit)),
        evasion,
        accuracy,
        magic_evasion: 0,
        magic_accuracy: 0,
        shots_bonus_add: 0.0,
        atk_range: t.base_atk_range,
        random_dmg: npc_random_damage(t),
    }
}

/// How much the damage of an NPC varies in percent: 0 with a weapon, and `5 + √level`
/// without one.
pub(crate) fn npc_random_damage(t: &NpcTemplate) -> i32 {
    if t.rhand > 0 {
        0
    } else {
        5 + (t.level as f64).sqrt() as i32
    }
}

/// The types of NPC that the spawn files can place. Lines with any other type are skipped.
const SPAWNABLE_TYPES: &[&str] = &[
    "Adventurer",
    "Auctioneer",
    "CastleDoorman",
    "ClanHallDoorman",
    "ClanHallManager",
    "DawnPriest",
    "DuskPriest",
    "DungeonGatekeeper",
    "FestivalGuide",
    "OlympiadManager",
    "SignsPriest",
    "Trainer",
    "Artefact",
    "BroadcastingTower",
    "Chest",
    "CommissionManager",
    "ControllableMob",
    "Doorman",
    "Doppelganger",
    "EffectPoint",
    "EventMonster",
    "FeedableBeast",
    "Fisherman",
    "FlyTerrainObject",
    "Folk",
    "FortCommander",
    "FortDoorman",
    "FortLogistics",
    "FortManager",
    "FriendlyMob",
    "FriendlyNpc",
    "GrandBoss",
    "Guard",
    "Merchant",
    "Monster",
    "PetManager",
    "RaceManager",
    "RaidBoss",
    "SchemeBuffer",
    "SiegeFlag",
    "TamedBeast",
    "Teleporter",
    "TerrainObject",
    "VillageMaster",
    "VillageMasterDElf",
    "VillageMasterDwarf",
    "VillageMasterFighter",
    "VillageMasterMystic",
    "VillageMasterOrc",
    "VillageMasterPriest",
    "Warehouse",
];

/// Places every NPC of the spawn files when the server starts, and returns how many.
pub fn spawn_all(world: &mut World) -> usize {
    // `AltDevNoSpawns` starts a world without NPCs, for development.
    if world.cfg.general.alt_dev_no_spawns {
        tracing::info!("SpawnData: AltDevNoSpawns is set — no NPCs spawned.");
        return 0;
    }
    let mut placed = 0usize;
    let mut skipped = 0usize;
    for spawn_idx in 0..world.data.spawn_data.spawns.len() {
        for group_idx in 0..world.data.spawn_data.spawns[spawn_idx].groups.len() {
            // A group with `spawnByDefault="false"` waits for the script that owns it, for
            // example the monsters that only appear at night.
            if !world.data.spawn_data.spawns[spawn_idx].groups[group_idx].spawn_by_default {
                continue;
            }
            for npc_idx in lines_to_place(world, spawn_idx, group_idx) {
                let (count, ok) = {
                    let template = &world.data.spawn_data.spawns[spawn_idx];
                    let def = &template.groups[group_idx].npcs[npc_idx];
                    (def.count, spawnable(world, def))
                };
                if !ok {
                    skipped += 1;
                    continue;
                }
                // Bosses whose state is stored wait for the database, see
                // `boss_respawn::resolve_boot`.
                if world.data.spawn_data.spawns[spawn_idx].groups[group_idx].npcs[npc_idx].db_save {
                    world
                        .pending_boss_spawns
                        .push((spawn_idx, group_idx, npc_idx));
                    continue;
                }
                for _ in 0..count {
                    if spawn_one(world, spawn_idx, group_idx, npc_idx).is_some() {
                        placed += 1;
                    }
                }
            }
        }
    }
    // Minions are counted separately, so they are added here.
    let escorts = std::mem::take(&mut world.minions_placed);
    let placed = placed + escorts;
    tracing::info!(
        "SpawnData: spawned {placed} NPCs ({escorts} minions, {skipped} spawn lines skipped)."
    );
    placed
}

/// Whether this line of the spawn files can be placed at all.
fn spawnable(world: &World, def: &NpcSpawnDef) -> bool {
    let Some(t) = world.data.npc_data.get(def.npc_id) else {
        return false;
    };
    if matches!(
        t.type_name.as_str(),
        "Servitor" | "Pet" | "Defender" | "Decoy" | "Trap"
    ) {
        return false;
    }
    SPAWNABLE_TYPES.contains(&t.type_name.as_str())
}

/// The lines of a group that are placed together: all of them, or a single random one.
pub(crate) fn lines_to_place(
    world: &World,
    spawn_idx: usize,
    group_idx: usize,
) -> std::ops::Range<usize> {
    let group = &world.data.spawn_data.spawns[spawn_idx].groups[group_idx];
    if group.picks_one_line && !group.npcs.is_empty() {
        let line = rnd::get(group.npcs.len() as i32) as usize;
        line..line + 1
    } else {
        0..group.npcs.len()
    }
}

pub(crate) fn line_to_respawn(
    world: &World,
    spawn_idx: usize,
    group_idx: usize,
    npc_idx: usize,
) -> usize {
    let picks_one_line = world
        .data
        .spawn_data
        .spawns
        .get(spawn_idx)
        .and_then(|template| template.groups.get(group_idx))
        .is_some_and(|group| group.picks_one_line);
    if picks_one_line {
        lines_to_place(world, spawn_idx, group_idx).start
    } else {
        npc_idx
    }
}

/// Places one NPC of a spawn line and returns its object id. A respawned NPC gets a new
/// object id.
pub(crate) fn spawn_one(
    world: &mut World,
    spawn_idx: usize,
    group_idx: usize,
    npc_idx: usize,
) -> Option<i32> {
    let (npc_id, loc, respawn_secs, respawn_random_secs, chase_range) = {
        let template = world.data.spawn_data.spawns.get(spawn_idx)?;
        let def = template.groups.get(group_idx)?.npcs.get(npc_idx)?;
        let loc = resolve_location(
            &mut world.rng.borrow_mut(),
            &world.geo,
            template,
            &template.groups[group_idx],
            def,
        );
        (
            def.npc_id,
            loc,
            def.respawn_secs,
            def.respawn_random_secs,
            def.chase_range,
        )
    };
    let (x, y, z, heading) = loc?;
    // With `EnableRandomMonsterSpawns` the monster appears a little beside its spawn point.
    let (x, y) = randomize_spawn_point(world, npc_id, x, y, z, heading);
    let oid = spawn_npc_entity(
        world,
        npc_id,
        x,
        y,
        z,
        heading,
        respawn_secs,
        respawn_random_secs,
        (spawn_idx, group_idx, npc_idx),
        chase_range,
    )?;
    // A leader brings its minions. Minions are placed with `spawn_npc_at`, so they bring
    // none of their own from here.
    if let Some(npc) = world.objects.get_component_mut::<Npc>(&oid) {
        npc.spawn_template = Some(spawn_idx);
    }
    spawn_scripts::apply_spawn_ai(world, oid, spawn_idx);
    // Some NPCs walk a fixed route.
    walkers::on_npc_spawn(world, oid, npc_id);
    minions::spawn_minions(world, oid);
    announce_boss_spawn(world, oid);
    play_raid_music(world, oid);
    Some(oid)
}

/// A parameter from the spawn files. `None` for an NPC that was placed in another way.
pub(crate) fn spawn_parameter<'a>(world: &'a World, npc_oid: i32, name: &str) -> Option<&'a str> {
    let index = world
        .objects
        .get_component::<Npc>(&npc_oid)?
        .spawn_template?;
    world
        .data
        .spawn_data
        .spawns
        .get(index)?
        .parameters
        .get(name)
        .map(String::as_str)
}

/// Places an NPC that does not come from the spawn files and never respawns. A leader
/// brings the "Privates" of its template. Returns `None` if there is no such NPC.
pub(crate) fn spawn_npc_at(
    world: &mut World,
    npc_id: i32,
    x: i32,
    y: i32,
    z: i32,
    heading: i32,
) -> Option<i32> {
    let oid = spawn_unseen_npc_at(world, npc_id, x, y, z, heading)?;
    introduce_npc(world, oid);
    Some(oid)
}

/// Like [`spawn_npc_at`], but no player sees the NPC yet. It is for callers that first change
/// something that players see, such as the title or the owner. They must call
/// [`introduce_npc`] afterwards.
pub(crate) fn spawn_unseen_npc_at(
    world: &mut World,
    npc_id: i32,
    x: i32,
    y: i32,
    z: i32,
    heading: i32,
) -> Option<i32> {
    let oid = spawn_npc_entity(world, npc_id, x, y, z, heading, 0, 0, (0, 0, 0), 0);
    if let Some(oid) = oid {
        minions::spawn_minions(world, oid);
        announce_boss_spawn(world, oid);
        play_raid_music(world, oid);
    }
    oid
}

/// Like [`spawn_unseen_npc_at`], for a minion. A minion is never announced like a boss, and
/// that must be known before it appears.
pub(crate) fn spawn_unseen_minion_at(
    world: &mut World,
    npc_id: i32,
    x: i32,
    y: i32,
    z: i32,
    heading: i32,
) -> Option<i32> {
    spawn_npc_entity(world, npc_id, x, y, z, heading, 0, 0, (0, 0, 0), 0)
}

/// Rolls whether a new monster becomes a champion (`ChampionFrequency`). Raid bosses, quest
/// monsters, monsters that cannot die and levels outside of the configured range never do.
/// In instances it depends on `ChampionEnableInInstances`.
///
/// The minions of a raid boss are handled in `minions::clear_champion_for_raid_minion`. The
/// roll does not use `World::roll`, so that it does not disturb tests with fixed rolls.
pub(crate) fn roll_champion(cfg: &crate::config::ChampionConfig, t: &NpcTemplate) -> bool {
    if !cfg.enable
        || !t.is_monster()
        || t.is_quest_monster()
        || t.undying
        || t.is_raid()
        || cfg.frequency <= 0
        || t.level < cfg.min_level
        || t.level > cfg.max_level
    {
        return false;
    }
    rnd::get(100) < cfg.frequency
}

/// Creates an NPC in the world. It does not show the NPC to anybody, so the caller must
/// call [`introduce_npc`] if players may be near.
fn spawn_npc_entity(
    world: &mut World,
    npc_id: i32,
    x: i32,
    y: i32,
    mut z: i32,
    heading: i32,
    respawn_secs: i32,
    respawn_random_secs: i32,
    spawn_ref: (usize, usize, usize),
    chase_range: i32,
) -> Option<i32> {
    let t = world.data.npc_data.get(npc_id)?;
    // Monsters stand on the ground of the geodata, unless that is more than 300 units away.
    // Those that fly or swim keep the height of their spawn point.
    if t.is_monster()
        && !t.flying
        && !crate::game_loop::space::position::is_water_point(world, (x, y, z))
    {
        let geo_z = world.geo.get_height(x, y, z);
        if (geo_z - z).abs() < 300 {
            z = geo_z;
        }
    }
    let heading = if heading < 0 {
        rnd::get(RANDOM_HEADING_BOUND)
    } else {
        heading
    };

    // This comes before the stats, because a champion has other ones.
    let champion = roll_champion(&world.cfg.champion, t);

    // The final stats, with the passive skills of the template. An NPC appears with full HP
    // and MP.
    let (combat, speeds, max_hp, max_mp) = crate::model::npc_stats::npc_finalized_stats(
        &world.data,
        t,
        &crate::model::components::skills::Buffs::default(),
        crate::model::npc_stats::NpcStatMods::of(&world.cfg, champion, t.is_raid()),
    );

    // An NPC in a town can wear the crest of the clan that owns the castle, if
    // `ShowCrestWithoutQuest` or the castle itself allows it.
    let crest_clan_id = world
        .data
        .zone_data
        .tax_castle_at(x, y, z)
        .and_then(|castle_id| {
            let castle = world.castle(castle_id)?;
            if !(world.cfg.npc.show_crest_without_quest || castle.show_npc_crest) {
                return None;
            }
            world
                .clans
                .iter()
                .find(|(_, c)| c.castle_id == castle_id)
                .map(|(&id, _)| id)
        })
        .unwrap_or(0);

    let npc = Npc {
        object_id: world.next_npc_object_id,
        npc_id,
        respawn_secs,
        respawn_random_secs,
        spawn_loc: (x, y, z),
        spawn_ref,
        spawn_template: None,
        chase_range,
        can_return_to_spawn_point: true,
        core_ai_disabled: false,
        see_through_silent_move: false,
        script_value: 0,
        vars: std::collections::HashMap::new(),
        title_override: None,
        looks: crate::model::npc::NpcLooks::default(),
        special_drop: false,
        must_reward_exp_sp: true,
        spoiler_object_id: 0,
        decay_at_tick: 0,
        kill_credits: Default::default(),
        crest_clan_id,
        sweep_items: None,
        seeder_object_id: 0,
        seeded: false,
        harvest_item: None,
        team: 0,
        display_effect: 0,
        // The glow of the weapon is chosen once for each NPC.
        enchant_effect: if world.cfg.npc.enable_random_enchant_effect {
            rnd::get_range(4, 21)
        } else {
            t.weapon_enchant
        },
        champion,
        attackable_ai: t.is_monster() || t.is_guard(),
        is_guard: t.is_guard(),
        is_defender: t.type_name == "Defender",
        random_animation: t.random_animation,
        attackable: t.attackable,
    };
    let object_id = npc.object_id;
    let region = region_of(x, y);
    world.next_npc_object_id += 1;
    world.npc_regions.entry(region).or_default().push(object_id);
    world.objects.spawn(
        object_id,
        (
            npc,
            crate::model::components::space::Position { x, y, z, heading },
            RegionCell(region),
            Vitals {
                max_hp: max_hp as i32,
                cur_hp: max_hp,
                max_mp: max_mp as i32,
                cur_mp: max_mp,
                dead: false,
            },
            // NPCs appear walking and start to run when they fight.
            speeds,
            crate::model::components::space::Collision {
                radius: t.collision_radius,
                height: t.collision_height,
            },
            combat,
            crate::model::components::combat::AttackState::default(),
            NpcAi {
                memory: ordinary::newborn_memory(world.tick, t),
                ..NpcAi::default()
            },
            AggroList::default(),
            crate::model::components::skills::Buffs::default(),
        ),
    );
    world.npcs_by_id.entry(npc_id).or_default().push(object_id);
    // Tells the scripts about the new NPC. A script may remove it again.
    quests::notify_spawn(world, object_id, npc_id);
    world.objects.contains_id(&object_id).then_some(object_id)
}

const MAX_SPAWN_POINT_TRIES: usize = 100;

/// How well a random point suits a new NPC, from worst to best.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum SpawnPointQuality {
    InBannedArea,
    WrongHeight,
    AgainstWall,
    Good,
}

/// Where an NPC appears, as `(x, y, z, heading)`: at the place its line names, or at a
/// random point of its area. A heading of -1 stands for a random one.
fn resolve_location(
    rng: &mut rand::rngs::StdRng,
    geo: &crate::geo::GeoEngine,
    template: &SpawnTemplate,
    group: &SpawnGroup,
    def: &NpcSpawnDef,
) -> Option<(i32, i32, i32, i32)> {
    if let Some(loc) = def.loc {
        return Some((loc.x, loc.y, loc.z, loc.heading));
    }
    let territories = if group.territories.is_empty() {
        &template.territories
    } else {
        &group.territories
    };
    if territories.is_empty() {
        return None;
    }
    let territory = &territories[rnd::get(territories.len() as i32) as usize];
    let mut best: Option<(SpawnPointQuality, (i32, i32, i32))> = None;
    for _ in 0..MAX_SPAWN_POINT_TRIES {
        let (x, y) = random_point_2d(rng, territory)?;
        let point = (x, y, geo.get_height(x, y, territory.mid_z()));
        let quality = spawn_point_quality(geo, template, territory, point);
        if best.is_none_or(|(best_quality, _)| quality > best_quality) {
            best = Some((quality, point));
        }
        if quality == SpawnPointQuality::Good {
            break;
        }
    }
    best.map(|(_, (x, y, z))| (x, y, z, -1))
}

/// The ground must lie within the heights of the area, as in aCis. Without this check a
/// monster could appear on another floor, for example inside the rock of Devil's Isle.
fn spawn_point_quality(
    geo: &crate::geo::GeoEngine,
    template: &SpawnTemplate,
    territory: &Territory,
    (x, y, z): (i32, i32, i32),
) -> SpawnPointQuality {
    let is_banned = template
        .banned_territories
        .iter()
        .any(|banned| banned.contains(x, y, z));
    if is_banned {
        SpawnPointQuality::InBannedArea
    } else if !(territory.min_z..=territory.max_z).contains(&z) {
        SpawnPointQuality::WrongHeight
    } else if !has_room_around(geo, (x, y, z)) {
        SpawnPointQuality::AgainstWall
    } else {
        SpawnPointQuality::Good
    }
}

/// Whether an NPC can walk 100 units from here in each of the four directions.
fn has_room_around(geo: &crate::geo::GeoEngine, (x, y, z): (i32, i32, i32)) -> bool {
    const FREE_DISTANCE: i32 = 100;
    [
        (FREE_DISTANCE, 0),
        (-FREE_DISTANCE, 0),
        (0, FREE_DISTANCE),
        (0, -FREE_DISTANCE),
    ]
    .into_iter()
    .all(|(dx, dy)| {
        let (to_x, to_y) = (x + dx, y + dy);
        geo.can_move_to_target(x, y, z, to_x, to_y, geo.get_height(to_x, to_y, z))
    })
}

/// A random point in the territory: points of the surrounding rectangle are tried until one
/// is inside, at most 1000 times.
fn random_point_2d(rng: &mut rand::rngs::StdRng, territory: &Territory) -> Option<(i32, i32)> {
    use rand::RngExt;
    let (min_x, max_x, min_y, max_y) = territory.bounds();
    if min_x > max_x || min_y > max_y {
        return None;
    }
    let mut x = rng.random_range(min_x..=max_x);
    let mut y = rng.random_range(min_y..=max_y);
    let mut tries = 0;
    while !territory.contains_2d(x, y) && tries < 1000 {
        x = rng.random_range(min_x..=max_x);
        y = rng.random_range(min_y..=max_y);
        tries += 1;
    }
    Some((x, y))
}

/// Moves the spawn point of a monster by a random distance of up to `MaxSpawnMobRange`
/// (`RandomSpawns.ini`).
///
/// It does not concern raid bosses, quest monsters, flying monsters, monsters that walk a
/// route, spawns in instances or in water, and the ids in `MobsSpawnNotRandom`. The new
/// point must be reachable and in sight of the old one, or a monster could stand in a wall.
/// Monsters that a script or a GM places stay exactly there.
pub(crate) fn randomize_spawn_point(
    world: &mut World,
    npc_id: i32,
    x: i32,
    y: i32,
    z: i32,
    heading: i32,
) -> (i32, i32) {
    let cfg = &world.cfg.random_spawns;
    if !cfg.enabled || cfg.max_range <= 0 || heading == -1 || cfg.never_random.contains(&npc_id) {
        return (x, y);
    }
    let Some(t) = world.data.npc_data.get(npc_id) else {
        return (x, y);
    };
    if !t.is_monster()
        || t.is_quest_monster()
        || t.undying
        || t.flying
        || t.is_raid()
        || world.data.routes.route_for_npc(npc_id).is_some()
    {
        return (x, y);
    }
    // A monster in water stays where it is, or it could end up on the beach.
    if crate::game_loop::space::position::is_water_point(world, (x, y, z)) {
        return (x, y);
    }
    let range = cfg.max_range;
    let (rx, ry) = (
        x + rnd::get_range(-range, range),
        y + rnd::get_range(-range, range),
    );
    // The new point must be reachable and in sight.
    if world.geo.can_move_to_target(x, y, z, rx, ry, z)
        && world.geo.can_see_target(x, y, z, rx, ry, z)
    {
        (rx, ry)
    } else {
        (x, y)
    }
}

/// Announces a raid boss or grand boss that has appeared to the whole server, in the chat
/// and on the screen (`BossAnnouncements.ini`). Minions are not announced. The name comes
/// from the NPC data, so that a changed title does not matter.
fn announce_boss_spawn(world: &World, object_id: i32) {
    let cfg = &world.cfg.boss_announcements;
    if !cfg.raidboss_spawn && !cfg.grandboss_spawn {
        return;
    }
    let Some(t) = world
        .objects
        .get_component::<Npc>(&object_id)
        .and_then(|n| world.data.npc_data.get(n.npc_id))
    else {
        return;
    };
    let grand = t.type_name == "GrandBoss";
    let (enabled, in_instance_ok) = if grand {
        (cfg.grandboss_spawn, cfg.grandboss_instance)
    } else if t.is_raid() {
        (cfg.raidboss_spawn, cfg.raidboss_instance)
    } else {
        return;
    };
    if !enabled {
        return;
    }
    let in_instance = world
        .objects
        .get_component::<crate::model::components::space::InstanceId>(&object_id)
        .is_some_and(|i| i.0 != 0);
    if in_instance && !in_instance_ok {
        return;
    }
    if t.name.is_empty() {
        return;
    }
    let text = format!("{} has spawned!", t.name);
    let say = server_packets::creature_say(0, crate::enums::ChatType::Announcement, "", &text);
    let screen = server_packets::ex_show_screen_message(&text, 2, 5000);
    world.broadcast_to_all_online(&say);
    world.broadcast_to_all_online(&screen);
}

/// Players this near hear the music of a raid boss who appears.
const RAID_MUSIC_RANGE: f64 = 8000.0;

fn play_raid_music(world: &World, boss_oid: i32) {
    let Some(template) = npc_template(world, boss_oid) else {
        return;
    };
    let (Some(music), Some(pos)) = (
        template.ai_params.get("RaidSpawnMusic"),
        maybe_position(world, boss_oid),
    ) else {
        return;
    };
    let packet = server_packets::play_sound_at(music, boss_oid, pos.x, pos.y, pos.z);
    for player in world.in_game_player_oids() {
        if crate::geo::distance::within_2d(world, boss_oid, player, RAID_MUSIC_RANGE) {
            crate::game_loop::helpers::send_to_player(world, player, packet.clone());
        }
    }
}

/// An NPC dies: rewards are given, everyone nearby sees it, and the body disappears later.
pub(crate) fn npc_do_die(world: &mut World, npc_oid: i32, killer_oid: i32) {
    let (corpse_secs, max_hp) = {
        let Some((npc, mut vitals)) = world
            .objects
            .get_many_mut::<(&mut Npc, &mut Vitals)>(&npc_oid)
        else {
            return;
        };
        if vitals.dead {
            return;
        }
        vitals.dead = true;
        vitals.cur_hp = 0.0;
        let npc_id = npc.npc_id;
        // A corpse that was spoiled or seeded stays longer (`SpoiledCorpseExtendTime`, in
        // seconds), so that the player has time to walk to it.
        let extended = npc.spoiler_object_id != 0 || npc.seeded;
        let max_hp = vitals.max_hp;
        world.objects.remove_component::<Movement>(&npc_oid);
        let mut corpse_secs = world
            .data
            .npc_data
            .get(npc_id)
            .and_then(|t| t.corpse_time)
            .unwrap_or(world.cfg.npc.default_corpse_time);
        if extended {
            corpse_secs += world.cfg.npc.spoiled_corpse_extend_time;
        }
        (corpse_secs, max_hp)
    };
    let Some(region) = region_cell_of(world, npc_oid) else {
        return;
    };
    // Only players in the same instance see the death.
    let instance = instance_of(world, npc_oid);

    // A grand boss needs its respawn planned.
    if let Some(npc) = world.objects.get_component::<Npc>(&npc_oid) {
        let npc_id = npc.npc_id;
        grand_boss::on_grand_boss_killed(world, npc_id);
        if antharas::is_antharas(npc_id) {
            antharas::on_boss_killed(world, npc_oid);
        }
        if npc_id == baium::BAIUM {
            baium::on_boss_killed(world, npc_oid);
        }
    }

    boss_respawn::on_boss_died(world, npc_oid, corpse_secs);

    // A dead pet loses experience, and its owner is warned.
    servitor::pet_do_die(world, npc_oid);
    crate::scripts::sin_eater::on_death(world, npc_oid);
    crate::scripts::servitors::on_killed(world, npc_oid, killer_oid);
    crate::game_loop::seven_signs::festival::monsters::on_died(world, npc_oid, killer_oid);

    // Killing somebody's pet or servitor can also give karma.
    if servitor::owner_of(world, npc_oid).is_some() {
        let killer = pvp::acting_player(world, killer_oid);
        if world.objects.has_component::<crate::model::Player>(&killer) {
            pvp::on_kill_update_pvp_karma(world, killer, npc_oid);
        }
        ai::hit_response::on_summon_killed(world, npc_oid, killer_oid);
    }

    siege::killed_siege_tower(world, npc_oid);
    // Without the flag the attackers of a siege cannot restart there any more.
    siege::killed_siege_flag(world, npc_oid);
    // Two warriors can also kill each other. The scripts only hear about kills of players.
    crate::game_loop::hall_siege::warriors::on_killed(world, npc_oid);

    calculate_rewards(world, npc_oid, killer_oid);

    // The dead monster calls its faction against the killer. This also works for a monster
    // that died from the first hit.
    ai::faction_call_on_kill(world, npc_oid, killer_oid);

    // A monster has a very small chance to drop a cursed weapon.
    cursed_weapon::on_monster_killed(world, npc_oid, killer_oid);

    // The leader of this NPC learns that a minion is gone. If it was a leader itself, its
    // own minions leave.
    minions::on_minion_die(world, npc_oid);
    minions::on_master_die(world, npc_oid);

    // Tells the scripts and quests about the kill. Only the killer is named here.
    {
        let npc_id = npc_id_of(world, npc_oid);
        if let Some(npc_id) = npc_id {
            // The kill of a pet counts for the quests of its owner.
            let quest_killer = pvp::acting_player(world, killer_oid);
            // Whether a pet or servitor made the last hit.
            let is_summon = quest_killer != killer_oid;
            quests::notify_kill(world, quest_killer, npc_oid, npc_id, is_summon);
        }
    }

    // Stops the dead body on all clients. Otherwise a monster killed while running would
    // slide on.
    if let Some(pos) = maybe_position(world, npc_oid) {
        broadcast::broadcast_near_region_in(
            world,
            region,
            instance,
            &server_packets::stop_move(npc_oid, pos.x, pos.y, pos.z, pos.heading),
        );
    }

    // Shows 0 HP in the target window before the monster falls over.
    broadcast::broadcast_near_region_in(
        world,
        region,
        instance,
        &server_packets::status_update(
            npc_oid,
            &[
                (server_packets::status_update_type::MAX_HP, max_hp),
                (server_packets::status_update_type::CUR_HP, 0),
            ],
        ),
    );
    // The client shows that a spoiled body can still be swept.
    let sweepable = world
        .objects
        .get_component::<Npc>(&npc_oid)
        .is_some_and(|n| n.spoiler_object_id != 0);
    broadcast::broadcast_near_region_in(
        world,
        region,
        instance,
        &server_packets::die(
            npc_oid,
            server_packets::DieOptions {
                sweepable,
                ..Default::default()
            },
        ),
    );

    // The body stays selected, because the player may still sweep it. The selection ends
    // when the body disappears.
    let decay_at = world.tick + corpse_secs.max(0) as u64 * 10;
    if let Some(npc) = world.objects.get_component_mut::<Npc>(&npc_oid) {
        npc.decay_at_tick = decay_at;
    }
    world.scheduler.schedule(
        decay_at,
        ScheduledTask::NpcDecay {
            npc_object_id: npc_oid,
        },
    );
}

/// The body disappears, and the respawn is planned.
pub(crate) fn handle_npc_decay(world: &mut World, npc_oid: i32) {
    // The NPC was revived in the meantime, for example with `//res_monster`, so its body
    // does not disappear.
    if world
        .objects
        .get_component::<Vitals>(&npc_oid)
        .is_some_and(|v| !v.dead)
    {
        return;
    }
    // When the body of a pet disappears, the pet is lost for ever. This must happen before
    // the object is removed.
    if world
        .objects
        .has_component::<crate::model::components::summons::PetOf>(&npc_oid)
    {
        servitor::pet_decay(world, npc_oid);
    }
    crate::game_loop::seven_signs::rift::on_monster_decayed(world, npc_oid);
    crate::game_loop::hall_siege::on_npc_decayed(world, npc_oid);

    let Some(region) = region_cell_of(world, npc_oid) else {
        return;
    };
    // Read before the NPC goes, because its components go with it.
    let Some(npc) = world.objects.get_component::<Npc>(&npc_oid).cloned() else {
        return;
    };
    // The position is lost with the object, so it is read first.
    let corpse_pos = maybe_position(world, npc_oid);
    let drawn_boss_delay_secs = world
        .objects
        .get_component::<boss_respawn::DrawnRespawnDelay>(&npc_oid)
        .map(|delay| delay.secs);
    despawn_npc(world, npc_oid, region);
    spawn_scripts::call_reinforcements(world, &npc);
    schedule_respawn(world, &npc, corpse_pos, drawn_boss_delay_secs);
}

/// Removes a living NPC and lets its spawn replace it later, as after a kill.
pub(crate) fn remove_and_respawn(world: &mut World, npc_oid: i32) {
    let Some(npc) = world.objects.get_component::<Npc>(&npc_oid).cloned() else {
        return;
    };
    let pos = maybe_position(world, npc_oid);
    despawn_npc_by_oid(world, npc_oid);
    schedule_respawn(world, &npc, pos, None);
}

/// The NPC returns if its spawn line has a respawn time.
fn schedule_respawn(
    world: &mut World,
    npc: &Npc,
    removed_at: Option<crate::model::components::space::Position>,
    drawn_boss_delay_secs: Option<i32>,
) {
    if npc.respawn_secs <= 0 {
        return;
    }
    if boss_respawn::is_db_saved(world, npc.spawn_ref) {
        if let Some(removed_at) = removed_at {
            boss_respawn::schedule_return(world, npc, removed_at, drawn_boss_delay_secs);
        }
        return;
    }
    let min = (npc.respawn_secs - npc.respawn_random_secs).max(0);
    let max = npc.respawn_secs + npc.respawn_random_secs;
    let delay_secs = if max > min {
        min + world.roll(max - min + 1)
    } else {
        min
    };
    let (spawn_idx, group_idx, npc_idx) = npc.spawn_ref;
    world.scheduler.schedule(
        world.tick + delay_secs as u64 * 10,
        ScheduledTask::NpcRespawn {
            spawn_idx,
            group_idx,
            npc_idx,
        },
    );
}

/// Removes an NPC from the world and from the clients. Everybody who had it as a target
/// loses the target first. Otherwise the client would keep it selected.
pub(crate) fn despawn_npc(world: &mut World, npc_oid: i32, region: (i32, i32)) {
    if !crate::game_loop::helpers::is_dead(world, npc_oid) {
        minions::on_living_leader_removed(world, npc_oid);
    }
    // The instance must be read before the object is gone, so that the right players are
    // told.
    let instance = instance_of(world, npc_oid);
    let npc_id = npc_id_of(world, npc_oid);
    world.objects.despawn(&npc_oid);
    if let Some(npc_id) = npc_id
        && let Some(ids) = world.npcs_by_id.get_mut(&npc_id)
    {
        ids.retain(|&id| id != npc_oid);
    }
    if let Some(ids) = world.npc_regions.get_mut(&region) {
        ids.retain(|&id| id != npc_oid);
    }
    target::release_target_holders(world, npc_oid);
    broadcast::broadcast_near_region_in(
        world,
        region,
        instance,
        &server_packets::delete_object(npc_oid),
    );
}

/// Like [`despawn_npc`], for callers that only have the object id. Does nothing if the NPC
/// is already gone.
pub(crate) fn despawn_npc_by_oid(world: &mut World, npc_oid: i32) {
    if let Some(region) = region_cell_of(world, npc_oid) {
        despawn_npc(world, npc_oid, region);
    }
}

/// Places the NPC of this spawn line again and shows it to the players around.
pub(crate) fn handle_npc_respawn(
    world: &mut World,
    spawn_idx: usize,
    group_idx: usize,
    npc_idx: usize,
) {
    // A monster of the night must not come back during the day, and the other way round.
    if !spawn_scripts::may_group_stand(world, spawn_idx, group_idx) {
        return;
    }
    let npc_idx = line_to_respawn(world, spawn_idx, group_idx, npc_idx);
    let Some(object_id) = spawn_one(world, spawn_idx, group_idx, npc_idx) else {
        return;
    };
    introduce_npc(world, object_id);
}

/// Teleports an NPC, also into another region.
///
/// The clients first lose the NPC as a target, then it is removed and shown again at the
/// new place. Without the first step the ring of the selection stays on the ground at the
/// old place, and without the second the client can show the NPC twice.
pub(crate) fn relocate_npc(world: &mut World, npc_oid: i32, x: i32, y: i32, z: i32, heading: i32) {
    relocate_unseen_npc(world, npc_oid, (x, y, z), heading);
    introduce_npc(world, npc_oid);
}

/// Like [`relocate_npc`], but the caller shows the NPC at the new place.
pub(crate) fn relocate_unseen_npc(
    world: &mut World,
    npc_oid: i32,
    (x, y, z): (i32, i32, i32),
    heading: i32,
) {
    let Some(old_region) = region_cell_of(world, npc_oid) else {
        return;
    };
    // Or the NPC goes on with its walk, away from the old place.
    world
        .objects
        .remove_component::<crate::model::components::space::Movement>(&npc_oid);
    let new_region = region_of(x, y);
    // Nobody keeps the NPC selected, and everyone at the old place sees it disappear.
    target::release_target_holders(world, npc_oid);
    broadcast::broadcast_near_region_in(
        world,
        old_region,
        instance_of(world, npc_oid),
        &server_packets::delete_object(npc_oid),
    );
    set_position_heading(world, npc_oid, (x, y, z), heading);
    if old_region != new_region {
        if let Some(ids) = world.npc_regions.get_mut(&old_region) {
            ids.retain(|&id| id != npc_oid);
        }
        world
            .npc_regions
            .entry(new_region)
            .or_default()
            .push(npc_oid);
        if let Some(r) = world.objects.get_component_mut::<RegionCell>(&npc_oid) {
            r.0 = new_region;
        }
    }
}

/// Moves the NPC for the players around it without taking it out of their view,
/// so they keep it as their target.
pub(crate) fn teleport_in_view(world: &mut World, npc_oid: i32, (x, y, z): (i32, i32, i32)) {
    let Some(heading) = maybe_position(world, npc_oid).map(|position| position.heading) else {
        return;
    };
    broadcast::broadcast_from(
        world,
        npc_oid,
        &server_packets::teleport_to_location(npc_oid, x, y, z, heading),
    );
    world
        .objects
        .remove_component::<crate::model::components::space::Movement>(&npc_oid);
    set_position(world, npc_oid, (x, y, z));
    visibility::update_npc_region(world, npc_oid);
}

pub(crate) fn introduce_npc(world: &mut World, object_id: i32) {
    let Some(v) = crate::model::npc::NpcView::of(&world.objects, object_id) else {
        return;
    };
    let Some(region) = region_cell_of(world, object_id) else {
        return;
    };
    let Some(t) = v.npc.template(world) else {
        return;
    };
    let live = visibility::npc_live_state(world, object_id);
    let pkt = server_packets::npc_info(&v, t, &world.cfg.npc, &world.cfg.champion, &live);
    broadcast::broadcast_near_region_in(world, region, instance_of(world, object_id), &pkt);
}

pub(crate) fn set_npc_title(world: &mut World, npc_oid: i32, name: String) {
    // The summon has its own name as its title.
    if let Some(npc) = world.objects.get_component_mut::<Npc>(&npc_oid) {
        npc.title_override = Some(name);
    }
}

/// The template of an NPC. `None` if the object is gone or not an NPC.
pub(crate) fn npc_template(world: &World, object_id: i32) -> Option<&NpcTemplate> {
    world
        .objects
        .get_component::<Npc>(&object_id)
        .and_then(|n| n.template(world))
}

/// Whether the object is a raid boss or a grand boss. Their minions are not, see
/// [`minions::is_raid_minion`].
pub(crate) fn is_raid_npc(world: &World, object_id: i32) -> bool {
    npc_template(world, object_id).is_some_and(|t| t.is_raid())
}

/// Whether the object is a player or an NPC, and not a door or an item.
pub(crate) fn is_creature(world: &World, object_id: i32) -> bool {
    world.objects.has_component::<Player>(&object_id)
        || world.objects.has_component::<Npc>(&object_id)
}

/// The name of an NPC, or an empty text if it is gone.
pub(crate) fn npc_name_or_empty(world: &World, object_id: i32) -> String {
    npc_template(world, object_id)
        .map(|t| t.name.clone())
        .unwrap_or_default()
}

/// The name that belongs to an NPC id. The NPC does not have to be in the world.
pub(crate) fn npc_template_name(world: &World, npc_id: i32) -> String {
    world
        .data
        .npc_data
        .get(npc_id)
        .map(|t| t.name.clone())
        .unwrap_or_default()
}

pub(crate) fn lvl_of_npc(world: &World, object_id: i32) -> Option<i32> {
    world
        .objects
        .get_component::<Npc>(&object_id)
        .and_then(|n| world.data.npc_data.get(n.npc_id))
        .map(|t| t.level)
}

/// The NPC id (template id) of an object. `None` if it is not an NPC or no longer there.
pub(crate) fn npc_id_of(world: &World, object_id: i32) -> Option<i32> {
    world
        .objects
        .get_component::<Npc>(&object_id)
        .map(|npc| npc.npc_id)
}

/// Whether a script has switched off the AI of this NPC.
pub(crate) fn core_ai_disabled(world: &World, object_id: i32) -> bool {
    world
        .objects
        .get_component::<Npc>(&object_id)
        .is_some_and(|npc| npc.core_ai_disabled)
}

/// Whether the object is a treasure chest.
pub(crate) fn is_chest(world: &World, object_id: i32) -> bool {
    world
        .objects
        .get_component::<Npc>(&object_id)
        .and_then(|n| world.data.npc_data.get(n.npc_id))
        .is_some_and(|tpl| tpl.type_name == "Chest")
}
