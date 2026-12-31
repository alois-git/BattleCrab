//! The numbers of the client packets. Each entry lists the connection states in which the
//! packet is accepted.

/// Extended client packets: `0xD0` + a little-endian `u16` sub-opcode
/// (`client_packets::ex_opcodes`).
pub const EX_PACKET: u8 = 0xD0;

/// States: CONNECTED.
pub const PROTOCOL_VERSION: u8 = 0x00;
/// States: IN_GAME.
pub const MOVE_TO_LOCATION: u8 = 0x01;
/// States: ENTERING.
pub const ENTER_WORLD: u8 = 0x03;
/// States: IN_GAME.
pub const ACTION: u8 = 0x04;
/// States: CONNECTED.
pub const AUTH_LOGIN: u8 = 0x08;
/// States: AUTHENTICATED, IN_GAME, DISABLED.
pub const LOGOUT: u8 = 0x09;
/// States: IN_GAME.
pub const ATTACK_REQUEST: u8 = 0x0A;
/// States: AUTHENTICATED.
pub const CHARACTER_CREATE: u8 = 0x0B;
/// States: AUTHENTICATED.
pub const CHARACTER_DELETE: u8 = 0x0C;
/// States: AUTHENTICATED.
pub const CHARACTER_SELECT: u8 = 0x0D;
/// States: AUTHENTICATED.
pub const NEW_CHARACTER: u8 = 0x0E;
/// States: IN_GAME.
pub const REQUEST_ITEM_LIST: u8 = 0x0F;
/// States: IN_GAME.
pub const REQUEST_UN_EQUIP_ITEM: u8 = 0x11;
/// States: IN_GAME.
pub const REQUEST_DROP_ITEM: u8 = 0x12;
/// States: IN_GAME.
pub const USE_ITEM: u8 = 0x14;
/// States: IN_GAME.
pub const TRADE_REQUEST: u8 = 0x15;
/// States: IN_GAME.
pub const ADD_TRADE_ITEM: u8 = 0x16;
/// States: IN_GAME.
pub const TRADE_DONE: u8 = 0x17;
/// States: IN_GAME.
pub const REQUEST_SOCIAL_ACTION: u8 = 0x1B;
/// States: IN_GAME.
pub const CHANGE_MOVE_TYPE2: u8 = 0x1C;
/// States: IN_GAME.
pub const CHANGE_WAIT_TYPE2: u8 = 0x1D;
/// States: IN_GAME.
pub const REQUEST_SELL_ITEM: u8 = 0x1E;
/// States: IN_GAME.
pub const REQUEST_BUY_ITEM: u8 = 0x1F;
/// A click on a link with `action="link <path>"`. States: IN_GAME.
pub const REQUEST_LINK_HTML: u8 = 0x20;
/// States: IN_GAME, DISABLED.
pub const REQUEST_BYPASS_TO_SERVER: u8 = 0x21;
/// Sends a text to the community board. The body is one int and six strings. States:
/// IN_GAME.
pub const REQUEST_B_B_SWRITE: u8 = 0x22;
/// Invites a player to the clan. States: IN_GAME.
pub const REQUEST_JOIN_PLEDGE: u8 = 0x24;
/// States: IN_GAME.
pub const REQUEST_ANSWER_JOIN_PLEDGE: u8 = 0x25;
/// States: IN_GAME.
pub const REQUEST_WITHDRAWAL_PLEDGE: u8 = 0x26;
/// States: IN_GAME.
pub const REQUEST_OUST_PLEDGE_MEMBER: u8 = 0x27;
/// States: IN_GAME.
pub const REQUEST_JOIN_PARTY: u8 = 0x29;
/// States: IN_GAME.
pub const REQUEST_ANSWER_JOIN_PARTY: u8 = 0x2A;
/// States: IN_GAME.
pub const REQUEST_WITH_DRAWAL_PARTY: u8 = 0x2B;
/// States: IN_GAME.
pub const REQUEST_OUST_PARTY_MEMBER: u8 = 0x2C;
/// States: IN_GAME.
pub const REQUEST_MAGIC_SKILL_USE: u8 = 0x2F;
/// States: IN_GAME.
pub const APPEARING: u8 = 0x30;
/// States: IN_GAME.
pub const SEND_WARE_HOUSE_DEPOSIT_LIST: u8 = 0x31;
/// States: IN_GAME.
pub const SEND_WARE_HOUSE_WITH_DRAW_LIST: u8 = 0x32;
/// States: IN_GAME.
pub const REQUEST_SHORT_CUT_REG: u8 = 0x33;
/// States: IN_GAME.
pub const REQUEST_SHORT_CUT_DEL: u8 = 0x35;
/// The character ran into something and stopped. States: IN_GAME.
pub const CANNOT_MOVE_ANYMORE: u8 = 0x36;
/// States: IN_GAME.
pub const REQUEST_TARGET_CANCELD: u8 = 0x37;
/// States: IN_GAME.
pub const SAY2: u8 = 0x38;
/// Asks for the members of the clan. It has no content. States: IN_GAME.
pub const REQUEST_PLEDGE_MEMBER_LIST: u8 = 0x3C;
/// States: IN_GAME.
pub const REQUEST_SKILL_LIST: u8 = 0x3F;
/// States: IN_GAME.
pub const MOVE_WITH_DELTA: u8 = 0x41;
/// Boards a boat. States: IN_GAME.
pub const REQUEST_GET_ON_VEHICLE: u8 = 0x42;
/// States: IN_GAME.
pub const REQUEST_GET_OFF_VEHICLE: u8 = 0x43;
/// States: IN_GAME.
pub const ANSWER_TRADE_REQUEST: u8 = 0x44;
/// States: IN_GAME.
pub const REQUEST_ACTION_USE: u8 = 0x45;
/// States: IN_GAME, DISABLED.
pub const REQUEST_RESTART: u8 = 0x46;
/// States: IN_GAME.
pub const REQUEST_SIEGE_INFO: u8 = 0x47;
/// States: IN_GAME.
pub const VALIDATE_POSITION: u8 = 0x48;
/// The player starts to turn with the keyboard. States: IN_GAME.
pub const START_ROTATING: u8 = 0x4A;
/// The character stopped turning with the keyboard. Has the angle and an unknown number.
/// States: IN_GAME.
pub const FINISH_ROTATING: u8 = 0x4B;
/// States: IN_GAME.
pub const REQUEST_START_PLEDGE_WAR: u8 = 0x4D;
/// States: IN_GAME.
pub const REQUEST_REPLY_START_PLEDGE_WAR: u8 = 0x4E;
/// States: IN_GAME.
pub const REQUEST_STOP_PLEDGE_WAR: u8 = 0x4F;
/// States: IN_GAME.
pub const REQUEST_REPLY_STOP_PLEDGE_WAR: u8 = 0x50;
/// States: IN_GAME.
pub const REQUEST_SURRENDER_PLEDGE_WAR: u8 = 0x51;
/// States: IN_GAME.
pub const REQUEST_REPLY_SURRENDER_PLEDGE_WAR: u8 = 0x52;
/// States: IN_GAME.
pub const REQUEST_SET_PLEDGE_CREST: u8 = 0x53;
/// Gives a player a title. States: IN_GAME.
pub const REQUEST_GIVE_NICK_NAME: u8 = 0x55;
/// Opens the community board. The int in it is not used. States: IN_GAME.
pub const REQUEST_SHOW_BOARD: u8 = 0x57;
/// Enchants an item. States: IN_GAME.
pub const REQUEST_ENCHANT_ITEM: u8 = 0x58;
/// States: IN_GAME.
pub const REQUEST_DESTROY_ITEM: u8 = 0x59;
/// A GM command, typed with `//`. States: IN_GAME.
pub const SEND_BYPASS_BUILD_CMD: u8 = 0x5B;
/// Walks around on the deck of a boat. States: IN_GAME.
pub const REQUEST_MOVE_TO_LOCATION_IN_VEHICLE: u8 = 0x5C;
/// The character stopped while walking on a boat. States: IN_GAME.
pub const CANNOT_MOVE_ANYMORE_IN_VEHICLE: u8 = 0x5D;
/// States: IN_GAME.
pub const REQUEST_FRIEND_INVITE: u8 = 0x5E;
/// States: IN_GAME.
pub const REQUEST_ANSWER_FRIEND_INVITE: u8 = 0x5F;
/// States: IN_GAME.
pub const REQUEST_FRIEND_LIST: u8 = 0x60;
/// States: IN_GAME.
pub const REQUEST_FRIEND_DEL: u8 = 0x61;
/// States: AUTHENTICATED.
pub const CHARACTER_RESTORE: u8 = 0x62;
/// The quest window was opened. The server answers with `QuestList`. States: IN_GAME.
pub const REQUEST_QUEST_LIST: u8 = 0x63;
/// States: IN_GAME.
pub const REQUEST_QUEST_ABORT: u8 = 0x64;
/// States: IN_GAME.
pub const REQUEST_PLEDGE_INFO: u8 = 0x66;
/// States: IN_GAME.
pub const REQUEST_PLEDGE_EXTENDED_INFO: u8 = 0x67;
/// States: AUTHENTICATED, IN_GAME.
pub const REQUEST_PLEDGE_CREST: u8 = 0x68;
/// Accepted but does nothing. States: IN_GAME.
pub const REQUEST_SURRENDER_PERSONALLY: u8 = 0x69;
/// States: IN_GAME.
pub const REQUEST_ACQUIRE_SKILL_INFO: u8 = 0x6B;
/// States: IN_GAME.
pub const REQUEST_ACQUIRE_SKILL: u8 = 0x6C;
/// States: IN_GAME.
pub const REQUEST_RESTART_POINT: u8 = 0x6D;
/// A GM looks at a player: the name and what to show (1 status, 2 clan, 3 skills, 4 quests,
/// 5 inventory, 6 warehouse). States: IN_GAME.
pub const REQUEST_G_M_COMMAND: u8 = 0x6E;
/// Opens the list of party rooms and adds the player to those who are looking for a party.
/// States: IN_GAME.
pub const REQUEST_PARTY_MATCH_CONFIG: u8 = 0x6F;
/// Creates a party room or changes the player's own one. States: IN_GAME.
pub const REQUEST_PARTY_MATCH_LIST: u8 = 0x70;
/// Joins a party room. States: IN_GAME.
pub const REQUEST_PARTY_MATCH_DETAIL: u8 = 0x71;
/// States: IN_GAME.
pub const REQUEST_CRYSTALLIZE_ITEM: u8 = 0x72;
/// States: IN_GAME.
pub const REQUEST_PRIVATE_STORE_MANAGE_SELL: u8 = 0x73;
/// States: IN_GAME.
pub const SET_PRIVATE_STORE_LIST_SELL: u8 = 0x74;
/// States: IN_GAME.
pub const REQUEST_PRIVATE_STORE_QUIT_SELL: u8 = 0x76;
/// States: IN_GAME.
pub const SET_PRIVATE_STORE_MSG_SELL: u8 = 0x77;
/// States: IN_GAME.
pub const REQUEST_PRIVATE_STORE_BUY: u8 = 0x79;
/// A click on a link in the tutorial window. States: IN_GAME.
pub const REQUEST_TUTORIAL_LINK_HTML: u8 = 0x7B;
/// States: IN_GAME.
pub const REQUEST_TUTORIAL_PASS_CMD_TO_SERVER: u8 = 0x7C;
/// States: IN_GAME.
pub const REQUEST_TUTORIAL_QUESTION_MARK: u8 = 0x7D;
/// States: IN_GAME.
pub const REQUEST_TUTORIAL_CLIENT_EVENT: u8 = 0x7E;
/// Sends a petition to the GMs: its text and type (1 to 9). States: IN_GAME.
pub const REQUEST_PETITION: u8 = 0x7F;
/// Cancels the petition. States: IN_GAME.
pub const REQUEST_PETITION_CANCEL: u8 = 0x80;
/// The command `/gmlist`. It has no content. States: IN_GAME.
pub const REQUEST_GM_LIST: u8 = 0x81;
/// States: IN_GAME.
pub const REQUEST_JOIN_ALLY: u8 = 0x82;
/// States: IN_GAME.
pub const REQUEST_ANSWER_JOIN_ALLY: u8 = 0x83;
/// States: IN_GAME.
pub const ALLY_LEAVE: u8 = 0x84;
/// States: IN_GAME.
pub const ALLY_DISMISS: u8 = 0x85;
/// States: IN_GAME.
pub const REQUEST_DISMISS_ALLY: u8 = 0x86;
/// States: IN_GAME.
pub const REQUEST_SET_ALLY_CREST: u8 = 0x87;
/// States: IN_GAME.
pub const REQUEST_ALLY_CREST: u8 = 0x88;
/// States: IN_GAME.
pub const REQUEST_CHANGE_PET_NAME: u8 = 0x89;
/// Uses an item of the pet. States: IN_GAME.
pub const REQUEST_PET_USE_ITEM: u8 = 0x8A;
/// Gives an item to the pet. States: IN_GAME.
pub const REQUEST_GIVE_ITEM_TO_PET: u8 = 0x8B;
/// Takes an item from the pet. States: IN_GAME.
pub const REQUEST_GET_ITEM_FROM_PET: u8 = 0x8C;
/// States: IN_GAME.
pub const REQUEST_ALLY_INFO: u8 = 0x8E;
/// Orders the pet to pick up an item. States: IN_GAME.
pub const REQUEST_PET_GET_ITEM: u8 = 0x8F;
/// States: IN_GAME.
pub const REQUEST_PRIVATE_STORE_MANAGE_BUY: u8 = 0x90;
/// States: IN_GAME.
pub const SET_PRIVATE_STORE_LIST_BUY: u8 = 0x91;
/// States: IN_GAME.
pub const REQUEST_PRIVATE_STORE_QUIT_BUY: u8 = 0x93;
/// States: IN_GAME.
pub const SET_PRIVATE_STORE_MSG_BUY: u8 = 0x94;
/// States: IN_GAME.
pub const REQUEST_PRIVATE_STORE_SELL: u8 = 0x96;
/// States: IN_GAME.
pub const REQUEST_SKILL_COOL_TIME: u8 = 0x9D;
/// States: IN_GAME.
pub const REQUEST_PACKAGE_SENDABLE_ITEM_LIST: u8 = 0x9E;
/// Sends items to another character of the account. States: IN_GAME.
pub const REQUEST_PACKAGE_SEND: u8 = 0x9F;
/// Blocks or unblocks a player. States: IN_GAME.
pub const REQUEST_BLOCK: u8 = 0xA0;
/// Asks for the clans that attack a castle. States: IN_GAME.
pub const REQUEST_SIEGE_ATTACKER_LIST: u8 = 0xA2;
/// Asks for the clans that defend a castle. States: IN_GAME.
pub const REQUEST_SIEGE_DEFENDER_LIST: u8 = 0xA3;
/// A clan leader joins or leaves a siege. States: IN_GAME.
pub const REQUEST_JOIN_SIEGE: u8 = 0xA4;
/// The owner of a castle accepts or refuses a clan as a defender. States: IN_GAME.
pub const REQUEST_CONFIRM_SIEGE_WAITING_LIST: u8 = 0xA5;
/// The owner of a castle chooses the hour of the siege. States: IN_GAME.
pub const REQUEST_SET_CASTLE_SIEGE_TIME: u8 = 0xA6;
/// Buys or exchanges something in a multisell window. States: IN_GAME.
pub const MULTI_SELL_CHOOSE: u8 = 0xA7;
/// States: IN_GAME, DISABLED.
pub const NET_PING: u8 = 0xA8;
/// A command such as `/unstuck` or `/loc`, as a number. States: IN_GAME.
pub const BYPASS_USER_CMD: u8 = 0xAA;
/// Stops watching the chat of a player (`//snoop`). States: IN_GAME.
pub const SNOOP_QUIT: u8 = 0xAB;
/// Opens the recipe book: 0 for the dwarven recipes, otherwise the common ones. States:
/// IN_GAME.
pub const REQUEST_RECIPE_BOOK_OPEN: u8 = 0xAC;
/// States: IN_GAME.
pub const REQUEST_RECIPE_BOOK_DESTROY: u8 = 0xAD;
/// States: IN_GAME.
pub const REQUEST_RECIPE_ITEM_MAKE_INFO: u8 = 0xAE;
/// States: IN_GAME.
pub const REQUEST_RECIPE_ITEM_MAKE_SELF: u8 = 0xAF;
/// States: IN_GAME.
pub const REQUEST_RECIPE_SHOP_MESSAGE_SET: u8 = 0xB1;
/// States: IN_GAME.
pub const REQUEST_RECIPE_SHOP_LIST_SET: u8 = 0xB2;
/// States: IN_GAME.
pub const REQUEST_RECIPE_SHOP_MANAGE_QUIT: u8 = 0xB3;
/// States: IN_GAME.
pub const REQUEST_RECIPE_SHOP_MAKE_INFO: u8 = 0xB5;
/// States: IN_GAME.
pub const REQUEST_RECIPE_SHOP_MAKE_ITEM: u8 = 0xB6;
/// The back button in the window of a manufacture store. It has no content. States:
/// IN_GAME.
pub const REQUEST_RECIPE_SHOP_MANAGE_PREV: u8 = 0xB7;
/// Stops watching from a Broadcasting Tower. States: IN_GAME.
pub const OBSERVER_RETURN: u8 = 0xB8;
/// States: IN_GAME.
pub const REQUEST_EVALUATE: u8 = 0xB9;
/// States: IN_GAME.
pub const REQUEST_HENNA_ITEM_LIST: u8 = 0xBA;
/// States: IN_GAME.
pub const REQUEST_HENNA_ITEM_INFO: u8 = 0xBB;
/// States: IN_GAME.
pub const REQUEST_HENNA_EQUIP: u8 = 0xBC;
/// States: IN_GAME.
pub const REQUEST_HENNA_REMOVE_LIST: u8 = 0xBD;
/// States: IN_GAME.
pub const REQUEST_HENNA_ITEM_REMOVE_INFO: u8 = 0xBE;
/// States: IN_GAME.
pub const REQUEST_HENNA_REMOVE: u8 = 0xBF;
/// States: IN_GAME.
pub const REQUEST_PLEDGE_POWER: u8 = 0xC0;
/// States: IN_GAME.
pub const REQUEST_MAKE_MACRO: u8 = 0xC1;
/// States: IN_GAME.
pub const REQUEST_DELETE_MACRO: u8 = 0xC2;
/// Accepted but does nothing. States: IN_GAME.
pub const REQUEST_BUY_PROCURE: u8 = 0xC3;
/// Buys seeds from a manor manager. States: IN_GAME.
pub const REQUEST_BUY_SEED: u8 = 0xC4;
/// The answer to a `ConfirmDlg`. States: IN_GAME.
pub const DLG_ANSWER: u8 = 0xC5;
/// Tries on items in a shop. States: IN_GAME.
pub const REQUEST_PREVIEW_ITEM: u8 = 0xC6;
/// States: IN_GAME.
pub const REQUEST_S_S_Q_STATUS: u8 = 0xC7;
/// The player rates the help of a GM after a petition. States: IN_GAME.
pub const PETITION_VOTE: u8 = 0xC8;
/// States: IN_GAME, DISABLED.
pub const GAME_GUARD_REPLY: u8 = 0xCA;
/// States: IN_GAME.
pub const REQUEST_SEND_FRIEND_MSG: u8 = 0xCC;
/// Opens the map. It has no content. States: IN_GAME.
pub const REQUEST_SHOW_MINI_MAP: u8 = 0xCD;
/// States: IN_GAME.
pub const REQUEST_RECORD_INFO: u8 = 0xCF;
