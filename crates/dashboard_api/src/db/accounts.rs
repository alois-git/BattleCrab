//! What players can change: `accounts.login`, `accounts.password`, `accounts.email` and
//! `accounts.is_verified` (DASHBOARD.md §5.5).
//!
//! Never write `accessLevel` here, because a player could then become a game master. Only
//! `admin::set_access_level` does that, to ban and unban. The addresses and `lastServer`
//! belong to the login server.
//!
//! # Master accounts and game accounts
//!
//! The table holds two kinds of accounts:
//!
//! - A master account has no `login` (NULL). It is the user of the dashboard, known by its
//!   `email`, and `is_verified` is 0 or 1. It can never log in to the game.
//! - A game account has the `login` that is typed into the game client. Its `email` is that
//!   of its master account, which links the two, and its `is_verified` is NULL.

use models::entity::accounts::{ActiveModel, Column, Entity, Model};
use models::sea_orm::ActiveValue::Set;
use models::sea_orm::sea_query::{Expr, ExprTrait, Func};
use models::sea_orm::{
    ColumnTrait, ConnectionTrait, DatabaseBackend, DatabaseConnection, DbErr, EntityTrait,
    PaginatorTrait, QueryFilter, QueryOrder, SqlErr, Statement, TransactionTrait,
};

use crate::error::{ApiError, ApiResult};

#[derive(Debug, Clone)]
pub struct Account {
    /// `None` for a master account, see the top of the file.
    pub login: Option<String>,
    pub password: String,
    pub email: Option<String>,
    pub is_verified: Option<i64>,
    pub access_level: i32,
}

impl Account {
    /// The subject a session cookie or one-time token is issued for. A master
    /// account has no login, so its address is the only stable handle it has.
    pub fn subject(&self) -> &str {
        self.email.as_deref().unwrap_or_default()
    }

    pub fn is_master(&self) -> bool {
        self.login.is_none()
    }

    pub fn is_verified(&self) -> bool {
        self.is_verified.unwrap_or(0) != 0
    }
}

fn to_account(model: Model) -> Account {
    Account {
        login: model.login,
        password: model.password.unwrap_or_default(),
        email: model.email,
        is_verified: model.is_verified.map(i64::from),
        access_level: model.access_level,
    }
}

/// Compares the address without regard to case, because old rows and rows from the game
/// server may contain capitals. It uses `lower()`, because PostgreSQL does not have
/// `COLLATE NOCASE`.
pub(crate) fn email_eq(email: &str) -> Expr {
    Expr::expr(Func::lower(Expr::col(Column::Email))).eq(email.to_lowercase())
}

/// Logins are matched case-insensitively and stored lowercase, matching
/// `loginserver::dao` (`AccountInfo` lowercases, and the game keys its authed
/// clients on the lowercase form).
pub fn normalize_login(login: &str) -> String {
    login.trim().to_lowercase()
}

/// Addresses are stored lowercased and compared case-insensitively. The local
/// part is technically case-sensitive per RFC 5321, but no mail provider in
/// practice treats it that way, and users do not recall how they capitalised it.
pub fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

/// Looks up a game account by login name. Cannot return a master account:
/// `login = ?` never matches a NULL login.
pub async fn find_by_login(db: &DatabaseConnection, login: &str) -> ApiResult<Option<Account>> {
    Ok(Entity::find()
        .filter(Column::Login.eq(normalize_login(login)))
        .one(db)
        .await?
        .map(to_account))
}

/// Finds the master account of an address, for the login. Game accounts have the same
/// address, so `login IS NULL` keeps them out.
pub async fn find_master_by_email(
    db: &DatabaseConnection,
    email: &str,
) -> ApiResult<Option<Account>> {
    Ok(Entity::find()
        .filter(Column::Login.is_null())
        .filter(email_eq(&normalize_email(email)))
        .one(db)
        .await?
        .map(to_account))
}

/// Creates an unverified master account. The unique index `accounts_master_email` prevents
/// two accounts for one address, even when two registrations arrive at once.
pub async fn create_master(
    db: &DatabaseConnection,
    email: &str,
    password_hash: &str,
) -> ApiResult<Account> {
    let email = normalize_email(email);
    let now_millis = crate::auth::now_unix() * 1000;

    let result = Entity::insert(ActiveModel {
        login: Set(None),
        password: Set(Some(password_hash.to_string())),
        email: Set(Some(email.clone())),
        is_verified: Set(Some(0)),
        lastactive: Set(now_millis),
        access_level: Set(0),
        last_ip: Set(None),
        ..Default::default()
    })
    .exec(db)
    .await;

    match result {
        Ok(_) => Ok(Account {
            login: None,
            password: password_hash.to_string(),
            email: Some(email),
            is_verified: Some(0),
            access_level: 0,
        }),
        Err(e) if is_unique_violation(&e) => Err(ApiError::EmailTaken),
        Err(e) => Err(e.into()),
    }
}

/// Creates a game account for a master account. `is_verified` stays NULL, which marks it as
/// a game account. The other columns are the same as when the login server creates an
/// account.
///
/// A master account can have `max_per_master` of them. Counting and inserting happen in one
/// transaction, so two requests at once cannot exceed the limit.
pub async fn create_game_account(
    db: &DatabaseConnection,
    master_email: &str,
    login: &str,
    password_hash: &str,
    max_per_master: usize,
) -> ApiResult<()> {
    let login = normalize_login(login);
    let email = normalize_email(master_email);
    let now_millis = crate::auth::now_unix() * 1000;
    match db.get_database_backend() {
        DatabaseBackend::Postgres => {
            create_game_account_postgres(
                db,
                login,
                email,
                password_hash,
                now_millis,
                max_per_master,
            )
            .await
        }
        _ => {
            create_game_account_sqlite(db, login, email, password_hash, now_millis, max_per_master)
                .await
        }
    }
}

/// PostgreSQL: a transaction-scoped advisory lock on the address serialises
/// creates for one master, without blocking anyone else's.
async fn create_game_account_postgres(
    db: &DatabaseConnection,
    login: String,
    email: String,
    password_hash: &str,
    now_millis: i64,
    max_per_master: usize,
) -> ApiResult<()> {
    let txn = db.begin().await?;
    txn.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT pg_advisory_xact_lock(hashtext($1))",
        [email.clone().into()],
    ))
    .await?;

    let existing = Entity::find()
        .filter(Column::Login.is_not_null())
        .filter(email_eq(&email))
        .count(&txn)
        .await?;
    if existing as usize >= max_per_master {
        return Err(ApiError::TooManyGameAccounts(max_per_master));
    }

    let row = ActiveModel {
        login: Set(Some(login)),
        password: Set(Some(password_hash.to_string())),
        email: Set(Some(email)),
        is_verified: Set(None),
        lastactive: Set(now_millis),
        access_level: Set(0),
        last_ip: Set(None),
        ..Default::default()
    };
    match Entity::insert(row).exec_without_returning(&txn).await {
        Ok(_) => {}
        // The login exists already, perhaps as the account of someone else. Logins are
        // unique for the whole server.
        Err(e) if is_unique_violation(&e) => return Err(ApiError::LoginTaken),
        Err(e) => return Err(e.into()),
    }
    txn.commit().await?;
    Ok(())
}

/// SQLite: `BEGIN IMMEDIATE` takes the write lock up front.
async fn create_game_account_sqlite(
    db: &DatabaseConnection,
    login: String,
    email: String,
    password_hash: &str,
    now_millis: i64,
    max_per_master: usize,
) -> ApiResult<()> {
    // `BEGIN IMMEDIATE` takes the write lock before counting. SeaORM's `begin()` takes it
    // later, and the second of two requests would fail with a "busy" error instead of "too
    // many game accounts".
    let pool = db.get_sqlite_connection_pool();
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;

    let (existing,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM accounts WHERE login IS NOT NULL AND email = ? COLLATE NOCASE",
    )
    .bind(&email)
    .fetch_one(&mut *tx)
    .await?;

    if existing as usize >= max_per_master {
        return Err(ApiError::TooManyGameAccounts(max_per_master));
    }

    let result = sqlx::query(
        "INSERT INTO accounts (login, password, email, is_verified, lastactive, accessLevel, lastIP) \
         VALUES (?, ?, ?, NULL, ?, 0, NULL)",
    )
    .bind(&login)
    .bind(password_hash)
    .bind(&email)
    .bind(now_millis)
    .execute(&mut *tx)
    .await;

    match result {
        Ok(_) => {}
        // The login exists already, perhaps as the account of someone else. Logins are
        // unique for the whole server.
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            return Err(ApiError::LoginTaken);
        }
        Err(e) => return Err(e.into()),
    }

    tx.commit().await?;
    Ok(())
}

/// Every game account belonging to a master address.
pub async fn game_accounts_for_master(
    db: &DatabaseConnection,
    email: &str,
) -> ApiResult<Vec<String>> {
    Ok(Entity::find()
        .filter(Column::Login.is_not_null())
        .filter(email_eq(&normalize_email(email)))
        .order_by_asc(Column::Login)
        .all(db)
        .await?
        .into_iter()
        .filter_map(|row| row.login)
        .collect())
}

pub async fn set_master_password(
    db: &DatabaseConnection,
    email: &str,
    password_hash: &str,
) -> ApiResult<()> {
    Entity::update_many()
        .col_expr(Column::Password, password_hash.into())
        .filter(Column::Login.is_null())
        .filter(email_eq(&normalize_email(email)))
        .exec(db)
        .await?;
    Ok(())
}

/// Changes the password of a game account. The caller must first check that the account
/// belongs to the player.
pub async fn set_game_account_password(
    db: &DatabaseConnection,
    login: &str,
    password_hash: &str,
) -> ApiResult<()> {
    Entity::update_many()
        .col_expr(Column::Password, password_hash.into())
        .filter(Column::Login.eq(normalize_login(login)))
        .exec(db)
        .await?;
    Ok(())
}

// A master account's address cannot be changed. It is the login and the only link to its
// game accounts, so all of those would have to change with it.

/// Marks the address as confirmed. Only the link in the mail does this. The address itself
/// is saved at the registration, so only `is_verified` says whether it is confirmed.
pub async fn mark_verified(db: &DatabaseConnection, email: &str) -> ApiResult<()> {
    Entity::update_many()
        .col_expr(Column::IsVerified, 1.into())
        .filter(Column::Login.is_null())
        .filter(email_eq(&normalize_email(email)))
        .exec(db)
        .await?;
    Ok(())
}

/// Whether the address or login exists already. Any other error is a real problem with the
/// database.
fn is_unique_violation(e: &DbErr) -> bool {
    matches!(e.sql_err(), Some(SqlErr::UniqueConstraintViolation(_)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logins_normalize_to_lowercase_and_trim() {
        assert_eq!(normalize_login("  Alice  "), "alice");
        assert_eq!(normalize_login("BOB"), "bob");
    }

    #[test]
    fn emails_normalize_to_lowercase_and_trim() {
        assert_eq!(normalize_email(" Alice@Example.COM "), "alice@example.com");
    }

    #[test]
    fn a_master_account_is_identified_by_its_address() {
        let master = Account {
            login: None,
            password: "h".into(),
            email: Some("a@b.c".into()),
            is_verified: Some(1),
            access_level: 0,
        };
        assert!(master.is_master());
        assert!(master.is_verified());
        assert_eq!(master.subject(), "a@b.c");
    }

    #[test]
    fn a_game_account_is_never_a_dashboard_identity() {
        let game = Account {
            login: Some("alice".into()),
            password: "h".into(),
            email: Some("a@b.c".into()),
            is_verified: None,
            access_level: 0,
        };
        assert!(!game.is_master());
        // NULL is_verified means "sub-account", not "verified".
        assert!(!game.is_verified());
    }
}
