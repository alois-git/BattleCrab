//! `SystemMessage` packet, its parameter types, and the `SystemMessageId`
//! constants the handlers emit.

use commons::network::PacketWriter;

use super::opcodes;

pub mod sm_ids {
    //! Every CT_0 `SystemMessageId` (`@ClientString` id + name), generated from
    //! `L2J_Mobius_CT_0_Interlude/.../network/SystemMessageId.java`. The
    //! client owns the text; the id is all the server sends.
    #![allow(dead_code)]
    /// You have been disconnected from the server.
    pub const YOU_HAVE_BEEN_DISCONNECTED_FROM_THE_SERVER: i16 = 0;
    /// The server will be coming down in $s1 second(s). Please find a safe place to log out.
    pub const THE_SERVER_WILL_BE_COMING_DOWN_IN_S1_SECOND_S_PLEASE_FIND_A_SAFE_PLACE_TO_LOG_OUT:
        i16 = 1;
    /// $s1 does not exist.
    pub const S1_DOES_NOT_EXIST: i16 = 2;
    /// $s1 is not currently logged in.
    pub const S1_IS_NOT_CURRENTLY_LOGGED_IN: i16 = 3;
    /// You cannot ask yourself to apply to a clan.
    pub const YOU_CANNOT_ASK_YOURSELF_TO_APPLY_TO_A_CLAN: i16 = 4;
    /// $s1 already exists.
    pub const S1_ALREADY_EXISTS: i16 = 5;
    /// $s1 does not exist.
    pub const S1_DOES_NOT_EXIST_2: i16 = 6;
    /// You are already a member of $s1.
    pub const YOU_ARE_ALREADY_A_MEMBER_OF_S1: i16 = 7;
    /// You are working with another clan.
    pub const YOU_ARE_WORKING_WITH_ANOTHER_CLAN: i16 = 8;
    /// $s1 is not a clan leader.
    pub const S1_IS_NOT_A_CLAN_LEADER: i16 = 9;
    /// $s1 is working with another clan.
    pub const S1_IS_WORKING_WITH_ANOTHER_CLAN: i16 = 10;
    /// There are no applicants for this clan.
    pub const THERE_ARE_NO_APPLICANTS_FOR_THIS_CLAN: i16 = 11;
    /// Applicant information is incorrect.
    pub const APPLICANT_INFORMATION_IS_INCORRECT: i16 = 12;
    /// Unable to disperse: your clan has requested to participate in a castle siege.
    pub const UNABLE_TO_DISPERSE_YOUR_CLAN_HAS_REQUESTED_TO_PARTICIPATE_IN_A_CASTLE_SIEGE: i16 = 13;
    /// Unable to disperse: your clan owns one or more castles or hideouts.
    pub const UNABLE_TO_DISPERSE_YOUR_CLAN_OWNS_ONE_OR_MORE_CASTLES_OR_HIDEOUTS: i16 = 14;
    /// You are in siege.
    pub const YOU_ARE_IN_SIEGE: i16 = 15;
    /// You are not in siege.
    pub const YOU_ARE_NOT_IN_SIEGE: i16 = 16;
    /// The castle siege has begun.
    pub const THE_CASTLE_SIEGE_HAS_BEGUN: i16 = 17;
    /// The castle siege has ended.
    pub const THE_CASTLE_SIEGE_HAS_ENDED: i16 = 18;
    /// There is a new Lord of the castle!
    pub const THERE_IS_A_NEW_LORD_OF_THE_CASTLE: i16 = 19;
    /// The gate is being opened.
    pub const THE_GATE_IS_BEING_OPENED: i16 = 20;
    /// The gate is being destroyed.
    pub const THE_GATE_IS_BEING_DESTROYED: i16 = 21;
    /// Your target is out of range.
    pub const YOUR_TARGET_IS_OUT_OF_RANGE: i16 = 22;
    /// Not enough HP.
    pub const NOT_ENOUGH_HP: i16 = 23;
    /// Not enough MP.
    pub const NOT_ENOUGH_MP: i16 = 24;
    /// Rejuvenating HP.
    pub const REJUVENATING_HP: i16 = 25;
    /// Rejuvenating MP.
    pub const REJUVENATING_MP: i16 = 26;
    /// Your casting has been interrupted.
    pub const YOUR_CASTING_HAS_BEEN_INTERRUPTED: i16 = 27;
    /// You have obtained $s1 adena.
    pub const YOU_HAVE_OBTAINED_S1_ADENA: i16 = 28;
    /// You have obtained $s2 $s1.
    pub const YOU_HAVE_OBTAINED_S2_S1: i16 = 29;
    /// You have obtained $s1.
    pub const YOU_HAVE_OBTAINED_S1: i16 = 30;
    /// You cannot move while sitting.
    pub const YOU_CANNOT_MOVE_WHILE_SITTING: i16 = 31;
    /// You are unable to engage in combat. Please go to the nearest restart point.
    pub const YOU_ARE_UNABLE_TO_ENGAGE_IN_COMBAT_PLEASE_GO_TO_THE_NEAREST_RESTART_POINT: i16 = 32;
    /// You cannot move while casting.
    pub const YOU_CANNOT_MOVE_WHILE_CASTING: i16 = 33;
    /// Welcome to the World of Lineage II.
    pub const WELCOME_TO_THE_WORLD_OF_LINEAGE_II: i16 = 34;
    /// You hit for $s1 damage.
    pub const YOU_HIT_FOR_S1_DAMAGE: i16 = 35;
    /// $s1 hit you for $s2 damage.
    pub const S1_HIT_YOU_FOR_S2_DAMAGE: i16 = 36;
    /// $s1 hit you for $s2 damage.
    pub const S1_HIT_YOU_FOR_S2_DAMAGE_2: i16 = 37;
    /// The TGS2002 event begins!
    pub const THE_TGS2002_EVENT_BEGINS: i16 = 38;
    /// The TGS2002 event is over. Thank you very much.
    pub const THE_TGS2002_EVENT_IS_OVER_THANK_YOU_VERY_MUCH: i16 = 39;
    /// This is the TGS demo: the character will immediately be restored.
    pub const THIS_IS_THE_TGS_DEMO_THE_CHARACTER_WILL_IMMEDIATELY_BE_RESTORED: i16 = 40;
    /// You carefully nock an arrow...
    pub const YOU_CAREFULLY_NOCK_AN_ARROW: i16 = 41;
    /// You have avoided $s1's attack.
    pub const YOU_HAVE_AVOIDED_S1_S_ATTACK: i16 = 42;
    /// You have missed.
    pub const YOU_HAVE_MISSED: i16 = 43;
    /// Critical hit!
    pub const CRITICAL_HIT: i16 = 44;
    /// You have earned $s1 experience.
    pub const YOU_HAVE_EARNED_S1_EXPERIENCE: i16 = 45;
    /// You use $s1.
    pub const YOU_USE_S1: i16 = 46;
    /// You begin to use a(n) $s1.
    pub const YOU_BEGIN_TO_USE_A_N_S1: i16 = 47;
    /// $s1 is not available at this time: being prepared for reuse.
    pub const S1_IS_NOT_AVAILABLE_AT_THIS_TIME_BEING_PREPARED_FOR_REUSE: i16 = 48;
    /// You have equipped your $s1.
    pub const YOU_HAVE_EQUIPPED_YOUR_S1: i16 = 49;
    /// Your target cannot be found.
    pub const YOUR_TARGET_CANNOT_BE_FOUND: i16 = 50;
    /// You cannot use this on yourself.
    pub const YOU_CANNOT_USE_THIS_ON_YOURSELF: i16 = 51;
    /// You have earned $s1 adena.
    pub const YOU_HAVE_EARNED_S1_ADENA: i16 = 52;
    /// You have earned $s2 $s1(s).
    pub const YOU_HAVE_EARNED_S2_S1_S: i16 = 53;
    /// You have earned $s1.
    pub const YOU_HAVE_EARNED_S1: i16 = 54;
    /// You have failed to pick up $s1 adena.
    pub const YOU_HAVE_FAILED_TO_PICK_UP_S1_ADENA: i16 = 55;
    /// You have failed to pick up $s1.
    pub const YOU_HAVE_FAILED_TO_PICK_UP_S1: i16 = 56;
    /// You have failed to pick up $s2 $s1(s).
    pub const YOU_HAVE_FAILED_TO_PICK_UP_S2_S1_S: i16 = 57;
    /// You have failed to earn $s1 adena.
    pub const YOU_HAVE_FAILED_TO_EARN_S1_ADENA: i16 = 58;
    /// You have failed to earn $s1.
    pub const YOU_HAVE_FAILED_TO_EARN_S1: i16 = 59;
    /// You have failed to earn $s2 $s1(s).
    pub const YOU_HAVE_FAILED_TO_EARN_S2_S1_S: i16 = 60;
    /// Nothing happened.
    pub const NOTHING_HAPPENED: i16 = 61;
    /// Your $s1 has been successfully enchanted.
    pub const YOUR_S1_HAS_BEEN_SUCCESSFULLY_ENCHANTED: i16 = 62;
    /// Your +$S1 $S2 has been successfully enchanted.
    pub const YOUR_S1_S2_HAS_BEEN_SUCCESSFULLY_ENCHANTED: i16 = 63;
    /// The enchantment has failed! Your $s1 has been crystallized.
    pub const THE_ENCHANTMENT_HAS_FAILED_YOUR_S1_HAS_BEEN_CRYSTALLIZED: i16 = 64;
    /// The enchantment has failed! Your +$s1 $s2 has been crystallized.
    pub const THE_ENCHANTMENT_HAS_FAILED_YOUR_S1_S2_HAS_BEEN_CRYSTALLIZED: i16 = 65;
    /// $s1 has invited you to his/her party. Do you accept the invitation?
    pub const S1_HAS_INVITED_YOU_TO_HIS_HER_PARTY_DO_YOU_ACCEPT_THE_INVITATION: i16 = 66;
    /// $s1 has invited you to the join the clan, $s2. Do you wish to join?
    pub const S1_HAS_INVITED_YOU_TO_THE_JOIN_THE_CLAN_S2_DO_YOU_WISH_TO_JOIN: i16 = 67;
    /// Would you like to withdraw from the $s1 clan? If you leave, you will have to wait at least a day before joining another clan.
    pub const WOULD_YOU_LIKE_TO_WITHDRAW_FROM_THE_S1_CLAN_IF_YOU_LEAVE_YOU_WILL_HAVE_TO_WAIT_AT_LEAST_A_DAY_BEFORE_JOINING_ANOTHER_CLAN: i16 = 68;
    /// Would you like to dismiss $s1 from the clan? If you do so, you will have to wait at least a day before accepting a new member.
    pub const WOULD_YOU_LIKE_TO_DISMISS_S1_FROM_THE_CLAN_IF_YOU_DO_SO_YOU_WILL_HAVE_TO_WAIT_AT_LEAST_A_DAY_BEFORE_ACCEPTING_A_NEW_MEMBER: i16 = 69;
    /// Do you wish to disperse the clan, $s1?
    pub const DO_YOU_WISH_TO_DISPERSE_THE_CLAN_S1: i16 = 70;
    /// How many of your $s1(s) do you wish to discard?
    pub const HOW_MANY_OF_YOUR_S1_S_DO_YOU_WISH_TO_DISCARD: i16 = 71;
    /// How many of your $s1(s) do you wish to move?
    pub const HOW_MANY_OF_YOUR_S1_S_DO_YOU_WISH_TO_MOVE: i16 = 72;
    /// How many of your $s1(s) do you wish to destroy?
    pub const HOW_MANY_OF_YOUR_S1_S_DO_YOU_WISH_TO_DESTROY: i16 = 73;
    /// Do you wish to destroy your $s1?
    pub const DO_YOU_WISH_TO_DESTROY_YOUR_S1: i16 = 74;
    /// ID does not exist.
    pub const ID_DOES_NOT_EXIST: i16 = 75;
    /// Incorrect password.
    pub const INCORRECT_PASSWORD: i16 = 76;
    /// You cannot create another character. Please delete the existing character and try again.
    pub const YOU_CANNOT_CREATE_ANOTHER_CHARACTER_PLEASE_DELETE_THE_EXISTING_CHARACTER_AND_TRY_AGAIN: i16 = 77;
    /// Do you wish to delete $s1?
    pub const DO_YOU_WISH_TO_DELETE_S1: i16 = 78;
    /// This name already exists.
    pub const THIS_NAME_ALREADY_EXISTS: i16 = 79;
    /// Your title cannot exceed 16 characters in length. Please try again.
    pub const YOUR_TITLE_CANNOT_EXCEED_16_CHARACTERS_IN_LENGTH_PLEASE_TRY_AGAIN: i16 = 80;
    /// Please select your race.
    pub const PLEASE_SELECT_YOUR_RACE: i16 = 81;
    /// Please select your occupation.
    pub const PLEASE_SELECT_YOUR_OCCUPATION: i16 = 82;
    /// Please select your gender.
    pub const PLEASE_SELECT_YOUR_GENDER: i16 = 83;
    /// You may not attack in a peaceful zone.
    pub const YOU_MAY_NOT_ATTACK_IN_A_PEACEFUL_ZONE: i16 = 84;
    /// You may not attack this target in a peaceful zone.
    pub const YOU_MAY_NOT_ATTACK_THIS_TARGET_IN_A_PEACEFUL_ZONE: i16 = 85;
    /// Please enter your ID.
    pub const PLEASE_ENTER_YOUR_ID: i16 = 86;
    /// Please enter your password.
    pub const PLEASE_ENTER_YOUR_PASSWORD: i16 = 87;
    /// Your protocol version is different, please restart your client and run a full check.
    pub const YOUR_PROTOCOL_VERSION_IS_DIFFERENT_PLEASE_RESTART_YOUR_CLIENT_AND_RUN_A_FULL_CHECK:
        i16 = 88;
    /// Your protocol version is different, please continue.
    pub const YOUR_PROTOCOL_VERSION_IS_DIFFERENT_PLEASE_CONTINUE: i16 = 89;
    /// You are unable to connect to the server.
    pub const YOU_ARE_UNABLE_TO_CONNECT_TO_THE_SERVER: i16 = 90;
    /// Please select your hairstyle.
    pub const PLEASE_SELECT_YOUR_HAIRSTYLE: i16 = 91;
    /// $s1 has worn off.
    pub const S1_HAS_WORN_OFF: i16 = 92;
    /// You do not have enough SP for this.
    pub const YOU_DO_NOT_HAVE_ENOUGH_SP_FOR_THIS: i16 = 93;
    /// 2003 - 2007 Copyright NCsoft Corporation. All Rights Reserved.
    pub const TWO_THOUSAND_THREE_2007_COPYRIGHT_NCSOFT_CORPORATION_ALL_RIGHTS_RESERVED: i16 = 94;
    /// You have earned $s1 experience and $s2 SP.
    pub const YOU_HAVE_EARNED_S1_EXPERIENCE_AND_S2_SP: i16 = 95;
    /// Your level has increased!
    pub const YOUR_LEVEL_HAS_INCREASED: i16 = 96;
    /// This item cannot be moved.
    pub const THIS_ITEM_CANNOT_BE_MOVED: i16 = 97;
    /// This item cannot be discarded.
    pub const THIS_ITEM_CANNOT_BE_DISCARDED: i16 = 98;
    /// This item cannot be traded or sold.
    pub const THIS_ITEM_CANNOT_BE_TRADED_OR_SOLD: i16 = 99;
    /// $s1 has requested a trade. Do you wish to continue?
    pub const S1_HAS_REQUESTED_A_TRADE_DO_YOU_WISH_TO_CONTINUE: i16 = 100;
    /// You cannot exit while in combat.
    pub const YOU_CANNOT_EXIT_WHILE_IN_COMBAT: i16 = 101;
    /// You cannot restart while in combat.
    pub const YOU_CANNOT_RESTART_WHILE_IN_COMBAT: i16 = 102;
    /// This ID is currently logged in.
    pub const THIS_ID_IS_CURRENTLY_LOGGED_IN: i16 = 103;
    /// You may not equip items while casting or performing a skill.
    pub const YOU_MAY_NOT_EQUIP_ITEMS_WHILE_CASTING_OR_PERFORMING_A_SKILL: i16 = 104;
    /// You have invited $s1 to your party.
    pub const YOU_HAVE_INVITED_S1_TO_YOUR_PARTY: i16 = 105;
    /// You have joined $s1's party.
    pub const YOU_HAVE_JOINED_S1_S_PARTY: i16 = 106;
    /// $s1 has joined the party.
    pub const S1_HAS_JOINED_THE_PARTY: i16 = 107;
    /// $s1 has left the party.
    pub const S1_HAS_LEFT_THE_PARTY: i16 = 108;
    /// Invalid target.
    pub const INVALID_TARGET: i16 = 109;
    /// The effects of $s1 flow through you.
    pub const THE_EFFECTS_OF_S1_FLOW_THROUGH_YOU: i16 = 110;
    /// Your shield defense has succeeded.
    pub const YOUR_SHIELD_DEFENSE_HAS_SUCCEEDED: i16 = 111;
    /// You have run out of arrows.
    pub const YOU_HAVE_RUN_OUT_OF_ARROWS: i16 = 112;
    /// $s1 cannot be used due to unsuitable terms.
    pub const S1_CANNOT_BE_USED_DUE_TO_UNSUITABLE_TERMS: i16 = 113;
    /// You have entered the shadow of the Mother Tree.
    pub const YOU_HAVE_ENTERED_THE_SHADOW_OF_THE_MOTHER_TREE: i16 = 114;
    /// You have left the shadow of the Mother Tree.
    pub const YOU_HAVE_LEFT_THE_SHADOW_OF_THE_MOTHER_TREE: i16 = 115;
    /// You have entered a peaceful zone.
    pub const YOU_HAVE_ENTERED_A_PEACEFUL_ZONE: i16 = 116;
    /// You have left the peaceful zone.
    pub const YOU_HAVE_LEFT_THE_PEACEFUL_ZONE: i16 = 117;
    /// You have requested a trade with $s1.
    pub const YOU_HAVE_REQUESTED_A_TRADE_WITH_S1: i16 = 118;
    /// $s1 has denied your request to trade.
    pub const S1_HAS_DENIED_YOUR_REQUEST_TO_TRADE: i16 = 119;
    /// You begin trading with $s1.
    pub const YOU_BEGIN_TRADING_WITH_S1: i16 = 120;
    /// $s1 has confirmed the trade.
    pub const S1_HAS_CONFIRMED_THE_TRADE: i16 = 121;
    /// You may no longer adjust items in the trade because the trade has been confirmed.
    pub const YOU_MAY_NO_LONGER_ADJUST_ITEMS_IN_THE_TRADE_BECAUSE_THE_TRADE_HAS_BEEN_CONFIRMED:
        i16 = 122;
    /// Your trade is successful.
    pub const YOUR_TRADE_IS_SUCCESSFUL: i16 = 123;
    /// $s1 has canceled the trade.
    pub const S1_HAS_CANCELED_THE_TRADE: i16 = 124;
    /// Do you wish to exit the game?
    pub const DO_YOU_WISH_TO_EXIT_THE_GAME: i16 = 125;
    /// Do you wish to exit to the character select screen?
    pub const DO_YOU_WISH_TO_EXIT_TO_THE_CHARACTER_SELECT_SCREEN: i16 = 126;
    /// You have been disconnected from the server. Please login again.
    pub const YOU_HAVE_BEEN_DISCONNECTED_FROM_THE_SERVER_PLEASE_LOGIN_AGAIN: i16 = 127;
    /// Your character creation has failed.
    pub const YOUR_CHARACTER_CREATION_HAS_FAILED: i16 = 128;
    /// Your inventory is full.
    pub const YOUR_INVENTORY_IS_FULL: i16 = 129;
    /// Your warehouse is full.
    pub const YOUR_WAREHOUSE_IS_FULL: i16 = 130;
    /// $s1 has logged in.
    pub const S1_HAS_LOGGED_IN: i16 = 131;
    /// $s1 has been added to your friends list.
    pub const S1_HAS_BEEN_ADDED_TO_YOUR_FRIENDS_LIST: i16 = 132;
    /// $s1 has been removed from your friends list.
    pub const S1_HAS_BEEN_REMOVED_FROM_YOUR_FRIENDS_LIST: i16 = 133;
    /// Please check your friends list again.
    pub const PLEASE_CHECK_YOUR_FRIENDS_LIST_AGAIN: i16 = 134;
    /// $s1 did not reply to your invitation; your invite has been canceled.
    pub const S1_DID_NOT_REPLY_TO_YOUR_INVITATION_YOUR_INVITE_HAS_BEEN_CANCELED: i16 = 135;
    /// You have not replied to $s1's invitation; the offer has been canceled.
    pub const YOU_HAVE_NOT_REPLIED_TO_S1_S_INVITATION_THE_OFFER_HAS_BEEN_CANCELED: i16 = 136;
    /// There are no more items in the shortcut.
    pub const THERE_ARE_NO_MORE_ITEMS_IN_THE_SHORTCUT: i16 = 137;
    /// Designate shortcut.
    pub const DESIGNATE_SHORTCUT: i16 = 138;
    /// $s1 has resisted your $s2.
    pub const S1_HAS_RESISTED_YOUR_S2: i16 = 139;
    /// Your skill was removed due to a lack of MP.
    pub const YOUR_SKILL_WAS_REMOVED_DUE_TO_A_LACK_OF_MP: i16 = 140;
    /// Once the trade is confirmed, the item cannot be moved again.
    pub const ONCE_THE_TRADE_IS_CONFIRMED_THE_ITEM_CANNOT_BE_MOVED_AGAIN: i16 = 141;
    /// You are already trading with someone.
    pub const YOU_ARE_ALREADY_TRADING_WITH_SOMEONE: i16 = 142;
    /// $s1 is already trading with another person. Please try again later.
    pub const S1_IS_ALREADY_TRADING_WITH_ANOTHER_PERSON_PLEASE_TRY_AGAIN_LATER: i16 = 143;
    /// That is the incorrect target.
    pub const THAT_IS_THE_INCORRECT_TARGET: i16 = 144;
    /// That player is not online.
    pub const THAT_PLAYER_IS_NOT_ONLINE: i16 = 145;
    /// Chatting is now permitted.
    pub const CHATTING_IS_NOW_PERMITTED: i16 = 146;
    /// Chatting is currently prohibited.
    pub const CHATTING_IS_CURRENTLY_PROHIBITED: i16 = 147;
    /// You cannot use quest items.
    pub const YOU_CANNOT_USE_QUEST_ITEMS: i16 = 148;
    /// You cannot pick up or use items while trading.
    pub const YOU_CANNOT_PICK_UP_OR_USE_ITEMS_WHILE_TRADING: i16 = 149;
    /// You cannot discard or destroy an item while trading at a private store.
    pub const YOU_CANNOT_DISCARD_OR_DESTROY_AN_ITEM_WHILE_TRADING_AT_A_PRIVATE_STORE: i16 = 150;
    /// That is too far from you to discard.
    pub const THAT_IS_TOO_FAR_FROM_YOU_TO_DISCARD: i16 = 151;
    /// You have invited the wrong target.
    pub const YOU_HAVE_INVITED_THE_WRONG_TARGET: i16 = 152;
    /// $s1 is busy. Please try again later.
    pub const S1_IS_BUSY_PLEASE_TRY_AGAIN_LATER: i16 = 153;
    /// Only the leader can give out invitations.
    pub const ONLY_THE_LEADER_CAN_GIVE_OUT_INVITATIONS: i16 = 154;
    /// The party is full.
    pub const THE_PARTY_IS_FULL: i16 = 155;
    /// Drain was only 50 percent successful.
    pub const DRAIN_WAS_ONLY_50_PERCENT_SUCCESSFUL: i16 = 156;
    /// You resisted $s1's drain.
    pub const YOU_RESISTED_S1_S_DRAIN: i16 = 157;
    /// Your attack has failed.
    pub const YOUR_ATTACK_HAS_FAILED: i16 = 158;
    /// You have resisted $s1's magic.
    pub const YOU_HAVE_RESISTED_S1_S_MAGIC: i16 = 159;
    /// $s1 is a member of another party and cannot be invited.
    pub const S1_IS_A_MEMBER_OF_ANOTHER_PARTY_AND_CANNOT_BE_INVITED: i16 = 160;
    /// That player is not currently online.
    pub const THAT_PLAYER_IS_NOT_CURRENTLY_ONLINE: i16 = 161;
    /// Warehouse is too far.
    pub const WAREHOUSE_IS_TOO_FAR: i16 = 162;
    /// You cannot destroy it because the number is incorrect.
    pub const YOU_CANNOT_DESTROY_IT_BECAUSE_THE_NUMBER_IS_INCORRECT: i16 = 163;
    /// Waiting for another reply.
    pub const WAITING_FOR_ANOTHER_REPLY: i16 = 164;
    /// You cannot add yourself to your own friend list.
    pub const YOU_CANNOT_ADD_YOURSELF_TO_YOUR_OWN_FRIEND_LIST: i16 = 165;
    /// Friend list is not ready yet. Please register again later.
    pub const FRIEND_LIST_IS_NOT_READY_YET_PLEASE_REGISTER_AGAIN_LATER: i16 = 166;
    /// $s1 is already on your friend list.
    pub const S1_IS_ALREADY_ON_YOUR_FRIEND_LIST: i16 = 167;
    /// $s1 has requested to become friends.
    pub const S1_HAS_REQUESTED_TO_BECOME_FRIENDS: i16 = 168;
    /// Accept friendship 0/1 (1 to accept, 0 to deny)
    pub const ACCEPT_FRIENDSHIP_0_1_1_TO_ACCEPT_0_TO_DENY: i16 = 169;
    /// The user who requested to become friends is not found in the game.
    pub const THE_USER_WHO_REQUESTED_TO_BECOME_FRIENDS_IS_NOT_FOUND_IN_THE_GAME: i16 = 170;
    /// $s1 is not on your friend list.
    pub const S1_IS_NOT_ON_YOUR_FRIEND_LIST: i16 = 171;
    /// You lack the funds needed to pay for this transaction.
    pub const YOU_LACK_THE_FUNDS_NEEDED_TO_PAY_FOR_THIS_TRANSACTION: i16 = 172;
    /// You lack the funds needed to pay for this transaction.
    pub const YOU_LACK_THE_FUNDS_NEEDED_TO_PAY_FOR_THIS_TRANSACTION_2: i16 = 173;
    /// That person's inventory is full.
    pub const THAT_PERSON_S_INVENTORY_IS_FULL: i16 = 174;
    /// That skill has been de-activated as HP was fully recovered.
    pub const THAT_SKILL_HAS_BEEN_DE_ACTIVATED_AS_HP_WAS_FULLY_RECOVERED: i16 = 175;
    /// That person is in message refusal mode.
    pub const THAT_PERSON_IS_IN_MESSAGE_REFUSAL_MODE: i16 = 176;
    /// Message refusal mode.
    pub const MESSAGE_REFUSAL_MODE: i16 = 177;
    /// Message acceptance mode.
    pub const MESSAGE_ACCEPTANCE_MODE: i16 = 178;
    /// You cannot discard those items here.
    pub const YOU_CANNOT_DISCARD_THOSE_ITEMS_HERE: i16 = 179;
    /// You have $s1 day(s) left until deletion. Do you wish to cancel this action?
    pub const YOU_HAVE_S1_DAY_S_LEFT_UNTIL_DELETION_DO_YOU_WISH_TO_CANCEL_THIS_ACTION: i16 = 180;
    /// Cannot see target.
    pub const CANNOT_SEE_TARGET: i16 = 181;
    /// Do you want to quit the current quest?
    pub const DO_YOU_WANT_TO_QUIT_THE_CURRENT_QUEST: i16 = 182;
    /// There are too many users on the server. Please try again later.
    pub const THERE_ARE_TOO_MANY_USERS_ON_THE_SERVER_PLEASE_TRY_AGAIN_LATER: i16 = 183;
    /// Please try again later.
    pub const PLEASE_TRY_AGAIN_LATER: i16 = 184;
    /// You must first select a user to invite to your party.
    pub const YOU_MUST_FIRST_SELECT_A_USER_TO_INVITE_TO_YOUR_PARTY: i16 = 185;
    /// You must first select a user to invite to your clan.
    pub const YOU_MUST_FIRST_SELECT_A_USER_TO_INVITE_TO_YOUR_CLAN: i16 = 186;
    /// Select user to expel.
    pub const SELECT_USER_TO_EXPEL: i16 = 187;
    /// Please create your clan name.
    pub const PLEASE_CREATE_YOUR_CLAN_NAME: i16 = 188;
    /// Your clan has been created.
    pub const YOUR_CLAN_HAS_BEEN_CREATED: i16 = 189;
    /// You have failed to create a clan.
    pub const YOU_HAVE_FAILED_TO_CREATE_A_CLAN: i16 = 190;
    /// Clan member $s1 has been expelled.
    pub const CLAN_MEMBER_S1_HAS_BEEN_EXPELLED: i16 = 191;
    /// You have failed to expel $s1 from the clan.
    pub const YOU_HAVE_FAILED_TO_EXPEL_S1_FROM_THE_CLAN: i16 = 192;
    /// Clan has dispersed.
    pub const CLAN_HAS_DISPERSED: i16 = 193;
    /// You have failed to disperse the clan.
    pub const YOU_HAVE_FAILED_TO_DISPERSE_THE_CLAN: i16 = 194;
    /// Entered the clan.
    pub const ENTERED_THE_CLAN: i16 = 195;
    /// $s1 declined your clan invitation.
    pub const S1_DECLINED_YOUR_CLAN_INVITATION: i16 = 196;
    /// You have withdrawn from the clan.
    pub const YOU_HAVE_WITHDRAWN_FROM_THE_CLAN: i16 = 197;
    /// You have failed to withdraw from the $s1 clan.
    pub const YOU_HAVE_FAILED_TO_WITHDRAW_FROM_THE_S1_CLAN: i16 = 198;
    /// You have recently been dismissed from a clan. You are not allowed to join another clan for 24-hours.
    pub const YOU_HAVE_RECENTLY_BEEN_DISMISSED_FROM_A_CLAN_YOU_ARE_NOT_ALLOWED_TO_JOIN_ANOTHER_CLAN_FOR_24_HOURS: i16 = 199;
    /// You have withdrawn from the party.
    pub const YOU_HAVE_WITHDRAWN_FROM_THE_PARTY: i16 = 200;
    /// $s1 was expelled from the party.
    pub const S1_WAS_EXPELLED_FROM_THE_PARTY: i16 = 201;
    /// You have been expelled from the party.
    pub const YOU_HAVE_BEEN_EXPELLED_FROM_THE_PARTY: i16 = 202;
    /// The party has dispersed.
    pub const THE_PARTY_HAS_DISPERSED: i16 = 203;
    /// Incorrect name. Please try again.
    pub const INCORRECT_NAME_PLEASE_TRY_AGAIN: i16 = 204;
    /// Incorrect character name. Please try again.
    pub const INCORRECT_CHARACTER_NAME_PLEASE_TRY_AGAIN: i16 = 205;
    /// Please enter the name of the clan you wish to declare war on.
    pub const PLEASE_ENTER_THE_NAME_OF_THE_CLAN_YOU_WISH_TO_DECLARE_WAR_ON: i16 = 206;
    /// $s2 of the clan $s1 requests declaration of war. Do you accept?
    pub const S2_OF_THE_CLAN_S1_REQUESTS_DECLARATION_OF_WAR_DO_YOU_ACCEPT: i16 = 207;
    /// Please include file type when entering file path.
    pub const PLEASE_INCLUDE_FILE_TYPE_WHEN_ENTERING_FILE_PATH: i16 = 208;
    /// The size of the image file is inappropriate. Please adjust to 16*12.
    pub const THE_SIZE_OF_THE_IMAGE_FILE_IS_INAPPROPRIATE_PLEASE_ADJUST_TO_16_12: i16 = 209;
    /// Cannot find file. Please enter precise path.
    pub const CANNOT_FIND_FILE_PLEASE_ENTER_PRECISE_PATH: i16 = 210;
    /// You may only register a 16 x 12 pixel, 256-color BMP.
    pub const YOU_MAY_ONLY_REGISTER_A_16_X_12_PIXEL_256_COLOR_BMP: i16 = 211;
    /// You are not a clan member and cannot perform this action.
    pub const YOU_ARE_NOT_A_CLAN_MEMBER_AND_CANNOT_PERFORM_THIS_ACTION: i16 = 212;
    /// Not working. Please try again later.
    pub const NOT_WORKING_PLEASE_TRY_AGAIN_LATER: i16 = 213;
    /// Your title has been changed.
    pub const YOUR_TITLE_HAS_BEEN_CHANGED: i16 = 214;
    /// War with the $s1 clan has begun.
    pub const WAR_WITH_THE_S1_CLAN_HAS_BEGUN: i16 = 215;
    /// War with the $s1 clan has ended.
    pub const WAR_WITH_THE_S1_CLAN_HAS_ENDED: i16 = 216;
    /// You have won the war over the $s1 clan!
    pub const YOU_HAVE_WON_THE_WAR_OVER_THE_S1_CLAN: i16 = 217;
    /// You have surrendered to the $s1 clan.
    pub const YOU_HAVE_SURRENDERED_TO_THE_S1_CLAN: i16 = 218;
    /// Your clan leader has died. You have been defeated by the $s1 Clan.
    pub const YOUR_CLAN_LEADER_HAS_DIED_YOU_HAVE_BEEN_DEFEATED_BY_THE_S1_CLAN: i16 = 219;
    /// You have $s1 minutes left until the clan war ends.
    pub const YOU_HAVE_S1_MINUTES_LEFT_UNTIL_THE_CLAN_WAR_ENDS: i16 = 220;
    /// The time limit for the clan war is up. War with the $s1 clan is over.
    pub const THE_TIME_LIMIT_FOR_THE_CLAN_WAR_IS_UP_WAR_WITH_THE_S1_CLAN_IS_OVER: i16 = 221;
    /// $s1 has joined the clan.
    pub const S1_HAS_JOINED_THE_CLAN: i16 = 222;
    /// $s1 has withdrawn from the clan.
    pub const S1_HAS_WITHDRAWN_FROM_THE_CLAN: i16 = 223;
    /// $s1 did not respond: Invitation to the clan has been cancelled.
    pub const S1_DID_NOT_RESPOND_INVITATION_TO_THE_CLAN_HAS_BEEN_CANCELLED: i16 = 224;
    /// You didn't respond to $s1's invitation: joining has been cancelled.
    pub const YOU_DIDN_T_RESPOND_TO_S1_S_INVITATION_JOINING_HAS_BEEN_CANCELLED: i16 = 225;
    /// The $s1 clan did not respond: war proclamation has been refused.
    pub const THE_S1_CLAN_DID_NOT_RESPOND_WAR_PROCLAMATION_HAS_BEEN_REFUSED: i16 = 226;
    /// Clan war has been refused because you did not respond to $s1 clan's war proclamation.
    pub const CLAN_WAR_HAS_BEEN_REFUSED_BECAUSE_YOU_DID_NOT_RESPOND_TO_S1_CLAN_S_WAR_PROCLAMATION: i16 = 227;
    /// Request to end war has been denied.
    pub const REQUEST_TO_END_WAR_HAS_BEEN_DENIED: i16 = 228;
    /// You do not meet the criteria ir order to create a clan.
    pub const YOU_DO_NOT_MEET_THE_CRITERIA_IR_ORDER_TO_CREATE_A_CLAN: i16 = 229;
    /// You must wait 10 days before creating a new clan.
    pub const YOU_MUST_WAIT_10_DAYS_BEFORE_CREATING_A_NEW_CLAN: i16 = 230;
    /// After a clan member is dismissed from a clan, the clan must wait at least a day before accepting a new member.
    pub const AFTER_A_CLAN_MEMBER_IS_DISMISSED_FROM_A_CLAN_THE_CLAN_MUST_WAIT_AT_LEAST_A_DAY_BEFORE_ACCEPTING_A_NEW_MEMBER: i16 = 231;
    /// After leaving or having been dismissed from a clan, you must wait at least a day before joining another clan.
    pub const AFTER_LEAVING_OR_HAVING_BEEN_DISMISSED_FROM_A_CLAN_YOU_MUST_WAIT_AT_LEAST_A_DAY_BEFORE_JOINING_ANOTHER_CLAN: i16 = 232;
    /// The Academy/Royal Guard/Order of Knights is full and cannot accept new members at this time.
    pub const THE_ACADEMY_ROYAL_GUARD_ORDER_OF_KNIGHTS_IS_FULL_AND_CANNOT_ACCEPT_NEW_MEMBERS_AT_THIS_TIME: i16 = 233;
    /// The target must be a clan member.
    pub const THE_TARGET_MUST_BE_A_CLAN_MEMBER: i16 = 234;
    /// You are not authorized to bestow these rights.
    pub const YOU_ARE_NOT_AUTHORIZED_TO_BESTOW_THESE_RIGHTS: i16 = 235;
    /// Only the clan leader is enabled.
    pub const ONLY_THE_CLAN_LEADER_IS_ENABLED: i16 = 236;
    /// The clan leader could not be found.
    pub const THE_CLAN_LEADER_COULD_NOT_BE_FOUND: i16 = 237;
    /// Not joined in any clan.
    pub const NOT_JOINED_IN_ANY_CLAN: i16 = 238;
    /// The clan leader cannot withdraw.
    pub const THE_CLAN_LEADER_CANNOT_WITHDRAW: i16 = 239;
    /// Currently involved in clan war.
    pub const CURRENTLY_INVOLVED_IN_CLAN_WAR: i16 = 240;
    /// Leader of the $s1 Clan is not logged in.
    pub const LEADER_OF_THE_S1_CLAN_IS_NOT_LOGGED_IN: i16 = 241;
    /// Select target.
    pub const SELECT_TARGET: i16 = 242;
    /// You cannot declare war on an allied clan.
    pub const YOU_CANNOT_DECLARE_WAR_ON_AN_ALLIED_CLAN: i16 = 243;
    /// You are not allowed to issue this challenge.
    pub const YOU_ARE_NOT_ALLOWED_TO_ISSUE_THIS_CHALLENGE: i16 = 244;
    /// 5 days has not passed since you were refused war. Do you wish to continue?
    pub const FIVE_DAYS_HAS_NOT_PASSED_SINCE_YOU_WERE_REFUSED_WAR_DO_YOU_WISH_TO_CONTINUE: i16 =
        245;
    /// That clan is currently at war.
    pub const THAT_CLAN_IS_CURRENTLY_AT_WAR: i16 = 246;
    /// You have already been at war with the $s1 clan: 5 days must pass before you can challenge this clan again.
    pub const YOU_HAVE_ALREADY_BEEN_AT_WAR_WITH_THE_S1_CLAN_5_DAYS_MUST_PASS_BEFORE_YOU_CAN_CHALLENGE_THIS_CLAN_AGAIN: i16 = 247;
    /// You cannot proclaim war: the $s1 clan does not have enough members.
    pub const YOU_CANNOT_PROCLAIM_WAR_THE_S1_CLAN_DOES_NOT_HAVE_ENOUGH_MEMBERS: i16 = 248;
    /// Do you wish to surrender to the $s1 clan?
    pub const DO_YOU_WISH_TO_SURRENDER_TO_THE_S1_CLAN: i16 = 249;
    /// You have personally surrendered to the $s1 clan. You are no longer participating in this clan war.
    pub const YOU_HAVE_PERSONALLY_SURRENDERED_TO_THE_S1_CLAN_YOU_ARE_NO_LONGER_PARTICIPATING_IN_THIS_CLAN_WAR: i16 = 250;
    /// You cannot proclaim war: you are at war with another clan.
    pub const YOU_CANNOT_PROCLAIM_WAR_YOU_ARE_AT_WAR_WITH_ANOTHER_CLAN: i16 = 251;
    /// Enter the name of clan to surrender to.
    pub const ENTER_THE_NAME_OF_CLAN_TO_SURRENDER_TO: i16 = 252;
    /// Enter the name of the clan you wish to end the war with.
    pub const ENTER_THE_NAME_OF_THE_CLAN_YOU_WISH_TO_END_THE_WAR_WITH: i16 = 253;
    /// A clan leader cannot personally surrender.
    pub const A_CLAN_LEADER_CANNOT_PERSONALLY_SURRENDER: i16 = 254;
    /// The $s1 Clan has requested to end war. Do you agree?
    pub const THE_S1_CLAN_HAS_REQUESTED_TO_END_WAR_DO_YOU_AGREE: i16 = 255;
    /// Enter Title
    pub const ENTER_TITLE: i16 = 256;
    /// Do you offer the $s1 clan a proposal to end the war?
    pub const DO_YOU_OFFER_THE_S1_CLAN_A_PROPOSAL_TO_END_THE_WAR: i16 = 257;
    /// You are not involved in a clan war.
    pub const YOU_ARE_NOT_INVOLVED_IN_A_CLAN_WAR: i16 = 258;
    /// Select clan members from list.
    pub const SELECT_CLAN_MEMBERS_FROM_LIST: i16 = 259;
    /// Fame level has decreased: 5 days have not passed since you were refused war.
    pub const FAME_LEVEL_HAS_DECREASED_5_DAYS_HAVE_NOT_PASSED_SINCE_YOU_WERE_REFUSED_WAR: i16 = 260;
    /// Clan name is invalid.
    pub const CLAN_NAME_IS_INVALID: i16 = 261;
    /// Clan name's length is incorrect.
    pub const CLAN_NAME_S_LENGTH_IS_INCORRECT: i16 = 262;
    /// You have already requested the dissolution of your clan.
    pub const YOU_HAVE_ALREADY_REQUESTED_THE_DISSOLUTION_OF_YOUR_CLAN: i16 = 263;
    /// You cannot dissolve a clan while engaged in a war.
    pub const YOU_CANNOT_DISSOLVE_A_CLAN_WHILE_ENGAGED_IN_A_WAR: i16 = 264;
    /// You cannot dissolve a clan during a siege or while protecting a castle.
    pub const YOU_CANNOT_DISSOLVE_A_CLAN_DURING_A_SIEGE_OR_WHILE_PROTECTING_A_CASTLE: i16 = 265;
    /// You cannot dissolve a clan while owning a clan hall or castle.
    pub const YOU_CANNOT_DISSOLVE_A_CLAN_WHILE_OWNING_A_CLAN_HALL_OR_CASTLE: i16 = 266;
    /// There are no requests to disperse.
    pub const THERE_ARE_NO_REQUESTS_TO_DISPERSE: i16 = 267;
    /// That player already belongs to another clan.
    pub const THAT_PLAYER_ALREADY_BELONGS_TO_ANOTHER_CLAN: i16 = 268;
    /// You cannot dismiss yourself.
    pub const YOU_CANNOT_DISMISS_YOURSELF: i16 = 269;
    /// You have already surrendered.
    pub const YOU_HAVE_ALREADY_SURRENDERED: i16 = 270;
    /// A player can only be granted a title if the clan is level 3 or above.
    pub const A_PLAYER_CAN_ONLY_BE_GRANTED_A_TITLE_IF_THE_CLAN_IS_LEVEL_3_OR_ABOVE: i16 = 271;
    /// A clan crest can only be registered when the clan's skill level is 3 or above.
    pub const A_CLAN_CREST_CAN_ONLY_BE_REGISTERED_WHEN_THE_CLAN_S_SKILL_LEVEL_IS_3_OR_ABOVE: i16 =
        272;
    /// A clan war can only be declared when a clan's skill level is 3 or above.
    pub const A_CLAN_WAR_CAN_ONLY_BE_DECLARED_WHEN_A_CLAN_S_SKILL_LEVEL_IS_3_OR_ABOVE: i16 = 273;
    /// Your clan's skill level has increased.
    pub const YOUR_CLAN_S_SKILL_LEVEL_HAS_INCREASED: i16 = 274;
    /// Clan has failed to increase skill level.
    pub const CLAN_HAS_FAILED_TO_INCREASE_SKILL_LEVEL: i16 = 275;
    /// You do not have the necessary materials or prerequisites to learn this skill.
    pub const YOU_DO_NOT_HAVE_THE_NECESSARY_MATERIALS_OR_PREREQUISITES_TO_LEARN_THIS_SKILL: i16 =
        276;
    /// You have earned $s1.
    pub const YOU_HAVE_EARNED_S1_2: i16 = 277;
    /// You do not have enough SP to learn this skill.
    pub const YOU_DO_NOT_HAVE_ENOUGH_SP_TO_LEARN_THIS_SKILL: i16 = 278;
    /// You do not have enough adena.
    pub const YOU_DO_NOT_HAVE_ENOUGH_ADENA: i16 = 279;
    /// You do not have any items to sell.
    pub const YOU_DO_NOT_HAVE_ANY_ITEMS_TO_SELL: i16 = 280;
    /// You do not have enough adena to pay the fee.
    pub const YOU_DO_NOT_HAVE_ENOUGH_ADENA_TO_PAY_THE_FEE: i16 = 281;
    /// You have not deposited any items in your warehouse.
    pub const YOU_HAVE_NOT_DEPOSITED_ANY_ITEMS_IN_YOUR_WAREHOUSE: i16 = 282;
    /// You have entered a combat zone.
    pub const YOU_HAVE_ENTERED_A_COMBAT_ZONE: i16 = 283;
    /// You have left a combat zone.
    pub const YOU_HAVE_LEFT_A_COMBAT_ZONE: i16 = 284;
    /// Clan $s1 has succeeded in engraving the ruler!
    pub const CLAN_S1_HAS_SUCCEEDED_IN_ENGRAVING_THE_RULER: i16 = 285;
    /// Your base is being attacked.
    pub const YOUR_BASE_IS_BEING_ATTACKED: i16 = 286;
    /// The opposing clan has started to engrave the monument!
    pub const THE_OPPOSING_CLAN_HAS_STARTED_TO_ENGRAVE_THE_MONUMENT: i16 = 287;
    /// The castle gate has been broken down.
    pub const THE_CASTLE_GATE_HAS_BEEN_BROKEN_DOWN: i16 = 288;
    /// You cannot build another headquarters since one already exists.
    pub const YOU_CANNOT_BUILD_ANOTHER_HEADQUARTERS_SINCE_ONE_ALREADY_EXISTS: i16 = 289;
    /// You cannot set up a base here.
    pub const YOU_CANNOT_SET_UP_A_BASE_HERE: i16 = 290;
    /// Clan $s1 is victorious over $s2's castle siege!
    pub const CLAN_S1_IS_VICTORIOUS_OVER_S2_S_CASTLE_SIEGE: i16 = 291;
    /// $s1 has announced the castle siege time.
    pub const S1_HAS_ANNOUNCED_THE_CASTLE_SIEGE_TIME: i16 = 292;
    /// The registration term for $s1 has ended.
    pub const THE_REGISTRATION_TERM_FOR_S1_HAS_ENDED: i16 = 293;
    /// Because your clan is not currently on the offensive in a Clan Hall siege war, it cannot summon its base camp.
    pub const BECAUSE_YOUR_CLAN_IS_NOT_CURRENTLY_ON_THE_OFFENSIVE_IN_A_CLAN_HALL_SIEGE_WAR_IT_CANNOT_SUMMON_ITS_BASE_CAMP: i16 = 294;
    /// $s1's siege was canceled because there were no clans that participated.
    pub const S1_S_SIEGE_WAS_CANCELED_BECAUSE_THERE_WERE_NO_CLANS_THAT_PARTICIPATED: i16 = 295;
    /// You received $s1 damage from taking a high fall.
    pub const YOU_RECEIVED_S1_DAMAGE_FROM_TAKING_A_HIGH_FALL: i16 = 296;
    /// You have taken $s1 damage because you were unable to breathe.
    pub const YOU_HAVE_TAKEN_S1_DAMAGE_BECAUSE_YOU_WERE_UNABLE_TO_BREATHE: i16 = 297;
    /// You have dropped $s1.
    pub const YOU_HAVE_DROPPED_S1: i16 = 298;
    /// $s1 has obtained $s3 $s2.
    pub const S1_HAS_OBTAINED_S3_S2: i16 = 299;
    /// $s1 has obtained $s2.
    pub const S1_HAS_OBTAINED_S2: i16 = 300;
    /// $s2 $s1 has disappeared.
    pub const S2_S1_HAS_DISAPPEARED: i16 = 301;
    /// $s1 has disappeared.
    pub const S1_HAS_DISAPPEARED: i16 = 302;
    /// Select item to enchant.
    pub const SELECT_ITEM_TO_ENCHANT: i16 = 303;
    /// Clan member $s1 has logged into game.
    pub const CLAN_MEMBER_S1_HAS_LOGGED_INTO_GAME: i16 = 304;
    /// The player declined to join your party.
    pub const THE_PLAYER_DECLINED_TO_JOIN_YOUR_PARTY: i16 = 305;
    /// You have failed to delete the character.
    pub const YOU_HAVE_FAILED_TO_DELETE_THE_CHARACTER: i16 = 306;
    /// You cannot trade with a warehouse keeper.
    pub const YOU_CANNOT_TRADE_WITH_A_WAREHOUSE_KEEPER: i16 = 307;
    /// The player declined your clan invitation.
    pub const THE_PLAYER_DECLINED_YOUR_CLAN_INVITATION: i16 = 308;
    /// You have succeeded in expelling the clan member.
    pub const YOU_HAVE_SUCCEEDED_IN_EXPELLING_THE_CLAN_MEMBER: i16 = 309;
    /// You have failed to expel the clan member.
    pub const YOU_HAVE_FAILED_TO_EXPEL_THE_CLAN_MEMBER: i16 = 310;
    /// The clan war declaration has been accepted.
    pub const THE_CLAN_WAR_DECLARATION_HAS_BEEN_ACCEPTED: i16 = 311;
    /// The clan war declaration has been refused.
    pub const THE_CLAN_WAR_DECLARATION_HAS_BEEN_REFUSED: i16 = 312;
    /// The cease war request has been accepted.
    pub const THE_CEASE_WAR_REQUEST_HAS_BEEN_ACCEPTED: i16 = 313;
    /// You have failed to surrender.
    pub const YOU_HAVE_FAILED_TO_SURRENDER: i16 = 314;
    /// You have failed to personally surrender.
    pub const YOU_HAVE_FAILED_TO_PERSONALLY_SURRENDER: i16 = 315;
    /// You have failed to withdraw from the party.
    pub const YOU_HAVE_FAILED_TO_WITHDRAW_FROM_THE_PARTY: i16 = 316;
    /// You have failed to expel the party member.
    pub const YOU_HAVE_FAILED_TO_EXPEL_THE_PARTY_MEMBER: i16 = 317;
    /// You have failed to disperse the party.
    pub const YOU_HAVE_FAILED_TO_DISPERSE_THE_PARTY: i16 = 318;
    /// This door cannot be unlocked.
    pub const THIS_DOOR_CANNOT_BE_UNLOCKED: i16 = 319;
    /// You have failed to unlock the door.
    pub const YOU_HAVE_FAILED_TO_UNLOCK_THE_DOOR: i16 = 320;
    /// It is not locked.
    pub const IT_IS_NOT_LOCKED: i16 = 321;
    /// Please decide on the sales price.
    pub const PLEASE_DECIDE_ON_THE_SALES_PRICE: i16 = 322;
    /// Your force has increased to $s1 level.
    pub const YOUR_FORCE_HAS_INCREASED_TO_S1_LEVEL: i16 = 323;
    /// Your force has reached maximum capacity.
    pub const YOUR_FORCE_HAS_REACHED_MAXIMUM_CAPACITY: i16 = 324;
    /// The corpse has already disappeared.
    pub const THE_CORPSE_HAS_ALREADY_DISAPPEARED: i16 = 325;
    /// Select target from list.
    pub const SELECT_TARGET_FROM_LIST: i16 = 326;
    /// You cannot exceed 80 characters.
    pub const YOU_CANNOT_EXCEED_80_CHARACTERS: i16 = 327;
    /// Please input title using less than 128 characters.
    pub const PLEASE_INPUT_TITLE_USING_LESS_THAN_128_CHARACTERS: i16 = 328;
    /// Please input contents using less than 3000 characters.
    pub const PLEASE_INPUT_CONTENTS_USING_LESS_THAN_3000_CHARACTERS: i16 = 329;
    /// A one-line response may not exceed 128 characters.
    pub const A_ONE_LINE_RESPONSE_MAY_NOT_EXCEED_128_CHARACTERS: i16 = 330;
    /// You have acquired $s1 SP.
    pub const YOU_HAVE_ACQUIRED_S1_SP: i16 = 331;
    /// Do you want to be restored?
    pub const DO_YOU_WANT_TO_BE_RESTORED: i16 = 332;
    /// You have received $s1 damage by Core's barrier.
    pub const YOU_HAVE_RECEIVED_S1_DAMAGE_BY_CORE_S_BARRIER: i16 = 333;
    /// Please enter your private store display message.
    pub const PLEASE_ENTER_YOUR_PRIVATE_STORE_DISPLAY_MESSAGE: i16 = 334;
    /// $s1 has been aborted.
    pub const S1_HAS_BEEN_ABORTED: i16 = 335;
    /// You are attempting to crystalize $s1. Do you wish to continue?
    pub const YOU_ARE_ATTEMPTING_TO_CRYSTALIZE_S1_DO_YOU_WISH_TO_CONTINUE: i16 = 336;
    /// The soulshot you are attempting to use does not match the grade of your equipped weapon.
    pub const THE_SOULSHOT_YOU_ARE_ATTEMPTING_TO_USE_DOES_NOT_MATCH_THE_GRADE_OF_YOUR_EQUIPPED_WEAPON: i16 = 337;
    /// You do not have enough soulshots for that.
    pub const YOU_DO_NOT_HAVE_ENOUGH_SOULSHOTS_FOR_THAT: i16 = 338;
    /// Cannot use soulshots.
    pub const CANNOT_USE_SOULSHOTS: i16 = 339;
    /// Your private store is now open for business.
    pub const YOUR_PRIVATE_STORE_IS_NOW_OPEN_FOR_BUSINESS: i16 = 340;
    /// You do not have enough materials to perform that action.
    pub const YOU_DO_NOT_HAVE_ENOUGH_MATERIALS_TO_PERFORM_THAT_ACTION: i16 = 341;
    /// Power of the spirits enabled.
    pub const POWER_OF_THE_SPIRITS_ENABLED: i16 = 342;
    /// Sweeper failed, target not spoiled.
    pub const SWEEPER_FAILED_TARGET_NOT_SPOILED: i16 = 343;
    /// Power of the spirits disabled.
    pub const POWER_OF_THE_SPIRITS_DISABLED: i16 = 344;
    /// Chat enabled.
    pub const CHAT_ENABLED: i16 = 345;
    /// Chat disabled.
    pub const CHAT_DISABLED: i16 = 346;
    /// Incorrect item count.
    pub const INCORRECT_ITEM_COUNT: i16 = 347;
    /// Incorrect item price.
    pub const INCORRECT_ITEM_PRICE: i16 = 348;
    /// Private store already closed.
    pub const PRIVATE_STORE_ALREADY_CLOSED: i16 = 349;
    /// Item out of stock.
    pub const ITEM_OUT_OF_STOCK: i16 = 350;
    /// Incorrect item count.
    pub const INCORRECT_ITEM_COUNT_2: i16 = 351;
    /// Incorrect item.
    pub const INCORRECT_ITEM: i16 = 352;
    /// Cannot purchase.
    pub const CANNOT_PURCHASE: i16 = 353;
    /// Cancel enchant.
    pub const CANCEL_ENCHANT: i16 = 354;
    /// Inappropriate enchant conditions.
    pub const INAPPROPRIATE_ENCHANT_CONDITIONS: i16 = 355;
    /// Reject resurrection.
    pub const REJECT_RESURRECTION: i16 = 356;
    /// It has already been spoiled.
    pub const IT_HAS_ALREADY_BEEN_SPOILED: i16 = 357;
    /// $s1 hour(s) until castle siege conclusion.
    pub const S1_HOUR_S_UNTIL_CASTLE_SIEGE_CONCLUSION: i16 = 358;
    /// $s1 minute(s) until castle siege conclusion.
    pub const S1_MINUTE_S_UNTIL_CASTLE_SIEGE_CONCLUSION: i16 = 359;
    /// Castle siege $s1 second(s) left!
    pub const CASTLE_SIEGE_S1_SECOND_S_LEFT: i16 = 360;
    /// Over-hit!
    pub const OVER_HIT: i16 = 361;
    /// You have acquired $s1 bonus experience from a successful over-hit.
    pub const YOU_HAVE_ACQUIRED_S1_BONUS_EXPERIENCE_FROM_A_SUCCESSFUL_OVER_HIT: i16 = 362;
    /// Chat available time: $s1 minute.
    pub const CHAT_AVAILABLE_TIME_S1_MINUTE: i16 = 363;
    /// Enter user's name to search.
    pub const ENTER_USER_S_NAME_TO_SEARCH: i16 = 364;
    /// Are you sure?
    pub const ARE_YOU_SURE: i16 = 365;
    /// Please select your hair color.
    pub const PLEASE_SELECT_YOUR_HAIR_COLOR: i16 = 366;
    /// You cannot remove that clan character at this time.
    pub const YOU_CANNOT_REMOVE_THAT_CLAN_CHARACTER_AT_THIS_TIME: i16 = 367;
    /// Equipped +$s1 $s2.
    pub const EQUIPPED_S1_S2: i16 = 368;
    /// You have obtained a +$s1 $s2.
    pub const YOU_HAVE_OBTAINED_A_S1_S2: i16 = 369;
    /// Failed to pick up $s1.
    pub const FAILED_TO_PICK_UP_S1: i16 = 370;
    /// Acquired +$s1 $s2.
    pub const ACQUIRED_S1_S2: i16 = 371;
    /// Failed to earn $s1.
    pub const FAILED_TO_EARN_S1: i16 = 372;
    /// You are trying to destroy +$s1 $s2. Do you wish to continue?
    pub const YOU_ARE_TRYING_TO_DESTROY_S1_S2_DO_YOU_WISH_TO_CONTINUE: i16 = 373;
    /// You are attempting to crystalize +$s1 $s2. Do you wish to continue?
    pub const YOU_ARE_ATTEMPTING_TO_CRYSTALIZE_S1_S2_DO_YOU_WISH_TO_CONTINUE: i16 = 374;
    /// You have dropped +$s1 $s2.
    pub const YOU_HAVE_DROPPED_S1_S2: i16 = 375;
    /// $s1 has obtained +$s2$s3.
    pub const S1_HAS_OBTAINED_S2_S3: i16 = 376;
    /// $S1 $S2 disappeared.
    pub const S1_S2_DISAPPEARED: i16 = 377;
    /// $s1 purchased $s2.
    pub const S1_PURCHASED_S2: i16 = 378;
    /// $s1 purchased +$s2 $s3.
    pub const S1_PURCHASED_S2_S3: i16 = 379;
    /// $s1 purchased $s3 $s2(s).
    pub const S1_PURCHASED_S3_S2_S: i16 = 380;
    /// The game client encountered an error and was unable to connect to the petition server.
    pub const THE_GAME_CLIENT_ENCOUNTERED_AN_ERROR_AND_WAS_UNABLE_TO_CONNECT_TO_THE_PETITION_SERVER: i16 = 381;
    /// Currently there are no users that have checked out a GM ID.
    pub const CURRENTLY_THERE_ARE_NO_USERS_THAT_HAVE_CHECKED_OUT_A_GM_ID: i16 = 382;
    /// Request confirmed to end consultation at petition server.
    pub const REQUEST_CONFIRMED_TO_END_CONSULTATION_AT_PETITION_SERVER: i16 = 383;
    /// The client is not logged onto the game server.
    pub const THE_CLIENT_IS_NOT_LOGGED_ONTO_THE_GAME_SERVER: i16 = 384;
    /// Request confirmed to begin consultation at petition server.
    pub const REQUEST_CONFIRMED_TO_BEGIN_CONSULTATION_AT_PETITION_SERVER: i16 = 385;
    /// The body of your petition must be more than five characters in length.
    pub const THE_BODY_OF_YOUR_PETITION_MUST_BE_MORE_THAN_FIVE_CHARACTERS_IN_LENGTH: i16 = 386;
    /// This ends the GM petition consultation. Please take a moment to provide feedback about this service.
    pub const THIS_ENDS_THE_GM_PETITION_CONSULTATION_PLEASE_TAKE_A_MOMENT_TO_PROVIDE_FEEDBACK_ABOUT_THIS_SERVICE: i16 = 387;
    /// Not under petition consultation.
    pub const NOT_UNDER_PETITION_CONSULTATION: i16 = 388;
    /// Your petition application has been accepted. - Receipt No. is $s1.
    pub const YOUR_PETITION_APPLICATION_HAS_BEEN_ACCEPTED_RECEIPT_NO_IS_S1: i16 = 389;
    /// You may only submit one petition (active) at a time.
    pub const YOU_MAY_ONLY_SUBMIT_ONE_PETITION_ACTIVE_AT_A_TIME: i16 = 390;
    /// Receipt No. $s1, petition cancelled.
    pub const RECEIPT_NO_S1_PETITION_CANCELLED: i16 = 391;
    /// Under petition advice.
    pub const UNDER_PETITION_ADVICE: i16 = 392;
    /// Failed to cancel petition. Please try again later.
    pub const FAILED_TO_CANCEL_PETITION_PLEASE_TRY_AGAIN_LATER: i16 = 393;
    /// Petition consultation with $s1, under way.
    pub const PETITION_CONSULTATION_WITH_S1_UNDER_WAY: i16 = 394;
    /// Ending petition consultation with $s1.
    pub const ENDING_PETITION_CONSULTATION_WITH_S1: i16 = 395;
    /// Please login after changing your temporary password.
    pub const PLEASE_LOGIN_AFTER_CHANGING_YOUR_TEMPORARY_PASSWORD: i16 = 396;
    /// Not a paid account.
    pub const NOT_A_PAID_ACCOUNT: i16 = 397;
    /// There is no time left on this account.
    pub const THERE_IS_NO_TIME_LEFT_ON_THIS_ACCOUNT: i16 = 398;
    /// System error.
    pub const SYSTEM_ERROR: i16 = 399;
    /// You are attempting to drop $s1. Do you wish to continue?
    pub const YOU_ARE_ATTEMPTING_TO_DROP_S1_DO_YOU_WISH_TO_CONTINUE: i16 = 400;
    /// You currently have too many quests in progress.
    pub const YOU_CURRENTLY_HAVE_TOO_MANY_QUESTS_IN_PROGRESS: i16 = 401;
    /// You do not possess the correct ticket to board the boat.
    pub const YOU_DO_NOT_POSSESS_THE_CORRECT_TICKET_TO_BOARD_THE_BOAT: i16 = 402;
    /// You have exceeded your out-of-pocket adena limit.
    pub const YOU_HAVE_EXCEEDED_YOUR_OUT_OF_POCKET_ADENA_LIMIT: i16 = 403;
    /// Your Create Item level is too low to register this recipe.
    pub const YOUR_CREATE_ITEM_LEVEL_IS_TOO_LOW_TO_REGISTER_THIS_RECIPE: i16 = 404;
    /// The total price of the product is too high.
    pub const THE_TOTAL_PRICE_OF_THE_PRODUCT_IS_TOO_HIGH: i16 = 405;
    /// Petition application accepted.
    pub const PETITION_APPLICATION_ACCEPTED: i16 = 406;
    /// Petition under process.
    pub const PETITION_UNDER_PROCESS: i16 = 407;
    /// Set Period
    pub const SET_PERIOD: i16 = 408;
    /// Set Time-$s1: $s2: $s3
    pub const SET_TIME_S1_S2_S3: i16 = 409;
    /// Registration Period
    pub const REGISTRATION_PERIOD: i16 = 410;
    /// Registration TIme-$s1: $s2: $s3
    pub const REGISTRATION_TIME_S1_S2_S3: i16 = 411;
    /// Battle begins in $s1: $s2: $s4
    pub const BATTLE_BEGINS_IN_S1_S2_S4: i16 = 412;
    /// Battle ends in $s1: $s2: $s5
    pub const BATTLE_ENDS_IN_S1_S2_S5: i16 = 413;
    /// Standby
    pub const STANDBY: i16 = 414;
    /// Under Siege
    pub const UNDER_SIEGE: i16 = 415;
    /// This item cannot be exchanged.
    pub const THIS_ITEM_CANNOT_BE_EXCHANGED: i16 = 416;
    /// $s1 has been disarmed.
    pub const S1_HAS_BEEN_DISARMED: i16 = 417;
    /// There is a significant difference between the item's price and its standard price. Please check again.
    pub const THERE_IS_A_SIGNIFICANT_DIFFERENCE_BETWEEN_THE_ITEM_S_PRICE_AND_ITS_STANDARD_PRICE_PLEASE_CHECK_AGAIN: i16 = 418;
    /// $s1 minute(s) of usage time left.
    pub const S1_MINUTE_S_OF_USAGE_TIME_LEFT: i16 = 419;
    /// Time expired.
    pub const TIME_EXPIRED: i16 = 420;
    /// Another person has logged in with the same account.
    pub const ANOTHER_PERSON_HAS_LOGGED_IN_WITH_THE_SAME_ACCOUNT: i16 = 421;
    /// You have exceeded the weight limit.
    pub const YOU_HAVE_EXCEEDED_THE_WEIGHT_LIMIT: i16 = 422;
    /// You have cancelled the enchanting process.
    pub const YOU_HAVE_CANCELLED_THE_ENCHANTING_PROCESS: i16 = 423;
    /// Does not fit strengthening conditions of the scroll.
    pub const DOES_NOT_FIT_STRENGTHENING_CONDITIONS_OF_THE_SCROLL: i16 = 424;
    /// Your Create Item level is too low to register this recipe.
    pub const YOUR_CREATE_ITEM_LEVEL_IS_TOO_LOW_TO_REGISTER_THIS_RECIPE_2: i16 = 425;
    /// Your account has been reported for intentionally not paying the cyber cafe fees.
    pub const YOUR_ACCOUNT_HAS_BEEN_REPORTED_FOR_INTENTIONALLY_NOT_PAYING_THE_CYBER_CAF_FEES: i16 =
        426;
    /// Please contact us.
    pub const PLEASE_CONTACT_US: i16 = 427;
    /// In accordance with company policy, your account has been suspended due to suspicion of illegal use and/or misappropriation of another player's data. Details of the incident(s) in question have been sent to the email address on file with the company. If you are not directly involved with the reported conduct, visit the PlayNC website (http://http://www.plaync.com/us/support/) and go to the Account Appropriation Report Center (Lineage II) to submit an appeal.
    pub const IN_ACCORDANCE_WITH_COMPANY_POLICY_YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_DUE_TO_SUSPICION_OF_ILLEGAL_USE_AND_OR_MISAPPROPRIATION_OF_ANOTHER_PLAYER_S_DATA_DETAILS_OF_THE_INCIDENT_S_IN_QUESTION_HAVE_BEEN_SENT_TO_THE_EMAIL_ADDRESS_ON_FILE_WITH_THE_COMPANY_IF_YOU_ARE_NOT_DIRECTLY_INVOLVED_WITH_THE_REPORTED_CONDUCT_VISIT_THE_PLAYNC_WEBSITE_HTTP_HTTP_WWW_PLAYNC_COM_US_SUPPORT_AND_GO_TO_THE_ACCOUNT_APPROPRIATION_REPORT_CENTER_LINEAGE_II_TO_SUBMIT_AN_APPEAL: i16 = 428;
    /// In accordance with company policy, your account has been suspended due to falsely reporting a misappropriation. Submitting an irrelevant report to the Report Center may harm other players. For more information on account suspension, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const IN_ACCORDANCE_WITH_COMPANY_POLICY_YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_DUE_TO_FALSELY_REPORTING_A_MISAPPROPRIATION_SUBMITTING_AN_IRRELEVANT_REPORT_TO_THE_REPORT_CENTER_MAY_HARM_OTHER_PLAYERS_FOR_MORE_INFORMATION_ON_ACCOUNT_SUSPENSION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 429;
    /// ????? (Doesn't need to translate.)
    pub const DOESN_T_NEED_TO_TRANSLATE: i16 = 430;
    /// Your account has been suspended due to violating the EULA, RoC and/or User Agreement. {Chapter 4, Section 17 of the End User Licence Agreement (Limiting Service Use) : When a user violates the terms of the User Agreement, the company can impose a restriction on the applicable user's account.} For more information on account suspension, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_DUE_TO_VIOLATING_THE_EULA_ROC_AND_OR_USER_AGREEMENT_CHAPTER_4_SECTION_17_OF_THE_END_USER_LICENCE_AGREEMENT_LIMITING_SERVICE_USE_WHEN_A_USER_VIOLATES_THE_TERMS_OF_THE_USER_AGREEMENT_THE_COMPANY_CAN_IMPOSE_A_RESTRICTION_ON_THE_APPLICABLE_USER_S_ACCOUNT_FOR_MORE_INFORMATION_ON_ACCOUNT_SUSPENSION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 431;
    /// Your account has been suspended for 7 days (retroactive to the day of disclosure), under Chapter 3, Section 14 of the Lineage II Service Use Agreement, for dealing or attempting to deal items or characters (accounts) within the game in exchange for cash/spots/items of other games. Suspension of your account will automatically expire after 7 days. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_FOR_7_DAYS_RETROACTIVE_TO_THE_DAY_OF_DISCLOSURE_UNDER_CHAPTER_3_SECTION_14_OF_THE_LINEAGE_II_SERVICE_USE_AGREEMENT_FOR_DEALING_OR_ATTEMPTING_TO_DEAL_ITEMS_OR_CHARACTERS_ACCOUNTS_WITHIN_THE_GAME_IN_EXCHANGE_FOR_CASH_SPOTS_ITEMS_OF_OTHER_GAMES_SUSPENSION_OF_YOUR_ACCOUNT_WILL_AUTOMATICALLY_EXPIRE_AFTER_7_DAYS_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 432;
    /// Your account has been suspended, under Chapter 3, Section 14 of the Lineage II Service Use Agreement, for dealing or attempting to deal items or characters (accounts) within the game in exchange for cash/spots/items of other games. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_UNDER_CHAPTER_3_SECTION_14_OF_THE_LINEAGE_II_SERVICE_USE_AGREEMENT_FOR_DEALING_OR_ATTEMPTING_TO_DEAL_ITEMS_OR_CHARACTERS_ACCOUNTS_WITHIN_THE_GAME_IN_EXCHANGE_FOR_CASH_SPOTS_ITEMS_OF_OTHER_GAMES_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 433;
    /// Your account has been suspended, under Chapter 3, Section 14 of the Lineage II Service Use Agreement, for unethical behavior or fraud. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_UNDER_CHAPTER_3_SECTION_14_OF_THE_LINEAGE_II_SERVICE_USE_AGREEMENT_FOR_UNETHICAL_BEHAVIOR_OR_FRAUD_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 434;
    /// Your account has been suspended, under Chapter 3 Section 14 of the Lineage II Service Use Agreement, for unethical behavior. For more information, please visit the PlayNC website (http://www.plaync.com/us/support/) and use our Support Center's 1 on 1 inquiry.
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_UNDER_CHAPTER_3_SECTION_14_OF_THE_LINEAGE_II_SERVICE_USE_AGREEMENT_FOR_UNETHICAL_BEHAVIOR_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT_AND_USE_OUR_SUPPORT_CENTER_S_1_ON_1_INQUIRY: i16 = 435;
    /// Your account has been suspended, under Chapter 3, Section 14 of the Lineage II Service Use Agreement, for abusing the game system or exploiting bug(s). Abusing bug(s) may cause critical situations as well as harm the game world's balance. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_UNDER_CHAPTER_3_SECTION_14_OF_THE_LINEAGE_II_SERVICE_USE_AGREEMENT_FOR_ABUSING_THE_GAME_SYSTEM_OR_EXPLOITING_BUG_S_ABUSING_BUG_S_MAY_CAUSE_CRITICAL_SITUATIONS_AS_WELL_AS_HARM_THE_GAME_WORLD_S_BALANCE_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 436;
    /// Your account has been suspended, under Chapter 3, Section 14 of the Lineage II Service Use Agreement, for using illegal software which has not been authenticated by our company. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_UNDER_CHAPTER_3_SECTION_14_OF_THE_LINEAGE_II_SERVICE_USE_AGREEMENT_FOR_USING_ILLEGAL_SOFTWARE_WHICH_HAS_NOT_BEEN_AUTHENTICATED_BY_OUR_COMPANY_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 437;
    /// Your account has been suspended, under Chapter 3, Section 14 of the Lineage II Service Use Agreement, for impersonating an official Game Master or staff member. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_UNDER_CHAPTER_3_SECTION_14_OF_THE_LINEAGE_II_SERVICE_USE_AGREEMENT_FOR_IMPERSONATING_AN_OFFICIAL_GAME_MASTER_OR_STAFF_MEMBER_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 438;
    /// In accordance with the company's User Agreement and Operational Policy this account has been suspended at the account holder's request. If you have any questions regarding your account please contact support at http://support.plaync.com
    pub const IN_ACCORDANCE_WITH_THE_COMPANY_S_USER_AGREEMENT_AND_OPERATIONAL_POLICY_THIS_ACCOUNT_HAS_BEEN_SUSPENDED_AT_THE_ACCOUNT_HOLDER_S_REQUEST_IF_YOU_HAVE_ANY_QUESTIONS_REGARDING_YOUR_ACCOUNT_PLEASE_CONTACT_SUPPORT_AT_HTTP_SUPPORT_PLAYNC_COM: i16 = 439;
    /// Because you are registered as a minor, your account has been suspended at the request of your parents or guardian. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const BECAUSE_YOU_ARE_REGISTERED_AS_A_MINOR_YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_AT_THE_REQUEST_OF_YOUR_PARENTS_OR_GUARDIAN_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 440;
    /// Per our company's User Agreement, the use of this account has been suspended. If you have any questions regarding your account please contact support at http://support.plaync.com.
    pub const PER_OUR_COMPANY_S_USER_AGREEMENT_THE_USE_OF_THIS_ACCOUNT_HAS_BEEN_SUSPENDED_IF_YOU_HAVE_ANY_QUESTIONS_REGARDING_YOUR_ACCOUNT_PLEASE_CONTACT_SUPPORT_AT_HTTP_SUPPORT_PLAYNC_COM: i16 = 441;
    /// Your account has been suspended, under Chapter 2, Section 7 of the Lineage II Service Use Agreement, for misappropriating payment under another player's account. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_UNDER_CHAPTER_2_SECTION_7_OF_THE_LINEAGE_II_SERVICE_USE_AGREEMENT_FOR_MISAPPROPRIATING_PAYMENT_UNDER_ANOTHER_PLAYER_S_ACCOUNT_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 442;
    /// The identity of this account has not been veen verified. Therefore, Lineage II service for this account is currently unavailable. To verify your identity, please fax a copy of your social security card, driver's license, passport, medical insurance card, etc. to 02-2186-3282. Include your account, name and contact information. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const THE_IDENTITY_OF_THIS_ACCOUNT_HAS_NOT_BEEN_VEEN_VERIFIED_THEREFORE_LINEAGE_II_SERVICE_FOR_THIS_ACCOUNT_IS_CURRENTLY_UNAVAILABLE_TO_VERIFY_YOUR_IDENTITY_PLEASE_FAX_A_COPY_OF_YOUR_SOCIAL_SECURITY_CARD_DRIVER_S_LICENSE_PASSPORT_MEDICAL_INSURANCE_CARD_ETC_TO_02_2186_3282_INCLUDE_YOUR_ACCOUNT_NAME_AND_CONTACT_INFORMATION_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 443;
    /// Since we have received a withdrawal request from the holder of this account access to all applicable accounts has been automatically suspended.
    pub const SINCE_WE_HAVE_RECEIVED_A_WITHDRAWAL_REQUEST_FROM_THE_HOLDER_OF_THIS_ACCOUNT_ACCESS_TO_ALL_APPLICABLE_ACCOUNTS_HAS_BEEN_AUTOMATICALLY_SUSPENDED: i16 = 444;
    /// (Reference Number Regarding Membership Withdrawal Request: $s1)
    pub const REFERENCE_NUMBER_REGARDING_MEMBERSHIP_WITHDRAWAL_REQUEST_S1: i16 = 445;
    /// For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 446;
    /// .
    pub const EMPTY: i16 = 447;
    /// System error, please log in again later.
    pub const SYSTEM_ERROR_PLEASE_LOG_IN_AGAIN_LATER: i16 = 448;
    /// Password does not match this account.
    pub const PASSWORD_DOES_NOT_MATCH_THIS_ACCOUNT: i16 = 449;
    /// Confirm your account information and log in again later.
    pub const CONFIRM_YOUR_ACCOUNT_INFORMATION_AND_LOG_IN_AGAIN_LATER: i16 = 450;
    /// The password you have entered is incorrect.
    pub const THE_PASSWORD_YOU_HAVE_ENTERED_IS_INCORRECT: i16 = 451;
    /// Please confirm your account information and try logging in again.
    pub const PLEASE_CONFIRM_YOUR_ACCOUNT_INFORMATION_AND_TRY_LOGGING_IN_AGAIN: i16 = 452;
    /// Your account information is incorrect.
    pub const YOUR_ACCOUNT_INFORMATION_IS_INCORRECT: i16 = 453;
    /// For more details, please contact our Support Center at http://support.plaync.com
    pub const FOR_MORE_DETAILS_PLEASE_CONTACT_OUR_SUPPORT_CENTER_AT_HTTP_SUPPORT_PLAYNC_COM: i16 =
        454;
    /// This account is already in use. Access denied.
    pub const THIS_ACCOUNT_IS_ALREADY_IN_USE_ACCESS_DENIED: i16 = 455;
    /// Lineage II game services may be used by individuals 15 years of age or older except for PvP servers, which may only be used by adults 18 years of age and older. (Korea Only)
    pub const LINEAGE_II_GAME_SERVICES_MAY_BE_USED_BY_INDIVIDUALS_15_YEARS_OF_AGE_OR_OLDER_EXCEPT_FOR_PVP_SERVERS_WHICH_MAY_ONLY_BE_USED_BY_ADULTS_18_YEARS_OF_AGE_AND_OLDER_KOREA_ONLY: i16 = 456;
    /// Server under maintenance. Please try again later.
    pub const SERVER_UNDER_MAINTENANCE_PLEASE_TRY_AGAIN_LATER: i16 = 457;
    /// Your usage term has expired.
    pub const YOUR_USAGE_TERM_HAS_EXPIRED: i16 = 458;
    /// PlayNC website (http://www.plaync.com/us/support/)
    pub const PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 459;
    /// to reactivate your account.
    pub const TO_REACTIVATE_YOUR_ACCOUNT: i16 = 460;
    /// Access failed.
    pub const ACCESS_FAILED: i16 = 461;
    /// Please try again later.
    pub const PLEASE_TRY_AGAIN_LATER_2: i16 = 462;
    /// .
    pub const EMPTY_2: i16 = 463;
    /// This feature is only available alliance leaders.
    pub const THIS_FEATURE_IS_ONLY_AVAILABLE_ALLIANCE_LEADERS: i16 = 464;
    /// You are not currently allied with any clans.
    pub const YOU_ARE_NOT_CURRENTLY_ALLIED_WITH_ANY_CLANS: i16 = 465;
    /// You have exceeded the limit.
    pub const YOU_HAVE_EXCEEDED_THE_LIMIT: i16 = 466;
    /// You may not accept any clan within a day after expelling another clan.
    pub const YOU_MAY_NOT_ACCEPT_ANY_CLAN_WITHIN_A_DAY_AFTER_EXPELLING_ANOTHER_CLAN: i16 = 467;
    /// A clan that has withdrawn or been expelled cannot enter into an alliance within one day of withdrawal or expulsion.
    pub const A_CLAN_THAT_HAS_WITHDRAWN_OR_BEEN_EXPELLED_CANNOT_ENTER_INTO_AN_ALLIANCE_WITHIN_ONE_DAY_OF_WITHDRAWAL_OR_EXPULSION: i16 = 468;
    /// You may not ally with a clan you are currently at war with. That would be diabolical and treacherous.
    pub const YOU_MAY_NOT_ALLY_WITH_A_CLAN_YOU_ARE_CURRENTLY_AT_WAR_WITH_THAT_WOULD_BE_DIABOLICAL_AND_TREACHEROUS: i16 = 469;
    /// Only the clan leader may apply for withdrawal from the alliance.
    pub const ONLY_THE_CLAN_LEADER_MAY_APPLY_FOR_WITHDRAWAL_FROM_THE_ALLIANCE: i16 = 470;
    /// Alliance leaders cannot withdraw.
    pub const ALLIANCE_LEADERS_CANNOT_WITHDRAW: i16 = 471;
    /// You cannot expel yourself from the clan.
    pub const YOU_CANNOT_EXPEL_YOURSELF_FROM_THE_CLAN: i16 = 472;
    /// Different alliance.
    pub const DIFFERENT_ALLIANCE: i16 = 473;
    /// That clan does not exist.
    pub const THAT_CLAN_DOES_NOT_EXIST: i16 = 474;
    /// Different alliance.
    pub const DIFFERENT_ALLIANCE_2: i16 = 475;
    /// Please adjust the image size to 8x12.
    pub const PLEASE_ADJUST_THE_IMAGE_SIZE_TO_8X12: i16 = 476;
    /// No response. Invitation to join an alliance has been cancelled.
    pub const NO_RESPONSE_INVITATION_TO_JOIN_AN_ALLIANCE_HAS_BEEN_CANCELLED: i16 = 477;
    /// No response. Your entrance to the alliance has been cancelled.
    pub const NO_RESPONSE_YOUR_ENTRANCE_TO_THE_ALLIANCE_HAS_BEEN_CANCELLED: i16 = 478;
    /// $s1 has joined as a friend.
    pub const S1_HAS_JOINED_AS_A_FRIEND: i16 = 479;
    /// Please check your friends list.
    pub const PLEASE_CHECK_YOUR_FRIENDS_LIST: i16 = 480;
    /// $s1 has been deleted from your friends list.
    pub const S1_HAS_BEEN_DELETED_FROM_YOUR_FRIENDS_LIST: i16 = 481;
    /// You cannot add yourself to your own friend list.
    pub const YOU_CANNOT_ADD_YOURSELF_TO_YOUR_OWN_FRIEND_LIST_2: i16 = 482;
    /// This function is inaccessible right now. Please try again later.
    pub const THIS_FUNCTION_IS_INACCESSIBLE_RIGHT_NOW_PLEASE_TRY_AGAIN_LATER: i16 = 483;
    /// This player is already registered in your friends list.
    pub const THIS_PLAYER_IS_ALREADY_REGISTERED_IN_YOUR_FRIENDS_LIST: i16 = 484;
    /// No new friend invitations may be accepted.
    pub const NO_NEW_FRIEND_INVITATIONS_MAY_BE_ACCEPTED: i16 = 485;
    /// The following user is not in your friends list.
    pub const THE_FOLLOWING_USER_IS_NOT_IN_YOUR_FRIENDS_LIST: i16 = 486;
    /// ======<Friends List>======
    pub const FRIENDS_LIST: i16 = 487;
    /// $s1 (Currently: Online)
    pub const S1_CURRENTLY_ONLINE: i16 = 488;
    /// $s1 (Currently: Offline)
    pub const S1_CURRENTLY_OFFLINE: i16 = 489;
    /// ========================
    pub const EMPTY_3: i16 = 490;
    /// =======<Alliance Information>=======
    pub const ALLIANCE_INFORMATION: i16 = 491;
    /// Alliance Name: $s1
    pub const ALLIANCE_NAME_S1: i16 = 492;
    /// Connection: $s1 / Total $s2
    pub const CONNECTION_S1_TOTAL_S2: i16 = 493;
    /// Alliance Leader: $s2 of $s1
    pub const ALLIANCE_LEADER_S2_OF_S1: i16 = 494;
    /// Affiliated clans: Total $s1 clan(s)
    pub const AFFILIATED_CLANS_TOTAL_S1_CLAN_S: i16 = 495;
    /// =====<Clan Information>=====
    pub const CLAN_INFORMATION: i16 = 496;
    /// Clan Name: $s1
    pub const CLAN_NAME_S1: i16 = 497;
    /// Clan Leader: $s1
    pub const CLAN_LEADER_S1: i16 = 498;
    /// Clan Level: $s1
    pub const CLAN_LEVEL_S1: i16 = 499;
    /// ------------------------
    pub const EMPTY_4: i16 = 500;
    /// ========================
    pub const EMPTY_5: i16 = 501;
    /// You already belong to another alliance.
    pub const YOU_ALREADY_BELONG_TO_ANOTHER_ALLIANCE: i16 = 502;
    /// $s1 (Friend) has logged in.
    pub const S1_FRIEND_HAS_LOGGED_IN: i16 = 503;
    /// Only clan leaders may create alliances.
    pub const ONLY_CLAN_LEADERS_MAY_CREATE_ALLIANCES: i16 = 504;
    /// You cannot create a new alliance within 10 days after dissolution.
    pub const YOU_CANNOT_CREATE_A_NEW_ALLIANCE_WITHIN_10_DAYS_AFTER_DISSOLUTION: i16 = 505;
    /// Incorrect alliance name. Please try again.
    pub const INCORRECT_ALLIANCE_NAME_PLEASE_TRY_AGAIN: i16 = 506;
    /// Incorrect length for an alliance name.
    pub const INCORRECT_LENGTH_FOR_AN_ALLIANCE_NAME: i16 = 507;
    /// This alliance name already exists.
    pub const THIS_ALLIANCE_NAME_ALREADY_EXISTS: i16 = 508;
    /// Cannot accept. clan ally is registered as an enemy during siege battle.
    pub const CANNOT_ACCEPT_CLAN_ALLY_IS_REGISTERED_AS_AN_ENEMY_DURING_SIEGE_BATTLE: i16 = 509;
    /// You have invited someone to your alliance.
    pub const YOU_HAVE_INVITED_SOMEONE_TO_YOUR_ALLIANCE: i16 = 510;
    /// You must first select a user to invite.
    pub const YOU_MUST_FIRST_SELECT_A_USER_TO_INVITE: i16 = 511;
    /// Do you really wish to withdraw from the alliance?
    pub const DO_YOU_REALLY_WISH_TO_WITHDRAW_FROM_THE_ALLIANCE: i16 = 512;
    /// Enter the name of the clan you wish to expel.
    pub const ENTER_THE_NAME_OF_THE_CLAN_YOU_WISH_TO_EXPEL: i16 = 513;
    /// Do you really wish to dissolve the alliance?
    pub const DO_YOU_REALLY_WISH_TO_DISSOLVE_THE_ALLIANCE: i16 = 514;
    /// Enter a file name for the alliance crest.
    pub const ENTER_A_FILE_NAME_FOR_THE_ALLIANCE_CREST: i16 = 515;
    /// $s1 has invited you to be their friend.
    pub const S1_HAS_INVITED_YOU_TO_BE_THEIR_FRIEND: i16 = 516;
    /// You have accepted the alliance.
    pub const YOU_HAVE_ACCEPTED_THE_ALLIANCE: i16 = 517;
    /// You have failed to invite a clan into the alliance.
    pub const YOU_HAVE_FAILED_TO_INVITE_A_CLAN_INTO_THE_ALLIANCE: i16 = 518;
    /// You have withdrawn from the alliance.
    pub const YOU_HAVE_WITHDRAWN_FROM_THE_ALLIANCE: i16 = 519;
    /// You have failed to withdraw from the alliance.
    pub const YOU_HAVE_FAILED_TO_WITHDRAW_FROM_THE_ALLIANCE: i16 = 520;
    /// You have succeeded in expelling a clan.
    pub const YOU_HAVE_SUCCEEDED_IN_EXPELLING_A_CLAN: i16 = 521;
    /// You have failed to expel a clan.
    pub const YOU_HAVE_FAILED_TO_EXPEL_A_CLAN: i16 = 522;
    /// The alliance has been dissolved.
    pub const THE_ALLIANCE_HAS_BEEN_DISSOLVED: i16 = 523;
    /// You have failed to dissolve the alliance.
    pub const YOU_HAVE_FAILED_TO_DISSOLVE_THE_ALLIANCE: i16 = 524;
    /// You have succeeded in inviting a friend to your friends list.
    pub const YOU_HAVE_SUCCEEDED_IN_INVITING_A_FRIEND_TO_YOUR_FRIENDS_LIST: i16 = 525;
    /// You have failed to add a friend to your friends list.
    pub const YOU_HAVE_FAILED_TO_ADD_A_FRIEND_TO_YOUR_FRIENDS_LIST: i16 = 526;
    /// $s1 leader, $s2, has requested an alliance.
    pub const S1_LEADER_S2_HAS_REQUESTED_AN_ALLIANCE: i16 = 527;
    /// Unable to find file at target location.
    pub const UNABLE_TO_FIND_FILE_AT_TARGET_LOCATION: i16 = 528;
    /// You may only register an 8 x 12 pixel, 256-color BMP.
    pub const YOU_MAY_ONLY_REGISTER_AN_8_X_12_PIXEL_256_COLOR_BMP: i16 = 529;
    /// The Spiritshot does not match the weapon's grade.
    pub const THE_SPIRITSHOT_DOES_NOT_MATCH_THE_WEAPON_S_GRADE: i16 = 530;
    /// You do not have enough Spiritshots for that.
    pub const YOU_DO_NOT_HAVE_ENOUGH_SPIRITSHOTS_FOR_THAT: i16 = 531;
    /// You may not use Spiritshots.
    pub const YOU_MAY_NOT_USE_SPIRITSHOTS: i16 = 532;
    /// Power of Mana enabled.
    pub const POWER_OF_MANA_ENABLED: i16 = 533;
    /// Power of Mana disabled.
    pub const POWER_OF_MANA_DISABLED: i16 = 534;
    /// Enter a name for your pet.
    pub const ENTER_A_NAME_FOR_YOUR_PET: i16 = 535;
    /// How much adena do you wish to transfer to your Inventory?
    pub const HOW_MUCH_ADENA_DO_YOU_WISH_TO_TRANSFER_TO_YOUR_INVENTORY: i16 = 536;
    /// How much will you transfer?
    pub const HOW_MUCH_WILL_YOU_TRANSFER: i16 = 537;
    /// Your SP has decreased by $s1.
    pub const YOUR_SP_HAS_DECREASED_BY_S1: i16 = 538;
    /// Your Experience has decreased by $s1.
    pub const YOUR_EXPERIENCE_HAS_DECREASED_BY_S1: i16 = 539;
    /// Clan leaders may not be deleted. Dissolve the clan first and try again.
    pub const CLAN_LEADERS_MAY_NOT_BE_DELETED_DISSOLVE_THE_CLAN_FIRST_AND_TRY_AGAIN: i16 = 540;
    /// You may not delete a clan member. Withdraw from the clan first and try again.
    pub const YOU_MAY_NOT_DELETE_A_CLAN_MEMBER_WITHDRAW_FROM_THE_CLAN_FIRST_AND_TRY_AGAIN: i16 =
        541;
    /// The NPC server is currently down. Pets and servitors cannot be summoned at this time.
    pub const THE_NPC_SERVER_IS_CURRENTLY_DOWN_PETS_AND_SERVITORS_CANNOT_BE_SUMMONED_AT_THIS_TIME: i16 = 542;
    /// You already have a pet.
    pub const YOU_ALREADY_HAVE_A_PET: i16 = 543;
    /// Your pet cannot carry this item.
    pub const YOUR_PET_CANNOT_CARRY_THIS_ITEM: i16 = 544;
    /// Your pet cannot carry any more items. Remove some, then try again.
    pub const YOUR_PET_CANNOT_CARRY_ANY_MORE_ITEMS_REMOVE_SOME_THEN_TRY_AGAIN: i16 = 545;
    /// Unable to place item, your pet is too encumbered.
    pub const UNABLE_TO_PLACE_ITEM_YOUR_PET_IS_TOO_ENCUMBERED: i16 = 546;
    /// Summoning your pet...
    pub const SUMMONING_YOUR_PET: i16 = 547;
    /// Your pet's name can be up to 8 characters in length.
    pub const YOUR_PET_S_NAME_CAN_BE_UP_TO_8_CHARACTERS_IN_LENGTH: i16 = 548;
    /// To create an alliance, your clan must be Level 5 or higher.
    pub const TO_CREATE_AN_ALLIANCE_YOUR_CLAN_MUST_BE_LEVEL_5_OR_HIGHER: i16 = 549;
    /// You may not create an alliance during the term of dissolution postponement.
    pub const YOU_MAY_NOT_CREATE_AN_ALLIANCE_DURING_THE_TERM_OF_DISSOLUTION_POSTPONEMENT: i16 = 550;
    /// You cannot raise your clan level during the term of dispersion postponement.
    pub const YOU_CANNOT_RAISE_YOUR_CLAN_LEVEL_DURING_THE_TERM_OF_DISPERSION_POSTPONEMENT: i16 =
        551;
    /// During the grace period for dissolving a clan, the registration or deletion of a clan's crest is not allowed.
    pub const DURING_THE_GRACE_PERIOD_FOR_DISSOLVING_A_CLAN_THE_REGISTRATION_OR_DELETION_OF_A_CLAN_S_CREST_IS_NOT_ALLOWED: i16 = 552;
    /// The opposing clan has applied for dispersion.
    pub const THE_OPPOSING_CLAN_HAS_APPLIED_FOR_DISPERSION: i16 = 553;
    /// You cannot disperse the clans in your alliance.
    pub const YOU_CANNOT_DISPERSE_THE_CLANS_IN_YOUR_ALLIANCE: i16 = 554;
    /// You cannot move - you are too encumbered.
    pub const YOU_CANNOT_MOVE_YOU_ARE_TOO_ENCUMBERED: i16 = 555;
    /// You cannot move in this state.
    pub const YOU_CANNOT_MOVE_IN_THIS_STATE: i16 = 556;
    /// Your pet has been summoned and may not be destroyed.
    pub const YOUR_PET_HAS_BEEN_SUMMONED_AND_MAY_NOT_BE_DESTROYED: i16 = 557;
    /// Your pet has been summoned and cannot be let go.
    pub const YOUR_PET_HAS_BEEN_SUMMONED_AND_CANNOT_BE_LET_GO: i16 = 558;
    /// You have purchased $s2 from $s1.
    pub const YOU_HAVE_PURCHASED_S2_FROM_S1: i16 = 559;
    /// You have purchased +$s2 $s3 from $s1.
    pub const YOU_HAVE_PURCHASED_S2_S3_FROM_S1: i16 = 560;
    /// You have purchased $s3 $s2(s) from $s1.
    pub const YOU_HAVE_PURCHASED_S3_S2_S_FROM_S1: i16 = 561;
    /// You may not crystallize this item. Your crystallization skill level is too low.
    pub const YOU_MAY_NOT_CRYSTALLIZE_THIS_ITEM_YOUR_CRYSTALLIZATION_SKILL_LEVEL_IS_TOO_LOW: i16 =
        562;
    /// Failed to disable attack target.
    pub const FAILED_TO_DISABLE_ATTACK_TARGET: i16 = 563;
    /// Failed to change attack target.
    pub const FAILED_TO_CHANGE_ATTACK_TARGET: i16 = 564;
    /// Not enough luck.
    pub const NOT_ENOUGH_LUCK: i16 = 565;
    /// Your confusion spell failed.
    pub const YOUR_CONFUSION_SPELL_FAILED: i16 = 566;
    /// Your fear spell failed.
    pub const YOUR_FEAR_SPELL_FAILED: i16 = 567;
    /// Cubic Summoning failed.
    pub const CUBIC_SUMMONING_FAILED: i16 = 568;
    /// Caution -- this item's price greatly differs from non-player run shops. Do you wish to continue?
    pub const CAUTION_THIS_ITEM_S_PRICE_GREATLY_DIFFERS_FROM_NON_PLAYER_RUN_SHOPS_DO_YOU_WISH_TO_CONTINUE: i16 = 569;
    /// How many $s1(s) do you want to purchase?
    pub const HOW_MANY_S1_S_DO_YOU_WANT_TO_PURCHASE: i16 = 570;
    /// How many $s1(s) do you want to purchase?
    pub const HOW_MANY_S1_S_DO_YOU_WANT_TO_PURCHASE_2: i16 = 571;
    /// Do you wish to join $s1's party? (Item distribution: Finders Keepers)
    pub const DO_YOU_WISH_TO_JOIN_S1_S_PARTY_ITEM_DISTRIBUTION_FINDERS_KEEPERS: i16 = 572;
    /// Do you wish to join $s1's party? (Item distribution: Random)
    pub const DO_YOU_WISH_TO_JOIN_S1_S_PARTY_ITEM_DISTRIBUTION_RANDOM: i16 = 573;
    /// Pets and Servitors are not available at this time.
    pub const PETS_AND_SERVITORS_ARE_NOT_AVAILABLE_AT_THIS_TIME: i16 = 574;
    /// How much adena do you wish to transfer to your pet?
    pub const HOW_MUCH_ADENA_DO_YOU_WISH_TO_TRANSFER_TO_YOUR_PET: i16 = 575;
    /// How much do you wish to transfer?
    pub const HOW_MUCH_DO_YOU_WISH_TO_TRANSFER: i16 = 576;
    /// You cannot summon during a trade or while using the private shops.
    pub const YOU_CANNOT_SUMMON_DURING_A_TRADE_OR_WHILE_USING_THE_PRIVATE_SHOPS: i16 = 577;
    /// You cannot summon during combat.
    pub const YOU_CANNOT_SUMMON_DURING_COMBAT: i16 = 578;
    /// A pet cannot be sent back during battle.
    pub const A_PET_CANNOT_BE_SENT_BACK_DURING_BATTLE: i16 = 579;
    /// You may not use multiple pets or servitors at the same time.
    pub const YOU_MAY_NOT_USE_MULTIPLE_PETS_OR_SERVITORS_AT_THE_SAME_TIME: i16 = 580;
    /// There is a space in the name.
    pub const THERE_IS_A_SPACE_IN_THE_NAME: i16 = 581;
    /// Inappropriate character name.
    pub const INAPPROPRIATE_CHARACTER_NAME: i16 = 582;
    /// Name includes forbidden words.
    pub const NAME_INCLUDES_FORBIDDEN_WORDS: i16 = 583;
    /// This is already in use by another pet.
    pub const THIS_IS_ALREADY_IN_USE_BY_ANOTHER_PET: i16 = 584;
    /// Please decide on the price.
    pub const PLEASE_DECIDE_ON_THE_PRICE: i16 = 585;
    /// Pet items cannot be registered as shortcuts.
    pub const PET_ITEMS_CANNOT_BE_REGISTERED_AS_SHORTCUTS: i16 = 586;
    /// Irregular system speed.
    pub const IRREGULAR_SYSTEM_SPEED: i16 = 587;
    /// Your pet's inventory is full.
    pub const YOUR_PET_S_INVENTORY_IS_FULL: i16 = 588;
    /// A dead pet cannot be sent back.
    pub const A_DEAD_PET_CANNOT_BE_SENT_BACK: i16 = 589;
    /// Your pet is motionless and any attempt you make to give it something goes unrecognized.
    pub const YOUR_PET_IS_MOTIONLESS_AND_ANY_ATTEMPT_YOU_MAKE_TO_GIVE_IT_SOMETHING_GOES_UNRECOGNIZED: i16 = 590;
    /// An invalid character is included in the pet's name.
    pub const AN_INVALID_CHARACTER_IS_INCLUDED_IN_THE_PET_S_NAME: i16 = 591;
    /// Do you wish to dismiss your pet? Dismissing your pet will cause the pet necklace to disappear.
    pub const DO_YOU_WISH_TO_DISMISS_YOUR_PET_DISMISSING_YOUR_PET_WILL_CAUSE_THE_PET_NECKLACE_TO_DISAPPEAR: i16 = 592;
    /// Starving, grumpy and fed up, your pet has left.
    pub const STARVING_GRUMPY_AND_FED_UP_YOUR_PET_HAS_LEFT: i16 = 593;
    /// You may not restore a hungry pet.
    pub const YOU_MAY_NOT_RESTORE_A_HUNGRY_PET: i16 = 594;
    /// Your pet is very hungry.
    pub const YOUR_PET_IS_VERY_HUNGRY: i16 = 595;
    /// Your pet ate a little, but is still hungry.
    pub const YOUR_PET_ATE_A_LITTLE_BUT_IS_STILL_HUNGRY: i16 = 596;
    /// Your pet is very hungry. Please be careful.
    pub const YOUR_PET_IS_VERY_HUNGRY_PLEASE_BE_CAREFUL: i16 = 597;
    /// You may not chat while you are invisible.
    pub const YOU_MAY_NOT_CHAT_WHILE_YOU_ARE_INVISIBLE: i16 = 598;
    /// The GM has an imprtant notice. Chat has been temporarily disabled.
    pub const THE_GM_HAS_AN_IMPRTANT_NOTICE_CHAT_HAS_BEEN_TEMPORARILY_DISABLED: i16 = 599;
    /// You may not equip a pet item.
    pub const YOU_MAY_NOT_EQUIP_A_PET_ITEM: i16 = 600;
    /// There are $S1 petitions currently on the waiting list.
    pub const THERE_ARE_S1_PETITIONS_CURRENTLY_ON_THE_WAITING_LIST: i16 = 601;
    /// The petition system is currently unavailable. Please try again later.
    pub const THE_PETITION_SYSTEM_IS_CURRENTLY_UNAVAILABLE_PLEASE_TRY_AGAIN_LATER: i16 = 602;
    /// That item cannot be discarded or exchanged.
    pub const THAT_ITEM_CANNOT_BE_DISCARDED_OR_EXCHANGED: i16 = 603;
    /// You may not call forth a pet or summoned creature from this location.
    pub const YOU_MAY_NOT_CALL_FORTH_A_PET_OR_SUMMONED_CREATURE_FROM_THIS_LOCATION: i16 = 604;
    /// You may register up to 64 people on your list.
    pub const YOU_MAY_REGISTER_UP_TO_64_PEOPLE_ON_YOUR_LIST: i16 = 605;
    /// You cannot be registered because the other person has already registered 64 people on his/her list.
    pub const YOU_CANNOT_BE_REGISTERED_BECAUSE_THE_OTHER_PERSON_HAS_ALREADY_REGISTERED_64_PEOPLE_ON_HIS_HER_LIST: i16 = 606;
    /// You do not have any further skills to learn. Come back when you have reached Level $s1.
    pub const YOU_DO_NOT_HAVE_ANY_FURTHER_SKILLS_TO_LEARN_COME_BACK_WHEN_YOU_HAVE_REACHED_LEVEL_S1: i16 = 607;
    /// $s1 has obtained $s3 $s2 by using Sweeper.
    pub const S1_HAS_OBTAINED_S3_S2_BY_USING_SWEEPER: i16 = 608;
    /// $s1 has obtained $s2 by using Sweeper.
    pub const S1_HAS_OBTAINED_S2_BY_USING_SWEEPER: i16 = 609;
    /// Your skill has been canceled due to lack of HP.
    pub const YOUR_SKILL_HAS_BEEN_CANCELED_DUE_TO_LACK_OF_HP: i16 = 610;
    /// You have succeeded in Confusing the enemy.
    pub const YOU_HAVE_SUCCEEDED_IN_CONFUSING_THE_ENEMY: i16 = 611;
    /// The Spoil condition has been activated.
    pub const THE_SPOIL_CONDITION_HAS_BEEN_ACTIVATED: i16 = 612;
    /// ======<Ignore List>======
    pub const IGNORE_LIST: i16 = 613;
    /// $s1 $s2
    pub const S1_S2: i16 = 614;
    /// You have failed to register the user to your Ignore List.
    pub const YOU_HAVE_FAILED_TO_REGISTER_THE_USER_TO_YOUR_IGNORE_LIST: i16 = 615;
    /// You have failed to delete the character.
    pub const YOU_HAVE_FAILED_TO_DELETE_THE_CHARACTER_2: i16 = 616;
    /// $s1 has been added to your Ignore List.
    pub const S1_HAS_BEEN_ADDED_TO_YOUR_IGNORE_LIST: i16 = 617;
    /// $s1 has been removed from your Ignore List.
    pub const S1_HAS_BEEN_REMOVED_FROM_YOUR_IGNORE_LIST: i16 = 618;
    /// $s1 has placed you on his/her Ignore List.
    pub const S1_HAS_PLACED_YOU_ON_HIS_HER_IGNORE_LIST: i16 = 619;
    /// $s1 has placed you on his/her Ignore List.
    pub const S1_HAS_PLACED_YOU_ON_HIS_HER_IGNORE_LIST_2: i16 = 620;
    /// This server is reserved for players in Korea. To play Lineage II, please connect to the server in your region.
    pub const THIS_SERVER_IS_RESERVED_FOR_PLAYERS_IN_KOREA_TO_PLAY_LINEAGE_II_PLEASE_CONNECT_TO_THE_SERVER_IN_YOUR_REGION: i16 = 621;
    /// You may not make a declaration of war during an alliance battle.
    pub const YOU_MAY_NOT_MAKE_A_DECLARATION_OF_WAR_DURING_AN_ALLIANCE_BATTLE: i16 = 622;
    /// Your opponent has exceeded the number of simultaneous alliance battles allowed.
    pub const YOUR_OPPONENT_HAS_EXCEEDED_THE_NUMBER_OF_SIMULTANEOUS_ALLIANCE_BATTLES_ALLOWED: i16 =
        623;
    /// $s1 Clan leader is not currently connected to the game server.
    pub const S1_CLAN_LEADER_IS_NOT_CURRENTLY_CONNECTED_TO_THE_GAME_SERVER: i16 = 624;
    /// Your request for Alliance Battle truce has been denied.
    pub const YOUR_REQUEST_FOR_ALLIANCE_BATTLE_TRUCE_HAS_BEEN_DENIED: i16 = 625;
    /// The $s1 clan did not respond: war proclamation has been refused.
    pub const THE_S1_CLAN_DID_NOT_RESPOND_WAR_PROCLAMATION_HAS_BEEN_REFUSED_2: i16 = 626;
    /// Clan battle has been refused because you did not respond to $s1 clan's war proclamation.
    pub const CLAN_BATTLE_HAS_BEEN_REFUSED_BECAUSE_YOU_DID_NOT_RESPOND_TO_S1_CLAN_S_WAR_PROCLAMATION: i16 = 627;
    /// You have already been at war with the $s1 clan: 5 days must pass before you can declare war again.
    pub const YOU_HAVE_ALREADY_BEEN_AT_WAR_WITH_THE_S1_CLAN_5_DAYS_MUST_PASS_BEFORE_YOU_CAN_DECLARE_WAR_AGAIN: i16 = 628;
    /// Your opponent has exceeded the number of simultaneous alliance battles allowed.
    pub const YOUR_OPPONENT_HAS_EXCEEDED_THE_NUMBER_OF_SIMULTANEOUS_ALLIANCE_BATTLES_ALLOWED_2:
        i16 = 629;
    /// War with the $s1 clan has begun.
    pub const WAR_WITH_THE_S1_CLAN_HAS_BEGUN_2: i16 = 630;
    /// War with the $s1 clan is over.
    pub const WAR_WITH_THE_S1_CLAN_IS_OVER: i16 = 631;
    /// You have won the war over the $s1 clan!
    pub const YOU_HAVE_WON_THE_WAR_OVER_THE_S1_CLAN_2: i16 = 632;
    /// You have surrendered to the $s1 clan.
    pub const YOU_HAVE_SURRENDERED_TO_THE_S1_CLAN_2: i16 = 633;
    /// Your alliance leader has been slain. You have been defeated by the $s1 clan.
    pub const YOUR_ALLIANCE_LEADER_HAS_BEEN_SLAIN_YOU_HAVE_BEEN_DEFEATED_BY_THE_S1_CLAN: i16 = 634;
    /// The time limit for the clan war has been exceeded. War with the $s1 clan is over.
    pub const THE_TIME_LIMIT_FOR_THE_CLAN_WAR_HAS_BEEN_EXCEEDED_WAR_WITH_THE_S1_CLAN_IS_OVER: i16 =
        635;
    /// You are not involved in a clan war.
    pub const YOU_ARE_NOT_INVOLVED_IN_A_CLAN_WAR_2: i16 = 636;
    /// A clan ally has registered itself to the opponent.
    pub const A_CLAN_ALLY_HAS_REGISTERED_ITSELF_TO_THE_OPPONENT: i16 = 637;
    /// You have already requested a Siege Battle.
    pub const YOU_HAVE_ALREADY_REQUESTED_A_SIEGE_BATTLE: i16 = 638;
    /// Your application has been denied because you have already submitted a request for another Siege Battle.
    pub const YOUR_APPLICATION_HAS_BEEN_DENIED_BECAUSE_YOU_HAVE_ALREADY_SUBMITTED_A_REQUEST_FOR_ANOTHER_SIEGE_BATTLE: i16 = 639;
    /// You have failed to refuse castle defense aid.
    pub const YOU_HAVE_FAILED_TO_REFUSE_CASTLE_DEFENSE_AID: i16 = 640;
    /// You have failed to approve castle defense aid.
    pub const YOU_HAVE_FAILED_TO_APPROVE_CASTLE_DEFENSE_AID: i16 = 641;
    /// You are already registered to the attacker side and must cancel your registration before submitting your request.
    pub const YOU_ARE_ALREADY_REGISTERED_TO_THE_ATTACKER_SIDE_AND_MUST_CANCEL_YOUR_REGISTRATION_BEFORE_SUBMITTING_YOUR_REQUEST: i16 = 642;
    /// You have already registered to the defender side and must cancel your registration before submitting your request.
    pub const YOU_HAVE_ALREADY_REGISTERED_TO_THE_DEFENDER_SIDE_AND_MUST_CANCEL_YOUR_REGISTRATION_BEFORE_SUBMITTING_YOUR_REQUEST: i16 = 643;
    /// You are not yet registered for the castle siege.
    pub const YOU_ARE_NOT_YET_REGISTERED_FOR_THE_CASTLE_SIEGE: i16 = 644;
    /// Only clans of level 4 or higher may register for a castle siege.
    pub const ONLY_CLANS_OF_LEVEL_4_OR_HIGHER_MAY_REGISTER_FOR_A_CASTLE_SIEGE: i16 = 645;
    /// You do not have the authority to modify the castle defender list.
    pub const YOU_DO_NOT_HAVE_THE_AUTHORITY_TO_MODIFY_THE_CASTLE_DEFENDER_LIST: i16 = 646;
    /// You do not have the authority to modify the siege time.
    pub const YOU_DO_NOT_HAVE_THE_AUTHORITY_TO_MODIFY_THE_SIEGE_TIME: i16 = 647;
    /// No more registrations may be accepted for the attacker side.
    pub const NO_MORE_REGISTRATIONS_MAY_BE_ACCEPTED_FOR_THE_ATTACKER_SIDE: i16 = 648;
    /// No more registrations may be accepted for the defender side.
    pub const NO_MORE_REGISTRATIONS_MAY_BE_ACCEPTED_FOR_THE_DEFENDER_SIDE: i16 = 649;
    /// You may not summon from your current location.
    pub const YOU_MAY_NOT_SUMMON_FROM_YOUR_CURRENT_LOCATION: i16 = 650;
    /// Place $s1 in the current location and direction. Do you wish to continue?
    pub const PLACE_S1_IN_THE_CURRENT_LOCATION_AND_DIRECTION_DO_YOU_WISH_TO_CONTINUE: i16 = 651;
    /// The target of the summoned monster is wrong.
    pub const THE_TARGET_OF_THE_SUMMONED_MONSTER_IS_WRONG: i16 = 652;
    /// You do not have the authority to position mercenaries.
    pub const YOU_DO_NOT_HAVE_THE_AUTHORITY_TO_POSITION_MERCENARIES: i16 = 653;
    /// You do not have the authority to cancel mercenary positioning.
    pub const YOU_DO_NOT_HAVE_THE_AUTHORITY_TO_CANCEL_MERCENARY_POSITIONING: i16 = 654;
    /// Mercenaries cannot be positioned here.
    pub const MERCENARIES_CANNOT_BE_POSITIONED_HERE: i16 = 655;
    /// This mercenary cannot be positioned anymore.
    pub const THIS_MERCENARY_CANNOT_BE_POSITIONED_ANYMORE: i16 = 656;
    /// Positioning cannot be done here because the distance between mercenaries is too short.
    pub const POSITIONING_CANNOT_BE_DONE_HERE_BECAUSE_THE_DISTANCE_BETWEEN_MERCENARIES_IS_TOO_SHORT: i16 = 657;
    /// This is not a mercenary of a castle that you own and so you cannot cancel its positioning.
    pub const THIS_IS_NOT_A_MERCENARY_OF_A_CASTLE_THAT_YOU_OWN_AND_SO_YOU_CANNOT_CANCEL_ITS_POSITIONING: i16 = 658;
    /// This is not the time for siege registration and so registrations cannot be accepted or rejected.
    pub const THIS_IS_NOT_THE_TIME_FOR_SIEGE_REGISTRATION_AND_SO_REGISTRATIONS_CANNOT_BE_ACCEPTED_OR_REJECTED: i16 = 659;
    /// This is not the time for siege registration and so registration and cancellation cannot be done.
    pub const THIS_IS_NOT_THE_TIME_FOR_SIEGE_REGISTRATION_AND_SO_REGISTRATION_AND_CANCELLATION_CANNOT_BE_DONE: i16 = 660;
    /// This character cannot be spoiled.
    pub const THIS_CHARACTER_CANNOT_BE_SPOILED: i16 = 661;
    /// The other player is rejecting friend invitations.
    pub const THE_OTHER_PLAYER_IS_REJECTING_FRIEND_INVITATIONS: i16 = 662;
    /// The siege time has been declared for $s. It is not possible to change the time after a siege time has been declared. Do you want to continue?
    pub const THE_SIEGE_TIME_HAS_BEEN_DECLARED_FOR_S_IT_IS_NOT_POSSIBLE_TO_CHANGE_THE_TIME_AFTER_A_SIEGE_TIME_HAS_BEEN_DECLARED_DO_YOU_WANT_TO_CONTINUE: i16 = 663;
    /// Please choose a person to receive.
    pub const PLEASE_CHOOSE_A_PERSON_TO_RECEIVE: i16 = 664;
    /// $s2 of $s1 alliance is applying for alliance war. Do you want to accept the challenge?
    pub const S2_OF_S1_ALLIANCE_IS_APPLYING_FOR_ALLIANCE_WAR_DO_YOU_WANT_TO_ACCEPT_THE_CHALLENGE:
        i16 = 665;
    /// A request for ceasefire has been received from $s1 alliance. Do you agree?
    pub const A_REQUEST_FOR_CEASEFIRE_HAS_BEEN_RECEIVED_FROM_S1_ALLIANCE_DO_YOU_AGREE: i16 = 666;
    /// You are registering on the attacking side of the $s1 siege. Do you want to continue?
    pub const YOU_ARE_REGISTERING_ON_THE_ATTACKING_SIDE_OF_THE_S1_SIEGE_DO_YOU_WANT_TO_CONTINUE:
        i16 = 667;
    /// You are registering on the defending side of the $s1 siege. Do you want to continue?
    pub const YOU_ARE_REGISTERING_ON_THE_DEFENDING_SIDE_OF_THE_S1_SIEGE_DO_YOU_WANT_TO_CONTINUE:
        i16 = 668;
    /// You are canceling your application to participate in the $s1 siege battle. Do you want to continue?
    pub const YOU_ARE_CANCELING_YOUR_APPLICATION_TO_PARTICIPATE_IN_THE_S1_SIEGE_BATTLE_DO_YOU_WANT_TO_CONTINUE: i16 = 669;
    /// You are refusing the registration of $s1 clan on the defending side. Do you want to continue?
    pub const YOU_ARE_REFUSING_THE_REGISTRATION_OF_S1_CLAN_ON_THE_DEFENDING_SIDE_DO_YOU_WANT_TO_CONTINUE: i16 = 670;
    /// You are agreeing to the registration of $s1 clan on the defending side. Do you want to continue?
    pub const YOU_ARE_AGREEING_TO_THE_REGISTRATION_OF_S1_CLAN_ON_THE_DEFENDING_SIDE_DO_YOU_WANT_TO_CONTINUE: i16 = 671;
    /// $s1 adena disappeared.
    pub const S1_ADENA_DISAPPEARED: i16 = 672;
    /// Only a clan leader whose clan is of level 2 or higher is allowed to participate in a clan hall auction.
    pub const ONLY_A_CLAN_LEADER_WHOSE_CLAN_IS_OF_LEVEL_2_OR_HIGHER_IS_ALLOWED_TO_PARTICIPATE_IN_A_CLAN_HALL_AUCTION: i16 = 673;
    /// It has not yet been seven days since canceling an auction.
    pub const IT_HAS_NOT_YET_BEEN_SEVEN_DAYS_SINCE_CANCELING_AN_AUCTION: i16 = 674;
    /// There are no clan halls up for auction.
    pub const THERE_ARE_NO_CLAN_HALLS_UP_FOR_AUCTION: i16 = 675;
    /// Since you have already submitted a bid, you are not allowed to participate in another auction at this time.
    pub const SINCE_YOU_HAVE_ALREADY_SUBMITTED_A_BID_YOU_ARE_NOT_ALLOWED_TO_PARTICIPATE_IN_ANOTHER_AUCTION_AT_THIS_TIME: i16 = 676;
    /// Your bid price must be higher than the minimum price that can be bid.
    pub const YOUR_BID_PRICE_MUST_BE_HIGHER_THAN_THE_MINIMUM_PRICE_THAT_CAN_BE_BID: i16 = 677;
    /// You have submitted a bid in the auction of $s1.
    pub const YOU_HAVE_SUBMITTED_A_BID_IN_THE_AUCTION_OF_S1: i16 = 678;
    /// You have canceled your bid.
    pub const YOU_HAVE_CANCELED_YOUR_BID: i16 = 679;
    /// You cannot participate in an auction.
    pub const YOU_CANNOT_PARTICIPATE_IN_AN_AUCTION: i16 = 680;
    /// The clan does not own a clan hall.
    pub const THE_CLAN_DOES_NOT_OWN_A_CLAN_HALL: i16 = 681;
    /// You are moving to another village. Do you want to continue?
    pub const YOU_ARE_MOVING_TO_ANOTHER_VILLAGE_DO_YOU_WANT_TO_CONTINUE: i16 = 682;
    /// There are no priority rights on a sweeper.
    pub const THERE_ARE_NO_PRIORITY_RIGHTS_ON_A_SWEEPER: i16 = 683;
    /// You cannot position mercenaries during a siege.
    pub const YOU_CANNOT_POSITION_MERCENARIES_DURING_A_SIEGE: i16 = 684;
    /// You cannot apply for clan war with a clan that belongs to the same alliance.
    pub const YOU_CANNOT_APPLY_FOR_CLAN_WAR_WITH_A_CLAN_THAT_BELONGS_TO_THE_SAME_ALLIANCE: i16 =
        685;
    /// You have received $s1 damage from the fire of magic.
    pub const YOU_HAVE_RECEIVED_S1_DAMAGE_FROM_THE_FIRE_OF_MAGIC: i16 = 686;
    /// You cannot move while frozen. Please wait.
    pub const YOU_CANNOT_MOVE_WHILE_FROZEN_PLEASE_WAIT: i16 = 687;
    /// The clan that owns the castle is automatically registered on the defending side.
    pub const THE_CLAN_THAT_OWNS_THE_CASTLE_IS_AUTOMATICALLY_REGISTERED_ON_THE_DEFENDING_SIDE: i16 =
        688;
    /// A clan that owns a castle cannot participate in another siege.
    pub const A_CLAN_THAT_OWNS_A_CASTLE_CANNOT_PARTICIPATE_IN_ANOTHER_SIEGE: i16 = 689;
    /// You cannot register on the attacking side because you are part of an alliance with the clan that owns the castle.
    pub const YOU_CANNOT_REGISTER_ON_THE_ATTACKING_SIDE_BECAUSE_YOU_ARE_PART_OF_AN_ALLIANCE_WITH_THE_CLAN_THAT_OWNS_THE_CASTLE: i16 = 690;
    /// $s1 clan is already a member of $s2 alliance.
    pub const S1_CLAN_IS_ALREADY_A_MEMBER_OF_S2_ALLIANCE: i16 = 691;
    /// The other party is frozen. Please wait a moment.
    pub const THE_OTHER_PARTY_IS_FROZEN_PLEASE_WAIT_A_MOMENT: i16 = 692;
    /// The package that arrived is in another warehouse.
    pub const THE_PACKAGE_THAT_ARRIVED_IS_IN_ANOTHER_WAREHOUSE: i16 = 693;
    /// No packages have arrived.
    pub const NO_PACKAGES_HAVE_ARRIVED: i16 = 694;
    /// You cannot set the name of the pet.
    pub const YOU_CANNOT_SET_THE_NAME_OF_THE_PET: i16 = 695;
    /// Your account is restricted for not paying your PC room usage fees.
    pub const YOUR_ACCOUNT_IS_RESTRICTED_FOR_NOT_PAYING_YOUR_PC_ROOM_USAGE_FEES: i16 = 696;
    /// The item enchant value is strange.
    pub const THE_ITEM_ENCHANT_VALUE_IS_STRANGE: i16 = 697;
    /// The price is different than the same item on the sales list.
    pub const THE_PRICE_IS_DIFFERENT_THAN_THE_SAME_ITEM_ON_THE_SALES_LIST: i16 = 698;
    /// Currently not purchasing.
    pub const CURRENTLY_NOT_PURCHASING: i16 = 699;
    /// The purchase is complete.
    pub const THE_PURCHASE_IS_COMPLETE: i16 = 700;
    /// You do not have enough required items.
    pub const YOU_DO_NOT_HAVE_ENOUGH_REQUIRED_ITEMS: i16 = 701;
    /// There are no GMs currently visible in the public list as they may be performing other functions at the moment.
    pub const THERE_ARE_NO_GMS_CURRENTLY_VISIBLE_IN_THE_PUBLIC_LIST_AS_THEY_MAY_BE_PERFORMING_OTHER_FUNCTIONS_AT_THE_MOMENT: i16 = 702;
    /// ======<GM List>======
    pub const GM_LIST: i16 = 703;
    /// GM : $s1
    pub const GM_S1: i16 = 704;
    /// You cannot exclude yourself.
    pub const YOU_CANNOT_EXCLUDE_YOURSELF: i16 = 705;
    /// You can only register up to 64 names on your exclude list.
    pub const YOU_CAN_ONLY_REGISTER_UP_TO_64_NAMES_ON_YOUR_EXCLUDE_LIST: i16 = 706;
    /// You cannot teleport to a village that is in a siege.
    pub const YOU_CANNOT_TELEPORT_TO_A_VILLAGE_THAT_IS_IN_A_SIEGE: i16 = 707;
    /// You do not have the right to use the castle warehouse.
    pub const YOU_DO_NOT_HAVE_THE_RIGHT_TO_USE_THE_CASTLE_WAREHOUSE: i16 = 708;
    /// You do not have the right to use the clan warehouse.
    pub const YOU_DO_NOT_HAVE_THE_RIGHT_TO_USE_THE_CLAN_WAREHOUSE: i16 = 709;
    /// Only clans of clan level 1 or higher can use a clan warehouse.
    pub const ONLY_CLANS_OF_CLAN_LEVEL_1_OR_HIGHER_CAN_USE_A_CLAN_WAREHOUSE: i16 = 710;
    /// The siege of $s1 has started.
    pub const THE_SIEGE_OF_S1_HAS_STARTED: i16 = 711;
    /// The siege of $s1 has finished.
    pub const THE_SIEGE_OF_S1_HAS_FINISHED: i16 = 712;
    /// $s1/$s2/$s3 $s4:$s5
    pub const S1_S2_S3_S4_S5: i16 = 713;
    /// A trap device has been tripped.
    pub const A_TRAP_DEVICE_HAS_BEEN_TRIPPED: i16 = 714;
    /// The trap device has been stopped.
    pub const THE_TRAP_DEVICE_HAS_BEEN_STOPPED: i16 = 715;
    /// If a base camp does not exist, resurrection is not possible.
    pub const IF_A_BASE_CAMP_DOES_NOT_EXIST_RESURRECTION_IS_NOT_POSSIBLE: i16 = 716;
    /// The guardian tower has been destroyed and resurrection is not possible.
    pub const THE_GUARDIAN_TOWER_HAS_BEEN_DESTROYED_AND_RESURRECTION_IS_NOT_POSSIBLE: i16 = 717;
    /// The castle gates cannot be opened and closed during a siege.
    pub const THE_CASTLE_GATES_CANNOT_BE_OPENED_AND_CLOSED_DURING_A_SIEGE: i16 = 718;
    /// You failed at mixing the item.
    pub const YOU_FAILED_AT_MIXING_THE_ITEM: i16 = 719;
    /// The purchase price is higher than the amount of money that you have and so you cannot open a personal store.
    pub const THE_PURCHASE_PRICE_IS_HIGHER_THAN_THE_AMOUNT_OF_MONEY_THAT_YOU_HAVE_AND_SO_YOU_CANNOT_OPEN_A_PERSONAL_STORE: i16 = 720;
    /// You cannot create an alliance while participating in a siege.
    pub const YOU_CANNOT_CREATE_AN_ALLIANCE_WHILE_PARTICIPATING_IN_A_SIEGE: i16 = 721;
    /// You cannot dissolve an alliance while an affiliated clan is participating in a siege battle.
    pub const YOU_CANNOT_DISSOLVE_AN_ALLIANCE_WHILE_AN_AFFILIATED_CLAN_IS_PARTICIPATING_IN_A_SIEGE_BATTLE: i16 = 722;
    /// The opposing clan is participating in a siege battle.
    pub const THE_OPPOSING_CLAN_IS_PARTICIPATING_IN_A_SIEGE_BATTLE: i16 = 723;
    /// You cannot leave while participating in a siege battle.
    pub const YOU_CANNOT_LEAVE_WHILE_PARTICIPATING_IN_A_SIEGE_BATTLE: i16 = 724;
    /// You cannot banish a clan from an alliance while the clan is participating in a siege.
    pub const YOU_CANNOT_BANISH_A_CLAN_FROM_AN_ALLIANCE_WHILE_THE_CLAN_IS_PARTICIPATING_IN_A_SIEGE: i16 = 725;
    /// The frozen condition has started. Please wait a moment.
    pub const THE_FROZEN_CONDITION_HAS_STARTED_PLEASE_WAIT_A_MOMENT: i16 = 726;
    /// The frozen condition was removed.
    pub const THE_FROZEN_CONDITION_WAS_REMOVED: i16 = 727;
    /// You cannot apply for dissolution again within seven days after a previous application for dissolution.
    pub const YOU_CANNOT_APPLY_FOR_DISSOLUTION_AGAIN_WITHIN_SEVEN_DAYS_AFTER_A_PREVIOUS_APPLICATION_FOR_DISSOLUTION: i16 = 728;
    /// That item cannot be discarded.
    pub const THAT_ITEM_CANNOT_BE_DISCARDED: i16 = 729;
    /// - You have submitted $s1 petition(s). - You may submit $s2 more petition(s) today.
    pub const YOU_HAVE_SUBMITTED_S1_PETITION_S_YOU_MAY_SUBMIT_S2_MORE_PETITION_S_TODAY: i16 = 730;
    /// A petition has been received by the GM on behalf of $s1. It is petition #$s2.
    pub const A_PETITION_HAS_BEEN_RECEIVED_BY_THE_GM_ON_BEHALF_OF_S1_IT_IS_PETITION_S2: i16 = 731;
    /// $s1 has received a request for a consultation with the GM.
    pub const S1_HAS_RECEIVED_A_REQUEST_FOR_A_CONSULTATION_WITH_THE_GM: i16 = 732;
    /// We have received $s1 petitions from you today and that is the maximum that you can submit in one day. You cannot submit any more petitions.
    pub const WE_HAVE_RECEIVED_S1_PETITIONS_FROM_YOU_TODAY_AND_THAT_IS_THE_MAXIMUM_THAT_YOU_CAN_SUBMIT_IN_ONE_DAY_YOU_CANNOT_SUBMIT_ANY_MORE_PETITIONS: i16 = 733;
    /// You failed at submitting a petition on behalf of someone else. $s1 already submitted a petition.
    pub const YOU_FAILED_AT_SUBMITTING_A_PETITION_ON_BEHALF_OF_SOMEONE_ELSE_S1_ALREADY_SUBMITTED_A_PETITION: i16 = 734;
    /// You failed at submitting a petition on behalf of $s1. The error is #$s2.
    pub const YOU_FAILED_AT_SUBMITTING_A_PETITION_ON_BEHALF_OF_S1_THE_ERROR_IS_S2: i16 = 735;
    /// The petition was canceled. You may submit $s1 more petition(s) today.
    pub const THE_PETITION_WAS_CANCELED_YOU_MAY_SUBMIT_S1_MORE_PETITION_S_TODAY: i16 = 736;
    /// You failed at submitting a petition on behalf of $s1.
    pub const YOU_FAILED_AT_SUBMITTING_A_PETITION_ON_BEHALF_OF_S1: i16 = 737;
    /// You have not submitted a petition.
    pub const YOU_HAVE_NOT_SUBMITTED_A_PETITION: i16 = 738;
    /// You failed at canceling a petition on behalf of $s1. The error code is $s2.
    pub const YOU_FAILED_AT_CANCELING_A_PETITION_ON_BEHALF_OF_S1_THE_ERROR_CODE_IS_S2: i16 = 739;
    /// $s1 participated in a petition chat at the request of the GM.
    pub const S1_PARTICIPATED_IN_A_PETITION_CHAT_AT_THE_REQUEST_OF_THE_GM: i16 = 740;
    /// You failed at adding $s1 to the petition chat. A petition has already been submitted.
    pub const YOU_FAILED_AT_ADDING_S1_TO_THE_PETITION_CHAT_A_PETITION_HAS_ALREADY_BEEN_SUBMITTED:
        i16 = 741;
    /// You failed at adding $s1 to the petition chat. The error code is $s2.
    pub const YOU_FAILED_AT_ADDING_S1_TO_THE_PETITION_CHAT_THE_ERROR_CODE_IS_S2: i16 = 742;
    /// $s1 left the petition chat.
    pub const S1_LEFT_THE_PETITION_CHAT: i16 = 743;
    /// You failed at removing $s1 from the petition chat. The error code is $s2.
    pub const YOU_FAILED_AT_REMOVING_S1_FROM_THE_PETITION_CHAT_THE_ERROR_CODE_IS_S2: i16 = 744;
    /// You are currently not in a petition chat.
    pub const YOU_ARE_CURRENTLY_NOT_IN_A_PETITION_CHAT: i16 = 745;
    /// It is not currently a petition.
    pub const IT_IS_NOT_CURRENTLY_A_PETITION: i16 = 746;
    /// If you need help, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const IF_YOU_NEED_HELP_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 747;
    /// The distance is too far and so the casting has been stopped.
    pub const THE_DISTANCE_IS_TOO_FAR_AND_SO_THE_CASTING_HAS_BEEN_STOPPED: i16 = 748;
    /// The effect of $s1 has been removed.
    pub const THE_EFFECT_OF_S1_HAS_BEEN_REMOVED: i16 = 749;
    /// There are no other skills to learn.
    pub const THERE_ARE_NO_OTHER_SKILLS_TO_LEARN: i16 = 750;
    /// As there is a conflict in the siege relationship with a clan in the alliance, you cannot invite that clan to the alliance.
    pub const AS_THERE_IS_A_CONFLICT_IN_THE_SIEGE_RELATIONSHIP_WITH_A_CLAN_IN_THE_ALLIANCE_YOU_CANNOT_INVITE_THAT_CLAN_TO_THE_ALLIANCE: i16 = 751;
    /// That name cannot be used.
    pub const THAT_NAME_CANNOT_BE_USED: i16 = 752;
    /// You cannot position mercenaries here.
    pub const YOU_CANNOT_POSITION_MERCENARIES_HERE: i16 = 753;
    /// There are $s1 hours and $s2 minutes left in this week's usage time.
    pub const THERE_ARE_S1_HOURS_AND_S2_MINUTES_LEFT_IN_THIS_WEEK_S_USAGE_TIME: i16 = 754;
    /// There are $s1 minutes left in this week's usage time.
    pub const THERE_ARE_S1_MINUTES_LEFT_IN_THIS_WEEK_S_USAGE_TIME: i16 = 755;
    /// This week's usage time has finished.
    pub const THIS_WEEK_S_USAGE_TIME_HAS_FINISHED: i16 = 756;
    /// There are $s1 hours and $s2 minutes left in the fixed use time.
    pub const THERE_ARE_S1_HOURS_AND_S2_MINUTES_LEFT_IN_THE_FIXED_USE_TIME: i16 = 757;
    /// There are $s1 hour(s) $s2 minute(s) left in this week's play time.
    pub const THERE_ARE_S1_HOUR_S_S2_MINUTE_S_LEFT_IN_THIS_WEEK_S_PLAY_TIME: i16 = 758;
    /// There are $s1 minutes left in this week's play time.
    pub const THERE_ARE_S1_MINUTES_LEFT_IN_THIS_WEEK_S_PLAY_TIME: i16 = 759;
    /// $s1 cannot join the clan because one day has not yet passed since he/she left another clan.
    pub const S1_CANNOT_JOIN_THE_CLAN_BECAUSE_ONE_DAY_HAS_NOT_YET_PASSED_SINCE_HE_SHE_LEFT_ANOTHER_CLAN: i16 = 760;
    /// $s1 clan cannot join the alliance because one day has not yet passed since it left another alliance.
    pub const S1_CLAN_CANNOT_JOIN_THE_ALLIANCE_BECAUSE_ONE_DAY_HAS_NOT_YET_PASSED_SINCE_IT_LEFT_ANOTHER_ALLIANCE: i16 = 761;
    /// $s1 rolled $s2 and $s3's eye came out.
    pub const S1_ROLLED_S2_AND_S3_S_EYE_CAME_OUT: i16 = 762;
    /// You failed at sending the package because you are too far from the warehouse.
    pub const YOU_FAILED_AT_SENDING_THE_PACKAGE_BECAUSE_YOU_ARE_TOO_FAR_FROM_THE_WAREHOUSE: i16 =
        763;
    /// You have been playing for an extended period of time. Please consider taking a break.
    pub const YOU_HAVE_BEEN_PLAYING_FOR_AN_EXTENDED_PERIOD_OF_TIME_PLEASE_CONSIDER_TAKING_A_BREAK: i16 = 764;
    /// GameGuard is already running. Please try running it again after rebooting.
    pub const GAMEGUARD_IS_ALREADY_RUNNING_PLEASE_TRY_RUNNING_IT_AGAIN_AFTER_REBOOTING: i16 = 765;
    /// There is a GameGuard initialization error. Please try running it again after rebooting.
    pub const THERE_IS_A_GAMEGUARD_INITIALIZATION_ERROR_PLEASE_TRY_RUNNING_IT_AGAIN_AFTER_REBOOTING: i16 = 766;
    /// The GameGuard file is damaged . Please reinstall GameGuard.
    pub const THE_GAMEGUARD_FILE_IS_DAMAGED_PLEASE_REINSTALL_GAMEGUARD: i16 = 767;
    /// A Windows system file is damaged. Please reinstall Internet Explorer.
    pub const A_WINDOWS_SYSTEM_FILE_IS_DAMAGED_PLEASE_REINSTALL_INTERNET_EXPLORER: i16 = 768;
    /// A hacking tool has been discovered. Please try playing again after closing unnecessary programs.
    pub const A_HACKING_TOOL_HAS_BEEN_DISCOVERED_PLEASE_TRY_PLAYING_AGAIN_AFTER_CLOSING_UNNECESSARY_PROGRAMS: i16 = 769;
    /// The GameGuard update was canceled. Please check your network connection status or firewall.
    pub const THE_GAMEGUARD_UPDATE_WAS_CANCELED_PLEASE_CHECK_YOUR_NETWORK_CONNECTION_STATUS_OR_FIREWALL: i16 = 770;
    /// The GameGuard update was canceled. Please try running it again after doing a virus scan or changing the settings in your PC management program.
    pub const THE_GAMEGUARD_UPDATE_WAS_CANCELED_PLEASE_TRY_RUNNING_IT_AGAIN_AFTER_DOING_A_VIRUS_SCAN_OR_CHANGING_THE_SETTINGS_IN_YOUR_PC_MANAGEMENT_PROGRAM: i16 = 771;
    /// There was a problem when running GameGuard.
    pub const THERE_WAS_A_PROBLEM_WHEN_RUNNING_GAMEGUARD: i16 = 772;
    /// The game or GameGuard files are damaged.
    pub const THE_GAME_OR_GAMEGUARD_FILES_ARE_DAMAGED: i16 = 773;
    /// Play time is no longer accumulating.
    pub const PLAY_TIME_IS_NO_LONGER_ACCUMULATING: i16 = 774;
    /// From here on, play time will be expended.
    pub const FROM_HERE_ON_PLAY_TIME_WILL_BE_EXPENDED: i16 = 775;
    /// The clan hall which was put up for auction has been awarded to $s1 clan.
    pub const THE_CLAN_HALL_WHICH_WAS_PUT_UP_FOR_AUCTION_HAS_BEEN_AWARDED_TO_S1_CLAN: i16 = 776;
    /// The clan hall which had been put up for auction was not sold and therefore has been re-listed.
    pub const THE_CLAN_HALL_WHICH_HAD_BEEN_PUT_UP_FOR_AUCTION_WAS_NOT_SOLD_AND_THEREFORE_HAS_BEEN_RE_LISTED: i16 = 777;
    /// You may not log out from this location.
    pub const YOU_MAY_NOT_LOG_OUT_FROM_THIS_LOCATION: i16 = 778;
    /// You may not restart in this location.
    pub const YOU_MAY_NOT_RESTART_IN_THIS_LOCATION: i16 = 779;
    /// Observation is only possible during a siege.
    pub const OBSERVATION_IS_ONLY_POSSIBLE_DURING_A_SIEGE: i16 = 780;
    /// Observers cannot participate.
    pub const OBSERVERS_CANNOT_PARTICIPATE: i16 = 781;
    /// You may not observe a siege with a pet or servitor summoned.
    pub const YOU_MAY_NOT_OBSERVE_A_SIEGE_WITH_A_PET_OR_SERVITOR_SUMMONED: i16 = 782;
    /// Lottery ticket sales have been temporarily suspended.
    pub const LOTTERY_TICKET_SALES_HAVE_BEEN_TEMPORARILY_SUSPENDED: i16 = 783;
    /// Tickets for the current lottery are no longer available.
    pub const TICKETS_FOR_THE_CURRENT_LOTTERY_ARE_NO_LONGER_AVAILABLE: i16 = 784;
    /// The results of lottery number $s1 have not yet been published.
    pub const THE_RESULTS_OF_LOTTERY_NUMBER_S1_HAVE_NOT_YET_BEEN_PUBLISHED: i16 = 785;
    /// Incorrect syntax.
    pub const INCORRECT_SYNTAX: i16 = 786;
    /// The tryouts are finished.
    pub const THE_TRYOUTS_ARE_FINISHED: i16 = 787;
    /// The finals are finished.
    pub const THE_FINALS_ARE_FINISHED: i16 = 788;
    /// The tryouts have begun.
    pub const THE_TRYOUTS_HAVE_BEGUN: i16 = 789;
    /// The finals have begun.
    pub const THE_FINALS_HAVE_BEGUN: i16 = 790;
    /// The final match is about to begin. Line up!
    pub const THE_FINAL_MATCH_IS_ABOUT_TO_BEGIN_LINE_UP: i16 = 791;
    /// The siege of the clan hall is finished.
    pub const THE_SIEGE_OF_THE_CLAN_HALL_IS_FINISHED: i16 = 792;
    /// The siege of the clan hall has begun.
    pub const THE_SIEGE_OF_THE_CLAN_HALL_HAS_BEGUN: i16 = 793;
    /// You are not authorized to do that.
    pub const YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT: i16 = 794;
    /// Only clan leaders are authorized to set rights.
    pub const ONLY_CLAN_LEADERS_ARE_AUTHORIZED_TO_SET_RIGHTS: i16 = 795;
    /// Your remaining observation time is $s1 minutes.
    pub const YOUR_REMAINING_OBSERVATION_TIME_IS_S1_MINUTES: i16 = 796;
    /// You may create up to 24 macros.
    pub const YOU_MAY_CREATE_UP_TO_24_MACROS: i16 = 797;
    /// Item registration is irreversible. Do you wish to continue?
    pub const ITEM_REGISTRATION_IS_IRREVERSIBLE_DO_YOU_WISH_TO_CONTINUE: i16 = 798;
    /// The observation time has expired.
    pub const THE_OBSERVATION_TIME_HAS_EXPIRED: i16 = 799;
    /// You are too late. The registration period is over.
    pub const YOU_ARE_TOO_LATE_THE_REGISTRATION_PERIOD_IS_OVER: i16 = 800;
    /// Registration for the clan hall siege is closed.
    pub const REGISTRATION_FOR_THE_CLAN_HALL_SIEGE_IS_CLOSED: i16 = 801;
    /// Petitions are not being accepted at this time. You may submit your petition after $s1 a.m./p.m.
    pub const PETITIONS_ARE_NOT_BEING_ACCEPTED_AT_THIS_TIME_YOU_MAY_SUBMIT_YOUR_PETITION_AFTER_S1_A_M_P_M: i16 = 802;
    /// Enter the specifics of your petition.
    pub const ENTER_THE_SPECIFICS_OF_YOUR_PETITION: i16 = 803;
    /// Select a type.
    pub const SELECT_A_TYPE: i16 = 804;
    /// Petitions are not being accepted at this time. You may submit your petition after $s1 a.m./p.m.
    pub const PETITIONS_ARE_NOT_BEING_ACCEPTED_AT_THIS_TIME_YOU_MAY_SUBMIT_YOUR_PETITION_AFTER_S1_A_M_P_M_2: i16 = 805;
    /// If you are trapped, try typing '/unstuck'.
    pub const IF_YOU_ARE_TRAPPED_TRY_TYPING_UNSTUCK: i16 = 806;
    /// This terrain is navigable. Prepare for transport to the nearest village.
    pub const THIS_TERRAIN_IS_NAVIGABLE_PREPARE_FOR_TRANSPORT_TO_THE_NEAREST_VILLAGE: i16 = 807;
    /// You are stuck. You may submit a petition by typing '/gm'.
    pub const YOU_ARE_STUCK_YOU_MAY_SUBMIT_A_PETITION_BY_TYPING_GM: i16 = 808;
    /// You are stuck. You will be transported to the nearest village in five minutes.
    pub const YOU_ARE_STUCK_YOU_WILL_BE_TRANSPORTED_TO_THE_NEAREST_VILLAGE_IN_FIVE_MINUTES: i16 =
        809;
    /// Invalid macro. Refer to the Help file for instructions.
    pub const INVALID_MACRO_REFER_TO_THE_HELP_FILE_FOR_INSTRUCTIONS: i16 = 810;
    /// You will be moved to ($s1). Do you wish to continue?
    pub const YOU_WILL_BE_MOVED_TO_S1_DO_YOU_WISH_TO_CONTINUE: i16 = 811;
    /// The secret trap has inflicted $s1 damage on you.
    pub const THE_SECRET_TRAP_HAS_INFLICTED_S1_DAMAGE_ON_YOU: i16 = 812;
    /// You have been poisoned by a Secret Trap.
    pub const YOU_HAVE_BEEN_POISONED_BY_A_SECRET_TRAP: i16 = 813;
    /// Your speed has been decreased by a Secret Trap.
    pub const YOUR_SPEED_HAS_BEEN_DECREASED_BY_A_SECRET_TRAP: i16 = 814;
    /// The tryouts are about to begin. Line up!
    pub const THE_TRYOUTS_ARE_ABOUT_TO_BEGIN_LINE_UP: i16 = 815;
    /// Tickets are now available for Monster Race $s1!
    pub const TICKETS_ARE_NOW_AVAILABLE_FOR_MONSTER_RACE_S1: i16 = 816;
    /// Now selling tickets for Monster Race $s1!
    pub const NOW_SELLING_TICKETS_FOR_MONSTER_RACE_S1: i16 = 817;
    /// Ticket sales for the Monster Race will end in $s1 minute(s).
    pub const TICKET_SALES_FOR_THE_MONSTER_RACE_WILL_END_IN_S1_MINUTE_S: i16 = 818;
    /// Tickets sales are closed for Monster Race $s1. Odds are posted.
    pub const TICKETS_SALES_ARE_CLOSED_FOR_MONSTER_RACE_S1_ODDS_ARE_POSTED: i16 = 819;
    /// Monster Race $s2 will begin in $s1 minute(s)!
    pub const MONSTER_RACE_S2_WILL_BEGIN_IN_S1_MINUTE_S: i16 = 820;
    /// Monster Race $s1 will begin in 30 seconds!
    pub const MONSTER_RACE_S1_WILL_BEGIN_IN_30_SECONDS: i16 = 821;
    /// Monster Race $s1 is about to begin! Countdown in five seconds!
    pub const MONSTER_RACE_S1_IS_ABOUT_TO_BEGIN_COUNTDOWN_IN_FIVE_SECONDS: i16 = 822;
    /// The race will begin in $s1 second(s)!
    pub const THE_RACE_WILL_BEGIN_IN_S1_SECOND_S: i16 = 823;
    /// They're off!
    pub const THEY_RE_OFF: i16 = 824;
    /// Monster Race $s1 is finished!
    pub const MONSTER_RACE_S1_IS_FINISHED: i16 = 825;
    /// First prize goes to the player in lane $s1. Second prize goes to the player in lane $s2.
    pub const FIRST_PRIZE_GOES_TO_THE_PLAYER_IN_LANE_S1_SECOND_PRIZE_GOES_TO_THE_PLAYER_IN_LANE_S2: i16 = 826;
    /// You may not impose a block on a GM.
    pub const YOU_MAY_NOT_IMPOSE_A_BLOCK_ON_A_GM: i16 = 827;
    /// Are you sure you wish to delete the $s1 macro?
    pub const ARE_YOU_SURE_YOU_WISH_TO_DELETE_THE_S1_MACRO: i16 = 828;
    /// You cannot recommend yourself.
    pub const YOU_CANNOT_RECOMMEND_YOURSELF: i16 = 829;
    /// You have recommended $s1. You are authorized to make $s2 more recommendations.
    pub const YOU_HAVE_RECOMMENDED_S1_YOU_ARE_AUTHORIZED_TO_MAKE_S2_MORE_RECOMMENDATIONS: i16 = 830;
    /// You have been recommended by $s1.
    pub const YOU_HAVE_BEEN_RECOMMENDED_BY_S1: i16 = 831;
    /// That character has already been recommended.
    pub const THAT_CHARACTER_HAS_ALREADY_BEEN_RECOMMENDED: i16 = 832;
    /// You are not authorized to make further recommendations at this time. You will receive more recommendation credits each day at 1 p.m.
    pub const YOU_ARE_NOT_AUTHORIZED_TO_MAKE_FURTHER_RECOMMENDATIONS_AT_THIS_TIME_YOU_WILL_RECEIVE_MORE_RECOMMENDATION_CREDITS_EACH_DAY_AT_1_P_M: i16 = 833;
    /// $s1 has rolled $s2.
    pub const S1_HAS_ROLLED_S2: i16 = 834;
    /// You may not throw the dice at this time. Try again later.
    pub const YOU_MAY_NOT_THROW_THE_DICE_AT_THIS_TIME_TRY_AGAIN_LATER: i16 = 835;
    /// You have exceeded your inventory volume limit and cannot take this item.
    pub const YOU_HAVE_EXCEEDED_YOUR_INVENTORY_VOLUME_LIMIT_AND_CANNOT_TAKE_THIS_ITEM: i16 = 836;
    /// Macro descriptions may contain up to 32 characters.
    pub const MACRO_DESCRIPTIONS_MAY_CONTAIN_UP_TO_32_CHARACTERS: i16 = 837;
    /// Enter the name of the macro.
    pub const ENTER_THE_NAME_OF_THE_MACRO: i16 = 838;
    /// That name is already assigned to another macro.
    pub const THAT_NAME_IS_ALREADY_ASSIGNED_TO_ANOTHER_MACRO: i16 = 839;
    /// That recipe is already registered.
    pub const THAT_RECIPE_IS_ALREADY_REGISTERED: i16 = 840;
    /// No further recipes may be registered.
    pub const NO_FURTHER_RECIPES_MAY_BE_REGISTERED: i16 = 841;
    /// You are not authorized to register a recipe.
    pub const YOU_ARE_NOT_AUTHORIZED_TO_REGISTER_A_RECIPE: i16 = 842;
    /// The siege of $s1 is finished.
    pub const THE_SIEGE_OF_S1_IS_FINISHED: i16 = 843;
    /// The siege to conquer $s1 has begun.
    pub const THE_SIEGE_TO_CONQUER_S1_HAS_BEGUN: i16 = 844;
    /// The deadline to register for the siege of $s1 has passed.
    pub const THE_DEADLINE_TO_REGISTER_FOR_THE_SIEGE_OF_S1_HAS_PASSED: i16 = 845;
    /// The siege of $s1 has been canceled due to lack of interest.
    pub const THE_SIEGE_OF_S1_HAS_BEEN_CANCELED_DUE_TO_LACK_OF_INTEREST: i16 = 846;
    /// A clan that owns a clan hall may not participate in a clan hall siege.
    pub const A_CLAN_THAT_OWNS_A_CLAN_HALL_MAY_NOT_PARTICIPATE_IN_A_CLAN_HALL_SIEGE: i16 = 847;
    /// $s1 has been deleted.
    pub const S1_HAS_BEEN_DELETED: i16 = 848;
    /// $s1 cannot be found.
    pub const S1_CANNOT_BE_FOUND: i16 = 849;
    /// $s1 already exists.
    pub const S1_ALREADY_EXISTS_2: i16 = 850;
    /// $s1 has been added.
    pub const S1_HAS_BEEN_ADDED: i16 = 851;
    /// The recipe is incorrect.
    pub const THE_RECIPE_IS_INCORRECT: i16 = 852;
    /// You may not alter your recipe book while engaged in manufacturing.
    pub const YOU_MAY_NOT_ALTER_YOUR_RECIPE_BOOK_WHILE_ENGAGED_IN_MANUFACTURING: i16 = 853;
    /// You are missing $s2 $s1 required to create that.
    pub const YOU_ARE_MISSING_S2_S1_REQUIRED_TO_CREATE_THAT: i16 = 854;
    /// $s1 clan has defeated $s2.
    pub const S1_CLAN_HAS_DEFEATED_S2: i16 = 855;
    /// The siege of $s1 has ended in a draw.
    pub const THE_SIEGE_OF_S1_HAS_ENDED_IN_A_DRAW: i16 = 856;
    /// $s1 clan has won in the preliminary match of $s2.
    pub const S1_CLAN_HAS_WON_IN_THE_PRELIMINARY_MATCH_OF_S2: i16 = 857;
    /// The preliminary match of $s1 has ended in a draw.
    pub const THE_PRELIMINARY_MATCH_OF_S1_HAS_ENDED_IN_A_DRAW: i16 = 858;
    /// Please register a recipe.
    pub const PLEASE_REGISTER_A_RECIPE: i16 = 859;
    /// You may not build your headquarters in close proximity to another headquarters.
    pub const YOU_MAY_NOT_BUILD_YOUR_HEADQUARTERS_IN_CLOSE_PROXIMITY_TO_ANOTHER_HEADQUARTERS: i16 =
        860;
    /// You have exceeded the maximum number of memos.
    pub const YOU_HAVE_EXCEEDED_THE_MAXIMUM_NUMBER_OF_MEMOS: i16 = 861;
    /// Odds are not posted until ticket sales have closed.
    pub const ODDS_ARE_NOT_POSTED_UNTIL_TICKET_SALES_HAVE_CLOSED: i16 = 862;
    /// You feel the energy of fire.
    pub const YOU_FEEL_THE_ENERGY_OF_FIRE: i16 = 863;
    /// You feel the energy of water.
    pub const YOU_FEEL_THE_ENERGY_OF_WATER: i16 = 864;
    /// You feel the energy of wind.
    pub const YOU_FEEL_THE_ENERGY_OF_WIND: i16 = 865;
    /// You may no longer gather energy.
    pub const YOU_MAY_NO_LONGER_GATHER_ENERGY: i16 = 866;
    /// The energy is depleted.
    pub const THE_ENERGY_IS_DEPLETED: i16 = 867;
    /// The energy of fire has been delivered.
    pub const THE_ENERGY_OF_FIRE_HAS_BEEN_DELIVERED: i16 = 868;
    /// The energy of water has been delivered.
    pub const THE_ENERGY_OF_WATER_HAS_BEEN_DELIVERED: i16 = 869;
    /// The energy of wind has been delivered.
    pub const THE_ENERGY_OF_WIND_HAS_BEEN_DELIVERED: i16 = 870;
    /// The seed has been sown.
    pub const THE_SEED_HAS_BEEN_SOWN: i16 = 871;
    /// This seed may not be sown here.
    pub const THIS_SEED_MAY_NOT_BE_SOWN_HERE: i16 = 872;
    /// That character does not exist.
    pub const THAT_CHARACTER_DOES_NOT_EXIST: i16 = 873;
    /// The capacity of the warehouse has been exceeded.
    pub const THE_CAPACITY_OF_THE_WAREHOUSE_HAS_BEEN_EXCEEDED: i16 = 874;
    /// The transport of the cargo has been canceled.
    pub const THE_TRANSPORT_OF_THE_CARGO_HAS_BEEN_CANCELED: i16 = 875;
    /// The cargo was not delivered.
    pub const THE_CARGO_WAS_NOT_DELIVERED: i16 = 876;
    /// The symbol has been added.
    pub const THE_SYMBOL_HAS_BEEN_ADDED: i16 = 877;
    /// The symbol has been deleted.
    pub const THE_SYMBOL_HAS_BEEN_DELETED: i16 = 878;
    /// The manor system is currently under maintenance.
    pub const THE_MANOR_SYSTEM_IS_CURRENTLY_UNDER_MAINTENANCE: i16 = 879;
    /// The transaction is complete.
    pub const THE_TRANSACTION_IS_COMPLETE: i16 = 880;
    /// There is a discrepancy on the invoice.
    pub const THERE_IS_A_DISCREPANCY_ON_THE_INVOICE: i16 = 881;
    /// The seed quantity is incorrect.
    pub const THE_SEED_QUANTITY_IS_INCORRECT: i16 = 882;
    /// The seed information is incorrect.
    pub const THE_SEED_INFORMATION_IS_INCORRECT: i16 = 883;
    /// The manor information has been updated.
    pub const THE_MANOR_INFORMATION_HAS_BEEN_UPDATED: i16 = 884;
    /// The number of crops is incorrect.
    pub const THE_NUMBER_OF_CROPS_IS_INCORRECT: i16 = 885;
    /// The crops are priced incorrectly.
    pub const THE_CROPS_ARE_PRICED_INCORRECTLY: i16 = 886;
    /// The type is incorrect.
    pub const THE_TYPE_IS_INCORRECT: i16 = 887;
    /// No crops can be purchased at this time.
    pub const NO_CROPS_CAN_BE_PURCHASED_AT_THIS_TIME: i16 = 888;
    /// The seed was successfully sown.
    pub const THE_SEED_WAS_SUCCESSFULLY_SOWN: i16 = 889;
    /// The seed was not sown.
    pub const THE_SEED_WAS_NOT_SOWN: i16 = 890;
    /// You are not authorized to harvest.
    pub const YOU_ARE_NOT_AUTHORIZED_TO_HARVEST: i16 = 891;
    /// The harvest has failed.
    pub const THE_HARVEST_HAS_FAILED: i16 = 892;
    /// The harvest failed because the seed was not sown.
    pub const THE_HARVEST_FAILED_BECAUSE_THE_SEED_WAS_NOT_SOWN: i16 = 893;
    /// Up to $s1 recipes can be registered.
    pub const UP_TO_S1_RECIPES_CAN_BE_REGISTERED: i16 = 894;
    /// No recipes have been registered.
    pub const NO_RECIPES_HAVE_BEEN_REGISTERED: i16 = 895;
    /// Quest recipes can not be registered.
    pub const QUEST_RECIPES_CAN_NOT_BE_REGISTERED: i16 = 896;
    /// The fee to create the item is incorrect.
    pub const THE_FEE_TO_CREATE_THE_ITEM_IS_INCORRECT: i16 = 897;
    /// Only characters of level 10 or above are authorized to make recommendations.
    pub const ONLY_CHARACTERS_OF_LEVEL_10_OR_ABOVE_ARE_AUTHORIZED_TO_MAKE_RECOMMENDATIONS: i16 =
        898;
    /// The symbol cannot be drawn.
    pub const THE_SYMBOL_CANNOT_BE_DRAWN: i16 = 899;
    /// No slot exists to draw the symbol.
    pub const NO_SLOT_EXISTS_TO_DRAW_THE_SYMBOL: i16 = 900;
    /// The symbol information cannot be found.
    pub const THE_SYMBOL_INFORMATION_CANNOT_BE_FOUND: i16 = 901;
    /// The number of items is incorrect.
    pub const THE_NUMBER_OF_ITEMS_IS_INCORRECT: i16 = 902;
    /// You may not submit a petition while frozen. Be patient.
    pub const YOU_MAY_NOT_SUBMIT_A_PETITION_WHILE_FROZEN_BE_PATIENT: i16 = 903;
    /// Items cannot be discarded while in private store status.
    pub const ITEMS_CANNOT_BE_DISCARDED_WHILE_IN_PRIVATE_STORE_STATUS: i16 = 904;
    /// The current score for the Humans is $s1.
    pub const THE_CURRENT_SCORE_FOR_THE_HUMANS_IS_S1: i16 = 905;
    /// The current score for the Elves is $s1.
    pub const THE_CURRENT_SCORE_FOR_THE_ELVES_IS_S1: i16 = 906;
    /// The current score for the Dark Elves is $s1.
    pub const THE_CURRENT_SCORE_FOR_THE_DARK_ELVES_IS_S1: i16 = 907;
    /// The current score for the Orcs is $s1.
    pub const THE_CURRENT_SCORE_FOR_THE_ORCS_IS_S1: i16 = 908;
    /// The current score for the Dwarves is $s1.
    pub const THE_CURRENT_SCORE_FOR_THE_DWARVES_IS_S1: i16 = 909;
    /// Current location : $s1, $s2, $s3 (Near Talking Island Village)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_TALKING_ISLAND_VILLAGE: i16 = 910;
    /// Current location : $s1, $s2, $s3 (Near Gludin Village)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_GLUDIN_VILLAGE: i16 = 911;
    /// Current location : $s1, $s2, $s3 (Near the Town of Gludio)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_THE_TOWN_OF_GLUDIO: i16 = 912;
    /// Current location : $s1, $s2, $s3 (Near the Neutral Zone)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_THE_NEUTRAL_ZONE: i16 = 913;
    /// Current location : $s1, $s2, $s3 (Near the Elven Village)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_THE_ELVEN_VILLAGE: i16 = 914;
    /// Current location : $s1, $s2, $s3 (Near the Dark Elf Village)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_THE_DARK_ELF_VILLAGE: i16 = 915;
    /// Current location : $s1, $s2, $s3 (Near the Town of Dion)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_THE_TOWN_OF_DION: i16 = 916;
    /// Current location : $s1, $s2, $s3 (Near the Floran Village)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_THE_FLORAN_VILLAGE: i16 = 917;
    /// Current location : $s1, $s2, $s3 (Near the Town of Giran)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_THE_TOWN_OF_GIRAN: i16 = 918;
    /// Current location : $s1, $s2, $s3 (Near Giran Harbor)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_GIRAN_HARBOR: i16 = 919;
    /// Current location : $s1, $s2, $s3 (Near the Orc Village)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_THE_ORC_VILLAGE: i16 = 920;
    /// Current location : $s1, $s2, $s3 (Near the Dwarven Village)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_THE_DWARVEN_VILLAGE: i16 = 921;
    /// Current location : $s1, $s2, $s3 (Near the Town of Oren)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_THE_TOWN_OF_OREN: i16 = 922;
    /// Current location : $s1, $s2, $s3 (Near Hunters Village)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_HUNTERS_VILLAGE: i16 = 923;
    /// Current location : $s1, $s2, $s3 (Near Aden Castle Town)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_ADEN_CASTLE_TOWN: i16 = 924;
    /// Current location : $s1, $s2, $s3 (Near the Coliseum)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_THE_COLISEUM: i16 = 925;
    /// Current location : $s1, $s2, $s3 (Near Heine)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_HEINE: i16 = 926;
    /// The current time is $s1:$s2 in the day.
    pub const THE_CURRENT_TIME_IS_S1_S2_IN_THE_DAY: i16 = 927;
    /// The current time is $s1:$s2 in the night.
    pub const THE_CURRENT_TIME_IS_S1_S2_IN_THE_NIGHT: i16 = 928;
    /// No compensation was given for the farm products.
    pub const NO_COMPENSATION_WAS_GIVEN_FOR_THE_FARM_PRODUCTS: i16 = 929;
    /// Lottery tickets are not currently being sold.
    pub const LOTTERY_TICKETS_ARE_NOT_CURRENTLY_BEING_SOLD: i16 = 930;
    /// The winning lottery ticket number has not yet been announced.
    pub const THE_WINNING_LOTTERY_TICKET_NUMBER_HAS_NOT_YET_BEEN_ANNOUNCED: i16 = 931;
    /// You cannot chat locally while observing.
    pub const YOU_CANNOT_CHAT_LOCALLY_WHILE_OBSERVING: i16 = 932;
    /// The seed pricing greatly differs from standard seed prices.
    pub const THE_SEED_PRICING_GREATLY_DIFFERS_FROM_STANDARD_SEED_PRICES: i16 = 933;
    /// It is a deleted recipe.
    pub const IT_IS_A_DELETED_RECIPE: i16 = 934;
    /// The amount is not sufficient and so the manor is not in operation.
    pub const THE_AMOUNT_IS_NOT_SUFFICIENT_AND_SO_THE_MANOR_IS_NOT_IN_OPERATION: i16 = 935;
    /// Use $s1.
    pub const USE_S1: i16 = 936;
    /// Currently preparing for private workshop.
    pub const CURRENTLY_PREPARING_FOR_PRIVATE_WORKSHOP: i16 = 937;
    /// The community server is currently offline.
    pub const THE_COMMUNITY_SERVER_IS_CURRENTLY_OFFLINE: i16 = 938;
    /// You cannot exchange while blocking everything.
    pub const YOU_CANNOT_EXCHANGE_WHILE_BLOCKING_EVERYTHING: i16 = 939;
    /// $s1 is blocking everything.
    pub const S1_IS_BLOCKING_EVERYTHING: i16 = 940;
    /// Restart at Talking Island Village.
    pub const RESTART_AT_TALKING_ISLAND_VILLAGE: i16 = 941;
    /// Restart at Gludin Village.
    pub const RESTART_AT_GLUDIN_VILLAGE: i16 = 942;
    /// Restart at the Town of Gludin.
    pub const RESTART_AT_THE_TOWN_OF_GLUDIN: i16 = 943;
    /// Restart at the Neutral Zone.
    pub const RESTART_AT_THE_NEUTRAL_ZONE: i16 = 944;
    /// Restart at the Elven Village.
    pub const RESTART_AT_THE_ELVEN_VILLAGE: i16 = 945;
    /// Restart at the Dark Elf Village.
    pub const RESTART_AT_THE_DARK_ELF_VILLAGE: i16 = 946;
    /// Restart at the Town of Dion.
    pub const RESTART_AT_THE_TOWN_OF_DION: i16 = 947;
    /// Restart at Floran Village.
    pub const RESTART_AT_FLORAN_VILLAGE: i16 = 948;
    /// Restart at the Town of Giran.
    pub const RESTART_AT_THE_TOWN_OF_GIRAN: i16 = 949;
    /// Restart at Giran Harbor.
    pub const RESTART_AT_GIRAN_HARBOR: i16 = 950;
    /// Restart at the Orc Village.
    pub const RESTART_AT_THE_ORC_VILLAGE: i16 = 951;
    /// Restart at the Dwarven Village.
    pub const RESTART_AT_THE_DWARVEN_VILLAGE: i16 = 952;
    /// Restart at the Town of Oren.
    pub const RESTART_AT_THE_TOWN_OF_OREN: i16 = 953;
    /// Restart at Hunters Village.
    pub const RESTART_AT_HUNTERS_VILLAGE: i16 = 954;
    /// Restart at the Town of Aden.
    pub const RESTART_AT_THE_TOWN_OF_ADEN: i16 = 955;
    /// Restart at the Coliseum.
    pub const RESTART_AT_THE_COLISEUM: i16 = 956;
    /// Restart at Heine.
    pub const RESTART_AT_HEINE: i16 = 957;
    /// Items cannot be discarded or destroyed while operating a private store or workshop.
    pub const ITEMS_CANNOT_BE_DISCARDED_OR_DESTROYED_WHILE_OPERATING_A_PRIVATE_STORE_OR_WORKSHOP:
        i16 = 958;
    /// $s1 (*$s2) manufactured successfully.
    pub const S1_S2_MANUFACTURED_SUCCESSFULLY: i16 = 959;
    /// $s1 manufacturing failure.
    pub const S1_MANUFACTURING_FAILURE: i16 = 960;
    /// You are now blocking everything.
    pub const YOU_ARE_NOW_BLOCKING_EVERYTHING: i16 = 961;
    /// You are no longer blocking everything.
    pub const YOU_ARE_NO_LONGER_BLOCKING_EVERYTHING: i16 = 962;
    /// Please determine the manufacturing price.
    pub const PLEASE_DETERMINE_THE_MANUFACTURING_PRICE: i16 = 963;
    /// Chatting is prohibited for one minute.
    pub const CHATTING_IS_PROHIBITED_FOR_ONE_MINUTE: i16 = 964;
    /// The chatting prohibition has been removed.
    pub const THE_CHATTING_PROHIBITION_HAS_BEEN_REMOVED: i16 = 965;
    /// Chatting is currently prohibited. If you try to chat before the prohibition is removed, the prohibition time will become even longer.
    pub const CHATTING_IS_CURRENTLY_PROHIBITED_IF_YOU_TRY_TO_CHAT_BEFORE_THE_PROHIBITION_IS_REMOVED_THE_PROHIBITION_TIME_WILL_BECOME_EVEN_LONGER: i16 = 966;
    /// Do you accept the party invitation from $s1? (Item distribution: Random including spoil)
    pub const DO_YOU_ACCEPT_THE_PARTY_INVITATION_FROM_S1_ITEM_DISTRIBUTION_RANDOM_INCLUDING_SPOIL: i16 = 967;
    /// Do you accept the party invitation from $s1? (Item distribution: By turn)
    pub const DO_YOU_ACCEPT_THE_PARTY_INVITATION_FROM_S1_ITEM_DISTRIBUTION_BY_TURN: i16 = 968;
    /// Do you accept the party invitation from $s1? (Item distribution: By turn including spoil)
    pub const DO_YOU_ACCEPT_THE_PARTY_INVITATION_FROM_S1_ITEM_DISTRIBUTION_BY_TURN_INCLUDING_SPOIL: i16 = 969;
    /// $s2's MP has been drained by $s1.
    pub const S2_S_MP_HAS_BEEN_DRAINED_BY_S1: i16 = 970;
    /// Petitions cannot exceed 255 characters.
    pub const PETITIONS_CANNOT_EXCEED_255_CHARACTERS: i16 = 971;
    /// This pet cannot use this item.
    pub const THIS_PET_CANNOT_USE_THIS_ITEM: i16 = 972;
    /// Please input no more than the number you have.
    pub const PLEASE_INPUT_NO_MORE_THAN_THE_NUMBER_YOU_HAVE: i16 = 973;
    /// The soul crystal succeeded in absorbing a soul.
    pub const THE_SOUL_CRYSTAL_SUCCEEDED_IN_ABSORBING_A_SOUL: i16 = 974;
    /// The soul crystal was not able to absorb a soul.
    pub const THE_SOUL_CRYSTAL_WAS_NOT_ABLE_TO_ABSORB_A_SOUL: i16 = 975;
    /// The soul crystal broke because it was not able to endure the soul energy.
    pub const THE_SOUL_CRYSTAL_BROKE_BECAUSE_IT_WAS_NOT_ABLE_TO_ENDURE_THE_SOUL_ENERGY: i16 = 976;
    /// The soul crystals caused resonation and failed at absorbing a soul.
    pub const THE_SOUL_CRYSTALS_CAUSED_RESONATION_AND_FAILED_AT_ABSORBING_A_SOUL: i16 = 977;
    /// The soul crystal is refusing to absorb a soul.
    pub const THE_SOUL_CRYSTAL_IS_REFUSING_TO_ABSORB_A_SOUL: i16 = 978;
    /// The ferry arrived at Talking Island Harbor.
    pub const THE_FERRY_ARRIVED_AT_TALKING_ISLAND_HARBOR: i16 = 979;
    /// The ferry will leave for Gludin Harbor after anchoring for ten minutes.
    pub const THE_FERRY_WILL_LEAVE_FOR_GLUDIN_HARBOR_AFTER_ANCHORING_FOR_TEN_MINUTES: i16 = 980;
    /// The ferry will leave for Gludin Harbor in five minutes.
    pub const THE_FERRY_WILL_LEAVE_FOR_GLUDIN_HARBOR_IN_FIVE_MINUTES: i16 = 981;
    /// The ferry will leave for Gludin Harbor in one minute.
    pub const THE_FERRY_WILL_LEAVE_FOR_GLUDIN_HARBOR_IN_ONE_MINUTE: i16 = 982;
    /// Those wishing to ride should make haste to get on.
    pub const THOSE_WISHING_TO_RIDE_SHOULD_MAKE_HASTE_TO_GET_ON: i16 = 983;
    /// The ferry will be leaving soon for Gludin Harbor.
    pub const THE_FERRY_WILL_BE_LEAVING_SOON_FOR_GLUDIN_HARBOR: i16 = 984;
    /// The ferry is leaving for Gludin Harbor.
    pub const THE_FERRY_IS_LEAVING_FOR_GLUDIN_HARBOR: i16 = 985;
    /// The ferry has arrived at Gludin Harbor.
    pub const THE_FERRY_HAS_ARRIVED_AT_GLUDIN_HARBOR: i16 = 986;
    /// The ferry will leave for Talking Island Harbor after anchoring for ten minutes.
    pub const THE_FERRY_WILL_LEAVE_FOR_TALKING_ISLAND_HARBOR_AFTER_ANCHORING_FOR_TEN_MINUTES: i16 =
        987;
    /// The ferry will leave for Talking Island Harbor in five minutes.
    pub const THE_FERRY_WILL_LEAVE_FOR_TALKING_ISLAND_HARBOR_IN_FIVE_MINUTES: i16 = 988;
    /// The ferry will leave for Talking Island Harbor in one minute.
    pub const THE_FERRY_WILL_LEAVE_FOR_TALKING_ISLAND_HARBOR_IN_ONE_MINUTE: i16 = 989;
    /// The ferry will be leaving soon for Talking Island Harbor.
    pub const THE_FERRY_WILL_BE_LEAVING_SOON_FOR_TALKING_ISLAND_HARBOR: i16 = 990;
    /// The ferry is leaving for Talking Island Harbor.
    pub const THE_FERRY_IS_LEAVING_FOR_TALKING_ISLAND_HARBOR: i16 = 991;
    /// The ferry has arrived at Giran Harbor.
    pub const THE_FERRY_HAS_ARRIVED_AT_GIRAN_HARBOR: i16 = 992;
    /// The ferry will leave for Giran Harbor after anchoring for ten minutes.
    pub const THE_FERRY_WILL_LEAVE_FOR_GIRAN_HARBOR_AFTER_ANCHORING_FOR_TEN_MINUTES: i16 = 993;
    /// The ferry will leave for Giran Harbor in five minutes.
    pub const THE_FERRY_WILL_LEAVE_FOR_GIRAN_HARBOR_IN_FIVE_MINUTES: i16 = 994;
    /// The ferry will leave for Giran Harbor in one minute.
    pub const THE_FERRY_WILL_LEAVE_FOR_GIRAN_HARBOR_IN_ONE_MINUTE: i16 = 995;
    /// The ferry will be leaving soon for Giran Harbor.
    pub const THE_FERRY_WILL_BE_LEAVING_SOON_FOR_GIRAN_HARBOR: i16 = 996;
    /// The ferry is leaving for Giran Harbor.
    pub const THE_FERRY_IS_LEAVING_FOR_GIRAN_HARBOR: i16 = 997;
    /// The Innadril pleasure boat has arrived. It will anchor for ten minutes.
    pub const THE_INNADRIL_PLEASURE_BOAT_HAS_ARRIVED_IT_WILL_ANCHOR_FOR_TEN_MINUTES: i16 = 998;
    /// The Innadril pleasure boat will leave in five minutes.
    pub const THE_INNADRIL_PLEASURE_BOAT_WILL_LEAVE_IN_FIVE_MINUTES: i16 = 999;
    /// The Innadril pleasure boat will leave in one minute.
    pub const THE_INNADRIL_PLEASURE_BOAT_WILL_LEAVE_IN_ONE_MINUTE: i16 = 1000;
    /// The Innadril pleasure boat will be leaving soon.
    pub const THE_INNADRIL_PLEASURE_BOAT_WILL_BE_LEAVING_SOON: i16 = 1001;
    /// The Innadril pleasure boat is leaving.
    pub const THE_INNADRIL_PLEASURE_BOAT_IS_LEAVING: i16 = 1002;
    /// Cannot process a monster race ticket.
    pub const CANNOT_PROCESS_A_MONSTER_RACE_TICKET: i16 = 1003;
    /// You have registered for a clan hall auction.
    pub const YOU_HAVE_REGISTERED_FOR_A_CLAN_HALL_AUCTION: i16 = 1004;
    /// There is not enough adena in the clan hall warehouse.
    pub const THERE_IS_NOT_ENOUGH_ADENA_IN_THE_CLAN_HALL_WAREHOUSE: i16 = 1005;
    /// You have bid in a clan hall auction.
    pub const YOU_HAVE_BID_IN_A_CLAN_HALL_AUCTION: i16 = 1006;
    /// The preliminary match registration of $s1 has finished.
    pub const THE_PRELIMINARY_MATCH_REGISTRATION_OF_S1_HAS_FINISHED: i16 = 1007;
    /// A hungry strider cannot be mounted or dismounted.
    pub const A_HUNGRY_STRIDER_CANNOT_BE_MOUNTED_OR_DISMOUNTED: i16 = 1008;
    /// A strider cannot be ridden when dead.
    pub const A_STRIDER_CANNOT_BE_RIDDEN_WHEN_DEAD: i16 = 1009;
    /// A dead strider cannot be ridden.
    pub const A_DEAD_STRIDER_CANNOT_BE_RIDDEN: i16 = 1010;
    /// A strider in battle cannot be ridden.
    pub const A_STRIDER_IN_BATTLE_CANNOT_BE_RIDDEN: i16 = 1011;
    /// A strider cannot be ridden while in battle.
    pub const A_STRIDER_CANNOT_BE_RIDDEN_WHILE_IN_BATTLE: i16 = 1012;
    /// A strider can be ridden only when standing.
    pub const A_STRIDER_CAN_BE_RIDDEN_ONLY_WHEN_STANDING: i16 = 1013;
    /// Your pet gained $s1 experience points.
    pub const YOUR_PET_GAINED_S1_EXPERIENCE_POINTS: i16 = 1014;
    /// Your pet hit for $s1 damage.
    pub const YOUR_PET_HIT_FOR_S1_DAMAGE: i16 = 1015;
    /// Your pet received $s2 damage caused by $s1.
    pub const YOUR_PET_RECEIVED_S2_DAMAGE_CAUSED_BY_S1: i16 = 1016;
    /// Pet's critical hit!
    pub const PET_S_CRITICAL_HIT: i16 = 1017;
    /// Your pet uses $s1.
    pub const YOUR_PET_USES_S1: i16 = 1018;
    /// Your pet uses $s1.
    pub const YOUR_PET_USES_S1_2: i16 = 1019;
    /// Your pet picked up $s1.
    pub const YOUR_PET_PICKED_UP_S1: i16 = 1020;
    /// Your pet picked up $s2 $s1(s).
    pub const YOUR_PET_PICKED_UP_S2_S1_S: i16 = 1021;
    /// Your pet picked up +$s1 $s2.
    pub const YOUR_PET_PICKED_UP_S1_S2: i16 = 1022;
    /// Your pet picked up $s1 adena.
    pub const YOUR_PET_PICKED_UP_S1_ADENA: i16 = 1023;
    /// Your pet put on $s1.
    pub const YOUR_PET_PUT_ON_S1: i16 = 1024;
    /// Your pet took off $s1.
    pub const YOUR_PET_TOOK_OFF_S1: i16 = 1025;
    /// The summoned monster gave damage of $s1.
    pub const THE_SUMMONED_MONSTER_GAVE_DAMAGE_OF_S1: i16 = 1026;
    /// The summoned monster received damage of $s2 caused by $s1.
    pub const THE_SUMMONED_MONSTER_RECEIVED_DAMAGE_OF_S2_CAUSED_BY_S1: i16 = 1027;
    /// Summoned monster's critical hit!
    pub const SUMMONED_MONSTER_S_CRITICAL_HIT: i16 = 1028;
    /// A summoned monster uses $s1.
    pub const A_SUMMONED_MONSTER_USES_S1: i16 = 1029;
    /// <Party Information>
    pub const PARTY_INFORMATION: i16 = 1030;
    /// Looting method: Finders keepers
    pub const LOOTING_METHOD_FINDERS_KEEPERS: i16 = 1031;
    /// Looting method: Random
    pub const LOOTING_METHOD_RANDOM: i16 = 1032;
    /// Looting method: Random including spoil
    pub const LOOTING_METHOD_RANDOM_INCLUDING_SPOIL: i16 = 1033;
    /// Looting method: By turn
    pub const LOOTING_METHOD_BY_TURN: i16 = 1034;
    /// Looting method: By turn including spoil
    pub const LOOTING_METHOD_BY_TURN_INCLUDING_SPOIL: i16 = 1035;
    /// You have exceeded the quantity that can be inputted.
    pub const YOU_HAVE_EXCEEDED_THE_QUANTITY_THAT_CAN_BE_INPUTTED: i16 = 1036;
    /// $s1 manufactured $s2.
    pub const S1_MANUFACTURED_S2: i16 = 1037;
    /// $s1 manufactured $s3 $s2(s).
    pub const S1_MANUFACTURED_S3_S2_S: i16 = 1038;
    /// Items left at the clan hall warehouse can only be retrieved by the clan leader. Do you want to continue?
    pub const ITEMS_LEFT_AT_THE_CLAN_HALL_WAREHOUSE_CAN_ONLY_BE_RETRIEVED_BY_THE_CLAN_LEADER_DO_YOU_WANT_TO_CONTINUE: i16 = 1039;
    /// Packages sent by freight can be picked up from any Warehouse location. Would you like to continue?
    pub const PACKAGES_SENT_BY_FREIGHT_CAN_BE_PICKED_UP_FROM_ANY_WAREHOUSE_LOCATION_WOULD_YOU_LIKE_TO_CONTINUE: i16 = 1040;
    /// The next seed purchase price is $s1 adena.
    pub const THE_NEXT_SEED_PURCHASE_PRICE_IS_S1_ADENA: i16 = 1041;
    /// The next farm goods purchase price is $s1 adena.
    pub const THE_NEXT_FARM_GOODS_PURCHASE_PRICE_IS_S1_ADENA: i16 = 1042;
    /// At the current time, the '/unstuck' command cannot be used. Please send in a petition.
    pub const AT_THE_CURRENT_TIME_THE_UNSTUCK_COMMAND_CANNOT_BE_USED_PLEASE_SEND_IN_A_PETITION:
        i16 = 1043;
    /// Monster race payout information is not available while tickets are being sold.
    pub const MONSTER_RACE_PAYOUT_INFORMATION_IS_NOT_AVAILABLE_WHILE_TICKETS_ARE_BEING_SOLD: i16 =
        1044;
    /// Currently, a monster race is not being set up.
    pub const CURRENTLY_A_MONSTER_RACE_IS_NOT_BEING_SET_UP: i16 = 1045;
    /// Monster race tickets are no longer available.
    pub const MONSTER_RACE_TICKETS_ARE_NO_LONGER_AVAILABLE: i16 = 1046;
    /// We did not succeed in producing $s1 item.
    pub const WE_DID_NOT_SUCCEED_IN_PRODUCING_S1_ITEM: i16 = 1047;
    /// While 'blocking' everything, whispering is not possible.
    pub const WHILE_BLOCKING_EVERYTHING_WHISPERING_IS_NOT_POSSIBLE: i16 = 1048;
    /// While 'blocking' everything, it is not possible to send invitations for organizing parties.
    pub const WHILE_BLOCKING_EVERYTHING_IT_IS_NOT_POSSIBLE_TO_SEND_INVITATIONS_FOR_ORGANIZING_PARTIES: i16 = 1049;
    /// There are no communities in my clan. Clan communities are allowed for clans with skill levels of 2 and higher.
    pub const THERE_ARE_NO_COMMUNITIES_IN_MY_CLAN_CLAN_COMMUNITIES_ARE_ALLOWED_FOR_CLANS_WITH_SKILL_LEVELS_OF_2_AND_HIGHER: i16 = 1050;
    /// Payment for your clan hall has not been made. Please make payment to your clan warehouse by $s1 tomorrow.
    pub const PAYMENT_FOR_YOUR_CLAN_HALL_HAS_NOT_BEEN_MADE_PLEASE_MAKE_PAYMENT_TO_YOUR_CLAN_WAREHOUSE_BY_S1_TOMORROW: i16 = 1051;
    /// The clan hall fee is one week overdue; therefore the clan hall ownership has been revoked.
    pub const THE_CLAN_HALL_FEE_IS_ONE_WEEK_OVERDUE_THEREFORE_THE_CLAN_HALL_OWNERSHIP_HAS_BEEN_REVOKED: i16 = 1052;
    /// It is not possible to resurrect in battlefields where a siege war is taking place.
    pub const IT_IS_NOT_POSSIBLE_TO_RESURRECT_IN_BATTLEFIELDS_WHERE_A_SIEGE_WAR_IS_TAKING_PLACE:
        i16 = 1053;
    /// You have entered a mystical land.
    pub const YOU_HAVE_ENTERED_A_MYSTICAL_LAND: i16 = 1054;
    /// You have left a mystical land.
    pub const YOU_HAVE_LEFT_A_MYSTICAL_LAND: i16 = 1055;
    /// You have exceeded the storage capacity of the castle's vault.
    pub const YOU_HAVE_EXCEEDED_THE_STORAGE_CAPACITY_OF_THE_CASTLE_S_VAULT: i16 = 1056;
    /// This command can only be used in the relax server.
    pub const THIS_COMMAND_CAN_ONLY_BE_USED_IN_THE_RELAX_SERVER: i16 = 1057;
    /// The sales price for seeds is $s1 adena.
    pub const THE_SALES_PRICE_FOR_SEEDS_IS_S1_ADENA: i16 = 1058;
    /// The remaining purchasing amount is $s1 adena.
    pub const THE_REMAINING_PURCHASING_AMOUNT_IS_S1_ADENA: i16 = 1059;
    /// The remainder after selling the seeds is $s1.
    pub const THE_REMAINDER_AFTER_SELLING_THE_SEEDS_IS_S1: i16 = 1060;
    /// The recipe cannot be registered. You do not have the ability to create items.
    pub const THE_RECIPE_CANNOT_BE_REGISTERED_YOU_DO_NOT_HAVE_THE_ABILITY_TO_CREATE_ITEMS: i16 =
        1061;
    /// Writing something new is possible after level 10.
    pub const WRITING_SOMETHING_NEW_IS_POSSIBLE_AFTER_LEVEL_10: i16 = 1062;
    /// The Petition Service is currently unavailable, please try again later; in the interim, if you become trapped or unable to move, please use the '/unstuck' command.
    pub const THE_PETITION_SERVICE_IS_CURRENTLY_UNAVAILABLE_PLEASE_TRY_AGAIN_LATER_IN_THE_INTERIM_IF_YOU_BECOME_TRAPPED_OR_UNABLE_TO_MOVE_PLEASE_USE_THE_UNSTUCK_COMMAND: i16 = 1063;
    /// The equipment, +$s1 $s2, has been removed.
    pub const THE_EQUIPMENT_S1_S2_HAS_BEEN_REMOVED: i16 = 1064;
    /// While operating a private store or workshop, you cannot discard, destroy, or trade an item.
    pub const WHILE_OPERATING_A_PRIVATE_STORE_OR_WORKSHOP_YOU_CANNOT_DISCARD_DESTROY_OR_TRADE_AN_ITEM: i16 = 1065;
    /// $s1 HP has been restored.
    pub const S1_HP_HAS_BEEN_RESTORED: i16 = 1066;
    /// $s2 HP has been restored by $s1.
    pub const S2_HP_HAS_BEEN_RESTORED_BY_S1: i16 = 1067;
    /// $s1 MP has been restored.
    pub const S1_MP_HAS_BEEN_RESTORED: i16 = 1068;
    /// $s2 MP has been restored by $s1.
    pub const S2_MP_HAS_BEEN_RESTORED_BY_S1: i16 = 1069;
    /// You do not have 'read' permission.
    pub const YOU_DO_NOT_HAVE_READ_PERMISSION: i16 = 1070;
    /// You do not have 'write' permission.
    pub const YOU_DO_NOT_HAVE_WRITE_PERMISSION: i16 = 1071;
    /// You have obtained a ticket for the Monster Race #$s1 - Single.
    pub const YOU_HAVE_OBTAINED_A_TICKET_FOR_THE_MONSTER_RACE_S1_SINGLE: i16 = 1072;
    /// You have obtained a ticket for the Monster Race #$s1 - Single.
    pub const YOU_HAVE_OBTAINED_A_TICKET_FOR_THE_MONSTER_RACE_S1_SINGLE_2: i16 = 1073;
    /// You do not meet the age requirement to purchase a Monster Race Ticket.
    pub const YOU_DO_NOT_MEET_THE_AGE_REQUIREMENT_TO_PURCHASE_A_MONSTER_RACE_TICKET: i16 = 1074;
    /// The bid amount must be higher than the previous bid.
    pub const THE_BID_AMOUNT_MUST_BE_HIGHER_THAN_THE_PREVIOUS_BID: i16 = 1075;
    /// The game cannot be terminated at this time.
    pub const THE_GAME_CANNOT_BE_TERMINATED_AT_THIS_TIME: i16 = 1076;
    /// A GameGuard Execution error has occurred. Please send the *.erl file(s) located in the GameGuard folder to game@inca.co.kr.
    pub const A_GAMEGUARD_EXECUTION_ERROR_HAS_OCCURRED_PLEASE_SEND_THE_ERL_FILE_S_LOCATED_IN_THE_GAMEGUARD_FOLDER_TO_GAME_INCA_CO_KR: i16 = 1077;
    /// When a user's keyboard input exceeds a certain cumulative score a chat ban will be applied. This is done to discourage spamming. Please avoid posting the same message multiple times during a short period.
    pub const WHEN_A_USER_S_KEYBOARD_INPUT_EXCEEDS_A_CERTAIN_CUMULATIVE_SCORE_A_CHAT_BAN_WILL_BE_APPLIED_THIS_IS_DONE_TO_DISCOURAGE_SPAMMING_PLEASE_AVOID_POSTING_THE_SAME_MESSAGE_MULTIPLE_TIMES_DURING_A_SHORT_PERIOD: i16 = 1078;
    /// The target is currently banned from chatting.
    pub const THE_TARGET_IS_CURRENTLY_BANNED_FROM_CHATTING: i16 = 1079;
    /// Being permanent, are you sure you wish to use the facelift potion - Type A?
    pub const BEING_PERMANENT_ARE_YOU_SURE_YOU_WISH_TO_USE_THE_FACELIFT_POTION_TYPE_A: i16 = 1080;
    /// Being permanent, are you sure you wish to use the hair dye potion - Type A?
    pub const BEING_PERMANENT_ARE_YOU_SURE_YOU_WISH_TO_USE_THE_HAIR_DYE_POTION_TYPE_A: i16 = 1081;
    /// Do you wish to use the hair style change potion Type A? It is permanent.
    pub const DO_YOU_WISH_TO_USE_THE_HAIR_STYLE_CHANGE_POTION_TYPE_A_IT_IS_PERMANENT: i16 = 1082;
    /// Facelift potion - Type A is being applied.
    pub const FACELIFT_POTION_TYPE_A_IS_BEING_APPLIED: i16 = 1083;
    /// Hair dye potion - Type A is being applied.
    pub const HAIR_DYE_POTION_TYPE_A_IS_BEING_APPLIED: i16 = 1084;
    /// The hair style change potion - Type A is being used.
    pub const THE_HAIR_STYLE_CHANGE_POTION_TYPE_A_IS_BEING_USED: i16 = 1085;
    /// Your facial appearance has been changed.
    pub const YOUR_FACIAL_APPEARANCE_HAS_BEEN_CHANGED: i16 = 1086;
    /// Your hair color has been changed.
    pub const YOUR_HAIR_COLOR_HAS_BEEN_CHANGED: i16 = 1087;
    /// Your hair style has been changed.
    pub const YOUR_HAIR_STYLE_HAS_BEEN_CHANGED: i16 = 1088;
    /// $s1 has obtained a first anniversary commemorative item.
    pub const S1_HAS_OBTAINED_A_FIRST_ANNIVERSARY_COMMEMORATIVE_ITEM: i16 = 1089;
    /// Being permanent, are you sure you wish to use the facelift potion - Type B?
    pub const BEING_PERMANENT_ARE_YOU_SURE_YOU_WISH_TO_USE_THE_FACELIFT_POTION_TYPE_B: i16 = 1090;
    /// Being permanent, are you sure you wish to use the facelift potion - Type C?
    pub const BEING_PERMANENT_ARE_YOU_SURE_YOU_WISH_TO_USE_THE_FACELIFT_POTION_TYPE_C: i16 = 1091;
    /// Being permanent, are you sure you wish to use the hair dye potion - Type B?
    pub const BEING_PERMANENT_ARE_YOU_SURE_YOU_WISH_TO_USE_THE_HAIR_DYE_POTION_TYPE_B: i16 = 1092;
    /// Being permanent, are you sure you wish to use the hair dye potion - Type C?
    pub const BEING_PERMANENT_ARE_YOU_SURE_YOU_WISH_TO_USE_THE_HAIR_DYE_POTION_TYPE_C: i16 = 1093;
    /// Being permanent, are you sure you wish to use the hair dye potion - Type D?
    pub const BEING_PERMANENT_ARE_YOU_SURE_YOU_WISH_TO_USE_THE_HAIR_DYE_POTION_TYPE_D: i16 = 1094;
    /// Do you wish to use the hair style change potion Type B? It is permanent.
    pub const DO_YOU_WISH_TO_USE_THE_HAIR_STYLE_CHANGE_POTION_TYPE_B_IT_IS_PERMANENT: i16 = 1095;
    /// Do you wish to use the hair style change potion Type C? It is permanent.
    pub const DO_YOU_WISH_TO_USE_THE_HAIR_STYLE_CHANGE_POTION_TYPE_C_IT_IS_PERMANENT: i16 = 1096;
    /// Do you wish to use the hair style change potion Type D? It is permanent.
    pub const DO_YOU_WISH_TO_USE_THE_HAIR_STYLE_CHANGE_POTION_TYPE_D_IT_IS_PERMANENT: i16 = 1097;
    /// Do you wish to use the hair style change potion Type E? It is permanent.
    pub const DO_YOU_WISH_TO_USE_THE_HAIR_STYLE_CHANGE_POTION_TYPE_E_IT_IS_PERMANENT: i16 = 1098;
    /// Do you wish to use the hair style change potion Type F? It is permanent.
    pub const DO_YOU_WISH_TO_USE_THE_HAIR_STYLE_CHANGE_POTION_TYPE_F_IT_IS_PERMANENT: i16 = 1099;
    /// Do you wish to use the hair style change potion Type G? It is permanent.
    pub const DO_YOU_WISH_TO_USE_THE_HAIR_STYLE_CHANGE_POTION_TYPE_G_IT_IS_PERMANENT: i16 = 1100;
    /// Facelift potion - Type B is being applied.
    pub const FACELIFT_POTION_TYPE_B_IS_BEING_APPLIED: i16 = 1101;
    /// Facelift potion - Type C is being applied.
    pub const FACELIFT_POTION_TYPE_C_IS_BEING_APPLIED: i16 = 1102;
    /// Hair dye potion - Type B is being applied.
    pub const HAIR_DYE_POTION_TYPE_B_IS_BEING_APPLIED: i16 = 1103;
    /// Hair dye potion - Type C is being applied.
    pub const HAIR_DYE_POTION_TYPE_C_IS_BEING_APPLIED: i16 = 1104;
    /// Hair dye potion - Type D is being applied.
    pub const HAIR_DYE_POTION_TYPE_D_IS_BEING_APPLIED: i16 = 1105;
    /// The hair style change potion - Type B is being used.
    pub const THE_HAIR_STYLE_CHANGE_POTION_TYPE_B_IS_BEING_USED: i16 = 1106;
    /// The hair style change potion - Type C is being used.
    pub const THE_HAIR_STYLE_CHANGE_POTION_TYPE_C_IS_BEING_USED: i16 = 1107;
    /// The hair style change potion - Type D is being used.
    pub const THE_HAIR_STYLE_CHANGE_POTION_TYPE_D_IS_BEING_USED: i16 = 1108;
    /// The hair style change potion - Type E is being used.
    pub const THE_HAIR_STYLE_CHANGE_POTION_TYPE_E_IS_BEING_USED: i16 = 1109;
    /// The hair style change potion - Type F is being used.
    pub const THE_HAIR_STYLE_CHANGE_POTION_TYPE_F_IS_BEING_USED: i16 = 1110;
    /// The hair style change potion - Type G is being used.
    pub const THE_HAIR_STYLE_CHANGE_POTION_TYPE_G_IS_BEING_USED: i16 = 1111;
    /// The prize amount for the winner of Lottery #$s1 is $s2 adena. We have $s3 first prize winners.
    pub const THE_PRIZE_AMOUNT_FOR_THE_WINNER_OF_LOTTERY_S1_IS_S2_ADENA_WE_HAVE_S3_FIRST_PRIZE_WINNERS: i16 = 1112;
    /// The prize amount for Lucky Lottery #$s1 is $s2 adena. There was no first prize winner in this drawing, therefore the jackpot will be added to the next drawing.
    pub const THE_PRIZE_AMOUNT_FOR_LUCKY_LOTTERY_S1_IS_S2_ADENA_THERE_WAS_NO_FIRST_PRIZE_WINNER_IN_THIS_DRAWING_THEREFORE_THE_JACKPOT_WILL_BE_ADDED_TO_THE_NEXT_DRAWING: i16 = 1113;
    /// Your clan may not register to participate in a siege while under a grace period of the clan's dissolution.
    pub const YOUR_CLAN_MAY_NOT_REGISTER_TO_PARTICIPATE_IN_A_SIEGE_WHILE_UNDER_A_GRACE_PERIOD_OF_THE_CLAN_S_DISSOLUTION: i16 = 1114;
    /// Individuals may not surrender during combat.
    pub const INDIVIDUALS_MAY_NOT_SURRENDER_DURING_COMBAT: i16 = 1115;
    /// One cannot leave one's clan during combat.
    pub const ONE_CANNOT_LEAVE_ONE_S_CLAN_DURING_COMBAT: i16 = 1116;
    /// A clan member may not be dismissed during combat.
    pub const A_CLAN_MEMBER_MAY_NOT_BE_DISMISSED_DURING_COMBAT: i16 = 1117;
    /// Progress in a quest is possible only when your inventory's weight and volume are less than 80 percent of capacity.
    pub const PROGRESS_IN_A_QUEST_IS_POSSIBLE_ONLY_WHEN_YOUR_INVENTORY_S_WEIGHT_AND_VOLUME_ARE_LESS_THAN_80_PERCENT_OF_CAPACITY: i16 = 1118;
    /// Quest was automatically canceled when you attempted to settle the accounts of your quest while your inventory exceeded 80 percent of capacity.
    pub const QUEST_WAS_AUTOMATICALLY_CANCELED_WHEN_YOU_ATTEMPTED_TO_SETTLE_THE_ACCOUNTS_OF_YOUR_QUEST_WHILE_YOUR_INVENTORY_EXCEEDED_80_PERCENT_OF_CAPACITY: i16 = 1119;
    /// You are still a member of the clan.
    pub const YOU_ARE_STILL_A_MEMBER_OF_THE_CLAN: i16 = 1120;
    /// You do not have the right to vote.
    pub const YOU_DO_NOT_HAVE_THE_RIGHT_TO_VOTE: i16 = 1121;
    /// There is no candidate.
    pub const THERE_IS_NO_CANDIDATE: i16 = 1122;
    /// Weight and volume limit has been exceeded. That skill is currently unavailable.
    pub const WEIGHT_AND_VOLUME_LIMIT_HAS_BEEN_EXCEEDED_THAT_SKILL_IS_CURRENTLY_UNAVAILABLE: i16 =
        1123;
    /// A recipe book may not be used while using a skill.
    pub const A_RECIPE_BOOK_MAY_NOT_BE_USED_WHILE_USING_A_SKILL: i16 = 1124;
    /// An item may not be created while engaged in trading.
    pub const AN_ITEM_MAY_NOT_BE_CREATED_WHILE_ENGAGED_IN_TRADING: i16 = 1125;
    /// You cannot enter a negative number.
    pub const YOU_CANNOT_ENTER_A_NEGATIVE_NUMBER: i16 = 1126;
    /// The reward must be less than 10 times the standard price.
    pub const THE_REWARD_MUST_BE_LESS_THAN_10_TIMES_THE_STANDARD_PRICE: i16 = 1127;
    /// A private store may not be opened while using a skill.
    pub const A_PRIVATE_STORE_MAY_NOT_BE_OPENED_WHILE_USING_A_SKILL: i16 = 1128;
    /// This is not allowed while riding a ferry or boat.
    pub const THIS_IS_NOT_ALLOWED_WHILE_RIDING_A_FERRY_OR_BOAT: i16 = 1129;
    /// You have given $s1 damage to your target and $s2 damage to the servitor.
    pub const YOU_HAVE_GIVEN_S1_DAMAGE_TO_YOUR_TARGET_AND_S2_DAMAGE_TO_THE_SERVITOR: i16 = 1130;
    /// It is now midnight and the effect of $s1 can be felt.
    pub const IT_IS_NOW_MIDNIGHT_AND_THE_EFFECT_OF_S1_CAN_BE_FELT: i16 = 1131;
    /// It is dawn and the effect of $s1 will now disappear.
    pub const IT_IS_DAWN_AND_THE_EFFECT_OF_S1_WILL_NOW_DISAPPEAR: i16 = 1132;
    /// Since HP has decreased, the effect of $s1 can be felt.
    pub const SINCE_HP_HAS_DECREASED_THE_EFFECT_OF_S1_CAN_BE_FELT: i16 = 1133;
    /// Since HP has increased, the effect of $s1 will disappear.
    pub const SINCE_HP_HAS_INCREASED_THE_EFFECT_OF_S1_WILL_DISAPPEAR: i16 = 1134;
    /// While you are engaged in combat, you cannot operate a private store or private workshop.
    pub const WHILE_YOU_ARE_ENGAGED_IN_COMBAT_YOU_CANNOT_OPERATE_A_PRIVATE_STORE_OR_PRIVATE_WORKSHOP: i16 = 1135;
    /// Since there was an account that used this IP and attempted to log in illegally, this account is not allowed to connect to the game server for $s1 minutes. Please use another game server.
    pub const SINCE_THERE_WAS_AN_ACCOUNT_THAT_USED_THIS_IP_AND_ATTEMPTED_TO_LOG_IN_ILLEGALLY_THIS_ACCOUNT_IS_NOT_ALLOWED_TO_CONNECT_TO_THE_GAME_SERVER_FOR_S1_MINUTES_PLEASE_USE_ANOTHER_GAME_SERVER: i16 = 1136;
    /// $s1 harvested $s3 $s2(s).
    pub const S1_HARVESTED_S3_S2_S: i16 = 1137;
    /// $s1 harvested $s2(s).
    pub const S1_HARVESTED_S2_S: i16 = 1138;
    /// The weight and volume limit of your inventory must not be exceeded.
    pub const THE_WEIGHT_AND_VOLUME_LIMIT_OF_YOUR_INVENTORY_MUST_NOT_BE_EXCEEDED: i16 = 1139;
    /// Would you like to open the gate?
    pub const WOULD_YOU_LIKE_TO_OPEN_THE_GATE: i16 = 1140;
    /// Would you like to close the gate?
    pub const WOULD_YOU_LIKE_TO_CLOSE_THE_GATE: i16 = 1141;
    /// Since $s1 already exists nearby, you cannot summon it again.
    pub const SINCE_S1_ALREADY_EXISTS_NEARBY_YOU_CANNOT_SUMMON_IT_AGAIN: i16 = 1142;
    /// Since you do not have enough items to maintain the servitor's stay, the servitor will disappear.
    pub const SINCE_YOU_DO_NOT_HAVE_ENOUGH_ITEMS_TO_MAINTAIN_THE_SERVITOR_S_STAY_THE_SERVITOR_WILL_DISAPPEAR: i16 = 1143;
    /// Currently, you don't have anybody to chat with in the game.
    pub const CURRENTLY_YOU_DON_T_HAVE_ANYBODY_TO_CHAT_WITH_IN_THE_GAME: i16 = 1144;
    /// $s2 has been created for $s1 after the payment of $s3 adena is received.
    pub const S2_HAS_BEEN_CREATED_FOR_S1_AFTER_THE_PAYMENT_OF_S3_ADENA_IS_RECEIVED: i16 = 1145;
    /// $s1 created $s2 after receiving $s3 adena.
    pub const S1_CREATED_S2_AFTER_RECEIVING_S3_ADENA: i16 = 1146;
    /// $s2 $s3 have been created for $s1 at the price of $s4 adena.
    pub const S2_S3_HAVE_BEEN_CREATED_FOR_S1_AT_THE_PRICE_OF_S4_ADENA: i16 = 1147;
    /// $s1 created $s2 $s3 at the price of $s4 adena.
    pub const S1_CREATED_S2_S3_AT_THE_PRICE_OF_S4_ADENA: i16 = 1148;
    /// The attempt to create $s2 for $s1 at the price of $s3 adena has failed.
    pub const THE_ATTEMPT_TO_CREATE_S2_FOR_S1_AT_THE_PRICE_OF_S3_ADENA_HAS_FAILED: i16 = 1149;
    /// $s1 has failed to create $s2 at the price of $s3 adena.
    pub const S1_HAS_FAILED_TO_CREATE_S2_AT_THE_PRICE_OF_S3_ADENA: i16 = 1150;
    /// $s2 is sold to $s1 at the price of $s3 adena.
    pub const S2_IS_SOLD_TO_S1_AT_THE_PRICE_OF_S3_ADENA: i16 = 1151;
    /// $s2 $s3 have been sold to $s1 for $s4 adena.
    pub const S2_S3_HAVE_BEEN_SOLD_TO_S1_FOR_S4_ADENA: i16 = 1152;
    /// $s2 has been purchased from $s1 at the price of $s3 adena.
    pub const S2_HAS_BEEN_PURCHASED_FROM_S1_AT_THE_PRICE_OF_S3_ADENA: i16 = 1153;
    /// $s3 $s2 has been purchased from $s1 for $s4 adena.
    pub const S3_S2_HAS_BEEN_PURCHASED_FROM_S1_FOR_S4_ADENA: i16 = 1154;
    /// +$s2$s3 has been sold to $s1 at the price of $s4 adena.
    pub const S2_S3_HAS_BEEN_SOLD_TO_S1_AT_THE_PRICE_OF_S4_ADENA: i16 = 1155;
    /// +$s2$s3 has been purchased from $s1 at the price of $s4 adena.
    pub const S2_S3_HAS_BEEN_PURCHASED_FROM_S1_AT_THE_PRICE_OF_S4_ADENA: i16 = 1156;
    /// Trying on state lasts for only 5 seconds. When a character's state changes, it can be cancelled.
    pub const TRYING_ON_STATE_LASTS_FOR_ONLY_5_SECONDS_WHEN_A_CHARACTER_S_STATE_CHANGES_IT_CAN_BE_CANCELLED: i16 = 1157;
    /// You cannot dismount from this elevation.
    pub const YOU_CANNOT_DISMOUNT_FROM_THIS_ELEVATION: i16 = 1158;
    /// The ferry from Talking Island will arrive at Gludin Harbor in approximately 10 minutes.
    pub const THE_FERRY_FROM_TALKING_ISLAND_WILL_ARRIVE_AT_GLUDIN_HARBOR_IN_APPROXIMATELY_10_MINUTES: i16 = 1159;
    /// The ferry from Talking Island will be arriving at Gludin Harbor in approximately 5 minutes.
    pub const THE_FERRY_FROM_TALKING_ISLAND_WILL_BE_ARRIVING_AT_GLUDIN_HARBOR_IN_APPROXIMATELY_5_MINUTES: i16 = 1160;
    /// The ferry from Talking Island will be arriving at Gludin Harbor in approximately 1 minute.
    pub const THE_FERRY_FROM_TALKING_ISLAND_WILL_BE_ARRIVING_AT_GLUDIN_HARBOR_IN_APPROXIMATELY_1_MINUTE: i16 = 1161;
    /// The ferry from Giran Harbor will be arriving at Talking Island in approximately 15 minutes.
    pub const THE_FERRY_FROM_GIRAN_HARBOR_WILL_BE_ARRIVING_AT_TALKING_ISLAND_IN_APPROXIMATELY_15_MINUTES: i16 = 1162;
    /// The ferry from Giran Harbor will be arriving at Talking Island in approximately 10 minutes.
    pub const THE_FERRY_FROM_GIRAN_HARBOR_WILL_BE_ARRIVING_AT_TALKING_ISLAND_IN_APPROXIMATELY_10_MINUTES: i16 = 1163;
    /// The ferry from Giran Harbor will be arriving at Talking Island in approximately 5 minutes.
    pub const THE_FERRY_FROM_GIRAN_HARBOR_WILL_BE_ARRIVING_AT_TALKING_ISLAND_IN_APPROXIMATELY_5_MINUTES: i16 = 1164;
    /// The ferry from Giran Harbor will be arriving at Talking Island in approximately 1 minute.
    pub const THE_FERRY_FROM_GIRAN_HARBOR_WILL_BE_ARRIVING_AT_TALKING_ISLAND_IN_APPROXIMATELY_1_MINUTE: i16 = 1165;
    /// The ferry from Talking Island will be arriving at Giran Harbor in approximately 20 minutes.
    pub const THE_FERRY_FROM_TALKING_ISLAND_WILL_BE_ARRIVING_AT_GIRAN_HARBOR_IN_APPROXIMATELY_20_MINUTES: i16 = 1166;
    /// The ferry from Talking Island will be arriving at Giran Harbor in approximately 15 minutes.
    pub const THE_FERRY_FROM_TALKING_ISLAND_WILL_BE_ARRIVING_AT_GIRAN_HARBOR_IN_APPROXIMATELY_15_MINUTES: i16 = 1167;
    /// The ferry from Talking Island will be arriving at Giran Harbor in approximately 10 minutes.
    pub const THE_FERRY_FROM_TALKING_ISLAND_WILL_BE_ARRIVING_AT_GIRAN_HARBOR_IN_APPROXIMATELY_10_MINUTES: i16 = 1168;
    /// The ferry from Talking Island will be arriving at Giran Harbor in approximately 5 minutes.
    pub const THE_FERRY_FROM_TALKING_ISLAND_WILL_BE_ARRIVING_AT_GIRAN_HARBOR_IN_APPROXIMATELY_5_MINUTES: i16 = 1169;
    /// The ferry from Talking Island will be arriving at Giran Harbor in approximately 1 minute.
    pub const THE_FERRY_FROM_TALKING_ISLAND_WILL_BE_ARRIVING_AT_GIRAN_HARBOR_IN_APPROXIMATELY_1_MINUTE: i16 = 1170;
    /// The Innadril pleasure boat will arrive in approximately 20 minutes.
    pub const THE_INNADRIL_PLEASURE_BOAT_WILL_ARRIVE_IN_APPROXIMATELY_20_MINUTES: i16 = 1171;
    /// The Innadril pleasure boat will arrive in approximately 15 minutes.
    pub const THE_INNADRIL_PLEASURE_BOAT_WILL_ARRIVE_IN_APPROXIMATELY_15_MINUTES: i16 = 1172;
    /// The Innadril pleasure boat will arrive in approximately 10 minutes.
    pub const THE_INNADRIL_PLEASURE_BOAT_WILL_ARRIVE_IN_APPROXIMATELY_10_MINUTES: i16 = 1173;
    /// The Innadril pleasure boat will arrive in approximately 5 minutes.
    pub const THE_INNADRIL_PLEASURE_BOAT_WILL_ARRIVE_IN_APPROXIMATELY_5_MINUTES: i16 = 1174;
    /// The Innadril pleasure boat will arrive in approximately 1 minute.
    pub const THE_INNADRIL_PLEASURE_BOAT_WILL_ARRIVE_IN_APPROXIMATELY_1_MINUTE: i16 = 1175;
    /// This is a quest event period.
    pub const THIS_IS_A_QUEST_EVENT_PERIOD: i16 = 1176;
    /// This is the seal validation period.
    pub const THIS_IS_THE_SEAL_VALIDATION_PERIOD: i16 = 1177;
    /// This seal permits the group that holds it to exclusively enter the dungeon opened by the Seal of Avarice during the seal validation period. It also permits trading with the Merchant of Mammon who appears in special dungeons and permits meetings with Anakim or Lilith in the Disciple's Necropolis.
    pub const THIS_SEAL_PERMITS_THE_GROUP_THAT_HOLDS_IT_TO_EXCLUSIVELY_ENTER_THE_DUNGEON_OPENED_BY_THE_SEAL_OF_AVARICE_DURING_THE_SEAL_VALIDATION_PERIOD_IT_ALSO_PERMITS_TRADING_WITH_THE_MERCHANT_OF_MAMMON_WHO_APPEARS_IN_SPECIAL_DUNGEONS_AND_PERMITS_MEETINGS_WITH_ANAKIM_OR_LILITH_IN_THE_DISCIPLE_S_NECROPOLIS: i16 = 1178;
    /// This seal permits the group that holds it to enter the dungeon opened by the Seal of Gnosis, use the teleportation service offered by the priest in the village, and do business with the Blacksmith of Mammon. The Orator of Revelations appears and casts good magic on the winners, and the Preacher of Doom appears and casts bad magic on the losers.
    pub const THIS_SEAL_PERMITS_THE_GROUP_THAT_HOLDS_IT_TO_ENTER_THE_DUNGEON_OPENED_BY_THE_SEAL_OF_GNOSIS_USE_THE_TELEPORTATION_SERVICE_OFFERED_BY_THE_PRIEST_IN_THE_VILLAGE_AND_DO_BUSINESS_WITH_THE_BLACKSMITH_OF_MAMMON_THE_ORATOR_OF_REVELATIONS_APPEARS_AND_CASTS_GOOD_MAGIC_ON_THE_WINNERS_AND_THE_PREACHER_OF_DOOM_APPEARS_AND_CASTS_BAD_MAGIC_ON_THE_LOSERS: i16 = 1179;
    /// During the Seal Validation period, the cabal's maximum CP amount increases. In addition, the cabal posessing the seal will benefit from favorable changes in the cost to upgrade castle defense mercenaries, castle gates and walls; basic P. Def. of castle gates and walls; and the limit imposed on the castle tax rate. The use of siege war weapons will also be limited. If the Revolutionary Army of Dusk takes possession of this seal during the castle siege war, only the allies of the clan that owns the castle can come to the aid of the defenders.
    pub const DURING_THE_SEAL_VALIDATION_PERIOD_THE_CABAL_S_MAXIMUM_CP_AMOUNT_INCREASES_IN_ADDITION_THE_CABAL_POSESSING_THE_SEAL_WILL_BENEFIT_FROM_FAVORABLE_CHANGES_IN_THE_COST_TO_UPGRADE_CASTLE_DEFENSE_MERCENARIES_CASTLE_GATES_AND_WALLS_BASIC_P_DEF_OF_CASTLE_GATES_AND_WALLS_AND_THE_LIMIT_IMPOSED_ON_THE_CASTLE_TAX_RATE_THE_USE_OF_SIEGE_WAR_WEAPONS_WILL_ALSO_BE_LIMITED_IF_THE_REVOLUTIONARY_ARMY_OF_DUSK_TAKES_POSSESSION_OF_THIS_SEAL_DURING_THE_CASTLE_SIEGE_WAR_ONLY_THE_ALLIES_OF_THE_CLAN_THAT_OWNS_THE_CASTLE_CAN_COME_TO_THE_AID_OF_THE_DEFENDERS: i16 = 1180;
    /// Do you really wish to change the title?
    pub const DO_YOU_REALLY_WISH_TO_CHANGE_THE_TITLE: i16 = 1181;
    /// Are you sure you wish to delete the clan crest?
    pub const ARE_YOU_SURE_YOU_WISH_TO_DELETE_THE_CLAN_CREST: i16 = 1182;
    /// This is the initial period.
    pub const THIS_IS_THE_INITIAL_PERIOD: i16 = 1183;
    /// This is a period of calculating statistics in the server.
    pub const THIS_IS_A_PERIOD_OF_CALCULATING_STATISTICS_IN_THE_SERVER: i16 = 1184;
    /// days left until deletion.
    pub const DAYS_LEFT_UNTIL_DELETION: i16 = 1185;
    /// To create a new account, please visit the PlayNC website (http://www.plaync.com/us/support/).
    pub const TO_CREATE_A_NEW_ACCOUNT_PLEASE_VISIT_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 1186;
    /// If you've forgotten your account information or password, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const IF_YOU_VE_FORGOTTEN_YOUR_ACCOUNT_INFORMATION_OR_PASSWORD_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 1187;
    /// Your selected target can no longer receive a recommendation.
    pub const YOUR_SELECTED_TARGET_CAN_NO_LONGER_RECEIVE_A_RECOMMENDATION: i16 = 1188;
    /// The temporary alliance of the Castle Attacker team is in effect. It will be dissolved when the Castle Lord is replaced.
    pub const THE_TEMPORARY_ALLIANCE_OF_THE_CASTLE_ATTACKER_TEAM_IS_IN_EFFECT_IT_WILL_BE_DISSOLVED_WHEN_THE_CASTLE_LORD_IS_REPLACED: i16 = 1189;
    /// The temporary alliance of the Castle Attacker team has been dissolved.
    pub const THE_TEMPORARY_ALLIANCE_OF_THE_CASTLE_ATTACKER_TEAM_HAS_BEEN_DISSOLVED: i16 = 1190;
    /// The ferry from Gludin Harbor will be arriving at Talking Island in approximately 10 minutes.
    pub const THE_FERRY_FROM_GLUDIN_HARBOR_WILL_BE_ARRIVING_AT_TALKING_ISLAND_IN_APPROXIMATELY_10_MINUTES: i16 = 1191;
    /// The ferry from Gludin Harbor will be arriving at Talking Island in approximately 5 minutes.
    pub const THE_FERRY_FROM_GLUDIN_HARBOR_WILL_BE_ARRIVING_AT_TALKING_ISLAND_IN_APPROXIMATELY_5_MINUTES: i16 = 1192;
    /// The ferry from Gludin Harbor will be arriving at Talking Island in approximately 1 minute.
    pub const THE_FERRY_FROM_GLUDIN_HARBOR_WILL_BE_ARRIVING_AT_TALKING_ISLAND_IN_APPROXIMATELY_1_MINUTE: i16 = 1193;
    /// A mercenary can be assigned to a position from the beginning of the Seal Validation period until the time when a siege starts.
    pub const A_MERCENARY_CAN_BE_ASSIGNED_TO_A_POSITION_FROM_THE_BEGINNING_OF_THE_SEAL_VALIDATION_PERIOD_UNTIL_THE_TIME_WHEN_A_SIEGE_STARTS: i16 = 1194;
    /// This mercenary cannot be assigned to a position by using the Seal of Strife.
    pub const THIS_MERCENARY_CANNOT_BE_ASSIGNED_TO_A_POSITION_BY_USING_THE_SEAL_OF_STRIFE: i16 =
        1195;
    /// Your force has reached maximum capacity.
    pub const YOUR_FORCE_HAS_REACHED_MAXIMUM_CAPACITY_2: i16 = 1196;
    /// Summoning a servitor costs $s2 $s1.
    pub const SUMMONING_A_SERVITOR_COSTS_S2_S1: i16 = 1197;
    /// The item has been successfully crystallized.
    pub const THE_ITEM_HAS_BEEN_SUCCESSFULLY_CRYSTALLIZED: i16 = 1198;
    /// =======<Clan War Target>=======
    pub const CLAN_WAR_TARGET: i16 = 1199;
    /// = $s1 ($s2 Alliance)
    pub const S1_S2_ALLIANCE: i16 = 1200;
    /// Please select the quest you wish to abort.
    pub const PLEASE_SELECT_THE_QUEST_YOU_WISH_TO_ABORT: i16 = 1201;
    /// = $s1 (No alliance exists)
    pub const S1_NO_ALLIANCE_EXISTS: i16 = 1202;
    /// There is no clan war in progress.
    pub const THERE_IS_NO_CLAN_WAR_IN_PROGRESS: i16 = 1203;
    /// The screenshot has been saved. ($s1 $s2x$s3)
    pub const THE_SCREENSHOT_HAS_BEEN_SAVED_S1_S2X_S3: i16 = 1204;
    /// Your mailbox is full. There is a 100 message limit.
    pub const YOUR_MAILBOX_IS_FULL_THERE_IS_A_100_MESSAGE_LIMIT: i16 = 1205;
    /// The memo box is full. There is a 100 memo limit.
    pub const THE_MEMO_BOX_IS_FULL_THERE_IS_A_100_MEMO_LIMIT: i16 = 1206;
    /// Please make an entry in the field.
    pub const PLEASE_MAKE_AN_ENTRY_IN_THE_FIELD: i16 = 1207;
    /// $s1 died and dropped $s3 $s2.
    pub const S1_DIED_AND_DROPPED_S3_S2: i16 = 1208;
    /// Congratulations. Your raid was successful.
    pub const CONGRATULATIONS_YOUR_RAID_WAS_SUCCESSFUL: i16 = 1209;
    /// Seven Signs: The quest event period has begun. Visit a Priest of Dawn or Priestess of Dusk to participate in the event.
    pub const SEVEN_SIGNS_THE_QUEST_EVENT_PERIOD_HAS_BEGUN_VISIT_A_PRIEST_OF_DAWN_OR_PRIESTESS_OF_DUSK_TO_PARTICIPATE_IN_THE_EVENT: i16 = 1210;
    /// Seven Signs: The quest event period has ended. The next quest event will start in one week.
    pub const SEVEN_SIGNS_THE_QUEST_EVENT_PERIOD_HAS_ENDED_THE_NEXT_QUEST_EVENT_WILL_START_IN_ONE_WEEK: i16 = 1211;
    /// Seven Signs: The Lords of Dawn have obtained the Seal of Avarice.
    pub const SEVEN_SIGNS_THE_LORDS_OF_DAWN_HAVE_OBTAINED_THE_SEAL_OF_AVARICE: i16 = 1212;
    /// Seven Signs: The Lords of Dawn have obtained the Seal of Gnosis.
    pub const SEVEN_SIGNS_THE_LORDS_OF_DAWN_HAVE_OBTAINED_THE_SEAL_OF_GNOSIS: i16 = 1213;
    /// Seven Signs: The Lords of Dawn have obtained the Seal of Strife.
    pub const SEVEN_SIGNS_THE_LORDS_OF_DAWN_HAVE_OBTAINED_THE_SEAL_OF_STRIFE: i16 = 1214;
    /// Seven Signs: The Revolutionaries of Dusk have obtained the Seal of Avarice.
    pub const SEVEN_SIGNS_THE_REVOLUTIONARIES_OF_DUSK_HAVE_OBTAINED_THE_SEAL_OF_AVARICE: i16 = 1215;
    /// Seven Signs: The Revolutionaries of Dusk have obtained the Seal of Gnosis.
    pub const SEVEN_SIGNS_THE_REVOLUTIONARIES_OF_DUSK_HAVE_OBTAINED_THE_SEAL_OF_GNOSIS: i16 = 1216;
    /// Seven Signs: The Revolutionaries of Dusk have obtained the Seal of Strife.
    pub const SEVEN_SIGNS_THE_REVOLUTIONARIES_OF_DUSK_HAVE_OBTAINED_THE_SEAL_OF_STRIFE: i16 = 1217;
    /// Seven Signs: The Seal Validation period has begun.
    pub const SEVEN_SIGNS_THE_SEAL_VALIDATION_PERIOD_HAS_BEGUN: i16 = 1218;
    /// Seven Signs: The Seal Validation period has ended.
    pub const SEVEN_SIGNS_THE_SEAL_VALIDATION_PERIOD_HAS_ENDED: i16 = 1219;
    /// Are you sure you wish to summon it?
    pub const ARE_YOU_SURE_YOU_WISH_TO_SUMMON_IT: i16 = 1220;
    /// Do you really wish to return it?
    pub const DO_YOU_REALLY_WISH_TO_RETURN_IT: i16 = 1221;
    /// Current Location: $s1, $s2, $s3 (GM Consultation Service)
    pub const CURRENT_LOCATION_S1_S2_S3_GM_CONSULTATION_SERVICE: i16 = 1222;
    /// We depart for Talking Island in five minutes.
    pub const WE_DEPART_FOR_TALKING_ISLAND_IN_FIVE_MINUTES: i16 = 1223;
    /// We depart for Talking Island in one minute.
    pub const WE_DEPART_FOR_TALKING_ISLAND_IN_ONE_MINUTE: i16 = 1224;
    /// All aboard for Talking Island!
    pub const ALL_ABOARD_FOR_TALKING_ISLAND: i16 = 1225;
    /// We are now leaving for Talking Island.
    pub const WE_ARE_NOW_LEAVING_FOR_TALKING_ISLAND: i16 = 1226;
    /// You have $s1 unread messages.
    pub const YOU_HAVE_S1_UNREAD_MESSAGES: i16 = 1227;
    /// $s1 has blocked you. You cannot send mail to $s1 .
    pub const S1_HAS_BLOCKED_YOU_YOU_CANNOT_SEND_MAIL_TO_S1: i16 = 1228;
    /// No more messages may be sent at this time. Each account is allowed 10 messages per day.
    pub const NO_MORE_MESSAGES_MAY_BE_SENT_AT_THIS_TIME_EACH_ACCOUNT_IS_ALLOWED_10_MESSAGES_PER_DAY: i16 = 1229;
    /// You are limited to five recipients at a time.
    pub const YOU_ARE_LIMITED_TO_FIVE_RECIPIENTS_AT_A_TIME: i16 = 1230;
    /// You've sent mail.
    pub const YOU_VE_SENT_MAIL: i16 = 1231;
    /// The message was not sent.
    pub const THE_MESSAGE_WAS_NOT_SENT: i16 = 1232;
    /// You've got mail.
    pub const YOU_VE_GOT_MAIL: i16 = 1233;
    /// The mail has been stored in your temporary mailbox.
    pub const THE_MAIL_HAS_BEEN_STORED_IN_YOUR_TEMPORARY_MAILBOX: i16 = 1234;
    /// Do you wish to delete all your friends?
    pub const DO_YOU_WISH_TO_DELETE_ALL_YOUR_FRIENDS: i16 = 1235;
    /// Please enter security card number.
    pub const PLEASE_ENTER_SECURITY_CARD_NUMBER: i16 = 1236;
    /// Please enter the card number for number $s1.
    pub const PLEASE_ENTER_THE_CARD_NUMBER_FOR_NUMBER_S1: i16 = 1237;
    /// Your temporary mailbox is full. No more mail can be stored; you have reached the 10 message limit.
    pub const YOUR_TEMPORARY_MAILBOX_IS_FULL_NO_MORE_MAIL_CAN_BE_STORED_YOU_HAVE_REACHED_THE_10_MESSAGE_LIMIT: i16 = 1238;
    /// The keyboard security module has failed to load. Please exit the game and try again.
    pub const THE_KEYBOARD_SECURITY_MODULE_HAS_FAILED_TO_LOAD_PLEASE_EXIT_THE_GAME_AND_TRY_AGAIN:
        i16 = 1239;
    /// Seven Signs: The Revolutionaries of Dusk have won.
    pub const SEVEN_SIGNS_THE_REVOLUTIONARIES_OF_DUSK_HAVE_WON: i16 = 1240;
    /// Seven Signs: The Lords of Dawn have won.
    pub const SEVEN_SIGNS_THE_LORDS_OF_DAWN_HAVE_WON: i16 = 1241;
    /// Users who have not verified their age may not log in between the hours of 10:00 p.m. and 6:00 a.m.
    pub const USERS_WHO_HAVE_NOT_VERIFIED_THEIR_AGE_MAY_NOT_LOG_IN_BETWEEN_THE_HOURS_OF_10_00_P_M_AND_6_00_A_M: i16 = 1242;
    /// The security card number is invalid.
    pub const THE_SECURITY_CARD_NUMBER_IS_INVALID: i16 = 1243;
    /// Users who have not verified their age may not log in between the hours of 10:00 p.m. and 6:00 a.m. Logging off now.
    pub const USERS_WHO_HAVE_NOT_VERIFIED_THEIR_AGE_MAY_NOT_LOG_IN_BETWEEN_THE_HOURS_OF_10_00_P_M_AND_6_00_A_M_LOGGING_OFF_NOW: i16 = 1244;
    /// You will be logged out in $s1 minutes.
    pub const YOU_WILL_BE_LOGGED_OUT_IN_S1_MINUTES: i16 = 1245;
    /// $s1 died and has dropped $s2 adena.
    pub const S1_DIED_AND_HAS_DROPPED_S2_ADENA: i16 = 1246;
    /// The corpse is too old. The skill cannot be used.
    pub const THE_CORPSE_IS_TOO_OLD_THE_SKILL_CANNOT_BE_USED: i16 = 1247;
    /// You are out of feed. Mount status canceled.
    pub const YOU_ARE_OUT_OF_FEED_MOUNT_STATUS_CANCELED: i16 = 1248;
    /// You may only ride a wyvern while you're riding a strider.
    pub const YOU_MAY_ONLY_RIDE_A_WYVERN_WHILE_YOU_RE_RIDING_A_STRIDER: i16 = 1249;
    /// Do you really want to surrender? If you surrender during an alliance war, your Exp will drop the same as if you were to die once.
    pub const DO_YOU_REALLY_WANT_TO_SURRENDER_IF_YOU_SURRENDER_DURING_AN_ALLIANCE_WAR_YOUR_EXP_WILL_DROP_THE_SAME_AS_IF_YOU_WERE_TO_DIE_ONCE: i16 = 1250;
    /// Are you sure you want to dismiss the alliance? If you use the /allydismiss command, you will not be able to accept another clan to your alliance for one day.
    pub const ARE_YOU_SURE_YOU_WANT_TO_DISMISS_THE_ALLIANCE_IF_YOU_USE_THE_ALLYDISMISS_COMMAND_YOU_WILL_NOT_BE_ABLE_TO_ACCEPT_ANOTHER_CLAN_TO_YOUR_ALLIANCE_FOR_ONE_DAY: i16 = 1251;
    /// Are you sure you want to surrender? Exp penalty will be the same as death.
    pub const ARE_YOU_SURE_YOU_WANT_TO_SURRENDER_EXP_PENALTY_WILL_BE_THE_SAME_AS_DEATH: i16 = 1252;
    /// Are you sure you want to surrender? Exp penalty will be the same as death and you will not be allowed to participate in clan war.
    pub const ARE_YOU_SURE_YOU_WANT_TO_SURRENDER_EXP_PENALTY_WILL_BE_THE_SAME_AS_DEATH_AND_YOU_WILL_NOT_BE_ALLOWED_TO_PARTICIPATE_IN_CLAN_WAR: i16 = 1253;
    /// Thank you for submitting feedback.
    pub const THANK_YOU_FOR_SUBMITTING_FEEDBACK: i16 = 1254;
    /// GM consultation has begun.
    pub const GM_CONSULTATION_HAS_BEGUN: i16 = 1255;
    /// Please write the name after the command.
    pub const PLEASE_WRITE_THE_NAME_AFTER_THE_COMMAND: i16 = 1256;
    /// The special skill of a servitor or pet cannot be registered as a macro.
    pub const THE_SPECIAL_SKILL_OF_A_SERVITOR_OR_PET_CANNOT_BE_REGISTERED_AS_A_MACRO: i16 = 1257;
    /// $s1 has been crystallized.
    pub const S1_HAS_BEEN_CRYSTALLIZED: i16 = 1258;
    /// =======<Alliance Target>=======
    pub const ALLIANCE_TARGET: i16 = 1259;
    /// Seven Signs: Preparations have begun for the next quest event.
    pub const SEVEN_SIGNS_PREPARATIONS_HAVE_BEGUN_FOR_THE_NEXT_QUEST_EVENT: i16 = 1260;
    /// Seven Signs: The quest event period has begun. Speak with a Priest of Dawn or Dusk Priestess if you wish to participate in the event.
    pub const SEVEN_SIGNS_THE_QUEST_EVENT_PERIOD_HAS_BEGUN_SPEAK_WITH_A_PRIEST_OF_DAWN_OR_DUSK_PRIESTESS_IF_YOU_WISH_TO_PARTICIPATE_IN_THE_EVENT: i16 = 1261;
    /// Seven Signs: Quest event has ended. Results are being tallied.
    pub const SEVEN_SIGNS_QUEST_EVENT_HAS_ENDED_RESULTS_ARE_BEING_TALLIED: i16 = 1262;
    /// Seven Signs: This is the seal validation period. A new quest event period begins next Monday.
    pub const SEVEN_SIGNS_THIS_IS_THE_SEAL_VALIDATION_PERIOD_A_NEW_QUEST_EVENT_PERIOD_BEGINS_NEXT_MONDAY: i16 = 1263;
    /// This soul stone cannot currently absorb souls. Absorption has failed.
    pub const THIS_SOUL_STONE_CANNOT_CURRENTLY_ABSORB_SOULS_ABSORPTION_HAS_FAILED: i16 = 1264;
    /// You can't absorb souls without a soul stone.
    pub const YOU_CAN_T_ABSORB_SOULS_WITHOUT_A_SOUL_STONE: i16 = 1265;
    /// The exchange has ended.
    pub const THE_EXCHANGE_HAS_ENDED: i16 = 1266;
    /// Your contribution score is increased by $s1.
    pub const YOUR_CONTRIBUTION_SCORE_IS_INCREASED_BY_S1: i16 = 1267;
    /// Do you wish to add $s1 class as your sub class?
    pub const DO_YOU_WISH_TO_ADD_S1_CLASS_AS_YOUR_SUB_CLASS: i16 = 1268;
    /// The new sub class has been added.
    pub const THE_NEW_SUB_CLASS_HAS_BEEN_ADDED: i16 = 1269;
    /// The transfer of sub class has been completed.
    pub const THE_TRANSFER_OF_SUB_CLASS_HAS_BEEN_COMPLETED: i16 = 1270;
    /// Do you wish to participate? Until the next seal validation period, you are a member of the Lords of Dawn.
    pub const DO_YOU_WISH_TO_PARTICIPATE_UNTIL_THE_NEXT_SEAL_VALIDATION_PERIOD_YOU_ARE_A_MEMBER_OF_THE_LORDS_OF_DAWN: i16 = 1271;
    /// Do you wish to participate? Until the next seal validation period, you are a member of the Revolutionaries of Dusk.
    pub const DO_YOU_WISH_TO_PARTICIPATE_UNTIL_THE_NEXT_SEAL_VALIDATION_PERIOD_YOU_ARE_A_MEMBER_OF_THE_REVOLUTIONARIES_OF_DUSK: i16 = 1272;
    /// You will participate in the Seven Signs as a member of the Lords of Dawn.
    pub const YOU_WILL_PARTICIPATE_IN_THE_SEVEN_SIGNS_AS_A_MEMBER_OF_THE_LORDS_OF_DAWN: i16 = 1273;
    /// You will participate in the Seven Signs as a member of the Revolutionaries of Dusk.
    pub const YOU_WILL_PARTICIPATE_IN_THE_SEVEN_SIGNS_AS_A_MEMBER_OF_THE_REVOLUTIONARIES_OF_DUSK:
        i16 = 1274;
    /// You've chosen to fight for the Seal of Avarice during this quest event period.
    pub const YOU_VE_CHOSEN_TO_FIGHT_FOR_THE_SEAL_OF_AVARICE_DURING_THIS_QUEST_EVENT_PERIOD: i16 =
        1275;
    /// You've chosen to fight for the Seal of Gnosis during this quest event period.
    pub const YOU_VE_CHOSEN_TO_FIGHT_FOR_THE_SEAL_OF_GNOSIS_DURING_THIS_QUEST_EVENT_PERIOD: i16 =
        1276;
    /// You've chosen to fight for the Seal of Strife during this quest event period.
    pub const YOU_VE_CHOSEN_TO_FIGHT_FOR_THE_SEAL_OF_STRIFE_DURING_THIS_QUEST_EVENT_PERIOD: i16 =
        1277;
    /// The NPC server is not operating at this time.
    pub const THE_NPC_SERVER_IS_NOT_OPERATING_AT_THIS_TIME: i16 = 1278;
    /// Contribution level has exceeded the limit. You may not continue.
    pub const CONTRIBUTION_LEVEL_HAS_EXCEEDED_THE_LIMIT_YOU_MAY_NOT_CONTINUE: i16 = 1279;
    /// Magic Critical Hit!
    pub const MAGIC_CRITICAL_HIT: i16 = 1280;
    /// Your excellent shield defense was a success!
    pub const YOUR_EXCELLENT_SHIELD_DEFENSE_WAS_A_SUCCESS: i16 = 1281;
    /// Your Karma has been changed to $s1.
    pub const YOUR_KARMA_HAS_BEEN_CHANGED_TO_S1: i16 = 1282;
    /// The minimum frame option has been activated.
    pub const THE_MINIMUM_FRAME_OPTION_HAS_BEEN_ACTIVATED: i16 = 1283;
    /// The minimum frame option has been deactivated.
    pub const THE_MINIMUM_FRAME_OPTION_HAS_BEEN_DEACTIVATED: i16 = 1284;
    /// No inventory exists. You cannot purchase an item.
    pub const NO_INVENTORY_EXISTS_YOU_CANNOT_PURCHASE_AN_ITEM: i16 = 1285;
    /// (Until next Monday at 6:00 p.m.)
    pub const UNTIL_NEXT_MONDAY_AT_6_00_P_M: i16 = 1286;
    /// (Until today at 6:00 p.m.)
    pub const UNTIL_TODAY_AT_6_00_P_M: i16 = 1287;
    /// If trends continue, $s1 will win and the seal will belong to:
    pub const IF_TRENDS_CONTINUE_S1_WILL_WIN_AND_THE_SEAL_WILL_BELONG_TO: i16 = 1288;
    /// Since the seal was owned during the previous period and 10 percent or more people have voted.
    pub const SINCE_THE_SEAL_WAS_OWNED_DURING_THE_PREVIOUS_PERIOD_AND_10_PERCENT_OR_MORE_PEOPLE_HAVE_VOTED: i16 = 1289;
    /// Although the seal was not owned, since 35 percent or more people have voted.
    pub const ALTHOUGH_THE_SEAL_WAS_NOT_OWNED_SINCE_35_PERCENT_OR_MORE_PEOPLE_HAVE_VOTED: i16 =
        1290;
    /// Although the seal was owned during the previous period, because less than 10 percent of people have voted.
    pub const ALTHOUGH_THE_SEAL_WAS_OWNED_DURING_THE_PREVIOUS_PERIOD_BECAUSE_LESS_THAN_10_PERCENT_OF_PEOPLE_HAVE_VOTED: i16 = 1291;
    /// Since the seal was not owned during the previous period, and since less than 35 percent of people have voted.
    pub const SINCE_THE_SEAL_WAS_NOT_OWNED_DURING_THE_PREVIOUS_PERIOD_AND_SINCE_LESS_THAN_35_PERCENT_OF_PEOPLE_HAVE_VOTED: i16 = 1292;
    /// If current trends continue, it will end in a tie.
    pub const IF_CURRENT_TRENDS_CONTINUE_IT_WILL_END_IN_A_TIE: i16 = 1293;
    /// The competition has ended in a tie. Therefore, nobody has been awarded the seal.
    pub const THE_COMPETITION_HAS_ENDED_IN_A_TIE_THEREFORE_NOBODY_HAS_BEEN_AWARDED_THE_SEAL: i16 =
        1294;
    /// Sub classes may not be created or changed while a skill is in use.
    pub const SUB_CLASSES_MAY_NOT_BE_CREATED_OR_CHANGED_WHILE_A_SKILL_IS_IN_USE: i16 = 1295;
    /// You cannot open a Private Store here.
    pub const YOU_CANNOT_OPEN_A_PRIVATE_STORE_HERE: i16 = 1296;
    /// You cannot open a Private Workshop here.
    pub const YOU_CANNOT_OPEN_A_PRIVATE_WORKSHOP_HERE: i16 = 1297;
    /// Please confirm that you would like to exit the Monster Race Track.
    pub const PLEASE_CONFIRM_THAT_YOU_WOULD_LIKE_TO_EXIT_THE_MONSTER_RACE_TRACK: i16 = 1298;
    /// $s1's casting has been interrupted.
    pub const S1_S_CASTING_HAS_BEEN_INTERRUPTED: i16 = 1299;
    /// You are no longer trying on equipment.
    pub const YOU_ARE_NO_LONGER_TRYING_ON_EQUIPMENT: i16 = 1300;
    /// Only a Lord of Dawn may use this.
    pub const ONLY_A_LORD_OF_DAWN_MAY_USE_THIS: i16 = 1301;
    /// Only a Revolutionary of Dusk may use this.
    pub const ONLY_A_REVOLUTIONARY_OF_DUSK_MAY_USE_THIS: i16 = 1302;
    /// This may only be used during the quest event period.
    pub const THIS_MAY_ONLY_BE_USED_DURING_THE_QUEST_EVENT_PERIOD: i16 = 1303;
    /// The influence of the Seal of Strife has caused all defensive registrations to be canceled, except for an Alliance with a castle owning clan.
    pub const THE_INFLUENCE_OF_THE_SEAL_OF_STRIFE_HAS_CAUSED_ALL_DEFENSIVE_REGISTRATIONS_TO_BE_CANCELED_EXCEPT_FOR_AN_ALLIANCE_WITH_A_CASTLE_OWNING_CLAN: i16 = 1304;
    /// Seal Stones may only be transferred during the quest event period.
    pub const SEAL_STONES_MAY_ONLY_BE_TRANSFERRED_DURING_THE_QUEST_EVENT_PERIOD: i16 = 1305;
    /// You are no longer trying on equipment.
    pub const YOU_ARE_NO_LONGER_TRYING_ON_EQUIPMENT_2: i16 = 1306;
    /// Only during the seal validation period may you settle your account.
    pub const ONLY_DURING_THE_SEAL_VALIDATION_PERIOD_MAY_YOU_SETTLE_YOUR_ACCOUNT: i16 = 1307;
    /// Congratulations - You've completed a class transfer!
    pub const CONGRATULATIONS_YOU_VE_COMPLETED_A_CLASS_TRANSFER: i16 = 1308;
    /// To use this option, you must have the latest version of MSN Messenger installed on your computer.
    pub const TO_USE_THIS_OPTION_YOU_MUST_HAVE_THE_LATEST_VERSION_OF_MSN_MESSENGER_INSTALLED_ON_YOUR_COMPUTER: i16 = 1309;
    /// For full functionality, the latest version of MSN Messenger must be installed on your computer.
    pub const FOR_FULL_FUNCTIONALITY_THE_LATEST_VERSION_OF_MSN_MESSENGER_MUST_BE_INSTALLED_ON_YOUR_COMPUTER: i16 = 1310;
    /// Previous versions of MSN Messenger only provide the basic features for in-game MSN Messenger chat. Add/Delete Contacts and other MSN Messenger options are not available.
    pub const PREVIOUS_VERSIONS_OF_MSN_MESSENGER_ONLY_PROVIDE_THE_BASIC_FEATURES_FOR_IN_GAME_MSN_MESSENGER_CHAT_ADD_DELETE_CONTACTS_AND_OTHER_MSN_MESSENGER_OPTIONS_ARE_NOT_AVAILABLE: i16 = 1311;
    /// The latest version of MSN Messenger may be obtained from the MSN web site (http://messenger.msn.com).
    pub const THE_LATEST_VERSION_OF_MSN_MESSENGER_MAY_BE_OBTAINED_FROM_THE_MSN_WEB_SITE_HTTP_MESSENGER_MSN_COM: i16 = 1312;
    /// $s1, to better server our customers, all chat histories are stored and maintained by Ncsoft. If you do not agree to have your chat records stored, please close the chat window now. For more information regarding this procedure, please visit our home page at www.PlayNC.com. Thank you!
    pub const S1_TO_BETTER_SERVER_OUR_CUSTOMERS_ALL_CHAT_HISTORIES_ARE_STORED_AND_MAINTAINED_BY_NCSOFT_IF_YOU_DO_NOT_AGREE_TO_HAVE_YOUR_CHAT_RECORDS_STORED_PLEASE_CLOSE_THE_CHAT_WINDOW_NOW_FOR_MORE_INFORMATION_REGARDING_THIS_PROCEDURE_PLEASE_VISIT_OUR_HOME_PAGE_AT_WWW_PLAYNC_COM_THANK_YOU: i16 = 1313;
    /// Please enter the passport ID of the person you wish to add to your contact list.
    pub const PLEASE_ENTER_THE_PASSPORT_ID_OF_THE_PERSON_YOU_WISH_TO_ADD_TO_YOUR_CONTACT_LIST: i16 =
        1314;
    /// Deleting a contact will remove that contact from MSN Messenger as well. The contact can still check your online status and will not be blocked from sending you a message.
    pub const DELETING_A_CONTACT_WILL_REMOVE_THAT_CONTACT_FROM_MSN_MESSENGER_AS_WELL_THE_CONTACT_CAN_STILL_CHECK_YOUR_ONLINE_STATUS_AND_WILL_NOT_BE_BLOCKED_FROM_SENDING_YOU_A_MESSAGE: i16 = 1315;
    /// The contact will be deleted and blocked from your contact list.
    pub const THE_CONTACT_WILL_BE_DELETED_AND_BLOCKED_FROM_YOUR_CONTACT_LIST: i16 = 1316;
    /// Would you like to delete this contact?
    pub const WOULD_YOU_LIKE_TO_DELETE_THIS_CONTACT: i16 = 1317;
    /// Please select the contact you want to block or unblock.
    pub const PLEASE_SELECT_THE_CONTACT_YOU_WANT_TO_BLOCK_OR_UNBLOCK: i16 = 1318;
    /// Please select the name of the contact you wish to change to another group.
    pub const PLEASE_SELECT_THE_NAME_OF_THE_CONTACT_YOU_WISH_TO_CHANGE_TO_ANOTHER_GROUP: i16 = 1319;
    /// After selecting the group you wish to move your contact to, press the OK button.
    pub const AFTER_SELECTING_THE_GROUP_YOU_WISH_TO_MOVE_YOUR_CONTACT_TO_PRESS_THE_OK_BUTTON: i16 =
        1320;
    /// Enter the name of the group you wish to add.
    pub const ENTER_THE_NAME_OF_THE_GROUP_YOU_WISH_TO_ADD: i16 = 1321;
    /// Select the group and enter the new name.
    pub const SELECT_THE_GROUP_AND_ENTER_THE_NEW_NAME: i16 = 1322;
    /// Select the group you wish to delete and click the OK button.
    pub const SELECT_THE_GROUP_YOU_WISH_TO_DELETE_AND_CLICK_THE_OK_BUTTON: i16 = 1323;
    /// Signing in...
    pub const SIGNING_IN: i16 = 1324;
    /// You've logged into another computer and have been logged out of the .NET Messenger Service on this computer.
    pub const YOU_VE_LOGGED_INTO_ANOTHER_COMPUTER_AND_HAVE_BEEN_LOGGED_OUT_OF_THE_NET_MESSENGER_SERVICE_ON_THIS_COMPUTER: i16 = 1325;
    /// $s1:
    pub const S1: i16 = 1326;
    /// The following message could not be delivered:
    pub const THE_FOLLOWING_MESSAGE_COULD_NOT_BE_DELIVERED: i16 = 1327;
    /// Members of the Revolutionaries of Dusk will not be resurrected.
    pub const MEMBERS_OF_THE_REVOLUTIONARIES_OF_DUSK_WILL_NOT_BE_RESURRECTED: i16 = 1328;
    /// You are currently blocked from using the Private Store and Private Workshop.
    pub const YOU_ARE_CURRENTLY_BLOCKED_FROM_USING_THE_PRIVATE_STORE_AND_PRIVATE_WORKSHOP: i16 =
        1329;
    /// You may not open a Private Store or Private Workshop for another $s1 minute(s).
    pub const YOU_MAY_NOT_OPEN_A_PRIVATE_STORE_OR_PRIVATE_WORKSHOP_FOR_ANOTHER_S1_MINUTE_S: i16 =
        1330;
    /// You are no longer blocked from using the Private Store or Private Workshop.
    pub const YOU_ARE_NO_LONGER_BLOCKED_FROM_USING_THE_PRIVATE_STORE_OR_PRIVATE_WORKSHOP: i16 =
        1331;
    /// Items may not be used after your character or pet dies.
    pub const ITEMS_MAY_NOT_BE_USED_AFTER_YOUR_CHARACTER_OR_PET_DIES: i16 = 1332;
    /// The replay file is not accessible. Please verify that the replay.ini file exists in your Lineage 2 directory.
    pub const THE_REPLAY_FILE_IS_NOT_ACCESSIBLE_PLEASE_VERIFY_THAT_THE_REPLAY_INI_FILE_EXISTS_IN_YOUR_LINEAGE_2_DIRECTORY: i16 = 1333;
    /// The new camera data has been stored.
    pub const THE_NEW_CAMERA_DATA_HAS_BEEN_STORED: i16 = 1334;
    /// The attempt to store the new camera data has failed.
    pub const THE_ATTEMPT_TO_STORE_THE_NEW_CAMERA_DATA_HAS_FAILED: i16 = 1335;
    /// The replay file, $s1.$s2 has been corrupted, please check the file.
    pub const THE_REPLAY_FILE_S1_S2_HAS_BEEN_CORRUPTED_PLEASE_CHECK_THE_FILE: i16 = 1336;
    /// This will terminate the replay. Do you wish to continue?
    pub const THIS_WILL_TERMINATE_THE_REPLAY_DO_YOU_WISH_TO_CONTINUE: i16 = 1337;
    /// You have exceeded the maximum amount that may be transferred at one time.
    pub const YOU_HAVE_EXCEEDED_THE_MAXIMUM_AMOUNT_THAT_MAY_BE_TRANSFERRED_AT_ONE_TIME: i16 = 1338;
    /// Once a macro is assigned to a shortcut, it cannot be run as a macro again.
    pub const ONCE_A_MACRO_IS_ASSIGNED_TO_A_SHORTCUT_IT_CANNOT_BE_RUN_AS_A_MACRO_AGAIN: i16 = 1339;
    /// This server cannot be accessed by the coupon you are using.
    pub const THIS_SERVER_CANNOT_BE_ACCESSED_BY_THE_COUPON_YOU_ARE_USING: i16 = 1340;
    /// Incorrect name and/or email address.
    pub const INCORRECT_NAME_AND_OR_EMAIL_ADDRESS: i16 = 1341;
    /// You are already logged in.
    pub const YOU_ARE_ALREADY_LOGGED_IN: i16 = 1342;
    /// Incorrect email address and/or password. Your attempt to log into .NET Messenger Service has failed.
    pub const INCORRECT_EMAIL_ADDRESS_AND_OR_PASSWORD_YOUR_ATTEMPT_TO_LOG_INTO_NET_MESSENGER_SERVICE_HAS_FAILED: i16 = 1343;
    /// Your request to log into the .NET Messenger Service has failed. Please verify that you are currently connected to the internet.
    pub const YOUR_REQUEST_TO_LOG_INTO_THE_NET_MESSENGER_SERVICE_HAS_FAILED_PLEASE_VERIFY_THAT_YOU_ARE_CURRENTLY_CONNECTED_TO_THE_INTERNET: i16 = 1344;
    /// Click on the OK button after you have selected a contact name.
    pub const CLICK_ON_THE_OK_BUTTON_AFTER_YOU_HAVE_SELECTED_A_CONTACT_NAME: i16 = 1345;
    /// You are currently entering a chat message.
    pub const YOU_ARE_CURRENTLY_ENTERING_A_CHAT_MESSAGE: i16 = 1346;
    /// The Lineage II messenger could not carry out the task you requested.
    pub const THE_LINEAGE_II_MESSENGER_COULD_NOT_CARRY_OUT_THE_TASK_YOU_REQUESTED: i16 = 1347;
    /// $s1 has entered the chat room.
    pub const S1_HAS_ENTERED_THE_CHAT_ROOM: i16 = 1348;
    /// $s1 has left the chat room.
    pub const S1_HAS_LEFT_THE_CHAT_ROOM: i16 = 1349;
    /// The status will be changed to indicate 'off-line.' All the chat windows currently opened will be closed.
    pub const THE_STATUS_WILL_BE_CHANGED_TO_INDICATE_OFF_LINE_ALL_THE_CHAT_WINDOWS_CURRENTLY_OPENED_WILL_BE_CLOSED: i16 = 1350;
    /// Click the Delete button after selecting the contact you wish to remove.
    pub const CLICK_THE_DELETE_BUTTON_AFTER_SELECTING_THE_CONTACT_YOU_WISH_TO_REMOVE: i16 = 1351;
    /// You have been added to $s1 ($s2)'s contact list.
    pub const YOU_HAVE_BEEN_ADDED_TO_S1_S2_S_CONTACT_LIST: i16 = 1352;
    /// You can set the option to show your status as always being off-line to all of your contacts.
    pub const YOU_CAN_SET_THE_OPTION_TO_SHOW_YOUR_STATUS_AS_ALWAYS_BEING_OFF_LINE_TO_ALL_OF_YOUR_CONTACTS: i16 = 1353;
    /// You are not allowed to chat with a contact while a chatting block is imposed.
    pub const YOU_ARE_NOT_ALLOWED_TO_CHAT_WITH_A_CONTACT_WHILE_A_CHATTING_BLOCK_IS_IMPOSED: i16 =
        1354;
    /// That contact is currently blocked from chatting.
    pub const THAT_CONTACT_IS_CURRENTLY_BLOCKED_FROM_CHATTING: i16 = 1355;
    /// That contact is not currently logged in.
    pub const THAT_CONTACT_IS_NOT_CURRENTLY_LOGGED_IN: i16 = 1356;
    /// You have been blocked from chatting with that contact.
    pub const YOU_HAVE_BEEN_BLOCKED_FROM_CHATTING_WITH_THAT_CONTACT: i16 = 1357;
    /// You are being logged out...
    pub const YOU_ARE_BEING_LOGGED_OUT: i16 = 1358;
    /// $s1 has logged in.
    pub const S1_HAS_LOGGED_IN_2: i16 = 1359;
    /// You have received a message from $s1.
    pub const YOU_HAVE_RECEIVED_A_MESSAGE_FROM_S1: i16 = 1360;
    /// Due to a system error, you have been logged out of the .NET Messenger Service.
    pub const DUE_TO_A_SYSTEM_ERROR_YOU_HAVE_BEEN_LOGGED_OUT_OF_THE_NET_MESSENGER_SERVICE: i16 =
        1361;
    /// Please select the contact you wish to delete. If you would like to delete a group, click the button next to My Status, and then use the Options menu.
    pub const PLEASE_SELECT_THE_CONTACT_YOU_WISH_TO_DELETE_IF_YOU_WOULD_LIKE_TO_DELETE_A_GROUP_CLICK_THE_BUTTON_NEXT_TO_MY_STATUS_AND_THEN_USE_THE_OPTIONS_MENU: i16 = 1362;
    /// Your request to participate in the alliance war has been denied.
    pub const YOUR_REQUEST_TO_PARTICIPATE_IN_THE_ALLIANCE_WAR_HAS_BEEN_DENIED: i16 = 1363;
    /// The request for an alliance war has been rejected.
    pub const THE_REQUEST_FOR_AN_ALLIANCE_WAR_HAS_BEEN_REJECTED: i16 = 1364;
    /// $s2 of $s1 clan has surrendered as an individual.
    pub const S2_OF_S1_CLAN_HAS_SURRENDERED_AS_AN_INDIVIDUAL: i16 = 1365;
    /// In order to delete a group, you must not have any contacts listed under that group. Please transfer your contact(s) to another group before continuing with deletion.
    pub const IN_ORDER_TO_DELETE_A_GROUP_YOU_MUST_NOT_HAVE_ANY_CONTACTS_LISTED_UNDER_THAT_GROUP_PLEASE_TRANSFER_YOUR_CONTACT_S_TO_ANOTHER_GROUP_BEFORE_CONTINUING_WITH_DELETION: i16 = 1366;
    /// Only members of the group are allowed to add records.
    pub const ONLY_MEMBERS_OF_THE_GROUP_ARE_ALLOWED_TO_ADD_RECORDS: i16 = 1367;
    /// You can not try those items on at the same time.
    pub const YOU_CAN_NOT_TRY_THOSE_ITEMS_ON_AT_THE_SAME_TIME: i16 = 1368;
    /// You've exceeded the maximum.
    pub const YOU_VE_EXCEEDED_THE_MAXIMUM: i16 = 1369;
    /// Your message to $s1 did not reach it's recipient. You cannot send mail to the GM staff.
    pub const YOUR_MESSAGE_TO_S1_DID_NOT_REACH_IT_S_RECIPIENT_YOU_CANNOT_SEND_MAIL_TO_THE_GM_STAFF: i16 = 1370;
    /// It has been determined that you're not engaged in normal gameplay and a restriction has been imposed upon you. You may not move for $s1 minutes.
    pub const IT_HAS_BEEN_DETERMINED_THAT_YOU_RE_NOT_ENGAGED_IN_NORMAL_GAMEPLAY_AND_A_RESTRICTION_HAS_BEEN_IMPOSED_UPON_YOU_YOU_MAY_NOT_MOVE_FOR_S1_MINUTES: i16 = 1371;
    /// Your punishment will continue for $s1 minutes.
    pub const YOUR_PUNISHMENT_WILL_CONTINUE_FOR_S1_MINUTES: i16 = 1372;
    /// $s1 has picked up $s2 that was dropped by a Raid Boss.
    pub const S1_HAS_PICKED_UP_S2_THAT_WAS_DROPPED_BY_A_RAID_BOSS: i16 = 1373;
    /// $s1 has picked up $s3 $s2(s) that was dropped by a Raid Boss.
    pub const S1_HAS_PICKED_UP_S3_S2_S_THAT_WAS_DROPPED_BY_A_RAID_BOSS: i16 = 1374;
    /// $s1 has picked up $s2 adena that was dropped by a Raid Boss.
    pub const S1_HAS_PICKED_UP_S2_ADENA_THAT_WAS_DROPPED_BY_A_RAID_BOSS: i16 = 1375;
    /// $s1 has picked up $s2 that was dropped by another character.
    pub const S1_HAS_PICKED_UP_S2_THAT_WAS_DROPPED_BY_ANOTHER_CHARACTER: i16 = 1376;
    /// $s1 has picked up $s3 $s2(s) that was dropped by another character.
    pub const S1_HAS_PICKED_UP_S3_S2_S_THAT_WAS_DROPPED_BY_ANOTHER_CHARACTER: i16 = 1377;
    /// $s1 has picked up +$s3$s2 that was dropped by another character.
    pub const S1_HAS_PICKED_UP_S3_S2_THAT_WAS_DROPPED_BY_ANOTHER_CHARACTER: i16 = 1378;
    /// $s1 has obtained $s2 adena.
    pub const S1_HAS_OBTAINED_S2_ADENA: i16 = 1379;
    /// You can't summon a $s1 while on the battleground.
    pub const YOU_CAN_T_SUMMON_A_S1_WHILE_ON_THE_BATTLEGROUND: i16 = 1380;
    /// The party leader has obtained $s2 of $s1.
    pub const THE_PARTY_LEADER_HAS_OBTAINED_S2_OF_S1: i16 = 1381;
    /// To fulfill the quest, you must bring the chosen weapon. Are you sure you want to choose this weapon?
    pub const TO_FULFILL_THE_QUEST_YOU_MUST_BRING_THE_CHOSEN_WEAPON_ARE_YOU_SURE_YOU_WANT_TO_CHOOSE_THIS_WEAPON: i16 = 1382;
    /// Are you sure you want to exchange?
    pub const ARE_YOU_SURE_YOU_WANT_TO_EXCHANGE: i16 = 1383;
    /// $s1 has become the party leader.
    pub const S1_HAS_BECOME_THE_PARTY_LEADER: i16 = 1384;
    /// You are not allowed to dismount at this location.
    pub const YOU_ARE_NOT_ALLOWED_TO_DISMOUNT_AT_THIS_LOCATION: i16 = 1385;
    /// You are no longer held in place.
    pub const YOU_ARE_NO_LONGER_HELD_IN_PLACE: i16 = 1386;
    /// Please select the item you would like to try on.
    pub const PLEASE_SELECT_THE_ITEM_YOU_WOULD_LIKE_TO_TRY_ON: i16 = 1387;
    /// A party room has been created.
    pub const A_PARTY_ROOM_HAS_BEEN_CREATED: i16 = 1388;
    /// The party room's information has been revised.
    pub const THE_PARTY_ROOM_S_INFORMATION_HAS_BEEN_REVISED: i16 = 1389;
    /// You are not allowed to enter the party room.
    pub const YOU_ARE_NOT_ALLOWED_TO_ENTER_THE_PARTY_ROOM: i16 = 1390;
    /// You have exited from the party room.
    pub const YOU_HAVE_EXITED_FROM_THE_PARTY_ROOM: i16 = 1391;
    /// $s1 has left the party room.
    pub const S1_HAS_LEFT_THE_PARTY_ROOM: i16 = 1392;
    /// You have been ousted from the party room.
    pub const YOU_HAVE_BEEN_OUSTED_FROM_THE_PARTY_ROOM: i16 = 1393;
    /// $s1 has been ousted from the party room.
    pub const S1_HAS_BEEN_OUSTED_FROM_THE_PARTY_ROOM: i16 = 1394;
    /// The party room has been disbanded.
    pub const THE_PARTY_ROOM_HAS_BEEN_DISBANDED: i16 = 1395;
    /// The list of party rooms can only be viewed by a person who has not joined a party or who is currently the leader of a party.
    pub const THE_LIST_OF_PARTY_ROOMS_CAN_ONLY_BE_VIEWED_BY_A_PERSON_WHO_HAS_NOT_JOINED_A_PARTY_OR_WHO_IS_CURRENTLY_THE_LEADER_OF_A_PARTY: i16 = 1396;
    /// The leader of the party room has changed.
    pub const THE_LEADER_OF_THE_PARTY_ROOM_HAS_CHANGED: i16 = 1397;
    /// We are recruiting party members.
    pub const WE_ARE_RECRUITING_PARTY_MEMBERS: i16 = 1398;
    /// Only the leader of the party can transfer party leadership to another player.
    pub const ONLY_THE_LEADER_OF_THE_PARTY_CAN_TRANSFER_PARTY_LEADERSHIP_TO_ANOTHER_PLAYER: i16 =
        1399;
    /// Please select the person you wish to make the party leader.
    pub const PLEASE_SELECT_THE_PERSON_YOU_WISH_TO_MAKE_THE_PARTY_LEADER: i16 = 1400;
    /// Slow down, you are already the party leader.
    pub const SLOW_DOWN_YOU_ARE_ALREADY_THE_PARTY_LEADER: i16 = 1401;
    /// You may only transfer party leadership to another member of the party.
    pub const YOU_MAY_ONLY_TRANSFER_PARTY_LEADERSHIP_TO_ANOTHER_MEMBER_OF_THE_PARTY: i16 = 1402;
    /// You have failed to transfer the party leadership.
    pub const YOU_HAVE_FAILED_TO_TRANSFER_THE_PARTY_LEADERSHIP: i16 = 1403;
    /// The owner of the private manufacturing store has changed the price for creating this item. Please check the new price before trying again.
    pub const THE_OWNER_OF_THE_PRIVATE_MANUFACTURING_STORE_HAS_CHANGED_THE_PRICE_FOR_CREATING_THIS_ITEM_PLEASE_CHECK_THE_NEW_PRICE_BEFORE_TRYING_AGAIN: i16 = 1404;
    /// $s1 CPs have been restored.
    pub const S1_CPS_HAVE_BEEN_RESTORED: i16 = 1405;
    /// $s1 restores $s2 CP.
    pub const S1_RESTORES_S2_CP: i16 = 1406;
    /// You are using a computer that does not allow you to log in with two accounts at the same time.
    pub const YOU_ARE_USING_A_COMPUTER_THAT_DOES_NOT_ALLOW_YOU_TO_LOG_IN_WITH_TWO_ACCOUNTS_AT_THE_SAME_TIME: i16 = 1407;
    /// Your prepaid remaining usage time is $s1 hours and $s2 minutes. You have $s3 paid reservations left.
    pub const YOUR_PREPAID_REMAINING_USAGE_TIME_IS_S1_HOURS_AND_S2_MINUTES_YOU_HAVE_S3_PAID_RESERVATIONS_LEFT: i16 = 1408;
    /// Your prepaid usage time has expired. Your new prepaid reservation will be used. The remaining usage time is $s1 hours and $s2 minutes.
    pub const YOUR_PREPAID_USAGE_TIME_HAS_EXPIRED_YOUR_NEW_PREPAID_RESERVATION_WILL_BE_USED_THE_REMAINING_USAGE_TIME_IS_S1_HOURS_AND_S2_MINUTES: i16 = 1409;
    /// Your prepaid usage time has expired. You do not have any more prepaid reservations left.
    pub const YOUR_PREPAID_USAGE_TIME_HAS_EXPIRED_YOU_DO_NOT_HAVE_ANY_MORE_PREPAID_RESERVATIONS_LEFT: i16 = 1410;
    /// The number of your prepaid reservations has changed.
    pub const THE_NUMBER_OF_YOUR_PREPAID_RESERVATIONS_HAS_CHANGED: i16 = 1411;
    /// Your prepaid usage time has $s1 minutes left.
    pub const YOUR_PREPAID_USAGE_TIME_HAS_S1_MINUTES_LEFT: i16 = 1412;
    /// You do not meet the requirements to enter that party room.
    pub const YOU_DO_NOT_MEET_THE_REQUIREMENTS_TO_ENTER_THAT_PARTY_ROOM: i16 = 1413;
    /// The width and length should be 100 or more grids and less than 5000 grids respectively.
    pub const THE_WIDTH_AND_LENGTH_SHOULD_BE_100_OR_MORE_GRIDS_AND_LESS_THAN_5000_GRIDS_RESPECTIVELY: i16 = 1414;
    /// The command file is not set.
    pub const THE_COMMAND_FILE_IS_NOT_SET: i16 = 1415;
    /// The party representative of Team 1 has not been selected.
    pub const THE_PARTY_REPRESENTATIVE_OF_TEAM_1_HAS_NOT_BEEN_SELECTED: i16 = 1416;
    /// The party representative of Team 2 has not been selected.
    pub const THE_PARTY_REPRESENTATIVE_OF_TEAM_2_HAS_NOT_BEEN_SELECTED: i16 = 1417;
    /// The name of Team 1 has not yet been chosen.
    pub const THE_NAME_OF_TEAM_1_HAS_NOT_YET_BEEN_CHOSEN: i16 = 1418;
    /// The name of Team 2 has not yet been chosen.
    pub const THE_NAME_OF_TEAM_2_HAS_NOT_YET_BEEN_CHOSEN: i16 = 1419;
    /// The name of Team 1 and the name of Team 2 are identical.
    pub const THE_NAME_OF_TEAM_1_AND_THE_NAME_OF_TEAM_2_ARE_IDENTICAL: i16 = 1420;
    /// The race setup file has not been designated.
    pub const THE_RACE_SETUP_FILE_HAS_NOT_BEEN_DESIGNATED: i16 = 1421;
    /// Race setup file error - BuffCnt is not specified.
    pub const RACE_SETUP_FILE_ERROR_BUFFCNT_IS_NOT_SPECIFIED: i16 = 1422;
    /// Race setup file error - BuffID$s1 is not specified.
    pub const RACE_SETUP_FILE_ERROR_BUFFID_S1_IS_NOT_SPECIFIED: i16 = 1423;
    /// Race setup file error - BuffLv$s1 is not specified.
    pub const RACE_SETUP_FILE_ERROR_BUFFLV_S1_IS_NOT_SPECIFIED: i16 = 1424;
    /// Race setup file error - DefaultAllow is not specified.
    pub const RACE_SETUP_FILE_ERROR_DEFAULTALLOW_IS_NOT_SPECIFIED: i16 = 1425;
    /// Race setup file error - ExpSkillCnt is not specified.
    pub const RACE_SETUP_FILE_ERROR_EXPSKILLCNT_IS_NOT_SPECIFIED: i16 = 1426;
    /// Race setup file error - ExpSkillID$s1 is not specified.
    pub const RACE_SETUP_FILE_ERROR_EXPSKILLID_S1_IS_NOT_SPECIFIED: i16 = 1427;
    /// Race setup file error - ExpItemCnt is not specified.
    pub const RACE_SETUP_FILE_ERROR_EXPITEMCNT_IS_NOT_SPECIFIED: i16 = 1428;
    /// Race setup file error - ExpItemID$s1 is not specified.
    pub const RACE_SETUP_FILE_ERROR_EXPITEMID_S1_IS_NOT_SPECIFIED: i16 = 1429;
    /// Race setup file error - TeleportDelay is not specified.
    pub const RACE_SETUP_FILE_ERROR_TELEPORTDELAY_IS_NOT_SPECIFIED: i16 = 1430;
    /// The race will be stopped temporarily.
    pub const THE_RACE_WILL_BE_STOPPED_TEMPORARILY: i16 = 1431;
    /// Your opponent is currently in a petrified state.
    pub const YOUR_OPPONENT_IS_CURRENTLY_IN_A_PETRIFIED_STATE: i16 = 1432;
    /// The automatic use of $s1 has been activated.
    pub const THE_AUTOMATIC_USE_OF_S1_HAS_BEEN_ACTIVATED: i16 = 1433;
    /// The automatic use of $s1 has been deactivated.
    pub const THE_AUTOMATIC_USE_OF_S1_HAS_BEEN_DEACTIVATED: i16 = 1434;
    /// Due to insufficient $s1, the automatic use function has been deactivated.
    pub const DUE_TO_INSUFFICIENT_S1_THE_AUTOMATIC_USE_FUNCTION_HAS_BEEN_DEACTIVATED: i16 = 1435;
    /// Due to insufficient $s1, the automatic use function cannot be activated.
    pub const DUE_TO_INSUFFICIENT_S1_THE_AUTOMATIC_USE_FUNCTION_CANNOT_BE_ACTIVATED: i16 = 1436;
    /// Players are no longer allowed to play dice. Dice can no longer be purchased from a village store. However, you can still sell them to any village store.
    pub const PLAYERS_ARE_NO_LONGER_ALLOWED_TO_PLAY_DICE_DICE_CAN_NO_LONGER_BE_PURCHASED_FROM_A_VILLAGE_STORE_HOWEVER_YOU_CAN_STILL_SELL_THEM_TO_ANY_VILLAGE_STORE: i16 = 1437;
    /// There is no skill that enables enchant.
    pub const THERE_IS_NO_SKILL_THAT_ENABLES_ENCHANT: i16 = 1438;
    /// You do not have all of the items needed to enchant that skill.
    pub const YOU_DO_NOT_HAVE_ALL_OF_THE_ITEMS_NEEDED_TO_ENCHANT_THAT_SKILL: i16 = 1439;
    /// Skill enchant was successful! $s1 has been enchanted.
    pub const SKILL_ENCHANT_WAS_SUCCESSFUL_S1_HAS_BEEN_ENCHANTED: i16 = 1440;
    /// Skill enchant failed. The skill will be initialized.
    pub const SKILL_ENCHANT_FAILED_THE_SKILL_WILL_BE_INITIALIZED: i16 = 1441;
    /// Remaining Time: $s1 second(s)
    pub const REMAINING_TIME_S1_SECOND_S: i16 = 1442;
    /// You do not have enough SP to enchant that skill.
    pub const YOU_DO_NOT_HAVE_ENOUGH_SP_TO_ENCHANT_THAT_SKILL: i16 = 1443;
    /// You do not have enough experience (Exp) to enchant that skill.
    pub const YOU_DO_NOT_HAVE_ENOUGH_EXPERIENCE_EXP_TO_ENCHANT_THAT_SKILL: i16 = 1444;
    /// Your previous subclass will be removed and replaced with the new subclass at level 40. Do you wish to continue?
    pub const YOUR_PREVIOUS_SUBCLASS_WILL_BE_REMOVED_AND_REPLACED_WITH_THE_NEW_SUBCLASS_AT_LEVEL_40_DO_YOU_WISH_TO_CONTINUE: i16 = 1445;
    /// The ferry from $s1 to $s2 has been delayed.
    pub const THE_FERRY_FROM_S1_TO_S2_HAS_BEEN_DELAYED: i16 = 1446;
    /// You cannot do that while fishing.
    pub const YOU_CANNOT_DO_THAT_WHILE_FISHING: i16 = 1447;
    /// Only fishing skills may be used at this time.
    pub const ONLY_FISHING_SKILLS_MAY_BE_USED_AT_THIS_TIME: i16 = 1448;
    /// You've got a bite!
    pub const YOU_VE_GOT_A_BITE: i16 = 1449;
    /// That fish is more determined than you are - it spit the hook!
    pub const THAT_FISH_IS_MORE_DETERMINED_THAN_YOU_ARE_IT_SPIT_THE_HOOK: i16 = 1450;
    /// Your bait was stolen by that fish!
    pub const YOUR_BAIT_WAS_STOLEN_BY_THAT_FISH: i16 = 1451;
    /// Baits have been lost because the fish got away.
    pub const BAITS_HAVE_BEEN_LOST_BECAUSE_THE_FISH_GOT_AWAY: i16 = 1452;
    /// You do not have a fishing pole equipped.
    pub const YOU_DO_NOT_HAVE_A_FISHING_POLE_EQUIPPED: i16 = 1453;
    /// You must put bait on your hook before you can fish.
    pub const YOU_MUST_PUT_BAIT_ON_YOUR_HOOK_BEFORE_YOU_CAN_FISH: i16 = 1454;
    /// You cannot fish while under water.
    pub const YOU_CANNOT_FISH_WHILE_UNDER_WATER: i16 = 1455;
    /// You cannot fish while riding as a passenger of a boat - it's against the rules.
    pub const YOU_CANNOT_FISH_WHILE_RIDING_AS_A_PASSENGER_OF_A_BOAT_IT_S_AGAINST_THE_RULES: i16 =
        1456;
    /// You can't fish here.
    pub const YOU_CAN_T_FISH_HERE: i16 = 1457;
    /// Your attempt at fishing has been cancelled.
    pub const YOUR_ATTEMPT_AT_FISHING_HAS_BEEN_CANCELLED: i16 = 1458;
    /// You do not have enough bait.
    pub const YOU_DO_NOT_HAVE_ENOUGH_BAIT: i16 = 1459;
    /// You reel your line in and stop fishing.
    pub const YOU_REEL_YOUR_LINE_IN_AND_STOP_FISHING: i16 = 1460;
    /// You cast your line and start to fish.
    pub const YOU_CAST_YOUR_LINE_AND_START_TO_FISH: i16 = 1461;
    /// You may only use the Pumping skill while you are fishing.
    pub const YOU_MAY_ONLY_USE_THE_PUMPING_SKILL_WHILE_YOU_ARE_FISHING: i16 = 1462;
    /// You may only use the Reeling skill while you are fishing.
    pub const YOU_MAY_ONLY_USE_THE_REELING_SKILL_WHILE_YOU_ARE_FISHING: i16 = 1463;
    /// The fish has resisted your attempt to bring it in.
    pub const THE_FISH_HAS_RESISTED_YOUR_ATTEMPT_TO_BRING_IT_IN: i16 = 1464;
    /// Your pumping is successful, causing $s1 damage.
    pub const YOUR_PUMPING_IS_SUCCESSFUL_CAUSING_S1_DAMAGE: i16 = 1465;
    /// You failed to do anything with the fish and it regains $s1 HP.
    pub const YOU_FAILED_TO_DO_ANYTHING_WITH_THE_FISH_AND_IT_REGAINS_S1_HP: i16 = 1466;
    /// You reel that fish in closer and cause $s1 damage.
    pub const YOU_REEL_THAT_FISH_IN_CLOSER_AND_CAUSE_S1_DAMAGE: i16 = 1467;
    /// You failed to reel that fish in further and it regains $s1 HP.
    pub const YOU_FAILED_TO_REEL_THAT_FISH_IN_FURTHER_AND_IT_REGAINS_S1_HP: i16 = 1468;
    /// You caught something!
    pub const YOU_CAUGHT_SOMETHING: i16 = 1469;
    /// You cannot do that while fishing.
    pub const YOU_CANNOT_DO_THAT_WHILE_FISHING_2: i16 = 1470;
    /// You cannot do that while fishing.
    pub const YOU_CANNOT_DO_THAT_WHILE_FISHING_3: i16 = 1471;
    /// You look oddly at the fishing pole in disbelief and realize that you can't attack anything with this.
    pub const YOU_LOOK_ODDLY_AT_THE_FISHING_POLE_IN_DISBELIEF_AND_REALIZE_THAT_YOU_CAN_T_ATTACK_ANYTHING_WITH_THIS: i16 = 1472;
    /// $s1 is not sufficient.
    pub const S1_IS_NOT_SUFFICIENT: i16 = 1473;
    /// $s1 is not available.
    pub const S1_IS_NOT_AVAILABLE: i16 = 1474;
    /// Pet has dropped $s1.
    pub const PET_HAS_DROPPED_S1: i16 = 1475;
    /// Pet has dropped +$s1$s2.
    pub const PET_HAS_DROPPED_S1_S2: i16 = 1476;
    /// Pet has dropped $s2 of $s1.
    pub const PET_HAS_DROPPED_S2_OF_S1: i16 = 1477;
    /// You may only register a 64 x 64 pixel, 256-color BMP.
    pub const YOU_MAY_ONLY_REGISTER_A_64_X_64_PIXEL_256_COLOR_BMP: i16 = 1478;
    /// That is the wrong grade of soulshot for that fishing pole.
    pub const THAT_IS_THE_WRONG_GRADE_OF_SOULSHOT_FOR_THAT_FISHING_POLE: i16 = 1479;
    /// Are you sure you wish to remove yourself from the Grand Olympiad Games waiting list?
    pub const ARE_YOU_SURE_YOU_WISH_TO_REMOVE_YOURSELF_FROM_THE_GRAND_OLYMPIAD_GAMES_WAITING_LIST: i16 = 1480;
    /// You've selected to join a non-class specific game. Continue?
    pub const YOU_VE_SELECTED_TO_JOIN_A_NON_CLASS_SPECIFIC_GAME_CONTINUE: i16 = 1481;
    /// You've selected to join a class specific game. Continue?
    pub const YOU_VE_SELECTED_TO_JOIN_A_CLASS_SPECIFIC_GAME_CONTINUE: i16 = 1482;
    /// Are you ready to be a Hero?
    pub const ARE_YOU_READY_TO_BE_A_HERO: i16 = 1483;
    /// Are you sure this is the Hero weapon you wish to use?
    pub const ARE_YOU_SURE_THIS_IS_THE_HERO_WEAPON_YOU_WISH_TO_USE: i16 = 1484;
    /// The ferry from Talking Island to Gludin Harbor has been delayed.
    pub const THE_FERRY_FROM_TALKING_ISLAND_TO_GLUDIN_HARBOR_HAS_BEEN_DELAYED: i16 = 1485;
    /// The ferry from Gludin Harbor to Talking Island has been delayed.
    pub const THE_FERRY_FROM_GLUDIN_HARBOR_TO_TALKING_ISLAND_HAS_BEEN_DELAYED: i16 = 1486;
    /// The ferry from Giran Harbor to Talking Island has been delayed.
    pub const THE_FERRY_FROM_GIRAN_HARBOR_TO_TALKING_ISLAND_HAS_BEEN_DELAYED: i16 = 1487;
    /// The ferry from Talking Island to Giran Harbor has been delayed.
    pub const THE_FERRY_FROM_TALKING_ISLAND_TO_GIRAN_HARBOR_HAS_BEEN_DELAYED: i16 = 1488;
    /// Innadril cruise service has been delayed.
    pub const INNADRIL_CRUISE_SERVICE_HAS_BEEN_DELAYED: i16 = 1489;
    /// Traded $s2 of crop $s1.
    pub const TRADED_S2_OF_CROP_S1: i16 = 1490;
    /// Failed in trading $s2 of crop $s1.
    pub const FAILED_IN_TRADING_S2_OF_CROP_S1: i16 = 1491;
    /// You will be moved to the Olympiad Stadium in $s1 second(s).
    pub const YOU_WILL_BE_MOVED_TO_THE_OLYMPIAD_STADIUM_IN_S1_SECOND_S: i16 = 1492;
    /// Your opponent made haste with their tail between their legs; the match has been cancelled.
    pub const YOUR_OPPONENT_MADE_HASTE_WITH_THEIR_TAIL_BETWEEN_THEIR_LEGS_THE_MATCH_HAS_BEEN_CANCELLED: i16 = 1493;
    /// Your opponent does not meet the requirements to do battle; the match has been cancelled.
    pub const YOUR_OPPONENT_DOES_NOT_MEET_THE_REQUIREMENTS_TO_DO_BATTLE_THE_MATCH_HAS_BEEN_CANCELLED: i16 = 1494;
    /// The Grand Olympiad match will start in $s1 second(s).
    pub const THE_GRAND_OLYMPIAD_MATCH_WILL_START_IN_S1_SECOND_S: i16 = 1495;
    /// The match has started, fight!
    pub const THE_MATCH_HAS_STARTED_FIGHT: i16 = 1496;
    /// Congratulations $s1, you win the match!
    pub const CONGRATULATIONS_S1_YOU_WIN_THE_MATCH: i16 = 1497;
    /// There is no victor; the match ends in a tie.
    pub const THERE_IS_NO_VICTOR_THE_MATCH_ENDS_IN_A_TIE: i16 = 1498;
    /// You will be moved back to town in $s1 second(s).
    pub const YOU_WILL_BE_MOVED_BACK_TO_TOWN_IN_S1_SECOND_S: i16 = 1499;
    /// You cannot participate in the Grand Olympiad Games with a character in their subclass.
    pub const YOU_CANNOT_PARTICIPATE_IN_THE_GRAND_OLYMPIAD_GAMES_WITH_A_CHARACTER_IN_THEIR_SUBCLASS: i16 = 1500;
    /// Only Noblesse can participate in the Olympiad.
    pub const ONLY_NOBLESSE_CAN_PARTICIPATE_IN_THE_OLYMPIAD: i16 = 1501;
    /// You have already been registered in a waiting list of an event.
    pub const YOU_HAVE_ALREADY_BEEN_REGISTERED_IN_A_WAITING_LIST_OF_AN_EVENT: i16 = 1502;
    /// You have been registered in the Grand Olympiad Games waiting list for a class specific match.
    pub const YOU_HAVE_BEEN_REGISTERED_IN_THE_GRAND_OLYMPIAD_GAMES_WAITING_LIST_FOR_A_CLASS_SPECIFIC_MATCH: i16 = 1503;
    /// You have been registered in the Grand Olympiad Games waiting list for a non-class specific match.
    pub const YOU_HAVE_BEEN_REGISTERED_IN_THE_GRAND_OLYMPIAD_GAMES_WAITING_LIST_FOR_A_NON_CLASS_SPECIFIC_MATCH: i16 = 1504;
    /// You have been removed from the Grand Olympiad Games waiting list.
    pub const YOU_HAVE_BEEN_REMOVED_FROM_THE_GRAND_OLYMPIAD_GAMES_WAITING_LIST: i16 = 1505;
    /// You are not currently registered on any Grand Olympiad Games waiting list.
    pub const YOU_ARE_NOT_CURRENTLY_REGISTERED_ON_ANY_GRAND_OLYMPIAD_GAMES_WAITING_LIST: i16 = 1506;
    /// You cannot equip that item in a Grand Olympiad Games match.
    pub const YOU_CANNOT_EQUIP_THAT_ITEM_IN_A_GRAND_OLYMPIAD_GAMES_MATCH: i16 = 1507;
    /// You cannot use that item in a Grand Olympiad Games match.
    pub const YOU_CANNOT_USE_THAT_ITEM_IN_A_GRAND_OLYMPIAD_GAMES_MATCH: i16 = 1508;
    /// You cannot use that skill in a Grand Olympiad Games match.
    pub const YOU_CANNOT_USE_THAT_SKILL_IN_A_GRAND_OLYMPIAD_GAMES_MATCH: i16 = 1509;
    /// $s1 is making an attempt at resurrection. Do you want to continue with this resurrection?
    pub const S1_IS_MAKING_AN_ATTEMPT_AT_RESURRECTION_DO_YOU_WANT_TO_CONTINUE_WITH_THIS_RESURRECTION: i16 = 1510;
    /// While a pet is attempting to resurrect, it cannot help in resurrecting its master.
    pub const WHILE_A_PET_IS_ATTEMPTING_TO_RESURRECT_IT_CANNOT_HELP_IN_RESURRECTING_ITS_MASTER:
        i16 = 1511;
    /// You cannot resurrect a pet while their owner is being resurrected.
    pub const YOU_CANNOT_RESURRECT_A_PET_WHILE_THEIR_OWNER_IS_BEING_RESURRECTED: i16 = 1512;
    /// Resurrection has already been proposed.
    pub const RESURRECTION_HAS_ALREADY_BEEN_PROPOSED: i16 = 1513;
    /// You cannot resurrect the owner of a pet while their pet is being resurrected.
    pub const YOU_CANNOT_RESURRECT_THE_OWNER_OF_A_PET_WHILE_THEIR_PET_IS_BEING_RESURRECTED: i16 =
        1514;
    /// A pet cannot be resurrected while it's owner is in the process of resurrecting.
    pub const A_PET_CANNOT_BE_RESURRECTED_WHILE_IT_S_OWNER_IS_IN_THE_PROCESS_OF_RESURRECTING: i16 =
        1515;
    /// The target is unavailable for seeding.
    pub const THE_TARGET_IS_UNAVAILABLE_FOR_SEEDING: i16 = 1516;
    /// Failed in Blessed Enchant. The enchant value of the item became 0.
    pub const FAILED_IN_BLESSED_ENCHANT_THE_ENCHANT_VALUE_OF_THE_ITEM_BECAME_0: i16 = 1517;
    /// You do not meet the required condition to equip that item.
    pub const YOU_DO_NOT_MEET_THE_REQUIRED_CONDITION_TO_EQUIP_THAT_ITEM: i16 = 1518;
    /// Your pet has been killed! Make sure you resurrect your pet within 20 minutes or your pet and all of it's items will disappear forever!
    pub const YOUR_PET_HAS_BEEN_KILLED_MAKE_SURE_YOU_RESURRECT_YOUR_PET_WITHIN_20_MINUTES_OR_YOUR_PET_AND_ALL_OF_IT_S_ITEMS_WILL_DISAPPEAR_FOREVER: i16 = 1519;
    /// Servitor passed away.
    pub const SERVITOR_PASSED_AWAY: i16 = 1520;
    /// Your servitor has vanished! You'll need to summon a new one.
    pub const YOUR_SERVITOR_HAS_VANISHED_YOU_LL_NEED_TO_SUMMON_A_NEW_ONE: i16 = 1521;
    /// Your pet's corpse has decayed!
    pub const YOUR_PET_S_CORPSE_HAS_DECAYED: i16 = 1522;
    /// You should release your pet or servitor so that it does not fall off of the boat and drown!
    pub const YOU_SHOULD_RELEASE_YOUR_PET_OR_SERVITOR_SO_THAT_IT_DOES_NOT_FALL_OFF_OF_THE_BOAT_AND_DROWN: i16 = 1523;
    /// $s1's pet gained $s2.
    pub const S1_S_PET_GAINED_S2: i16 = 1524;
    /// $s1's pet gained $s3 of $s2.
    pub const S1_S_PET_GAINED_S3_OF_S2: i16 = 1525;
    /// $s1's pet gained +$s2$s3.
    pub const S1_S_PET_GAINED_S2_S3: i16 = 1526;
    /// Your pet was hungry so it ate $s1.
    pub const YOUR_PET_WAS_HUNGRY_SO_IT_ATE_S1: i16 = 1527;
    /// You've sent a petition to the GM staff.
    pub const YOU_VE_SENT_A_PETITION_TO_THE_GM_STAFF: i16 = 1528;
    /// $s1 has invited you to join a Command Channel. Do you wish to accept?
    pub const S1_HAS_INVITED_YOU_TO_JOIN_A_COMMAND_CHANNEL_DO_YOU_WISH_TO_ACCEPT: i16 = 1529;
    /// Select a target or enter the name.
    pub const SELECT_A_TARGET_OR_ENTER_THE_NAME: i16 = 1530;
    /// Enter the name of the clan that you wish to declare war on.
    pub const ENTER_THE_NAME_OF_THE_CLAN_THAT_YOU_WISH_TO_DECLARE_WAR_ON: i16 = 1531;
    /// Enter the name of the clan that you wish to have a cease-fire with.
    pub const ENTER_THE_NAME_OF_THE_CLAN_THAT_YOU_WISH_TO_HAVE_A_CEASE_FIRE_WITH: i16 = 1532;
    /// Attention: $s1 picked up $s2.
    pub const ATTENTION_S1_PICKED_UP_S2: i16 = 1533;
    /// Attention: $s1 picked up +$s2 $s3.
    pub const ATTENTION_S1_PICKED_UP_S2_S3: i16 = 1534;
    /// Attention: $s1's pet picked up $s2.
    pub const ATTENTION_S1_S_PET_PICKED_UP_S2: i16 = 1535;
    /// Attention: $s1's pet picked up +$s2 $s3.
    pub const ATTENTION_S1_S_PET_PICKED_UP_S2_S3: i16 = 1536;
    /// Current Location: $s1, $s2, $s3 (near Rune Village)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_RUNE_VILLAGE: i16 = 1537;
    /// Current Location: $s1, $s2, $s3 (near the Town of Goddard)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_THE_TOWN_OF_GODDARD: i16 = 1538;
    /// Cargo has arrived at Talking Island Village.
    pub const CARGO_HAS_ARRIVED_AT_TALKING_ISLAND_VILLAGE: i16 = 1539;
    /// Cargo has arrived at the Dark Elf Village.
    pub const CARGO_HAS_ARRIVED_AT_THE_DARK_ELF_VILLAGE: i16 = 1540;
    /// Cargo has arrived at Elven Village.
    pub const CARGO_HAS_ARRIVED_AT_ELVEN_VILLAGE: i16 = 1541;
    /// Cargo has arrived at Orc Village.
    pub const CARGO_HAS_ARRIVED_AT_ORC_VILLAGE: i16 = 1542;
    /// Cargo has arrived at Dwarven Village.
    pub const CARGO_HAS_ARRIVED_AT_DWARVEN_VILLAGE: i16 = 1543;
    /// Cargo has arrived at Aden Castle Town.
    pub const CARGO_HAS_ARRIVED_AT_ADEN_CASTLE_TOWN: i16 = 1544;
    /// Cargo has arrived at the Town of Oren.
    pub const CARGO_HAS_ARRIVED_AT_THE_TOWN_OF_OREN: i16 = 1545;
    /// Cargo has arrived at Hunters Village.
    pub const CARGO_HAS_ARRIVED_AT_HUNTERS_VILLAGE: i16 = 1546;
    /// Cargo has arrived at the Town of Dion.
    pub const CARGO_HAS_ARRIVED_AT_THE_TOWN_OF_DION: i16 = 1547;
    /// Cargo has arrived at Floran Village.
    pub const CARGO_HAS_ARRIVED_AT_FLORAN_VILLAGE: i16 = 1548;
    /// Cargo has arrived at Gludin Village.
    pub const CARGO_HAS_ARRIVED_AT_GLUDIN_VILLAGE: i16 = 1549;
    /// Cargo has arrived at the Town of Gludio.
    pub const CARGO_HAS_ARRIVED_AT_THE_TOWN_OF_GLUDIO: i16 = 1550;
    /// Cargo has arrived at Giran Castle Town.
    pub const CARGO_HAS_ARRIVED_AT_GIRAN_CASTLE_TOWN: i16 = 1551;
    /// Cargo has arrived at Heine.
    pub const CARGO_HAS_ARRIVED_AT_HEINE: i16 = 1552;
    /// Cargo has arrived at Rune Village.
    pub const CARGO_HAS_ARRIVED_AT_RUNE_VILLAGE: i16 = 1553;
    /// Cargo has arrived at the Town of Goddard.
    pub const CARGO_HAS_ARRIVED_AT_THE_TOWN_OF_GODDARD: i16 = 1554;
    /// Do you want to cancel character deletion?
    pub const DO_YOU_WANT_TO_CANCEL_CHARACTER_DELETION: i16 = 1555;
    /// Your clan notice has been saved.
    pub const YOUR_CLAN_NOTICE_HAS_BEEN_SAVED: i16 = 1556;
    /// Seed price should be more than $s1 and less than $s2.
    pub const SEED_PRICE_SHOULD_BE_MORE_THAN_S1_AND_LESS_THAN_S2: i16 = 1557;
    /// The quantity of seed should be more than $s1 and less than $s2.
    pub const THE_QUANTITY_OF_SEED_SHOULD_BE_MORE_THAN_S1_AND_LESS_THAN_S2: i16 = 1558;
    /// Crop price should be more than $s1 and less than $s2.
    pub const CROP_PRICE_SHOULD_BE_MORE_THAN_S1_AND_LESS_THAN_S2: i16 = 1559;
    /// The quantity of crop should be more than $s1 and less than $s2 .
    pub const THE_QUANTITY_OF_CROP_SHOULD_BE_MORE_THAN_S1_AND_LESS_THAN_S2: i16 = 1560;
    /// The clan, $s1, has declared a Clan War.
    pub const THE_CLAN_S1_HAS_DECLARED_A_CLAN_WAR: i16 = 1561;
    /// A Clan War has been declared against the clan, $s1. If you are killed during the Clan War by members of the opposing clan, you will only lose a quarter of the normal experience from death.
    pub const A_CLAN_WAR_HAS_BEEN_DECLARED_AGAINST_THE_CLAN_S1_IF_YOU_ARE_KILLED_DURING_THE_CLAN_WAR_BY_MEMBERS_OF_THE_OPPOSING_CLAN_YOU_WILL_ONLY_LOSE_A_QUARTER_OF_THE_NORMAL_EXPERIENCE_FROM_DEATH: i16 = 1562;
    /// The clan, $s1, cannot declare a Clan War because their clan is less than level three, and or they do not have enough members.
    pub const THE_CLAN_S1_CANNOT_DECLARE_A_CLAN_WAR_BECAUSE_THEIR_CLAN_IS_LESS_THAN_LEVEL_THREE_AND_OR_THEY_DO_NOT_HAVE_ENOUGH_MEMBERS: i16 = 1563;
    /// A Clan War can be declared only if the clan is level three or above, and the number of clan members is fifteen or greater.
    pub const A_CLAN_WAR_CAN_BE_DECLARED_ONLY_IF_THE_CLAN_IS_LEVEL_THREE_OR_ABOVE_AND_THE_NUMBER_OF_CLAN_MEMBERS_IS_FIFTEEN_OR_GREATER: i16 = 1564;
    /// A Clan War cannot be declared against a clan that does not exist!
    pub const A_CLAN_WAR_CANNOT_BE_DECLARED_AGAINST_A_CLAN_THAT_DOES_NOT_EXIST: i16 = 1565;
    /// The clan, $s1, has decided to stop the war.
    pub const THE_CLAN_S1_HAS_DECIDED_TO_STOP_THE_WAR: i16 = 1566;
    /// The war against $s1 Clan has been stopped.
    pub const THE_WAR_AGAINST_S1_CLAN_HAS_BEEN_STOPPED: i16 = 1567;
    /// The target for declaration is wrong.
    pub const THE_TARGET_FOR_DECLARATION_IS_WRONG: i16 = 1568;
    /// A declaration of Clan War against an allied clan can't be made.
    pub const A_DECLARATION_OF_CLAN_WAR_AGAINST_AN_ALLIED_CLAN_CAN_T_BE_MADE: i16 = 1569;
    /// A declaration of war against more than 30 Clans can't be made at the same time.
    pub const A_DECLARATION_OF_WAR_AGAINST_MORE_THAN_30_CLANS_CAN_T_BE_MADE_AT_THE_SAME_TIME: i16 =
        1570;
    /// ======<Clans You've Declared War On>======
    pub const CLANS_YOU_VE_DECLARED_WAR_ON: i16 = 1571;
    /// ======<Clans That Have Declared War On You>======
    pub const CLANS_THAT_HAVE_DECLARED_WAR_ON_YOU: i16 = 1572;
    /// There are no clans that your clan has declared war against.
    pub const THERE_ARE_NO_CLANS_THAT_YOUR_CLAN_HAS_DECLARED_WAR_AGAINST: i16 = 1573;
    /// All is well. There are no clans that have declared war against your clan.
    pub const ALL_IS_WELL_THERE_ARE_NO_CLANS_THAT_HAVE_DECLARED_WAR_AGAINST_YOUR_CLAN: i16 = 1574;
    /// Command Channels can only be formed by a party leader who is also the leader of a level 5 clan.
    pub const COMMAND_CHANNELS_CAN_ONLY_BE_FORMED_BY_A_PARTY_LEADER_WHO_IS_ALSO_THE_LEADER_OF_A_LEVEL_5_CLAN: i16 = 1575;
    /// Pet uses the power of spirit.
    pub const PET_USES_THE_POWER_OF_SPIRIT: i16 = 1576;
    /// Servitor uses the power of spirit.
    pub const SERVITOR_USES_THE_POWER_OF_SPIRIT: i16 = 1577;
    /// Items are not available for a private store or private manufacture.
    pub const ITEMS_ARE_NOT_AVAILABLE_FOR_A_PRIVATE_STORE_OR_PRIVATE_MANUFACTURE: i16 = 1578;
    /// $s1's pet gained $s2 adena.
    pub const S1_S_PET_GAINED_S2_ADENA: i16 = 1579;
    /// The Command Channel has been formed.
    pub const THE_COMMAND_CHANNEL_HAS_BEEN_FORMED: i16 = 1580;
    /// The Command Channel has been disbanded.
    pub const THE_COMMAND_CHANNEL_HAS_BEEN_DISBANDED: i16 = 1581;
    /// You have joined the Command Channel.
    pub const YOU_HAVE_JOINED_THE_COMMAND_CHANNEL: i16 = 1582;
    /// You were dismissed from the Command Channel.
    pub const YOU_WERE_DISMISSED_FROM_THE_COMMAND_CHANNEL: i16 = 1583;
    /// $s1's party has been dismissed from the Command Channel.
    pub const S1_S_PARTY_HAS_BEEN_DISMISSED_FROM_THE_COMMAND_CHANNEL: i16 = 1584;
    /// The Command Channel has been disbanded.
    pub const THE_COMMAND_CHANNEL_HAS_BEEN_DISBANDED_2: i16 = 1585;
    /// You have quit the Command Channel.
    pub const YOU_HAVE_QUIT_THE_COMMAND_CHANNEL: i16 = 1586;
    /// $s1's party has left the Command Channel.
    pub const S1_S_PARTY_HAS_LEFT_THE_COMMAND_CHANNEL: i16 = 1587;
    /// The Command Channel is activated only when there are at least 5 parties participating.
    pub const THE_COMMAND_CHANNEL_IS_ACTIVATED_ONLY_WHEN_THERE_ARE_AT_LEAST_5_PARTIES_PARTICIPATING: i16 = 1588;
    /// Command Channel authority has been transferred to $s1.
    pub const COMMAND_CHANNEL_AUTHORITY_HAS_BEEN_TRANSFERRED_TO_S1: i16 = 1589;
    /// ===<Guild Info (Total Parties: $s1)>===
    pub const GUILD_INFO_TOTAL_PARTIES_S1: i16 = 1590;
    /// No user has been invited to the Command Channel.
    pub const NO_USER_HAS_BEEN_INVITED_TO_THE_COMMAND_CHANNEL: i16 = 1591;
    /// You can no longer set up a Command Channel.
    pub const YOU_CAN_NO_LONGER_SET_UP_A_COMMAND_CHANNEL: i16 = 1592;
    /// You do not have authority to invite someone to the Command Channel.
    pub const YOU_DO_NOT_HAVE_AUTHORITY_TO_INVITE_SOMEONE_TO_THE_COMMAND_CHANNEL: i16 = 1593;
    /// $s1's party is already a member of the Command Channel.
    pub const S1_S_PARTY_IS_ALREADY_A_MEMBER_OF_THE_COMMAND_CHANNEL: i16 = 1594;
    /// $s1 has succeeded.
    pub const S1_HAS_SUCCEEDED: i16 = 1595;
    /// You were hit by $s1!
    pub const YOU_WERE_HIT_BY_S1: i16 = 1596;
    /// $s1 has failed.
    pub const S1_HAS_FAILED: i16 = 1597;
    /// Soulshots and spiritshots are not available for a dead pet or servitor. Sad, isn't it?
    pub const SOULSHOTS_AND_SPIRITSHOTS_ARE_NOT_AVAILABLE_FOR_A_DEAD_PET_OR_SERVITOR_SAD_ISN_T_IT: i16 = 1598;
    /// You cannot 'observe' while you are in combat!
    pub const YOU_CANNOT_OBSERVE_WHILE_YOU_ARE_IN_COMBAT: i16 = 1599;
    /// Tomorrow's items will ALL be set to 0. Do you wish to continue?
    pub const TOMORROW_S_ITEMS_WILL_ALL_BE_SET_TO_0_DO_YOU_WISH_TO_CONTINUE: i16 = 1600;
    /// Tomorrow's items will all be set to the same value as today's items. Do you wish to continue?
    pub const TOMORROW_S_ITEMS_WILL_ALL_BE_SET_TO_THE_SAME_VALUE_AS_TODAY_S_ITEMS_DO_YOU_WISH_TO_CONTINUE: i16 = 1601;
    /// Only a party leader can access the Command Channel.
    pub const ONLY_A_PARTY_LEADER_CAN_ACCESS_THE_COMMAND_CHANNEL: i16 = 1602;
    /// Only channel opener can give All Command.
    pub const ONLY_CHANNEL_OPENER_CAN_GIVE_ALL_COMMAND: i16 = 1603;
    /// While dressed in formal wear, you can't use items that require all skills and casting operations.
    pub const WHILE_DRESSED_IN_FORMAL_WEAR_YOU_CAN_T_USE_ITEMS_THAT_REQUIRE_ALL_SKILLS_AND_CASTING_OPERATIONS: i16 = 1604;
    /// * Here, you can buy only seeds of $s1 Manor.
    pub const HERE_YOU_CAN_BUY_ONLY_SEEDS_OF_S1_MANOR: i16 = 1605;
    /// Congratulations - You've completed the third-class transfer quest!
    pub const CONGRATULATIONS_YOU_VE_COMPLETED_THE_THIRD_CLASS_TRANSFER_QUEST: i16 = 1606;
    /// $s1 adena has been withdrawn to pay for purchasing fees.
    pub const S1_ADENA_HAS_BEEN_WITHDRAWN_TO_PAY_FOR_PURCHASING_FEES: i16 = 1607;
    /// Due to insufficient adena you cannot buy another castle.
    pub const DUE_TO_INSUFFICIENT_ADENA_YOU_CANNOT_BUY_ANOTHER_CASTLE: i16 = 1608;
    /// War has already been declared against that clan... but I'll make note that you really don't like them.
    pub const WAR_HAS_ALREADY_BEEN_DECLARED_AGAINST_THAT_CLAN_BUT_I_LL_MAKE_NOTE_THAT_YOU_REALLY_DON_T_LIKE_THEM: i16 = 1609;
    /// Fool! You cannot declare war against your own clan!
    pub const FOOL_YOU_CANNOT_DECLARE_WAR_AGAINST_YOUR_OWN_CLAN: i16 = 1610;
    /// Party Leader: $s1
    pub const PARTY_LEADER_S1: i16 = 1611;
    /// =====<War List>=====
    pub const WAR_LIST: i16 = 1612;
    /// There is no clan listed on War List.
    pub const THERE_IS_NO_CLAN_LISTED_ON_WAR_LIST: i16 = 1613;
    /// You have joined a channel that was already open.
    pub const YOU_HAVE_JOINED_A_CHANNEL_THAT_WAS_ALREADY_OPEN: i16 = 1614;
    /// The number of remaining parties is $s1 until a channel is activated.
    pub const THE_NUMBER_OF_REMAINING_PARTIES_IS_S1_UNTIL_A_CHANNEL_IS_ACTIVATED: i16 = 1615;
    /// The Command Channel has been activated.
    pub const THE_COMMAND_CHANNEL_HAS_BEEN_ACTIVATED: i16 = 1616;
    /// You do not have the authority to use the Command Channel.
    pub const YOU_DO_NOT_HAVE_THE_AUTHORITY_TO_USE_THE_COMMAND_CHANNEL: i16 = 1617;
    /// The ferry from Rune Harbor to Gludin Harbor has been delayed.
    pub const THE_FERRY_FROM_RUNE_HARBOR_TO_GLUDIN_HARBOR_HAS_BEEN_DELAYED: i16 = 1618;
    /// The ferry from Gludin Harbor to Rune Harbor has been delayed.
    pub const THE_FERRY_FROM_GLUDIN_HARBOR_TO_RUNE_HARBOR_HAS_BEEN_DELAYED: i16 = 1619;
    /// Arrived at Rune Harbor.
    pub const ARRIVED_AT_RUNE_HARBOR: i16 = 1620;
    /// Departure for Gludin Harbor will take place in five minutes!
    pub const DEPARTURE_FOR_GLUDIN_HARBOR_WILL_TAKE_PLACE_IN_FIVE_MINUTES: i16 = 1621;
    /// Departure for Gludin Harbor will take place in one minute!
    pub const DEPARTURE_FOR_GLUDIN_HARBOR_WILL_TAKE_PLACE_IN_ONE_MINUTE: i16 = 1622;
    /// Make haste! We will be departing for Gludin Harbor shortly...
    pub const MAKE_HASTE_WE_WILL_BE_DEPARTING_FOR_GLUDIN_HARBOR_SHORTLY: i16 = 1623;
    /// We are now departing for Gludin Harbor. Hold on and enjoy the ride!
    pub const WE_ARE_NOW_DEPARTING_FOR_GLUDIN_HARBOR_HOLD_ON_AND_ENJOY_THE_RIDE: i16 = 1624;
    /// Departure for Rune Harbor will take place after anchoring for ten minutes.
    pub const DEPARTURE_FOR_RUNE_HARBOR_WILL_TAKE_PLACE_AFTER_ANCHORING_FOR_TEN_MINUTES: i16 = 1625;
    /// Departure for Rune Harbor will take place in five minutes!
    pub const DEPARTURE_FOR_RUNE_HARBOR_WILL_TAKE_PLACE_IN_FIVE_MINUTES: i16 = 1626;
    /// Departure for Rune Harbor will take place in one minute!
    pub const DEPARTURE_FOR_RUNE_HARBOR_WILL_TAKE_PLACE_IN_ONE_MINUTE: i16 = 1627;
    /// Make haste! We will be departing for Gludin Harbor shortly...
    pub const MAKE_HASTE_WE_WILL_BE_DEPARTING_FOR_GLUDIN_HARBOR_SHORTLY_2: i16 = 1628;
    /// We are now departing for Rune Harbor. Hold on and enjoy the ride!
    pub const WE_ARE_NOW_DEPARTING_FOR_RUNE_HARBOR_HOLD_ON_AND_ENJOY_THE_RIDE: i16 = 1629;
    /// The ferry from Rune Harbor will be arriving at Gludin Harbor in approximately 15 minutes.
    pub const THE_FERRY_FROM_RUNE_HARBOR_WILL_BE_ARRIVING_AT_GLUDIN_HARBOR_IN_APPROXIMATELY_15_MINUTES: i16 = 1630;
    /// The ferry from Rune Harbor will be arriving at Gludin Harbor in approximately 10 minutes.
    pub const THE_FERRY_FROM_RUNE_HARBOR_WILL_BE_ARRIVING_AT_GLUDIN_HARBOR_IN_APPROXIMATELY_10_MINUTES: i16 = 1631;
    /// The ferry from Rune Harbor will be arriving at Gludin Harbor in approximately 5 minutes.
    pub const THE_FERRY_FROM_RUNE_HARBOR_WILL_BE_ARRIVING_AT_GLUDIN_HARBOR_IN_APPROXIMATELY_5_MINUTES: i16 = 1632;
    /// The ferry from Rune Harbor will be arriving at Gludin Harbor in approximately 1 minute.
    pub const THE_FERRY_FROM_RUNE_HARBOR_WILL_BE_ARRIVING_AT_GLUDIN_HARBOR_IN_APPROXIMATELY_1_MINUTE: i16 = 1633;
    /// The ferry from Gludin Harbor will be arriving at Rune Harbor in approximately 15 minutes.
    pub const THE_FERRY_FROM_GLUDIN_HARBOR_WILL_BE_ARRIVING_AT_RUNE_HARBOR_IN_APPROXIMATELY_15_MINUTES: i16 = 1634;
    /// The ferry from Gludin Harbor will be arriving at Rune Harbor in approximately 10 minutes.
    pub const THE_FERRY_FROM_GLUDIN_HARBOR_WILL_BE_ARRIVING_AT_RUNE_HARBOR_IN_APPROXIMATELY_10_MINUTES: i16 = 1635;
    /// The ferry from Gludin Harbor will be arriving at Rune Harbor in approximately 5 minutes.
    pub const THE_FERRY_FROM_GLUDIN_HARBOR_WILL_BE_ARRIVING_AT_RUNE_HARBOR_IN_APPROXIMATELY_5_MINUTES: i16 = 1636;
    /// The ferry from Gludin Harbor will be arriving at Rune Harbor in approximately 1 minute.
    pub const THE_FERRY_FROM_GLUDIN_HARBOR_WILL_BE_ARRIVING_AT_RUNE_HARBOR_IN_APPROXIMATELY_1_MINUTE: i16 = 1637;
    /// You cannot fish while using a recipe book, private manufacture or private store.
    pub const YOU_CANNOT_FISH_WHILE_USING_A_RECIPE_BOOK_PRIVATE_MANUFACTURE_OR_PRIVATE_STORE: i16 =
        1638;
    /// Period $s1 of the Grand Olympiad Games has started!
    pub const PERIOD_S1_OF_THE_GRAND_OLYMPIAD_GAMES_HAS_STARTED: i16 = 1639;
    /// Period $s1 of the Grand Olympiad Games has now ended.
    pub const PERIOD_S1_OF_THE_GRAND_OLYMPIAD_GAMES_HAS_NOW_ENDED: i16 = 1640;
    /// Sharpen your swords, tighten the stitchings in your armor, and make haste to a Grand Olympiad Manager! Battles in the Grand Olympiad Games are now taking place!
    pub const SHARPEN_YOUR_SWORDS_TIGHTEN_THE_STITCHINGS_IN_YOUR_ARMOR_AND_MAKE_HASTE_TO_A_GRAND_OLYMPIAD_MANAGER_BATTLES_IN_THE_GRAND_OLYMPIAD_GAMES_ARE_NOW_TAKING_PLACE: i16 = 1641;
    /// Much carnage has been left for the cleanup crew of the Olympiad Stadium. Battles in the Grand Olympiad Games are now over!
    pub const MUCH_CARNAGE_HAS_BEEN_LEFT_FOR_THE_CLEANUP_CREW_OF_THE_OLYMPIAD_STADIUM_BATTLES_IN_THE_GRAND_OLYMPIAD_GAMES_ARE_NOW_OVER: i16 = 1642;
    /// Current Location: $s1, $s2, $s3 (Dimensional Gap)
    pub const CURRENT_LOCATION_S1_S2_S3_DIMENSIONAL_GAP: i16 = 1643;
    /// none
    pub const NONE: i16 = 1644;
    /// none
    pub const NONE_2: i16 = 1645;
    /// none
    pub const NONE_3: i16 = 1646;
    /// none
    pub const NONE_4: i16 = 1647;
    /// none
    pub const NONE_5: i16 = 1648;
    /// Play time is now accumulating.
    pub const PLAY_TIME_IS_NOW_ACCUMULATING: i16 = 1649;
    /// Due to high server traffic, your login attempt has failed. Please try again soon.
    pub const DUE_TO_HIGH_SERVER_TRAFFIC_YOUR_LOGIN_ATTEMPT_HAS_FAILED_PLEASE_TRY_AGAIN_SOON: i16 =
        1650;
    /// The Grand Olympiad Games are not currently in progress.
    pub const THE_GRAND_OLYMPIAD_GAMES_ARE_NOT_CURRENTLY_IN_PROGRESS: i16 = 1651;
    /// You are now recording gameplay.
    pub const YOU_ARE_NOW_RECORDING_GAMEPLAY: i16 = 1652;
    /// Your recording has been successfully stored. ($s1)
    pub const YOUR_RECORDING_HAS_BEEN_SUCCESSFULLY_STORED_S1: i16 = 1653;
    /// The attempt to record the replay file has failed.
    pub const THE_ATTEMPT_TO_RECORD_THE_REPLAY_FILE_HAS_FAILED: i16 = 1654;
    /// You caught something smelly and scary, maybe you should throw it back!?
    pub const YOU_CAUGHT_SOMETHING_SMELLY_AND_SCARY_MAYBE_YOU_SHOULD_THROW_IT_BACK: i16 = 1655;
    /// You have successfully traded the item with the NPC.
    pub const YOU_HAVE_SUCCESSFULLY_TRADED_THE_ITEM_WITH_THE_NPC: i16 = 1656;
    /// $s1 has earned $s2 points in the Grand Olympiad Games.
    pub const S1_HAS_EARNED_S2_POINTS_IN_THE_GRAND_OLYMPIAD_GAMES: i16 = 1657;
    /// $s1 has lost $s2 points in the Grand Olympiad Games.
    pub const S1_HAS_LOST_S2_POINTS_IN_THE_GRAND_OLYMPIAD_GAMES: i16 = 1658;
    /// Current Location: $s1, $s2, $s3 (Cemetery of the Empire).
    pub const CURRENT_LOCATION_S1_S2_S3_CEMETERY_OF_THE_EMPIRE: i16 = 1659;
    /// The channel was opened by: $s1
    pub const THE_CHANNEL_WAS_OPENED_BY_S1: i16 = 1660;
    /// $s1 has obtained $s3 $s2s.
    pub const S1_HAS_OBTAINED_S3_S2S: i16 = 1661;
    /// The fish are no longer biting here because you've caught too many! Try fishing in another location.
    pub const THE_FISH_ARE_NO_LONGER_BITING_HERE_BECAUSE_YOU_VE_CAUGHT_TOO_MANY_TRY_FISHING_IN_ANOTHER_LOCATION: i16 = 1662;
    /// The clan crest was successfully registered. Remember, only a clan that owns a clan hall or castle can have their crest displayed.
    pub const THE_CLAN_CREST_WAS_SUCCESSFULLY_REGISTERED_REMEMBER_ONLY_A_CLAN_THAT_OWNS_A_CLAN_HALL_OR_CASTLE_CAN_HAVE_THEIR_CREST_DISPLAYED: i16 = 1663;
    /// The fish is resisting your efforts to haul it in! Look at that bobber go!
    pub const THE_FISH_IS_RESISTING_YOUR_EFFORTS_TO_HAUL_IT_IN_LOOK_AT_THAT_BOBBER_GO: i16 = 1664;
    /// You've worn that fish out! It can't even pull the bobber under the water!
    pub const YOU_VE_WORN_THAT_FISH_OUT_IT_CAN_T_EVEN_PULL_THE_BOBBER_UNDER_THE_WATER: i16 = 1665;
    /// You have obtained +$s1$s2.
    pub const YOU_HAVE_OBTAINED_S1_S2: i16 = 1666;
    /// Lethal Strike!
    pub const LETHAL_STRIKE: i16 = 1667;
    /// Your lethal strike was successful!
    pub const YOUR_LETHAL_STRIKE_WAS_SUCCESSFUL: i16 = 1668;
    /// There was nothing found inside of that.
    pub const THERE_WAS_NOTHING_FOUND_INSIDE_OF_THAT: i16 = 1669;
    /// Due to your Reeling and/or Pumping skill being three or more levels higher than your Fishing skill, a 50 damage penalty will be applied.
    pub const DUE_TO_YOUR_REELING_AND_OR_PUMPING_SKILL_BEING_THREE_OR_MORE_LEVELS_HIGHER_THAN_YOUR_FISHING_SKILL_A_50_DAMAGE_PENALTY_WILL_BE_APPLIED: i16 = 1670;
    /// Your reeling was successful! (Mastery Penalty:$s1 )
    pub const YOUR_REELING_WAS_SUCCESSFUL_MASTERY_PENALTY_S1: i16 = 1671;
    /// Your pumping was successful! (Mastery Penalty:$s1 )
    pub const YOUR_PUMPING_WAS_SUCCESSFUL_MASTERY_PENALTY_S1: i16 = 1672;
    /// Your current record for this Grand Olympiad is $s1 match(es), $s2 win(s) and $s3 defeat(s). You have earned $s4 Olympiad Point(s).
    pub const YOUR_CURRENT_RECORD_FOR_THIS_GRAND_OLYMPIAD_IS_S1_MATCH_ES_S2_WIN_S_AND_S3_DEFEAT_S_YOU_HAVE_EARNED_S4_OLYMPIAD_POINT_S: i16 = 1673;
    /// This command can only be used by a Noblesse.
    pub const THIS_COMMAND_CAN_ONLY_BE_USED_BY_A_NOBLESSE: i16 = 1674;
    /// A manor cannot be set up between 6 a.m. and 8 p.m.
    pub const A_MANOR_CANNOT_BE_SET_UP_BETWEEN_6_A_M_AND_8_P_M: i16 = 1675;
    /// You do not have a servitor or pet and therefore cannot use the automatic-use function.
    pub const YOU_DO_NOT_HAVE_A_SERVITOR_OR_PET_AND_THEREFORE_CANNOT_USE_THE_AUTOMATIC_USE_FUNCTION: i16 = 1676;
    /// A cease-fire during a Clan War can not be called while members of your clan are engaged in battle.
    pub const A_CEASE_FIRE_DURING_A_CLAN_WAR_CAN_NOT_BE_CALLED_WHILE_MEMBERS_OF_YOUR_CLAN_ARE_ENGAGED_IN_BATTLE: i16 = 1677;
    /// You have not declared a Clan War against the clan $s1.
    pub const YOU_HAVE_NOT_DECLARED_A_CLAN_WAR_AGAINST_THE_CLAN_S1: i16 = 1678;
    /// Only the creator of a channel can issue a global command.
    pub const ONLY_THE_CREATOR_OF_A_CHANNEL_CAN_ISSUE_A_GLOBAL_COMMAND: i16 = 1679;
    /// $s1 has declined the channel invitation.
    pub const S1_HAS_DECLINED_THE_CHANNEL_INVITATION: i16 = 1680;
    /// Since $s1 did not respond, your channel invitation has failed.
    pub const SINCE_S1_DID_NOT_RESPOND_YOUR_CHANNEL_INVITATION_HAS_FAILED: i16 = 1681;
    /// Only the creator of a channel can use the channel dismiss command.
    pub const ONLY_THE_CREATOR_OF_A_CHANNEL_CAN_USE_THE_CHANNEL_DISMISS_COMMAND: i16 = 1682;
    /// Only a party leader can choose the option to leave a channel.
    pub const ONLY_A_PARTY_LEADER_CAN_CHOOSE_THE_OPTION_TO_LEAVE_A_CHANNEL: i16 = 1683;
    /// A Clan War can not be declared against a clan that is being dissolved.
    pub const A_CLAN_WAR_CAN_NOT_BE_DECLARED_AGAINST_A_CLAN_THAT_IS_BEING_DISSOLVED: i16 = 1684;
    /// You are unable to equip this item when your PK count is greater than or equal to one.
    pub const YOU_ARE_UNABLE_TO_EQUIP_THIS_ITEM_WHEN_YOUR_PK_COUNT_IS_GREATER_THAN_OR_EQUAL_TO_ONE: i16 = 1685;
    /// Stones and mortar tumble to the earth - the castle wall has taken damage!
    pub const STONES_AND_MORTAR_TUMBLE_TO_THE_EARTH_THE_CASTLE_WALL_HAS_TAKEN_DAMAGE: i16 = 1686;
    /// This area cannot be entered while mounted atop of a Wyvern. You will be dismounted from your Wyvern if you do not leave!
    pub const THIS_AREA_CANNOT_BE_ENTERED_WHILE_MOUNTED_ATOP_OF_A_WYVERN_YOU_WILL_BE_DISMOUNTED_FROM_YOUR_WYVERN_IF_YOU_DO_NOT_LEAVE: i16 = 1687;
    /// You cannot enchant while operating a Private Store or Private Workshop.
    pub const YOU_CANNOT_ENCHANT_WHILE_OPERATING_A_PRIVATE_STORE_OR_PRIVATE_WORKSHOP: i16 = 1688;
    /// You have already joined the waiting list for a class specific match.
    pub const YOU_HAVE_ALREADY_JOINED_THE_WAITING_LIST_FOR_A_CLASS_SPECIFIC_MATCH: i16 = 1689;
    /// You have already joined the waiting list for a non-class specific match.
    pub const YOU_HAVE_ALREADY_JOINED_THE_WAITING_LIST_FOR_A_NON_CLASS_SPECIFIC_MATCH: i16 = 1690;
    /// You can't join a Grand Olympiad Game match with that much stuff on you! Reduce your weight to below 80 percent full and request to join again!
    pub const YOU_CAN_T_JOIN_A_GRAND_OLYMPIAD_GAME_MATCH_WITH_THAT_MUCH_STUFF_ON_YOU_REDUCE_YOUR_WEIGHT_TO_BELOW_80_PERCENT_FULL_AND_REQUEST_TO_JOIN_AGAIN: i16 = 1691;
    /// You have changed from your main class to a subclass and therefore are removed from the Grand Olympiad Games waiting list.
    pub const YOU_HAVE_CHANGED_FROM_YOUR_MAIN_CLASS_TO_A_SUBCLASS_AND_THEREFORE_ARE_REMOVED_FROM_THE_GRAND_OLYMPIAD_GAMES_WAITING_LIST: i16 = 1692;
    /// You may not observe a Grand Olympiad Games match while you are on the waiting list.
    pub const YOU_MAY_NOT_OBSERVE_A_GRAND_OLYMPIAD_GAMES_MATCH_WHILE_YOU_ARE_ON_THE_WAITING_LIST:
        i16 = 1693;
    /// Only a clan leader that is a Noblesse can view the Siege War Status window during a siege war.
    pub const ONLY_A_CLAN_LEADER_THAT_IS_A_NOBLESSE_CAN_VIEW_THE_SIEGE_WAR_STATUS_WINDOW_DURING_A_SIEGE_WAR: i16 = 1694;
    /// You can only use that during a Siege War!
    pub const YOU_CAN_ONLY_USE_THAT_DURING_A_SIEGE_WAR: i16 = 1695;
    /// Your accumulated play time is $s1.
    pub const YOUR_ACCUMULATED_PLAY_TIME_IS_S1: i16 = 1696;
    /// Your accumulated play time has reached Fatigue level, so you will receive experience or item drops at only 50 percent of the normal rate. For the sake of you physical and emotional health, we encourage you to log out as soon as possible and take a break before returning.
    pub const YOUR_ACCUMULATED_PLAY_TIME_HAS_REACHED_FATIGUE_LEVEL_SO_YOU_WILL_RECEIVE_EXPERIENCE_OR_ITEM_DROPS_AT_ONLY_50_PERCENT_OF_THE_NORMAL_RATE_FOR_THE_SAKE_OF_YOU_PHYSICAL_AND_EMOTIONAL_HEALTH_WE_ENCOURAGE_YOU_TO_LOG_OUT_AS_SOON_AS_POSSIBLE_AND_TAKE_A_BREAK_BEFORE_RETURNING: i16 = 1697;
    /// Your accumulated play time has reached Ill-health level, so you will no longer gain experience or item drops. For the sake of your physical and emotional health, please log out as soon as possible and take a break. Once you have been logged out for at least 5 hours, the experience and item drop rate penalties will be removed.
    pub const YOUR_ACCUMULATED_PLAY_TIME_HAS_REACHED_ILL_HEALTH_LEVEL_SO_YOU_WILL_NO_LONGER_GAIN_EXPERIENCE_OR_ITEM_DROPS_FOR_THE_SAKE_OF_YOUR_PHYSICAL_AND_EMOTIONAL_HEALTH_PLEASE_LOG_OUT_AS_SOON_AS_POSSIBLE_AND_TAKE_A_BREAK_ONCE_YOU_HAVE_BEEN_LOGGED_OUT_FOR_AT_LEAST_5_HOURS_THE_EXPERIENCE_AND_ITEM_DROP_RATE_PENALTIES_WILL_BE_REMOVED: i16 = 1698;
    /// You cannot dismiss a party member by force.
    pub const YOU_CANNOT_DISMISS_A_PARTY_MEMBER_BY_FORCE: i16 = 1699;
    /// You don't have enough spiritshots needed for a pet/servitor.
    pub const YOU_DON_T_HAVE_ENOUGH_SPIRITSHOTS_NEEDED_FOR_A_PET_SERVITOR: i16 = 1700;
    /// You don't have enough soulshots needed for a pet/servitor.
    pub const YOU_DON_T_HAVE_ENOUGH_SOULSHOTS_NEEDED_FOR_A_PET_SERVITOR: i16 = 1701;
    /// $s1 is using a third party program.
    pub const S1_IS_USING_A_THIRD_PARTY_PROGRAM: i16 = 1702;
    /// The previously investigated user is not using a third party program.
    pub const THE_PREVIOUSLY_INVESTIGATED_USER_IS_NOT_USING_A_THIRD_PARTY_PROGRAM: i16 = 1703;
    /// Please close the the setup window for your private manufacturing store or private store, and try again.
    pub const PLEASE_CLOSE_THE_THE_SETUP_WINDOW_FOR_YOUR_PRIVATE_MANUFACTURING_STORE_OR_PRIVATE_STORE_AND_TRY_AGAIN: i16 = 1704;
    /// PC Bang Points acquisition period. Points acquisition period left $s1 hour.
    pub const PC_BANG_POINTS_ACQUISITION_PERIOD_POINTS_ACQUISITION_PERIOD_LEFT_S1_HOUR: i16 = 1705;
    /// PC Bang Points use period. Points use period left $s1 hour.
    pub const PC_BANG_POINTS_USE_PERIOD_POINTS_USE_PERIOD_LEFT_S1_HOUR: i16 = 1706;
    /// You acquired $s1 PC Bang Point.
    pub const YOU_ACQUIRED_S1_PC_BANG_POINT: i16 = 1707;
    /// Double points! You acquired $s1 PC Bang Point.
    pub const DOUBLE_POINTS_YOU_ACQUIRED_S1_PC_BANG_POINT: i16 = 1708;
    /// You are using $s1 point.
    pub const YOU_ARE_USING_S1_POINT: i16 = 1709;
    /// You are short of accumulated points.
    pub const YOU_ARE_SHORT_OF_ACCUMULATED_POINTS: i16 = 1710;
    /// PC Bang Points use period has expired.
    pub const PC_BANG_POINTS_USE_PERIOD_HAS_EXPIRED: i16 = 1711;
    /// The PC Bang Points accumulation period has expired.
    pub const THE_PC_BANG_POINTS_ACCUMULATION_PERIOD_HAS_EXPIRED: i16 = 1712;
    /// The games may be delayed due to an insufficient number of players waiting.
    pub const THE_GAMES_MAY_BE_DELAYED_DUE_TO_AN_INSUFFICIENT_NUMBER_OF_PLAYERS_WAITING: i16 = 1713;
    /// Current Location: $s1, $s2, $s3 (Near the Town of Schuttgart)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_THE_TOWN_OF_SCHUTTGART: i16 = 1714;
    /// This is a Peaceful Zone - PvP is not allowed in this area.
    pub const THIS_IS_A_PEACEFUL_ZONE_PVP_IS_NOT_ALLOWED_IN_THIS_AREA: i16 = 1715;
    /// Altered Zone
    pub const ALTERED_ZONE: i16 = 1716;
    /// Siege War Zone - A siege is currently in progress in this area. If a character dies in this zone, their resurrection ability may be restricted.
    pub const SIEGE_WAR_ZONE_A_SIEGE_IS_CURRENTLY_IN_PROGRESS_IN_THIS_AREA_IF_A_CHARACTER_DIES_IN_THIS_ZONE_THEIR_RESURRECTION_ABILITY_MAY_BE_RESTRICTED: i16 = 1717;
    /// General Field
    pub const GENERAL_FIELD: i16 = 1718;
    /// Seven Signs Zone - Although a character's level may increase while in this area, HP and MP will not be regenerated.
    pub const SEVEN_SIGNS_ZONE_ALTHOUGH_A_CHARACTER_S_LEVEL_MAY_INCREASE_WHILE_IN_THIS_AREA_HP_AND_MP_WILL_NOT_BE_REGENERATED: i16 = 1719;
    /// ---
    pub const EMPTY_6: i16 = 1720;
    /// Combat Zone
    pub const COMBAT_ZONE: i16 = 1721;
    /// Please enter the name of the item you wish to search for.
    pub const PLEASE_ENTER_THE_NAME_OF_THE_ITEM_YOU_WISH_TO_SEARCH_FOR: i16 = 1722;
    /// Please take a moment to provide feedback about the petition service.
    pub const PLEASE_TAKE_A_MOMENT_TO_PROVIDE_FEEDBACK_ABOUT_THE_PETITION_SERVICE: i16 = 1723;
    /// A servitor whom is engaged in battle cannot be de-activated.
    pub const A_SERVITOR_WHOM_IS_ENGAGED_IN_BATTLE_CANNOT_BE_DE_ACTIVATED: i16 = 1724;
    /// You have earned $s1 raid point(s).
    pub const YOU_HAVE_EARNED_S1_RAID_POINT_S: i16 = 1725;
    /// $s1 has disappeared since its allowed time period has expired.
    pub const S1_HAS_DISAPPEARED_SINCE_ITS_ALLOWED_TIME_PERIOD_HAS_EXPIRED: i16 = 1726;
    /// $s1 has invited you to a party room. Would you like to accept the invitation?
    pub const S1_HAS_INVITED_YOU_TO_A_PARTY_ROOM_WOULD_YOU_LIKE_TO_ACCEPT_THE_INVITATION: i16 =
        1727;
    /// The recipient of your invitation did not accept the party matching invitation.
    pub const THE_RECIPIENT_OF_YOUR_INVITATION_DID_NOT_ACCEPT_THE_PARTY_MATCHING_INVITATION: i16 =
        1728;
    /// You cannot join a Command Channel while teleporting.
    pub const YOU_CANNOT_JOIN_A_COMMAND_CHANNEL_WHILE_TELEPORTING: i16 = 1729;
    /// To establish a Clan Academy, your clan must be Level 5 or higher.
    pub const TO_ESTABLISH_A_CLAN_ACADEMY_YOUR_CLAN_MUST_BE_LEVEL_5_OR_HIGHER: i16 = 1730;
    /// Only the clan leader can create a Clan Academy.
    pub const ONLY_THE_CLAN_LEADER_CAN_CREATE_A_CLAN_ACADEMY: i16 = 1731;
    /// To create a Clan Academy, a Blood Mark is needed.
    pub const TO_CREATE_A_CLAN_ACADEMY_A_BLOOD_MARK_IS_NEEDED: i16 = 1732;
    /// You do not have enough adena to create a Clan Academy.
    pub const YOU_DO_NOT_HAVE_ENOUGH_ADENA_TO_CREATE_A_CLAN_ACADEMY: i16 = 1733;
    /// To join a Clan Academy, characters must be Level 40 or below, not belong another clan and not yet completed their 2nd class transfer.
    pub const TO_JOIN_A_CLAN_ACADEMY_CHARACTERS_MUST_BE_LEVEL_40_OR_BELOW_NOT_BELONG_ANOTHER_CLAN_AND_NOT_YET_COMPLETED_THEIR_2ND_CLASS_TRANSFER: i16 = 1734;
    /// $s1 does not meet the requirements to join a Clan Academy.
    pub const S1_DOES_NOT_MEET_THE_REQUIREMENTS_TO_JOIN_A_CLAN_ACADEMY: i16 = 1735;
    /// The Clan Academy has reached its maximum enrollment.
    pub const THE_CLAN_ACADEMY_HAS_REACHED_ITS_MAXIMUM_ENROLLMENT: i16 = 1736;
    /// Your clan has not established a Clan Academy but is eligible to do so.
    pub const YOUR_CLAN_HAS_NOT_ESTABLISHED_A_CLAN_ACADEMY_BUT_IS_ELIGIBLE_TO_DO_SO: i16 = 1737;
    /// Your clan has already established a Clan Academy.
    pub const YOUR_CLAN_HAS_ALREADY_ESTABLISHED_A_CLAN_ACADEMY: i16 = 1738;
    /// Would you like to create a Clan Academy?
    pub const WOULD_YOU_LIKE_TO_CREATE_A_CLAN_ACADEMY: i16 = 1739;
    /// Please enter the name of the Clan Academy.
    pub const PLEASE_ENTER_THE_NAME_OF_THE_CLAN_ACADEMY: i16 = 1740;
    /// Congratulations! The $s1's Clan Academy has been created.
    pub const CONGRATULATIONS_THE_S1_S_CLAN_ACADEMY_HAS_BEEN_CREATED: i16 = 1741;
    /// A message inviting $s1 to join the Clan Academy is being sent.
    pub const A_MESSAGE_INVITING_S1_TO_JOIN_THE_CLAN_ACADEMY_IS_BEING_SENT: i16 = 1742;
    /// To open a Clan Academy, the leader of a Level 5 clan or above must pay XX Proofs of Blood or a certain amount of adena.
    pub const TO_OPEN_A_CLAN_ACADEMY_THE_LEADER_OF_A_LEVEL_5_CLAN_OR_ABOVE_MUST_PAY_XX_PROOFS_OF_BLOOD_OR_A_CERTAIN_AMOUNT_OF_ADENA: i16 = 1743;
    /// There was no response to your invitation to join the Clan Academy, so the invitation has been rescinded.
    pub const THERE_WAS_NO_RESPONSE_TO_YOUR_INVITATION_TO_JOIN_THE_CLAN_ACADEMY_SO_THE_INVITATION_HAS_BEEN_RESCINDED: i16 = 1744;
    /// The recipient of your invitation to join the Clan Academy has declined.
    pub const THE_RECIPIENT_OF_YOUR_INVITATION_TO_JOIN_THE_CLAN_ACADEMY_HAS_DECLINED: i16 = 1745;
    /// You have already joined a Clan Academy.
    pub const YOU_HAVE_ALREADY_JOINED_A_CLAN_ACADEMY: i16 = 1746;
    /// $s1 has sent you an invitation to join the Clan Academy belonging to the $s2 clan. Do you accept?
    pub const S1_HAS_SENT_YOU_AN_INVITATION_TO_JOIN_THE_CLAN_ACADEMY_BELONGING_TO_THE_S2_CLAN_DO_YOU_ACCEPT: i16 = 1747;
    /// Clan Academy member $s1 has successfully completed the 2nd class transfer and obtained $s2 Clan Reputation points.
    pub const CLAN_ACADEMY_MEMBER_S1_HAS_SUCCESSFULLY_COMPLETED_THE_2ND_CLASS_TRANSFER_AND_OBTAINED_S2_CLAN_REPUTATION_POINTS: i16 = 1748;
    /// Congratulations! You will now graduate from the Clan Academy and leave your current clan. As a graduate of the academy, you can immediately join a clan as a regular member without being subject to any penalties.
    pub const CONGRATULATIONS_YOU_WILL_NOW_GRADUATE_FROM_THE_CLAN_ACADEMY_AND_LEAVE_YOUR_CURRENT_CLAN_AS_A_GRADUATE_OF_THE_ACADEMY_YOU_CAN_IMMEDIATELY_JOIN_A_CLAN_AS_A_REGULAR_MEMBER_WITHOUT_BEING_SUBJECT_TO_ANY_PENALTIES: i16 = 1749;
    /// If you possess $s1, you cannot participate in the Olympiad.
    pub const IF_YOU_POSSESS_S1_YOU_CANNOT_PARTICIPATE_IN_THE_OLYMPIAD: i16 = 1750;
    /// The Grand Master has given you a commemorative item.
    pub const THE_GRAND_MASTER_HAS_GIVEN_YOU_A_COMMEMORATIVE_ITEM: i16 = 1751;
    /// Since the clan has received a graduate of the Clan Academy, it has earned $s1 points toward its reputation score.
    pub const SINCE_THE_CLAN_HAS_RECEIVED_A_GRADUATE_OF_THE_CLAN_ACADEMY_IT_HAS_EARNED_S1_POINTS_TOWARD_ITS_REPUTATION_SCORE: i16 = 1752;
    /// The clan leader has decreed that that particular privilege cannot be granted to a Clan Academy member.
    pub const THE_CLAN_LEADER_HAS_DECREED_THAT_THAT_PARTICULAR_PRIVILEGE_CANNOT_BE_GRANTED_TO_A_CLAN_ACADEMY_MEMBER: i16 = 1753;
    /// That privilege cannot be granted to a Clan Academy member.
    pub const THAT_PRIVILEGE_CANNOT_BE_GRANTED_TO_A_CLAN_ACADEMY_MEMBER: i16 = 1754;
    /// $s2 has been designated as the apprentice of clan member $s1.
    pub const S2_HAS_BEEN_DESIGNATED_AS_THE_APPRENTICE_OF_CLAN_MEMBER_S1: i16 = 1755;
    /// Your apprentice, $s1, has logged in.
    pub const YOUR_APPRENTICE_S1_HAS_LOGGED_IN: i16 = 1756;
    /// Your apprentice, $s1, has logged out.
    pub const YOUR_APPRENTICE_S1_HAS_LOGGED_OUT: i16 = 1757;
    /// Your sponsor, $s1, has logged in.
    pub const YOUR_SPONSOR_S1_HAS_LOGGED_IN: i16 = 1758;
    /// Your sponsor, $s1, has logged out.
    pub const YOUR_SPONSOR_S1_HAS_LOGGED_OUT: i16 = 1759;
    /// Clan member $s1's title has been changed to $s2.
    pub const CLAN_MEMBER_S1_S_TITLE_HAS_BEEN_CHANGED_TO_S2: i16 = 1760;
    /// Clan member $s1's privilege level has been changed to $s2.
    pub const CLAN_MEMBER_S1_S_PRIVILEGE_LEVEL_HAS_BEEN_CHANGED_TO_S2: i16 = 1761;
    /// You do not have the right to dismiss an apprentice.
    pub const YOU_DO_NOT_HAVE_THE_RIGHT_TO_DISMISS_AN_APPRENTICE: i16 = 1762;
    /// $s2, clan member $s1's apprentice, has been removed.
    pub const S2_CLAN_MEMBER_S1_S_APPRENTICE_HAS_BEEN_REMOVED: i16 = 1763;
    /// This item can only be worn by a member of the Clan Academy.
    pub const THIS_ITEM_CAN_ONLY_BE_WORN_BY_A_MEMBER_OF_THE_CLAN_ACADEMY: i16 = 1764;
    /// As a graduate of the Clan Academy, you can no longer wear this item.
    pub const AS_A_GRADUATE_OF_THE_CLAN_ACADEMY_YOU_CAN_NO_LONGER_WEAR_THIS_ITEM: i16 = 1765;
    /// An application to join the clan has been sent to $s1 in $s2.
    pub const AN_APPLICATION_TO_JOIN_THE_CLAN_HAS_BEEN_SENT_TO_S1_IN_S2: i16 = 1766;
    /// An application to join the Clan Academy has been sent to $s1.
    pub const AN_APPLICATION_TO_JOIN_THE_CLAN_ACADEMY_HAS_BEEN_SENT_TO_S1: i16 = 1767;
    /// $s1 has invited you to join the Clan Academy of $s2 clan. Would you like to join?
    pub const S1_HAS_INVITED_YOU_TO_JOIN_THE_CLAN_ACADEMY_OF_S2_CLAN_WOULD_YOU_LIKE_TO_JOIN: i16 =
        1768;
    /// $s1 has sent you an invitation to join the $s3 Order of Knights under the $s2 clan. Would you like to join?
    pub const S1_HAS_SENT_YOU_AN_INVITATION_TO_JOIN_THE_S3_ORDER_OF_KNIGHTS_UNDER_THE_S2_CLAN_WOULD_YOU_LIKE_TO_JOIN: i16 = 1769;
    /// The clan's reputation score has dropped below 0. The clan may face certain penalties as a result.
    pub const THE_CLAN_S_REPUTATION_SCORE_HAS_DROPPED_BELOW_0_THE_CLAN_MAY_FACE_CERTAIN_PENALTIES_AS_A_RESULT: i16 = 1770;
    /// Now that your clan level is above Level 5, it can accumulate clan reputation points.
    pub const NOW_THAT_YOUR_CLAN_LEVEL_IS_ABOVE_LEVEL_5_IT_CAN_ACCUMULATE_CLAN_REPUTATION_POINTS:
        i16 = 1771;
    /// Since your clan was defeated in a siege, $s1 points have been deducted from your clan's reputation score and given to the opposing clan.
    pub const SINCE_YOUR_CLAN_WAS_DEFEATED_IN_A_SIEGE_S1_POINTS_HAVE_BEEN_DEDUCTED_FROM_YOUR_CLAN_S_REPUTATION_SCORE_AND_GIVEN_TO_THE_OPPOSING_CLAN: i16 = 1772;
    /// Since your clan emerged victorious from the siege, $s1 points have been added to your clan's reputation score.
    pub const SINCE_YOUR_CLAN_EMERGED_VICTORIOUS_FROM_THE_SIEGE_S1_POINTS_HAVE_BEEN_ADDED_TO_YOUR_CLAN_S_REPUTATION_SCORE: i16 = 1773;
    /// Your clan's newly acquired contested clan hall has added $s1 points to your clan's reputation score.
    pub const YOUR_CLAN_S_NEWLY_ACQUIRED_CONTESTED_CLAN_HALL_HAS_ADDED_S1_POINTS_TO_YOUR_CLAN_S_REPUTATION_SCORE: i16 = 1774;
    /// Clan member $s1 was an active member of the highest-ranked party in the Festival of Darkness. $s2 points have been added to your clan's reputation score.
    pub const CLAN_MEMBER_S1_WAS_AN_ACTIVE_MEMBER_OF_THE_HIGHEST_RANKED_PARTY_IN_THE_FESTIVAL_OF_DARKNESS_S2_POINTS_HAVE_BEEN_ADDED_TO_YOUR_CLAN_S_REPUTATION_SCORE: i16 = 1775;
    /// Clan member $s1 was named a hero. $2s points have been added to your clan's reputation score.
    pub const CLAN_MEMBER_S1_WAS_NAMED_A_HERO_2S_POINTS_HAVE_BEEN_ADDED_TO_YOUR_CLAN_S_REPUTATION_SCORE: i16 = 1776;
    /// You have successfully completed a clan quest. $s1 points have been added to your clan's reputation score.
    pub const YOU_HAVE_SUCCESSFULLY_COMPLETED_A_CLAN_QUEST_S1_POINTS_HAVE_BEEN_ADDED_TO_YOUR_CLAN_S_REPUTATION_SCORE: i16 = 1777;
    /// An opposing clan has captured your clan's contested clan hall. $s1 points have been deducted from your clan's reputation score.
    pub const AN_OPPOSING_CLAN_HAS_CAPTURED_YOUR_CLAN_S_CONTESTED_CLAN_HALL_S1_POINTS_HAVE_BEEN_DEDUCTED_FROM_YOUR_CLAN_S_REPUTATION_SCORE: i16 = 1778;
    /// After losing the contested clan hall, 300 points have been deducted from your clan's reputation score.
    pub const AFTER_LOSING_THE_CONTESTED_CLAN_HALL_300_POINTS_HAVE_BEEN_DEDUCTED_FROM_YOUR_CLAN_S_REPUTATION_SCORE: i16 = 1779;
    /// Your clan has captured your opponent's contested clan hall. $s1 points have been deducted from your opponent's clan reputation score.
    pub const YOUR_CLAN_HAS_CAPTURED_YOUR_OPPONENT_S_CONTESTED_CLAN_HALL_S1_POINTS_HAVE_BEEN_DEDUCTED_FROM_YOUR_OPPONENT_S_CLAN_REPUTATION_SCORE: i16 = 1780;
    /// Your clan has added $1s points to its clan reputation score.
    pub const YOUR_CLAN_HAS_ADDED_1S_POINTS_TO_ITS_CLAN_REPUTATION_SCORE: i16 = 1781;
    /// Your clan member $s1 was killed. $s2 points have been deducted from your clan's reputation score and added to your opponent's clan reputation score.
    pub const YOUR_CLAN_MEMBER_S1_WAS_KILLED_S2_POINTS_HAVE_BEEN_DEDUCTED_FROM_YOUR_CLAN_S_REPUTATION_SCORE_AND_ADDED_TO_YOUR_OPPONENT_S_CLAN_REPUTATION_SCORE: i16 = 1782;
    /// For killing an opposing clan member, $s1 points have been deducted from your opponents' clan reputation score.
    pub const FOR_KILLING_AN_OPPOSING_CLAN_MEMBER_S1_POINTS_HAVE_BEEN_DEDUCTED_FROM_YOUR_OPPONENTS_CLAN_REPUTATION_SCORE: i16 = 1783;
    /// Your clan has failed to defend the castle. $s1 points have been deducted from your clan's reputation score and added to your opponents'.
    pub const YOUR_CLAN_HAS_FAILED_TO_DEFEND_THE_CASTLE_S1_POINTS_HAVE_BEEN_DEDUCTED_FROM_YOUR_CLAN_S_REPUTATION_SCORE_AND_ADDED_TO_YOUR_OPPONENTS: i16 = 1784;
    /// The clan you belong to has been initialized. $s1 points have been deducted from your clan reputation score.
    pub const THE_CLAN_YOU_BELONG_TO_HAS_BEEN_INITIALIZED_S1_POINTS_HAVE_BEEN_DEDUCTED_FROM_YOUR_CLAN_REPUTATION_SCORE: i16 = 1785;
    /// Your clan has failed to defend the castle. $s1 points have been deducted from your clan's reputation score.
    pub const YOUR_CLAN_HAS_FAILED_TO_DEFEND_THE_CASTLE_S1_POINTS_HAVE_BEEN_DEDUCTED_FROM_YOUR_CLAN_S_REPUTATION_SCORE: i16 = 1786;
    /// $s1 points have been deducted from the clan's reputation score.
    pub const S1_POINTS_HAVE_BEEN_DEDUCTED_FROM_THE_CLAN_S_REPUTATION_SCORE: i16 = 1787;
    /// The clan skill $s1 has been added.
    pub const THE_CLAN_SKILL_S1_HAS_BEEN_ADDED: i16 = 1788;
    /// Since the Clan Reputation Score has dropped to 0 or lower, your clan skill(s) will be de-activated.
    pub const SINCE_THE_CLAN_REPUTATION_SCORE_HAS_DROPPED_TO_0_OR_LOWER_YOUR_CLAN_SKILL_S_WILL_BE_DE_ACTIVATED: i16 = 1789;
    /// The conditions necessary to increase the clan's level have not been met.
    pub const THE_CONDITIONS_NECESSARY_TO_INCREASE_THE_CLAN_S_LEVEL_HAVE_NOT_BEEN_MET: i16 = 1790;
    /// The conditions necessary to create a military unit have not been met.
    pub const THE_CONDITIONS_NECESSARY_TO_CREATE_A_MILITARY_UNIT_HAVE_NOT_BEEN_MET: i16 = 1791;
    /// Please assign a manager for your new Order of Knights.
    pub const PLEASE_ASSIGN_A_MANAGER_FOR_YOUR_NEW_ORDER_OF_KNIGHTS: i16 = 1792;
    /// $s1 has been selected as the captain of $s2.
    pub const S1_HAS_BEEN_SELECTED_AS_THE_CAPTAIN_OF_S2: i16 = 1793;
    /// The Knights of $s1 have been created.
    pub const THE_KNIGHTS_OF_S1_HAVE_BEEN_CREATED: i16 = 1794;
    /// The Royal Guard of $s1 have been created.
    pub const THE_ROYAL_GUARD_OF_S1_HAVE_BEEN_CREATED: i16 = 1795;
    /// Your account has been temporarily suspended because of involvement in account theft or other abnormal game play which has harmed or inconvenienced other players. If you feel that you were not involved with any of these violations, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_TEMPORARILY_SUSPENDED_BECAUSE_OF_INVOLVEMENT_IN_ACCOUNT_THEFT_OR_OTHER_ABNORMAL_GAME_PLAY_WHICH_HAS_HARMED_OR_INCONVENIENCED_OTHER_PLAYERS_IF_YOU_FEEL_THAT_YOU_WERE_NOT_INVOLVED_WITH_ANY_OF_THESE_VIOLATIONS_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 1796;
    /// $s1 has been promoted to $s2.
    pub const S1_HAS_BEEN_PROMOTED_TO_S2: i16 = 1797;
    /// Clan lord privileges have been transferred to $s1.
    pub const CLAN_LORD_PRIVILEGES_HAVE_BEEN_TRANSFERRED_TO_S1: i16 = 1798;
    /// We are searching for BOT users. Please try again later.
    pub const WE_ARE_SEARCHING_FOR_BOT_USERS_PLEASE_TRY_AGAIN_LATER: i16 = 1799;
    /// User $s1 has a history of using BOT.
    pub const USER_S1_HAS_A_HISTORY_OF_USING_BOT: i16 = 1800;
    /// The attempt to sell has failed.
    pub const THE_ATTEMPT_TO_SELL_HAS_FAILED: i16 = 1801;
    /// The attempt to trade has failed.
    pub const THE_ATTEMPT_TO_TRADE_HAS_FAILED: i16 = 1802;
    /// The request to participate in the game cannot be made starting from 10 minutes before the end of the game.
    pub const THE_REQUEST_TO_PARTICIPATE_IN_THE_GAME_CANNOT_BE_MADE_STARTING_FROM_10_MINUTES_BEFORE_THE_END_OF_THE_GAME: i16 = 1803;
    /// Your account has been suspended for 7 days because an illicit cash/account transaction has been detected. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_FOR_7_DAYS_BECAUSE_AN_ILLICIT_CASH_ACCOUNT_TRANSACTION_HAS_BEEN_DETECTED_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 1804;
    /// Your account has been suspended for 30 days because an illicit cash/account transaction has been detected for the second time. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_FOR_30_DAYS_BECAUSE_AN_ILLICIT_CASH_ACCOUNT_TRANSACTION_HAS_BEEN_DETECTED_FOR_THE_SECOND_TIME_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 1805;
    /// Your account has been permanently suspended because an illicit cash/account transaction has been detected for the third time. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_PERMANENTLY_SUSPENDED_BECAUSE_AN_ILLICIT_CASH_ACCOUNT_TRANSACTION_HAS_BEEN_DETECTED_FOR_THE_THIRD_TIME_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 1806;
    /// Your account has been suspended for 30 days because of your involvement in an illicit cash transaction. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_FOR_30_DAYS_BECAUSE_OF_YOUR_INVOLVEMENT_IN_AN_ILLICIT_CASH_TRANSACTION_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 1807;
    /// Your account has been permanently suspended because of your involvement in an illicit cash/account transaction. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_PERMANENTLY_SUSPENDED_BECAUSE_OF_YOUR_INVOLVEMENT_IN_AN_ILLICIT_CASH_ACCOUNT_TRANSACTION_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 1808;
    /// Your account must be verified. For information on verification procedures, please visit the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_MUST_BE_VERIFIED_FOR_INFORMATION_ON_VERIFICATION_PROCEDURES_PLEASE_VISIT_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 1809;
    /// The refuse invitation state has been activated.
    pub const THE_REFUSE_INVITATION_STATE_HAS_BEEN_ACTIVATED: i16 = 1810;
    /// The refuse invitation state has been removed.
    pub const THE_REFUSE_INVITATION_STATE_HAS_BEEN_REMOVED: i16 = 1811;
    /// Since the refuse invitation state is currently activated, no invitation can be made.
    pub const SINCE_THE_REFUSE_INVITATION_STATE_IS_CURRENTLY_ACTIVATED_NO_INVITATION_CAN_BE_MADE:
        i16 = 1812;
    /// $s1 has $s2 hour(s) of usage time remaining.
    pub const S1_HAS_S2_HOUR_S_OF_USAGE_TIME_REMAINING: i16 = 1813;
    /// $s1 has $s2 minute(s) of usage time remaining.
    pub const S1_HAS_S2_MINUTE_S_OF_USAGE_TIME_REMAINING: i16 = 1814;
    /// $s2 was dropped in the $s1 region.
    pub const S2_WAS_DROPPED_IN_THE_S1_REGION: i16 = 1815;
    /// The owner of $s2 has appeared in the $s1 region.
    pub const THE_OWNER_OF_S2_HAS_APPEARED_IN_THE_S1_REGION: i16 = 1816;
    /// $s2's owner has logged into the $s1 region.
    pub const S2_S_OWNER_HAS_LOGGED_INTO_THE_S1_REGION: i16 = 1817;
    /// $s1 has disappeared.
    pub const S1_HAS_DISAPPEARED_2: i16 = 1818;
    /// An evil is pulsating from $s2 in $s1.
    pub const AN_EVIL_IS_PULSATING_FROM_S2_IN_S1: i16 = 1819;
    /// $s1 is currently asleep.
    pub const S1_IS_CURRENTLY_ASLEEP: i16 = 1820;
    /// $s2's evil presence is felt in $s1.
    pub const S2_S_EVIL_PRESENCE_IS_FELT_IN_S1: i16 = 1821;
    /// $s1 has been sealed.
    pub const S1_HAS_BEEN_SEALED: i16 = 1822;
    /// The registration period for a clan hall war has ended.
    pub const THE_REGISTRATION_PERIOD_FOR_A_CLAN_HALL_WAR_HAS_ENDED: i16 = 1823;
    /// You have been registered for a clan hall war. Please move to the left side of the clan hall's arena and get ready.
    pub const YOU_HAVE_BEEN_REGISTERED_FOR_A_CLAN_HALL_WAR_PLEASE_MOVE_TO_THE_LEFT_SIDE_OF_THE_CLAN_HALL_S_ARENA_AND_GET_READY: i16 = 1824;
    /// You have failed in your attempt to register for the clan hall war. Please try again.
    pub const YOU_HAVE_FAILED_IN_YOUR_ATTEMPT_TO_REGISTER_FOR_THE_CLAN_HALL_WAR_PLEASE_TRY_AGAIN:
        i16 = 1825;
    /// In $s1 minute(s), the game will begin. All players must hurry and move to the left side of the clan hall's arena.
    pub const IN_S1_MINUTE_S_THE_GAME_WILL_BEGIN_ALL_PLAYERS_MUST_HURRY_AND_MOVE_TO_THE_LEFT_SIDE_OF_THE_CLAN_HALL_S_ARENA: i16 = 1826;
    /// In $s1 minute(s), the game will begin. All players, please enter the arena now.
    pub const IN_S1_MINUTE_S_THE_GAME_WILL_BEGIN_ALL_PLAYERS_PLEASE_ENTER_THE_ARENA_NOW: i16 = 1827;
    /// In $s1 second(s), the game will begin.
    pub const IN_S1_SECOND_S_THE_GAME_WILL_BEGIN: i16 = 1828;
    /// The Command Channel is full.
    pub const THE_COMMAND_CHANNEL_IS_FULL: i16 = 1829;
    /// $s1 is not allowed to use the party room invite command. Please update the waiting list.
    pub const S1_IS_NOT_ALLOWED_TO_USE_THE_PARTY_ROOM_INVITE_COMMAND_PLEASE_UPDATE_THE_WAITING_LIST: i16 = 1830;
    /// $s1 does not meet the conditions of the party room. Please update the waiting list.
    pub const S1_DOES_NOT_MEET_THE_CONDITIONS_OF_THE_PARTY_ROOM_PLEASE_UPDATE_THE_WAITING_LIST:
        i16 = 1831;
    /// Only a room leader may invite others to a party room.
    pub const ONLY_A_ROOM_LEADER_MAY_INVITE_OTHERS_TO_A_PARTY_ROOM: i16 = 1832;
    /// All of $s1 will be dropped. Would you like to continue?
    pub const ALL_OF_S1_WILL_BE_DROPPED_WOULD_YOU_LIKE_TO_CONTINUE: i16 = 1833;
    /// The party room is full. No more characters can be invited in.
    pub const THE_PARTY_ROOM_IS_FULL_NO_MORE_CHARACTERS_CAN_BE_INVITED_IN: i16 = 1834;
    /// $s1 is full and cannot accept additional clan members at this time.
    pub const S1_IS_FULL_AND_CANNOT_ACCEPT_ADDITIONAL_CLAN_MEMBERS_AT_THIS_TIME: i16 = 1835;
    /// You cannot join a Clan Academy because you have successfully completed your 2nd class transfer.
    pub const YOU_CANNOT_JOIN_A_CLAN_ACADEMY_BECAUSE_YOU_HAVE_SUCCESSFULLY_COMPLETED_YOUR_2ND_CLASS_TRANSFER: i16 = 1836;
    /// $s1 has sent you an invitation to join the $s3 Royal Guard under the $s2 clan. Would you like to join?
    pub const S1_HAS_SENT_YOU_AN_INVITATION_TO_JOIN_THE_S3_ROYAL_GUARD_UNDER_THE_S2_CLAN_WOULD_YOU_LIKE_TO_JOIN: i16 = 1837;
    /// 1. The coupon can be used once per character.
    pub const ONE_THE_COUPON_CAN_BE_USED_ONCE_PER_CHARACTER: i16 = 1838;
    /// 2. A used serial number may not be used again.
    pub const TWO_A_USED_SERIAL_NUMBER_MAY_NOT_BE_USED_AGAIN: i16 = 1839;
    /// 3. If you enter the incorrect serial number more than 5 times, you may use it again after a certain amount of time passes.
    pub const THREE_IF_YOU_ENTER_THE_INCORRECT_SERIAL_NUMBER_MORE_THAN_5_TIMES_YOU_MAY_USE_IT_AGAIN_AFTER_A_CERTAIN_AMOUNT_OF_TIME_PASSES: i16 = 1840;
    /// This clan hall war has been cancelled. Not enough clans have registered.
    pub const THIS_CLAN_HALL_WAR_HAS_BEEN_CANCELLED_NOT_ENOUGH_CLANS_HAVE_REGISTERED: i16 = 1841;
    /// $s1 wishes to summon you from $s2. Do you accept?
    pub const S1_WISHES_TO_SUMMON_YOU_FROM_S2_DO_YOU_ACCEPT: i16 = 1842;
    /// $s1 is engaged in combat and cannot be summoned.
    pub const S1_IS_ENGAGED_IN_COMBAT_AND_CANNOT_BE_SUMMONED: i16 = 1843;
    /// $s1 is dead at the moment and cannot be summoned.
    pub const S1_IS_DEAD_AT_THE_MOMENT_AND_CANNOT_BE_SUMMONED: i16 = 1844;
    /// Hero weapons cannot be destroyed.
    pub const HERO_WEAPONS_CANNOT_BE_DESTROYED: i16 = 1845;
    /// You are too far away from the Strider to mount it.
    pub const YOU_ARE_TOO_FAR_AWAY_FROM_THE_STRIDER_TO_MOUNT_IT: i16 = 1846;
    /// You caught a fish $s1 in length.
    pub const YOU_CAUGHT_A_FISH_S1_IN_LENGTH: i16 = 1847;
    /// Because of the size of fish caught, you will be registered in the ranking.
    pub const BECAUSE_OF_THE_SIZE_OF_FISH_CAUGHT_YOU_WILL_BE_REGISTERED_IN_THE_RANKING: i16 = 1848;
    /// All of $s1 will be discarded. Would you like to continue?
    pub const ALL_OF_S1_WILL_BE_DISCARDED_WOULD_YOU_LIKE_TO_CONTINUE: i16 = 1849;
    /// The Captain of the Order of Knights cannot be appointed.
    pub const THE_CAPTAIN_OF_THE_ORDER_OF_KNIGHTS_CANNOT_BE_APPOINTED: i16 = 1850;
    /// The Captain of the Royal Guard cannot be appointed.
    pub const THE_CAPTAIN_OF_THE_ROYAL_GUARD_CANNOT_BE_APPOINTED: i16 = 1851;
    /// The attempt to acquire the skill has failed because of an insufficient Clan Reputation Score.
    pub const THE_ATTEMPT_TO_ACQUIRE_THE_SKILL_HAS_FAILED_BECAUSE_OF_AN_INSUFFICIENT_CLAN_REPUTATION_SCORE: i16 = 1852;
    /// Quantity items of the same type cannot be exchanged at the same time.
    pub const QUANTITY_ITEMS_OF_THE_SAME_TYPE_CANNOT_BE_EXCHANGED_AT_THE_SAME_TIME: i16 = 1853;
    /// The item was converted successfully.
    pub const THE_ITEM_WAS_CONVERTED_SUCCESSFULLY: i16 = 1854;
    /// Another military unit is already using that name. Please enter a different name.
    pub const ANOTHER_MILITARY_UNIT_IS_ALREADY_USING_THAT_NAME_PLEASE_ENTER_A_DIFFERENT_NAME: i16 =
        1855;
    /// Since your opponent is now the owner of $s1, the Olympiad has been cancelled.
    pub const SINCE_YOUR_OPPONENT_IS_NOW_THE_OWNER_OF_S1_THE_OLYMPIAD_HAS_BEEN_CANCELLED: i16 =
        1856;
    /// Since you now own $s1, you cannot participate in the Olympiad.
    pub const SINCE_YOU_NOW_OWN_S1_YOU_CANNOT_PARTICIPATE_IN_THE_OLYMPIAD: i16 = 1857;
    /// You cannot participate in the Olympiad while dead.
    pub const YOU_CANNOT_PARTICIPATE_IN_THE_OLYMPIAD_WHILE_DEAD: i16 = 1858;
    /// You have exceeded the quantity that can be moved at one time.
    pub const YOU_HAVE_EXCEEDED_THE_QUANTITY_THAT_CAN_BE_MOVED_AT_ONE_TIME: i16 = 1859;
    /// The Clan Reputation Score is too low.
    pub const THE_CLAN_REPUTATION_SCORE_IS_TOO_LOW: i16 = 1860;
    /// The clan's crest has been deleted.
    pub const THE_CLAN_S_CREST_HAS_BEEN_DELETED: i16 = 1861;
    /// Clan skills will now be activated since the clan's reputation score is 0 or higher.
    pub const CLAN_SKILLS_WILL_NOW_BE_ACTIVATED_SINCE_THE_CLAN_S_REPUTATION_SCORE_IS_0_OR_HIGHER:
        i16 = 1862;
    /// $s1 purchased a clan item, reducing the Clan Reputation by $s2 points.
    pub const S1_PURCHASED_A_CLAN_ITEM_REDUCING_THE_CLAN_REPUTATION_BY_S2_POINTS: i16 = 1863;
    /// Your pet/servitor is unresponsive and will not obey any orders.
    pub const YOUR_PET_SERVITOR_IS_UNRESPONSIVE_AND_WILL_NOT_OBEY_ANY_ORDERS: i16 = 1864;
    /// Your pet/servitor is currently in a state of distress.
    pub const YOUR_PET_SERVITOR_IS_CURRENTLY_IN_A_STATE_OF_DISTRESS: i16 = 1865;
    /// MP was reduced by $s1.
    pub const MP_WAS_REDUCED_BY_S1: i16 = 1866;
    /// Your opponent's MP was reduced by $s1.
    pub const YOUR_OPPONENT_S_MP_WAS_REDUCED_BY_S1: i16 = 1867;
    /// You cannot exchange an item while it is being used.
    pub const YOU_CANNOT_EXCHANGE_AN_ITEM_WHILE_IT_IS_BEING_USED: i16 = 1868;
    /// $s1's Command Channel has looting rights.
    pub const S1_S_COMMAND_CHANNEL_HAS_LOOTING_RIGHTS: i16 = 1869;
    /// A Command Channel with looting rights already exists.
    pub const A_COMMAND_CHANNEL_WITH_LOOTING_RIGHTS_ALREADY_EXISTS: i16 = 1870;
    /// Do you want to dismiss $s1 from the clan?
    pub const DO_YOU_WANT_TO_DISMISS_S1_FROM_THE_CLAN: i16 = 1871;
    /// You have $s1 hour(s) and $s2 minute(s) left.
    pub const YOU_HAVE_S1_HOUR_S_AND_S2_MINUTE_S_LEFT: i16 = 1872;
    /// There are $s1 hour(s) and $s2 minute(s) left in the fixed use time for this PC Cafe.
    pub const THERE_ARE_S1_HOUR_S_AND_S2_MINUTE_S_LEFT_IN_THE_FIXED_USE_TIME_FOR_THIS_PC_CAF: i16 =
        1873;
    /// There are $s1 minute(s) left for this individual user.
    pub const THERE_ARE_S1_MINUTE_S_LEFT_FOR_THIS_INDIVIDUAL_USER: i16 = 1874;
    /// There are $s1 minute(s) left in the fixed use time for this PC Cafe.
    pub const THERE_ARE_S1_MINUTE_S_LEFT_IN_THE_FIXED_USE_TIME_FOR_THIS_PC_CAF: i16 = 1875;
    /// Do you want to leave $s1 clan?
    pub const DO_YOU_WANT_TO_LEAVE_S1_CLAN: i16 = 1876;
    /// The game will end in $s1 minute(s).
    pub const THE_GAME_WILL_END_IN_S1_MINUTE_S: i16 = 1877;
    /// The game will end in $s1 second(s).
    pub const THE_GAME_WILL_END_IN_S1_SECOND_S: i16 = 1878;
    /// In $s1 minute(s), you will be teleported outside of the game arena.
    pub const IN_S1_MINUTE_S_YOU_WILL_BE_TELEPORTED_OUTSIDE_OF_THE_GAME_ARENA: i16 = 1879;
    /// In $s1 second(s), you will be teleported outside of the game arena.
    pub const IN_S1_SECOND_S_YOU_WILL_BE_TELEPORTED_OUTSIDE_OF_THE_GAME_ARENA: i16 = 1880;
    /// The preliminary match will begin in $s1 second(s). Prepare yourself.
    pub const THE_PRELIMINARY_MATCH_WILL_BEGIN_IN_S1_SECOND_S_PREPARE_YOURSELF: i16 = 1881;
    /// Characters cannot be created from this server.
    pub const CHARACTERS_CANNOT_BE_CREATED_FROM_THIS_SERVER: i16 = 1882;
    /// There are no offerings I own or I made a bid for.
    pub const THERE_ARE_NO_OFFERINGS_I_OWN_OR_I_MADE_A_BID_FOR: i16 = 1883;
    /// Enter the PC Room coupon serial number:
    pub const ENTER_THE_PC_ROOM_COUPON_SERIAL_NUMBER: i16 = 1884;
    /// This serial number cannot be entered. Please try again in $s1 minute(s).
    pub const THIS_SERIAL_NUMBER_CANNOT_BE_ENTERED_PLEASE_TRY_AGAIN_IN_S1_MINUTE_S: i16 = 1885;
    /// This serial number has already been used.
    pub const THIS_SERIAL_NUMBER_HAS_ALREADY_BEEN_USED: i16 = 1886;
    /// Invalid serial number. Your attempt to enter the number has failed $s1 time(s). You will be allowed to make $s2 more attempt(s).
    pub const INVALID_SERIAL_NUMBER_YOUR_ATTEMPT_TO_ENTER_THE_NUMBER_HAS_FAILED_S1_TIME_S_YOU_WILL_BE_ALLOWED_TO_MAKE_S2_MORE_ATTEMPT_S: i16 = 1887;
    /// Invalid serial number. Your attempt to enter the number has failed 5 times. Please try again in 4 hours.
    pub const INVALID_SERIAL_NUMBER_YOUR_ATTEMPT_TO_ENTER_THE_NUMBER_HAS_FAILED_5_TIMES_PLEASE_TRY_AGAIN_IN_4_HOURS: i16 = 1888;
    /// Congratulations. You have received $s1.
    pub const CONGRATULATIONS_YOU_HAVE_RECEIVED_S1: i16 = 1889;
    /// Since you have already used this coupon, you may not use this serial number.
    pub const SINCE_YOU_HAVE_ALREADY_USED_THIS_COUPON_YOU_MAY_NOT_USE_THIS_SERIAL_NUMBER: i16 =
        1890;
    /// You may not use items in a private store or private work shop.
    pub const YOU_MAY_NOT_USE_ITEMS_IN_A_PRIVATE_STORE_OR_PRIVATE_WORK_SHOP: i16 = 1891;
    /// The replay file for the previous version cannot be played.
    pub const THE_REPLAY_FILE_FOR_THE_PREVIOUS_VERSION_CANNOT_BE_PLAYED: i16 = 1892;
    /// This file cannot be replayed.
    pub const THIS_FILE_CANNOT_BE_REPLAYED: i16 = 1893;
    /// A sub-class cannot be created or changed while you are over your weight limit.
    pub const A_SUB_CLASS_CANNOT_BE_CREATED_OR_CHANGED_WHILE_YOU_ARE_OVER_YOUR_WEIGHT_LIMIT: i16 =
        1894;
    /// $s1 is in an area which blocks summoning.
    pub const S1_IS_IN_AN_AREA_WHICH_BLOCKS_SUMMONING: i16 = 1895;
    /// $s1 has already been summoned!
    pub const S1_HAS_ALREADY_BEEN_SUMMONED: i16 = 1896;
    /// $s1 is required for summoning.
    pub const S1_IS_REQUIRED_FOR_SUMMONING: i16 = 1897;
    /// $s1 is currently trading or operating a private store and cannot be summoned.
    pub const S1_IS_CURRENTLY_TRADING_OR_OPERATING_A_PRIVATE_STORE_AND_CANNOT_BE_SUMMONED: i16 =
        1898;
    /// Your target is in an area which blocks summoning.
    pub const YOUR_TARGET_IS_IN_AN_AREA_WHICH_BLOCKS_SUMMONING: i16 = 1899;
    /// $s1 has entered the party room.
    pub const S1_HAS_ENTERED_THE_PARTY_ROOM: i16 = 1900;
    /// $s1 has invited you to enter the party room.
    pub const S1_HAS_INVITED_YOU_TO_ENTER_THE_PARTY_ROOM: i16 = 1901;
    /// Incompatible item grade. This item cannot be used.
    pub const INCOMPATIBLE_ITEM_GRADE_THIS_ITEM_CANNOT_BE_USED: i16 = 1902;
    /// Those of you who have requested NCOTP should run NCOTP by using your cell phone to get the NCOTP password and enter it within 1 minute. If you have not requested NCOTP, leave this field blank and click the Login button.
    pub const THOSE_OF_YOU_WHO_HAVE_REQUESTED_NCOTP_SHOULD_RUN_NCOTP_BY_USING_YOUR_CELL_PHONE_TO_GET_THE_NCOTP_PASSWORD_AND_ENTER_IT_WITHIN_1_MINUTE_IF_YOU_HAVE_NOT_REQUESTED_NCOTP_LEAVE_THIS_FIELD_BLANK_AND_CLICK_THE_LOGIN_BUTTON: i16 = 1903;
    /// A sub-class may not be created or changed while a servitor or pet is summoned.
    pub const A_SUB_CLASS_MAY_NOT_BE_CREATED_OR_CHANGED_WHILE_A_SERVITOR_OR_PET_IS_SUMMONED: i16 =
        1904;
    /// $s2 of $s1 will be replaced with $s4 of $s3.
    pub const S2_OF_S1_WILL_BE_REPLACED_WITH_S4_OF_S3: i16 = 1905;
    /// Select the combat unit to transfer to.
    pub const SELECT_THE_COMBAT_UNIT_TO_TRANSFER_TO: i16 = 1906;
    /// Select the the character who will replace the current character.
    pub const SELECT_THE_THE_CHARACTER_WHO_WILL_REPLACE_THE_CURRENT_CHARACTER: i16 = 1907;
    /// $s1 is in a state which prevents summoning.
    pub const S1_IS_IN_A_STATE_WHICH_PREVENTS_SUMMONING: i16 = 1908;
    /// ==< List of Clan Academy Graduates During the Past Week >==
    pub const LIST_OF_CLAN_ACADEMY_GRADUATES_DURING_THE_PAST_WEEK: i16 = 1909;
    /// Graduates: $s1
    pub const GRADUATES_S1: i16 = 1910;
    /// You cannot summon players who are currently participating in the Grand Olympiad.
    pub const YOU_CANNOT_SUMMON_PLAYERS_WHO_ARE_CURRENTLY_PARTICIPATING_IN_THE_GRAND_OLYMPIAD: i16 =
        1911;
    /// Only those requesting NCOTP should make an entry into this field.
    pub const ONLY_THOSE_REQUESTING_NCOTP_SHOULD_MAKE_AN_ENTRY_INTO_THIS_FIELD: i16 = 1912;
    /// The remaining recycle time for $s1 is $s2 minute(s).
    pub const THE_REMAINING_RECYCLE_TIME_FOR_S1_IS_S2_MINUTE_S: i16 = 1913;
    /// The remaining recycle time for $s1 is $s2 second(s).
    pub const THE_REMAINING_RECYCLE_TIME_FOR_S1_IS_S2_SECOND_S: i16 = 1914;
    /// The game will end in $s1 second(s).
    pub const THE_GAME_WILL_END_IN_S1_SECOND_S_2: i16 = 1915;
    /// Your Death Penalty is now level $s1.
    pub const YOUR_DEATH_PENALTY_IS_NOW_LEVEL_S1: i16 = 1916;
    /// Your Death Penalty has been lifted.
    pub const YOUR_DEATH_PENALTY_HAS_BEEN_LIFTED: i16 = 1917;
    /// Your pet is too high level to control.
    pub const YOUR_PET_IS_TOO_HIGH_LEVEL_TO_CONTROL: i16 = 1918;
    /// The Grand Olympiad registration period has ended.
    pub const THE_GRAND_OLYMPIAD_REGISTRATION_PERIOD_HAS_ENDED: i16 = 1919;
    /// Your account is currently inactive because you have not logged into the game for some time. You may reactivate your account by visiting the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_IS_CURRENTLY_INACTIVE_BECAUSE_YOU_HAVE_NOT_LOGGED_INTO_THE_GAME_FOR_SOME_TIME_YOU_MAY_REACTIVATE_YOUR_ACCOUNT_BY_VISITING_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 1920;
    /// $s2 hour(s) and $s3 minute(s) have passed since $s1 has killed.
    pub const S2_HOUR_S_AND_S3_MINUTE_S_HAVE_PASSED_SINCE_S1_HAS_KILLED: i16 = 1921;
    /// Because $s1 failed to kill for one full day, it has expired.
    pub const BECAUSE_S1_FAILED_TO_KILL_FOR_ONE_FULL_DAY_IT_HAS_EXPIRED: i16 = 1922;
    /// Court Magician: The portal has been created!
    pub const COURT_MAGICIAN_THE_PORTAL_HAS_BEEN_CREATED: i16 = 1923;
    /// Current Location: $s1, $s2, $s3 (near the Primeval Isle)
    pub const CURRENT_LOCATION_S1_S2_S3_NEAR_THE_PRIMEVAL_ISLE: i16 = 1924;
    /// Due to the affects of the Seal of Strife, it is not possible to summon at this time.
    pub const DUE_TO_THE_AFFECTS_OF_THE_SEAL_OF_STRIFE_IT_IS_NOT_POSSIBLE_TO_SUMMON_AT_THIS_TIME:
        i16 = 1925;
    /// There is no opponent to receive your challenge for a duel.
    pub const THERE_IS_NO_OPPONENT_TO_RECEIVE_YOUR_CHALLENGE_FOR_A_DUEL: i16 = 1926;
    /// $s1 has been challenged to a duel.
    pub const S1_HAS_BEEN_CHALLENGED_TO_A_DUEL: i16 = 1927;
    /// $s1's party has been challenged to a duel.
    pub const S1_S_PARTY_HAS_BEEN_CHALLENGED_TO_A_DUEL: i16 = 1928;
    /// $s1 has accepted your challenge to a duel. The duel will begin in a few moments.
    pub const S1_HAS_ACCEPTED_YOUR_CHALLENGE_TO_A_DUEL_THE_DUEL_WILL_BEGIN_IN_A_FEW_MOMENTS: i16 =
        1929;
    /// You have accepted $s1's challenge to a duel. The duel will begin in a few moments.
    pub const YOU_HAVE_ACCEPTED_S1_S_CHALLENGE_TO_A_DUEL_THE_DUEL_WILL_BEGIN_IN_A_FEW_MOMENTS: i16 =
        1930;
    /// $s1 has declined your challenge to a duel.
    pub const S1_HAS_DECLINED_YOUR_CHALLENGE_TO_A_DUEL: i16 = 1931;
    /// $s1 has declined your challenge to a duel.
    pub const S1_HAS_DECLINED_YOUR_CHALLENGE_TO_A_DUEL_2: i16 = 1932;
    /// You have accepted $s1's challenge to a party duel. The duel will begin in a few moments.
    pub const YOU_HAVE_ACCEPTED_S1_S_CHALLENGE_TO_A_PARTY_DUEL_THE_DUEL_WILL_BEGIN_IN_A_FEW_MOMENTS: i16 = 1933;
    /// $s1 has accepted your challenge to duel against their party. The duel will begin in a few moments.
    pub const S1_HAS_ACCEPTED_YOUR_CHALLENGE_TO_DUEL_AGAINST_THEIR_PARTY_THE_DUEL_WILL_BEGIN_IN_A_FEW_MOMENTS: i16 = 1934;
    /// $s1 has declined your challenge to a duel.
    pub const S1_HAS_DECLINED_YOUR_CHALLENGE_TO_A_DUEL_3: i16 = 1935;
    /// The opposing party has declined your challenge to a duel.
    pub const THE_OPPOSING_PARTY_HAS_DECLINED_YOUR_CHALLENGE_TO_A_DUEL: i16 = 1936;
    /// Since the person you challenged is not currently in a party, they cannot duel against your party.
    pub const SINCE_THE_PERSON_YOU_CHALLENGED_IS_NOT_CURRENTLY_IN_A_PARTY_THEY_CANNOT_DUEL_AGAINST_YOUR_PARTY: i16 = 1937;
    /// $s1 has challenged you to a duel.
    pub const S1_HAS_CHALLENGED_YOU_TO_A_DUEL: i16 = 1938;
    /// $s1's party has challenged your party to a duel.
    pub const S1_S_PARTY_HAS_CHALLENGED_YOUR_PARTY_TO_A_DUEL: i16 = 1939;
    /// You are unable to request a duel at this time.
    pub const YOU_ARE_UNABLE_TO_REQUEST_A_DUEL_AT_THIS_TIME: i16 = 1940;
    /// This is not a suitable place to challenge anyone or party to a duel.
    pub const THIS_IS_NOT_A_SUITABLE_PLACE_TO_CHALLENGE_ANYONE_OR_PARTY_TO_A_DUEL: i16 = 1941;
    /// The opposing party is currently unable to accept a challenge to a duel.
    pub const THE_OPPOSING_PARTY_IS_CURRENTLY_UNABLE_TO_ACCEPT_A_CHALLENGE_TO_A_DUEL: i16 = 1942;
    /// The opposing party is currently not in a suitable location for a duel.
    pub const THE_OPPOSING_PARTY_IS_CURRENTLY_NOT_IN_A_SUITABLE_LOCATION_FOR_A_DUEL: i16 = 1943;
    /// In a moment, you will be transported to the site where the duel will take place.
    pub const IN_A_MOMENT_YOU_WILL_BE_TRANSPORTED_TO_THE_SITE_WHERE_THE_DUEL_WILL_TAKE_PLACE: i16 =
        1944;
    /// The duel will begin in $s1 second(s).
    pub const THE_DUEL_WILL_BEGIN_IN_S1_SECOND_S: i16 = 1945;
    /// $s1 has challenged you to a duel. Will you accept?
    pub const S1_HAS_CHALLENGED_YOU_TO_A_DUEL_WILL_YOU_ACCEPT: i16 = 1946;
    /// $s1's party has challenged your party to a duel. Will you accept?
    pub const S1_S_PARTY_HAS_CHALLENGED_YOUR_PARTY_TO_A_DUEL_WILL_YOU_ACCEPT: i16 = 1947;
    /// The duel will begin in $s1 second(s).
    pub const THE_DUEL_WILL_BEGIN_IN_S1_SECOND_S_2: i16 = 1948;
    /// Let the duel begin!
    pub const LET_THE_DUEL_BEGIN: i16 = 1949;
    /// $s1 has won the duel.
    pub const S1_HAS_WON_THE_DUEL: i16 = 1950;
    /// $s1's party has won the duel.
    pub const S1_S_PARTY_HAS_WON_THE_DUEL: i16 = 1951;
    /// The duel has ended in a tie.
    pub const THE_DUEL_HAS_ENDED_IN_A_TIE: i16 = 1952;
    /// Since $s1 was disqualified, $s2 has won.
    pub const SINCE_S1_WAS_DISQUALIFIED_S2_HAS_WON: i16 = 1953;
    /// Since $s1's party was disqualified, $s2's party has won.
    pub const SINCE_S1_S_PARTY_WAS_DISQUALIFIED_S2_S_PARTY_HAS_WON: i16 = 1954;
    /// Since $s1 withdrew from the duel, $s2 has won.
    pub const SINCE_S1_WITHDREW_FROM_THE_DUEL_S2_HAS_WON: i16 = 1955;
    /// Since $s1's party withdrew from the duel, $s2's party has won.
    pub const SINCE_S1_S_PARTY_WITHDREW_FROM_THE_DUEL_S2_S_PARTY_HAS_WON: i16 = 1956;
    /// Select the item to be augmented.
    pub const SELECT_THE_ITEM_TO_BE_AUGMENTED: i16 = 1957;
    /// Select the catalyst for augmentation.
    pub const SELECT_THE_CATALYST_FOR_AUGMENTATION: i16 = 1958;
    /// Requires $s2 $s1.
    pub const REQUIRES_S2_S1: i16 = 1959;
    /// This is not a suitable item.
    pub const THIS_IS_NOT_A_SUITABLE_ITEM: i16 = 1960;
    /// Gemstone quantity is incorrect.
    pub const GEMSTONE_QUANTITY_IS_INCORRECT: i16 = 1961;
    /// The item was successfully augmented!
    pub const THE_ITEM_WAS_SUCCESSFULLY_AUGMENTED: i16 = 1962;
    /// Select the item from which you wish to remove augmentation.
    pub const SELECT_THE_ITEM_FROM_WHICH_YOU_WISH_TO_REMOVE_AUGMENTATION: i16 = 1963;
    /// Augmentation removal can only be done on an augmented item.
    pub const AUGMENTATION_REMOVAL_CAN_ONLY_BE_DONE_ON_AN_AUGMENTED_ITEM: i16 = 1964;
    /// Augmentation has been successfully removed from your $s1.
    pub const AUGMENTATION_HAS_BEEN_SUCCESSFULLY_REMOVED_FROM_YOUR_S1: i16 = 1965;
    /// Only the clan leader may issue commands.
    pub const ONLY_THE_CLAN_LEADER_MAY_ISSUE_COMMANDS: i16 = 1966;
    /// The gate is firmly locked. Please try again later.
    pub const THE_GATE_IS_FIRMLY_LOCKED_PLEASE_TRY_AGAIN_LATER: i16 = 1967;
    /// $s1's owner.
    pub const S1_S_OWNER: i16 = 1968;
    /// Area where $s1 appears.
    pub const AREA_WHERE_S1_APPEARS: i16 = 1969;
    /// Once an item is augmented, it cannot be augmented again.
    pub const ONCE_AN_ITEM_IS_AUGMENTED_IT_CANNOT_BE_AUGMENTED_AGAIN: i16 = 1970;
    /// The level of the hardener is too high to be used.
    pub const THE_LEVEL_OF_THE_HARDENER_IS_TOO_HIGH_TO_BE_USED: i16 = 1971;
    /// You cannot augment items while a private store or private workshop is in operation.
    pub const YOU_CANNOT_AUGMENT_ITEMS_WHILE_A_PRIVATE_STORE_OR_PRIVATE_WORKSHOP_IS_IN_OPERATION:
        i16 = 1972;
    /// You cannot augment items while frozen.
    pub const YOU_CANNOT_AUGMENT_ITEMS_WHILE_FROZEN: i16 = 1973;
    /// You cannot augment items while dead.
    pub const YOU_CANNOT_AUGMENT_ITEMS_WHILE_DEAD: i16 = 1974;
    /// You cannot augment items while engaged in trade activities.
    pub const YOU_CANNOT_AUGMENT_ITEMS_WHILE_ENGAGED_IN_TRADE_ACTIVITIES: i16 = 1975;
    /// You cannot augment items while paralyzed.
    pub const YOU_CANNOT_AUGMENT_ITEMS_WHILE_PARALYZED: i16 = 1976;
    /// You cannot augment items while fishing.
    pub const YOU_CANNOT_AUGMENT_ITEMS_WHILE_FISHING: i16 = 1977;
    /// You cannot augment items while sitting down.
    pub const YOU_CANNOT_AUGMENT_ITEMS_WHILE_SITTING_DOWN: i16 = 1978;
    /// $s1's remaining Mana is now 10.
    pub const S1_S_REMAINING_MANA_IS_NOW_10: i16 = 1979;
    /// $s1's remaining Mana is now 5.
    pub const S1_S_REMAINING_MANA_IS_NOW_5: i16 = 1980;
    /// $s1's remaining Mana is now 1. It will disappear soon.
    pub const S1_S_REMAINING_MANA_IS_NOW_1_IT_WILL_DISAPPEAR_SOON: i16 = 1981;
    /// $s1's remaining Mana is now 0, and the item has disappeared.
    pub const S1_S_REMAINING_MANA_IS_NOW_0_AND_THE_ITEM_HAS_DISAPPEARED: i16 = 1982;
    /// $s1
    pub const S1_2: i16 = 1983;
    /// Press the Augment button to begin.
    pub const PRESS_THE_AUGMENT_BUTTON_TO_BEGIN: i16 = 1984;
    /// $s1's drop area ($s2)
    pub const S1_S_DROP_AREA_S2: i16 = 1985;
    /// $s1's owner ($s2)
    pub const S1_S_OWNER_S2: i16 = 1986;
    /// $s1
    pub const S1_3: i16 = 1987;
    /// The ferry has arrived at Primeval Isle.
    pub const THE_FERRY_HAS_ARRIVED_AT_PRIMEVAL_ISLE: i16 = 1988;
    /// The ferry will leave for Rune Harbor after anchoring for three minutes.
    pub const THE_FERRY_WILL_LEAVE_FOR_RUNE_HARBOR_AFTER_ANCHORING_FOR_THREE_MINUTES: i16 = 1989;
    /// The ferry is now departing Primeval Isle for Rune Harbor.
    pub const THE_FERRY_IS_NOW_DEPARTING_PRIMEVAL_ISLE_FOR_RUNE_HARBOR: i16 = 1990;
    /// The ferry will leave for Primeval Isle after anchoring for three minutes.
    pub const THE_FERRY_WILL_LEAVE_FOR_PRIMEVAL_ISLE_AFTER_ANCHORING_FOR_THREE_MINUTES: i16 = 1991;
    /// The ferry is now departing Rune Harbor for Primeval Isle.
    pub const THE_FERRY_IS_NOW_DEPARTING_RUNE_HARBOR_FOR_PRIMEVAL_ISLE: i16 = 1992;
    /// The ferry from Primeval Isle to Rune Harbor has been delayed.
    pub const THE_FERRY_FROM_PRIMEVAL_ISLE_TO_RUNE_HARBOR_HAS_BEEN_DELAYED: i16 = 1993;
    /// The ferry from Rune Harbor to Primeval Isle has been delayed.
    pub const THE_FERRY_FROM_RUNE_HARBOR_TO_PRIMEVAL_ISLE_HAS_BEEN_DELAYED: i16 = 1994;
    /// $s1 channel filtering option
    pub const S1_CHANNEL_FILTERING_OPTION: i16 = 1995;
    /// The attack has been blocked.
    pub const THE_ATTACK_HAS_BEEN_BLOCKED: i16 = 1996;
    /// $s1 is performing a counter-attack.
    pub const S1_IS_PERFORMING_A_COUNTER_ATTACK: i16 = 1997;
    /// You counter-attack $s1's attack.
    pub const YOU_COUNTER_ATTACK_S1_S_ATTACK: i16 = 1998;
    /// $s1 dodges the attack.
    pub const S1_DODGES_THE_ATTACK: i16 = 1999;
    /// You dodge $s1's attack.
    pub const YOU_DODGE_S1_S_ATTACK: i16 = 2000;
    /// Augmentation failed due to inappropriate conditions.
    pub const AUGMENTATION_FAILED_DUE_TO_INAPPROPRIATE_CONDITIONS: i16 = 2001;
    /// Trap failed.
    pub const TRAP_FAILED: i16 = 2002;
    /// You obtained an ordinary material.
    pub const YOU_OBTAINED_AN_ORDINARY_MATERIAL: i16 = 2003;
    /// You obtained a rare material.
    pub const YOU_OBTAINED_A_RARE_MATERIAL: i16 = 2004;
    /// You obtained a unique material.
    pub const YOU_OBTAINED_A_UNIQUE_MATERIAL: i16 = 2005;
    /// You obtained the only material of this kind.
    pub const YOU_OBTAINED_THE_ONLY_MATERIAL_OF_THIS_KIND: i16 = 2006;
    /// Please enter the recipient's name.
    pub const PLEASE_ENTER_THE_RECIPIENT_S_NAME: i16 = 2007;
    /// Please enter the text.
    pub const PLEASE_ENTER_THE_TEXT: i16 = 2008;
    /// You cannot exceed 1500 characters.
    pub const YOU_CANNOT_EXCEED_1500_CHARACTERS: i16 = 2009;
    /// $s2 $s1
    pub const S2_S1: i16 = 2010;
    /// The augmented item cannot be discarded.
    pub const THE_AUGMENTED_ITEM_CANNOT_BE_DISCARDED: i16 = 2011;
    /// $s1 has been activated.
    pub const S1_HAS_BEEN_ACTIVATED: i16 = 2012;
    /// Your seed or remaining purchase amount is inadequate.
    pub const YOUR_SEED_OR_REMAINING_PURCHASE_AMOUNT_IS_INADEQUATE: i16 = 2013;
    /// You cannot proceed because the manor cannot accept any more crops. All crops have been returned and no adena withdrawn.
    pub const YOU_CANNOT_PROCEED_BECAUSE_THE_MANOR_CANNOT_ACCEPT_ANY_MORE_CROPS_ALL_CROPS_HAVE_BEEN_RETURNED_AND_NO_ADENA_WITHDRAWN: i16 = 2014;
    /// A skill is ready to be used again.
    pub const A_SKILL_IS_READY_TO_BE_USED_AGAIN: i16 = 2015;
    /// A skill is ready to be used again but its re-use counter time has increased.
    pub const A_SKILL_IS_READY_TO_BE_USED_AGAIN_BUT_ITS_RE_USE_COUNTER_TIME_HAS_INCREASED: i16 =
        2016;
    /// $s1 cannot duel because $s1 is currently engaged in a private store or manufacture.
    pub const S1_CANNOT_DUEL_BECAUSE_S1_IS_CURRENTLY_ENGAGED_IN_A_PRIVATE_STORE_OR_MANUFACTURE:
        i16 = 2017;
    /// $s1 cannot duel because $s1 is currently fishing.
    pub const S1_CANNOT_DUEL_BECAUSE_S1_IS_CURRENTLY_FISHING: i16 = 2018;
    /// $s1 cannot duel because $s1's HP or MP is below 50 percent.
    pub const S1_CANNOT_DUEL_BECAUSE_S1_S_HP_OR_MP_IS_BELOW_50_PERCENT: i16 = 2019;
    /// $s1 cannot make a challenge to a duel because $s1 is currently in a duel-prohibited area (Peaceful Zone / Seven Signs Zone / Near Water / Restart Prohibited Area).
    pub const S1_CANNOT_MAKE_A_CHALLENGE_TO_A_DUEL_BECAUSE_S1_IS_CURRENTLY_IN_A_DUEL_PROHIBITED_AREA_PEACEFUL_ZONE_SEVEN_SIGNS_ZONE_NEAR_WATER_RESTART_PROHIBITED_AREA: i16 = 2020;
    /// $s1 cannot duel because $s1 is currently engaged in battle.
    pub const S1_CANNOT_DUEL_BECAUSE_S1_IS_CURRENTLY_ENGAGED_IN_BATTLE: i16 = 2021;
    /// $s1 cannot duel because $s1 is already engaged in a duel.
    pub const S1_CANNOT_DUEL_BECAUSE_S1_IS_ALREADY_ENGAGED_IN_A_DUEL: i16 = 2022;
    /// $s1 cannot duel because $s1 is in a chaotic state.
    pub const S1_CANNOT_DUEL_BECAUSE_S1_IS_IN_A_CHAOTIC_STATE: i16 = 2023;
    /// $s1 cannot duel because $s1 is participating in the Olympiad.
    pub const S1_CANNOT_DUEL_BECAUSE_S1_IS_PARTICIPATING_IN_THE_OLYMPIAD: i16 = 2024;
    /// $s1 cannot duel because $s1 is participating in a clan hall war.
    pub const S1_CANNOT_DUEL_BECAUSE_S1_IS_PARTICIPATING_IN_A_CLAN_HALL_WAR: i16 = 2025;
    /// $s1 cannot duel because $s1 is participating in a siege war.
    pub const S1_CANNOT_DUEL_BECAUSE_S1_IS_PARTICIPATING_IN_A_SIEGE_WAR: i16 = 2026;
    /// $s1 cannot duel because $s1 is currently riding a boat, wyvern, or strider.
    pub const S1_CANNOT_DUEL_BECAUSE_S1_IS_CURRENTLY_RIDING_A_BOAT_WYVERN_OR_STRIDER: i16 = 2027;
    /// $s1 cannot receive a duel challenge because $s1 is too far away.
    pub const S1_CANNOT_RECEIVE_A_DUEL_CHALLENGE_BECAUSE_S1_IS_TOO_FAR_AWAY: i16 = 2028;
    /// You cannot participate in the Olympiad during teleport.
    pub const YOU_CANNOT_PARTICIPATE_IN_THE_OLYMPIAD_DURING_TELEPORT: i16 = 2029;
    /// You are currently logging in.
    pub const YOU_ARE_CURRENTLY_LOGGING_IN: i16 = 2030;
    /// Please wait a moment.
    pub const PLEASE_WAIT_A_MOMENT: i16 = 2031;
    /// It is not the right time for purchasing the item.
    pub const IT_IS_NOT_THE_RIGHT_TIME_FOR_PURCHASING_THE_ITEM: i16 = 2032;
    /// A sub-class cannot be created or changed because you have exceeded your inventory limit.
    pub const A_SUB_CLASS_CANNOT_BE_CREATED_OR_CHANGED_BECAUSE_YOU_HAVE_EXCEEDED_YOUR_INVENTORY_LIMIT: i16 = 2033;
    /// There are $s1 hours(s) and $s2 minute(s) remaining until the time when the item can be purchased.
    pub const THERE_ARE_S1_HOURS_S_AND_S2_MINUTE_S_REMAINING_UNTIL_THE_TIME_WHEN_THE_ITEM_CAN_BE_PURCHASED: i16 = 2034;
    /// There are $s1 minute(s) remaining until the time when the item can be purchased.
    pub const THERE_ARE_S1_MINUTE_S_REMAINING_UNTIL_THE_TIME_WHEN_THE_ITEM_CAN_BE_PURCHASED: i16 =
        2035;
    /// Unable to invite because the party is locked.
    pub const UNABLE_TO_INVITE_BECAUSE_THE_PARTY_IS_LOCKED: i16 = 2036;
    /// Unable to create character. You are unable to create a new character on the selected server. A restriction is in place which restricts users from creating characters on different servers where no previous character exists. Please choose another server.
    pub const UNABLE_TO_CREATE_CHARACTER_YOU_ARE_UNABLE_TO_CREATE_A_NEW_CHARACTER_ON_THE_SELECTED_SERVER_A_RESTRICTION_IS_IN_PLACE_WHICH_RESTRICTS_USERS_FROM_CREATING_CHARACTERS_ON_DIFFERENT_SERVERS_WHERE_NO_PREVIOUS_CHARACTER_EXISTS_PLEASE_CHOOSE_ANOTHER_SERVER: i16 = 2037;
    /// This account cannot drop items.
    pub const THIS_ACCOUNT_CANNOT_DROP_ITEMS: i16 = 2038;
    /// This account cannot trade items.
    pub const THIS_ACCOUNT_CANNOT_TRADE_ITEMS: i16 = 2039;
    /// Cannot trade items with the targeted user.
    pub const CANNOT_TRADE_ITEMS_WITH_THE_TARGETED_USER: i16 = 2040;
    /// Cannot open a private store.
    pub const CANNOT_OPEN_A_PRIVATE_STORE: i16 = 2041;
    /// This account has been suspended for non-payment based on the cell phone payment agreement. Please submit proof of payment by fax (02-2186-3499) and contact customer service at 1600-0020.
    pub const THIS_ACCOUNT_HAS_BEEN_SUSPENDED_FOR_NON_PAYMENT_BASED_ON_THE_CELL_PHONE_PAYMENT_AGREEMENT_PLEASE_SUBMIT_PROOF_OF_PAYMENT_BY_FAX_02_2186_3499_AND_CONTACT_CUSTOMER_SERVICE_AT_1600_0020: i16 = 2042;
    /// You have exceeded your inventory volume limit and may not take this quest item. Please make room in your inventory and try again.
    pub const YOU_HAVE_EXCEEDED_YOUR_INVENTORY_VOLUME_LIMIT_AND_MAY_NOT_TAKE_THIS_QUEST_ITEM_PLEASE_MAKE_ROOM_IN_YOUR_INVENTORY_AND_TRY_AGAIN: i16 = 2043;
    /// This account cannot set up private manufacture.
    pub const THIS_ACCOUNT_CANNOT_SET_UP_PRIVATE_MANUFACTURE: i16 = 2044;
    /// This account cannot use private manufacture.
    pub const THIS_ACCOUNT_CANNOT_USE_PRIVATE_MANUFACTURE: i16 = 2045;
    /// This account cannot use private stores.
    pub const THIS_ACCOUNT_CANNOT_USE_PRIVATE_STORES: i16 = 2046;
    /// This account cannot use the clan warehouse.
    pub const THIS_ACCOUNT_CANNOT_USE_THE_CLAN_WAREHOUSE: i16 = 2047;
    /// You must accept the User Agreement before this account can access Lineage II. Please try again after accepting the agreement on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOU_MUST_ACCEPT_THE_USER_AGREEMENT_BEFORE_THIS_ACCOUNT_CAN_ACCESS_LINEAGE_II_PLEASE_TRY_AGAIN_AFTER_ACCEPTING_THE_AGREEMENT_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 2051;
    /// A guardian's consent is required before this account may be used to play Lineage II. Please try again after obtaining this consent.
    pub const A_GUARDIAN_S_CONSENT_IS_REQUIRED_BEFORE_THIS_ACCOUNT_MAY_BE_USED_TO_PLAY_LINEAGE_II_PLEASE_TRY_AGAIN_AFTER_OBTAINING_THIS_CONSENT: i16 = 2052;
    /// This account has declined the User Agreement or a withdrawal request is pending for it. Please try again after canceling this request.
    pub const THIS_ACCOUNT_HAS_DECLINED_THE_USER_AGREEMENT_OR_A_WITHDRAWAL_REQUEST_IS_PENDING_FOR_IT_PLEASE_TRY_AGAIN_AFTER_CANCELING_THIS_REQUEST: i16 = 2053;
    /// This account has been suspended. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const THIS_ACCOUNT_HAS_BEEN_SUSPENDED_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 2054;
    /// This account has been suspended from all game services. For more information, please visit the PlayNC website Support Center (http://www.plaync.com/us/support/).
    pub const THIS_ACCOUNT_HAS_BEEN_SUSPENDED_FROM_ALL_GAME_SERVICES_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_PLAYNC_WEBSITE_SUPPORT_CENTER_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 2055;
    /// This account was converted into an integrated account and as a result may not access Lineage II. Please try again with the integrated account.
    pub const THIS_ACCOUNT_WAS_CONVERTED_INTO_AN_INTEGRATED_ACCOUNT_AND_AS_A_RESULT_MAY_NOT_ACCESS_LINEAGE_II_PLEASE_TRY_AGAIN_WITH_THE_INTEGRATED_ACCOUNT: i16 = 2056;
    /// You have blocked $s1.
    pub const YOU_HAVE_BLOCKED_S1: i16 = 2057;
    /// Search user $s2 for third party program use completed in $s1 minute(s).
    pub const SEARCH_USER_S2_FOR_THIRD_PARTY_PROGRAM_USE_COMPLETED_IN_S1_MINUTE_S: i16 = 2086;
    /// Your account may only be used after changing your password and quiz. To make the necessary changes, please visit the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_MAY_ONLY_BE_USED_AFTER_CHANGING_YOUR_PASSWORD_AND_QUIZ_TO_MAKE_THE_NECESSARY_CHANGES_PLEASE_VISIT_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 2091;
    /// You cannot bid due to a passed-in price.
    pub const YOU_CANNOT_BID_DUE_TO_A_PASSED_IN_PRICE: i16 = 2092;
    /// The passed-in price is $s1 adena. Would you like to return the passed-in price?
    pub const THE_PASSED_IN_PRICE_IS_S1_ADENA_WOULD_YOU_LIKE_TO_RETURN_THE_PASSED_IN_PRICE: i16 =
        2093;
    /// Another user is purchasing. Please try again later.
    pub const ANOTHER_USER_IS_PURCHASING_PLEASE_TRY_AGAIN_LATER: i16 = 2094;
    /// The following account cannot use Shout.
    pub const THE_FOLLOWING_ACCOUNT_CANNOT_USE_SHOUT: i16 = 2095;
    /// Your account has been suspended for 10 days for use of illegal software and may be permanently suspended. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_FOR_10_DAYS_FOR_USE_OF_ILLEGAL_SOFTWARE_AND_MAY_BE_PERMANENTLY_SUSPENDED_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 2108;
    /// The server has been integrated, and your character, $s1, has been overlapped with another name. Please enter a new name for your character.
    pub const THE_SERVER_HAS_BEEN_INTEGRATED_AND_YOUR_CHARACTER_S1_HAS_BEEN_OVERLAPPED_WITH_ANOTHER_NAME_PLEASE_ENTER_A_NEW_NAME_FOR_YOUR_CHARACTER: i16 = 2109;
    /// This character name already exists or is an invalid name. Please enter a new name.
    pub const THIS_CHARACTER_NAME_ALREADY_EXISTS_OR_IS_AN_INVALID_NAME_PLEASE_ENTER_A_NEW_NAME:
        i16 = 2110;
    /// Your account has been suspended for abusing a bug related to the NCcoin. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_FOR_ABUSING_A_BUG_RELATED_TO_THE_NCCOIN_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 2115;
    /// Your account has been suspended for abusing a free NCcoin. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_FOR_ABUSING_A_FREE_NCCOIN_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 2116;
    /// Your account has been suspended for using another person's identification. If you feel this suspension is in error, please verify your identity. For more information, visit the PlayNC website Support Center (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_FOR_USING_ANOTHER_PERSON_S_IDENTIFICATION_IF_YOU_FEEL_THIS_SUSPENSION_IS_IN_ERROR_PLEASE_VERIFY_YOUR_IDENTITY_FOR_MORE_INFORMATION_VISIT_THE_PLAYNC_WEBSITE_SUPPORT_CENTER_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 2117;
    /// Your account has been suspended for misappropriating payment under another player's account. For more information, please visit the PlayNC website's Support Center (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_FOR_MISAPPROPRIATING_PAYMENT_UNDER_ANOTHER_PLAYER_S_ACCOUNT_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_PLAYNC_WEBSITE_S_SUPPORT_CENTER_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 2118;
    /// Your account has been suspended from all game services because illicit account dealing was detected. For more information, please visit the Support Center at the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_FROM_ALL_GAME_SERVICES_BECAUSE_ILLICIT_ACCOUNT_DEALING_WAS_DETECTED_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_AT_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 2119;
    /// Your account has been suspended for 10 days for use of illegal software and may be permanently suspended. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_FOR_10_DAYS_FOR_USE_OF_ILLEGAL_SOFTWARE_AND_MAY_BE_PERMANENTLY_SUSPENDED_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT_2: i16 = 2120;
    /// Your account has been suspended from all game services for use of illegal software. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_FROM_ALL_GAME_SERVICES_FOR_USE_OF_ILLEGAL_SOFTWARE_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 2121;
    /// Your account has been suspended from all game services for use of illegal software. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_FROM_ALL_GAME_SERVICES_FOR_USE_OF_ILLEGAL_SOFTWARE_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT_2: i16 = 2122;
    /// Your account has been suspended at your own request. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_AT_YOUR_OWN_REQUEST_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 2123;
    /// The server has been integrated, and your Clan name, $s1, has been overlapped with another name. Please enter the Clan name to be changed.
    pub const THE_SERVER_HAS_BEEN_INTEGRATED_AND_YOUR_CLAN_NAME_S1_HAS_BEEN_OVERLAPPED_WITH_ANOTHER_NAME_PLEASE_ENTER_THE_CLAN_NAME_TO_BE_CHANGED: i16 = 2124;
    /// The name already exists or is an invalid name. Please enter the Clan name to be changed.
    pub const THE_NAME_ALREADY_EXISTS_OR_IS_AN_INVALID_NAME_PLEASE_ENTER_THE_CLAN_NAME_TO_BE_CHANGED: i16 = 2125;
    /// Your account has been suspended for regularly posting illegal messages. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_FOR_REGULARLY_POSTING_ILLEGAL_MESSAGES_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 2126;
    /// Your account has been suspended after an illegal message was detected. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_AFTER_AN_ILLEGAL_MESSAGE_WAS_DETECTED_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 2127;
    /// Your account has been suspended from all game services for using the game for commercial purposes. For more information, please visit the Support Center on the PlayNC website (http://www.plaync.com/us/support/).
    pub const YOUR_ACCOUNT_HAS_BEEN_SUSPENDED_FROM_ALL_GAME_SERVICES_FOR_USING_THE_GAME_FOR_COMMERCIAL_PURPOSES_FOR_MORE_INFORMATION_PLEASE_VISIT_THE_SUPPORT_CENTER_ON_THE_PLAYNC_WEBSITE_HTTP_WWW_PLAYNC_COM_US_SUPPORT: i16 = 2128;
    /// You have entered a common sever.
    pub const YOU_HAVE_ENTERED_A_COMMON_SEVER: i16 = 2132;
    /// You have entered an adults-only sever.
    pub const YOU_HAVE_ENTERED_AN_ADULTS_ONLY_SEVER: i16 = 2133;
    /// You have entered a server for juveniles.
    pub const YOU_HAVE_ENTERED_A_SERVER_FOR_JUVENILES: i16 = 2134;
    /// Because of your Fatigue level, this is not allowed.
    pub const BECAUSE_OF_YOUR_FATIGUE_LEVEL_THIS_IS_NOT_ALLOWED: i16 = 2135;
    /// You are currently logged into 10 of your accounts and can no longer access your other accounts.
    pub const YOU_ARE_CURRENTLY_LOGGED_INTO_10_OF_YOUR_ACCOUNTS_AND_CAN_NO_LONGER_ACCESS_YOUR_OTHER_ACCOUNTS: i16 = 2153;
}

// The parameter type now lives in `commons` alongside the generated message
// table, so a call site can build a message with the typed constructors and
// hand its params straight to the writer below without a conversion.
pub use commons::system_messages::SmParam;

/// Encode a message built from the generated table.
///
/// The typed constructors return a `commons` `SystemMessage`; this is the only
/// place that turns one into bytes.
pub fn system_message(sm: &commons::system_messages::SystemMessage) -> Vec<u8> {
    system_message_with(sm.id as i16, &sm.params)
}

/// The "You have obtained …" pair every plain item grant sends, keyed on the
/// count: `YOU_HAVE_OBTAINED_S2_S1` for a stack, `YOU_HAVE_OBTAINED_S1` for a
/// single item. (Adena and single enchanted items have their own messages —
/// callers with those cases branch before falling back to this.)
pub fn obtained_item_sm(item_id: i32, count: i64) -> Vec<u8> {
    if count > 1 {
        system_message_with(
            sm_ids::YOU_HAVE_OBTAINED_S2_S1,
            &[SmParam::ItemName(item_id), SmParam::Long(count)],
        )
    } else {
        system_message_with(sm_ids::YOU_HAVE_OBTAINED_S1, &[SmParam::ItemName(item_id)])
    }
}

/// Port of `serverpackets/SystemMessage.writeImpl` (localisation branch
/// skipped — `MULTILANG_ENABLE` is off by default): message id, parameter
/// count, then each parameter as a type byte + payload.
pub fn system_message_with(message_id: i16, params: &[SmParam]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SYSTEM_MESSAGE);
    w.write_i32(message_id as i32);
    w.write_i32(params.len() as i32);
    write_sm_params(&mut w, params);
    w.into_bytes()
}

/// CT_0 `SystemMessage.writeImpl` / `ConfirmDlg.writeImpl` parameter block:
/// every type tag is an `int`, a skill is `int id, int level`, and a player
/// name goes as `TYPE_TEXT` (`addPcName`).
fn write_sm_params(w: &mut PacketWriter, params: &[SmParam]) {
    for param in params {
        match param {
            SmParam::Text(s) | SmParam::PlayerName(s) => {
                w.write_i32(0);
                w.write_string(s);
            }
            SmParam::Int(v) => {
                w.write_i32(1);
                w.write_i32(*v);
            }
            SmParam::NpcName(template_id) => {
                w.write_i32(2);
                w.write_i32(1_000_000 + *template_id);
            }
            SmParam::ItemName(item_id) => {
                w.write_i32(3);
                w.write_i32(*item_id);
            }
            SmParam::SkillName { id, level } => {
                w.write_i32(4);
                w.write_i32(*id);
                w.write_i32(*level);
            }
            SmParam::CastleName(castle_id) => {
                w.write_i32(5);
                w.write_i32(*castle_id);
            }
            SmParam::Long(v) => {
                w.write_i32(6);
                w.write_i64(*v);
            }
            SmParam::ZoneName { x, y, z } => {
                w.write_i32(7);
                w.write_i32(*x);
                w.write_i32(*y);
                w.write_i32(*z);
            }
            SmParam::SysString(id) => {
                w.write_i32(13);
                w.write_i32(*id);
            }
        }
    }
}

/// `SystemMessageId.S1_3` (id 1987, `"$s1"`) — the id the admin `ConfirmDlg`
/// uses, echoed back by the client in `DlgAnswer` so the reply can be matched
/// to its request.
pub const S1_3_MESSAGE_ID: i32 = 1987;

/// `ConfirmDlg` with a bare system message and no parameters — the shape the
/// `.offline` command uses (`new ConfirmDlg(SystemMessageId.…)`). The client
/// echoes `message_id` back in `DlgAnswer`, which is how the reply is routed.
pub fn confirm_dlg(message_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::CONFIRM_DLG);
    w.write_i32(message_id);
    w.write_i32(0); // parameter count
    w.write_i32(0); // time
    w.write_i32(0); // requesterId
    w.into_bytes()
}

/// `serverpackets/ConfirmDlg` in full: a message id, typed parameters, an
/// auto-decline `time`, and the `requesterId` the client echoes back in
/// `DlgAnswer`.
///
/// The two narrower builders above are special cases of this one. The type
/// tags are the **same values** `SystemMessage` uses, but written as 32-bit
/// here rather than 8-bit — the one place where reusing `SmParam`'s writer
/// would have produced a subtly wrong packet.
pub fn confirm_dlg_with(
    message_id: i32,
    params: &[SmParam],
    time_ms: i32,
    requester_id: i32,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::CONFIRM_DLG);
    w.write_i32(message_id);
    w.write_i32(params.len() as i32);
    write_sm_params(&mut w, params);
    w.write_i32(time_ms);
    w.write_i32(requester_id);
    w.into_bytes()
}

/// Port of `serverpackets/ConfirmDlg` for the admin-confirm case: an
/// `S1_3` message with a single text param (the "Are you sure…?" prompt).
///
/// Wire format differs from `SystemMessage`: the message id and parameter
/// count are 32-bit, each param's type tag is 32-bit (here `TYPE_TEXT` = 0),
/// and the packet ends with `time` then `requesterId` (both 0 for admin
/// confirms — no auto-decline timer, no requester object).
pub fn confirm_dlg_text(text: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::CONFIRM_DLG);
    w.write_i32(S1_3_MESSAGE_ID);
    w.write_i32(1); // parameter count
    w.write_i32(0); // TYPE_TEXT
    w.write_string(text);
    w.write_i32(0); // time
    w.write_i32(0); // requesterId
    w.into_bytes()
}
