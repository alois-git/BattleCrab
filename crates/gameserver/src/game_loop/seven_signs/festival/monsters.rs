//! How the monsters of a festival behave. They find their own targets inside
//! the hall, so the ordinary aggressive scan is switched off for them.

use super::{offerings, rooms, run};
use crate::game_loop::combat::death::restart::teleport_player;
use crate::game_loop::combat::pvp::acting_player;
use crate::game_loop::helpers;
use crate::game_loop::npc::{self, ai, minions};
use crate::game_loop::party::command_channel::party_id_of;
use crate::game_loop::servitor;
use crate::game_loop::space::position::pos_of;
use crate::game_loop::space::sight;
use crate::geo::distance::{distance_2d, within_2d, within_2d_xy};
use crate::model::Player;
use crate::model::components::combat::{Casting, Immobilized};
use crate::model::components::skills::Buffs;
use crate::model::components::space::Movement;
use crate::model::festival::{FestivalMonster, MonsterKind, RoomKey};
use crate::model::npc::{AggroList, Npc, NpcAi, NpcIntention};
use crate::world::World;

const CHEST_LIFE_MS: i64 = 120_000;
const ARCHER_REACH: f64 = 500.0;
const CLAN_MATE_RANGE: f64 = 500.0;
const CHEST_MATE_RANGE: f64 = 200.0;
const CHEST_FLIGHT_DISTANCE: f64 = 400.0;
const LIGHT_TROOPS_RANGE: f64 = 800.0;
const PLACE_SWAP_MIN_DISTANCE: f64 = 200.0;
const EVOKED_SPIRIT_COUNT: usize = 2;
const SPELL_DISTANCE: f64 = 100.0;
const EXPLOSION_DISTANCE: f64 = 60.0;
const SWARM_RANGE: f64 = 2000.0;
const BESIDE_THE_WITCH_RANGE: f64 = 200.0;

const FOCUSED_ATTACK_LINES: [&str; 3] = [
    "Everyone, attack %s!",
    "%s will be the first to fall!",
    "All together now! The target is %s!",
];

/// How far a kind of monster looks for targets, and how often.
fn look_range_and_interval_ms(kind: MonsterKind) -> Option<(f64, i64)> {
    match kind {
        MonsterKind::CornerLeader | MonsterKind::CornerArcher => Some((500.0, 5_000)),
        MonsterKind::MiddleArcher | MonsterKind::Supporter => Some((600.0, 3_000)),
        MonsterKind::Heavy | MonsterKind::Light | MonsterKind::EvokedSpirit => Some((600.0, 5_000)),
        MonsterKind::Private | MonsterKind::Chest | MonsterKind::Flame => None,
    }
}

fn is_archer(kind: MonsterKind) -> bool {
    matches!(kind, MonsterKind::CornerArcher | MonsterKind::MiddleArcher)
}

/// Whether this NPC fights in a festival under way.
pub(crate) fn is_festival_monster(world: &World, npc: i32) -> bool {
    world.festival.monsters.contains_key(&npc)
}

pub(super) fn of_room(world: &World, key: RoomKey) -> Vec<i32> {
    let in_room = world
        .festival
        .monsters
        .iter()
        .filter(|(_, m)| m.room == key);
    in_room.map(|(&oid, _)| oid).collect()
}

fn of_kind(world: &World, key: RoomKey, kind: MonsterKind) -> Vec<i32> {
    let monsters = world.festival.monsters.iter();
    monsters
        .filter(|(_, m)| m.room == key && m.kind == kind)
        .map(|(&oid, _)| oid)
        .collect()
}

fn of_corner(world: &World, key: RoomKey, corner: usize, kind: MonsterKind) -> Vec<i32> {
    let mut monsters = of_kind(world, key, kind);
    monsters.retain(|oid| world.festival.monsters[oid].corner == Some(corner));
    monsters
}

pub(crate) fn spawn(
    world: &mut World,
    key: RoomKey,
    npc_id: i32,
    (x, y): (i32, i32),
    kind: MonsterKind,
) -> Option<i32> {
    let floor_z = rooms::room(&world.data.npc_data, key)?.floor_z;
    let heading = world.roll(65536);
    let monster = npc::spawn_unseen_npc_at(world, npc_id, x, y, floor_z, heading)?;
    take_in(world, key, monster, kind);
    Some(monster)
}

fn take_in(world: &mut World, key: RoomKey, monster: i32, kind: MonsterKind) {
    let now = world.now_millis();
    let first_look_ms = look_range_and_interval_ms(kind).map_or(0, |(_, interval)| now + interval);
    let details = FestivalMonster {
        room: key,
        kind,
        slot: None,
        corner: None,
        is_strong: false,
        is_spoiled: false,
        has_called_archers: false,
        next_look_ms: first_look_ms,
        vanishes_at_ms: (kind == MonsterKind::Chest).then_some(now + CHEST_LIFE_MS),
        explodes_at_ms: None,
    };
    world.festival.monsters.insert(monster, details);
    if let Some(ai) = world.objects.get_component_mut::<NpcAi>(&monster) {
        ai.global_aggro = 0;
    }
    if is_archer(kind) {
        world.objects.add_components(&monster, Immobilized);
    }
    if let Some(npc) = world.objects.get_component_mut::<Npc>(&monster) {
        npc.can_return_to_spawn_point =
            matches!(kind, MonsterKind::CornerLeader | MonsterKind::Private);
        npc.core_ai_disabled = matches!(kind, MonsterKind::Chest | MonsterKind::Flame);
    }
    npc::introduce_npc(world, monster);
}

pub(super) fn take_in_escort(world: &mut World, leader: i32, corner: usize) {
    let key = world.festival.monsters[&leader].room;
    for private in minions::live_pack(world, leader) {
        take_in(world, key, private, MonsterKind::Private);
        world
            .festival
            .monsters
            .get_mut(&private)
            .expect("just taken in")
            .corner = Some(corner);
    }
}

/// Removes a monster without a kill.
pub(super) fn vanish(world: &mut World, monster: i32) {
    world.festival.monsters.remove(&monster);
    if world.objects.contains_id(&monster) {
        npc::despawn_npc_by_oid(world, monster);
    }
}

pub(crate) fn on_died(world: &mut World, npc: i32, killer: i32) {
    let Some(monster) = world.festival.monsters.remove(&npc) else {
        return;
    };
    let killer = acting_player(world, killer);
    offerings::give_for_kill(world, npc, &monster, killer);
    let (MonsterKind::CornerLeader, Some(slot), Some(corner)) =
        (monster.kind, monster.slot, monster.corner)
    else {
        return;
    };
    run::schedule_corner_leader_return(world, monster.room, slot);
    for kind in [MonsterKind::Private, MonsterKind::CornerArcher] {
        for companion in of_corner(world, monster.room, corner, kind) {
            if !is_fighting(world, companion) {
                vanish(world, companion);
            }
        }
    }
}

/// Five minutes in, the corners empty. Only leaders who are fighting stay.
pub(super) fn clear_corners(world: &mut World, key: RoomKey) {
    for archer in of_kind(world, key, MonsterKind::CornerArcher) {
        vanish(world, archer);
    }
    for leader in of_kind(world, key, MonsterKind::CornerLeader) {
        if !is_fighting(world, leader) {
            vanish(world, leader);
        }
    }
}

pub(super) fn update_room(world: &mut World, key: RoomKey) {
    for monster in of_room(world, key) {
        update_monster(world, key, monster);
    }
}

fn update_monster(world: &mut World, key: RoomKey, monster: i32) {
    if !world.objects.contains_id(&monster) {
        world.festival.monsters.remove(&monster);
        return;
    }
    let Some(details) = world.festival.monsters.get(&monster).cloned() else {
        return;
    };
    let now = world.now_millis();
    if details.vanishes_at_ms.is_some_and(|due| now >= due)
        || (details.kind == MonsterKind::Private
            && has_lost_its_leader(world, key, &details, monster))
    {
        vanish(world, monster);
        return;
    }
    if details.explodes_at_ms.is_some_and(|due| now >= due) {
        npc::npc_do_die(world, monster, 0);
        return;
    }
    if details.kind == MonsterKind::Flame {
        walk_to_the_witch_and_explode(world, key, monster, &details);
        return;
    }
    if is_archer(details.kind) && details.vanishes_at_ms.is_none() && is_asleep(world, monster) {
        let delay_ms = if details.kind == MonsterKind::CornerArcher {
            3_000
        } else {
            5_000
        };
        details_mut(world, monster).vanishes_at_ms = Some(now + delay_ms);
    }
    if world
        .objects
        .get_component::<Npc>(&monster)
        .is_none_or(|npc| npc.core_ai_disabled)
    {
        return;
    }
    drop_targets_out_of_reach(world, key, monster, details.kind);
    let Some((range, interval_ms)) = look_range_and_interval_ms(details.kind) else {
        return;
    };
    if now >= details.next_look_ms {
        // A corner leader looks around once. Afterwards he waits to be hit.
        let looks_again = details.kind != MonsterKind::CornerLeader;
        details_mut(world, monster).next_look_ms = if looks_again {
            now + interval_ms
        } else {
            i64::MAX
        };
        look_for_a_target(world, key, monster, range);
    }
}

fn details_mut(world: &mut World, monster: i32) -> &mut FestivalMonster {
    world
        .festival
        .monsters
        .get_mut(&monster)
        .expect("the caller found this monster")
}

fn is_fighting(world: &World, monster: i32) -> bool {
    let ai = world.objects.get_component::<NpcAi>(&monster);
    ai.is_some_and(|ai| ai.intention == NpcIntention::Attack)
}

fn has_lost_its_leader(
    world: &World,
    key: RoomKey,
    details: &FestivalMonster,
    private: i32,
) -> bool {
    let leader = world
        .objects
        .get_component::<minions::MinionOf>(&private)
        .map(|m| m.0);
    let leader_is_here = details.corner.is_some_and(|corner| {
        of_corner(world, key, corner, MonsterKind::CornerLeader)
            .iter()
            .any(|&oid| Some(oid) == leader)
    });
    !leader_is_here && !is_fighting(world, private)
}

fn is_asleep(world: &World, monster: i32) -> bool {
    let buffs = world.objects.get_component::<Buffs>(&monster);
    buffs.is_some_and(|buffs| buffs.0.iter().any(|buff| buff.abnormal_type == "SLEEP"))
}

fn target_of(world: &World, monster: i32) -> Option<i32> {
    world
        .objects
        .get_component::<AggroList>(&monster)?
        .most_hated()
}

fn is_in_room(world: &World, creature: i32, key: RoomKey) -> bool {
    rooms::room_around(world, creature) == Some(key)
}

fn drop_targets_out_of_reach(world: &mut World, key: RoomKey, monster: i32, kind: MonsterKind) {
    let Some(aggro) = world.objects.get_component::<AggroList>(&monster) else {
        return;
    };
    let hated: Vec<i32> = aggro.0.keys().copied().collect();
    let out_of_reach: Vec<i32> = hated
        .into_iter()
        .filter(|&target| {
            !is_in_room(world, target, key)
                || (is_archer(kind) && !within_2d(world, monster, target, ARCHER_REACH))
        })
        .collect();
    for target in out_of_reach {
        forget(world, monster, target);
    }
}

fn forget(world: &mut World, monster: i32, target: i32) {
    if let Some(aggro) = world.objects.get_component_mut::<AggroList>(&monster) {
        aggro.0.remove(&target);
    }
    if is_fighting(world, monster) && target_of(world, monster).is_none() {
        ai::stop_npc(world, monster);
        ai::set_active(world, monster);
    }
}

/// Attacks the nearest player, pet or servitor in sight, unless it is already
/// fighting.
fn look_for_a_target(world: &mut World, key: RoomKey, monster: i32, range: f64) {
    if is_fighting(world, monster) {
        return;
    }
    let mut nearest: Option<(f64, i32)> = None;
    for player in super::super::online_players(world) {
        let companions = [
            servitor::servitor_of(world, player),
            servitor::pet_of(world, player),
        ];
        for creature in std::iter::once(player).chain(companions.into_iter().flatten()) {
            let Some(distance) = distance_2d(world, monster, creature) else {
                continue;
            };
            let is_nearer = nearest.is_none_or(|(best, _)| distance < best);
            if distance <= range
                && is_nearer
                && is_in_room(world, creature, key)
                && !helpers::is_dead(world, creature)
                && ai::notices_target(world, monster, creature)
                && sight::can_see(world, monster, creature)
            {
                nearest = Some((distance, creature));
            }
        }
    }
    if let Some((_, target)) = nearest {
        minions::add_hate(world, monster, target, 1.0);
    }
}

pub(super) fn send_idle_troops_to_the_witch(
    world: &mut World,
    key: RoomKey,
    (x, y, z): (i32, i32, i32),
) {
    for monster in of_room(world, key) {
        let is_troop = matches!(
            world.festival.monsters[&monster].kind,
            MonsterKind::Heavy | MonsterKind::Light | MonsterKind::EvokedSpirit
        );
        let ai_is_on = world
            .objects
            .get_component::<Npc>(&monster)
            .is_some_and(|npc| !npc.core_ai_disabled);
        if !is_troop
            || !ai_is_on
            || is_fighting(world, monster)
            || world.objects.has_component::<Movement>(&monster)
            || within_2d_xy(world, monster, x, y, BESIDE_THE_WITCH_RANGE)
            || !within_2d_xy(world, monster, x, y, SWARM_RANGE)
        {
            continue;
        }
        let (to_x, to_y) = (x - 100 + world.roll(201), y - 100 + world.roll(201));
        ai::set_move_to_intention(world, monster, to_x, to_y, z);
    }
}

fn walk_to_the_witch_and_explode(
    world: &mut World,
    key: RoomKey,
    flame: i32,
    details: &FestivalMonster,
) {
    if details.explodes_at_ms.is_some() {
        return;
    }
    let Some((x, y, z)) = rooms::room(&world.data.npc_data, key).map(|room| room.witch) else {
        return;
    };
    if !within_2d_xy(world, flame, x, y, EXPLOSION_DISTANCE) {
        if !world.objects.has_component::<Movement>(&flame) {
            ai::move_npc_to(world, flame, x, y, z);
        }
        return;
    }
    ai::stop_npc(world, flame);
    let Some((skill_id, level)) = named_skill(world, flame, "DDMagic") else {
        return;
    };
    let cast_time_ms = world
        .data
        .skill_data
        .get(skill_id, level)
        .map_or(0, |skill| i64::from(skill.hit_time));
    npc::cast::cast_skill(world, flame, flame, skill_id, level);
    details_mut(world, flame).explodes_at_ms = Some(world.now_millis() + cast_time_ms);
}

/// The party is leaving: the archers and the spell casters let it go.
pub(super) fn stop_ranged_attackers(world: &mut World, key: RoomKey) {
    for monster in of_room(world, key) {
        let details = &world.festival.monsters[&monster];
        if is_archer(details.kind) || is_spell_caster(details) {
            ai::clear_aggro(world, monster);
            ai::set_active(world, monster);
            if let Some(npc) = world.objects.get_component_mut::<Npc>(&monster) {
                npc.core_ai_disabled = true;
            }
        }
    }
}

/// Whether this attacker takes from the value of the kill: a pet, or anybody
/// who does not belong to the party of the hall.
fn is_foreign(world: &World, key: RoomKey, attacker: i32) -> bool {
    let player = acting_player(world, attacker);
    let party = party_id_of(world, player);
    servitor::pet_of(world, player) == Some(attacker)
        || party.is_none()
        || party != world.festival.parties.get(&key).copied()
}

pub(crate) fn on_attacked(world: &mut World, monster: i32, attacker: i32, is_skill: bool) {
    let Some(details) = world.festival.monsters.get(&monster).cloned() else {
        return;
    };
    let key = details.room;
    let is_outside = !is_in_room(world, attacker, key);
    if is_outside || is_foreign(world, key, attacker) {
        details_mut(world, monster).is_spoiled = true;
    }
    if is_outside {
        forget(world, monster, attacker);
        return;
    }
    if helpers::hp_fraction(world, monster).is_none_or(|fraction| fraction <= 0.0) {
        return;
    }
    let is_current_target = target_of(world, monster) == Some(attacker);
    match details.kind {
        MonsterKind::CornerLeader => {
            call_archers_when_weak(world, key, monster, &details);
            if !within_2d(world, monster, attacker, SPELL_DISTANCE) {
                maybe_cast(world, monster, attacker, "DDMagic", 10);
            }
        }
        MonsterKind::Heavy => {
            maybe_focus_attacks(world, key, monster, attacker, 10);
            if is_current_target {
                let chance_percent = if details.is_strong { 40 } else { 3 };
                maybe_cast(world, monster, attacker, "DDMagic", chance_percent);
            }
        }
        MonsterKind::Light => {
            if !maybe_swap_places(world, key, monster, attacker)
                && details.is_strong
                && is_current_target
            {
                let chance_percent = 20;
                maybe_cast(world, monster, attacker, "PhysicalSpecial", chance_percent);
            }
        }
        MonsterKind::Supporter => {
            let chance_percent = if details.is_strong { 20 } else { 3 };
            maybe_cast(world, monster, attacker, "PhysicalSpecial", chance_percent);
        }
        MonsterKind::EvokedSpirit if is_current_target => {
            maybe_cast(world, monster, attacker, "PhysicalSpecial", 25);
        }
        MonsterKind::Chest => frighten_chests(world, key, monster, attacker, is_skill),
        _ => {}
    }
    for heavy in of_kind(world, key, MonsterKind::Heavy) {
        if heavy != monster && within_2d(world, heavy, monster, CLAN_MATE_RANGE) {
            maybe_focus_attacks(world, key, heavy, attacker, 3);
        }
    }
}

/// A stranger's spell spoils every monster that sees it.
pub(crate) fn on_skill_seen(world: &mut World, witness: i32, caster: i32) {
    let Some(key) = world.festival.monsters.get(&witness).map(|m| m.room) else {
        return;
    };
    let player = acting_player(world, caster);
    if world.objects.has_component::<Player>(&player) && is_foreign(world, key, caster) {
        details_mut(world, witness).is_spoiled = true;
    }
}

fn named_skill(world: &World, monster: i32, name: &str) -> Option<(i32, i32)> {
    npc::npc_template(world, monster)?
        .ai_skill_params
        .get(name)
        .copied()
}

fn maybe_cast(world: &mut World, monster: i32, target: i32, name: &str, chance_percent: i32) {
    if world.roll(100) < chance_percent {
        cast(world, monster, target, name);
    }
}

/// Returns whether the monster is casting now.
fn cast(world: &mut World, monster: i32, target: i32, name: &str) -> bool {
    let Some((skill_id, level)) = named_skill(world, monster, name) else {
        return false;
    };
    npc::cast::do_cast(world, monster, Some(target), skill_id, level);
    world.objects.has_component::<Casting>(&monster)
}

fn is_spell_caster(details: &FestivalMonster) -> bool {
    details.kind == MonsterKind::Light && !details.is_strong
}

/// The weak light monsters fight with spells as long as their MP lasts.
/// Returns whether one was cast. The other monsters cast only when hit.
pub(crate) fn cast_instead_of_hitting(world: &mut World, monster: i32, target: i32) -> bool {
    let fights_with_spells = world
        .festival
        .monsters
        .get(&monster)
        .is_some_and(is_spell_caster);
    if !fights_with_spells {
        return false;
    }
    let is_far = !within_2d(world, monster, target, SPELL_DISTANCE);
    let name = if is_far && world.roll(100) < 80 {
        "W_LongRangeDDMagic"
    } else {
        "W_ShortRangeDDMagic"
    };
    cast(world, monster, target, name)
}

/// The first time a corner leader falls below half his health, one or two
/// archers appear in his corner.
fn call_archers_when_weak(world: &mut World, key: RoomKey, leader: i32, details: &FestivalMonster) {
    let is_weak = helpers::hp_fraction(world, leader).is_some_and(|fraction| fraction < 0.5);
    let corners_are_open = run::seconds_since_opening(world, key)
        .is_some_and(|seconds| seconds < run::CORNERS_CLOSE_SECONDS);
    let (Some(corner), Some(room)) = (details.corner, rooms::room(&world.data.npc_data, key))
    else {
        return;
    };
    if details.has_called_archers || !is_weak || !corners_are_open {
        return;
    }
    details_mut(world, leader).has_called_archers = true;
    let archer_count = 1 + world.roll(2) as usize;
    for &place in &room.corner_archers[corner][..archer_count] {
        let archer_id = room.monsters.corner_archer;
        if let Some(archer) = spawn(world, key, archer_id, place, MonsterKind::CornerArcher) {
            details_mut(world, archer).corner = Some(corner);
        }
    }
}

/// A heavy monster names a player, and all light troops near it go for that
/// player.
fn maybe_focus_attacks(
    world: &mut World,
    key: RoomKey,
    heavy: i32,
    attacker: i32,
    chance_percent: i32,
) {
    let now = world.now_millis();
    let may_speak = world
        .festival
        .runs
        .get(&key)
        .is_some_and(|run| now >= run.next_focused_attack_ms);
    if !may_speak
        || !world.objects.has_component::<Player>(&attacker)
        || world.roll(100) >= chance_percent
    {
        return;
    }
    let rest_ms = (90 + i64::from(world.roll(61))) * 1_000;
    run::run_mut(world, key).next_focused_attack_ms = now + rest_ms;
    let line = FOCUSED_ATTACK_LINES[world.roll(FOCUSED_ATTACK_LINES.len() as i32) as usize];
    let name = helpers::player_name_or_empty(world, attacker);
    npc::say::npc_say_text(world, heavy, &line.replace("%s", &name));
    for light in of_kind(world, key, MonsterKind::Light) {
        let ai_is_on = world
            .objects
            .get_component::<Npc>(&light)
            .is_some_and(|npc| !npc.core_ai_disabled);
        if ai_is_on && within_2d(world, heavy, light, LIGHT_TROOPS_RANGE) {
            ai::force_attack_target(world, light, attacker);
        }
    }
}

/// A light monster hit from afar may change places with its attacker, who then
/// finds two spirits beside him.
fn maybe_swap_places(world: &mut World, key: RoomKey, monster: i32, attacker: i32) -> bool {
    let Some(class_id) = helpers::player(world, attacker).map(|player| player.class_id) else {
        return false;
    };
    let is_wizard = world.data.categories.contains("WIZARD_GROUP", class_id);
    let chance_percent = if is_wizard { 25 } else { 5 };
    if within_2d(world, monster, attacker, PLACE_SWAP_MIN_DISTANCE)
        || helpers::is_dead(world, attacker)
        || world.roll(100) >= chance_percent
    {
        return false;
    }
    let (Some(old_place), Some(new_place), Some(room)) = (
        pos_of(world, monster),
        pos_of(world, attacker),
        rooms::room(&world.data.npc_data, key),
    ) else {
        return false;
    };
    ai::stop_npc(world, monster);
    npc::relocate_npc(world, monster, new_place.0, new_place.1, new_place.2, 0);
    teleport_player(world, attacker, old_place.0, old_place.1, old_place.2);
    for _ in 0..EVOKED_SPIRIT_COUNT {
        let place = (
            old_place.0 - 50 + world.roll(101),
            old_place.1 - 50 + world.roll(101),
        );
        let spirit = spawn(
            world,
            key,
            room.monsters.spirit,
            place,
            MonsterKind::EvokedSpirit,
        );
        if let Some(spirit) = spirit {
            ai::force_attack_target(world, spirit, attacker);
        }
    }
    true
}

/// A skill always scares the chest it hits. A normal hit scares it, and the
/// chests around it, three times in ten.
fn frighten_chests(world: &mut World, key: RoomKey, hit: i32, attacker: i32, is_skill: bool) {
    for chest in of_kind(world, key, MonsterKind::Chest) {
        let is_near = chest == hit || within_2d(world, chest, hit, CHEST_MATE_RANGE);
        if is_near && ((is_skill && chest == hit) || world.roll(100) < 30) {
            run_away(world, key, chest, attacker);
        }
    }
}

fn run_away(world: &mut World, key: RoomKey, chest: i32, attacker: i32) {
    let (Some((x, y, z)), Some((from_x, from_y, _)), Some(room)) = (
        pos_of(world, chest),
        pos_of(world, attacker),
        rooms::room(&world.data.npc_data, key),
    ) else {
        return;
    };
    let (dx, dy) = (f64::from(x - from_x), f64::from(y - from_y));
    let distance = dx.hypot(dy).max(1.0);
    let away = (
        x + (dx / distance * CHEST_FLIGHT_DISTANCE) as i32,
        y + (dy / distance * CHEST_FLIGHT_DISTANCE) as i32,
        z,
    );
    let refuge = if rooms::is_inside(key, away) {
        away
    } else {
        room.witch
    };
    ai::set_running(world, chest);
    ai::move_npc_to(world, chest, refuge.0, refuge.1, refuge.2);
}
