# Changelog

All notable changes to this project will be documented in this file.

The format is based on Keep a Changelog, and this project uses Semantic Versioning before `1.0` with minor releases for additive feature work.

## [Unreleased]

### Added

- Evidence-based pool leak and long-held connection diagnosis through `poolsim diagnose leak`, `POST /v1/diagnose/leak`, and `poolsim_core::leak_diagnosis::diagnose_pool_leaks`.
- Stable leak-pressure findings, telemetry confidence, reset-aware timeout-counter handling, and JSON Schema/docs fixtures for leak diagnosis inputs.
- Serverless lifecycle capacity through `poolsim plan lifecycle` and `POST /v1/plan/lifecycle`, including rollout overlap, suspended cleanup, and separately reported cold-start prefill rate.
- Proxy capacity estimates through `poolsim plan proxy` and `POST /v1/plan/proxy`, including session-pinned backend demand and Erlang-C borrow-wait estimates for unpinned traffic.
- Framework pool metric normalization through `poolsim import pool-metrics` and `POST /v1/telemetry/pool-metrics` for HikariCP, node-postgres, Prisma v6, SQLAlchemy, sqlx, and deadpool snapshots.
- Dedicated guides, library API examples, fixtures, JSON Schemas, and executable CLI/REST coverage for the new capacity planners and telemetry adapters.

## [0.4.0] - 2026-09-15

### Added

- Endpoint classification through `poolsim classify endpoint`, `POST /v1/classify/endpoint`, and `poolsim_core::pooler::classify_endpoint`.
- External pooler compatibility checks through `poolsim check pooler`, `POST /v1/check/pooler`, and `poolsim_core::pooler::check_pooler_compatibility`.
- Client-aware session-state compatibility checks through `poolsim check session-state`, `POST /v1/check/session-state`, and `poolsim_core::pooler::analyze_session_state_compatibility`.
- Pooler evidence import through `poolsim import pooler-evidence` and `poolsim_core::pooler::summarize_pooler_evidence` for observed client/backend pooler counters.
- PgBouncer `SHOW POOLS` import through `poolsim import pgbouncer-pools`, `poolsim_core::pooler::parse_pgbouncer_show_pools`, and `poolsim_core::pooler::summarize_pgbouncer_show_pools`.
- Downstream pooler diagnosis through `poolsim doctor pgbouncer-pools` and `poolsim_core::pooler::diagnose_downstream_pooler`, including application-vs-pooler status, utilization, confidence, and remediation findings.
- PgBouncer time-series evidence through `poolsim import pgbouncer-timeseries`, reset-safe counter deltas, `SHOW STATS` parsing, and `maxwait`/`cl_waiting` queue-growth findings.
- Telemetry-quality preflight through `poolsim check telemetry-quality` and `poolsim_core::telemetry_quality::assess_telemetry_quality`, including offered-rate validation, missing-signal findings, and coordinated-omission detection.
- Pool scale-safety gate through `poolsim check pool-scale` and `poolsim_core::scale_gate::check_pool_scale_gate`, combining telemetry quality with replica-aware database connection headroom to block unsafe increases without changing existing recommendations.
- Database contention classification through `poolsim check db-contention` and `poolsim_core::contention::classify_database_contention`, distinguishing pool starvation from lock waits, idle transactions, deadlocks, backend latency, and near-limit database resources.
- Source-backed client guidance for Prisma, node-postgres, `sqlx`, SQLAlchemy asyncpg, PostgREST, PgJDBC, generic PostgreSQL clients, PgBouncer prepared-statement tracking, Supavisor transaction mode, and RDS Proxy pinning review.
- Secret-safe endpoint redaction for classification reports, including user-info and secret-like query parameters.
- Serverless concurrency planning through `poolsim plan serverless`, `POST /v1/plan/serverless`, and `poolsim_core::serverless::plan_serverless_concurrency`.
- Conservative serverless app-side footprint reporting with effective concurrency, worst-case pool connections, direct backend upper bounds, churn risk, confidence, and remediation findings.
- Connection ownership graphs through `poolsim graph ownership`, `POST /v1/graph/ownership`, and `poolsim_core::ownership::build_connection_ownership_graph`.
- Explicit app-pool, external-pooler client, external-pooler backend, and database-backend ownership reporting.
- Source-backed documentation, fixtures, and JSON Schemas for endpoint classification, pooler compatibility, and session-state compatibility workflows.
- Source-backed documentation, fixtures, and JSON Schema coverage for serverless connection-footprint planning.
- Source-backed documentation, fixtures, and JSON Schema coverage for connection ownership graphs.

### Compatibility

- Added the new functionality without removing or narrowing existing Rust APIs, CLI commands, REST routes, config fields, output fields, or documented exit-code behavior.

### Quality

- Verified `100%` workspace line coverage (`5492/5492`) and `100%` `poolsim-core/src` coverage (`2221/2221`).
- Verified `100%` coverage for every checked-in Rust example file.
- Re-ran formatting, Clippy, workspace tests, doctests, rustdoc warnings, missing-documentation checks, semver checks, docs validation, executable docs fixtures, benchmark compilation, and the WASM compatibility check.
- Validated Python and TypeScript binding tests and package dry-runs without publishing artifacts.

### Packaging

- Prepared the manual Rust, Python, Go, and npm publishing workflows for `0.4.0`.
- No registry publication or remote tag push is included in this source release preparation.

## [0.3.0] - 2026-07-05

### Added

- OpenTelemetry OTLP JSON ingestion for recommendation workflows through `poolsim import otlp`, `poolsim gate otlp`, `poolsim guard otlp`, `poolsim doctor otlp`, and `poolsim generate-config otlp`.
- Shared `poolsim_core::otlp` helpers so Rust users, the CLI, and the web service use one documented OTLP metric extraction implementation.
- `POST /v1/otlp/recommend` in `poolsim-web` for direct OTLP-to-recommendation requests over HTTP.
- `poolsim init` starter workflow for generating simulation config and capacity-gate policy files.
- `--explain` prose output for CLI sizing workflows while preserving machine-readable stdout.
- `--format html` report rendering for shareable sizing reports.
- Kubernetes sidecar integration that exposes pool recommendations as Prometheus metrics from deployment annotations.
- Kubernetes controller integration that reads deployment annotations, computes recommendations with the stable CLI contract, and patches recommendation annotations only when explicitly enabled.
- Continuous recommendation worker for repeated telemetry recommendation diffs, local state tracking, and optional webhook delivery.
- Grafana panel package for displaying `poolsim-web` sensitivity rows as a heatmap with the current pool size overlaid.
- Benchmark result contract and summarizer for comparing Poolsim predictions against controlled real-pool benchmark runs.
- Opt-in deployed-pool survey payload generator for anonymous configuration-only statistics.
- Terraform/OpenTofu external-data adapter docs for managing pool sizing as infrastructure data.
- Python, TypeScript, and Go bindings that delegate to the stable CLI JSON contract for non-Rust teams.
- Dedicated GitHub Action repository preparation for `poolsim-capacity-gate` Marketplace adoption.
- PyPI publishing automation for the Python `poolsim` package using the `PYPI_API_TOKEN` repository secret.
- npm publishing automation for the TypeScript `poolsim` package using the `NPM_TOKEN` repository secret.
- Homebrew formula template with release-checksum documentation.
- GHCR Docker image workflow and CI integration documentation for web deployment and capacity-gate adoption.

### Changed

- Bumped the workspace, Rust crates, Python package, TypeScript package, Grafana plugin metadata, GitHub Action defaults, GitLab template defaults, Docker/GHCR examples, and Kubernetes example image references to `0.3.0`.
- Updated the `poolsim-web` Docker builder image to a configurable Rust toolchain defaulting to `rust:1.84-alpine`.
- Updated the GitLab capacity-gate template from `rust:1.75` to `rust:1.84`.
- Expanded the root README, integration guides, binding guides, web API guide, and crate READMEs so users can discover adoption, observability, validation, packaging, and Kubernetes workflows directly.
- Removed the completed feature roadmap document from `docs/`; completed work now lives in concrete feature guides and release notes.
- Kept all new workflows additive: no existing Rust APIs, CLI commands, REST routes, WebSocket endpoints, serialized fields, config keys, or exit-code contracts were intentionally removed or narrowed.

### Quality

- Added tests and validation for OTLP ingestion, Kubernetes controller behavior, continuous recommendation events, Grafana package metadata, benchmark summarization, survey consent handling, Homebrew formula metadata, CLI dispatch branches, HTML rendering, init/config/explain helpers, and binding package behavior.
- Restored CI workspace line coverage to `100%` while preserving `100%` `poolsim-core/src` coverage and `100%` example-file coverage.
- Verified public API compatibility with `cargo semver-checks check-release --workspace` during the feature batch.
- Re-verified docs coverage, public API documentation coverage, examples coverage, rustdoc warnings, doctests, Clippy, formatting, workspace tests, binding tests, and packaging dry-runs during release preparation.

### Packaging Notes

- Crates.io, PyPI, npm, Go module proxy, GitHub Marketplace, GHCR, and Homebrew publication are intentionally not performed by this changelog update.
- The Homebrew formula cannot receive the final `v0.3.0` tarball checksum until the `v0.3.0` git tag exists; update `packaging/homebrew/poolsim.rb` immediately after tagging and before publishing the tap formula.

## [0.2.1] - 2026-05-18

### Fixed

- Restored the documented `wasm32-unknown-unknown` build for `poolsim-core` with `--no-default-features` by enabling `getrandom` WebAssembly JavaScript support for wasm targets.
- Kept the release additive and API-compatible with `0.2.0`; no public APIs were removed, renamed, or semantically narrowed.

### Quality

- Re-ran the release quality gates after the patch: workspace tests, docs coverage, executable examples, workspace line coverage, examples coverage, package verification, and the remote publish workflow.

## [0.2.0] - 2026-05-18

### Added

- `poolsim-cli budget` database connection budget planner for allocating a global database `max_connections` limit across multiple services and replicas.
- Budget planner JSON and TOML input fixtures under `docs/fixtures/budget.json` and `docs/fixtures/budget.toml`.
- Budget planner JSON, table, and CSV output renderers with stable status semantics: `Pass`, `Warning`, and `Critical`.
- Budget planner exit-code behavior: critical plans return `2`; warning plans return `3` when `--warn-exit` is enabled.
- Named scenario comparison for normal, peak, and incident traffic through `poolsim-cli compare`.
- Telemetry import and recommendation diff workflows for file-based telemetry and Prometheus-compatible response payloads.
- CI gate and deployment guard workflows for rejecting unsafe traffic or latency assumptions before release.
- Pool doctor workflow for diagnosing pools that are too small, too large, close to saturation, or healthy.
- Runtime configuration snippet generator for HikariCP, Spring Boot, SQLAlchemy, Prisma, node-postgres, sqlx, and deadpool.
- Comprehensive CLI reference documentation for every command, flag, input shape, output shape, and exit-code path.
- Crate README documentation intended for crates.io and docs.rs pages.

### Changed

- Expanded validation and executable docs fixtures so CLI examples are tested as part of CI.
- Expanded public API inventory and documentation coverage checks for new CLI and config surfaces.
- Strengthened release documentation around version sync, coverage, docs coverage, examples coverage, and publish workflow behavior.

### Quality

- Workspace line coverage is enforced at `100%` by `tools/check_coverage_threshold.py`.
- `poolsim-core/src` line coverage is enforced at `100%`.
- Example file coverage is enforced at `100%` by `tools/check_examples_coverage.py`.
- Public API documentation coverage is enforced by `tools/check_docs_api_coverage.py`.
- CI runs `cargo check`, `cargo test`, docs coverage checks, executable docs fixtures, examples, tarpaulin coverage, and WASM build checks.

### Compatibility

- This release is additive and does not intentionally remove or rename any public APIs from `0.1.0`.
- The sizing calculator remains a recommender and analysis tool; it does not enforce runtime pool settings in production.

## [0.1.0] - 2026-04-01

### Added

- `poolsim-core` sizing engine with workload validation, latency fitting, Erlang-C helpers, Monte Carlo simulation, optimization, sensitivity analysis, and step-load analysis.
- `poolsim-cli` with `simulate`, `evaluate`, `sweep`, and `batch` workflows plus table, JSON, and CSV rendering.
- `poolsim-web` with REST endpoints for health, models, simulate, evaluate, sensitivity, and batch execution.
- WebSocket live-stream endpoint for progress ticks and batch streaming.
- Full public API documentation and checked-in runnable documentation fixtures.
- CI gates for docs coverage, docs fixtures, traceability, example coverage, and workspace coverage.
