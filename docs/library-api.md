# Poolsim Library API

## Purpose

This document is the exhaustive usage reference for the current public `poolsim-core` API.

It covers:

- Every exported top-level function
- Every exported constant
- Every exported enum and struct in the public data model
- Every exported helper in the public submodules
- Practical usage patterns for real applications

The primary crate is `poolsim-core`.

## Import Patterns

Minimal top-level import:

```rust
use poolsim_core::{
    evaluate,
    simulate,
    sweep,
    sweep_with_options,
    DistributionModel,
    QueueModel,
    RiskLevel,
};
```

Common type import:

```rust
use poolsim_core::types::{
    EvaluationResult,
    PoolConfig,
    SaturationLevel,
    SensitivityRow,
    SimulationOptions,
    SimulationReport,
    StepLoadPoint,
    StepLoadResult,
    WorkloadConfig,
};
```

Module-oriented import:

```rust
use poolsim_core::{
    distribution, erlang, error, monte_carlo, optimizer, otlp, ownership, pool_metrics,
    pooler, proxy_capacity, sensitivity, serverless, telemetry,
};
```

Telemetry import:

```rust
use poolsim_core::telemetry::{
    recommend_from_telemetry,
    PoolRecommendationDiff,
    PoolSizeChange,
    TelemetryRecommendation,
    TelemetrySnapshot,
};
```

OTLP import:

```rust
use poolsim_core::otlp::{
    metric_value,
    workload_from_otlp_json,
    OtlpMetricNames,
    DEFAULT_P50_METRIC,
    DEFAULT_P95_METRIC,
    DEFAULT_P99_METRIC,
    DEFAULT_RPS_METRIC,
};
```

## Top-Level API

## Serverless Concurrency API

Use `poolsim_core::serverless` when a serverless or edge deployment can create many concurrent execution environments, each with its own app-side database pool.

Public helper:

- `poolsim_core::serverless::plan_serverless_concurrency`

Primary input/output types:

- `ServerlessConcurrencyInput`
- `ServerlessConcurrencyReport`

Primary enums:

- `ServerlessPlatformKind`
- `ServerlessConcurrencyStatus`

Example:

```rust
use poolsim_core::serverless::{
    plan_serverless_concurrency,
    ServerlessConcurrencyInput,
    ServerlessConcurrencyStatus,
    ServerlessPlatformKind,
};

let input = ServerlessConcurrencyInput::new(ServerlessPlatformKind::AwsLambda)
    .with_max_concurrent_invocations(120)
    .with_reserved_concurrency(80)
    .with_app_pool_size_per_environment(2)
    .with_database_backend_limit(240)
    .with_warm_reuse_ratio(0.72);

let report = plan_serverless_concurrency(&input)?;
assert_eq!(report.status, ServerlessConcurrencyStatus::Pass);
assert_eq!(report.effective_concurrency, Some(80));
assert_eq!(report.worst_case_app_pool_connections, Some(160));
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

External-pooler example:

```rust
use poolsim_core::{
    pooler::ExternalPoolerKind,
    serverless::{plan_serverless_concurrency, ServerlessConcurrencyInput, ServerlessPlatformKind},
};

let input = ServerlessConcurrencyInput::new(ServerlessPlatformKind::CloudflareWorkers)
    .with_max_concurrent_invocations(500)
    .with_app_pool_size_per_environment(1)
    .with_external_pooler(ExternalPoolerKind::CloudflareHyperdrive)
    .with_database_backend_limit(100)
    .with_warm_reuse_ratio(0.20);

let report = plan_serverless_concurrency(&input)?;
assert_eq!(report.direct_database_backend_upper_bound, None);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

## Serverless Lifecycle API

Use `poolsim_core::serverless::plan_serverless_lifecycle` to estimate active
capacity plus deployment and delayed-cleanup overlap. Cold-start prefill is
reported as connections created per minute, separately from concurrent
capacity.

```rust
use poolsim_core::serverless::{
    plan_serverless_lifecycle, ServerlessLifecycleInput, ServerlessPlatformKind,
};

let input = ServerlessLifecycleInput::new(ServerlessPlatformKind::AwsLambda)
    .with_active_environments(80)
    .with_pool_capacity(4, 2)
    .with_deployment_overlap_environments(20)
    .with_suspended_environments_pending_cleanup(10)
    .with_cold_start_environments_per_minute(30)
    .with_database_backend_limit(500);
let report = plan_serverless_lifecycle(&input)?;
assert_eq!(report.lifecycle_peak_connections, 440);
assert_eq!(report.cold_start_prefill_connections_per_minute, 60);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

## Proxy Capacity API

`poolsim_core::proxy_capacity::plan_proxy_capacity` estimates pinned backend
occupancy, unpinned transaction demand, pool utilization, and Erlang-C borrow
wait. Deserialize `ProxyCapacityInput` from JSON, or pass it from a CLI/web
adapter:

```rust
use poolsim_core::proxy_capacity::{plan_proxy_capacity, ProxyCapacityInput};

let input: ProxyCapacityInput = serde_json::from_str(
    r#"{"active_client_sessions":100,"session_pinning_ratio":0.2,
    "backend_pool_size":40,"unpinned_transactions_per_second":120.0,
    "mean_transaction_duration_ms":100.0,"client_connection_limit":120,
    "database_backend_limit":40}"#,
)?;
let report = plan_proxy_capacity(&input)?;
assert_eq!(report.pinned_backend_connections, 20);
assert_eq!(report.shareable_backend_connections, 20);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Framework Pool Metrics API

Use `poolsim_core::pool_metrics::normalize_pool_metrics` to normalize HikariCP,
node-postgres, Prisma v6, SQLAlchemy QueuePool, sqlx, or deadpool snapshots.
The source adapter keeps missing wait or maximum gauges as `None` and lowers
confidence rather than inferring values.

```rust
use poolsim_core::pool_metrics::{
    normalize_pool_metrics, PoolMetricsInput, PoolMetricsSource,
};
use serde_json::json;

let input = PoolMetricsInput::new(
    PoolMetricsSource::NodePostgres,
    json!({"totalCount": 5, "idleCount": 2, "waitingCount": 1, "options": {"max": 10}}),
);
let snapshot = normalize_pool_metrics(&input)?;
assert_eq!(snapshot.active_connections, 3);
assert_eq!(snapshot.waiting_requests, Some(1));
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

Prisma's adapter is specifically for the v6 preview metrics shape. See
[`telemetry-adapters.md`](telemetry-adapters.md) for source contracts and
limitations.

## Connection Ownership API

Use `poolsim_core::ownership` when you need to explain which layer owns connection capacity and which layer consumes real database backend connections.

Public helper:

- `poolsim_core::ownership::build_connection_ownership_graph`

Primary input/output types:

- `ConnectionOwnershipInput`
- `ConnectionOwnershipReport`
- `ConnectionOwnershipNode`
- `ConnectionOwnershipEdge`

Primary enums:

- `ConnectionLayerKind`
- `ConnectionRelationshipKind`
- `ConnectionOwnershipStatus`

Example:

```rust
use poolsim_core::{
    ownership::{
        build_connection_ownership_graph,
        ConnectionOwnershipInput,
        ConnectionOwnershipStatus,
    },
    pooler::{EndpointConnectionKind, ExternalPoolerKind},
    types::RiskLevel,
};

let input = ConnectionOwnershipInput::new()
    .with_service_name("checkout-api")
    .with_runtime_units(12)
    .with_app_pool_size_per_runtime_unit(10)
    .with_endpoint_kind(EndpointConnectionKind::DatabaseProxy)
    .with_external_pooler(ExternalPoolerKind::RdsProxy)
    .with_pooler_client_limit(1000)
    .with_pooler_backend_limit(90)
    .with_database_backend_limit(120)
    .with_session_pinning_risk(RiskLevel::Medium);

let report = build_connection_ownership_graph(&input)?;
assert_eq!(report.status, ConnectionOwnershipStatus::Complete);
assert_eq!(report.app_connection_upper_bound, Some(120));
assert_eq!(report.database_backend_upper_bound, Some(90));
assert!(report.nodes.iter().any(|node| node.id == "pooler-backend"));
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

## Pooler And Endpoint API

Use `poolsim_core::pooler` when you need to classify database endpoints or check whether an external pooler mode is safe for the session features used by an application.

Public helpers:

- `poolsim_core::pooler::classify_endpoint`
- `poolsim_core::pooler::check_pooler_compatibility`
- `poolsim_core::pooler::analyze_session_state_compatibility`
- `poolsim_core::pooler::summarize_pooler_evidence`
- `poolsim_core::pooler::parse_pgbouncer_show_pools`
- `poolsim_core::pooler::summarize_pgbouncer_show_pools`
- `poolsim_core::pooler::diagnose_downstream_pooler`
- `poolsim_core::pooler::redact_endpoint`

Primary input/output types:

- `EndpointClassificationInput`
- `EndpointClassificationReport`
- `PoolerCompatibilityInput`
- `PoolerCompatibilityReport`
- `PoolerConfigSnapshot`
- `SessionStateCompatibilityInput`
- `SessionStateCompatibilityReport`
- `ClientCompatibilityGuidance`
- `PoolerEvidenceSnapshot`
- `PoolerEvidenceReport`
- `PgbouncerPoolRow`
- `PgbouncerShowPoolsSnapshot`
- `ApplicationPoolEvidence`
- `DownstreamPoolerDiagnosisInput`
- `DownstreamPoolerDiagnosisReport`
- `PoolerFinding`

Primary enums:

- `EndpointProviderKind`
- `EndpointConnectionKind`
- `DatabaseWorkflowKind`
- `ExternalPoolerKind`
- `MultiplexingMode`
- `SessionSemanticFeature`
- `ClientLibraryKind`
- `PoolerEvidenceStatus`
- `DownstreamPoolerDiagnosisStatus`
- `CompatibilityDecision`
- `EvidenceConfidence`

Endpoint classification example:

```rust
use poolsim_core::pooler::{
    classify_endpoint,
    DatabaseWorkflowKind,
    EndpointClassificationInput,
    EndpointConnectionKind,
};

let report = classify_endpoint(
    &EndpointClassificationInput::new(
        "postgres://user:secret@aws-0-us.pooler.supabase.com:6543/postgres?password=secret",
    )
    .with_workflow(DatabaseWorkflowKind::Migration),
);

assert_eq!(report.endpoint_kind, EndpointConnectionKind::TransactionPooler);
assert_eq!(report.workflow_compatible, Some(false));
assert!(report.redacted_endpoint.contains("<redacted>"));
```

Pooler compatibility example:

```rust
use poolsim_core::pooler::{
    check_pooler_compatibility,
    CompatibilityDecision,
    ExternalPoolerKind,
    MultiplexingMode,
    PoolerCompatibilityInput,
    SessionSemanticFeature,
};

let report = check_pooler_compatibility(
    &PoolerCompatibilityInput::new(
        ExternalPoolerKind::PgBouncer,
        MultiplexingMode::Transaction,
    )
    .with_features(vec![
        SessionSemanticFeature::TemporaryTables,
        SessionSemanticFeature::AdvisoryLocks,
    ]),
);

assert_eq!(report.compatible, CompatibilityDecision::Incompatible);
assert_eq!(report.incompatible_features.len(), 2);
```

Prepared-statement evidence example:

```rust
use poolsim_core::pooler::{
    check_pooler_compatibility,
    CompatibilityDecision,
    ExternalPoolerKind,
    MultiplexingMode,
    PoolerCompatibilityInput,
    PoolerConfigSnapshot,
    SessionSemanticFeature,
};

let report = check_pooler_compatibility(
    &PoolerCompatibilityInput::new(
        ExternalPoolerKind::PgBouncer,
        MultiplexingMode::Transaction,
    )
    .with_features(vec![SessionSemanticFeature::PreparedStatements])
    .with_pooler_config(PoolerConfigSnapshot::new().with_max_prepared_statements(100)),
);

assert_eq!(report.compatible, CompatibilityDecision::Compatible);
```

Client-aware session-state example:

```rust
use poolsim_core::pooler::{
    analyze_session_state_compatibility,
    ClientLibraryKind,
    CompatibilityDecision,
    ExternalPoolerKind,
    MultiplexingMode,
    PoolerConfigSnapshot,
    SessionSemanticFeature,
    SessionStateCompatibilityInput,
};

let report = analyze_session_state_compatibility(
    &SessionStateCompatibilityInput::new(
        ClientLibraryKind::Sqlx,
        ExternalPoolerKind::PgBouncer,
        MultiplexingMode::Transaction,
    )
    .with_features(vec![SessionSemanticFeature::PreparedStatements])
    .with_pooler_config(PoolerConfigSnapshot::new().with_max_prepared_statements(100)),
);

assert_ne!(report.compatible, CompatibilityDecision::Incompatible);
assert_eq!(report.pooler_report.compatible, CompatibilityDecision::Compatible);
assert!(!report.client_guidance.is_empty());
```

Pooler evidence example:

```rust
use poolsim_core::pooler::{
    summarize_pooler_evidence,
    ExternalPoolerKind,
    MultiplexingMode,
    PoolerEvidenceSnapshot,
    PoolerEvidenceStatus,
};

let report = summarize_pooler_evidence(
    &PoolerEvidenceSnapshot::new(
        ExternalPoolerKind::PgBouncer,
        MultiplexingMode::Transaction,
    )
    .with_client_active(42)
    .with_client_waiting(0)
    .with_server_active(8)
    .with_server_idle(7)
    .with_pooler_client_limit(500)
    .with_pooler_backend_limit(30),
);

assert_eq!(report.status, PoolerEvidenceStatus::Healthy);
assert_eq!(report.observed_backend_connections, Some(15));
```

PgBouncer `SHOW POOLS` import example:

```rust
use poolsim_core::pooler::{
    parse_pgbouncer_show_pools,
    summarize_pgbouncer_show_pools,
    PgbouncerShowPoolsSnapshot,
    PoolerEvidenceStatus,
};

let capture = "database,user,cl_active,cl_waiting,sv_active,sv_idle,pool_mode\ncheckout,web,42,0,8,7,transaction\n";
let rows = parse_pgbouncer_show_pools(capture)?;
let report = summarize_pgbouncer_show_pools(
    &PgbouncerShowPoolsSnapshot::new(rows)
        .with_label("checkout-prod")
        .with_pooler_client_limit(500)
        .with_pooler_backend_limit(30),
)?;

assert_eq!(report.status, PoolerEvidenceStatus::Healthy);
assert_eq!(report.observed_client_connections, Some(42));
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

Important rule:

- External poolers are not magic capacity.
- Always identify endpoint kind, multiplexing mode, session-pinning risks, workflow compatibility, and real backend limits before trusting a pool-size recommendation.

## OTLP API

Use `poolsim_core::otlp` when production metrics are available as OpenTelemetry OTLP-style JSON and you want to convert them into a `WorkloadConfig` without duplicating metric traversal logic.

Public OTLP helpers:

- `poolsim_core::otlp::DEFAULT_RPS_METRIC`
- `poolsim_core::otlp::DEFAULT_P50_METRIC`
- `poolsim_core::otlp::DEFAULT_P95_METRIC`
- `poolsim_core::otlp::DEFAULT_P99_METRIC`
- `poolsim_core::otlp::OtlpMetricNames`
- `poolsim_core::otlp::metric_value`
- `poolsim_core::otlp::workload_from_otlp_json`

```rust
use poolsim_core::{
    otlp::{workload_from_otlp_json, OtlpMetricNames},
    telemetry::{recommend_from_telemetry, TelemetrySnapshot},
    types::{PoolConfig, SimulationOptions},
};

let payload = serde_json::json!({
    "resourceMetrics": [{
        "scopeMetrics": [{
            "metrics": [
                {"name": "poolsim.rps", "sum": {"dataPoints": [{"asDouble": 180.0}]}},
                {"name": "poolsim.latency.p50_ms", "gauge": {"dataPoints": [{"asDouble": 8.0}]}},
                {"name": "poolsim.latency.p95_ms", "gauge": {"dataPoints": [{"asDouble": 30.0}]}},
                {"name": "poolsim.latency.p99_ms", "gauge": {"dataPoints": [{"asDouble": 70.0}]}}
            ]
        }]
    }]
});

let workload = workload_from_otlp_json(&payload, &OtlpMetricNames::default())?;
let snapshot = TelemetrySnapshot {
    service_name: Some("checkout-api".to_string()),
    window: Some("5m".to_string()),
    observed_at: None,
    current_pool_size: 8,
    workload,
    pool: PoolConfig {
        max_server_connections: 100,
        connection_overhead_ms: 2.0,
        idle_timeout_ms: None,
        min_pool_size: 2,
        max_pool_size: 20,
    },
};

let recommendation = recommend_from_telemetry(&snapshot, &SimulationOptions::default())?;
assert!(recommendation.diff.recommended_pool_size >= 2);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

Use `metric_value` when you need a single named metric:

```rust
use poolsim_core::otlp::metric_value;

let payload = serde_json::json!({
    "metrics": [
        {"name": "poolsim.rps", "sum": {"dataPoints": [{"asDouble": 180.0}]}}
    ]
});

let rps = metric_value(&payload, "poolsim.rps")?;
assert_eq!(rps, 180.0);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

`OtlpMetricNames` can be customized when your telemetry pipeline uses different names:

```rust
use poolsim_core::otlp::OtlpMetricNames;

let names = OtlpMetricNames {
    rps_metric: "http.server.request.rate".to_string(),
    p50_metric: "http.server.duration.p50_ms".to_string(),
    p95_metric: "http.server.duration.p95_ms".to_string(),
    p99_metric: "http.server.duration.p99_ms".to_string(),
};
assert_eq!(names.rps_metric, "http.server.request.rate");
```

## Telemetry API

Use `poolsim_core::telemetry` when production metrics have already been reduced to workload percentiles, request rate, current pool size, and pool bounds.

The telemetry API is intentionally layered on top of the existing sizing functions:

- `poolsim_core::telemetry::TelemetrySnapshot` stores imported production telemetry.
- `poolsim_core::telemetry::TelemetrySnapshot::validate` validates the telemetry, workload, pool, and current setting.
- `poolsim_core::telemetry::recommend_from_telemetry` calls the same `evaluate` and `simulate` paths used elsewhere.
- `poolsim_core::telemetry::TelemetryRecommendation` is the top-level output.
- `poolsim_core::telemetry::PoolRecommendationDiff` compares current production settings with the computed recommendation.
- `poolsim_core::telemetry::PoolRecommendationDiff::worst_saturation` returns the worst saturation state across current and recommended results.
- `poolsim_core::telemetry::PoolSizeChange` is the machine-readable change direction.

```rust
use poolsim_core::{
    telemetry::{recommend_from_telemetry, PoolSizeChange, TelemetrySnapshot},
    types::{PoolConfig, SimulationOptions, WorkloadConfig},
};

let snapshot = TelemetrySnapshot {
    service_name: Some("checkout-api".to_string()),
    window: Some("1h".to_string()),
    observed_at: Some("2026-05-15T10:00:00Z".to_string()),
    current_pool_size: 8,
    workload: WorkloadConfig {
        requests_per_second: 180.0,
        latency_p50_ms: 8.0,
        latency_p95_ms: 30.0,
        latency_p99_ms: 70.0,
        raw_samples_ms: None,
        step_load_profile: None,
    },
    pool: PoolConfig {
        max_server_connections: 100,
        connection_overhead_ms: 2.0,
        idle_timeout_ms: Some(120_000),
        min_pool_size: 2,
        max_pool_size: 20,
    },
};

snapshot.validate()?;

let recommendation = recommend_from_telemetry(&snapshot, &SimulationOptions::default())?;

match recommendation.diff.change {
    PoolSizeChange::Increase => {
        assert!(recommendation.diff.additional_connections_required > 0);
    }
    PoolSizeChange::Decrease => {
        assert!(recommendation.diff.removable_connections > 0);
    }
    PoolSizeChange::Keep => {
        assert_eq!(recommendation.diff.pool_size_delta, 0);
    }
}

let _worst = recommendation.diff.worst_saturation();
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

`PoolRecommendationDiff.connection_change_percent` is signed:

- positive means the recommendation needs more connections
- negative means the recommendation can use fewer connections
- zero means the current and recommended settings match

### `simulate`

Use `simulate` when you want the full recommendation flow:

- validation
- latency fitting
- Monte Carlo optimization
- confidence interval
- sensitivity surface
- cold-start recommendation
- optional step-load analysis

```rust
use poolsim_core::{
    simulate,
    types::{PoolConfig, SimulationOptions, WorkloadConfig},
};

let workload = WorkloadConfig {
    requests_per_second: 220.0,
    latency_p50_ms: 8.0,
    latency_p95_ms: 32.0,
    latency_p99_ms: 85.0,
    raw_samples_ms: None,
    step_load_profile: None,
};

let pool = PoolConfig {
    max_server_connections: 120,
    connection_overhead_ms: 2.0,
    idle_timeout_ms: None,
    min_pool_size: 3,
    max_pool_size: 24,
};

let options = SimulationOptions::default();
let report = simulate(&workload, &pool, &options)?;

assert!(report.optimal_pool_size >= pool.min_pool_size);
assert!(report.optimal_pool_size <= pool.max_pool_size);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

Simulation with explicit options:

```rust
use poolsim_core::{
    simulate,
    DistributionModel,
    QueueModel,
    types::{PoolConfig, SimulationOptions, WorkloadConfig},
};

let workload = WorkloadConfig {
    requests_per_second: 350.0,
    latency_p50_ms: 10.0,
    latency_p95_ms: 40.0,
    latency_p99_ms: 100.0,
    raw_samples_ms: None,
    step_load_profile: None,
};

let pool = PoolConfig {
    max_server_connections: 180,
    connection_overhead_ms: 3.0,
    idle_timeout_ms: Some(120_000),
    min_pool_size: 4,
    max_pool_size: 40,
};

let options = SimulationOptions {
    iterations: 12_000,
    seed: Some(7),
    distribution: DistributionModel::Gamma,
    queue_model: QueueModel::MMC,
    target_wait_p99_ms: 60.0,
    max_acceptable_rho: 0.82,
};

let report = simulate(&workload, &pool, &options)?;
assert!(report.mean_queue_wait_ms >= 0.0);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

Simulation with step-load analysis:

```rust
use poolsim_core::{
    simulate,
    types::{PoolConfig, SimulationOptions, StepLoadPoint, WorkloadConfig},
};

let workload = WorkloadConfig {
    requests_per_second: 180.0,
    latency_p50_ms: 7.0,
    latency_p95_ms: 25.0,
    latency_p99_ms: 60.0,
    raw_samples_ms: None,
    step_load_profile: Some(vec![
        StepLoadPoint { time_s: 0, requests_per_second: 180.0 },
        StepLoadPoint { time_s: 30, requests_per_second: 260.0 },
        StepLoadPoint { time_s: 60, requests_per_second: 310.0 },
    ]),
};

let pool = PoolConfig {
    max_server_connections: 150,
    connection_overhead_ms: 2.0,
    idle_timeout_ms: None,
    min_pool_size: 3,
    max_pool_size: 30,
};

let report = simulate(&workload, &pool, &SimulationOptions::default())?;
assert_eq!(report.step_load_analysis.len(), 3);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

### `evaluate`

Use `evaluate` when the pool size is already chosen and you want to score it.

```rust
use poolsim_core::{
    evaluate,
    types::{SimulationOptions, WorkloadConfig},
};

let workload = WorkloadConfig {
    requests_per_second: 240.0,
    latency_p50_ms: 8.0,
    latency_p95_ms: 30.0,
    latency_p99_ms: 80.0,
    raw_samples_ms: None,
    step_load_profile: None,
};

let result = evaluate(&workload, 10, &SimulationOptions::default())?;
assert_eq!(result.pool_size, 10);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

### `sweep`

Use `sweep` for a default sensitivity run across the configured pool range.

```rust
use poolsim_core::{
    sweep,
    types::{PoolConfig, WorkloadConfig},
};

let workload = WorkloadConfig {
    requests_per_second: 200.0,
    latency_p50_ms: 8.0,
    latency_p95_ms: 30.0,
    latency_p99_ms: 70.0,
    raw_samples_ms: None,
    step_load_profile: None,
};

let pool = PoolConfig {
    max_server_connections: 100,
    connection_overhead_ms: 2.0,
    idle_timeout_ms: None,
    min_pool_size: 2,
    max_pool_size: 12,
};

let rows = sweep(&workload, &pool)?;
assert_eq!(rows.len(), 11);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

### `sweep_with_options`

Use `sweep_with_options` when the default risk threshold or model is not enough.

```rust
use poolsim_core::{
    sweep_with_options,
    DistributionModel,
    QueueModel,
    types::{PoolConfig, SimulationOptions, WorkloadConfig},
};

let workload = WorkloadConfig {
    requests_per_second: 260.0,
    latency_p50_ms: 9.0,
    latency_p95_ms: 35.0,
    latency_p99_ms: 90.0,
    raw_samples_ms: None,
    step_load_profile: None,
};

let pool = PoolConfig {
    max_server_connections: 120,
    connection_overhead_ms: 2.0,
    idle_timeout_ms: None,
    min_pool_size: 3,
    max_pool_size: 20,
};

let options = SimulationOptions {
    distribution: DistributionModel::LogNormal,
    queue_model: QueueModel::MDC,
    target_wait_p99_ms: 45.0,
    ..SimulationOptions::default()
};

let rows = sweep_with_options(&workload, &pool, &options)?;
assert!(!rows.is_empty());
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

### Re-exported enums

The crate root re-exports:

- `DistributionModel`
- `QueueModel`
- `RiskLevel`

This lets you write:

```rust
use poolsim_core::{DistributionModel, QueueModel, RiskLevel};

let model = DistributionModel::Gamma;
let queue = QueueModel::MDC;
let risk = RiskLevel::High;

assert!(matches!(model, DistributionModel::Gamma));
assert!(matches!(queue, QueueModel::MDC));
assert!(matches!(risk, RiskLevel::High));
```

### Constants

`MIN_FULL_SIMULATION_ITERATIONS` is the full-simulation floor.

```rust
use poolsim_core::MIN_FULL_SIMULATION_ITERATIONS;

assert_eq!(MIN_FULL_SIMULATION_ITERATIONS, 10_000);
```

`PERFORMANCE_CONTRACT_WARNING` is the standard warning text emitted by the helper.

```rust
use poolsim_core::PERFORMANCE_CONTRACT_WARNING;

assert!(PERFORMANCE_CONTRACT_WARNING.contains("performance contract"));
```

### `emit_performance_contract_warning`

Use this helper when benchmarking or wrapping the library in a service layer that wants a standardized warning string.

```rust
use poolsim_core::emit_performance_contract_warning;

emit_performance_contract_warning(250, 200);
emit_performance_contract_warning(150, 200);
```

## `types` Module

### `DistributionModel`

Available values:

- `LogNormal`
- `Exponential`
- `Empirical`
- `Gamma`

Example:

```rust
use poolsim_core::types::DistributionModel;

let default_model = DistributionModel::LogNormal;
let sample_driven = DistributionModel::Empirical;

assert!(matches!(default_model, DistributionModel::LogNormal));
assert!(matches!(sample_driven, DistributionModel::Empirical));
```

### `QueueModel`

Available values:

- `MMC`
- `MDC`

Example:

```rust
use poolsim_core::types::QueueModel;

let queue_model = QueueModel::MMC;
assert!(matches!(queue_model, QueueModel::MMC));
```

### `RiskLevel`

Used in sensitivity rows:

- `Low`
- `Medium`
- `High`
- `Critical`

```rust
use poolsim_core::types::RiskLevel;

let risk = RiskLevel::Critical;
assert!(risk >= RiskLevel::High);
```

### `SaturationLevel`

Used in reports and evaluation output:

- `Ok`
- `Warning`
- `Critical`

Example:

```rust
use poolsim_core::types::SaturationLevel;

assert_eq!(SaturationLevel::from_rho(0.70), SaturationLevel::Ok);
assert_eq!(SaturationLevel::from_rho(0.86), SaturationLevel::Warning);
assert_eq!(SaturationLevel::from_rho(0.96), SaturationLevel::Critical);
```

### `WorkloadConfig`

Fields:

- `requests_per_second`
- `latency_p50_ms`
- `latency_p95_ms`
- `latency_p99_ms`
- `raw_samples_ms`
- `step_load_profile`

Minimal percentile-based workload:

```rust
use poolsim_core::types::WorkloadConfig;

let workload = WorkloadConfig {
    requests_per_second: 220.0,
    latency_p50_ms: 8.0,
    latency_p95_ms: 32.0,
    latency_p99_ms: 85.0,
    raw_samples_ms: None,
    step_load_profile: None,
};

workload.validate()?;
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

Empirical-sample workload:

```rust
use poolsim_core::types::WorkloadConfig;

let workload = WorkloadConfig {
    requests_per_second: 220.0,
    latency_p50_ms: 8.0,
    latency_p95_ms: 32.0,
    latency_p99_ms: 85.0,
    raw_samples_ms: Some(vec![6.5, 7.8, 9.1, 10.2, 12.0]),
    step_load_profile: None,
};

workload.validate()?;
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

### `StepLoadPoint`

Use `StepLoadPoint` when modeling traffic changes over time.

```rust
use poolsim_core::types::StepLoadPoint;

let point = StepLoadPoint {
    time_s: 30,
    requests_per_second: 260.0,
};

point.validate()?;
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

### `PoolConfig`

Fields:

- `max_server_connections`
- `connection_overhead_ms`
- `idle_timeout_ms`
- `min_pool_size`
- `max_pool_size`

Example:

```rust
use poolsim_core::types::PoolConfig;

let pool = PoolConfig {
    max_server_connections: 100,
    connection_overhead_ms: 2.0,
    idle_timeout_ms: Some(120_000),
    min_pool_size: 2,
    max_pool_size: 20,
};

pool.validate()?;
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

### `SimulationOptions`

Fields:

- `iterations`
- `seed`
- `distribution`
- `queue_model`
- `target_wait_p99_ms`
- `max_acceptable_rho`

Defaults:

```rust
use poolsim_core::types::{DistributionModel, QueueModel, SimulationOptions};

let options = SimulationOptions::default();
assert_eq!(options.iterations, 10_000);
assert_eq!(options.distribution, DistributionModel::LogNormal);
assert_eq!(options.queue_model, QueueModel::MMC);
assert_eq!(options.target_wait_p99_ms, 50.0);
assert_eq!(options.max_acceptable_rho, 0.85);
```

Explicit tuning:

```rust
use poolsim_core::types::{DistributionModel, QueueModel, SimulationOptions};

let options = SimulationOptions {
    iterations: 20_000,
    seed: Some(42),
    distribution: DistributionModel::Gamma,
    queue_model: QueueModel::MDC,
    target_wait_p99_ms: 40.0,
    max_acceptable_rho: 0.80,
};

options.validate()?;
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

### `SensitivityRow`

Returned by sweep operations:

```rust
use poolsim_core::types::{RiskLevel, SensitivityRow};

let row = SensitivityRow {
    pool_size: 8,
    utilisation_rho: 0.74,
    mean_queue_wait_ms: 3.2,
    p99_queue_wait_ms: 18.0,
    risk: RiskLevel::Low,
};

assert_eq!(row.pool_size, 8);
```

### `SimulationReport`

Returned by `simulate`:

```rust
use poolsim_core::types::{RiskLevel, SaturationLevel, SensitivityRow, SimulationReport, StepLoadResult};

let report = SimulationReport {
    optimal_pool_size: 8,
    confidence_interval: (7, 9),
    cold_start_min_pool_size: 6,
    utilisation_rho: 0.74,
    mean_queue_wait_ms: 3.2,
    p99_queue_wait_ms: 18.0,
    saturation: SaturationLevel::Ok,
    sensitivity: vec![SensitivityRow {
        pool_size: 8,
        utilisation_rho: 0.74,
        mean_queue_wait_ms: 3.2,
        p99_queue_wait_ms: 18.0,
        risk: RiskLevel::Low,
    }],
    step_load_analysis: vec![StepLoadResult {
        time_s: 0,
        requests_per_second: 180.0,
        utilisation_rho: 0.71,
        p99_queue_wait_ms: 16.0,
        saturation: SaturationLevel::Ok,
    }],
    warnings: vec![],
};

assert_eq!(report.confidence_interval, (7, 9));
```

### `EvaluationResult`

Returned by `evaluate`:

```rust
use poolsim_core::types::{EvaluationResult, SaturationLevel};

let result = EvaluationResult {
    pool_size: 10,
    utilisation_rho: 0.79,
    mean_queue_wait_ms: 4.1,
    p99_queue_wait_ms: 22.0,
    saturation: SaturationLevel::Ok,
    warnings: vec![],
};

assert_eq!(result.pool_size, 10);
```

### `StepLoadResult`

Returned inside `SimulationReport.step_load_analysis`:

```rust
use poolsim_core::types::{SaturationLevel, StepLoadResult};

let row = StepLoadResult {
    time_s: 30,
    requests_per_second: 260.0,
    utilisation_rho: 0.88,
    p99_queue_wait_ms: 42.0,
    saturation: SaturationLevel::Warning,
};

assert_eq!(row.time_s, 30);
```

## `error` Module

### `PoolsimError`

Variants:

- `InvalidInput`
- `Saturated`
- `Distribution`
- `Simulation`

Build a standard invalid-input error:

```rust
use poolsim_core::error::PoolsimError;

let err = PoolsimError::invalid_input(
    "INVALID_RPS",
    "requests_per_second must be greater than 0",
    None,
);

assert_eq!(err.code(), "INVALID_RPS");
assert!(err.details().is_none());
```

Inspect code and details:

```rust
use poolsim_core::error::PoolsimError;
use serde_json::json;

let err = PoolsimError::invalid_input(
    "INVALID_LATENCY_ORDER",
    "p50 < p95 < p99 is required",
    Some(json!({"p50": 100.0, "p95": 50.0, "p99": 120.0})),
);

assert_eq!(err.code(), "INVALID_LATENCY_ORDER");
assert!(err.details().is_some());
```

## `distribution` Module

### `EmpiricalCdf`

`EmpiricalCdf` is exposed as part of `LatencyDistribution::Empirical`, but normal callers usually do not construct it directly. The public workflow is to call `LatencyDistribution::fit` with `raw_samples_ms`.

### `LatencyDistribution`

Variants:

- `LogNormal { mu, sigma }`
- `Exponential { mean_ms }`
- `Empirical(EmpiricalCdf)`
- `Gamma { shape, scale }`

Fit from workload:

```rust
use poolsim_core::{
    distribution::LatencyDistribution,
    types::{DistributionModel, WorkloadConfig},
};

let workload = WorkloadConfig {
    requests_per_second: 180.0,
    latency_p50_ms: 6.0,
    latency_p95_ms: 25.0,
    latency_p99_ms: 60.0,
    raw_samples_ms: None,
    step_load_profile: None,
};

let dist = LatencyDistribution::fit(&workload, DistributionModel::LogNormal)?;
assert!(dist.mean_ms() > 0.0);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

Fit empirical model:

```rust
use poolsim_core::{
    distribution::LatencyDistribution,
    types::{DistributionModel, WorkloadConfig},
};

let workload = WorkloadConfig {
    requests_per_second: 180.0,
    latency_p50_ms: 6.0,
    latency_p95_ms: 25.0,
    latency_p99_ms: 60.0,
    raw_samples_ms: Some(vec![5.0, 6.0, 7.5, 9.0, 10.0, 15.0]),
    step_load_profile: None,
};

let dist = LatencyDistribution::fit(&workload, DistributionModel::Empirical)?;
let p95 = dist.percentile_ms(0.95)?;
assert!(p95 > 0.0);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

Sample from the fitted distribution:

```rust
use poolsim_core::{
    distribution::LatencyDistribution,
    types::{DistributionModel, WorkloadConfig},
};
use rand::{rngs::StdRng, SeedableRng};

let workload = WorkloadConfig {
    requests_per_second: 180.0,
    latency_p50_ms: 6.0,
    latency_p95_ms: 25.0,
    latency_p99_ms: 60.0,
    raw_samples_ms: None,
    step_load_profile: None,
};

let dist = LatencyDistribution::fit(&workload, DistributionModel::LogNormal)?;
let mut rng = StdRng::seed_from_u64(42);
let sample = dist.sample_ms(&mut rng);
assert!(sample > 0.0);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

Read a percentile:

```rust
use poolsim_core::{
    distribution::LatencyDistribution,
    types::{DistributionModel, WorkloadConfig},
};

let workload = WorkloadConfig {
    requests_per_second: 180.0,
    latency_p50_ms: 6.0,
    latency_p95_ms: 25.0,
    latency_p99_ms: 60.0,
    raw_samples_ms: None,
    step_load_profile: None,
};

let dist = LatencyDistribution::fit(&workload, DistributionModel::Gamma)?;
let p99 = dist.percentile_ms(0.99)?;
assert!(p99 >= 0.0);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

## `erlang` Module

### `utilisation`

```rust
use poolsim_core::erlang::utilisation;

let rho = utilisation(120.0, 20.0, 8);
assert!(rho > 0.0);
```

### `erlang_c`

```rust
use poolsim_core::erlang::erlang_c;

let p_wait = erlang_c(8.0, 1.0, 10)?;
assert!(p_wait >= 0.0);
assert!(p_wait <= 1.0);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

### `mean_queue_wait_ms`

```rust
use poolsim_core::erlang::mean_queue_wait_ms;

let mean_wait_ms = mean_queue_wait_ms(8.0, 1.0, 10)?;
assert!(mean_wait_ms >= 0.0);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

### `queue_wait_percentile_ms`

```rust
use poolsim_core::erlang::queue_wait_percentile_ms;

let p99_wait_ms = queue_wait_percentile_ms(8.0, 1.0, 10, 0.99)?;
assert!(p99_wait_ms >= 0.0);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

## `monte_carlo` Module

### `MonteCarloResult`

Fields:

- `wait_times_ms`
- `p50`
- `p95`
- `p99`
- `mean`

### `run`

Use this when you want raw queue-wait samples plus summary statistics for one fixed pool size.

```rust
use poolsim_core::{
    distribution::LatencyDistribution,
    monte_carlo::run,
    types::{DistributionModel, SimulationOptions, WorkloadConfig},
};

let workload = WorkloadConfig {
    requests_per_second: 200.0,
    latency_p50_ms: 8.0,
    latency_p95_ms: 30.0,
    latency_p99_ms: 70.0,
    raw_samples_ms: None,
    step_load_profile: None,
};

let dist = LatencyDistribution::fit(&workload, DistributionModel::LogNormal)?;
let result = run(&workload, 8, &dist, &SimulationOptions::default())?;

assert!(result.p99 >= result.p95);
assert!(!result.wait_times_ms.is_empty());
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

## `optimizer` Module

### `OptimalResult`

Fields:

- `pool_size`
- `confidence_interval`
- `utilisation_rho`
- `mean_queue_wait_ms`
- `p99_queue_wait_ms`
- `warnings`

### `find_optimal`

Use this when you want the optimizer only, without the top-level report assembly.

```rust
use poolsim_core::{
    distribution::LatencyDistribution,
    optimizer::find_optimal,
    types::{DistributionModel, PoolConfig, SimulationOptions, WorkloadConfig},
};

let workload = WorkloadConfig {
    requests_per_second: 200.0,
    latency_p50_ms: 8.0,
    latency_p95_ms: 30.0,
    latency_p99_ms: 70.0,
    raw_samples_ms: None,
    step_load_profile: None,
};

let pool = PoolConfig {
    max_server_connections: 100,
    connection_overhead_ms: 2.0,
    idle_timeout_ms: None,
    min_pool_size: 2,
    max_pool_size: 16,
};

let dist = LatencyDistribution::fit(&workload, DistributionModel::LogNormal)?;
let optimal = find_optimal(&workload, &pool, &dist, &SimulationOptions::default())?;

assert!(optimal.pool_size >= pool.min_pool_size);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

## `sensitivity` Module

### `sweep`

```rust
use poolsim_core::{
    sensitivity,
    types::{PoolConfig, WorkloadConfig},
};

let workload = WorkloadConfig {
    requests_per_second: 190.0,
    latency_p50_ms: 7.0,
    latency_p95_ms: 26.0,
    latency_p99_ms: 65.0,
    raw_samples_ms: None,
    step_load_profile: None,
};

let pool = PoolConfig {
    max_server_connections: 100,
    connection_overhead_ms: 2.0,
    idle_timeout_ms: None,
    min_pool_size: 2,
    max_pool_size: 12,
};

let rows = sensitivity::sweep(&workload, &pool)?;
assert_eq!(rows.first().unwrap().pool_size, 2);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

### `sweep_with_target`

```rust
use poolsim_core::{
    sensitivity,
    types::{PoolConfig, WorkloadConfig},
};

let workload = WorkloadConfig {
    requests_per_second: 190.0,
    latency_p50_ms: 7.0,
    latency_p95_ms: 26.0,
    latency_p99_ms: 65.0,
    raw_samples_ms: None,
    step_load_profile: None,
};

let pool = PoolConfig {
    max_server_connections: 100,
    connection_overhead_ms: 2.0,
    idle_timeout_ms: None,
    min_pool_size: 2,
    max_pool_size: 12,
};

let rows = sensitivity::sweep_with_target(&workload, &pool, 35.0)?;
assert!(!rows.is_empty());
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

### `sweep_with_target_and_model`

```rust
use poolsim_core::{
    sensitivity,
    QueueModel,
    types::{PoolConfig, WorkloadConfig},
};

let workload = WorkloadConfig {
    requests_per_second: 190.0,
    latency_p50_ms: 7.0,
    latency_p95_ms: 26.0,
    latency_p99_ms: 65.0,
    raw_samples_ms: None,
    step_load_profile: None,
};

let pool = PoolConfig {
    max_server_connections: 100,
    connection_overhead_ms: 2.0,
    idle_timeout_ms: None,
    min_pool_size: 2,
    max_pool_size: 12,
};

let rows = sensitivity::sweep_with_target_and_model(&workload, &pool, 40.0, QueueModel::MDC)?;
assert!(!rows.is_empty());
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

### `sweep_with_options`

```rust
use poolsim_core::{
    sensitivity,
    DistributionModel,
    QueueModel,
    types::{PoolConfig, SimulationOptions, WorkloadConfig},
};

let workload = WorkloadConfig {
    requests_per_second: 190.0,
    latency_p50_ms: 7.0,
    latency_p95_ms: 26.0,
    latency_p99_ms: 65.0,
    raw_samples_ms: None,
    step_load_profile: None,
};

let pool = PoolConfig {
    max_server_connections: 100,
    connection_overhead_ms: 2.0,
    idle_timeout_ms: None,
    min_pool_size: 2,
    max_pool_size: 12,
};

let options = SimulationOptions {
    distribution: DistributionModel::Gamma,
    queue_model: QueueModel::MMC,
    target_wait_p99_ms: 45.0,
    max_acceptable_rho: 0.82,
    ..SimulationOptions::default()
};

let rows = sensitivity::sweep_with_options(&workload, &pool, &options)?;
assert_eq!(rows.len(), 11);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

## Practical Patterns

### Pattern: percentile-only sizing

Use when you only know p50/p95/p99:

```rust
use poolsim_core::{
    simulate,
    types::{PoolConfig, SimulationOptions, WorkloadConfig},
};

let report = simulate(
    &WorkloadConfig {
        requests_per_second: 280.0,
        latency_p50_ms: 9.0,
        latency_p95_ms: 35.0,
        latency_p99_ms: 95.0,
        raw_samples_ms: None,
        step_load_profile: None,
    },
    &PoolConfig {
        max_server_connections: 160,
        connection_overhead_ms: 2.0,
        idle_timeout_ms: None,
        min_pool_size: 4,
        max_pool_size: 30,
    },
    &SimulationOptions::default(),
)?;

assert!(report.optimal_pool_size >= 4);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

### Pattern: empirical sample-driven sizing

Use when you have real latency samples:

```rust
use poolsim_core::{
    simulate,
    DistributionModel,
    types::{PoolConfig, SimulationOptions, WorkloadConfig},
};

let workload = WorkloadConfig {
    requests_per_second: 180.0,
    latency_p50_ms: 7.0,
    latency_p95_ms: 20.0,
    latency_p99_ms: 40.0,
    raw_samples_ms: Some(vec![5.5, 6.0, 6.8, 7.2, 7.9, 10.0, 12.0, 18.0]),
    step_load_profile: None,
};

let options = SimulationOptions {
    distribution: DistributionModel::Empirical,
    ..SimulationOptions::default()
};

let report = simulate(
    &workload,
    &PoolConfig {
        max_server_connections: 80,
        connection_overhead_ms: 1.5,
        idle_timeout_ms: None,
        min_pool_size: 2,
        max_pool_size: 16,
    },
    &options,
)?;

assert!(report.p99_queue_wait_ms >= 0.0);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

### Pattern: deterministic-service approximation

Use `QueueModel::MDC` for more deterministic workloads:

```rust
use poolsim_core::{
    simulate,
    QueueModel,
    types::{PoolConfig, SimulationOptions, WorkloadConfig},
};

let report = simulate(
    &WorkloadConfig {
        requests_per_second: 150.0,
        latency_p50_ms: 6.0,
        latency_p95_ms: 12.0,
        latency_p99_ms: 16.0,
        raw_samples_ms: None,
        step_load_profile: None,
    },
    &PoolConfig {
        max_server_connections: 60,
        connection_overhead_ms: 1.0,
        idle_timeout_ms: None,
        min_pool_size: 2,
        max_pool_size: 12,
    },
    &SimulationOptions {
        queue_model: QueueModel::MDC,
        ..SimulationOptions::default()
    },
)?;

assert!(report.optimal_pool_size >= 2);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

## Connection Overhead Profiles

`poolsim_core::ConnectionOverheadProfile` provides named connection-overhead assumptions without changing `poolsim_core::types::PoolConfig`. This keeps the existing public struct stable for users who construct it with literals.

```rust
use poolsim_core::{ConnectionOverheadProfile, types::PoolConfig};

let pool = PoolConfig {
    max_server_connections: 100,
    connection_overhead_ms: 0.0,
    idle_timeout_ms: None,
    min_pool_size: 2,
    max_pool_size: 20,
};

let rds_proxy_pool = ConnectionOverheadProfile::RdsProxy.apply_to_pool(&pool);
assert_eq!(rds_proxy_pool.connection_overhead_ms, 0.5);
assert_eq!(ConnectionOverheadProfile::Postgres.connection_overhead_ms(), 1.5);
```

Available variants are `Postgres`, `Mysql`, `SqlServer`, `Sqlite`, `PgBouncer`, and `RdsProxy`. Profile values are conservative sizing assumptions, not vendor guarantees. Explicit measured values should take precedence when available.

## Advanced Optional Models

`poolsim_core::advanced` contains additive helpers for deeper sizing questions. These APIs do not change `simulate`, `evaluate`, `sweep`, `PoolConfig`, `WorkloadConfig`, or default behavior.

### Acquisition Wait Modeling

Use `poolsim_core::advanced::estimate_acquisition_wait` to estimate the wait to acquire a pool slot before database service time.

```rust
use poolsim_core::{advanced::estimate_acquisition_wait, types::WorkloadConfig};

let workload = WorkloadConfig {
    requests_per_second: 100.0,
    latency_p50_ms: 5.0,
    latency_p95_ms: 20.0,
    latency_p99_ms: 40.0,
    raw_samples_ms: None,
    step_load_profile: None,
};

let estimate = estimate_acquisition_wait(&workload, 8, 100.0)?;
assert_eq!(estimate.pool_size(), 8);
assert!(estimate.mean_acquisition_wait_ms() >= 0.0);
assert!(estimate.p99_acquisition_wait_ms() >= 0.0);
assert_eq!(estimate.acquisition_timeout_ms(), 100.0);
let _rho = estimate.utilisation_rho();
let _timeout_risk = estimate.timeout_risk();
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

The returned `poolsim_core::advanced::AcquisitionEstimate` exposes `pool_size`, `utilisation_rho`, `mean_acquisition_wait_ms`, `p99_acquisition_wait_ms`, `acquisition_timeout_ms`, and `timeout_risk` through getter methods.

### Transaction Mix Aggregation

Use `poolsim_core::advanced::TransactionClass` and `poolsim_core::advanced::TransactionMix` when a service has multiple query classes.

```rust
use poolsim_core::advanced::{TransactionClass, TransactionMix};

let mix = TransactionMix::new(vec![
    TransactionClass::new("fast-read", 80.0, 4.0, 12.0, 30.0),
    TransactionClass::new("slow-write", 20.0, 20.0, 80.0, 160.0),
])?;

assert_eq!(mix.classes()[0].name(), "fast-read");
assert_eq!(mix.classes()[0].requests_per_second(), 80.0);
let workload = mix.aggregate_workload();
assert_eq!(workload.requests_per_second, 100.0);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

The aggregated workload can be passed to the existing `simulate`, `evaluate`, and `sweep` APIs.

### Connection Leak Modeling

Use `poolsim_core::advanced::simulate_connection_leak` to model gradual loss of usable pool slots.

```rust
use poolsim_core::advanced::simulate_connection_leak;

let leak = simulate_connection_leak(10, 2.0, 6)?;
assert_eq!(leak.initial_pool_size(), 10);
assert_eq!(leak.leaked_connections(), 10);
assert_eq!(leak.final_available_connections(), 0);
assert_eq!(leak.minutes_to_exhaustion(), Some(5));
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

The returned `poolsim_core::advanced::LeakSimulation` exposes `initial_pool_size`, `final_available_connections`, `leaked_connections`, and `minutes_to_exhaustion` through getter methods.
