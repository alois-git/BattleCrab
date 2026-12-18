//! `ClientPackets` opcodes (single-byte `_id`) — L2J Mobius **CT_0_Interlude**
//! (protocol 746).
//!
//! Generated from Mobius's `ClientPackets` enum, names exactly as in Java.
//! Each entry lists the `ConnectionState`s Java accepts it in.

/// Extended client packets: `0xD0` + a little-endian `u16` sub-opcode
/// (`client_packets::ex_opcodes`).
pub const EX_PACKET: u8 = 0xD0;

/// `ProtocolVersion`.
/// States: CONNECTED.
pub const PROTOCOL_VERSION: u8 = 0x00;
/// `MoveToLocation`.
/// States: IN_GAME.
pub const MOVE_TO_LOCATION: u8 = 0x01;
/// `EnterWorld`.
/// States: ENTERING.
pub const ENTER_WORLD: u8 = 0x03;
/// `Action`.
/// States: IN_GAME.
pub const ACTION: u8 = 0x04;
/// `AuthLogin`.
/// States: CONNECTED.
pub const AUTH_LOGIN: u8 = 0x08;
/// `Logout`.
/// States: AUTHENTICATED, IN_GAME, DISABLED.
pub const LOGOUT: u8 = 0x09;
/// `AttackRequest`.
/// States: IN_GAME.
pub const ATTACK_REQUEST: u8 = 0x0A;
/// `CharacterCreate`.
/// States: AUTHENTICATED.
pub const CHARACTER_CREATE: u8 = 0x0B;
/// `CharacterDelete`.
/// States: AUTHENTICATED.
pub const CHARACTER_DELETE: u8 = 0x0C;
/// `CharacterSelect`.
/// States: AUTHENTICATED.
pub const CHARACTER_SELECT: u8 = 0x0D;
/// `NewCharacter`.
/// States: AUTHENTICATED.
pub const NEW_CHARACTER: u8 = 0x0E;
/// `RequestItemList`.
/// States: IN_GAME.
pub const REQUEST_ITEM_LIST: u8 = 0x0F;
/// `RequestUnEquipItem`.
/// States: IN_GAME.
pub const REQUEST_UN_EQUIP_ITEM: u8 = 0x11;
/// `RequestDropItem`.
/// States: IN_GAME.
pub const REQUEST_DROP_ITEM: u8 = 0x12;
/// `UseItem`.
/// States: IN_GAME.
pub const USE_ITEM: u8 = 0x14;
/// `TradeRequest`.
/// States: IN_GAME.
pub const TRADE_REQUEST: u8 = 0x15;
/// `AddTradeItem`.
/// States: IN_GAME.
pub const ADD_TRADE_ITEM: u8 = 0x16;
/// `TradeDone`.
/// States: IN_GAME.
pub const TRADE_DONE: u8 = 0x17;
/// `RequestSocialAction`.
/// States: IN_GAME.
pub const REQUEST_SOCIAL_ACTION: u8 = 0x1B;
/// `ChangeMoveType2`.
/// States: IN_GAME.
pub const CHANGE_MOVE_TYPE2: u8 = 0x1C;
/// `ChangeWaitType2`.
/// States: IN_GAME.
pub const CHANGE_WAIT_TYPE2: u8 = 0x1D;
/// `RequestSellItem`.
/// States: IN_GAME.
pub const REQUEST_SELL_ITEM: u8 = 0x1E;
/// `RequestBuyItem`.
/// States: IN_GAME.
pub const REQUEST_BUY_ITEM: u8 = 0x1F;
/// `RequestLinkHtml` — an `action="link <path>"` html anchor.
/// States: IN_GAME.
pub const REQUEST_LINK_HTML: u8 = 0x20;
/// `RequestBypassToServer`.
/// States: IN_GAME, DISABLED.
pub const REQUEST_BYPASS_TO_SERVER: u8 = 0x21;
/// `RequestBBSwrite` — a board write/submit (post, memo, …). Body is one
/// int + six strings (url + five args).
/// States: IN_GAME.
pub const REQUEST_B_B_SWRITE: u8 = 0x22;
/// `RequestPledgeInfo` — asks for a clan's name/ally name by clan id.
/// (Java `RequestJoinPledge`.)
/// States: IN_GAME.
pub const REQUEST_JOIN_PLEDGE: u8 = 0x24;
/// `RequestAnswerJoinPledge`.
/// States: IN_GAME.
pub const REQUEST_ANSWER_JOIN_PLEDGE: u8 = 0x25;
/// `RequestWithdrawalPledge`.
/// States: IN_GAME.
pub const REQUEST_WITHDRAWAL_PLEDGE: u8 = 0x26;
/// `RequestOustPledgeMember`.
/// States: IN_GAME.
pub const REQUEST_OUST_PLEDGE_MEMBER: u8 = 0x27;
/// `RequestJoinParty`.
/// States: IN_GAME.
pub const REQUEST_JOIN_PARTY: u8 = 0x29;
/// `RequestAnswerJoinParty`.
/// States: IN_GAME.
pub const REQUEST_ANSWER_JOIN_PARTY: u8 = 0x2A;
/// `RequestWithDrawalParty`.
/// States: IN_GAME.
pub const REQUEST_WITH_DRAWAL_PARTY: u8 = 0x2B;
/// `RequestOustPartyMember`.
/// States: IN_GAME.
pub const REQUEST_OUST_PARTY_MEMBER: u8 = 0x2C;
/// `RequestMagicSkillUse`.
/// States: IN_GAME.
pub const REQUEST_MAGIC_SKILL_USE: u8 = 0x2F;
/// `Appearing`.
/// States: IN_GAME.
pub const APPEARING: u8 = 0x30;
/// `SendWareHouseDepositList`.
/// States: IN_GAME.
pub const SEND_WARE_HOUSE_DEPOSIT_LIST: u8 = 0x31;
/// `SendWareHouseWithDrawList`.
/// States: IN_GAME.
pub const SEND_WARE_HOUSE_WITH_DRAW_LIST: u8 = 0x32;
/// `RequestShortcutReg`.
/// States: IN_GAME.
pub const REQUEST_SHORT_CUT_REG: u8 = 0x33;
/// `RequestShortcutDel`.
/// States: IN_GAME.
pub const REQUEST_SHORT_CUT_DEL: u8 = 0x35;
/// `CannotMoveAnymore` — the client reports a blocked move.
/// States: IN_GAME.
pub const CANNOT_MOVE_ANYMORE: u8 = 0x36;
/// `RequestTargetCanceld`.
/// States: IN_GAME.
pub const REQUEST_TARGET_CANCELD: u8 = 0x37;
/// `Say2`.
/// States: IN_GAME.
pub const SAY2: u8 = 0x38;
/// `RequestPledgeMemberList` — the clan window's roster tab, re-requested.
/// Empty body.
/// States: IN_GAME.
pub const REQUEST_PLEDGE_MEMBER_LIST: u8 = 0x3C;
/// `RequestSkillList`.
/// States: IN_GAME.
pub const REQUEST_SKILL_LIST: u8 = 0x3F;
/// `MoveWithDelta`.
/// States: IN_GAME.
pub const MOVE_WITH_DELTA: u8 = 0x41;
/// Boats (G24.5) — board / step off a ferry.
/// (Java `RequestGetOnVehicle`.)
/// States: IN_GAME.
pub const REQUEST_GET_ON_VEHICLE: u8 = 0x42;
/// `RequestGetOffVehicle`.
/// States: IN_GAME.
pub const REQUEST_GET_OFF_VEHICLE: u8 = 0x43;
/// `AnswerTradeRequest`.
/// States: IN_GAME.
pub const ANSWER_TRADE_REQUEST: u8 = 0x44;
/// `RequestActionUse`.
/// States: IN_GAME.
pub const REQUEST_ACTION_USE: u8 = 0x45;
/// `RequestRestart`.
/// States: IN_GAME, DISABLED.
pub const REQUEST_RESTART: u8 = 0x46;
/// `RequestSiegeInfo`.
/// States: IN_GAME.
pub const REQUEST_SIEGE_INFO: u8 = 0x47;
/// `ValidatePosition`.
/// States: IN_GAME.
pub const VALIDATE_POSITION: u8 = 0x48;
/// `StartRotating` — keyboard turn begins: `degree`, `side`.
/// States: IN_GAME.
pub const START_ROTATING: u8 = 0x4A;
/// `FinishRotating` — keyboard turn settles: `degree`, then an int Java
/// itself labels "Unknown".
/// States: IN_GAME.
pub const FINISH_ROTATING: u8 = 0x4B;
/// `RequestStartPledgeWar`.
/// States: IN_GAME.
pub const REQUEST_START_PLEDGE_WAR: u8 = 0x4D;
/// `RequestReplyStartPledgeWar`.
/// States: IN_GAME.
pub const REQUEST_REPLY_START_PLEDGE_WAR: u8 = 0x4E;
/// `RequestStopPledgeWar`.
/// States: IN_GAME.
pub const REQUEST_STOP_PLEDGE_WAR: u8 = 0x4F;
/// `RequestReplyStopPledgeWar`.
/// States: IN_GAME.
pub const REQUEST_REPLY_STOP_PLEDGE_WAR: u8 = 0x50;
/// `RequestSurrenderPledgeWar`.
/// States: IN_GAME.
pub const REQUEST_SURRENDER_PLEDGE_WAR: u8 = 0x51;
/// `RequestReplySurrenderPledgeWar`.
/// States: IN_GAME.
pub const REQUEST_REPLY_SURRENDER_PLEDGE_WAR: u8 = 0x52;
/// `RequestSetPledgeCrest`.
/// States: IN_GAME.
pub const REQUEST_SET_PLEDGE_CREST: u8 = 0x53;
/// `RequestGiveNickName` — grant a title: target name, then the title.
/// States: IN_GAME.
pub const REQUEST_GIVE_NICK_NAME: u8 = 0x55;
/// `RequestShowBoard` — the client's community-board button. Body is one
/// unused int; opens the board at `Config.BBSDefault`.
/// States: IN_GAME.
pub const REQUEST_SHOW_BOARD: u8 = 0x57;
/// `RequestEnchantItem` — perform the enchant (`objectId`, `supportId`).
/// States: IN_GAME.
pub const REQUEST_ENCHANT_ITEM: u8 = 0x58;
/// `RequestDestroyItem`.
/// States: IN_GAME.
pub const REQUEST_DESTROY_ITEM: u8 = 0x59;
/// `SendBypassBuildCmd` — the `//command` GM bar (admin commands).
/// States: IN_GAME.
pub const SEND_BYPASS_BUILD_CMD: u8 = 0x5B;
/// Boats (G24.5) — walk around on a ferry's deck.
/// (Java `RequestMoveToLocationInVehicle`.)
/// States: IN_GAME.
pub const REQUEST_MOVE_TO_LOCATION_IN_VEHICLE: u8 = 0x5C;
/// `CannotMoveAnymoreInVehicle` — stopped while walking a boat's deck:
/// `boatId`, `x`, `y`, `z`, `heading`.
/// States: IN_GAME.
pub const CANNOT_MOVE_ANYMORE_IN_VEHICLE: u8 = 0x5D;
/// `RequestFriendInvite`.
/// States: IN_GAME.
pub const REQUEST_FRIEND_INVITE: u8 = 0x5E;
/// `RequestAnswerFriendInvite`.
/// States: IN_GAME.
pub const REQUEST_ANSWER_FRIEND_INVITE: u8 = 0x5F;
/// `RequestFriendList`.
/// States: IN_GAME.
pub const REQUEST_FRIEND_LIST: u8 = 0x60;
/// `RequestFriendDel`.
/// States: IN_GAME.
pub const REQUEST_FRIEND_DEL: u8 = 0x61;
/// `CharacterRestore`.
/// States: AUTHENTICATED.
pub const CHARACTER_RESTORE: u8 = 0x62;
/// `RequestQuestList` (G33) — the client opening its quest journal; empty
/// body, the server just re-sends `QuestList`.
/// States: IN_GAME.
pub const REQUEST_QUEST_LIST: u8 = 0x63;
/// `RequestQuestAbort`.
/// States: IN_GAME.
pub const REQUEST_QUEST_ABORT: u8 = 0x64;
/// `RequestPledgeInfo`.
/// States: IN_GAME.
pub const REQUEST_PLEDGE_INFO: u8 = 0x66;
/// `RequestPledgeExtendedInfo`.
/// States: IN_GAME.
pub const REQUEST_PLEDGE_EXTENDED_INFO: u8 = 0x67;
/// `RequestPledgeCrest`.
/// States: AUTHENTICATED, IN_GAME.
pub const REQUEST_PLEDGE_CREST: u8 = 0x68;
/// No packet class in CT_0 (registered, never sent/handled).
/// States: IN_GAME.
pub const REQUEST_SURRENDER_PERSONALLY: u8 = 0x69;
/// `RequestAcquireSkillInfo`.
/// States: IN_GAME.
pub const REQUEST_ACQUIRE_SKILL_INFO: u8 = 0x6B;
/// `RequestAcquireSkill`.
/// States: IN_GAME.
pub const REQUEST_ACQUIRE_SKILL: u8 = 0x6C;
/// `RequestRestartPoint`.
/// States: IN_GAME.
pub const REQUEST_RESTART_POINT: u8 = 0x6D;
/// `RequestGMCommand` — a GM inspecting a player: target name, then a
/// command number (1 status, 2 clan, 3 skills, 4 quests, 5 inventory,
/// 6 warehouse).
/// States: IN_GAME.
pub const REQUEST_G_M_COMMAND: u8 = 0x6E;
/// `RequestPartyMatchConfig` (G30) — open the party-matching board, which
/// also registers the requester in the looking-for-party waiting list.
/// States: IN_GAME.
pub const REQUEST_PARTY_MATCH_CONFIG: u8 = 0x6F;
/// `RequestPartyMatchList` (G30) — create a matching room, or edit the one
/// the requester leads.
/// States: IN_GAME.
pub const REQUEST_PARTY_MATCH_LIST: u8 = 0x70;
/// `RequestPartyMatchDetail` (G30) — join a matching room.
/// States: IN_GAME.
pub const REQUEST_PARTY_MATCH_DETAIL: u8 = 0x71;
/// `RequestCrystallizeItem`.
/// States: IN_GAME.
pub const REQUEST_CRYSTALLIZE_ITEM: u8 = 0x72;
/// `RequestPrivateStoreManageSell`.
/// States: IN_GAME.
pub const REQUEST_PRIVATE_STORE_MANAGE_SELL: u8 = 0x73;
/// `SetPrivateStoreListSell`.
/// States: IN_GAME.
pub const SET_PRIVATE_STORE_LIST_SELL: u8 = 0x74;
/// `RequestPrivateStoreQuitSell`.
/// States: IN_GAME.
pub const REQUEST_PRIVATE_STORE_QUIT_SELL: u8 = 0x76;
/// `SetPrivateStoreMsgSell`.
/// States: IN_GAME.
pub const SET_PRIVATE_STORE_MSG_SELL: u8 = 0x77;
/// `RequestPrivateStoreBuy`.
/// States: IN_GAME.
pub const REQUEST_PRIVATE_STORE_BUY: u8 = 0x79;
/// Tutorial windows (Q255): a `link` click, a `bypass` press, a shown
/// question-mark click, and the dead client-event echo.
/// (Java `RequestTutorialLinkHtml`.)
/// States: IN_GAME.
pub const REQUEST_TUTORIAL_LINK_HTML: u8 = 0x7B;
/// `RequestTutorialPassCmdToServer`.
/// States: IN_GAME.
pub const REQUEST_TUTORIAL_PASS_CMD_TO_SERVER: u8 = 0x7C;
/// `RequestTutorialQuestionMark`.
/// States: IN_GAME.
pub const REQUEST_TUTORIAL_QUESTION_MARK: u8 = 0x7D;
/// `RequestTutorialClientEvent`.
/// States: IN_GAME.
pub const REQUEST_TUTORIAL_CLIENT_EVENT: u8 = 0x7E;
/// `RequestPetition` (G31) — content string + petition-type int (1-9).
/// States: IN_GAME.
pub const REQUEST_PETITION: u8 = 0x7F;
/// `RequestPetitionCancel` (G31) — no body.
/// States: IN_GAME.
pub const REQUEST_PETITION_CANCEL: u8 = 0x80;
/// `RequestGmList` — the `/gmlist` chat command. Empty body.
/// States: IN_GAME.
pub const REQUEST_GM_LIST: u8 = 0x81;
/// `RequestJoinAlly`.
/// States: IN_GAME.
pub const REQUEST_JOIN_ALLY: u8 = 0x82;
/// `RequestAnswerJoinAlly`.
/// States: IN_GAME.
pub const REQUEST_ANSWER_JOIN_ALLY: u8 = 0x83;
/// `AllyLeave`.
/// States: IN_GAME.
pub const ALLY_LEAVE: u8 = 0x84;
/// `AllyDismiss`.
/// States: IN_GAME.
pub const ALLY_DISMISS: u8 = 0x85;
/// `RequestDismissAlly`.
/// States: IN_GAME.
pub const REQUEST_DISMISS_ALLY: u8 = 0x86;
/// `RequestSetAllyCrest`.
/// States: IN_GAME.
pub const REQUEST_SET_ALLY_CREST: u8 = 0x87;
/// `RequestAllyCrest`.
/// States: IN_GAME.
pub const REQUEST_ALLY_CREST: u8 = 0x88;
/// `RequestChangePetName`.
/// States: IN_GAME.
pub const REQUEST_CHANGE_PET_NAME: u8 = 0x89;
/// `RequestPetUseItem` — the owner clicks an item in the pet's window.
/// States: IN_GAME.
pub const REQUEST_PET_USE_ITEM: u8 = 0x8A;
/// `RequestGiveItemToPet` — move an item from the owner's inventory into
/// the pet's.
/// States: IN_GAME.
pub const REQUEST_GIVE_ITEM_TO_PET: u8 = 0x8B;
/// `RequestGetItemFromPet` — move an item from the pet's inventory back
/// to the owner's.
/// States: IN_GAME.
pub const REQUEST_GET_ITEM_FROM_PET: u8 = 0x8C;
/// `RequestAllyInfo`.
/// States: IN_GAME.
pub const REQUEST_ALLY_INFO: u8 = 0x8E;
/// `RequestPetGetItem` — order the pet to fetch one ground item.
/// States: IN_GAME.
pub const REQUEST_PET_GET_ITEM: u8 = 0x8F;
/// `RequestPrivateStoreManageBuy`.
/// States: IN_GAME.
pub const REQUEST_PRIVATE_STORE_MANAGE_BUY: u8 = 0x90;
/// `SetPrivateStoreListBuy`.
/// States: IN_GAME.
pub const SET_PRIVATE_STORE_LIST_BUY: u8 = 0x91;
/// `RequestPrivateStoreQuitBuy`.
/// States: IN_GAME.
pub const REQUEST_PRIVATE_STORE_QUIT_BUY: u8 = 0x93;
/// `SetPrivateStoreMsgBuy`.
/// States: IN_GAME.
pub const SET_PRIVATE_STORE_MSG_BUY: u8 = 0x94;
/// `RequestPrivateStoreSell`.
/// States: IN_GAME.
pub const REQUEST_PRIVATE_STORE_SELL: u8 = 0x96;
/// `RequestSkillCoolTime`.
/// States: IN_GAME.
pub const REQUEST_SKILL_COOL_TIME: u8 = 0x9D;
/// `RequestPackageSendableItemList`.
/// States: IN_GAME.
pub const REQUEST_PACKAGE_SENDABLE_ITEM_LIST: u8 = 0x9E;
/// `RequestPackageSend` — freight the listed items to that character.
/// States: IN_GAME.
pub const REQUEST_PACKAGE_SEND: u8 = 0x9F;
/// `RequestPackageSendableItemList` — open the freight send window for the
/// chosen account character.
/// `RequestSiegeInfo` — **empty in this Java build** (both `readImpl` and
/// `runImpl` are no-ops); the `SiegeInfo` window is pushed by the castle
/// Siege Manager's bypass instead.
/// (Java `RequestBlock`.)
/// States: IN_GAME.
pub const REQUEST_BLOCK: u8 = 0xA0;
/// `RequestSiegeAttackerList` (G24) — view a castle's registered attackers.
/// States: IN_GAME.
pub const REQUEST_SIEGE_ATTACKER_LIST: u8 = 0xA2;
/// `RequestSiegeDefenderList` (G24) — view a castle's owner + defenders.
/// States: IN_GAME.
pub const REQUEST_SIEGE_DEFENDER_LIST: u8 = 0xA3;
/// `RequestJoinSiege` (G24) — a clan leader registers/cancels for a siege.
/// States: IN_GAME.
pub const REQUEST_JOIN_SIEGE: u8 = 0xA4;
/// `RequestConfirmSiegeWaitingList` (G24) — the castle owner approves or
/// rejects a pending defender clan.
/// States: IN_GAME.
pub const REQUEST_CONFIRM_SIEGE_WAITING_LIST: u8 = 0xA5;
/// `RequestSetCastleSiegeTime` (G24) — the owner picks the siege hour.
/// States: IN_GAME.
pub const REQUEST_SET_CASTLE_SIEGE_TIME: u8 = 0xA6;
/// `MultiSellChoose` — a purchase/exchange click in the multisell window.
/// States: IN_GAME.
pub const MULTI_SELL_CHOOSE: u8 = 0xA7;
/// `RequestNetPing`.
/// States: IN_GAME, DISABLED.
pub const NET_PING: u8 = 0xA8;
/// `BypassUserCmd` — the client `/command` bar (`/unstuck`, `/loc`, …);
/// body is one int command id.
/// States: IN_GAME.
pub const BYPASS_USER_CMD: u8 = 0xAA;
/// `SnoopQuit` — the snooped player's id; closes one `//snoop` window.
/// States: IN_GAME.
pub const SNOOP_QUIT: u8 = 0xAB;
/// `RequestRecipeBookOpen` — the "Common Craft" / "Dwarven Craft" action;
/// body is one int (`0` = dwarven craft, else common).
/// States: IN_GAME.
pub const REQUEST_RECIPE_BOOK_OPEN: u8 = 0xAC;
/// `RequestRecipeBookDestroy`.
/// States: IN_GAME.
pub const REQUEST_RECIPE_BOOK_DESTROY: u8 = 0xAD;
/// `RequestRecipeItemMakeInfo`.
/// States: IN_GAME.
pub const REQUEST_RECIPE_ITEM_MAKE_INFO: u8 = 0xAE;
/// `RequestRecipeItemMakeSelf`.
/// States: IN_GAME.
pub const REQUEST_RECIPE_ITEM_MAKE_SELF: u8 = 0xAF;
/// `RequestRecipeShopMessageSet`.
/// States: IN_GAME.
pub const REQUEST_RECIPE_SHOP_MESSAGE_SET: u8 = 0xB1;
/// `RequestRecipeShopListSet`.
/// States: IN_GAME.
pub const REQUEST_RECIPE_SHOP_LIST_SET: u8 = 0xB2;
/// `RequestRecipeShopManageQuit`.
/// States: IN_GAME.
pub const REQUEST_RECIPE_SHOP_MANAGE_QUIT: u8 = 0xB3;
/// `RequestRecipeShopMakeInfo`.
/// States: IN_GAME.
pub const REQUEST_RECIPE_SHOP_MAKE_INFO: u8 = 0xB5;
/// `RequestRecipeShopMakeItem`.
/// States: IN_GAME.
pub const REQUEST_RECIPE_SHOP_MAKE_ITEM: u8 = 0xB6;
/// `RequestRecipeShopManagePrev` — the browse window's back button.
/// Empty body.
/// States: IN_GAME.
pub const REQUEST_RECIPE_SHOP_MANAGE_PREV: u8 = 0xB7;
/// `ObserverReturn` — leave the Broadcasting Tower's spectator mode.
/// States: IN_GAME.
pub const OBSERVER_RETURN: u8 = 0xB8;
/// `RequestEvaluate`.
/// States: IN_GAME.
pub const REQUEST_EVALUATE: u8 = 0xB9;
/// `RequestHennaItemList`.
/// States: IN_GAME.
pub const REQUEST_HENNA_ITEM_LIST: u8 = 0xBA;
/// `RequestHennaItemInfo`.
/// States: IN_GAME.
pub const REQUEST_HENNA_ITEM_INFO: u8 = 0xBB;
/// `RequestHennaEquip`.
/// States: IN_GAME.
pub const REQUEST_HENNA_EQUIP: u8 = 0xBC;
/// `RequestHennaRemoveList`.
/// States: IN_GAME.
pub const REQUEST_HENNA_REMOVE_LIST: u8 = 0xBD;
/// `RequestHennaItemRemoveInfo`.
/// States: IN_GAME.
pub const REQUEST_HENNA_ITEM_REMOVE_INFO: u8 = 0xBE;
/// `RequestHennaRemove`.
/// States: IN_GAME.
pub const REQUEST_HENNA_REMOVE: u8 = 0xBF;
/// `RequestPledgePower`.
/// States: IN_GAME.
pub const REQUEST_PLEDGE_POWER: u8 = 0xC0;
/// `RequestMakeMacro`.
/// States: IN_GAME.
pub const REQUEST_MAKE_MACRO: u8 = 0xC1;
/// `RequestDeleteMacro`.
/// States: IN_GAME.
pub const REQUEST_DELETE_MACRO: u8 = 0xC2;
/// No packet class in CT_0 (registered, never sent/handled).
/// States: IN_GAME.
pub const REQUEST_BUY_PROCURE: u8 = 0xC3;
/// `RequestBuySeed` — a player buys seeds from a Manor Manager's current
/// production.
/// States: IN_GAME.
pub const REQUEST_BUY_SEED: u8 = 0xC4;
/// `DlgAnswer` — reply to a `ConfirmDlg` (used by the admin-confirm flow).
/// States: IN_GAME.
pub const DLG_ANSWER: u8 = 0xC5;
/// `RequestPreviewItem` — the shop's "try on" button: unknown int, list
/// id, count, then that many item ids.
/// States: IN_GAME.
pub const REQUEST_PREVIEW_ITEM: u8 = 0xC6;
/// `RequestSSQStatus`.
/// States: IN_GAME.
pub const REQUEST_S_S_Q_STATUS: u8 = 0xC7;
/// `GameGuardReply`.
/// States: IN_GAME, DISABLED.
pub const GAME_GUARD_REPLY: u8 = 0xCA;
/// `RequestSendFriendMsg`.
/// States: IN_GAME.
pub const REQUEST_SEND_FRIEND_MSG: u8 = 0xCC;
/// `RequestShowMiniMap` — the client's map button (empty body).
/// States: IN_GAME.
pub const REQUEST_SHOW_MINI_MAP: u8 = 0xCD;
/// `RequestRecordInfo`.
/// States: IN_GAME.
pub const REQUEST_RECORD_INFO: u8 = 0xCF;
