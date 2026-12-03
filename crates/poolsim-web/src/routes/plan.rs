//! Planning routes for deployment-topology capacity checks.
//!
//! Route:
//!
//! - `POST /v1/plan/serverless`
//! - `POST /v1/plan/lifecycle`
//! - `POST /v1/plan/proxy`
//!
//! Request payload:
//!
//! - [`poolsim_core::serverless::ServerlessConcurrencyInput`]
//!
//! Response payload:
//!
//! - [`poolsim_core::serverless::ServerlessConcurrencyReport`]
//! - [`poolsim_core::serverless::ServerlessLifecycleInput`]
//! - [`poolsim_core::serverless::ServerlessLifecycleReport`]
//! - [`poolsim_core::proxy_capacity::ProxyCapacityInput`]
//! - [`poolsim_core::proxy_capacity::ProxyCapacityReport`]

use axum::Json;
use poolsim_core::proxy_capacity::{plan_proxy_capacity, ProxyCapacityInput, ProxyCapacityReport};
use poolsim_core::serverless::{
    plan_serverless_concurrency, plan_serverless_lifecycle, ServerlessConcurrencyInput,
    ServerlessConcurrencyReport, ServerlessLifecycleInput, ServerlessLifecycleReport,
};

use crate::error::AppError;

/// Handles `POST /v1/plan/serverless`.
pub async fn serverless_handler(
    body: String,
) -> Result<Json<ServerlessConcurrencyReport>, AppError> {
    let req: ServerlessConcurrencyInput =
        serde_json::from_str(&body).map_err(|e| AppError::InvalidJson(e.to_string()))?;
    Ok(Json(plan_serverless_concurrency(&req)?))
}

/// Handles `POST /v1/plan/lifecycle`.
pub async fn serverless_lifecycle_handler(
    body: String,
) -> Result<Json<ServerlessLifecycleReport>, AppError> {
    let req: ServerlessLifecycleInput =
        serde_json::from_str(&body).map_err(|e| AppError::InvalidJson(e.to_string()))?;
    Ok(Json(plan_serverless_lifecycle(&req)?))
}

/// Handles `POST /v1/plan/proxy`.
pub async fn proxy_capacity_handler(body: String) -> Result<Json<ProxyCapacityReport>, AppError> {
    let req: ProxyCapacityInput =
        serde_json::from_str(&body).map_err(|e| AppError::InvalidJson(e.to_string()))?;
    Ok(Json(plan_proxy_capacity(&req)?))
}
