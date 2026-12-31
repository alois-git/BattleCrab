use crate::game_loop::admin::refresh_skill_list;
use crate::game_loop::net::broadcast;
use crate::game_loop::{clans, helpers};
use crate::model::components;

use crate::model::Player;

use crate::network::server_packets;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::world::World;

/// The bonus XP for an overhit. It is the excess damage as a share of the monster's maximum
/// HP, at most 25 %, taken from the XP of this attacker. Returns 0 if the attacker did not
/// land the overhit. A kill pays it only once.
pub(crate) fn overhit_bonus(world: &mut World, npc_oid: i32, attacker_oid: i32, exp: f64) -> f64 {
    use crate::model::components::combat::Overhit;
    let Some(oh) = world.objects.get_component::<Overhit>(&npc_oid).copied() else {
        return 0.0;
    };
    if oh.attacker != attacker_oid {
        return 0.0;
    }
    let max_hp = world
        .objects
        .get_component::<components::stats::Vitals>(&npc_oid)
        .map(|v| v.max_hp as f64)
        .unwrap_or(0.0);
    if max_hp <= 0.0 {
        return 0.0;
    }
    world.objects.remove_component::<Overhit>(&npc_oid);
    let percentage = ((oh.damage * 100.0) / max_hp).min(25.0);
    helpers::send_sm_bare_to_player(world, attacker_oid, sm_ids::OVER_HIT);
    (percentage / 100.0) * exp
}

/// Gives a player experience and SP. A pet nearby gets its part of both, and the
/// experience also lowers the karma of a player killer.
pub(crate) fn add_exp_and_sp(world: &mut World, player_oid: i32, exp: f64, sp: f64) {
    let (mut add_exp, mut add_sp) = (exp, sp);

    // The pet's part is taken from what its owner gets.
    let (owner_ratio, pet_exp, pet_sp) =
        crate::game_loop::servitor::split_exp_with_pet(world, player_oid, add_exp, add_sp);
    if pet_exp > 0.0 || pet_sp > 0.0 {
        crate::game_loop::servitor::add_pet_exp(world, player_oid, pet_exp, pet_sp);
    }
    add_exp *= owner_ratio;
    add_sp *= owner_ratio;

    let (exp, sp) = (add_exp.round() as i64, add_sp.round() as i64);

    let max_level = world.data.experience.max_level as i32;
    // A subclass has a lower maximum level than the base class (`MaxSubclassLevel`). The XP
    // stop one point before the level above it.
    let reachable = if world
        .objects
        .get_component::<Player>(&player_oid)
        .is_some_and(|p| p.class_index != 0)
    {
        world
            .cfg
            .character
            .max_subclass_level
            .clamp(1, max_level - 1)
    } else {
        max_level - 1
    };
    let cap = world.data.experience.exp_for_level(reachable + 1) - 1;
    let sp_ceiling = world.cfg.character.sp_ceiling();
    let (old_level, new_exp) = {
        let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) else {
            return;
        };
        p.exp = (p.exp + exp.max(0)).min(cap);
        // The SP stop at `MaxSp`.
        p.sp = p.sp.saturating_add(sp.max(0)).min(sp_ceiling);
        (p.level, p.exp)
    };
    let (sm, params) = if exp <= 0 && sp > 0 {
        (sm_ids::YOU_HAVE_ACQUIRED_S1_SP, vec![SmParam::Long(sp)])
    } else if exp > 0 && sp <= 0 {
        (
            sm_ids::YOU_HAVE_EARNED_S1_EXPERIENCE,
            vec![SmParam::Long(exp)],
        )
    } else {
        (
            sm_ids::YOU_HAVE_EARNED_S1_EXPERIENCE_AND_S2_SP,
            vec![SmParam::Long(add_exp as i64), SmParam::Long(add_sp as i64)],
        )
    };
    if exp > 0 || sp > 0 {
        helpers::send_sm_to_player(world, player_oid, sm, &params);
    }

    // Karma falls with the full amount of XP, even if the level cap lets less of it
    // through.
    reduce_karma_for_exp(world, player_oid, exp);

    let new_level = level_for_exp(world, new_exp, max_level);
    apply_level_change(world, player_oid, old_level, new_level);
}

/// Earning XP lowers karma. This does not work in a PvP zone, nor for the bearer of a
/// cursed weapon, whose karma belongs to the weapon.
fn reduce_karma_for_exp(world: &mut World, player_oid: i32, exp: i64) {
    let Some((karma, level, cursed)) = world
        .objects
        .get_component::<Player>(&player_oid)
        .map(|p| (p.karma, p.level, p.cursed_weapon_equipped_id != 0))
    else {
        return;
    };
    if cursed || karma <= 0 || crate::game_loop::combat::pvp::in_pvp_zone(world, player_oid) {
        return;
    }
    let karma_lost = calculate_karma_lost(world, level, exp as f64);
    if karma_lost <= 0 {
        return;
    }
    let new_karma = (karma - karma_lost).max(0);
    crate::game_loop::combat::pvp::set_karma(world, player_oid, new_karma);
    crate::game_loop::helpers::send_sm_to_player(
        world,
        player_oid,
        crate::network::server_packets::sm_ids::YOUR_KARMA_HAS_BEEN_CHANGED_TO_S1,
        &[crate::network::server_packets::SmParam::Int(new_karma)],
    );
}

/// How much karma an amount of XP takes away: `XP / RateKarmaLost / multiplier of the level
/// / 15`, as on C4.
///
/// The rate undoes the server's XP rate, so high rates do not make it easier to lose karma.
/// A negative amount is the XP lost at a death, where the rate does not count.
pub(crate) fn calculate_karma_lost(world: &World, level: i32, final_exp: f64) -> i32 {
    let Some(mul) = world.data.karma.multiplier(level) else {
        return 0;
    };
    if mul <= 0.0 {
        return 0;
    }
    let scaled = if final_exp > 0.0 {
        (final_exp / world.cfg.rates.rate_karma_lost).abs()
    } else {
        final_exp.abs()
    };
    ((scaled / mul) / 15.0) as i32
}

/// Takes XP and SP from a player, neither below 0. The level falls if there are too few XP
/// left for it.
pub(crate) fn remove_exp_and_sp(world: &mut World, player_oid: i32, exp: i64, sp: i64) {
    let max_level = world.data.experience.max_level as i32;
    let (old_level, new_exp) = {
        let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) else {
            return;
        };
        p.exp = (p.exp - exp.max(0)).max(0);
        p.sp = (p.sp - sp.max(0)).max(0);
        (p.level, p.exp)
    };
    let new_level = level_for_exp(world, new_exp, max_level);
    apply_level_change(world, player_oid, old_level, new_level);
}

/// Gives back `percent` of the XP lost at the last death, and the level if it was lost.
/// Resurrections, clan halls and castles use it. HP, MP and CP stay as they are.
pub(crate) fn restore_lost_exp(world: &mut World, player_oid: i32, percent: f64) {
    let max_level = world.data.experience.max_level as i32;
    let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) else {
        return;
    };
    let restored = (p.lost_exp_on_death as f64 * percent / 100.0).round() as i64;
    p.lost_exp_on_death = 0;
    if restored <= 0 {
        return;
    }
    p.exp += restored;
    let (old_level, new_exp) = (p.level, p.exp);
    let Some((vitals, pvitals)) = helpers::vitals_pair(world, player_oid) else {
        return;
    };
    let new_level = level_for_exp(world, new_exp, max_level).max(old_level);
    apply_level_change(world, player_oid, old_level, new_level);
    // A level gained back refills nothing.
    if let Some((mut v, mut pv)) = world.objects.get_many_mut::<(
        &mut components::stats::Vitals,
        &mut components::stats::PlayerVitals,
    )>(&player_oid)
    {
        v.cur_hp = vitals.cur_hp;
        v.cur_mp = vitals.cur_mp;
        pv.cur_cp = pvitals.cur_cp;
    }
    crate::game_loop::skills::effects::broadcast_vitals(world, player_oid);
    crate::game_loop::character::player_info::broadcast_user_info(world, player_oid);
}

/// Updates the level after a change of XP. If it stays the same, only the XP bar is
/// refreshed.
fn apply_level_change(world: &mut World, player_oid: i32, old_level: i32, new_level: i32) {
    if new_level != old_level {
        set_level(world, player_oid, new_level);
        if new_level > old_level {
            add_reputation_to_clan_for_levels(world, player_oid, new_level);
        }
        return;
    }
    crate::game_loop::character::player_info::send_user_info(world, player_oid);
}

/// The highest level for which this character's clan has already got reputation.
const LAST_PLEDGE_REPUTATION_LEVEL: &str = "LAST_PLEDGE_REPUTATION_LEVEL";

/// A member who gains a level earns reputation for their clan, if the clan is at least
/// level 3. Each level counts only once, so losing and gaining it again earns nothing. All
/// amounts are settings and are 0 by default.
fn add_reputation_to_clan_for_levels(world: &mut World, player_oid: i32, new_level: i32) {
    let Some(clan_id) = clans::clan_of(world, player_oid) else {
        return;
    };
    if world.clans.get(&clan_id).is_none_or(|c| c.level < 3) {
        return;
    }
    let last_paid = helpers::player_var_int(world, player_oid, LAST_PLEDGE_REPUTATION_LEVEL, 0);
    if last_paid >= new_level {
        return;
    }
    let f = &world.cfg.feature;
    // One band lookup per level gained, counting down from the new level.
    let raw: i32 = ((last_paid + 1)..=new_level)
        .map(|level| f.reputation_for_level(level))
        .sum();
    let multiplier = f.level_obtained_reputation_multiplier;
    helpers::set_player_var_int(world, player_oid, LAST_PLEDGE_REPUTATION_LEVEL, new_level);
    if raw == 0 {
        return;
    }
    let reputation = (f64::from(raw) * multiplier).ceil() as i32;
    crate::game_loop::clans::add_clan_reputation(world, clan_id, reputation);
    let msg = server_packets::system_message_with(
        sm_ids::YOUR_CLAN_HAS_ADDED_1S_POINTS_TO_ITS_CLAN_REPUTATION_SCORE,
        &[SmParam::Int(reputation)],
    );
    crate::game_loop::clans::broadcast_to_clan(world, clan_id, &msg);
}

/// The highest level that this amount of XP reaches.
pub(crate) fn level_for_exp(world: &World, exp: i64, max_level: i32) -> i32 {
    let mut level = 1;
    for l in 1..=max_level {
        if exp >= world.data.experience.exp_for_level(l) {
            level = l;
        } else {
            break;
        }
    }
    level
}

/// Limits a level to the highest one that a character can have, one below the end of the XP
/// table.
pub(crate) fn cap_level(world: &World, level: i32) -> i32 {
    let table_max = world.data.experience.max_level as i32;
    if table_max > 1 {
        level.clamp(1, table_max - 1)
    } else {
        // Some tests run without an XP table.
        level.max(1)
    }
}

/// Changes a player's level, up or down: computes the stats again, gives or removes skills,
/// and shows it to everyone nearby.
pub(crate) fn set_level(world: &mut World, player_oid: i32, new_level: i32) {
    let new_level = cap_level(world, new_level);
    let (leveled_up, level_changed) = {
        let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) else {
            return;
        };
        let changes = (new_level > p.level, new_level != p.level);
        p.level = new_level;
        changes
    };
    // The maximum HP, MP and CP depend on the level.
    {
        let data = &world.data;
        let Some((p, mut vitals, mut pvitals, base, mods, inventory, mut speeds, mut combat)) =
            world.objects.get_many_mut::<(
                &mut Player,
                &mut components::stats::Vitals,
                &mut components::stats::PlayerVitals,
                &components::stats::BaseStats,
                &components::stats::StatModifiers,
                &crate::model::inventory::Inventory,
                &mut components::stats::Speeds,
                &mut crate::model::components::stats::CombatStats,
            )>(&player_oid)
        else {
            return;
        };
        let t = data
            .player_templates
            .get_or_base(p.class_id, p.base_class_id)
            .cloned()
            .unwrap_or_default();
        vitals.max_hp = crate::model::max_vitals::calc_max_hp(data, &t, base, p.level, mods) as i32;
        vitals.max_mp =
            crate::model::max_vitals::calc_max_mp(data, &t, base, p.level, Some(inventory), mods)
                as i32;
        pvitals.max_cp =
            crate::model::max_vitals::calc_max_cp(data, &t, base, p.level, mods) as i32;
        if leveled_up {
            // A new level fills up HP, MP and CP.
            vitals.cur_hp = vitals.max_hp as f64;
            vitals.cur_mp = vitals.max_mp as f64;
            pvitals.cur_cp = pvitals.max_cp as f64;
        } else {
            vitals.cur_hp = vitals.cur_hp.min(vitals.max_hp as f64);
            vitals.cur_mp = vitals.cur_mp.min(vitals.max_mp as f64);
            pvitals.cur_cp = pvitals.cur_cp.min(pvitals.max_cp as f64);
        }
        p.recalculate_stats(data, base, mods, inventory, &mut speeds, &mut combat);
    }

    reward_skills(world, player_oid);

    check_player_skills(world, player_oid);

    // The new level can change the grade penalty of the worn gear and the skills it gives.
    if level_changed {
        crate::game_loop::skills::expertise::refresh_expertise_penalty(world, player_oid);
        crate::game_loop::items::item_skills::refresh_item_skills(world, player_oid);
    }

    if leveled_up {
        broadcast::broadcast_including_self(
            world,
            player_oid,
            &server_packets::social_action(player_oid, server_packets::SOCIAL_ACTION_LEVEL_UP),
        );
    }
    let Some((vitals, pvitals)) = helpers::vitals_pair(world, player_oid) else {
        return;
    };
    broadcast::broadcast_including_self(
        world,
        player_oid,
        &server_packets::status_update(
            player_oid,
            &[
                (server_packets::status_update_type::MAX_HP, vitals.max_hp),
                (
                    server_packets::status_update_type::CUR_HP,
                    vitals.cur_hp as i32,
                ),
                (server_packets::status_update_type::MAX_MP, vitals.max_mp),
                (
                    server_packets::status_update_type::CUR_MP,
                    vitals.cur_mp as i32,
                ),
                (server_packets::status_update_type::MAX_CP, pvitals.max_cp),
                (
                    server_packets::status_update_type::CUR_CP,
                    pvitals.cur_cp as i32,
                ),
            ],
        ),
    );
    crate::game_loop::party::notify_party_all(world, player_oid);
    if let Some(client_id) = helpers::client_for_player(world, player_oid)
        && let Some(user_info) =
            crate::game_loop::character::player_info::user_info_packet(world, player_oid)
    {
        if leveled_up {
            helpers::send_sm_bare_to_client(world, client_id, sm_ids::YOUR_LEVEL_HAS_INCREASED);
        }
        helpers::send_to_client(world, client_id, user_info);
        refresh_skill_list(world, player_oid);
    }
    if leveled_up && !world.cfg.character.disable_tutorial {
        crate::game_loop::quests::notify_tutorial_event(world, player_oid, "CE40");
    }
    if level_changed {
        crate::game_loop::quests::notify_level_changed(world, player_oid);
    }
}

/// The skills that the character gets at this level, as `(id, level)`. With
/// `AutoLearnSkills` these are all skills of the class, otherwise only the ones that come
/// by themselves. Skills already known at this level or higher are left out.
pub(crate) fn reward_skill_grants(
    data: &crate::data::GameData,
    cfg: &crate::config::CharacterConfig,
    class_id: i32,
    level: i32,
    known: &std::collections::HashMap<i32, i32>,
    is_gm: bool,
) -> Vec<(i32, i32)> {
    if cfg.auto_learn_skills {
        return data.skill_trees.all_available_skills(
            class_id,
            level,
            known,
            cfg.auto_learn_skills_without_items,
            cfg.auto_learn_divine_inspiration || is_gm,
        );
    }
    let mut granted = Vec::new();
    let mut seen: std::collections::HashMap<i32, i32> = std::collections::HashMap::new();
    for learn in data.skill_trees.auto_get_skills(class_id, level) {
        let cur = seen
            .get(&learn.skill_id)
            .copied()
            .unwrap_or_else(|| known.get(&learn.skill_id).copied().unwrap_or(0));
        if learn.skill_level > cur {
            seen.insert(learn.skill_id, learn.skill_level);
            granted.push((learn.skill_id, learn.skill_level));
        }
    }
    granted
}

/// Gives a player the skills of their level and updates the shortcuts.
pub(crate) fn reward_skills(world: &mut World, player_oid: i32) {
    let (class_id, level, known, is_gm) = {
        let Some(p) = world.objects.get_component::<Player>(&player_oid) else {
            return;
        };
        let skills = world
            .objects
            .get_component::<components::skills::SkillBook>(&player_oid)
            .cloned()
            .unwrap_or_default();
        (p.class_id, p.level, skills.0, p.is_gm(&world.data))
    };
    let granted = reward_skill_grants(
        &world.data,
        &world.cfg.character,
        class_id,
        level,
        &known,
        is_gm,
    );
    // A new level or class can forbid an item that the player wears, even when it brings no
    // skills.
    crate::game_loop::items::check_item_restriction(world, player_oid);
    if granted.is_empty() {
        return;
    }
    if let Some(book) = world
        .objects
        .get_component_mut::<components::skills::SkillBook>(&player_oid)
    {
        for &(id, lvl) in &granted {
            book.0.insert(id, lvl);
        }
    }
    // A new passive skill works at once.
    crate::game_loop::stats::passive_skills::refresh_conditioned_passives(world, player_oid);
    for &(id, lvl) in &granted {
        // Shortcuts to the skill get its new level. Everything is stored at the next save.
        crate::game_loop::client::shortcuts::update_skill_shortcuts(world, player_oid, id, lvl);
    }
    if world.cfg.character.auto_learn_skills
        && let Some(client_id) = helpers::client_for_player(world, player_oid)
    {
        let count = granted
            .iter()
            .map(|&(id, _)| id)
            .collect::<std::collections::HashSet<_>>()
            .len();
        if let Some(shortcuts) = world
            .objects
            .get_component::<crate::model::components::player::Shortcuts>(&player_oid)
        {
            helpers::send_to_client(world, client_id, server_packets::shortcut_init(shortcuts));
        }
        helpers::send_sm_to_client(
            world,
            client_id,
            sm_ids::S1_2,
            &[SmParam::Text(format!(
                "You have learned {count} new skills."
            ))],
        );
    }
}

/// Gives a player every class skill that the level allows, without books. A class master
/// offers this. With `AutoLearnSkills` the player is told how many are new.
pub(crate) fn give_all_available_skills(world: &mut World, player_oid: i32) {
    let Some((class_id, level)) = world
        .objects
        .get_component::<Player>(&player_oid)
        .map(|p| (p.class_id, p.level))
    else {
        return;
    };
    let known = world
        .objects
        .get_component::<components::skills::SkillBook>(&player_oid)
        .map(|book| book.0.clone())
        .unwrap_or_default();
    let granted = world
        .data
        .skill_trees
        .all_available_skills(class_id, level, &known, true, true);
    let new_skill_count = granted
        .iter()
        .filter(|&&(id, _)| !known.contains_key(&id))
        .count();
    if let Some(book) = world
        .objects
        .get_component_mut::<components::skills::SkillBook>(&player_oid)
    {
        book.0.extend(granted.iter().copied());
    }
    crate::game_loop::stats::passive_skills::refresh_conditioned_passives(world, player_oid);
    if !world.cfg.character.auto_learn_skills {
        return;
    }
    for &(id, skill_level) in &granted {
        crate::game_loop::client::shortcuts::update_skill_shortcuts(
            world,
            player_oid,
            id,
            skill_level,
        );
    }
    if new_skill_count > 0
        && let Some(client_id) = helpers::client_for_player(world, player_oid)
    {
        if let Some(shortcuts) = world
            .objects
            .get_component::<crate::model::components::player::Shortcuts>(&player_oid)
        {
            helpers::send_to_client(world, client_id, server_packets::shortcut_init(shortcuts));
        }
        helpers::send_sm_to_client(
            world,
            client_id,
            sm_ids::S1_2,
            &[SmParam::Text(format!(
                "You have learned {new_skill_count} new skills."
            ))],
        );
    }
}

/// Lowers or removes the skills that the character's level no longer allows, and stores the
/// change. Returns the changes as `(skill id, new level)`, where `None` means removed. It
/// does nothing if `DecreaseSkillOnDelevel` is off.
///
/// It runs at the character selection and whenever a level is lost.
pub(crate) fn maybe_skill_remove_on_delevel(
    world: &World,
    char_id: i32,
    class_id: i32,
    level: i32,
    skills: &mut std::collections::HashMap<i32, i32>,
) -> Vec<(i32, Option<i32>)> {
    if !world.cfg.character.decrease_skill_level {
        return Vec::new();
    }
    let changes = world.data.skill_trees.delevel_skill_changes(
        class_id,
        level,
        skills,
        world.cfg.character.strict_delevel_skill_removal,
    );
    let _ = char_id; // memory-first: the changes below persist on the next flush.
    for &(skill_id, action) in &changes {
        match action {
            Some(new_level) => {
                skills.insert(skill_id, new_level);
            }
            None => {
                skills.remove(&skill_id);
            }
        }
    }
    changes
}

/// Lowers or removes the skills of a player who lost a level, and updates the shortcuts and
/// stats.
pub(crate) fn check_player_skills(world: &mut World, player_oid: i32) {
    let (class_id, level, mut known) = {
        let Some(p) = world.objects.get_component::<Player>(&player_oid) else {
            return;
        };
        let skills = world
            .objects
            .get_component::<components::skills::SkillBook>(&player_oid)
            .cloned()
            .unwrap_or_default();
        (p.class_id, p.level, skills.0)
    };
    let changes = maybe_skill_remove_on_delevel(world, player_oid, class_id, level, &mut known);
    if changes.is_empty() {
        return;
    }
    // Saves the remaining skills, then updates the shortcuts.
    if let Some(book) = world
        .objects
        .get_component_mut::<components::skills::SkillBook>(&player_oid)
    {
        book.0 = known;
    }
    for &(skill_id, action) in &changes {
        match action {
            Some(new_level) => crate::game_loop::client::shortcuts::update_skill_shortcuts(
                world, player_oid, skill_id, new_level,
            ),
            None => crate::game_loop::client::shortcuts::remove_skill_shortcuts(
                world, player_oid, skill_id,
            ),
        }
    }
    recompute_passives_after_skill_change(world, player_oid, &changes);
}

/// Computes the bonuses of the passive skills again after skills were lowered or removed.
/// The caller sends the new stats.
fn recompute_passives_after_skill_change(
    world: &mut World,
    player_oid: i32,
    changes: &[(i32, Option<i32>)],
) {
    let removed: Vec<i32> = changes
        .iter()
        .filter_map(|&(id, action)| action.is_none().then_some(id))
        .collect();
    if !removed.is_empty() {
        crate::game_loop::stats::context::with_stat_ctx(world, player_oid, |ctx| {
            for &skill_id in &removed {
                ctx.remove(skill_id);
            }
        });
    }
    crate::game_loop::stats::passive_skills::recompute_conditioned_passives(world, player_oid);
}
