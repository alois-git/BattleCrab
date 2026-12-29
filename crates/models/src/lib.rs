//! The database tables shared by the login server, the game server and the dashboard.
//!
//! - [`entity`] has one module per table, generated from a migrated database (see
//!   docs/DATABASE.md) and adjusted by `tools/normalize_entities.py`. Column names are the
//!   ones in the database (`charId`, `accessLevel`, …).
//! - [`repo`] has the queries that more than one program uses. They accept any `C:
//!   ConnectionTrait`, so they also work inside a transaction.
//!
//! Game types such as `Player` are not known here. Loading and storing them belongs to the
//! game server.

pub mod entity;
pub mod repo;
pub mod value;

/// Re-exported so consumers get one SeaORM version without depending on it
/// directly (`use models::sea_orm::EntityTrait;`).
pub use sea_orm;

pub mod prelude {
    //! The imports a typical call site needs.
    pub use crate::entity::prelude::*;
    pub use crate::value::LooseF64;
    pub use sea_orm::{
        ActiveModelTrait, ActiveValue::Set, ColumnTrait, ConnectionTrait, DbErr, EntityTrait,
        ModelTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, TransactionTrait,
    };
}
