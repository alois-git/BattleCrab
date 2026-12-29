//! Database migrations: the only definition of the tables.
//!
//! `l2r-migrate up` (this crate's program) runs them, see docs/DATABASE.md. The base
//! version creates everything that a new server needs. Later changes come after it as
//! migrations of their own.

pub use sea_orm_migration::prelude::*;

mod m20261230_000001_base;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(m20261230_000001_base::Migration)]
    }
}
