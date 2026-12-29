//! Where events reach the scripts: the quest links, the `notify_*` functions, the check for
//! newly seen creatures, the quest timers, and the packets for the quest list and for
//! leaving a quest.

use super::QuestCtx;
use super::QuestScript;
use super::no_quest_html;
use super::send_no_quest_html;
use super::show_result;
use crate::game_loop::helpers::send_npc_html;
use crate::game_loop::{helpers, npc};

use crate::model::components::player::LastFolkNpc;
use crate::model::components::social::QuestTimerSeqs;
use crate::model::components::social::Quests;
use crate::network::enter_world as ew;
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::world::World;
use std::sync::Arc;
use tracing::warn;
/// The `QuestLink` bypass handler: `Quest` (chooser), `Quest <Name>`
/// (talk), `Quest <Name> <event>` (html-button event). `command` is the
/// full bypass command starting with `Quest`.
pub(crate) fn quest_link(
    world: &mut World,
    client_id: u32,
    player: i32,
    npc_oid: i32,
    command: &str,
) {
    // The links start with either `Quest` or `Script`.
    let rest = command
        .strip_prefix("Quest")
        .or_else(|| command.strip_prefix("Script"))
        .map(|r| r.trim())
        .unwrap_or("");
    if rest.is_empty() {
        show_quest_window_all(world, client_id, player, npc_oid);
    } else if let Some((name, event)) = rest.split_once(' ') {
        process_quest_event(world, client_id, player, npc_oid, name, event.trim());
    } else {
        show_quest_window(world, client_id, player, npc_oid, rest);
    }
}

/// Opens the quest window of an NPC. It offers the quests that the player already has and
/// that this NPC talks about, and every quest that starts here.
///
/// With no quest it shows the "no quest" page, with one it opens that quest, and with
/// several it shows a list to choose from. The list is sorted by quest id if
/// `OrderQuestListByQuestId` is on.
fn show_quest_window_all(world: &mut World, client_id: u32, player: i32, npc_oid: i32) {
    let npc_id = npc::npc_id_of(world, npc_oid).unwrap_or(0);
    let registry = world.quests.clone();
    let real = |q: &Arc<dyn QuestScript>| q.id() > 0 && q.id() < 20000;
    let has_state = |world: &World, q: &Arc<dyn QuestScript>| {
        world
            .objects
            .get_component::<Quests>(&player)
            .is_some_and(|qs| qs.0.contains_key(q.name()))
    };
    let mut options: Vec<Arc<dyn QuestScript>> = registry
        .talk_quests(npc_id)
        .into_iter()
        .filter(|q| real(q) && has_state(world, q))
        .chain(
            registry
                .start_quests(npc_id)
                .into_iter()
                .filter(|q| real(q)),
        )
        .collect();
    let mut seen = std::collections::HashSet::new();
    options.retain(|q| seen.insert(q.name()));
    order_quest_list(&mut options, world.cfg.general.order_quest_list_by_quest_id);
    let condition_meet = options.iter().any(|q| {
        let mut ctx = QuestCtx::new_simulated(world, client_id, player, npc_oid, q.clone());
        q.start_condition_html(&mut ctx).is_none()
    });
    let sponsor_quest =
        apprentice_online(world, player) && options.iter().any(|q| q.id() == TO_LEAD_AND_BE_LED);
    if !condition_meet || options.is_empty() {
        send_no_quest_html(world, client_id, npc_oid);
        helpers::send_action_failed(world, client_id);
    } else if options.len() > 1 || sponsor_quest {
        show_quest_choose_window(world, client_id, player, npc_oid, &options);
    } else {
        let name = options[0].name();
        show_quest_window(world, client_id, player, npc_oid, name);
    }
}

/// The two academy quests, in which the sponsor also takes part.
const TO_LEAD_AND_BE_LED: i32 = 118;
const THE_LEADER_AND_THE_FOLLOWER: i32 = 123;

fn apprentice_online(world: &World, player: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::Player>(&player)
        .map(|p| p.apprentice)
        .filter(|&a| a > 0)
        .is_some_and(|a| helpers::client_for_player(world, a).is_some())
}

/// Runs the script's talk handler on a [simulated] context and returns whether it would
/// only show `noquest.htm`. Nothing uses it at the moment.
///
/// [simulated]: QuestCtx::new_simulated
#[allow(dead_code)]
pub(crate) fn talk_shows_no_quest(
    world: &mut World,
    client_id: u32,
    player: i32,
    npc_oid: i32,
    script: &Arc<dyn QuestScript>,
) -> bool {
    let res = {
        let mut ctx = QuestCtx::new_simulated(world, client_id, player, npc_oid, script.clone());
        script.on_talk(&mut ctx)
    };
    match res {
        Some(html) => html == no_quest_html(world, player),
        None => false,
    }
}

/// Sorts the quests by id and removes duplicates.
pub(crate) fn order_quest_list(quests: &mut Vec<Arc<dyn QuestScript>>, enabled: bool) {
    if !enabled {
        return;
    }
    quests.sort_by_key(|q| q.id());
    quests.dedup_by_key(|q| q.id());
}

/// Shows the list of quests to choose from. Each link carries the quest's title and " (In
/// Progress)" or " (Done)". The sponsor of an academy member who is online also gets the
/// sponsor links of quests 118 and 123.
fn show_quest_choose_window(
    world: &mut World,
    client_id: u32,
    player: i32,
    npc_oid: i32,
    quests: &[Arc<dyn QuestScript>],
) {
    let mut sb = String::with_capacity(128);
    sb.push_str("<html><body>");
    let sponsor = apprentice_online(world, player);
    let mut state = "";
    for q in quests {
        match world
            .objects
            .get_component::<Quests>(&player)
            .and_then(|qs| qs.0.get(q.name()))
        {
            None => state = "",
            Some(qs) if qs.is_created() => state = "",
            Some(qs) if qs.is_started() => state = " (In Progress)",
            Some(qs) if qs.is_completed() => state = " (Done)",
            // Any other value changes nothing.
            Some(_) => {}
        }
        sb.push_str(&format!(
            "<a action=\"bypass npc_{npc_oid}_Script {}\">[{}{state}]</a><br>",
            q.name(),
            q.description(),
        ));
        if sponsor {
            let link = match q.id() {
                TO_LEAD_AND_BE_LED => Some("Q00118_ToLeadAndBeLed"),
                THE_LEADER_AND_THE_FOLLOWER => Some("Q00123_TheLeaderAndTheFollower"),
                _ => None,
            };
            if let Some(name) = link {
                sb.push_str(&format!(
                    "<a action=\"bypass Script {name} sponsor\">[{}{state} (Sponsor)]</a><br>",
                    q.description(),
                ));
            }
        }
    }
    sb.push_str("</body></html>");
    let content = sb.replace("%objectId%", &npc_oid.to_string());
    send_npc_html(world, client_id, npc_oid, &content);
}

/// Opens one quest at an NPC.
///
/// A player who carries too much (weight penalty 3 or a bag over 90 % full) is refused. So
/// is one with 25 active quests who does not have this one yet. If the player may not start
/// the quest, its page for that is shown. Otherwise the script answers with `on_talk`.
fn show_quest_window(
    world: &mut World,
    client_id: u32,
    player: i32,
    npc_oid: i32,
    quest_name: &str,
) {
    let registry = world.quests.clone();
    let Some(script) = registry.by_name(quest_name) else {
        send_no_quest_html(world, client_id, npc_oid);
        helpers::send_action_failed(world, client_id);
        return;
    };
    let real = script.id() >= 1 && script.id() < 20000;
    if real && inventory_blocks_quest(world, player) {
        helpers::send_to_client(
            world,
            client_id,
            server_packets::system_message_with(
                server_packets::sm_ids::PROGRESS_IN_A_QUEST_IS_POSSIBLE_ONLY_WHEN_YOUR_INVENTORY_S_WEIGHT_AND_VOLUME_ARE_LESS_THAN_80_PERCENT_OF_CAPACITY,
                &[],
            ),
        );
        return;
    }
    let has_state = world
        .objects
        .get_component::<Quests>(&player)
        .is_some_and(|q| q.0.contains_key(quest_name));
    if !has_state && real && active_quest_count(world, player) > 25 {
        let viewer = player;
        let html = crate::data::htm_cache::read_htm_for(
            world,
            viewer,
            format!("{}data/html/fullquest.html", world.data.root),
        )
        .unwrap_or_default();
        send_npc_html(world, client_id, npc_oid, &html);
        return;
    }
    world.objects.add_components(&player, LastFolkNpc(npc_oid));
    let res = {
        let mut ctx = QuestCtx::new(world, client_id, player, npc_oid, script.clone());
        let gate = if has_state {
            None
        } else {
            script.start_condition_html(&mut ctx)
        };
        match gate {
            Some(html) => Some(html),
            None => script.on_talk(&mut ctx),
        }
    };
    show_result(world, client_id, npc_oid, &script, res);
    helpers::send_action_failed(world, client_id);
}

/// A quest needs free space: less than the third weight penalty, and under 90 % of the
/// slots used.
fn inventory_blocks_quest(world: &World, player: i32) -> bool {
    use crate::game_loop::stats::weight;
    if weight::current_penalty(world, player) >= 3 {
        return true;
    }
    !weight::is_inventory_under_90(world, player)
}

/// The number of started quests with an id from 1 to 19999.
pub(crate) fn active_quest_count(world: &World, player: i32) -> usize {
    let Some(quests) = world.objects.get_component::<Quests>(&player) else {
        return 0;
    };
    quests
        .0
        .iter()
        .filter(|(name, qs)| {
            qs.is_started()
                && world
                    .quests
                    .quest_id(name)
                    .is_some_and(|id| (1..20000).contains(&id))
        })
        .count()
}

/// Sends an event from a page to its script.
fn process_quest_event(
    world: &mut World,
    client_id: u32,
    player: i32,
    npc_oid: i32,
    name: &str,
    event: &str,
) {
    let registry = world.quests.clone();
    let Some(script) = registry.by_name(name) else {
        warn!("Quest event for unknown quest [{name}].");
        return;
    };
    let res = {
        let mut ctx = QuestCtx::new(world, client_id, player, npc_oid, script.clone());
        script.on_event(&mut ctx, event)
    };
    show_result(world, client_id, npc_oid, &script, res);
}

/// Runs `on_first_talk` if a script owns this NPC's chat window. Returns whether one did,
/// so that the caller does not show the default window.
pub(crate) fn notify_first_talk(
    world: &mut World,
    client_id: u32,
    player: i32,
    npc_oid: i32,
    npc_id: i32,
) -> bool {
    let registry = world.quests.clone();
    let Some(script) = registry.first_talk_quest(npc_id) else {
        return false;
    };
    let res = {
        let mut ctx = QuestCtx::new(world, client_id, player, npc_oid, script.clone());
        script.on_first_talk(&mut ctx)
    };
    show_result(world, client_id, npc_oid, &script, res);
    true
}

/// A player has come into the aggro range of a monster that noticed them.
pub(crate) fn notify_aggro_range_enter(
    world: &mut World,
    npc_oid: i32,
    npc_id: i32,
    player_oid: i32,
) {
    let registry = world.quests.clone();
    let scripts = registry.aggro_enter_quests(npc_id);
    if scripts.is_empty() {
        return;
    }
    let Some(client_id) = helpers::client_for_player(world, player_oid) else {
        return;
    };
    for script in scripts {
        let mut ctx = QuestCtx::new(world, client_id, player_oid, npc_oid, script.clone());
        script.on_aggro_range_enter(&mut ctx);
    }
}

/// A monster answers the call of `caller`, which the player or their summon attacked.
pub(crate) fn notify_faction_call(
    world: &mut World,
    npc_oid: i32,
    caller: i32,
    player_oid: i32,
    is_summon: bool,
) {
    let registry = world.quests.clone();
    let npc_id = crate::game_loop::npc::npc_id_of(world, npc_oid).unwrap_or(0);
    let scripts = registry.faction_call_quests(npc_id);
    if scripts.is_empty() {
        return;
    }
    let Some(client_id) = helpers::client_for_player(world, player_oid) else {
        return;
    };
    for script in scripts {
        let mut ctx = QuestCtx::new(world, client_id, player_oid, npc_oid, script.clone());
        ctx.attack_is_summon = is_summon;
        script.on_faction_call(&mut ctx, caller);
    }
}

/// `ON_NPC_HATE`, asked by the aggro scan before a monster takes a first
/// interest in a player: `false` when a registered script vetoes it.
pub(crate) fn npc_hate_allows(
    world: &mut World,
    npc_oid: i32,
    npc_id: i32,
    player_oid: i32,
) -> bool {
    let registry = world.quests.clone();
    let scripts = registry.npc_hate_quests(npc_id);
    if scripts.is_empty() {
        return true;
    }
    let Some(client_id) = helpers::client_for_player(world, player_oid) else {
        return true;
    };
    scripts.into_iter().all(|script| {
        let mut ctx = QuestCtx::new(world, client_id, player_oid, npc_oid, script.clone());
        script.on_npc_hate(&mut ctx)
    })
}

/// An NPC has finished a cast. The acting player is the target of the cast, if the target
/// is a player.
pub(crate) fn notify_spell_finished(
    world: &mut World,
    npc_oid: i32,
    npc_id: i32,
    skill_id: i32,
    target_oid: i32,
) {
    let registry = world.quests.clone();
    let scripts = registry.spell_finished_quests(npc_id);
    if scripts.is_empty() {
        return;
    }
    let is_player_target = world
        .objects
        .get_component::<crate::model::Player>(&target_oid)
        .is_some();
    let (player, client_id) = if is_player_target {
        match helpers::client_for_player(world, target_oid) {
            Some(c) => (target_oid, c),
            None => (target_oid, 0),
        }
    } else {
        (0, 0)
    };
    for script in scripts {
        let mut ctx = QuestCtx::new(world, client_id, player, npc_oid, script.clone());
        script.on_spell_finished(&mut ctx, skill_id);
    }
}

/// A player has killed a monster. Runs after the rewards for the kill. The acting player is
/// the killer. Quests that share with the party choose the member themselves.
pub(crate) fn notify_kill(
    world: &mut World,
    killer_oid: i32,
    npc_oid: i32,
    npc_id: i32,
    is_summon: bool,
) {
    let registry = world.quests.clone();
    let scripts = registry.kill_quests(npc_id);
    if scripts.is_empty() {
        return;
    }
    let Some(client_id) = helpers::client_for_player(world, killer_oid) else {
        return;
    };
    for script in scripts {
        let mut ctx = QuestCtx::new(world, client_id, killer_oid, npc_oid, script.clone());
        // Some scripts make a spawned monster attack the summon or pet that landed the
        // kill.
        ctx.attack_is_summon = is_summon;
        script.on_kill(&mut ctx);
    }
}

/// A monster has taken damage from a player, the last hit included. `player_oid` is the
/// attacker or the owner of the attacking summon, and `is_summon` tells which. `skill_id`
/// is `None` for a normal attack.
#[cfg(test)]
pub(crate) fn notify_attack(
    world: &mut World,
    player_oid: i32,
    npc_oid: i32,
    npc_id: i32,
    skill_id: Option<i32>,
    is_summon: bool,
) {
    notify_attack_with_damage(world, player_oid, npc_oid, npc_id, skill_id, is_summon, 0.0);
}

/// [`notify_attack`] with the damage of the hit.
pub(crate) fn notify_attack_with_damage(
    world: &mut World,
    player_oid: i32,
    npc_oid: i32,
    npc_id: i32,
    skill_id: Option<i32>,
    is_summon: bool,
    damage: f64,
) {
    let registry = world.quests.clone();
    let scripts = registry.attack_quests(npc_id);
    if scripts.is_empty() {
        return;
    }
    let Some(client_id) = helpers::client_for_player(world, player_oid) else {
        return;
    };
    for script in scripts {
        let mut ctx = QuestCtx::new(world, client_id, player_oid, npc_oid, script.clone());
        ctx.attack_skill_id = skill_id;
        ctx.attack_is_summon = is_summon;
        ctx.attack_damage = damage;
        script.on_attack(&mut ctx);
    }
}

/// An NPC has seen a player cast a skill. `npc_is_target` tells whether the NPC is one of
/// the skill's targets.
pub(crate) fn notify_skill_see(
    world: &mut World,
    caster_oid: i32,
    npc_oid: i32,
    npc_id: i32,
    skill_id: i32,
    npc_is_target: bool,
) {
    let registry = world.quests.clone();
    let scripts = registry.skill_see_quests(npc_id);
    if scripts.is_empty() {
        return;
    }
    let Some(client_id) = helpers::client_for_player(world, caster_oid) else {
        return;
    };
    for script in scripts {
        let mut ctx = QuestCtx::new(world, client_id, caster_oid, npc_oid, script.clone());
        ctx.skill_see_targeted = npc_is_target;
        script.on_skill_see(&mut ctx, skill_id);
    }
}

/// Runs `on_login` of every script that listens to global events, after a player has
/// entered the world.
pub(crate) fn notify_login(world: &mut World, client_id: u32, player: i32) {
    let registry = world.quests.clone();
    for script in registry.global_event_quests() {
        let mut ctx = QuestCtx::new(world, client_id, player, 0, script.clone());
        script.on_login(&mut ctx);
    }
}

/// The `ON_PLAYER_PRESS_TUTORIAL_MARK` notification
/// (`RequestTutorialQuestionMark` 0x87).
pub(crate) fn notify_tutorial_mark(world: &mut World, client_id: u32, player: i32, mark_id: i32) {
    let registry = world.quests.clone();
    for script in registry.global_event_quests() {
        let mut ctx = QuestCtx::new(world, client_id, player, 0, script.clone());
        script.on_tutorial_mark(&mut ctx, mark_id);
    }
}

pub(crate) fn notify_level_changed(world: &mut World, player: i32) {
    notify_global(world, player, |script, ctx| script.on_level_changed(ctx));
}

pub(crate) fn notify_profession_change(world: &mut World, player: i32) {
    notify_global(world, player, |script, ctx| {
        script.on_profession_change(ctx)
    });
}

/// The `ON_PLAYER_BYPASS` notification, sent by `RequestBypassToServer` and
/// `RequestTutorialPassCmdToServer` after their own handling.
pub(crate) fn notify_player_bypass(world: &mut World, player: i32, command: &str) {
    notify_global(world, player, |script, ctx| {
        script.on_player_bypass(ctx, command)
    });
}

fn notify_global(
    world: &mut World,
    player: i32,
    notify: impl Fn(&Arc<dyn QuestScript>, &mut QuestCtx),
) {
    let registry = world.quests.clone();
    let scripts = registry.global_event_quests();
    if scripts.is_empty() {
        return;
    }
    let Some(client_id) = helpers::client_for_player(world, player) else {
        return;
    };
    for script in scripts {
        let mut ctx = QuestCtx::new(world, client_id, player, 0, script.clone());
        notify(&script, &mut ctx);
    }
}

/// `ON_CASTLE_SIEGE_START`, at the end of `siege::start_siege`.
pub(crate) fn notify_castle_siege_start(world: &mut World, castle_id: i32) {
    notify_siege_listeners(world, castle_id, |script, ctx| {
        script.on_castle_siege_start(ctx, castle_id)
    });
}

/// `ON_CASTLE_SIEGE_FINISH`, at the end of `siege::end_siege`.
pub(crate) fn notify_castle_siege_finish(world: &mut World, castle_id: i32) {
    notify_siege_listeners(world, castle_id, |script, ctx| {
        script.on_castle_siege_finish(ctx, castle_id)
    });
}

fn notify_siege_listeners(
    world: &mut World,
    castle_id: i32,
    notify: impl Fn(&Arc<dyn QuestScript>, &mut QuestCtx),
) {
    let registry = world.quests.clone();
    for name in registry.names() {
        let Some(script) = registry.by_name(name) else {
            continue;
        };
        if script.siege_castles().contains(&castle_id) {
            let mut ctx = QuestCtx::new(world, 0, 0, 0, script.clone());
            notify(&script, &mut ctx);
        }
    }
}

/// The `ON_PLAYER_ITEM_PICKUP` notification (fired from
/// `ground_items::pickup_ground_item` after the give).
pub(crate) fn notify_item_pickup(world: &mut World, client_id: u32, player: i32, item_id: i32) {
    let registry = world.quests.clone();
    for script in registry.global_event_quests() {
        let mut ctx = QuestCtx::new(world, client_id, player, 0, script.clone());
        script.on_item_pickup(&mut ctx, item_id);
    }
}

/// The `ON_CREATURE_ZONE_ENTER` notification for a player who just stepped
/// into script zone `zone_id` (fired from `revalidate_zone`).
pub(crate) fn notify_enter_zone(world: &mut World, player: i32, zone_id: i32) {
    let registry = world.quests.clone();
    let Some(client_id) = helpers::client_for_player(world, player) else {
        return;
    };
    for script in registry.enter_zone_quests(zone_id) {
        let mut ctx = QuestCtx::new(world, client_id, player, 0, script.clone());
        script.on_enter_zone(&mut ctx, zone_id);
    }
}

/// Handles a link in the tutorial window (`RequestTutorialPassCmdToServer` 0x86,
/// `RequestTutorialLinkHtml` 0x85).
///
/// `tutorial_close` and `close` shut the window. `Script <Name> <event>` runs at the last
/// NPC the player talked to, if the player is still beside it. Anything else goes to quest
/// 255, the tutorial. The links are not checked against the page that was shown, so no
/// other quest may run here without an NPC in reach.
pub(crate) fn handle_tutorial_bypass(world: &mut World, client_id: u32, bypass: &str) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let bypass = bypass.trim();
    if bypass == "tutorial_close" || bypass.eq_ignore_ascii_case("close") {
        helpers::send_tutorial_close(world, client_id);
        return;
    }
    if bypass.starts_with("Script ") {
        crate::game_loop::client::bypass::script_link_on_last_folk_npc(
            world, client_id, player, bypass,
        );
    } else {
        notify_tutorial_event(world, player, bypass);
    }
}

/// Sends an event to the tutorial if the player has it. Used for client events, level-up
/// (`CE40`), death (`CE30`) and low HP (`CE45`).
pub(crate) fn notify_tutorial_event(world: &mut World, player: i32, event: &str) {
    let name = crate::scripts::tutorial::QUEST_NAME;
    let has_state = world
        .objects
        .get_component::<Quests>(&player)
        .is_some_and(|q| q.0.contains_key(name));
    if !has_state {
        return;
    }
    let Some(client_id) = helpers::client_for_player(world, player) else {
        return;
    };
    process_quest_event(world, client_id, player, 0, name, event);
}

/// Tells scripts when an NPC sees a new creature. Runs once per second.
///
/// Each NPC that watches looks for players and NPCs in the regions around it, within its
/// aggro range, or within `AltPartyRange` if it has none. `on_creature_see` runs once for
/// each creature. The NPC remembers whom it has seen until it despawns.
pub(crate) fn handle_creature_see_sweep(world: &mut World) {
    let registry = world.quests.clone();
    let mut watchers: Vec<(
        i32,
        i32,
        (i32, i32),
        crate::model::components::space::Position,
    )> = Vec::new();
    world.objects.for_each_mut::<(
        &crate::model::npc::Npc,
        &crate::model::components::space::Position,
        &crate::model::components::stats::Vitals,
        &crate::model::components::space::RegionCell,
    )>(|(n, p, v, r)| {
        if !v.dead && registry.has_creature_see(n.npc_id) {
            watchers.push((n.object_id, n.npc_id, r.0, *p));
        }
    });
    for (npc_oid, npc_id, region, pos) in watchers {
        let range = {
            let aggro = world.data.npc_data.get(npc_id).map_or(0, |t| t.aggro_range);
            f64::from(if aggro > 0 {
                aggro
            } else {
                world.cfg.character.alt_party_range
            })
        };
        let instance = crate::game_loop::helpers::instance_of(world, npc_oid);
        let in_sight = |world: &World, oid: i32| {
            if crate::game_loop::helpers::instance_of(world, oid) != instance {
                return false;
            }
            if helpers::is_dead(world, oid) {
                return false;
            }
            crate::geo::distance::within_3d_xyz(world, oid, pos.x, pos.y, pos.z, range)
        };
        let mut fresh: Vec<i32> = Vec::new();
        // Players around the NPC. Invisible ones are not seen.
        for pid in world.players_visible_from(region).collect::<Vec<_>>() {
            let hidden = world
                .objects
                .get_component::<crate::model::components::player::AdminFlags>(&pid)
                .is_some_and(|f| f.hidden);
            if !hidden && in_sight(world, pid) {
                fresh.push(pid);
            }
        }
        // NPCs in the surrounding block.
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some(list) = world.npc_regions.get(&(region.0 + dx, region.1 + dy)) {
                    for &noid in list {
                        if noid != npc_oid && in_sight(world, noid) {
                            fresh.push(noid);
                        }
                    }
                }
            }
        }
        if world
            .objects
            .get_component::<crate::model::components::space::SeenCreatures>(&npc_oid)
            .is_none()
        {
            world.objects.add_components(
                &npc_oid,
                crate::model::components::space::SeenCreatures::default(),
            );
        }
        let newly: Vec<i32> = {
            let Some(seen) = world
                .objects
                .get_component_mut::<crate::model::components::space::SeenCreatures>(&npc_oid)
            else {
                continue;
            };
            fresh.into_iter().filter(|&c| seen.0.insert(c)).collect()
        };
        for creature in newly {
            let is_player = world
                .objects
                .has_component::<crate::model::Player>(&creature);
            let (player, client_id) = if is_player {
                (
                    creature,
                    helpers::client_for_player(world, creature).unwrap_or(0),
                )
            } else {
                (0, 0)
            };
            for script in registry.creature_see_quests(npc_id) {
                let mut ctx = QuestCtx::new(world, client_id, player, npc_oid, script.clone());
                script.on_creature_see(&mut ctx, creature);
            }
        }
    }
    world
        .scheduler
        .schedule(world.tick + 10, ScheduledTask::CreatureSeeSweep);
}

/// Runs [`QuestScript::on_load`] of every script at boot, after the static spawns.
pub(crate) fn notify_load(world: &mut World) {
    let registry = world.quests.clone();
    for name in registry.names() {
        if let Some(script) = registry.by_name(name) {
            let mut ctx = QuestCtx::new(world, 0, 0, 0, script.clone());
            script.on_load(&mut ctx);
        }
    }
}

pub(crate) fn notify_spawn(world: &mut World, npc_oid: i32, npc_id: i32) {
    let registry = world.quests.clone();
    let scripts = registry.spawn_quests(npc_id);
    for script in scripts {
        let mut ctx = QuestCtx::new(world, 0, 0, npc_oid, script.clone());
        script.on_spawn(&mut ctx);
    }
}

/// The NPC has reached the end of its move.
pub(crate) fn notify_move_finished(world: &mut World, npc_oid: i32) {
    let Some(npc_id) = npc::npc_id_of(world, npc_oid) else {
        return;
    };
    let registry = world.quests.clone();
    for script in registry.move_finished_quests(npc_id) {
        let mut ctx = QuestCtx::new(world, 0, 0, npc_oid, script.clone());
        script.on_move_finished(&mut ctx);
    }
}

/// Sends an event to every NPC within `radius` of the sender, in the same instance, whose
/// script listens for it. The height counts.
pub(crate) fn broadcast_event(
    world: &mut World,
    sender: i32,
    event: &str,
    radius: i32,
    reference: i32,
) {
    use crate::model::components::space::Position;
    let (Some(region), Some(origin)) = (
        crate::game_loop::space::position::region_cell_of(world, sender),
        world.objects.get_component::<Position>(&sender).copied(),
    ) else {
        return;
    };
    let instance = helpers::instance_of(world, sender);
    let registry = world.quests.clone();
    let mut receivers: Vec<(i32, Vec<Arc<dyn QuestScript>>)> = world
        .npcs_visible_from(region)
        .into_iter()
        .filter(|&oid| oid != sender && helpers::instance_of(world, oid) == instance)
        .filter(|oid| {
            world
                .objects
                .get_component::<Position>(oid)
                .is_some_and(|p| {
                    crate::geo::distance::dist3d_xyz(origin.x, origin.y, origin.z, p.x, p.y, p.z)
                        <= f64::from(radius)
                })
        })
        .filter_map(|oid| {
            let scripts = registry.event_received_quests(npc::npc_id_of(world, oid)?);
            (!scripts.is_empty()).then_some((oid, scripts))
        })
        .collect();
    receivers.sort_unstable_by_key(|(oid, _)| *oid);
    for (receiver, scripts) in receivers {
        for script in scripts {
            let mut ctx = QuestCtx::new(world, 0, 0, receiver, script.clone());
            script.on_event_received(&mut ctx, event, sender, reference);
        }
    }
}

/// `ScheduledTask::QuestTimer` firing: seq-check against `QuestTimerSeqs`,
/// then `on_timer`.
pub(crate) fn handle_quest_timer(
    world: &mut World,
    quest: &'static str,
    name: &str,
    player: i32,
    npc: i32,
    seq: u64,
) {
    let live = world
        .objects
        .get_component::<QuestTimerSeqs>(&player)
        .and_then(|t| t.0.get(&(quest, name.to_string())).copied());
    if live != Some(seq) {
        return; // cancelled or superseded
    }
    if let Some(t) = world.objects.get_component_mut::<QuestTimerSeqs>(&player) {
        t.0.remove(&(quest, name.to_string()));
    }
    let Some(client_id) = helpers::client_for_player(world, player) else {
        return;
    };
    let registry = world.quests.clone();
    let Some(script) = registry.by_name(quest) else {
        return;
    };
    let mut ctx = QuestCtx::new(world, client_id, player, npc, script.clone());
    script.on_timer(&mut ctx, name);
}

/// `RequestQuestList` (0x62): the client opened its quest journal and wants the quest list.
/// The packet has no body.
pub(crate) fn handle_request_quest_list(world: &World, client_id: u32) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(quests) = world.objects.get_component::<Quests>(&player) else {
        return;
    };
    let pkt = ew::quest_list(quests, &world.quests);
    helpers::send_to_client(world, client_id, pkt);
}

/// The player loses a started quest together with its items.
pub(crate) fn abandon_quest(world: &mut World, player: i32, quest_name: &str) {
    let registry = world.quests.clone();
    let (Some(script), Some(client_id)) = (
        registry.by_name(quest_name),
        helpers::client_for_player(world, player),
    ) else {
        return;
    };
    let mut ctx = QuestCtx::new(world, client_id, player, 0, script);
    if ctx.is_started() {
        ctx.exit_quest(true, false);
    }
}

pub(crate) fn handle_request_quest_abort(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = crate::network::client_packets::quests::RequestQuestAbort::read(body) else {
        return;
    };
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let registry = world.quests.clone();
    let Some(script) = registry.by_id(pkt.quest_id) else {
        return;
    };
    let mut ctx = QuestCtx::new(world, client_id, player, 0, script);
    if ctx.is_started() {
        ctx.exit_quest(true, false);
    }
}
