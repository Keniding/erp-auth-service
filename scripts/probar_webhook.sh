#!/usr/bin/env bash
SECRET="${1:-whsec_prueba}"
BODY='{"id":"evt_prueba_1","type":"checkout.session.completed"}'
T=$(date +%s)
SIG=$(printf '%s.%s' "$T" "$BODY" | openssl dgst -sha256 -hmac "$SECRET" | sed 's/^.* //')

curl -i http://localhost:8000/webhooks/stripe \
  -H "Content-Type: application/json" \
  -H "Stripe-Signature: t=$T,v1=$SIG" \
  -d "$BODY"