# poolsim-core

[![Crates.io](https://img.shields.io/crates/v/poolsim-core.svg)](https://crates.io/crates/poolsim-core)
[![docs.rs](https://img.shields.io/docsrs/poolsim-core)](https://docs.rs/poolsim-core)
[![CI](https://github.com/gregorian-09/poolsim/actions/workflows/ci.yml/badge.svg)](https://github.com/gregorian-09/poolsim/actions/workflows/ci.yml)
[![Docs Coverage](https://img.shields.io/badge/docs%20coverage-100%25-brightgreen)](https://github.com/gregorian-09/poolsim/blob/main/docs/README.md)
[![Workspace Coverage](https://img.shields.io/badge/workspace%20line%20coverage-100%25-brightgreen)](https://github.com/gregorian-09/poolsim/blob/main/tools/check_coverage_threshold.py)
[![Examples Coverage](https://img.shields.io/badge/examples%20coverage-100%25-brightgreen)](https://github.com/gregorian-09/poolsim/blob/main/tools/check_examples_coverage.py)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/gregorian-09/poolsim/blob/main/LICENSE)

`poolsim-core` is the Rust library crate for connection-pool sizing, queue-pressure modeling, and telemetry-backed pool recommendations.

Use it when you want to embed Poolsim directly inside Rust code instead of shelling out to `poolsim-cli` or running `poolsim-web`.

## What Is New In `0.4.0`

`0.4.0` is an additive minor release for the core sizing engine. Existing library entry points such as `simulate`, `evaluate`, `sweep`, `sweep_with_options`, telemetry recommendation types, and public report structures remain available. The release focuses on making the same sizing model easier to trust, automate, and integrate across production telemetry workflows.

### OpenTelemetry-Native Recommendation Inputs

`poolsim-core` now exposes shared OpenTelemetry metric extraction helpers through `poolsim_core::otlp`. This matters because many backend teams already export request-rate and latency metrics through OpenTelemetry pipelines. Instead of every caller inventing its own OTLP parsing layer, Rust callers, `poolsim-cli`, and `poolsim-web` can use the same documented extraction model.

The OTLP support is designed around explicit metric names:

- request rate metric
- p50 latency metric in milliseconds
- p95 latency metric in milliseconds
- p99 latency metric in milliseconds

When teams use different metric names, callers can provide an override mapping while preserving the same downstream `WorkloadConfig`, `PoolConfig`, and `TelemetryRecommendation` types.

### Telemetry Recommendation Diffs As A First-Class Library Workflow

The telemetry module remains the Rust API for comparing a current production pool setting against a model-driven recommendation. `recommend_from_telemetry` evaluates the configured pool, computes the recommended pool, and returns a diff that includes:

- current pool size
- recommended pool size
- signed delta
- increase/decrease/keep classification
- additional connections required
- removable connections
- percent change
- current fixed-size evaluation
- recommended simulation report

This is the same model used by the CLI `import`, `doctor`, `gate`, `guard`, and `generate-config` workflows.

### PgBouncer Evidence Imports

Rust callers can parse captured PgBouncer `SHOW POOLS` output directly and summarize it into the same pooler evidence model used by the CLI:

```rust
use poolsim_core::pooler::{
    parse_pgbouncer_show_pools,
    summarize_pgbouncer_show_pools,
    PgbouncerShowPoolsSnapshot,
};

let capture = "database,user,cl_active,cl_waiting,sv_active,sv_idle,pool_mode\ncheckout,web,42,0,8,7,transaction\n";
let rows = parse_pgbouncer_show_pools(capture)?;
let report = summarize_pgbouncer_show_pools(
    &PgbouncerShowPoolsSnapshot::new(rows)
        .with_label("checkout-prod")
        .with_pooler_backend_limit(30),
)?;

assert_eq!(report.observed_backend_connections, Some(15));
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

The parser accepts `psql --csv` output and default aligned `psql` table output. The summarizer aggregates PgBouncer's per-`(database, user)` rows into total client and backend pressure.

### PgBouncer Time-Series Evidence

For sustained queue diagnosis, parse `SHOW STATS`, build timestamped samples,
and compare them without treating cumulative counters as instantaneous rates:

```rust
use poolsim_core::pooler::{
    diff_pgbouncer_time_series, parse_pgbouncer_show_stats,
    summarize_pgbouncer_show_stats, PgbouncerShowStatsSnapshot,
    PgbouncerTimeSeriesStatus,
};

let rows = parse_pgbouncer_show_stats(
    "database,total_query_count,total_wait_time\ncheckout,1000,20000\n",
)?;
let previous = summarize_pgbouncer_show_stats(
    &PgbouncerShowStatsSnapshot::new(100.0, rows)
        .with_maxwait_seconds(0.1)
        .with_client_waiting(1),
)?;
let rows = parse_pgbouncer_show_stats(
    "database,total_query_count,total_wait_time\ncheckout,1200,70000\n",
)?;
let current = summarize_pgbouncer_show_stats(
    &PgbouncerShowStatsSnapshot::new(110.0, rows)
        .with_maxwait_seconds(0.8)
        .with_client_waiting(4),
)?;
let report = diff_pgbouncer_time_series(&previous, &current)?;
assert_eq!(report.status, PgbouncerTimeSeriesStatus::QueueGrowing);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

Counter decreases are reported through `counter_resets` rather than becoming
negative rates. Missing queue gauges produce `NeedsReview`; see
[`docs/pgbouncer-time-series.md`](https://github.com/gregorian-09/poolsim/blob/main/docs/pgbouncer-time-series.md) for the
complete capture contract, status table, exporter mapping, CLI workflow, and
production collection guidance.

### Telemetry Quality Preflight

Assess whether a telemetry capture is suitable for capacity planning before
passing a separate `TelemetrySnapshot` to the recommendation API:

```rust
use poolsim_core::telemetry_quality::{
    assess_telemetry_quality, TelemetryArrivalModel, TelemetryQualityInput,
    TelemetryQualityStatus,
};

let input = TelemetryQualityInput::new(TelemetryArrivalModel::OpenLoop)
    .with_expected_requests_per_second(1_000.0)
    .with_observed_requests_per_second(1_000.0)
    .with_duration_seconds(60.0)
    .with_sample_count(60_000)
    .with_timeout_count(2)
    .with_error_count(5)
    .with_latency_percentiles(10.0, 30.0, 70.0)
    .with_pool_wait_p99_ms(4.0)
    .with_database_latency_p99_ms(18.0);
let report = assess_telemetry_quality(&input)?;
assert_eq!(report.status, TelemetryQualityStatus::Valid);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

Closed-loop evidence without documented correction is rejected for automatic
capacity decisions because it can hide stalls through coordinated omission.
See [`docs/telemetry-quality.md`](https://github.com/gregorian-09/poolsim/blob/main/docs/telemetry-quality.md) for the
complete input contract, finding codes, CLI command, and collection guidance.

### Pool Scale Safety Gate

Use the additive scale-safety API when a recommendation may increase a deployed
pool. It composes the existing telemetry recommendation diff with the quality
report and replica-aware database budget evidence:

```rust
use poolsim_core::{
    telemetry::{recommend_from_telemetry, TelemetrySnapshot},
    telemetry_quality::{
        assess_telemetry_quality, TelemetryArrivalModel, TelemetryQualityInput,
    },
    types::{PoolConfig, SimulationOptions, WorkloadConfig},
};
use poolsim_core::scale_gate::{
    check_pool_scale_gate, PoolScaleGateInput, PoolScaleGateStatus,
};

let snapshot = TelemetrySnapshot {
    service_name: Some("checkout-api".to_string()),
    window: Some("1h".to_string()),
    observed_at: None,
    current_pool_size: 4,
    workload: WorkloadConfig {
        requests_per_second: 120.0,
        latency_p50_ms: 5.0,
        latency_p95_ms: 20.0,
        latency_p99_ms: 45.0,
        raw_samples_ms: None,
        step_load_profile: None,
    },
    pool: PoolConfig {
        max_server_connections: 100,
        connection_overhead_ms: 1.0,
        idle_timeout_ms: None,
        min_pool_size: 2,
        max_pool_size: 12,
    },
};
let recommendation = recommend_from_telemetry(&snapshot, &SimulationOptions::default())?;
let quality_report = assess_telemetry_quality(
    &TelemetryQualityInput::new(TelemetryArrivalModel::OpenLoop)
        .with_expected_requests_per_second(120.0)
        .with_observed_requests_per_second(120.0)
        .with_duration_seconds(60.0)
        .with_sample_count(7_200)
        .with_timeout_count(0)
        .with_error_count(0)
        .with_latency_percentiles(5.0, 20.0, 45.0)
        .with_pool_wait_p99_ms(4.0)
        .with_database_latency_p99_ms(18.0),
)?;
let input = PoolScaleGateInput::new(recommendation, quality_report)
    .with_database_budget(200, 20, 20)
    .with_replica_count(6)
    .with_current_total_connections(48);
let report = check_pool_scale_gate(&input)?;
if report.status == PoolScaleGateStatus::Blocked {
    eprintln!("do not apply the pool increase");
}
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

`PoolScaleGateInput::new` defaults to one replica and no declared database
budget. `with_database_budget` sets the database maximum, reserved slots, and
operational safety margin. `with_replica_count` makes the per-replica pool
delta explicit. `with_current_total_connections` replaces the inferred
`current_pool_size * replicas` estimate with a directly observed service total.
`with_database_contention_report` optionally adds a report from
`classify_database_contention`; a `DatabaseContention` report blocks a scale-up
with the stable `DATABASE_CONTENTION_DETECTED` finding, while incomplete
contention evidence produces `DATABASE_CONTENTION_NEEDS_REVIEW`.

`check_pool_scale_gate` returns `PoolScaleGateStatus::Allowed` when no increase
is requested or all scale-up evidence fits the effective budget,
`PoolScaleGateStatus::NeedsReview` when evidence is incomplete, and
`PoolScaleGateStatus::Blocked` when telemetry is rejected or projected
connections exceed the budget. The `PoolScaleGateReport` retains the complete
`TelemetryQualityReport`, projections, confidence, and remediation-oriented
`PoolScaleGateFinding` values. Invalid budgets, zero replicas, and arithmetic
overflow return `PoolsimError` rather than wrapping.

See [`docs/pool-scale-safety.md`](https://github.com/gregorian-09/poolsim/blob/main/docs/pool-scale-safety.md) for the full
API inventory, JSON/CSV/HTML output, stable finding codes, CI command, database
headroom assumptions, and operational limitations.

### Database Contention Classification

Classify normalized database evidence before treating application-pool wait as
proof that the pool is too small:

```rust
use poolsim_core::contention::{
    classify_database_contention, DatabaseContentionInput,
    DatabaseContentionStatus,
};

let input = DatabaseContentionInput::new()
    .with_pool_wait_p99_ms(80.0)
    .with_database_latency_p99_ms(120.0)
    .with_lock_waiting_sessions(3)
    .with_idle_in_transaction_sessions(0)
    .with_deadlocks_per_second(0.0)
    .with_active_sessions(70)
    .with_max_connections(100);
let report = classify_database_contention(&input)?;
assert_eq!(report.status, DatabaseContentionStatus::DatabaseContention);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

The classifier distinguishes `pool-starvation` from lock contention, idle
transactions, deadlocks, database connection/CPU/I/O saturation, and elevated
database latency. It returns `needs-review` when the evidence is incomplete;
missing fields are never silently treated as healthy zeroes. Thresholds can be
customized with `DatabaseContentionPolicy` and `DatabaseContentionInput::with_policy`.
The report exposes `suppress_pool_increase` so higher-level automation can
avoid the unsafe "just add connections" response.

See [`docs/db-contention.md`](https://github.com/gregorian-09/poolsim/blob/main/docs/db-contention.md) for PostgreSQL and
MySQL collection mappings, threshold defaults, JSON/CLI output, all public
builders, finding codes, and limitations.

### Downstream Pooler Diagnosis

Compare application-pool pressure with the normalized pooler report without changing the existing evidence API:

```rust
use poolsim_core::pooler::{
    diagnose_downstream_pooler, ApplicationPoolEvidence,
    DownstreamPoolerDiagnosisInput, DownstreamPoolerDiagnosisStatus,
    summarize_pooler_evidence, ExternalPoolerKind, MultiplexingMode,
    PoolerEvidenceSnapshot,
};

let pooler_report = summarize_pooler_evidence(
    &PoolerEvidenceSnapshot::new(
        ExternalPoolerKind::PgBouncer,
        MultiplexingMode::Transaction,
    )
    .with_client_active(8)
    .with_client_waiting(0)
    .with_server_active(4)
    .with_server_idle(4)
    .with_pooler_backend_limit(16),
);
let report = diagnose_downstream_pooler(&DownstreamPoolerDiagnosisInput::new(
    ApplicationPoolEvidence::new(4, 16),
    pooler_report,
));
assert_eq!(
    report.status,
    DownstreamPoolerDiagnosisStatus::Healthy
);
```

Use this when an application reports connection waits but a downstream PgBouncer or managed pooler may be the real bottleneck. The report retains the complete `PoolerEvidenceReport`, computes application utilization when active and maximum counts are known, and emits independent findings when both layers are constrained. See [`docs/downstream-pooler-diagnosis.md`](https://github.com/gregorian-09/poolsim/blob/main/docs/downstream-pooler-diagnosis.md) for the full API and operational guidance.

### Better Foundation For Non-Rust Integrations

The core crate is still pure sizing logic, but `0.4.0` makes it easier for other surfaces to build on top of it. The release now has documented adoption paths for:

- Python bindings that shell out to the stable CLI JSON contract.
- TypeScript bindings for Node.js automation and dashboards.
- Go bindings for Go services and platform tooling.
- Terraform/OpenTofu external-data sizing.
- Kubernetes recommendation metrics and annotations.
- Grafana sensitivity-table visualization.
- Continuous recommendation-diff events.

Those integrations do not duplicate the Rust sizing model. They exist so teams outside Rust can still consume results produced by this crate through the CLI or web service.

### Compatibility And Quality Notes

This release is intended to be backward-compatible with `0.2.x` at the public API level. It does not intentionally remove, rename, or narrow public Rust APIs. The repository also keeps strict release gates around:

- missing public documentation
- rustdoc warnings
- doctests
- executable examples
- workspace tests
- `100%` workspace line coverage
- `100%` `poolsim-core/src` line coverage
- `100%` example-file coverage
- `wasm32-unknown-unknown` no-default-features build checks

### When To Upgrade

Upgrade to `0.4.0` if you want the latest telemetry and integration documentation, OTLP helper APIs, stronger package/readme guidance, and the current release metadata used by the CLI, web service, bindings, and CI integrations. If you only use `simulate` or `evaluate`, your code should continue to compile with the same API shape.

## Install

```toml
[dependencies]
poolsim-core = "0.4.0"
```

Optional default feature:

```toml
[dependencies]
poolsim-core = { version = "0.4.0", default-features = false }
```

Default features enable parallel simulation support. Disable default features when you need a smaller dependency surface or a `wasm32-unknown-unknown` build.

## Core Concepts

`poolsim-core` models connection-pool sizing in four layers:

- Workload: request rate, latency percentiles, optional empirical latency samples, optional step-load profile.
- Pool bounds: database connection limit, connection overhead, idle timeout, minimum and maximum pool size.
- Simulation options: iteration count, random seed, latency distribution, queue model, wait target, utilization target.
- Reports: recommended pool size, confidence interval, queue wait, saturation, sensitivity rows, warnings.

It is not a runtime connection pool. It does not open database connections, replace `sqlx`, `bb8`, `deadpool`, HikariCP, SQLAlchemy, Prisma, or node-postgres, or enforce pool settings in production.

## Primary APIs

Use these crate-root APIs first:

- `simulate`: run the full recommendation workflow.
- `evaluate`: score one fixed pool size against a workload.
- `sweep`: produce sensitivity rows with default simulation options.
- `sweep_with_options`: produce sensitivity rows with explicit options.

Use these modules for advanced workflows:

- `poolsim_core::types`: public input and output structs.
- `poolsim_core::telemetry`: telemetry snapshots and recommendation diffs.
- `poolsim_core::pool_metrics`: framework-native pool snapshot adapters for HikariCP, node-postgres, Prisma v6, SQLAlchemy, sqlx, and deadpool.
- `poolsim_core::otlp`: OpenTelemetry OTLP JSON metric extraction helpers.
- `poolsim_core::pooler`: endpoint classification, redaction, external-pooler compatibility checks, client-aware session-state analysis, and pooler evidence summaries.
- `poolsim_core::serverless`: serverless concurrency and lifecycle connection-footprint planning, including rollout and cleanup overlap.
- `poolsim_core::proxy_capacity`: pinned-session backend pressure and unpinned transaction borrow-wait estimates.
- `poolsim_core::ownership`: connection ownership graph across application pools, poolers, and database backends.
- `poolsim_core::leak_diagnosis`: evidence-based diagnosis of leak-like pool telemetry trends and long-held checkouts.
- `poolsim_core::distribution`: latency distribution fitting.
- `poolsim_core::erlang`: Erlang-C queue formulas.
- `poolsim_core::monte_carlo`: simulation primitives.
- `poolsim_core::optimizer`: pool-size search.
- `poolsim_core::sensitivity`: sensitivity table generation.
- `poolsim_core::error`: typed error handling.

## Quick Simulation Example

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

let report = simulate(&workload, &pool, &SimulationOptions::default())?;
println!("recommended pool size: {}", report.optimal_pool_size);
println!("p99 queue wait: {:.3} ms", report.p99_queue_wait_ms);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

## Endpoint And Pooler Compatibility Example

Use `poolsim_core::pooler` before relying on pool sizing through provider-managed poolers. It distinguishes direct endpoints from pooled/proxied endpoints and checks whether session features are safe for the selected pooler mode.

```rust
use poolsim_core::pooler::{
    check_pooler_compatibility,
    classify_endpoint,
    CompatibilityDecision,
    DatabaseWorkflowKind,
    EndpointClassificationInput,
    EndpointConnectionKind,
    ExternalPoolerKind,
    MultiplexingMode,
    PoolerCompatibilityInput,
    SessionSemanticFeature,
};

let endpoint = classify_endpoint(
    &EndpointClassificationInput::new(
        "postgres://user:secret@aws-0-us.pooler.supabase.com:6543/postgres",
    )
    .with_workflow(DatabaseWorkflowKind::Migration),
);
assert_eq!(endpoint.endpoint_kind, EndpointConnectionKind::TransactionPooler);
assert_eq!(endpoint.workflow_compatible, Some(false));
assert!(endpoint.redacted_endpoint.contains("<redacted>"));

let compatibility = check_pooler_compatibility(
    &PoolerCompatibilityInput::new(
        ExternalPoolerKind::PgBouncer,
        MultiplexingMode::Transaction,
    )
    .with_features(vec![SessionSemanticFeature::TemporaryTables]),
);
assert_eq!(compatibility.compatible, CompatibilityDecision::Incompatible);
```

Client-aware session-state guidance reuses the same base compatibility check and adds framework-specific remediation:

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

## Serverless Concurrency Planning Example

Use `poolsim_core::serverless` when each concurrent serverless execution environment can own its own application-side database pool.

```rust
use poolsim_core::serverless::{
    plan_serverless_concurrency,
    ServerlessConcurrencyStatus,
    ServerlessConcurrencyInput,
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

## Connection Ownership Graph Example

Use `poolsim_core::ownership` when a proxy, pooler, or provider layer makes it unclear which connection count consumes real database backend capacity.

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
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

## Fixed Pool Evaluation

Use `evaluate` when you already have a configured pool size and want to know whether it is safe.

```rust
use poolsim_core::{
    evaluate,
    types::{SimulationOptions, WorkloadConfig},
};

let workload = WorkloadConfig {
    requests_per_second: 180.0,
    latency_p50_ms: 8.0,
    latency_p95_ms: 30.0,
    latency_p99_ms: 70.0,
    raw_samples_ms: None,
    step_load_profile: None,
};

let result = evaluate(&workload, 8, &SimulationOptions::default())?;
println!("rho={:.3}, saturation={:?}", result.utilisation_rho, result.saturation);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

## Sensitivity Sweep

Use `sweep_with_options` to see how queue behavior changes across candidate pool sizes.

```rust
use poolsim_core::{
    sweep_with_options,
    types::{PoolConfig, SimulationOptions, WorkloadConfig},
};

let workload = WorkloadConfig {
    requests_per_second: 260.0,
    latency_p50_ms: 8.0,
    latency_p95_ms: 30.0,
    latency_p99_ms: 70.0,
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

let rows = sweep_with_options(&workload, &pool, &SimulationOptions::default())?;
for row in rows {
    println!("size={} rho={:.3} risk={:?}", row.pool_size, row.utilisation_rho, row.risk);
}
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

## Telemetry Recommendation Diff

Use telemetry when you want to compare the current production setting with a computed recommendation.

```rust
use poolsim_core::{
    telemetry::{recommend_from_telemetry, TelemetrySnapshot},
    types::{PoolConfig, SimulationOptions, WorkloadConfig},
};

let snapshot = TelemetrySnapshot {
    service_name: Some("checkout-api".to_string()),
    window: Some("1h".to_string()),
    observed_at: None,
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
        idle_timeout_ms: None,
        min_pool_size: 2,
        max_pool_size: 20,
    },
};

let recommendation = recommend_from_telemetry(&snapshot, &SimulationOptions::default())?;
println!("current: {}", recommendation.diff.current_pool_size);
println!("recommended: {}", recommendation.diff.recommended_pool_size);
println!("delta: {}", recommendation.diff.pool_size_delta);
# Ok::<(), poolsim_core::error::PoolsimError>(())
```

## Getting The Most From The Library

- Feed realistic p50, p95, and p99 latency values from production, not only local benchmarks.
- Re-run recommendations after traffic, latency, replica count, query behavior, or database limits change.
- Use `SimulationOptions::seed` for deterministic CI checks and examples.
- Use `raw_samples_ms` when you have representative latency samples and want empirical fitting.
- Use `step_load_profile` to model ramp-up, peak windows, or incident traffic.
- Treat the recommended pool size as a per-replica setting; multiply it by replica count before comparing against database `max_connections`.
- Pair this crate with `poolsim-cli budget` when multiple services share one database connection limit.

## Quality And CI Guarantees

The repository CI currently enforces:

- `cargo check --workspace`
- `cargo test --workspace`
- `RUSTFLAGS="-D missing_docs"` for core, CLI, and web crates
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`
- `cargo test --workspace --doc`
- executable docs fixtures
- `cargo test --workspace --examples`
- `cargo tarpaulin --workspace` with `100%` overall and core source coverage thresholds
- `cargo tarpaulin --workspace --examples` with `100%` example-file coverage
- `wasm32-unknown-unknown` check for `poolsim-core` without default features

## Support

- Issues: <https://github.com/gregorian-09/poolsim/issues>
- Repository: <https://github.com/gregorian-09/poolsim>
- Documentation: <https://docs.rs/poolsim-core>
- Changelog: <https://github.com/gregorian-09/poolsim/blob/main/CHANGELOG.md>

When opening an issue, include the crate version, Rust version, input workload or telemetry shape, expected behavior, actual behavior, and a minimal reproduction when possible.

## Related Crates

- `poolsim-cli`: command-line workflows, CI guard mode, doctor, config generator, and database budget planner.
- `poolsim-web`: REST and WebSocket service wrapper around the sizing engine.
