//! Rows as they come from the database, one type for each table.

/// An item on the ground. A `drop_time_ms` of -1 means that it never disappears.
#[derive(Debug, Clone, Copy)]
pub struct GroundItemRow {
    pub object_id: i32,
    pub item_id: i32,
    pub count: i64,
    pub enchant_level: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub drop_time_ms: i64,
    pub equipable: bool,
}

/// A servitor that was out when its owner logged off. At the next login, the skill that
/// summoned it is applied again, and the servitor gets back its HP, MP and remaining time.
#[derive(Debug, Clone)]
pub struct SummonRow {
    /// The skill that summons the servitor. The player's current level of the skill is
    /// used, so the servitor can come back stronger.
    pub summon_skill_id: i32,
    pub cur_hp: i32,
    pub cur_mp: i32,
    /// How many seconds the servitor has left. It does not get its full time back by
    /// logging in again.
    pub remaining_secs: i32,
    /// The servitor's own buffs. Their time does not run while the owner is offline.
    pub buffs: Vec<SkillBuffRow>,
}

/// The saved state of a pet. It belongs to one collar, so two collars of the same kind hold
/// two different pets.
#[derive(Debug, Clone)]
pub struct PetRow {
    pub collar_object_id: i32,
    /// Empty when the owner has not named the pet.
    pub name: String,
    pub level: i32,
    pub cur_hp: f64,
    pub cur_mp: f64,
    pub exp: i64,
    pub sp: i64,
    pub fed: i32,
    /// Whether the pet was out at logout. It then comes back at the next login.
    pub restore: bool,
}

/// A skill on cooldown. `systime_ms` is the time when the cooldown ends, so it also runs
/// while the character is offline.
#[derive(Debug, Clone, Copy)]
pub struct SkillReuseRow {
    /// The reuse group of the skill, or the skill id if it has no group.
    pub reuse_key: i32,
    pub skill_level: i32,
    /// Full reuse duration ms (`reuse_delay` column / `SkillReuse::total_ms`).
    pub reuse_delay: i32,
    /// Absolute wall-clock instant the cooldown ends (`systime` column, ms).
    pub systime_ms: i64,
}

/// A saved buff. It holds the remaining time, not an end time, so a buff does not run out
/// while the character is offline.
#[derive(Debug, Clone, Copy)]
pub struct SkillBuffRow {
    pub skill_id: i32,
    pub skill_level: i32,
    pub remaining_time_secs: i32,
}

/// An item sent to the freight of a character who is offline.
#[derive(Debug, Clone)]
pub struct FreightItemRow {
    pub object_id: i32,
    pub item_id: i32,
    pub count: i64,
    pub enchant_level: i32,
    /// Where the package can be collected.
    pub location: i32,
}

/// A seed that a manor sells.
#[derive(Debug, Clone)]
pub struct ManorProductionRow {
    pub castle_id: i32,
    pub seed_id: i32,
    pub amount: i64,
    pub start_amount: i64,
    pub price: i64,
    pub next_period: bool,
}

/// A crop that a manor buys back.
#[derive(Debug, Clone)]
pub struct ManorProcureRow {
    pub castle_id: i32,
    pub crop_id: i32,
    pub amount: i64,
    pub start_amount: i64,
    pub price: i64,
    pub reward_type: i32,
    pub next_period: bool,
}

/// A clan that takes part in a siege.
#[derive(Debug, Clone)]
pub struct SiegeClanRow {
    pub castle_id: i32,
    pub clan_id: i32,
    pub kind: i32,
}

/// The owner of a clan hall.
#[derive(Debug, Clone)]
pub struct ClanHallRow {
    pub id: i32,
    pub owner_id: i32,
    pub paid_until: i64,
    pub rent_is_paid: bool,
}

/// The bid of a clan for a clan hall.
#[derive(Debug, Clone)]
pub struct ClanHallBidRow {
    pub hall_id: i32,
    pub clan_id: i32,
    pub bid: i64,
    pub bid_time: i64,
}

/// A rented function of a clan hall.
#[derive(Debug, Clone)]
pub struct ResidenceFunctionRow {
    pub residence_id: i32,
    pub func_id: i32,
    pub level: i32,
    pub expiration: i64,
}

/// The `olympiad_data` row: the Olympiad season that is running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavedOlympiadSeason {
    pub cycle: i32,
    /// 0 when the server has not saved a start yet.
    pub start_ms: i64,
    pub weekly_bonuses_given: i32,
}

/// The Olympiad record of a noble.
#[derive(Debug, Clone)]
pub struct OlympiadNobleRow {
    pub char_id: i32,
    /// The character's name, joined from `characters` on load; not saved.
    pub name: String,
    pub class_id: i32,
    pub points: i32,
    pub comp_done: i32,
    pub comp_won: i32,
    pub comp_lost: i32,
    pub comp_drawn: i32,
}

/// A mail that was written into the `custom_mail` table from outside the game.
#[derive(Debug, Clone)]
pub struct CustomMailRow {
    /// The timestamp column, half of the composite key. Kept as the string the
    /// DB returns so the delete matches byte-for-byte.
    pub date: String,
    pub receiver: i32,
    pub subject: String,
    pub message: String,
    /// `itemId count enchant;itemId count;itemId…`, see `parse_item_list`.
    pub items: String,
}

/// A noble at the end of the last cycle. The leaderboard shows these rows if
/// `AltOlyShowMonthlyWinners` is on.
#[derive(Debug, Clone)]
pub struct OlympiadEomRow {
    pub class_id: i32,
    pub name: String,
    pub points: i32,
    pub comp_done: i32,
    pub comp_won: i32,
}

/// A character who is or was a hero.
#[derive(Debug, Clone)]
pub struct HeroRow {
    pub char_id: i32,
    pub class_id: i32,
    /// How many times this character has been a hero.
    pub count: i32,
    /// The name and the clan of the hero, for `ExHeroList`. The table does not have them.
    pub name: String,
    pub clan_id: i32,
    /// The words of the hero, shown above the diary.
    pub message: String,
    /// Whether the character has claimed the status at the Monument of Heroes. Only then do
    /// they count as a hero.
    pub claimed: bool,
    /// A hero of the current season.
    pub played: bool,
}

/// The owner of a cursed weapon.
#[derive(Debug, Clone)]
pub struct CursedWeaponRow {
    pub item_id: i32,
    pub char_id: i32,
    pub player_karma: i32,
    pub player_pk_kills: i32,
    pub nb_kills: i32,
    pub end_time: i64,
}
