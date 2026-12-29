use super::grant_and_notify;
use crate::game_loop::helpers::send_sm_bare_to_player as send_sm;
use crate::game_loop::helpers::send_sm_bare_to_player;
use crate::game_loop::helpers::send_to_player;
use crate::game_loop::npc::npc_template;
use crate::model::components::stats::Vitals;
use crate::model::formulas::magic::spoil_chance_percent;
use crate::model::skill::Skill;
use crate::network::server_packets;
use crate::world::World;

/// Spoil, with the official C4 chance ([`spoil_chance_percent`]). A spoiled monster gets
/// extra loot for Sweeper when it dies. The monster fights back.
///
/// Every Spoil on a living monster is an attack for the quests, even a failed one.
pub(crate) fn apply_spoil(world: &mut World, caster_oid: i32, target_oid: i32, skill: &Skill) {
    let is_attack = try_spoil(world, caster_oid, target_oid, skill);
    if is_attack && let Some(npc_id) = crate::game_loop::npc::npc_id_of(world, target_oid) {
        crate::game_loop::quests::notify_attack_with_damage(
            world,
            caster_oid,
            target_oid,
            npc_id,
            Some(skill.id),
            false,
            0.0,
        );
    }
}

/// Returns whether the target was a living monster.
fn try_spoil(world: &mut World, caster_oid: i32, target_oid: i32, skill: &Skill) -> bool {
    use crate::model::npc::Npc;
    use server_packets::sm_ids;

    let is_monster = crate::game_loop::combat::is_npc_oid(target_oid)
        && npc_template(world, target_oid).is_some_and(|t| t.is_auto_attackable());
    let dead = world
        .objects
        .get_component::<Vitals>(&target_oid)
        .map(|v| v.dead)
        .unwrap_or(true);
    if !is_monster || dead {
        send_sm(world, caster_oid, sm_ids::INVALID_TARGET);
        return false;
    }
    if world
        .objects
        .get_component::<Npc>(&target_oid)
        .map(|n| n.spoiler_object_id != 0)
        .unwrap_or(false)
    {
        send_sm(world, caster_oid, sm_ids::IT_HAS_ALREADY_BEEN_SPOILED);
        return true;
    }
    let monster_level = super::creature_level(world, target_oid);
    let chance_percent = spoil_chance_percent(monster_level, skill.magic_level);
    if world.roll(100) >= chance_percent {
        return true;
    }
    if let Some(npc) = world.objects.get_component_mut::<Npc>(&target_oid) {
        npc.spoiler_object_id = caster_oid;
    }
    send_sm(
        world,
        caster_oid,
        sm_ids::THE_SPOIL_CONDITION_HAS_BEEN_ACTIVATED,
    );
    crate::game_loop::combat::npc_wake_on_attacked(world, target_oid, caster_oid);
    true
}

/// Sweeper: gives out the spoil loot of a corpse.
/// [`resolve_cast_target`](crate::game_loop::skills::cast::resolve_cast_target) has already
/// checked the corpse and who may sweep it.
pub(crate) fn apply_sweeper(world: &mut World, caster_oid: i32, target_oid: i32) {
    use crate::model::components::space::Position;
    use crate::model::npc::Npc;

    if !crate::game_loop::combat::is_npc_oid(target_oid) {
        return;
    }
    // No message here, because the player got it when the cast started.
    let spoiler = world
        .objects
        .get_component::<Npc>(&target_oid)
        .map(|n| n.spoiler_object_id)
        .unwrap_or(0);
    if spoiler == 0
        || (spoiler != caster_oid
            && !crate::game_loop::party::same_party(world, caster_oid, spoiler))
    {
        return;
    }
    // If the sweeper has no room for the loot or cannot carry it, all of it stays on the
    // corpse.
    {
        let pending: Vec<(i32, i64)> = world
            .objects
            .get_component::<Npc>(&target_oid)
            .and_then(|n| n.sweep_items.clone())
            .unwrap_or_default();
        let mut slots = 0i64;
        let mut loot_weight = 0i64;
        for &(item_id, count) in &pending {
            slots +=
                crate::game_loop::stats::weight::slots_needed(world, caster_oid, item_id, count);
            // Each kind of item counts its weight only once, whatever the amount.
            let _ = count;
            loot_weight += world
                .data
                .item_data
                .get(item_id)
                .map_or(0, |t| i64::from(t.weight));
        }
        if !crate::game_loop::stats::weight::validate_capacity(world, caster_oid, slots)
            || !crate::game_loop::stats::weight::validate_weight(world, caster_oid, loot_weight)
        {
            send_sm_bare_to_player(
                world,
                caster_oid,
                server_packets::sm_ids::YOUR_INVENTORY_IS_FULL,
            );
            return;
        }
    }
    // The loot can be taken only once.
    let Some(items) = world
        .objects
        .get_component_mut::<Npc>(&target_oid)
        .and_then(|n| n.sweep_items.take())
    else {
        return;
    };
    let corpse = world
        .objects
        .get_component::<Position>(&target_oid)
        .map(|p| (p.x, p.y))
        .unwrap_or((0, 0));
    for (item_id, count) in items {
        // The loot goes to the sweeper or to a party member, depending on how the party
        // shares its loot. It always goes into the inventory, never to the ground.
        let looter = crate::game_loop::party::spoil_looter(world, caster_oid, corpse);
        grant_and_notify(world, looter, &[(item_id, count, 0)]);
    }
}

/// Sows the seed that was used for the cast. It is used up, also when the sowing
/// fails, but not when somebody else was faster.
pub(crate) fn apply_sow(world: &mut World, caster_oid: i32, target_oid: i32) {
    use crate::model::Player;
    use crate::model::npc::Npc;
    use server_packets::sm_ids;

    let Some(player_level) = world
        .objects
        .get_component::<Player>(&caster_oid)
        .map(|p| p.level)
    else {
        return;
    };
    let Some((seeded, target_level, skill_ids)) = world
        .objects
        .get_component::<Npc>(&target_oid)
        .and_then(|npc| {
            let template = npc.template(world).filter(|t| t.can_be_sown)?;
            let skill_ids: Vec<i32> = template.skill_list.iter().map(|(id, _)| *id).collect();
            Some((npc.seeded, template.level, skill_ids))
        })
    else {
        return;
    };
    if crate::game_loop::helpers::is_dead(world, target_oid) {
        return;
    }
    if seeded {
        send_sm(world, caster_oid, sm_ids::THE_SEED_HAS_BEEN_SOWN);
        return;
    }
    let Some(seed_id) = world
        .objects
        .get_component::<crate::model::components::combat::Casting>(&caster_oid)
        .and_then(|cast| cast.0.item_object_id)
        .and_then(|item_object_id| {
            crate::game_loop::character::inventory::item_id_of(world, caster_oid, item_object_id)
        })
    else {
        return;
    };
    let Some((crop_id, seed_level, alternative)) = world
        .data
        .manor
        .seed_by_id(seed_id)
        .map(|s| (s.crop_id, s.level, s.alternative))
    else {
        return;
    };
    let used_seed = crate::game_loop::items::destroy_item_by_id(world, caster_oid, seed_id, 1);
    if used_seed.is_empty() {
        return;
    }
    crate::game_loop::character::inventory::send_inventory_update(world, caster_oid, used_seed);

    let sown = calc_sow_success(
        seed_level,
        alternative,
        player_level,
        target_level,
        world.roll(100),
    );
    if sown {
        // Only the sower hears the sound, not the party.
        send_to_player(
            world,
            caster_oid,
            server_packets::play_sound(server_packets::quest_sounds::ITEMGET),
        );
        // Some monsters give 2 to 9 times the crop, which their skills 4303-4310 show.
        // High-level monsters give a bonus. `RateDropManor` multiplies everything.
        let mut count: i64 = 1;
        for id in &skill_ids {
            if (4303..=4310).contains(id) {
                count *= (*id - 4301) as i64; // 4303→×2 … 4310→×9
            }
        }
        let diff = target_level - seed_level - 5;
        if diff > 0 {
            count += diff as i64;
        }
        let harvest_count = count * world.cfg.rates.rate_drop_manor as i64;
        if let Some(npc) = world.objects.get_component_mut::<Npc>(&target_oid) {
            npc.seeded = true;
            npc.seeder_object_id = caster_oid;
            npc.harvest_item = Some((crop_id, harvest_count));
        }
    }

    // The whole party learns the result.
    let sm_id = if sown {
        sm_ids::THE_SEED_WAS_SUCCESSFULLY_SOWN
    } else {
        sm_ids::THE_SEED_WAS_NOT_SOWN
    };
    match world
        .objects
        .get_component::<crate::model::components::social::PartyRef>(&caster_oid)
        .map(|p| p.0)
    {
        Some(party_id) => {
            let sm = server_packets::system_message_with(sm_id, &[]);
            crate::game_loop::party::broadcast_to_party(world, party_id, &sm, None);
        }
        None => send_sm(world, caster_oid, sm_id),
    }

    crate::game_loop::npc::ai::set_active_intention(world, target_oid);
}

/// 90 %, or 20 % for an alternative seed. Large level differences lower the
/// chance, but never below 1 %.
pub(crate) fn calc_sow_success(
    seed_level: i32,
    alternative: bool,
    player_level: i32,
    target_level: i32,
    roll: i32,
) -> bool {
    let min = seed_level - 5;
    let max = seed_level + 5;
    let mut basic = if alternative { 20 } else { 90 };
    if target_level < min {
        basic -= 5 * (min - target_level);
    }
    if target_level > max {
        basic -= 5 * (target_level - max);
    }
    let diff = (player_level - target_level).abs();
    if diff > 5 {
        basic -= 5 * (diff - 5);
    }
    roll < basic.max(1)
}

/// Harvesting (2098): takes the crop from a dead monster that was sown.
///
/// As on the official C4 server the sower's party may harvest too, and a failed harvest
/// destroys the crop.
pub(crate) fn apply_harvesting(world: &mut World, caster_oid: i32, target_oid: i32) {
    use crate::model::Player;
    use crate::model::npc::Npc;
    use server_packets::sm_ids;

    let Some(player_level) = world
        .objects
        .get_component::<Player>(&caster_oid)
        .map(|p| p.level)
    else {
        return;
    };
    if !crate::game_loop::combat::is_npc_oid(target_oid) {
        return;
    }
    let dead = world
        .objects
        .get_component::<Vitals>(&target_oid)
        .map(|v| v.dead)
        .unwrap_or(false);
    if !dead {
        return;
    }
    let Some((seeder, seeded, target_level)) = world
        .objects
        .get_component::<Npc>(&target_oid)
        .and_then(|npc| {
            let state = (npc.seeder_object_id, npc.seeded);
            npc.template(world).map(|t| (state.0, state.1, t.level))
        })
    else {
        return;
    };
    if !seeded {
        send_sm(
            world,
            caster_oid,
            sm_ids::THE_HARVEST_FAILED_BECAUSE_THE_SEED_WAS_NOT_SOWN,
        );
        return;
    }
    if caster_oid != seeder && !crate::game_loop::party::same_party(world, caster_oid, seeder) {
        send_sm(world, caster_oid, sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_HARVEST);
        return;
    }
    let is_harvested = calc_harvest_success(player_level, target_level, world.roll(99));
    let crop = world
        .objects
        .get_component_mut::<Npc>(&target_oid)
        .and_then(|npc| npc.harvest_item.take());
    if !is_harvested {
        send_sm(world, caster_oid, sm_ids::THE_HARVEST_HAS_FAILED);
        return;
    }
    if let Some((crop_id, count)) = crop {
        grant_and_notify(world, caster_oid, &[(crop_id, count, 0)]);
        tell_party_about_harvest(world, caster_oid, crop_id, count);
    }
}

fn tell_party_about_harvest(world: &World, harvester_oid: i32, crop_id: i32, count: i64) {
    use server_packets::{SmParam, sm_ids};

    let Some(party_id) = world
        .objects
        .get_component::<crate::model::components::social::PartyRef>(&harvester_oid)
        .map(|p| p.0)
    else {
        return;
    };
    let name = SmParam::Text(crate::game_loop::helpers::player_name_or_empty(
        world,
        harvester_oid,
    ));
    let message = if count == 1 {
        server_packets::system_message_with(
            sm_ids::S1_HARVESTED_S2_S,
            &[name, SmParam::ItemName(crop_id)],
        )
    } else {
        server_packets::system_message_with(
            sm_ids::S1_HARVESTED_S3_S2_S,
            &[name, SmParam::ItemName(crop_id), SmParam::Long(count)],
        )
    };
    crate::game_loop::party::broadcast_to_party(world, party_id, &message, Some(harvester_oid));
}

/// The chance of a harvest is 100 %, minus 5 % for each level of difference beyond 5, but
/// at least 1 %.
pub(crate) fn calc_harvest_success(player_level: i32, target_level: i32, roll: i32) -> bool {
    let diff = (player_level - target_level).abs();
    let mut basic = 100;
    if diff > 5 {
        basic -= (diff - 5) * 5;
    }
    if basic < 1 {
        basic = 1;
    }
    roll < basic
}

/// The corpse of an NPC disappears at once, for example after Sweeper.
pub(crate) fn apply_consume_body(world: &mut World, _caster_oid: i32, target_oid: i32) {
    if !crate::game_loop::combat::is_npc_oid(target_oid) {
        return;
    }
    if world
        .objects
        .get_component::<Vitals>(&target_oid)
        .map(|v| !v.dead)
        .unwrap_or(true)
    {
        return;
    }
    crate::game_loop::npc::handle_npc_decay(world, target_oid);
}
