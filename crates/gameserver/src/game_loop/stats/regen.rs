//! The recovery of HP, MP and CP.

use crate::data::GameData;
use crate::game_loop::clans::clan_of_or_zero;
use crate::game_loop::helpers::send_to_client;
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::region_cell_of;
use crate::model::Player;
use crate::model::clan_hall::HallFunction;
use crate::model::components::skills::Buffs;
use crate::model::components::stats::{BaseStats, PlayerVitals, StatModifiers, Vitals};
use crate::model::stats::{BaseStat, MoveType, Stat};
use crate::network::server_packets;
use crate::world::World;

/// 3.3 s. The official C4 server regenerates every 3.33 s.
pub(crate) const REGEN_TICK_PERIOD: u64 = 33;

/// Next to the headquarters of his own clan, a player regenerates HP and MP
/// faster (official C4).
const HEADQUARTERS_REGEN_FACTOR: f64 = 1.3;
const HEADQUARTERS_REGEN_RADIUS: f64 = 125.0;

/// Recovers all players online.
pub(crate) fn run_regen_tick(world: &mut World) {
    let targets: Vec<(u32, i32)> = world.in_game_clients().collect();
    let cfg_mult = (
        world.cfg.npc.hp_regen_multiplier,
        world.cfg.npc.mp_regen_multiplier,
        world.cfg.npc.cp_regen_multiplier,
    );
    for (client_id, object_id) in targets {
        // Skip players who are dead or have full HP, MP and CP, because the checks below
        // are slow.
        let skip = world
            .objects
            .get_component::<Vitals>(&object_id)
            .zip(world.objects.get_component::<PlayerVitals>(&object_id))
            .is_none_or(|(v, pv)| {
                v.dead
                    || (v.cur_hp >= v.max_hp as f64
                        && v.cur_mp >= v.max_mp as f64
                        && pv.cur_cp >= pv.max_cp as f64)
            });
        if skip {
            continue;
        }
        let move_type = move_type_of(world, object_id);
        // A player can only be in one of the two, so only one bonus counts.
        let (hall_hp_mult, hall_mp_mult) = clan_hall_regen_mult(world, object_id);
        let (castle_hp_mult, castle_mp_mult) = castle_regen_mult(world, object_id);
        let headquarters_mult = headquarters_regen_mult(world, object_id);
        let (hall_hp_mult, hall_mp_mult) = (
            hall_hp_mult * castle_hp_mult * headquarters_mult,
            hall_mp_mult * castle_mp_mult * headquarters_mult,
        );
        let mother_tree = mother_tree_regen_bonus(world, object_id);
        let Some((player, mut vitals, mut pvitals, base, mods)) =
            world.objects.get_many_mut::<(
                &Player,
                &mut Vitals,
                &mut PlayerVitals,
                &BaseStats,
                &StatModifiers,
            )>(&object_id)
        else {
            continue;
        };
        let Some(updates) = regen_player(
            player,
            &mut vitals,
            &mut pvitals,
            base,
            mods,
            move_type,
            &world.data,
            hall_hp_mult,
            hall_mp_mult,
            mother_tree,
            cfg_mult,
        ) else {
            continue;
        };
        send_to_client(
            world,
            client_id,
            server_packets::status_update(object_id, &updates),
        );
        // Some passive skills only work below a certain HP.
        crate::game_loop::stats::passive_skills::refresh_on_hp_change(world, object_id);
        crate::game_loop::party::notify_party_vitals(world, object_id);
    }
}

/// The HP and MP that a player gets in addition near a mother tree, for example in the
/// Elven Village. `(0, 0)` everywhere else.
pub(crate) fn mother_tree_regen_bonus(world: &World, object_id: i32) -> (f64, f64) {
    let Some(pos) = world
        .objects
        .get_component::<crate::model::components::space::Position>(&object_id)
    else {
        return (0.0, 0.0);
    };
    world
        .data
        .zone_data
        .mother_tree_at(pos.x, pos.y, pos.z)
        .map(|z| (f64::from(z.hp_regen_bonus), f64::from(z.mp_regen_bonus)))
        .unwrap_or((0.0, 0.0))
}

/// How much faster a player recovers in the clan's own hall, if the clan has bought this
/// function.
pub(crate) fn clan_hall_regen_mult(world: &World, object_id: i32) -> (f64, f64) {
    let Some(pos) = world
        .objects
        .get_component::<crate::model::components::space::Position>(&object_id)
    else {
        return (1.0, 1.0);
    };
    let clan_id = clan_of_or_zero(world, object_id);
    if clan_id == 0 {
        return (1.0, 1.0);
    }
    let Some(hall_id) = world.data.zone_data.clan_hall_at(pos.x, pos.y, pos.z) else {
        return (1.0, 1.0);
    };
    // Only your *own* hall boosts your regen.
    if world.clan_halls.get(&hall_id).map(|h| h.owner_id) != Some(clan_id) {
        return (1.0, 1.0);
    }
    let multiplier = |function| {
        let percent =
            crate::game_loop::clans::hall_function::recovery_percent(world, hall_id, function);
        1.0 + f64::from(percent) / 100.0
    };
    (
        multiplier(HallFunction::HpRecovery),
        multiplier(HallFunction::MpRecovery),
    )
}

fn headquarters_regen_mult(world: &World, object_id: i32) -> f64 {
    let clan_id = clan_of_or_zero(world, object_id);
    let position_of = |oid: i32| {
        world
            .objects
            .get_component::<crate::model::components::space::Position>(&oid)
    };
    let Some(player) = position_of(object_id) else {
        return 1.0;
    };
    let is_near = crate::game_loop::siege::headquarters_of_clan(world, clan_id)
        .into_iter()
        .filter_map(position_of)
        .any(|flag| {
            f64::from(flag.x - player.x).hypot(f64::from(flag.y - player.y))
                < HEADQUARTERS_REGEN_RADIUS
        });
    if is_near {
        HEADQUARTERS_REGEN_FACTOR
    } else {
        1.0
    }
}

/// The castle-function regen boost: a clan member standing in their own clan's
/// castle, with the function rented, regenerates `level` percent more. HP level
/// 300 gives ×4 and MP level 40 gives ×1.4.
pub(crate) fn castle_regen_mult(world: &World, object_id: i32) -> (f64, f64) {
    let Some(pos) = world
        .objects
        .get_component::<crate::model::components::space::Position>(&object_id)
    else {
        return (1.0, 1.0);
    };
    let clan_id = clan_of_or_zero(world, object_id);
    if clan_id == 0 {
        return (1.0, 1.0);
    }
    let Some(castle_id) = world.data.zone_data.castle_zone_at(pos.x, pos.y, pos.z) else {
        return (1.0, 1.0);
    };
    // Only the castle of the player's own clan counts.
    if world.clans.get(&clan_id).map(|c| c.castle_id) != Some(castle_id) {
        return (1.0, 1.0);
    }
    let mult = |func_type: i32| {
        crate::game_loop::siege::treasury::castle_function(world, castle_id, func_type)
            .map(|f| 1.0 + f64::from(f.level) / 100.0)
            .unwrap_or(1.0)
    };
    (
        mult(crate::model::castle::FUNC_RESTORE_HP),
        mult(crate::model::castle::FUNC_RESTORE_MP),
    )
}

pub(crate) const STANDING_STILL_REGEN_MULTIPLIER: f64 = 1.1;

/// How fast a player recovers: 1.5 times when sitting, 1.1 times when standing and 0.7
/// times when running. Walking has no bonus.
pub(crate) fn movement_regen_multiplier(move_type: MoveType) -> f64 {
    match move_type {
        MoveType::Sitting => 1.5,
        MoveType::Standing => STANDING_STILL_REGEN_MULTIPLIER,
        MoveType::Running => 0.7,
        MoveType::Walking => 1.0,
    }
}

/// How the player moves now. Sitting comes before everything else.
pub(crate) fn move_type_of(world: &World, object_id: i32) -> MoveType {
    if crate::game_loop::character::sit_stand::is_sitting(world, object_id) {
        return MoveType::Sitting;
    }
    let moving = world
        .objects
        .has_component::<crate::model::components::space::Movement>(&object_id);
    if !moving {
        return MoveType::Standing;
    }
    let running = world
        .objects
        .get_component::<crate::model::components::stats::Speeds>(&object_id)
        .is_some_and(|s| s.running);
    if running {
        MoveType::Running
    } else {
        MoveType::Walking
    }
}

/// Recovers some HP, MP and CP. Returns the values that changed for the `StatusUpdate`, or
/// `None` if nothing did.
#[allow(clippy::too_many_arguments)]
pub(crate) fn regen_player(
    p: &Player,
    vitals: &mut Vitals,
    pvitals: &mut PlayerVitals,
    base: &BaseStats,
    mods: &StatModifiers,
    move_type: MoveType,
    data: &GameData,
    hall_hp_mult: f64,
    hall_mp_mult: f64,
    // The addition of a mother tree. No other bonus multiplies it.
    mother_tree: (f64, f64),
    // `HpRegenMultiplier`, `MpRegenMultiplier` and `CpRegenMultiplier`, where 1.0 means
    // normal.
    cfg_mult: (f64, f64, f64),
) -> Option<Vec<(u8, i32)>> {
    if vitals.dead {
        return None;
    }
    if vitals.cur_hp >= vitals.max_hp as f64
        && vitals.cur_mp >= vitals.max_mp as f64
        && pvitals.cur_cp >= pvitals.max_cp as f64
    {
        return None;
    }
    static DEFAULT_TEMPLATE: std::sync::LazyLock<crate::data::player_template::PlayerTemplate> =
        std::sync::LazyLock::new(Default::default);
    let t = data
        .player_templates
        .get_or_base(p.class_id, p.base_class_id)
        .unwrap_or(&DEFAULT_TEMPLATE);
    let level_mod = (p.level as f64 + 89.0) / 100.0;
    let con_bonus = data.stat_bonus.bonus(BaseStat::Con, base.con);
    let men_bonus = data.stat_bonus.bonus(BaseStat::Men, base.men);

    // The amount is the base value with the bonuses from skills, times the settings, the
    // hall and the movement, plus the mother tree. The base value is at least 1 and comes
    // from the level and CON or MEN.
    let movement = movement_regen_multiplier(move_type);
    let finalize = |stat: Stat, base_value: f64| -> f64 {
        let mul = mods.mul.get(&stat).copied().unwrap_or(1.0);
        let add = mods.add.get(&stat).copied().unwrap_or(0.0);
        (mul * base_value.max(1.0)) + add + mods.move_type_value(stat, move_type)
    };

    let mut updates = Vec::new();
    if vitals.cur_hp < vitals.max_hp as f64 {
        let regen = finalize(
            Stat::RegenerateHpRate,
            t.base_hp_regen(p.level) * level_mod * con_bonus,
        ) * cfg_mult.0
            * hall_hp_mult
            * movement
            + mother_tree.0;
        vitals.cur_hp = (vitals.cur_hp + regen).min(vitals.max_hp as f64);
        updates.push((
            server_packets::status_update_type::CUR_HP,
            vitals.cur_hp as i32,
        ));
    }
    if vitals.cur_mp < vitals.max_mp as f64 {
        let regen = finalize(
            Stat::RegenerateMpRate,
            t.base_mp_regen(p.level) * level_mod * men_bonus,
        ) * cfg_mult.1
            * hall_mp_mult
            * movement
            + mother_tree.1;
        vitals.cur_mp = (vitals.cur_mp + regen).min(vitals.max_mp as f64);
        updates.push((
            server_packets::status_update_type::CUR_MP,
            vitals.cur_mp as i32,
        ));
    }
    if pvitals.cur_cp < pvitals.max_cp as f64 {
        let regen = finalize(
            Stat::RegenerateCpRate,
            t.base_cp_regen(p.level) * level_mod * con_bonus,
        ) * cfg_mult.2
            * movement;
        pvitals.cur_cp = (pvitals.cur_cp + regen).min(pvitals.max_cp as f64);
        updates.push((
            server_packets::status_update_type::CUR_CP,
            pvitals.cur_cp as i32,
        ));
    }
    if updates.is_empty() {
        None
    } else {
        Some(updates)
    }
}

/// Recovers the HP and MP of NPCs, also during a fight.
///
/// The amount is the NPC's own value, times a bonus for the level and one for CON (HP) or
/// MEN (MP), as on the official C4 server. For example, a raid boss of level 80 with
/// bonuses of 1.69 and 1.6 recovers 2.7 times its own value. A pet has its own value for
/// each level.
pub(crate) fn run_npc_regen_tick(world: &mut World) {
    use crate::model::npc::Npc;

    // Collect first: applying regen needs the template (a `world.data` read)
    // while the vitals are borrowed, and the broadcast needs `world` again.
    let mut wounded: Vec<(i32, i32)> = Vec::new();
    world.objects.for_each_mut::<(&Npc, &Vitals)>(|(npc, v)| {
        if !v.dead && (v.cur_hp < v.max_hp as f64 || v.cur_mp < v.max_mp as f64) {
            wounded.push((npc.object_id, npc.npc_id));
        }
    });

    for (oid, npc_id) in wounded {
        let Some(t) = world.data.npc_data.get(npc_id) else {
            continue;
        };
        let is_raid = matches!(t.type_name.as_str(), "RaidBoss" | "GrandBoss");
        let (mut hp_mul, mut mp_mul) = if is_raid {
            (
                world.cfg.npc.raid_hp_regen_multiplier,
                world.cfg.npc.raid_mp_regen_multiplier,
            )
        } else {
            (
                world.cfg.npc.hp_regen_multiplier,
                world.cfg.npc.mp_regen_multiplier,
            )
        };
        // Champions recover HP faster. There is no such setting for MP.
        if world.cfg.champion.enable
            && world
                .objects
                .get_component::<Npc>(&oid)
                .is_some_and(|n| n.champion)
        {
            hp_mul *= world.cfg.champion.hp_regen;
        }
        // A pet uses the value of its level and its own settings.
        let pet_row = world
            .objects
            .get_component::<crate::model::components::summons::PetOf>(&oid)
            .and_then(|p| {
                world
                    .data
                    .pet_data
                    .get(npc_id)
                    .and_then(|pt| pt.levels.get(&p.level))
                    .map(|row| (p.level, row))
            });
        let (level, base_hp_regen, base_mp_regen) = match pet_row {
            Some((level, row)) => {
                let (_, load_factor) = super::weight::pet_load_factors(world, oid);
                hp_mul *= load_factor;
                mp_mul *= load_factor;
                (
                    level,
                    row.regen_hp * world.cfg.npc.pet_hp_regen_multiplier,
                    row.regen_mp * world.cfg.npc.pet_mp_regen_multiplier,
                )
            }
            None => (t.level, t.base_hp_reg, t.base_mp_reg),
        };
        let level_bonus = (f64::from(level) + 89.0) / 100.0;
        let con_bonus = world.data.stat_bonus.bonus(BaseStat::Con, t.base_con);
        let men_bonus = world.data.stat_bonus.bonus(BaseStat::Men, t.base_men);
        let no_buffs = Buffs::default();
        let buffs = world.objects.get_component(&oid).unwrap_or(&no_buffs);
        let mods = crate::model::npc_stats::npc_stat_modifiers(&world.data, t, buffs);
        let regen = |stat: Stat, base: f64| {
            crate::model::stat_finalize::finalize(&mods, stat, (base * level_bonus).max(1.0))
        };
        let hp_regen = regen(Stat::RegenerateHpRate, base_hp_regen * con_bonus) * hp_mul;
        let mp_regen = regen(Stat::RegenerateMpRate, base_mp_regen * men_bonus) * mp_mul;

        // Scoped so the mutable borrow ends before the broadcast reads the
        // store again.
        let (cur_hp, max_hp, changed) = {
            let Some(v) = world.objects.get_component_mut::<Vitals>(&oid) else {
                continue;
            };
            let before_hp = v.cur_hp;
            v.cur_hp = (v.cur_hp + hp_regen).min(v.max_hp as f64);
            v.cur_mp = (v.cur_mp + mp_regen).min(v.max_mp as f64);
            (v.cur_hp as i32, v.max_hp, v.cur_hp != before_hp)
        };

        // Update the HP bar for everyone nearby, but only if the HP changed.
        if changed && let Some(region) = region_cell_of(world, oid) {
            broadcast::broadcast_near_region(
                world,
                region,
                &server_packets::status_update(
                    oid,
                    &[
                        (server_packets::status_update_type::MAX_HP, max_hp),
                        (server_packets::status_update_type::CUR_HP, cur_hp),
                    ],
                ),
            );
        }
    }
}
