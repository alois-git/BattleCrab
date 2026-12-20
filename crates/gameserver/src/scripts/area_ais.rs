//! Small CT_0 area AIs from `dist/game/data/scripts/ai`:
//!
//! - `SummonPc` (`areas/CrumaTower`): Porta and Perum pull a distant attacker
//!   to themselves.
//! - `GatekeeperZombie` (`areas/PaganTemple`): sends players below level 73
//!   without a Pagan's Mark back to Rune.
//! - `PastureRaiders` (`areas/BeastFarm`): raiders flee when one of their
//!   clan dies nearby.
//! - `SplendorNinjas` (`areas/Rune/ValleyOfSaints`): the ninjas split in two
//!   when struck and slip back to their post when left alone.
//! - `Gordon` (`others`): the patrolling raid boss hunts cursed-weapon
//!   wielders and does not walk back to his spawn.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::npc::{AggroList, Npc, NpcAi, NpcIntention};
use crate::scripts::monster_ais::{attack, creatures_in_range, distance_3d, is_dead, npc_id_of};

// ---------------------------------------------------------------------------
// SummonPc
// ---------------------------------------------------------------------------

const PORTA: i32 = 20213;
const PERUM: i32 = 20221;
const SUMMON_PC: i32 = 4161;
const ATTACKED: &str = "attacked";

pub struct SummonPc;

impl SummonPc {
    /// `npc.setTarget(attacker); npc.doCast(SUMMON_PC)`, remembered when it
    /// starts (it needs the MP, the HP and no reuse delay).
    fn summon(ctx: &mut QuestCtx, attacker: i32) {
        let npc = ctx.npc;
        if ctx.npc_cast(npc, attacker, SUMMON_PC, 1) {
            ctx.set_npc_var_int(ATTACKED, 1);
        }
    }
}

impl QuestScript for SummonPc {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "SummonPc"
    }
    fn html_dir(&self) -> &'static str {
        "ai/areas/CrumaTower"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[PORTA, PERUM]
    }
    fn spell_finished_npcs(&self) -> &[i32] {
        &[PORTA, PERUM]
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let chance = ctx.roll(100);
        let attacked = ctx.npc_var_int(ATTACKED) != 0;
        let (npc, attacker) = (ctx.npc, ctx.player);
        let distance = distance_3d(ctx.world, npc, attacker);
        if distance > 300.0 && !attacked {
            if chance < 50 {
                Self::summon(ctx, attacker);
            }
        } else if distance > 100.0 && !attacked {
            let most_hated = ctx.world.objects.get_component::<AggroList>(&npc).and_then(|a| a.most_hated());
            if let Some(most_hated) = most_hated
                && ((most_hated == attacker && chance < 50) || chance < 10)
            {
                Self::summon(ctx, attacker);
            }
        }
    }

    fn on_spell_finished(&self, ctx: &mut QuestCtx, skill_id: i32) {
        let npc = ctx.npc;
        if skill_id != SUMMON_PC || ctx.player == 0 || is_dead(ctx.world, npc) || ctx.npc_var_int(ATTACKED) == 0 {
            return;
        }
        if let Some((x, y, z)) = ctx.object_pos(npc) {
            ctx.teleport_to(x, y, z);
        }
        ctx.set_npc_var_int(ATTACKED, 0);
    }
}

// ---------------------------------------------------------------------------
// GatekeeperZombie
// ---------------------------------------------------------------------------

const GATEKEEPER_ZOMBIE: i32 = 22136;
const PAGAN_MARK: i32 = 8067;
const PAGAN_MAX_LEVEL: i32 = 73;
const PAGAN_PARTY_RANGE: f64 = 1500.0;
const RUNE_TOWNSHIP: (i32, i32, i32) = (43797, -48141, -792);

pub struct GatekeeperZombie;

/// `isIntruder` for `player`, then the trip to Rune for one.
fn expel_if_intruder(ctx: &mut QuestCtx, player: i32) {
    let own = ctx.retarget(player);
    if ctx.player_level() < PAGAN_MAX_LEVEL && ctx.quest_items_count(PAGAN_MARK) == 0 {
        let (x, y, z) = RUNE_TOWNSHIP;
        ctx.teleport_to(x, y, z);
    }
    ctx.retarget(own);
}

impl QuestScript for GatekeeperZombie {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "GatekeeperZombie"
    }
    fn html_dir(&self) -> &'static str {
        "ai/areas/PaganTemple"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[GATEKEEPER_ZOMBIE]
    }
    fn creature_see_npcs(&self) -> &[i32] {
        &[GATEKEEPER_ZOMBIE]
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    /// The sight sweep here only reports players; Java also catches a summon
    /// and sends its owner.
    fn on_creature_see(&self, ctx: &mut QuestCtx, creature: i32) {
        if ctx.world.objects.get_component::<crate::model::Player>(&creature).is_some() {
            expel_if_intruder(ctx, creature);
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let Some(members) = ctx.party_members_of(ctx.player) else {
            return;
        };
        let npc = ctx.npc;
        for member in members {
            if distance_3d(ctx.world, npc, member) <= PAGAN_PARTY_RANGE {
                expel_if_intruder(ctx, member);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// PastureRaiders
// ---------------------------------------------------------------------------

const PASTURE_CLAN: [i32; 8] = [21443, 21444, 21445, 21446, 21447, 21448, 21449, 21450];
const PASTURE_RAIDERS: [i32; 4] = [21443, 21446, 21447, 21449];
const PASTURE_HELP_RANGE: f64 = 300.0;
const FLEE_DISTANCE: f64 = 800.0;

pub struct PastureRaiders;

impl QuestScript for PastureRaiders {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "PastureRaiders"
    }
    fn html_dir(&self) -> &'static str {
        "ai/areas/BeastFarm"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn kill_npcs(&self) -> &[i32] {
        &PASTURE_CLAN
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    /// Every raider within 300 runs 800 straight away from the body.
    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        let Some((nx, ny, _)) = ctx.object_pos(npc) else {
            return;
        };
        for raider in creatures_in_range(ctx.world, npc, PASTURE_HELP_RANGE) {
            let is_raider = npc_id_of(ctx.world, raider).is_some_and(|id| PASTURE_RAIDERS.contains(&id));
            if !is_raider || is_dead(ctx.world, raider) {
                continue;
            }
            let Some((rx, ry, rz)) = ctx.object_pos(raider) else {
                continue;
            };
            ctx.npc_set_running(raider);
            let radians = f64::from(ry - ny).atan2(f64::from(rx - nx));
            let to_x = (f64::from(rx) + FLEE_DISTANCE * radians.cos()) as i32;
            let to_y = (f64::from(ry) + FLEE_DISTANCE * radians.sin()) as i32;
            let (x, y, z) = ctx.world.geo.get_valid_location(rx, ry, rz, to_x, to_y, rz);
            ctx.npc_move_to(raider, x, y, z);
        }
    }
}

// ---------------------------------------------------------------------------
// SplendorNinjas
// ---------------------------------------------------------------------------

/// `main form → its other self`.
const OTHER_SELF: [(i32, i32); 3] = [
    (21524, 21525), // Blade of Splendor
    (21531, 21658), // Punishment of Splendor
    (21539, 21540), // Wailing of Splendor
];
const NINJAS: [i32; 6] = [21524, 21531, 21539, 21525, 21658, 21540];
const MAIN_FORMS: [i32; 3] = [21524, 21531, 21539];
const ULTIMATE_EVASION: (i32, i32) = (4103, 2);
const TELEPORT_EFFECT: (i32, i32) = (4671, 1);
const FIRST_TELEPORT_DELAY_MS: u64 = 60000;
const NINJA_INTERVAL_MS: u64 = 300000;

pub struct SplendorNinjas;

fn other_self_of(npc_id: i32) -> Option<i32> {
    OTHER_SELF.iter().find(|o| o.0 == npc_id).map(|o| o.1)
}

impl QuestScript for SplendorNinjas {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "SplendorNinjas"
    }
    fn html_dir(&self) -> &'static str {
        "ai/areas/Rune/ValleyOfSaints"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn spawn_npcs(&self) -> &[i32] {
        &NINJAS
    }
    fn attack_npcs(&self) -> &[i32] {
        &MAIN_FORMS
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let npc = ctx.npc;
        if npc == 0 || is_dead(ctx.world, npc) {
            return;
        }
        let in_combat = ctx.world.objects.get_component::<NpcAi>(&npc).is_some_and(|ai| ai.intention == NpcIntention::Attack);
        match name {
            "DESPAWN" => {
                if in_combat {
                    ctx.start_script_timer("DESPAWN", NINJA_INTERVAL_MS, npc, 0, false);
                } else {
                    ctx.delete_npc();
                }
            }
            "TELEPORT" => {
                if !in_combat {
                    // Only a ninja placed by the spawn data has a post to go
                    // back to; Java finds none for the split-off selves.
                    let post = ctx
                        .world
                        .objects
                        .get_component::<Npc>(&npc)
                        .filter(|n| MAIN_FORMS.contains(&n.npc_id))
                        .map(|n| n.spawn_loc);
                    if let Some((x, y, z)) = post {
                        ctx.npc_teleport(npc, x, y, z);
                    }
                    ctx.npc_cast(npc, npc, TELEPORT_EFFECT.0, TELEPORT_EFFECT.1);
                }
                ctx.start_script_timer("TELEPORT", NINJA_INTERVAL_MS, npc, 0, false);
            }
            _ => {}
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        let script_value = ctx.world.objects.get_component::<Npc>(&npc).map_or(0, |n| n.script_value);
        if script_value != 0 || ctx.roll(100) >= 80 {
            return;
        }
        if let Some(n) = ctx.world.objects.get_component_mut::<Npc>(&npc) {
            n.script_value = 1;
        }
        let Some(other_self) = npc_id_of(ctx.world, npc).and_then(other_self_of) else {
            return;
        };
        let Some((x, y, z)) = ctx.object_pos(npc) else {
            return;
        };
        let (dx, dy) = (ctx.roll(20), ctx.roll(20));
        let heading = ctx.npc_heading(npc);
        if let Some(spawned) = ctx.add_spawn(other_self, x + dx, y + dy, z, heading, false, 0) {
            // `addAttackDesire(spawned, attacker)`.
            let attacker = ctx.player;
            ctx.npc_set_running(spawned);
            attack(ctx.world, spawned, attacker, 999.0);
        }
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        if let Some(n) = ctx.world.objects.get_component_mut::<Npc>(&npc) {
            n.script_value = 0;
        }
        ctx.npc_cast(npc, npc, ULTIMATE_EVASION.0, ULTIMATE_EVASION.1);
        ctx.start_script_timer("TELEPORT", FIRST_TELEPORT_DELAY_MS, npc, 0, false);
        if !MAIN_FORMS.contains(&ctx.npc_id) {
            ctx.start_script_timer("DESPAWN", NINJA_INTERVAL_MS, npc, 0, false);
        }
    }
}

// ---------------------------------------------------------------------------
// Gordon
// ---------------------------------------------------------------------------

const GORDON: i32 = 29095;

pub struct Gordon;

impl QuestScript for Gordon {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Gordon"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/Gordon"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn spawn_npcs(&self) -> &[i32] {
        &[GORDON]
    }
    fn creature_see_npcs(&self) -> &[i32] {
        &[GORDON]
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_creature_see(&self, ctx: &mut QuestCtx, creature: i32) {
        let cursed = ctx
            .world
            .objects
            .get_component::<crate::model::Player>(&creature)
            .is_some_and(|p| p.cursed_weapon_equipped_id != 0);
        if cursed {
            // `addAttackDesire(npc, creature)`.
            let npc = ctx.npc;
            ctx.npc_set_running(npc);
            attack(ctx.world, npc, creature, 999.0);
        }
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        if let Some(n) = ctx.world.objects.get_component_mut::<Npc>(&ctx.npc) {
            n.can_return_to_spawn_point = false;
        }
    }
}
