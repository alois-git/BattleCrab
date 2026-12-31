//! Commands for skills and buffs.

use super::guard::{self, Guard, OrReject};
use crate::game_loop::clans::clan_name_or_empty;
use crate::game_loop::helpers::player_name_or_empty;
use crate::game_loop::helpers::send_to_client;
use crate::game_loop::helpers::{nth_arg, send_sm_bare_to_client};
use crate::game_loop::skills::skill_by_id;
use crate::game_loop::{clans, helpers};
use crate::model::Player;
use crate::model::components::skills::{Buffs, SkillBook};
use crate::network::server_packets::sm_ids;
use crate::world::World;

use super::send_message;
use crate::game_loop::combat::target;

/// `//add_skill <id> [level]`: gives the target or the GM a skill.
pub(super) fn admin_add_skill(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(skill_id) = nth_arg::<i32>(args, 0) else {
        send_message(world, client_id, "Usage: //add_skill <id> [level]");
        return;
    };
    let level = nth_arg::<i32>(args, 1).unwrap_or(1).max(1);
    if world.data.skill_data.get(skill_id, level).is_none() {
        send_message(
            world,
            client_id,
            &format!("Skill {skill_id} level {level} does not exist."),
        );
        return;
    }
    let target = target::current_player(world, object_id).unwrap_or(object_id);
    if let Some(book) = world.objects.get_component_mut::<SkillBook>(&target) {
        book.0.insert(skill_id, level);
    }
    // A passive skill works at once.
    super::super::stats::passive_skills::refresh_conditioned_passives(world, target);
    refresh_skill_list(world, target);
    // Both are told the name of the skill, and both get a new skill list.
    let skill_name = world
        .data
        .skill_data
        .get(skill_id, level)
        .map(|s| s.name.clone())
        .unwrap_or_default();
    if let Some(tc) = helpers::client_for_player(world, target) {
        send_message(
            world,
            tc,
            &format!("Admin gave you the skill {skill_name}."),
        );
    }
    let target_name = player_name_or_empty(world, target);
    send_message(
        world,
        client_id,
        &format!("You gave the skill {skill_name} to {target_name}."),
    );
    refresh_skill_list(world, object_id);
    show_char_skills(world, client_id, target);
}

/// `//remove_skill <id>`: takes a skill from the target or the GM.
pub(super) fn admin_remove_skill(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(skill_id) = nth_arg::<i32>(args, 0) else {
        send_message(world, client_id, "Usage: //remove_skill <id>");
        return;
    };
    let target = target::current_player(world, object_id).unwrap_or(object_id);
    if let Some(book) = world.objects.get_component_mut::<SkillBook>(&target) {
        book.0.remove(&skill_id);
    }
    super::super::stats::passive_skills::refresh_conditioned_passives(world, target);
    refresh_skill_list(world, target);
    send_message(world, client_id, &format!("Removed skill {skill_id}."));
    show_char_skills(world, client_id, target);
}

/// `//setskill <id> <level>`: gives the GM a skill.
pub(super) fn admin_setskill(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let (Some(id), Some(level)) = (nth_arg::<i32>(args, 0), nth_arg::<i32>(args, 1)) else {
        send_message(world, client_id, "Usage: //setskill <id> <level>");
        return;
    };
    if world.data.skill_data.get(id, level).is_none() {
        send_message(
            world,
            client_id,
            &format!("No such skill found. Id: {id} Level: {level}"),
        );
        return;
    }
    if let Some(book) = world.objects.get_component_mut::<SkillBook>(&object_id) {
        book.0.insert(id, level);
    }
    super::super::stats::passive_skills::refresh_conditioned_passives(world, object_id);
    refresh_skill_list(world, object_id);
    send_message(
        world,
        client_id,
        &format!("You added yourself skill {id} level {level}."),
    );
}

/// `//give_all_skills`: gives the target every skill that the class can learn at this
/// level. `//give_all_skills_fs` does the same.
pub(super) fn admin_give_all_skills(world: &mut World, client_id: u32, object_id: i32) {
    let result = give_all_skills(world, client_id, object_id);
    guard::finish(world, client_id, result);
}

fn give_all_skills(world: &mut World, client_id: u32, object_id: i32) -> Guard<()> {
    let target = target::current_player(world, object_id).or_sm(sm_ids::INVALID_TARGET)?;
    super::death::give_all_available_skills(world, target);
    refresh_skill_list(world, target);
    let name = player_name_or_empty(world, target);
    send_message(
        world,
        client_id,
        &format!("Gave available skills to {name}."),
    );
    show_char_skills(world, client_id, target);
    Ok(())
}

/// `//give_clan_skills` and `//give_all_clan_skills`: gives the clan of the target all
/// skills for its level. With `include_squad` also those of the Royal Guards and Knights.
pub(super) fn admin_give_clan_skills(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    include_squad: bool,
) {
    let result = give_clan_skills(world, client_id, object_id, include_squad);
    guard::finish(world, client_id, result);
}

fn give_clan_skills(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    include_squad: bool,
) -> Guard<()> {
    use crate::network::server_packets::SmParam;
    let target = target::current_player(world, object_id).or_sm(sm_ids::INVALID_TARGET)?;
    let clan_id = clans::clan_of(world, target).or_sm(sm_ids::THE_TARGET_MUST_BE_A_CLAN_MEMBER)?;
    let target_name = player_name_or_empty(world, target);
    // The GM is warned if the target is not the leader, but the clan gets the skills all
    // the same.
    if world
        .clans
        .get(&clan_id)
        .map(|c| c.leader_id != target)
        .unwrap_or(true)
    {
        helpers::send_sm_to_client(
            world,
            client_id,
            sm_ids::S1_IS_NOT_A_CLAN_LEADER,
            &[SmParam::Text(target_name.clone())],
        );
    }
    let count = clans::give_clan_skills(world, clan_id, include_squad);
    let clan_name = clan_name_or_empty(world, clan_id);
    send_message(
        world,
        client_id,
        &format!("You gave {count} skills to {target_name}'s clan {clan_name}."),
    );
    if let Some(cid) = helpers::client_for_player(world, target) {
        send_message(world, cid, &format!("Your clan received {count} skills."));
    }
    Ok(())
}

/// `//remove_all_skills`: takes all skills from the target.
pub(super) fn admin_remove_all_skills(world: &mut World, client_id: u32, object_id: i32) {
    let result = remove_all_skills(world, client_id, object_id);
    guard::finish(world, client_id, result);
}

fn remove_all_skills(world: &mut World, client_id: u32, object_id: i32) -> Guard<()> {
    let target = target::current_player(world, object_id).or_sm(sm_ids::INVALID_TARGET)?;
    if let Some(book) = world.objects.get_component_mut::<SkillBook>(&target) {
        book.0.clear();
    }
    // The player also loses the clan skills, but only until the next login, because the
    // clan still has them.
    clans::remove_clan_skills_from_member(world, target);
    refresh_skill_list(world, target);
    let name = player_name_or_empty(world, target);
    send_message(
        world,
        client_id,
        &format!("You have removed all skills from {name}."),
    );
    show_char_skills(world, client_id, target);
    Ok(())
}

/// `//get_skills`: replaces the GM's skills by those of the target. `//reset_skills` brings
/// the own ones back.
pub(super) fn admin_get_skills(world: &mut World, client_id: u32, object_id: i32) {
    let result = get_skills(world, client_id, object_id);
    guard::finish(world, client_id, result);
}

fn get_skills(world: &mut World, client_id: u32, object_id: i32) -> Guard<()> {
    let target = target::current_player(world, object_id).or_sm(sm_ids::INVALID_TARGET)?;
    (target != object_id)
        .then_some(())
        .or_msg("You cannot use this on yourself.")?;
    let src = world
        .objects
        .get_component::<SkillBook>(&target)
        .cloned()
        .unwrap_or_default();
    if let Some(book) = world.objects.get_component_mut::<SkillBook>(&object_id) {
        book.0.clear();
        for (&id, &lvl) in &src.0 {
            book.0.insert(id, lvl);
        }
    }
    super::super::stats::passive_skills::refresh_conditioned_passives(world, object_id);
    refresh_skill_list(world, object_id);
    let name = player_name_or_empty(world, target);
    send_message(
        world,
        client_id,
        &format!("You now have all the skills of {name}."),
    );
    show_char_skills(world, client_id, target);
    Ok(())
}

/// Shows `charskills.htm` for the target.
pub(super) fn show_char_skills(world: &mut World, client_id: u32, target: i32) {
    let Some(p) = world.objects.get_component::<Player>(&target).cloned() else {
        send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    };
    let r: Vec<(&str, String)> = vec![
        ("name", p.name.clone()),
        ("level", p.level.to_string()),
        ("class", p.class_id.to_string()),
    ];
    super::menu::show_admin_html_replace(world, client_id, "charskills.htm", &r);
}

/// `//reset_skills`: gives the target the skills of the class again.
pub(super) fn admin_reset_skills(world: &mut World, client_id: u32, object_id: i32) {
    let result = reset_skills(world, client_id, object_id);
    guard::finish(world, client_id, result);
}

fn reset_skills(world: &mut World, client_id: u32, object_id: i32) -> Guard<()> {
    let target = target::current_player(world, object_id).or_sm(sm_ids::INVALID_TARGET)?;
    if let Some(book) = world.objects.get_component_mut::<SkillBook>(&target) {
        book.0.clear();
    }
    super::death::reward_skills(world, target);
    refresh_skill_list(world, target);
    send_message(world, client_id, "Skills reset to class defaults.");
    show_char_skills(world, client_id, target);
    Ok(())
}

/// `//cast` and `//castnow <id> [level]`: applies a skill to the target or the GM. Both
/// work at once and without an animation of the cast.
pub(super) fn admin_cast(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(id) = nth_arg::<i32>(args, 0) else {
        send_message(world, client_id, "Usage: //cast <skillId> <skillLevel>");
        return;
    };
    let level = nth_arg::<i32>(args, 1).unwrap_or_else(|| world.data.skill_data.max_level(id));
    let Some(skill) = skill_by_id(world, id, level) else {
        send_message(
            world,
            client_id,
            &format!("Skill with id: {id}, level: {level} not found."),
        );
        return;
    };
    let target = target::current(world, object_id).unwrap_or(object_id);
    send_message(
        world,
        client_id,
        &format!("Admin casting {} ({id},{level})", skill.name),
    );
    crate::game_loop::skills::effects::apply_skill_effects(world, object_id, target, &skill);
}

/// The commands that only open a page about skills: `//show_skills`, `//skill_list`,
/// `//skill_index <n>` and `//remove_skills [page]`.
pub(super) fn admin_skill_menu(world: &mut World, client_id: u32, command: &str, args: &[&str]) {
    if command == "admin_remove_skills" {
        let page = nth_arg::<usize>(args, 0).unwrap_or(0);
        remove_skills_page(world, client_id, page);
        return;
    }
    let path = match command {
        "admin_skill_list" | "admin_show_skills" => "skills.htm".to_string(),
        "admin_skill_index" => format!("skills/{}.htm", args.first().copied().unwrap_or("1")),
        _ => "skills.htm".to_string(),
    };
    super::menu::show_admin_html(world, client_id, &path);
}

/// Lists the skills of the target. A click on one removes it.
///
/// The last link leads to an empty page, because the pages count from 0 and one too many is
/// accepted.
fn remove_skills_page(world: &mut World, client_id: u32, page: usize) {
    let gm = world.player_oid(client_id).unwrap_or(0);
    let Some(target) = target::current_player(world, gm) else {
        send_sm_bare_to_client(world, client_id, sm_ids::THAT_IS_THE_INCORRECT_TARGET);
        return;
    };
    let Some(p) = world.objects.get_component::<Player>(&target).cloned() else {
        send_sm_bare_to_client(world, client_id, sm_ids::THAT_IS_THE_INCORRECT_TARGET);
        return;
    };
    // Sorted, so that the order stays the same.
    let mut skills: Vec<(i32, i32)> = world
        .objects
        .get_component::<SkillBook>(&target)
        .map(|b| b.0.iter().map(|(&id, &lvl)| (id, lvl)).collect())
        .unwrap_or_default();
    skills.sort_unstable();

    const PER_PAGE: usize = 30;
    let mut max_pages = skills.len() / PER_PAGE;
    if skills.len() > (PER_PAGE * max_pages) {
        max_pages += 1;
    }
    let page = page.min(max_pages);
    let start = (PER_PAGE * page).min(skills.len());
    let end = (start + PER_PAGE).min(skills.len());

    let mut html = String::with_capacity(600 + (end - start) * 120);
    html.push_str(
        "<html><body><table width=260><tr><td width=40><button value=\"Main\" action=\"bypass admin_admin\" width=40 height=15 back=\"sek.cbui94\" fore=\"sek.cbui92\"></td><td width=180><center>Character Selection Menu</center></td><td width=40><button value=\"Back\" action=\"bypass -h admin_show_skills\" width=40 height=15 back=\"sek.cbui94\" fore=\"sek.cbui92\"></td></tr></table><br><br><center>Editing <font color=\"LEVEL\">",
    );
    html.push_str(&p.name);
    html.push_str("</font></center><br><table width=270><tr><td>Lv: ");
    html.push_str(&p.level.to_string());
    html.push(' ');
    html.push_str(&p.class_id.to_string());
    html.push_str("</td></tr></table><br><table width=270><tr><td>Note: Dont forget that modifying players skills can</td></tr><tr><td>ruin the game...</td></tr></table><br><center>Click on the skill you wish to remove:</center><br><center><table width=270><tr>");
    for x in 0..max_pages {
        html.push_str(&format!(
            "<td><a action=\"bypass -h admin_remove_skills {x}\">P{}</a></td>",
            x + 1
        ));
    }
    html.push_str("</tr></table></center><br><table width=270><tr><td width=80>Name:</td><td width=60>Level:</td><td width=40>Id:</td></tr>");
    for &(id, lvl) in &skills[start..end] {
        let name = world
            .data
            .skill_data
            .get(id, lvl)
            .map(|s| s.name.clone())
            .unwrap_or_default();
        html.push_str(&format!(
            "<tr><td width=80><a action=\"bypass -h admin_remove_skill {id}\">{name}</a></td><td width=60>{lvl}</td><td width=40>{id}</td></tr>"
        ));
    }
    html.push_str("</table><br><center><table>Remove skill by ID :<tr><td>Id: </td><td><edit var=\"id_to_remove\" width=110></td></tr></table></center><center><button value=\"Remove skill\" action=\"bypass -h admin_remove_skill $id_to_remove\" width=110 height=15 back=\"sek.cbui94\" fore=\"sek.cbui92\"></center><br><center><button value=\"Back\" action=\"bypass -h admin_current_player\" width=40 height=15 back=\"sek.cbui94\" fore=\"sek.cbui92\"></center></body></html>");
    super::menu::send_admin_html_content(world, client_id, &html);
}

pub(crate) fn refresh_skill_list(world: &World, target: i32) {
    let Some(cid) = helpers::client_for_player(world, target) else {
        return;
    };
    let Some(packet) = helpers::skill_list_packet(world, target) else {
        return;
    };
    send_to_client(world, cid, packet);
}

/// `//buff <skillId> [level]`: applies a skill to the target or the GM as if it had been
/// cast.
pub(super) fn admin_buff(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(skill_id) = nth_arg::<i32>(args, 0) else {
        send_message(world, client_id, "Usage: //buff <skillId> [level]");
        return;
    };
    let level = nth_arg::<i32>(args, 1).unwrap_or(1).max(1);
    let Some(skill) = skill_by_id(world, skill_id, level) else {
        send_message(
            world,
            client_id,
            &format!("Skill {skill_id} level {level} does not exist."),
        );
        return;
    };
    let target = target::current(world, object_id).unwrap_or(object_id);
    crate::game_loop::skills::effects::apply_skill_effects(world, object_id, target, &skill);
}

/// `//getbuffs`: lists the buffs of the target, each with a button to remove it.
pub(super) fn admin_getbuffs(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    show_buffs(world, client_id, object_id, args, false);
}

/// `//getbuffs_ps`: the same window for the passive effects.
pub(super) fn admin_getbuffs_ps(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    show_buffs(world, client_id, object_id, args, true);
}

/// Buffs on one page.
const BUFF_PAGE_SIZE: usize = 3;

fn is_player_or_npc(world: &World, oid: i32) -> bool {
    world.objects.has_component::<Player>(&oid)
        || world.objects.has_component::<crate::model::npc::Npc>(&oid)
}

/// The player with this name, or the player or NPC with this object id.
fn player_or_npc(world: &World, name_or_id: &str) -> Option<i32> {
    super::find_online_player(world, name_or_id).or_else(|| {
        name_or_id
            .parse()
            .ok()
            .filter(|&oid| is_player_or_npc(world, oid))
    })
}

/// Shows the active or the passive effects of the target. The links in the window carry the
/// object id, so that they still work when the target has changed.
fn show_buffs(world: &mut World, client_id: u32, object_id: i32, args: &[&str], passive: bool) {
    let target = match args.first() {
        Some(name_or_id) => match player_or_npc(world, name_or_id) {
            Some(oid) => oid,
            None => {
                send_message(
                    world,
                    client_id,
                    &format!("The player {name_or_id} is not online."),
                );
                return;
            }
        },
        None => target::current(world, object_id)
            .filter(|&oid| is_player_or_npc(world, oid))
            // Without a target it is the GM.
            .unwrap_or(object_id),
    };
    let name = world
        .objects
        .get_component::<Player>(&target)
        .map(|p| p.name.clone())
        .or_else(|| {
            let npc = world
                .objects
                .get_component::<crate::model::npc::Npc>(&target)?;
            Some(npc.template(world)?.name.clone())
        })
        .unwrap_or_default();
    let now = world.tick;
    // `//getbuffs <name|object id> <page>`
    let page: i32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
    let total = world
        .objects
        .get_component::<Buffs>(&target)
        .map(|b| b.0.iter().filter(|x| x.passive == passive).count())
        .unwrap_or(0);
    let pages = total.div_ceil(BUFF_PAGE_SIZE) as i32;
    // A page number that is one too high shows an empty page. No button leads there.
    let current = if page > pages { pages - 1 } else { page.max(0) };
    let start = (BUFF_PAGE_SIZE as i32 * current).max(0) as usize;
    let mut rows = String::new();
    if let Some(buffs) = world.objects.get_component::<Buffs>(&target) {
        for b in buffs
            .0
            .iter()
            .filter(|x| x.passive == passive)
            .skip(start)
            .take(BUFF_PAGE_SIZE)
        {
            let skill = world.data.skill_data.get(b.skill_id, b.skill_level);
            let sname = skill
                .map(|s| s.name.clone())
                .unwrap_or_else(|| format!("Skill {}", b.skill_id));
            let time = if passive {
                "P".to_string()
            } else {
                format!("{}s", b.expires_at_tick.saturating_sub(now) / 10)
            };
            rows.push_str(&format!(
                "<tr><td width=200>{sname} Lv {}</td><td width=50>{time}</td>\
                 <td><button value=\"X\" action=\"bypass -h admin_stopbuff {target} {}\" \
                 width=30 height=21 back=\"sek.cbui94\" fore=\"sek.cbui92\"></td></tr>",
                b.skill_level, b.skill_id
            ));
        }
    }
    let r: Vec<(&str, String)> = vec![
        ("targetName", name),
        ("targetObjId", target.to_string()),
        ("buffs", format!("<table>{rows}</table>")),
        // The number of all effects, not only of this page.
        ("skillSize", total.to_string()),
        (
            "buffsText",
            if passive {
                "Hide Passives".into()
            } else {
                "Show Passives".into()
            },
        ),
        (
            "passives",
            if passive { String::new() } else { "_ps".into() },
        ),
        (
            "pages",
            if pages > 1 {
                format!(
                    "<table width=280 cellspacing=0><tr>{}</tr></table>",
                    super::spawn::default_pager(
                        &format!(
                            "bypass -h admin_getbuffs{} {target}",
                            if passive { "_ps" } else { "" }
                        ),
                        current,
                        pages,
                    )
                )
            } else {
                String::new()
            },
        ),
    ];
    super::menu::show_admin_html_replace(world, client_id, "getbuff_skills.htm", &r);
}

/// `//areacancel <radius>`: removes the buffs of all players in the radius.
pub(super) fn admin_areacancel(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(radius) = nth_arg::<i32>(args, 0) else {
        send_message(world, client_id, "Usage: //areacancel <radius>");
        return;
    };
    for oid in super::creatures_in_range(world, object_id, radius, true, false) {
        crate::game_loop::skills::effects::expire_active_buffs(world, oid);
    }
    send_message(
        world,
        client_id,
        &format!("All effects canceled within radius {radius}"),
    );
}

/// `//removereuse [name]`: the player can use all skills again at once.
pub(super) fn admin_removereuse(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let result = removereuse(world, client_id, object_id, args);
    guard::finish(world, client_id, result);
}

fn removereuse(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) -> Guard<()> {
    // An offline player gets a text, a missing target a system message.
    let target = match args.first() {
        Some(name) => super::find_online_player(world, name)
            .or_msg(format!("The player {name} is not online."))?,
        None => target::current_player(world, object_id).or_sm(sm_ids::INVALID_TARGET)?,
    };
    if let Some(reuses) = world
        .objects
        .get_component_mut::<crate::model::components::skills::Reuses>(&target)
    {
        reuses.0.clear();
    }
    if let Some(cid) = helpers::client_for_player(world, target)
        && let Some(reuses) = world
            .objects
            .get_component::<crate::model::components::skills::Reuses>(&target)
    {
        let packet = crate::network::server_packets::skill_cool_time(reuses, world.tick);
        send_to_client(world, cid, packet);
    }
    let name = player_name_or_empty(world, target);
    send_message(
        world,
        client_id,
        &format!("Skill reuse was removed from {name}."),
    );
    Ok(())
}

/// `//stopbuff [<object id>] <skill id>`: removes one buff, from the target if no object is
/// given.
pub(super) fn admin_stopbuff(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let (target, skill_id) = match args {
        [oid, skill_id, ..] => (player_or_npc(world, oid), skill_id.parse().ok()),
        [skill_id] => (
            Some(target::current(world, object_id).unwrap_or(object_id)),
            skill_id.parse().ok(),
        ),
        [] => (None, None),
    };
    let (Some(target), Some(skill_id)) = (target, skill_id) else {
        send_message(
            world,
            client_id,
            "Usage: //stopbuff [<object id>] <skill id>",
        );
        return;
    };
    crate::game_loop::skills::effects::handle_buff_expire(world, target, skill_id);
    send_message(world, client_id, &format!("Removed buff {skill_id}."));
}

/// `//stopallbuffs [<object id>]`: removes all buffs, from the target if no object is given.
/// The penalties for the grade of items stay.
pub(super) fn admin_stopallbuffs(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let target = args
        .first()
        .and_then(|oid| player_or_npc(world, oid))
        .or_else(|| target::current(world, object_id))
        .unwrap_or(object_id);
    let count = crate::game_loop::skills::effects::expire_active_buffs(world, target);
    send_message(world, client_id, &format!("Removed {count} buff(s)."));
}

/// `//skill_class <class id> [page]`: the skills that a class learns, each with a link that
/// gives the highest level to the target.
pub(super) fn admin_skill_class(world: &World, client_id: u32, args: &[&str]) {
    const PER_PAGE: usize = 10;
    let Some(class_id) = nth_arg::<i32>(args, 0) else {
        return send_message(world, client_id, "Usage: //skill_class <class id> [page]");
    };
    let learned = world.data.skill_trees.highest_class_skills(class_id);
    let pages = learned.len().div_ceil(PER_PAGE).max(1);
    let page = nth_arg::<usize>(args, 1).unwrap_or(1).clamp(1, pages);
    let rows: String = learned
        .iter()
        .skip((page - 1) * PER_PAGE)
        .take(PER_PAGE)
        .map(|(skill_id, level)| {
            let skill = world.data.skill_data.get(*skill_id, *level);
            let name = skill.map_or("?", |s| s.name.as_str());
            format!(
                "<a action=\"bypass -h admin_add_skill {skill_id} {level}\">{name}</a> \
                 ({skill_id}, level {level})<br1>"
            )
        })
        .collect();
    let links: Vec<String> = (1..=pages)
        .map(|n| match n == page {
            true => n.to_string(),
            false => format!("<a action=\"bypass -h admin_skill_class {class_id} {n}\">{n}</a>"),
        })
        .collect();
    let page = [
        ("classname", world.data.class_list.class_name(class_id)),
        ("skilllist", rows),
        ("pages", links.join("&nbsp;")),
    ];
    super::menu::show_admin_html_replace(world, client_id, "charskills_class.htm", &page);
}
