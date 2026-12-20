//! Small CT_0 combat behaviours from `dist/game/data/scripts/ai/others`, one
//! hook each, no dialogs:
//!
//! - `PolymorphingOnAttack` — a mob wounded into its HP band may shed its
//!   skin into a stronger form.
//! - `PolymorphingAngel` — killing one angel raises its twin.
//! - `TimakOrcTroopLeader` — the leader calls its whole troop, once.
//! - `FleeMonsters` — victims, rabbits and Elpies run from their attacker.
//! - `FairyTrees` — immobile trees that burst into 20 guardians when felled.
//! - `NonLethalableNpcs` — the siege Headquarters and the clan hall bosses
//!   cannot be lethal-blown.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::components::combat::Immobilized;
use crate::model::components::space::Position;
use crate::model::components::stats::Vitals;
use crate::scripts::monster_ais::attack;

/// The creature that struck: the summon when it was the summon, else the
/// player (`isSummon ? attacker.getSummon() : attacker`).
fn attacking_creature(ctx: &QuestCtx) -> i32 {
    if ctx.attack_is_summon() {
        ctx.owner_servitor().or_else(|| ctx.pet_control_object_id()).unwrap_or(ctx.player)
    } else {
        ctx.player
    }
}

/// `addAttackDesire(npc, target)`: running, 999 hate, attacking.
pub(crate) fn add_attack_desire(ctx: &mut QuestCtx, npc: i32, target: i32) {
    ctx.npc_set_running(npc);
    attack(ctx.world, npc, target, 999.0);
}

// ---------------------------------------------------------------------------
// PolymorphingOnAttack
// ---------------------------------------------------------------------------

pub struct PolymorphingOnAttack;

/// A row of Java's `MOBSPAWNS`: the mob changes when its HP percent is
/// strictly between `hp_above` and `hp_below` and the `chance` roll passes.
/// `bark_group` picks the line it says (`None`: silent).
struct Morph {
    from: i32,
    into: i32,
    hp_above: i32,
    hp_below: i32,
    chance: i32,
    bark_group: Option<usize>,
}

const fn morph(from: i32, into: i32, hp_above: i32, hp_below: i32, chance: i32, bark: i32) -> Morph {
    Morph {
        from,
        into,
        hp_above,
        hp_below,
        chance,
        bark_group: if bark < 0 { None } else { Some(bark as usize) },
    }
}

const MORPHS: [Morph; 37] = [
    morph(21258, 21259, -1, 101, 100, -1), // Fallen Orc Shaman -> Sharp Talon Tiger
    morph(21261, 21262, 50, 70, 30, 0),    // Ol Mahum Transcender, 1st stage
    morph(21262, 21263, 30, 50, 20, 1),    // Ol Mahum Transcender, 2nd stage
    morph(21263, 21264, 5, 30, 10, 2),     // Ol Mahum Transcender, 3rd stage
    morph(21265, 21271, 50, 70, 30, 0),    // Cave Ant Larva -> Cave Ant
    morph(21266, 21269, -1, 101, 100, -1), // Cave Ant Larva -> Cave Ant
    morph(21267, 21270, -1, 101, 100, -1), // Cave Ant Larva -> Cave Ant Soldier
    morph(21271, 21272, 30, 50, 20, 1),    // Cave Ant -> Cave Ant Soldier
    morph(21272, 21273, 5, 30, 10, 2),     // Cave Ant Soldier -> Cave Noble Ant
    morph(20832, 21602, 50, 70, 30, 0),    // Zaken's Pikeman, 1st stage
    morph(21602, 21603, 30, 50, 20, 1),    // Zaken's Pikeman, 2nd stage
    morph(20833, 21605, 50, 70, 30, 0),    // Zaken's Archer, 1st stage
    morph(21605, 21606, 30, 50, 20, 1),    // Zaken's Archer, 2nd stage
    morph(20835, 21608, 50, 70, 30, 0),    // Zaken's Seer, 1st stage
    morph(21608, 21609, 30, 50, 20, 1),    // Zaken's Seer, 2nd stage
    morph(20839, 21611, 50, 70, 30, 0),    // Unpleasant Humming, 1st stage
    morph(21611, 21612, 30, 50, 20, 1),    // Unpleasant Humming, 2nd stage
    morph(20840, 21614, 50, 70, 30, 0),    // Death Flyer, 1st stage
    morph(21614, 21615, 30, 50, 20, 1),    // Death Flyer, 2nd stage
    morph(20841, 21617, 50, 70, 30, 0),    // Fiend Archer, 1st stage
    morph(21617, 21618, 30, 50, 20, 1),    // Fiend Archer, 2nd stage
    morph(20842, 21620, 50, 70, 30, 0),    // Musveren, 1st stage
    morph(21620, 21621, 30, 50, 20, 1),    // Musveren, 2nd stage
    morph(20843, 21623, 50, 70, 30, 0),    // Zaken's Royal Guard, 1st stage
    morph(21623, 21624, 30, 50, 20, 1),    // Zaken's Royal Guard, 2nd stage
    morph(20844, 21626, 50, 70, 30, 0),    // Kaim Vanul, 1st stage
    morph(21626, 21627, 30, 50, 20, 1),    // Kaim Vanul, 2nd stage
    morph(20845, 21629, 50, 70, 30, 0),    // Pirate's Zombie Captain, 1st stage
    morph(21629, 21630, 30, 50, 20, 1),    // Pirate's Zombie Captain, 2nd stage
    morph(20846, 21632, 50, 70, 30, 0),    // Doll Blader, 1st stage
    morph(21632, 21633, 30, 50, 20, 1),    // Doll Blader, 2nd stage
    morph(20847, 21635, 50, 70, 30, 0),    // Vale Master, 1st stage
    morph(21635, 21636, 30, 50, 20, 1),    // Vale Master, 2nd stage
    morph(21521, 21522, 50, 70, 30, -1),   // Claws of Splendor
    morph(21527, 21528, 50, 70, 30, -1),   // Anger of Splendor
    morph(21533, 21534, 50, 70, 30, -1),   // Alliance of Splendor
    morph(21537, 21538, 50, 70, 30, -1),   // Fang of Splendor
];
const POLYMORPH_ON_ATTACK_IDS: [i32; 37] = {
    let mut ids = [0; 37];
    let mut i = 0;
    while i < 37 {
        ids[i] = MORPHS[i].from;
        i += 1;
    }
    ids
};
/// Java's `MOBTEXTS`: three lines per stage, one picked at random.
const MORPH_BARKS: [[&str; 3]; 3] = [
    [
        "Enough fooling around. Get ready to die!",
        "You idiot! I've just been toying with you!",
        "Now the fun starts!",
    ],
    [
        "I must admit, no one makes my blood boil quite like you do!",
        "Now the battle begins!",
        "Witness my true power!",
    ],
    ["Prepare to die!", "I'll double my strength!", "You have more skill than I thought!"],
];
const MORPH_SPAWN_LIFT: i32 = 20;

impl QuestScript for PolymorphingOnAttack {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "PolymorphingOnAttack"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn attack_npcs(&self) -> &[i32] {
        &POLYMORPH_ON_ATTACK_IDS
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let Some(morph) = MORPHS.iter().find(|m| m.from == ctx.npc_id) else {
            return;
        };
        // `npc.isSpawned() && !npc.isDead()`.
        let Some(v) = ctx.world.objects.get_component::<Vitals>(&ctx.npc).filter(|v| !v.dead).cloned() else {
            return;
        };
        let hp_percent = (v.cur_hp * 100.0 / f64::from(v.max_hp.max(1))) as i32;
        if hp_percent <= morph.hp_above || hp_percent >= morph.hp_below || ctx.roll(100) >= morph.chance {
            return;
        }
        if let Some(group) = morph.bark_group {
            let barks = MORPH_BARKS[group];
            let line = barks[ctx.roll(barks.len() as i32) as usize];
            ctx.broadcast_npc_text(ctx.npc, line);
        }
        let Some(pos) = ctx.world.objects.get_component::<Position>(&ctx.npc).copied() else {
            return;
        };
        let attacker = attacking_creature(ctx);
        ctx.delete_npc();
        let Some(spawned) = ctx.add_spawn(morph.into, pos.x, pos.y, pos.z + MORPH_SPAWN_LIFT, pos.heading, false, 0)
        else {
            return;
        };
        ctx.npc_set_running(spawned);
        attack(ctx.world, spawned, attacker, 500.0);
    }
}

// ---------------------------------------------------------------------------
// PolymorphingAngel
// ---------------------------------------------------------------------------

pub struct PolymorphingAngel;

/// Java's `ANGELSPAWNS`: the angel that rises where the first one fell.
const ANGEL_SPAWNS: [(i32, i32); 5] = [(20830, 20859), (21067, 21068), (21062, 21063), (20831, 20860), (21070, 21071)];
const ANGEL_IDS: [i32; 5] = [20830, 21067, 21062, 20831, 21070];

impl QuestScript for PolymorphingAngel {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "PolymorphingAngel"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn kill_npcs(&self) -> &[i32] {
        &ANGEL_IDS
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    /// The twin spawns on the corpse and starts running. Java gives it no
    /// hate, so it joins in through its own aggro scan.
    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(&(_, into)) = ANGEL_SPAWNS.iter().find(|(from, _)| *from == ctx.npc_id) else {
            return;
        };
        if let Some(twin) = ctx.spawn_near_npc(into, false) {
            ctx.npc_set_running(twin);
        }
    }
}

// ---------------------------------------------------------------------------
// TimakOrcTroopLeader
// ---------------------------------------------------------------------------

pub struct TimakOrcTroopLeader;

const TIMAK_ORC_TROOP_LEADER: i32 = 20767;
/// Java's `ON_ATTACK_MSG`.
const TIMAK_BARKS: [&str; 4] = [
    "Come out, you children of darkness!",
    "Show yourselves!",
    "Destroy the enemy, my brothers!",
    "Forces of darkness! Follow me!",
];

impl QuestScript for TimakOrcTroopLeader {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "TimakOrcTroopLeader"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[TIMAK_ORC_TROOP_LEADER]
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    /// On a `SummonPrivateRate` roll the leader shouts and calls every
    /// `Privates` entry, once per life (`scriptValue`). Java also waits while
    /// the leader is teleporting; nothing teleports this mob here.
    fn on_attack(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        let Some(template) = ctx.world.data.npc_data.get(ctx.npc_id).cloned() else {
            return;
        };
        let called = ctx.world.objects.get_component::<crate::model::npc::Npc>(&npc).map_or(1, |n| n.script_value);
        if !template.is_monster() || called != 0 {
            return;
        }
        if ctx.roll(100) >= template.ai_param_i32("SummonPrivateRate", 0) {
            return;
        }
        if let Some(n) = ctx.world.objects.get_component_mut::<crate::model::npc::Npc>(&npc) {
            n.script_value = 1;
        }
        let line = TIMAK_BARKS[ctx.roll(TIMAK_BARKS.len() as i32) as usize];
        ctx.broadcast_npc_text(npc, line);
        for private in template.minions.iter().filter(|m| m.group == "Privates") {
            for _ in 0..private.count {
                crate::game_loop::npc::minions::add_minion(ctx.world, npc, private.npc_id);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// FleeMonsters
// ---------------------------------------------------------------------------

pub struct FleeMonsters;

const FLEE_MOBS: [i32; 10] = [18150, 18151, 18152, 18153, 18154, 18155, 18156, 18157, 20002, 20432];
const FLEE_DISTANCE: f64 = 500.0;

impl QuestScript for FleeMonsters {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "FleeMonsters"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn attack_npcs(&self) -> &[i32] {
        &FLEE_MOBS
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    /// Run 500 straight away from whoever struck. Java first calls
    /// `disableCoreAI(true)` so the mob never fights back; here the `MoveTo`
    /// intention keeps the AI from chasing (as with Fear).
    fn on_attack(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        let attacker = attacking_creature(ctx);
        let (Some((nx, ny, nz)), Some((ax, ay, _))) = (ctx.object_pos(npc), ctx.object_pos(attacker)) else {
            return;
        };
        ctx.npc_set_running(npc);
        let radians = f64::from(ny - ay).atan2(f64::from(nx - ax));
        let to_x = (f64::from(nx) + FLEE_DISTANCE * radians.cos()) as i32;
        let to_y = (f64::from(ny) + FLEE_DISTANCE * radians.sin()) as i32;
        let (x, y, z) = ctx.world.geo.get_valid_location(nx, ny, nz, to_x, to_y, nz);
        ctx.npc_move_to(npc, x, y, z);
    }
}

// ---------------------------------------------------------------------------
// FairyTrees
// ---------------------------------------------------------------------------

pub struct FairyTrees;

const FAIRY_TREES: [i32; 4] = [27185, 27186, 27187, 27188];
/// Soul of Tree Guardian.
const SOUL_GUARDIAN: i32 = 27189;
/// Venomous Poison, level 1.
const VENOMOUS_POISON: (i32, i32) = (4243, 1);
const GUARDIAN_COUNT: usize = 20;
const GUARDIAN_LIFETIME_MS: u64 = 30_000;
/// `MIN_DISTANCE`: a tree killed from farther away stays quiet.
const REVENGE_RANGE: f64 = 1500.0;

impl QuestScript for FairyTrees {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "FairyTrees"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn kill_npcs(&self) -> &[i32] {
        &FAIRY_TREES
    }
    fn spawn_npcs(&self) -> &[i32] {
        &FAIRY_TREES
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    /// 20 guardians come out of the stump for 30 seconds, all set on the
    /// killer (or their summon), each with an even chance of opening with
    /// Venomous Poison.
    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !crate::geo::distance::within_3d(ctx.world, ctx.npc, ctx.player, REVENGE_RANGE) {
            return;
        }
        let attacker = attacking_creature(ctx);
        for _ in 0..GUARDIAN_COUNT {
            let Some(guardian) = ctx.spawn_near_npc(SOUL_GUARDIAN, false) else {
                continue;
            };
            ctx.schedule_despawn(guardian, GUARDIAN_LIFETIME_MS);
            add_attack_desire(ctx, guardian, attacker);
            if ctx.roll_bool() {
                ctx.npc_cast(guardian, attacker, VENOMOUS_POISON.0, VENOMOUS_POISON.1);
            }
        }
    }

    /// `setRandomWalking(false); setImmobilized(true)`: `Immobilized` covers
    /// both, since the idle random walk checks it.
    fn on_spawn(&self, ctx: &mut QuestCtx) {
        ctx.world.objects.add_components(&ctx.npc, Immobilized);
    }
}

// ---------------------------------------------------------------------------
// NonLethalableNpcs
// ---------------------------------------------------------------------------

pub struct NonLethalableNpcs;

/// The siege Headquarters and the clan hall siege bosses (Gustav, Nurka,
/// Lidia, Alfred, Giselle).
const NON_LETHALABLE: [i32; 6] = [35062, 35410, 35375, 35629, 35630, 35631];

impl QuestScript for NonLethalableNpcs {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "NonLethalableNpcs"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn spawn_npcs(&self) -> &[i32] {
        &NON_LETHALABLE
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        ctx.world.objects.add_components(&ctx.npc, crate::model::components::combat::NotLethalable);
    }
}
