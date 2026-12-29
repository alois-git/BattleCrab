//! CT_0 `ai/others/SiegeGuards`: the castle guards and mercenaries of a siege.
//! They never stroll, only sword and pole fighters leave their post (unless they
//! were hired as stationary), and every three seconds each idle guard picks the first enemy it sees in its aggro
//! range. A defender of another castle's siege who hits one gets no hate.
//!
//! CT_0 keeps the guards of each castle in a list and deletes them when the
//! siege ends; here the siege itself despawns the NPCs it spawned
//! (`game_loop::siege::end_siege`), and a guard's castle is its script value.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::components::space::{Position, RegionCell};

#[rustfmt::skip]
const CASTLE_GUARDS: [i32; 124] = [
    35064, 35065, 35066, 35067, 35068, 35069, 35071, 35072, 35079, 35080, 35081, 35082, 35083, 35084, 35085, // Gludio
    35106, 35107, 35108, 35109, 35110, 35111, 35113, 35114, 35121, 35122, 35123, 35124, 35125, 35126, 35127, // Dion
    35148, 35150, 35151, 35152, 35153, 35155, 35156, 35163, 35164, 35165, 35166, 35167, 35168, 35169, // Giran
    35190, 35192, 35193, 35194, 35195, 35197, 35198, 35205, 35206, 35207, 35208, 35209, 35210, 35211, // Oren
    35234, 35239, 35240, 35248, 35249, 35250, 35251, 35252, 35253, 35254, // Aden
    35280, 35281, 35282, 35283, 35284, 35285, 35287, 35288, 35295, 35296, 35297, 35298, 35299, 35300, 35301, // Innadril
    35324, 35325, 35326, 35327, 35328, 35330, 35339, 35340, 35341, 35343, 35350, 35351, // Goddard
    35470, 35471, 35472, 35473, 35474, 35475, 35476, 35477, 35480, 35484, 35485, 35486, 35487, 35488, 35489, 35490, // Rune
    35516, 35517, 35518, 35519, 35520, 35522, 35531, 35532, 35533, 35535, 35541, 35542, 35543, // Schuttgart
];

#[rustfmt::skip]
const MERCENARIES: [i32; 27] = [
    35015, 35016, 35017, 35018, 35019, 35025, 35026, 35027, 35028, 35029, 35035, 35036, 35037, 35038, 35039,
    35045, 35046, 35047, 35048, 35049, 35055, 35056, 35057, 35058, 35059, 35060, 35061,
];

#[rustfmt::skip]
const STATIONARY_MERCENARIES: [i32; 56] = [
    35010, 35011, 35012, 35013, 35014, 35020, 35021, 35022, 35023, 35024, 35030, 35031, 35032, 35033, 35034,
    35040, 35041, 35042, 35043, 35044, 35050, 35051, 35052, 35053, 35054, 35092, 35093, 35094, 35134, 35135,
    35136, 35176, 35177, 35178, 35218, 35219, 35220, 35261, 35262, 35263, 35264, 35265, 35308, 35309, 35310,
    35352, 35353, 35354, 35497, 35498, 35499, 35500, 35501, 35544, 35545, 35546,
];

const GUARD_COUNT: usize = CASTLE_GUARDS.len() + MERCENARIES.len() + STATIONARY_MERCENARIES.len();
const GUARD_IDS: [i32; GUARD_COUNT] = {
    let mut ids = [0; GUARD_COUNT];
    let mut i = 0;
    while i < CASTLE_GUARDS.len() {
        ids[i] = CASTLE_GUARDS[i];
        i += 1;
    }
    let mut j = 0;
    while j < MERCENARIES.len() {
        ids[i + j] = MERCENARIES[j];
        j += 1;
    }
    let mut k = 0;
    while k < STATIONARY_MERCENARIES.len() {
        ids[i + j + k] = STATIONARY_MERCENARIES[k];
        k += 1;
    }
    ids
};

#[cfg(test)]
pub(crate) fn is_siege_guard(npc_id: i32) -> bool {
    GUARD_IDS.contains(&npc_id)
}

const AGGRO_CHECK_PREFIX: &str = "AGGRO_CHECK_";
const AGGRO_CHECK_PERIOD_MS: u64 = 3000;
const AGGRO_CHECK_STAGGER_MS: u64 = 100;
const AGGRO_CHECK_HATE: f64 = 999.0;
const DEFENDER_SIEGE_STATE: u8 = 2;

pub struct SiegeGuards;

impl QuestScript for SiegeGuards {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "SiegeGuards"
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
        &GUARD_IDS
    }
    fn spawn_npcs(&self) -> &[i32] {
        &GUARD_IDS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_load(&self, ctx: &mut QuestCtx) {
        // Residence 0 holds the guards that stand at no castle.
        ctx.start_script_timer_periodic(
            &format!("{AGGRO_CHECK_PREFIX}0"),
            0,
            AGGRO_CHECK_PERIOD_MS,
            0,
            0,
        );
        let castle_ids: Vec<i32> = ctx.world.castles.iter().map(|castle| castle.id).collect();
        for castle_id in castle_ids {
            let delay_ms = castle_id as u64 * AGGRO_CHECK_STAGGER_MS;
            ctx.start_script_timer_periodic(
                &format!("{AGGRO_CHECK_PREFIX}{castle_id}"),
                delay_ms,
                AGGRO_CHECK_PERIOD_MS,
                0,
                0,
            );
        }
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let world = &mut *ctx.world;
        let guard = ctx.npc;
        crate::game_loop::npc::spawn_scripts::disable_random_walk(world, guard);
        let fights_at_its_post =
            crate::game_loop::npc::npc_template(world, guard).is_some_and(|t| {
                STATIONARY_MERCENARIES.contains(&t.id)
                    || (t.base_attack_type != "SWORD" && t.base_attack_type != "POLE")
            });
        if fights_at_its_post {
            world
                .objects
                .add_components(&guard, crate::model::components::combat::Immobilized);
        }
        let castle_id = world
            .objects
            .get_component::<Position>(&guard)
            .and_then(|pos| world.data.zone_data.nearest_castle_at(pos.x, pos.y, pos.z))
            .unwrap_or(0);
        ctx.set_npc_script_value(castle_id);
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let Some(residence_id) = name
            .strip_prefix(AGGRO_CHECK_PREFIX)
            .and_then(|id| id.parse::<i32>().ok())
        else {
            return;
        };
        for guard in guards_of(ctx, residence_id) {
            aggro_check(ctx, guard, residence_id);
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let residence_id = ctx.npc_script_value();
        if is_defender_elsewhere(ctx, ctx.player, residence_id) {
            crate::game_loop::npc::ai::stop_hating(ctx.world, ctx.npc, ctx.player);
        }
    }
}

fn guards_of(ctx: &QuestCtx, residence_id: i32) -> Vec<i32> {
    GUARD_IDS
        .iter()
        .filter_map(|npc_id| ctx.world.npcs_by_id.get(npc_id))
        .flatten()
        .copied()
        .filter(|&guard| {
            ctx.world
                .objects
                .get_component::<crate::model::npc::Npc>(&guard)
                .is_some_and(|n| n.script_value == residence_id)
        })
        .collect()
}

fn aggro_check(ctx: &mut QuestCtx, guard: i32, residence_id: i32) {
    let world = &*ctx.world;
    if crate::game_loop::helpers::is_dead(world, guard)
        || world
            .objects
            .get_component::<crate::model::components::combat::AttackState>(&guard)
            .is_some_and(|state| state.stance_until_tick > world.tick)
    {
        return;
    }
    let (Some(&guard_pos), Some(&RegionCell(region))) = (
        world.objects.get_component::<Position>(&guard),
        world.objects.get_component::<RegionCell>(&guard),
    ) else {
        return;
    };
    let aggro_range =
        crate::game_loop::npc::npc_template(world, guard).map_or(0, |t| t.aggro_range);
    let current_target = world
        .objects
        .get_component::<crate::model::npc::AggroList>(&guard)
        .and_then(|list| list.most_hated());
    if let Some(target) = current_target
        && is_valid_target(ctx, target)
        && world
            .objects
            .get_component::<Position>(&target)
            .is_some_and(|pos| {
                f64::from(pos.x - guard_pos.x).hypot(f64::from(pos.y - guard_pos.y))
                    < f64::from(aggro_range)
            })
    {
        return;
    }
    let playables = world.players_visible_from(region).chain(
        world.npcs_visible_from(region).into_iter().filter(|oid| {
            world
                .objects
                .has_component::<crate::model::components::summons::ServitorOf>(oid)
        }),
    );
    let enemy = playables.into_iter().find(|&nearby| {
        let Some(pos) = world.objects.get_component::<Position>(&nearby) else {
            return false;
        };
        let distance = (f64::from(pos.x - guard_pos.x).powi(2)
            + f64::from(pos.y - guard_pos.y).powi(2)
            + f64::from(pos.z - guard_pos.z).powi(2))
        .sqrt();
        distance <= f64::from(aggro_range)
            && is_valid_target(ctx, nearby)
            && world
                .geo
                .can_see_target(guard_pos.x, guard_pos.y, guard_pos.z, pos.x, pos.y, pos.z)
            && !is_defender_here(ctx, nearby, residence_id)
    });
    if let Some(enemy) = enemy {
        crate::game_loop::npc::minions::add_hate(ctx.world, guard, enemy, AGGRO_CHECK_HATE);
    }
}

/// Not dead, invisible or invulnerable.
fn is_valid_target(ctx: &QuestCtx, oid: i32) -> bool {
    let world = &*ctx.world;
    !crate::game_loop::helpers::is_dead(world, oid)
        && !world
            .objects
            .get_component::<crate::model::components::player::AdminFlags>(&oid)
            .is_some_and(|flags| flags.hidden || flags.invul)
}

/// The player behind a playable: itself, or a servitor's owner.
fn player_of<'a>(ctx: &'a QuestCtx, playable: i32) -> Option<&'a crate::model::Player> {
    let owner = ctx
        .world
        .objects
        .get_component::<crate::model::components::summons::ServitorOf>(&playable)
        .map_or(playable, |servitor| servitor.owner_object_id);
    ctx.world
        .objects
        .get_component::<crate::model::Player>(&owner)
}

/// CT_0 `isRegisteredOnThisSiegeField`.
fn is_registered_on_this_siege_field(player: &crate::model::Player, residence_id: i32) -> bool {
    player.siege_side == residence_id || (81..=89).contains(&player.siege_side)
}

fn is_defender_here(ctx: &QuestCtx, playable: i32, residence_id: i32) -> bool {
    player_of(ctx, playable).is_some_and(|p| {
        p.siege_state == DEFENDER_SIEGE_STATE && is_registered_on_this_siege_field(p, residence_id)
    })
}

fn is_defender_elsewhere(ctx: &QuestCtx, player: i32, residence_id: i32) -> bool {
    player_of(ctx, player).is_some_and(|p| {
        p.siege_state == DEFENDER_SIEGE_STATE && !is_registered_on_this_siege_field(p, residence_id)
    })
}
