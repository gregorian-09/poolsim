//! Public route modules for the REST and WebSocket API.
//!
//! These route modules correspond directly to the published HTTP surface:
//!
//! - `/v1/health`
//! - `/v1/models`
//! - `/v1/simulate`
//! - `/v1/evaluate`
//! - `/v1/sensitivity`
//! - `/v1/batch`
//! - `/v1/telemetry/recommend`
//! - `/v1/telemetry/pool-metrics`
//! - `/v1/otlp/recommend`
//! - `/v1/live`
//! - `/v1/classify/endpoint`
//! - `/v1/check/pooler`
//! - `/v1/check/session-state`
//! - `/v1/plan/serverless`
//! - `/v1/plan/lifecycle`
//! - `/v1/plan/proxy`
//! - `/v1/graph/ownership`
//! - `/v1/diagnose/leak`
//!
//! Request and response types live in the child modules, including:
//!
//! - [`crate::routes::simulate::SimulationRequest`]
//! - [`crate::routes::evaluate::EvaluateRequest`]
//! - [`crate::routes::sensitivity::SensitivityRequest`]
//! - [`crate::routes::telemetry::TelemetryRecommendationRequest`]
//! - [`crate::routes::health::HealthResponse`]
//! - [`crate::routes::models::ModelsResponse`]

/// Batch simulation endpoint.
pub mod batch;
/// Compatibility-check endpoints.
pub mod check;
/// Endpoint-classification endpoints.
pub mod classify;
/// Leak and long-held connection diagnosis endpoint.
pub mod diagnose;
/// Fixed pool-size evaluation endpoint.
pub mod evaluate;
/// Connection graph endpoints.
pub mod graph;
/// Health endpoint.
pub mod health;
/// Live WebSocket streaming endpoint.
pub mod live;
/// Supported-models metadata endpoint.
pub mod models;
/// OTLP recommendation endpoint.
pub mod otlp;
/// Capacity-planning endpoints.
pub mod plan;
/// Sensitivity analysis endpoint.
pub mod sensitivity;
/// Single simulation endpoint.
pub mod simulate;
/// Telemetry recommendation endpoint.
pub mod telemetry;

/// Browser UI route for interactive sizing.
pub mod ui;
