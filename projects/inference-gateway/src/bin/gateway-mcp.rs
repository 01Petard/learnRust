//! 受限的 MCP stdio 教学适配器：只读网关统计，不执行任意命令。
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    io::{self, BufRead, Write},
    time::Duration,
};
const PROTOCOL: &str = "2025-11-25";
fn response(id: Value, v: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"result":v})
}
fn error(id: Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}
fn tool_result(text: String, failed: bool) -> Value {
    json!({"content":[{"type":"text","text":text}],"isError":failed})
}
async fn dispatch(
    v: Value,
    initialized: &mut bool,
    ready: &mut bool,
    client: &reqwest::Client,
    endpoint: &str,
    token: &str,
) -> Option<Value> {
    let id = v.get("id").cloned();
    let method = v.get("method").and_then(Value::as_str);
    if v["jsonrpc"] != "2.0"
        || method.is_none()
        || id
            .as_ref()
            .is_some_and(|x| !x.is_string() && !x.is_number())
    {
        return Some(error(Value::Null, -32600, "Invalid Request"));
    }
    let method = method.unwrap();
    if id.is_none() {
        if method == "notifications/initialized" && *initialized {
            *ready = true;
        }
        return None;
    }
    let id = id.unwrap();
    if method == "initialize" {
        if v["params"]["protocolVersion"].as_str().is_none() {
            return Some(error(id, -32602, "Invalid params"));
        }
        if *initialized {
            return Some(error(id, -32600, "Already initialized"));
        }
        *initialized = true;
        // 仅支持此版本。客户端无法支持返回版本时应停止连接。
        return Some(response(
            id,
            json!({"protocolVersion":PROTOCOL,"capabilities":{"tools":{}},"serverInfo":{"name":"learn-rust-gateway","version":"0.1.0"}}),
        ));
    }
    if method == "ping" {
        return Some(response(id, json!({})));
    }
    if !*ready {
        return Some(error(id, -32600, "Initialization required"));
    }
    Some(match method {
        "tools/list" => response(
            id,
            json!({"tools":[{"name":"gateway_stats","description":"Read gateway aggregate counters","inputSchema":{"type":"object","properties":{},"additionalProperties":false}}]}),
        ),
        "tools/call" => {
            let args = v["params"].get("arguments");
            if v["params"]["name"] != "gateway_stats"
                || args.is_some_and(|a| !a.as_object().is_some_and(|o| o.is_empty()))
            {
                error(id, -32602, "Unknown tool or invalid arguments")
            } else {
                let result = async {
                    let res = client
                        .get(endpoint)
                        .bearer_auth(token)
                        .send()
                        .await?
                        .error_for_status()?;
                    res.json::<Value>().await
                }
                .await;
                match result {
                    Ok(stats) => response(id, tool_result(stats.to_string(), false)),
                    Err(_) => response(id, tool_result("gateway unavailable".into(), true)),
                }
            }
        }
        _ => error(id, -32601, "Method not found"),
    })
}

#[tokio::main]
async fn main() -> Result<()> {
    let base = std::env::var("GATEWAY_URL").unwrap_or_else(|_| "http://127.0.0.1:3002".into());
    let endpoint = format!("{}/stats", base.trim_end_matches('/'));
    let token = std::env::var("API_TOKEN").context("API_TOKEN required")?;
    ensure!(!token.is_empty(), "API_TOKEN must not be empty");
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    let mut initialized = false;
    let mut ready = false;
    // 单一 stdio 串行会话；网络调用使用 async reqwest，stdin/stdout 专用协议。
    for line in io::stdin().lock().lines() {
        let line = line?;
        let result = match serde_json::from_str(&line) {
            Ok(v) => dispatch(v, &mut initialized, &mut ready, &client, &endpoint, &token).await,
            Err(_) => Some(error(Value::Null, -32700, "Parse error")),
        };
        if let Some(result) = result {
            let mut out = io::stdout().lock();
            writeln!(out, "{}", serde_json::to_string(&result)?)?;
            out.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn handshake_and_discovery() {
        let client = reqwest::Client::new();
        let (mut init, mut ready) = (false, false);
        let req = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":PROTOCOL}});
        assert_eq!(
            dispatch(req, &mut init, &mut ready, &client, "", "")
                .await
                .unwrap()["result"]["protocolVersion"],
            PROTOCOL
        );
        assert!(
            dispatch(
                json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
                &mut init,
                &mut ready,
                &client,
                "",
                ""
            )
            .await
            .is_none()
        );
        let req = json!({"jsonrpc":"2.0","id":2,"method":"tools/list"});
        assert_eq!(
            dispatch(req, &mut init, &mut ready, &client, "", "")
                .await
                .unwrap()["result"]["tools"][0]["name"],
            "gateway_stats"
        );
    }
}
