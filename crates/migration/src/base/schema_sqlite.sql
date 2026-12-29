-- The game and login database on SQLite. The same tables for PostgreSQL are in
-- schema_postgres.sql, and the rows that every new server starts with are in data.sql.

CREATE TABLE "account_data" (
    "account_name" VARCHAR(45) NOT NULL DEFAULT '',
    "var" VARCHAR(20) NOT NULL DEFAULT '',
    "value" VARCHAR(255),
    PRIMARY KEY ("account_name", "var")
);

CREATE TABLE "account_gsdata" (
    "account_name" VARCHAR(45) NOT NULL DEFAULT '',
    "var" VARCHAR(255) NOT NULL DEFAULT '',
    "value" TEXT NOT NULL,
    PRIMARY KEY ("account_name", "var")
);

CREATE TABLE "account_premium" (
    "account_name" varchar(45) NOT NULL DEFAULT '',
    "enddate" decimal(20,0) NOT NULL DEFAULT '0',
    PRIMARY KEY ("account_name")
);

CREATE TABLE "accounts" (
    "login" VARCHAR(45) UNIQUE,
    "password" VARCHAR(45),
    "email" varchar(255),
    "is_verified" TINYINT,
    "created_time" timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
    "lastactive" bigint NOT NULL DEFAULT '0',
    "accessLevel" TINYINT NOT NULL DEFAULT 0,
    "lastIP" CHAR(15),
    "lastServer" TINYINT DEFAULT 1,
    "pcIp" char(15),
    "hop1" char(15),
    "hop2" char(15),
    "hop3" char(15),
    "hop4" char(15)
);
CREATE UNIQUE INDEX "accounts_master_email" ON "accounts" ("email" COLLATE NOCASE) WHERE "login" IS NULL;

CREATE TABLE "accounts_ipauth" (
    "login" varchar(45) NOT NULL,
    "ip" char(15) NOT NULL,
    "type" varchar(10) DEFAULT 'allow'
);

CREATE TABLE "airships" (
    "owner_id" INT,
    "fuel" decimal(5,0) NOT NULL DEFAULT 600,
    PRIMARY KEY ("owner_id")
);

CREATE TABLE "announcements" (
    "id" integer PRIMARY KEY AUTOINCREMENT,
    "type" INT NOT NULL,
    "initial" bigint NOT NULL DEFAULT 0,
    "delay" bigint NOT NULL DEFAULT 0,
    "repeat" INT NOT NULL DEFAULT 0,
    "author" TEXT NOT NULL,
    "content" TEXT NOT NULL
);

CREATE TABLE "auction" (
    "id" INT NOT NULL DEFAULT 0,
    "sellerId" INT NOT NULL DEFAULT 0,
    "sellerName" varchar(50) NOT NULL DEFAULT 'NPC',
    "sellerClanName" varchar(50) NOT NULL DEFAULT '',
    "itemType" varchar(25) NOT NULL DEFAULT '',
    "itemId" INT NOT NULL DEFAULT 0,
    "itemObjectId" INT NOT NULL DEFAULT 0,
    "itemName" varchar(40) NOT NULL DEFAULT '',
    "itemQuantity" bigint NOT NULL DEFAULT 0,
    "startingBid" bigint NOT NULL DEFAULT 0,
    "currentBid" bigint NOT NULL DEFAULT 0,
    "endDate" bigint NOT NULL DEFAULT 0,
    "description" varchar(255) NOT NULL DEFAULT '',
    PRIMARY KEY ("itemType", "itemId", "itemObjectId")
);
CREATE INDEX "idx_auction_id" ON "auction" ("id");

CREATE TABLE "auction_bid" (
    "id" INT NOT NULL DEFAULT 0,
    "auctionId" INT NOT NULL DEFAULT 0,
    "bidderId" INT NOT NULL DEFAULT 0,
    "bidderName" varchar(50) NOT NULL,
    "clan_name" varchar(50) NOT NULL,
    "maxBid" BIGINT NOT NULL DEFAULT 0,
    "time_bid" bigint NOT NULL DEFAULT '0',
    PRIMARY KEY ("auctionId", "bidderId")
);
CREATE INDEX "id" ON "auction_bid" ("id");

CREATE TABLE "bbs_favorites" (
    "favId" integer PRIMARY KEY AUTOINCREMENT,
    "playerId" INT NOT NULL,
    "favTitle" VARCHAR(50) NOT NULL,
    "favBypass" VARCHAR(127) NOT NULL,
    "favAddDate" TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE UNIQUE INDEX "favId_playerId" ON "bbs_favorites" ("favId", "playerId");

CREATE TABLE "bbs_mail" (
    "id" INT NOT NULL DEFAULT 0,
    "receiver_id" INT NOT NULL DEFAULT 0,
    "sender_id" INT NOT NULL DEFAULT 0,
    "location" VARCHAR(15) NOT NULL,
    "recipients" VARCHAR(200),
    "subject" VARCHAR(128),
    "message" VARCHAR(3000),
    "sent_date" timestamp,
    "is_unread" SMALLINT DEFAULT 1,
    PRIMARY KEY ("id")
);

CREATE TABLE "bot_reported_char_data" (
    "botId" INT NOT NULL DEFAULT 0,
    "reporterId" INT NOT NULL DEFAULT 0,
    "reportDate" BIGINT NOT NULL DEFAULT '0',
    PRIMARY KEY ("botId", "reporterId")
);

CREATE TABLE "buffer_schemes" (
    "object_id" INT NOT NULL DEFAULT '0',
    "scheme_name" VARCHAR(16) NOT NULL DEFAULT 'default',
    "skills" VARCHAR(200) NOT NULL,
    PRIMARY KEY ("object_id", "scheme_name")
);

CREATE TABLE "buylists" (
    "buylist_id" INT,
    "item_id" INT,
    "count" BIGINT NOT NULL DEFAULT 0,
    "next_restock_time" BIGINT NOT NULL DEFAULT 0,
    PRIMARY KEY ("buylist_id", "item_id")
);

CREATE TABLE "castle" (
    "id" INT NOT NULL DEFAULT 0,
    "name" varchar(25) NOT NULL,
    "side" varchar(10) NOT NULL DEFAULT 'NEUTRAL',
    "treasury" BIGINT NOT NULL DEFAULT 0,
    "siegeDate" bigint NOT NULL DEFAULT '0',
    "regTimeOver" varchar(10) NOT NULL DEFAULT 'true',
    "regTimeEnd" bigint NOT NULL DEFAULT '0',
    "showNpcCrest" varchar(10) NOT NULL DEFAULT 'false',
    "ticketBuyCount" smallint NOT NULL DEFAULT 0,
    "taxPercent" INT NOT NULL DEFAULT 15,
    PRIMARY KEY ("id")
);

CREATE TABLE "castle_doorupgrade" (
    "doorId" INT NOT NULL DEFAULT '0',
    "ratio" tinyint NOT NULL DEFAULT '0',
    "castleId" tinyint NOT NULL DEFAULT '0',
    PRIMARY KEY ("doorId")
);

CREATE TABLE "castle_functions" (
    "castle_id" INT NOT NULL DEFAULT '0',
    "type" INT NOT NULL DEFAULT '0',
    "lvl" INT NOT NULL DEFAULT '0',
    "lease" INT NOT NULL DEFAULT '0',
    "rate" decimal(20,0) NOT NULL DEFAULT '0',
    "endTime" bigint NOT NULL DEFAULT '0',
    PRIMARY KEY ("castle_id", "type")
);

CREATE TABLE "castle_manor_procure" (
    "castle_id" TINYINT NOT NULL DEFAULT '0',
    "crop_id" INT NOT NULL DEFAULT '0',
    "amount" INT NOT NULL DEFAULT '0',
    "start_amount" INT NOT NULL DEFAULT '0',
    "price" INT NOT NULL DEFAULT '0',
    "reward_type" TINYINT NOT NULL DEFAULT '0',
    "next_period" TINYINT NOT NULL DEFAULT '1',
    PRIMARY KEY ("castle_id", "crop_id", "next_period")
);

CREATE TABLE "castle_manor_production" (
    "castle_id" TINYINT NOT NULL DEFAULT '0',
    "seed_id" INT NOT NULL DEFAULT '0',
    "amount" INT NOT NULL DEFAULT '0',
    "start_amount" INT NOT NULL DEFAULT '0',
    "price" INT NOT NULL DEFAULT '0',
    "next_period" TINYINT NOT NULL DEFAULT '1',
    PRIMARY KEY ("castle_id", "seed_id", "next_period")
);

CREATE TABLE "castle_siege_guards" (
    "castleId" tinyint NOT NULL DEFAULT '0',
    "id" integer PRIMARY KEY AUTOINCREMENT,
    "npcId" smallint NOT NULL DEFAULT '0',
    "x" mediumint NOT NULL DEFAULT '0',
    "y" mediumint NOT NULL DEFAULT '0',
    "z" mediumint NOT NULL DEFAULT '0',
    "heading" mediumint NOT NULL DEFAULT '0',
    "respawnDelay" mediumint NOT NULL DEFAULT '0',
    "isHired" tinyint NOT NULL DEFAULT '1'
);

CREATE TABLE "castle_trapupgrade" (
    "castleId" tinyint NOT NULL DEFAULT '0',
    "towerIndex" tinyint NOT NULL DEFAULT '0',
    "level" tinyint NOT NULL DEFAULT '0',
    PRIMARY KEY ("towerIndex", "castleId")
);

CREATE TABLE "character_contacts" (
    "charId" INT NOT NULL DEFAULT 0,
    "contactId" INT NOT NULL DEFAULT 0,
    PRIMARY KEY ("charId", "contactId")
);

CREATE TABLE "character_daily_rewards" (
    "charId" INT NOT NULL,
    "rewardId" INT NOT NULL,
    "status" tinyint NOT NULL DEFAULT 1,
    "progress" INT NOT NULL DEFAULT 0,
    "lastCompleted" bigint NOT NULL,
    PRIMARY KEY ("charId", "rewardId")
);

CREATE TABLE "character_friends" (
    "charId" INT NOT NULL DEFAULT 0,
    "friendId" INT NOT NULL DEFAULT 0,
    "relation" INT NOT NULL DEFAULT 0,
    "memo" varchar(255),
    PRIMARY KEY ("charId", "friendId")
);

CREATE TABLE "character_hennas" (
    "charId" INT NOT NULL DEFAULT 0,
    "symbol_id" INT,
    "slot" INT NOT NULL DEFAULT 0,
    "class_index" INT NOT NULL DEFAULT 0,
    PRIMARY KEY ("charId", "slot", "class_index")
);
CREATE INDEX "idx_charId_classIndex" ON "character_hennas" ("charId", "class_index");
CREATE INDEX "idx_charId_slot_classIndex" ON "character_hennas" ("charId", "slot", "class_index");

CREATE TABLE "character_instance_time" (
    "charId" INT NOT NULL DEFAULT '0',
    "instanceId" INT NOT NULL DEFAULT '0',
    "time" bigint NOT NULL DEFAULT '0',
    PRIMARY KEY ("charId", "instanceId")
);

CREATE TABLE "character_item_reuse_save" (
    "charId" INT NOT NULL DEFAULT 0,
    "itemId" INT NOT NULL DEFAULT 0,
    "itemObjId" INT NOT NULL DEFAULT 1,
    "reuseDelay" INT NOT NULL DEFAULT 0,
    "systime" BIGINT NOT NULL DEFAULT 0,
    PRIMARY KEY ("charId", "itemId", "itemObjId")
);

CREATE TABLE "character_macroses" (
    "charId" INT NOT NULL DEFAULT 0,
    "id" INT NOT NULL DEFAULT 0,
    "icon" INT,
    "name" VARCHAR(40),
    "descr" VARCHAR(80),
    "acronym" VARCHAR(4),
    "commands" VARCHAR(500),
    PRIMARY KEY ("charId", "id")
);

CREATE TABLE "character_mentees" (
    "charId" INT NOT NULL DEFAULT '0',
    "mentorId" INT NOT NULL DEFAULT '0'
);

CREATE TABLE "character_offline_trade" (
    "charId" INT NOT NULL,
    "time" bigint NOT NULL DEFAULT '0',
    "type" tinyint NOT NULL DEFAULT '0',
    "title" varchar(50),
    PRIMARY KEY ("charId")
);

CREATE TABLE "character_offline_trade_items" (
    "charId" INT NOT NULL,
    "item" INT NOT NULL DEFAULT '0',
    "count" bigint NOT NULL DEFAULT '0',
    "price" bigint NOT NULL DEFAULT '0'
);
CREATE INDEX "charId" ON "character_offline_trade_items" ("charId");
CREATE INDEX "item" ON "character_offline_trade_items" ("item");

CREATE TABLE "character_pet_skills_save" (
    "petObjItemId" INT NOT NULL DEFAULT 0,
    "skill_id" INT NOT NULL DEFAULT 0,
    "skill_level" INT NOT NULL DEFAULT 1,
    "skill_sub_level" INT NOT NULL DEFAULT '0',
    "remaining_time" INT NOT NULL DEFAULT 0,
    "buff_index" INT NOT NULL DEFAULT 0,
    PRIMARY KEY ("petObjItemId", "skill_id", "skill_level")
);

CREATE TABLE "character_premium_items" (
    "charId" INT NOT NULL,
    "itemNum" INT NOT NULL,
    "itemId" INT NOT NULL,
    "itemCount" bigint NOT NULL,
    "itemSender" varchar(50) NOT NULL
);
CREATE INDEX "itemId" ON "character_premium_items" ("itemId");
CREATE INDEX "itemNum" ON "character_premium_items" ("itemNum");

CREATE TABLE "character_quests" (
    "charId" INT NOT NULL DEFAULT 0,
    "name" VARCHAR(60) NOT NULL DEFAULT '',
    "var" VARCHAR(20) NOT NULL DEFAULT '',
    "value" VARCHAR(255),
    PRIMARY KEY ("charId", "name", "var")
);
CREATE INDEX "idx_charId_name" ON "character_quests" ("charId", "name");
CREATE UNIQUE INDEX "idx_charId_name_var" ON "character_quests" ("charId", "name", "var");
CREATE INDEX "idx_charId_var" ON "character_quests" ("charId", "var");

CREATE TABLE "character_raid_points" (
    "charId" INT NOT NULL DEFAULT 0,
    "boss_id" INT NOT NULL DEFAULT 0,
    "points" INT NOT NULL DEFAULT 0,
    PRIMARY KEY ("charId", "boss_id")
);

CREATE TABLE "character_recipebook" (
    "charId" INT NOT NULL DEFAULT 0,
    "id" decimal(11) NOT NULL DEFAULT 0,
    "classIndex" TINYINT NOT NULL DEFAULT 0,
    "type" INT NOT NULL DEFAULT 0,
    PRIMARY KEY ("id", "charId", "classIndex")
);

CREATE TABLE "character_recipeshoplist" (
    "charId" INT NOT NULL DEFAULT 0,
    "recipeId" INT NOT NULL DEFAULT 0,
    "price" bigint NOT NULL DEFAULT 0,
    "index" tinyint NOT NULL DEFAULT 0,
    PRIMARY KEY ("charId", "recipeId")
);

CREATE TABLE "character_recommends" (
    "charId" INT NOT NULL DEFAULT 0,
    "target_id" INT NOT NULL DEFAULT 0,
    PRIMARY KEY ("charId", "target_id")
);

CREATE TABLE "character_shortcuts" (
    "charId" INT NOT NULL DEFAULT 0,
    "slot" decimal(3) NOT NULL DEFAULT 0,
    "page" decimal(3) NOT NULL DEFAULT 0,
    "type" decimal(3),
    "shortcut_id" decimal(16),
    "level" MEDIUMINT,
    "sub_level" INT NOT NULL DEFAULT '0',
    "class_index" INT NOT NULL DEFAULT '0',
    PRIMARY KEY ("charId", "slot", "page", "class_index")
);
CREATE INDEX "shortcut_id" ON "character_shortcuts" ("shortcut_id");

CREATE TABLE "character_skills" (
    "charId" INT NOT NULL DEFAULT 0,
    "skill_id" INT NOT NULL DEFAULT 0,
    "skill_level" INT NOT NULL DEFAULT 1,
    "skill_sub_level" INT NOT NULL DEFAULT '0',
    "class_index" INT NOT NULL DEFAULT 0,
    PRIMARY KEY ("charId", "skill_id", "class_index")
);
CREATE INDEX "idx_skillId_charId_classIndex" ON "character_skills" ("skill_id", "charId", "class_index");

CREATE TABLE "character_skills_save" (
    "charId" INT NOT NULL DEFAULT 0,
    "skill_id" INT NOT NULL DEFAULT 0,
    "skill_level" INT NOT NULL DEFAULT 1,
    "skill_sub_level" INT NOT NULL DEFAULT '0',
    "remaining_time" INT NOT NULL DEFAULT 0,
    "reuse_delay" INT NOT NULL DEFAULT 0,
    "systime" bigint NOT NULL DEFAULT '0',
    "restore_type" INT NOT NULL DEFAULT 0,
    "class_index" INT NOT NULL DEFAULT 0,
    "buff_index" INT NOT NULL DEFAULT 0,
    PRIMARY KEY ("charId", "skill_id", "skill_level", "class_index")
);
CREATE INDEX "idx_charId_classIndex_buffIndex" ON "character_skills_save" ("charId", "class_index", "buff_index");

CREATE TABLE "character_subclasses" (
    "charId" INT NOT NULL DEFAULT 0,
    "class_id" INT NOT NULL DEFAULT 0,
    "exp" bigint NOT NULL DEFAULT 0,
    "sp" bigint NOT NULL DEFAULT 0,
    "level" INT NOT NULL DEFAULT 40,
    "vitality_points" MEDIUMINT NOT NULL DEFAULT 0,
    "class_index" INT NOT NULL DEFAULT 0,
    "dual_class" BOOLEAN NOT NULL DEFAULT FALSE,
    PRIMARY KEY ("charId", "class_id")
);
CREATE INDEX "idx_charId_classId" ON "character_subclasses" ("charId", "class_id");

CREATE TABLE "character_summon_skills_save" (
    "ownerId" INT NOT NULL DEFAULT 0,
    "ownerClassIndex" INT NOT NULL DEFAULT 0,
    "summonSkillId" INT NOT NULL DEFAULT 0,
    "skill_id" INT NOT NULL DEFAULT 0,
    "skill_level" INT NOT NULL DEFAULT 1,
    "skill_sub_level" INT NOT NULL DEFAULT '0',
    "remaining_time" INT NOT NULL DEFAULT 0,
    "buff_index" INT NOT NULL DEFAULT 0,
    PRIMARY KEY ("ownerId", "ownerClassIndex", "summonSkillId", "skill_id", "skill_level")
);

CREATE TABLE "character_summons" (
    "ownerId" INT NOT NULL,
    "summonId" INT NOT NULL,
    "summonSkillId" INT NOT NULL,
    "curHp" INT DEFAULT '0',
    "curMp" INT DEFAULT '0',
    "time" INT NOT NULL DEFAULT '0',
    PRIMARY KEY ("ownerId", "summonId", "summonSkillId")
);

CREATE TABLE "character_tpbookmark" (
    "charId" INT NOT NULL,
    "Id" INT NOT NULL,
    "x" INT NOT NULL,
    "y" INT NOT NULL,
    "z" INT NOT NULL,
    "icon" INT NOT NULL,
    "tag" varchar(50),
    "name" varchar(50) NOT NULL,
    PRIMARY KEY ("charId", "Id")
);

CREATE TABLE "character_variables" (
    "charId" INT NOT NULL,
    "var" varchar(255) NOT NULL,
    "val" TEXT NOT NULL
);
CREATE INDEX "idx_charId" ON "character_variables" ("charId");
CREATE INDEX "idx_var" ON "character_variables" ("var");

CREATE TABLE "characters" (
    "account_name" VARCHAR(45),
    "charId" INT NOT NULL DEFAULT 0,
    "char_name" VARCHAR(35) NOT NULL,
    "level" TINYINT,
    "maxHp" MEDIUMINT,
    "curHp" MEDIUMINT,
    "maxCp" MEDIUMINT,
    "curCp" MEDIUMINT,
    "maxMp" MEDIUMINT,
    "curMp" MEDIUMINT,
    "face" TINYINT,
    "hairStyle" TINYINT,
    "hairColor" TINYINT,
    "sex" TINYINT,
    "heading" MEDIUMINT,
    "x" MEDIUMINT,
    "y" MEDIUMINT,
    "z" MEDIUMINT,
    "exp" BIGINT DEFAULT 0,
    "expBeforeDeath" BIGINT DEFAULT 0,
    "sp" BIGINT NOT NULL DEFAULT 0,
    "karma" INT,
    "raidbossPoints" MEDIUMINT NOT NULL DEFAULT 0,
    "pvpkills" SMALLINT,
    "pkkills" SMALLINT,
    "clanid" INT,
    "race" TINYINT,
    "classid" TINYINT,
    "base_class" TINYINT NOT NULL DEFAULT 0,
    "transform_id" SMALLINT NOT NULL DEFAULT 0,
    "deletetime" bigint NOT NULL DEFAULT '0',
    "cancraft" TINYINT,
    "title" VARCHAR(21),
    "title_color" MEDIUMINT NOT NULL DEFAULT 0xECF9A2,
    "accesslevel" MEDIUMINT DEFAULT 0,
    "online" TINYINT,
    "onlinetime" INT,
    "char_slot" TINYINT,
    "lastAccess" bigint NOT NULL DEFAULT '0',
    "clan_privs" INT DEFAULT 0,
    "wantspeace" TINYINT DEFAULT 0,
    "power_grade" TINYINT,
    "nobless" TINYINT NOT NULL DEFAULT 0,
    "subpledge" SMALLINT NOT NULL DEFAULT 0,
    "lvl_joined_academy" TINYINT NOT NULL DEFAULT 0,
    "apprentice" INT NOT NULL DEFAULT 0,
    "sponsor" INT NOT NULL DEFAULT 0,
    "clan_join_expiry_time" bigint NOT NULL DEFAULT '0',
    "clan_create_expiry_time" bigint NOT NULL DEFAULT '0',
    "bookmarkslot" SMALLINT NOT NULL DEFAULT 0,
    "vitality_points" MEDIUMINT NOT NULL DEFAULT 0,
    "createDate" date NOT NULL DEFAULT '2015-01-01',
    "language" VARCHAR(2),
    "faction" TINYINT NOT NULL DEFAULT '0',
    "pccafe_points" INT NOT NULL DEFAULT '0',
    "newbie" integer NOT NULL DEFAULT 0,
    "isin7sdungeon" integer NOT NULL DEFAULT 0,
    "last_recom_date" BIGINT NOT NULL DEFAULT 0,
    "rec_have" TINYINT NOT NULL DEFAULT 0,
    "rec_left" TINYINT NOT NULL DEFAULT 0,
    PRIMARY KEY ("charId")
);
CREATE INDEX "account_name" ON "characters" ("account_name");
CREATE INDEX "char_name" ON "characters" ("char_name");
CREATE INDEX "clanid" ON "characters" ("clanid");
CREATE INDEX "idx_accountName_createDate" ON "characters" ("account_name", "createDate");
CREATE INDEX "idx_account_name" ON "characters" ("account_name");
CREATE INDEX "idx_char_name" ON "characters" ("char_name");
CREATE INDEX "idx_createDate" ON "characters" ("createDate");
CREATE INDEX "online" ON "characters" ("online");

CREATE TABLE "clan_data" (
    "clan_id" INT NOT NULL DEFAULT 0,
    "clan_name" varchar(45),
    "clan_level" INT,
    "reputation_score" INT NOT NULL DEFAULT 0,
    "hasCastle" INT,
    "blood_alliance_count" smallint NOT NULL DEFAULT 0,
    "blood_oath_count" smallint NOT NULL DEFAULT 0,
    "ally_id" INT,
    "ally_name" varchar(45),
    "leader_id" INT,
    "crest_id" INT,
    "crest_large_id" INT,
    "ally_crest_id" INT,
    "auction_bid_at" INT NOT NULL DEFAULT 0,
    "ally_penalty_expiry_time" bigint NOT NULL DEFAULT '0',
    "ally_penalty_type" tinyint NOT NULL DEFAULT 0,
    "char_penalty_expiry_time" bigint NOT NULL DEFAULT '0',
    "dissolving_expiry_time" bigint NOT NULL DEFAULT '0',
    "new_leader_id" INT NOT NULL DEFAULT '0',
    PRIMARY KEY ("clan_id")
);
CREATE INDEX "ally_id" ON "clan_data" ("ally_id");
CREATE INDEX "auction_bid_at" ON "clan_data" ("auction_bid_at");
CREATE INDEX "leader_id" ON "clan_data" ("leader_id");

CREATE TABLE "clan_notices" (
    "clan_id" INT NOT NULL DEFAULT 0,
    "enabled" varchar(10) NOT NULL DEFAULT 'false',
    "notice" TEXT NOT NULL,
    PRIMARY KEY ("clan_id")
);

CREATE TABLE "clan_privs" (
    "clan_id" INT NOT NULL DEFAULT 0,
    "rank" INT NOT NULL DEFAULT 0,
    "party" INT NOT NULL DEFAULT 0,
    "privs" INT NOT NULL DEFAULT 0,
    PRIMARY KEY ("clan_id", "rank", "party")
);

CREATE TABLE "clan_skills" (
    "clan_id" INT NOT NULL DEFAULT 0,
    "skill_id" INT NOT NULL DEFAULT 0,
    "skill_level" INT NOT NULL DEFAULT 0,
    "skill_name" varchar(26),
    "sub_pledge_id" INT NOT NULL DEFAULT '-2',
    PRIMARY KEY ("clan_id", "skill_id", "sub_pledge_id")
);

CREATE TABLE "clan_subpledges" (
    "clan_id" INT NOT NULL DEFAULT '0',
    "sub_pledge_id" INT NOT NULL DEFAULT '0',
    "name" varchar(45),
    "leader_id" INT NOT NULL DEFAULT '0',
    PRIMARY KEY ("clan_id", "sub_pledge_id")
);

CREATE TABLE "clan_variables" (
    "clanId" INT NOT NULL,
    "var" varchar(255) NOT NULL,
    "val" TEXT NOT NULL
);

CREATE TABLE "clan_wars" (
    "clan1" varchar(35) NOT NULL DEFAULT '',
    "clan2" varchar(35) NOT NULL DEFAULT '',
    "wantspeace1" decimal(1,0) NOT NULL DEFAULT 0,
    "wantspeace2" decimal(1,0) NOT NULL DEFAULT 0,
    PRIMARY KEY ("clan1", "clan2")
);

CREATE TABLE "clanhall" (
    "id" INT NOT NULL DEFAULT '0',
    "ownerId" INT NOT NULL DEFAULT '0',
    "paidUntil" bigint NOT NULL DEFAULT '0',
    "name" varchar(40) NOT NULL DEFAULT '',
    "lease" INT NOT NULL DEFAULT 0,
    "desc" text NOT NULL DEFAULT '',
    "location" varchar(15) NOT NULL DEFAULT '',
    "Grade" decimal(1,0) NOT NULL DEFAULT 0,
    "paid" INT NOT NULL DEFAULT 0,
    PRIMARY KEY ("id")
);
CREATE INDEX "ownerId" ON "clanhall" ("ownerId");

CREATE TABLE "clanhall_auctions" (
    "hall_id" INT NOT NULL,
    "end_ms" BIGINT NOT NULL,
    "seller_clan_id" INT NOT NULL,
    "seller_min_bid" BIGINT NOT NULL,
    PRIMARY KEY ("hall_id")
);

CREATE TABLE "clanhall_auctions_bidders" (
    "clanHallId" INT NOT NULL DEFAULT 0,
    "clanId" INT NOT NULL DEFAULT 0,
    "bid" BIGINT NOT NULL DEFAULT 0,
    "bidTime" BIGINT NOT NULL DEFAULT 0,
    PRIMARY KEY ("clanHallId", "clanId")
);

CREATE TABLE "clanhall_functions" (
    "hall_id" INT NOT NULL DEFAULT 0,
    "type" INT NOT NULL DEFAULT 0,
    "lvl" INT NOT NULL DEFAULT 0,
    "lease" INT NOT NULL DEFAULT 0,
    "rate" decimal(20,0) NOT NULL DEFAULT 0,
    "endTime" bigint NOT NULL DEFAULT 0,
    PRIMARY KEY ("hall_id", "type")
);

CREATE TABLE "clanhall_siege_attackers" (
    "clanhall_id" INT NOT NULL DEFAULT 0,
    "attacker_id" INT NOT NULL DEFAULT 0
);

CREATE TABLE "clanhall_siege_guards" (
    "clanHallId" tinyint NOT NULL DEFAULT 0,
    "npcId" smallint NOT NULL DEFAULT 0,
    "x" mediumint NOT NULL DEFAULT 0,
    "y" mediumint NOT NULL DEFAULT 0,
    "z" mediumint NOT NULL DEFAULT 0,
    "heading" mediumint NOT NULL DEFAULT 0,
    "respawnDelay" mediumint NOT NULL DEFAULT 0,
    "isSiegeBoss" varchar(10) NOT NULL DEFAULT 'false'
);
CREATE INDEX "idx_clanhall_siege_guards_clanHallId" ON "clanhall_siege_guards" ("clanHallId");

CREATE TABLE "commission_items" (
    "commission_id" integer PRIMARY KEY AUTOINCREMENT,
    "item_object_id" INT NOT NULL,
    "price_per_unit" BIGINT NOT NULL,
    "start_time" TIMESTAMP NOT NULL,
    "duration_in_days" TINYINT NOT NULL,
    "discount_in_percentage" TINYINT NOT NULL
);

CREATE TABLE "crests" (
    "crest_id" INT,
    "data" VARBINARY(2176) NOT NULL,
    "type" TINYINT NOT NULL,
    PRIMARY KEY ("crest_id")
);

CREATE TABLE "cursed_weapons" (
    "itemId" INT,
    "charId" INT NOT NULL DEFAULT 0,
    "playerKarma" INT DEFAULT 0,
    "playerPkKills" INT DEFAULT 0,
    "nbKills" INT DEFAULT 0,
    "endTime" bigint NOT NULL DEFAULT '0',
    PRIMARY KEY ("itemId")
);

CREATE TABLE "custom_mail" (
    "date" TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    "receiver" INT NOT NULL DEFAULT 0,
    "subject" TINYTEXT NOT NULL,
    "message" TEXT NOT NULL,
    "items" TEXT NOT NULL
);

CREATE TABLE "custom_teleport" (
    "Description" varchar(75),
    "id" mediumint NOT NULL DEFAULT '0',
    "loc_x" mediumint,
    "loc_y" mediumint,
    "loc_z" mediumint,
    "price" INT,
    "fornoble" tinyint NOT NULL DEFAULT '0',
    "itemId" smallint NOT NULL DEFAULT '57',
    PRIMARY KEY ("id")
);

CREATE TABLE "dimensional_rift" (
    "type" tinyint NOT NULL,
    "room_id" tinyint NOT NULL,
    "xMin" mediumint NOT NULL,
    "xMax" mediumint NOT NULL,
    "yMin" mediumint NOT NULL,
    "yMax" mediumint NOT NULL,
    "zMin" mediumint NOT NULL,
    "zMax" mediumint NOT NULL,
    "xT" mediumint NOT NULL,
    "yT" mediumint NOT NULL,
    "zT" mediumint NOT NULL,
    "boss" tinyint NOT NULL DEFAULT 0,
    PRIMARY KEY ("type", "room_id")
);

CREATE TABLE "event_schedulers" (
    "id" integer PRIMARY KEY AUTOINCREMENT,
    "eventName" varchar(255) NOT NULL,
    "schedulerName" varchar(255) NOT NULL,
    "lastRun" timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE UNIQUE INDEX "eventName_schedulerName_unique" ON "event_schedulers" ("eventName", "schedulerName");

CREATE TABLE "fishing_championship" (
    "player_name" VARCHAR(35) NOT NULL,
    "fish_length" double NOT NULL,
    "rewarded" INT NOT NULL
);

CREATE TABLE "fort" (
    "id" INT NOT NULL DEFAULT 0,
    "name" varchar(25) NOT NULL,
    "siegeDate" bigint NOT NULL DEFAULT '0',
    "lastOwnedTime" bigint NOT NULL DEFAULT '0',
    "owner" INT NOT NULL DEFAULT 0,
    "fortType" INT NOT NULL DEFAULT 0,
    "state" INT NOT NULL DEFAULT 0,
    "castleId" INT NOT NULL DEFAULT 0,
    "supplyLvL" INT NOT NULL DEFAULT 0,
    PRIMARY KEY ("id")
);
CREATE INDEX "idx_fort_owner" ON "fort" ("owner");

CREATE TABLE "fort_doorupgrade" (
    "doorId" INT NOT NULL DEFAULT '0',
    "fortId" INT NOT NULL,
    "hp" INT NOT NULL DEFAULT '0',
    "pDef" INT NOT NULL DEFAULT '0',
    "mDef" INT NOT NULL DEFAULT '0',
    PRIMARY KEY ("doorId")
);

CREATE TABLE "fort_functions" (
    "fort_id" INT NOT NULL DEFAULT '0',
    "type" INT NOT NULL DEFAULT '0',
    "lvl" INT NOT NULL DEFAULT '0',
    "lease" INT NOT NULL DEFAULT '0',
    "rate" decimal(20,0) NOT NULL DEFAULT '0',
    "endTime" bigint NOT NULL DEFAULT '0',
    PRIMARY KEY ("fort_id", "type")
);

CREATE TABLE "fort_siege_guards" (
    "fortId" tinyint NOT NULL DEFAULT '0',
    "id" integer PRIMARY KEY AUTOINCREMENT,
    "npcId" smallint NOT NULL DEFAULT '0',
    "x" mediumint NOT NULL DEFAULT '0',
    "y" mediumint NOT NULL DEFAULT '0',
    "z" mediumint NOT NULL DEFAULT '0',
    "heading" mediumint NOT NULL DEFAULT '0',
    "respawnDelay" mediumint NOT NULL DEFAULT '0',
    "isHired" tinyint NOT NULL DEFAULT '1'
);

CREATE TABLE "fort_spawnlist" (
    "fortId" tinyint NOT NULL DEFAULT '0',
    "id" integer PRIMARY KEY AUTOINCREMENT,
    "npcId" smallint NOT NULL DEFAULT '0',
    "x" mediumint NOT NULL DEFAULT '0',
    "y" mediumint NOT NULL DEFAULT '0',
    "z" mediumint NOT NULL DEFAULT '0',
    "heading" mediumint NOT NULL DEFAULT '0',
    "spawnType" tinyint NOT NULL DEFAULT '0',
    "castleId" tinyint NOT NULL DEFAULT '0'
);
CREATE INDEX "idx_fortId" ON "fort_spawnlist" ("fortId");

CREATE TABLE "fortsiege_clans" (
    "fort_id" INT NOT NULL DEFAULT '0',
    "clan_id" INT NOT NULL DEFAULT '0',
    PRIMARY KEY ("clan_id", "fort_id")
);

CREATE TABLE "forums" (
    "forum_id" INT NOT NULL DEFAULT '0',
    "forum_name" varchar(255) NOT NULL DEFAULT '',
    "forum_parent" INT NOT NULL DEFAULT '0',
    "forum_post" INT NOT NULL DEFAULT '0',
    "forum_type" INT NOT NULL DEFAULT '0',
    "forum_perm" INT NOT NULL DEFAULT '0',
    "forum_owner_id" INT NOT NULL DEFAULT '0',
    PRIMARY KEY ("forum_id")
);
CREATE INDEX "idx_forums_owner_id" ON "forums" ("forum_owner_id");

CREATE TABLE "gameservers" (
    "server_id" INT NOT NULL DEFAULT '0',
    "hexid" varchar(50) NOT NULL DEFAULT '',
    "host" varchar(50) NOT NULL DEFAULT '',
    PRIMARY KEY ("server_id")
);

CREATE TABLE "global_tasks" (
    "id" integer NOT NULL PRIMARY KEY AUTOINCREMENT,
    "task" varchar(50) NOT NULL DEFAULT '',
    "type" varchar(50) NOT NULL DEFAULT '',
    "last_activation" bigint NOT NULL DEFAULT '0',
    "param1" varchar(100) NOT NULL DEFAULT '',
    "param2" varchar(100) NOT NULL DEFAULT '',
    "param3" varchar(255) NOT NULL DEFAULT ''
);

CREATE TABLE "global_variables" (
    "var" VARCHAR(255) NOT NULL DEFAULT '',
    "value" VARCHAR(255),
    PRIMARY KEY ("var")
);

CREATE TABLE "grandboss_data" (
    "boss_id" smallint NOT NULL,
    "loc_x" mediumint NOT NULL,
    "loc_y" mediumint NOT NULL,
    "loc_z" mediumint NOT NULL,
    "heading" mediumint NOT NULL DEFAULT '0',
    "respawn_time" bigint NOT NULL DEFAULT '0',
    "currentHP" double NOT NULL,
    "currentMP" double NOT NULL,
    "status" tinyint NOT NULL DEFAULT '0',
    PRIMARY KEY ("boss_id")
);

CREATE TABLE "grandboss_list" (
    "player_id" decimal(11,0) NOT NULL,
    "zone" decimal(11,0) NOT NULL,
    PRIMARY KEY ("player_id", "zone")
);

CREATE TABLE "herb_droplist_groups" (
    "groupId" tinyint NOT NULL DEFAULT 0,
    "itemId" smallint NOT NULL DEFAULT 0,
    "min" smallint NOT NULL DEFAULT 0,
    "max" smallint NOT NULL DEFAULT 0,
    "category" smallint NOT NULL DEFAULT 0,
    "chance" mediumint NOT NULL DEFAULT 0,
    PRIMARY KEY ("groupId", "itemId", "category")
);

CREATE TABLE "heroes" (
    "charId" INT NOT NULL DEFAULT 0,
    "class_id" decimal(3,0) NOT NULL DEFAULT 0,
    "count" decimal(3,0) NOT NULL DEFAULT 0,
    "played" decimal(1,0) NOT NULL DEFAULT 0,
    "claimed" varchar(5) NOT NULL DEFAULT 'false',
    "message" varchar(300) NOT NULL DEFAULT '',
    PRIMARY KEY ("charId")
);

CREATE TABLE "heroes_diary" (
    "charId" INT NOT NULL,
    "time" bigint NOT NULL DEFAULT '0',
    "action" tinyint NOT NULL DEFAULT '0',
    "param" INT NOT NULL DEFAULT '0'
);

CREATE TABLE "ip_bans" (
    "ip" VARCHAR(45) NOT NULL,
    "expires_at" bigint NOT NULL DEFAULT '0',
    "reason" VARCHAR(255) NOT NULL DEFAULT '',
    "banned_by" VARCHAR(255) NOT NULL DEFAULT '',
    "created_at" bigint NOT NULL DEFAULT '0',
    PRIMARY KEY ("ip")
);

CREATE TABLE "item_auction" (
    "auctionId" INT NOT NULL,
    "instanceId" INT NOT NULL,
    "auctionItemId" INT NOT NULL,
    "startingTime" bigint NOT NULL DEFAULT '0',
    "endingTime" bigint NOT NULL DEFAULT '0',
    "auctionStateId" tinyint NOT NULL,
    PRIMARY KEY ("auctionId")
);

CREATE TABLE "item_auction_bid" (
    "auctionId" INT NOT NULL,
    "playerObjId" INT NOT NULL,
    "playerBid" bigint NOT NULL,
    PRIMARY KEY ("auctionId", "playerObjId")
);

CREATE TABLE "item_augmentations" (
    "itemId" INT NOT NULL DEFAULT 0,
    "augAttributes" INT NOT NULL DEFAULT -1,
    PRIMARY KEY ("itemId")
);

CREATE TABLE "item_elementals" (
    "itemId" INT NOT NULL DEFAULT 0,
    "elemType" tinyint NOT NULL DEFAULT -1,
    "elemValue" INT NOT NULL DEFAULT -1,
    PRIMARY KEY ("itemId", "elemType")
);
CREATE INDEX "idx_itemId_elemType" ON "item_elementals" ("itemId", "elemType");

CREATE TABLE "item_variables" (
    "id" INT NOT NULL,
    "var" varchar(255) NOT NULL,
    "val" TEXT NOT NULL
);
CREATE INDEX "idx_id" ON "item_variables" ("id");

CREATE TABLE "items" (
    "owner_id" INT,
    "object_id" INT NOT NULL DEFAULT 0,
    "item_id" INT,
    "count" BIGINT NOT NULL DEFAULT 0,
    "enchant_level" INT,
    "loc" VARCHAR(10),
    "loc_data" INT,
    "time_of_use" INT,
    "custom_type1" INT DEFAULT 0,
    "custom_type2" INT DEFAULT 0,
    "mana_left" decimal(5,0) NOT NULL DEFAULT -1,
    "time" decimal(13) NOT NULL DEFAULT 0,
    PRIMARY KEY ("object_id")
);
CREATE INDEX "idx_item_id" ON "items" ("item_id");
CREATE INDEX "idx_object_id" ON "items" ("object_id");
CREATE INDEX "idx_owner_id" ON "items" ("owner_id");
CREATE INDEX "idx_owner_id_item_id" ON "items" ("owner_id", "item_id");
CREATE INDEX "idx_owner_id_loc" ON "items" ("owner_id", "loc");
CREATE INDEX "idx_owner_id_loc_locdata" ON "items" ("owner_id", "loc", "loc_data");
CREATE INDEX "idx_owner_id_loc_locdata_enchant" ON "items" ("owner_id", "loc", "loc_data", "enchant_level", "item_id", "object_id");
CREATE INDEX "item_id" ON "items" ("item_id");
CREATE INDEX "loc" ON "items" ("loc");
CREATE INDEX "owner_id" ON "items" ("owner_id");
CREATE INDEX "time_of_use" ON "items" ("time_of_use");

CREATE TABLE "itemsonground" (
    "object_id" INT NOT NULL DEFAULT '0',
    "item_id" INT,
    "count" BIGINT NOT NULL DEFAULT 0,
    "enchant_level" INT,
    "x" INT,
    "y" INT,
    "z" INT,
    "drop_time" bigint NOT NULL DEFAULT '0',
    "equipable" INT DEFAULT '0',
    PRIMARY KEY ("object_id")
);

CREATE TABLE "lottery" (
    "id" INT NOT NULL DEFAULT 0,
    "idnr" INT NOT NULL DEFAULT 0,
    "number1" INT NOT NULL DEFAULT 0,
    "number2" INT NOT NULL DEFAULT 0,
    "prize" bigint NOT NULL DEFAULT 0,
    "newprize" bigint NOT NULL DEFAULT 0,
    "prize1" bigint NOT NULL DEFAULT 0,
    "prize2" bigint NOT NULL DEFAULT 0,
    "prize3" bigint NOT NULL DEFAULT 0,
    "enddate" bigint NOT NULL DEFAULT '0',
    "finished" INT NOT NULL DEFAULT 0,
    PRIMARY KEY ("id", "idnr")
);

CREATE TABLE "mdt_bets" (
    "lane_id" INT DEFAULT 0,
    "bet" bigint DEFAULT 0,
    PRIMARY KEY ("lane_id")
);

CREATE TABLE "mdt_history" (
    "race_id" MEDIUMINT DEFAULT 0,
    "first" INT DEFAULT 0,
    "second" INT DEFAULT 0,
    "odd_rate" DOUBLE(10,2) DEFAULT 0,
    PRIMARY KEY ("race_id")
);

CREATE TABLE "merchant_lease" (
    "merchant_id" INT NOT NULL DEFAULT 0,
    "player_id" INT NOT NULL DEFAULT 0,
    "bid" INT,
    "type" INT NOT NULL DEFAULT 0,
    "player_name" varchar(35),
    PRIMARY KEY ("merchant_id", "player_id", "type")
);

CREATE TABLE "messages" (
    "messageId" INT NOT NULL DEFAULT 0,
    "senderId" INT NOT NULL DEFAULT 0,
    "receiverId" INT NOT NULL DEFAULT 0,
    "subject" TINYTEXT,
    "content" TEXT,
    "expiration" bigint NOT NULL DEFAULT '0',
    "reqAdena" BIGINT NOT NULL DEFAULT 0,
    "hasAttachments" varchar(10) NOT NULL DEFAULT 'false',
    "isUnread" varchar(10) NOT NULL DEFAULT 'true',
    "isDeletedBySender" varchar(10) NOT NULL DEFAULT 'false',
    "isDeletedByReceiver" varchar(10) NOT NULL DEFAULT 'false',
    "isLocked" varchar(10) NOT NULL DEFAULT 'false',
    "sendBySystem" tinyint NOT NULL DEFAULT 0,
    "isReturned" varchar(10) NOT NULL DEFAULT 'false',
    "itemId" INT NOT NULL DEFAULT '0',
    "enchantLvl" INT NOT NULL DEFAULT '0',
    "elementals" VARCHAR(25),
    PRIMARY KEY ("messageId")
);

CREATE TABLE "npc_respawns" (
    "id" INT NOT NULL,
    "x" INT NOT NULL,
    "y" INT NOT NULL,
    "z" INT NOT NULL,
    "heading" INT NOT NULL,
    "respawnTime" bigint NOT NULL DEFAULT '0',
    "currentHp" double NOT NULL,
    "currentMp" double NOT NULL,
    PRIMARY KEY ("id")
);

CREATE TABLE "olympiad_data" (
    "id" TINYINT NOT NULL DEFAULT 0,
    "current_cycle" MEDIUMINT NOT NULL DEFAULT 1,
    "season_start" bigint NOT NULL DEFAULT 0,
    "weekly_bonuses_given" INT NOT NULL DEFAULT 0,
    PRIMARY KEY ("id")
);

CREATE TABLE "olympiad_fights" (
    "charOneId" INT NOT NULL,
    "charTwoId" INT NOT NULL,
    "charOneClass" tinyint NOT NULL DEFAULT '0',
    "charTwoClass" tinyint NOT NULL DEFAULT '0',
    "winner" tinyint NOT NULL DEFAULT '0',
    "start" bigint NOT NULL DEFAULT '0',
    "time" bigint NOT NULL DEFAULT '0',
    "classed" tinyint NOT NULL DEFAULT 0
);
CREATE INDEX "charOneId" ON "olympiad_fights" ("charOneId");
CREATE INDEX "charTwoId" ON "olympiad_fights" ("charTwoId");

CREATE TABLE "olympiad_nobles" (
    "charId" INT NOT NULL DEFAULT 0,
    "class_id" tinyint NOT NULL DEFAULT 0,
    "olympiad_points" INT NOT NULL DEFAULT 0,
    "competitions_done" smallint NOT NULL DEFAULT 0,
    "competitions_won" smallint NOT NULL DEFAULT 0,
    "competitions_lost" smallint NOT NULL DEFAULT 0,
    "competitions_drawn" smallint NOT NULL DEFAULT 0,
    PRIMARY KEY ("charId")
);

CREATE TABLE "olympiad_nobles_eom" (
    "charId" INT NOT NULL DEFAULT 0,
    "class_id" tinyint NOT NULL DEFAULT 0,
    "olympiad_points" INT NOT NULL DEFAULT 0,
    "competitions_done" smallint NOT NULL DEFAULT 0,
    "competitions_won" smallint NOT NULL DEFAULT 0,
    "competitions_lost" smallint NOT NULL DEFAULT 0,
    "competitions_drawn" smallint NOT NULL DEFAULT 0,
    PRIMARY KEY ("charId")
);

CREATE TABLE "party_matching_history" (
    "id" integer PRIMARY KEY AUTOINCREMENT,
    "title" VARCHAR(21),
    "leader" VARCHAR(35)
);

CREATE TABLE "petition_feedback" (
    "charName" VARCHAR(35) NOT NULL,
    "gmName" VARCHAR(35) NOT NULL,
    "rate" TINYINT NOT NULL DEFAULT 2,
    "message" TEXT NOT NULL,
    "date" bigint NOT NULL DEFAULT '0'
);

CREATE TABLE "pets" (
    "item_obj_id" INT NOT NULL,
    "name" varchar(16),
    "level" smallint NOT NULL,
    "curHp" INT DEFAULT '0',
    "curMp" INT DEFAULT '0',
    "exp" bigint DEFAULT '0',
    "sp" bigint DEFAULT '0',
    "fed" INT DEFAULT '0',
    "ownerId" INT NOT NULL DEFAULT '0',
    "restore" varchar(10) NOT NULL DEFAULT 'false',
    PRIMARY KEY ("item_obj_id")
);

CREATE TABLE "pledge_applicant" (
    "charId" INT NOT NULL,
    "clanId" INT NOT NULL,
    "karma" tinyint NOT NULL,
    "message" varchar(255) NOT NULL,
    PRIMARY KEY ("charId", "clanId")
);

CREATE TABLE "pledge_recruit" (
    "clan_id" INT NOT NULL,
    "karma" tinyint NOT NULL,
    "information" varchar(50) NOT NULL,
    "detailed_information" varchar(255) NOT NULL,
    "application_type" tinyint NOT NULL,
    "recruit_type" tinyint NOT NULL
);

CREATE TABLE "pledge_waiting_list" (
    "char_id" INT NOT NULL,
    "karma" tinyint NOT NULL
);

CREATE TABLE "posts" (
    "post_id" INT NOT NULL DEFAULT '0',
    "post_owner_name" varchar(255) NOT NULL DEFAULT '',
    "post_ownerid" INT NOT NULL DEFAULT '0',
    "post_date" bigint NOT NULL DEFAULT '0',
    "post_topic_id" INT NOT NULL DEFAULT '0',
    "post_forum_id" INT NOT NULL DEFAULT '0',
    "post_txt" TEXT NOT NULL
);
CREATE INDEX "post_forum_id" ON "posts" ("post_forum_id");

CREATE TABLE "punishments" (
    "id" integer PRIMARY KEY AUTOINCREMENT,
    "key" varchar(255) NOT NULL,
    "affect" varchar(255) NOT NULL,
    "type" varchar(255) NOT NULL,
    "expiration" bigint NOT NULL,
    "reason" TEXT NOT NULL,
    "punishedBy" varchar(255) NOT NULL
);

CREATE TABLE "rainbowsprings_attacker_list" (
    "clanId" INT,
    "war_decrees_count" double
);
CREATE INDEX "idx_rainbowsprings_attacker_list_clanId" ON "rainbowsprings_attacker_list" ("clanId");

CREATE TABLE "random_spawn" (
    "groupId" tinyint NOT NULL,
    "npcId" smallint NOT NULL,
    "count" tinyint NOT NULL DEFAULT 1,
    "initialDelay" INT NOT NULL DEFAULT -1,
    "respawnDelay" INT NOT NULL DEFAULT -1,
    "despawnDelay" INT NOT NULL DEFAULT -1,
    "broadcastSpawn" varchar(10) NOT NULL DEFAULT 'false',
    "randomSpawn" varchar(10) NOT NULL DEFAULT 'true',
    PRIMARY KEY ("groupId")
);

CREATE TABLE "random_spawn_loc" (
    "groupId" tinyint NOT NULL,
    "x" mediumint NOT NULL,
    "y" mediumint NOT NULL,
    "z" mediumint NOT NULL,
    "heading" mediumint NOT NULL DEFAULT 0,
    PRIMARY KEY ("groupId", "x", "y", "z", "heading")
);

CREATE TABLE "residence_functions" (
    "id" INT NOT NULL,
    "level" INT NOT NULL,
    "expiration" bigint NOT NULL,
    "residenceId" INT NOT NULL,
    PRIMARY KEY ("id", "level", "residenceId")
);

CREATE TABLE "running_castle_sieges" (
    "castle_id" INT NOT NULL,
    "time_left_ms" BIGINT NOT NULL,
    "first_owner_clan_id" INT NOT NULL,
    "captured" TINYINT NOT NULL,
    "battlefield" TEXT NOT NULL,
    PRIMARY KEY ("castle_id")
);

CREATE TABLE "seven_signs" (
    "charId" INT NOT NULL DEFAULT 0,
    "cabal" varchar(4) NOT NULL DEFAULT '',
    "seal" INT NOT NULL DEFAULT 0,
    "red_stones" INT NOT NULL DEFAULT 0,
    "green_stones" INT NOT NULL DEFAULT 0,
    "blue_stones" INT NOT NULL DEFAULT 0,
    "ancient_adena_amount" decimal(20,0) NOT NULL DEFAULT 0,
    "contribution_score" decimal(20,0) NOT NULL DEFAULT 0,
    PRIMARY KEY ("charId")
);

CREATE TABLE "seven_signs_festival" (
    "festivalId" INT NOT NULL DEFAULT 0,
    "cabal" varchar(4) NOT NULL DEFAULT '',
    "cycle" INT NOT NULL DEFAULT 0,
    "date" bigint NOT NULL DEFAULT 0,
    "score" INT NOT NULL DEFAULT 0,
    "members" varchar(255) NOT NULL DEFAULT '',
    "member_ids" varchar(255) NOT NULL DEFAULT '',
    "claimed_ids" varchar(255) NOT NULL DEFAULT '',
    "elapsed_seconds" INT NOT NULL DEFAULT 0,
    PRIMARY KEY ("festivalId", "cabal", "cycle")
);

CREATE TABLE "seven_signs_status" (
    "id" INT NOT NULL DEFAULT 0,
    "current_cycle" INT NOT NULL DEFAULT 1,
    "festival_cycle" INT NOT NULL DEFAULT 1,
    "active_period" INT NOT NULL DEFAULT 1,
    "date" bigint NOT NULL DEFAULT 0,
    "previous_winner" INT NOT NULL DEFAULT 0,
    "dawn_stone_score" decimal(20,0) NOT NULL DEFAULT 0,
    "dawn_festival_score" INT NOT NULL DEFAULT 0,
    "dusk_stone_score" decimal(20,0) NOT NULL DEFAULT 0,
    "dusk_festival_score" INT NOT NULL DEFAULT 0,
    "avarice_owner" INT NOT NULL DEFAULT 0,
    "gnosis_owner" INT NOT NULL DEFAULT 0,
    "strife_owner" INT NOT NULL DEFAULT 0,
    "avarice_dawn_score" INT NOT NULL DEFAULT 0,
    "gnosis_dawn_score" INT NOT NULL DEFAULT 0,
    "strife_dawn_score" INT NOT NULL DEFAULT 0,
    "avarice_dusk_score" INT NOT NULL DEFAULT 0,
    "gnosis_dusk_score" INT NOT NULL DEFAULT 0,
    "strife_dusk_score" INT NOT NULL DEFAULT 0,
    "accumulated_bonus0" INT NOT NULL DEFAULT 0,
    "accumulated_bonus1" INT NOT NULL DEFAULT 0,
    "accumulated_bonus2" INT NOT NULL DEFAULT 0,
    "accumulated_bonus3" INT NOT NULL DEFAULT 0,
    "accumulated_bonus4" INT NOT NULL DEFAULT 0,
    PRIMARY KEY ("id")
);

CREATE TABLE "siegable_clanhall" (
    "clanHallId" INT NOT NULL DEFAULT 0,
    "name" varchar(45),
    "ownerId" INT,
    "desc" varchar(100),
    "location" varchar(100),
    "nextSiege" bigint,
    "siegeLength" INT,
    "schedule_config" varchar(20),
    PRIMARY KEY ("clanHallId")
);
CREATE INDEX "idx_siegable_clanhall_ownerId" ON "siegable_clanhall" ("ownerId");

CREATE TABLE "siegable_hall_flagwar_attackers" (
    "hall_id" tinyint NOT NULL DEFAULT 0,
    "flag" INT NOT NULL DEFAULT 0,
    "npc" INT NOT NULL DEFAULT 0,
    "clan_id" INT NOT NULL DEFAULT 0,
    PRIMARY KEY ("flag")
);
CREATE INDEX "idx_siegable_hall_flagwar_attackers_clan_id" ON "siegable_hall_flagwar_attackers" ("clan_id");
CREATE INDEX "idx_siegable_hall_flagwar_attackers_hall_id" ON "siegable_hall_flagwar_attackers" ("hall_id");

CREATE TABLE "siegable_hall_flagwar_attackers_members" (
    "hall_id" tinyint NOT NULL DEFAULT 0,
    "clan_id" INT NOT NULL DEFAULT 0,
    "object_id" INT NOT NULL DEFAULT 0
);
CREATE INDEX "idx_siegable_hall_flagwar_attackers_members_clan_id" ON "siegable_hall_flagwar_attackers_members" ("clan_id");
CREATE INDEX "idx_siegable_hall_flagwar_attackers_members_hall_id" ON "siegable_hall_flagwar_attackers_members" ("hall_id");
CREATE INDEX "idx_siegable_hall_flagwar_attackers_members_object_id" ON "siegable_hall_flagwar_attackers_members" ("object_id");

CREATE TABLE "siege_clans" (
    "castle_id" INT NOT NULL DEFAULT 0,
    "clan_id" INT NOT NULL DEFAULT 0,
    "type" INT,
    "castle_owner" INT,
    PRIMARY KEY ("clan_id", "castle_id")
);

CREATE TABLE "topic" (
    "topic_id" INT NOT NULL DEFAULT '0',
    "topic_forum_id" INT NOT NULL DEFAULT '0',
    "topic_name" varchar(255) NOT NULL DEFAULT '',
    "topic_date" bigint NOT NULL DEFAULT '0',
    "topic_ownername" varchar(255) NOT NULL DEFAULT '0',
    "topic_ownerid" INT NOT NULL DEFAULT '0',
    "topic_type" INT NOT NULL DEFAULT '0',
    "topic_reply" INT NOT NULL DEFAULT '0'
);
