//! The numbers of the extended client packets. Such a packet starts with 0xD0, followed by
//! one of these.

/// The leader of a party room kicks a member. States: IN_GAME.
pub const REQUEST_OUST_FROM_PARTY_ROOM: u16 = 0x01;
/// The leader closes the party room. States: IN_GAME.
pub const REQUEST_DISMISS_PARTY_ROOM: u16 = 0x02;
/// Leaves the party room. States: IN_GAME.
pub const REQUEST_WITHDRAW_PARTY_ROOM: u16 = 0x03;
/// States: IN_GAME.
pub const REQUEST_CHANGE_PARTY_LEADER: u16 = 0x04;
/// States: IN_GAME.
pub const REQUEST_AUTO_SOUL_SHOT: u16 = 0x05;
/// Asks for the details of enchanting a skill. States: IN_GAME.
pub const REQUEST_EX_ENCHANT_SKILL_INFO: u16 = 0x06;
/// States: IN_GAME.
pub const REQUEST_EX_ENCHANT_SKILL: u16 = 0x07;
/// States: IN_GAME.
pub const REQUEST_MANOR_LIST: u16 = 0x08;
/// Sells crops to a manor manager. States: IN_GAME.
pub const REQUEST_PROCURE_CROP_LIST: u16 = 0x09;
/// Sets the seeds that the castle sells in the next period. States: IN_GAME.
pub const REQUEST_SET_SEED: u16 = 0x0A;
/// Sets the crops that the castle buys in the next period. States: IN_GAME.
pub const REQUEST_SET_CROP: u16 = 0x0B;
/// States: IN_GAME.
pub const REQUEST_WRITE_HERO_WORDS: u16 = 0x0C;
/// Invites a party to the command channel. States: IN_GAME.
pub const REQUEST_EX_ASK_JOIN_MPCC: u16 = 0x0D;
/// States: IN_GAME.
pub const REQUEST_EX_ACCEPT_JOIN_MPCC: u16 = 0x0E;
/// States: IN_GAME.
pub const REQUEST_EX_OUST_FROM_MPCC: u16 = 0x0F;
/// States: IN_GAME.
pub const REQUEST_EX_PLEDGE_CREST_LARGE: u16 = 0x10;
/// States: IN_GAME.
pub const REQUEST_EX_SET_PLEDGE_CREST_LARGE: u16 = 0x11;
/// Stops watching an Olympiad match. States: IN_GAME.
pub const REQUEST_OLYMPIAD_OBSERVER_END: u16 = 0x12;
/// States: IN_GAME.
pub const REQUEST_OLYMPIAD_MATCH_LIST: u16 = 0x13;
/// Invites a player to the party room by name. States: IN_GAME.
pub const REQUEST_ASK_JOIN_PARTY_ROOM: u16 = 0x14;
/// Accepts or declines an invitation to a party room. States: IN_GAME.
pub const ANSWER_JOIN_PARTY_ROOM: u16 = 0x15;
/// Asks for the list of players who are looking for a party. States: IN_GAME.
pub const REQUEST_LIST_PARTY_MATCHING_WAITING_ROOM: u16 = 0x16;
/// Leaves the list of players who are looking for a party. States: IN_GAME.
pub const REQUEST_EXIT_PARTY_MATCHING_WAITING_ROOM: u16 = 0x17;
/// States: IN_GAME.
pub const REQUEST_GET_BOSS_RECORD: u16 = 0x18;
/// Gives a member of the clan academy a sponsor, or takes the sponsor away. States:
/// IN_GAME.
pub const REQUEST_PLEDGE_SET_ACADEMY_MASTER: u16 = 0x19;
/// Asks for the ranks of the clan. States: IN_GAME.
pub const REQUEST_PLEDGE_POWER_GRADE_LIST: u16 = 0x1A;
/// States: IN_GAME.
pub const REQUEST_PLEDGE_MEMBER_POWER_INFO: u16 = 0x1B;
/// States: IN_GAME.
pub const REQUEST_PLEDGE_SET_MEMBER_POWER_GRADE: u16 = 0x1C;
/// States: IN_GAME.
pub const REQUEST_PLEDGE_MEMBER_INFO: u16 = 0x1D;
/// States: IN_GAME.
pub const REQUEST_PLEDGE_WAR_LIST: u16 = 0x1E;
/// States: IN_GAME.
pub const REQUEST_EX_FISH_RANKING: u16 = 0x1F;
/// States: IN_GAME.
pub const REQUEST_PC_CAFE_COUPON_USE: u16 = 0x20;
/// Asks which cursed weapons exist. States: IN_GAME.
pub const REQUEST_CURSED_WEAPON_LIST: u16 = 0x22;
/// Asks where the cursed weapons are. States: IN_GAME.
pub const REQUEST_CURSED_WEAPON_LOCATION: u16 = 0x23;
/// States: IN_GAME.
pub const REQUEST_PLEDGE_REORGANIZE_MEMBER: u16 = 0x24;
/// States: IN_GAME.
pub const REQUEST_EX_MPCC_SHOW_PARTY_MEMBERS_INFO: u16 = 0x26;
/// Challenges a player or a party to a duel. States: IN_GAME.
pub const REQUEST_DUEL_START: u16 = 0x27;
/// States: IN_GAME.
pub const REQUEST_DUEL_ANSWER_START: u16 = 0x28;
/// Puts the weapon into the augmentation window. States: IN_GAME.
pub const REQUEST_CONFIRM_TARGET_ITEM: u16 = 0x29;
/// Puts the life stone into the augmentation window. States: IN_GAME.
pub const REQUEST_CONFIRM_REFINER_ITEM: u16 = 0x2A;
/// Puts the gemstones, which are the fee, into the augmentation window. States: IN_GAME.
pub const REQUEST_CONFIRM_GEM_STONE: u16 = 0x2B;
/// Augments the weapon. States: IN_GAME.
pub const REQUEST_REFINE: u16 = 0x2C;
/// Puts a weapon into the window that removes an augmentation. States: IN_GAME.
pub const REQUEST_CONFIRM_CANCEL_ITEM: u16 = 0x2D;
/// Removes the augmentation of a weapon. States: IN_GAME.
pub const REQUEST_REFINE_CANCEL: u16 = 0x2E;
/// Uses a skill on a point on the ground. States: IN_GAME.
pub const REQUEST_EX_MAGIC_SKILL_USE_GROUND: u16 = 0x2F;
/// States: IN_GAME.
pub const REQUEST_DUEL_SURRENDER: u16 = 0x30;
