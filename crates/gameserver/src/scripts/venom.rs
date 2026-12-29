//! CT_0 `ai/areas/Rune/RuneCastle/Venom`: Venom (Benom), the demon kept in
//! the dungeon under Rune Castle. Massymore lets players into his prison while
//! no siege is on. During the siege Venom teleports his attackers around the
//! castle; once a control tower falls he takes the throne. Killed, he stays dead (and Massymore away) until the siege ends.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::components::space::Position;
use std::sync::Mutex;

const RUNE_CASTLE: i32 = 8;
const VENOM: i32 = 29054;
const TELEPORT_CUBE: i32 = 29055;
const DUNGEON_KEEPER: i32 = 35506;

const STATUS_VAR: &str = "VenomStatus";
const ALIVE: i64 = 0;
const DEAD: i64 = 1;

const TARGET_TELEPORTS: [(i32, i32, i32); 12] = [
    (12860, -49158, 976),
    (14878, -51339, 1024),
    (15674, -49970, 864),
    (15696, -48326, 864),
    (14873, -46956, 1024),
    (12157, -49135, -1088),
    (12875, -46392, -288),
    (14087, -46706, -288),
    (14086, -51593, -288),
    (12864, -51898, -288),
    (15538, -49153, -1056),
    (17001, -49149, -1064),
];
const TARGET_TELEPORT_SPREADS: [i32; 12] =
    [650, 100, 100, 100, 100, 650, 200, 200, 200, 200, 200, 650];
const THRONE: (i32, i32, i32) = (11563, -49152, -537);
const DUNGEON: (i32, i32, i32) = (11882, -49216, -3008);
const PRISON_ENTRANCE: (i32, i32, i32) = (12589, -49044, -3008);
const CUBE: (i32, i32, i32) = (12589, -49044, -3008);

const VENOM_STRIKE: i32 = 4993;
const SONIC_STORM: i32 = 4994;
const VENOM_TELEPORT: i32 = 4995;
const RANGE_TELEPORT: i32 = 4996;
const TELEPORT_HOME: i32 = 4222;

const TOWER_CHECK_PERIOD_MS: u64 = 5_000;
const RAID_CHECK_PERIOD_MS: u64 = 10_000;
const CUBE_LIFETIME_MS: u64 = 20 * 60_000;
/// He uses a skill in one of so many hits.
const HITS_PER_TELEPORT: i32 = 625;
const HITS_PER_ATTACK_SKILL: i32 = 250;
const MAX_MARKED_TARGETS: usize = 10;
const RANGE_TELEPORT_RADIUS: i64 = 250;

#[derive(Default)]
struct VenomState {
    venom: i32,
    massymore: i32,
    /// Where `raid_check` brings Venom back to.
    home: (i32, i32, i32),
    siege_under_way: bool,
    standing_towers: i32,
    /// Players who came into his aggro range during the siege; Range
    /// Teleport can take them along.
    marked_targets: Vec<i32>,
}

#[derive(Default)]
pub struct Venom {
    state: Mutex<VenomState>,
}

impl Venom {
    fn state(&self) -> std::sync::MutexGuard<'_, VenomState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl QuestScript for Venom {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Venom"
    }
    fn html_dir(&self) -> &'static str {
        "ai/areas/Rune/RuneCastle/Venom"
    }
    fn start_npcs(&self) -> &[i32] {
        &[DUNGEON_KEEPER, TELEPORT_CUBE]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[DUNGEON_KEEPER, TELEPORT_CUBE]
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[DUNGEON_KEEPER, TELEPORT_CUBE]
    }
    fn spawn_npcs(&self) -> &[i32] {
        &[VENOM, DUNGEON_KEEPER]
    }
    fn spell_finished_npcs(&self) -> &[i32] {
        &[VENOM]
    }
    fn attack_npcs(&self) -> &[i32] {
        &[VENOM]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[VENOM]
    }
    fn aggro_enter_npcs(&self) -> &[i32] {
        &[VENOM]
    }
    fn siege_castles(&self) -> &[i32] {
        &[RUNE_CASTLE]
    }

    fn on_load(&self, ctx: &mut QuestCtx) {
        // Not in CT_0, where nothing ever spawns him (see HANDOFF).
        let (x, y, z) = DUNGEON;
        ctx.add_spawn(VENOM, x, y, z, 0, false, 0);
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        Some(format!("{}.html", ctx.npc_id))
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        match ctx.npc_id {
            TELEPORT_CUBE => {
                let town_point = ctx.roll(i32::MAX) as usize;
                crate::game_loop::combat::death::teleport_to_town(
                    ctx.world, ctx.player, town_point,
                );
            }
            DUNGEON_KEEPER => {
                if is_siege_in_progress(ctx) {
                    return Some("35506-02.html".into());
                }
                let (x, y, z) = PRISON_ENTRANCE;
                ctx.teleport_to(x, y, z);
            }
            _ => {}
        }
        None
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        match name {
            "tower_check" => {
                let towers_left = standing_towers(ctx);
                let towers_before =
                    std::mem::replace(&mut self.state().standing_towers, towers_left);
                if towers_left < towers_before {
                    self.move_venom(ctx, MoveTo::Throne);
                    let massymore = self.state().massymore;
                    crate::game_loop::npc::say::npc_shout_text(
                        ctx.world,
                        massymore,
                        "Oh no! The defenses have failed. It is too dangerous to remain inside the castle. Flee! Every man for himself!",
                    );
                    ctx.cancel_script_timer("tower_check", ctx.npc, 0);
                    ctx.start_script_timer("raid_check", RAID_CHECK_PERIOD_MS, ctx.npc, 0, true);
                }
            }
            "raid_check" => {
                if !in_active_siege_zone(ctx, ctx.npc) {
                    let (x, y, z) = self.state().home;
                    ctx.npc_teleport(ctx.npc, x, y, z);
                }
            }
            "cube_despawn" => ctx.delete_npc(),
            _ => {}
        }
    }

    fn on_aggro_range_enter(&self, ctx: &mut QuestCtx) {
        let player = ctx.player;
        let mut state = self.state();
        if state.siege_under_way
            && state.marked_targets.len() < MAX_MARKED_TARGETS
            && ctx.roll(3) < 1
            && !crate::game_loop::helpers::is_dead(ctx.world, player)
        {
            state.marked_targets.push(player);
        }
    }

    fn on_castle_siege_start(&self, ctx: &mut QuestCtx, _castle_id: i32) {
        let venom = {
            let mut state = self.state();
            state.siege_under_way = true;
            state.standing_towers = standing_towers(ctx);
            state.venom
        };
        if is_alive(ctx, venom) {
            if let Some(vitals) = ctx
                .world
                .objects
                .get_component_mut::<crate::model::components::stats::Vitals>(&venom)
            {
                vitals.cur_hp = f64::from(vitals.max_hp);
                vitals.cur_mp = f64::from(vitals.max_mp);
            }
            ctx.start_script_timer("tower_check", TOWER_CHECK_PERIOD_MS, venom, 0, true);
        }
    }

    fn on_castle_siege_finish(&self, ctx: &mut QuestCtx, _castle_id: i32) {
        self.state().siege_under_way = false;
        // CT_0 marks him alive after bringing him back, and only brings back
        // a living Venom; here a dead one is spawned again (see HANDOFF).
        ctx.set_global(STATUS_VAR, ALIVE);
        self.move_venom(ctx, MoveTo::Prison);
        let venom = self.state().venom;
        ctx.cancel_script_timer("tower_check", venom, 0);
        ctx.cancel_script_timer("raid_check", venom, 0);
    }

    fn on_spell_finished(&self, ctx: &mut QuestCtx, skill_id: i32) {
        let player = ctx.player;
        match skill_id {
            TELEPORT_HOME => {
                let (x, y, z) = self.state().home;
                ctx.npc_teleport(ctx.npc, x, y, z);
            }
            VENOM_TELEPORT => {
                teleport_target(ctx, player);
                crate::game_loop::npc::ai::stop_hating(ctx.world, ctx.npc, player);
            }
            RANGE_TELEPORT => {
                teleport_target(ctx, player);
                crate::game_loop::npc::ai::stop_hating(ctx.world, ctx.npc, player);
                let marked_targets = std::mem::take(&mut self.state().marked_targets);
                // As in CT_0 the distance is measured from where the player
                // has just landed.
                let landed = position_of(ctx, player);
                for target in marked_targets {
                    let close_enough =
                        landed.zip(position_of(ctx, target)).is_some_and(|(a, b)| {
                            let (dx, dy, dz) = (
                                i64::from(a.0 - b.0),
                                i64::from(a.1 - b.1),
                                i64::from(a.2 - b.2),
                            );
                            dx * dx + dy * dy + dz * dz
                                <= RANGE_TELEPORT_RADIUS * RANGE_TELEPORT_RADIUS
                        });
                    if close_enough {
                        teleport_target(ctx, target);
                        crate::game_loop::npc::ai::stop_hating(ctx.world, ctx.npc, target);
                    }
                }
            }
            _ => {}
        }
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        match ctx.npc_id {
            DUNGEON_KEEPER => self.state().massymore = ctx.npc,
            VENOM => {
                let home = position_of(ctx, ctx.npc).unwrap_or(DUNGEON);
                {
                    let mut state = self.state();
                    state.venom = ctx.npc;
                    state.home = home;
                }
                crate::game_loop::npc::say::npc_shout_text(
                    ctx.world,
                    ctx.npc,
                    "Who dares to covet the throne of our castle! Leave immediately or you will pay the price of your audacity with your very own blood!",
                );
                ctx.set_npc_can_return_to_spawn_point(ctx.npc, false);
            }
            _ => {}
        }
        if ctx.global_i64(STATUS_VAR, ALIVE) == DEAD {
            // The keeper's spawn brings him back a minute later, as in CT_0.
            crate::game_loop::npc::remove_and_respawn(ctx.world, ctx.npc);
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let (venom, attacker) = (ctx.npc, ctx.player);
        let siege_under_way = self.state().siege_under_way;
        let distance = match (position_of(ctx, venom), position_of(ctx, attacker)) {
            (Some(a), Some(b)) => f64::from(a.0 - b.0).hypot(f64::from(a.1 - b.1)),
            _ => 0.0,
        };
        let casting = |ctx: &QuestCtx| {
            ctx.world
                .objects
                .has_component::<crate::model::components::combat::Casting>(&venom)
        };
        if siege_under_way && ctx.roll(HITS_PER_TELEPORT) == 0 {
            ctx.npc_cast(venom, attacker, VENOM_TELEPORT, 1);
        } else if siege_under_way
            && ctx.npc_current_hp(venom) < ctx.npc_max_hp(venom) / 3.0
            && ctx.roll(HITS_PER_TELEPORT) == 0
            && !casting(ctx)
        {
            ctx.npc_cast(venom, attacker, RANGE_TELEPORT, 1);
        } else if distance > 300.0 && ctx.roll(HITS_PER_ATTACK_SKILL) == 0 && !casting(ctx) {
            ctx.npc_cast(venom, attacker, VENOM_STRIKE, 1);
        } else if ctx.roll(HITS_PER_ATTACK_SKILL) == 0 && !casting(ctx) {
            ctx.npc_cast(venom, attacker, SONIC_STORM, 1);
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        ctx.set_global(STATUS_VAR, DEAD);
        crate::game_loop::npc::say::npc_shout_text(
            ctx.world,
            ctx.npc,
            "It's not over yet... It won't be... over... like this... Never...",
        );
        if !is_siege_in_progress(ctx) {
            let (x, y, z) = CUBE;
            if let Some(cube) = ctx.add_spawn(TELEPORT_CUBE, x, y, z, 0, false, 0) {
                ctx.start_script_timer("cube_despawn", CUBE_LIFETIME_MS, cube, 0, false);
            }
        }
        ctx.cancel_script_timer("raid_check", ctx.npc, 0);
    }
}

fn is_siege_in_progress(ctx: &QuestCtx) -> bool {
    let siege = ctx.world.sieges.get(&RUNE_CASTLE);
    siege.is_some_and(|siege| siege.in_progress)
}

fn standing_towers(ctx: &QuestCtx) -> i32 {
    let siege = ctx.world.sieges.get(&RUNE_CASTLE);
    siege.map_or(0, |siege| siege.control_tower_count)
}

enum MoveTo {
    Throne,
    Prison,
}

impl Venom {
    fn move_venom(&self, ctx: &mut QuestCtx, to: MoveTo) {
        let mut venom = self.state().venom;
        match to {
            MoveTo::Throne => {
                let (x, y, z) = THRONE;
                ctx.npc_teleport(venom, x, y, z);
            }
            MoveTo::Prison => {
                let (x, y, z) = DUNGEON;
                if is_alive(ctx, venom) {
                    ctx.npc_teleport(venom, x, y, z);
                } else if let Some(spawned) = ctx.add_spawn(VENOM, x, y, z, 0, false, 0) {
                    venom = spawned;
                }
                ctx.cancel_script_timer("raid_check", venom, 0);
                ctx.cancel_script_timer("tower_check", venom, 0);
            }
        }
        if let Some(home) = position_of(ctx, venom) {
            self.state().home = home;
        }
    }
}

fn is_alive(ctx: &QuestCtx, npc: i32) -> bool {
    npc != 0
        && ctx.world.objects.contains_id(&npc)
        && !crate::game_loop::helpers::is_dead(ctx.world, npc)
}

fn position_of(ctx: &QuestCtx, oid: i32) -> Option<(i32, i32, i32)> {
    ctx.world
        .objects
        .get_component::<Position>(&oid)
        .map(|pos| (pos.x, pos.y, pos.z))
}

/// CT_0 `isInsideZone(ZoneId.SIEGE)`: in a castle's siege zone while its
/// siege is on.
fn in_active_siege_zone(ctx: &QuestCtx, oid: i32) -> bool {
    position_of(ctx, oid)
        .and_then(|(x, y, z)| ctx.world.data.zone_data.siege_castle_at(x, y, z))
        .and_then(|castle_id| ctx.world.sieges.get(&castle_id))
        .is_some_and(|siege| siege.in_progress)
}

fn teleport_target(ctx: &mut QuestCtx, player: i32) {
    if player == 0 || crate::game_loop::helpers::is_dead(ctx.world, player) {
        return;
    }
    // As in CT_0 the last place is never picked.
    let place = ctx.roll(11) as usize;
    crate::game_loop::combat::death::teleport_player_within(
        ctx.world,
        player,
        TARGET_TELEPORTS[place],
        TARGET_TELEPORT_SPREADS[place],
    );
    ctx.world
        .objects
        .remove_component::<crate::model::components::combat::Intent>(&player);
}
