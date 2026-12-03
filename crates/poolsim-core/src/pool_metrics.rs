//! Framework pool-status adapters that normalize snapshots into connection gauges.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{error::PoolsimError, pooler::EvidenceConfidence};

/// Source format for a pool telemetry snapshot.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum PoolMetricsSource {
    /// HikariCP Micrometer gauges.
    HikariMicrometer,
    /// node-postgres `Pool` status fields.
    NodePostgres,
    /// Prisma ORM v6 preview metrics JSON.
    PrismaMetricsV6,
    /// SQLAlchemy `QueuePool` status fields.
    SqlAlchemyQueuePool,
    /// sqlx `Pool` status fields.
    Sqlx,
    /// deadpool `Status` fields.
    Deadpool,
}

/// Request to normalize a framework pool telemetry snapshot.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[non_exhaustive]
pub struct PoolMetricsInput {
    /// Framework or exporter shape to read.
    pub source: PoolMetricsSource,
    /// Native JSON snapshot or flattened gauge map.
    pub metrics: Value,
    /// Optional configured maximum when the source snapshot does not expose it.
    #[serde(default)]
    pub max_connections_override: Option<u32>,
}

impl PoolMetricsInput {
    /// Creates an adapter request from a source and its JSON snapshot.
    pub fn new(source: PoolMetricsSource, metrics: Value) -> Self {
        Self {
            source,
            metrics,
            max_connections_override: None,
        }
    }

    /// Supplies a configured maximum when the source does not report one.
    #[must_use]
    pub fn with_max_connections_override(mut self, value: u32) -> Self {
        self.max_connections_override = Some(value);
        self
    }
}

/// Normalized point-in-time pool gauges.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct PoolMetricsSnapshot {
    /// Adapter used to interpret the source metrics.
    pub source: PoolMetricsSource,
    /// Connections currently checked out or executing work.
    pub active_connections: u32,
    /// Connections currently idle in the pool.
    pub idle_connections: u32,
    /// Waiting borrowers, when the source exports this gauge.
    pub waiting_requests: Option<u32>,
    /// Configured pool maximum, when exported or supplied as an override.
    pub max_connections: Option<u32>,
    /// Confidence is reduced if the pool maximum or waiting gauge is absent.
    pub confidence: EvidenceConfidence,
}

/// Converts a framework pool snapshot into normalized gauges.
///
/// Counts are read from framework-native field names. Prisma is intentionally
/// limited to the v6 preview metrics JSON shape; that feature was removed in
/// Prisma ORM v7. SQLAlchemy's `max_overflow = -1` denotes an unbounded pool,
/// so the adapter returns no finite maximum in that case.
///
/// # Errors
///
/// Returns `INVALID_POOL_METRICS` for missing required gauges, non-integer or
/// out-of-range counts, inconsistent active/idle counts, or a snapshot whose
/// current size exceeds its finite maximum.
pub fn normalize_pool_metrics(
    input: &PoolMetricsInput,
) -> Result<PoolMetricsSnapshot, PoolsimError> {
    let invalid = |message| PoolsimError::invalid_input("INVALID_POOL_METRICS", message, None);
    let mut waiting = None;
    let (active, idle, source_max) = match input.source {
        PoolMetricsSource::HikariMicrometer => {
            waiting = count(&input.metrics, "hikaricp.connections.pending")?;
            (
                required_count(&input.metrics, "hikaricp.connections.active")?,
                required_count(&input.metrics, "hikaricp.connections.idle")?,
                count(&input.metrics, "hikaricp.connections.max")?,
            )
        }
        PoolMetricsSource::NodePostgres => {
            let total = required_count(&input.metrics, "totalCount")?;
            let idle = required_count(&input.metrics, "idleCount")?;
            if idle > total {
                return Err(invalid("idleCount cannot exceed totalCount"));
            }
            waiting = count(&input.metrics, "waitingCount")?;
            (
                total - idle,
                idle,
                count(&input.metrics, "options.max")?.or(count(&input.metrics, "max")?),
            )
        }
        PoolMetricsSource::PrismaMetricsV6 => {
            waiting = count(&input.metrics, "prisma_client_queries_wait")?;
            (
                required_count(&input.metrics, "prisma_pool_connections_busy")?,
                required_count(&input.metrics, "prisma_pool_connections_idle")?,
                None,
            )
        }
        PoolMetricsSource::SqlAlchemyQueuePool => {
            let size = required_count(&input.metrics, "pool_size")?;
            let overflow = signed_count(&input.metrics, "max_overflow")?;
            let max = if size == 0 || overflow == -1 {
                None
            } else if overflow < 0 {
                return Err(invalid("max_overflow must be -1 or non-negative"));
            } else {
                let overflow =
                    u32::try_from(overflow).map_err(|_| invalid("max_overflow exceeds u32"))?;
                Some(
                    size.checked_add(overflow)
                        .ok_or_else(|| invalid("pool_size plus max_overflow exceeds u32"))?,
                )
            };
            (
                required_count(&input.metrics, "checkedout")?,
                required_count(&input.metrics, "checkedin")?,
                max,
            )
        }
        PoolMetricsSource::Sqlx => {
            let size = required_count(&input.metrics, "size")?;
            let idle = required_count(&input.metrics, "num_idle")?;
            if idle > size {
                return Err(invalid("num_idle cannot exceed size"));
            }
            (size - idle, idle, count(&input.metrics, "max_connections")?)
        }
        PoolMetricsSource::Deadpool => {
            let size = required_count(&input.metrics, "size")?;
            let available = required_count(&input.metrics, "available")?;
            if available > size {
                return Err(invalid("available cannot exceed size"));
            }
            waiting = count(&input.metrics, "waiting")?;
            (
                size - available,
                available,
                count(&input.metrics, "max_size")?,
            )
        }
    };

    let max_connections = input.max_connections_override.or(source_max);
    if max_connections == Some(0) {
        return Err(invalid("max_connections must be greater than zero"));
    }
    if let Some(max) = max_connections {
        if u64::from(active) + u64::from(idle) > u64::from(max) {
            return Err(invalid(
                "active and idle connections exceed max_connections",
            ));
        }
    }
    let confidence = if max_connections.is_some() && waiting.is_some() {
        EvidenceConfidence::High
    } else {
        EvidenceConfidence::Medium
    };
    Ok(PoolMetricsSnapshot {
        source: input.source,
        active_connections: active,
        idle_connections: idle,
        waiting_requests: waiting,
        max_connections,
        confidence,
    })
}

fn required_count(metrics: &Value, key: &str) -> Result<u32, PoolsimError> {
    count(metrics, key)?.ok_or_else(|| {
        PoolsimError::invalid_input(
            "INVALID_POOL_METRICS",
            format!("required metric `{key}` is missing"),
            None,
        )
    })
}

fn count(metrics: &Value, key: &str) -> Result<Option<u32>, PoolsimError> {
    let value = metric_value(metrics, key);
    let Some(value) = value else {
        return Ok(None);
    };
    let value = gauge_value(value);
    let number = value
        .as_u64()
        .or_else(|| {
            value.as_f64().and_then(|number| {
                (number.is_finite()
                    && number >= 0.0
                    && number.fract() == 0.0
                    && number <= f64::from(u32::MAX))
                .then_some(number as u64)
            })
        })
        .ok_or_else(|| {
            PoolsimError::invalid_input(
                "INVALID_POOL_METRICS",
                format!("metric `{key}` must be a non-negative integer"),
                None,
            )
        })?;
    u32::try_from(number).map(Some).map_err(|_| {
        PoolsimError::invalid_input(
            "INVALID_POOL_METRICS",
            format!("metric `{key}` exceeds u32"),
            None,
        )
    })
}

fn gauge_value(value: &Value) -> &Value {
    value
        .get("value")
        .or_else(|| {
            value
                .get("measurements")
                .and_then(Value::as_array)
                .and_then(|measurements| measurements.first())
                .and_then(|measurement| measurement.get("value"))
        })
        .unwrap_or(value)
}

fn signed_count(metrics: &Value, key: &str) -> Result<i64, PoolsimError> {
    metric_value(metrics, key)
        .and_then(Value::as_i64)
        .ok_or_else(|| {
            PoolsimError::invalid_input(
                "INVALID_POOL_METRICS",
                format!("required metric `{key}` must be an integer"),
                None,
            )
        })
}

fn metric_value<'a>(metrics: &'a Value, key: &str) -> Option<&'a Value> {
    if let Some(value) = metrics.get(key) {
        return Some(value);
    }
    if let Some(value) = key
        .split('.')
        .try_fold(metrics, |value, part| value.get(part))
    {
        return Some(value);
    }
    ["gauges", "metrics"]
        .iter()
        .filter_map(|group| metrics.get(*group).and_then(Value::as_array))
        .flatten()
        .find(|entry| {
            entry
                .get("key")
                .or_else(|| entry.get("name"))
                .and_then(Value::as_str)
                == Some(key)
        })
        .and_then(|entry| entry.get("value"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn normalizes_framework_snapshots_and_exposed_wait_gauges() {
        let cases = [
            (
                PoolMetricsSource::HikariMicrometer,
                json!({"hikaricp.connections.active": {"measurements": [{"statistic": "VALUE", "value": 3.0}]}, "hikaricp.connections.idle": 2.0, "hikaricp.connections.pending": 1.0, "hikaricp.connections.max": 10.0}),
                3,
                2,
                Some(1),
                Some(10),
            ),
            (
                PoolMetricsSource::NodePostgres,
                json!({"totalCount": 5, "idleCount": 2, "waitingCount": 1, "options": {"max": 10}}),
                3,
                2,
                Some(1),
                Some(10),
            ),
            (
                PoolMetricsSource::PrismaMetricsV6,
                json!({"gauges": [{"key": "prisma_pool_connections_busy", "value": 3}, {"key": "prisma_pool_connections_idle", "value": 2}, {"key": "prisma_client_queries_wait", "value": 1}]}),
                3,
                2,
                Some(1),
                None,
            ),
            (
                PoolMetricsSource::SqlAlchemyQueuePool,
                json!({"checkedout": 3, "checkedin": 2, "pool_size": 5, "max_overflow": 5}),
                3,
                2,
                None,
                Some(10),
            ),
            (
                PoolMetricsSource::Sqlx,
                json!({"size": 5, "num_idle": 2, "max_connections": 10}),
                3,
                2,
                None,
                Some(10),
            ),
            (
                PoolMetricsSource::Deadpool,
                json!({"size": 5, "available": 2, "waiting": 1, "max_size": 10}),
                3,
                2,
                Some(1),
                Some(10),
            ),
        ];
        for (source, metrics, active, idle, waiting, max) in cases {
            let result = normalize_pool_metrics(&PoolMetricsInput {
                source,
                metrics,
                max_connections_override: None,
            })
            .expect("supported source shape");
            assert_eq!(result.active_connections, active);
            assert_eq!(result.idle_connections, idle);
            assert_eq!(result.waiting_requests, waiting);
            assert_eq!(result.max_connections, max);
        }
    }

    #[test]
    fn rejects_inconsistent_counts_and_marks_unbounded_or_partial_snapshots() {
        let invalid = PoolMetricsInput {
            source: PoolMetricsSource::Sqlx,
            metrics: json!({"size": 2, "num_idle": 3}),
            max_connections_override: None,
        };
        assert_eq!(
            normalize_pool_metrics(&invalid)
                .expect_err("idle cannot exceed size")
                .code(),
            "INVALID_POOL_METRICS"
        );
        let unlimited = PoolMetricsInput {
            source: PoolMetricsSource::SqlAlchemyQueuePool,
            metrics: json!({"checkedout": 2, "checkedin": 1, "pool_size": 5, "max_overflow": -1}),
            max_connections_override: None,
        };
        let result = normalize_pool_metrics(&unlimited)
            .expect("unlimited SQLAlchemy overflow is representable");
        assert_eq!(result.max_connections, None);
        assert_eq!(result.confidence, EvidenceConfidence::Medium);

        let zero_size = PoolMetricsInput {
            source: PoolMetricsSource::SqlAlchemyQueuePool,
            metrics: json!({"checkedout": 2, "checkedin": 1, "pool_size": 0, "max_overflow": 5}),
            max_connections_override: None,
        };
        assert_eq!(
            normalize_pool_metrics(&zero_size)
                .expect("zero pool size is unbounded")
                .max_connections,
            None
        );

        let overflow = PoolMetricsInput {
            source: PoolMetricsSource::SqlAlchemyQueuePool,
            metrics: json!({"checkedout": 0, "checkedin": 1, "pool_size": 1, "max_overflow": 4294967295_i64}),
            max_connections_override: None,
        };
        assert_eq!(
            normalize_pool_metrics(&overflow)
                .expect_err("derived max cannot overflow")
                .code(),
            "INVALID_POOL_METRICS"
        );
    }
}
