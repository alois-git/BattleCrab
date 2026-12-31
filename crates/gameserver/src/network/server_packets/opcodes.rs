//! The numbers of the packets that the server sends. A normal packet has one byte. An
//! extended one starts with [`EX`], followed by the number here. If a packet is missing
//! here, the Interlude client does not know it.

/// The extended-packet prefix: `0xFE` + a little-endian `i16` sub-opcode.
pub const EX: u8 = 0xFE;

pub const KEY_PACKET: u8 = 0x00;
pub const CHAR_MOVE_TO_LOCATION: u8 = 0x01;
pub const NPC_SAY: u8 = 0x02;
/// `CharInfo, FakePlayerInfo`.
pub const CHAR_INFO: u8 = 0x03;
pub const USER_INFO: u8 = 0x04;
pub const ATTACK: u8 = 0x05;
pub const DIE: u8 = 0x06;
pub const REVIVE: u8 = 0x07;
/// Ground items: an item already lying in view (`SpawnItem`), a fresh drop with
/// the toss animation (`DropItem`), and the pickup animation (`GetItem`).
pub const SPAWN_ITEM: u8 = 0x0B;
pub const DROP_ITEM: u8 = 0x0C;
pub const GET_ITEM: u8 = 0x0D;
pub const STATUS_UPDATE: u8 = 0x0E;
pub const NPC_HTML_MESSAGE: u8 = 0x0F;
pub const SELL_LIST: u8 = 0x10;
pub const BUY_LIST: u8 = 0x11;
pub const DELETE_OBJECT: u8 = 0x12;
pub const CHAR_SELECT_INFO: u8 = 0x13;
pub const LOGIN_FAIL: u8 = 0x14;
pub const CHAR_SELECTED: u8 = 0x15;
pub const NPC_INFO: u8 = 0x16;
pub const CHAR_TEMPLATES: u8 = 0x17;
pub const CHAR_CREATE_OK: u8 = 0x19;
pub const CHAR_CREATE_FAIL: u8 = 0x1A;
pub const ITEM_LIST: u8 = 0x1B;
pub const SUNRISE: u8 = 0x1C;
pub const SUNSET: u8 = 0x1D;
/// Opens the window for trading with another player.
pub const TRADE_START: u8 = 0x1E;
pub const TRADE_OWN_ADD: u8 = 0x20;
pub const TRADE_OTHER_ADD: u8 = 0x21;
pub const TRADE_DONE: u8 = 0x22;
pub const CHAR_DELETE_OK: u8 = 0x23;
pub const CHAR_DELETE_FAIL: u8 = 0x24;
pub const ACTION_FAIL: u8 = 0x25;
pub const SERVER_CLOSE: u8 = 0x26;
pub const INVENTORY_UPDATE: u8 = 0x27;
pub const TELEPORT_TO_LOCATION: u8 = 0x28;
pub const TARGET_SELECTED: u8 = 0x29;
pub const TARGET_UNSELECTED: u8 = 0x2A;
pub const AUTO_ATTACK_START: u8 = 0x2B;
pub const AUTO_ATTACK_STOP: u8 = 0x2C;
pub const SOCIAL_ACTION: u8 = 0x2D;
pub const CHANGE_MOVE_TYPE: u8 = 0x2E;
pub const CHANGE_WAIT_TYPE: u8 = 0x2F;
pub const MANAGE_PLEDGE_POWER: u8 = 0x30;
pub const ASK_JOIN_PLEDGE: u8 = 0x32;
pub const JOIN_PLEDGE: u8 = 0x33;
pub const ASK_JOIN_PARTY: u8 = 0x39;
pub const JOIN_PARTY: u8 = 0x3A;
/// Opens the window for putting items into a warehouse.
pub const WAREHOUSE_DEPOSIT_LIST: u8 = 0x41;
/// `SortedWareHouseWithdrawalList, WareHouseWithdrawalList`.
pub const WAREHOUSE_WITHDRAW_LIST: u8 = 0x42;
pub const SHORT_CUT_REGISTER: u8 = 0x44;
pub const SHORT_CUT_INIT: u8 = 0x45;
pub const SHORT_CUT_DELETE: u8 = 0x46;
pub const STOP_MOVE: u8 = 0x47;
pub const MAGIC_SKILL_USE: u8 = 0x48;
pub const MAGIC_SKILL_CANCELD: u8 = 0x49;
pub const CREATURE_SAY: u8 = 0x4A;
pub const EQUIP_UPDATE: u8 = 0x4B;
pub const DOOR_INFO: u8 = 0x4C;
pub const DOOR_STATUS_UPDATE: u8 = 0x4D;
pub const PARTY_SMALL_WINDOW_ALL: u8 = 0x4E;
pub const PARTY_SMALL_WINDOW_ADD: u8 = 0x4F;
pub const PARTY_SMALL_WINDOW_DELETE_ALL: u8 = 0x50;
pub const PARTY_SMALL_WINDOW_DELETE: u8 = 0x51;
pub const PARTY_SMALL_WINDOW_UPDATE: u8 = 0x52;
pub const PLEDGE_SHOW_MEMBER_LIST_ALL: u8 = 0x53;
pub const PLEDGE_SHOW_MEMBER_LIST_UPDATE: u8 = 0x54;
pub const PLEDGE_SHOW_MEMBER_LIST_ADD: u8 = 0x55;
pub const PLEDGE_SHOW_MEMBER_LIST_DELETE: u8 = 0x56;
pub const SKILL_LIST: u8 = 0x58;
/// A boat appears.
pub const VEHICLE_INFO: u8 = 0x59;
pub const VEHICLE_DEPARTURE: u8 = 0x5A;
pub const VEHICLE_CHECK_LOCATION: u8 = 0x5B;
pub const GET_ON_VEHICLE: u8 = 0x5C;
pub const GET_OFF_VEHICLE: u8 = 0x5D;
pub const SEND_TRADE_REQUEST: u8 = 0x5E;
pub const RESTART_RESPONSE: u8 = 0x5F;
pub const MOVE_TO_PAWN: u8 = 0x60;
pub const VALIDATE_LOCATION: u8 = 0x61;
/// A creature starts to turn, as when Bluff hits it.
pub const BEGIN_ROTATION: u8 = 0x62;
/// A creature stops turning.
pub const STOP_ROTATION: u8 = 0x63;
pub const SYSTEM_MESSAGE: u8 = 0x64;
pub const START_PLEDGE_WAR: u8 = 0x65;
pub const STOP_PLEDGE_WAR: u8 = 0x67;
pub const SURRENDER_PLEDGE_WAR: u8 = 0x69;
pub const PLEDGE_CREST: u8 = 0x6C;
pub const SETUP_GAUGE: u8 = 0x6D;
pub const SHOW_BOARD: u8 = 0x6E;
pub const CHOOSE_INVENTORY_ITEM: u8 = 0x6F;
pub const MOVE_TO_LOCATION_IN_VEHICLE: u8 = 0x71;
pub const STOP_MOVE_IN_VEHICLE: u8 = 0x72;
pub const VALIDATE_LOCATION_IN_VEHICLE: u8 = 0x73;
pub const TRADE_UPDATE: u8 = 0x74;
/// Never sent.
pub const TRADE_PRESS_OWN_OK: u8 = 0x75;
pub const MAGIC_SKILL_LAUNCHED: u8 = 0x76;
pub const TRADE_PRESS_OTHER_OK: u8 = 0x7C;
pub const FRIEND_ADD_REQUEST_RESULT: u8 = 0x77;
pub const ASK_JOIN_FRIEND: u8 = 0x7D;
pub const VEHICLE_START: u8 = 0xBA;
pub const LEAVE_WORLD: u8 = 0x7E;
pub const ABNORMAL_STATUS_UPDATE: u8 = 0x7F;
pub const QUEST_LIST: u8 = 0x80;
pub const ENCHANT_RESULT: u8 = 0x81;
pub const PLEDGE_SHOW_MEMBER_LIST_DELETE_ALL: u8 = 0x82;
pub const PLEDGE_INFO: u8 = 0x83;
pub const RIDE: u8 = 0x86;
pub const PLEDGE_SHOW_INFO_UPDATE: u8 = 0x88;
pub const ACQUIRE_SKILL_LIST: u8 = 0x8A;
pub const ACQUIRE_SKILL_INFO: u8 = 0x8B;
pub const SERVER_OBJECT_INFO: u8 = 0x8C;
pub const ACQUIRE_SKILL_DONE: u8 = 0x8E;
/// Shows a GM the stats of a player.
pub const GM_VIEW_CHARACTER_INFO: u8 = 0x8F;
pub const GM_VIEW_PLEDGE_INFO: u8 = 0x90;
pub const GM_VIEW_SKILL_INFO: u8 = 0x91;
pub const GM_VIEW_QUEST_LIST: u8 = 0x93;
pub const GM_VIEW_ITEM_LIST: u8 = 0x94;
pub const GM_VIEW_WAREHOUSE_WITHDRAW_LIST: u8 = 0x95;
/// The list of party rooms.
pub const PARTY_MATCH_LIST: u8 = 0x96;
/// The settings of a party room.
pub const PARTY_MATCH_DETAIL: u8 = 0x97;
pub const PLAY_SOUND: u8 = 0x98;
pub const STATIC_OBJECT: u8 = 0x99;
/// Opens the window in which a player sets up a private store.
pub const PRIVATE_STORE_MANAGE_LIST_SELL: u8 = 0x9A;
pub const PRIVATE_STORE_LIST_SELL: u8 = 0x9B;
pub const PRIVATE_STORE_MSG_SELL: u8 = 0x9C;
pub const SHOW_MINI_MAP: u8 = 0x9D;
pub const TUTORIAL_SHOW_HTML: u8 = 0xA0;
pub const TUTORIAL_SHOW_QUESTION_MARK: u8 = 0xA1;
pub const TUTORIAL_ENABLE_CLIENT_EVENT: u8 = 0xA2;
pub const TUTORIAL_CLOSE_HTML: u8 = 0xA3;
pub const MY_TARGET_SELECTED: u8 = 0xA6;
pub const PARTY_MEMBER_POSITION: u8 = 0xA7;
pub const ASK_JOIN_ALLIANCE: u8 = 0xA8;
pub const ALLIANCE_CREST: u8 = 0xAE;
pub const PET_STATUS_SHOW: u8 = 0xB0;
/// What the owner sees of a servitor or pet. Others get `NPC_INFO`.
pub const PET_INFO: u8 = 0xB1;
pub const PET_ITEM_LIST: u8 = 0xB2;
pub const PET_INVENTORY_UPDATE: u8 = 0xB3;
pub const ALLIANCE_INFO: u8 = 0xB4;
pub const PET_STATUS_UPDATE: u8 = 0xB5;
pub const PET_DELETE: u8 = 0xB6;
pub const PRIVATE_STORE_BUY_MANAGE_LIST: u8 = 0xB7;
pub const PRIVATE_STORE_BUY_LIST: u8 = 0xB8;
pub const PRIVATE_STORE_BUY_MSG: u8 = 0xB9;
pub const SKILL_COOL_TIME: u8 = 0xC1;
/// The other characters of the account, which can be sent items.
pub const PACKAGE_TO_LIST: u8 = 0xC2;
/// The items that can be sent to that character.
pub const PACKAGE_SENDABLE_LIST: u8 = 0xC3;
pub const EARTHQUAKE: u8 = 0xC4;
pub const FLY_TO_LOCATION: u8 = 0xC5;
pub const SPECIAL_CAMERA: u8 = 0xC7;
pub const NORMAL_CAMERA: u8 = 0xC8;
/// The window for joining a siege.
pub const SIEGE_INFO: u8 = 0xC9;
/// The clans that attack a castle.
pub const SIEGE_ATTACKER_LIST: u8 = 0xCA;
/// The clans that defend a castle.
pub const SIEGE_DEFENDER_LIST: u8 = 0xCB;
pub const NICK_NAME_CHANGED: u8 = 0xCC;
pub const PLEDGE_STATUS_CHANGED: u8 = 0xCD;
pub const RELATION_CHANGED: u8 = 0xCE;
pub const EVENT_TRIGGER: u8 = 0xCF;
/// A multisell window, with one packet for each 40 entries.
pub const MULTI_SELL_LIST: u8 = 0xD0;
/// How long the servitor stays.
pub const SET_SUMMON_REMAIN_TIME: u8 = 0xD1;
pub const NET_PING: u8 = 0xD3;
/// A die lands.
pub const DICE: u8 = 0xD4;
pub const SNOOP: u8 = 0xD5;
pub const RECIPE_BOOK_ITEM_LIST: u8 = 0xD6;
pub const RECIPE_ITEM_MAKE_INFO: u8 = 0xD7;
pub const RECIPE_SHOP_MANAGE_LIST: u8 = 0xD8;
pub const RECIPE_SHOP_SELL_LIST: u8 = 0xD9;
pub const RECIPE_SHOP_ITEM_INFO: u8 = 0xDA;
pub const RECIPE_SHOP_MSG: u8 = 0xDB;
pub const SHOW_CALCULATOR: u8 = 0xDC;
/// The monster race.
pub const MON_RACE_INFO: u8 = 0xDD;
pub const SHOW_TOWN_MAP: u8 = 0xDE;
/// Lets the client watch a place with a free camera.
pub const OBSERVATION_MODE: u8 = 0xDF;
/// Ends watching with the free camera.
pub const OBSERVATION_RETURN: u8 = 0xE0;
pub const CHAIR_SIT: u8 = 0xE1;
pub const HENNA_EQUIP_LIST: u8 = 0xE2;
pub const HENNA_ITEM_INFO: u8 = 0xE3;
pub const HENNA_INFO: u8 = 0xE4;
pub const HENNA_REMOVE_LIST: u8 = 0xE5;
pub const HENNA_ITEM_REMOVE_INFO: u8 = 0xE6;
pub const SEND_MACRO_LIST: u8 = 0xE7;
pub const BUY_LIST_SEED: u8 = 0xE8;
pub const SELL_LIST_PROCURE: u8 = 0xE9;
pub const GM_VIEW_HENNA_INFO: u8 = 0xEA;
pub const RADAR_CONTROL: u8 = 0xEB;
pub const CLIENT_SET_TIME: u8 = 0xEC;
pub const CONFIRM_DLG: u8 = 0xED;
pub const PARTY_SPELLED: u8 = 0xEE;
pub const SHOP_PREVIEW_LIST: u8 = 0xEF;
pub const SHOP_PREVIEW_INFO: u8 = 0xF0;
pub const CAMERA_MODE: u8 = 0xF1;
pub const SHOW_XMAS_SEAL: u8 = 0xF2;
pub const ETC_STATUS_UPDATE: u8 = 0xF3;
pub const SHORT_BUFF_STATUS_UPDATE: u8 = 0xF4;
pub const SSQ_STATUS: u8 = 0xF5;
pub const PETITION_VOTE: u8 = 0xF6;
/// `AgitDecoInfo, ExShowAgitInfo`.
pub const AGIT_DECO_INFO: u8 = 0xF7;
/// Never sent.
pub const SIGNS_SKY: u8 = 0xF8;
pub const GAME_GUARD_QUERY: u8 = 0xF9;
/// `FriendList, FriendListExtended, FriendPacket`.
pub const FRIEND_LIST: u8 = 0xFA;
pub const L2_FRIEND: u8 = 0xFB;
pub const FRIEND_STATUS: u8 = 0xFC;
pub const FRIEND_RECV_MSG: u8 = 0xFD;
pub const EX_REGEN_MAX: i16 = 0x01;
pub const EX_COLOSSEUM_FENCE_INFO: i16 = 0x09;
/// The members of a party room.
pub const EX_PARTY_ROOM_MEMBER: i16 = 0x0E;
/// Closes the window of a party room.
pub const EX_CLOSE_PARTY_ROOM: i16 = 0x0F;
/// A member of a party room was added, changed or removed.
pub const EX_MANAGE_PARTY_ROOM_MEMBER: i16 = 0x10;
pub const EX_AUTO_SOUL_SHOT: i16 = 0x12;
pub const EX_FISHING_START: i16 = 0x13;
pub const EX_FISHING_END: i16 = 0x14;
pub const EX_FISHING_START_COMBAT: i16 = 0x15;
pub const EX_FISHING_HP_REGEN: i16 = 0x16;
pub const EX_ENCHANT_SKILL_LIST: i16 = 0x17;
pub const EX_ENCHANT_SKILL_INFO: i16 = 0x18;
pub const EX_QUEST_INFO: i16 = 0x19;
pub const EX_SHOW_QUEST_MARK: i16 = 0x1A;
pub const EX_SEND_MANOR_LIST: i16 = 0x1B;
pub const EX_SHOW_SEED_INFO: i16 = 0x1C;
pub const EX_SHOW_CROP_INFO: i16 = 0x1D;
pub const EX_SHOW_MANOR_DEFAULT_INFO: i16 = 0x1E;
pub const EX_SHOW_SEED_SETTING: i16 = 0x1F;
pub const EX_SHOW_CROP_SETTING: i16 = 0x20;
pub const EX_SHOW_SELL_CROP_LIST: i16 = 0x21;
pub const EX_SHOW_PROCURE_CROP_DETAIL: i16 = 0x22;
pub const EX_HERO_LIST: i16 = 0x23;
pub const EX_SERVER_PRIMITIVE: i16 = 0x24;
pub const EX_OPEN_MPCC: i16 = 0x25;
pub const EX_CLOSE_MPCC: i16 = 0x26;
pub const EX_ASK_JOIN_MPCC: i16 = 0x27;
pub const EX_PLEDGE_EMBLEM: i16 = 0x28;
pub const EX_OLYMPIAD_USER_INFO: i16 = 0x29;
pub const EX_OLYMPIAD_SPELLED_INFO: i16 = 0x2A;
pub const EX_OLYMPIAD_MODE: i16 = 0x2B;
pub const EX_OLYMPIAD_MATCH_END: i16 = 0x2C;
pub const EX_MAIL_ARRIVED: i16 = 0x2D;
pub const EX_STORAGE_MAX_COUNT: i16 = 0x2E;
pub const EX_MULTI_PARTY_COMMAND_CHANNEL_INFO: i16 = 0x30;
pub const EX_PC_CAFE_POINT_INFO: i16 = 0x31;
pub const EX_SET_COMPASS_ZONE_CODE: i16 = 0x32;
pub const EX_GET_BOSS_RECORD: i16 = 0x33;
/// Invites a player to a party room.
pub const EX_ASK_JOIN_PARTY_ROOM: i16 = 0x34;
/// The players who are looking for a party.
pub const EX_LIST_PARTY_MATCHING_WAITING_ROOM: i16 = 0x35;
pub const EX_SHOW_ADVENTURER_GUIDE_BOOK: i16 = 0x37;
pub const EX_SHOW_SCREEN_MESSAGE: i16 = 0x38;
pub const PLEDGE_SKILL_LIST: i16 = 0x39;
/// The clan has learned a skill.
pub const PLEDGE_SKILL_LIST_ADD: i16 = 0x3A;
pub const PLEDGE_POWER_GRADE_LIST: i16 = 0x3B;
pub const PLEDGE_RECEIVE_POWER_INFO: i16 = 0x3C;
pub const PLEDGE_RECEIVE_MEMBER_INFO: i16 = 0x3D;
pub const PLEDGE_RECEIVE_WAR_LIST: i16 = 0x3E;
pub const PLEDGE_RECEIVE_SUB_PLEDGE_CREATED: i16 = 0x3F;
pub const EX_RED_SKY: i16 = 0x40;
pub const SHOW_PC_CAFE_COUPON_SHOW_UI: i16 = 0x43;
pub const EX_SEARCH_ORC: i16 = 0x44;
/// The item ids of all cursed weapons.
pub const EX_CURSED_WEAPON_LIST: i16 = 0x45;
/// Where the cursed weapons are now.
pub const EX_CURSED_WEAPON_LOCATION: i16 = 0x46;
pub const EX_RESTART_CLIENT: i16 = 0x47;
pub const EX_REQUEST_HACK_SHIELD: i16 = 0x48;
pub const EX_USE_SHARED_GROUP_ITEM: i16 = 0x49;
pub const EX_MPCC_SHOW_PARTY_MEMBER_INFO: i16 = 0x4A;
pub const EX_MPCC_PARTY_INFO_UPDATE: i16 = 0x5A;
/// Asks a player for a duel.
pub const EX_DUEL_ASK_START: i16 = 0x4B;
pub const EX_DUEL_READY: i16 = 0x4C;
pub const EX_DUEL_START: i16 = 0x4D;
pub const EX_DUEL_END: i16 = 0x4E;
pub const EX_DUEL_UPDATE_USER_INFO: i16 = 0x4F;
pub const EX_SHOW_VARIATION_MAKE_WINDOW: i16 = 0x50;
pub const EX_SHOW_VARIATION_CANCEL_WINDOW: i16 = 0x51;
/// The weapon fits into the augmentation window.
pub const EX_PUT_ITEM_RESULT_FOR_VARIATION_MAKE: i16 = 0x52;
pub const EX_PUT_INTENSIVE_RESULT_FOR_VARIATION_MAKE: i16 = 0x53;
/// The gemstones fit into the augmentation window.
pub const EX_PUT_COMMISSION_RESULT_FOR_VARIATION_MAKE: i16 = 0x54;
pub const EX_VARIATION_RESULT: i16 = 0x55;
/// The weapon fits into the window that removes an augmentation.
pub const EX_PUT_ITEM_RESULT_FOR_VARIATION_CANCEL: i16 = 0x56;
pub const EX_VARIATION_CANCEL_RESULT: i16 = 0x57;
pub const EX_SHOW_SLIDESHOW_KAMAEL: i16 = 0x5B;
