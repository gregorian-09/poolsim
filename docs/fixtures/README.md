# Docs Fixtures

This directory contains checked-in sample inputs used by the documentation and validation scripts.

## Files

- `cli-config.json`: primary JSON config for CLI examples, including `poolsim generate-config simulate`
- `cli-config.toml`: primary TOML config for CLI examples
- `batch.json`: JSON batch input for `poolsim batch`
- `batch.toml`: TOML batch input for `poolsim batch`
- `scenarios.json`: JSON scenario comparison input for `poolsim compare`
- `scenarios.toml`: TOML scenario comparison input for `poolsim compare`
- `budget.json`: JSON database connection budget input for `poolsim budget`
- `budget.toml`: TOML database connection budget input for `poolsim budget`
- `telemetry.json`: telemetry import body for `poolsim import telemetry`, `poolsim gate telemetry`, `poolsim guard telemetry`, `poolsim doctor telemetry`, `poolsim generate-config telemetry`, and `POST /v1/telemetry/recommend`
- `prometheus-responses.json`: offline Prometheus API response bundle for `poolsim import prometheus`, `poolsim gate prometheus`, `poolsim guard prometheus`, `poolsim doctor prometheus`, and `poolsim generate-config prometheus`
- `otlp-metrics.json`: OpenTelemetry OTLP JSON metrics payload for `poolsim import otlp`, `poolsim gate otlp`, `poolsim guard otlp`, `poolsim doctor otlp`, and `poolsim generate-config otlp`
- `telemetry-quality-open-loop.json`: complete open-loop evidence for `poolsim check telemetry-quality`
- `database-contention.json`: normalized lock, pool, latency, and database-capacity evidence for `poolsim check db-contention`
- `leak-diagnosis.json`: time-series pool telemetry for `poolsim diagnose leak` and `POST /v1/diagnose/leak`
- `telemetry.json`: recommendation input for `poolsim check pool-scale` and telemetry recommendation workflows
- `gate-policy.toml`: CI capacity-gate and deployment-guard policy for `poolsim gate` and `poolsim guard`
- `latencies.txt`: empirical latency sample file for `--samples-file`
- `web-simulate.json`: request body for `POST /v1/simulate`
- `web-evaluate.json`: request body for `POST /v1/evaluate`
- `web-sensitivity.json`: request body for `POST /v1/sensitivity`
- `web-otlp-recommend.json`: request body for `POST /v1/otlp/recommend`
- `web-ws-request.json`: initial WebSocket request body for `GET /v1/live`
- `endpoint-classification.json`: request body for `poolsim classify endpoint` and `POST /v1/classify/endpoint`
- `pooler-compatibility.json`: request body for `poolsim check pooler` and `POST /v1/check/pooler`
- `pooler-evidence.json`: input for `poolsim import pooler-evidence`
- `pgbouncer-show-pools.csv`: captured PgBouncer `SHOW POOLS` CSV input for `poolsim import pgbouncer-pools`
- `pgbouncer-timeseries-previous.json` and `pgbouncer-timeseries-current.json`: timestamped PgBouncer counter/gauge samples for `poolsim import pgbouncer-timeseries`
- `session-state-compatibility.json`: request body for `poolsim check session-state` and `POST /v1/check/session-state`
- `serverless-concurrency.json`: request body for `poolsim plan serverless` and `POST /v1/plan/serverless`
- `serverless-lifecycle.json`: request body for `poolsim plan lifecycle` and `POST /v1/plan/lifecycle`
- `proxy-capacity.json`: request body for `poolsim plan proxy` and `POST /v1/plan/proxy`
- `prisma-pool-metrics-v6.json`: Prisma v6 metrics gauges for `poolsim import pool-metrics` and `POST /v1/telemetry/pool-metrics`
- `connection-ownership.json`: request body for `poolsim graph ownership` and `POST /v1/graph/ownership`
