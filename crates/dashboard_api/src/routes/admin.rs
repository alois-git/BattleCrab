//! The `/admin` API (DASHBOARD.md §16). Every handler starts with `require_admin`.
//!
//! Two rules limit what an admin can do:
//!
//! - An `accessLevel` can only be set to 0 or less, to ban and unban.
//!   `db::admin::set_access_level` checks it too.
//! - The target must have a lower level than the admin (`assert_outranks`). Admins
//!   therefore cannot ban each other or themselves.
//!
//! Every change is logged with the admin who made it.

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::{Json, Router};
use serde::Deserialize;

use crate::db::accounts::{self, Account};
use crate::db::admin::{
    self, AccessLevelTarget, GameAccountInfo, MasterSort, MasterSummary, SortDir,
};
use crate::db::characters::{self, CharacterSummary};
use crate::error::{ApiError, ApiResult};
use crate::routes::{require_admin, validate_password};
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/accounts", axum::routing::get(list_accounts))
        .route("/accounts/{email}", axum::routing::get(account_detail))
        .route(
            "/accounts/{email}/verify",
            axum::routing::post(verify_master),
        )
        .route(
            "/accounts/{email}/access-level",
            axum::routing::post(set_master_access_level),
        )
        .route(
            "/game-accounts",
            axum::routing::get(search_game_accounts).post(create_game_account),
        )
        .route(
            "/game-accounts/{login}/access-level",
            axum::routing::post(set_game_account_access_level),
        )
        .route(
            "/game-accounts/{login}/password",
            axum::routing::post(set_game_account_password),
        )
}

/// An admin can only change accounts with a lower level than their own. The top of the file
/// explains why.
fn assert_outranks(actor: &Account, target_level: i32) -> ApiResult<()> {
    if target_level >= actor.access_level {
        return Err(ApiError::Forbidden);
    }
    Ok(())
}

#[derive(Deserialize)]
pub struct ListQuery {
    #[serde(default)]
    pub q: String,
    /// Column to sort by; `MasterSort::parse` is the whitelist.
    #[serde(default)]
    pub sort: String,
    /// `asc` or `desc` (the default).
    #[serde(default)]
    pub dir: String,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Caps a caller-supplied page size. 200 rows is far past what the UI shows;
/// anything larger is a mistake or a scrape, and this DB is shared with the
/// live game (DASHBOARD.md §3.3).
fn page_limit(requested: Option<i64>) -> i64 {
    requested.unwrap_or(50).clamp(1, 200)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MasterListResponse {
    pub total: i64,
    pub accounts: Vec<MasterSummary>,
}

async fn list_accounts(
    State(app): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ListQuery>,
) -> ApiResult<Json<MasterListResponse>> {
    require_admin(&app, &headers).await?;

    // Unknown names are a 400, not a silent default: the FE builds these from
    // a fixed set, so an unrecognised value is a bug worth surfacing.
    let sort = MasterSort::parse(&query.sort)
        .ok_or_else(|| ApiError::BadRequest(format!("unknown sort column: {:?}", query.sort)))?;
    let dir = SortDir::parse(&query.dir)
        .ok_or_else(|| ApiError::BadRequest(format!("unknown sort direction: {:?}", query.dir)))?;

    let limit = page_limit(query.limit);
    let offset = query.offset.unwrap_or(0).max(0);
    let (accounts, total) =
        admin::list_masters(&app.db, query.q.trim(), sort, dir, limit, offset).await?;

    Ok(Json(MasterListResponse { total, accounts }))
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountDetailResponse {
    pub master: MasterSummary,
    pub game_accounts: Vec<GameAccountInfo>,
    pub characters: Vec<CharacterSummary>,
}

async fn account_detail(
    State(app): State<AppState>,
    headers: HeaderMap,
    Path(email): Path<String>,
) -> ApiResult<Json<AccountDetailResponse>> {
    require_admin(&app, &headers).await?;

    // Uses the query of the list, so that both pages show the same numbers.
    let (mut masters, _) =
        admin::list_masters(&app.db, &email, MasterSort::default(), SortDir::Desc, 1, 0).await?;
    let master = masters.pop().filter(|m| {
        // list_masters searches with LIKE; the path names one exact account.
        m.email.eq_ignore_ascii_case(email.trim())
    });
    let master = master.ok_or(ApiError::NotFound)?;

    let game_accounts = admin::game_accounts_for_master(&app.db, &master.email).await?;
    let characters = characters::list_for_master(&app.db, &master.email).await?;

    Ok(Json(AccountDetailResponse {
        master,
        game_accounts,
        characters,
    }))
}

async fn verify_master(
    State(app): State<AppState>,
    headers: HeaderMap,
    Path(email): Path<String>,
) -> ApiResult<StatusCode> {
    let actor = require_admin(&app, &headers).await?;

    let target = accounts::find_master_by_email(&app.db, &email)
        .await?
        .ok_or(ApiError::NotFound)?;
    if target.is_verified() {
        return Err(ApiError::BadRequest(
            "this address is already confirmed".into(),
        ));
    }

    accounts::mark_verified(&app.db, target.subject()).await?;
    tracing::info!(
        admin = %actor.subject(),
        target = %target.subject(),
        "admin: marked master account verified"
    );
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct AccessLevelRequest {
    /// 0 for a normal account, or below 0 to ban it. Higher values are refused, because the
    /// dashboard cannot make anyone an admin.
    pub level: i32,
}

async fn set_master_access_level(
    State(app): State<AppState>,
    headers: HeaderMap,
    Path(email): Path<String>,
    Json(body): Json<AccessLevelRequest>,
) -> ApiResult<StatusCode> {
    let actor = require_admin(&app, &headers).await?;

    let target = accounts::find_master_by_email(&app.db, &email)
        .await?
        .ok_or(ApiError::NotFound)?;
    assert_outranks(&actor, target.access_level)?;

    admin::set_access_level(
        &app.db,
        AccessLevelTarget::Master(target.subject()),
        body.level,
    )
    .await?;
    tracing::info!(
        admin = %actor.subject(),
        target = %target.subject(),
        level = body.level,
        "admin: set master account access level"
    );
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct GameAccountSearchQuery {
    #[serde(default)]
    pub q: String,
    pub limit: Option<i64>,
}

/// Searches all game accounts. This is the only way to find those that the login server
/// created itself, because they have no master account.
async fn search_game_accounts(
    State(app): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<GameAccountSearchQuery>,
) -> ApiResult<Json<Vec<GameAccountInfo>>> {
    require_admin(&app, &headers).await?;
    let rows =
        admin::search_game_accounts(&app.db, query.q.trim(), page_limit(query.limit)).await?;
    Ok(Json(rows))
}

#[derive(Deserialize)]
pub struct CreateGameAccountRequest {
    pub login: String,
    pub password: String,
}

/// Creates a game account for the acting admin, with the admin's own `accessLevel`.
/// `db::admin` reads the level from the admin's account and not from the request.
async fn create_game_account(
    State(app): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateGameAccountRequest>,
) -> ApiResult<StatusCode> {
    let actor = require_admin(&app, &headers).await?;

    let login = crate::routes::validate_login(&body.login, &app.config)?;
    validate_password(&body.password, &app.config)?;

    let hash = commons::crypt::hash_password(&body.password);
    admin::create_gm_game_account(&app.db, &actor, &login, &hash).await?;
    tracing::info!(
        admin = %actor.subject(),
        login = %login,
        level = actor.access_level,
        "admin: created GM game account at own access level"
    );
    // GmAudit, not Accounting: one person acting on the game's access levels is
    // the same class of event as a `//` command in-game.
    commons::audit::record(
        commons::audit::Category::GmAudit,
        serde_json::json!({
            "event": "create_gm_game_account",
            "source": "dashboard",
            "admin": actor.subject(),
            "target": login,
            "access_level": actor.access_level,
        }),
    );
    Ok(StatusCode::CREATED)
}

async fn set_game_account_access_level(
    State(app): State<AppState>,
    headers: HeaderMap,
    Path(login): Path<String>,
    Json(body): Json<AccessLevelRequest>,
) -> ApiResult<StatusCode> {
    let actor = require_admin(&app, &headers).await?;

    let target = accounts::find_by_login(&app.db, &login)
        .await?
        .ok_or(ApiError::NotFound)?;
    // A GM's game account is protected the same way their master account is.
    assert_outranks(&actor, target.access_level)?;

    let login = target.login.as_deref().unwrap_or_default();
    admin::set_access_level(&app.db, AccessLevelTarget::GameAccount(login), body.level).await?;
    tracing::info!(
        admin = %actor.subject(),
        target = %login,
        level = body.level,
        "admin: set game account access level"
    );
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct SetPasswordRequest {
    pub password: String,
}

/// Sets the password of a game account, for a player who lost access. It works in the game
/// at once.
///
/// An admin cannot set the password of a master account, which would give away everything
/// it owns. Its owner uses the reset mail.
async fn set_game_account_password(
    State(app): State<AppState>,
    headers: HeaderMap,
    Path(login): Path<String>,
    Json(body): Json<SetPasswordRequest>,
) -> ApiResult<StatusCode> {
    let actor = require_admin(&app, &headers).await?;

    let target = accounts::find_by_login(&app.db, &login)
        .await?
        .ok_or(ApiError::NotFound)?;
    assert_outranks(&actor, target.access_level)?;

    validate_password(&body.password, &app.config)?;

    let login = target.login.as_deref().unwrap_or_default();
    let hash = commons::crypt::hash_password(&body.password);
    accounts::set_game_account_password(&app.db, login, &hash).await?;
    tracing::info!(
        admin = %actor.subject(),
        target = %login,
        "admin: reset game account password"
    );
    // Later answers the question "who changed my password?".
    commons::audit::record(
        commons::audit::Category::GmAudit,
        serde_json::json!({
            "event": "set_game_account_password",
            "source": "dashboard",
            "admin": actor.subject(),
            "target": login,
        }),
    );
    Ok(StatusCode::NO_CONTENT)
}
