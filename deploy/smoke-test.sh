#!/usr/bin/env bash
# Checks that a running deployment works end to end.
# Usage: deploy/smoke-test.sh [base_url]   (default http://localhost:8000)
set -euo pipefail
BASE="${1:-http://localhost:8000}"
# Retries make the checks robust on the public tunnel URL, where single requests can fail
# Extra curl options can be passed in SMOKE_CURL_OPTS (e.g. a DNS-over-HTTPS resolver)
read -r -a EXTRA <<<"${SMOKE_CURL_OPTS:-}"
CURL=(curl -fs --retry 5 --retry-delay 2 --retry-all-errors --max-time 15 "${EXTRA[@]}")

echo "Waiting for $BASE/health ..."
for i in $(seq 1 60); do
  if curl -fs --max-time 10 "${EXTRA[@]}" "$BASE/health" >/dev/null; then break; fi
  if [ "$i" = 60 ]; then echo "App did not become healthy"; exit 1; fi
  sleep 2
done

echo "1/4 Health check";   HEALTH=$("${CURL[@]}" "$BASE/health"); grep -q Healthy <<<"$HEALTH"
echo "2/4 Dashboard page"; PAGE=$("${CURL[@]}" "$BASE/"); grep -qi "<html" <<<"$PAGE"

echo "3/4 Live sensor stream (WebSocket)"
# --http1.1: the WebSocket upgrade only works over HTTP/1.1 (curl would pick HTTP/2 for https)
WS_OK=0
for i in $(seq 1 5); do
  WS_OUT=$(curl -s -N --http1.1 --max-time 4 "${EXTRA[@]}" -H "Connection: Upgrade" -H "Upgrade: websocket" \
    -H "Sec-WebSocket-Version: 13" -H "Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==" \
    "$BASE/ws" | tr -d '\000' || true)
  if grep -aq '"state"' <<<"$WS_OUT"; then WS_OK=1; break; fi
  sleep 2
done
[ "$WS_OK" = 1 ] || { echo "No sensor data on /ws"; exit 1; }

echo "4/4 FHIR API returns Observations stored in the database"
for i in $(seq 1 15); do
  FHIR=$("${CURL[@]}" "$BASE/api/fhir/observation/latest" || true)
  if grep -q '"resourceType":"Observation"' <<<"$FHIR"; then
    echo "All smoke tests passed for $BASE"; exit 0
  fi
  sleep 2
done
echo "FHIR endpoint returned no Observation"; exit 1
