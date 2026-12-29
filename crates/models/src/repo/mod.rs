//! Queries that more than one program uses, or that hold a rule worth a name, such as "a
//! temporary ban hides the access level". Simple reads and writes of one table use the
//! entity directly.
//!
//! Every function accepts any `C: ConnectionTrait`, so it also works inside a transaction.

pub mod account_data;
pub mod accounts;
pub mod gameservers;
pub mod ip_bans;
