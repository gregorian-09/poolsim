//! Evidence-based diagnostic routes for captured application-pool telemetry.
//!
//! Route:
//!
//! - `POST /v1/diagnose/leak`
//!
//! Request payload: [`poolsim_core::leak_diagnosis::LeakDiagnosisInput`].
//! Response payload: [`poolsim_core::leak_diagnosis::LeakDiagnosisReport`].

use axum::Json;
use poolsim_core::leak_diagnosis::{diagnose_pool_leaks, LeakDiagnosisInput, LeakDiagnosisReport};

use crate::error::AppError;

/// Handles `POST /v1/diagnose/leak` using caller-supplied pool telemetry.
pub async fn leak_handler(body: String) -> Result<Json<LeakDiagnosisReport>, AppError> {
    let input: LeakDiagnosisInput =
        serde_json::from_str(&body).map_err(|error| AppError::InvalidJson(error.to_string()))?;
    Ok(Json(diagnose_pool_leaks(&input)?))
}
