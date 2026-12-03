# Poolsim Web API

## Purpose

This is the exhaustive usage reference for the current `poolsim-web` surface.

It covers:

- Every REST endpoint
- The WebSocket endpoint
- Request and response payloads
- Error responses
- Embedding `poolsim-web` as an Axum router
- `AppState`, `RateLimitState`, and `build_app`

Checked-in request bodies for the documented HTTP and WebSocket examples live under `docs/fixtures/`:

- `docs/fixtures/web-simulate.json`
- `docs/fixtures/web-evaluate.json`
- `docs/fixtures/web-sensitivity.json`
- `docs/fixtures/batch.json`
- `docs/fixtures/telemetry.json`
- `docs/fixtures/prisma-pool-metrics-v6.json`
- `docs/fixtures/web-otlp-recommend.json`
- `docs/fixtures/web-ws-request.json`
- `docs/fixtures/endpoint-classification.json`
- `docs/fixtures/pooler-compatibility.json`
- `docs/fixtures/session-state-compatibility.json`
- `docs/fixtures/serverless-concurrency.json`
- `docs/fixtures/serverless-lifecycle.json`
- `docs/fixtures/proxy-capacity.json`
- `docs/fixtures/connection-ownership.json`
- `docs/fixtures/leak-diagnosis.json`

## Base Routes

Available routes:

- `GET /`: static browser UI that calls the existing REST API from the browser.

- `GET /v1/health`
- `GET /v1/models`
- `POST /v1/simulate`
- `POST /v1/evaluate`
- `POST /v1/sensitivity`
- `POST /v1/batch`
- `POST /v1/telemetry/recommend`
- `POST /v1/telemetry/pool-metrics`
- `POST /v1/otlp/recommend`
- `POST /v1/classify/endpoint`
- `POST /v1/check/pooler`
- `POST /v1/check/session-state`
- `POST /v1/plan/serverless`
- `POST /v1/plan/lifecycle`
- `POST /v1/plan/proxy`
- `POST /v1/graph/ownership`
- `POST /v1/diagnose/leak`
- `GET /v1/live` (WebSocket upgrade)

All REST request bodies are JSON.

## REST Endpoints

### `GET /v1/health`

Purpose:

- liveness check
- version exposure

Example:

```bash
curl -s http://127.0.0.1:8080/v1/health
```

Response:

```json
{
  "status": "ok",
  "version": "0.4.0"
}
```

Public response model:

- `HealthResponse.status`
- `HealthResponse.version`

### `GET /v1/models`

Purpose:

- list supported distribution models
- list supported queue models

Example:

```bash
curl -s http://127.0.0.1:8080/v1/models
```

Response:

```json
{
  "distribution_models": ["LogNormal", "Exponential", "Empirical", "Gamma"],
  "queue_models": ["MMC", "MDC"]
}
```

Public response model:

- `ModelsResponse.distribution_models`
- `ModelsResponse.queue_models`

### `POST /v1/simulate`

Purpose:

- run the full recommendation flow

Request model:

- `SimulationRequest.workload`
- `SimulationRequest.pool`
- `SimulationRequest.options`

Example:

```bash
curl -s \
  -X POST http://127.0.0.1:8080/v1/simulate \
  -H 'content-type: application/json' \
  --data @docs/fixtures/web-simulate.json
```

Response shape:

- `optimal_pool_size`
- `confidence_interval`
- `cold_start_min_pool_size`
- `utilisation_rho`
- `mean_queue_wait_ms`
- `p99_queue_wait_ms`
- `saturation`
- `sensitivity`
- `step_load_analysis`
- `warnings`

### `POST /v1/evaluate`

Purpose:

- score one fixed pool size

Request model:

- `EvaluateRequest.workload`
- `EvaluateRequest.pool_size`
- `EvaluateRequest.options`

Example:

```bash
curl -s \
  -X POST http://127.0.0.1:8080/v1/evaluate \
  -H 'content-type: application/json' \
  --data @docs/fixtures/web-evaluate.json
```

Response shape:

- `pool_size`
- `utilisation_rho`
- `mean_queue_wait_ms`
- `p99_queue_wait_ms`
- `saturation`
- `warnings`

### `POST /v1/sensitivity`

Purpose:

- generate sensitivity rows across a pool-size range

Request model:

- `SensitivityRequest.workload`
- `SensitivityRequest.pool`
- `SensitivityRequest.options`

Example:

```bash
curl -s \
  -X POST http://127.0.0.1:8080/v1/sensitivity \
  -H 'content-type: application/json' \
  --data @docs/fixtures/web-sensitivity.json
```

Response is a JSON array of sensitivity rows:

```json
[
  {
    "pool_size": 3,
    "utilisation_rho": 0.91,
    "mean_queue_wait_ms": 44.0,
    "p99_queue_wait_ms": 230.0,
    "risk": "Critical"
  }
]
```

### `POST /v1/batch`

Purpose:

- run multiple simulation requests in one call

The request body is an array of `SimulationRequest`.

Example:

```bash
curl -s \
  -X POST http://127.0.0.1:8080/v1/batch \
  -H 'content-type: application/json' \
  --data @docs/fixtures/batch.json
```

Response:

- JSON array of `SimulationReport`

### `POST /v1/classify/endpoint`

Purpose:

- classify a database endpoint as direct, pooled, proxied, edge-managed, HTTP/Data API based, or unknown
- redact credentials and secret-like query parameters
- detect workflow mismatches, such as using a transaction pooler for migrations

Request model:

- `EndpointClassificationInput.endpoint`
- `EndpointClassificationInput.provider`
- `EndpointClassificationInput.workflow`

Example:

```bash
curl -s \
  -X POST http://127.0.0.1:8080/v1/classify/endpoint \
  -H 'content-type: application/json' \
  --data @docs/fixtures/endpoint-classification.json
```

Response shape:

- `endpoint_kind`
- `provider`
- `workflow_compatible`
- `redacted_endpoint`
- `findings`
- `confidence`

### `POST /v1/check/pooler`

Purpose:

- check whether a pooler mode is compatible with application session features
- detect transaction/statement pooling risks for temporary tables, advisory locks, session variables, named prepared statements, migrations, and long-running work
- return remediation-oriented findings instead of treating poolers as magic capacity

Request model:

- `PoolerCompatibilityInput.pooler`
- `PoolerCompatibilityInput.mode`
- `PoolerCompatibilityInput.features_used`
- `PoolerCompatibilityInput.workflow`
- `PoolerCompatibilityInput.pooler_config`

Example:

```bash
curl -s \
  -X POST http://127.0.0.1:8080/v1/check/pooler \
  -H 'content-type: application/json' \
  --data @docs/fixtures/pooler-compatibility.json
```

Response shape:

- `compatible`
- `incompatible_features`
- `migration_direct_connection_required`
- `long_running_direct_connection_required`
- `findings`
- `confidence`

### `POST /v1/check/session-state`

Purpose:

- add client-aware prepared-statement and session-state guidance on top of the generic pooler compatibility check
- infer known client behavior for Prisma, node-postgres, `sqlx`, SQLAlchemy asyncpg, PostgREST, PgJDBC, generic PostgreSQL clients, and unknown clients
- report source-backed remediation for client/pooler combinations that need config changes before production use

Request model:

- `SessionStateCompatibilityInput.client`
- `SessionStateCompatibilityInput.pooler`
- `SessionStateCompatibilityInput.mode`
- `SessionStateCompatibilityInput.features_used`
- `SessionStateCompatibilityInput.workflow`
- `SessionStateCompatibilityInput.pooler_config`

Example:

```bash
curl -s \
  -X POST http://127.0.0.1:8080/v1/check/session-state \
  -H 'content-type: application/json' \
  --data @docs/fixtures/session-state-compatibility.json
```

Response shape:

- `compatible`
- `client`
- `pooler`
- `mode`
- `effective_features`
- `pooler_report`
- `client_guidance`
- `confidence`

### `POST /v1/plan/serverless`

Purpose:

- calculate serverless app-side pool footprint across concurrent execution environments
- compare direct database traffic against an effective backend connection limit
- treat external poolers conservatively until backend pooler behavior is verified
- report missing concurrency or pool-size evidence as `needs-review`

Request model:

- `ServerlessConcurrencyInput.platform`
- `ServerlessConcurrencyInput.max_concurrent_invocations`
- `ServerlessConcurrencyInput.reserved_concurrency`
- `ServerlessConcurrencyInput.app_pool_size_per_environment`
- `ServerlessConcurrencyInput.uses_external_pooler`
- `ServerlessConcurrencyInput.external_pooler`
- `ServerlessConcurrencyInput.database_backend_limit`
- `ServerlessConcurrencyInput.warm_reuse_ratio`

Example:

```bash
curl -s \
  -X POST http://127.0.0.1:8080/v1/plan/serverless \
  -H 'content-type: application/json' \
  --data @docs/fixtures/serverless-concurrency.json
```

Response shape:

- `status`
- `platform`
- `effective_concurrency`
- `worst_case_app_pool_connections`
- `direct_database_backend_upper_bound`
- `database_backend_limit`
- `uses_external_pooler`
- `external_pooler`
- `connection_churn_risk`
- `findings`
- `confidence`

### `POST /v1/plan/lifecycle`

Purpose:

- estimate active, rollout, and suspended-cleanup pool connection peaks
- estimate cold-start prefill connections created per minute
- compare the lifecycle peak with the supplied backend budget

Request model:

- `ServerlessLifecycleInput.platform`
- `ServerlessLifecycleInput.active_environments`
- `ServerlessLifecycleInput.pool_size_per_environment`
- `ServerlessLifecycleInput.prefill_connections_per_environment`
- `ServerlessLifecycleInput.deployment_overlap_environments`
- `ServerlessLifecycleInput.suspended_environments_pending_cleanup`
- `ServerlessLifecycleInput.cold_start_environments_per_minute`
- `ServerlessLifecycleInput.database_backend_limit`

Example:

```bash
curl -s \
  -X POST http://127.0.0.1:8080/v1/plan/lifecycle \
  -H 'content-type: application/json' \
  --data @docs/fixtures/serverless-lifecycle.json
```

The response includes `active_peak_connections`, `deployment_peak_connections`,
`cleanup_overlap_peak_connections`, `lifecycle_peak_connections`,
`cold_start_prefill_connections_per_minute`, `status`, and `findings`.

### `POST /v1/plan/proxy`

Estimates backend demand and transaction borrow wait under session pinning.

```bash
curl -s -X POST http://127.0.0.1:8080/v1/plan/proxy \
  -H 'content-type: application/json' \
  --data @docs/fixtures/proxy-capacity.json
```

The response includes `status`, `pinned_backend_connections`,
`shareable_backend_connections`, `total_backend_demand`,
`backend_pool_utilization`, and mean/p99 `*_borrow_wait_ms`. See
[`proxy-capacity.md`](proxy-capacity.md) for model assumptions.

### `POST /v1/graph/ownership`

Purpose:

- build a connection ownership graph from application runtime units to database backend capacity
- distinguish application pool connections from external pooler client/backend connections
- flag missing pooler backend caps, missing database limits, high pinning risk, and unsafe backend limits

Request model:

- `ConnectionOwnershipInput.service_name`
- `ConnectionOwnershipInput.runtime_units`
- `ConnectionOwnershipInput.app_pool_size_per_runtime_unit`
- `ConnectionOwnershipInput.endpoint_kind`
- `ConnectionOwnershipInput.external_pooler`
- `ConnectionOwnershipInput.pooler_client_limit`
- `ConnectionOwnershipInput.pooler_backend_limit`
- `ConnectionOwnershipInput.database_backend_limit`
- `ConnectionOwnershipInput.session_pinning_risk`

Example:

```bash
curl -s \
  -X POST http://127.0.0.1:8080/v1/graph/ownership \
  -H 'content-type: application/json' \
  --data @docs/fixtures/connection-ownership.json
```

Response shape:

- `status`
- `service_name`
- `nodes`
- `edges`
- `app_connection_upper_bound`
- `database_backend_upper_bound`
- `database_backend_limit`
- `bottleneck_layer`
- `findings`
- `confidence`

### `POST /v1/diagnose/leak`

Analyzes caller-supplied time-series pool telemetry for leak-like active
connection growth and long-held checkouts. The endpoint does not connect to a
database or inspect application code.

Request model: `poolsim_core::leak_diagnosis::LeakDiagnosisInput`, handled by
`poolsim_web::routes::diagnose::leak_handler`.

```bash
curl -s \
  -X POST http://127.0.0.1:8080/v1/diagnose/leak \
  -H 'content-type: application/json' \
  --data @docs/fixtures/leak-diagnosis.json
```

The response is a `poolsim_core::leak_diagnosis::LeakDiagnosisReport` with a
status, first-to-last connection deltas, counter-reset information, confidence,
and stable diagnostic findings. See [`leak-diagnosis.md`](leak-diagnosis.md)
for the full contract and [`schemas/leak-diagnosis.schema.json`](schemas/leak-diagnosis.schema.json)
for input validation details.

### `POST /v1/telemetry/recommend`

Purpose:

- import observed production telemetry
- evaluate the current production pool size
- compute a Poolsim recommendation from the same workload and pool bounds
- return a recommendation diff for automation or review

Request model:

- `TelemetryRecommendationRequest.telemetry`
- `TelemetryRecommendationRequest.options`

Example:

```bash
curl -s \
  -X POST http://127.0.0.1:8080/v1/telemetry/recommend \
  -H 'content-type: application/json' \
  --data @docs/fixtures/telemetry.json
```

Response model:

- `TelemetryRecommendation.service_name`
- `TelemetryRecommendation.window`
- `TelemetryRecommendation.observed_at`
- `TelemetryRecommendation.diff`

Response shape:

```json
{
  "service_name": "checkout-api",
  "window": "1h",
  "observed_at": "2026-05-15T10:00:00Z",
  "diff": {
    "current_pool_size": 8,
    "recommended_pool_size": 6,
    "pool_size_delta": -2,
    "change": "Decrease",
    "additional_connections_required": 0,
    "removable_connections": 2,
    "connection_change_percent": -25.0,
    "current_evaluation": {
      "pool_size": 8,
      "utilisation_rho": 0.65,
      "mean_queue_wait_ms": 2.0,
      "p99_queue_wait_ms": 15.0,
      "saturation": "Ok",
      "warnings": []
    },
    "recommended_report": {
      "optimal_pool_size": 6,
      "confidence_interval": [5, 7],
      "cold_start_min_pool_size": 4,
      "utilisation_rho": 0.78,
      "mean_queue_wait_ms": 4.0,
      "p99_queue_wait_ms": 25.0,
      "saturation": "Ok",
      "sensitivity": [],
      "step_load_analysis": [],
      "warnings": []
    }
  }
}
```

### `POST /v1/telemetry/pool-metrics`

Normalizes a native framework pool snapshot into connection gauges. The body
contains `source`, `metrics`, and optional `max_connections_override` fields;
use `docs/schemas/pool-metrics.schema.json` for the request contract.

```bash
curl -s -X POST http://127.0.0.1:8080/v1/telemetry/pool-metrics \
  -H 'content-type: application/json' \
  --data '{"source":"prisma-metrics-v6","metrics":{"gauges":[{"key":"prisma_pool_connections_busy","value":4},{"key":"prisma_pool_connections_idle","value":8},{"key":"prisma_client_queries_wait","value":1}]},"max_connections_override":20}'
```

See [`telemetry-adapters.md`](telemetry-adapters.md) for all source field
mappings and version limitations.

### `POST /v1/otlp/recommend`

Purpose:

- accept an OTLP JSON metrics payload directly
- map OTLP request-rate and latency percentile metrics into a Poolsim workload
- evaluate the current production pool size
- compute a Poolsim recommendation from the same sizing model used by the CLI and library

Request model:

- `OtlpRecommendationRequest.otlp`
- `OtlpRecommendationRequest.metric_names`
- `OtlpRecommendationRequest.service_name`
- `OtlpRecommendationRequest.window`
- `OtlpRecommendationRequest.observed_at`
- `OtlpRecommendationRequest.current_pool_size`
- `OtlpRecommendationRequest.pool`
- `OtlpRecommendationRequest.options`

Example:

```bash
curl -s \
  -X POST http://127.0.0.1:8080/v1/otlp/recommend \
  -H 'content-type: application/json' \
  --data @docs/fixtures/web-otlp-recommend.json
```

Default metric names:

- `poolsim.rps`
- `poolsim.latency.p50_ms`
- `poolsim.latency.p95_ms`
- `poolsim.latency.p99_ms`

Override `metric_names` when your OpenTelemetry export uses different names:

```json
{
  "metric_names": {
    "rps_metric": "http.server.request.rate",
    "p50_metric": "http.server.duration.p50_ms",
    "p95_metric": "http.server.duration.p95_ms",
    "p99_metric": "http.server.duration.p99_ms"
  }
}
```

Response model:

- `TelemetryRecommendation.service_name`
- `TelemetryRecommendation.window`
- `TelemetryRecommendation.observed_at`
- `TelemetryRecommendation.diff`

Missing OTLP metrics return HTTP `400` with code `OTLP_METRIC_NOT_FOUND`.

## Shared Payload Types

These are the request fields reused across endpoints.

### Telemetry recommendation payload

```json
{
  "telemetry": {
    "service_name": "checkout-api",
    "window": "1h",
    "observed_at": "2026-05-15T10:00:00Z",
    "current_pool_size": 8,
    "workload": {
      "requests_per_second": 180.0,
      "latency_p50_ms": 8.0,
      "latency_p95_ms": 30.0,
      "latency_p99_ms": 70.0
    },
    "pool": {
      "max_server_connections": 100,
      "connection_overhead_ms": 2.0,
      "idle_timeout_ms": 120000,
      "min_pool_size": 2,
      "max_pool_size": 20
    }
  },
  "options": {
    "iterations": 1200,
    "seed": 9,
    "distribution": "LogNormal",
    "queue_model": "MMC",
    "target_wait_p99_ms": 40.0,
    "max_acceptable_rho": 0.85
  }
}
```

### Workload payload

```json
{
  "requests_per_second": 220.0,
  "latency_p50_ms": 8.0,
  "latency_p95_ms": 32.0,
  "latency_p99_ms": 85.0,
  "raw_samples_ms": [7.0, 8.0, 10.0, 15.0],
  "step_load_profile": [
    { "time_s": 0, "requests_per_second": 180.0 },
    { "time_s": 30, "requests_per_second": 260.0 }
  ]
}
```

### Pool payload

```json
{
  "max_server_connections": 120,
  "connection_overhead_ms": 2.0,
  "idle_timeout_ms": 120000,
  "min_pool_size": 3,
  "max_pool_size": 24
}
```

The `connection_overhead_ms` field also accepts the alias:

- `connection_establishment_overhead_ms`

### Options payload

```json
{
  "iterations": 10000,
  "seed": 42,
  "distribution": "LogNormal",
  "queue_model": "MMC",
  "target_wait_p99_ms": 45.0,
  "max_acceptable_rho": 0.85
}
```

## Error Responses

The web layer maps failures to a consistent JSON shape:

```json
{
  "error": "human readable message",
  "code": "MACHINE_CODE",
  "details": null
}
```

### Common error codes

- `INVALID_JSON`
- `SIMULATION_TIMEOUT`
- `INTERNAL_JOIN_ERROR`
- `INVALID_RPS`
- `INVALID_LATENCY`
- `INVALID_LATENCY_ORDER`
- `INVALID_SAMPLES`
- `INVALID_STEP_LOAD_PROFILE`
- `INVALID_STEP_LOAD_PROFILE_ORDER`
- `INVALID_STEP_LOAD_RPS`
- `INVALID_MAX_SERVER_CONNECTIONS`
- `INVALID_CONNECTION_OVERHEAD`
- `INVALID_MIN_POOL_SIZE`
- `INVALID_POOL_RANGE`
- `POOL_EXCEEDS_SERVER_MAX`
- `INVALID_ITERATIONS`
- `INVALID_TARGET_WAIT`
- `INVALID_MAX_ACCEPTABLE_RHO`
- `INVALID_POOL_SIZE`
- `SATURATED`
- `DISTRIBUTION_ERROR`
- `SIMULATION_ERROR`

### Status mapping

- `400 Bad Request`: invalid JSON or invalid input
- `408 Request Timeout`: simulation timeout
- `422 Unprocessable Entity`: saturated queue state
- `500 Internal Server Error`: internal join/distribution/simulation failures

Example invalid-input response:

```json
{
  "error": "latency percentiles must be ordered: p50 < p95 < p99",
  "code": "INVALID_LATENCY_ORDER",
  "details": {
    "p50": 100.0,
    "p95": 50.0,
    "p99": 120.0
  }
}
```

## WebSocket API

### Route

- `GET /v1/live`

### Upgrade Behavior

The client must connect with WebSocket, then send one JSON frame as the initial request.

Accepted first frame types:

- UTF-8 text JSON
- binary frame containing UTF-8 JSON

### Initial request payload

Single simulation request:

The checked-in single-request fixture is `docs/fixtures/web-ws-request.json`.

```json
{
  "workload": {
    "requests_per_second": 180.0,
    "latency_p50_ms": 6.0,
    "latency_p95_ms": 25.0,
    "latency_p99_ms": 60.0
  },
  "pool": {
    "max_server_connections": 100,
    "connection_overhead_ms": 2.0,
    "min_pool_size": 2,
    "max_pool_size": 20
  },
  "options": {
    "iterations": 12000
  }
}
```

Batch request:

```json
[
  {
    "workload": {
      "requests_per_second": 180.0,
      "latency_p50_ms": 6.0,
      "latency_p95_ms": 25.0,
      "latency_p99_ms": 60.0
    },
    "pool": {
      "max_server_connections": 100,
      "connection_overhead_ms": 2.0,
      "min_pool_size": 2,
      "max_pool_size": 20
    },
    "options": {
      "iterations": 12000
    }
  },
  {
    "workload": {
      "requests_per_second": 260.0,
      "latency_p50_ms": 8.0,
      "latency_p95_ms": 30.0,
      "latency_p99_ms": 70.0
    },
    "pool": {
      "max_server_connections": 120,
      "connection_overhead_ms": 2.0,
      "min_pool_size": 3,
      "max_pool_size": 24
    },
    "options": {
      "iterations": 12000
    }
  }
]
```

### Tick frames

Intermediate progress frames:

```json
{
  "tick": 1000,
  "of": 10000,
  "p99_so_far_ms": 41.2,
  "optimal_so_far": 22
}
```

Batch tick frames add:

- `batch_index`
- `batch_total`

### Done frames

Single-request done frame:

```json
{
  "done": true,
  "report": {
    "optimal_pool_size": 8,
    "confidence_interval": [7, 9],
    "cold_start_min_pool_size": 6,
    "utilisation_rho": 0.74,
    "mean_queue_wait_ms": 3.2,
    "p99_queue_wait_ms": 18.0,
    "saturation": "Ok",
    "sensitivity": [],
    "step_load_analysis": [],
    "warnings": []
  }
}
```

Batch done frame:

```json
{
  "batch_done": true,
  "batch_total": 2,
  "reports": [
    {
      "optimal_pool_size": 8,
      "confidence_interval": [7, 9],
      "cold_start_min_pool_size": 6,
      "utilisation_rho": 0.74,
      "mean_queue_wait_ms": 3.2,
      "p99_queue_wait_ms": 18.0,
      "saturation": "Ok",
      "sensitivity": [],
      "step_load_analysis": [],
      "warnings": []
    }
  ]
}
```

### WebSocket error frames

Shape:

```json
{
  "error": "message",
  "code": "ERROR_CODE",
  "details": null
}
```

Possible codes include:

- `INVALID_UTF8`
- `INVALID_FRAME`
- `INVALID_JSON`
- any propagated core error code, such as `INVALID_LATENCY_ORDER`
- `SIMULATION_TIMEOUT`
- `INTERNAL_JOIN_ERROR`

Batch errors may include `batch_index`.

## Embedding `poolsim-web`

### `AppState`

Public fields:

- `simulation_timeout`
- `version`

Example:

```rust
use std::time::Duration;
use poolsim_web::state::AppState;

let state = AppState {
    simulation_timeout: Duration::from_secs(30),
    version: "0.4.0",
};

assert_eq!(state.version, "0.4.0");
```

### `RateLimitState`

Use this to configure in-memory per-IP rate limiting.

Example:

```rust
use std::time::Duration;
use poolsim_web::middleware::rate_limit::RateLimitState;

let limiter = RateLimitState::new(60, Duration::from_secs(60));
let _ = limiter;
```

### `build_app`

Use `build_app` to get the full Axum router.

```rust
use std::time::Duration;
use poolsim_web::{
    build_app,
    middleware::rate_limit::RateLimitState,
    state::AppState,
};

let state = AppState {
    simulation_timeout: Duration::from_secs(30),
    version: "0.4.0",
};

let rate_limit = RateLimitState::new(60, Duration::from_secs(60));
let app = build_app(state, rate_limit, "https://example.com,http://localhost:3000");

let _ = app;
```

Minimal same-origin setup:

```rust
use std::time::Duration;
use poolsim_web::{
    build_app,
    middleware::rate_limit::RateLimitState,
    state::AppState,
};

let app = build_app(
    AppState {
        simulation_timeout: Duration::from_secs(15),
        version: "dev",
    },
    RateLimitState::new(30, Duration::from_secs(60)),
    "",
);

let _ = app;
```

### `AppError`

`AppError` is the web-layer error type used by handlers. Most HTTP consumers see it only through serialized JSON responses, but embedder code may still handle it directly.

Variants:

- `Core`
- `InvalidJson`
- `Timeout`
- `Join`

## Operational Notes

- The web layer runs core simulation work in `spawn_blocking`.
- WebSocket progress frames are best-effort; slow clients may miss intermediate ticks.
- `POST /v1/batch` fails the whole request if any single batch item fails.
- The rate limiter is in-memory. It is process-local, not distributed.

## Browser UI

`GET /` serves a built-in HTML page for interactive sizing. The page does not introduce a separate sizing backend; it submits requests to the existing `POST /v1/simulate` endpoint and renders the JSON response in the browser.

Run the web server and open the root URL:

```bash
poolsim-web
# then open http://127.0.0.1:8080/
```

The UI is intentionally additive. Existing `/v1/*` REST routes and `GET /v1/live` WebSocket behavior are unchanged.
