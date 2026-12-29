//! Loads accounts for the login. The queries are in `models::repo::accounts`, because the
//! game server and the dashboard use the same table.

use models::sea_orm::ConnectionTrait;

use crate::session::AccountInfo;

/// The account and its access level, which is lower during a ban. `None` if there is no
/// such account, or if the database fails. In both cases the login fails.
pub async fn select_account_info<C: ConnectionTrait>(
    db: &C,
    login: &str,
    now_millis: i64,
) -> Option<AccountInfo> {
    let row = models::repo::accounts::find_with_ban(db, login, now_millis)
        .await
        .ok()??;
    Some(AccountInfo {
        // Everything that is looked up by login name expects lowercase.
        login: row.model.login.unwrap_or_default().to_lowercase(),
        pass_hash: row.model.password.unwrap_or_default(),
        access_level: row.effective_access_level,
        last_server: row.model.last_server.unwrap_or_default(),
    })
}

pub async fn update_account_info<C: ConnectionTrait>(
    db: &C,
    login: &str,
    ip: &str,
    now_millis: i64,
) {
    let _ = models::repo::accounts::touch(db, login, ip, now_millis).await;
}

/// Returns (whitelist, blacklist) from `accounts_ipauth`.
pub async fn select_ipauth<C: ConnectionTrait>(db: &C, login: &str) -> (Vec<String>, Vec<String>) {
    models::repo::accounts::ip_auth(db, login)
        .await
        .unwrap_or_default()
}
