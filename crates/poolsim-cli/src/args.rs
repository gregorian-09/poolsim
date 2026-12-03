use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use poolsim_core::types::{DistributionModel, QueueModel, SaturationLevel};

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum OutputFormat {
    Table,
    Json,
    Csv,
    Html,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliDistributionModel {
    LogNormal,
    Exponential,
    Empirical,
    Gamma,
}

impl From<CliDistributionModel> for DistributionModel {
    fn from(value: CliDistributionModel) -> Self {
        match value {
            CliDistributionModel::LogNormal => DistributionModel::LogNormal,
            CliDistributionModel::Exponential => DistributionModel::Exponential,
            CliDistributionModel::Empirical => DistributionModel::Empirical,
            CliDistributionModel::Gamma => DistributionModel::Gamma,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliQueueModel {
    Mmc,
    Mdc,
}

impl From<CliQueueModel> for QueueModel {
    fn from(value: CliQueueModel) -> Self {
        match value {
            CliQueueModel::Mmc => QueueModel::MMC,
            CliQueueModel::Mdc => QueueModel::MDC,
        }
    }
}

#[derive(Debug, Parser)]
#[command(name = "poolsim", version, about = "Connection pool sizing simulator")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(long, global = true, value_enum, default_value = "table")]
    pub format: OutputFormat,

    #[arg(long, global = true)]
    pub warn_exit: bool,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    Simulate(SimulateArgs),
    Evaluate(EvaluateArgs),
    Sweep(CommonArgs),
    Batch(BatchArgs),
    Compare(CompareArgs),
    Budget(BudgetArgs),
    Plan(PlanArgs),
    Graph(GraphArgs),
    Classify(ClassifyArgs),
    Check(CheckArgs),
    Diagnose(DiagnoseArgs),
    Import(ImportArgs),
    Gate(GateArgs),
    Guard(GuardArgs),
    Doctor(DoctorArgs),
    GenerateConfig(GenerateConfigArgs),
    Init(InitArgs),
}

#[derive(Debug, Clone, Args)]
pub struct GraphArgs {
    #[command(subcommand)]
    pub command: GraphCommands,
}

#[derive(Debug, Clone, Subcommand)]
pub enum GraphCommands {
    Ownership(ConnectionOwnershipArgs),
}

#[derive(Debug, Clone, Args)]
pub struct ConnectionOwnershipArgs {
    #[arg(long)]
    pub service_name: Option<String>,

    #[arg(
        long,
        alias = "instances",
        alias = "replicas",
        alias = "execution-environments"
    )]
    pub runtime_units: Option<u32>,

    #[arg(long, alias = "pool-size", alias = "pool-size-per-runtime-unit")]
    pub app_pool_size_per_runtime_unit: Option<u32>,

    #[arg(long, value_enum)]
    pub endpoint_kind: Option<CliEndpointConnectionKind>,

    #[arg(long, value_enum)]
    pub external_pooler: Option<CliExternalPoolerKind>,

    #[arg(long)]
    pub pooler_client_limit: Option<u32>,

    #[arg(long)]
    pub pooler_backend_limit: Option<u32>,

    #[arg(long)]
    pub database_backend_limit: Option<u32>,

    #[arg(long, value_enum)]
    pub session_pinning_risk: Option<CliRiskLevel>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliEndpointConnectionKind {
    DirectDatabase,
    SessionPooler,
    TransactionPooler,
    StatementPooler,
    DatabaseProxy,
    EdgePooler,
    HttpDataApi,
    Unknown,
}

impl From<CliEndpointConnectionKind> for poolsim_core::pooler::EndpointConnectionKind {
    fn from(value: CliEndpointConnectionKind) -> Self {
        match value {
            CliEndpointConnectionKind::DirectDatabase => Self::DirectDatabase,
            CliEndpointConnectionKind::SessionPooler => Self::SessionPooler,
            CliEndpointConnectionKind::TransactionPooler => Self::TransactionPooler,
            CliEndpointConnectionKind::StatementPooler => Self::StatementPooler,
            CliEndpointConnectionKind::DatabaseProxy => Self::DatabaseProxy,
            CliEndpointConnectionKind::EdgePooler => Self::EdgePooler,
            CliEndpointConnectionKind::HttpDataApi => Self::HttpDataApi,
            CliEndpointConnectionKind::Unknown => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliRiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

impl From<CliRiskLevel> for poolsim_core::types::RiskLevel {
    fn from(value: CliRiskLevel) -> Self {
        match value {
            CliRiskLevel::Low => Self::Low,
            CliRiskLevel::Medium => Self::Medium,
            CliRiskLevel::High => Self::High,
            CliRiskLevel::Critical => Self::Critical,
        }
    }
}

#[derive(Debug, Clone, Args)]
pub struct PlanArgs {
    #[command(subcommand)]
    pub command: PlanCommands,
}

#[derive(Debug, Clone, Subcommand)]
pub enum PlanCommands {
    Serverless(ServerlessPlanArgs),
    Lifecycle(ServerlessLifecyclePlanArgs),
    Proxy(ProxyCapacityPlanArgs),
}

#[derive(Debug, Clone, Args)]
pub struct ServerlessLifecyclePlanArgs {
    /// JSON file containing serverless lifecycle capacity assumptions.
    #[arg(long)]
    pub config: PathBuf,
}

#[derive(Debug, Clone, Args)]
pub struct ProxyCapacityPlanArgs {
    /// JSON file containing proxy capacity assumptions.
    #[arg(long)]
    pub config: PathBuf,
}

#[derive(Debug, Clone, Args)]
pub struct ServerlessPlanArgs {
    #[arg(long, value_enum)]
    pub platform: CliServerlessPlatformKind,

    #[arg(long)]
    pub max_concurrent_invocations: Option<u32>,

    #[arg(long)]
    pub reserved_concurrency: Option<u32>,

    #[arg(long, alias = "pool-size", alias = "pool-size-per-environment")]
    pub app_pool_size_per_environment: Option<u32>,

    #[arg(long)]
    pub uses_external_pooler: bool,

    #[arg(long, value_enum)]
    pub external_pooler: Option<CliExternalPoolerKind>,

    #[arg(long)]
    pub database_backend_limit: Option<u32>,

    #[arg(long)]
    pub warm_reuse_ratio: Option<f64>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliServerlessPlatformKind {
    AwsLambda,
    VercelFunctions,
    CloudflareWorkers,
    NetlifyFunctions,
    AzureFunctions,
    GoogleCloudFunctions,
    Unknown,
}

impl From<CliServerlessPlatformKind> for poolsim_core::serverless::ServerlessPlatformKind {
    fn from(value: CliServerlessPlatformKind) -> Self {
        match value {
            CliServerlessPlatformKind::AwsLambda => Self::AwsLambda,
            CliServerlessPlatformKind::VercelFunctions => Self::VercelFunctions,
            CliServerlessPlatformKind::CloudflareWorkers => Self::CloudflareWorkers,
            CliServerlessPlatformKind::NetlifyFunctions => Self::NetlifyFunctions,
            CliServerlessPlatformKind::AzureFunctions => Self::AzureFunctions,
            CliServerlessPlatformKind::GoogleCloudFunctions => Self::GoogleCloudFunctions,
            CliServerlessPlatformKind::Unknown => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliConfigFramework {
    Hikaricp,
    SpringBoot,
    Sqlalchemy,
    Prisma,
    NodePg,
    Sqlx,
    Deadpool,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliDatabaseKind {
    Postgres,
    Mysql,
    Sqlite,
    SqlServer,
}

#[derive(Debug, Clone, Args)]
pub struct ClassifyArgs {
    #[command(subcommand)]
    pub command: ClassifyCommands,
}

#[derive(Debug, Clone, Subcommand)]
pub enum ClassifyCommands {
    Endpoint(EndpointClassifyArgs),
}

#[derive(Debug, Clone, Args)]
pub struct EndpointClassifyArgs {
    #[arg(long, alias = "connection-string")]
    pub endpoint: String,

    #[arg(long, value_enum)]
    pub provider: Option<CliEndpointProviderKind>,

    #[arg(long, value_enum)]
    pub workflow: Option<CliDatabaseWorkflowKind>,
}

#[derive(Debug, Clone, Args)]
pub struct CheckArgs {
    #[command(subcommand)]
    pub command: CheckCommands,
}

#[derive(Debug, Clone, Subcommand)]
#[allow(clippy::large_enum_variant)]
pub enum CheckCommands {
    DbContention(DatabaseContentionCheckArgs),
    Pooler(PoolerCheckArgs),
    PoolScale(PoolScaleGateArgs),
    SessionState(SessionStateCheckArgs),
    TelemetryQuality(TelemetryQualityCheckArgs),
}

#[derive(Debug, Clone, Args)]
pub struct DiagnoseArgs {
    #[command(subcommand)]
    pub command: DiagnoseCommands,
}

#[derive(Debug, Clone, Subcommand)]
pub enum DiagnoseCommands {
    Leak(LeakDiagnosisArgs),
}

#[derive(Debug, Clone, Args)]
pub struct LeakDiagnosisArgs {
    /// JSON file containing ordered pool telemetry samples for one service.
    #[arg(long)]
    pub config: PathBuf,
}

#[derive(Debug, Clone, Args)]
pub struct DatabaseContentionCheckArgs {
    /// JSON file containing a `poolsim_core::contention::DatabaseContentionInput`.
    #[arg(long)]
    pub config: PathBuf,
}

#[derive(Debug, Clone, Args)]
pub struct PoolScaleGateArgs {
    /// JSON file containing a `poolsim_core::telemetry_quality::TelemetryQualityInput`.
    #[arg(long)]
    pub quality_config: PathBuf,

    /// Database connection limit available to this service allocation.
    #[arg(long)]
    pub database_max_connections: Option<u32>,

    /// Database connection slots reserved for administration or other workloads.
    #[arg(long, default_value_t = 0)]
    pub reserved_connections: u32,

    /// Operational headroom excluded from the application connection budget.
    #[arg(long, default_value_t = 0)]
    pub safety_margin_connections: u32,

    /// Number of application replicas receiving the recommended pool.
    #[arg(long, default_value_t = 1)]
    pub replicas: u32,

    /// Directly observed current service connection total.
    #[arg(long)]
    pub current_total_connections: Option<u32>,

    /// Optional JSON database-contention report input used to suppress unsafe scale-ups.
    #[arg(long)]
    pub contention_config: Option<PathBuf>,

    #[command(subcommand)]
    pub source: GateSourceCommands,
}

#[derive(Debug, Clone, Args)]
pub struct TelemetryQualityCheckArgs {
    /// JSON file containing a `poolsim_core::telemetry_quality::TelemetryQualityInput`.
    #[arg(long)]
    pub config: PathBuf,
}

#[derive(Debug, Clone, Args)]
pub struct PoolerCheckArgs {
    #[arg(long, value_enum)]
    pub pooler: CliExternalPoolerKind,

    #[arg(long, value_enum)]
    pub mode: CliMultiplexingMode,

    #[arg(long = "uses", value_enum)]
    pub features_used: Vec<CliSessionSemanticFeature>,

    #[arg(long, value_enum)]
    pub workflow: Option<CliDatabaseWorkflowKind>,

    #[arg(long)]
    pub max_prepared_statements: Option<u32>,

    #[arg(long)]
    pub resets_session_state: Option<bool>,
}

#[derive(Debug, Clone, Args)]
pub struct SessionStateCheckArgs {
    #[arg(long, value_enum)]
    pub client: CliClientLibraryKind,

    #[arg(long, value_enum)]
    pub pooler: CliExternalPoolerKind,

    #[arg(long, value_enum)]
    pub mode: CliMultiplexingMode,

    #[arg(long = "uses", value_enum)]
    pub features_used: Vec<CliSessionSemanticFeature>,

    #[arg(long, value_enum)]
    pub workflow: Option<CliDatabaseWorkflowKind>,

    #[arg(long)]
    pub max_prepared_statements: Option<u32>,

    #[arg(long)]
    pub resets_session_state: Option<bool>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliClientLibraryKind {
    GenericPostgres,
    Prisma,
    NodePostgres,
    Sqlx,
    SqlalchemyAsyncpg,
    Postgrest,
    PgJdbc,
    Unknown,
}

impl From<CliClientLibraryKind> for poolsim_core::pooler::ClientLibraryKind {
    fn from(value: CliClientLibraryKind) -> Self {
        match value {
            CliClientLibraryKind::GenericPostgres => Self::GenericPostgres,
            CliClientLibraryKind::Prisma => Self::Prisma,
            CliClientLibraryKind::NodePostgres => Self::NodePostgres,
            CliClientLibraryKind::Sqlx => Self::Sqlx,
            CliClientLibraryKind::SqlalchemyAsyncpg => Self::SqlalchemyAsyncpg,
            CliClientLibraryKind::Postgrest => Self::Postgrest,
            CliClientLibraryKind::PgJdbc => Self::PgJdbc,
            CliClientLibraryKind::Unknown => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliEndpointProviderKind {
    Supabase,
    Neon,
    PrismaPostgres,
    AwsRds,
    AwsRdsProxy,
    CloudflareHyperdrive,
    PgBouncer,
    Unknown,
}

impl From<CliEndpointProviderKind> for poolsim_core::pooler::EndpointProviderKind {
    fn from(value: CliEndpointProviderKind) -> Self {
        match value {
            CliEndpointProviderKind::Supabase => Self::Supabase,
            CliEndpointProviderKind::Neon => Self::Neon,
            CliEndpointProviderKind::PrismaPostgres => Self::PrismaPostgres,
            CliEndpointProviderKind::AwsRds => Self::AwsRds,
            CliEndpointProviderKind::AwsRdsProxy => Self::AwsRdsProxy,
            CliEndpointProviderKind::CloudflareHyperdrive => Self::CloudflareHyperdrive,
            CliEndpointProviderKind::PgBouncer => Self::PgBouncer,
            CliEndpointProviderKind::Unknown => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliDatabaseWorkflowKind {
    ApiTraffic,
    BackgroundWorker,
    ServerlessFunction,
    EdgeFunction,
    Migration,
    BackupRestore,
    DatabaseGui,
    Replication,
    LongRunningAnalytics,
    AdminTask,
    Unknown,
}

impl From<CliDatabaseWorkflowKind> for poolsim_core::pooler::DatabaseWorkflowKind {
    fn from(value: CliDatabaseWorkflowKind) -> Self {
        match value {
            CliDatabaseWorkflowKind::ApiTraffic => Self::ApiTraffic,
            CliDatabaseWorkflowKind::BackgroundWorker => Self::BackgroundWorker,
            CliDatabaseWorkflowKind::ServerlessFunction => Self::ServerlessFunction,
            CliDatabaseWorkflowKind::EdgeFunction => Self::EdgeFunction,
            CliDatabaseWorkflowKind::Migration => Self::Migration,
            CliDatabaseWorkflowKind::BackupRestore => Self::BackupRestore,
            CliDatabaseWorkflowKind::DatabaseGui => Self::DatabaseGui,
            CliDatabaseWorkflowKind::Replication => Self::Replication,
            CliDatabaseWorkflowKind::LongRunningAnalytics => Self::LongRunningAnalytics,
            CliDatabaseWorkflowKind::AdminTask => Self::AdminTask,
            CliDatabaseWorkflowKind::Unknown => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliExternalPoolerKind {
    PgBouncer,
    RdsProxy,
    Supavisor,
    PrismaPostgresPooler,
    NeonPooler,
    CloudflareHyperdrive,
    Unknown,
}

impl From<CliExternalPoolerKind> for poolsim_core::pooler::ExternalPoolerKind {
    fn from(value: CliExternalPoolerKind) -> Self {
        match value {
            CliExternalPoolerKind::PgBouncer => Self::PgBouncer,
            CliExternalPoolerKind::RdsProxy => Self::RdsProxy,
            CliExternalPoolerKind::Supavisor => Self::Supavisor,
            CliExternalPoolerKind::PrismaPostgresPooler => Self::PrismaPostgresPooler,
            CliExternalPoolerKind::NeonPooler => Self::NeonPooler,
            CliExternalPoolerKind::CloudflareHyperdrive => Self::CloudflareHyperdrive,
            CliExternalPoolerKind::Unknown => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliMultiplexingMode {
    None,
    Session,
    Transaction,
    Statement,
    ProviderManaged,
    Unknown,
}

impl From<CliMultiplexingMode> for poolsim_core::pooler::MultiplexingMode {
    fn from(value: CliMultiplexingMode) -> Self {
        match value {
            CliMultiplexingMode::None => Self::None,
            CliMultiplexingMode::Session => Self::Session,
            CliMultiplexingMode::Transaction => Self::Transaction,
            CliMultiplexingMode::Statement => Self::Statement,
            CliMultiplexingMode::ProviderManaged => Self::ProviderManaged,
            CliMultiplexingMode::Unknown => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliSessionSemanticFeature {
    SetStatement,
    ListenNotifyListener,
    NotifyOnly,
    PreparedStatements,
    ProtocolPreparedStatements,
    NamedPreparedStatements,
    TemporaryTables,
    HoldCursors,
    AdvisoryLocks,
    SessionVariables,
    Migrations,
    LongRunningQuery,
    InteractiveTransaction,
    CopyProtocol,
    Unknown,
}

impl From<CliSessionSemanticFeature> for poolsim_core::pooler::SessionSemanticFeature {
    fn from(value: CliSessionSemanticFeature) -> Self {
        match value {
            CliSessionSemanticFeature::SetStatement => Self::SetStatement,
            CliSessionSemanticFeature::ListenNotifyListener => Self::ListenNotifyListener,
            CliSessionSemanticFeature::NotifyOnly => Self::NotifyOnly,
            CliSessionSemanticFeature::PreparedStatements => Self::PreparedStatements,
            CliSessionSemanticFeature::ProtocolPreparedStatements => {
                Self::ProtocolPreparedStatements
            }
            CliSessionSemanticFeature::NamedPreparedStatements => Self::NamedPreparedStatements,
            CliSessionSemanticFeature::TemporaryTables => Self::TemporaryTables,
            CliSessionSemanticFeature::HoldCursors => Self::HoldCursors,
            CliSessionSemanticFeature::AdvisoryLocks => Self::AdvisoryLocks,
            CliSessionSemanticFeature::SessionVariables => Self::SessionVariables,
            CliSessionSemanticFeature::Migrations => Self::Migrations,
            CliSessionSemanticFeature::LongRunningQuery => Self::LongRunningQuery,
            CliSessionSemanticFeature::InteractiveTransaction => Self::InteractiveTransaction,
            CliSessionSemanticFeature::CopyProtocol => Self::CopyProtocol,
            CliSessionSemanticFeature::Unknown => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Args)]
pub struct InitArgs {
    #[arg(long, value_enum, default_value = "sqlx")]
    pub framework: CliConfigFramework,

    #[arg(long, value_enum, default_value = "postgres")]
    pub database: CliDatabaseKind,

    #[arg(long, default_value_t = 180.0)]
    pub expected_rps: f64,
    #[arg(long, default_value_t = 8.0)]
    pub p50: f64,
    #[arg(long, default_value_t = 30.0)]
    pub p95: f64,
    #[arg(long, default_value_t = 70.0)]
    pub p99: f64,

    #[arg(long, default_value_t = 100)]
    pub max_server_connections: u32,
    #[arg(
        long,
        alias = "connection-establishment-overhead-ms",
        default_value_t = 0.0
    )]
    pub connection_overhead_ms: f64,
    #[arg(long)]
    pub idle_timeout_ms: Option<u64>,
    #[arg(long, default_value_t = 2)]
    pub min: u32,
    #[arg(long, default_value_t = 20)]
    pub max: u32,

    #[arg(long, default_value_t = 10_000)]
    pub iterations: u32,
    #[arg(long)]
    pub seed: Option<u64>,
    #[arg(long, default_value_t = 45.0)]
    pub target_wait_p99_ms: f64,
    #[arg(long, default_value_t = 0.85)]
    pub max_acceptable_rho: f64,

    #[arg(long, default_value = "poolsim.json")]
    pub output: PathBuf,
    #[arg(long, default_value = "poolsim-gate-policy.toml")]
    pub policy_output: PathBuf,
    #[arg(long)]
    pub force: bool,
}

#[derive(Debug, Clone, Args)]
pub struct SimulateArgs {
    #[command(flatten)]
    pub common: CommonArgs,

    #[arg(long)]
    pub pool_size: Option<u32>,

    #[arg(long, conflicts_with = "pool_size")]
    pub sweep: bool,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliConnectionOverheadProfile {
    Postgres,
    Mysql,
    SqlServer,
    Sqlite,
    PgBouncer,
    RdsProxy,
}

impl From<CliConnectionOverheadProfile> for poolsim_core::ConnectionOverheadProfile {
    fn from(value: CliConnectionOverheadProfile) -> Self {
        match value {
            CliConnectionOverheadProfile::Postgres => Self::Postgres,
            CliConnectionOverheadProfile::Mysql => Self::Mysql,
            CliConnectionOverheadProfile::SqlServer => Self::SqlServer,
            CliConnectionOverheadProfile::Sqlite => Self::Sqlite,
            CliConnectionOverheadProfile::PgBouncer => Self::PgBouncer,
            CliConnectionOverheadProfile::RdsProxy => Self::RdsProxy,
        }
    }
}

#[derive(Debug, Clone, Args)]
pub struct CommonArgs {
    #[arg(long)]
    pub config: Option<PathBuf>,

    #[arg(long)]
    pub rps: Option<f64>,
    #[arg(long)]
    pub p50: Option<f64>,
    #[arg(long)]
    pub p95: Option<f64>,
    #[arg(long)]
    pub p99: Option<f64>,
    #[arg(long)]
    pub samples_file: Option<PathBuf>,

    #[arg(long)]
    pub max_server_connections: Option<u32>,
    #[arg(long, alias = "connection-establishment-overhead-ms")]
    pub connection_overhead_ms: Option<f64>,
    #[arg(long, value_enum)]
    pub connection_profile: Option<CliConnectionOverheadProfile>,
    #[arg(long)]
    pub idle_timeout_ms: Option<u64>,
    #[arg(long)]
    pub min: Option<u32>,
    #[arg(long)]
    pub max: Option<u32>,

    #[arg(long)]
    pub iterations: Option<u32>,
    #[arg(long)]
    pub seed: Option<u64>,
    #[arg(long, value_enum)]
    pub distribution: Option<CliDistributionModel>,
    #[arg(long, value_enum)]
    pub queue_model: Option<CliQueueModel>,
    #[arg(long)]
    pub target_wait_p99_ms: Option<f64>,
    #[arg(long)]
    pub max_acceptable_rho: Option<f64>,

    #[arg(long)]
    pub explain: bool,
}

#[derive(Debug, Clone, Args)]
pub struct EvaluateArgs {
    #[command(flatten)]
    pub common: CommonArgs,

    #[arg(long)]
    pub pool_size: u32,
}

#[derive(Debug, Clone, Args)]
pub struct BatchArgs {
    #[arg(long)]
    pub config: PathBuf,
}

#[derive(Debug, Clone, Args)]
pub struct CompareArgs {
    #[arg(long)]
    pub config: PathBuf,

    #[arg(long)]
    pub baseline: Option<String>,
}

#[derive(Debug, Clone, Args)]
pub struct BudgetArgs {
    #[arg(long)]
    pub config: PathBuf,
}

#[derive(Debug, Clone, Args)]
pub struct ImportArgs {
    #[command(subcommand)]
    pub command: ImportCommands,
}

#[derive(Debug, Clone, Args)]
pub struct GateArgs {
    #[arg(long)]
    pub policy: Option<PathBuf>,

    #[arg(long, value_enum)]
    pub max_saturation: Option<CliSaturationLevel>,
    #[arg(long)]
    pub max_pool_increase_percent: Option<f64>,
    #[arg(long)]
    pub max_additional_connections: Option<u32>,
    #[arg(long)]
    pub max_recommended_pool_size: Option<u32>,
    #[arg(long)]
    pub max_recommended_p99_queue_wait_ms: Option<f64>,
    #[arg(long)]
    pub max_recommended_mean_queue_wait_ms: Option<f64>,
    #[arg(long)]
    pub max_recommended_rho: Option<f64>,
    #[arg(long)]
    pub max_current_p99_queue_wait_ms: Option<f64>,
    #[arg(long)]
    pub max_current_mean_queue_wait_ms: Option<f64>,
    #[arg(long)]
    pub max_current_rho: Option<f64>,
    #[arg(long)]
    pub expected_pool_size: Option<u32>,

    #[command(subcommand)]
    pub source: GateSourceCommands,
}

#[derive(Debug, Clone, Subcommand)]
#[allow(clippy::large_enum_variant)]
pub enum GateSourceCommands {
    Telemetry(TelemetryImportArgs),
    Prometheus(PrometheusImportArgs),
    Otlp(OtlpImportArgs),
}

#[derive(Debug, Clone, Args)]
pub struct GuardArgs {
    #[arg(long)]
    pub policy: Option<PathBuf>,

    #[arg(long, value_enum)]
    pub max_saturation: Option<CliSaturationLevel>,
    #[arg(long)]
    pub max_pool_increase_percent: Option<f64>,
    #[arg(long)]
    pub max_additional_connections: Option<u32>,
    #[arg(long)]
    pub max_recommended_pool_size: Option<u32>,
    #[arg(long)]
    pub max_recommended_p99_queue_wait_ms: Option<f64>,
    #[arg(long)]
    pub max_recommended_mean_queue_wait_ms: Option<f64>,
    #[arg(long)]
    pub max_recommended_rho: Option<f64>,
    #[arg(long)]
    pub max_current_p99_queue_wait_ms: Option<f64>,
    #[arg(long)]
    pub max_current_mean_queue_wait_ms: Option<f64>,
    #[arg(long)]
    pub max_current_rho: Option<f64>,
    #[arg(long)]
    pub expected_pool_size: Option<u32>,

    #[command(subcommand)]
    pub source: GateSourceCommands,
}

#[derive(Debug, Clone, Args)]
pub struct DoctorArgs {
    #[command(subcommand)]
    pub source: DoctorSourceCommands,
}

#[derive(Debug, Clone, Subcommand)]
#[allow(clippy::large_enum_variant)]
pub enum DoctorSourceCommands {
    Telemetry(TelemetryImportArgs),
    Prometheus(PrometheusImportArgs),
    Otlp(OtlpImportArgs),
    PgbouncerPools(PgbouncerPoolsDoctorArgs),
}

#[derive(Debug, Clone, Args)]
pub struct PgbouncerPoolsDoctorArgs {
    #[command(flatten)]
    pub pooler: PgbouncerPoolsImportArgs,

    /// Active connections reported by the application pool.
    #[arg(long)]
    pub application_active: Option<u32>,

    /// Configured maximum connections for the application pool.
    #[arg(long)]
    pub application_max: Option<u32>,

    /// Application requests waiting for a pool connection.
    #[arg(long)]
    pub application_waiting: Option<u32>,
}

#[derive(Debug, Clone, Args)]
pub struct GenerateConfigArgs {
    #[arg(long, value_enum)]
    pub framework: CliConfigFramework,

    #[arg(long)]
    pub min_idle: Option<u32>,

    #[arg(long, default_value_t = 30_000)]
    pub connection_timeout_ms: u64,

    #[arg(long, default_value_t = 600_000)]
    pub idle_timeout_ms: u64,

    #[arg(long, default_value = "DATABASE_URL")]
    pub database_url_env: String,

    #[arg(long, default_value = "poolsim-recommended-pool")]
    pub pool_name: String,

    #[command(subcommand)]
    pub source: GenerateConfigSourceCommands,
}

#[derive(Debug, Clone, Subcommand)]
pub enum GenerateConfigSourceCommands {
    Telemetry(TelemetryImportArgs),
    Prometheus(PrometheusImportArgs),
    Otlp(OtlpImportArgs),
    Simulate(CommonArgs),
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliSaturationLevel {
    Ok,
    Warning,
    Critical,
}

impl From<CliSaturationLevel> for SaturationLevel {
    fn from(value: CliSaturationLevel) -> Self {
        match value {
            CliSaturationLevel::Ok => SaturationLevel::Ok,
            CliSaturationLevel::Warning => SaturationLevel::Warning,
            CliSaturationLevel::Critical => SaturationLevel::Critical,
        }
    }
}

#[derive(Debug, Clone, Subcommand)]
#[allow(clippy::large_enum_variant)]
pub enum ImportCommands {
    Telemetry(TelemetryImportArgs),
    Prometheus(PrometheusImportArgs),
    Otlp(OtlpImportArgs),
    PoolerEvidence(PoolerEvidenceImportArgs),
    PgbouncerPools(PgbouncerPoolsImportArgs),
    PgbouncerTimeseries(PgbouncerTimeseriesImportArgs),
    PoolMetrics(PoolMetricsImportArgs),
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliPoolMetricsSource {
    HikariMicrometer,
    NodePostgres,
    PrismaMetricsV6,
    SqlAlchemyQueuePool,
    Sqlx,
    Deadpool,
}

impl From<CliPoolMetricsSource> for poolsim_core::pool_metrics::PoolMetricsSource {
    fn from(value: CliPoolMetricsSource) -> Self {
        use poolsim_core::pool_metrics::PoolMetricsSource as Source;
        match value {
            CliPoolMetricsSource::HikariMicrometer => Source::HikariMicrometer,
            CliPoolMetricsSource::NodePostgres => Source::NodePostgres,
            CliPoolMetricsSource::PrismaMetricsV6 => Source::PrismaMetricsV6,
            CliPoolMetricsSource::SqlAlchemyQueuePool => Source::SqlAlchemyQueuePool,
            CliPoolMetricsSource::Sqlx => Source::Sqlx,
            CliPoolMetricsSource::Deadpool => Source::Deadpool,
        }
    }
}

#[derive(Debug, Clone, Args)]
pub struct PoolMetricsImportArgs {
    /// Framework source shape used to interpret the JSON snapshot.
    #[arg(long, value_enum)]
    pub source: CliPoolMetricsSource,
    /// JSON file containing the source snapshot.
    #[arg(long)]
    pub config: PathBuf,
    /// Configured maximum when the source does not export it.
    #[arg(long)]
    pub max_connections: Option<u32>,
}

#[derive(Debug, Clone, Args)]
pub struct PoolerEvidenceImportArgs {
    #[arg(long)]
    pub config: PathBuf,
}

#[derive(Debug, Clone, Args)]
pub struct PgbouncerPoolsImportArgs {
    #[arg(long, alias = "input")]
    pub file: PathBuf,

    #[arg(long)]
    pub label: Option<String>,

    #[arg(long, value_enum)]
    pub mode: Option<CliMultiplexingMode>,

    #[arg(long)]
    pub pooler_client_limit: Option<u32>,

    #[arg(long)]
    pub pooler_backend_limit: Option<u32>,
}

#[derive(Debug, Clone, Args)]
pub struct PgbouncerTimeseriesImportArgs {
    /// JSON file containing the previous [`poolsim_core::pooler::PgbouncerTimeSeriesSample`].
    #[arg(long)]
    pub previous: PathBuf,

    /// JSON file containing the current [`poolsim_core::pooler::PgbouncerTimeSeriesSample`].
    #[arg(long)]
    pub current: PathBuf,
}

#[derive(Debug, Clone, Args)]
pub struct TelemetryImportArgs {
    #[arg(long)]
    pub config: PathBuf,

    #[arg(long)]
    pub current_pool_size: Option<u32>,
}

#[derive(Debug, Clone, Args)]
pub struct OtlpImportArgs {
    #[arg(long)]
    pub config: PathBuf,

    #[arg(long, default_value = "poolsim.rps")]
    pub rps_metric: String,
    #[arg(long, default_value = "poolsim.latency.p50_ms")]
    pub p50_metric: String,
    #[arg(long, default_value = "poolsim.latency.p95_ms")]
    pub p95_metric: String,
    #[arg(long, default_value = "poolsim.latency.p99_ms")]
    pub p99_metric: String,

    #[arg(long)]
    pub service_name: Option<String>,
    #[arg(long)]
    pub window: Option<String>,
    #[arg(long)]
    pub observed_at: Option<String>,

    #[arg(long)]
    pub current_pool_size: u32,
    #[arg(long)]
    pub max_server_connections: u32,
    #[arg(
        long,
        alias = "connection-establishment-overhead-ms",
        default_value_t = 0.0
    )]
    pub connection_overhead_ms: f64,
    #[arg(long)]
    pub idle_timeout_ms: Option<u64>,
    #[arg(long)]
    pub min: u32,
    #[arg(long)]
    pub max: u32,

    #[arg(long)]
    pub iterations: Option<u32>,
    #[arg(long)]
    pub seed: Option<u64>,
    #[arg(long, value_enum)]
    pub distribution: Option<CliDistributionModel>,
    #[arg(long, value_enum)]
    pub queue_model: Option<CliQueueModel>,
    #[arg(long)]
    pub target_wait_p99_ms: Option<f64>,
    #[arg(long)]
    pub max_acceptable_rho: Option<f64>,
}

#[derive(Debug, Clone, Args)]
pub struct PrometheusImportArgs {
    #[arg(
        long,
        conflicts_with = "response_file",
        required_unless_present = "response_file"
    )]
    pub endpoint: Option<String>,

    #[arg(
        long,
        conflicts_with = "endpoint",
        required_unless_present = "endpoint"
    )]
    pub response_file: Option<PathBuf>,

    #[arg(long, required_unless_present = "response_file")]
    pub rps_query: Option<String>,
    #[arg(long, required_unless_present = "response_file")]
    pub p50_query: Option<String>,
    #[arg(long, required_unless_present = "response_file")]
    pub p95_query: Option<String>,
    #[arg(long, required_unless_present = "response_file")]
    pub p99_query: Option<String>,

    #[arg(long)]
    pub header: Vec<String>,

    #[arg(long)]
    pub service_name: Option<String>,
    #[arg(long)]
    pub window: Option<String>,
    #[arg(long)]
    pub observed_at: Option<String>,

    #[arg(long)]
    pub current_pool_size: u32,
    #[arg(long)]
    pub max_server_connections: u32,
    #[arg(
        long,
        alias = "connection-establishment-overhead-ms",
        default_value_t = 0.0
    )]
    pub connection_overhead_ms: f64,
    #[arg(long)]
    pub idle_timeout_ms: Option<u64>,
    #[arg(long)]
    pub min: u32,
    #[arg(long)]
    pub max: u32,

    #[arg(long)]
    pub iterations: Option<u32>,
    #[arg(long)]
    pub seed: Option<u64>,
    #[arg(long, value_enum)]
    pub distribution: Option<CliDistributionModel>,
    #[arg(long, value_enum)]
    pub queue_model: Option<CliQueueModel>,
    #[arg(long)]
    pub target_wait_p99_ms: Option<f64>,
    #[arg(long)]
    pub max_acceptable_rho: Option<f64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_distribution_model_maps_to_core_enum() {
        assert_eq!(
            DistributionModel::from(CliDistributionModel::LogNormal),
            DistributionModel::LogNormal
        );
        assert_eq!(
            DistributionModel::from(CliDistributionModel::Exponential),
            DistributionModel::Exponential
        );
        assert_eq!(
            DistributionModel::from(CliDistributionModel::Empirical),
            DistributionModel::Empirical
        );
        assert_eq!(
            DistributionModel::from(CliDistributionModel::Gamma),
            DistributionModel::Gamma
        );
    }

    #[test]
    fn cli_queue_model_maps_to_core_enum() {
        assert_eq!(QueueModel::from(CliQueueModel::Mmc), QueueModel::MMC);
        assert_eq!(QueueModel::from(CliQueueModel::Mdc), QueueModel::MDC);
    }

    #[test]
    fn cli_connection_profile_maps_to_core_enum() {
        assert!(matches!(
            poolsim_core::ConnectionOverheadProfile::from(CliConnectionOverheadProfile::Postgres),
            poolsim_core::ConnectionOverheadProfile::Postgres
        ));
        assert!(matches!(
            poolsim_core::ConnectionOverheadProfile::from(CliConnectionOverheadProfile::Mysql),
            poolsim_core::ConnectionOverheadProfile::Mysql
        ));
        assert!(matches!(
            poolsim_core::ConnectionOverheadProfile::from(CliConnectionOverheadProfile::SqlServer),
            poolsim_core::ConnectionOverheadProfile::SqlServer
        ));
        assert!(matches!(
            poolsim_core::ConnectionOverheadProfile::from(CliConnectionOverheadProfile::Sqlite),
            poolsim_core::ConnectionOverheadProfile::Sqlite
        ));
        assert!(matches!(
            poolsim_core::ConnectionOverheadProfile::from(CliConnectionOverheadProfile::PgBouncer),
            poolsim_core::ConnectionOverheadProfile::PgBouncer
        ));
        assert!(matches!(
            poolsim_core::ConnectionOverheadProfile::from(CliConnectionOverheadProfile::RdsProxy),
            poolsim_core::ConnectionOverheadProfile::RdsProxy
        ));
    }

    #[test]
    fn parser_handles_connection_profile_flag() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "simulate",
            "--rps",
            "180",
            "--p50",
            "8",
            "--p95",
            "30",
            "--p99",
            "70",
            "--max-server-connections",
            "100",
            "--connection-profile",
            "rds-proxy",
            "--min",
            "2",
            "--max",
            "20",
        ])
        .expect("connection profile flag should parse");
        match cli.command {
            Commands::Simulate(args) => {
                assert!(matches!(
                    args.common.connection_profile,
                    Some(CliConnectionOverheadProfile::RdsProxy)
                ));
            }
            _ => panic!("expected simulate command"),
        }
    }

    #[test]
    fn parser_handles_explain_flag() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "simulate",
            "--config",
            "poolsim.json",
            "--explain",
        ])
        .expect("explain flag should parse");
        match cli.command {
            Commands::Simulate(args) => assert!(args.common.explain),
            _ => panic!("expected simulate command"),
        }
    }

    #[test]
    fn parser_handles_leak_diagnosis_config() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "--format",
            "json",
            "diagnose",
            "leak",
            "--config",
            "pool-window.json",
        ])
        .expect("leak diagnosis command should parse");

        assert!(matches!(cli.format, OutputFormat::Json));
        match cli.command {
            Commands::Diagnose(DiagnoseArgs {
                command: DiagnoseCommands::Leak(args),
            }) => assert_eq!(args.config, PathBuf::from("pool-window.json")),
            _ => panic!("expected leak diagnosis command"),
        }
    }

    #[test]
    fn parser_handles_html_output_format() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "--format",
            "html",
            "simulate",
            "--config",
            "poolsim.json",
        ])
        .expect("html output format should parse");
        assert!(matches!(cli.format, OutputFormat::Html));
    }

    #[test]
    fn parser_handles_session_state_check_subcommand() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "check",
            "session-state",
            "--client",
            "sqlx",
            "--pooler",
            "pg-bouncer",
            "--mode",
            "transaction",
            "--uses",
            "prepared-statements",
            "--workflow",
            "api-traffic",
            "--max-prepared-statements",
            "100",
            "--resets-session-state",
            "true",
        ])
        .expect("session-state check should parse");

        match cli.command {
            Commands::Check(args) => match args.command {
                CheckCommands::SessionState(args) => {
                    assert!(matches!(args.client, CliClientLibraryKind::Sqlx));
                    assert!(matches!(args.pooler, CliExternalPoolerKind::PgBouncer));
                    assert!(matches!(args.mode, CliMultiplexingMode::Transaction));
                    assert_eq!(args.features_used.len(), 1);
                    assert!(matches!(
                        args.workflow,
                        Some(CliDatabaseWorkflowKind::ApiTraffic)
                    ));
                    assert_eq!(args.max_prepared_statements, Some(100));
                    assert_eq!(args.resets_session_state, Some(true));
                }
                _ => panic!("expected session-state check"),
            },
            _ => panic!("expected check command"),
        }
    }

    #[test]
    fn parser_handles_telemetry_quality_check_subcommand() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "check",
            "telemetry-quality",
            "--config",
            "quality.json",
        ])
        .expect("telemetry-quality check should parse");

        match cli.command {
            Commands::Check(args) => match args.command {
                CheckCommands::TelemetryQuality(args) => {
                    assert_eq!(args.config, PathBuf::from("quality.json"));
                }
                _ => panic!("expected telemetry-quality check"),
            },
            _ => panic!("expected check command"),
        }
    }

    #[test]
    fn parser_handles_pool_scale_check_subcommand() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "check",
            "pool-scale",
            "--quality-config",
            "quality.json",
            "--database-max-connections",
            "100",
            "--reserved-connections",
            "10",
            "--safety-margin-connections",
            "5",
            "--replicas",
            "3",
            "--current-total-connections",
            "21",
            "telemetry",
            "--config",
            "telemetry.json",
        ])
        .expect("pool-scale check should parse");

        match cli.command {
            Commands::Check(args) => match args.command {
                CheckCommands::PoolScale(args) => {
                    assert_eq!(args.quality_config, PathBuf::from("quality.json"));
                    assert_eq!(args.database_max_connections, Some(100));
                    assert_eq!(args.reserved_connections, 10);
                    assert_eq!(args.safety_margin_connections, 5);
                    assert_eq!(args.replicas, 3);
                    assert_eq!(args.current_total_connections, Some(21));
                    assert_eq!(args.contention_config, None);
                }
                _ => panic!("expected pool-scale check"),
            },
            _ => panic!("expected check command"),
        }
    }

    #[test]
    fn parser_handles_database_contention_check_subcommand() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "check",
            "db-contention",
            "--config",
            "contention.json",
        ])
        .expect("db-contention check should parse");

        match cli.command {
            Commands::Check(args) => match args.command {
                CheckCommands::DbContention(args) => {
                    assert_eq!(args.config, PathBuf::from("contention.json"));
                }
                _ => panic!("expected db-contention check"),
            },
            _ => panic!("expected check command"),
        }
    }

    #[test]
    fn cli_saturation_model_maps_to_core_enum() {
        assert_eq!(
            SaturationLevel::from(CliSaturationLevel::Ok),
            SaturationLevel::Ok
        );
        assert_eq!(
            SaturationLevel::from(CliSaturationLevel::Warning),
            SaturationLevel::Warning
        );
        assert_eq!(
            SaturationLevel::from(CliSaturationLevel::Critical),
            SaturationLevel::Critical
        );
    }

    #[test]
    fn parser_handles_init_subcommand() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "init",
            "--framework",
            "spring-boot",
            "--database",
            "mysql",
            "--expected-rps",
            "250",
            "--output",
            "poolsim.json",
            "--policy-output",
            "gate.toml",
            "--force",
        ])
        .expect("init args should parse");

        match cli.command {
            Commands::Init(args) => {
                assert!(matches!(args.framework, CliConfigFramework::SpringBoot));
                assert!(matches!(args.database, CliDatabaseKind::Mysql));
                assert_eq!(args.expected_rps, 250.0);
                assert_eq!(args.output, PathBuf::from("poolsim.json"));
                assert_eq!(args.policy_output, PathBuf::from("gate.toml"));
                assert!(args.force);
            }
            _ => panic!("expected init command"),
        }
    }

    #[test]
    fn parser_handles_generate_config_sources() {
        let telemetry_cli = Cli::try_parse_from([
            "poolsim",
            "--format",
            "json",
            "generate-config",
            "--framework",
            "sqlx",
            "--min-idle",
            "3",
            "--connection-timeout-ms",
            "4000",
            "--idle-timeout-ms",
            "120000",
            "--database-url-env",
            "APP_DATABASE_URL",
            "--pool-name",
            "checkout-pool",
            "telemetry",
            "--config",
            "telemetry.json",
        ])
        .expect("generate-config telemetry args should parse");
        match telemetry_cli.command {
            Commands::GenerateConfig(args) => {
                assert!(matches!(args.framework, CliConfigFramework::Sqlx));
                assert_eq!(args.min_idle, Some(3));
                assert_eq!(args.connection_timeout_ms, 4_000);
                assert_eq!(args.idle_timeout_ms, 120_000);
                assert_eq!(args.database_url_env, "APP_DATABASE_URL");
                assert_eq!(args.pool_name, "checkout-pool");
                match args.source {
                    GenerateConfigSourceCommands::Telemetry(telemetry) => {
                        assert_eq!(telemetry.config, PathBuf::from("telemetry.json"));
                    }
                    _ => panic!("expected telemetry source"),
                }
            }
            _ => panic!("expected generate-config command"),
        }

        let prometheus_cli = Cli::try_parse_from([
            "poolsim",
            "generate-config",
            "--framework",
            "spring-boot",
            "prometheus",
            "--response-file",
            "prometheus.json",
            "--current-pool-size",
            "8",
            "--max-server-connections",
            "100",
            "--min",
            "2",
            "--max",
            "20",
        ])
        .expect("generate-config prometheus args should parse");
        assert!(matches!(
            prometheus_cli.command,
            Commands::GenerateConfig(GenerateConfigArgs {
                source: GenerateConfigSourceCommands::Prometheus(_),
                ..
            })
        ));

        let simulate_cli = Cli::try_parse_from([
            "poolsim",
            "generate-config",
            "--framework",
            "node-pg",
            "simulate",
            "--config",
            "cli-config.json",
        ])
        .expect("generate-config simulate args should parse");
        assert!(matches!(
            simulate_cli.command,
            Commands::GenerateConfig(GenerateConfigArgs {
                source: GenerateConfigSourceCommands::Simulate(_),
                ..
            })
        ));
    }

    #[test]
    fn parser_supports_global_flags_and_aliases() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "--format",
            "json",
            "--warn-exit",
            "simulate",
            "--rps",
            "120",
            "--p50",
            "5",
            "--p95",
            "15",
            "--p99",
            "30",
            "--max-server-connections",
            "80",
            "--connection-establishment-overhead-ms",
            "1.5",
            "--min",
            "2",
            "--max",
            "16",
            "--queue-model",
            "mdc",
            "--distribution",
            "gamma",
        ])
        .expect("CLI args should parse");

        assert!(cli.warn_exit);
        assert!(matches!(cli.format, OutputFormat::Json));
        assert!(matches!(cli.command, Commands::Simulate(_)));
    }

    #[test]
    fn parser_handles_batch_subcommand() {
        let cli = Cli::try_parse_from(["poolsim", "batch", "--config", "batch.json"])
            .expect("batch args should parse");
        match cli.command {
            Commands::Batch(args) => {
                assert_eq!(args.config, PathBuf::from("batch.json"));
            }
            _ => panic!("expected batch command"),
        }
    }

    #[test]
    fn parser_handles_compare_subcommand() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "--format",
            "json",
            "compare",
            "--config",
            "scenarios.json",
            "--baseline",
            "normal",
        ])
        .expect("compare args should parse");

        match cli.command {
            Commands::Compare(args) => {
                assert_eq!(args.config, PathBuf::from("scenarios.json"));
                assert_eq!(args.baseline.as_deref(), Some("normal"));
            }
            _ => panic!("expected compare command"),
        }
    }

    #[test]
    fn parser_handles_budget_subcommand() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "--format",
            "csv",
            "budget",
            "--config",
            "budget.json",
        ])
        .expect("budget args should parse");

        match cli.command {
            Commands::Budget(args) => {
                assert_eq!(args.config, PathBuf::from("budget.json"));
            }
            _ => panic!("expected budget command"),
        }
    }

    #[test]
    fn parser_handles_import_telemetry_subcommand() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "--format",
            "json",
            "import",
            "telemetry",
            "--config",
            "telemetry.json",
            "--current-pool-size",
            "12",
        ])
        .expect("import telemetry args should parse");

        match cli.command {
            Commands::Import(args) => match args.command {
                ImportCommands::Telemetry(telemetry) => {
                    assert_eq!(telemetry.config, PathBuf::from("telemetry.json"));
                    assert_eq!(telemetry.current_pool_size, Some(12));
                }
                ImportCommands::Prometheus(_)
                | ImportCommands::Otlp(_)
                | ImportCommands::PoolerEvidence(_)
                | ImportCommands::PgbouncerPools(_)
                | ImportCommands::PgbouncerTimeseries(_)
                | ImportCommands::PoolMetrics(_) => {
                    panic!("expected telemetry import")
                }
            },
            _ => panic!("expected import telemetry command"),
        }
    }

    #[test]
    fn parser_handles_import_otlp_subcommand() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "import",
            "otlp",
            "--config",
            "otlp.json",
            "--service-name",
            "checkout-api",
            "--current-pool-size",
            "8",
            "--max-server-connections",
            "100",
            "--min",
            "2",
            "--max",
            "20",
        ])
        .expect("OTLP import args should parse");
        match cli.command {
            Commands::Import(args) => match args.command {
                ImportCommands::Otlp(otlp) => {
                    assert_eq!(otlp.config, PathBuf::from("otlp.json"));
                    assert_eq!(otlp.service_name.as_deref(), Some("checkout-api"));
                    assert_eq!(otlp.current_pool_size, 8);
                }
                _ => panic!("expected OTLP import"),
            },
            _ => panic!("expected import command"),
        }
    }

    #[test]
    fn parser_handles_import_pooler_evidence_subcommand() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "import",
            "pooler-evidence",
            "--config",
            "pooler-evidence.json",
        ])
        .expect("pooler evidence import args should parse");
        match cli.command {
            Commands::Import(args) => match args.command {
                ImportCommands::PoolerEvidence(args) => {
                    assert_eq!(args.config, PathBuf::from("pooler-evidence.json"));
                }
                _ => panic!("expected pooler evidence import"),
            },
            _ => panic!("expected import command"),
        }
    }

    #[test]
    fn parser_handles_import_pgbouncer_pools_subcommand() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "import",
            "pgbouncer-pools",
            "--file",
            "show-pools.csv",
            "--label",
            "checkout-prod",
            "--mode",
            "transaction",
            "--pooler-client-limit",
            "500",
            "--pooler-backend-limit",
            "30",
        ])
        .expect("PgBouncer pools import args should parse");
        match cli.command {
            Commands::Import(args) => match args.command {
                ImportCommands::PgbouncerPools(args) => {
                    assert_eq!(args.file, PathBuf::from("show-pools.csv"));
                    assert_eq!(args.label.as_deref(), Some("checkout-prod"));
                    assert!(matches!(args.mode, Some(CliMultiplexingMode::Transaction)));
                    assert_eq!(args.pooler_client_limit, Some(500));
                    assert_eq!(args.pooler_backend_limit, Some(30));
                }
                _ => panic!("expected PgBouncer pools import"),
            },
            _ => panic!("expected import command"),
        }
    }

    #[test]
    fn parser_handles_import_pgbouncer_timeseries_subcommand() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "import",
            "pgbouncer-timeseries",
            "--previous",
            "previous.json",
            "--current",
            "current.json",
        ])
        .expect("PgBouncer time-series import args should parse");

        match cli.command {
            Commands::Import(args) => match args.command {
                ImportCommands::PgbouncerTimeseries(args) => {
                    assert_eq!(args.previous, PathBuf::from("previous.json"));
                    assert_eq!(args.current, PathBuf::from("current.json"));
                }
                _ => panic!("expected PgBouncer time-series import"),
            },
            _ => panic!("expected import command"),
        }
    }

    #[test]
    fn parser_handles_import_prometheus_subcommand() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "--format",
            "json",
            "import",
            "prometheus",
            "--endpoint",
            "http://localhost:9090",
            "--rps-query",
            "sum(rate(http_requests_total[5m]))",
            "--p50-query",
            "histogram_quantile(0.50, sum by (le) (rate(http_request_duration_seconds_bucket[5m]))) * 1000",
            "--p95-query",
            "histogram_quantile(0.95, sum by (le) (rate(http_request_duration_seconds_bucket[5m]))) * 1000",
            "--p99-query",
            "histogram_quantile(0.99, sum by (le) (rate(http_request_duration_seconds_bucket[5m]))) * 1000",
            "--current-pool-size",
            "12",
            "--max-server-connections",
            "100",
            "--min",
            "2",
            "--max",
            "24",
            "--header",
            "Authorization: Bearer token",
        ])
        .expect("import prometheus args should parse");

        match cli.command {
            Commands::Import(args) => match args.command {
                ImportCommands::Prometheus(prometheus) => {
                    assert_eq!(
                        prometheus.endpoint.as_deref(),
                        Some("http://localhost:9090")
                    );
                    assert_eq!(prometheus.current_pool_size, 12);
                    assert_eq!(prometheus.max_server_connections, 100);
                    assert_eq!(prometheus.header.len(), 1);
                }
                ImportCommands::Telemetry(_)
                | ImportCommands::Otlp(_)
                | ImportCommands::PoolerEvidence(_)
                | ImportCommands::PgbouncerPools(_)
                | ImportCommands::PgbouncerTimeseries(_)
                | ImportCommands::PoolMetrics(_) => {
                    panic!("expected prometheus import")
                }
            },
            _ => panic!("expected import prometheus command"),
        }
    }

    #[test]
    fn parser_handles_gate_telemetry_subcommand() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "--format",
            "json",
            "gate",
            "--policy",
            "gate.toml",
            "--max-saturation",
            "warning",
            "--max-pool-increase-percent",
            "25",
            "--max-additional-connections",
            "4",
            "--max-recommended-pool-size",
            "16",
            "--max-recommended-p99-queue-wait-ms",
            "50",
            "--max-recommended-mean-queue-wait-ms",
            "10",
            "--max-recommended-rho",
            "0.85",
            "--max-current-p99-queue-wait-ms",
            "75",
            "--max-current-mean-queue-wait-ms",
            "15",
            "--max-current-rho",
            "0.9",
            "--expected-pool-size",
            "8",
            "telemetry",
            "--config",
            "telemetry.json",
        ])
        .expect("gate telemetry args should parse");

        match cli.command {
            Commands::Gate(args) => {
                assert_eq!(args.policy, Some(PathBuf::from("gate.toml")));
                assert!(matches!(
                    args.max_saturation,
                    Some(CliSaturationLevel::Warning)
                ));
                assert_eq!(args.max_pool_increase_percent, Some(25.0));
                assert_eq!(args.max_additional_connections, Some(4));
                assert_eq!(args.max_recommended_pool_size, Some(16));
                assert_eq!(args.max_recommended_p99_queue_wait_ms, Some(50.0));
                assert_eq!(args.max_recommended_mean_queue_wait_ms, Some(10.0));
                assert_eq!(args.max_recommended_rho, Some(0.85));
                assert_eq!(args.max_current_p99_queue_wait_ms, Some(75.0));
                assert_eq!(args.max_current_mean_queue_wait_ms, Some(15.0));
                assert_eq!(args.max_current_rho, Some(0.9));
                assert_eq!(args.expected_pool_size, Some(8));
                match args.source {
                    GateSourceCommands::Telemetry(telemetry) => {
                        assert_eq!(telemetry.config, PathBuf::from("telemetry.json"));
                    }
                    GateSourceCommands::Prometheus(_) | GateSourceCommands::Otlp(_) => {
                        panic!("expected telemetry source")
                    }
                }
            }
            _ => panic!("expected gate command"),
        }
    }

    #[test]
    fn parser_handles_guard_prometheus_subcommand() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "--format",
            "json",
            "guard",
            "--policy",
            "guard.toml",
            "--max-current-rho",
            "0.85",
            "prometheus",
            "--response-file",
            "prometheus.json",
            "--current-pool-size",
            "12",
            "--max-server-connections",
            "100",
            "--min",
            "2",
            "--max",
            "24",
        ])
        .expect("guard prometheus args should parse");

        match cli.command {
            Commands::Guard(args) => {
                assert_eq!(args.policy, Some(PathBuf::from("guard.toml")));
                assert_eq!(args.max_current_rho, Some(0.85));
                match args.source {
                    GateSourceCommands::Prometheus(prometheus) => {
                        assert_eq!(
                            prometheus.response_file,
                            Some(PathBuf::from("prometheus.json"))
                        );
                        assert_eq!(prometheus.current_pool_size, 12);
                    }
                    GateSourceCommands::Telemetry(_) | GateSourceCommands::Otlp(_) => {
                        panic!("expected prometheus source")
                    }
                }
            }
            _ => panic!("expected guard command"),
        }
    }

    #[test]
    fn parser_handles_doctor_prometheus_subcommand() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "--format",
            "json",
            "doctor",
            "prometheus",
            "--response-file",
            "prometheus.json",
            "--current-pool-size",
            "12",
            "--max-server-connections",
            "100",
            "--min",
            "2",
            "--max",
            "24",
        ])
        .expect("doctor prometheus args should parse");

        match cli.command {
            Commands::Doctor(args) => match args.source {
                DoctorSourceCommands::Prometheus(prometheus) => {
                    assert_eq!(
                        prometheus.response_file,
                        Some(PathBuf::from("prometheus.json"))
                    );
                    assert_eq!(prometheus.current_pool_size, 12);
                    assert_eq!(prometheus.max_server_connections, 100);
                }
                DoctorSourceCommands::Telemetry(_)
                | DoctorSourceCommands::Otlp(_)
                | DoctorSourceCommands::PgbouncerPools(_) => {
                    panic!("expected prometheus source")
                }
            },
            _ => panic!("expected doctor command"),
        }
    }

    #[test]
    fn parser_handles_doctor_pgbouncer_pools_subcommand() {
        let cli = Cli::try_parse_from([
            "poolsim",
            "doctor",
            "pgbouncer-pools",
            "--file",
            "show-pools.csv",
            "--application-active",
            "4",
            "--application-max",
            "16",
            "--application-waiting",
            "1",
            "--pooler-backend-limit",
            "30",
        ])
        .expect("doctor PgBouncer pools args should parse");

        match cli.command {
            Commands::Doctor(args) => match args.source {
                DoctorSourceCommands::PgbouncerPools(args) => {
                    assert_eq!(args.pooler.file, PathBuf::from("show-pools.csv"));
                    assert_eq!(args.application_active, Some(4));
                    assert_eq!(args.application_max, Some(16));
                    assert_eq!(args.application_waiting, Some(1));
                    assert_eq!(args.pooler.pooler_backend_limit, Some(30));
                }
                DoctorSourceCommands::Telemetry(_)
                | DoctorSourceCommands::Prometheus(_)
                | DoctorSourceCommands::Otlp(_) => {
                    panic!("expected PgBouncer doctor source")
                }
            },
            _ => panic!("expected doctor command"),
        }
    }

    #[test]
    fn cli_enum_conversions_cover_all_public_value_variants() {
        for value in [
            CliEndpointConnectionKind::DirectDatabase,
            CliEndpointConnectionKind::SessionPooler,
            CliEndpointConnectionKind::TransactionPooler,
            CliEndpointConnectionKind::StatementPooler,
            CliEndpointConnectionKind::DatabaseProxy,
            CliEndpointConnectionKind::EdgePooler,
            CliEndpointConnectionKind::HttpDataApi,
            CliEndpointConnectionKind::Unknown,
        ] {
            let _: poolsim_core::pooler::EndpointConnectionKind = value.into();
        }
        for value in [
            CliRiskLevel::Low,
            CliRiskLevel::Medium,
            CliRiskLevel::High,
            CliRiskLevel::Critical,
        ] {
            let _: poolsim_core::types::RiskLevel = value.into();
        }
        for value in [
            CliServerlessPlatformKind::AwsLambda,
            CliServerlessPlatformKind::VercelFunctions,
            CliServerlessPlatformKind::CloudflareWorkers,
            CliServerlessPlatformKind::NetlifyFunctions,
            CliServerlessPlatformKind::AzureFunctions,
            CliServerlessPlatformKind::GoogleCloudFunctions,
            CliServerlessPlatformKind::Unknown,
        ] {
            let _: poolsim_core::serverless::ServerlessPlatformKind = value.into();
        }
        for value in [
            CliClientLibraryKind::GenericPostgres,
            CliClientLibraryKind::Prisma,
            CliClientLibraryKind::NodePostgres,
            CliClientLibraryKind::Sqlx,
            CliClientLibraryKind::SqlalchemyAsyncpg,
            CliClientLibraryKind::Postgrest,
            CliClientLibraryKind::PgJdbc,
            CliClientLibraryKind::Unknown,
        ] {
            let _: poolsim_core::pooler::ClientLibraryKind = value.into();
        }
        for value in [
            CliEndpointProviderKind::Supabase,
            CliEndpointProviderKind::Neon,
            CliEndpointProviderKind::PrismaPostgres,
            CliEndpointProviderKind::AwsRds,
            CliEndpointProviderKind::AwsRdsProxy,
            CliEndpointProviderKind::CloudflareHyperdrive,
            CliEndpointProviderKind::PgBouncer,
            CliEndpointProviderKind::Unknown,
        ] {
            let _: poolsim_core::pooler::EndpointProviderKind = value.into();
        }
        for value in [
            CliDatabaseWorkflowKind::ApiTraffic,
            CliDatabaseWorkflowKind::BackgroundWorker,
            CliDatabaseWorkflowKind::ServerlessFunction,
            CliDatabaseWorkflowKind::EdgeFunction,
            CliDatabaseWorkflowKind::Migration,
            CliDatabaseWorkflowKind::BackupRestore,
            CliDatabaseWorkflowKind::DatabaseGui,
            CliDatabaseWorkflowKind::Replication,
            CliDatabaseWorkflowKind::LongRunningAnalytics,
            CliDatabaseWorkflowKind::AdminTask,
            CliDatabaseWorkflowKind::Unknown,
        ] {
            let _: poolsim_core::pooler::DatabaseWorkflowKind = value.into();
        }
        for value in [
            CliExternalPoolerKind::PgBouncer,
            CliExternalPoolerKind::RdsProxy,
            CliExternalPoolerKind::Supavisor,
            CliExternalPoolerKind::PrismaPostgresPooler,
            CliExternalPoolerKind::NeonPooler,
            CliExternalPoolerKind::CloudflareHyperdrive,
            CliExternalPoolerKind::Unknown,
        ] {
            let _: poolsim_core::pooler::ExternalPoolerKind = value.into();
        }
        for value in [
            CliMultiplexingMode::None,
            CliMultiplexingMode::Session,
            CliMultiplexingMode::Transaction,
            CliMultiplexingMode::Statement,
            CliMultiplexingMode::ProviderManaged,
            CliMultiplexingMode::Unknown,
        ] {
            let _: poolsim_core::pooler::MultiplexingMode = value.into();
        }
        for value in [
            CliSessionSemanticFeature::SetStatement,
            CliSessionSemanticFeature::ListenNotifyListener,
            CliSessionSemanticFeature::NotifyOnly,
            CliSessionSemanticFeature::PreparedStatements,
            CliSessionSemanticFeature::ProtocolPreparedStatements,
            CliSessionSemanticFeature::NamedPreparedStatements,
            CliSessionSemanticFeature::TemporaryTables,
            CliSessionSemanticFeature::HoldCursors,
            CliSessionSemanticFeature::AdvisoryLocks,
            CliSessionSemanticFeature::SessionVariables,
            CliSessionSemanticFeature::Migrations,
            CliSessionSemanticFeature::LongRunningQuery,
            CliSessionSemanticFeature::InteractiveTransaction,
            CliSessionSemanticFeature::CopyProtocol,
            CliSessionSemanticFeature::Unknown,
        ] {
            let _: poolsim_core::pooler::SessionSemanticFeature = value.into();
        }
    }
}
