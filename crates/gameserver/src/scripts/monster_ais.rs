//! Small behaviours of monsters, one script each:
//!
//! - `CoupleMonsters`: a beetle avenges its dead partner. It heals and buffs itself and
//!   attacks the killer's target.
//! - `BerserkerMonsters`: members of the same monster clan within 300 of a kill cast Rage
//!   Might, one level stronger each time up to their maximum.
//! - `SelfExplosionMonsters`: some monsters may blow themselves up. The lower their HP, the
//!   more likely.
//! - `SummonPrivatesOnDeath`: some monsters call their minions on the killer when they die.
//! - `SpecialSkillMonsters`: orc overlords below 30 % HP shout and cast their ultimate
//!   buff.
//! - `SeeThroughSilentMove`: these NPCs notice players who use Silent Move.
//! - `HelpHero`: a badly wounded player sometimes gets a hero's help against a Breka Orc
//!   Shaman.
//! - `DaggerBackAttack`: scouts attack a player who turns their back to them.
//! - `AttackLowLevelMonsters`: fighting monsters switch to a nearby player 15 or more
//!   levels below them.
//! - `WarriorShouts`: a few named bandits shout when they spawn, now and then while alive,
//!   and sometimes when they die.
//! - `CorpseRaisers`: necromancers in the Forest of the Dead turn corpses into undead that
//!   fight for them.

use crate::game_loop::npc::minions::MinionOf;
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::components::combat::Casting;
use crate::model::components::space::Position;
use crate::model::components::stats::Vitals;
use crate::model::npc::{AggroList, Npc, NpcAi, NpcIntention};
use crate::world::World;

fn vitals(world: &World, oid: i32) -> Option<Vitals> {
    world.objects.get_component::<Vitals>(&oid).cloned()
}

pub(crate) fn is_dead(world: &World, oid: i32) -> bool {
    vitals(world, oid).is_none_or(|v| v.dead)
}

fn pos(world: &World, oid: i32) -> Option<(f64, f64, f64)> {
    world
        .objects
        .get_component::<Position>(&oid)
        .map(|p| (f64::from(p.x), f64::from(p.y), f64::from(p.z)))
}

pub(crate) fn distance_3d(world: &World, a: i32, b: i32) -> f64 {
    match (pos(world, a), pos(world, b)) {
        (Some((ax, ay, az)), Some((bx, by, bz))) => {
            ((ax - bx).powi(2) + (ay - by).powi(2) + (az - bz).powi(2)).sqrt()
        }
        _ => f64::MAX,
    }
}

fn distance_2d(world: &World, a: i32, b: i32) -> f64 {
    match (pos(world, a), pos(world, b)) {
        (Some((ax, ay, _)), Some((bx, by, _))) => (ax - bx).hypot(ay - by),
        _ => f64::MAX,
    }
}

pub(crate) fn npc_id_of(world: &World, oid: i32) -> Option<i32> {
    world.objects.get_component::<Npc>(&oid).map(|n| n.npc_id)
}

fn script_value(world: &World, oid: i32) -> i32 {
    world
        .objects
        .get_component::<Npc>(&oid)
        .map_or(0, |n| n.script_value)
}

fn set_script_value(world: &mut World, oid: i32, value: i32) {
    if let Some(n) = world.objects.get_component_mut::<Npc>(&oid) {
        n.script_value = value;
    }
}

/// The skill that the NPC's template names in this parameter, as id and level.
fn param_skill(world: &World, oid: i32, name: &str) -> Option<(i32, i32)> {
    let npc_id = npc_id_of(world, oid)?;
    world
        .data
        .npc_data
        .get(npc_id)?
        .ai_skill_params
        .get(name)
        .copied()
}

fn is_fighting(world: &World, oid: i32) -> bool {
    world
        .objects
        .get_component::<NpcAi>(&oid)
        .is_some_and(|ai| ai.intention == NpcIntention::Attack)
        || world.objects.has_component::<Casting>(&oid)
}

/// The living creatures around the NPC.
pub(crate) fn creatures_in_range(world: &mut World, oid: i32, range: f64) -> Vec<i32> {
    crate::game_loop::space::visible_creatures(world, oid)
        .into_iter()
        .filter(|&c| distance_3d(world, oid, c) <= range)
        .collect()
}

fn is_player(world: &World, oid: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::Player>(&oid)
        .is_some()
}

/// Adds hate for the target and makes the NPC attack. It always attacks the creature it
/// hates most.
pub(crate) fn attack(world: &mut World, npc: i32, target: i32, hate: f64) {
    crate::game_loop::npc::minions::add_hate(world, npc, target, hate);
    crate::game_loop::npc::ai::set_attack_intention(world, npc);
}

// CoupleMonsters

const CHAKRAM_BEETLE: i32 = 21432;
const JAMADHR_BEETLE: i32 = 21433;
const PARTNER_RANGE: f64 = 100.0;
const EVENT_SELF_BUFF: &str = "SELF_BUFF";

pub struct CoupleMonsters;

/// The hit time of the cast if it started.
fn cast_on_self(ctx: &mut QuestCtx, oid: i32, holder: Option<(i32, i32)>) -> Option<i32> {
    let (skill_id, level) = holder?;
    let hit_time = crate::game_loop::skills::skill_by_id(ctx.world, skill_id, level)?.hit_time;
    ctx.npc_cast(oid, oid, skill_id, level).then_some(hit_time)
}

fn avenge(ctx: &mut QuestCtx, partner: i32, fallen: i32) {
    if is_dead(ctx.world, partner) || distance_3d(ctx.world, partner, fallen) >= PARTNER_RANGE {
        return;
    }
    let target = ctx
        .world
        .objects
        .get_component::<AggroList>(&partner)
        .and_then(|a| a.most_hated());
    let heal = param_skill(ctx.world, partner, "MagicHeal");
    match cast_on_self(ctx, partner, heal) {
        None => {
            let buff = param_skill(ctx.world, partner, "SelfBuff");
            cast_on_self(ctx, partner, buff);
        }
        Some(hit_time) => {
            ctx.start_script_timer(
                EVENT_SELF_BUFF,
                hit_time.max(0) as u64 + 500,
                partner,
                0,
                false,
            );
        }
    }
    if let Some(target) = target {
        crate::game_loop::npc::ai::clear_aggro(ctx.world, partner);
        attack(ctx.world, partner, target, 1000.0);
    }
}

impl QuestScript for CoupleMonsters {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "CoupleMonsters"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/CoupleMonsters"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[CHAKRAM_BEETLE, JAMADHR_BEETLE]
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let npc = ctx.npc;
        if name == EVENT_SELF_BUFF && npc != 0 && !is_dead(ctx.world, npc) {
            let buff = param_skill(ctx.world, npc, "SelfBuff");
            cast_on_self(ctx, npc, buff);
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        for minion in ctx.live_minions(npc) {
            avenge(ctx, minion, npc);
        }
        if let Some(MinionOf(leader)) = ctx.world.objects.get_component::<MinionOf>(&npc).copied() {
            avenge(ctx, leader, npc);
        }
    }
}

// BerserkerMonsters

const RAGE_MIGHT: i32 = 4317;
const CLAN_HELP_RANGE: f64 = 300.0;
/// Each monster and how many times it may roar.
const BERSERKERS: [(i32, i32); 31] = [
    (20086, 3), // Ant Guard
    (20248, 2), // Turak Bugbear
    (20267, 1), // Breka Orc
    (20601, 3), // Tamlin Orc
    (21208, 3), // Hallowed Watchman
    (21212, 4), // Hallowed Sentinel
    (21216, 3), // Overlord of the Holy Lands
    (21220, 4), // Sepulcher Archon
    (21224, 3), // Sepulcher Guardian
    (21228, 2), // Sepulcher Guard
    (21232, 3), // Barrow Guardian
    (21236, 4), // Barrow Sentinel
    (21240, 3), // Barrow Overlord
    (21244, 4), // Crypt Archon
    (21248, 3), // Crypt Guardian
    (21252, 2), // Crypt Guard
    (21269, 3), // Cave Ant
    (21271, 3), // Cave Ant
    (21327, 3), // Ketra Orc Raider
    (21332, 3), // Ketra Orc Lieutenant
    (21336, 1), // Ketra Orc White Captain
    (21339, 3), // Ketra Orc General
    (21340, 1), // Ketra Orc Battalion Commander
    (21353, 3), // Varka Silenos Scout
    (21358, 3), // Varka Silenos Warrior
    (21362, 1), // Varka Silenos Officer
    (21365, 3), // Varka Silenos Great Magus
    (21366, 1), // Varka Silenos General
    (21382, 3), // Mercenary of Destruction
    (21410, 3), // Guardian Scarab
    (21420, 3), // Ashuras
];

fn max_roars(npc_id: i32) -> Option<i32> {
    BERSERKERS.iter().find(|b| b.0 == npc_id).map(|b| b.1)
}

/// Every NPC of a clan a berserker belongs to: their deaths make it roar.
pub fn berserker_kill_ids(npc_data: &crate::data::NpcData) -> Vec<i32> {
    let clans: std::collections::HashSet<&str> = BERSERKERS
        .iter()
        .filter_map(|&(id, _)| npc_data.get(id))
        .flat_map(|t| t.clans.iter().map(String::as_str))
        .collect();
    let mut kill_ids: Vec<i32> = npc_data
        .iter()
        .filter(|t| t.clans.iter().any(|c| clans.contains(c.as_str())))
        .map(|t| t.id)
        .collect();
    kill_ids.sort_unstable();
    kill_ids
}

pub struct BerserkerMonsters {
    kill_ids: Vec<i32>,
}

impl BerserkerMonsters {
    /// `kill_ids`: [`berserker_kill_ids`] of the loaded templates.
    pub fn new(kill_ids: Vec<i32>) -> Self {
        Self { kill_ids }
    }
}

impl QuestScript for BerserkerMonsters {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "BerserkerMonsters"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/BerserkerMonsters"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn kill_npcs(&self) -> &[i32] {
        &self.kill_ids
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        let Some(dead_template) = npc_id_of(ctx.world, npc)
            .and_then(|id| ctx.world.data.npc_data.get(id))
            .cloned()
        else {
            return;
        };
        for berserker in creatures_in_range(ctx.world, npc, CLAN_HELP_RANGE) {
            let Some(id) = npc_id_of(ctx.world, berserker) else {
                continue;
            };
            let Some(max) = max_roars(id) else {
                continue;
            };
            let same_clan = ctx
                .world
                .data
                .npc_data
                .get(id)
                .is_some_and(|t| t.shares_clan_with(&dead_template));
            if is_dead(ctx.world, berserker) || !same_clan {
                continue;
            }
            let roars = script_value(ctx.world, berserker);
            if roars >= max {
                continue;
            }
            ctx.npc_cast(berserker, berserker, RAGE_MIGHT, roars + 1);
            set_script_value(ctx.world, berserker, roars + 1);
        }
    }
}

// SelfExplosionMonsters

const EXPLODERS: [i32; 18] = [
    21376, 21377, 21378, 21379, 21380, 21381, 21382, 21383, 21384, 21385, 21386, 21387, 21388,
    21389, 21390, 21391, 21392, 21393,
];

pub struct SelfExplosionMonsters;

impl QuestScript for SelfExplosionMonsters {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "SelfExplosionMonsters"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/SelfExplosionMonsters"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn attack_npcs(&self) -> &[i32] {
        &EXPLODERS
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        if ctx.roll(100) >= 5 {
            return;
        }
        let npc = ctx.npc;
        let Some(v) = vitals(ctx.world, npc) else {
            return;
        };
        let hp_percent = (v.cur_hp / f64::from(v.max_hp.max(1)) * 100.0) as i32;
        if 10 - hp_percent / 10 <= ctx.roll(100) {
            return;
        }
        if let Some((skill, level)) = param_skill(ctx.world, npc, "SelfExplosion") {
            ctx.npc_cast(npc, npc, skill, level);
        }
    }
}

const PRIVATE_SUMMONERS: [i32; 6] = [21652, 21653, 21654, 21655, 21656, 21657];

pub struct SummonPrivatesOnDeath;

impl QuestScript for SummonPrivatesOnDeath {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "SummonPrivatesOnDeath"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/SummonPrivatesOnDeath"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn kill_npcs(&self) -> &[i32] {
        &PRIVATE_SUMMONERS
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        let Some(template) = npc_id_of(ctx.world, npc)
            .and_then(|id| ctx.world.data.npc_data.get(id))
            .cloned()
        else {
            return;
        };
        if ctx.roll(100) >= template.ai_param_i32("SummonPrivateRate", 0) {
            return;
        }
        let summon = crate::game_loop::servitor::pet_of(ctx.world, ctx.player)
            .or_else(|| crate::game_loop::servitor::servitor_of(ctx.world, ctx.player));
        let attacker = match summon {
            Some(summon) if ctx.attack_is_summon() => summon,
            _ => ctx.player,
        };
        let Some((x, y, z)) = ctx.object_pos(npc) else {
            return;
        };
        let heading = ctx.npc_heading(npc);
        for minion in template.minions.iter().filter(|m| m.group == "Privates") {
            for _ in 0..minion.count {
                if let Some(spawned) = ctx.add_spawn(minion.npc_id, x, y, z + 20, heading, false, 0)
                {
                    ctx.npc_set_running(spawned);
                    attack(ctx.world, spawned, attacker, 500.0);
                }
            }
        }
    }
}

// SpecialSkillMonsters

const OVERLORDS: [i32; 5] = [20270, 20495, 20588, 20778, 21116];
const ULTIMATE_BUFF: i32 = 4318;
const OVERLORD_SHOUTS: [&str; 4] = [
    "Dear ultimate power!!!",
    "I never thought I'd use this against a novice!",
    "You won't take me down easily.",
    "The battle has just begun!",
];

pub struct SpecialSkillMonsters;

impl QuestScript for SpecialSkillMonsters {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "SpecialSkillMonsters"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/SpecialSkillMonsters"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn attack_npcs(&self) -> &[i32] {
        &OVERLORDS
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        let Some(v) = vitals(ctx.world, npc) else {
            return;
        };
        if v.cur_hp > f64::from(v.max_hp) * 0.3
            || ctx.roll(100) >= 10
            || ctx.is_affected_by_skill(npc, ULTIMATE_BUFF)
        {
            return;
        }
        let shout = OVERLORD_SHOUTS[ctx.roll(OVERLORD_SHOUTS.len() as i32) as usize];
        ctx.broadcast_npc_text(npc, shout);
        ctx.npc_cast(npc, npc, ULTIMATE_BUFF, 1);
    }
}

const SILENT_MOVE_SEERS: [i32; 11] = [
    18001, 18002, 22199, 22215, 22216, 22217, 29009, 29010, 29011, 29012, 29013,
];

pub struct SeeThroughSilentMove;

impl QuestScript for SeeThroughSilentMove {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "SeeThroughSilentMove"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/SeeThroughSilentMove"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn spawn_npcs(&self) -> &[i32] {
        &SILENT_MOVE_SEERS
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let attackable = npc_id_of(ctx.world, ctx.npc)
            .and_then(|id| ctx.world.data.npc_data.get(id))
            .is_some_and(|t| t.is_monster());
        if attackable && let Some(n) = ctx.world.objects.get_component_mut::<Npc>(&ctx.npc) {
            n.see_through_silent_move = true;
        }
    }
}

// HelpHero

const BREKA_ORC_SHAMAN: i32 = 20269;
const HERO_TIMER: &str = "HERO_SAY";
const HERO_DESPAWN_MS: u64 = 15000;
const HERO_SAY_DELAY_MS: u64 = 8000;
const HERO_MESSAGES: [&str; 7] = [
    "Your treatment of weaklings is unforgivable!",
    "I'm here to help you! Hi yah!",
    "Justice will be served!",
    "On to immortal glory!",
    "Justice always avenges the powerless!",
    "Are you hurt? Hang in there, we've almost got them!",
    "Why should I tell you my name, you creep!?",
];

pub struct HelpHero;

impl QuestScript for HelpHero {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "HelpHero"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/HelpHero"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[BREKA_ORC_SHAMAN]
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let npc = ctx.npc;
        if name == HERO_TIMER && npc != 0 && !is_dead(ctx.world, npc) {
            let line = HERO_MESSAGES[ctx.roll(HERO_MESSAGES.len() as i32) as usize];
            ctx.broadcast_npc_text(npc, line);
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let player = ctx.player;
        let Some(pv) = vitals(ctx.world, player) else {
            return;
        };
        if ctx.attack_is_summon() || pv.cur_hp >= f64::from(pv.max_hp) * 0.2 || ctx.roll(100) >= 3 {
            return;
        }
        let npc = ctx.npc;
        let Some(hero_id) = npc_id_of(ctx.world, npc)
            .and_then(|id| ctx.world.data.npc_data.get(id))
            .map(|t| t.ai_param_i32("HelpHeroSilhouette", 0))
        else {
            return;
        };
        let Some((x, y, z)) = ctx.object_pos(npc) else {
            return;
        };
        let Some(hero) = ctx.add_spawn(hero_id, x + 80, y + 80, z, 0, false, HERO_DESPAWN_MS)
        else {
            return;
        };
        attack(ctx.world, hero, npc, 1000.0);
        if let Some((skill, level)) = param_skill(ctx.world, hero, "HeroSkill") {
            ctx.npc_cast(hero, npc, skill, level);
        }
        ctx.start_script_timer(HERO_TIMER, HERO_SAY_DELAY_MS, hero, 0, false);
    }
}

// DaggerBackAttack

const BACKSTABBERS: [i32; 7] = [20084, 20267, 20551, 20600, 20681, 21109, 21112];
const BACKSTAB_RANGE: f64 = 100.0;

pub struct DaggerBackAttack;

impl QuestScript for DaggerBackAttack {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "DaggerBackAttack"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/DaggerBackAttack"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn creature_see_npcs(&self) -> &[i32] {
        &BACKSTABBERS
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_creature_see(&self, ctx: &mut QuestCtx, creature: i32) {
        let npc = ctx.npc;
        if !is_player(ctx.world, creature) || is_dead(ctx.world, npc) {
            return;
        }
        if is_fighting(ctx.world, npc)
            || ctx.roll(100) >= 50
            || distance_2d(ctx.world, npc, creature) > BACKSTAB_RANGE
        {
            return;
        }
        let behind = crate::game_loop::combat::position_of(ctx.world, npc, creature)
            == crate::model::movement::Position::Back;
        if !behind {
            return;
        }
        let name = ctx
            .world
            .objects
            .get_component::<crate::model::Player>(&creature)
            .map(|p| p.name.clone())
            .unwrap_or_default();
        let line = match ctx.roll(4) {
            0 => format!("{name}! Watch your back!!!"),
            1 => format!("{name}! Watch your back!"),
            2 => "Your rear is practically unguarded!".to_string(),
            _ => "How dare you turn your back on me!".to_string(),
        };
        ctx.broadcast_npc_text(npc, &line);
        attack(ctx.world, npc, creature, 200.0);
    }
}

// AttackLowLevelMonsters

const LOW_LEVEL_HUNTERS: [i32; 18] = [
    20621, 20623, 20627, 20812, 20815, 20817, 20821, 20826, 20828, 20830, 20985, 21066, 21067,
    21070, 21085, 21086, 21088, 21090,
];
const LOOK_AROUND: &str = "LOOK_AROUND";
const LOOK_AROUND_MS: u64 = 7000;
const LOOK_AROUND_RANGE: f64 = 300.0;
const LEVEL_GAP: i32 = 15;

pub struct AttackLowLevelMonsters;

impl QuestScript for AttackLowLevelMonsters {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "AttackLowLevelMonsters"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/AttackLowLevelMonsters"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn attack_npcs(&self) -> &[i32] {
        &LOW_LEVEL_HUNTERS
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let npc = ctx.npc;
        if name != LOOK_AROUND
            || npc == 0
            || is_dead(ctx.world, npc)
            || !is_fighting(ctx.world, npc)
        {
            return;
        }
        let npc_level = ctx.npc_level();
        let target = creatures_in_range(ctx.world, npc, LOOK_AROUND_RANGE)
            .into_iter()
            .find(|&c| {
                ctx.world
                    .objects
                    .get_component::<crate::model::Player>(&c)
                    .is_some_and(|p| p.level + LEVEL_GAP < npc_level)
            });
        if let Some(target) = target {
            crate::game_loop::npc::ai::clear_aggro(ctx.world, npc);
            ctx.npc_set_running(npc);
            attack(ctx.world, npc, target, 700.0);
        }
        ctx.start_script_timer(LOOK_AROUND, LOOK_AROUND_MS, npc, 0, false);
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        if !ctx
            .world
            .script_timers
            .contains_key(&(self.name(), LOOK_AROUND.to_string(), npc, 0))
        {
            ctx.start_script_timer(LOOK_AROUND, LOOK_AROUND_MS, npc, 0, false);
        }
    }
}

// WarriorShouts

const SHOUTERS: [i32; 5] = [20376, 20398, 20520, 20522, 20738];
const SHOUT_TIMER: &str = "SHOUT";
const SHOUT_PERIOD_MS: u64 = 10000;
/// The `ShoutMsg1`..`ShoutMsg4` npc parameters name these lines.
const SHOUT_TEXTS: [(i32, &str); 20] = [
    (
        1000092,
        "The sparkling mithril of the midget Dwarfs and their pretty treasures! I'll get them all!",
    ),
    (
        1000093,
        "Where are all the fearful midgets and sparkling things?",
    ),
    (1000094, "Hand over your pretty treasures!"),
    (1000095, "Hey! You should have run away!"),
    (1000099, "Ta-da! Utanka has returned!"),
    (
        1000100,
        "Wah, ha, ha, ha! Utanka has taken over this island today!",
    ),
    (1000101, "Whew! He's quite a guy!"),
    (
        1000102,
        "How exasperating and unfair to have things happen in such a meaningless way like this...",
    ),
    (
        1000103,
        "This world should be filled with fear and sadness...",
    ),
    (1000104, "I won't forgive the world that cursed me!"),
    (1000105, "I'll make everyone feel the same suffering as me!"),
    (
        1000106,
        "I'll give you a curse that you'll never be able to remove forever!",
    ),
    (
        1000142,
        "I will never forgive the Pixy Murika... that is trying to... kill us!",
    ),
    (
        1000143,
        "Attack all the dull and stupid followers of Murika!",
    ),
    (1000144, "I didn't have any idea about such ambitions!"),
    (1000145, "This is not the end... It's just the beginning."),
    (1000154, "Hail Varika!!"),
    (1000155, "Nobody can stop us!"),
    (1000156, "You move slowly!"),
    (1000157, "Varika! Go first!"),
];

fn shout_param(world: &World, npc: i32, parameter: &str) -> i32 {
    npc_id_of(world, npc)
        .and_then(|id| world.data.npc_data.get(id))
        .map_or(0, |t| t.ai_param_i32(parameter, 0))
}

fn shout(world: &World, npc: i32, parameter: &str) {
    let id = shout_param(world, npc, parameter);
    if let Some((_, text)) = SHOUT_TEXTS.iter().find(|t| t.0 == id) {
        crate::game_loop::npc::say::npc_shout_text(world, npc, text);
    }
}

/// Whether the creature is still in its combat stance.
pub(super) fn in_combat(world: &World, oid: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::components::combat::AttackState>(&oid)
        .is_some_and(|a| a.stance_until_tick > world.tick)
}

pub struct WarriorShouts;

impl QuestScript for WarriorShouts {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "WarriorShouts"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/WarriorShouts"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn spawn_npcs(&self) -> &[i32] {
        &SHOUTERS
    }
    fn kill_npcs(&self) -> &[i32] {
        &SHOUTERS
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let npc = ctx.npc;
        if name != SHOUT_TIMER || npc == 0 {
            return;
        }
        if is_dead(ctx.world, npc) {
            ctx.cancel_script_timer(SHOUT_TIMER, npc, 0);
            return;
        }
        if in_combat(ctx.world, npc) {
            if ctx.roll(100) < 10 {
                shout(ctx.world, npc, "ShoutMsg3");
            }
        } else if ctx.roll(1000) < 17 {
            shout(ctx.world, npc, "ShoutMsg2");
        }
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        shout(ctx.world, npc, "ShoutMsg1");
        if shout_param(ctx.world, npc, "ShoutMsg2") > 0
            || shout_param(ctx.world, npc, "ShoutMsg3") > 0
        {
            ctx.start_script_timer(SHOUT_TIMER, SHOUT_PERIOD_MS, npc, 0, true);
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        ctx.cancel_script_timer(SHOUT_TIMER, npc, 0);
        if ctx.roll(100) < 30 {
            shout(ctx.world, npc, "ShoutMsg4");
        }
    }
}

// CorpseRaisers

/// They use up the corpses of monsters. The other two raise undead where a player has fallen,
/// and the body of the player stays.
const RAISERS_OF_MONSTERS: [i32; 4] = [21557, 21563, 21572, 21583];
const CORPSE_RAISERS: [i32; 6] = [21557, 21563, 21572, 21583, 21596, 21599];
const RAISE_TIMER: &str = "RAISE_CORPSE";
const RAISE_PERIOD_MS: u64 = 5000;
const HATE_OF_RAISED: f64 = 1000.0;

pub struct CorpseRaisers;

impl QuestScript for CorpseRaisers {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "CorpseRaisers"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/CorpseRaisers"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn spawn_npcs(&self) -> &[i32] {
        &CORPSE_RAISERS
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        ctx.start_script_timer(RAISE_TIMER, RAISE_PERIOD_MS, ctx.npc, 0, true);
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let raiser = ctx.npc;
        if name != RAISE_TIMER {
            return;
        }
        if is_dead(ctx.world, raiser) {
            ctx.cancel_script_timer(RAISE_TIMER, raiser, 0);
            return;
        }
        let enemy = ctx.world.objects.get_component::<AggroList>(&raiser);
        let Some(enemy) = enemy.and_then(AggroList::most_hated) else {
            return;
        };
        let raises_monsters = RAISERS_OF_MONSTERS.contains(&ctx.npc_id);
        let (range, chance) = if raises_monsters {
            (200.0, 30)
        } else {
            (100.0, 50)
        };
        for corpse in corpses_in_range(ctx.world, raiser, range) {
            let is_monster = npc_id_of(ctx.world, corpse).is_some();
            if is_monster != raises_monsters || ctx.roll(100) >= chance {
                continue;
            }
            raise_undead(ctx.world, raiser, corpse, enemy);
            if is_monster {
                use_up_corpse(ctx, corpse);
            }
        }
    }
}

fn corpses_in_range(world: &World, oid: i32, range: f64) -> Vec<i32> {
    let Some(region) = crate::game_loop::space::position::region_cell_of(world, oid) else {
        return Vec::new();
    };
    let mut corpses: Vec<i32> = world
        .players_visible_from(region)
        .chain(world.npcs_visible_from(region))
        .filter(|&other| other != oid)
        .filter(|&other| vitals(world, other).is_some_and(|v| v.dead))
        .filter(|&other| distance_3d(world, oid, other) <= range)
        .collect();
    corpses.sort_unstable();
    corpses
}

/// A necromancer who is casting another spell uses the corpse without showing it.
fn use_up_corpse(ctx: &mut QuestCtx, corpse: i32) {
    let raiser = ctx.npc;
    let spell = param_skill(ctx.world, raiser, "ClearCorpse")
        .filter(|_| !ctx.world.objects.has_component::<Casting>(&raiser));
    let is_shown = spell.is_some_and(|(skill, level)| {
        crate::game_loop::npc::ai::stop_npc(ctx.world, raiser);
        ctx.npc_cast(raiser, corpse, skill, level)
    });
    if !is_shown {
        crate::game_loop::npc::handle_npc_decay(ctx.world, corpse);
    }
}

fn raise_undead(world: &mut World, raiser: i32, corpse: i32, enemy: i32) {
    let Some(place) = world.objects.get_component::<Position>(&corpse).copied() else {
        return;
    };
    let undead = npc_id_of(world, raiser)
        .and_then(|id| world.data.npc_data.get(id))
        .map_or(0, |template| template.ai_param_i32("SummonPrivate", 0));
    let raised = crate::game_loop::npc::minions::spawn_minion_at(world, raiser, undead, place);
    if let Some(raised) = raised {
        attack(world, raised, enemy, HATE_OF_RAISED);
    }
}
