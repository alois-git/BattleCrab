//! Opcode dispatch: route an inbound client packet (or `0xD0` ex-packet) to
//! its handler — the Rust face of Java's one-class-per-packet
//! `network/clientpackets` registry. Handlers small enough not to warrant a
//! module of their own live inline here.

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

/// Dispatch one decrypted client packet body (opcode + payload) on the game
/// thread, gated by the client's session state (Java's per-`ConnectionState`
/// validity).
pub(crate) fn on_packet(world: &mut World, client_id: u32, data: Vec<u8>) {
    let Some(&opcode) = data.first() else { return };
    let body = &data[1..];
    trace!(
        "client {client_id} → opcode 0x{opcode:02x} ({} B)",
        data.len()
    );
    // `ClientPackets.newPacket`'s `Config.DEBUG_CLIENT_PACKETS` trace — the
    // opcode stands in for Java's packet class name, see `log_client_packet`.
    log_client_packet(world, opcode as u16, false);
    // The GM Debug panel's packet toggle (Java `Config.DEBUG_CLIENT_PACKETS`,
    // flipped at runtime by `//debug packets on|off`).
    if world.debug_packets {
        tracing::info!(
            "[packet-debug] client {client_id} → opcode 0x{opcode:02x} ({} B)",
            data.len()
        );
    }
    // CT_0 `GamePacketHandler`: an opcode not valid in the connection's
    // current `ConnectionState` is dropped before it is read.
    if !opcode_allowed(world.clients.get(&client_id), opcode) {
        return;
    }
    if is_refused_to_spectators(opcode) && is_spectator(world, client_id) {
        crate::game_loop::helpers::send_action_failed(world, client_id);
        return;
    }
    // Java calls the flood protector from inside each of 31 packet handlers;
    // this port has one dispatch site, so the check is table-driven here
    // (`flood::action_for_opcode`). Extended (`0xD0`) packets are charged in
    // `on_ex_packet`, once their sub-opcode is known.
    if let Some(action) = flood::action_for_opcode(opcode)
        && !flood::gate(world, client_id, action)
    {
        // Java `MultiSellChoose` is the one call site with a side effect on
        // rejection: the open list is dropped, so a flooded window cannot be
        // exchanged against once the burst subsides.
        if opcode == cop::MULTI_SELL_CHOOSE
            && let Some(player) = world.player_oid(client_id)
        {
            world
                .objects
                .remove_component::<crate::model::components::commerce::ActiveMultisell>(&player);
        }
        return;
    }
    // `Player.onActionRequest()` — CT_0 calls it from these five packets.
    // Kept as one hook rather than five scattered calls so the set stays
    // greppable; see `game_loop::spawn_protection`.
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
        // Boats (G24.5): board / step off a ferry — boatId + (x, y, z).
        cop::REQUEST_GET_ON_VEHICLE => {
            crate::game_loop::space::boats::handle_get_on_off_vehicle(world, client_id, body, true)
        }
        cop::REQUEST_GET_OFF_VEHICLE => {
            crate::game_loop::space::boats::handle_get_on_off_vehicle(world, client_id, body, false)
        }
        // Boats: walk around on deck — boatId + target (x,y,z) + origin (x,y,z).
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
        // RequestSkillList (IN_GAME): empty body, just `player.sendSkillList()`.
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
        // MoveWithDelta: Java reads dx/dy/dz and its `runImpl` is empty.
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
        // RequestNetPing (IN_GAME): answered with `NetPing(gameTime)`.
        cop::NET_PING => {
            if let Some(cs @ ClientSession::InGame(_)) = world.clients.get(&client_id) {
                cs.send(server_packets::net_ping(
                    crate::game_loop::upkeep::game_time::game_time_minutes(),
                ));
            }
        }
        // Read-and-drop in CT_0: `RequestPledgeExtendedInfo` (empty
        // `runImpl`), `GameGuardReply` (stores a flag nothing reads), and the
        // two `ClientPackets` rows with a `null` handler
        // (`RequestSurrenderPersonally`, `RequestBuyProcure`).
        cop::REQUEST_PLEDGE_EXTENDED_INFO
        | cop::GAME_GUARD_REPLY
        | cop::REQUEST_SURRENDER_PERSONALLY
        | cop::REQUEST_BUY_PROCURE => {}
        // RequestReply{Start,Stop,Surrender}PledgeWar are ignored on purpose,
        // a deliberate difference from CT_0. They answer a "do you accept?"
        // question the server never asks: declaring, stopping and
        // surrendering act at once. CT_0 still runs them on whoever has a
        // request pending with the player, a party or trade invite included,
        // with no check. A forged "yes" to a party invite would make the
        // inviter's clan declare (or stop) war on the player's clan, and a
        // clanless inviter makes the Java throw.
        cop::REQUEST_REPLY_START_PLEDGE_WAR
        | cop::REQUEST_REPLY_STOP_PLEDGE_WAR
        | cop::REQUEST_REPLY_SURRENDER_PLEDGE_WAR => {}
        // `RequestSiegeInfo` is an **empty handler** in this Java build (both
        // `readImpl` and `runImpl` are no-ops) — the `SiegeInfo` window is
        // pushed by the castle Siege Manager's bypass instead. Accepted and
        // dropped, exactly as Java does.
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
        cop::REQUEST_BYPASS_TO_SERVER => handle_request_bypass_to_server(world, client_id, body),
        // RequestSiegeAttackerList / RequestSiegeDefenderList (G24): view a
        // castle's registered attackers / owner + defenders.
        cop::REQUEST_SIEGE_ATTACKER_LIST => {
            crate::game_loop::siege::handle_request_siege_attacker_list(world, client_id, body)
        }
        cop::REQUEST_SIEGE_DEFENDER_LIST => {
            crate::game_loop::siege::handle_request_siege_defender_list(world, client_id, body)
        }
        // RequestJoinSiege (G24): a clan leader registers/cancels for a siege.
        cop::REQUEST_JOIN_SIEGE => {
            crate::game_loop::siege::handle_request_join_siege(world, client_id, body)
        }
        // RequestConfirmSiegeWaitingList (G24): the owner approves/rejects a
        // pending defender clan.
        cop::REQUEST_CONFIRM_SIEGE_WAITING_LIST => {
            crate::game_loop::siege::handle_request_confirm_siege_waiting_list(
                world, client_id, body,
            )
        }
        // RequestSetCastleSiegeTime (G24): the owner picks the siege hour.
        cop::REQUEST_SET_CASTLE_SIEGE_TIME => {
            crate::game_loop::siege::handle_request_set_castle_siege_time(world, client_id, body)
        }
        // RequestShowBoard (IN_GAME): the community-board button → open at
        // `BBSDefault` (`_bbshome`). Body is one unused int.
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
        // SendBypassBuildCmd (IN_GAME): the `//command` GM bar → admin command
        // with the `admin_` prefix Java prepends.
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
        // DlgAnswer (IN_GAME): reply to a ConfirmDlg. Several flows share the
        // packet — a resurrection proposal, a Summon Friend prompt, `.offline`
        // and the admin confirm — so each claimant reports whether the reply
        // was its own and the admin handler takes what is left.
        cop::DLG_ANSWER => dispatch_dlg_answer(world, client_id, body),
        // RequestActionUse (IN_GAME): the action bar's non-skill buttons,
        // dispatched through `ActionData.xml`'s handler table
        // (`player_actions`) exactly as Java's `PlayerActionHandler` map is.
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
        // RequestBuySeed (IN_GAME): a player buys seeds at a Manor Manager.
        // Gated on `AllowManor` (off on this dist) like the rest of the system.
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
        // The buy-store half (G15's deferred sibling, landed with the
        // remaining-ports audit's row 6).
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
        // RequestShowMiniMap (IN_GAME): empty body; CT_0 answers
        // `ShowMiniMap(1665)` with the Seven Signs period.
        cop::REQUEST_SHOW_MINI_MAP => {
            if let Some(cs @ ClientSession::InGame(_)) = world.clients.get(&client_id) {
                cs.send(server_packets::show_mini_map(1665, world.seven_signs.period as u8));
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
            if let Some((manufacturer, recipe)) = cp::commerce::read_recipe_shop_make_item(body) {
                crate::game_loop::commerce::crafting::handle_shop_make_item(
                    world,
                    client_id,
                    manufacturer,
                    recipe,
                );
            }
        }
        // Henna / dye symbols (G16).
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
        // No arm claims it. Every opcode this chronicle defines has one, so
        // this is a client sending something else — bounded and warned rather
        // than logged per packet at `error!`, see `probes`.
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
    // Every CT_0 `ExClientPackets` row is IN_GAME only.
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
        // RequestManorList (IN_GAME): CT_0 answers with every castle (id +
        // name), sorted by id, whatever `AllowManor` says.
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
        // RequestSetSeed / RequestSetCrop (IN_GAME): the manor owner submits the
        // next-period seed/crop setup through the chamberlain's edit windows.
        // Gated on `AllowManor` (off on this dist) like the rest of the system.
        exop::REQUEST_SET_SEED if world.cfg.general.allow_manor => {
            crate::game_loop::manor::handle_request_set_seed(world, client_id, ex_body);
        }
        exop::REQUEST_SET_CROP if world.cfg.general.allow_manor => {
            crate::game_loop::manor::handle_request_set_crop(world, client_id, ex_body);
        }
        // Olympiad observer mode (G25): leave observing, or (re)open the
        // ongoing-match list. The list request/refresh just re-sends it.
        exop::REQUEST_OLYMPIAD_OBSERVER_END => {
            if let Some(ClientSession::InGame(session)) = world.clients.get(&client_id) {
                let player = session.player_object_id();
                // Java's `if player.inObserverMode()` guard.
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
        // Skill enchanting (G19): the enchant window's info/detail queries and
        // the enchant itself.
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
        // RequestWriteHeroWords (IN_GAME): a hero sets the words shown atop
        // their diary (`Hero.setHeroMessage`, at most 300 characters).
        exop::REQUEST_WRITE_HERO_WORDS => {
            handle_request_write_hero_words(world, client_id, ex_body)
        }
        // RequestGetBossRecord (IN_GAME): the raid-point window.
        exop::REQUEST_GET_BOSS_RECORD => handle_request_get_boss_record(world, client_id),
        // RequestExFishRanking: the championship's current ranking, only
        // with `AltFishChampionshipEnabled`.
        exop::REQUEST_EX_FISH_RANKING => {
            if world.cfg.general.alt_fish_championship_enabled
                && let Some(player) = world.player_oid(client_id)
            {
                crate::game_loop::activities::fishing::championship::show_mid_result(world, player);
            }
        }
        // RequestPCCafeCouponUse: CT_0 only logs the coupon string.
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
        // Clan ranks & power grades (G18 slice 3).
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

/// CT_0 `ClientPackets` connection states, mapped onto the port's session
/// lifecycle: CONNECTED = `Connecting`, AUTHENTICATED = `Authenticated` /
/// `InLobby` (character selection), ENTERING = `Entering`, IN_GAME =
/// `InGame`. `ProtocolVersion` is consumed by the network task before the
/// game thread ever sees a packet, so a late one is dropped here; `0xD0` is
/// valid in every state and gated per sub-opcode in [`on_ex_packet`].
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
/// A spectator of an Olympiad match, or at a Broadcasting Tower.
fn is_spectator(world: &World, client_id: u32) -> bool {
    world.player_oid(client_id).is_some_and(|player| {
        super::super::olympiad::is_observing(world, player)
            || super::super::space::observation::is_observing(world, player)
    })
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

        _ => in_game,
    }
}

/// Port of `clientpackets/RequestWriteHeroWords.runImpl`. Like Java's
/// `Hero.HERO_MESSAGE`, the words go to `heroes.message` on shutdown
/// (`olympiad::save_hero_messages`).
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

/// Port of `clientpackets/RequestGetBossRecord.runImpl` → `ExGetBossRecord`
/// (ranking, total and per-boss points from `RaidBossPointsManager`).
fn handle_request_get_boss_record(world: &mut World, client_id: u32) {
    let Some(ClientSession::InGame(s)) = world.clients.get(&client_id) else {
        return;
    };
    s.send(crate::game_loop::npc::raid_points::boss_record(world, s.player_object_id()));
}

/// Log an unrecognised request once per connection (see
/// [`super::probes`]). A missing session drops it: the connection is already
/// gone, so there is nothing to rate-limit and nobody to tell.
pub(super) fn report_probe(world: &mut World, client_id: u32, probe: Probe<'_>) {
    if let Some(session) = world.clients.get_mut(&client_id) {
        session.probes_mut().report(client_id, probe);
    }
}

/// The `DlgAnswer` claim chain: which system does a `ConfirmDlg` answer
/// belong to? Tried in order — revive request, then the message-id-matched
/// prompts (Summon Friend, `.offline`'s exit confirm) — with the admin
/// command confirms as the unclaimed fallback.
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
        // Summon Friend, matched by the echoed message id as Java's
        // `DlgAnswer` does. `requester_id` is checked inside: the client
        // echoes which summoner it is answering, and a prompt must not be
        // answered into a *different* summoner's teleport.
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
        // `MercTicket`'s "Place $s1 in the current location and direction" —
        // claimed by the pending ticket on the player rather than the message
        // id, since Java gates it on `removeAction(MERCENARY_CONFIRM)`.
        || oid.is_some_and(|oid| {
            crate::game_loop::siege::handle_mercenary_confirm(world, oid, answer.answer == 1)
        })
        // `.offline`'s "Do you wish to exit the game?" — matched by the
        // echoed message id, as Java's `DlgAnswer` does.
        || (answer.message_id == server_packets::sm_ids::DO_YOU_WISH_TO_EXIT_THE_GAME as i32
            && crate::game_loop::commerce::offline_trade::handle_exit_game_answer(world, client_id, answer.answer == 1));
    if !claimed {
        crate::game_loop::admin::handle_dlg_answer(world, client_id, answer);
    }
}

/// `Config.DEBUG_CLIENT_PACKETS` / `DEBUG_EX_CLIENT_PACKETS`: trace one inbound
/// packet, honouring `ExcludedPacketList`.
///
/// **One documented difference from Java, and it is visible to an operator.**
/// Java logs the packet's *class* name (`Say2`, `RequestBypassToServer`) and
/// matches `ExcludedPacketList` against that. The port has no per-packet type —
/// packets are opcodes dispatched to functions — and the two opcode tables hold
/// 514 constants between them, so a hand-written name table would be large and
/// would rot silently the first time an opcode moved. The trace therefore names
/// the **opcode**, and the exclusion list matches the same text
/// (`0x49`, `0xD0:0x005F`), case-insensitively.
///
/// Java's `else if (DEBUG_UNKNOWN_PACKETS)` is **nested inside** the trace
/// switch, so an unknown opcode is logged only while tracing is on at all —
/// which is why `DebugUnknownPackets = True` is inert on this dist. Reproduced
/// as written; the port's separate unconditional `error!` for an unhandled
/// opcode is a deliberate deviation documented on the config field.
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
