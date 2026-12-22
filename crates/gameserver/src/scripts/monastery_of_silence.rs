//! CT_0 `ai/areas/MonasteryOfSilence`: the monks of the Monastery of Silence
//! only fight the armed. A brother who sees someone carrying a weapon calls
//! it out and attacks (some slow the intruder with Decrease Speed first),
//! and the guardians answer a provocation by its caster's name.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::components::space::RegionCell;

const SOLINA_BROTHER: i32 = 22124;
const SOLINA_LAY_BROTHER: i32 = 22125;
const SILENT_SEEKER: i32 = 22126;
const SILENT_BROTHER: i32 = 22127;
const WARRIOR_MONK: i32 = 22129;
const GUARDIAN_OF_THE_HOLY_LAND: i32 = 22134;
const BEHOLDER_OF_LIGHT: i32 = 22135;

/// They fight only the armed.
const BROTHERS: [i32; 5] = [
    SOLINA_BROTHER,
    SOLINA_LAY_BROTHER,
    SILENT_SEEKER,
    SILENT_BROTHER,
    WARRIOR_MONK,
];
/// They punish a provocation.
const GUARDIANS: [i32; 2] = [GUARDIAN_OF_THE_HOLY_LAND, BEHOLDER_OF_LIGHT];
const MONKS: [i32; 7] = [
    SOLINA_BROTHER,
    SOLINA_LAY_BROTHER,
    SILENT_SEEKER,
    SILENT_BROTHER,
    WARRIOR_MONK,
    GUARDIAN_OF_THE_HOLY_LAND,
    BEHOLDER_OF_LIGHT,
];

const DECREASE_SPEED: i32 = 4589;
const DECREASE_SPEED_LEVEL: i32 = 8;
const HATE: f64 = 999.0;
const WEAPON_WARNING: &str = "You cannot carry a weapon without authorization!";
const PROVOCATION_ANSWERS: [&str; 2] = [
    "name, why would you choose the path of darkness?!",
    "name! How dare you defy the will of Einhasad!",
];

pub struct MonasteryOfSilence;

impl QuestScript for MonasteryOfSilence {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "MonasteryOfSilence"
    }
    fn html_dir(&self) -> &'static str {
        "ai/areas/MonasteryOfSilence"
    }
    fn start_npcs(&self) -> &[i32] {
        &[]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[]
    }
    fn npc_hate_npcs(&self) -> &[i32] {
        &MONKS
    }
    fn aggro_enter_npcs(&self) -> &[i32] {
        &MONKS
    }
    fn skill_see_npcs(&self) -> &[i32] {
        &MONKS
    }
    fn spell_finished_npcs(&self) -> &[i32] {
        &MONKS
    }
    fn spawn_npcs(&self) -> &[i32] {
        &MONKS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_npc_hate(&self, ctx: &mut QuestCtx) -> bool {
        is_armed(ctx, ctx.player)
    }

    fn on_aggro_range_enter(&self, ctx: &mut QuestCtx) {
        if !BROTHERS.contains(&ctx.npc_id) || is_engaged(ctx) || !is_armed(ctx, ctx.player) {
            return;
        }
        // CT_0 casts here for these two only; the spawn check adds the
        // Silent Brother.
        let slows_first = matches!(ctx.npc_id, SOLINA_BROTHER | SILENT_SEEKER);
        confront(ctx, ctx.player, slows_first);
    }

    fn on_skill_see(&self, ctx: &mut QuestCtx, skill_id: i32) {
        if !GUARDIANS.contains(&ctx.npc_id) || !ctx.skill_see_targeted() {
            return;
        }
        let provokes = ctx
            .world
            .data
            .skill_data
            .get(skill_id, 1)
            .is_some_and(|skill| {
                skill
                    .effects
                    .iter()
                    .any(|e| matches!(e, crate::model::skill::effects::SkillEffect::GetAgro))
            });
        if !provokes {
            return;
        }
        let caster_name = ctx
            .world
            .objects
            .get_component::<crate::model::Player>(&ctx.player)
            .map(|p| p.name.clone())
            .unwrap_or_default();
        let answer = PROVOCATION_ANSWERS[ctx.roll(2) as usize].replace("name", &caster_name);
        ctx.npc_say_text(&answer);
        crate::game_loop::npc::minions::add_hate(ctx.world, ctx.npc, ctx.player, HATE);
    }

    fn on_spell_finished(&self, ctx: &mut QuestCtx, skill_id: i32) {
        if BROTHERS.contains(&ctx.npc_id) && skill_id == DECREASE_SPEED && ctx.player != 0 {
            attack(ctx, ctx.player);
        }
    }

    fn on_spawn(&self, ctx: &mut QuestCtx) {
        if !BROTHERS.contains(&ctx.npc_id) {
            return;
        }
        let slows_first = matches!(ctx.npc_id, SOLINA_BROTHER | SILENT_SEEKER | SILENT_BROTHER);
        for target in nearby_players_and_pet_owners(ctx) {
            if is_armed(ctx, target) && !is_engaged(ctx) {
                confront(ctx, target, slows_first);
            }
        }
    }
}

fn is_armed(ctx: &QuestCtx, player: i32) -> bool {
    ctx.world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&player)
        .is_some_and(|inv| {
            inv.paperdoll_item_id(crate::model::inventory::PaperdollSlot::RHand) != 0
        })
}

/// CT_0 `npc.isInCombat() || npc.getTarget() != null`; here the NPC has a
/// target while it casts or hates someone.
fn is_engaged(ctx: &QuestCtx) -> bool {
    let world = &*ctx.world;
    let in_combat = world
        .objects
        .get_component::<crate::model::components::combat::AttackState>(&ctx.npc)
        .is_some_and(|state| state.stance_until_tick > world.tick);
    let has_target = world
        .objects
        .get_component::<crate::model::npc::AggroList>(&ctx.npc)
        .is_some_and(|list| list.most_hated().is_some());
    let casting = world
        .objects
        .has_component::<crate::model::components::combat::Casting>(&ctx.npc);
    in_combat || has_target || casting
}

fn confront(ctx: &mut QuestCtx, target: i32, slows_first: bool) {
    ctx.npc_say_text(WEAPON_WARNING);
    if slows_first {
        ctx.npc_cast(ctx.npc, target, DECREASE_SPEED, DECREASE_SPEED_LEVEL);
    } else {
        attack(ctx, target);
    }
}

/// Hate, then run at the target to attack it.
fn attack(ctx: &mut QuestCtx, target: i32) {
    crate::game_loop::npc::minions::add_hate(ctx.world, ctx.npc, target, HATE);
}

/// The living players and pets in the monk's aggro range, pets standing for
/// their owners.
fn nearby_players_and_pet_owners(ctx: &QuestCtx) -> Vec<i32> {
    let world = &*ctx.world;
    let Some(&RegionCell(region)) = world.objects.get_component::<RegionCell>(&ctx.npc) else {
        return Vec::new();
    };
    let aggro_range =
        crate::game_loop::npc::npc_template(world, ctx.npc).map_or(0, |t| t.aggro_range);
    let pets = world.npcs_visible_from(region).into_iter().filter(|oid| {
        world
            .objects
            .has_component::<crate::model::components::summons::PetOf>(oid)
    });
    world
        .players_visible_from(region)
        .chain(pets)
        .filter(|&oid| {
            !crate::game_loop::helpers::is_dead(world, oid)
                && crate::geo::distance::within_3d_collision(
                    world,
                    ctx.npc,
                    oid,
                    f64::from(aggro_range),
                )
        })
        .map(|oid| {
            world
                .objects
                .get_component::<crate::model::components::summons::ServitorOf>(&oid)
                .map_or(oid, |pet| pet.owner_object_id)
        })
        .collect()
}
