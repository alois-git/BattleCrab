//! Extended (`0xD0`) client sub-opcodes — L2J Mobius **CT_0_Interlude**
//! `ExClientPackets` (protocol 746), names exactly as in Java.

/// `RequestOustFromPartyRoom` (G30) — the room leader kicks a member.
/// States: IN_GAME.
pub const REQUEST_OUST_FROM_PARTY_ROOM: u16 = 0x01;
/// `RequestDismissPartyRoom` (G30) — the room leader disbands the room.
/// States: IN_GAME.
pub const REQUEST_DISMISS_PARTY_ROOM: u16 = 0x02;
/// `RequestWithdrawPartyRoom` (G30) — leave the room you are in.
/// States: IN_GAME.
pub const REQUEST_WITHDRAW_PARTY_ROOM: u16 = 0x03;
/// `RequestChangePartyLeader`.
/// States: IN_GAME.
pub const REQUEST_CHANGE_PARTY_LEADER: u16 = 0x04;
/// `RequestAutoSoulShot`.
/// States: IN_GAME.
pub const REQUEST_AUTO_SOUL_SHOT: u16 = 0x05;
/// Skill enchanting (G19, PLAN_G19_SKILL_ENCHANT.md).
/// (Java `RequestExEnchantSkillInfo`.)
/// States: IN_GAME.
pub const REQUEST_EX_ENCHANT_SKILL_INFO: u16 = 0x06;
/// `RequestExEnchantSkill`.
/// States: IN_GAME.
pub const REQUEST_EX_ENCHANT_SKILL: u16 = 0x07;
/// `RequestManorList`.
/// States: IN_GAME.
pub const REQUEST_MANOR_LIST: u16 = 0x08;
/// `RequestProcureCropList` — a player sells crops to a Manor Manager.
/// States: IN_GAME.
pub const REQUEST_PROCURE_CROP_LIST: u16 = 0x09;
/// `RequestSetSeed` — the manor owner submits the next-period seed setup.
/// States: IN_GAME.
pub const REQUEST_SET_SEED: u16 = 0x0A;
/// `RequestSetCrop` — the manor owner submits the next-period crop setup.
/// States: IN_GAME.
pub const REQUEST_SET_CROP: u16 = 0x0B;
/// `RequestWriteHeroWords`.
/// States: IN_GAME.
pub const REQUEST_WRITE_HERO_WORDS: u16 = 0x0C;
/// Command channels (MPCC): invite / answer / oust a party, and the CC
/// window's party-roster query.
/// (Java `RequestExAskJoinMPCC`.)
/// States: IN_GAME.
pub const REQUEST_EX_ASK_JOIN_MPCC: u16 = 0x0D;
/// `RequestExAcceptJoinMPCC`.
/// States: IN_GAME.
pub const REQUEST_EX_ACCEPT_JOIN_MPCC: u16 = 0x0E;
/// `RequestExOustFromMPCC`.
/// States: IN_GAME.
pub const REQUEST_EX_OUST_FROM_MPCC: u16 = 0x0F;
/// `RequestExPledgeCrestLarge`.
/// States: IN_GAME.
pub const REQUEST_EX_PLEDGE_CREST_LARGE: u16 = 0x10;
/// `RequestExSetPledgeCrestLarge`.
/// States: IN_GAME.
pub const REQUEST_EX_SET_PLEDGE_CREST_LARGE: u16 = 0x11;
/// Olympiad observer mode: end / open list / refresh list.
/// (Java `RequestOlympiadObserverEnd`.)
/// States: IN_GAME.
pub const REQUEST_OLYMPIAD_OBSERVER_END: u16 = 0x12;
/// `RequestOlympiadMatchList`.
/// States: IN_GAME.
pub const REQUEST_OLYMPIAD_MATCH_LIST: u16 = 0x13;
/// `RequestAskJoinPartyRoom` (G30) — invite a player to your room by name.
/// States: IN_GAME.
pub const REQUEST_ASK_JOIN_PARTY_ROOM: u16 = 0x14;
/// `AnswerJoinPartyRoom` (G30) — accept/decline a room invitation.
/// States: IN_GAME.
pub const ANSWER_JOIN_PARTY_ROOM: u16 = 0x15;
/// `RequestListPartyMatchingWaitingRoom` (G30) — browse the players who are
/// advertising themselves as looking-for-party.
/// States: IN_GAME.
pub const REQUEST_LIST_PARTY_MATCHING_WAITING_ROOM: u16 = 0x16;
/// `RequestExitPartyMatchingWaitingRoom` (G30) — stop advertising yourself
/// as looking-for-party. No body.
/// States: IN_GAME.
pub const REQUEST_EXIT_PARTY_MATCHING_WAITING_ROOM: u16 = 0x17;
/// `RequestGetBossRecord`.
/// States: IN_GAME.
pub const REQUEST_GET_BOSS_RECORD: u16 = 0x18;
/// `RequestPledgeSetAcademyMaster` — pair/unpair an academy member with a
/// sponsor (G18.6).
/// States: IN_GAME.
pub const REQUEST_PLEDGE_SET_ACADEMY_MASTER: u16 = 0x19;
/// Clan entry (recruitment) queries the clan window fires on open.
/// `RequestPledgeRecruitInfo` (`clanId`) asks for a clan's recruitment
/// summary; the waiting/apply ones are empty-bodied status polls, and
/// `RequestPledgeRecruitBoardSearch` (`clanLevel`, `karma`, `type`,
/// `query:string`, `sort`, `descending`, `page`, `applicationType`) is the
/// recruit-board tab's filter search. The rest of the
/// `RequestPledgeRecruit*` family (board access/detail, waiting
/// list management, draft list) is the G18 `ClanEntryManager` port.
/// (Java `RequestPledgePowerGradeList`.)
/// States: IN_GAME.
pub const REQUEST_PLEDGE_POWER_GRADE_LIST: u16 = 0x1A;
/// `RequestPledgeMemberPowerInfo`.
/// States: IN_GAME.
pub const REQUEST_PLEDGE_MEMBER_POWER_INFO: u16 = 0x1B;
/// `RequestPledgeSetMemberPowerGrade`.
/// States: IN_GAME.
pub const REQUEST_PLEDGE_SET_MEMBER_POWER_GRADE: u16 = 0x1C;
/// `RequestPledgeMemberInfo`.
/// States: IN_GAME.
pub const REQUEST_PLEDGE_MEMBER_INFO: u16 = 0x1D;
/// `RequestPledgeWarList`.
/// States: IN_GAME.
pub const REQUEST_PLEDGE_WAR_LIST: u16 = 0x1E;
/// `RequestExFishRanking`.
/// States: IN_GAME.
pub const REQUEST_EX_FISH_RANKING: u16 = 0x1F;
/// `RequestPCCafeCouponUse`.
/// States: IN_GAME.
pub const REQUEST_PC_CAFE_COUPON_USE: u16 = 0x20;
/// `RequestCursedWeaponList` — the client's cursed-weapon window opening.
/// States: IN_GAME.
pub const REQUEST_CURSED_WEAPON_LIST: u16 = 0x22;
/// `RequestCursedWeaponLocation` — "where are they?" for that window.
/// States: IN_GAME.
pub const REQUEST_CURSED_WEAPON_LOCATION: u16 = 0x23;
/// `RequestPledgeReorganizeMember`.
/// States: IN_GAME.
pub const REQUEST_PLEDGE_REORGANIZE_MEMBER: u16 = 0x24;
/// `RequestExMPCCShowPartyMembersInfo`.
/// States: IN_GAME.
pub const REQUEST_EX_MPCC_SHOW_PARTY_MEMBERS_INFO: u16 = 0x26;
/// Duels (G20) — `RequestDuelStart` / `AnswerStart` / `Surrender`.
/// States: IN_GAME.
pub const REQUEST_DUEL_START: u16 = 0x27;
/// `RequestDuelAnswerStart`.
/// States: IN_GAME.
pub const REQUEST_DUEL_ANSWER_START: u16 = 0x28;
/// `RequestConfirmTargetItem` — the augment window's first slot.
/// States: IN_GAME.
pub const REQUEST_CONFIRM_TARGET_ITEM: u16 = 0x29;
/// `RequestConfirmRefinerItem` — augment: pick the life stone (`targetObjId`,
/// `refinerObjId`).
/// States: IN_GAME.
pub const REQUEST_CONFIRM_REFINER_ITEM: u16 = 0x2A;
/// `RequestConfirmGemStone` — the augment window's fee slot.
/// States: IN_GAME.
pub const REQUEST_CONFIRM_GEM_STONE: u16 = 0x2B;
/// `RequestRefine` — augment: apply (`targetObjId`, `mineralObjId`,
/// `feeObjId`, `feeCount:long`).
/// States: IN_GAME.
pub const REQUEST_REFINE: u16 = 0x2C;
/// `RequestConfirmCancelItem` — the augment *cancel* window's slot.
/// States: IN_GAME.
pub const REQUEST_CONFIRM_CANCEL_ITEM: u16 = 0x2D;
/// `RequestRefineCancel` — remove an augment (`targetObjId`).
/// States: IN_GAME.
pub const REQUEST_REFINE_CANCEL: u16 = 0x2E;
/// `RequestExMagicSkillUseGround` — a GROUND-target cast aimed at a world
/// position (G19, PLAN_G19_GROUND_CHANNELING.md).
/// States: IN_GAME.
pub const REQUEST_EX_MAGIC_SKILL_USE_GROUND: u16 = 0x2F;
/// `RequestDuelSurrender`.
/// States: IN_GAME.
pub const REQUEST_DUEL_SURRENDER: u16 = 0x30;
