//! What the game thread asks the database thread to do. `db::commands` runs these commands.

use super::super::ItemRow;
use super::rows::{
    FreightItemRow, GroundItemRow, HeroRow, ManorProcureRow, ManorProductionRow, OlympiadNobleRow,
    SavedOlympiadSeason,
};
use super::save::{NewCharacter, PlayerSaveData};

/// Game thread → DB thread.
pub enum DbCommand {
    LoadCharacters {
        client_id: u32,
        account: String,
    },
    CreateCharacter {
        client_id: u32,
        data: NewCharacter,
    },
    MarkDelete {
        client_id: u32,
        account: String,
        char_id: i32,
        delete_time: i64,
    },
    RestoreCharacter {
        client_id: u32,
        account: String,
        char_id: i32,
    },
    /// Fire-and-forget hard delete (expired characters).
    DeleteCharacter {
        char_id: i32,
    },
    /// Deletes the row of a pet whose collar was destroyed. Object ids are reused, so a
    /// later item could otherwise get the old pet.
    DeletePetRow {
        collar_object_id: i32,
    },
    /// Moves a pet to a new collar when a hatchling becomes a strider. It keeps its name,
    /// level and experience, and gets full HP, MP and food.
    MovePetRow {
        from_collar_object_id: i32,
        to_collar_object_id: i32,
        cur_hp: f64,
        cur_mp: f64,
        fed: i32,
    },
    /// Asks whether another pet of the same kind (the same collar item) has this
    /// name. Answered by `DbEvent::PetNameChecked`.
    CheckPetName {
        client_id: u32,
        collar_object_id: i32,
        collar_item_id: i32,
        name: String,
    },
    /// Saves a grand boss when it dies and when it respawns, so that a restart does not
    /// change its respawn time.
    StoreGrandBoss {
        boss: crate::model::grand_boss::GrandBoss,
    },
    /// Char count + deletion times for the login server's `ReplyCharacters`.
    CountCharacters {
        account: String,
    },
    /// Replaces all rows of `itemsonground` with these items. Cursed weapons are left out,
    /// because they are stored in their own table.
    StoreGroundItems {
        items: Vec<GroundItemRow>,
    },
    /// Deletes all saved items on the ground, as `ClearDroppedItemTable` and
    /// `EmptyDroppedItemTableAfterLoad` ask for.
    ClearGroundItems,
    /// Deletes the rows of quests that no longer exist, if `AutoDeleteInvalidQuestData` is
    /// on.
    DeleteQuestRows {
        char_id: i32,
        quest_names: Vec<String>,
    },
    /// Starts a quest for clan members who are offline. A member who already has the quest
    /// keeps its state.
    InsertStartedQuestState {
        char_ids: Vec<i32>,
        quest_name: String,
    },
    StorePlayer {
        /// Boxed because it is by far the largest variant. Every other command in the
        /// channel would otherwise take as much memory.
        save: Box<PlayerSaveData>,
    },
    /// Reserves a block of object ids for the game thread, which asks for the next block
    /// when it runs low. The answer is `DbEvent::IdBlock`.
    ReserveIds {
        count: i64,
    },
    /// Saves a friendship in both directions.
    InsertFriendPair {
        a: i32,
        b: i32,
    },
    /// Fire-and-forget friendship delete, both directions (`RequestFriendDel`).
    DeleteFriendPair {
        a: i32,
        b: i32,
    },
    /// Saves a block. It works in one direction only: the other character does not block
    /// back.
    InsertBlock {
        owner: i32,
        target: i32,
    },
    /// Removes a blocked player. A friendship with the same player stays.
    DeleteBlock {
        owner: i32,
        target: i32,
    },
    InsertClan {
        clan_id: i32,
        name: String,
        leader_id: i32,
    },
    /// Saves the clan of a character. The normal save of a character does not include it.
    UpdateCharClan {
        char_id: i32,
        clan_id: i32,
        clan_privs: i32,
    },
    /// Saves the owner of a cursed weapon.
    StoreCursedWeapon {
        item_id: i32,
        char_id: i32,
        karma: i32,
        pk_kills: i32,
        nb_kills: i32,
        end_time: i64,
    },
    /// Saves a raid boss: its HP and MP while it is alive, or its respawn time while it is
    /// dead.
    StoreNpcRespawn {
        npc_id: i32,
        x: i32,
        y: i32,
        z: i32,
        heading: i32,
        respawn_time: i64,
        cur_hp: f64,
        cur_mp: f64,
    },
    /// Saves the notice of a clan.
    SaveClanNotice {
        clan_id: i32,
        enabled: bool,
        notice: String,
    },
    /// Deletes a subclass with its skills, dyes, shortcuts and cooldowns.
    WipeSubclassSlot {
        char_id: i32,
        class_index: i32,
    },
    StoreSubClass {
        char_id: i32,
        class_id: i32,
        class_index: i32,
        level: i32,
        exp: i64,
        sp: i64,
    },
    /// Deletes the saved respawn of a raid boss.
    DeleteNpcRespawn {
        npc_id: i32,
    },
    /// Deletes the saved owner of a cursed weapon.
    RemoveCursedWeapon {
        item_id: i32,
    },
    /// Ends a cursed weapon whose owner is offline. It deletes the weapon and the skills it
    /// gave, and restores the owner's old karma and PK count.
    RestoreOfflineCursedOwner {
        char_id: i32,
        item_id: i32,
        karma: i32,
        pk_kills: i32,
        skill_ids: Vec<i32>,
    },
    /// Deletes an item of a character who is offline, wherever it is stored.
    DeleteItemOfCharacter {
        char_id: i32,
        item_id: i32,
    },
    /// Whether the NPCs show the crest of the owner. A new owner resets it.
    UpdateCastleShowNpcCrest {
        castle_id: i32,
        show: bool,
    },
    /// Makes another member the leader of the clan at once (`//clan_changeleader`).
    UpdateClanLeader {
        clan_id: i32,
        leader_id: i32,
    },
    UpdateClanCastle {
        clan_id: i32,
        castle_id: i32,
    },
    /// Saves the remaining stock of a limited product and the time when it is filled up
    /// again.
    SaveBuyListStock {
        list_id: i32,
        item_id: i32,
        count: i64,
        next_restock_time: i64,
    },
    /// Saves a mercenary that was posted in a castle.
    AddHiredSiegeGuard {
        castle_id: i32,
        npc_id: i32,
        x: i32,
        y: i32,
        z: i32,
        heading: i32,
    },
    /// Removes a posted mercenary, found by its NPC id and exact position.
    RemoveHiredSiegeGuard {
        npc_id: i32,
        x: i32,
        y: i32,
        z: i32,
    },
    /// Removes all siege guards that were hired for this castle.
    ClearHiredSiegeGuards {
        castle_id: i32,
    },
    /// Puts items into the freight of a character who is offline.
    AddFreightItems {
        owner_id: i32,
        items: Vec<FreightItemRow>,
    },
    /// Saves the shop of an offline trader. It is sent when the trader goes offline, after
    /// every sale and at shutdown.
    StoreOfflineTrader {
        char_id: i32,
        /// When the trader went offline.
        time: i64,
        store_type: i32,
        title: String,
        /// `(item, count, price)`. The item is an object id in a sell shop, an item id in a
        /// buy shop, and a recipe id in a manufacture shop.
        items: Vec<(i32, i64, i64)>,
    },
    /// Deletes an offline shop that sold out or whose owner logged in again.
    ClearOfflineTrader {
        char_id: i32,
    },
    /// Replaces all manor rows of one castle.
    StoreManor {
        castle_id: i32,
        production: Vec<ManorProductionRow>,
        procure: Vec<ManorProcureRow>,
    },
    UpdateCastleTreasury {
        castle_id: i32,
        treasury: i64,
    },
    UpdateCastleTaxPercent {
        castle_id: i32,
        tax_percent: i32,
    },
    /// Saves a rented function of a castle.
    SaveCastleFunction {
        castle_id: i32,
        func_type: i32,
        function: crate::model::castle::CastleFunc,
    },
    /// Removes a rented function of a castle.
    RemoveCastleFunction {
        castle_id: i32,
        func_type: i32,
    },
    UpdateCastleSiegeTime {
        castle_id: i32,
        siege_date: i64,
    },
    SaveGlobalVariable {
        var: String,
        value: String,
    },
    DeleteGlobalVariable {
        var: String,
    },
    /// Registers a clan for the siege of a castle.
    SaveSiegeClan {
        castle_id: i32,
        clan_id: i32,
        kind: i32,
    },
    /// Removes a clan from the siege of a castle.
    RemoveSiegeClan {
        castle_id: i32,
        clan_id: i32,
    },
    /// Removes all clans from the siege of a castle.
    ClearSiegeClans {
        castle_id: i32,
    },
    /// Saves the state of a siege that is under way, so that it can continue
    /// after a restart.
    SaveRunningCastleSiege {
        siege: models::entity::running_castle_sieges::Model,
    },
    RemoveRunningCastleSiege {
        castle_id: i32,
    },
    /// Saves a bid for a clan hall.
    SaveClanHallBid {
        hall_id: i32,
        clan_id: i32,
        bid: i64,
        bid_time: i64,
    },
    /// Removes the bid of one clan.
    RemoveClanHallBid {
        hall_id: i32,
        clan_id: i32,
    },
    /// Removes all bids for a clan hall.
    ClearClanHallBids {
        hall_id: i32,
    },
    SaveClanHallAuction {
        auction: models::entity::clanhall_auctions::Model,
    },
    RemoveClanHallAuction {
        hall_id: i32,
    },
    /// Saves the owner of a clan hall.
    SaveClanHall {
        id: i32,
        owner_id: i32,
        paid_until: i64,
        rent_is_paid: bool,
    },
    /// Saves the owner and the next siege of a clan hall that is won in a siege.
    SaveSiegableHall {
        id: i32,
        owner_id: i32,
        next_siege_ms: i64,
    },
    /// A flag-war hall's `saveClan`: insert a
    /// `siegable_hall_flagwar_attackers` row.
    SaveFlagWarClan {
        hall_id: i32,
        flag: i32,
        clan_id: i32,
    },
    /// A flag-war hall's `saveNpc`: the warrior a clan chose.
    SaveFlagWarNpc {
        clan_id: i32,
        npc: i32,
    },
    /// A flag-war hall's `saveMember`: insert a
    /// `siegable_hall_flagwar_attackers_members` row.
    SaveFlagWarMember {
        hall_id: i32,
        clan_id: i32,
        object_id: i32,
    },
    /// A flag-war hall's `clearTables`: both tables lose the hall's rows.
    ClearFlagWar {
        hall_id: i32,
    },
    /// Rainbow Springs' `updateAttacker(clanId, count, false)`: insert a
    /// `rainbowsprings_attacker_list` row.
    SaveRainbowSpringsAttacker {
        clan_id: i32,
        war_decrees: i64,
    },
    /// Rainbow Springs' `updateAttacker(clanId, 0, true)`: delete the clan's
    /// rows.
    RemoveRainbowSpringsAttacker {
        clan_id: i32,
    },
    /// Rainbow Springs' `clearTables`: the whole list goes.
    ClearRainbowSpringsAttackers,
    /// Replaces the attackers of such a clan hall.
    SaveHallSiegeAttackers {
        hall_id: i32,
        clan_ids: Vec<i32>,
    },
    /// Saves the function and drops any other level of it.
    SaveResidenceFunction {
        residence_id: i32,
        func_id: i32,
        level: i32,
        expiration: i64,
    },
    /// Removes a rented function of a clan hall.
    RemoveResidenceFunction {
        residence_id: i32,
        func_id: i32,
    },
    /// Saves the state of the Olympiad and the record of every noble.
    SaveOlympiad {
        season: SavedOlympiadSeason,
        nobles: Vec<OlympiadNobleRow>,
    },
    /// Saves the state of the competition.
    SaveSevenSignsStatus {
        status: models::entity::seven_signs_status::Model,
    },
    /// Saves a player who signs up for the first time.
    InsertSevenSignsPlayer {
        player: models::entity::seven_signs::Model,
    },
    /// Updates the rows of the players. It never adds one, so the row of a deleted
    /// character does not come back.
    SaveSevenSignsPlayers {
        players: Vec<models::entity::seven_signs::Model>,
    },
    /// Saves the records of the festival.
    SaveSevenSignsFestival {
        rows: Vec<models::entity::seven_signs_festival::Model>,
    },
    /// What a Festival of Darkness takes from players or gives them, saved
    /// with the players in one transaction.
    StorePlayersWithFestival {
        saves: Vec<PlayerSaveData>,
        records: Vec<models::entity::seven_signs_festival::Model>,
        status: models::entity::seven_signs_status::Model,
    },
    /// Saves the new heroes. Former heroes keep their row and how often they were a hero.
    SaveHeroes {
        heroes: Vec<HeroRow>,
    },
    /// Deletes the hero items (6611 to 6621 and 6842) of every character without an access
    /// level.
    DeleteHeroItems,
    /// Loads the diary and the matches of a hero. The answer is
    /// `DbEvent::HeroRecordsLoaded`. It is sent after `SaveHeroDiary`, so the new entry is
    /// included.
    LoadHeroRecords {
        char_id: i32,
    },
    /// Saves the words of each hero.
    SaveHeroMessages {
        messages: Vec<(i32, String)>,
    },
    /// Saves the result of a match. `winner` is 1 or 2, or 0 for a draw.
    SaveOlympiadFight {
        char_one_id: i32,
        char_two_id: i32,
        char_one_class: i32,
        char_two_class: i32,
        winner: i32,
        start_ms: i64,
        duration_ms: i64,
        classed: bool,
    },
    /// Marks that a hero has claimed the hero status.
    ClaimHero {
        char_id: i32,
    },
    /// Copies the current nobles into `olympiad_nobles_eom` at the end of a cycle. It must
    /// follow the `SaveOlympiad` of the same cycle.
    SnapshotOlympiadEom,
    /// Adds an entry to a hero's diary.
    SaveHeroDiary {
        char_id: i32,
        time: i64,
        action: i32,
        param: i32,
    },
    /// Saves the level of a clan.
    UpdateClanLevel {
        clan_id: i32,
        level: i32,
    },
    /// Saves a skill of a clan. A higher level replaces the old row.
    SaveClanSkill {
        clan_id: i32,
        skill_id: i32,
        skill_level: i32,
        skill_name: String,
    },
    /// Delete one learned clan skill row (`sub_pledge_id = -2`). Used to purge a
    /// residence skill wrongly stored on the clan by a pre-fix `//give_clan_skills`.
    DeleteClanSkill {
        clan_id: i32,
        skill_id: i32,
    },
    UpdateClanReputation {
        clan_id: i32,
        reputation: i32,
    },
    /// Saves how long the clan has to wait before it can invite again, and when it is
    /// dissolved.
    UpdateClanPenalties {
        clan_id: i32,
        char_penalty_expiry_time: i64,
        dissolving_expiry_time: i64,
    },
    /// Removes a character from its clan and saves until when it cannot join another one. A
    /// former leader also cannot create a clan for a while.
    RemoveClanMember {
        char_id: i32,
        clan_join_expiry: i64,
        clan_create_expiry: i64,
    },
    /// Saves until when the character cannot join a clan.
    UpdateCharClanJoinExpiry {
        char_id: i32,
        expiry: i64,
    },
    /// Saves the rights of a rank.
    SaveClanRankPrivs {
        clan_id: i32,
        rank: i32,
        privs: i32,
    },
    /// Saves the rank of a member.
    UpdateCharPowerGrade {
        char_id: i32,
        power_grade: i32,
    },
    /// Saves who becomes the next leader of the clan.
    UpdateClanNewLeader {
        clan_id: i32,
        new_leader_id: i32,
    },
    /// Saves a new crest.
    InsertCrest {
        id: i32,
        data: Vec<u8>,
        kind: i32,
    },
    DeleteCrest {
        id: i32,
    },
    /// Saves the small crest of a clan.
    UpdateClanCrest {
        clan_id: i32,
        crest_id: i32,
    },
    /// Saves the large crest of a clan.
    UpdateClanCrestLarge {
        clan_id: i32,
        crest_large_id: i32,
    },
    /// Saves the alliance crest of a single clan, for example when it joins an alliance.
    UpdateClanAllyCrestSelf {
        clan_id: i32,
        ally_crest_id: i32,
    },
    /// Saves the alliance crest of every clan in the alliance.
    UpdateAllyCrestForAlliance {
        ally_id: i32,
        ally_crest_id: i32,
    },
    /// Saves the alliance of a clan and its penalty.
    UpdateClanAlly {
        clan_id: i32,
        ally_id: i32,
        ally_name: String,
        penalty_expiry: i64,
        penalty_type: i32,
    },
    /// Saves a new academy, royal guard or knight order.
    InsertSubPledge {
        clan_id: i32,
        pledge_type: i32,
        name: String,
        leader_id: i32,
    },
    /// Saves a new name or captain of such a unit.
    UpdateSubPledge {
        clan_id: i32,
        pledge_type: i32,
        name: String,
        leader_id: i32,
    },
    /// Saves which part of the clan a member belongs to.
    UpdateCharPledgeType {
        char_id: i32,
        pledge_type: i32,
    },
    /// The level at which a character joined the clan academy. It is cleared when the
    /// character graduates or leaves. The normal save of a player does not write it.
    UpdateCharAcademyLevel {
        char_id: i32,
        lvl_joined_academy: i32,
    },
    UpdateCharApprenticeSponsor {
        char_id: i32,
        apprentice: i32,
        sponsor: i32,
    },
    /// Saves a one-sided declaration of war.
    SaveClanWar {
        declarer: i32,
        target: i32,
    },
    /// Deletes one declaration of war. A declaration by the other clan stays.
    DeleteClanWar {
        declarer: i32,
        target: i32,
    },
    /// Deletes a clan and its wars, and removes the clan from all its members, online or
    /// not. The leader may not create a new clan until `leader_expiry`.
    DestroyClan {
        clan_id: i32,
        leader_id: i32,
        leader_expiry: i64,
    },
    /// Saves the clan warehouse. All its rows are deleted and written again.
    StoreClanWarehouse {
        clan_id: i32,
        items: Vec<ItemRow>,
    },
    /// Saves the access level of a character. The normal save of a player does not write
    /// it.
    SetAccessLevel {
        char_id: i32,
        level: i32,
    },
    /// Saves one variable of an account, such as `PRIME_POINTS`.
    StoreAccountVar {
        account_name: String,
        var: String,
        value: String,
    },
    /// Saves one variable of a character who may be offline, such as the Olympiad points a
    /// noble can trade in.
    StoreCharVar {
        char_id: i32,
        var: String,
        value: String,
    },
    StorePremium {
        account_name: String,
        enddate: i64,
    },
    DeletePremium {
        account_name: String,
    },
    /// Replaces all rows with `(player_name, fish_length, rewarded)`.
    SaveFishingChampionship {
        rows: Vec<(String, f64, i32)>,
    },
    /// Saves the new total of a character's points for one boss.
    StoreRaidPoints {
        char_id: i32,
        boss_id: i32,
        points: i32,
    },
    ClearRaidPoints,
    /// Puts items into the warehouse of a character who is offline, for example the
    /// attachments of an expired mail.
    StoreOfflineWarehouseItems {
        owner_id: i32,
        items: Vec<ItemRow>,
    },
    StoreLottery {
        idnr: i32,
        enddate: i64,
        prize: i64,
    },
    /// Saves the result of a lottery round: the winning numbers, the prizes and what is
    /// left for the next round.
    FinishLottery {
        idnr: i32,
        prize: i64,
        newprize: i64,
        number1: i32,
        number2: i32,
        prize1: i64,
        prize2: i64,
        prize3: i64,
    },
    /// Raises the prize of the current round after a ticket was sold.
    IncreaseLotteryPrize {
        idnr: i32,
        prize: i64,
    },
    /// Reads all waiting mails from `custom_mail`. An operator or a web shop writes them
    /// there, and the server delivers and deletes them.
    LoadCustomMail,
    /// Deletes a delivered mail. The date and the receiver together are the key of the
    /// table.
    DeleteCustomMail {
        date: String,
        receiver: i32,
    },
    LoadLotteryTickets {
        round: i32,
    },
    SaveMdtHistory {
        race_id: i32,
        first: i32,
        second: i32,
        odd_rate: f64,
    },
    SaveMdtBet {
        lane: i32,
        bet: i64,
    },
    ClearMdtBets,
    StorePunishment {
        id: i32,
        key: String,
        affect: String,
        ptype: String,
        expiration: i64,
        reason: String,
        punished_by: String,
    },
    DeletePunishment {
        id: i32,
    },
    /// Bans an address on both servers, for example when it does not log in in time.
    /// `expires_at` is in Unix milliseconds, 0 for a permanent ban.
    BanIp {
        ip: String,
        expires_at: i64,
        reason: String,
    },
    /// Saves a player's feedback on a petition. `rate` goes from 0 to 4.
    StorePetitionFeedback {
        char_name: String,
        gm_name: String,
        rate: i32,
        message: String,
        date: i64,
    },
    /// Puts an item won in an auction into the warehouse of a winner who is offline.
    StoreOfflineWarehouseItem {
        owner_id: i32,
        object_id: i32,
        item_id: i32,
        count: i64,
        enchant: i32,
    },
    /// Saves a favorite of the community board. The game thread chooses `fav_id`.
    StoreFavorite {
        fav_id: i32,
        player_id: i32,
        title: String,
        bypass: String,
        add_date: String,
    },
    DeleteFavorite {
        player_id: i32,
        fav_id: i32,
    },
    /// Remembers that `char_id` recommended `target_id` today.
    AddRecommend {
        char_id: i32,
        target_id: i32,
    },
    /// Forgets whom the character recommended, because a new day has begun.
    ClearRecommends {
        char_id: i32,
    },
    /// Marks a character as playing or not. The dashboard counts these marks.
    SetCharacterOnline {
        char_id: i32,
        is_online: bool,
    },
    /// Removes the marks that a crash has left behind.
    MarkAllCharactersOffline,
    RenameCharacter {
        char_id: i32,
        name: String,
    },
    /// Repairs a broken character who is offline (`//repair`): it moves to a safe place,
    /// loses its shortcuts and has all its items put back into the inventory.
    RepairCharacter {
        char_name: String,
    },
    Shutdown,
}
