//! Commands to place, list and remove NPCs.
//!
//! An NPC that a GM places does not respawn. The argument for it is accepted but does
//! nothing.

use crate::data::npc_data::NpcTemplate;
use crate::game_loop::character::inventory;
use crate::game_loop::combat::target;
use crate::game_loop::helpers::{send_message, send_sm_bare_to_client};
use crate::game_loop::space::position;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::{helpers, npc};
use crate::model::components::space::Position;
use crate::model::npc::Npc;
use crate::world::World;

/// `//spawn`, `//spawn_monster` and `//spawn_once <npcId> [count] [respawn]`: places NPCs
/// at the target or at the GM. Instead of the id a name can be given, with `_` for a space.
/// Without a known NPC `spawns.htm` opens.
pub(super) fn admin_spawn(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    // Only the first word is the NPC. The count and the respawn come after it.
    let npc_id = super::quick_box_npc_id(world, object_id, &args[..args.len().min(1)]);
    let Some(npc_id) = npc_id else {
        super::menu::show_admin_html(world, client_id, "spawns.htm");
        let token = args.first().copied().unwrap_or("");
        send_message(world, client_id, &format!("NPC {token} doesnt exist"));
        return;
    };
    let template_name = npc::npc_template_name(world, npc_id);
    let count = helpers::nth_arg::<i32>(args, 1).unwrap_or(1);
    // At the target, or at the GM without one.
    let anchor = target::current(world, object_id).unwrap_or(object_id);
    let Some(pos) = world
        .objects
        .get_component::<Position>(&anchor)
        .or_else(|| world.objects.get_component::<Position>(&object_id))
        .copied()
    else {
        return;
    };
    // The NPC looks in the same direction as the GM.
    let heading = world
        .objects
        .get_component::<Position>(&object_id)
        .map_or(0, |p| p.heading);
    for _ in 0..count.max(0) {
        if let Some(spawned) = npc::spawn_unseen_npc_at(world, npc_id, pos.x, pos.y, pos.z, heading)
        {
            npc::introduce_npc(world, spawned);
        }
    }
    send_message(
        world,
        client_id,
        &format!("Created {template_name} on {anchor}"),
    );
}

/// `//spawnat <npcId> <x> <y> <z> [heading]`: places an NPC at this point.
pub(super) fn admin_spawnat(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let (Some(npc_id), Some(x), Some(y), Some(z)) = (
        helpers::nth_arg::<i32>(args, 0),
        helpers::nth_arg::<i32>(args, 1),
        helpers::nth_arg::<i32>(args, 2),
        helpers::nth_arg::<i32>(args, 3),
    ) else {
        send_message(
            world,
            client_id,
            "Usage: //spawnat <npcId> <x> <y> <z> [heading]",
        );
        return;
    };
    if world.data.npc_data.get(npc_id).is_none() {
        send_message(
            world,
            client_id,
            &format!("NPC id {npc_id} does not exist."),
        );
        return;
    }
    let heading = helpers::nth_arg::<i32>(args, 4).unwrap_or_else(|| {
        world
            .objects
            .get_component::<Position>(&object_id)
            .map_or(0, |p| p.heading)
    });
    if let Some(spawned) = npc::spawn_unseen_npc_at(world, npc_id, x, y, z, heading) {
        npc::introduce_npc(world, spawned);
        send_message(
            world,
            client_id,
            &format!("Spawned NPC {npc_id} at {x},{y},{z}."),
        );
    }
}

/// The commands that only open a page: `//show_spawns`, `//show_npcs` and
/// `//spawn_debug_menu`.
pub(super) fn admin_spawn_menu(world: &mut World, client_id: u32, command: &str) {
    let page = match command {
        "admin_show_npcs" => "npcs.htm",
        "admin_spawn_debug_menu" => "spawns_debug.htm",
        _ => "spawns.htm",
    };
    super::menu::show_admin_html(world, client_id, page);
}

/// Lines on one page of the lists.
const LISTING_PAGE_SIZE: usize = 50;

/// A page of an NPC list: a link for each NPC from number `from` on, then a "Next" button
/// if there are more, and "Back".
fn render_npc_listing(
    header: &str,
    mobs: &[&NpcTemplate],
    from: usize,
    next_command: &str,
    back_command: &str,
) -> String {
    let mut html = format!("<html><title>Spawn Monster:</title><body><p> {header}<br>");
    let mut i = from;
    for t in mobs.iter().skip(from).take(LISTING_PAGE_SIZE) {
        html.push_str(&format!(
            "<a action=\"bypass -h admin_spawn_monster {}\">{}</a><br1>",
            t.id, t.name
        ));
        i += 1;
    }
    html.push_str("<br><center>");
    if i < mobs.len() {
        html.push_str(&format!(
            "<button value=\"Next\" action=\"bypass -h {next_command} {i}\" width=40 height=15 back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\">"
        ));
    }
    html.push_str(&format!(
        "<button value=\"Back\" action=\"bypass -h {back_command}\" width=40 height=15 back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\"></center></body></html>"
    ));
    html
}

/// `//spawn_index <level> [from]`: lists the monsters of this level. Without a level
/// `spawns.htm` opens.
pub(super) fn admin_spawn_index(world: &mut World, client_id: u32, args: &[&str]) {
    let Some(level) = helpers::nth_arg::<i32>(args, 0) else {
        super::menu::show_admin_html(world, client_id, "spawns.htm");
        return;
    };
    let from = helpers::nth_arg::<usize>(args, 1).unwrap_or(0);
    let mobs = world.data.npc_data.monsters_of_level(level);
    let html = render_npc_listing(
        &format!("Level : {level}<br>Total NPCs : {}", mobs.len()),
        &mobs,
        from,
        &format!("admin_spawn_index {level}"),
        "admin_show_spawns",
    );
    super::menu::send_admin_html_content(world, client_id, &html);
}

/// `//npc_index <letter> [from]`: lists the peaceful NPCs whose name starts with this
/// letter. Without a letter `npcs.htm` opens.
pub(super) fn admin_npc_index(world: &mut World, client_id: u32, args: &[&str]) {
    let Some(&starting) = args.first() else {
        super::menu::show_admin_html(world, client_id, "npcs.htm");
        return;
    };
    let from = helpers::nth_arg::<usize>(args, 1).unwrap_or(0);
    let mobs = world.data.npc_data.folk_starting_with(starting);
    let html = render_npc_listing(
        &format!(
            "There are {} Npcs whose name starts with {starting}:",
            mobs.len()
        ),
        &mobs,
        from,
        &format!("admin_npc_index {starting}"),
        "admin_show_npcs",
    );
    super::menu::send_admin_html_content(world, client_id, &html);
}

fn all_npc_ids(world: &World) -> Vec<i32> {
    world.npc_regions.values().flatten().copied().collect()
}

/// `//list_spawns` and `//list_positions <npcId> [number]`: lists where the NPCs with this
/// id are. With a number the GM is teleported to that one.
///
/// The first command shows the spawn points, the second where the NPCs are now. An NPC that
/// is dead and waits for its respawn is missing in the list. Without a known id or name the
/// target counts, see [`super::quick_box_npc_id`].
pub(super) fn admin_list_spawns(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
    show_position: bool,
) {
    // A number at the end is the number in the list, but only if something stands before
    // it. The buttons send that number also with an empty box, and then the NPC is the
    // target.
    let trailing = args.last().and_then(|t| t.parse::<i32>().ok());
    let (name_words, tele_index) = match trailing {
        Some(idx) if args.len() > 1 => (&args[..args.len() - 1], Some(idx)),
        Some(idx) if super::resolve_npc_id(world, args[0]).is_none() => (&args[..0], Some(idx)),
        _ => (args, None),
    };
    let npc_id = super::quick_box_npc_id(world, object_id, name_words);
    let Some(npc_id) = npc_id else {
        send_message(
            world,
            client_id,
            "Command format is //list_spawns <npcId|npc_name> [tele_index] \
             (or target an NPC and leave it blank)",
        );
        return;
    };

    // The spawn point or the current position of each NPC with this id.
    let entries: Vec<(i32, i32, i32)> = world
        .npcs_by_id
        .get(&npc_id)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|oid| {
            let spawn_loc = world
                .objects
                .get_component::<Npc>(&oid)
                .map(|npc| npc.spawn_loc)?;
            if show_position && let Some(now) = position::pos_of(world, oid) {
                return Some(now);
            }
            Some(spawn_loc)
        })
        .collect();

    if let Some(idx) = tele_index {
        let entry = if idx >= 1 {
            entries.get((idx - 1) as usize).copied()
        } else {
            None
        };
        match entry {
            Some((x, y, z)) => {
                super::death::teleport_player(world, object_id, x, y, z);
            }
            None => send_message(world, client_id, "No spawn found at that index."),
        }
        return;
    }

    if entries.is_empty() {
        send_message(world, client_id, "AdminSpawn: No current spawns found.");
        return;
    }
    let name = npc::npc_template_name(world, npc_id);
    for (i, &(x, y, z)) in entries.iter().enumerate() {
        send_message(
            world,
            client_id,
            &format!("{} - {name}: {x} {y} {z}", i + 1),
        );
    }
}

/// `//top_spawn_count [n]`: the `n` NPC ids that are most often in the world.
pub(super) fn admin_top_spawn_count(world: &mut World, client_id: u32, args: &[&str]) {
    let top = helpers::nth_arg::<usize>(args, 0).unwrap_or(5).max(1);
    let mut counts: std::collections::HashMap<i32, i32> = std::collections::HashMap::new();
    for oid in all_npc_ids(world) {
        if let Some(npc) = world.objects.get_component::<Npc>(&oid) {
            *counts.entry(npc.npc_id).or_default() += 1;
        }
    }
    let mut sorted: Vec<(i32, i32)> = counts.into_iter().collect();
    sorted.sort_by_key(|b| std::cmp::Reverse(b.1));
    send_message(world, client_id, &format!("=== Top {top} spawns ==="));
    for (npc_id, count) in sorted.into_iter().take(top) {
        let name = npc::npc_template_name(world, npc_id);
        send_message(world, client_id, &format!("  {count} x {name} ({npc_id})"));
    }
}

/// `//spawn_debug_print <type>`: writes the id and the position of the target.
pub(super) fn admin_spawn_debug_print(world: &mut World, client_id: u32, object_id: i32) {
    let Some(target) =
        target::current(world, object_id).filter(|oid| world.objects.has_component::<Npc>(oid))
    else {
        send_sm_bare_to_client(
            world,
            client_id,
            crate::network::server_packets::sm_ids::INVALID_TARGET,
        );
        return;
    };
    let npc_id = world
        .objects
        .get_component::<Npc>(&target)
        .map_or(0, |n| n.npc_id);
    let name = npc::npc_template_name(world, npc_id);
    let pos = maybe_position(world, target).unwrap_or(Position {
        x: 0,
        y: 0,
        z: 0,
        heading: 0,
    });
    send_message(
        world,
        client_id,
        &format!("NPC {name} ({npc_id}) obj {target}"),
    );
    send_message(
        world,
        client_id,
        &format!("Loc: {},{},{} heading {}", pos.x, pos.y, pos.z, pos.heading),
    );
}

const SCAN_DEFAULT_RADIUS: i32 = 1000;
const SCAN_PAGE_SIZE: usize = 15;

/// `//scan`: lists the NPCs near the GM, 15 on a page.
///
/// The radius is measured in 3D and is 1000 if nothing is given. In a tower the NPCs of the
/// other floors would make the list too long, and the client crashes with a page of more
/// than about 17 000 characters.
///
/// Arguments: `id=`, `name=` (start of the name), `radius=` or `range=`, and `page=`.
pub(super) fn admin_scan(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let id = bypass_param(args, "id")
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(0);
    let name = bypass_param(args, "name").map(str::to_owned);
    let radius = bypass_param(args, "radius")
        .or_else(|| bypass_param(args, "range"))
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(SCAN_DEFAULT_RADIUS);
    let page = bypass_param(args, "page")
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(0)
        .max(0);

    let (Some(region), Some(gm_pos)) = (
        position::region_cell_of(world, object_id),
        maybe_position(world, object_id),
    ) else {
        return;
    };
    let gm_instance = helpers::instance_of(world, object_id);

    struct Row {
        oid: i32,
        npc_id: i32,
        name: String,
        x: i32,
        y: i32,
        z: i32,
        dist_2d: f64,
    }
    let mut list: Vec<Row> = Vec::new();
    for oid in world.npcs_visible_from(region) {
        let Some(npc) = world.objects.get_component::<Npc>(&oid) else {
            continue;
        };
        let Some(pos) = maybe_position(world, oid) else {
            continue;
        };
        let npc_id = npc.npc_id;
        if helpers::instance_of(world, oid) != gm_instance {
            continue;
        }
        if crate::geo::distance::dist3d_xyz(pos.x, pos.y, pos.z, gm_pos.x, gm_pos.y, gm_pos.z)
            > radius as f64
        {
            continue;
        }
        let tname = npc::npc_template_name(world, npc_id);
        // The id counts first, then the name.
        if id > 0 {
            if npc_id != id {
                continue;
            }
        } else if let Some(n) = &name
            && !tname.to_lowercase().starts_with(&n.to_lowercase())
        {
            continue;
        }
        list.push(Row {
            oid,
            npc_id,
            name: tname,
            x: pos.x,
            y: pos.y,
            z: pos.z,
            dist_2d: crate::geo::distance::distance_2d_xy(pos.x, pos.y, gm_pos.x, gm_pos.y),
        });
    }

    // The filter stays when the GM changes the page or deletes an NPC.
    let mut filter_params = String::new();
    if id > 0 {
        filter_params.push_str(&format!(" id={id}"));
    } else if let Some(n) = &name {
        filter_params.push_str(&format!(" name={n}"));
    }
    if radius > SCAN_DEFAULT_RADIUS {
        filter_params.push_str(&format!(" radius={radius}"));
    }

    // A page number that is too high shows the last page.
    let pages = (list.len() / SCAN_PAGE_SIZE
        + usize::from(!list.len().is_multiple_of(SCAN_PAGE_SIZE))) as i32;
    let pager = if pages > 1 {
        next_prev_pager(
            &format!("bypass -h admin_scan{filter_params}"),
            page,
            pages,
            " page=",
        )
    } else {
        String::new()
    };
    let current = if page > pages { pages - 1 } else { page };
    let start = (SCAN_PAGE_SIZE as i32 * current).max(0) as usize;

    let mut rows = String::new();
    for row in list.iter().skip(start).take(SCAN_PAGE_SIZE) {
        let name = if row.name.is_empty() {
            "No name NPC"
        } else {
            &row.name
        };
        rows.push_str(&format!(
            "<tr><td width=\"45\">{}</td>\
             <td><a action=\"bypass -h admin_move_to {} {} {}\">{name}</a></td>\
             <td width=\"60\">{}</td>\
             <td width=\"54\"><a action=\"bypass -h admin_deleteNpcByObjectId{filter_params} page={page} objectId={}\"><font color=\"LEVEL\">Delete</font></a></td></tr>",
            row.npc_id,
            row.x,
            row.y,
            row.z,
            helpers::format_amount(row.dist_2d.round() as i64),
            row.oid,
        ));
    }

    let pages_html = if pages > 0 {
        format!("<center><table width=\"100%\" cellspacing=0><tr>{pager}</tr></table></center>")
    } else {
        String::new()
    };
    super::menu::show_admin_html_replace(
        world,
        client_id,
        "scan.htm",
        &[("data", rows), ("pages", pages_html)],
    );
}

/// The links to the pages: `1 | 2 3 4 | 9 10`. They are the pages around the current one,
/// the first two and the last two.
pub(super) fn default_pager(bypass: &str, current: i32, pages: i32) -> String {
    const SEP: &str = "<td align=center> | </td>";
    const OFFSET: i32 = 2;
    let entry = |i: i32| -> String {
        if i == current {
            format!("<td>{}</td>", i + 1)
        } else {
            format!(
                "<td><button action=\"{bypass} {i}\" value=\"{}\" width=\"40\" height=\"15\" \
                 back=\"L2UI_CT1.Button_DF\" fore=\"L2UI_CT1.Button_DF\"></td>",
                i + 1
            )
        }
    };
    let pager_start = (current - OFFSET).max(0);
    let pager_finish = (current + OFFSET + 1).min(pages);
    let mut s = String::new();
    if pager_start > OFFSET {
        for i in 0..OFFSET {
            s.push_str(&entry(i));
        }
        s.push_str(SEP);
    }
    for i in pager_start..pager_finish {
        s.push_str(&entry(i));
    }
    if pages > pager_finish {
        s.push_str(SEP);
        for i in (pages - OFFSET).max(0)..pages {
            s.push_str(&entry(i));
        }
    }
    s
}

/// The links `First | Prev | Page: x/y | Next | Last`. `page_prefix` stands before the
/// number of the page in the command.
///
/// The links are words, because the client cannot show a `<` in the text.
pub(super) fn next_prev_pager(bypass: &str, current: i32, pages: i32, page_prefix: &str) -> String {
    let last = (pages - 1).max(0);
    let button = |target: i32, label: &str, disabled: bool| -> String {
        if disabled {
            format!("<td align=center>{label}</td>")
        } else {
            format!(
                "<td><button action=\"{bypass}{page_prefix}{target}\" value=\"{label}\" \
                 width=\"40\" height=\"15\" back=\"L2UI_CT1.Button_DF\" fore=\"L2UI_CT1.Button_DF\"></td>"
            )
        }
    };
    const SEP: &str = "<td align=center> | </td>";
    let mut s = String::new();
    s.push_str(&button(0, "First", current <= 0));
    s.push_str(SEP);
    s.push_str(&button(current - 1, "Prev", current <= 0));
    s.push_str(SEP);
    s.push_str(&format!(
        "<td align=\"center\">Page: {}/{}</td>",
        current + 1,
        pages.max(1)
    ));
    s.push_str(SEP);
    s.push_str(&button(current + 1, "Next", current >= last));
    s.push_str(SEP);
    s.push_str(&button(last, "Last", current >= last));
    s
}

/// `//deleteNpcByObjectId objectId=<id>`: the "Delete" link of the scan list. It removes
/// the NPC and shows the list again.
pub(super) fn admin_delete_npc_by_object_id(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
) {
    if args.is_empty() {
        send_message(
            world,
            client_id,
            "Usage: //deletenpcbyobjectid objectId=<object_id>",
        );
        return;
    }
    let target_oid = bypass_param(args, "objectId")
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(0);
    if target_oid == 0 {
        // The message about an unknown NPC follows as well.
        send_message(world, client_id, "objectId is not set!");
    }
    let Some(region) = position::region_cell_of(world, target_oid)
        .filter(|_| world.objects.has_component::<Npc>(&target_oid))
    else {
        send_message(
            world,
            client_id,
            "NPC does not exist or object_id does not belong to an NPC",
        );
        return;
    };
    let npc_id = world
        .objects
        .get_component::<Npc>(&target_oid)
        .map_or(0, |n| n.npc_id);
    let name = npc::npc_template_name(world, npc_id);
    npc::despawn_npc(world, target_oid, region);
    send_message(world, client_id, &format!("{name} have been deleted."));
    // The list keeps its page and filters.
    admin_scan(world, client_id, object_id, args);
}

/// The value of an argument such as `id=5`. Upper and lower case make no difference.
fn bypass_param<'a>(args: &[&'a str], key: &str) -> Option<&'a str> {
    args.iter().find_map(|tok| {
        let (k, v) = tok.split_once('=')?;
        k.eq_ignore_ascii_case(key).then_some(v)
    })
}

/// `//summon <id> [count]`: below 1000000 it creates an item, otherwise the NPC `id -
/// 1000000`.
pub(super) fn admin_summon(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(id) = helpers::nth_arg::<i32>(args, 0) else {
        send_message(world, client_id, "Incorrect format for command 'summon'");
        return;
    };
    let count = helpers::nth_arg::<i64>(args, 1).unwrap_or(1);
    if id <= 0 || count <= 0 {
        return;
    }
    if id < 1_000_000 {
        inventory::give_item_with_earned_message(world, client_id, object_id, id, count);
    } else {
        send_message(
            world,
            client_id,
            "This is only a temporary spawn. The mob(s) will NOT respawn.",
        );
        let npc_id = (id - 1_000_000).to_string();
        let cnt = count.to_string();
        admin_spawn(world, client_id, object_id, &[&npc_id, &cnt]);
    }
}

/// `//delete`: removes the selected NPC.
pub(super) fn admin_delete(world: &mut World, client_id: u32, object_id: i32) {
    let Some(target) = target::current(world, object_id) else {
        send_message(world, client_id, "Select an NPC first.");
        return;
    };
    if !world.objects.has_component::<Npc>(&target) {
        send_message(world, client_id, "Target is not an NPC.");
        return;
    }
    npc::despawn_npc_by_oid(world, target);
}

/// `//unspawnall`: removes every living NPC. `//respawnall` brings them back.
pub(super) fn admin_unspawnall(world: &mut World, client_id: u32) {
    let all: Vec<(i32, (i32, i32))> = {
        let mut v = Vec::new();
        world
            .objects
            .for_each_mut::<(&Npc, &crate::model::components::space::RegionCell)>(|(n, r)| {
                v.push((n.object_id, r.0))
            });
        v
    };
    let count = all.len();
    for (oid, region) in all {
        npc::despawn_npc(world, oid, region);
    }
    send_message(world, client_id, &format!("{count} NPCs deleted."));
}

/// `//respawnall`: removes all NPCs and places them again as at the server start. The
/// players nearby must be told about them, which is not necessary at a real start.
pub(super) fn admin_respawnall(world: &mut World, client_id: u32) {
    admin_unspawnall(world, client_id);
    let spawned = npc::spawn_all(world);
    // Raid bosses and grand bosses are not placed by the step above, so they are brought
    // back here.
    crate::game_loop::boss_respawn::resolve_boot(world, Vec::new());
    crate::game_loop::grand_boss::resolve_at_boot(world);
    for oid in npc_object_ids(world) {
        npc::introduce_npc(world, oid);
    }
    send_message(world, client_id, &format!("{spawned} NPCs respawned."));
}

/// The object ids of all NPCs, collected first because showing them changes the world.
fn npc_object_ids(world: &mut World) -> Vec<i32> {
    let mut out = Vec::new();
    world
        .objects
        .for_each_mut::<&Npc>(|npc| out.push(npc.object_id));
    out
}

/// `//spawnnight` and `//spawnday`: brings the monsters of the night or of the day at once.
/// The next real change of day and night ends it.
pub(super) fn admin_spawn_phase(world: &mut World, client_id: u32, night: bool) {
    npc::spawn_scripts::on_day_night_change(world, night);
    send_message(
        world,
        client_id,
        if night {
            "Night spawns are up."
        } else {
            "Day spawns are up."
        },
    );
}

/// `//spawn_reload`: reads the spawn files again and places all NPCs new.
pub(super) fn admin_spawn_reload(world: &mut World, client_id: u32) {
    let root = world.data.root.clone();
    world.data.spawn_data = crate::data::SpawnData::load_from(&root);
    send_message(world, client_id, "Spawn data reloaded from disk.");
    admin_respawnall(world, client_id);
}

/// `//instance_spawns <instance_id>`: lists the living NPCs of an instance, at most 50
/// because of the client. 0 is the normal world and not an instance.
pub(super) fn admin_instance_spawns(world: &mut World, client_id: u32, args: &[&str]) {
    let Some(instance_id) = helpers::nth_arg::<i32>(args, 0) else {
        send_message(
            world,
            client_id,
            "Usage //instance_spawns <instance_number>",
        );
        return;
    };
    if instance_id <= 0 {
        send_message(world, client_id, "Invalid instance number.");
        return;
    }
    let Some(instance) = world.instances.get(instance_id) else {
        send_message(
            world,
            client_id,
            &format!("Cannot find instance {instance_id}"),
        );
        return;
    };
    // Dead NPCs are left out.
    let npcs: Vec<i32> = instance.npcs.clone();
    let mut rows = String::new();
    let (mut shown, mut skipped) = (0, 0);
    for npc_oid in npcs {
        if helpers::is_dead(world, npc_oid) {
            continue;
        }
        if shown >= 50 {
            skipped += 1;
            continue;
        }
        let Some(pos) = maybe_position(world, npc_oid) else {
            continue;
        };
        rows.push_str(&format!(
            "<tr><td>{}</td><td><a action=\"bypass -h admin_move_to {} {} {}\">Go</a></td></tr>",
            npc::npc_name_or_empty(world, npc_oid),
            pos.x,
            pos.y,
            pos.z
        ));
        shown += 1;
    }
    let html = format!(
        "<html><table width=\"100%\"><tr>\
         <td width=45><button value=\"Main\" action=\"bypass admin_admin\" width=45 height=21 \
         back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\"></td>\
         <td width=180><center><font color=\"LEVEL\">Spawns for {instance_id}</font></td>\
         <td width=45><button value=\"Back\" action=\"bypass -h admin_current_player\" width=45 \
         height=21 back=\"L2UI_ct1.button_df\" fore=\"L2UI_ct1.button_df\"></td></tr></table><br>\
         <table width=\"100%\"><tr><td width=200>NpcName</td><td width=70>Action</td></tr>\
         {rows}<tr><td>Skipped:</td><td>{skipped}</td></tr></table></body></html>"
    );
    super::menu::send_admin_html_content(world, client_id, &html);
}
