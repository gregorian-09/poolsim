//! Capacity planning for proxy pools with session pinning.

use serde::{Deserialize, Serialize};

use crate::{
    erlang::{mean_queue_wait_ms, queue_wait_percentile_ms},
    error::PoolsimError,
};

/// Overall proxy capacity assessment.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum ProxyCapacityStatus {
    /// Supplied backend budget has sufficient headroom.
    Pass,
    /// Estimated use is at least 80% of a supplied capacity limit.
    Warning,
    /// A supplied capacity limit is exceeded or the backend pool saturates.
    Critical,
    /// No database budget was supplied for an end-to-end capacity decision.
    NeedsReview,
}

/// Proxy capacity assumptions for pinned sessions and unpinned transactions.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[non_exhaustive]
pub struct ProxyCapacityInput {
    /// Concurrent client sessions connected to the proxy.
    pub active_client_sessions: u32,
    /// Fraction of client sessions that pin a backend for their lifetime.
    pub session_pinning_ratio: f64,
    /// Maximum backend connections in the proxy's database-side pool.
    pub backend_pool_size: u32,
    /// Unpinned transaction arrivals per second.
    pub unpinned_transactions_per_second: f64,
    /// Mean time each unpinned transaction holds a backend, in milliseconds.
    pub mean_transaction_duration_ms: f64,
    /// Optional proxy-side client connection cap.
    #[serde(default)]
    pub client_connection_limit: Option<u32>,
    /// Optional database backend budget reserved for this proxy.
    #[serde(default)]
    pub database_backend_limit: Option<u32>,
}

/// Capacity estimate for proxy client and backend connections.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[non_exhaustive]
pub struct ProxyCapacityReport {
    /// Overall capacity assessment.
    pub status: ProxyCapacityStatus,
    /// Session-pinned clients rounded up to dedicated backend connections.
    pub pinned_backend_connections: u32,
    /// Backend slots available to unpinned transactions.
    pub shareable_backend_connections: u32,
    /// Little's Law estimate of simultaneous unpinned backend demand.
    pub unpinned_backend_demand: f64,
    /// Pinned plus estimated unpinned backend demand.
    pub total_backend_demand: f64,
    /// Backend-pool utilization estimate; may exceed 1 when overloaded.
    pub backend_pool_utilization: f64,
    /// Mean queue wait for unpinned transactions (milliseconds), or `None` when saturated.
    pub mean_borrow_wait_ms: Option<f64>,
    /// P99 queue wait for unpinned transactions (milliseconds), or `None` when saturated.
    pub p99_borrow_wait_ms: Option<f64>,
    /// Whether the proxy client limit is exceeded.
    pub client_limit_exceeded: bool,
    /// Whether estimated backend demand exceeds the database budget.
    pub database_limit_exceeded: Option<bool>,
    /// Human-readable capacity findings.
    pub findings: Vec<String>,
}

/// Estimates proxy multiplexing, backend demand, and borrow wait.
///
/// Pinned sessions consume dedicated backend slots. Erlang-C wait estimates
/// apply only to unpinned transactions, with transaction duration as service
/// time and the remaining backend pool as servers.
///
/// # Errors
///
/// Returns `INVALID_PROXY_CAPACITY` for invalid ratios, non-finite or negative
/// rates, zero pool size or transaction duration, and zero optional limits.
pub fn plan_proxy_capacity(
    input: &ProxyCapacityInput,
) -> Result<ProxyCapacityReport, PoolsimError> {
    let invalid = |message| PoolsimError::invalid_input("INVALID_PROXY_CAPACITY", message, None);
    if input.backend_pool_size == 0 {
        return Err(invalid("backend_pool_size must be greater than zero"));
    }
    if !input.session_pinning_ratio.is_finite()
        || !(0.0..=1.0).contains(&input.session_pinning_ratio)
    {
        return Err(invalid("session_pinning_ratio must be between 0 and 1"));
    }
    if !input.unpinned_transactions_per_second.is_finite()
        || input.unpinned_transactions_per_second < 0.0
    {
        return Err(invalid(
            "unpinned_transactions_per_second must be finite and non-negative",
        ));
    }
    if !input.mean_transaction_duration_ms.is_finite() || input.mean_transaction_duration_ms <= 0.0
    {
        return Err(invalid(
            "mean_transaction_duration_ms must be finite and greater than zero",
        ));
    }
    if input.client_connection_limit == Some(0) || input.database_backend_limit == Some(0) {
        return Err(invalid(
            "optional connection limits must be greater than zero",
        ));
    }

    let pinned_backend_connections =
        (f64::from(input.active_client_sessions) * input.session_pinning_ratio).ceil() as u32;
    let shareable_backend_connections = input
        .backend_pool_size
        .saturating_sub(pinned_backend_connections);
    let unpinned_backend_demand =
        input.unpinned_transactions_per_second * (input.mean_transaction_duration_ms / 1_000.0);
    let total_backend_demand = f64::from(pinned_backend_connections) + unpinned_backend_demand;
    if !unpinned_backend_demand.is_finite() || !total_backend_demand.is_finite() {
        return Err(invalid(
            "estimated backend demand exceeds the representable range",
        ));
    }
    let backend_pool_utilization = total_backend_demand / f64::from(input.backend_pool_size);
    let client_limit_exceeded = input
        .client_connection_limit
        .is_some_and(|limit| input.active_client_sessions > limit);
    let database_limit_exceeded = input
        .database_backend_limit
        .map(|limit| total_backend_demand > f64::from(limit));

    let mean_borrow_wait_ms = if unpinned_backend_demand == 0.0 {
        Some(0.0)
    } else if shareable_backend_connections == 0 {
        None
    } else {
        mean_queue_wait_ms(
            input.unpinned_transactions_per_second,
            1_000.0 / input.mean_transaction_duration_ms,
            shareable_backend_connections,
        )
        .ok()
    };
    let p99_borrow_wait_ms = if unpinned_backend_demand == 0.0 {
        Some(0.0)
    } else if shareable_backend_connections == 0 {
        None
    } else {
        queue_wait_percentile_ms(
            input.unpinned_transactions_per_second,
            1_000.0 / input.mean_transaction_duration_ms,
            shareable_backend_connections,
            0.99,
        )
        .ok()
    };

    let mut findings = Vec::new();
    let mut status = if input.database_backend_limit.is_some() {
        ProxyCapacityStatus::Pass
    } else {
        findings
            .push("database backend budget is missing; review database-side capacity".to_string());
        ProxyCapacityStatus::NeedsReview
    };
    if input.database_backend_limit.is_some() && backend_pool_utilization >= 0.8 {
        status = ProxyCapacityStatus::Warning;
    }
    if pinned_backend_connections > input.backend_pool_size {
        status = ProxyCapacityStatus::Critical;
        findings.push("session-pinned clients exceed the entire proxy backend pool".to_string());
    }
    if backend_pool_utilization >= 0.8 {
        findings
            .push("estimated backend demand uses at least 80% of proxy pool capacity".to_string());
    }
    if backend_pool_utilization >= 1.0 {
        status = ProxyCapacityStatus::Critical;
        findings.push(
            "estimated backend demand exceeds proxy pool capacity; borrowing will saturate"
                .to_string(),
        );
    }
    if client_limit_exceeded {
        status = ProxyCapacityStatus::Critical;
        findings
            .push("active client sessions exceed the configured proxy client limit".to_string());
    }
    if database_limit_exceeded == Some(true) {
        status = ProxyCapacityStatus::Critical;
        findings.push("estimated backend demand exceeds the supplied database budget".to_string());
    }

    Ok(ProxyCapacityReport {
        status,
        pinned_backend_connections,
        shareable_backend_connections,
        unpinned_backend_demand,
        total_backend_demand,
        backend_pool_utilization,
        mean_borrow_wait_ms,
        p99_borrow_wait_ms,
        client_limit_exceeded,
        database_limit_exceeded,
        findings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> ProxyCapacityInput {
        ProxyCapacityInput {
            active_client_sessions: 100,
            session_pinning_ratio: 0.2,
            backend_pool_size: 40,
            unpinned_transactions_per_second: 10.0,
            mean_transaction_duration_ms: 100.0,
            client_connection_limit: Some(120),
            database_backend_limit: Some(40),
        }
    }

    #[test]
    fn pinning_reduces_shareable_capacity_and_wait_is_for_unpinned_work() {
        let mut assumptions = input();
        assumptions.unpinned_transactions_per_second = 180.0;
        let report = plan_proxy_capacity(&assumptions).expect("valid proxy assumptions");
        assert_eq!(report.pinned_backend_connections, 20);
        assert_eq!(report.shareable_backend_connections, 20);
        assert_eq!(report.unpinned_backend_demand, 18.0);
        assert_eq!(report.total_backend_demand, 38.0);
        assert!(
            report.p99_borrow_wait_ms.expect("unsaturated p99")
                >= report.mean_borrow_wait_ms.expect("unsaturated mean")
        );
        assert_eq!(report.database_limit_exceeded, Some(false));
    }

    #[test]
    fn full_pinning_and_invalid_inputs_are_reported_safely() {
        let mut full = input();
        full.session_pinning_ratio = 1.0;
        full.active_client_sessions = 50;
        let report = plan_proxy_capacity(&full).expect("pinning pressure is reportable");
        assert_eq!(report.shareable_backend_connections, 0);
        assert!(report.mean_borrow_wait_ms.is_none());
        assert!(report.p99_borrow_wait_ms.is_none());
        assert_eq!(report.database_limit_exceeded, Some(true));

        let mut invalid = input();
        invalid.session_pinning_ratio = f64::NAN;
        assert_eq!(
            plan_proxy_capacity(&invalid)
                .expect_err("non-finite pinning ratios are invalid")
                .code(),
            "INVALID_PROXY_CAPACITY"
        );

        invalid.session_pinning_ratio = 0.0;
        invalid.unpinned_transactions_per_second = f64::MAX;
        invalid.mean_transaction_duration_ms = 2_000.0;
        assert_eq!(
            plan_proxy_capacity(&invalid)
                .expect_err("unrepresentable demand should be rejected")
                .code(),
            "INVALID_PROXY_CAPACITY"
        );
    }
}
