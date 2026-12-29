//! The nine castles, with their owner's settings and treasury. The owning clan is stored on
//! the clan itself ([`crate::model::clan::Clan::castle_id`]). The treasury is handled in
//! [`crate::game_loop::siege::treasury`].

#[derive(Debug, Clone)]
pub struct Castle {
    /// 1 to 9.
    pub id: i32,
    pub name: String,
    /// Whether NPCs in the castle's tax zone show the crest of the owner.
    pub show_npc_crest: bool,
    /// Set when the castle is captured for the first time in a siege, and cleared when the
    /// siege ends. From then on, attacking clans can also fight each other. It is not
    /// saved.
    pub first_mid_victory: bool,
    /// `castle.siegeDate`: when the next siege starts, in milliseconds since 1970
    /// UTC. 0 when there is no date. While a siege runs, this is its start.
    pub siege_date: i64,
    /// The adena in the treasury. Change it only through
    /// [`crate::game_loop::siege::treasury::add_to_treasury_no_tax`], which also saves it.
    pub treasury: i64,
    /// `castle.taxPercent`: what the owner takes off purchases, set at the
    /// chamberlain and applied at midnight.
    pub tax_percent: i32,
}

/// The functions that the owner of a castle can rent.
pub const FUNC_TELEPORT: i32 = 1;
pub const FUNC_RESTORE_HP: i32 = 2;
pub const FUNC_RESTORE_MP: i32 = 3;
pub const FUNC_RESTORE_EXP: i32 = 4;
pub const FUNC_SUPPORT: i32 = 5;

/// A rented function: its level, its price for one period, the length of the period and the
/// time of the next payment.
#[derive(Debug, Clone, Copy)]
pub struct CastleFunc {
    pub level: i32,
    pub lease: i64,
    /// The rental period in milliseconds.
    pub rate_ms: i64,
    /// When the next payment is due, in Unix milliseconds.
    pub end_time: i64,
}
