//! `ServerPackets` opcodes — L2J Mobius **CT_0_Interlude** (protocol 746).
//!
//! Generated from Mobius's `ServerPackets` enum: one constant per enum entry,
//! named exactly as in Java so the two can be diffed. Base packets are the
//! single-byte `_id1` (`u8`); extended packets are written as [`EX`] followed
//! by their sub-opcode (`i16`). A packet with no constant here does not exist
//! in the Interlude client.

/// The extended-packet prefix: `0xFE` + a little-endian `i16` sub-opcode.
pub const EX: u8 = 0xFE;

/// `KeyPacket`.
pub const KEY_PACKET: u8 = 0x00;
/// `MoveToLocation`.
pub const CHAR_MOVE_TO_LOCATION: u8 = 0x01;
/// `NpcSay`.
pub const NPC_SAY: u8 = 0x02;
/// `CharInfo, FakePlayerInfo`.
pub const CHAR_INFO: u8 = 0x03;
/// `UserInfo`.
pub const USER_INFO: u8 = 0x04;
/// `Attack`.
pub const ATTACK: u8 = 0x05;
/// `Die`.
pub const DIE: u8 = 0x06;
/// `Revive`.
pub const REVIVE: u8 = 0x07;
/// Ground items: an item already lying in view (`SpawnItem`), a fresh drop with
/// the toss animation (`DropItem`), and the pickup animation (`GetItem`).
pub const SPAWN_ITEM: u8 = 0x0B;
/// `DropItem`.
pub const DROP_ITEM: u8 = 0x0C;
/// `GetItem`.
pub const GET_ITEM: u8 = 0x0D;
/// `StatusUpdate`.
pub const STATUS_UPDATE: u8 = 0x0E;
/// `NpcHtmlMessage`.
pub const NPC_HTML_MESSAGE: u8 = 0x0F;
/// `SellList`.
pub const SELL_LIST: u8 = 0x10;
/// `BuyList`.
pub const BUY_LIST: u8 = 0x11;
/// `DeleteObject`.
pub const DELETE_OBJECT: u8 = 0x12;
/// `CharSelectionInfo`.
pub const CHAR_SELECT_INFO: u8 = 0x13;
/// `LoginFail`.
pub const LOGIN_FAIL: u8 = 0x14;
/// `CharSelected`.
pub const CHAR_SELECTED: u8 = 0x15;
/// `AbstractNpcInfo`.
pub const NPC_INFO: u8 = 0x16;
/// `NewCharacterSuccess`.
pub const CHAR_TEMPLATES: u8 = 0x17;
/// `CharCreateOk`.
pub const CHAR_CREATE_OK: u8 = 0x19;
/// `CharCreateFail`.
pub const CHAR_CREATE_FAIL: u8 = 0x1A;
/// `ItemList`.
pub const ITEM_LIST: u8 = 0x1B;
/// `SunRise`.
pub const SUNRISE: u8 = 0x1C;
/// `SunSet`.
pub const SUNSET: u8 = 0x1D;
/// Player-to-player trade window.
/// (Java `TradeStart`.)
pub const TRADE_START: u8 = 0x1E;
/// `TradeOwnAdd`.
pub const TRADE_OWN_ADD: u8 = 0x20;
/// `TradeOtherAdd`.
pub const TRADE_OTHER_ADD: u8 = 0x21;
/// `TradeDone`.
pub const TRADE_DONE: u8 = 0x22;
/// `CharDeleteSuccess`.
pub const CHAR_DELETE_OK: u8 = 0x23;
/// `CharDeleteFail`.
pub const CHAR_DELETE_FAIL: u8 = 0x24;
/// `ActionFailed`.
pub const ACTION_FAIL: u8 = 0x25;
/// `ServerClose`.
pub const SERVER_CLOSE: u8 = 0x26;
/// `InventoryUpdate`.
pub const INVENTORY_UPDATE: u8 = 0x27;
/// `TeleportToLocation`.
pub const TELEPORT_TO_LOCATION: u8 = 0x28;
/// `TargetSelected`.
pub const TARGET_SELECTED: u8 = 0x29;
/// `TargetUnselected`.
pub const TARGET_UNSELECTED: u8 = 0x2A;
/// `AutoAttackStart`.
pub const AUTO_ATTACK_START: u8 = 0x2B;
/// `AutoAttackStop`.
pub const AUTO_ATTACK_STOP: u8 = 0x2C;
/// `SocialAction`.
pub const SOCIAL_ACTION: u8 = 0x2D;
/// `ChangeMoveType`.
pub const CHANGE_MOVE_TYPE: u8 = 0x2E;
/// `ChangeWaitType`.
pub const CHANGE_WAIT_TYPE: u8 = 0x2F;
/// `ManagePledgePower`.
pub const MANAGE_PLEDGE_POWER: u8 = 0x30;
/// `AskJoinPledge`.
pub const ASK_JOIN_PLEDGE: u8 = 0x32;
/// `JoinPledge`.
pub const JOIN_PLEDGE: u8 = 0x33;
/// `AskJoinParty`.
pub const ASK_JOIN_PARTY: u8 = 0x39;
/// `JoinParty`.
pub const JOIN_PARTY: u8 = 0x3A;
/// Personal/clan warehouse deposit + withdraw list windows.
/// (Java `WareHouseDepositList`.)
pub const WAREHOUSE_DEPOSIT_LIST: u8 = 0x41;
/// `SortedWareHouseWithdrawalList, WareHouseWithdrawalList`.
pub const WAREHOUSE_WITHDRAW_LIST: u8 = 0x42;
/// `ShortcutRegister`.
pub const SHORT_CUT_REGISTER: u8 = 0x44;
/// `ShortcutInit`.
pub const SHORT_CUT_INIT: u8 = 0x45;
/// `StopMove`.
pub const STOP_MOVE: u8 = 0x47;
/// `MagicSkillUse`.
pub const MAGIC_SKILL_USE: u8 = 0x48;
/// `MagicSkillCanceled`.
pub const MAGIC_SKILL_CANCELD: u8 = 0x49;
/// `CreatureSay`.
pub const CREATURE_SAY: u8 = 0x4A;
/// `EquipUpdate`.
pub const EQUIP_UPDATE: u8 = 0x4B;
/// `DoorInfo`.
pub const DOOR_INFO: u8 = 0x4C;
/// `DoorStatusUpdate`.
pub const DOOR_STATUS_UPDATE: u8 = 0x4D;
/// `PartySmallWindowAll`.
pub const PARTY_SMALL_WINDOW_ALL: u8 = 0x4E;
/// `PartySmallWindowAdd`.
pub const PARTY_SMALL_WINDOW_ADD: u8 = 0x4F;
/// `PartySmallWindowDeleteAll`.
pub const PARTY_SMALL_WINDOW_DELETE_ALL: u8 = 0x50;
/// `PartySmallWindowDelete`.
pub const PARTY_SMALL_WINDOW_DELETE: u8 = 0x51;
/// `PartySmallWindowUpdate`.
pub const PARTY_SMALL_WINDOW_UPDATE: u8 = 0x52;
/// `PledgeShowMemberListAll`.
pub const PLEDGE_SHOW_MEMBER_LIST_ALL: u8 = 0x53;
/// `PledgeShowMemberListUpdate`.
pub const PLEDGE_SHOW_MEMBER_LIST_UPDATE: u8 = 0x54;
/// `PledgeShowMemberListAdd`.
pub const PLEDGE_SHOW_MEMBER_LIST_ADD: u8 = 0x55;
/// `PledgeShowMemberListDelete`.
pub const PLEDGE_SHOW_MEMBER_LIST_DELETE: u8 = 0x56;
/// `SkillList`.
pub const SKILL_LIST: u8 = 0x58;
/// Vehicles / boats (G24.5).
/// (Java `VehicleInfo`.)
pub const VEHICLE_INFO: u8 = 0x59;
/// `VehicleDeparture`.
pub const VEHICLE_DEPARTURE: u8 = 0x5A;
/// `VehicleCheckLocation`.
pub const VEHICLE_CHECK_LOCATION: u8 = 0x5B;
/// `GetOnVehicle`.
pub const GET_ON_VEHICLE: u8 = 0x5C;
/// `GetOffVehicle`.
pub const GET_OFF_VEHICLE: u8 = 0x5D;
/// `SendTradeRequest`.
pub const SEND_TRADE_REQUEST: u8 = 0x5E;
/// `RestartResponse`.
pub const RESTART_RESPONSE: u8 = 0x5F;
/// `MoveToPawn`.
pub const MOVE_TO_PAWN: u8 = 0x60;
/// `ValidateLocation`.
pub const VALIDATE_LOCATION: u8 = 0x61;
/// `ServerPackets.START_ROTATING` — the first half of the `Bluff` spin.
/// (Java `StartRotation`.)
pub const BEGIN_ROTATION: u8 = 0x62;
/// `ServerPackets.FINISH_ROTATING` — the settle half of the `Bluff` spin.
/// (Java `StopRotation`.)
pub const STOP_ROTATION: u8 = 0x63;
/// `SystemMessage`.
pub const SYSTEM_MESSAGE: u8 = 0x64;
/// `StartPledgeWar`.
pub const START_PLEDGE_WAR: u8 = 0x65;
/// `StopPledgeWar`.
pub const STOP_PLEDGE_WAR: u8 = 0x67;
/// `SurrenderPledgeWar`.
pub const SURRENDER_PLEDGE_WAR: u8 = 0x69;
/// `PledgeCrest`.
pub const PLEDGE_CREST: u8 = 0x6C;
/// `SetupGauge`.
pub const SETUP_GAUGE: u8 = 0x6D;
/// `ShowBoard`.
pub const SHOW_BOARD: u8 = 0x6E;
/// `ChooseInventoryItem`.
pub const CHOOSE_INVENTORY_ITEM: u8 = 0x6F;
/// `MoveToLocationInVehicle`.
pub const MOVE_TO_LOCATION_IN_VEHICLE: u8 = 0x71;
/// `StopMoveInVehicle`.
pub const STOP_MOVE_IN_VEHICLE: u8 = 0x72;
/// `ValidateLocationInVehicle`.
pub const VALIDATE_LOCATION_IN_VEHICLE: u8 = 0x73;
/// `TradeUpdate`.
pub const TRADE_UPDATE: u8 = 0x74;
/// No packet class in CT_0 (registered, never sent/handled).
pub const TRADE_PRESS_OWN_OK: u8 = 0x75;
/// `MagicSkillLaunched`.
pub const MAGIC_SKILL_LAUNCHED: u8 = 0x76;
/// `TradeOtherDone`.
pub const TRADE_PRESS_OTHER_OK: u8 = 0x7C;
/// `FriendAddRequest`.
pub const ASK_JOIN_FRIEND: u8 = 0x7D;
/// `LeaveWorld`.
pub const LEAVE_WORLD: u8 = 0x7E;
/// `AbnormalStatusUpdate`.
pub const ABNORMAL_STATUS_UPDATE: u8 = 0x7F;
/// `QuestList`.
pub const QUEST_LIST: u8 = 0x80;
/// `EnchantResult`.
pub const ENCHANT_RESULT: u8 = 0x81;
/// `PledgeShowMemberListDeleteAll`.
pub const PLEDGE_SHOW_MEMBER_LIST_DELETE_ALL: u8 = 0x82;
/// `PledgeInfo`.
pub const PLEDGE_INFO: u8 = 0x83;
/// `Ride`.
pub const RIDE: u8 = 0x86;
/// `PledgeShowInfoUpdate`.
pub const PLEDGE_SHOW_INFO_UPDATE: u8 = 0x88;
/// `AcquireSkillList`.
pub const ACQUIRE_SKILL_LIST: u8 = 0x8A;
/// `AcquireSkillInfo`.
pub const ACQUIRE_SKILL_INFO: u8 = 0x8B;
/// `ServerObjectInfo`.
pub const SERVER_OBJECT_INFO: u8 = 0x8C;
/// `AcquireSkillDone`.
pub const ACQUIRE_SKILL_DONE: u8 = 0x8E;
/// `Snoop` (G31) — a mirrored chat line to a GM eavesdropping via `//snoop`.
/// `ServerPackets.NICK_NAME_CHANGED` — one creature's title changed; sent
/// to everyone who can see them so the name plate redraws.
/// `ServerPackets.SHOP_PREVIEW_INFO` — the try-on outfit, one item id per
/// paperdoll slot.
/// The `RequestGMCommand` answer packets (`ServerPackets.GM_VIEW_*`).
/// (Java `GMViewCharacterInfo`.)
pub const GM_VIEW_CHARACTER_INFO: u8 = 0x8F;
/// `GMViewPledgeInfo`.
pub const GM_VIEW_PLEDGE_INFO: u8 = 0x90;
/// `GMViewSkillInfo`.
pub const GM_VIEW_SKILL_INFO: u8 = 0x91;
/// `GmViewQuestInfo`.
pub const GM_VIEW_QUEST_LIST: u8 = 0x93;
/// `GMViewItemList`.
pub const GM_VIEW_ITEM_LIST: u8 = 0x94;
/// `GMViewWarehouseWithdrawList`.
pub const GM_VIEW_WAREHOUSE_WITHDRAW_LIST: u8 = 0x95;
/// `ListPartyWaiting` — the party-matching room browser (G30).
/// (Java `ListPartyWating`.)
pub const PARTY_MATCH_LIST: u8 = 0x96;
/// `PartyRoomInfo` — a matching room's settings panel (G30).
/// (Java `PartyMatchDetail`.)
pub const PARTY_MATCH_DETAIL: u8 = 0x97;
/// `PlaySound`.
pub const PLAY_SOUND: u8 = 0x98;
/// `StaticObjectInfo`.
pub const STATIC_OBJECT: u8 = 0x99;
/// Private store: the owner's manage window, a buyer's view, and the title
/// message shown above a store owner.
/// (Java `PrivateStoreManageListSell`.)
pub const PRIVATE_STORE_MANAGE_LIST_SELL: u8 = 0x9A;
/// `PrivateStoreListSell`.
pub const PRIVATE_STORE_LIST_SELL: u8 = 0x9B;
/// `PrivateStoreMsgSell`.
pub const PRIVATE_STORE_MSG_SELL: u8 = 0x9C;
/// `ShowMiniMap`.
pub const SHOW_MINI_MAP: u8 = 0x9D;
/// `TutorialShowHtml`.
pub const TUTORIAL_SHOW_HTML: u8 = 0xA0;
/// `TutorialShowQuestionMark`.
pub const TUTORIAL_SHOW_QUESTION_MARK: u8 = 0xA1;
/// `TutorialEnableClientEvent`.
pub const TUTORIAL_ENABLE_CLIENT_EVENT: u8 = 0xA2;
/// `TutorialCloseHtml`.
pub const TUTORIAL_CLOSE_HTML: u8 = 0xA3;
/// `MyTargetSelected`.
pub const MY_TARGET_SELECTED: u8 = 0xA6;
/// `PartyMemberPosition`.
pub const PARTY_MEMBER_POSITION: u8 = 0xA7;
/// `AskJoinAlly`.
pub const ASK_JOIN_ALLIANCE: u8 = 0xA8;
/// `AllyCrest`.
pub const ALLIANCE_CREST: u8 = 0xAE;
/// `PetStatusShow`.
pub const PET_STATUS_SHOW: u8 = 0xB0;
/// `PetSummonInfo` — what a summon's **owner** sees (others get `SummonInfo`).
/// (Java `PetInfo`.)
pub const PET_INFO: u8 = 0xB1;
/// `PetItemList`.
pub const PET_ITEM_LIST: u8 = 0xB2;
/// `PetInventoryUpdate`.
pub const PET_INVENTORY_UPDATE: u8 = 0xB3;
/// `AllianceInfo`.
pub const ALLIANCE_INFO: u8 = 0xB4;
/// `PetStatusUpdate`.
pub const PET_STATUS_UPDATE: u8 = 0xB5;
/// `PetDelete`.
pub const PET_DELETE: u8 = 0xB6;
/// `PrivateStoreManageListBuy`.
pub const PRIVATE_STORE_BUY_MANAGE_LIST: u8 = 0xB7;
/// `PrivateStoreListBuy`.
pub const PRIVATE_STORE_BUY_LIST: u8 = 0xB8;
/// `PrivateStoreMsgBuy`.
pub const PRIVATE_STORE_BUY_MSG: u8 = 0xB9;
/// `VehicleStarted`.
pub const VEHICLE_START: u8 = 0xC0;
/// `SkillCoolTime`.
pub const SKILL_COOL_TIME: u8 = 0xC1;
/// `PackageToList` — the account's other characters, the freight "send to" list.
pub const PACKAGE_TO_LIST: u8 = 0xC2;
/// `PackageSendableList` — the items that may be freighted to that character.
pub const PACKAGE_SENDABLE_LIST: u8 = 0xC3;
/// `Earthquake`.
pub const EARTHQUAKE: u8 = 0xC4;
/// `SpecialCamera`.
pub const SPECIAL_CAMERA: u8 = 0xC7;
/// `NormalCamera`.
pub const NORMAL_CAMERA: u8 = 0xC8;
/// Siege registration (`CASTLE_SIEGE_INFO`) — the register/roster window.
/// (Java `ExShowCastleInfo, SiegeInfo`.)
pub const SIEGE_INFO: u8 = 0xC9;
/// Siege attacker roster (`CASTLE_SIEGE_ATTACKER_LIST`).
/// (Java `SiegeAttackerList`.)
pub const SIEGE_ATTACKER_LIST: u8 = 0xCA;
/// Siege defender roster (`CASTLE_SIEGE_DEFENDER_LIST`).
/// (Java `SiegeDefenderList`.)
pub const SIEGE_DEFENDER_LIST: u8 = 0xCB;
/// `NicknameChanged`.
pub const NICK_NAME_CHANGED: u8 = 0xCC;
/// `PledgeStatusChanged`.
pub const PLEDGE_STATUS_CHANGED: u8 = 0xCD;
/// `RelationChanged`.
pub const RELATION_CHANGED: u8 = 0xCE;
/// `OnEventTrigger`.
pub const EVENT_TRIGGER: u8 = 0xCF;
/// `MultiSellList` — the multisell exchange window (one packet per 40-entry page).
pub const MULTI_SELL_LIST: u8 = 0xD0;
/// `SetSummonRemainTime` — drives the summon's remaining-lifetime bar.
pub const SET_SUMMON_REMAIN_TIME: u8 = 0xD1;
/// `NetPing`.
pub const NET_PING: u8 = 0xD3;
/// `Dice` — the party dice landing animation (`handlers/itemhandlers/RollingDice`).
pub const DICE: u8 = 0xD4;
/// `Snoop`.
pub const SNOOP: u8 = 0xD5;
/// `RecipeBookItemList`.
pub const RECIPE_BOOK_ITEM_LIST: u8 = 0xD6;
/// `RecipeItemMakeInfo`.
pub const RECIPE_ITEM_MAKE_INFO: u8 = 0xD7;
/// `RecipeShopManageList`.
pub const RECIPE_SHOP_MANAGE_LIST: u8 = 0xD8;
/// `RecipeShopSellList`.
pub const RECIPE_SHOP_SELL_LIST: u8 = 0xD9;
/// `RecipeShopItemInfo`.
pub const RECIPE_SHOP_ITEM_INFO: u8 = 0xDA;
/// `RecipeShopMsg`.
pub const RECIPE_SHOP_MSG: u8 = 0xDB;
/// `ShowCalculator`.
pub const SHOW_CALCULATOR: u8 = 0xDC;
/// `MonRaceInfo` — the Monster Race Track board/animation (G26.5).
pub const MON_RACE_INFO: u8 = 0xDD;
/// `ShowTownMap`.
pub const SHOW_TOWN_MAP: u8 = 0xDE;
/// `ObservationMode` — the client enters free-camera spectator mode at a point.
/// (Java `ObservationEnter`.)
pub const OBSERVATION_MODE: u8 = 0xDF;
/// `ObservationReturn` — and comes back out of it.
/// (Java `ObservationExit`.)
pub const OBSERVATION_RETURN: u8 = 0xE0;
/// `ChairSit`.
pub const CHAIR_SIT: u8 = 0xE1;
/// `HennaEquipList`.
pub const HENNA_EQUIP_LIST: u8 = 0xE2;
/// `HennaItemDrawInfo`.
pub const HENNA_ITEM_INFO: u8 = 0xE3;
/// `HennaInfo`.
pub const HENNA_INFO: u8 = 0xE4;
/// `HennaRemoveList`.
pub const HENNA_REMOVE_LIST: u8 = 0xE5;
/// `HennaItemRemoveInfo`.
pub const HENNA_ITEM_REMOVE_INFO: u8 = 0xE6;
/// `SendMacroList`.
pub const SEND_MACRO_LIST: u8 = 0xE7;
/// `BuyListSeed`.
pub const BUY_LIST_SEED: u8 = 0xE8;
/// `SellListProcure`.
pub const SELL_LIST_PROCURE: u8 = 0xE9;
/// `GMHennaInfo`.
pub const GM_VIEW_HENNA_INFO: u8 = 0xEA;
/// `RadarControl`.
pub const RADAR_CONTROL: u8 = 0xEB;
/// `ClientSetTime`.
pub const CLIENT_SET_TIME: u8 = 0xEC;
/// `ConfirmDlg`.
pub const CONFIRM_DLG: u8 = 0xED;
/// `PartySpelled`.
pub const PARTY_SPELLED: u8 = 0xEE;
/// `ShopPreviewList`.
pub const SHOP_PREVIEW_LIST: u8 = 0xEF;
/// `ShopPreviewInfo`.
pub const SHOP_PREVIEW_INFO: u8 = 0xF0;
/// `CameraMode`.
pub const CAMERA_MODE: u8 = 0xF1;
/// `ShowXMasSeal`.
pub const SHOW_XMAS_SEAL: u8 = 0xF2;
/// `EtcStatusUpdate`.
pub const ETC_STATUS_UPDATE: u8 = 0xF3;
/// `ShortBuffStatusUpdate`.
pub const SHORT_BUFF_STATUS_UPDATE: u8 = 0xF4;
/// `SSQStatus`.
pub const SSQ_STATUS: u8 = 0xF5;
/// `AgitDecoInfo, ExShowAgitInfo`.
pub const AGIT_DECO_INFO: u8 = 0xF7;
/// No packet class in CT_0 (registered, never sent/handled).
pub const SIGNS_SKY: u8 = 0xF8;
/// `GameGuardQuery`.
pub const GAME_GUARD_QUERY: u8 = 0xF9;
/// `FriendList, FriendListExtended, FriendPacket`.
pub const FRIEND_LIST: u8 = 0xFA;
/// `L2Friend`.
pub const L2_FRIEND: u8 = 0xFB;
/// `FriendStatusPacket`.
pub const FRIEND_STATUS: u8 = 0xFC;
/// `L2FriendSay`.
pub const FRIEND_RECV_MSG: u8 = 0xFD;
/// `ExRegenMax`.
pub const EX_REGEN_MAX: i16 = 0x01;
/// `ExColosseumFenceInfo`.
pub const EX_COLOSSEUM_FENCE_INFO: i16 = 0x09;
/// `ExPartyRoomMember` — the matching room's member list (G30).
pub const EX_PARTY_ROOM_MEMBER: i16 = 0x0E;
/// `ExClosePartyRoom` — close the matching-room window (G30).
pub const EX_CLOSE_PARTY_ROOM: i16 = 0x0F;
/// `ExManageMpccRoomMember` (shares Java's `EX_MANAGE_PARTY_ROOM_MEMBER` id).
/// (Java `ExManagePartyRoomMember`.)
pub const EX_MANAGE_PARTY_ROOM_MEMBER: i16 = 0x10;
/// `ExAutoSoulShot`.
pub const EX_AUTO_SOUL_SHOT: i16 = 0x12;
/// `ExFishingStart`.
pub const EX_FISHING_START: i16 = 0x13;
/// `ExFishingEnd`.
pub const EX_FISHING_END: i16 = 0x14;
/// `ExFishingStartCombat`.
pub const EX_FISHING_START_COMBAT: i16 = 0x15;
/// `ExFishingHpRegen`.
pub const EX_FISHING_HP_REGEN: i16 = 0x16;
/// `ExEnchantSkillList`.
pub const EX_ENCHANT_SKILL_LIST: i16 = 0x17;
/// `ExEnchantSkillInfo`.
pub const EX_ENCHANT_SKILL_INFO: i16 = 0x18;
/// `ExShowQuestInfo`.
pub const EX_QUEST_INFO: i16 = 0x19;
/// `ExShowQuestMark`.
pub const EX_SHOW_QUEST_MARK: i16 = 0x1A;
/// `ExSendManorList`.
pub const EX_SEND_MANOR_LIST: i16 = 0x1B;
/// `ExShowSeedInfo`.
pub const EX_SHOW_SEED_INFO: i16 = 0x1C;
/// `ExShowCropInfo`.
pub const EX_SHOW_CROP_INFO: i16 = 0x1D;
/// `ExShowManorDefaultInfo`.
pub const EX_SHOW_MANOR_DEFAULT_INFO: i16 = 0x1E;
/// `ExShowSeedSetting`.
pub const EX_SHOW_SEED_SETTING: i16 = 0x1F;
/// `ExShowCropSetting`.
pub const EX_SHOW_CROP_SETTING: i16 = 0x20;
/// `ExShowSellCropList`.
pub const EX_SHOW_SELL_CROP_LIST: i16 = 0x21;
/// `ExShowProcureCropDetail`.
pub const EX_SHOW_PROCURE_CROP_DETAIL: i16 = 0x22;
/// `ExHeroList`.
pub const EX_HERO_LIST: i16 = 0x23;
/// `ExServerPrimitive`.
pub const EX_SERVER_PRIMITIVE: i16 = 0x24;
/// `ExOpenMPCC`.
pub const EX_OPEN_MPCC: i16 = 0x25;
/// `ExCloseMPCC`.
pub const EX_CLOSE_MPCC: i16 = 0x26;
/// `ExAskJoinMPCC`.
pub const EX_ASK_JOIN_MPCC: i16 = 0x27;
/// `ExPledgeEmblem`.
pub const EX_PLEDGE_EMBLEM: i16 = 0x28;
/// `ExOlympiadUserInfo`.
pub const EX_OLYMPIAD_USER_INFO: i16 = 0x29;
/// `ExOlympiadSpelledInfo`.
pub const EX_OLYMPIAD_SPELLED_INFO: i16 = 0x2A;
/// `ExOlympiadMode`.
pub const EX_OLYMPIAD_MODE: i16 = 0x2B;
/// `ExOlympiadMatchEnd`.
pub const EX_OLYMPIAD_MATCH_END: i16 = 0x2C;
/// `ExMailArrived`.
pub const EX_MAIL_ARRIVED: i16 = 0x2D;
/// `ExStorageMaxCount`.
pub const EX_STORAGE_MAX_COUNT: i16 = 0x2E;
/// `ExMultiPartyCommandChannelInfo`.
pub const EX_MULTI_PARTY_COMMAND_CHANNEL_INFO: i16 = 0x30;
/// `ExPCCafePointInfo`.
pub const EX_PC_CAFE_POINT_INFO: i16 = 0x31;
/// `ExSetCompassZoneCode`.
pub const EX_SET_COMPASS_ZONE_CODE: i16 = 0x32;
/// `ExGetBossRecord`.
pub const EX_GET_BOSS_RECORD: i16 = 0x33;
/// `ExAskJoinPartyRoom` — matching-room invitation dialog (G30).
pub const EX_ASK_JOIN_PARTY_ROOM: i16 = 0x34;
/// `ExListPartyMatchingWaitingRoom` — the looking-for-party list (G30).
pub const EX_LIST_PARTY_MATCHING_WAITING_ROOM: i16 = 0x35;
/// `ExShowAdventurerGuideBook`.
pub const EX_SHOW_ADVENTURER_GUIDE_BOOK: i16 = 0x37;
/// `ExShowScreenMessage`.
pub const EX_SHOW_SCREEN_MESSAGE: i16 = 0x38;
/// `PledgeSkillList`.
pub const PLEDGE_SKILL_LIST: i16 = 0x39;
/// `PledgeSkillListAdd` — one newly-learned clan skill `(id, level)`.
pub const PLEDGE_SKILL_LIST_ADD: i16 = 0x3A;
/// `PledgePowerGradeList`.
pub const PLEDGE_POWER_GRADE_LIST: i16 = 0x3B;
/// `PledgeReceivePowerInfo`.
pub const PLEDGE_RECEIVE_POWER_INFO: i16 = 0x3C;
/// `PledgeReceiveMemberInfo`.
pub const PLEDGE_RECEIVE_MEMBER_INFO: i16 = 0x3D;
/// `PledgeReceiveWarList`.
pub const PLEDGE_RECEIVE_WAR_LIST: i16 = 0x3E;
/// `PledgeReceiveSubPledgeCreated`.
pub const PLEDGE_RECEIVE_SUB_PLEDGE_CREATED: i16 = 0x3F;
/// `ExRedSky`.
pub const EX_RED_SKY: i16 = 0x40;
/// `ShowPCCafeCouponShowUI`.
pub const SHOW_PC_CAFE_COUPON_SHOW_UI: i16 = 0x43;
/// `ExCaptureOrc`.
pub const EX_SEARCH_ORC: i16 = 0x44;
/// `ExCursedWeaponList` — the ids of every cursed weapon this server knows.
pub const EX_CURSED_WEAPON_LIST: i16 = 0x45;
/// `ExCursedWeaponLocation` — where the live ones currently are.
pub const EX_CURSED_WEAPON_LOCATION: i16 = 0x46;
/// `ExRestartClient`.
pub const EX_RESTART_CLIENT: i16 = 0x47;
/// `ExRequestHackShield`.
pub const EX_REQUEST_HACK_SHIELD: i16 = 0x48;
/// `ExUseSharedGroupItem`.
pub const EX_USE_SHARED_GROUP_ITEM: i16 = 0x49;
/// `ExMPCCShowPartyMemberInfo`.
pub const EX_MPCC_SHOW_PARTY_MEMBER_INFO: i16 = 0x4A;
/// Duel packets (G20) — `ExDuelAskStart`/`Ready`/`Start`/`End`/`UpdateUserInfo`.
pub const EX_DUEL_ASK_START: i16 = 0x4B;
/// `ExDuelReady`.
pub const EX_DUEL_READY: i16 = 0x4C;
/// `ExDuelStart`.
pub const EX_DUEL_START: i16 = 0x4D;
/// `ExDuelEnd`.
pub const EX_DUEL_END: i16 = 0x4E;
/// `ExDuelUpdateUserInfo`.
pub const EX_DUEL_UPDATE_USER_INFO: i16 = 0x4F;
/// `ExShowVariationMakeWindow`.
pub const EX_SHOW_VARIATION_MAKE_WINDOW: i16 = 0x50;
/// `ExShowVariationCancelWindow`.
pub const EX_SHOW_VARIATION_CANCEL_WINDOW: i16 = 0x51;
/// `ExPutItemResultForVariationMake` — the augment window's target-item echo.
pub const EX_PUT_ITEM_RESULT_FOR_VARIATION_MAKE: i16 = 0x52;
/// `ExPutIntensiveResultForVariationMake`.
pub const EX_PUT_INTENSIVE_RESULT_FOR_VARIATION_MAKE: i16 = 0x53;
/// `ExPutCommissionResultForVariationMake` — the gemstone-fee echo.
pub const EX_PUT_COMMISSION_RESULT_FOR_VARIATION_MAKE: i16 = 0x54;
/// `ExVariationResult`.
pub const EX_VARIATION_RESULT: i16 = 0x55;
/// `ExPutItemResultForVariationCancel` — the cancel window's item echo.
pub const EX_PUT_ITEM_RESULT_FOR_VARIATION_CANCEL: i16 = 0x56;
/// `ExVariationCancelResult`.
pub const EX_VARIATION_CANCEL_RESULT: i16 = 0x57;
/// `ExShowSlideshowKamael`.
pub const EX_SHOW_SLIDESHOW_KAMAEL: i16 = 0x5B;
