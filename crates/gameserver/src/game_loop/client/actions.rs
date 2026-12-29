//! CT_0 `RequestActionUse` (0x45) — every non-skill button on the action bar
//! and the `/command` aliases that share them (`/sit`, `/walk`, `/socialbow`,
//! the pet and servitor orders) — plus the client's single-int toggles
//! `RequestSocialAction` (0x1B), `ChangeMoveType2` (0x1C) and
//! `ChangeWaitType2` (0x1D).
//!
//! CT_0 ships no `ActionData.xml` and has no `PlayerActionHandler` registry:
//! `RequestActionUse.runImpl` is one `switch (_actionId)`, and
//! [`handle_request_action_use`] is that switch. An id it does not name does
//! nothing, as in Java.
//!
//! Summon orders take `player.getSummon()` (pet or servitor). `validateSummon`
//! with `checkPet = true` accepts a pet **or** a servitor (the pet buttons
//! drive both); with `false` only a servitor. Summon skills resolve as CT_0
//! does: by AI parameter name from the summon's template
//! (`<parameters><skill name=…>`), or by id through `PetData` (pets) /
//! `PetSkillData` (servitors).

use crate::game_loop::helpers::{is_dead, send_action_failed, send_sm_bare_to_client};
use crate::game_loop::servitor;
use crate::model::Player;
use crate::model::components;

use crate::game_loop::combat::target;
use crate::game_loop::net::broadcast;
use crate::network::client_packets::combat::RequestActionUse;
use crate::network::server_packets::{self, sm_ids};
use crate::world::World;
use commons::util::rnd;
use tracing::warn;

/// The action ids tests and guards name.
#[allow(dead_code)]
pub mod action {
    /// Sit/Stand — the one action a fake-dead player may still use.
    pub const SIT_STAND: i32 = 0;
    pub const RUN_WALK: i32 = 1;
    pub const PRIVATE_STORE_SELL: i32 = 10;
    pub const PET_FOLLOW: i32 = 15;
    pub const PET_ATTACK: i32 = 16;
    pub const PET_STOP: i32 = 17;
    pub const UNSUMMON_PET: i32 = 19;
    pub const SERVITOR_FOLLOW: i32 = 21;
    pub const SERVITOR_ATTACK: i32 = 22;
    pub const SERVITOR_STOP: i32 = 23;
    pub const PRIVATE_STORE_BUY: i32 = 28;
    pub const DWARVEN_MANUFACTURE: i32 = 37;
    pub const MOUNT: i32 = 38;
    pub const GENERAL_MANUFACTURE: i32 = 51;
    pub const UNSUMMON_SERVITOR: i32 = 52;
    pub const SERVITOR_MOVE: i32 = 53;
    pub const PET_MOVE: i32 = 54;
    pub const SIEGE_HAMMER: i32 = 1000;
    pub const SIN_EATER_BUSTER: i32 = 1001;
}

/// CT_0 `RequestActionUse.SIN_EATER_ID`.
const SIN_EATER_ID: i32 = 12564;
/// CT_0 `RequestActionUse.NPC_STRINGS` — the Sin Eater's lines for 1001.
const SIN_EATER_LINES: [&str; 4] = [
    "Using a special skill here could trigger a bloodbath!",
    "Hey, what do you expect of me?",
    "Ugggggh! Push! It's not coming out!",
    "Ah, I missed the mark!",
];

/// Java `Creature.isAlikeDead()` — really dead, or playing dead.
pub(crate) fn is_alike_dead(world: &World, object_id: i32) -> bool {
    is_dead(world, object_id) || is_fake_death(world, object_id)
}

fn is_fake_death(world: &World, object_id: i32) -> bool {
    crate::game_loop::abnormal::flags_of(world, object_id)
        & crate::model::skill::effect_flag::FAKE_DEATH
        != 0
}

/// How a summon skill button names its skill (CT_0's two `useSkill` overloads).
#[derive(Clone, Copy)]
enum SummonSkill {
    /// `useSkill(player, "DDMagic", …)` — an AI parameter of the template.
    Param(&'static str),
    /// `useSkill(player, 4230, …)` — a skill id, levelled by PetData/PetSkillData.
    Id(i32),
}

/// Port of CT_0 `RequestActionUse.runImpl`.
pub(crate) fn handle_request_action_use(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = RequestActionUse::read(body) else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };

    // "Don't do anything if player is dead or confused." Fake death still
    // allows action 0, which is how a rogue gets up.
    if (is_fake_death(world, object_id) && pkt.action_id != action::SIT_STAND)
        || is_dead(world, object_id)
        || crate::game_loop::abnormal::is_control_blocked(world, object_id)
    {
        send_action_failed(world, client_id);
        return;
    }

    let ctx = Ctx {
        client_id,
        owner: object_id,
        target: target::current(world, object_id),
        ctrl: pkt.ctrl_pressed,
    };
    use SummonSkill::{Id, Param};
    match pkt.action_id {
        // Sit/Stand
        0 => sit_stand(world, &ctx),
        // Walk/Run
        1 => run_walk(world, object_id),
        // Private Store - Sell: `tryOpenPrivateSellStore(false)`
        10 => crate::game_loop::commerce::private_store::open_manage(world, client_id),
        // Change Movement Mode (Pets)
        15 => {
            if let Some(summon) = validate_summon(world, &ctx, true) {
                servitor::summon_toggle_follow(world, summon);
            }
        }
        // Attack (Pets) / Attack (Servitors)
        16 | 22 => {
            if let Some(summon) = summon_taking_orders(world, &ctx, pkt.action_id == 16)
                && servitor::summon_can_attack(world, client_id, object_id, summon, ctx.target, ctx.ctrl)
                && let Some(target_oid) = ctx.target
            {
                servitor::summon_do_attack(world, client_id, summon, target_oid);
            }
        }
        // Stop (Pets) / Stop (Servitors): `summon.cancelAction()`
        17 | 23 => {
            if let Some(summon) = validate_summon(world, &ctx, pkt.action_id == 17) {
                servitor::summon_stop(world, summon);
            }
        }
        // Unsummon Pet
        19 => unsummon_pet(world, &ctx),
        // Change Movement Mode (Servitors)
        21 => {
            if let Some(summon) = validate_summon(world, &ctx, false) {
                servitor::summon_toggle_follow(world, summon);
            }
        }
        // Private Store - Buy: `tryOpenPrivateBuyStore()`
        28 => crate::game_loop::commerce::private_store::open_manage_buy(world, client_id),
        // Wild Hog Cannon - Mode Change: `summon.asServitor().switchSiegeMode()`.
        // SKIP: the siege-mode stance (immobilised while deployed, 30 s switch)
        // is not ported; the summon is validated and nothing else happens.
        32 => {
            let _ = validate_summon(world, &ctx, false);
        }
        36 => use_summon_skill(world, &ctx, Param("RangeDebuff"), ctx.target, false), // Soulless - Toxic Smoke
        37 => manufacture(world, &ctx, true), // Dwarven Manufacture
        38 => crate::game_loop::client::user_commands::mount(world, client_id, object_id), // Mount/Dismount
        39 => use_summon_skill(world, &ctx, Param("RangeDD"), ctx.target, false), // Soulless - Parasite Burst
        // Wild Hog Cannon - Attack
        41 => {
            if validate_summon(world, &ctx, false).is_some() {
                siege_skill(world, &ctx, 4230, false);
            }
        }
        42 => use_summon_skill(world, &ctx, Param("HealMagic"), ctx.target, false), // Kai the Cat - Self Damage Shield
        43 | 44 | 46 | 47 | 48 => {
            // Merrow / Big Boom / Mew / Silhouette / Mechanic Golem
            use_summon_skill(world, &ctx, Param("DDMagic"), ctx.target, false)
        }
        45 => use_summon_skill(world, &ctx, Param("HealMagic"), Some(object_id), false), // Boxer the Unicorn - Master Recharge
        51 => manufacture(world, &ctx, false), // General Manufacture
        52 => unsummon_servitor(world, &ctx), // Unsummon Servitor
        // Move to target (Servitors) / (Pets)
        53 | 54 => {
            if let Some(summon) = summon_taking_orders(world, &ctx, pkt.action_id == 54)
                && let Some(target_oid) = ctx.target
                && target_oid != summon
                && !crate::game_loop::abnormal::is_movement_disabled(world, summon)
            {
                servitor::summon_move_to_target(world, summon, target_oid);
            }
        }
        1000 => siege_skill(world, &ctx, 4079, false), // Siege Golem - Siege Hammer
        // Sin Eater - Ultimate Bombastic Buster
        1001 => {
            if let Some(summon) = validate_summon(world, &ctx, true)
                && crate::game_loop::npc::npc_id_of(world, summon) == Some(SIN_EATER_ID)
            {
                let line = SIN_EATER_LINES[rnd::get(SIN_EATER_LINES.len() as i32) as usize];
                crate::game_loop::npc::say::npc_say_text(world, summon, line);
            }
        }
        1003 => use_summon_skill(world, &ctx, Param("PhysicalSpecial"), ctx.target, true), // Wind Hatchling/Strider - Wild Stun
        1004 => use_summon_skill(world, &ctx, Param("Buff"), Some(object_id), true), // Wind Hatchling/Strider - Wild Defense
        1005 => use_summon_skill(world, &ctx, Param("DDMagic"), ctx.target, true), // Star Hatchling/Strider - Bright Burst
        1006 => use_summon_skill(world, &ctx, Param("Heal"), Some(object_id), true), // Star Hatchling/Strider - Bright Heal
        // Feline Queen / Unicorn Seraphim - Blessing, Gift
        1007 | 1010 => use_summon_skill(world, &ctx, Param("Buff1"), Some(object_id), false),
        1008 | 1011 => use_summon_skill(world, &ctx, Param("Buff2"), Some(object_id), false),
        // Feline Queen / Unicorn Seraphim - Cure
        1009 | 1012 => use_summon_skill(world, &ctx, Param("DDMagic"), ctx.target, false),
        1013 => use_summon_skill(world, &ctx, Param("DeBuff1"), ctx.target, false), // Nightshade - Curse of Shade
        1014 => use_summon_skill(world, &ctx, Param("DeBuff2"), ctx.target, false), // Nightshade - Mass Curse of Shade
        1015 => use_summon_skill(world, &ctx, Param("Heal"), ctx.target, false), // Nightshade - Shade Sacrifice
        // Cursed Man / Feline King / Magnus / Spectral Lord - first and second skill
        1016 | 1031 | 1034 | 1036 => {
            use_summon_skill(world, &ctx, Param("PhysicalSpecial1"), ctx.target, false)
        }
        1017 | 1032 | 1035 | 1037 => {
            use_summon_skill(world, &ctx, Param("PhysicalSpecial2"), ctx.target, false)
        }
        // Feline King - Hold of King / Spectral Lord - Dark Curse
        1033 | 1038 => use_summon_skill(world, &ctx, Param("PhysicalSpecial3"), ctx.target, false),
        1039 => use_summon_skill(world, &ctx, Id(5110), ctx.target, false), // Swoop Cannon - Cannon Fodder
        1040 => use_summon_skill(world, &ctx, Id(5111), ctx.target, false), // Swoop Cannon - Big Bang
        // Social packets — `tryBroadcastSocial(player, id)`.
        12 => try_broadcast_social(world, client_id, object_id, 2), // Greeting
        13 => try_broadcast_social(world, client_id, object_id, 3), // Victory
        14 => try_broadcast_social(world, client_id, object_id, 4), // Advance
        24 => try_broadcast_social(world, client_id, object_id, 6), // Yes
        25 => try_broadcast_social(world, client_id, object_id, 5), // No
        26 => try_broadcast_social(world, client_id, object_id, 7), // Bow
        29 => try_broadcast_social(world, client_id, object_id, 8), // Unaware
        30 => try_broadcast_social(world, client_id, object_id, 9), // Social Waiting
        31 => try_broadcast_social(world, client_id, object_id, 10), // Laugh
        33 => try_broadcast_social(world, client_id, object_id, 11), // Applaud
        34 => try_broadcast_social(world, client_id, object_id, 12), // Dance
        35 => try_broadcast_social(world, client_id, object_id, 13), // Sorrow
        62 => try_broadcast_social(world, client_id, object_id, 14), // Charm
        66 => try_broadcast_social(world, client_id, object_id, 15), // Shyness
        // Every other id falls through CT_0's switch.
        _ => {}
    }
}

/// The per-press values the CT_0 helpers read off the packet and the player.
struct Ctx {
    client_id: u32,
    owner: i32,
    /// `player.getTarget()` at the time of the press.
    target: Option<i32>,
    ctrl: bool,
}

/// CT_0 case 0: sit now if seated, standing still or fake-dead; otherwise
/// queue `useSit` for when the walk ends (`NextAction(ARRIVED, MOVE_TO)`).
fn sit_stand(world: &mut World, ctx: &Ctx) {
    let moving = world
        .objects
        .has_component::<components::space::Movement>(&ctx.owner);
    if crate::game_loop::character::sit_stand::is_sitting(world, ctx.owner)
        || !moving
        || is_fake_death(world, ctx.owner)
    {
        crate::game_loop::character::sit_stand::handle_sit_stand(world, ctx.owner, ctx.target);
    } else {
        world.objects.add_components(
            &ctx.owner,
            components::player::SitOnArrival { target: ctx.target },
        );
    }
}

/// CT_0 `validateSummon(player, summon, checkPet)`: the summon must be a
/// servitor, or (with `check_pet`) a pet; a starving pet or a betrayed summon
/// refuses with "unresponsive". Returns the summon.
fn validate_summon(world: &World, ctx: &Ctx, check_pet: bool) -> Option<i32> {
    let pet = servitor::pet_of(world, ctx.owner).filter(|_| check_pet);
    let Some(summon) = pet.or_else(|| servitor::servitor_of(world, ctx.owner)) else {
        let text = if check_pet {
            "You do not have a pet."
        } else {
            "You do not have a servitor."
        };
        crate::game_loop::helpers::send_message(world, ctx.client_id, text);
        return None;
    };
    let uncontrollable = pet.is_some() && servitor::is_uncontrollable(world, summon);
    let betrayed = crate::game_loop::abnormal::flags_of(world, summon)
        & crate::model::skill::effect_flag::BETRAYED
        != 0;
    if uncontrollable || betrayed {
        send_sm_bare_to_client(
            world,
            ctx.client_id,
            sm_ids::YOUR_PET_SERVITOR_IS_UNRESPONSIVE_AND_WILL_NOT_OBEY_ANY_ORDERS,
        );
        return None;
    }
    Some(summon)
}

/// [`validate_summon`] for an order to attack, cast or walk. A feared summon
/// refuses it (`CreatureAI`'s `isControlBlocked()`).
fn summon_taking_orders(world: &World, ctx: &Ctx, check_pet: bool) -> Option<i32> {
    let summon = validate_summon(world, ctx, check_pet)?;
    if crate::game_loop::abnormal::is_control_blocked(world, summon) {
        send_action_failed(world, ctx.client_id);
        return None;
    }
    Some(summon)
}

/// CT_0 case 19 (Unsummon Pet). A servitor passes `validateSummon(…, true)`
/// but is refused at the end: only pets go back in the collar this way.
fn unsummon_pet(world: &mut World, ctx: &Ctx) {
    let Some(summon) = validate_summon(world, ctx, true) else {
        return;
    };
    if is_dead(world, summon) {
        send_sm_bare_to_client(world, ctx.client_id, sm_ids::A_DEAD_PET_CANNOT_BE_SENT_BACK);
        return;
    }
    if crate::game_loop::abnormal::is_movement_disabled(world, summon) {
        send_sm_bare_to_client(
            world,
            ctx.client_id,
            sm_ids::YOUR_PET_SERVITOR_IS_CURRENTLY_IN_A_STATE_OF_DISTRESS,
        );
        return;
    }
    if servitor::is_attacking_or_in_combat(world, summon) {
        send_sm_bare_to_client(
            world,
            ctx.client_id,
            sm_ids::A_PET_CANNOT_BE_SENT_BACK_DURING_BATTLE,
        );
        return;
    }
    match servitor::pet_fed_percent(world, summon) {
        Some(fed) if fed < 40.0 => {
            send_sm_bare_to_client(world, ctx.client_id, sm_ids::YOU_MAY_NOT_RESTORE_A_HUNGRY_PET);
            return;
        }
        Some(_) => {}
        None => {
            crate::game_loop::helpers::send_message(
                world,
                ctx.client_id,
                "The hunting helper pet cannot be returned because there is not much time remaining until it leaves.",
            );
            return;
        }
    }
    servitor::unsummon_summon(world, ctx.owner, summon);
}

/// CT_0 case 52 (Unsummon Servitor).
fn unsummon_servitor(world: &mut World, ctx: &Ctx) {
    let Some(summon) = validate_summon(world, ctx, false) else {
        return;
    };
    if crate::game_loop::abnormal::is_movement_disabled(world, summon) {
        send_sm_bare_to_client(
            world,
            ctx.client_id,
            sm_ids::YOUR_PET_SERVITOR_IS_CURRENTLY_IN_A_STATE_OF_DISTRESS,
        );
        return;
    }
    if servitor::is_attacking_or_in_combat(world, summon) {
        send_sm_bare_to_client(
            world,
            ctx.client_id,
            sm_ids::A_SERVITOR_WHOM_IS_ENGAGED_IN_BATTLE_CANNOT_BE_DE_ACTIVATED,
        );
        return;
    }
    servitor::unsummon_summon(world, ctx.owner, summon);
}

/// CT_0 cases 41 and 1000: the siege weapons fire only at a door or an HQ
/// flag, anything else is "invalid target".
fn siege_skill(world: &mut World, ctx: &Ctx, skill_id: i32, pet: bool) {
    match ctx.target {
        Some(t) if servitor::is_door_or_siege_flag(world, t) => {
            use_summon_skill(world, ctx, SummonSkill::Id(skill_id), ctx.target, pet)
        }
        _ => send_sm_bare_to_client(world, ctx.client_id, sm_ids::INVALID_TARGET),
    }
}

/// CT_0 `useSkill(player, skill, target, pet)` (both overloads):
/// validate the summon, `canControl`, resolve the skill, then
/// `summon.setTarget(target); summon.useMagic(skill)`.
///
/// SKIP: the baby-pet "auxiliary mode" refusal and Switch Stance (6054) —
/// a CT_0 `BabyPet` starts in support mode and only 6054 switches it, which
/// no CT_0 summon carries, so the refusal can never fire.
fn use_summon_skill(
    world: &mut World,
    ctx: &Ctx,
    skill: SummonSkill,
    target_oid: Option<i32>,
    pet: bool,
) {
    let Some(summon) = summon_taking_orders(world, ctx, pet) else {
        return;
    };
    // `canControl`: a pet more than 20 levels above its owner.
    if servitor::pet_too_high_level(world, ctx.owner, summon) {
        send_sm_bare_to_client(world, ctx.client_id, sm_ids::YOUR_PET_IS_TOO_HIGH_LEVEL_TO_CONTROL);
        return;
    }
    let (skill_id, level) = match skill {
        SummonSkill::Param(name) => match servitor::summon_param_skill(world, summon, name) {
            Some(held) => held,
            None => return,
        },
        SummonSkill::Id(id) => (id, servitor::summon_skill_level(world, summon, id)),
    };
    if level > 0 {
        servitor::summon_use_skill(
            world, ctx.owner, summon, skill_id, level, target_oid, ctx.ctrl,
        );
    }
}

/// CT_0 cases 37 (Dwarven Manufacture, `is_dwarven = true`) and 51 (General
/// Manufacture): leave any store, stand up, and open the recipe-shop manage
/// window on that book.
fn manufacture(world: &mut World, ctx: &Ctx, is_dwarven: bool) {
    if crate::game_loop::commerce::trade::is_trading(world, ctx.owner) {
        crate::game_loop::helpers::send_sm_and_action_failed(
            world,
            ctx.client_id,
            sm_ids::AN_ITEM_MAY_NOT_BE_CREATED_WHILE_ENGAGED_IN_TRADING,
            &[],
        );
        return;
    }
    let selling_buffs = world
        .objects
        .get_component::<Player>(&ctx.owner)
        .is_some_and(|p| p.selling_buffs);
    if is_alike_dead(world, ctx.owner) || (is_dwarven && selling_buffs) {
        send_action_failed(world, ctx.client_id);
        return;
    }
    if is_dwarven
        && world
            .objects
            .get_component::<Player>(&ctx.owner)
            .is_some_and(Player::is_mounted)
    {
        send_action_failed(world, ctx.client_id);
        return;
    }
    let in_store = world
        .objects
        .get_component::<Player>(&ctx.owner)
        .is_some_and(|p| p.store_type != 0);
    if !in_store
        && !crate::game_loop::commerce::crafting::may_open_workshop(world, ctx.client_id, ctx.owner)
    {
        send_action_failed(world, ctx.client_id);
        return;
    }
    if in_store {
        if let Some(p) = world.objects.get_component_mut::<Player>(&ctx.owner) {
            p.store_type = 0;
        }
        crate::game_loop::character::player_info::broadcast_user_info(world, ctx.owner);
    }
    if crate::game_loop::character::sit_stand::is_sitting(world, ctx.owner) {
        crate::game_loop::character::sit_stand::stand_up(world, ctx.owner);
    }
    crate::game_loop::commerce::crafting::send_manage_list(
        world,
        ctx.client_id,
        ctx.owner,
        is_dwarven,
    );
}

// ---------------------------------------------------------------------------
// The single-int toggle packets: `RequestSocialAction` (0x1B),
// `ChangeMoveType2` (0x1C), `ChangeWaitType2` (0x1D)
// ---------------------------------------------------------------------------

/// Port of `clientpackets/ChangeWaitType2.runImpl` — the client's own sit /
/// stand toggle (`1` = stand, `0` = sit).
///
/// A targeted castle throne within reach seats the player on it first
/// (`ChairSit`), without the ownership check `RequestActionUse` 0 makes.
pub(crate) fn handle_change_wait_type2(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(stand) = crate::network::client_packets::combat::read_single_int(body).map(|v| v == 1)
    else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    if crate::game_loop::abnormal::is_control_blocked(world, object_id) {
        send_action_failed(world, client_id);
        return;
    }
    if world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(Player::is_mounted)
    {
        return;
    }
    if let Some(target_oid) = target::current(world, object_id)
        && !crate::game_loop::character::sit_stand::is_sitting(world, object_id)
        && let Some(throne_id) =
            crate::game_loop::character::sit_stand::throne_in_reach(world, object_id, target_oid)
    {
        let cs = server_packets::chair_sit(object_id, throne_id);
        crate::game_loop::helpers::send_to_player(world, object_id, cs.clone());
        crate::game_loop::character::sit_stand::sit_down(world, object_id);
        broadcast::broadcast_to_others(world, object_id, &cs);
    }
    if stand {
        crate::game_loop::character::sit_stand::stand_up(world, object_id);
    } else {
        crate::game_loop::character::sit_stand::sit_down(world, object_id);
    }
}

/// Port of `clientpackets/ChangeMoveType2.runImpl` — `1` runs, anything else
/// walks.
pub(crate) fn handle_change_move_type2(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(run) = crate::network::client_packets::combat::read_single_int(body).map(|v| v == 1)
    else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    set_running(world, object_id, run);
}

/// Port of `clientpackets/RequestSocialAction.runImpl` — the `/social…`
/// commands. Only ids 2..=13 are legal (anything else is Java's
/// `handleIllegalPlayerAction`, logged here); the emote plays when the player
/// is idle: no store, no pending request, not (fake-)dead, skills not all
/// disabled unless duelling, no cast/attack/move in progress, not seated.
pub(crate) fn handle_request_social_action(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(action_id) = crate::network::client_packets::combat::read_single_int(body) else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    if crate::game_loop::activities::fishing::is_fishing(world, object_id)
    {
        send_sm_bare_to_client(world, client_id, sm_ids::YOU_CANNOT_DO_THAT_WHILE_FISHING_3);
        return;
    }
    if world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(Player::is_mounted)
    {
        return;
    }
    if !(2..=13).contains(&action_id) {
        warn!(
            "RequestSocialAction: player {object_id} requested an internal social action {action_id}"
        );
        return;
    }
    let idle = world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.store_type == 0)
        && !crate::game_loop::commerce::trade::has_pending_trade(world, object_id)
        && !is_alike_dead(world, object_id)
        && (!crate::game_loop::abnormal::all_skills_disabled(world, object_id)
            || crate::game_loop::combat::duel::is_in_duel(world, object_id))
        && !world
            .objects
            .has_component::<components::combat::Casting>(&object_id)
        && !world
            .objects
            .has_component::<components::combat::Intent>(&object_id)
        && !world
            .objects
            .has_component::<components::space::Movement>(&object_id)
        && !crate::game_loop::character::sit_stand::is_resting(world, object_id);
    if idle {
        let pkt = server_packets::social_action(object_id, action_id);
        broadcast::broadcast_including_self(world, object_id, &pkt);
    }
}

// ---------------------------------------------------------------------------
// Run/walk — `Creature.setRunning(boolean)`
// ---------------------------------------------------------------------------

/// CT_0 `RequestActionUse` 1 — `isRunning() ? setWalking() : setRunning()`.
pub(crate) fn run_walk(world: &mut World, object_id: i32) {
    let running = world
        .objects
        .get_component::<components::stats::Speeds>(&object_id)
        .is_some_and(|s| s.running);
    set_running(world, object_id, !running);
}

/// Java `Creature.setRunning(boolean)`: no-op when unchanged, else flip the
/// flag, broadcast `ChangeMoveType` (guarded on a non-zero run speed, since a
/// rooted-to-zero creature has no gait to show), and refresh the player's own
/// info.
///
/// The port needs no stat recalculation here: `Speeds::move_speed` picks the
/// run or walk figure live off this same flag, so movement follows the moment
/// it changes.
pub(crate) fn set_running(world: &mut World, object_id: i32, running: bool) {
    let Some(speeds) = world
        .objects
        .get_component_mut::<components::stats::Speeds>(&object_id)
    else {
        return;
    };
    if speeds.running == running {
        return;
    }
    speeds.running = running;
    let run_spd = speeds.run_spd;
    if run_spd != 0.0 {
        let pkt = server_packets::change_move_type(object_id, running);
        broadcast::broadcast_including_self(world, object_id, &pkt);
    }
    // `if (isPlayer()) getActingPlayer().broadcastUserInfo()`. The summon and
    // NPC legs of Java's method are not reachable from here — this is the
    // player action — and both already have their own callers in the port.
    if world.objects.has_component::<Player>(&object_id) {
        crate::game_loop::character::player_info::broadcast_user_info(world, object_id);
    }
}


// ---------------------------------------------------------------------------
// Socials
// ---------------------------------------------------------------------------

/// CT_0 `RequestActionUse.tryBroadcastSocial` — the guarded emote broadcast.
fn try_broadcast_social(world: &mut World, client_id: u32, object_id: i32, social_id: i32) {
    if crate::game_loop::activities::fishing::is_fishing(world, object_id)
    {
        send_sm_bare_to_client(world, client_id, sm_ids::YOU_CANNOT_DO_THAT_WHILE_FISHING_3);
        return;
    }
    if !can_make_social_action(world, object_id) {
        return;
    }
    let pkt = server_packets::social_action(object_id, social_id);
    broadcast::broadcast_including_self(world, object_id, &pkt);
}

/// Java `Player.canMakeSocialAction()`:
/// `(_privateStoreType == NONE) && (getActiveRequester() == null) &&
///  !isAlikeDead() && !isAllSkillsDisabled() && !isCastingNow() &&
///  (getAI().getIntention() == AI_INTENTION_IDLE)`.
///
/// The last clause is the one that needs a mapping: the port has no single
/// intention slot for a player. IDLE is therefore read as its components —
/// not running an attack loop (`Intent`), not walking somewhere (`Movement`),
/// and not seated (`sit_stand::is_resting`, which stands in for
/// `AI_INTENTION_REST` exactly as that module documents). Together those are
/// every non-IDLE intention a player can hold here.
fn can_make_social_action(world: &World, object_id: i32) -> bool {
    let store_none = world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.store_type == 0);
    store_none
        && !crate::game_loop::commerce::trade::has_pending_trade(world, object_id)
        && !is_alike_dead(world, object_id)
        && !crate::game_loop::abnormal::all_skills_disabled(world, object_id)
        && !world
            .objects
            .has_component::<components::combat::Casting>(&object_id)
        && !world
            .objects
            .has_component::<components::combat::Intent>(&object_id)
        && !world
            .objects
            .has_component::<components::space::Movement>(&object_id)
        && !crate::game_loop::character::sit_stand::is_resting(world, object_id)
}

