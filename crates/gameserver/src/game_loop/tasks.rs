//! The `ScheduledTask` dispatch table: route every timer due this tick to its
//! owning module — the timer face of `dispatch.rs`'s packet routing.

use super::activities::fishing;
use super::activities::lottery;
use super::activities::monster_race;
use super::admin;
use super::character::pc_cafe;
use super::character::player_info;
use super::character::reco;
use super::character::sit_stand;
use super::clans;
use super::combat;
use super::commerce::crafting;
use super::commerce::shop;
use super::events;
use super::items::cursed_weapon;
use super::manor;
use super::moderation::punishment;
use super::npc;
use super::olympiad;
use super::party;
use super::quests;
use super::servitor;
use super::servitor::tamed_beast;
use super::siege;
use super::siege::treasury;
use super::skills;
use super::skills::cubic;
use super::skills::effect_point;
use super::space::boats;
use super::space::instances;
use super::space::water;
use super::upkeep::daily_tasks;
use super::upkeep::restart;
use crate::game_loop::combat::duel;
use crate::game_loop::items::ground_items;
use crate::game_loop::items::item_mana;
use crate::game_loop::npc::area;
use crate::game_loop::npc::bosses::boss_respawn;
use crate::game_loop::npc::bosses::grand_boss;
use crate::game_loop::npc::doors;
use crate::game_loop::npc::minions;
use crate::scheduler::ScheduledTask;
use crate::world::World;
use npc::ai;
use skills::abnormal;
use skills::cast::handle_cast_end;
use skills::cast::handle_skill_finish;
use skills::cast::handle_skill_launch;
use skills::effects::handle_buff_expire;
/// Dispatch every `Scheduler`-due task for this tick. Split from
/// `World::drain_due_tasks` because task handlers need to send packets to
/// `world.clients` — the same reason packet dispatch lives here too.
pub(crate) fn apply_due_tasks(world: &mut World) {
    for task in world.drain_due_tasks() {
        match task {
            ScheduledTask::Noop { .. } => {}
            ScheduledTask::ArrivedRevalidate { object_id } => {
                crate::game_loop::combat::arrived_revalidate(world, object_id);
            }
            ScheduledTask::ServerShutdownTick => {
                admin::server_shutdown_tick(world);
            }
            ScheduledTask::ServerRestartSchedule => {
                restart::handle_server_restart_schedule(world);
            }
            ScheduledTask::DebugDoorTick { object_id } => {
                admin::debug_draw::door_tick(world, object_id);
            }
            ScheduledTask::DebugGeoTick { object_id } => {
                admin::debug_draw::geo_tick(world, object_id);
            }
            ScheduledTask::DebugMoveTick { object_id } => {
                admin::debug_draw::move_tick(world, object_id);
            }
            ScheduledTask::SkillLaunch {
                player_object_id,
                cast_seq,
            } => {
                handle_skill_launch(world, player_object_id, cast_seq);
            }
            ScheduledTask::SkillFinish {
                player_object_id,
                cast_seq,
            } => {
                handle_skill_finish(world, player_object_id, cast_seq);
            }
            ScheduledTask::CastEnd {
                player_object_id,
                cast_seq,
            } => {
                handle_cast_end(world, player_object_id, cast_seq);
            }
            ScheduledTask::ChannelingTick {
                player_object_id,
                cast_seq,
            } => {
                skills::cast::handle_channeling_tick(world, player_object_id, cast_seq);
            }
            ScheduledTask::EffectPointCast { npc_oid } => {
                effect_point::handle_effect_point_cast(world, npc_oid);
            }
            ScheduledTask::EffectPointDespawn { npc_oid } => {
                effect_point::handle_effect_point_despawn(world, npc_oid);
            }
            ScheduledTask::RefreshVisuals { object_id } => {
                abnormal::refresh_visuals(world, object_id);
            }
            ScheduledTask::BuffExpire {
                player_object_id,
                skill_id,
            } => {
                // A re-cast/refresh pushes a fresh instance with a later expiry
                // and its own `BuffExpire`; only fire when the *current* buff has
                // actually elapsed, so a stale task can't drop the refreshed buff.
                let now = world.tick;
                let elapsed = world
                    .objects
                    .get_component::<crate::model::components::skills::Buffs>(&player_object_id)
                    .and_then(|b| b.0.iter().find(|b| b.skill_id == skill_id))
                    .is_some_and(|b| b.expires_at_tick <= now);
                if elapsed {
                    handle_buff_expire(world, player_object_id, skill_id);
                }
            }
            ScheduledTask::ItemManaTick {
                player_object_id,
                item_object_id,
            } => {
                item_mana::on_mana_tick(world, player_object_id, item_object_id);
            }
            ScheduledTask::ServitorLifeTick { servitor_oid } => {
                servitor::handle_life_tick(world, servitor_oid);
            }
            ScheduledTask::SiegeWyvernDismount { object_id } => {
                crate::game_loop::admin::mounts::handle_siege_wyvern_dismount(world, object_id);
            }
            ScheduledTask::DismountWaterUserInfo { object_id } => {
                // `if (isInWater()) broadcastUserInfo()` — the drowning task is
                // Java's predicate here, so a rider who landed on the bank
                // (or `AllowWater = False`) gets nothing, as in Java.
                if water::is_drowning_task_active(world, object_id) {
                    player_info::broadcast_user_info(world, object_id);
                }
            }
            ScheduledTask::GrandBossRespawn { boss_id } => {
                grand_boss::handle_respawn_timer(world, boss_id);
            }
            ScheduledTask::TomaRelocate => area::relocate_toma(world),
            ScheduledTask::AuthDeadline { client_id } => {
                crate::game_loop::net::auth_guard::on_deadline(world, client_id);
            }
            ScheduledTask::SinEaterTalk { owner } => {
                crate::scripts::sin_eater::handle_chatter(world, owner);
            }
            ScheduledTask::GuardRandomWalk { npc_oid } => {
                area::handle_guard_random_walk(world, npc_oid);
            }
            ScheduledTask::CastleMassTeleport { npc_oid } => {
                area::handle_castle_mass_teleport(world, npc_oid);
            }
            ScheduledTask::DayNightCheck { was_night } => {
                area::handle_day_night_check(world, was_night);
            }
            ScheduledTask::EilhalderDespawnRetry => {
                area::handle_eilhalder_despawn_retry(world);
            }
            ScheduledTask::FogRefresh => area::handle_fog_refresh(world),
            ScheduledTask::TamedBeastMeal { beast_oid } => {
                tamed_beast::handle_meal(world, beast_oid);
            }
            ScheduledTask::TamedBeastBuff { beast_oid } => {
                tamed_beast::handle_buff(world, beast_oid);
            }
            ScheduledTask::TamedBeastFollow { beast_oid } => {
                tamed_beast::handle_follow(world, beast_oid);
            }
            ScheduledTask::BroadcastCharInfo { object_id } => {
                player_info::broadcast_char_info_now(world, object_id);
            }
            ScheduledTask::SkillsReenable { object_id } => {
                world
                    .objects
                    .remove_component::<crate::model::components::combat::SkillsDisabled>(
                        &object_id,
                    );
            }
            ScheduledTask::MadCowPolymorph {
                cow_oid,
                feeder_oid,
            } => {
                crate::scripts::feedable_beasts::handle_mad_cow_polymorph(
                    world, cow_oid, feeder_oid,
                );
            }
            ScheduledTask::SprigantTrap { npc_oid } => {
                crate::scripts::primeval_isle::handle_sprigant_trap(world, npc_oid);
            }
            ScheduledTask::TyrannosaurusGhostDespawn { npc_oid } => {
                crate::scripts::primeval_isle::handle_ghost_despawn(world, npc_oid);
            }
            ScheduledTask::BuyListRestock { list_id, item_id } => {
                shop::handle_restock(world, list_id, item_id);
            }
            ScheduledTask::RemoveWornPreview { player_oid } => {
                shop::handle_remove_worn_preview(world, player_oid);
            }
            ScheduledTask::ClanHallAuctionEnd => {
                clans::hall_auction::handle_auction_end(world);
            }
            ScheduledTask::ClanHallLeaseCheck { hall_id } => {
                clans::hall_auction::handle_lease_check(world, hall_id);
            }
            ScheduledTask::ClanHallFunctionExpire { hall_id, func_id } => {
                clans::hall_function::handle_function_expiry(world, hall_id, func_id);
            }
            ScheduledTask::StoreGrandBosses => grand_boss::handle_store(world),
            ScheduledTask::RaidBossHomeCheck => {
                crate::game_loop::safe_spots::handle_home_check(world);
            }
            ScheduledTask::DespawnNpc { npc_oid } => {
                npc::despawn_npc_by_oid(world, npc_oid);
            }
            ScheduledTask::BoatEngine { boat_object_id } => {
                boats::execute_station(world, boat_object_id);
            }
            ScheduledTask::BoatMove { boat_object_id } => {
                boats::handle_move(world, boat_object_id);
            }
            ScheduledTask::OlympiadCompStart => olympiad::handle_comp_start(world),
            ScheduledTask::OlympiadCompEnd => olympiad::handle_comp_end(world),
            ScheduledTask::OlympiadRegistrationEnd => olympiad::handle_registration_end(world),
            ScheduledTask::OlympiadWeeklyChange => olympiad::handle_weekly_change(world),
            ScheduledTask::OlympiadGameManager => olympiad::handle_game_manager(world),
            ScheduledTask::OlympiadCountdown { arena, step } => {
                olympiad::handle_countdown(world, arena, step)
            }
            ScheduledTask::OlympiadMatchTick { arena } => olympiad::handle_match_tick(world, arena),
            ScheduledTask::OlympiadEnd => olympiad::handle_olympiad_end(world),
            ScheduledTask::OlympiadValidationEnd => olympiad::handle_validation_end(world),
            ScheduledTask::InstanceEjectDead { player_object_id } => {
                instances::handle_eject_dead(world, player_object_id);
            }
            ScheduledTask::InstanceEmptyCheck { instance_id } => {
                instances::handle_empty_check(world, instance_id)
            }
            ScheduledTask::FishingLookForFish {
                player_object_id,
                seq,
            } => fishing::handle_look_for_fish(world, player_object_id, seq),
            ScheduledTask::FishingCombatTick {
                player_object_id,
                seq,
            } => fishing::combat::handle_combat_tick(world, player_object_id, seq),
            ScheduledTask::FishingChampionshipFinish { seq } => {
                fishing::championship::handle_finish(world, seq)
            }
            ScheduledTask::RaidPointsReset => {
                crate::game_loop::npc::raid_points::handle_reset(world)
            }
            ScheduledTask::CubicTimer {
                owner_oid,
                cubic_oid,
            } => {
                cubic::handle_cubic_timer(world, owner_oid, cubic_oid);
            }
            ScheduledTask::MountFeedTick { player_oid } => {
                admin::mounts::handle_mount_feed_tick(world, player_oid);
            }
            ScheduledTask::PetFeedTick { pet_oid } => {
                servitor::handle_feed_tick(world, pet_oid);
            }
            ScheduledTask::BabyPetHealTick { pet_oid } => {
                crate::scripts::baby_pets::handle_heal_tick(world, pet_oid);
            }
            ScheduledTask::DamOverTimeTick {
                caster,
                target,
                skill_id,
                skill_level,
                buff_instance_id,
            } => {
                skills::effects::handle_dam_over_time_tick(
                    world,
                    caster,
                    target,
                    skill_id,
                    skill_level,
                    buff_instance_id,
                );
            }
            ScheduledTask::AttackHit {
                attacker,
                target,
                damage,
                miss,
                crit,
                swing_seq,
            } => {
                combat::handle_attack_hit(world, attacker, target, damage, miss, crit, swing_seq);
            }
            ScheduledTask::ResetCharges { player_oid, seq } => {
                skills::effects::reset_charges(world, player_oid, seq);
            }
            ScheduledTask::NpcSuicide { npc_oid } => {
                // Java `doDie(null)`. Killer 0 is inert on every reward and
                // aggro path (both gate on the killer being playable), so this
                // is the animation and the corpse and nothing else.
                npc::npc_do_die(world, npc_oid, 0);
            }
            ScheduledTask::AttackFinish { object_id } => {
                crate::game_loop::combat::on_player_swing_end(world, object_id);
            }
            ScheduledTask::NpcAttackReady { npc_oid } => {
                ai::on_npc_attack_ready(world, npc_oid);
            }
            ScheduledTask::GroundItemDecay { item_object_id } => {
                ground_items::handle_ground_item_decay(world, item_object_id);
            }
            ScheduledTask::BossRespawn { spawn_ref } => {
                boss_respawn::handle_boss_respawn(world, spawn_ref);
            }
            ScheduledTask::MinionRespawn {
                master_object_id,
                minion_npc_id,
            } => {
                minions::handle_minion_respawn(world, master_object_id, minion_npc_id);
            }
            ScheduledTask::NpcThink { npc_object_id } => {
                ai::think_now(world, npc_object_id);
            }
            ScheduledTask::ArcherRetreat {
                npc_object_id,
                attacker_object_id,
            } => {
                ai::archer::handle_retreat(world, npc_object_id, attacker_object_id);
            }
            ScheduledTask::OrphanedMinionCheck { minion_object_id } => {
                minions::handle_orphan_check(world, minion_object_id);
            }
            ScheduledTask::NpcDecay { npc_object_id } => {
                npc::handle_npc_decay(world, npc_object_id);
            }
            ScheduledTask::NpcRespawn {
                spawn_idx,
                group_idx,
                npc_idx,
            } => {
                npc::handle_npc_respawn(world, spawn_idx, group_idx, npc_idx);
            }
            ScheduledTask::RequestTimeout { object_id, seq } => {
                party::handle_request_timeout(world, object_id, seq);
            }
            ScheduledTask::ClanDissolve { clan_id } => {
                clans::handle_clan_dissolve_task(world, clan_id);
            }
            ScheduledTask::PartyPositionBroadcast { party_id, seq } => {
                party::handle_position_broadcast(world, party_id, seq);
            }
            ScheduledTask::DuelCountdown { duel_id } => duel::handle_countdown(world, duel_id),
            ScheduledTask::DuelTick { duel_id } => duel::handle_tick(world, duel_id),
            ScheduledTask::ScriptTimer {
                quest,
                name,
                npc,
                player,
                seq,
                period_ms,
            } => {
                quests::handle_script_timer(world, quest, name, npc, player, seq, period_ms);
            }
            ScheduledTask::QuestTimer {
                quest,
                name,
                player,
                npc,
                seq,
            } => {
                quests::handle_quest_timer(world, quest, &name, player, npc, seq);
            }
            ScheduledTask::DoorAutoClose {
                door_object_id,
                seq,
            } => {
                doors::handle_door_auto_close(world, door_object_id, seq);
            }
            ScheduledTask::DoorTimerToggle { door_object_id } => {
                doors::handle_door_timer_toggle(world, door_object_id);
            }
            ScheduledTask::RecommendReset => {
                reco::handle_recommend_reset(world);
            }
            ScheduledTask::PcCafeReward {
                player_object_id,
                seq,
            } => {
                pc_cafe::handle_reward(world, player_object_id, seq);
            }
            ScheduledTask::DailyReset => {
                daily_tasks::handle_daily_reset(world);
            }
            ScheduledTask::CastleTaxDay => {
                daily_tasks::handle_castle_tax_day(world);
            }
            ScheduledTask::SiegeEnd {
                castle_id,
                timer_seq,
            } => {
                siege::handle_scheduled_siege_end(world, castle_id, timer_seq);
            }
            ScheduledTask::SiegeTimeLeft {
                castle_id,
                seconds_left,
                timer_seq,
            } => {
                siege::handle_time_left(world, castle_id, seconds_left, timer_seq);
            }
            ScheduledTask::SiegeSave {
                castle_id,
                timer_seq,
            } => {
                siege::handle_scheduled_siege_save(world, castle_id, timer_seq);
            }
            ScheduledTask::SiegeStart {
                castle_id,
                timer_seq,
            } => {
                siege::handle_scheduled_siege_start(world, castle_id, timer_seq);
            }
            ScheduledTask::ManorModeChange => {
                manor::advance_manor_mode(world);
            }
            ScheduledTask::ManorAutosave => {
                manor::handle_autosave(world);
            }
            ScheduledTask::InventoryEnable { object_id } => {
                // Java's task sets the flag false unconditionally, so a second
                // window opened inside the window is unblocked by the *first*
                // task rather than extending the block. Removing here keeps
                // that, where an expiry timestamp would not.
                world.inventory_blocked.remove(&object_id);
            }
            ScheduledTask::SitDownFinish { object_id } => {
                sit_stand::handle_sit_down_finish(world, object_id);
            }
            ScheduledTask::StandUpFinish { object_id } => {
                sit_stand::handle_stand_up_finish(world, object_id);
            }
            ScheduledTask::CursedWeaponExpiry { item_id } => {
                cursed_weapon::handle_expiry(world, item_id);
            }
            ScheduledTask::EventSchedule {
                name,
                index,
                pattern,
            } => {
                events::on_schedule_fired(world, name, index, pattern);
            }
            ScheduledTask::SevenSignsPeriodChange => {
                crate::game_loop::seven_signs::handle_period_change(world)
            }
            ScheduledTask::SevenSignsStatusSave => {
                crate::game_loop::seven_signs::handle_status_save(world)
            }
            ScheduledTask::AutoSpawn { group, generation } => {
                crate::game_loop::auto_spawn::handle_spawn(world, group, generation)
            }
            ScheduledTask::AutoDespawn { group } => {
                crate::game_loop::auto_spawn::despawn(world, group)
            }
            ScheduledTask::FestivalUpdate => {
                crate::game_loop::seven_signs::festival::handle_scheduled_update(world)
            }
            ScheduledTask::RiftTimer {
                party_id,
                timer,
                generation,
            } => crate::game_loop::seven_signs::rift::handle_timer(
                world, party_id, timer, generation,
            ),
            ScheduledTask::RiftRespawn {
                area,
                room,
                spot,
                generation,
            } => crate::game_loop::seven_signs::rift::handle_respawn(
                world, area, room, spot, generation,
            ),
            ScheduledTask::HallSiege {
                hall_id,
                step,
                generation,
            } => crate::game_loop::hall_siege::handle_timer(world, hall_id, step, generation),
            ScheduledTask::HallSiegeGuardRespawn {
                hall_id,
                index,
                generation,
            } => crate::game_loop::hall_siege::handle_guard_respawn(
                world, hall_id, index, generation,
            ),
            ScheduledTask::HallSiegeBossRespawn { hall_id } => {
                crate::game_loop::hall_siege::halls::handle_boss_respawn(world, hall_id)
            }
            ScheduledTask::FlagWarFlagRespawn {
                hall_id,
                clan_id,
                generation,
            } => crate::game_loop::hall_siege::flag_war::handle_flag_respawn(
                world, hall_id, clan_id, generation,
            ),
            ScheduledTask::HallTeleportZone { hall_id, index } => {
                crate::game_loop::hall_siege::flag_war::handle_teleport_zone(world, hall_id, index)
            }
            ScheduledTask::RainbowSpringsChests { generation } => {
                crate::game_loop::hall_siege::rainbow_springs::refill_chests(world, generation)
            }
            ScheduledTask::RainbowSpringsWord {
                yeti_oid,
                x,
                y,
                generation,
            } => crate::game_loop::hall_siege::rainbow_springs::call_word(
                world, yeti_oid, x, y, generation,
            ),
            ScheduledTask::RainbowSpringsArenaExit => {
                crate::game_loop::hall_siege::rainbow_springs::send_players_home(world)
            }
            ScheduledTask::LotteryStart => lottery::open_round(world),
            ScheduledTask::LotteryStopSelling => lottery::stop_selling(world),
            ScheduledTask::LotteryFinish => lottery::finish_begin(world),
            ScheduledTask::MonsterRaceTick => monster_race::tick(world),
            ScheduledTask::PunishmentExpire { punishment_id } => {
                punishment::on_expire(world, punishment_id)
            }
            ScheduledTask::CraftPass { crafter_oid } => {
                crafting::handle_craft_pass(world, crafter_oid)
            }
            ScheduledTask::CraftFinish { crafter_oid } => {
                crafting::handle_craft_finish(world, crafter_oid)
            }
            ScheduledTask::CastleFunctionRenew {
                castle_id,
                func_type,
                charge_warehouse,
            } => treasury::handle_function_renew(world, castle_id, func_type, charge_warehouse),
            ScheduledTask::CreatureSeeSweep => quests::handle_creature_see_sweep(world),
            ScheduledTask::IllegalActionPunish {
                object_id,
                message,
                punishment,
            } => punishment::on_illegal_action_punish(world, object_id, &message, punishment),
        }
    }
}
