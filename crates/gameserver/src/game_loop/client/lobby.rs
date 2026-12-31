//! Everything before the player enters the world: login, the character list, creating,
//! deleting, restoring and selecting characters.

use crate::game_loop::clans::clan_name_or_empty;
use crate::game_loop::clans::clan_of;
use crate::game_loop::helpers::is_dead;
use crate::game_loop::helpers::send_to_client;
use crate::game_loop::helpers::{send_npc_html, send_npc_html_unvalidated};
use tracing::info;

use crate::db::{self, NewCharacter};
use crate::loginlink::LoginLinkCommand;
use crate::network::client_packets as cp;
use crate::network::client_packets::session::{AuthLogin, CharacterCreate};
use crate::network::server_packets;
use crate::session::{ClientSession, SessionKey};
use crate::world::{WaitingClient, World};

/// Sends the classes a new character can have.
pub(crate) fn handle_new_character(world: &mut World, client_id: u32) {
    if !matches!(
        world.clients.get(&client_id),
        Some(ClientSession::InLobby(_))
    ) {
        return;
    }
    let templates: Vec<_> = crate::data::player_template::CREATABLE_CLASSES
        .iter()
        .filter_map(|(class_id, race, _)| {
            world
                .data
                .player_templates
                .get(*class_id)
                .map(|t| (*class_id, *race, t))
        })
        .collect();
    send_to_client(
        world,
        client_id,
        server_packets::new_character_success(&templates),
    );
}

/// Checks the new character. The database thread then checks the name and the number of
/// characters, and saves it.
pub(crate) fn handle_character_create(world: &mut World, client_id: u32, body: &[u8]) {
    if !matches!(
        world.clients.get(&client_id),
        Some(ClientSession::InLobby(_))
    ) {
        return;
    }
    let Some(pkt) = CharacterCreate::read(body) else {
        return;
    };
    use crate::network::server_packets::char_create_fail as fail;
    // The reasons are 3 for a name that is too long, 4 for an invalid one and 0 for
    // anything else.
    //
    // A name must not contain any text from `ForbiddenNames`. The list has words that look
    // like an announcement in the chat.
    let lowered = pkt.name.to_ascii_lowercase();
    let forbidden = world
        .cfg
        .character
        .forbidden_names
        .iter()
        .any(|bad| lowered.contains(bad.as_str()));
    let name_ok = (1..=16).contains(&pkt.name.chars().count())
        && !pkt.name.is_empty()
        && pkt.name.chars().all(|c| c.is_alphanumeric())
        && !forbidden;
    let send = |world: &World, body: Vec<u8>| {
        send_to_client(world, client_id, body);
    };
    if pkt.name.chars().count() < 1 || pkt.name.chars().count() > 16 {
        return send(world, fail(3));
    }
    if !name_ok {
        return send(world, fail(4));
    }
    if !(0..=2).contains(&pkt.face)
        || pkt.hair_style < 0
        || (!pkt.is_female && pkt.hair_style > 4)
        || (pkt.is_female && pkt.hair_style > 6)
        || !(0..=3).contains(&pkt.hair_color)
    {
        return send(world, fail(0));
    }
    // Only base (creatable) classes; template must exist.
    let Some(race) = crate::data::player_template::creatable_race(pkt.class_id) else {
        return send(world, fail(0));
    };
    if !world.cfg.allowed_races.allows(race as i32) {
        return send(world, fail(0));
    }
    let Some(template) = world.data.player_templates.get(pkt.class_id) else {
        return send(world, fail(0));
    };
    let spawn = template
        .creation_points
        .first()
        .copied()
        .unwrap_or((0, 0, 0));
    let account = match world.clients.get(&client_id) {
        Some(ClientSession::InLobby(s)) => s.account().to_string(),
        _ => return,
    };
    // The character starts with full HP and MP. Its items are not worn yet, but that is
    // corrected when it enters the world.
    let no_mods = crate::model::components::stats::StatModifiers::default();
    let base_stats = crate::model::components::stats::BaseStats::of_class(template);
    let max_hp =
        crate::model::max_vitals::calc_max_hp(&world.data, template, &base_stats, 1, &no_mods)
            as i32;
    let max_mp = crate::model::max_vitals::calc_max_mp(
        &world.data,
        template,
        &base_stats,
        1,
        None,
        &no_mods,
    ) as i32;
    let skills = world.data.skill_trees.initial_skills(pkt.class_id);
    let items = resolve_initial_items(world, pkt.class_id);
    let (shortcuts, macros) = resolve_initial_shortcuts(world, pkt.class_id, &skills);
    let data = NewCharacter {
        account,
        name: pkt.name,
        race: race.ordinal(),
        class_id: pkt.class_id,
        sex: pkt.is_female as i32,
        face: pkt.face,
        hair_style: pkt.hair_style,
        hair_color: pkt.hair_color,
        x: spawn.0,
        y: spawn.1,
        z: spawn.2,
        max_hp,
        max_mp,
        skills,
        items,
        shortcuts,
        macros,
        started_quests: if world.cfg.character.disable_tutorial {
            Vec::new()
        } else {
            vec![crate::scripts::tutorial::QUEST_NAME]
        },
    };
    let _ = world
        .db
        .send(db::DbCommand::CreateCharacter { client_id, data });
}

/// The items a new character starts with, and which of them it wears. It equips them in a
/// temporary inventory, so the rules for equipping are the same as in the game.
pub(crate) fn resolve_initial_items(world: &World, class_id: i32) -> Vec<db::NewItem> {
    use crate::data::item_data;
    use crate::model::inventory::Inventory;

    let catalog = &world.data.item_data;
    let mut inv = Inventory::new();
    let mut next_temp_id = -1;
    let mut alloc = || {
        let id = next_temp_id;
        next_temp_id -= 1;
        id
    };

    for entry in world.data.initial_equipment.get(class_id) {
        let object_id = inv.add_item(catalog, alloc(), entry.item_id, entry.count);
        if entry.equipped {
            inv.equip_item(catalog, object_id);
        }
    }
    if world.starting_adena > 0 {
        inv.add_item(catalog, alloc(), item_data::ADENA_ID, world.starting_adena);
    }

    inv.items()
        .iter()
        .map(|item| db::NewItem {
            item_id: item.item_id,
            count: item.count,
            paperdoll_index: inv.paperdoll_slot_of(item.object_id),
        })
        .collect()
}

/// The shortcuts and macros a new character starts with. Skills that the character does not
/// know are left out. A shortcut to an item still has the item id, because the item is only
/// created when the character is saved.
pub(crate) fn resolve_initial_shortcuts(
    world: &World,
    class_id: i32,
    initial_skills: &[(i32, i32)],
) -> (Vec<db::NewShortcut>, Vec<crate::model::shortcut::Macro>) {
    use crate::model::shortcut::ShortcutType;
    let data = &world.data.initial_shortcuts;
    let mut shortcuts = Vec::new();
    let mut macros: Vec<crate::model::shortcut::Macro> = Vec::new();
    for sc in data.global().iter().chain(data.for_class(class_id)) {
        match sc.kind {
            ShortcutType::Skill if !initial_skills.iter().any(|&(id, _)| id == sc.id) => continue,
            ShortcutType::Macro => match data.macro_preset(sc.id) {
                Some(preset) => {
                    if !macros.iter().any(|m| m.id == preset.id) {
                        macros.push(preset.clone());
                    }
                }
                None => continue,
            },
            _ => {}
        }
        shortcuts.push(db::NewShortcut {
            slot: sc.slot,
            page: sc.page,
            kind: sc.kind,
            id: sc.id,
            level: sc.level,
        });
    }
    (shortcuts, macros)
}

/// The reasons in `CharDeleteFail`.
const DELETE_FAIL_CLAN_MEMBER: i32 = 2;
const DELETE_FAIL_CLAN_LEADER: i32 = 3;

/// Marks a character for deletion. A member of a clan must leave it first.
pub(crate) fn handle_character_delete(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(slot) = cp::session::read_char_slot(body) else {
        return;
    };
    let ClientSession::InLobby(s) = (match world.clients.get(&client_id) {
        Some(cs) => cs,
        None => return,
    }) else {
        return;
    };
    let Some(chr) = s.char_at(slot) else {
        s.send(server_packets::char_delete_fail(1)); // UNKNOWN
        return;
    };
    let (char_id, account, char_name) = (chr.object_id, s.account().to_string(), chr.name.clone());
    // The live clan roster, not the lobby list's `clan_id`, which is as old as
    // the login and misses a kick or a disbanded clan since then.
    let clan_refusal = world
        .clans
        .values()
        .find(|clan| clan.member(char_id).is_some())
        .map(|clan| {
            if clan.leader_id == char_id {
                DELETE_FAIL_CLAN_LEADER
            } else {
                DELETE_FAIL_CLAN_MEMBER
            }
        });
    if let Some(reason) = clan_refusal {
        s.send(server_packets::char_delete_fail(reason));
        let _ = world
            .db
            .send(db::DbCommand::LoadCharacters { client_id, account });
        return;
    }
    s.send(server_packets::char_delete_success());
    crate::game_loop::social::char_names::on_character_deleted(world, &char_name);
    if world.delete_days == 0 {
        let _ = world.db.send(db::DbCommand::DeleteCharacter { char_id });
        let _ = world
            .db
            .send(db::DbCommand::LoadCharacters { client_id, account });
    } else {
        let delete_time = commons::util::now_millis() + world.delete_days as i64 * 86_400_000;
        let _ = world.db.send(db::DbCommand::MarkDelete {
            client_id,
            account,
            char_id,
            delete_time,
        });
    }
}

/// Cancels the deletion of a character.
pub(crate) fn handle_character_restore(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(slot) = cp::session::read_char_slot(body) else {
        return;
    };
    let ClientSession::InLobby(s) = (match world.clients.get(&client_id) {
        Some(cs) => cs,
        None => return,
    }) else {
        return;
    };
    let Some(chr) = s.char_at(slot) else { return };
    let (char_id, account) = (chr.object_id, s.account().to_string());
    let _ = world.db.send(db::DbCommand::RestoreCharacter {
        client_id,
        account,
        char_id,
    });
}

/// Loads the chosen character. The client shows the loading screen and then sends
/// `EnterWorld`.
pub(crate) fn handle_character_select(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(slot) = cp::session::read_char_slot(body) else {
        return;
    };
    let ClientSession::InLobby(s) = (match world.clients.get(&client_id) {
        Some(cs) => cs,
        None => return,
    }) else {
        return;
    };
    let Some(mut chr) = s.char_at(slot).cloned() else {
        return;
    };
    // A banned character, account, address or computer cannot enter. The connection is
    // closed.
    let account = s.account().to_string();
    let ip = s.addr.ip().to_string();
    let hwid = world.hwids.get(&client_id).map(|h| h.mac_address.clone());
    if crate::game_loop::moderation::punishment::is_banned(
        world,
        chr.object_id,
        &account,
        &ip,
        hwid.as_deref(),
    ) {
        info!(
            "GameLoop: refused banned character '{}' (account {account}) at select.",
            chr.name
        );
        world.clients.remove(&client_id); // close(ServerClose)
        return;
    }
    // `DualboxCheckMaxPlayersPerIP` limits how many characters from one address can be in
    // the game. The player gets a page about it and stays at the character selection.
    let max_per_ip = world.cfg.dualbox.max_players_per_ip;
    if max_per_ip > 0 {
        let limit = max_per_ip + world.cfg.dualbox.whitelist.get(&ip).copied().unwrap_or(0);
        let in_game = world
            .clients
            .values()
            .filter(|cs| matches!(cs, ClientSession::InGame(_)))
            .filter(|cs| cs.addr().ip().to_string() == ip)
            .count();
        if in_game as i32 >= limit {
            let html = crate::data::htm_cache::read_htm(format!(
                "{}data/html/mods/IPRestriction.htm",
                world.data.root
            ))
            .unwrap_or_else(|| {
                "<html><body>Maximum %max% connection(s) per IP address allowed.</body></html>"
                    .to_string()
            })
            .replace("%max%", &limit.to_string());
            send_npc_html(world, client_id, 0, &html);
            return;
        }
    }
    // Correct the skills before the player is built, so that all stats are right from the
    // start.
    crate::game_loop::character::subclass::give_missing_start_skills(world, &mut chr);
    filter_skills_on_select(world, &mut chr);
    let mut bundle = crate::model::Player::from_char(&world.data, &chr);
    // Cooldowns continue where they stopped.
    bundle.restore_reuses(&chr, world.tick, commons::util::now_millis());
    // The buffs can only be applied when the character is in the world.
    bundle.restore_buffs(&chr);
    // A quest that does not exist any more is always dropped. `AutoDeleteInvalidQuestData`
    // only decides whether it is also deleted from the database.
    drop_invalid_quest_states(world, &mut bundle, chr.object_id);
    crate::game_loop::siege::move_off_battlefield_at_login(world, &mut bundle);
    let selected = server_packets::char_selected(
        &bundle.view(),
        s.play_ok1(),
        crate::game_loop::upkeep::game_time::game_time_minutes(),
    );

    let sky = server_packets::signs_sky(crate::game_loop::seven_signs::sky(world));
    if let Some(ClientSession::InLobby(s)) = world.clients.remove(&client_id) {
        let s = s.into_entering(bundle);
        s.send(sky);
        s.send(selected);
        info!(
            "GameLoop: client {client_id} selected character '{}'.",
            s.player().player.name
        );
        world
            .clients
            .insert(client_id, ClientSession::Entering(Box::new(s)));
    }
}

/// Drops the states of quests that do not exist any more. If `AutoDeleteInvalidQuestData`
/// is on, they are also deleted from the database.
pub(crate) fn drop_invalid_quest_states(
    world: &World,
    bundle: &mut crate::model::PlayerData,
    char_id: i32,
) {
    let registry = world.quests.clone();
    let invalid: Vec<String> = bundle
        .quests
        .0
        .keys()
        .filter(|name| registry.by_name(name).is_none())
        .cloned()
        .collect();
    if invalid.is_empty() {
        return;
    }
    for name in &invalid {
        tracing::warn!("Unknown quest {name} for char {char_id}; dropping its state.");
        bundle.quests.0.remove(name);
    }
    if world.cfg.general.auto_delete_invalid_quest_data {
        let _ = world.db.send(crate::db::DbCommand::DeleteQuestRows {
            char_id,
            quest_names: invalid,
        });
    }
}

/// Lowers or removes skills that are too high for the character's level, and adjusts their
/// shortcuts. Shortcuts of transformation skills stay.
fn filter_skills_on_select(world: &World, chr: &mut crate::db::CharData) {
    use crate::model::shortcut::ShortcutType;
    let subs: std::collections::HashMap<i32, i32> = chr
        .skills
        .iter()
        .filter(|&&(_, _, sub)| sub > 0)
        .map(|&(id, _, sub)| (id, sub))
        .collect();
    let mut skills: std::collections::HashMap<i32, i32> =
        chr.skills.iter().map(|&(id, lvl, _)| (id, lvl)).collect();
    let changes = crate::game_loop::death::maybe_skill_remove_on_delevel(
        world,
        chr.object_id,
        chr.class_id,
        chr.level,
        &mut skills,
    );
    if changes.is_empty() {
        return;
    }
    // A downgraded skill loses its enchant (the sub-level belongs to the level
    // it was enchanted at); an untouched one keeps it.
    chr.skills = skills
        .into_iter()
        .map(|(id, lvl)| {
            let keep = chr
                .skills
                .iter()
                .any(|&(cid, clvl, _)| cid == id && clvl == lvl);
            (
                id,
                lvl,
                if keep {
                    subs.get(&id).copied().unwrap_or(0)
                } else {
                    0
                },
            )
        })
        .collect();
    for (skill_id, action) in changes {
        match action {
            Some(new_level) => {
                for sc in chr
                    .shortcuts
                    .iter_mut()
                    .filter(|sc| sc.kind == ShortcutType::Skill && sc.id == skill_id)
                {
                    sc.level = new_level;
                }
            }
            None if !(3080..=3259).contains(&skill_id) => {
                chr.shortcuts
                    .retain(|sc| !(sc.kind == ShortcutType::Skill && sc.id == skill_id));
            }
            None => {}
        }
    }
}

/// The player enters the world. The client gets everything it needs to show the character
/// and its surroundings.
pub(crate) fn handle_enter_world(world: &mut World, client_id: u32) {
    let Some(ClientSession::Entering(s)) = world.clients.remove(&client_id) else {
        if let Some(cs) = world.clients.remove(&client_id) {
            world.clients.insert(client_id, cs);
        }
        return;
    };
    let (session, mut bundle) = s.into_ingame();
    // The clan is the source for who leads it, not the character.
    if let Some(clan) = world.clans.get(&bundle.player.clan_id) {
        bundle.player.clan_leader = clan.leader_id == bundle.player.object_id;
        bundle
            .player
            .set_clan_rank(clan.pledge_class_of(bundle.player.object_id));
    } else {
        bundle.player.clan_leader = false;
        bundle.player.set_clan_rank(0);
    }

    // Give the character missing skills. This must happen before the skills and shortcuts
    // are sent.
    let learned = {
        let granted = crate::game_loop::death::reward_skill_grants(
            &world.data,
            &world.cfg.character,
            bundle.player.class_id,
            bundle.player.level,
            &bundle.skills.0,
            bundle.player.is_gm(&world.data),
        );
        for &(id, lvl) in &granted {
            bundle.skills.0.insert(id, lvl);
            // The new skill is saved with the next save of the character.
            for sc in bundle.shortcuts.0.values_mut() {
                if sc.kind == crate::model::shortcut::ShortcutType::Skill && sc.id == id {
                    sc.level = lvl;
                }
            }
        }
        granted
            .iter()
            .map(|&(id, _)| id)
            .collect::<std::collections::HashSet<_>>()
            .len()
    };

    // The skills were already corrected at the character selection.

    let player = &bundle.player;
    let name = player.name.clone();
    use crate::game_loop::combat::pvp;
    use crate::game_loop::items::{enchant, item_mana};
    use crate::game_loop::skills::expertise;

    let object_id = player.object_id;
    let class_id_for_log = player.class_id;
    // Take the persisted buffs off the bundle before it's consumed; they're
    // re-applied below, once the entity exists.
    let pending_buffs = std::mem::take(&mut bundle.pending_buffs);
    let illegal_skills = std::mem::take(&mut bundle.illegal_skills);
    let saved_points = bundle.saved_points;
    bundle.spawn_into(world);
    info!(
        "GameLoop: '{name}' entered the world ({} online).",
        world.objects.count::<crate::model::Player>()
    );
    world
        .clients
        .insert(client_id, ClientSession::InGame(session));
    send_enter_world_burst(world, client_id, object_id, learned);
    // Illegal skills were removed when the character was selected, but nobody could be told
    // before the character was in the world. They often come from a bug and not from a
    // cheater, so game masters are only informed.
    for (skill_id, level) in &illegal_skills {
        let skill_name = world
            .data
            .skill_data
            .get(*skill_id, *level)
            .map(|s| s.name.clone())
            .unwrap_or_default();
        crate::game_loop::moderation::punishment::handle_illegal_player_action(
            world,
            object_id,
            &format!(
                "Player {name} has invalid skill {skill_name} ({skill_id}/{level}), \
                 class:{class_id_for_log}"
            ),
            crate::model::punishment::IllegalActionPunishment::Broadcast,
        );
    }

    // `EnterWorld`'s instance restore (`RestorePlayerInstance`): put the player
    // back into the instance they logged out of, if it is still running.
    crate::game_loop::space::instances::restore_on_login(world, object_id);
    // `EnterWorld`'s over-enchant sweep, before the protection window so a
    // punished login is still punished.
    enchant::over_enchant_sweep(world, object_id);
    // Monsters ignore the player until the first action.
    crate::game_loop::combat::spawn_protection::arm(world, object_id);
    // This must run before the grade penalty, which removes the bonuses of items with a
    // grade that is too high.
    crate::game_loop::stats::options::apply_equipped_item_options(world, object_id);
    // The character may wear items above their grade.
    expertise::refresh_expertise_penalty(world, object_id);
    crate::game_loop::stats::weight::refresh_weight_penalty(world, object_id);
    // The Death Penalty comes back.
    crate::game_loop::combat::death::death_penalty::restore(world, object_id);
    show_clan_notice_at_login(world, client_id, object_id);
    // Some passive skills only work with certain armor.
    crate::game_loop::stats::passive_skills::refresh_conditioned_passives(world, object_id);
    // Buffs continue with the time they had left at logout. This must happen before other
    // players see the character, so that they see its real speed.
    crate::game_loop::skills::effects::restore_persisted_buffs(world, object_id, &pending_buffs);
    crate::game_loop::skills::effects::restore_saved_points(world, object_id, saved_points);
    // A game master who logs in hidden must be hidden before other players see them.
    if world
        .objects
        .get_component::<crate::model::Player>(&object_id)
        .is_some_and(|p| p.is_gm(&world.data))
    {
        crate::game_loop::admin::apply_gm_startup(world, client_id, object_id);
    }
    // The character and the players around it now see each other.
    crate::game_loop::space::visibility::on_enter_world(world, client_id, object_id);
    // The others must see the owner first, so the pet comes back only now.
    crate::game_loop::servitor::restore_pet_on_login(world, object_id);
    crate::game_loop::servitor::restore_servitor_on_login(world, object_id);
    // A character who still has a cursed weapon is cursed again. Cursed weapons in the bag
    // of anyone else are removed.
    crate::game_loop::items::cursed_weapon::on_enter_world(world, client_id, object_id);
    let _ = world.db.send(crate::db::DbCommand::SetCharacterOnline {
        char_id: object_id,
        is_online: true,
    });
    // Schedules the first autosave.
    let due = world.tick + world.cfg.character.character_data_store_interval_ticks;
    world.player_autosave_due.insert(object_id, due);
    crate::game_loop::character::reco::check_on_enter_world(world, object_id);
    // Finds the zones the character stands in.
    crate::game_loop::space::zones::revalidate_zone(world, object_id, true);
    // "Your friend just logged in" + FriendStatus(ONLINE) to online friends.
    crate::game_loop::social::friends::on_enter_world(world, object_id);
    // Pledge window to the member + online ping to the rest of the clan.
    crate::game_loop::clans::on_enter_world(world, client_id, object_id);
    // `EnterWorld`'s Seal of Strife skill and Seven Signs period message.
    crate::game_loop::seven_signs::on_enter_world(world, client_id, object_id);
    crate::game_loop::admin::announcements::on_enter_world(world, client_id);
    // Tell the sponsor or the apprentice that the player is online.
    crate::game_loop::clans::academy::notify_partner_on_login(world, object_id);
    // Re-apply Olympiad hero status to a crowned character.
    crate::game_loop::olympiad::on_enter_world(world, object_id);
    // The title and color for the number of PvP kills. They are sent with the packets
    // below.
    pvp::update_pvp_title_and_color(world, object_id, false);
    // Puts a jailed player back into jail, or releases one whose time is over.
    crate::game_loop::moderation::punishment::on_enter_world(world, client_id, object_id);
    crate::game_loop::space::no_restart::on_enter_world(world, object_id);
    // The tutorial starts here.
    crate::game_loop::quests::notify_login(world, client_id, object_id);
    // Removes what is left of an offline shop.
    crate::game_loop::commerce::offline_trade::on_enter_world(world, object_id);
    // Every worn shadow item loses a point of mana at login. Otherwise logging in and out
    // would make it last forever.
    item_mana::on_enter_world(world, object_id);

    // A character who logged out dead is still dead.
    if is_dead(world, object_id) {
        let opts = crate::game_loop::death::die_options(world, object_id);
        send_to_client(world, client_id, server_packets::die(object_id, opts));
    }
    crate::game_loop::character::player_info::broadcast_user_info(world, object_id);
    if let Some(pos) = world
        .objects
        .get_component::<crate::model::components::space::Position>(&object_id)
        .copied()
    {
        send_to_client(
            world,
            client_id,
            server_packets::validate_location(object_id, pos.x, pos.y, pos.z, pos.heading),
        );
    }
    crate::game_loop::helpers::send_action_failed(world, client_id);
}

/// The packets that a client needs when it enters the world. Their order matters.
fn send_enter_world_burst(world: &World, client_id: u32, object_id: i32, learned: usize) {
    use crate::model::components::{player, skills, social};
    use crate::network::enter_world as ew;
    let mut out: Vec<Vec<u8>> = Vec::new();
    if let Some(ui) = crate::game_loop::character::player_info::user_info_packet(world, object_id) {
        out.push(ui);
    }
    let objects = &world.objects;
    if let Some(macros) = objects.get_component::<player::Macros>(&object_id) {
        out.extend(server_packets::send_all_macros(macros));
    }
    if let Some(inv) = objects.get_component::<crate::model::inventory::Inventory>(&object_id) {
        out.push(ew::item_list(inv, &world.data, false));
    }
    if let Some(sc) = objects.get_component::<player::Shortcuts>(&object_id) {
        out.push(server_packets::shortcut_init(sc));
    }
    if let Some(p) = objects.get_component::<crate::model::Player>(&object_id)
        && let Some(henna) = objects.get_component::<skills::HennaSlots>(&object_id)
    {
        out.push(crate::game_loop::character::henna::henna_info_packet(
            &world.data,
            p.class_id,
            henna,
        ));
    }
    if let Some(quests) = objects.get_component::<social::Quests>(&object_id) {
        out.push(ew::quest_list(quests, &world.quests));
    }
    for pkt in out.drain(..) {
        send_to_client(world, client_id, pkt);
    }
    crate::game_loop::helpers::send_etc_status_update(world, client_id, object_id);
    if let (Some(p), Some(mods)) = (
        objects.get_component::<crate::model::Player>(&object_id),
        objects.get_component::<crate::model::components::stats::StatModifiers>(&object_id),
    ) {
        out.push(ew::ex_storage_max_count(
            p.race,
            p.is_gm(&world.data),
            &world.cfg.character,
            mods,
        ));
    }
    if let Some(friends) = objects.get_component::<social::Friends>(&object_id) {
        out.push(crate::game_loop::social::friends::friend_list_packet(
            world, friends,
        ));
    }
    out.push(ew::system_message(ew::SM_WELCOME));
    // `giveAvailableSkills` notice (only the `AutoLearnSkills` path shows it).
    if world.cfg.character.auto_learn_skills && learned > 0 {
        out.push(server_packets::system_message_with(
            server_packets::sm_ids::S1_2,
            &[server_packets::SmParam::Text(format!(
                "You have learned {learned} new skills."
            ))],
        ));
    }
    for pkt in out.drain(..) {
        send_to_client(world, client_id, pkt);
    }
    crate::game_loop::admin::refresh_skill_list(world, object_id);
    if let Some(reuses) = objects.get_component::<skills::Reuses>(&object_id) {
        send_to_client(
            world,
            client_id,
            server_packets::skill_cool_time(reuses, world.tick),
        );
    }
}

/// `AuthLogin`: asks the login server whether the session key of the account is valid.
pub(crate) fn handle_auth_login(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = AuthLogin::read(body) else {
        return;
    };
    if pkt.login_name.is_empty() {
        world.clients.remove(&client_id); // closeNow
        return;
    }
    // Allowed only once per connection.
    if !matches!(
        world.clients.get(&client_id),
        Some(ClientSession::Connecting(_))
    ) {
        return;
    }
    let account = pkt.login_name;
    // addGameServerLogin: reject a duplicate login for the account.
    if world.login.accounts_in_gameserver.contains_key(&account) {
        world.clients.remove(&client_id); // close(null)
        return;
    }
    world
        .login
        .accounts_in_gameserver
        .insert(account.clone(), client_id);
    let key = SessionKey::new(pkt.login_key1, pkt.login_key2, pkt.play_key1, pkt.play_key2);
    world.login.waiting.insert(
        account.clone(),
        WaitingClient {
            client_id,
            session_key: key,
        },
    );
    let _ = world
        .login
        .link
        .send(LoginLinkCommand::PlayerAuthRequest { account, key });
}

/// Shows the clan's notice, if it is switched on.
pub(in crate::game_loop) fn show_clan_notice_at_login(
    world: &mut World,
    client_id: u32,
    object_id: i32,
) {
    let notice = clan_of(world, object_id)
        .and_then(|clan_id| world.clan_notices.get(&clan_id).cloned())
        .and_then(|(enabled, text)| enabled.then_some(text));
    let Some(text) = notice else {
        // Without a clan notice, the player gets the server news if `ShowServerNews` is on.
        show_server_news(world, client_id, object_id);
        return;
    };
    let Some(clan_id) = clan_of(world, object_id) else {
        return;
    };
    let clan_name = clan_name_or_empty(world, clan_id);
    let Some(html) = crate::data::htm_cache::read_htm_for(
        world,
        object_id,
        format!("{}data/html/clanNotice.htm", world.data.root),
    ) else {
        return;
    };
    let html = html.replace("%clan_name%", &clan_name).replace(
        "%notice_text%",
        &text.replace("\r\n", "<br>").replace('\n', "<br>"),
    );
    send_npc_html_unvalidated(world, client_id, &html);
}

/// `EnterWorld`'s `Config.SERVER_NEWS` branch: `html/servnews.htm`, shown only
/// to a player with no clan notice waiting.
fn show_server_news(world: &World, client_id: u32, object_id: i32) {
    if !world.cfg.general.show_server_news {
        return;
    }
    let Some(html) = crate::data::htm_cache::read_htm_for(
        world,
        object_id,
        format!("{}data/html/servnews.htm", world.data.root),
    ) else {
        return;
    };
    send_npc_html(world, client_id, 0, &html);
}
