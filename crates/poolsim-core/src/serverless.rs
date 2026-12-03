//! Serverless concurrency planning for database connection pools.
//!
//! Serverless and edge runtimes change pool ownership: each concurrent
//! execution environment can own an application-side pool. This module turns
//! that topology into an explicit capacity report instead of treating a single
//! pool size as the whole deployment's database footprint.

use serde::{Deserialize, Serialize};

use crate::{
    error::PoolsimError,
    pooler::{EvidenceConfidence, ExternalPoolerKind, PoolerFinding},
    types::RiskLevel,
};

/// Serverless or edge platform family used by a workload.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum ServerlessPlatformKind {
    /// AWS Lambda.
    AwsLambda,
    /// Vercel Functions or Vercel Fluid compute.
    VercelFunctions,
    /// Cloudflare Workers.
    CloudflareWorkers,
    /// Netlify Functions.
    NetlifyFunctions,
    /// Azure Functions.
    AzureFunctions,
    /// Google Cloud Functions or Cloud Run functions.
    GoogleCloudFunctions,
    /// Platform is not known to poolsim.
    Unknown,
}

/// Overall status of a serverless concurrency plan.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum ServerlessConcurrencyStatus {
    /// Supplied evidence is within the configured direct database limit.
    Pass,
    /// Supplied evidence is close to a limit or relies on missing assumptions.
    Warning,
    /// Supplied evidence exceeds the configured direct database limit.
    Critical,
    /// Required capacity evidence is missing, so the plan cannot be judged safely.
    NeedsReview,
}

/// Inputs for serverless concurrency planning.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[non_exhaustive]
pub struct ServerlessConcurrencyInput {
    /// Serverless or edge platform family.
    pub platform: ServerlessPlatformKind,
    /// Maximum concurrent invocations or execution environments expected.
    #[serde(default)]
    pub max_concurrent_invocations: Option<u32>,
    /// Explicit concurrency cap, such as AWS Lambda reserved concurrency.
    #[serde(default)]
    pub reserved_concurrency: Option<u32>,
    /// Maximum application-side pool size in each execution environment.
    #[serde(default)]
    pub app_pool_size_per_environment: Option<u32>,
    /// Whether traffic goes through an external pooler or database proxy.
    #[serde(default)]
    pub uses_external_pooler: bool,
    /// External pooler or proxy family, when known.
    #[serde(default)]
    pub external_pooler: Option<ExternalPoolerKind>,
    /// Real database backend connection limit available to this workload.
    #[serde(default)]
    pub database_backend_limit: Option<u32>,
    /// Observed or estimated warm execution-environment reuse ratio, from 0.0 to 1.0.
    #[serde(default)]
    pub warm_reuse_ratio: Option<f64>,
}

impl ServerlessConcurrencyInput {
    /// Creates serverless concurrency input for a platform.
    pub fn new(platform: ServerlessPlatformKind) -> Self {
        Self {
            platform,
            max_concurrent_invocations: None,
            reserved_concurrency: None,
            app_pool_size_per_environment: None,
            uses_external_pooler: false,
            external_pooler: None,
            database_backend_limit: None,
            warm_reuse_ratio: None,
        }
    }

    /// Sets the expected maximum concurrent invocations.
    #[must_use]
    pub fn with_max_concurrent_invocations(mut self, value: u32) -> Self {
        self.max_concurrent_invocations = Some(value);
        self
    }

    /// Sets the explicit concurrency cap.
    #[must_use]
    pub fn with_reserved_concurrency(mut self, value: u32) -> Self {
        self.reserved_concurrency = Some(value);
        self
    }

    /// Sets the app-side pool size per execution environment.
    #[must_use]
    pub fn with_app_pool_size_per_environment(mut self, value: u32) -> Self {
        self.app_pool_size_per_environment = Some(value);
        self
    }

    /// Marks the workload as using an external pooler or proxy.
    #[must_use]
    pub fn with_external_pooler(mut self, pooler: ExternalPoolerKind) -> Self {
        self.uses_external_pooler = true;
        self.external_pooler = Some(pooler);
        self
    }

    /// Sets the real database backend connection limit.
    #[must_use]
    pub fn with_database_backend_limit(mut self, value: u32) -> Self {
        self.database_backend_limit = Some(value);
        self
    }

    /// Sets the warm execution-environment reuse ratio.
    #[must_use]
    pub fn with_warm_reuse_ratio(mut self, value: f64) -> Self {
        self.warm_reuse_ratio = Some(value);
        self
    }
}

/// Report produced by [`plan_serverless_concurrency`].
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[non_exhaustive]
pub struct ServerlessConcurrencyReport {
    /// Overall status for the supplied evidence.
    pub status: ServerlessConcurrencyStatus,
    /// Platform family that was evaluated.
    pub platform: ServerlessPlatformKind,
    /// Effective concurrency after applying known caps.
    pub effective_concurrency: Option<u32>,
    /// Worst-case app-side pool connections across all execution environments.
    pub worst_case_app_pool_connections: Option<u64>,
    /// Direct database backend upper bound when no external pooler is used.
    pub direct_database_backend_upper_bound: Option<u64>,
    /// Real database backend connection limit supplied by the caller.
    pub database_backend_limit: Option<u32>,
    /// Whether traffic uses an external pooler or proxy.
    pub uses_external_pooler: bool,
    /// External pooler family supplied by the caller.
    pub external_pooler: Option<ExternalPoolerKind>,
    /// Risk that cold starts, scale-out, or suspended cleanup create connection churn.
    pub connection_churn_risk: RiskLevel,
    /// Findings that explain risk, uncertainty, and remediation.
    pub findings: Vec<PoolerFinding>,
    /// Confidence in the plan from the supplied evidence.
    pub confidence: EvidenceConfidence,
}

/// Inputs for estimating connection capacity across a serverless lifecycle.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[non_exhaustive]
pub struct ServerlessLifecycleInput {
    /// Serverless or edge platform family.
    pub platform: ServerlessPlatformKind,
    /// Maximum simultaneously active execution environments.
    pub active_environments: u32,
    /// Maximum application pool size in each environment.
    pub pool_size_per_environment: u32,
    /// Connections opened when a new environment starts or pre-fills its pool.
    pub prefill_connections_per_environment: u32,
    /// Additional environments that overlap during a rollout.
    #[serde(default)]
    pub deployment_overlap_environments: u32,
    /// Suspended environments whose connections remain open until cleanup.
    #[serde(default)]
    pub suspended_environments_pending_cleanup: u32,
    /// Maximum new environments expected to start in one minute.
    #[serde(default)]
    pub cold_start_environments_per_minute: u32,
    /// Effective backend connection budget available to this workload.
    #[serde(default)]
    pub database_backend_limit: Option<u32>,
}

impl ServerlessLifecycleInput {
    /// Creates lifecycle input for a platform with zero-valued assumptions.
    ///
    /// Set the active environment count and pool size before analysis.
    pub fn new(platform: ServerlessPlatformKind) -> Self {
        Self {
            platform,
            active_environments: 0,
            pool_size_per_environment: 0,
            prefill_connections_per_environment: 0,
            deployment_overlap_environments: 0,
            suspended_environments_pending_cleanup: 0,
            cold_start_environments_per_minute: 0,
            database_backend_limit: None,
        }
    }

    /// Sets the maximum active execution environments.
    #[must_use]
    pub fn with_active_environments(mut self, value: u32) -> Self {
        self.active_environments = value;
        self
    }

    /// Sets maximum pool size and startup prefill per environment.
    #[must_use]
    pub fn with_pool_capacity(mut self, pool_size: u32, prefill: u32) -> Self {
        self.pool_size_per_environment = pool_size;
        self.prefill_connections_per_environment = prefill;
        self
    }

    /// Sets extra environments present during a rolling deployment.
    #[must_use]
    pub fn with_deployment_overlap_environments(mut self, value: u32) -> Self {
        self.deployment_overlap_environments = value;
        self
    }

    /// Sets suspended environments that still retain connections before cleanup.
    #[must_use]
    pub fn with_suspended_environments_pending_cleanup(mut self, value: u32) -> Self {
        self.suspended_environments_pending_cleanup = value;
        self
    }

    /// Sets the maximum environment cold-start rate per minute.
    #[must_use]
    pub fn with_cold_start_environments_per_minute(mut self, value: u32) -> Self {
        self.cold_start_environments_per_minute = value;
        self
    }

    /// Sets the effective database backend budget for this workload.
    #[must_use]
    pub fn with_database_backend_limit(mut self, value: u32) -> Self {
        self.database_backend_limit = Some(value);
        self
    }
}

/// Connection envelope and findings for a serverless lifecycle window.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[non_exhaustive]
pub struct ServerlessLifecycleReport {
    /// Platform family that was evaluated.
    pub platform: ServerlessPlatformKind,
    /// Maximum pool footprint during normal active traffic.
    pub active_peak_connections: u64,
    /// Maximum footprint when old and new deployment environments overlap.
    pub deployment_peak_connections: u64,
    /// Maximum footprint while suspended environments await connection cleanup.
    pub cleanup_overlap_peak_connections: u64,
    /// Connections created per minute by cold-start prefill at the supplied rate.
    pub cold_start_prefill_connections_per_minute: u64,
    /// Conservative peak across deployment and delayed cleanup overlap.
    pub lifecycle_peak_connections: u64,
    /// Effective backend budget supplied by the caller.
    pub database_backend_limit: Option<u32>,
    /// Overall capacity status.
    pub status: ServerlessConcurrencyStatus,
    /// Confidence based on whether a backend limit was supplied.
    pub confidence: EvidenceConfidence,
    /// Evidence and recommended checks.
    pub findings: Vec<PoolerFinding>,
}

/// Estimates connection overlap from active, deploying, suspended, and cold-starting environments.
///
/// The estimate treats each environment as capable of filling its configured
/// pool. It reports a conservative upper bound and makes cold-start prefill a
/// separate rate so callers do not confuse connection churn with capacity.
///
/// # Errors
///
/// Returns `INVALID_SERVERLESS_LIFECYCLE` for zero active environments or pool
/// size, prefill larger than pool size, a zero backend limit, or a result too
/// large to represent as `u64`.
pub fn plan_serverless_lifecycle(
    input: &ServerlessLifecycleInput,
) -> Result<ServerlessLifecycleReport, PoolsimError> {
    if input.active_environments == 0 || input.pool_size_per_environment == 0 {
        return Err(serverless_lifecycle_error(
            "active_environments and pool_size_per_environment must be greater than zero",
        ));
    }
    if input.prefill_connections_per_environment > input.pool_size_per_environment {
        return Err(serverless_lifecycle_error(
            "prefill_connections_per_environment cannot exceed pool_size_per_environment",
        ));
    }
    if input.database_backend_limit == Some(0) {
        return Err(serverless_lifecycle_error(
            "database_backend_limit must be greater than zero when provided",
        ));
    }

    let active_environments = u64::from(input.active_environments);
    let deployment_environments = active_environments
        .checked_add(u64::from(input.deployment_overlap_environments))
        .ok_or_else(|| serverless_lifecycle_error("deployment environment total overflows u64"))?;
    let cleanup_environments = active_environments
        .checked_add(u64::from(input.suspended_environments_pending_cleanup))
        .ok_or_else(|| serverless_lifecycle_error("cleanup environment total overflows u64"))?;
    let lifecycle_environments = deployment_environments
        .checked_add(u64::from(input.suspended_environments_pending_cleanup))
        .ok_or_else(|| serverless_lifecycle_error("lifecycle environment total overflows u64"))?;
    let pool_size = u64::from(input.pool_size_per_environment);
    let active_peak_connections = active_environments
        .checked_mul(pool_size)
        .ok_or_else(|| serverless_lifecycle_error("active connection estimate overflows u64"))?;
    let deployment_peak_connections =
        deployment_environments
            .checked_mul(pool_size)
            .ok_or_else(|| {
                serverless_lifecycle_error("deployment connection estimate overflows u64")
            })?;
    let cleanup_overlap_peak_connections = cleanup_environments
        .checked_mul(pool_size)
        .ok_or_else(|| serverless_lifecycle_error("cleanup connection estimate overflows u64"))?;
    let lifecycle_peak_connections = lifecycle_environments
        .checked_mul(pool_size)
        .ok_or_else(|| serverless_lifecycle_error("lifecycle connection estimate overflows u64"))?;
    let cold_start_prefill_connections_per_minute =
        u64::from(input.cold_start_environments_per_minute)
            .checked_mul(u64::from(input.prefill_connections_per_environment))
            .ok_or_else(|| {
                serverless_lifecycle_error("cold-start connection rate overflows u64")
            })?;

    let mut findings = Vec::new();
    let mut status = if input.database_backend_limit.is_some() {
        ServerlessConcurrencyStatus::Pass
    } else {
        ServerlessConcurrencyStatus::NeedsReview
    };
    let confidence = if input.database_backend_limit.is_some() {
        EvidenceConfidence::High
    } else {
        findings.push(finding(
            "SERVERLESS_LIFECYCLE_BACKEND_LIMIT_UNKNOWN",
            RiskLevel::Medium,
            "database backend budget was not supplied, so the lifecycle peak cannot be judged",
            "provide the effective backend budget after reserves and shared services are subtracted",
        ));
        EvidenceConfidence::Medium
    };

    if input.deployment_overlap_environments > 0 {
        findings.push(finding(
            "SERVERLESS_DEPLOYMENT_OVERLAP",
            RiskLevel::Medium,
            "old and new execution environments can hold pools at the same time during rollout",
            "include rollout overlap in the deployment budget or lower pool size during replacement",
        ));
    }
    if input.suspended_environments_pending_cleanup > 0 {
        findings.push(finding(
            "SERVERLESS_SUSPENDED_CLEANUP_OVERLAP",
            RiskLevel::Medium,
            "suspended environments may retain connections until provider or pool cleanup runs",
            "measure cleanup delay and include concurrently retained environments in the backend budget",
        ));
    }
    if cold_start_prefill_connections_per_minute > 0 {
        findings.push(finding(
            "SERVERLESS_COLD_START_PREFILL_RATE",
            RiskLevel::Low,
            format!(
                "cold-start prefill can create up to {cold_start_prefill_connections_per_minute} connections per minute"
            ),
            "compare this connection creation rate with database and proxy connection establishment capacity",
        ));
    }

    if let Some(limit) = input.database_backend_limit {
        let ratio = lifecycle_peak_connections as f64 / f64::from(limit);
        if lifecycle_peak_connections > u64::from(limit) {
            status = ServerlessConcurrencyStatus::Critical;
            findings.push(finding(
                "SERVERLESS_LIFECYCLE_LIMIT_EXCEEDED",
                RiskLevel::Critical,
                format!("lifecycle peak is {lifecycle_peak_connections} connections, above the backend budget of {limit}"),
                "reduce pool size, rollout overlap, retained suspended environments, or concurrency before deployment",
            ));
        } else if ratio >= 0.80 {
            status = ServerlessConcurrencyStatus::Warning;
            findings.push(finding(
                "SERVERLESS_LIFECYCLE_LIMIT_NEAR",
                RiskLevel::High,
                format!(
                    "lifecycle peak uses {:.1}% of the supplied backend budget",
                    ratio * 100.0
                ),
                "reserve headroom for other services, administration, migrations, and failover",
            ));
        }
    }

    Ok(ServerlessLifecycleReport {
        platform: input.platform,
        active_peak_connections,
        deployment_peak_connections,
        cleanup_overlap_peak_connections,
        cold_start_prefill_connections_per_minute,
        lifecycle_peak_connections,
        database_backend_limit: input.database_backend_limit,
        status,
        confidence,
        findings,
    })
}

fn serverless_lifecycle_error(message: &'static str) -> PoolsimError {
    PoolsimError::invalid_input("INVALID_SERVERLESS_LIFECYCLE", message, None)
}

/// Builds a conservative serverless connection-capacity report.
///
/// # Errors
///
/// Returns [`PoolsimError::InvalidInput`] when numeric inputs are impossible,
/// such as zero pool size, zero concurrency, zero backend limit, or a warm reuse
/// ratio outside `0.0..=1.0`.
pub fn plan_serverless_concurrency(
    input: &ServerlessConcurrencyInput,
) -> Result<ServerlessConcurrencyReport, PoolsimError> {
    validate_serverless_input(input)?;

    let mut findings = Vec::new();
    let mut confidence = EvidenceConfidence::High;
    let mut status = ServerlessConcurrencyStatus::Pass;

    let effective_concurrency = effective_concurrency(input);
    if effective_concurrency.is_none() {
        status = ServerlessConcurrencyStatus::NeedsReview;
        confidence = EvidenceConfidence::Low;
        findings.push(finding(
            "SERVERLESS_CONCURRENCY_UNKNOWN",
            RiskLevel::High,
            "maximum concurrent execution environments are not known",
            "set a platform concurrency cap or provide max_concurrent_invocations before treating the pool plan as safe",
        ));
    }

    let app_pool_size = input.app_pool_size_per_environment;
    if app_pool_size.is_none() {
        status = ServerlessConcurrencyStatus::NeedsReview;
        confidence = min_confidence(confidence, EvidenceConfidence::Low);
        findings.push(finding(
            "SERVERLESS_POOL_SIZE_UNKNOWN",
            RiskLevel::High,
            "application pool size per execution environment is not known",
            "provide the configured driver/framework pool size for each serverless execution environment",
        ));
    }

    let worst_case_app_pool_connections = effective_concurrency
        .zip(app_pool_size)
        .map(|(concurrency, pool_size)| u64::from(concurrency) * u64::from(pool_size));

    let connection_churn_risk = connection_churn_risk(input.warm_reuse_ratio);
    if input.warm_reuse_ratio.is_none() {
        confidence = min_confidence(confidence, EvidenceConfidence::Medium);
        findings.push(finding(
            "SERVERLESS_WARM_REUSE_UNKNOWN",
            RiskLevel::Medium,
            "warm execution-environment reuse is unknown",
            "measure cold starts and environment reuse; do not reduce worst-case capacity using warm reuse assumptions",
        ));
    }

    if input.uses_external_pooler {
        confidence = min_confidence(
            confidence,
            external_pooler_confidence(input.external_pooler),
        );
        status = max_status(status, ServerlessConcurrencyStatus::Warning);
        findings.push(finding(
            "SERVERLESS_EXTERNAL_POOLER_REVIEW",
            RiskLevel::Medium,
            "traffic uses an external pooler or proxy, so app-side connections are not the same as backend database connections",
            "verify pooler mode, backend connection cap, pinning behavior, and live backend connection telemetry before increasing app-side pool size",
        ));
        if input.external_pooler.is_none()
            || input.external_pooler == Some(ExternalPoolerKind::Unknown)
        {
            confidence = min_confidence(confidence, EvidenceConfidence::Low);
            findings.push(finding(
                "SERVERLESS_POOLER_KIND_UNKNOWN",
                RiskLevel::Medium,
                "external pooler kind is unknown",
                "classify the endpoint or provide the pooler kind so poolsim can reason about provider-specific behavior",
            ));
        }
    }

    let direct_database_backend_upper_bound = if input.uses_external_pooler {
        None
    } else {
        worst_case_app_pool_connections
    };

    if let (Some(backend_upper), Some(limit)) = (
        direct_database_backend_upper_bound,
        input.database_backend_limit.map(u64::from),
    ) {
        let ratio = backend_upper as f64 / limit as f64;
        if backend_upper > limit {
            status = ServerlessConcurrencyStatus::Critical;
            findings.push(finding(
                "SERVERLESS_CONNECTION_LIMIT_EXCEEDED",
                RiskLevel::Critical,
                format!(
                    "worst-case app-side pool footprint is {backend_upper} connections, which exceeds the database backend limit of {limit}"
                ),
                "reduce per-environment pool size, cap serverless concurrency, reserve database headroom, or add a verified external pooler/backend cap",
            ));
        } else if ratio >= 0.80 {
            status = max_status(status, ServerlessConcurrencyStatus::Warning);
            findings.push(finding(
                "SERVERLESS_CONNECTION_LIMIT_NEAR",
                RiskLevel::High,
                format!(
                    "worst-case app-side pool footprint uses {:.1}% of the database backend limit",
                    ratio * 100.0
                ),
                "leave backend headroom for migrations, admin sessions, replicas, failover, deployments, and other services",
            ));
        }
    } else if input.database_backend_limit.is_none() {
        confidence = min_confidence(confidence, EvidenceConfidence::Medium);
        status = max_status(status, ServerlessConcurrencyStatus::Warning);
        findings.push(finding(
            "SERVERLESS_BACKEND_LIMIT_UNKNOWN",
            RiskLevel::Medium,
            "database backend connection limit was not provided",
            "provide the effective backend limit after reserved slots and shared-service budget are subtracted",
        ));
    }

    if connection_churn_risk >= RiskLevel::High {
        status = max_status(status, ServerlessConcurrencyStatus::Warning);
        findings.push(finding(
            "SERVERLESS_CONNECTION_CHURN_HIGH",
            RiskLevel::High,
            "low warm reuse implies scale-out can create frequent connection setup and teardown",
            "use keep-alive where supported, low idle timeouts, deployment rollouts, and provider poolers that are verified for the workload",
        ));
    }

    Ok(ServerlessConcurrencyReport {
        status,
        platform: input.platform,
        effective_concurrency,
        worst_case_app_pool_connections,
        direct_database_backend_upper_bound,
        database_backend_limit: input.database_backend_limit,
        uses_external_pooler: input.uses_external_pooler,
        external_pooler: input.external_pooler,
        connection_churn_risk,
        findings,
        confidence,
    })
}

fn validate_serverless_input(input: &ServerlessConcurrencyInput) -> Result<(), PoolsimError> {
    if input.max_concurrent_invocations == Some(0) || input.reserved_concurrency == Some(0) {
        return Err(PoolsimError::invalid_input(
            "INVALID_SERVERLESS_CONCURRENCY",
            "serverless concurrency values must be greater than 0 when provided",
            None,
        ));
    }
    if input.app_pool_size_per_environment == Some(0) {
        return Err(PoolsimError::invalid_input(
            "INVALID_SERVERLESS_POOL_SIZE",
            "app_pool_size_per_environment must be greater than 0 when provided",
            None,
        ));
    }
    if input.database_backend_limit == Some(0) {
        return Err(PoolsimError::invalid_input(
            "INVALID_DATABASE_BACKEND_LIMIT",
            "database_backend_limit must be greater than 0 when provided",
            None,
        ));
    }
    if let Some(value) = input.warm_reuse_ratio {
        if !(0.0..=1.0).contains(&value) || !value.is_finite() {
            return Err(PoolsimError::invalid_input(
                "INVALID_WARM_REUSE_RATIO",
                "warm_reuse_ratio must be a finite value from 0.0 through 1.0",
                None,
            ));
        }
    }
    Ok(())
}

fn effective_concurrency(input: &ServerlessConcurrencyInput) -> Option<u32> {
    match (input.max_concurrent_invocations, input.reserved_concurrency) {
        (Some(max), Some(reserved)) => Some(max.min(reserved)),
        (Some(max), None) => Some(max),
        (None, Some(reserved)) => Some(reserved),
        (None, None) => None,
    }
}

fn connection_churn_risk(warm_reuse_ratio: Option<f64>) -> RiskLevel {
    match warm_reuse_ratio {
        Some(value) if value >= 0.70 => RiskLevel::Low,
        Some(value) if value >= 0.35 => RiskLevel::Medium,
        Some(_) => RiskLevel::High,
        None => RiskLevel::Medium,
    }
}

fn external_pooler_confidence(pooler: Option<ExternalPoolerKind>) -> EvidenceConfidence {
    match pooler {
        Some(ExternalPoolerKind::Unknown) | None => EvidenceConfidence::Low,
        Some(ExternalPoolerKind::PgBouncer | ExternalPoolerKind::RdsProxy) => {
            EvidenceConfidence::Medium
        }
        Some(
            ExternalPoolerKind::Supavisor
            | ExternalPoolerKind::PrismaPostgresPooler
            | ExternalPoolerKind::NeonPooler
            | ExternalPoolerKind::CloudflareHyperdrive,
        ) => EvidenceConfidence::Medium,
    }
}

fn max_status(
    current: ServerlessConcurrencyStatus,
    next: ServerlessConcurrencyStatus,
) -> ServerlessConcurrencyStatus {
    if status_severity(next) > status_severity(current) {
        next
    } else {
        current
    }
}

fn status_severity(status: ServerlessConcurrencyStatus) -> u8 {
    match status {
        ServerlessConcurrencyStatus::Pass => 0,
        ServerlessConcurrencyStatus::Warning => 1,
        ServerlessConcurrencyStatus::NeedsReview => 2,
        ServerlessConcurrencyStatus::Critical => 3,
    }
}

fn min_confidence(current: EvidenceConfidence, next: EvidenceConfidence) -> EvidenceConfidence {
    match (current, next) {
        (EvidenceConfidence::Low, _) | (_, EvidenceConfidence::Low) => EvidenceConfidence::Low,
        (EvidenceConfidence::Medium, _) | (_, EvidenceConfidence::Medium) => {
            EvidenceConfidence::Medium
        }
        (EvidenceConfidence::High, EvidenceConfidence::High) => EvidenceConfidence::High,
    }
}

fn finding(
    code: impl Into<String>,
    risk: RiskLevel,
    message: impl Into<String>,
    remediation: impl Into<String>,
) -> PoolerFinding {
    PoolerFinding {
        code: code.into(),
        risk,
        message: message.into(),
        remediation: remediation.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_serverless_pool_exceeding_limit_is_critical() {
        let report = plan_serverless_concurrency(
            &ServerlessConcurrencyInput::new(ServerlessPlatformKind::AwsLambda)
                .with_max_concurrent_invocations(100)
                .with_app_pool_size_per_environment(3)
                .with_database_backend_limit(200)
                .with_warm_reuse_ratio(0.80),
        )
        .expect("serverless report should build");

        assert_eq!(report.status, ServerlessConcurrencyStatus::Critical);
        assert_eq!(report.effective_concurrency, Some(100));
        assert_eq!(report.worst_case_app_pool_connections, Some(300));
        assert_eq!(report.direct_database_backend_upper_bound, Some(300));
        assert!(report
            .findings
            .iter()
            .any(|finding| finding.code == "SERVERLESS_CONNECTION_LIMIT_EXCEEDED"));
    }

    #[test]
    fn reserved_concurrency_caps_effective_footprint() {
        let report = plan_serverless_concurrency(
            &ServerlessConcurrencyInput::new(ServerlessPlatformKind::AwsLambda)
                .with_max_concurrent_invocations(100)
                .with_reserved_concurrency(40)
                .with_app_pool_size_per_environment(2)
                .with_database_backend_limit(150)
                .with_warm_reuse_ratio(0.90),
        )
        .expect("serverless report should build");

        assert_eq!(report.status, ServerlessConcurrencyStatus::Pass);
        assert_eq!(report.effective_concurrency, Some(40));
        assert_eq!(report.worst_case_app_pool_connections, Some(80));
        assert_eq!(report.connection_churn_risk, RiskLevel::Low);
    }

    #[test]
    fn external_pooler_preserves_app_footprint_but_requires_review() {
        let report = plan_serverless_concurrency(
            &ServerlessConcurrencyInput::new(ServerlessPlatformKind::CloudflareWorkers)
                .with_max_concurrent_invocations(500)
                .with_app_pool_size_per_environment(1)
                .with_external_pooler(ExternalPoolerKind::CloudflareHyperdrive)
                .with_database_backend_limit(100)
                .with_warm_reuse_ratio(0.20),
        )
        .expect("serverless report should build");

        assert_eq!(report.status, ServerlessConcurrencyStatus::Warning);
        assert_eq!(report.worst_case_app_pool_connections, Some(500));
        assert_eq!(report.direct_database_backend_upper_bound, None);
        assert_eq!(report.connection_churn_risk, RiskLevel::High);
        assert!(report
            .findings
            .iter()
            .any(|finding| finding.code == "SERVERLESS_EXTERNAL_POOLER_REVIEW"));
    }

    #[test]
    fn missing_capacity_evidence_needs_review() {
        let report = plan_serverless_concurrency(
            &ServerlessConcurrencyInput::new(ServerlessPlatformKind::VercelFunctions)
                .with_database_backend_limit(100),
        )
        .expect("incomplete evidence should produce review report");

        assert_eq!(report.status, ServerlessConcurrencyStatus::NeedsReview);
        assert_eq!(report.confidence, EvidenceConfidence::Low);
        assert_eq!(report.worst_case_app_pool_connections, None);
    }

    #[test]
    fn invalid_values_return_typed_errors() {
        let pool_err = plan_serverless_concurrency(
            &ServerlessConcurrencyInput::new(ServerlessPlatformKind::AwsLambda)
                .with_app_pool_size_per_environment(0),
        )
        .expect_err("zero pool size should fail");
        assert_eq!(pool_err.code(), "INVALID_SERVERLESS_POOL_SIZE");

        let reuse_err = plan_serverless_concurrency(
            &ServerlessConcurrencyInput::new(ServerlessPlatformKind::AwsLambda)
                .with_warm_reuse_ratio(1.1),
        )
        .expect_err("invalid warm reuse should fail");
        assert_eq!(reuse_err.code(), "INVALID_WARM_REUSE_RATIO");
    }

    #[test]
    fn serverless_edge_paths_cover_caps_limits_and_unknown_poolers() {
        let reserved_only = plan_serverless_concurrency(
            &ServerlessConcurrencyInput::new(ServerlessPlatformKind::AzureFunctions)
                .with_reserved_concurrency(10)
                .with_app_pool_size_per_environment(2),
        )
        .expect("reserved-only input should assess");
        assert_eq!(reserved_only.effective_concurrency, Some(10));
        assert_eq!(reserved_only.status, ServerlessConcurrencyStatus::Warning);

        let max_only = plan_serverless_concurrency(
            &ServerlessConcurrencyInput::new(ServerlessPlatformKind::NetlifyFunctions)
                .with_max_concurrent_invocations(10)
                .with_app_pool_size_per_environment(2)
                .with_database_backend_limit(20)
                .with_warm_reuse_ratio(0.50),
        )
        .expect("max-only input should assess");
        assert_eq!(max_only.effective_concurrency, Some(10));
        assert_eq!(max_only.status, ServerlessConcurrencyStatus::Warning);

        let unknown_pooler = plan_serverless_concurrency(
            &ServerlessConcurrencyInput::new(ServerlessPlatformKind::GoogleCloudFunctions)
                .with_max_concurrent_invocations(10)
                .with_app_pool_size_per_environment(2)
                .with_external_pooler(ExternalPoolerKind::Unknown)
                .with_warm_reuse_ratio(0.70),
        )
        .expect("unknown pooler input should assess");
        assert_eq!(unknown_pooler.confidence, EvidenceConfidence::Low);
        assert!(unknown_pooler
            .findings
            .iter()
            .any(|finding| finding.code == "SERVERLESS_POOLER_KIND_UNKNOWN"));

        let near_limit = plan_serverless_concurrency(
            &ServerlessConcurrencyInput::new(ServerlessPlatformKind::AwsLambda)
                .with_max_concurrent_invocations(8)
                .with_app_pool_size_per_environment(2)
                .with_database_backend_limit(20)
                .with_warm_reuse_ratio(0.35),
        )
        .expect("near-limit input should assess");
        assert_eq!(near_limit.status, ServerlessConcurrencyStatus::Warning);
        assert!(near_limit
            .findings
            .iter()
            .any(|finding| finding.code == "SERVERLESS_CONNECTION_LIMIT_NEAR"));

        for input in [
            ServerlessConcurrencyInput::new(ServerlessPlatformKind::AwsLambda)
                .with_max_concurrent_invocations(0),
            ServerlessConcurrencyInput::new(ServerlessPlatformKind::AwsLambda)
                .with_reserved_concurrency(0),
            ServerlessConcurrencyInput::new(ServerlessPlatformKind::AwsLambda)
                .with_database_backend_limit(0),
            ServerlessConcurrencyInput::new(ServerlessPlatformKind::AwsLambda)
                .with_warm_reuse_ratio(f64::NAN),
        ] {
            assert_eq!(
                plan_serverless_concurrency(&input)
                    .expect_err("invalid serverless input should fail")
                    .code(),
                if input.max_concurrent_invocations == Some(0)
                    || input.reserved_concurrency == Some(0)
                {
                    "INVALID_SERVERLESS_CONCURRENCY"
                } else if input.database_backend_limit == Some(0) {
                    "INVALID_DATABASE_BACKEND_LIMIT"
                } else {
                    "INVALID_WARM_REUSE_RATIO"
                }
            );
        }

        assert_eq!(
            effective_concurrency(&ServerlessConcurrencyInput::new(
                ServerlessPlatformKind::AwsLambda
            )),
            None
        );
        assert_eq!(connection_churn_risk(Some(0.20)), RiskLevel::High);
        assert_eq!(
            min_confidence(EvidenceConfidence::High, EvidenceConfidence::High),
            EvidenceConfidence::High
        );
        assert_eq!(status_severity(ServerlessConcurrencyStatus::NeedsReview), 2);
        assert_eq!(status_severity(ServerlessConcurrencyStatus::Critical), 3);
        assert_eq!(
            external_pooler_confidence(Some(ExternalPoolerKind::PgBouncer)),
            EvidenceConfidence::Medium
        );
    }

    #[test]
    fn lifecycle_plan_includes_rollout_cleanup_and_cold_start_pressure() {
        let report = plan_serverless_lifecycle(
            &ServerlessLifecycleInput::new(ServerlessPlatformKind::AwsLambda)
                .with_active_environments(80)
                .with_pool_capacity(4, 2)
                .with_deployment_overlap_environments(20)
                .with_suspended_environments_pending_cleanup(10)
                .with_cold_start_environments_per_minute(30)
                .with_database_backend_limit(500),
        )
        .expect("lifecycle inputs should be valid");

        assert_eq!(report.active_peak_connections, 320);
        assert_eq!(report.deployment_peak_connections, 400);
        assert_eq!(report.cleanup_overlap_peak_connections, 360);
        assert_eq!(report.lifecycle_peak_connections, 440);
        assert_eq!(report.cold_start_prefill_connections_per_minute, 60);
        assert_eq!(report.status, ServerlessConcurrencyStatus::Warning);
        assert!(report
            .findings
            .iter()
            .any(|finding| finding.code == "SERVERLESS_DEPLOYMENT_OVERLAP"));
        assert!(report
            .findings
            .iter()
            .any(|finding| finding.code == "SERVERLESS_SUSPENDED_CLEANUP_OVERLAP"));
    }

    #[test]
    fn lifecycle_plan_reviews_unknown_budget_and_rejects_invalid_or_overflowing_inputs() {
        let no_limit = plan_serverless_lifecycle(
            &ServerlessLifecycleInput::new(ServerlessPlatformKind::VercelFunctions)
                .with_active_environments(2)
                .with_pool_capacity(3, 1),
        )
        .expect("missing budget should be reviewable");
        assert_eq!(no_limit.status, ServerlessConcurrencyStatus::NeedsReview);
        assert_eq!(no_limit.confidence, EvidenceConfidence::Medium);

        let invalid = [
            ServerlessLifecycleInput::new(ServerlessPlatformKind::AwsLambda)
                .with_active_environments(0)
                .with_pool_capacity(2, 1),
            ServerlessLifecycleInput::new(ServerlessPlatformKind::AwsLambda)
                .with_active_environments(1)
                .with_pool_capacity(0, 0),
            ServerlessLifecycleInput::new(ServerlessPlatformKind::AwsLambda)
                .with_active_environments(1)
                .with_pool_capacity(2, 3),
            ServerlessLifecycleInput::new(ServerlessPlatformKind::AwsLambda)
                .with_active_environments(1)
                .with_pool_capacity(2, 1)
                .with_database_backend_limit(0),
        ];
        for input in invalid {
            assert_eq!(
                plan_serverless_lifecycle(&input)
                    .expect_err("invalid lifecycle assumptions must be rejected")
                    .code(),
                "INVALID_SERVERLESS_LIFECYCLE"
            );
        }

        let overflow = ServerlessLifecycleInput::new(ServerlessPlatformKind::AwsLambda)
            .with_active_environments(u32::MAX)
            .with_pool_capacity(u32::MAX, 0)
            .with_deployment_overlap_environments(u32::MAX)
            .with_suspended_environments_pending_cleanup(u32::MAX);
        assert_eq!(
            plan_serverless_lifecycle(&overflow)
                .expect_err("unrepresentable connection estimates must be rejected")
                .code(),
            "INVALID_SERVERLESS_LIFECYCLE"
        );
    }
}
