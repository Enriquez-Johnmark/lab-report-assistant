//! The public demo's addresses (M12), routed only in demo mode, so outside
//! it they are "not found" like any unknown address (L1).

use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

use super::SESSION_COOKIE;
use super::api::{ApiError, ApiJson, ApiMember, ReportPath};
use super::{AppState, session_cookie_header};
use crate::demo::{Demo, DemoError, DemoPerson, PHYSICIAN_NAME};

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/demo", get(people))
        .route("/api/demo/enter", post(enter))
        .route("/api/demo/reset", post(reset))
        .route("/api/demo/lab-reports/{id}/patient-link", get(patient_link))
}

/// The demo, which these routes are only given in demo mode.
fn demo(state: &AppState) -> Result<&Demo, ApiError> {
    state.demo.as_ref().ok_or(ApiError::NotFound)
}

/// Someone a visitor can enter as, for the login page.
#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct DemoPersonView {
    /// Who, for "Enter".
    pub person: DemoPerson,
    /// Their name.
    pub name: &'static str,
    /// What they can do.
    pub does: &'static str,
}

/// What the login page shows in demo mode.
#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct DemoInfo {
    /// The people a visitor can enter as (L2).
    pub people: Vec<DemoPersonView>,
}

async fn people(State(state): State<AppState>) -> Result<Json<DemoInfo>, ApiError> {
    demo(&state)?;
    Ok(Json(DemoInfo {
        people: vec![
            DemoPersonView {
                person: DemoPerson::Physician,
                name: PHYSICIAN_NAME,
                does: "Reviews each draft beside the lab's values, then edits, approves or asks for a new one.",
            },
            DemoPersonView {
                person: DemoPerson::Administrator,
                name: "The administrator",
                does: "Fetches lab reports from the clinic's FHIR server and reads the activity log; can't approve.",
            },
        ],
    }))
}

/// Entering the demo as one of its people.
#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct EnterRequest {
    /// Who.
    pub person: DemoPerson,
}

/// L2: logs the visitor in as `person` of the newest demo clinic, with no
/// email: the shared session the reset made.
async fn enter(State(state): State<AppState>, ApiJson(request): ApiJson<EnterRequest>) -> Result<Response, ApiError> {
    let session = demo(&state)?
        .session(request.person)
        .await
        .map_err(ApiError::internal)?;
    let live = match &session {
        Some(secret) => state
            .logins
            .session(secret)
            .await
            .map_err(ApiError::internal)?
            .is_some(),
        None => false,
    };
    let (Some(secret), true) = (session, live) else {
        return Err(ApiError::Refused(
            StatusCode::CONFLICT,
            "The demo is being set up. Try again in a minute.".into(),
        ));
    };
    let cookie = session_cookie_header(&state, &secret);
    Ok(([(header::SET_COOKIE, cookie)], Json(serde_json::json!({}))).into_response())
}

/// L6, L7: a fresh demo clinic, unless the last reset was within the
/// cooldown; the visitor's cookie is cleared, so they enter the new one.
async fn reset(State(state): State<AppState>) -> Result<Response, ApiError> {
    match demo(&state)?.reset().await {
        Ok(_) => {
            // The 30 new reports are drafted now rather than at the next round.
            state.wake_drafter.notify_one();
            let cookie = format!("{SESSION_COOKIE}=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax");
            Ok(([(header::SET_COOKIE, cookie)], Json(serde_json::json!({}))).into_response())
        }
        Err(err @ DemoError::TooSoon { .. }) => Err(ApiError::Refused(StatusCode::TOO_MANY_REQUESTS, err.to_string())),
        Err(err) => Err(ApiError::internal(err)),
    }
}

/// The patient's link to an approved report.
#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct PatientLink {
    /// The signed link the notice carried.
    pub url: String,
}

/// L3: the link that would otherwise only be in the emailed notice, for an
/// approved report of the visitor's own clinic.
async fn patient_link(
    State(state): State<AppState>,
    ApiMember(member): ApiMember,
    ReportPath(id): ReportPath,
) -> Result<Json<PatientLink>, ApiError> {
    demo(&state)?;
    let clinic = member.tenant;
    state.reports.get(clinic, id).await.map_err(|err| match err {
        crate::lab_reports::ImportError::NotFound => ApiError::NotFound,
        other => ApiError::internal(other),
    })?;
    let not_yet = || {
        ApiError::Refused(
            StatusCode::CONFLICT,
            "This report isn't approved and sent yet, so it has no patient's page.".into(),
        )
    };
    state.reviews.current_approval(clinic, id).await?.ok_or_else(not_yet)?;
    let delivery = crate::delivery::latest_delivery(&state.pool, clinic, id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(not_yet)?;
    let link = state.delivery.as_ref().ok_or_else(not_yet)?.link(delivery);
    Ok(Json(PatientLink { url: link }))
}
