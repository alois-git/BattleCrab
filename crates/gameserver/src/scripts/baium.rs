//! `ai/bosses/Baium`. When Baium dies and comes back is handled in
//! [`crate::game_loop::grand_boss`].
//!
//! Outside the fight there is only his statue. A player wakes him from it.

use crate::game_loop::combat::death;
use crate::game_loop::grand_boss;
use crate::game_loop::helpers::is_dead;
use crate::game_loop::npc::bosses::combat::{ANTI_STRIDER, strider_needs_debuff};
use crate::game_loop::npc::bosses::common::{AdminOrder, in_boss_zone};
use crate::game_loop::npc::bosses::threats::{
    Threats, is_in_combat, lost_quarters, weighted_damage,
};
use crate::game_loop::npc::{self, ai, cast, say};
use crate::game_loop::party::command_channel;
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::game_loop::space::zones::{broadcast_to_zone, players_in_zone};
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::geo::distance::within_3d;
use crate::model::Player;
use crate::model::components::combat::Casting;
use crate::model::components::summons::ServitorOf;
use crate::model::npc::{AggroList, Npc};
use crate::network::server_packets::{
    earthquake, ex_show_screen_message, play_sound, social_action,
};
use crate::scripts::mob_behaviours::add_attack_desire;
use crate::world::World;

pub(crate) const BAIUM: i32 = 29020;
const STATUE: i32 = 29025;
const ARCHANGEL: i32 = 29021;
const ANGELIC_VORTEX: i32 = 31862;
const TELEPORT_CUBE: i32 = 31842;
const BLOODED_FABRIC: i32 = 4295;

pub(crate) const ROOF_ZONE: i32 = 70051;

pub(crate) mod status {
    pub(crate) const ALIVE: i32 = 0;
    pub(crate) const IN_FIGHT: i32 = 2;
    pub(crate) const DEAD: i32 = 3;
}

const NORMAL_ATTACK: i32 = 4127;
const ENERGY_WAVE: i32 = 4128;
const EARTHQUAKE: i32 = 4129;
const THUNDERBOLT: i32 = 4130;
const GROUP_HOLD: i32 = 4131;
const SPEAR_ATTACK: i32 = 4132;
const ANGEL_HEAL: i32 = 4133;
const BAIUM_HEAL: i32 = 4135;
const BAIUM_GIFT: i32 = 4136;

const BAIUM_PLACE: (i32, i32, i32) = (116033, 17447, 10107);
const BAIUM_HEADING: i32 = 40188;
const GIFT_PLACE: (i32, i32, i32) = (115910, 17337, 10105);
const CUBE_PLACE: (i32, i32, i32) = (115017, 15549, 10090);
const ENTRANCE: (i32, i32, i32) = (114077, 15882, 10078);
const EXITS: [(i32, i32, i32); 3] = [
    (108784, 16000, -4928),
    (113824, 10448, -5164),
    (115488, 22096, -5168),
];
/// x, y, z, heading.
const ARCHANGEL_PLACES: [(i32, i32, i32, i32); 5] = [
    (115792, 16608, 10136, 0),
    (115168, 17200, 10136, 0),
    (115780, 15564, 10136, 13620),
    (114880, 16236, 10136, 5400),
    (114239, 17168, 10136, -1992),
];

const ARCHANGEL_PAIRS: [&[usize]; 4] = [&[0, 1], &[2, 3], &[0, 2], &[1, 3, 4]];
const TURN_ARCHANGELS_MS: u64 = 30_000;

const MEMBERS_FOR_LOOT_RIGHTS: usize = 55;

const MINUTE_MS: u64 = 60_000;
const TICKS_PER_MINUTE: u64 = 60 * TICKS_PER_SECOND;
const CUBE_LIFETIME_MS: u64 = 15 * MINUTE_MS;
const MAX_TICKS_WITHOUT_ATTACK: u64 = 30 * TICKS_PER_MINUTE;
const TICKS_BEFORE_HEAL: u64 = 5 * TICKS_PER_MINUTE;
const SELECT_TARGET_MS: u64 = 5000;
const MAX_TARGET_DISTANCE: f64 = 9000.0;
const VICTIM_RANGE: f64 = 16000.0;
const RANDOM_VICTIM_RANGE: f64 = 2000.0;
const ARCHANGEL_SIGHT_RANGE: f64 = 1000.0;
const ARCHANGEL_REACH_OF_BAIUM: f64 = 40.0;

#[derive(Debug, Default)]
pub struct BaiumState {
    /// The last attack on Baium or on an archangel.
    last_attack_tick: u64,
    last_attack_on_baium_tick: u64,
    /// Who woke Baium, or who takes the blow in their place.
    victim: i32,
    threats: Threats,
    archangels: [i32; ARCHANGEL_PLACES.len()],
    /// The archangels, by their place in `archangels`, who attack Baium now.
    archangels_against_baium: &'static [usize],
    /// By players, since the archangels were last turned.
    pub(crate) damage_to_baium: f64,
    pub(crate) damage_to_archangels: f64,
}

fn status_of(world: &World) -> i32 {
    grand_boss::status(world, BAIUM).unwrap_or(status::DEAD)
}

fn is_on_roof(world: &World, creature: i32) -> bool {
    in_boss_zone(world, ROOF_ZONE, creature)
}

fn show_to_roof(world: &World, packet: &[u8]) {
    broadcast_to_zone(world, ROOF_ZONE, packet);
}

fn script_ctx(world: &mut World, npc: i32) -> Option<QuestCtx<'_>> {
    QuestCtx::for_npc(world, npc, Baium.name())
}

fn exit_roof(world: &mut World, player: i32) {
    let (x, y, z) = EXITS[world.roll(EXITS.len() as i32) as usize];
    let (x, y) = (x + world.roll(100), y + world.roll(100));
    death::teleport_player(world, player, x, y, z);
}

/// NPCs of the roof. With `servitors`, only the pets and summons of players.
fn npcs_on_roof(world: &World, servitors: bool) -> Vec<i32> {
    let ids = world.npc_regions.values().flatten().copied();
    ids.filter(|&oid| {
        world.objects.has_component::<Npc>(&oid)
            && world.objects.has_component::<ServitorOf>(&oid) == servitors
            && is_on_roof(world, oid)
    })
    .collect()
}

pub(crate) fn spawn_statue(world: &mut World) {
    grand_boss::set_status(world, BAIUM, status::ALIVE);
    let (x, y, z) = BAIUM_PLACE;
    if let Some(statue) = npc::spawn_npc_at(world, STATUE, x, y, z, BAIUM_HEADING) {
        npc::introduce_npc(world, statue);
    }
}

fn start_state(world: &mut World, victim: i32) {
    world.baium = BaiumState {
        last_attack_tick: world.tick,
        last_attack_on_baium_tick: world.tick,
        victim,
        ..Default::default()
    };
}

/// The server stopped during the fight, and starts again.
pub(crate) fn resume_fight(world: &mut World, baium: i32) {
    start_state(world, 0);
    if let Some(mut ctx) = script_ctx(world, baium) {
        spawn_archangels(&mut ctx);
        ctx.start_script_timer("CHECK_ATTACK", MINUTE_MS, baium, 0, false);
    }
}

fn spawn_archangels(ctx: &mut QuestCtx) {
    let baium = ctx.npc;
    ctx.start_script_timer("TURN_ARCHANGELS", MINUTE_MS, baium, 0, false);
    for (index, (x, y, z, heading)) in ARCHANGEL_PLACES.into_iter().enumerate() {
        if let Some(archangel) = ctx.add_spawn(ARCHANGEL, x, y, z, heading, false, 0) {
            ctx.world.baium.archangels[index] = archangel;
            // Or it leaves Baium again as soon as it has reached him.
            npc::spawn_scripts::disable_random_walk(ctx.world, archangel);
            ctx.set_npc_can_return_to_spawn_point(archangel, false);
            ctx.start_script_timer("SELECT_TARGET", SELECT_TARGET_MS, archangel, 0, false);
        }
    }
}

pub(crate) fn on_boss_killed(world: &mut World, baium: i32) {
    show_to_roof(world, &play_sound("BS01_D"));
    let Some(mut ctx) = script_ctx(world, baium) else {
        return;
    };
    let (x, y, z) = CUBE_PLACE;
    ctx.add_spawn(TELEPORT_CUBE, x, y, z, 0, false, CUBE_LIFETIME_MS);
    ctx.start_script_timer("CLEAR_ZONE", CUBE_LIFETIME_MS, 0, 0, false);
    ctx.cancel_script_timer("CHECK_ATTACK", baium, 0);
    ctx.cancel_script_timers("SELECT_TARGET");
    ctx.cancel_script_timers("TURN_ARCHANGELS");
}

/// While the players wound Baium about as much as his archangels, some of
/// these attack him too.
fn turn_archangels(ctx: &mut QuestCtx) {
    const WEIGHT_OF_ARCHANGELS: f64 = 2.73;
    const BALANCED_WITHIN: f64 = 0.3;
    let to_baium = 1.0 + ctx.world.baium.damage_to_baium;
    let to_archangels = (1.0 + ctx.world.baium.damage_to_archangels) * WEIGHT_OF_ARCHANGELS;
    let is_balanced =
        (to_baium - to_archangels).abs() <= BALANCED_WITHIN * (to_baium + to_archangels);
    ctx.world.baium.archangels_against_baium = if is_balanced {
        ARCHANGEL_PAIRS[ctx.roll(ARCHANGEL_PAIRS.len() as i32) as usize]
    } else {
        &[]
    };
    ctx.world.baium.damage_to_baium = 0.0;
    ctx.world.baium.damage_to_archangels = 0.0;
    let baium = ctx.npc;
    ctx.start_script_timer("TURN_ARCHANGELS", TURN_ARCHANGELS_MS, baium, 0, false);
}

fn is_against_baium(world: &World, archangel: i32) -> bool {
    let state = &world.baium;
    let mut attackers = state.archangels_against_baium.iter();
    attackers.any(|&index| state.archangels[index] == archangel)
}

fn enter_roof(ctx: &mut QuestCtx) -> Option<String> {
    let refusal = match status_of(ctx.world) {
        status::DEAD => Some("31862-03.html"),
        status::IN_FIGHT => Some("31862-02.html"),
        _ if !ctx.has_quest_items(&[BLOODED_FABRIC]) => Some("31862-01.html"),
        _ => None,
    };
    if let Some(page) = refusal {
        return Some(page.to_string());
    }
    ctx.take_items(BLOODED_FABRIC, 1);
    let (x, y, z) = ENTRANCE;
    death::teleport_player(ctx.world, ctx.player, x, y, z);
    None
}

fn wake_up(ctx: &mut QuestCtx) {
    if status_of(ctx.world) != status::ALIVE {
        return;
    }
    let (x, y, z) = BAIUM_PLACE;
    let Some(baium) = ctx.add_spawn(BAIUM, x, y, z, BAIUM_HEADING, false, 0) else {
        return;
    };
    grand_boss::set_status(ctx.world, BAIUM, status::IN_FIGHT);
    set_core_ai_disabled(ctx.world, baium, true);
    start_state(ctx.world, ctx.player);
    grant_loot_rights_to_channel_of(ctx.world, ctx.player, baium);
    ctx.start_script_timer("MANAGE_EARTHQUAKE", 2000, baium, 0, false);
    ctx.start_script_timer("SOCIAL_ACTION", 11_500, baium, 0, false);
    ctx.start_script_timer("CHECK_ATTACK", MINUTE_MS, baium, 0, false);
    ctx.delete_npc_oid(ctx.npc);
}

fn grant_loot_rights_to_channel_of(world: &mut World, player: i32, baium: i32) {
    if let Some(channel) = command_channel::channel_of(world, player)
        && command_channel::cc_members(world, channel).len() >= MEMBERS_FOR_LOOT_RIGHTS
    {
        command_channel::grant_loot_rights(world, baium, channel);
    }
}

fn set_core_ai_disabled(world: &mut World, baium: i32, disabled: bool) {
    if let Some(npc) = world.objects.get_component_mut::<Npc>(&baium) {
        npc.core_ai_disabled = disabled;
    }
}

fn shake_roof(ctx: &QuestCtx) {
    if let Some((x, y, z)) = ctx.object_pos(ctx.npc) {
        show_to_roof(ctx.world, &earthquake(x, y, z, 40, 10));
        show_to_roof(ctx.world, &play_sound("BS02_A"));
    }
}

/// `getRandomPlayer`.
fn player_near(world: &World, baium: i32) -> Option<i32> {
    let players = players_in_zone(world, ROOF_ZONE);
    players.into_iter().find(|&player| {
        !is_dead(world, player) && within_3d(world, baium, player, RANDOM_VICTIM_RANGE)
    })
}

fn strike_victim(ctx: &mut QuestCtx) {
    let baium = ctx.npc;
    if !within_3d(ctx.world, baium, ctx.world.baium.victim, VICTIM_RANGE) {
        ctx.world.baium.victim = player_near(ctx.world, baium).unwrap_or(0);
    }
    let victim = ctx.world.baium.victim;
    show_to_roof(ctx.world, &social_action(baium, 1));
    if victim != 0 {
        let (x, y, z) = GIFT_PLACE;
        death::teleport_player(ctx.world, victim, x, y, z);
        let threat = "How dare you wake me! Now you shall die!";
        say::npc_say_text(ctx.world, baium, threat);
        cast::do_cast(ctx.world, baium, Some(victim), BAIUM_GIFT, 1);
    }
    if ctx.world.cfg.grand_boss.baium_recognizes_hero
        && let Some(name) = hero_on_roof(ctx.world)
    {
        let threat = format!(
            "Not even the gods themselves could touch me. But you, {name}, you dare challenge \
             me?! Ignorant mortal!"
        );
        show_to_roof(ctx.world, &ex_show_screen_message(&threat, 2, 4000));
    }
    ctx.start_script_timer("SPAWN_ARCHANGEL", 8000, baium, 0, false);
}

fn hero_on_roof(world: &World) -> Option<String> {
    let mut players = players_in_zone(world, ROOF_ZONE).into_iter();
    players.find_map(|oid| {
        let player = world.objects.get_component::<Player>(&oid)?;
        player.is_hero.then(|| player.name.clone())
    })
}

fn start_fight(ctx: &mut QuestCtx) {
    let baium = ctx.npc;
    if is_dead(ctx.world, baium) || status_of(ctx.world) != status::IN_FIGHT {
        return;
    }
    set_core_ai_disabled(ctx.world, baium, false);
    spawn_archangels(ctx);
    let victim = Some(ctx.world.baium.victim).filter(|&victim| !is_dead(ctx.world, victim));
    if let Some(target) = victim.or_else(|| player_near(ctx.world, baium)) {
        add_attack_desire(ctx, baium, target);
    }
}

/// An archangel attacks the players, or Baium when there are none or when it is
/// its turn.
fn select_archangel_target(ctx: &mut QuestCtx) {
    let archangel = ctx.npc;
    let Some(baium) = grand_boss::find_alive(ctx.world, BAIUM) else {
        ctx.delete_npc_oid(archangel);
        return;
    };
    let only_baium = is_against_baium(ctx.world, archangel);
    let hated_player = hated_player_on_roof(ctx.world, archangel).filter(|_| !only_baium);
    let playable = playable_near(ctx.world, archangel).filter(|_| !only_baium);
    if let Some(player) = hated_player {
        add_attack_desire(ctx, archangel, player);
    } else if let Some(playable) = playable {
        ai::clear_aggro(ctx.world, archangel);
        add_attack_desire(ctx, archangel, playable);
    } else if within_3d(ctx.world, archangel, baium, ARCHANGEL_REACH_OF_BAIUM) {
        ai::clear_aggro(ctx.world, archangel);
        add_attack_desire(ctx, archangel, baium);
    } else if let Some((x, y, z)) = ctx.object_pos(baium) {
        ai::clear_aggro(ctx.world, archangel);
        ctx.npc_move_to(archangel, x, y, z);
    }
    ctx.start_script_timer("SELECT_TARGET", SELECT_TARGET_MS, archangel, 0, false);
}

fn most_hated(world: &World, npc: i32) -> Option<i32> {
    let aggro = world.objects.get_component::<AggroList>(&npc)?;
    aggro.most_hated().filter(|&oid| !is_dead(world, oid))
}

fn hated_player_on_roof(world: &World, archangel: i32) -> Option<i32> {
    most_hated(world, archangel)
        .filter(|oid| world.objects.has_component::<Player>(oid))
        .filter(|&oid| is_on_roof(world, oid))
}

fn playable_near(world: &World, archangel: i32) -> Option<i32> {
    let mut playables = players_in_zone(world, ROOF_ZONE);
    playables.extend(npcs_on_roof(world, true));
    playables.into_iter().find(|&oid| {
        !is_dead(world, oid) && within_3d(world, archangel, oid, ARCHANGEL_SIGHT_RANGE)
    })
}

fn check_attack(ctx: &mut QuestCtx) {
    let baium = ctx.npc;
    let ticks_without_attack = ctx.world.tick - ctx.world.baium.last_attack_tick;
    if ticks_without_attack > MAX_TICKS_WITHOUT_ATTACK {
        give_up_fight(ctx);
        return;
    }
    if ticks_without_attack > TICKS_BEFORE_HEAL && lost_quarters(ctx) > 0 {
        cast::do_cast(ctx.world, baium, Some(baium), BAIUM_HEAL, 1);
    }
    ctx.start_script_timer("CHECK_ATTACK", MINUTE_MS, baium, 0, false);
}

fn give_up_fight(ctx: &mut QuestCtx) {
    ctx.cancel_script_timers("CHECK_ATTACK");
    ctx.cancel_script_timers("SELECT_TARGET");
    ctx.cancel_script_timers("TURN_ARCHANGELS");
    clear_roof(ctx);
    // He can be off the roof for a moment.
    if let Some(baium) = grand_boss::find_alive(ctx.world, BAIUM) {
        ctx.delete_npc_oid(baium);
    }
    spawn_statue(ctx.world);
}

fn clear_roof(ctx: &mut QuestCtx) {
    for oid in npcs_on_roof(ctx.world, false) {
        ctx.delete_npc_oid(oid);
    }
    for player in players_in_zone(ctx.world, ROOF_ZONE) {
        exit_roof(ctx.world, player);
    }
}

/// `refreshAiParams`.
fn remember_threat(ctx: &mut QuestCtx, creature: i32, danger: i64, aggro: i64) {
    let hate = danger + i64::from(ctx.roll(3000));
    let threats = &mut ctx.world.baium.threats;
    threats.remember(creature, hate, aggro + 1000);
}

fn pick_target(ctx: &mut QuestCtx) -> Option<i32> {
    let mut threats = ctx.world.baium.threats;
    threats.forget_unreachable(ctx.world, ctx.npc, MAX_TARGET_DISTANCE);
    let mut most_hated = 0;
    for slot in 1..threats.0.len() {
        if threats.0[slot].hate > threats.0[most_hated].hate {
            most_hated = slot;
        }
    }
    let target = threats.take_target(ctx.world, most_hated);
    ctx.world.baium.threats = threats;
    target
}

/// `manageSkills`.
fn cast_next_skill(ctx: &mut QuestCtx) {
    let baium = ctx.npc;
    let has_core_ai = ctx
        .world
        .objects
        .get_component::<Npc>(&baium)
        .is_some_and(|npc| !npc.core_ai_disabled);
    let last_attack_tick = ctx.world.baium.last_attack_on_baium_tick;
    if !has_core_ai
        || ctx.world.objects.has_component::<Casting>(&baium)
        || !is_in_combat(ctx.world, baium, last_attack_tick)
    {
        return;
    }
    if let Some(target) = pick_target(ctx) {
        let skill = pick_skill(ctx);
        cast::do_cast(ctx.world, baium, Some(target), skill, 1);
    }
}

fn pick_skill(ctx: &QuestCtx) -> i32 {
    let special_skills: &[i32] = match lost_quarters(ctx) {
        0 => &[ENERGY_WAVE, EARTHQUAKE],
        1 => &[GROUP_HOLD, ENERGY_WAVE, EARTHQUAKE],
        _ => &[THUNDERBOLT, GROUP_HOLD, ENERGY_WAVE, EARTHQUAKE],
    };
    let mut special_skills = special_skills.iter().copied();
    special_skills
        .find(|_| ctx.roll(100) < 10)
        .unwrap_or(NORMAL_ATTACK)
}

fn on_archangel_attacked(ctx: &mut QuestCtx) {
    let (archangel, attacker) = (ctx.npc, ctx.player);
    ctx.world.baium.damage_to_archangels += ctx.attack_damage();
    if ctx.roll(100) < 10 {
        let most_hated = most_hated(ctx.world, archangel).filter(|&oid| {
            within_3d(ctx.world, archangel, oid, ARCHANGEL_SIGHT_RANGE)
                && is_on_roof(ctx.world, oid)
        });
        let target = most_hated.or(Some(attacker).filter(|&oid| is_on_roof(ctx.world, oid)));
        if target.is_some() {
            cast::do_cast(ctx.world, archangel, target, SPEAR_ATTACK, 1);
        }
    }
    if ctx.roll(100) < 5 && lost_quarters(ctx) >= 2 {
        cast::do_cast(ctx.world, archangel, Some(archangel), ANGEL_HEAL, 1);
    }
}

/// The buttons of `//grandboss`. Returns what the GM is told.
pub(crate) fn obey_admin(world: &mut World, order: AdminOrder) -> Option<&'static str> {
    let status = status_of(world);
    let mut ctx = script_ctx(world, 0)?;
    match order {
        AdminOrder::Respawn if status == status::DEAD => {
            ctx.cancel_script_timers("CLEAR_ZONE");
            grand_boss::handle_grand_boss_respawn(ctx.world, BAIUM);
            None
        }
        AdminOrder::Respawn => Some("Baium: You cannot respawn Baium while Baium is alive!"),
        AdminOrder::DespawnMinions if status == status::IN_FIGHT => {
            for oid in npcs_on_roof(ctx.world, false) {
                if npc::npc_id_of(ctx.world, oid) == Some(ARCHANGEL) {
                    ctx.delete_npc_oid(oid);
                }
            }
            Some("Baium: All archangels has been deleted!")
        }
        AdminOrder::DespawnMinions => Some("Baium: You cannot despawn archangels right now!"),
        AdminOrder::AbortFight if status == status::IN_FIGHT => {
            give_up_fight(&mut ctx);
            Some("Baium: Aborting fight!")
        }
        AdminOrder::SkipWaiting | AdminOrder::AbortFight => {
            Some("Baium: You cannot abort attack right now!")
        }
    }
}

pub struct Baium;

impl QuestScript for Baium {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Baium"
    }
    fn html_dir(&self) -> &'static str {
        "ai/bosses/Baium"
    }
    fn start_npcs(&self) -> &[i32] {
        &[ANGELIC_VORTEX, TELEPORT_CUBE, STATUE]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[ANGELIC_VORTEX, TELEPORT_CUBE, STATUE]
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[ANGELIC_VORTEX]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[BAIUM, ARCHANGEL]
    }
    fn spell_finished_npcs(&self) -> &[i32] {
        &[BAIUM]
    }
    fn creature_see_npcs(&self) -> &[i32] {
        &[BAIUM]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        Some("31862.html".to_string())
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        match (event, ctx.npc_id) {
            ("31862-04.html", ANGELIC_VORTEX) => Some(event.to_string()),
            ("ENTER", ANGELIC_VORTEX) => enter_roof(ctx),
            ("EXIT", TELEPORT_CUBE) => {
                exit_roof(ctx.world, ctx.player);
                None
            }
            ("WAKE_UP", STATUE) => {
                wake_up(ctx);
                None
            }
            _ => None,
        }
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let baium = ctx.npc;
        match name {
            "MANAGE_EARTHQUAKE" => shake_roof(ctx),
            "SOCIAL_ACTION" => {
                show_to_roof(ctx.world, &social_action(baium, 3));
                ctx.start_script_timer("STRIKE_VICTIM", 7300, baium, 0, false);
            }
            "STRIKE_VICTIM" => strike_victim(ctx),
            "SPAWN_ARCHANGEL" => start_fight(ctx),
            "TURN_ARCHANGELS" => turn_archangels(ctx),
            "SELECT_TARGET" => select_archangel_target(ctx),
            "CHECK_ATTACK" => check_attack(ctx),
            "CLEAR_ZONE" => clear_roof(ctx),
            "MANAGE_SKILLS" => cast_next_skill(ctx),
            _ => {}
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let (npc, player) = (ctx.npc, ctx.player);
        ctx.world.baium.last_attack_tick = ctx.world.tick;
        if ctx.npc_id == ARCHANGEL {
            on_archangel_attacked(ctx);
            return;
        }
        ctx.world.baium.last_attack_on_baium_tick = ctx.world.tick;
        if !ctx.attack_is_summon() {
            ctx.world.baium.damage_to_baium += ctx.attack_damage();
        }
        if strider_needs_debuff(ctx.world, player) {
            cast::do_cast(ctx.world, npc, Some(player), ANTI_STRIDER, 1);
        }
        let danger = weighted_damage(ctx);
        remember_threat(ctx, player, danger, danger);
        cast_next_skill(ctx);
    }

    /// Baium also remembers the archangels he sees, and fights them.
    fn on_creature_see(&self, ctx: &mut QuestCtx, creature: i32) {
        let is_statue = npc::npc_id_of(ctx.world, creature) == Some(STATUE);
        if is_statue || !is_on_roof(ctx.world, creature) {
            return;
        }
        let is_healer = ctx.player != 0 && ctx.is_in_category("CLERIC_GROUP");
        let aggro = if is_healer {
            [2000, 3000, 6000, 10_000][lost_quarters(ctx)]
        } else {
            1000
        };
        remember_threat(ctx, creature, 10_000, aggro);
        cast_next_skill(ctx);
    }

    fn on_spell_finished(&self, ctx: &mut QuestCtx, _skill_id: i32) {
        // CT_0's script hears nothing of the skills Baium casts on himself.
        if ctx.player == 0 {
            return;
        }
        let baium = ctx.npc;
        ctx.start_script_timer("MANAGE_SKILLS", 1000, baium, 0, false);
        if !is_dead(ctx.world, baium) && !is_on_roof(ctx.world, baium) {
            let (x, y, z) = BAIUM_PLACE;
            npc::relocate_npc(ctx.world, baium, x, y, z, BAIUM_HEADING);
        }
    }
}
