# Framework Pool Telemetry Adapters

Poolsim normalizes point-in-time pool snapshots with
`poolsim import pool-metrics` and `POST /v1/telemetry/pool-metrics`. The common
output has active, idle, waiting, and maximum connection gauges. Use the
`pool-metrics.schema.json` request schema for REST; the CLI accepts the raw
source snapshot plus a `--source` profile.

## Supported source snapshots

| Source | Required input fields | Optional fields |
| --- | --- | --- |
| `hikari-micrometer` | `hikaricp.connections.active`, `.idle` | `.pending`, `.max` |
| `node-postgres` | `totalCount`, `idleCount` | `waitingCount`, `options.max` or `max` |
| `prisma-metrics-v6` | `prisma_pool_connections_busy`, `prisma_pool_connections_idle` | `prisma_client_queries_wait`; use max override for configured limit |
| `sql-alchemy-queue-pool` | `checkedout`, `checkedin`, `pool_size`, `max_overflow` | none |
| `sqlx` | `size`, `num_idle` | `max_connections` |
| `deadpool` | `size`, `available` | `waiting`, `max_size` |

The adapters accept JSON numeric gauges (including whole-valued floating
point gauges), and Prisma's `gauges` array format with `{ "key", "value" }`
entries. `node-postgres` derives active clients as total minus idle;
SQLAlchemy's maximum is `pool_size + max_overflow`. SQLAlchemy uses
`max_overflow = -1` or `pool_size = 0` to indicate no finite maximum. sqlx and
SQLAlchemy do not expose a standard waiting count in these snapshots, so the
normalized waiting gauge is `null`. Supply `--max-connections` in the CLI or
`max_connections_override` in the REST body when the source does not report a
finite maximum.

Missing a waiting gauge or finite maximum lowers confidence to `medium`; when
both are present confidence is `high`. Mismatched counts or snapshots above a
finite maximum are rejected as `INVALID_POOL_METRICS`. Metrics are observed
snapshots and may be sampled at slightly different instants; they do not
contain request rates or latency distributions for pool sizing.

Prisma's `$metrics` preview feature is supported only for Prisma ORM v6 metrics
JSON; Prisma removed that feature in v7. Use the database driver's pool gauges
for newer Prisma setups ([Prisma metrics documentation](https://www.prisma.io/docs/orm/v6/prisma-client/observability-and-logging/metrics)).

The source field contracts are documented by the framework maintainers:
[HikariCP Micrometer metrics](https://github.com/brettwooldridge/HikariCP/blob/dev/src/main/java/com/zaxxer/hikari/metrics/micrometer/MicrometerMetricsTracker.java),
[node-postgres Pool API](https://node-postgres.com/apis/pool),
[SQLAlchemy QueuePool](https://docs.sqlalchemy.org/en/21/core/pooling.html),
[sqlx Pool](https://docs.rs/sqlx/latest/sqlx/struct.Pool.html), and
[deadpool Status](https://docs.rs/deadpool/latest/deadpool/struct.Status.html).

The Rust entry point is `poolsim_core::pool_metrics::normalize_pool_metrics`.
Construct requests with `PoolMetricsInput::new` and optionally set
`PoolMetricsInput::with_max_connections_override`.
