#!/usr/bin/env bash
set -euo pipefail
base="${BASE_URL:-http://127.0.0.1:3001}"
: "${API_TOKEN:?set API_TOKEN}"
auth=(-H "Authorization: Bearer $API_TOKEN")
name="smoke-$(date +%s)-$$"
result=$(curl -fsS "${auth[@]}" -H 'Content-Type: application/json' -d "{\"name\":\"$name\",\"alias\":\"demo\"}" "$base/api/datasources")
id=$(python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])' <<< "$result")
trap 'curl -fsS "${auth[@]}" -X DELETE "$base/api/datasources/$id" >/dev/null || true' EXIT
curl -fsS "${auth[@]}" "$base/api/datasources/$id"
curl -fsS "${auth[@]}" -H 'Content-Type: application/json' -X PUT -d "{\"name\":\"$name-new\",\"alias\":\"demo\"}" "$base/api/datasources/$id"
curl -fsS "${auth[@]}" "$base/api/datasources?limit=5&offset=0"
curl -fsS "${auth[@]}" -X POST "$base/api/datasources/$id/test"
curl -fsS "${auth[@]}" -X DELETE "$base/api/datasources/$id"
trap - EXIT
echo "CRUD + connection test passed"
