#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
# 专用本地测试端口，禁止附着到已在运行的服务。
python3 - <<'PY'
import socket
for port in (3002, 3003):
    with socket.socket() as s:
        s.bind(("127.0.0.1", port))
PY
cargo build --locked -q -p inference-gateway --bins
tmp=$(mktemp -d)
mock_pid=""
gateway_pid=""
trap 'if [ -n "$gateway_pid" ]; then kill "$gateway_pid" 2>/dev/null || true; fi; if [ -n "$mock_pid" ]; then kill "$mock_pid" 2>/dev/null || true; fi; rm -rf "$tmp"' EXIT
target/debug/mock-upstream >"$tmp/mock.log" 2>&1 &
mock_pid=$!
export API_TOKEN='local-only-smoke-token'
export MODEL_ROUTES_JSON='{"chat":{"endpoint":"http://127.0.0.1:3003/v1/chat/completions","upstream_model":"mock"}}'
export MAX_CONCURRENCY=1
export BIND_ADDR=127.0.0.1:3002
export GATEWAY_URL=http://127.0.0.1:3002
target/debug/inference-gateway >"$tmp/gateway.log" 2>&1 &
gateway_pid=$!
for i in {1..50}; do
  if curl -fsS "$GATEWAY_URL/health" >/dev/null 2>&1; then break; fi
  sleep 0.1
done
curl -fsS "$GATEWAY_URL/health" >/dev/null
auth=(-H "Authorization: Bearer $API_TOKEN")
payload='{"model":"chat","messages":[{"role":"user","content":"hi"}]}'
curl --retry 1 -fsS "${auth[@]}" -H 'Content-Type: application/json' -d "$payload" "$GATEWAY_URL/v1/chat/completions" >"$tmp/chat.json"
curl -fsS "${auth[@]}" -H 'Content-Type: application/json' -d '{"model":"chat","messages":[{"role":"user","content":"hi"}],"stream":true}' "$GATEWAY_URL/v1/chat/completions" >"$tmp/chat.sse"
target/debug/gateway-mcp >"$tmp/mcp.jsonl" <<'JSON'
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"smoke","version":"0.1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"gateway_stats","arguments":{}}}
JSON
python3 - "$tmp" <<'PY'
import json, pathlib, sys
p = pathlib.Path(sys.argv[1])
assert json.loads((p/"chat.json").read_text())["choices"][0]["message"]["content"] == "Hello from Rust!"
assert "data: [DONE]" in (p/"chat.sse").read_text()
lines = [json.loads(v) for v in (p/"mcp.jsonl").read_text().splitlines()]
assert len(lines) == 3 and lines[1]["result"]["tools"][0]["name"] == "gateway_stats"
stats = json.loads(lines[2]["result"]["content"][0]["text"])
assert stats["completed"] == 2 and stats["available_permits"] == 1
print("HTTP JSON + SSE + MCP smoke passed")
PY
