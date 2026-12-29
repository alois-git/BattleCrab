//! All queries of the `/admin` API.
//!
//! Admins see more than players, such as `accessLevel`, `lastactive`, `created_time` and
//! `lastIP`, but they can change very little:
//!
//! - `accounts.accessLevel`, only to 0 or less, to ban and unban. `set_access_level`
//!   refuses a positive level, so even a stolen admin session cannot make a game master.
//!   [`create_gm_game_account`] gives a new account the admin's own level, never more.
//! - `accounts.is_verified` and `accounts.password`, with the functions of
//!   [`super::accounts`].
//!
//! `characters` is never written (DASHBOARD.md §3.2), because the game server keeps
//! characters in memory and would overwrite the change.

use models::entity::accounts::{ActiveModel, Column, Entity};
use models::sea_orm::ActiveValue::Set;
use models::sea_orm::{
    ColumnTrait, ConnectionTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryResult, SqlErr,
};

use super::portable;
use crate::error::{ApiError, ApiResult};

// The list queries are raw SQL, because their subqueries and sorting are hard to express
// with the query builder. They must work on SQLite and PostgreSQL ([`portable`]). Text is
// compared with `lower(x)`, because `LIKE` ignores case on SQLite only.

/// One master account row in the admin list, with ownership counts.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MasterSummary {
    pub email: String,
    pub is_verified: bool,
    pub access_level: i32,
    /// `CURRENT_TIMESTAMP` text, as SQLite stored it.
    pub created_time: String,
    /// Millis since epoch; 0 when the account never logged in anywhere.
    pub last_active: i64,
    pub game_accounts: i64,
    pub characters: i64,
}

/// A game account as an admin sees it. Players must never get `accessLevel` and `lastIP`.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAccountInfo {
    pub login: String,
    /// The owning master's address; `None` for a row the login server
    /// auto-created that no master has claimed.
    pub email: Option<String>,
    pub access_level: i32,
    pub last_active: i64,
    pub last_ip: Option<String>,
    pub characters: i64,
}

/// Turns the search text into a `LIKE` pattern that matches it literally. Without this, a
/// search for `%` would match every row.
fn like_contains(query: &str) -> String {
    let escaped = query
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

/// A column by which the master list can be sorted. Only these names can reach the SQL.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum MasterSort {
    /// The order in which the accounts were created. It uses `rowid`, because two accounts
    /// can have the same time.
    #[default]
    Created,
    Email,
    AccessLevel,
    Verified,
    LastActive,
    GameAccounts,
    Characters,
}

impl MasterSort {
    pub fn parse(raw: &str) -> Option<Self> {
        Some(match raw {
            "" | "created" => Self::Created,
            "email" => Self::Email,
            "accessLevel" => Self::AccessLevel,
            "verified" => Self::Verified,
            "lastActive" => Self::LastActive,
            "gameAccounts" => Self::GameAccounts,
            "characters" => Self::Characters,
            _ => return None,
        })
    }

    /// The ORDER BY expression. Count columns sort by their SELECT alias.
    fn sql(self) -> &'static str {
        match self {
            Self::Created => "a.rowid",
            Self::Email => "lower(a.email)",
            Self::AccessLevel => "a.\"accessLevel\"",
            Self::Verified => "COALESCE(a.is_verified, 0)",
            Self::LastActive => "a.lastactive",
            Self::GameAccounts => "game_accounts",
            Self::Characters => "characters",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SortDir {
    Asc,
    Desc,
}

impl SortDir {
    pub fn parse(raw: &str) -> Option<Self> {
        Some(match raw {
            "asc" => Self::Asc,
            "" | "desc" => Self::Desc,
            _ => return None,
        })
    }

    fn sql(self) -> &'static str {
        match self {
            Self::Asc => "ASC",
            Self::Desc => "DESC",
        }
    }
}

/// The master accounts for `/admin/accounts`, newest first by default. `query` matches the
/// address or the login of any of its game accounts, so an admin can find out who owns a
/// login.
pub async fn list_masters(
    db: &DatabaseConnection,
    query: &str,
    sort: MasterSort,
    dir: SortDir,
    limit: i64,
    offset: i64,
) -> ApiResult<(Vec<MasterSummary>, i64)> {
    // Shared by the page query and the count query so they cannot disagree.
    const WHERE: &str = "a.login IS NULL AND (? = '' \
         OR lower(a.email) LIKE ? ESCAPE '\\' \
         OR lower(a.email) IN (SELECT lower(g.email) FROM accounts g \
                        WHERE g.login IS NOT NULL AND lower(g.login) LIKE ? ESCAPE '\\'))";

    let pattern = like_contains(&query.to_lowercase());
    let filter = || vec![query.into(), pattern.clone().into(), pattern.clone().into()];

    let total: i64 = db
        .query_one_raw(portable(
            db,
            &format!("SELECT COUNT(*) AS total FROM accounts a WHERE {WHERE}"),
            filter(),
        ))
        .await?
        .map(|row| row.try_get("", "total"))
        .transpose()?
        .unwrap_or(0);

    // `sort` and `dir` can only be the fixed texts of the enums, so nothing from the
    // request gets into the SQL.
    let order = format!("{} {}, a.rowid DESC", sort.sql(), dir.sql());
    let mut values = filter();
    values.extend([limit.into(), offset.into()]);
    let rows = db
        .query_all_raw(portable(
            db,
            &format!(
                "SELECT a.email, a.is_verified, a.\"accessLevel\" AS access_level, \
                   a.created_time, a.lastactive, \
                   (SELECT COUNT(*) FROM accounts g \
                      WHERE g.login IS NOT NULL AND lower(g.email) = lower(a.email)) AS game_accounts, \
                   (SELECT COUNT(*) FROM characters c WHERE c.deletetime = 0 AND c.account_name IN \
                      (SELECT g.login FROM accounts g \
                         WHERE g.login IS NOT NULL AND lower(g.email) = lower(a.email))) AS characters \
                 FROM accounts a WHERE {WHERE} \
                 ORDER BY {order} LIMIT ? OFFSET ?"
            ),
            values,
        ))
        .await?;

    let masters = rows
        .iter()
        .map(|row| {
            Ok(MasterSummary {
                email: row.try_get("", "email")?,
                is_verified: row.try_get::<Option<i32>>("", "is_verified")?.unwrap_or(0) != 0,
                access_level: row.try_get("", "access_level")?,
                created_time: row.try_get("", "created_time")?,
                last_active: row.try_get("", "lastactive")?,
                game_accounts: row.try_get("", "game_accounts")?,
                characters: row.try_get("", "characters")?,
            })
        })
        .collect::<Result<Vec<_>, models::sea_orm::DbErr>>()?;

    Ok((masters, total))
}
fn to_game_account(row: &QueryResult) -> Result<GameAccountInfo, models::sea_orm::DbErr> {
    Ok(GameAccountInfo {
        login: row.try_get("", "login")?,
        email: row.try_get("", "email")?,
        access_level: row.try_get("", "access_level")?,
        last_active: row.try_get("", "lastactive")?,
        last_ip: row.try_get("", "last_ip")?,
        characters: row.try_get("", "characters")?,
    })
}

const GAME_ACCOUNT_COLUMNS: &str = "a.login, a.email, a.\"accessLevel\" AS access_level, \
     a.lastactive, a.\"lastIP\" AS last_ip, \
     (SELECT COUNT(*) FROM characters c WHERE c.deletetime = 0 AND c.account_name = a.login) \
       AS characters";

async fn game_accounts(
    db: &DatabaseConnection,
    sql: &str,
    values: Vec<models::sea_orm::Value>,
) -> ApiResult<Vec<GameAccountInfo>> {
    let rows = db.query_all_raw(portable(db, sql, values)).await?;
    Ok(rows
        .iter()
        .map(to_game_account)
        .collect::<Result<Vec<_>, _>>()?)
}

/// Every game account under a master address, with the admin-only columns.
pub async fn game_accounts_for_master(
    db: &DatabaseConnection,
    email: &str,
) -> ApiResult<Vec<GameAccountInfo>> {
    game_accounts(
        db,
        &format!(
            "SELECT {GAME_ACCOUNT_COLUMNS} FROM accounts a \
             WHERE a.login IS NOT NULL AND lower(a.email) = lower(?) ORDER BY a.login"
        ),
        vec![super::accounts::normalize_email(email).into()],
    )
    .await
}

/// Searches all game accounts by login. This also finds accounts without a master account,
/// which the login server created automatically.
pub async fn search_game_accounts(
    db: &DatabaseConnection,
    query: &str,
    limit: i64,
) -> ApiResult<Vec<GameAccountInfo>> {
    game_accounts(
        db,
        &format!(
            "SELECT {GAME_ACCOUNT_COLUMNS} FROM accounts a \
             WHERE a.login IS NOT NULL AND (? = '' OR lower(a.login) LIKE ? ESCAPE '\\') \
             ORDER BY a.login LIMIT ?"
        ),
        vec![
            query.into(),
            like_contains(&query.to_lowercase()).into(),
            limit.into(),
        ],
    )
    .await
}

/// Creates a game account for the acting admin, with the admin's own `accessLevel`.
///
/// The level is read from `actor`, so a caller cannot ask for a higher one.
/// `MaxGameAccounts` does not apply here.
pub async fn create_gm_game_account(
    db: &DatabaseConnection,
    actor: &super::accounts::Account,
    login: &str,
    password_hash: &str,
) -> ApiResult<()> {
    let now_millis = crate::auth::now_unix() * 1000;

    let result = Entity::insert(ActiveModel {
        login: Set(Some(super::accounts::normalize_login(login))),
        password: Set(Some(password_hash.to_string())),
        email: Set(Some(super::accounts::normalize_email(actor.subject()))),
        is_verified: Set(None),
        lastactive: Set(now_millis),
        // Always the level of the admin and never a parameter, see the top of the file.
        access_level: Set(actor.access_level),
        last_ip: Set(None),
        ..Default::default()
    })
    .exec(db)
    .await;

    match result {
        Ok(_) => Ok(()),
        Err(e) if matches!(e.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) => {
            Err(ApiError::LoginTaken)
        }
        Err(e) => Err(e.into()),
    }
}

/// Which row a ban/unban targets.
pub enum AccessLevelTarget<'a> {
    /// A master account, by address. A ban locks it out of the dashboard.
    Master(&'a str),
    /// A game account, by login. A ban locks it out of the game, because the login server
    /// refuses `accessLevel < 0`.
    GameAccount(&'a str),
}

/// Changes the `accessLevel` of an existing account, only to 0 or less. The check is here
/// and not only in the handler, so no caller can use it to make a game master.
pub async fn set_access_level(
    db: &DatabaseConnection,
    target: AccessLevelTarget<'_>,
    level: i32,
) -> ApiResult<()> {
    if level > 0 {
        return Err(ApiError::BadRequest(
            "access level can only be lowered to 0 or a ban value from here".into(),
        ));
    }

    let update = Entity::update_many().col_expr(Column::AccessLevel, level.into());
    let result = match target {
        AccessLevelTarget::Master(email) => {
            update
                .filter(Column::Login.is_null())
                .filter(super::accounts::email_eq(
                    &super::accounts::normalize_email(email),
                ))
                .exec(db)
                .await?
        }
        AccessLevelTarget::GameAccount(login) => {
            update
                .filter(Column::Login.eq(super::accounts::normalize_login(login)))
                .exec(db)
                .await?
        }
    };

    if result.rows_affected == 0 {
        return Err(ApiError::NotFound);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_input_is_matched_literally() {
        assert_eq!(like_contains("alice"), "%alice%");
        // A wildcard in the input must not stay a wildcard.
        assert_eq!(like_contains("100%"), "%100\\%%");
        assert_eq!(like_contains("a_b"), "%a\\_b%");
        assert_eq!(like_contains("a\\b"), "%a\\\\b%");
    }
}
