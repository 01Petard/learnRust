use anyhow::{Context, Result, ensure};
use axum::{
    Json, Router,
    body::Body,
    extract::{DefaultBodyLimit, Request, State},
    http::{StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use tokio::sync::Semaphore;
use tower_http::trace::TraceLayer;

#[derive(Deserialize)]
struct RouteConfig {
    endpoint: String,
    upstream_model: String,
    api_key_env: Option<String>,
}
struct ModelRoute {
    endpoint: reqwest::Url,
    upstream_model: String,
    key: Option<String>,
}
#[derive(Default)]
struct Metrics {
    accepted: AtomicU64,
    rejected_busy: AtomicU64,
    upstream_failures: AtomicU64,
    completed: AtomicU64,
}
#[derive(Clone)]
struct AppState {
    routes: Arc<BTreeMap<String, ModelRoute>>,
    client: reqwest::Client,
    limit: Arc<Semaphore>,
    token: Arc<str>,
    metrics: Arc<Metrics>,
}

struct ApiError(StatusCode, &'static str);
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            self.0,
            Json(json!({"error":{"message":self.1,"type":"gateway_error"}})),
        )
            .into_response()
    }
}
#[derive(Deserialize)]
struct ChatReq {
    model: String,
    messages: Vec<Value>,
    #[serde(default)]
    stream: bool,
    #[serde(flatten)]
    extra: serde_json::Map<String, Value>,
}

async fn auth(State(s): State<AppState>, req: Request, next: Next) -> Response {
    let valid = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "))
        .is_some_and(|x| x == s.token.as_ref());
    if !valid {
        return (
            StatusCode::UNAUTHORIZED,
            [(header::WWW_AUTHENTICATE, "Bearer")],
            Json(json!({"error":{"message":"unauthorized","type":"gateway_error"}})),
        )
            .into_response();
    }
    next.run(req).await
}
async fn health() -> &'static str {
    "ok"
}
async fn models(State(s): State<AppState>) -> Json<Value> {
    let data: Vec<_> = s
        .routes
        .keys()
        .map(|id| json!({"id":id,"object":"model","owned_by":"gateway","created":0}))
        .collect();
    Json(json!({"object":"list","data":data}))
}
async fn stats(State(s): State<AppState>) -> Json<Value> {
    let m = &s.metrics;
    Json(json!({
        "accepted":m.accepted.load(Ordering::Relaxed),
        "rejected_busy":m.rejected_busy.load(Ordering::Relaxed),
        "upstream_failures":m.upstream_failures.load(Ordering::Relaxed),
        "completed":m.completed.load(Ordering::Relaxed),
        "available_permits":s.limit.available_permits()
    }))
}
async fn chat(State(s): State<AppState>, Json(req): Json<ChatReq>) -> Result<Response, ApiError> {
    let route = s
        .routes
        .get(&req.model)
        .ok_or(ApiError(StatusCode::NOT_FOUND, "unknown model"))?;
    if req.messages.is_empty()
        || req
            .messages
            .iter()
            .any(|m| !m.get("role").is_some_and(Value::is_string))
    {
        return Err(ApiError(
            StatusCode::BAD_REQUEST,
            "messages must contain role fields",
        ));
    }
    // 上游 URL 与认证只来自受信任配置。任意额外 provider 参数依旧需要真实环境白名单。
    let mut payload = req.extra;
    payload.insert("model".into(), json!(route.upstream_model));
    payload.insert("messages".into(), json!(req.messages));
    payload.insert("stream".into(), json!(req.stream));
    let permit = s.limit.clone().try_acquire_owned().map_err(|_| {
        s.metrics.rejected_busy.fetch_add(1, Ordering::Relaxed);
        ApiError(StatusCode::TOO_MANY_REQUESTS, "gateway busy")
    })?;
    s.metrics.accepted.fetch_add(1, Ordering::Relaxed);
    let mut request = s.client.post(route.endpoint.clone()).json(&payload);
    if let Some(key) = &route.key {
        request = request.bearer_auth(key);
    }
    let upstream = request.send().await.map_err(|e| {
        s.metrics.upstream_failures.fetch_add(1, Ordering::Relaxed);
        if e.is_timeout() {
            ApiError(StatusCode::GATEWAY_TIMEOUT, "upstream timeout")
        } else {
            ApiError(StatusCode::BAD_GATEWAY, "upstream request failed")
        }
    })?;
    if !upstream.status().is_success() {
        s.metrics.upstream_failures.fetch_add(1, Ordering::Relaxed);
        let status = if upstream.status() == StatusCode::TOO_MANY_REQUESTS {
            StatusCode::TOO_MANY_REQUESTS
        } else {
            StatusCode::BAD_GATEWAY
        };
        return Err(ApiError(status, "upstream rejected request"));
    }
    if req.stream {
        let is_sse = upstream
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|h| h.to_str().ok())
            .is_some_and(|h| {
                h.split(';')
                    .next()
                    .is_some_and(|m| m.trim().eq_ignore_ascii_case("text/event-stream"))
            });
        if !is_sse {
            s.metrics.upstream_failures.fetch_add(1, Ordering::Relaxed);
            return Err(ApiError(
                StatusCode::BAD_GATEWAY,
                "upstream did not return SSE",
            ));
        }
        // 捕获 permit 到流中；完整结束、读取错误或客户端丢弃流时都会释放。
        let metrics = s.metrics.clone();
        let bytes = async_stream::stream! {
            let _permit = permit;
            let mut upstream = upstream.bytes_stream();
            while let Some(item) = upstream.next().await {
                match item {
                    Ok(chunk) => yield Ok(chunk),
                    Err(_) => {
                        metrics.upstream_failures.fetch_add(1, Ordering::Relaxed);
                        yield Err(std::io::Error::other("upstream stream failed"));
                        return;
                    }
                }
            }
            metrics.completed.fetch_add(1, Ordering::Relaxed);
        };
        Ok((
            [
                (header::CONTENT_TYPE, "text/event-stream"),
                (header::CACHE_CONTROL, "no-cache"),
            ],
            Body::from_stream(bytes),
        )
            .into_response())
    } else {
        let mut stream = upstream.bytes_stream();
        let mut body = Vec::new();
        while let Some(item) = stream.next().await {
            let item = item.map_err(|_| {
                s.metrics.upstream_failures.fetch_add(1, Ordering::Relaxed);
                ApiError(StatusCode::BAD_GATEWAY, "upstream body failed")
            })?;
            if body.len() + item.len() > 2 * 1024 * 1024 {
                s.metrics.upstream_failures.fetch_add(1, Ordering::Relaxed);
                return Err(ApiError(
                    StatusCode::BAD_GATEWAY,
                    "upstream response too large",
                ));
            }
            body.extend_from_slice(&item);
        }
        let value: Value = serde_json::from_slice(&body).map_err(|_| {
            s.metrics.upstream_failures.fetch_add(1, Ordering::Relaxed);
            ApiError(StatusCode::BAD_GATEWAY, "upstream response is not JSON")
        })?;
        s.metrics.completed.fetch_add(1, Ordering::Relaxed);
        drop(permit);
        Ok(Json(value).into_response())
    }
}

fn router(s: AppState) -> Router {
    let protected = Router::new()
        .route("/v1/models", get(models))
        .route("/v1/chat/completions", post(chat))
        .route("/stats", get(stats))
        .route_layer(middleware::from_fn_with_state(s.clone(), auth));
    Router::new()
        .route("/health", get(health))
        .merge(protected)
        .layer(DefaultBodyLimit::max(1024 * 1024))
        .layer(TraceLayer::new_for_http())
        .with_state(s)
}

fn load_routes() -> Result<BTreeMap<String, ModelRoute>> {
    let raw = std::env::var("MODEL_ROUTES_JSON").context("MODEL_ROUTES_JSON required")?;
    let config: BTreeMap<String, RouteConfig> =
        serde_json::from_str(&raw).map_err(|_| anyhow::anyhow!("invalid route config"))?;
    ensure!(!config.is_empty(), "at least one route required");
    config
        .into_iter()
        .map(|(alias, config)| {
            let endpoint = reqwest::Url::parse(&config.endpoint)
                .map_err(|_| anyhow::anyhow!("invalid route endpoint"))?;
            ensure!(
                matches!(endpoint.scheme(), "http" | "https")
                    && endpoint.username().is_empty()
                    && endpoint.password().is_none()
                    && endpoint.query().is_none()
                    && endpoint.fragment().is_none(),
                "invalid route endpoint"
            );
            ensure!(
                !alias.is_empty() && !config.upstream_model.is_empty(),
                "model names cannot be empty"
            );
            let key = config
                .api_key_env
                .map(|name| {
                    std::env::var(name)
                        .map_err(|_| anyhow::anyhow!("upstream key environment variable missing"))
                })
                .transpose()?;
            if let Some(key) = &key {
                ensure!(!key.is_empty(), "upstream key empty");
            }
            Ok((
                alias,
                ModelRoute {
                    endpoint,
                    upstream_model: config.upstream_model,
                    key,
                },
            ))
        })
        .collect()
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();
    let token = std::env::var("API_TOKEN").context("API_TOKEN required")?;
    ensure!(!token.is_empty(), "API_TOKEN cannot be empty");
    let concurrency: usize = std::env::var("MAX_CONCURRENCY")
        .unwrap_or_else(|_| "8".into())
        .parse()?;
    ensure!(
        (1..=256).contains(&concurrency),
        "MAX_CONCURRENCY must be 1..256"
    );
    let s = AppState {
        routes: Arc::new(load_routes()?),
        client: reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(120))
            .redirect(reqwest::redirect::Policy::none())
            .build()?,
        limit: Arc::new(Semaphore::new(concurrency)),
        token: token.into(),
        metrics: Arc::new(Metrics::default()),
    };
    let bind = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3002".into());
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    tracing::info!(%bind, "gateway listening");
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
    use axum::{body::to_bytes, http::Request};
    use tower::ServiceExt;
    async fn upstream(Json(req): Json<Value>) -> Response {
        assert_eq!(req["model"], "real");
        if req["stream"] == true {
            (
                [(header::CONTENT_TYPE, "text/event-stream")],
                "data: hello\n\ndata: [DONE]\n\n",
            )
                .into_response()
        } else {
            Json(json!({"choices":[]})).into_response()
        }
    }
    fn request(stream: bool, model: &str) -> Request<Body> {
        Request::builder()
            .method("POST")
            .uri("/v1/chat/completions")
            .header("authorization", "Bearer test")
            .header("content-type", "application/json")
            .body(Body::from(
                json!({"model":model,"messages":[{"role":"user","content":"hi"}],"stream":stream})
                    .to_string(),
            ))
            .unwrap()
    }
    #[tokio::test]
    async fn proxy_nonstream_stream_and_permit_release() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            axum::serve(listener, Router::new().route("/", post(upstream)))
                .await
                .unwrap();
        });
        let state = AppState {
            routes: Arc::new(BTreeMap::from([(
                "alias".into(),
                ModelRoute {
                    endpoint: format!("http://{addr}").parse().unwrap(),
                    upstream_model: "real".into(),
                    key: None,
                },
            )])),
            client: reqwest::Client::new(),
            limit: Arc::new(Semaphore::new(1)),
            token: "test".into(),
            metrics: Arc::new(Metrics::default()),
        };
        let app = router(state.clone());
        assert_eq!(
            app.clone()
                .oneshot(request(false, "missing"))
                .await
                .unwrap()
                .status(),
            404
        );
        let r = app.clone().oneshot(request(false, "alias")).await.unwrap();
        assert_eq!(r.status(), 200);
        assert_eq!(state.limit.available_permits(), 1);
        let sse = app.clone().oneshot(request(true, "alias")).await.unwrap();
        assert_eq!(state.limit.available_permits(), 0);
        let busy = app.clone().oneshot(request(false, "alias")).await.unwrap();
        assert_eq!(busy.status(), 429);
        let bytes = to_bytes(sse.into_body(), 1024).await.unwrap();
        assert_eq!(&bytes[..], b"data: hello\n\ndata: [DONE]\n\n");
        assert_eq!(state.limit.available_permits(), 1);
        let abandoned = app.oneshot(request(true, "alias")).await.unwrap();
        drop(abandoned);
        assert_eq!(state.limit.available_permits(), 1);
        assert_eq!(state.metrics.completed.load(Ordering::Relaxed), 2);
        server.abort();
    }
}
