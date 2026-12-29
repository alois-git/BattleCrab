//! The window with the data of an NPC that a GM gets with a shift-click (`npcinfo.htm`).
//! Other players get [`npc_view`](crate::game_loop::npc::view).
//!
//! Some lines are always empty, because Interlude has no elements and no MP rewards. The
//! basic stats are those of the template.

use crate::data::npc_data::{AiType, NpcTemplate};
use crate::model::components::space::Position;
use crate::model::components::stats::{CombatStats, Speeds, Vitals};
use crate::model::npc::{Npc, NpcAi, NpcIntention};
use crate::world::World;

/// Shows the window. The caller has already set the target.
pub(crate) fn send_npc_info(
    world: &World,
    client_id: u32,
    viewer_object_id: i32,
    npc_object_id: i32,
) {
    let Some(npc) = world.objects.get_component::<Npc>(&npc_object_id) else {
        return;
    };
    let Some(t) = npc.template(world) else { return };
    let (Some(vitals), Some(pos)) = (
        world.objects.get_component::<Vitals>(&npc_object_id),
        world.objects.get_component::<Position>(&npc_object_id),
    ) else {
        return;
    };
    let stats = world
        .objects
        .get_component::<CombatStats>(&npc_object_id)
        .copied()
        .unwrap_or_default();
    let run_spd = world
        .objects
        .get_component::<Speeds>(&npc_object_id)
        .map(|s| s.move_speed())
        .unwrap_or(t.base_run_spd);

    let (d2d, d3d) = match world.objects.get_component::<Position>(&viewer_object_id) {
        Some(v) => (
            crate::geo::distance::distance_2d_xy(pos.x, pos.y, v.x, v.y) as i64,
            crate::geo::distance::dist3d_xyz(pos.x, pos.y, pos.z, v.x, v.y, v.z) as i64,
        ),
        None => (0, 0),
    };

    // The clan hall to which the NPC belongs.
    let clan_hall = world
        .data
        .clan_halls
        .values()
        .find(|h| h.npcs.contains(&t.id))
        .map(|h| h.name.clone())
        .unwrap_or_else(|| "none".to_string());

    let (spawn_file, spawn_name, spawn_group, spawn_ai) = spawn_line_labels(world, npc, t);
    let (territory, spawn_type) = territory_labels(world, npc, t);
    let replacements: Vec<(&str, String)> = vec![
        ("objid", npc_object_id.to_string()),
        ("class", t.type_name.clone()),
        ("race", race_name(t).to_string()),
        ("id", t.id.to_string()),
        ("tmplid", t.id.to_string()),
        ("lvl", t.level.to_string()),
        ("name", t.name.clone()),
        (
            "aggro",
            if t.is_attackable_class() {
                t.aggro_range.to_string()
            } else {
                "0".to_string()
            },
        ),
        ("hp", (vitals.cur_hp as i64).to_string()),
        ("hpmax", vitals.max_hp.to_string()),
        ("mp", (vitals.cur_mp as i64).to_string()),
        ("mpmax", vitals.max_mp.to_string()),
        ("exp", (t.exp as i64).to_string()),
        ("sp", (t.sp as i64).to_string()),
        ("patk", (stats.p_atk as i64).to_string()),
        ("matk", (stats.m_atk as i64).to_string()),
        ("pdef", (stats.p_def as i64).to_string()),
        ("mdef", (stats.m_def as i64).to_string()),
        ("accu", stats.accuracy.to_string()),
        ("evas", stats.evasion.to_string()),
        ("crit", (stats.crit_hit as i64).to_string()),
        ("rspd", (run_spd as i64).to_string()),
        ("aspd", stats.p_atk_spd.to_string()),
        ("cspd", stats.m_atk_spd.to_string()),
        (
            "atkType",
            crate::game_loop::npc::view::attack_type_name(world, t),
        ),
        ("atkRng", t.base_atk_range.to_string()),
        ("str", t.base_str.to_string()),
        ("dex", t.base_dex.to_string()),
        ("con", t.base_con.to_string()),
        ("int", t.base_int.to_string()),
        ("wit", t.base_wit.to_string()),
        ("men", t.base_men.to_string()),
        ("loc", format!("{} {} {}", pos.x, pos.y, pos.z)),
        ("heading", pos.heading.to_string()),
        ("collision_radius", t.collision_radius.to_string()),
        ("collision_height", t.collision_height.to_string()),
        ("clanHall", clan_hall),
        ("mpRewardValue", "0".to_string()),
        ("mpRewardTicks", "0".to_string()),
        ("mpRewardType", "DIFF".to_string()),
        ("mpRewardAffectType", "SOLO".to_string()),
        ("loc2d", d2d.to_string()),
        ("loc3d", d3d.to_string()),
        // Interlude has no elements.
        ("ele_atk", "NONE".to_string()),
        ("ele_atk_value", "0".to_string()),
        ("ele_dfire", "0".to_string()),
        ("ele_dwater", "0".to_string()),
        ("ele_dwind", "0".to_string()),
        ("ele_dearth", "0".to_string()),
        ("ele_dholy", "0".to_string()),
        ("ele_ddark", "0".to_string()),
        ("spawnfile", spawn_file),
        ("spawnname", spawn_name),
        ("spawngroup", spawn_group),
        ("spawnai", spawn_ai),
        ("territory", territory),
        ("spawntype", spawn_type),
        (
            "spawn",
            format!(
                "{} {} {}",
                npc.spawn_loc.0, npc.spawn_loc.1, npc.spawn_loc.2
            ),
        ),
        ("resp", respawn_text(npc)),
        ("chaseRange", npc.chase_range.to_string()),
        ("route", route_row(world, t.id)),
    ];

    let mut replacements = replacements;
    replacements.extend(ai_rows(world, npc_object_id, t));
    super::menu::show_admin_html_replace(world, client_id, "npcinfo.htm", &replacements);
}

/// Shown when a value is not known.
const MISSING: &str = "<font color=FF0000>--</font>";

/// File, name, group and AI of the spawn. An NPC that does not come from the spawn files
/// has a wrong `spawn_ref`, so the NPC id is compared.
fn spawn_line_labels(
    world: &World,
    npc: &Npc,
    t: &NpcTemplate,
) -> (String, String, String, String) {
    let line = world
        .data
        .spawn_data
        .spawns
        .get(npc.spawn_ref.0)
        .and_then(|s| s.groups.get(npc.spawn_ref.1).map(|g| (s, g)))
        .filter(|(_, g)| {
            g.npcs
                .get(npc.spawn_ref.2)
                .is_some_and(|n| n.npc_id == t.id)
        });
    let Some((template, group)) = line else {
        return (
            MISSING.to_string(),
            MISSING.to_string(),
            MISSING.to_string(),
            MISSING.to_string(),
        );
    };
    // Without a name "null" is shown.
    let name = template.name.clone().unwrap_or_else(|| "null".to_string());
    let group_name = group.name.clone().unwrap_or_else(|| "null".to_string());
    let ai = match &template.ai {
        Some(ai) => format!("<font color=FF0000>{ai}</font>"),
        None => "<font color=FF0000>null</font>".to_string(),
    };
    (template.file.clone(), name, group_name, ai)
}

/// The line of the spawn files from which the NPC comes, see [`spawn_line_labels`].
fn spawn_line<'a>(
    world: &'a World,
    npc: &Npc,
    t: &NpcTemplate,
) -> Option<(
    &'a crate::data::spawn_data::SpawnTemplate,
    &'a crate::data::spawn_data::NpcSpawnDef,
)> {
    let template = world.data.spawn_data.spawns.get(npc.spawn_ref.0)?;
    let def = template
        .groups
        .get(npc.spawn_ref.1)?
        .npcs
        .get(npc.spawn_ref.2)?;
    (def.npc_id == t.id).then_some((template, def))
}

/// The name of the spawn, and "Random" for an NPC that appears somewhere in a territory or
/// "Fixed" for one with a fixed place.
fn territory_labels(world: &World, npc: &Npc, t: &NpcTemplate) -> (String, String) {
    match spawn_line(world, npc, t) {
        Some((template, def)) => (
            template.name.clone().unwrap_or_else(|| "null".to_string()),
            if def.loc.is_none() { "Random" } else { "Fixed" }.to_string(),
        ),
        None => ("None".to_string(), "Fixed".to_string()),
    }
}

/// The respawn time in seconds, as `min-max` if it is random.
fn respawn_text(npc: &Npc) -> String {
    if npc.respawn_secs == 0 {
        return "None".to_string();
    }
    if npc.respawn_random_secs > 0 {
        let min = (npc.respawn_secs - npc.respawn_random_secs).max(0);
        let max = npc.respawn_secs + npc.respawn_random_secs;
        return format!("{min}-{max} sec");
    }
    format!("{} sec", npc.respawn_secs)
}

/// The row about the route that the NPC walks, or nothing.
fn route_row(world: &World, npc_id: i32) -> String {
    match world.data.routes.route_for_npc(npc_id) {
        Some((_, route)) => format!(
            "<tr><td><table width=270 border=0><tr><td width=100><font color=LEVEL>Route:</font>\
             </td><td align=right width=170>{}</td></tr></table></td></tr>",
            route.name
        ),
        None => String::new(),
    }
}

/// The rows about the AI. An NPC without an AI has none.
fn ai_rows(world: &World, npc_object_id: i32, t: &NpcTemplate) -> Vec<(&'static str, String)> {
    let Some(ai) = world.objects.get_component::<NpcAi>(&npc_object_id) else {
        return vec![
            ("ai_intention", String::new()),
            ("ai", String::new()),
            ("ai_type", String::new()),
            ("ai_clan", String::new()),
            ("ai_enemy_clan", String::new()),
        ];
    };
    let ignore_clans = t
        .ignore_clan_npc_ids
        .iter()
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    vec![
        (
            "ai_intention",
            row(true, "Intention:", intention_name(ai.intention)),
        ),
        ("ai", row(false, "AI", "AttackableAI".to_string())),
        (
            "ai_type",
            row(true, "AIType", ai_type_name(t.ai_type).into()),
        ),
        (
            "ai_clan",
            row(
                false,
                "Clan & Range:",
                format!("{} {}", t.clans.join(", "), t.clan_help_range),
            ),
        ),
        (
            "ai_enemy_clan",
            row(
                true,
                "Ignore & Range:",
                format!("{ignore_clans} {}", t.aggro_range),
            ),
        ),
    ]
}

fn row(shaded: bool, label: &str, value: String) -> String {
    let bg = if shaded { " bgcolor=131210" } else { "" };
    format!(
        "<tr><td><table width=270 border=0{bg}><tr><td width=100><font color=FFAA00>{label}</font>\
         </td><td align=right width=170>{value}</td></tr></table></td></tr>"
    )
}

/// The names that the page shows for what the NPC is doing.
fn intention_name(i: NpcIntention) -> String {
    match i {
        NpcIntention::Active => "AI_INTENTION_ACTIVE",
        NpcIntention::Attack => "AI_INTENTION_ATTACK",
        NpcIntention::MoveTo => "AI_INTENTION_MOVE_TO",
    }
    .to_string()
}

fn ai_type_name(t: AiType) -> &'static str {
    match t {
        AiType::Fighter => "FIGHTER",
        AiType::Archer => "ARCHER",
        AiType::Balanced => "BALANCED",
        AiType::Mage => "MAGE",
        AiType::Healer => "HEALER",
        AiType::Corpse => "CORPSE",
    }
}

/// The name of the race, or "null" for a template without one.
fn race_name(t: &NpcTemplate) -> &'static str {
    let Some(race) = t.race.and_then(Race::from_ordinal) else {
        return "null";
    };
    use crate::enums::Race;
    match race {
        Race::Human => "HUMAN",
        Race::Elf => "ELF",
        Race::DarkElf => "DARK_ELF",
        Race::Orc => "ORC",
        Race::Dwarf => "DWARF",
        Race::Animal => "ANIMAL",
        Race::Beast => "BEAST",
        Race::Bug => "BUG",
        Race::CastleGuard => "CASTLE_GUARD",
        Race::Construct => "CONSTRUCT",
        Race::Demonic => "DEMONIC",
        Race::Divine => "DIVINE",
        Race::Dragon => "DRAGON",
        Race::Elemental => "ELEMENTAL",
        Race::Etc => "ETC",
        Race::Fairy => "FAIRY",
        Race::Giant => "GIANT",
        Race::Humanoid => "HUMANOID",
        Race::Mercenary => "MERCENARY",
        Race::None_ => "NONE",
        Race::Plant => "PLANT",
        Race::SiegeWeapon => "SIEGE_WEAPON",
        Race::Undead => "UNDEAD",
        Race::Friend => "FRIEND",
    }
}
