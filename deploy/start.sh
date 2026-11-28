#!/bin/sh
# Starts the demo in its container: waits for its own FHIR server (which
# shares this container's network, so it is on 127.0.0.1), loads the 30
# made-up lab reports into it (loading again changes nothing), then serves.
# Settings come from the environment; see the README's "Run the public demo".
set -eu
for _ in $(seq 1 120); do
    curl -sf "$DEMO_FHIR_URL/metadata" >/dev/null && break
    sleep 2
done
lab-report-assistant load-made-up --url "$DEMO_FHIR_URL"
exec lab-report-assistant serve
