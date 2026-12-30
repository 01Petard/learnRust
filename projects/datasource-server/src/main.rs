use anyhow::{Context, Result};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, Query, Request, State},
    http::{StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::{collections::HashMap, sync::Arc, time::Duration};
use tower_http::trace::TraceLayer;

#[derive(Clone)]
struct AppState {
    pool: PgPool,
    // 只有运维配置的别名允许执行连接测试；响应不包含 DSN。
    sources: Arc<HashMap<String, String>>,
    token: Arc<str>,
}

#[derive(Serialize, sqlx::FromRow)]
struct DatasourceResp {
    id: i64,
    name: String,
    alias: String,
}
#[derive(Deserialize)]
struct DatasourceReq {
    name: String,
    alias: String,
}
#[derive(Deserialize)]
struct Page {
    #[serde(default = "default_limit")]
    limit: i64,
    #[serde(default)]
    offset: i64,
}
fn default_limit() -> i64 {
    20
}

enum ApiError {
    Invalid(&'static str),
    Missing,
    Conflict,
    Db,
    Probe,
}
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::Invalid(message) => (StatusCode::BAD_REQUEST, message),
            Self::Missing => (StatusCode::NOT_FOUND, "data source not found"),
            Self::Conflict => (StatusCode::CONFLICT, "name already exists"),
            Self::Db => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "database operation failed",
            ),
            Self::Probe => (
                StatusCode::BAD_GATEWAY,
                "configured data source unavailable",
            ),
        };
        (status, Json(json!({"error": message}))).into_response()
    }
}
impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        if e.as_database_error()
            .is_some_and(|e| e.is_unique_violation())
        {
            return Self::Conflict;
        }
        // 故意不输出内部 SQL、地址或凭据。
        tracing::warn!("catalog database operation failed");
        Self::Db
    }
}

fn validate(req: &DatasourceReq, sources: &HashMap<String, String>) -> Result<(), ApiError> {
    if req.name.trim().is_empty() || req.name.chars().count() > 100 {
        return Err(ApiError::Invalid("name length must be 1..100"));
    }
    if !sources.contains_key(&req.alias) || req.alias.chars().count() > 100 {
        return Err(ApiError::Invalid("unknown configured alias"));
    }
    Ok(())
}

async fn auth(State(s): State<AppState>, request: Request, next: Next) -> Response {
    let accepted = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "))
        .is_some_and(|t| t == s.token.as_ref());
    if !accepted {
        return (
            StatusCode::UNAUTHORIZED,
            [(header::WWW_AUTHENTICATE, "Bearer")],
            Json(json!({"error":"unauthorized"})),
        )
            .into_response();
    }
    next.run(request).await
}
async fn health() -> &'static str {
    "ok"
}

async fn list(
    State(s): State<AppState>,
    Query(p): Query<Page>,
) -> Result<Json<Vec<DatasourceResp>>, ApiError> {
    if !(1..=100).contains(&p.limit) || p.offset < 0 || p.offset > 100_000 {
        return Err(ApiError::Invalid("limit 1..100, offset 0..100000"));
    }
    let rows =
        sqlx::query_as("SELECT id,name,alias FROM datasources ORDER BY id LIMIT $1 OFFSET $2")
            .bind(p.limit)
            .bind(p.offset)
            .fetch_all(&s.pool)
            .await?;
    Ok(Json(rows))
}
async fn create(
    State(s): State<AppState>,
    Json(req): Json<DatasourceReq>,
) -> Result<(StatusCode, Json<DatasourceResp>), ApiError> {
    validate(&req, &s.sources)?;
    let row = sqlx::query_as(
        "INSERT INTO datasources(name,alias) VALUES ($1,$2) RETURNING id,name,alias",
    )
    .bind(req.name.trim())
    .bind(req.alias)
    .fetch_one(&s.pool)
    .await?;
    Ok((StatusCode::CREATED, Json(row)))
}
async fn detail(
    State(s): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<DatasourceResp>, ApiError> {
    let row = sqlx::query_as("SELECT id,name,alias FROM datasources WHERE id=$1")
        .bind(id)
        .fetch_optional(&s.pool)
        .await?
        .ok_or(ApiError::Missing)?;
    Ok(Json(row))
}
async fn update(
    State(s): State<AppState>,
    Path(id): Path<i64>,
    Json(req): Json<DatasourceReq>,
) -> Result<Json<DatasourceResp>, ApiError> {
    validate(&req, &s.sources)?;
    let row = sqlx::query_as(
        "UPDATE datasources SET name=$1,alias=$2 WHERE id=$3 RETURNING id,name,alias",
    )
    .bind(req.name.trim())
    .bind(req.alias)
    .bind(id)
    .fetch_optional(&s.pool)
    .await?
    .ok_or(ApiError::Missing)?;
    Ok(Json(row))
}
async fn delete(State(s): State<AppState>, Path(id): Path<i64>) -> Result<StatusCode, ApiError> {
    let result = sqlx::query("DELETE FROM datasources WHERE id=$1")
        .bind(id)
        .execute(&s.pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(ApiError::Missing);
    }
    Ok(StatusCode::NO_CONTENT)
}
async fn test_source(
    State(s): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let (alias,): (String,) = sqlx::query_as("SELECT alias FROM datasources WHERE id=$1")
        .bind(id)
        .fetch_optional(&s.pool)
        .await?
        .ok_or(ApiError::Missing)?;
    let url = s.sources.get(&alias).ok_or(ApiError::Probe)?;
    // 目录查询结束，没有事务跨越外部 IO。连接来源只能由运维配置。
    tokio::time::timeout(Duration::from_secs(3), async {
        let pool = PgPoolOptions::new().max_connections(1).connect(url).await?;
        let result = sqlx::query_scalar::<_, i32>("SELECT 1")
            .fetch_one(&pool)
            .await;
        pool.close().await;
        result
    })
    .await
    .map_err(|_| ApiError::Probe)?
    .map_err(|_| ApiError::Probe)?;
    Ok(Json(json!({"connected":true})))
}

fn router(s: AppState) -> Router {
    let api = Router::new()
        .route("/datasources", get(list).post(create))
        .route("/datasources/{id}", get(detail).put(update).delete(delete))
        .route("/datasources/{id}/test", post(test_source))
        .route_layer(middleware::from_fn_with_state(s.clone(), auth));
    Router::new()
        .route("/health", get(health))
        .nest("/api", api)
        .layer(DefaultBodyLimit::max(16 * 1024))
        .layer(TraceLayer::new_for_http())
        .with_state(s)
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();
    let token = std::env::var("API_TOKEN").context("API_TOKEN required")?;
    anyhow::ensure!(!token.is_empty(), "API_TOKEN must not be empty");
    let url = std::env::var("DATABASE_URL").context("DATABASE_URL required")?;
    let sources: HashMap<String, String> = serde_json::from_str(
        &std::env::var("SOURCE_DATABASE_URLS_JSON")
            .context("SOURCE_DATABASE_URLS_JSON required")?,
    )
    .map_err(|_| anyhow::anyhow!("invalid SOURCE_DATABASE_URLS_JSON"))?;
    anyhow::ensure!(!sources.is_empty(), "at least one source alias required");
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&url)
        .await
        .map_err(|_| anyhow::anyhow!("catalog database connection failed"))?;
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|_| anyhow::anyhow!("catalog migration failed"))?;
    let s = AppState {
        pool,
        sources: Arc::new(sources),
        token: token.into(),
    };
    let bind = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3001".into());
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    tracing::info!(%bind, "catalog listening");
    axum::serve(listener, router(s))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;
    fn state() -> AppState {
        AppState {
            pool: PgPoolOptions::new()
                .connect_lazy("postgres://user:password@127.0.0.1/demo")
                .unwrap(),
            sources: Arc::new(HashMap::from([("demo".into(), "unused".into())])),
            token: "test".into(),
        }
    }
    #[tokio::test]
    async fn authentication_and_validation_without_db() {
        let app = router(state());
        let request = Request::builder()
            .uri("/api/datasources")
            .body(Body::empty())
            .unwrap();
        assert_eq!(app.clone().oneshot(request).await.unwrap().status(), 401);
        let request = Request::builder()
            .uri("/api/datasources")
            .method("POST")
            .header("authorization", "Bearer test")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"name":"bad","alias":"unknown"}"#))
            .unwrap();
        assert_eq!(app.oneshot(request).await.unwrap().status(), 400);
    }
}
