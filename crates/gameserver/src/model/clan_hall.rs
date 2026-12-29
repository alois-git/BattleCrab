//! Clan halls: what is known about each hall, who owns it, its auction and the
//! functions its owner pays for.

/// How a clan comes to own the hall.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ClanHallType {
    Auctionable,
    Siegeable,
}

/// One clan's bid on a hall. The adena is already out of its warehouse.
#[derive(Debug, Clone, Copy)]
pub struct ClanHallBid {
    pub amount: i64,
    /// Milliseconds since 1970.
    pub bid_time: i64,
}

/// The clan that sells its own hall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClanHallSeller {
    pub clan_id: i32,
    pub min_bid: i64,
}

/// A running auction. A hall that has an owner and is not for sale has none.
#[derive(Debug, Clone, Copy)]
pub struct ClanHallAuction {
    /// Milliseconds since 1970.
    pub end_ms: i64,
    pub seller: Option<ClanHallSeller>,
    /// The tick of the timer that closes the auction. An older timer does nothing.
    pub close_tick: u64,
}

/// A sale the seller has filled in but not confirmed yet.
#[derive(Debug, Clone, Copy)]
pub struct ClanHallSaleOffer {
    pub days: i64,
    pub min_bid: i64,
}

/// What an owner can rent for its hall. The number is the one in `ClanHallDeco.xml`
/// and in the `residence_functions` table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HallFunction {
    HpRecovery = 1,
    MpRecovery = 2,
    ExpRecovery = 4,
    Teleport = 5,
    Curtains = 7,
    SupportMagic = 9,
    Fixtures = 11,
    ItemCreation = 12,
}

/// A conquerable hall offers its functions at a higher level than an auctioned
/// hall. For example its "stage 5" support magic is level 15 in the price table.
const CONQUERABLE_HALL_LEVEL_OFFSET: i32 = 10;

impl HallFunction {
    pub const ALL: [Self; 8] = [
        Self::HpRecovery,
        Self::MpRecovery,
        Self::ExpRecovery,
        Self::Teleport,
        Self::Curtains,
        Self::SupportMagic,
        Self::Fixtures,
        Self::ItemCreation,
    ];

    pub fn id(self) -> i32 {
        self as i32
    }

    pub fn from_id(id: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.id() == id)
    }

    /// The highest level an auctioned hall can have.
    fn highest_auctioned_hall_level(self) -> i32 {
        if self == Self::HpRecovery { 20 } else { 10 }
    }

    /// The level the players see: "stage 5" for support magic of level 5 or 15.
    pub fn stage(self, level: i32) -> i32 {
        if level > self.highest_auctioned_hall_level() {
            level - CONQUERABLE_HALL_LEVEL_OFFSET
        } else {
            level
        }
    }

    /// How much a recovery function adds, in percent. 0 for the other functions.
    pub fn percent(self, level: i32) -> i32 {
        let percent_per_stage = match self {
            Self::HpRecovery => 20,
            Self::MpRecovery | Self::ExpRecovery => 5,
            _ => 0,
        };
        self.stage(level) * percent_per_stage
    }

    /// The levels the hall's manager offers.
    pub fn offered_levels(self, hall: &ClanHall) -> &'static [i32] {
        let is_conquerable = hall.hall_type == ClanHallType::Siegeable;
        match (self, is_conquerable, hall.grade) {
            (Self::HpRecovery, false, 1) => &[2, 5, 8],
            (Self::HpRecovery, false, 2) => &[4, 7, 10, 13],
            (Self::HpRecovery, false, 3) => &[4, 6, 9, 12, 15],
            (Self::HpRecovery, true, 2) => &[25],
            (Self::HpRecovery, true, 3) => &[25, 30],
            (Self::MpRecovery, false, 1) => &[1, 3, 5],
            (Self::MpRecovery, false, 2) => &[1, 3, 6],
            (Self::MpRecovery, false, 3) => &[1, 3, 6, 8],
            (Self::MpRecovery, true, 2) => &[18],
            (Self::MpRecovery, true, 3) => &[18, 20],
            (Self::ExpRecovery, false, 1) => &[1, 3, 6],
            (Self::ExpRecovery, false, 2) => &[1, 3, 5, 8],
            (Self::ExpRecovery, false, 3) => &[3, 5, 7, 10],
            (Self::ExpRecovery, true, 2) => &[19],
            (Self::ExpRecovery, true, 3) => &[19, 20],
            (Self::SupportMagic, false, 1) => &[1, 2, 4],
            (Self::SupportMagic, false, 2) => &[3, 4, 5],
            (Self::SupportMagic, false, 3) => &[3, 5, 7, 8],
            (Self::SupportMagic, true, 2) => &[15],
            (Self::SupportMagic, true, 3) => &[15, 18],
            (Self::Teleport, false, _) => &[1, 2],
            (Self::Teleport, true, _) => &[11, 12],
            (Self::ItemCreation, false, _) => &[1, 2, 3],
            (Self::ItemCreation, true, _) => &[11, 12, 13],
            (Self::Curtains | Self::Fixtures, false, _) => &[1, 2],
            _ => &[],
        }
    }
}

/// A function the owner is paying for.
#[derive(Debug, Clone, Copy)]
pub struct ActiveFunction {
    pub level: i32,
    /// When the next fee is due, in milliseconds since 1970.
    pub expiration: i64,
    /// The tick of the timer that takes the next fee. An older timer does nothing.
    pub fee_tick: u64,
}

/// A clan hall and its owner.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ClanHall {
    pub id: i32,
    pub name: String,
    pub town: String,
    pub description: String,
    /// The number the auctioneer shows as the size of the hall.
    pub size: i32,
    /// 1 to 3. Decides which function levels the manager offers.
    pub grade: i32,
    pub hall_type: ClanHallType,
    pub min_bid: i64,
    /// The weekly rent. It is also the deposit for selling the hall.
    pub lease: i64,
    /// The manager and the doormen.
    pub npcs: Vec<i32>,
    pub doors: Vec<i32>,
    /// Where the owner's members come back to life.
    pub owner_restart: (i32, i32, i32),
    /// Where everybody else is sent.
    pub banish: (i32, i32, i32),
    /// The `type="challenger"` restart points of a flag-war hall, one per
    /// challenger flag (CT_0 `SiegableHallZone.getChallengerSpawns`).
    pub challenger_restarts: Vec<(i32, i32, i32)>,

    /// 0 when the hall is free.
    pub owner_id: i32,
    /// When the next rent is due, in milliseconds since 1970.
    pub paid_until: i64,
    /// `false` during the one day an owner gets to find a missing rent.
    pub rent_is_paid: bool,
    /// The tick of the timer that takes the next rent. An older timer does nothing.
    pub rent_tick: u64,
}

impl ClanHall {
    pub fn unowned(id: i32, name: &str, hall_type: ClanHallType) -> Self {
        Self {
            id,
            name: name.to_string(),
            town: String::new(),
            description: String::new(),
            size: 0,
            grade: 0,
            hall_type,
            min_bid: 0,
            lease: 0,
            npcs: Vec::new(),
            doors: Vec::new(),
            owner_restart: (0, 0, 0),
            banish: (0, 0, 0),
            challenger_restarts: Vec::new(),
            owner_id: 0,
            paid_until: 0,
            rent_is_paid: true,
            rent_tick: 0,
        }
    }

    pub fn is_auctionable(&self) -> bool {
        self.hall_type == ClanHallType::Auctionable
    }
}
