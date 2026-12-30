use anyhow::{Result, bail};
use clap::Parser;
use futures_util::{StreamExt, stream};
use serde::Serialize;
use std::time::{Duration, Instant};

#[derive(Parser)]
struct Args {
    #[arg(required = true)]
    urls: Vec<String>,
    #[arg(long, default_value_t = 8)]
    concurrency: usize,
    #[arg(long, default_value_t = 3)]
    timeout_secs: u64,
    #[arg(long, default_value_t = 1)]
    retries: u8,
}

#[derive(Serialize, Debug)]
struct Probe {
    url: String,
    status: Option<u16>,
    elapsed_ms: u128,
    attempts: u8,
    error: Option<&'static str>,
}

async fn probe(client: reqwest::Client, url: String, retries: u8) -> Probe {
    let started = Instant::now();
    for attempt in 1..=retries + 1 {
        let response = client.head(&url).send().await;
        let (status, error, retryable) = match response {
            Ok(r) => {
                let code = r.status();
                (
                    Some(code.as_u16()),
                    (!code.is_success()).then_some("non-success HTTP status"),
                    code.is_server_error() || code.as_u16() == 429,
                )
            }
            Err(e) => (
                None,
                Some(if e.is_timeout() {
                    "timeout"
                } else {
                    "request failed"
                }),
                e.is_timeout() || e.is_connect(),
            ),
        };
        if retryable && attempt <= retries {
            tokio::time::sleep(Duration::from_millis(100 * u64::from(attempt))).await;
        } else {
            return Probe {
                url,
                status,
                elapsed_ms: started.elapsed().as_millis(),
                attempts: attempt,
                error,
            };
        }
    }
    unreachable!("bounded attempts always return");
}

async fn run(
    client: reqwest::Client,
    urls: Vec<String>,
    concurrency: usize,
    retries: u8,
) -> Vec<Probe> {
    stream::iter(
        urls.into_iter()
            .map(|url| probe(client.clone(), url, retries)),
    )
    .buffer_unordered(concurrency)
    .collect()
    .await
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    if !(1..=128).contains(&args.concurrency)
        || !(1..=60).contains(&args.timeout_secs)
        || args.retries > 5
        || args.urls.len() > 10000
    {
        bail!("concurrency 1..128, timeout 1..60, retries 0..5, max 10000 URLs");
    }
    for url in &args.urls {
        let parsed = reqwest::Url::parse(url).map_err(|_| anyhow::anyhow!("invalid URL"))?;
        if !matches!(parsed.scheme(), "http" | "https")
            || !parsed.username().is_empty()
            || parsed.password().is_some()
        {
            bail!("only HTTP(S) URLs without embedded credentials");
        }
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(args.timeout_secs))
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    let results = run(client, args.urls, args.concurrency, args.retries).await;
    let success = results.iter().filter(|p| p.error.is_none()).count();
    println!("{}", serde_json::to_string_pretty(&results)?);
    eprintln!("success={success}/{}", results.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Router, http::StatusCode, routing::head};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    #[tokio::test]
    async fn retries_transient_status() {
        let count = Arc::new(AtomicUsize::new(0));
        let hits = count.clone();
        let app = Router::new().route(
            "/",
            head(move || {
                let hits = hits.clone();
                async move {
                    if hits.fetch_add(1, Ordering::Relaxed) == 0 {
                        StatusCode::SERVICE_UNAVAILABLE
                    } else {
                        StatusCode::OK
                    }
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });
        let result = probe(reqwest::Client::new(), format!("http://{addr}"), 1).await;
        assert_eq!(result.status, Some(200));
        assert_eq!(result.attempts, 2);
        assert_eq!(count.load(Ordering::Relaxed), 2);
        server.abort();
    }
}
