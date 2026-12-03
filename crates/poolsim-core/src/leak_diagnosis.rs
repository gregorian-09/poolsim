//! Evidence-based diagnosis of connection leaks and long-held pool connections.
//!
//! This module analyzes caller-supplied pool telemetry snapshots. It does not
//! inspect application code or connect to a database, and its findings are
//! hypotheses that should be checked against transaction and client lifecycle
//! instrumentation.

use serde::{Deserialize, Serialize};

use crate::{error::PoolsimError, pooler::EvidenceConfidence, types::RiskLevel};

const MIN_SAMPLE_COUNT: usize = 3;
const MAX_SAMPLE_COUNT: usize = 10_000;

/// Overall classification from a pool telemetry window.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum LeakDiagnosisStatus {
    /// No leak or long-held connection pattern was found in complete evidence.
    Healthy,
    /// Active connections grew while request rate remained stable and idle
    /// connections fell, which is consistent with a leak or long checkout.
    LeakSuspected,
    /// Connection usage time met or exceeded the caller's configured threshold
    /// while pool waiters were present.
    LongHeldConnections,
    /// Both leak-like growth and long-held connections were observed.
    LeakAndLongHeld,
    /// The evidence window is too incomplete to classify confidently.
    NeedsReview,
}

/// One point in a time-ordered application-pool telemetry capture.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[non_exhaustive]
pub struct LeakTelemetrySample {
    /// Unix timestamp in seconds; samples must be strictly increasing.
    pub timestamp_seconds: u64,
    /// Checked-out connections at this timestamp.
    pub active_connections: u32,
    /// Available idle connections at this timestamp.
    pub idle_connections: u32,
    /// Requests waiting to acquire a connection, when exported by the pool.
    #[serde(default)]
    pub waiting_requests: Option<u32>,
    /// Cumulative acquisition timeout count, when exported by the pool.
    #[serde(default)]
    pub timeout_count: Option<u64>,
    /// Completed application request rate in requests per second.
    #[serde(default)]
    pub request_rate_per_second: Option<f64>,
    /// p95 connection checkout duration in milliseconds, when available.
    #[serde(default)]
    pub connection_usage_p95_ms: Option<f64>,
}

impl LeakTelemetrySample {
    /// Creates a sample with its timestamp and required active/idle gauges.
    pub fn new(timestamp_seconds: u64, active_connections: u32, idle_connections: u32) -> Self {
        Self {
            timestamp_seconds,
            active_connections,
            idle_connections,
            waiting_requests: None,
            timeout_count: None,
            request_rate_per_second: None,
            connection_usage_p95_ms: None,
        }
    }

    /// Adds the number of requests waiting for a pool connection.
    #[must_use]
    pub fn with_waiting_requests(mut self, waiting_requests: u32) -> Self {
        self.waiting_requests = Some(waiting_requests);
        self
    }

    /// Adds the cumulative connection-acquisition timeout count.
    #[must_use]
    pub fn with_timeout_count(mut self, timeout_count: u64) -> Self {
        self.timeout_count = Some(timeout_count);
        self
    }

    /// Adds the completed request rate in requests per second.
    #[must_use]
    pub fn with_request_rate_per_second(mut self, request_rate_per_second: f64) -> Self {
        self.request_rate_per_second = Some(request_rate_per_second);
        self
    }

    /// Adds p95 connection checkout duration in milliseconds.
    #[must_use]
    pub fn with_connection_usage_p95_ms(mut self, connection_usage_p95_ms: f64) -> Self {
        self.connection_usage_p95_ms = Some(connection_usage_p95_ms);
        self
    }
}

/// Tunable thresholds used to interpret pool telemetry trends.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[non_exhaustive]
pub struct LeakDiagnosisPolicy {
    /// Allowed range-to-mean variation in request rate, as a percentage, for
    /// treating the capture as approximately steady traffic.
    #[serde(default = "default_request_rate_tolerance_percent")]
    pub request_rate_tolerance_percent: f64,
    /// Minimum first-to-last active-connection growth that can support a leak
    /// hypothesis. At least one connection must be specified.
    #[serde(default = "default_minimum_active_growth")]
    pub minimum_active_growth: u32,
    /// Optional p95 checkout duration at or above which connections are considered
    /// long-held. The caller should set a threshold appropriate for its workload.
    #[serde(default)]
    pub long_held_threshold_ms: Option<u64>,
}

impl Default for LeakDiagnosisPolicy {
    fn default() -> Self {
        Self {
            request_rate_tolerance_percent: default_request_rate_tolerance_percent(),
            minimum_active_growth: default_minimum_active_growth(),
            long_held_threshold_ms: None,
        }
    }
}

impl LeakDiagnosisPolicy {
    /// Sets the request-rate variation percentage considered stable.
    #[must_use]
    pub fn with_request_rate_tolerance_percent(mut self, value: f64) -> Self {
        self.request_rate_tolerance_percent = value;
        self
    }

    /// Sets the minimum active-connection growth for a leak-like pattern.
    #[must_use]
    pub fn with_minimum_active_growth(mut self, value: u32) -> Self {
        self.minimum_active_growth = value;
        self
    }

    /// Sets the workload-specific long-held checkout threshold in milliseconds.
    #[must_use]
    pub fn with_long_held_threshold_ms(mut self, value: u64) -> Self {
        self.long_held_threshold_ms = Some(value);
        self
    }
}

fn default_request_rate_tolerance_percent() -> f64 {
    10.0
}

fn default_minimum_active_growth() -> u32 {
    2
}

/// Input evidence for diagnosing leak-like and long-held connection patterns.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[non_exhaustive]
pub struct LeakDiagnosisInput {
    /// Ordered telemetry samples from a single service and pool.
    pub samples: Vec<LeakTelemetrySample>,
    /// Configured application pool ceiling, when known.
    #[serde(default)]
    pub max_pool_size: Option<u32>,
    /// Thresholds for steady-rate and long-held-connection findings.
    #[serde(default)]
    pub policy: LeakDiagnosisPolicy,
}

impl LeakDiagnosisInput {
    /// Creates an input from an ordered telemetry window with default thresholds.
    pub fn new(samples: Vec<LeakTelemetrySample>) -> Self {
        Self {
            samples,
            max_pool_size: None,
            policy: LeakDiagnosisPolicy::default(),
        }
    }

    /// Sets the configured application pool ceiling.
    #[must_use]
    pub fn with_max_pool_size(mut self, max_pool_size: u32) -> Self {
        self.max_pool_size = Some(max_pool_size);
        self
    }

    /// Sets the interpretation policy for this capture.
    #[must_use]
    pub fn with_policy(mut self, policy: LeakDiagnosisPolicy) -> Self {
        self.policy = policy;
        self
    }
}

/// A stable, machine-readable diagnostic finding.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct LeakDiagnosisFinding {
    /// Stable code suitable for automation.
    pub code: String,
    /// Risk level associated with this finding.
    pub risk: RiskLevel,
    /// Human-readable explanation of the evidence.
    pub message: String,
    /// Recommended next investigation or remediation step.
    pub remediation: String,
}

impl LeakDiagnosisFinding {
    fn new(
        code: &'static str,
        risk: RiskLevel,
        message: &'static str,
        remediation: &'static str,
    ) -> Self {
        Self {
            code: code.to_string(),
            risk,
            message: message.to_string(),
            remediation: remediation.to_string(),
        }
    }
}

/// Summary of a pool telemetry window and its diagnostic evidence.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[non_exhaustive]
pub struct LeakDiagnosisReport {
    /// Primary classification for the supplied window.
    pub status: LeakDiagnosisStatus,
    /// Number of samples analyzed.
    pub sample_count: usize,
    /// First-to-last change in active connection count.
    pub active_connections_delta: i64,
    /// First-to-last change in idle connection count.
    pub idle_connections_delta: i64,
    /// First-to-last change in waiting-request count, when present at both ends.
    pub waiting_requests_delta: Option<i64>,
    /// Increase in cumulative timeout count, omitted when evidence is missing
    /// or the counter reset during the capture.
    pub timeout_count_delta: Option<u64>,
    /// Whether a timeout counter decrease indicated a reset.
    pub timeout_counter_reset_detected: bool,
    /// Range-to-mean request-rate variation as a percentage, when every sample
    /// contains a request-rate value.
    pub request_rate_variation_percent: Option<f64>,
    /// Whether request rate stayed within the configured tolerance.
    pub request_rate_stable: Option<bool>,
    /// Highest observed p95 checkout duration in milliseconds.
    pub maximum_connection_usage_p95_ms: Option<f64>,
    /// Whether the configured long-held threshold was met or exceeded while
    /// requests were waiting for connections.
    pub long_held_connections_observed: bool,
    /// Confidence based on the completeness of the supplied telemetry signals.
    pub confidence: EvidenceConfidence,
    /// Evidence-backed findings and recommended follow-up checks.
    pub findings: Vec<LeakDiagnosisFinding>,
}

/// Analyzes ordered pool telemetry for leak-like growth and long checkouts.
///
/// A leak suspicion requires steady request rate, active connections growing
/// by the configured minimum, and idle connections declining. Increasing
/// waiters or timeouts strengthen that finding. Long-held connections are only
/// classified when a caller-supplied p95 checkout threshold is met and
/// waiters are present. This is a diagnostic heuristic, not proof of a code leak.
///
/// # Errors
///
/// Returns `INVALID_POOL_LEAK_DIAGNOSIS` if fewer than three samples are
/// provided, timestamps are not strictly increasing, a value is non-finite or
/// negative, or the policy contains an invalid threshold.
pub fn diagnose_pool_leaks(
    input: &LeakDiagnosisInput,
) -> Result<LeakDiagnosisReport, PoolsimError> {
    validate_input(input)?;

    let first = input.samples.first().expect("validated non-empty samples");
    let last = input.samples.last().expect("validated non-empty samples");
    let active_delta = i64::from(last.active_connections) - i64::from(first.active_connections);
    let idle_delta = i64::from(last.idle_connections) - i64::from(first.idle_connections);
    let waiting_delta = delta_u32(first.waiting_requests, last.waiting_requests);
    let (timeout_delta, timeout_reset) = timeout_counter_delta(&input.samples);
    let rate_variation = request_rate_variation(&input.samples);
    let rate_stable =
        rate_variation.map(|value| value <= input.policy.request_rate_tolerance_percent);
    let max_usage_p95 = input
        .samples
        .iter()
        .filter_map(|sample| sample.connection_usage_p95_ms)
        .reduce(f64::max);
    let long_held = input
        .policy
        .long_held_threshold_ms
        .map(|threshold| {
            input.samples.iter().any(|sample| {
                sample
                    .connection_usage_p95_ms
                    .is_some_and(|usage| usage_meets_threshold(usage, threshold))
                    && sample.waiting_requests.is_some_and(|waiting| waiting > 0)
            })
        })
        .unwrap_or(false);
    let active_growth = active_delta >= i64::from(input.policy.minimum_active_growth)
        && active_growth_is_persistent(&input.samples);
    let leak_suspected = rate_stable == Some(true) && active_growth && idle_delta < 0;

    let status = match (leak_suspected, long_held) {
        (true, true) => LeakDiagnosisStatus::LeakAndLongHeld,
        (true, false) => LeakDiagnosisStatus::LeakSuspected,
        (false, true) => LeakDiagnosisStatus::LongHeldConnections,
        (false, false) if has_complete_primary_evidence(input, rate_stable, timeout_reset) => {
            LeakDiagnosisStatus::Healthy
        }
        (false, false) => LeakDiagnosisStatus::NeedsReview,
    };

    let mut findings = Vec::new();
    if leak_suspected {
        let corroborated = waiting_delta.is_some_and(|delta| delta > 0)
            || timeout_delta.is_some_and(|delta| delta > 0);
        findings.push(LeakDiagnosisFinding::new(
            if corroborated { "LEAK_PRESSURE_PATTERN" } else { "LEAK_LIKE_GROWTH" },
            if corroborated { RiskLevel::High } else { RiskLevel::Medium },
            if corroborated {
                "Active connections rose as idle capacity fell under stable request rate, and waiters or timeouts also increased."
            } else {
                "Active connections rose as idle capacity fell under stable request rate; this can indicate leaked or long-held checkouts."
            },
            "Inspect checkout/checkin or acquire/release instrumentation, transaction duration, cancellation paths, and error-path cleanup before increasing the pool.",
        ));
    }
    if !leak_suspected && active_growth && idle_delta < 0 {
        findings.push(LeakDiagnosisFinding::new(
            "ACTIVE_GROWTH_UNCORRELATED",
            RiskLevel::Medium,
            "Active connections rose and idle capacity fell, but stable request-rate evidence is unavailable or outside the configured tolerance.",
            "Collect request-rate samples over the same timestamps and compare connection usage before attributing this pattern to a leak.",
        ));
    }
    if long_held {
        findings.push(LeakDiagnosisFinding::new(
            "LONG_HELD_CONNECTIONS",
            RiskLevel::High,
            "Observed p95 connection usage met or exceeded the configured threshold while requests were waiting for pool capacity.",
            "Find work performed while a connection is checked out; shorten transaction scope and avoid holding connections across external calls or CPU work.",
        ));
    }
    if timeout_reset {
        findings.push(LeakDiagnosisFinding::new(
            "TIMEOUT_COUNTER_RESET",
            RiskLevel::Low,
            "The cumulative timeout counter decreased, so its interval delta cannot be interpreted as a reliable increase.",
            "Use reset-aware counter rates or split the analysis window at the counter reset.",
        ));
    }
    if status == LeakDiagnosisStatus::NeedsReview {
        findings.push(LeakDiagnosisFinding::new(
            "INSUFFICIENT_DIAGNOSTIC_SIGNAL",
            RiskLevel::Medium,
            "The supplied window does not contain enough correlated signals to rule in or rule out a leak or long-held checkout.",
            "Capture active and idle connections, request rate, waiters, timeout counters, and p95 connection usage at aligned timestamps.",
        ));
    }
    if input
        .samples
        .iter()
        .any(|sample| sample.waiting_requests.is_none())
        || input
            .samples
            .iter()
            .any(|sample| sample.timeout_count.is_none())
        || input
            .samples
            .iter()
            .any(|sample| sample.request_rate_per_second.is_none())
        || (input.policy.long_held_threshold_ms.is_some()
            && input
                .samples
                .iter()
                .any(|sample| sample.connection_usage_p95_ms.is_none()))
    {
        findings.push(LeakDiagnosisFinding::new(
            "OPTIONAL_SIGNALS_MISSING",
            RiskLevel::Low,
            "One or more request-rate, waiter, timeout, or configured checkout-duration signals are missing, reducing diagnostic confidence.",
            "Export these signals alongside active and idle pool gauges for stronger leak attribution.",
        ));
    }

    Ok(LeakDiagnosisReport {
        status,
        sample_count: input.samples.len(),
        active_connections_delta: active_delta,
        idle_connections_delta: idle_delta,
        waiting_requests_delta: waiting_delta,
        timeout_count_delta: timeout_delta,
        timeout_counter_reset_detected: timeout_reset,
        request_rate_variation_percent: rate_variation,
        request_rate_stable: rate_stable,
        maximum_connection_usage_p95_ms: max_usage_p95,
        long_held_connections_observed: long_held,
        confidence: confidence(input, rate_stable, timeout_reset),
        findings,
    })
}

fn validate_input(input: &LeakDiagnosisInput) -> Result<(), PoolsimError> {
    let invalid = |message: &'static str| {
        PoolsimError::invalid_input("INVALID_POOL_LEAK_DIAGNOSIS", message, None)
    };

    if !(MIN_SAMPLE_COUNT..=MAX_SAMPLE_COUNT).contains(&input.samples.len()) {
        return Err(invalid("samples must contain between 3 and 10000 points"));
    }
    if input.max_pool_size == Some(0) {
        return Err(invalid(
            "max_pool_size must be greater than zero when provided",
        ));
    }
    if !input.policy.request_rate_tolerance_percent.is_finite()
        || !(0.0..=100.0).contains(&input.policy.request_rate_tolerance_percent)
    {
        return Err(invalid(
            "request_rate_tolerance_percent must be finite and between 0 and 100",
        ));
    }
    if input.policy.minimum_active_growth == 0 {
        return Err(invalid("minimum_active_growth must be greater than zero"));
    }
    if input.policy.long_held_threshold_ms == Some(0) {
        return Err(invalid(
            "long_held_threshold_ms must be greater than zero when provided",
        ));
    }

    let mut previous_timestamp = None;
    for sample in &input.samples {
        if previous_timestamp.is_some_and(|previous| sample.timestamp_seconds <= previous) {
            return Err(invalid("sample timestamps must be strictly increasing"));
        }
        previous_timestamp = Some(sample.timestamp_seconds);
        if let Some(max_pool_size) = input.max_pool_size {
            if u64::from(sample.active_connections) + u64::from(sample.idle_connections)
                > u64::from(max_pool_size)
            {
                return Err(invalid(
                    "active plus idle connections must not exceed max_pool_size",
                ));
            }
        }
        if sample
            .request_rate_per_second
            .is_some_and(|value| !value.is_finite() || value < 0.0)
        {
            return Err(invalid(
                "request_rate_per_second values must be finite and non-negative",
            ));
        }
        if sample
            .connection_usage_p95_ms
            .is_some_and(|value| !value.is_finite() || value < 0.0)
        {
            return Err(invalid(
                "connection_usage_p95_ms values must be finite and non-negative",
            ));
        }
    }
    Ok(())
}

fn delta_u32(first: Option<u32>, last: Option<u32>) -> Option<i64> {
    Some(i64::from(last?) - i64::from(first?))
}

fn usage_meets_threshold(usage_ms: f64, threshold_ms: u64) -> bool {
    usage_ms as u64 >= threshold_ms
}

fn timeout_counter_delta(samples: &[LeakTelemetrySample]) -> (Option<u64>, bool) {
    let Some(first) = samples.first().and_then(|sample| sample.timeout_count) else {
        return (None, false);
    };
    let Some(last) = samples.last().and_then(|sample| sample.timeout_count) else {
        return (None, false);
    };
    if samples.iter().any(|sample| sample.timeout_count.is_none()) {
        return (None, false);
    }
    let reset = samples
        .windows(2)
        .any(|pair| pair[1].timeout_count < pair[0].timeout_count);
    if reset {
        (None, true)
    } else {
        (Some(last - first), false)
    }
}

fn request_rate_variation(samples: &[LeakTelemetrySample]) -> Option<f64> {
    let rates = samples
        .iter()
        .map(|sample| sample.request_rate_per_second)
        .collect::<Option<Vec<_>>>()?;
    let sample_count = rates.len() as f64;
    let min = rates.iter().copied().reduce(f64::min)?;
    let max = rates.iter().copied().reduce(f64::max)?;
    if max == 0.0 {
        return Some(0.0);
    }
    let scaled_mean = rates.iter().map(|rate| rate / max).sum::<f64>() / sample_count;
    Some((1.0 - min / max) / scaled_mean * 100.0)
}

fn active_growth_is_persistent(samples: &[LeakTelemetrySample]) -> bool {
    let increases = samples
        .windows(2)
        .filter(|pair| pair[1].active_connections > pair[0].active_connections)
        .count();
    increases >= samples.len() / 2
}

fn has_complete_primary_evidence(
    input: &LeakDiagnosisInput,
    rate_stable: Option<bool>,
    timeout_reset: bool,
) -> bool {
    let usage_complete = input.policy.long_held_threshold_ms.is_none()
        || input
            .samples
            .iter()
            .all(|sample| sample.connection_usage_p95_ms.is_some());
    rate_stable == Some(true)
        && input
            .samples
            .iter()
            .all(|sample| sample.waiting_requests.is_some())
        && input
            .samples
            .iter()
            .all(|sample| sample.timeout_count.is_some())
        && usage_complete
        && !timeout_reset
}

fn confidence(
    input: &LeakDiagnosisInput,
    rate_stable: Option<bool>,
    timeout_reset: bool,
) -> EvidenceConfidence {
    let timeout_signal_complete = !timeout_reset
        && input
            .samples
            .iter()
            .all(|sample| sample.timeout_count.is_some());
    let usage_signal_complete = input.policy.long_held_threshold_ms.is_some()
        && input
            .samples
            .iter()
            .all(|sample| sample.connection_usage_p95_ms.is_some());
    let complete_signals = [
        rate_stable.is_some(),
        input
            .samples
            .iter()
            .all(|sample| sample.waiting_requests.is_some()),
        timeout_signal_complete,
        usage_signal_complete,
    ]
    .into_iter()
    .filter(|complete| *complete)
    .count();
    let expected_signals = if input.policy.long_held_threshold_ms.is_some() {
        4
    } else {
        3
    };
    match complete_signals {
        signals if signals == expected_signals => EvidenceConfidence::High,
        1..=3 => EvidenceConfidence::Medium,
        _ => EvidenceConfidence::Low,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(timestamp: u64, active: u32, idle: u32) -> LeakTelemetrySample {
        LeakTelemetrySample::new(timestamp, active, idle)
            .with_waiting_requests(0)
            .with_timeout_count(0)
            .with_request_rate_per_second(100.0)
    }

    #[test]
    fn correlated_growth_is_reported_as_high_risk_leak_pattern() {
        let samples = vec![
            sample(1, 2, 8)
                .with_waiting_requests(0)
                .with_timeout_count(1),
            sample(2, 3, 7)
                .with_waiting_requests(1)
                .with_timeout_count(2),
            sample(3, 5, 5)
                .with_waiting_requests(3)
                .with_timeout_count(4),
        ];

        let report = diagnose_pool_leaks(&LeakDiagnosisInput::new(samples).with_max_pool_size(10))
            .expect("valid telemetry should be diagnosed");

        assert_eq!(report.status, LeakDiagnosisStatus::LeakSuspected);
        assert_eq!(report.active_connections_delta, 3);
        assert_eq!(report.idle_connections_delta, -3);
        assert_eq!(report.waiting_requests_delta, Some(3));
        assert_eq!(report.timeout_count_delta, Some(3));
        assert_eq!(report.confidence, EvidenceConfidence::High);
        assert_eq!(report.findings[0].code, "LEAK_PRESSURE_PATTERN");
        assert_eq!(report.findings[0].risk, RiskLevel::High);
    }

    #[test]
    fn long_held_requires_usage_and_waiters_at_the_same_sample() {
        let policy = LeakDiagnosisPolicy::default().with_long_held_threshold_ms(500);
        let mut disconnected_evidence = sample(1, 2, 8)
            .with_connection_usage_p95_ms(600.0)
            .with_waiting_requests(0);
        disconnected_evidence.timeout_count = Some(0);
        let mut later_waiters = sample(2, 2, 8).with_connection_usage_p95_ms(100.0);
        later_waiters.waiting_requests = Some(1);
        let third = sample(3, 2, 8)
            .with_connection_usage_p95_ms(100.0)
            .with_waiting_requests(0);

        let report = diagnose_pool_leaks(
            &LeakDiagnosisInput::new(vec![disconnected_evidence, later_waiters, third])
                .with_policy(policy),
        )
        .expect("valid telemetry should be diagnosed");

        assert!(!report.long_held_connections_observed);
        assert_eq!(report.status, LeakDiagnosisStatus::Healthy);

        let matching = vec![
            sample(1, 2, 8).with_connection_usage_p95_ms(100.0),
            sample(2, 2, 8)
                .with_connection_usage_p95_ms(500.0)
                .with_waiting_requests(1),
            sample(3, 2, 8).with_connection_usage_p95_ms(100.0),
        ];
        let report = diagnose_pool_leaks(
            &LeakDiagnosisInput::new(matching)
                .with_policy(LeakDiagnosisPolicy::default().with_long_held_threshold_ms(500)),
        )
        .expect("matching long-held evidence should be diagnosed");
        assert!(report.long_held_connections_observed);
        assert_eq!(report.status, LeakDiagnosisStatus::LongHeldConnections);

        let imprecise_threshold = (1_u64 << 53) + 1;
        let usage_below_threshold = vec![
            sample(1, 2, 8).with_connection_usage_p95_ms(0.0),
            sample(2, 2, 8)
                .with_connection_usage_p95_ms((1_u64 << 53) as f64)
                .with_waiting_requests(1),
            sample(3, 2, 8).with_connection_usage_p95_ms(0.0),
        ];
        let report =
            diagnose_pool_leaks(&LeakDiagnosisInput::new(usage_below_threshold).with_policy(
                LeakDiagnosisPolicy::default().with_long_held_threshold_ms(imprecise_threshold),
            ))
            .expect("large integer threshold should be compared without rounding down");
        assert!(!report.long_held_connections_observed);
    }

    #[test]
    fn timeout_reset_discards_delta_and_requires_review() {
        let samples = vec![
            sample(1, 2, 8).with_timeout_count(u64::MAX - 1),
            sample(2, 2, 8).with_timeout_count(0),
            sample(3, 2, 8).with_timeout_count(1),
        ];

        let report = diagnose_pool_leaks(&LeakDiagnosisInput::new(samples))
            .expect("counter reset should be represented in the report");

        assert_eq!(report.status, LeakDiagnosisStatus::NeedsReview);
        assert!(report.timeout_counter_reset_detected);
        assert_eq!(report.timeout_count_delta, None);
        assert!(report
            .findings
            .iter()
            .any(|finding| finding.code == "TIMEOUT_COUNTER_RESET"));
    }

    #[test]
    fn incomplete_or_unsteady_telemetry_is_never_labeled_a_leak() {
        let mut samples = vec![
            sample(1, 2, 8).with_request_rate_per_second(80.0),
            sample(2, 3, 7).with_request_rate_per_second(100.0),
            sample(3, 5, 5).with_request_rate_per_second(120.0),
        ];
        for sample in &mut samples {
            sample.waiting_requests = Some(0);
            sample.timeout_count = Some(0);
        }
        let report = diagnose_pool_leaks(&LeakDiagnosisInput::new(samples))
            .expect("valid but unsteady telemetry should be reviewed");
        assert_eq!(report.status, LeakDiagnosisStatus::NeedsReview);
        assert_eq!(report.request_rate_stable, Some(false));
        assert!(report
            .findings
            .iter()
            .any(|finding| finding.code == "ACTIVE_GROWTH_UNCORRELATED"));

        let report = diagnose_pool_leaks(&LeakDiagnosisInput::new(vec![
            LeakTelemetrySample::new(1, 2, 8),
            LeakTelemetrySample::new(2, 2, 8),
            LeakTelemetrySample::new(3, 2, 8),
        ]))
        .expect("missing optional signals should be reviewed");
        assert_eq!(report.status, LeakDiagnosisStatus::NeedsReview);
        assert_eq!(report.confidence, EvidenceConfidence::Low);
        assert!(report
            .findings
            .iter()
            .any(|finding| finding.code == "OPTIONAL_SIGNALS_MISSING"));
    }

    #[test]
    fn invalid_extreme_inputs_return_stable_error_code() {
        let invalid_inputs = [
            LeakDiagnosisInput::new(vec![sample(1, 0, 0), sample(2, 0, 0)]),
            LeakDiagnosisInput::new(
                (0..=MAX_SAMPLE_COUNT)
                    .map(|index| sample(index as u64, 0, 0))
                    .collect(),
            ),
            LeakDiagnosisInput::new(vec![sample(1, 0, 0), sample(1, 0, 0), sample(2, 0, 0)]),
            LeakDiagnosisInput::new(vec![
                sample(1, u32::MAX, 1),
                sample(2, 0, 0),
                sample(3, 0, 0),
            ])
            .with_max_pool_size(u32::MAX),
            LeakDiagnosisInput::new(vec![
                sample(1, 0, 0).with_request_rate_per_second(f64::INFINITY),
                sample(2, 0, 0),
                sample(3, 0, 0),
            ]),
            LeakDiagnosisInput::new(vec![
                sample(1, 0, 0),
                sample(2, 0, 0).with_connection_usage_p95_ms(f64::NAN),
                sample(3, 0, 0),
            ]),
            LeakDiagnosisInput::new(vec![
                sample(1, 0, 0).with_request_rate_per_second(-0.1),
                sample(2, 0, 0),
                sample(3, 0, 0),
            ]),
            LeakDiagnosisInput::new(vec![
                sample(1, 0, 0),
                sample(2, 0, 0).with_connection_usage_p95_ms(-1.0),
                sample(3, 0, 0),
            ]),
            LeakDiagnosisInput::new(vec![sample(1, 0, 0), sample(2, 0, 0), sample(3, 0, 0)])
                .with_policy(LeakDiagnosisPolicy::default().with_minimum_active_growth(0)),
            LeakDiagnosisInput::new(vec![sample(1, 0, 0), sample(2, 0, 0), sample(3, 0, 0)])
                .with_policy(LeakDiagnosisPolicy::default().with_long_held_threshold_ms(0)),
        ];

        for input in invalid_inputs {
            assert_eq!(
                diagnose_pool_leaks(&input)
                    .expect_err("invalid telemetry must be rejected")
                    .code(),
                "INVALID_POOL_LEAK_DIAGNOSIS"
            );
        }
    }

    #[test]
    fn extreme_valid_counters_and_gauges_keep_deltas_in_range() {
        let samples = vec![
            sample(0, 0, 0)
                .with_timeout_count(0)
                .with_waiting_requests(0)
                .with_request_rate_per_second(f64::MAX),
            sample(1, u32::MAX / 2, 0)
                .with_timeout_count(u64::MAX / 2)
                .with_waiting_requests(u32::MAX / 2)
                .with_request_rate_per_second(f64::MAX),
            sample(2, u32::MAX, 0)
                .with_timeout_count(u64::MAX)
                .with_waiting_requests(u32::MAX)
                .with_request_rate_per_second(f64::MAX),
        ];
        let policy = LeakDiagnosisPolicy::default()
            .with_minimum_active_growth(u32::MAX)
            .with_request_rate_tolerance_percent(0.0);

        let report = diagnose_pool_leaks(
            &LeakDiagnosisInput::new(samples)
                .with_max_pool_size(u32::MAX)
                .with_policy(policy),
        )
        .expect("boundary values should remain representable");

        assert_eq!(report.active_connections_delta, i64::from(u32::MAX));
        assert_eq!(report.waiting_requests_delta, Some(i64::from(u32::MAX)));
        assert_eq!(report.timeout_count_delta, Some(u64::MAX));
        assert_eq!(report.request_rate_variation_percent, Some(0.0));
        serde_json::to_string(&report).expect("report should remain JSON serializable");

        let subnormal_rates = vec![
            sample(1, 0, 0).with_request_rate_per_second(f64::from_bits(1)),
            sample(2, 0, 0).with_request_rate_per_second(0.0),
            sample(3, 0, 0).with_request_rate_per_second(0.0),
        ];
        let report = diagnose_pool_leaks(&LeakDiagnosisInput::new(subnormal_rates))
            .expect("non-negative subnormal rates should be valid");
        assert_eq!(report.request_rate_variation_percent, Some(300.0));
        assert_eq!(report.request_rate_stable, Some(false));
    }
}
