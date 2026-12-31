//! Sends each client packet to its handler by its opcode. Very small handlers are written
//! here.

use super::lobby;
use crate::game_loop::admin::refresh_skill_list;
use crate::game_loop::party;
use crate::game_loop::social::friends;
use crate::network::client_packets::{self as cp, ex_opcodes as exop, opcodes as cop};
use crate::network::server_packets;
use crate::session::ClientSession;
use crate::world::World;
use tracing::trace;

use super::bypass::handle_request_bypass_to_server;
use super::flood;
use super::probes::Probe;
use crate::game_loop::combat::death::{handle_appearing, handle_request_restart_point};
use crate::game_loop::combat::{duel, handle_attack_request};
use crate::game_loop::social::chat::{block_list, handle_say2};

use crate::game_loop::items::{
    augment, enchant, ground_items, handle_request_item_list, handle_request_un_equip_item,
    handle_use_item,
};

use crate::game_loop::net::{handle_logout, handle_request_restart};

use super::shortcuts::{
    handle_request_delete_macro, handle_request_make_macro, handle_request_short_cut_del,
    handle_request_short_cut_reg,
};
use crate::game_loop::combat::target::{handle_action, handle_request_target_canceld};
use crate::game_loop::skills::cast::handle_request_magic_skill_use;
use crate::game_loop::skills::handle_request_acquire_skill;
use crate::game_loop::space::position::{
    handle_move_backward_to_location, handle_validate_position,
};

/// Handles one decrypted packet. Which opcodes are allowed depends on how far the client
/// has logged in.
pub(crate) fn on_packet(world: &mut World, client_id: u32, data: Vec<u8>) {
    let Some(&opcode) = data.first() else { return };
    let body = &data[1..];
    trace!(
        "client {client_id} → opcode 0x{opcode:02x} ({} B)",
        data.len()
    );
    log_client_packet(world, opcode as u16, false);
    // `//debug packets on` switches this on.
    if world.debug_packets {
        tracing::info!(
            "[packet-debug] client {client_id} → opcode 0x{opcode:02x} ({} B)",
            data.len()
        );
    }
    if !opcode_allowed(world.clients.get(&client_id), opcode) {
        return;
    }
    let is_refused_walk = opcode == cop::MOVE_TO_LOCATION && is_tower_spectator(world, client_id);
    if is_refused_walk || is_refused_to_spectators(opcode) && is_spectator(world, client_id) {
        crate::game_loop::helpers::send_action_failed(world, client_id);
        return;
    }
    // Extended packets (0xD0) are checked in [`on_ex_packet`], where their second opcode is
    // known.
    if let Some(action) = flood::action_for_opcode(opcode)
        && !flood::gate(world, client_id, action)
    {
        // A refused exchange also closes the exchange list.
        if opcode == cop::MULTI_SELL_CHOOSE
            && let Some(player) = world.player_oid(client_id)
        {
            world
                .objects
                .remove_component::<crate::model::components::commerce::ActiveMultisell>(&player);
        }
        return;
    }
    // These five actions end the protection after a spawn.
    if matches!(
        opcode,
        cop::ACTION
            | cop::ATTACK_REQUEST
            | cop::MOVE_TO_LOCATION
            | cop::REQUEST_MAGIC_SKILL_USE
            | cop::USE_ITEM
    ) && let Some(player) = world.player_oid(client_id)
    {
        crate::game_loop::combat::spawn_protection::on_action_request(world, client_id, player);
    }
    match opcode {
        cop::AUTH_LOGIN => lobby::handle_auth_login(world, client_id, body),
        cop::NEW_CHARACTER => lobby::handle_new_character(world, client_id),
        cop::CHARACTER_CREATE => lobby::handle_character_create(world, client_id, body),
        cop::CHARACTER_DELETE => lobby::handle_character_delete(world, client_id, body),
        cop::CHARACTER_RESTORE => lobby::handle_character_restore(world, client_id, body),
        cop::CHARACTER_SELECT => lobby::handle_character_select(world, client_id, body),
        cop::ENTER_WORLD => lobby::handle_enter_world(world, client_id),
        // Board or leave a boat.
        cop::REQUEST_GET_ON_VEHICLE => {
            crate::game_loop::space::boats::handle_get_on_off_vehicle(world, client_id, body, true)
        }
        cop::REQUEST_GET_OFF_VEHICLE => {
            crate::game_loop::space::boats::handle_get_on_off_vehicle(world, client_id, body, false)
        }
        // Walking on the deck of a boat.
        cop::REQUEST_MOVE_TO_LOCATION_IN_VEHICLE => {
            crate::game_loop::space::boats::handle_move_in_vehicle(world, client_id, body)
        }
        // RequestSkillCoolTime (IN_GAME): resend the reuse timers.
        cop::REQUEST_SKILL_COOL_TIME => {
            if let Some(cs @ ClientSession::InGame(session)) = world.clients.get(&client_id)
                && let Some(reuses) = world
                    .objects
                    .get_component::<crate::model::components::skills::Reuses>(
                        &session.player_object_id(),
                    )
            {
                cs.send(server_packets::skill_cool_time(reuses, world.tick));
            }
        }
        cop::REQUEST_SKILL_LIST => {
            if let Some(ClientSession::InGame(session)) = world.clients.get(&client_id) {
                refresh_skill_list(world, session.player_object_id());
            }
        }
        cop::REQUEST_ITEM_LIST => handle_request_item_list(world, client_id),
        cop::USE_ITEM => handle_use_item(world, client_id, body),
        cop::REQUEST_UN_EQUIP_ITEM => handle_request_un_equip_item(world, client_id, body),
        cop::REQUEST_DESTROY_ITEM => {
            crate::game_loop::items::handle_request_destroy_item(world, client_id, body)
        }
        cop::REQUEST_CRYSTALLIZE_ITEM => {
            crate::game_loop::items::handle_request_crystallize_item(world, client_id, body)
        }
        cop::REQUEST_DROP_ITEM => ground_items::handle_request_drop_item(world, client_id, body),
        cop::REQUEST_PACKAGE_SENDABLE_ITEM_LIST => {
            crate::game_loop::commerce::warehouse::handle_package_sendable_list(
                world, client_id, body,
            )
        }
        cop::REQUEST_PACKAGE_SEND => {
            crate::game_loop::commerce::warehouse::handle_package_send(world, client_id, body)
        }
        cop::REQUEST_BLOCK => block_list::handle_request_block(world, client_id, body),
        cop::SEND_WARE_HOUSE_DEPOSIT_LIST => {
            crate::game_loop::commerce::warehouse::handle_deposit(world, client_id, body)
        }
        cop::SEND_WARE_HOUSE_WITH_DRAW_LIST => {
            crate::game_loop::commerce::warehouse::handle_withdraw(world, client_id, body)
        }
        cop::REQUEST_ENCHANT_ITEM => enchant::handle_enchant(world, client_id, body),
        cop::REQUEST_MAGIC_SKILL_USE => handle_request_magic_skill_use(world, client_id, body),
        cop::REQUEST_ACQUIRE_SKILL => handle_request_acquire_skill(world, client_id, body),
        cop::REQUEST_ACQUIRE_SKILL_INFO => {
            crate::game_loop::skills::handle_request_acquire_skill_info(world, client_id, body)
        }
        cop::ACTION => handle_action(world, client_id, body),
        cop::ATTACK_REQUEST => handle_attack_request(world, client_id, body),
        cop::APPEARING => handle_appearing(world, client_id),
        cop::REQUEST_RESTART_POINT => handle_request_restart_point(world, client_id, body),
        cop::REQUEST_TARGET_CANCELD => handle_request_target_canceld(world, client_id, body),
        cop::MOVE_TO_LOCATION => handle_move_backward_to_location(world, client_id, body),
        cop::VALIDATE_POSITION => handle_validate_position(world, client_id, body),
        cop::CANNOT_MOVE_ANYMORE => {
            crate::game_loop::space::position::handle_cannot_move_anymore(world, client_id, body)
        }
        cop::MOVE_WITH_DELTA => {}
        // RequestSocialAction / ChangeMoveType2 / ChangeWaitType2: the
        // client's `/social…`, walk/run and sit/stand toggles.
        cop::REQUEST_SOCIAL_ACTION => {
            super::actions::handle_request_social_action(world, client_id, body)
        }
        cop::CHANGE_MOVE_TYPE2 => super::actions::handle_change_move_type2(world, client_id, body),
        cop::CHANGE_WAIT_TYPE2 => super::actions::handle_change_wait_type2(world, client_id, body),
        // RequestRecordInfo (IN_GAME): resend UserInfo and every visible
        // object's info.
        cop::REQUEST_RECORD_INFO => {
            if let Some(player) = world.player_oid(client_id) {
                crate::game_loop::space::visibility::resend_visible_info(world, client_id, player);
            }
        }
        cop::NET_PING => {
            if let Some(cs @ ClientSession::InGame(_)) = world.clients.get(&client_id) {
                cs.send(server_packets::net_ping(
                    crate::game_loop::upkeep::game_time::game_time_minutes(),
                ));
            }
        }
        // Nothing needs these packets.
        cop::REQUEST_PLEDGE_EXTENDED_INFO
        | cop::GAME_GUARD_REPLY
        | cop::REQUEST_SURRENDER_PERSONALLY
        | cop::REQUEST_BUY_PROCURE => {}
        // The answers to a clan war request are ignored on purpose. Wars start and end
        // without asking the other clan, so no client has a reason to send them. Handling
        // them would let a forged answer to another request, such as a party invite, start
        // a war.
        cop::REQUEST_REPLY_START_PLEDGE_WAR
        | cop::REQUEST_REPLY_STOP_PLEDGE_WAR
        | cop::REQUEST_REPLY_SURRENDER_PLEDGE_WAR => {}
        // The siege window is opened by the siege manager of the castle, not by this
        // packet.
        cop::REQUEST_SIEGE_INFO => {}
        cop::REQUEST_SHORT_CUT_REG => handle_request_short_cut_reg(world, client_id, body),
        cop::REQUEST_SHORT_CUT_DEL => handle_request_short_cut_del(world, client_id, body),
        cop::REQUEST_MAKE_MACRO => handle_request_make_macro(world, client_id, body),
        cop::REQUEST_DELETE_MACRO => handle_request_delete_macro(world, client_id, body),
        cop::SAY2 => handle_say2(world, client_id, body),
        cop::REQUEST_PETITION => {
            crate::game_loop::moderation::petition::on_request_petition(world, client_id, body)
        }
        cop::REQUEST_PETITION_CANCEL => {
            crate::game_loop::moderation::petition::on_request_petition_cancel(world, client_id)
        }
        cop::PETITION_VOTE => {
            crate::game_loop::moderation::petition::on_petition_vote(world, client_id, body)
        }
        cop::REQUEST_BYPASS_TO_SERVER => handle_request_bypass_to_server(world, client_id, body),
        cop::REQUEST_SIEGE_ATTACKER_LIST => {
            crate::game_loop::siege::handle_request_siege_attacker_list(world, client_id, body)
        }
        cop::REQUEST_SIEGE_DEFENDER_LIST => {
            crate::game_loop::siege::handle_request_siege_defender_list(world, client_id, body)
        }
        cop::REQUEST_JOIN_SIEGE => {
            crate::game_loop::siege::handle_request_join_siege(world, client_id, body)
        }
        // The owner accepts or refuses a clan that wants to defend.
        cop::REQUEST_CONFIRM_SIEGE_WAITING_LIST => {
            crate::game_loop::siege::handle_request_confirm_siege_waiting_list(
                world, client_id, body,
            )
        }
        cop::REQUEST_SET_CASTLE_SIEGE_TIME => {
            crate::game_loop::siege::handle_request_set_castle_siege_time(world, client_id, body)
        }
        // The button for the community board. It opens the page set in `BBSDefault`.
        cop::REQUEST_SHOW_BOARD => {
            let command = world.cfg.community_board.bbs_default.clone();
            crate::game_loop::community_board::handle_parse_command(world, client_id, &command);
        }
        // RequestBBSwrite (IN_GAME): a board write/submit.
        cop::REQUEST_B_B_SWRITE => {
            if let Some([url, a1, a2, a3, a4, a5]) = cp::social::read_bbs_write(body) {
                crate::game_loop::community_board::handle_write_command(
                    world,
                    client_id,
                    &url,
                    &[a1, a2, a3, a4, a5],
                );
            }
        }
        // The `//command` bar of game masters.
        cop::SEND_BYPASS_BUILD_CMD => {
            if let Some(cmd) = cp::social::read_build_command(body)
                && !cmd.is_empty()
            {
                crate::game_loop::admin::use_admin_command(
                    world,
                    client_id,
                    &format!("admin_{cmd}"),
                    true,
                );
            }
        }
        // BypassUserCmd (IN_GAME): the client `/command` bar (`/loc`,
        // `/unstuck`, …).
        cop::BYPASS_USER_CMD => {
            super::user_commands::handle_bypass_user_cmd(world, client_id, body)
        }
        // The answer to a yes/no window. Several systems open such windows, so each one
        // checks whether the answer is its own.
        cop::DLG_ANSWER => dispatch_dlg_answer(world, client_id, body),
        // The buttons of the action bar that are not skills.
        cop::REQUEST_ACTION_USE => {
            super::actions::handle_request_action_use(world, client_id, body)
        }
        cop::REQUEST_GIVE_ITEM_TO_PET => {
            crate::game_loop::servitor::handle_give_item_to_pet(world, client_id, body)
        }
        cop::REQUEST_GET_ITEM_FROM_PET => {
            crate::game_loop::servitor::handle_get_item_from_pet(world, client_id, body)
        }
        cop::REQUEST_PET_USE_ITEM => {
            crate::game_loop::servitor::handle_pet_use_item(world, client_id, body)
        }
        cop::REQUEST_BUY_ITEM => {
            crate::game_loop::commerce::shop::handle_request_buy_item(world, client_id, body)
        }
        cop::REQUEST_SELL_ITEM => {
            crate::game_loop::commerce::shop::handle_request_sell_item(world, client_id, body)
        }
        cop::REQUEST_BUY_SEED if world.cfg.general.allow_manor => {
            crate::game_loop::manor::handle_request_buy_seed(world, client_id, body)
        }
        cop::MULTI_SELL_CHOOSE => {
            crate::game_loop::commerce::multisell::handle_multi_sell_choose(world, client_id, body)
        }
        cop::REQUEST_PRIVATE_STORE_MANAGE_SELL => {
            crate::game_loop::commerce::private_store::open_manage(world, client_id)
        }
        cop::SET_PRIVATE_STORE_LIST_SELL => {
            crate::game_loop::commerce::private_store::handle_set_list(world, client_id, body)
        }
        cop::REQUEST_PRIVATE_STORE_QUIT_SELL => {
            crate::game_loop::commerce::private_store::handle_quit(world, client_id)
        }
        cop::REQUEST_PRIVATE_STORE_BUY => {
            crate::game_loop::commerce::private_store::handle_buy(world, client_id, body)
        }
        cop::REQUEST_PRIVATE_STORE_MANAGE_BUY => {
            crate::game_loop::commerce::private_store::open_manage_buy(world, client_id)
        }
        cop::SET_PRIVATE_STORE_LIST_BUY => {
            crate::game_loop::commerce::private_store::handle_set_list_buy(world, client_id, body)
        }
        cop::REQUEST_PRIVATE_STORE_QUIT_BUY => {
            crate::game_loop::commerce::private_store::handle_quit_buy(world, client_id)
        }
        cop::REQUEST_PRIVATE_STORE_SELL => {
            crate::game_loop::commerce::private_store::handle_store_sell(world, client_id, body)
        }
        // Store titles, both kinds.
        cop::SET_PRIVATE_STORE_MSG_SELL => {
            crate::game_loop::commerce::private_store::handle_set_msg(world, client_id, body, false)
        }
        cop::SET_PRIVATE_STORE_MSG_BUY => {
            crate::game_loop::commerce::private_store::handle_set_msg(world, client_id, body, true)
        }
        cop::TRADE_REQUEST => {
            crate::game_loop::commerce::trade::handle_request(world, client_id, body)
        }
        cop::ANSWER_TRADE_REQUEST => {
            crate::game_loop::commerce::trade::handle_answer(world, client_id, body)
        }
        cop::ADD_TRADE_ITEM => {
            crate::game_loop::commerce::trade::handle_add_item(world, client_id, body)
        }
        cop::TRADE_DONE => crate::game_loop::commerce::trade::handle_done(world, client_id, body),
        // ObserverReturn (IN_GAME): leave the Broadcasting Tower's spectator
        // mode. The Olympiad's viewer answers `RequestOlympiadObserverEnd`
        // instead, and each handler ignores the other's state.
        cop::OBSERVER_RETURN => {
            if let Some(player) = world.player_oid(client_id) {
                crate::game_loop::space::observation::handle_observer_return(
                    world, client_id, player,
                );
            }
        }
        cop::REQUEST_QUEST_LIST => {
            crate::game_loop::quests::handle_request_quest_list(world, client_id)
        }
        cop::REQUEST_QUEST_ABORT => {
            crate::game_loop::quests::handle_request_quest_abort(world, client_id, body)
        }
        // Tutorial windows (Q255): link clicks and bypass presses share the
        // same router; question-mark clicks fire the global mark event; the
        // client-event echo goes to Q255 as `CE<id>`.
        cop::REQUEST_TUTORIAL_LINK_HTML => {
            if let Some(pkt) = cp::quests::RequestTutorialLinkHtml::read(body) {
                crate::game_loop::quests::handle_tutorial_bypass(world, client_id, &pkt.bypass);
            }
        }
        cop::REQUEST_TUTORIAL_PASS_CMD_TO_SERVER => {
            if let Some(pkt) = cp::quests::RequestTutorialPassCmd::read(body) {
                crate::game_loop::quests::handle_tutorial_bypass(world, client_id, &pkt.bypass);
                // Only the bypass press tells the scripts, not a link click.
                if let Some(player) = world.player_oid(client_id) {
                    crate::game_loop::quests::notify_player_bypass(world, player, &pkt.bypass);
                }
            }
        }
        cop::REQUEST_TUTORIAL_QUESTION_MARK => {
            if let Some(pkt) = cp::quests::RequestTutorialQuestionMark::read(body)
                && let Some(ClientSession::InGame(s)) = world.clients.get(&client_id)
            {
                let player = s.player_object_id();
                crate::game_loop::quests::notify_tutorial_mark(
                    world, client_id, player, pkt.number,
                );
            }
        }
        cop::REQUEST_TUTORIAL_CLIENT_EVENT => {
            if let Some(pkt) = cp::quests::RequestTutorialClientEvent::read(body)
                && let Some(ClientSession::InGame(s)) = world.clients.get(&client_id)
            {
                let player = s.player_object_id();
                crate::game_loop::quests::notify_tutorial_event(
                    world,
                    player,
                    &format!("CE{}", pkt.event_id),
                );
            }
        }
        cop::REQUEST_PLEDGE_INFO => {
            crate::game_loop::clans::handle_request_pledge_info(world, client_id, body)
        }
        cop::REQUEST_JOIN_PLEDGE => {
            crate::game_loop::clans::handle_request_join_pledge(world, client_id, body)
        }
        cop::REQUEST_ANSWER_JOIN_PLEDGE => {
            crate::game_loop::clans::handle_request_answer_join_pledge(world, client_id, body)
        }
        cop::REQUEST_WITHDRAWAL_PLEDGE => {
            crate::game_loop::clans::handle_request_withdrawal_pledge(world, client_id)
        }
        cop::REQUEST_OUST_PLEDGE_MEMBER => {
            crate::game_loop::clans::handle_request_oust_pledge_member(world, client_id, body)
        }
        cop::REQUEST_PLEDGE_POWER => {
            crate::game_loop::clans::handle_request_pledge_power(world, client_id, body)
        }
        cop::REQUEST_START_PLEDGE_WAR => {
            crate::game_loop::clans::handle_request_start_pledge_war(world, client_id, body)
        }
        cop::REQUEST_STOP_PLEDGE_WAR => {
            crate::game_loop::clans::handle_request_stop_pledge_war(world, client_id, body)
        }
        cop::REQUEST_SURRENDER_PLEDGE_WAR => {
            crate::game_loop::clans::handle_request_surrender_pledge_war(world, client_id, body)
        }
        cop::REQUEST_EVALUATE => {
            crate::game_loop::character::reco::handle_request_evaluate(world, client_id, body)
        }
        cop::REQUEST_PLEDGE_MEMBER_LIST => {
            crate::game_loop::clans::handle_request_pledge_member_list(world, client_id)
        }
        cop::REQUEST_GM_LIST => crate::game_loop::admin::handle_request_gm_list(world, client_id),
        cop::SNOOP_QUIT => {
            crate::game_loop::social::chat::handle_snoop_quit(world, client_id, body)
        }
        cop::REQUEST_GIVE_NICK_NAME => {
            crate::game_loop::clans::handle_request_give_nick_name(world, client_id, body)
        }
        cop::REQUEST_LINK_HTML => super::bypass::handle_request_link_html(world, client_id, body),
        cop::REQUEST_CHANGE_PET_NAME => {
            crate::game_loop::servitor::handle_request_change_pet_name(world, client_id, body)
        }
        cop::REQUEST_PET_GET_ITEM => {
            crate::game_loop::servitor::handle_request_pet_get_item(world, client_id, body)
        }
        cop::REQUEST_S_S_Q_STATUS => {
            crate::game_loop::seven_signs::handle_request_ssq_status(world, client_id, body)
        }
        cop::REQUEST_PREVIEW_ITEM => {
            crate::game_loop::commerce::shop::handle_request_preview_item(world, client_id, body)
        }
        cop::REQUEST_G_M_COMMAND => {
            crate::game_loop::admin::handle_request_gm_command(world, client_id, body)
        }
        cop::START_ROTATING => {
            crate::game_loop::space::position::handle_start_rotating(world, client_id, body)
        }
        cop::FINISH_ROTATING => {
            crate::game_loop::space::position::handle_finish_rotating(world, client_id, body)
        }
        cop::CANNOT_MOVE_ANYMORE_IN_VEHICLE => {
            crate::game_loop::space::position::handle_cannot_move_anymore_in_vehicle(
                world, client_id, body,
            )
        }
        cop::REQUEST_RECIPE_SHOP_MANAGE_PREV => {
            crate::game_loop::commerce::crafting::handle_request_recipe_shop_manage_prev(
                world, client_id,
            )
        }
        cop::REQUEST_ALLY_INFO => {
            crate::game_loop::clans::handle_request_ally_info(world, client_id)
        }
        cop::REQUEST_SET_PLEDGE_CREST => {
            crate::game_loop::clans::handle_request_set_pledge_crest(world, client_id, body)
        }
        cop::REQUEST_PLEDGE_CREST => {
            crate::game_loop::clans::handle_request_pledge_crest(world, client_id, body)
        }
        cop::REQUEST_SET_ALLY_CREST => {
            crate::game_loop::clans::handle_request_set_ally_crest(world, client_id, body)
        }
        cop::REQUEST_ALLY_CREST => {
            crate::game_loop::clans::handle_request_ally_crest(world, client_id, body)
        }
        cop::REQUEST_JOIN_ALLY => {
            crate::game_loop::clans::handle_request_join_ally(world, client_id, body)
        }
        cop::REQUEST_ANSWER_JOIN_ALLY => {
            crate::game_loop::clans::handle_request_answer_join_ally(world, client_id, body)
        }
        cop::ALLY_LEAVE => crate::game_loop::clans::handle_ally_leave(world, client_id),
        cop::ALLY_DISMISS => crate::game_loop::clans::handle_ally_dismiss(world, client_id, body),
        cop::REQUEST_DISMISS_ALLY => {
            crate::game_loop::clans::handle_request_dismiss_ally(world, client_id)
        }
        cop::REQUEST_JOIN_PARTY => party::handle_request_join_party(world, client_id, body),
        cop::REQUEST_ANSWER_JOIN_PARTY => {
            party::handle_request_answer_join_party(world, client_id, body)
        }
        cop::REQUEST_WITH_DRAWAL_PARTY => party::handle_request_withdrawal_party(world, client_id),
        cop::REQUEST_OUST_PARTY_MEMBER => {
            party::handle_request_oust_party_member(world, client_id, body)
        }
        cop::REQUEST_PARTY_MATCH_CONFIG => {
            crate::game_loop::party::rooms::handle_request_party_match_config(
                world, client_id, body,
            )
        }
        cop::REQUEST_PARTY_MATCH_LIST => {
            crate::game_loop::party::rooms::handle_request_party_match_list(world, client_id, body)
        }
        cop::REQUEST_PARTY_MATCH_DETAIL => {
            crate::game_loop::party::rooms::handle_request_party_match_detail(
                world, client_id, body,
            )
        }
        cop::REQUEST_FRIEND_INVITE => friends::handle_request_friend_invite(world, client_id, body),
        cop::REQUEST_ANSWER_FRIEND_INVITE => {
            friends::handle_request_answer_friend_invite(world, client_id, body)
        }
        cop::REQUEST_FRIEND_LIST => friends::handle_request_friend_list(world, client_id),
        cop::REQUEST_FRIEND_DEL => friends::handle_request_friend_del(world, client_id, body),
        cop::REQUEST_SEND_FRIEND_MSG => {
            friends::handle_request_send_friend_msg(world, client_id, body)
        }
        cop::REQUEST_SHOW_MINI_MAP => {
            if let Some(cs @ ClientSession::InGame(_)) = world.clients.get(&client_id) {
                cs.send(server_packets::show_mini_map(
                    1665,
                    world.seven_signs.period as u8,
                ));
            }
        }
        // RequestRecipeBookOpen (IN_GAME): the "Common Craft" / "Dwarven Craft"
        // action. Body is one int (`0` = dwarven).
        cop::REQUEST_RECIPE_BOOK_OPEN => {
            let is_dwarven = body
                .get(..4)
                .map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]) == 0)
                .unwrap_or(true);
            crate::game_loop::commerce::crafting::request_book_open(world, client_id, is_dwarven);
        }
        cop::REQUEST_RECIPE_BOOK_DESTROY => {
            if let Some(id) = cp::commerce::read_recipe_single_int(body) {
                crate::game_loop::commerce::crafting::handle_book_destroy(world, client_id, id);
            }
        }
        cop::REQUEST_RECIPE_ITEM_MAKE_INFO => {
            if let Some(id) = cp::commerce::read_recipe_single_int(body) {
                crate::game_loop::commerce::crafting::handle_make_info(world, client_id, id);
            }
        }
        cop::REQUEST_RECIPE_ITEM_MAKE_SELF => {
            if let Some(id) = cp::commerce::read_recipe_single_int(body) {
                crate::game_loop::commerce::crafting::handle_make_self(world, client_id, id);
            }
        }
        cop::REQUEST_RECIPE_SHOP_MESSAGE_SET => {
            if let Some(name) = cp::commerce::read_recipe_shop_message_set(body) {
                crate::game_loop::commerce::crafting::handle_message_set(world, client_id, name);
            }
        }
        cop::REQUEST_RECIPE_SHOP_LIST_SET => {
            if let Some(lines) = cp::commerce::read_recipe_shop_list_set(body) {
                crate::game_loop::commerce::crafting::handle_list_set(world, client_id, lines);
            }
        }
        cop::REQUEST_RECIPE_SHOP_MANAGE_QUIT => {
            crate::game_loop::commerce::crafting::handle_manage_quit(world, client_id)
        }
        cop::REQUEST_RECIPE_SHOP_MAKE_INFO => {
            if let Some((shop, recipe)) = cp::commerce::read_recipe_shop_make_info(body) {
                crate::game_loop::commerce::crafting::handle_shop_make_info(
                    world, client_id, shop, recipe,
                );
            }
        }
        cop::REQUEST_RECIPE_SHOP_MAKE_ITEM => {
            if let Some(order) = cp::commerce::read_recipe_shop_make_item(body) {
                crate::game_loop::commerce::crafting::handle_shop_make_item(
                    world, client_id, order,
                );
            }
        }
        cop::REQUEST_HENNA_ITEM_LIST => {
            crate::game_loop::character::henna::handle_item_list(world, client_id)
        }
        cop::REQUEST_HENNA_REMOVE_LIST => {
            crate::game_loop::character::henna::handle_remove_list(world, client_id)
        }
        cop::REQUEST_HENNA_ITEM_INFO => {
            if let Some(id) = cp::combat::read_symbol_id(body) {
                crate::game_loop::character::henna::handle_item_info(world, client_id, id);
            }
        }
        cop::REQUEST_HENNA_ITEM_REMOVE_INFO => {
            if let Some(id) = cp::combat::read_symbol_id(body) {
                crate::game_loop::character::henna::handle_item_remove_info(world, client_id, id);
            }
        }
        cop::REQUEST_HENNA_EQUIP => {
            if let Some(id) = cp::combat::read_symbol_id(body) {
                crate::game_loop::character::henna::handle_equip(world, client_id, id);
            }
        }
        cop::REQUEST_HENNA_REMOVE => {
            if let Some(id) = cp::combat::read_symbol_id(body) {
                crate::game_loop::character::henna::handle_remove(world, client_id, id);
            }
        }
        cop::LOGOUT => handle_logout(world, client_id),
        cop::REQUEST_RESTART => handle_request_restart(world, client_id),
        cop::EX_PACKET => on_ex_packet(world, client_id, body),
        // The client sent an opcode that Interlude does not have. See `probes`.
        _ => report_probe(world, client_id, Probe::Opcode(opcode, body)),
    }
}

/// Dispatch an extended (`0xD0`) client packet by its 2-byte sub-opcode.
pub(crate) fn on_ex_packet(world: &mut World, client_id: u32, body: &[u8]) {
    let Some((sub, ex_body)) = cp::session::read_ex_opcode(body) else {
        return;
    };
    // `DEBUG_EX_CLIENT_PACKETS`, the extended half of the trace above.
    log_client_packet(world, sub, true);
    trace!(
        "client {client_id} → ex-opcode 0x{sub:04x} ({} B)",
        ex_body.len()
    );
    // All extended packets need a character in the world.
    if world.player_oid(client_id).is_none() {
        return;
    }
    if let Some(action) = flood::action_for_ex_opcode(sub)
        && !flood::gate(world, client_id, action)
    {
        return;
    }
    match sub {
        exop::REQUEST_CONFIRM_TARGET_ITEM => {
            augment::handle_confirm_target_item(world, client_id, ex_body)
        }
        exop::REQUEST_CONFIRM_GEM_STONE => {
            augment::handle_confirm_gemstone(world, client_id, ex_body)
        }
        exop::REQUEST_CONFIRM_CANCEL_ITEM => {
            augment::handle_confirm_cancel_item(world, client_id, ex_body)
        }
        // Answers with all castles, even if `AllowManor` is off.
        exop::REQUEST_MANOR_LIST => {
            let mut castles: Vec<(i32, String)> = world
                .castles
                .iter()
                .map(|c| (c.id, c.name.clone()))
                .collect();
            castles.sort_unstable_by_key(|&(id, _)| id);
            if let Some(cs @ ClientSession::InGame(_)) = world.clients.get(&client_id) {
                cs.send(server_packets::ex_send_manor_list(&castles));
            }
        }
        // RequestProcureCropList (IN_GAME): a player sells crops at a Manor
        // Manager.
        exop::REQUEST_PROCURE_CROP_LIST if world.cfg.general.allow_manor => {
            crate::game_loop::manor::handle_request_procure_crop_list(world, client_id, ex_body);
        }
        // The castle owner sets the seeds and crops of the next period.
        exop::REQUEST_SET_SEED if world.cfg.general.allow_manor => {
            crate::game_loop::manor::handle_request_set_seed(world, client_id, ex_body);
        }
        exop::REQUEST_SET_CROP if world.cfg.general.allow_manor => {
            crate::game_loop::manor::handle_request_set_crop(world, client_id, ex_body);
        }
        // Olympiad observers: stop watching, or open the list of matches.
        exop::REQUEST_OLYMPIAD_OBSERVER_END => {
            if let Some(ClientSession::InGame(session)) = world.clients.get(&client_id) {
                let player = session.player_object_id();
                if crate::game_loop::olympiad::is_observing(world, player) {
                    crate::game_loop::olympiad::leave_observer(world, client_id, player);
                }
            }
        }
        exop::REQUEST_OLYMPIAD_MATCH_LIST => {
            crate::game_loop::olympiad::send_match_list(world, client_id);
        }
        exop::REQUEST_CURSED_WEAPON_LIST => {
            crate::game_loop::items::cursed_weapon::handle_request_list(world, client_id)
        }
        exop::REQUEST_CURSED_WEAPON_LOCATION => {
            crate::game_loop::items::cursed_weapon::handle_request_location(world, client_id)
        }
        // RequestExMagicSkillUseGround (IN_GAME): a GROUND-target cast aimed
        // at a world position.
        exop::REQUEST_EX_MAGIC_SKILL_USE_GROUND => {
            crate::game_loop::skills::cast::handle_request_magic_skill_use_ground(
                world, client_id, ex_body,
            )
        }
        exop::REQUEST_EX_ENCHANT_SKILL_INFO => {
            crate::game_loop::skills::enchant::handle_request_enchant_skill_info(
                world, client_id, ex_body,
            )
        }
        exop::REQUEST_EX_ENCHANT_SKILL => {
            crate::game_loop::skills::enchant::handle_request_enchant_skill(
                world, client_id, ex_body,
            )
        }
        // A hero sets the message shown on top of the diary.
        exop::REQUEST_WRITE_HERO_WORDS => {
            handle_request_write_hero_words(world, client_id, ex_body)
        }
        // RequestGetBossRecord (IN_GAME): the raid-point window.
        exop::REQUEST_GET_BOSS_RECORD => handle_request_get_boss_record(world, client_id),
        exop::REQUEST_EX_FISH_RANKING => {
            if let Some(player) = world.player_oid(client_id) {
                crate::game_loop::activities::fishing::championship::show_this_week(world, player);
            }
        }
        // The coupon has no effect.
        exop::REQUEST_PC_CAFE_COUPON_USE => {}
        exop::REQUEST_DUEL_START => duel::handle_request_duel_start(world, client_id, ex_body),
        exop::REQUEST_DUEL_ANSWER_START => {
            duel::handle_request_duel_answer(world, client_id, ex_body)
        }
        exop::REQUEST_DUEL_SURRENDER => duel::handle_request_duel_surrender(world, client_id),
        exop::REQUEST_AUTO_SOUL_SHOT => {
            crate::game_loop::items::handle_request_auto_soul_shot(world, client_id, ex_body)
        }
        exop::REQUEST_OUST_FROM_PARTY_ROOM => {
            crate::game_loop::party::rooms::handle_oust_from_party_room(world, client_id, ex_body)
        }
        exop::REQUEST_DISMISS_PARTY_ROOM => {
            crate::game_loop::party::rooms::handle_dismiss_party_room(world, client_id, ex_body)
        }
        exop::REQUEST_WITHDRAW_PARTY_ROOM => {
            crate::game_loop::party::rooms::handle_withdraw_party_room(world, client_id, ex_body)
        }
        exop::REQUEST_ASK_JOIN_PARTY_ROOM => {
            crate::game_loop::party::rooms::handle_ask_join_party_room(world, client_id, ex_body)
        }
        exop::ANSWER_JOIN_PARTY_ROOM => {
            crate::game_loop::party::rooms::handle_answer_join_party_room(world, client_id, ex_body)
        }
        exop::REQUEST_EXIT_PARTY_MATCHING_WAITING_ROOM => {
            crate::game_loop::party::rooms::handle_exit_waiting_room(world, client_id)
        }
        exop::REQUEST_LIST_PARTY_MATCHING_WAITING_ROOM => {
            crate::game_loop::party::rooms::handle_list_waiting_room(world, client_id, ex_body)
        }
        exop::REQUEST_CONFIRM_REFINER_ITEM => {
            augment::handle_confirm_refiner(world, client_id, ex_body)
        }
        exop::REQUEST_REFINE => augment::handle_refine(world, client_id, ex_body),
        exop::REQUEST_REFINE_CANCEL => augment::handle_refine_cancel(world, client_id, ex_body),
        exop::REQUEST_CHANGE_PARTY_LEADER => {
            party::handle_request_change_party_leader(world, client_id, ex_body)
        }
        exop::REQUEST_PLEDGE_POWER_GRADE_LIST => {
            crate::game_loop::clans::handle_request_pledge_power_grade_list(world, client_id)
        }
        exop::REQUEST_PLEDGE_MEMBER_POWER_INFO => {
            crate::game_loop::clans::handle_request_pledge_member_power_info(
                world, client_id, ex_body,
            )
        }
        exop::REQUEST_PLEDGE_SET_ACADEMY_MASTER => {
            crate::game_loop::clans::academy::handle_set_academy_master(world, client_id, ex_body)
        }
        exop::REQUEST_PLEDGE_SET_MEMBER_POWER_GRADE => {
            crate::game_loop::clans::handle_request_pledge_set_member_power_grade(
                world, client_id, ex_body,
            )
        }
        exop::REQUEST_PLEDGE_MEMBER_INFO => {
            crate::game_loop::clans::handle_request_pledge_member_info(world, client_id, ex_body)
        }
        exop::REQUEST_PLEDGE_REORGANIZE_MEMBER => {
            crate::game_loop::clans::handle_request_pledge_reorganize_member(
                world, client_id, ex_body,
            )
        }
        exop::REQUEST_PLEDGE_WAR_LIST => {
            crate::game_loop::clans::handle_request_pledge_war_list(world, client_id, ex_body)
        }
        exop::REQUEST_EX_PLEDGE_CREST_LARGE => {
            crate::game_loop::clans::handle_request_ex_pledge_crest_large(world, client_id, ex_body)
        }
        exop::REQUEST_EX_SET_PLEDGE_CREST_LARGE => {
            crate::game_loop::clans::handle_request_ex_set_pledge_crest_large(
                world, client_id, ex_body,
            )
        }
        // Command channels (MPCC).
        exop::REQUEST_EX_ASK_JOIN_MPCC => {
            crate::game_loop::party::command_channel::handle_request_ex_ask_join_mpcc(
                world, client_id, ex_body,
            )
        }
        exop::REQUEST_EX_ACCEPT_JOIN_MPCC => {
            crate::game_loop::party::command_channel::handle_request_ex_accept_join_mpcc(
                world, client_id, ex_body,
            )
        }
        exop::REQUEST_EX_OUST_FROM_MPCC => {
            crate::game_loop::party::command_channel::handle_request_ex_oust_from_mpcc(
                world, client_id, ex_body,
            )
        }
        exop::REQUEST_EX_MPCC_SHOW_PARTY_MEMBERS_INFO => {
            crate::game_loop::party::command_channel::handle_request_ex_mpcc_show_party_members_info(
                world, client_id, ex_body,
            )
        }
        _ => report_probe(world, client_id, Probe::ExOpcode(sub, ex_body)),
    }
}

/// Which opcodes a client may send in its current state. Extended packets (0xD0) are
/// allowed here and checked again in [`on_ex_packet`]. The network code already handled
/// `ProtocolVersion`, so another one is dropped.
fn opcode_allowed(session: Option<&ClientSession>, opcode: u8) -> bool {
    let Some(session) = session else {
        return false;
    };
    let lobby = matches!(
        session,
        ClientSession::Authenticated(_) | ClientSession::InLobby(_)
    );
    let in_game = matches!(session, ClientSession::InGame(_));
    match opcode {
        cop::PROTOCOL_VERSION => false,
        cop::AUTH_LOGIN => matches!(session, ClientSession::Connecting(_)),
        cop::CHARACTER_CREATE
        | cop::CHARACTER_DELETE
        | cop::CHARACTER_SELECT
        | cop::NEW_CHARACTER
        | cop::CHARACTER_RESTORE => lobby,
        cop::LOGOUT | cop::REQUEST_PLEDGE_CREST => lobby || in_game,
        cop::ENTER_WORLD => matches!(session, ClientSession::Entering(_)),
        cop::EX_PACKET => true,
        _ => in_game,
    }
}

/// A spectator of an Olympiad match, or at a Broadcasting Tower.
fn is_spectator(world: &World, client_id: u32) -> bool {
    is_tower_spectator(world, client_id)
        || world
            .player_oid(client_id)
            .is_some_and(|player| super::super::olympiad::is_observing(world, player))
}

/// Someone at a Broadcasting Tower cannot walk, but a spectator of the Olympiad can.
fn is_tower_spectator(world: &World, client_id: u32) -> bool {
    world
        .player_oid(client_id)
        .is_some_and(|player| super::super::space::observation::is_observing(world, player))
}

/// A spectator can look around, chat, leave the observer mode and log out. aCis
/// refuses everything here (`GamePacketHandler`).
fn is_refused_to_spectators(opcode: u8) -> bool {
    matches!(
        opcode,
        cop::ATTACK_REQUEST
            | cop::REQUEST_ITEM_LIST
            | cop::REQUEST_UN_EQUIP_ITEM
            | cop::REQUEST_DROP_ITEM
            | cop::USE_ITEM
            | cop::TRADE_REQUEST
            | cop::ADD_TRADE_ITEM
            | cop::TRADE_DONE
            | cop::REQUEST_SOCIAL_ACTION
            | cop::CHANGE_MOVE_TYPE2
            | cop::CHANGE_WAIT_TYPE2
            | cop::REQUEST_SELL_ITEM
            | cop::REQUEST_BUY_ITEM
            | cop::REQUEST_JOIN_PARTY
            | cop::REQUEST_ANSWER_JOIN_PARTY
            | cop::REQUEST_WITH_DRAWAL_PARTY
            | cop::REQUEST_OUST_PARTY_MEMBER
            | cop::REQUEST_MAGIC_SKILL_USE
            | cop::REQUEST_SHORT_CUT_REG
            | cop::REQUEST_SHORT_CUT_DEL
            | cop::CANNOT_MOVE_ANYMORE
            | cop::REQUEST_GET_ON_VEHICLE
            | cop::REQUEST_GET_OFF_VEHICLE
            | cop::ANSWER_TRADE_REQUEST
            | cop::REQUEST_ACTION_USE
            | cop::REQUEST_RESTART
            | cop::START_ROTATING
            | cop::FINISH_ROTATING
            | cop::REQUEST_ENCHANT_ITEM
            | cop::REQUEST_DESTROY_ITEM
            | cop::REQUEST_MOVE_TO_LOCATION_IN_VEHICLE
            | cop::CANNOT_MOVE_ANYMORE_IN_VEHICLE
            | cop::REQUEST_ACQUIRE_SKILL_INFO
            | cop::REQUEST_ACQUIRE_SKILL
            | cop::REQUEST_PARTY_MATCH_CONFIG
            | cop::REQUEST_PARTY_MATCH_LIST
            | cop::REQUEST_PARTY_MATCH_DETAIL
            | cop::REQUEST_CRYSTALLIZE_ITEM
            | cop::REQUEST_PRIVATE_STORE_MANAGE_SELL
            | cop::SET_PRIVATE_STORE_LIST_SELL
            | cop::REQUEST_PRIVATE_STORE_QUIT_SELL
            | cop::SET_PRIVATE_STORE_MSG_SELL
            | cop::REQUEST_PRIVATE_STORE_BUY
            | cop::REQUEST_CHANGE_PET_NAME
            | cop::REQUEST_PET_USE_ITEM
            | cop::REQUEST_GIVE_ITEM_TO_PET
            | cop::REQUEST_GET_ITEM_FROM_PET
            | cop::REQUEST_PET_GET_ITEM
            | cop::REQUEST_PRIVATE_STORE_MANAGE_BUY
            | cop::SET_PRIVATE_STORE_LIST_BUY
            | cop::REQUEST_PRIVATE_STORE_QUIT_BUY
            | cop::SET_PRIVATE_STORE_MSG_BUY
            | cop::REQUEST_PRIVATE_STORE_SELL
            | cop::MULTI_SELL_CHOOSE
            | cop::BYPASS_USER_CMD
            | cop::REQUEST_RECIPE_BOOK_OPEN
            | cop::REQUEST_RECIPE_BOOK_DESTROY
            | cop::REQUEST_RECIPE_ITEM_MAKE_INFO
            | cop::REQUEST_RECIPE_ITEM_MAKE_SELF
            | cop::REQUEST_RECIPE_SHOP_MESSAGE_SET
            | cop::REQUEST_RECIPE_SHOP_LIST_SET
            | cop::REQUEST_RECIPE_SHOP_MANAGE_QUIT
            | cop::REQUEST_RECIPE_SHOP_MAKE_INFO
            | cop::REQUEST_RECIPE_SHOP_MAKE_ITEM
            | cop::REQUEST_RECIPE_SHOP_MANAGE_PREV
            | cop::REQUEST_EVALUATE
            | cop::REQUEST_HENNA_ITEM_LIST
            | cop::REQUEST_HENNA_ITEM_INFO
            | cop::REQUEST_HENNA_EQUIP
            | cop::REQUEST_HENNA_REMOVE_LIST
            | cop::REQUEST_HENNA_ITEM_REMOVE_INFO
            | cop::REQUEST_HENNA_REMOVE
            | cop::REQUEST_BUY_PROCURE
            | cop::REQUEST_BUY_SEED
    )
}

/// A hero sets the message for the hero list. It is saved when the server shuts down.
fn handle_request_write_hero_words(world: &mut World, client_id: u32, ex_body: &[u8]) {
    let Some(words) = commons::network::PacketReader::new(ex_body).read_string() else {
        return;
    };
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    if !world
        .objects
        .get_component::<crate::model::Player>(&player)
        .is_some_and(|p| p.is_hero)
    {
        return;
    }
    if words.encode_utf16().count() > 300 {
        return;
    }
    if let Some(info) = world.olympiad.hero_info.get_mut(&player) {
        info.message = words;
    }
}

/// Shows the raid points of the player for each boss, the total and the rank.
fn handle_request_get_boss_record(world: &mut World, client_id: u32) {
    let Some(ClientSession::InGame(s)) = world.clients.get(&client_id) else {
        return;
    };
    s.send(crate::game_loop::npc::raid_points::boss_record(
        world,
        s.player_object_id(),
    ));
}

/// Log an unrecognised request once per connection (see
/// [`super::probes`]). A missing session drops it: the connection is already
/// gone, so there is nothing to rate-limit and nobody to tell.
pub(super) fn report_probe(world: &mut World, client_id: u32, probe: Probe<'_>) {
    if let Some(session) = world.clients.get_mut(&client_id) {
        session.probes_mut().report(client_id, probe);
    }
}

/// Finds the system that asked the question. If none claims the answer, it belongs to a
/// command of a game master.
fn dispatch_dlg_answer(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(answer) = cp::social::DlgAnswer::read(body) else {
        return;
    };
    let oid = match world.clients.get(&client_id) {
        Some(ClientSession::InGame(s)) => Some(s.player_object_id()),
        _ => None,
    };
    let claimed = oid
        .is_some_and(|oid| crate::game_loop::death::handle_revive_answer(world, oid, answer.answer == 1))
        // Summon Friend. The answer also names the summoner, so that it cannot be used for
        // another one.
        || (answer.message_id
            == server_packets::sm_ids::S1_WISHES_TO_SUMMON_YOU_FROM_S2_DO_YOU_ACCEPT as i32
            && oid.is_some_and(|oid| {
                crate::game_loop::skills::effects::summoning::accept_summon_request(
                    world,
                    oid,
                    answer.requester_id,
                    answer.answer == 1,
                )
            }))
        // The question whether to place a mercenary.
        || oid.is_some_and(|oid| {
            crate::game_loop::siege::handle_mercenary_confirm(world, oid, answer.answer == 1)
        })
        // The question of the `.offline` command.
        || (answer.message_id == server_packets::sm_ids::DO_YOU_WISH_TO_EXIT_THE_GAME as i32
            && crate::game_loop::commerce::offline_trade::handle_exit_game_answer(world, client_id, answer.answer == 1));
    if !claimed {
        crate::game_loop::admin::handle_dlg_answer(world, client_id, answer);
    }
}

/// The log line for a client packet, if `DebugClientPackets` or `DebugExClientPackets` is
/// on. `ExcludedPacketList` can leave out packets by the same text, for example `0x49` or
/// `0xD0:0x005F`.
///
/// `DebugUnknownPackets` only has an effect if one of these two is on.
pub(crate) fn client_packet_trace_line(
    world: &World,
    opcode: u16,
    extended: bool,
) -> Option<String> {
    let on = if extended {
        world.cfg.general.debug_ex_client_packets
    } else {
        world.cfg.general.debug_client_packets
    };
    if !on {
        return None;
    }
    let (tag, label) = if extended {
        ("[C-Ex]", format!("0xD0:0x{opcode:04X}"))
    } else {
        ("[C]", format!("0x{opcode:02X}"))
    };
    if world
        .cfg
        .general
        .excluded_packets
        .iter()
        .any(|e| e.eq_ignore_ascii_case(&label))
    {
        return None;
    }
    Some(format!("{tag} {label}"))
}

fn log_client_packet(world: &World, opcode: u16, extended: bool) {
    if let Some(line) = client_packet_trace_line(world, opcode, extended) {
        tracing::info!("{line}");
    }
}

/// `Config.DEBUG_SERVER_PACKETS`: the outbound half, same shape and same
/// opcode-instead-of-name caveat as [`log_client_packet`].
pub(crate) fn server_packet_trace_line(world: &World, opcode: u8) -> Option<String> {
    if !world.cfg.general.debug_server_packets {
        return None;
    }
    let label = format!("0x{opcode:02X}");
    if world
        .cfg
        .general
        .excluded_packets
        .iter()
        .any(|e| e.eq_ignore_ascii_case(&label))
    {
        return None;
    }
    Some(format!("[S] {label}"))
}

pub(crate) fn log_server_packet(world: &World, opcode: u8) {
    if let Some(line) = server_packet_trace_line(world, opcode) {
        tracing::info!("{line}");
    }
}
