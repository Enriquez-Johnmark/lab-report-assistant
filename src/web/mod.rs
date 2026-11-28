//! The web layer: the JSON API the React app calls (`api`) and the built
//! React app itself (`spa`).
//!
//! - Every clinic endpoint takes the logged-in member from the session cookie
//!   and passes their clinic to the repositories, so another clinic's IDs are
//!   "not found" (A4).
//! - Changes must come from our own pages: the `Origin` header has to match
//!   the configured base URL. With `SameSite=Lax` cookies this stops
//!   cross-site posts.

mod api;
mod demo;
mod patient;
mod spa;

use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::request::Parts;
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use sqlx::PgPool;
use tokio::sync::Notify;
use tower_http::trace::TraceLayer;

use crate::delivery::Delivery;
use crate::demo::Demo;
use crate::drafts::Drafts;
use crate::engine::accounts::Logins;
use crate::engine::clock::Clock;
use crate::engine::files::MasterKey;
use crate::lab_reports::LabReports;
use crate::review::Reviews;

/// The session cookie's name.
const SESSION_COOKIE: &str = "lab_session";

/// What every handler can reach.
#[derive(Clone)]
pub struct AppState {
    pool: PgPool,
    clock: Arc<dyn Clock>,
    logins: Logins,
    reports: LabReports,
    drafts: Drafts,
    reviews: Reviews,
    /// Signs and reads patients' links, once a master key is set.
    delivery: Option<Delivery>,
    /// Where links in emails point, e.g. `http://127.0.0.1:3000`.
    base_url: String,
    /// `scheme://host[:port]` of the base URL; posts must come from it.
    origin: String,
    /// Mark cookies `Secure` (when served over HTTPS).
    secure_cookies: bool,
    /// Wakes the outbox sender so a login email goes out at once.
    wake_sender: Arc<Notify>,
    /// Wakes the drafting worker, so a reset demo's reports are drafted at once.
    wake_drafter: Arc<Notify>,
    /// The built React app (`WEB_DIR`), when served by this server.
    web_dir: Option<Arc<std::path::PathBuf>>,
    /// The public demo, in demo mode only (M12).
    demo: Option<Demo>,
}

impl AppState {
    /// The app's state; links in emails point at `base_url`.
    pub fn new(pool: PgPool, clock: Arc<dyn Clock>, base_url: &str) -> Self {
        let base_url = base_url.trim_end_matches('/').to_owned();
        let origin = match base_url.split_once("://") {
            Some((scheme, rest)) => format!("{scheme}://{}", rest.split('/').next().unwrap_or(rest)),
            None => base_url.clone(),
        };
        Self {
            logins: Logins::new(pool.clone(), clock.clone()),
            reports: LabReports::new(pool.clone(), clock.clone()),
            drafts: Drafts::new(pool.clone()),
            reviews: Reviews::new(pool.clone(), clock.clone()),
            delivery: None,
            secure_cookies: base_url.starts_with("https://"),
            wake_sender: Arc::new(Notify::new()),
            wake_drafter: Arc::new(Notify::new()),
            web_dir: None,
            demo: None,
            pool,
            clock,
            base_url,
            origin,
        }
    }

    /// Delivers approved reports, with patients' links signed by a key
    /// derived from `master` (D1–D4). Without it, approvals are only recorded.
    #[must_use]
    pub fn with_master_key(mut self, master: &MasterKey) -> Self {
        let delivery = Delivery::new(master, &self.base_url);
        self.reviews = self.reviews.clone().with_delivery(delivery.clone());
        self.delivery = Some(delivery);
        self
    }

    /// Notified whenever new lab reports wait to be drafted now.
    pub fn drafter_wake_up(&self) -> Arc<Notify> {
        self.wake_drafter.clone()
    }

    /// Serves the built React app from `dir` (`web/dist`).
    #[must_use]
    pub fn with_web_dir(mut self, dir: &std::path::Path) -> Self {
        if !spa::is_built(dir) {
            tracing::warn!(dir = %dir.display(), "the React app isn't built there; run `pnpm --dir web build`");
        }
        self.web_dir = Some(Arc::new(dir.to_owned()));
        self
    }

    /// Demo mode (M12): the demo's addresses under `/api/demo/`, which
    /// otherwise don't exist (L1).
    #[must_use]
    pub fn with_demo(mut self, demo: Demo) -> Self {
        self.demo = Some(demo);
        self
    }

    /// Notified whenever an email is approved and should go out now.
    pub fn sender_wake_up(&self) -> Arc<Notify> {
        self.wake_sender.clone()
    }
}

/// The web app.
pub fn router(state: AppState) -> Router {
    let demo = if state.demo.is_some() {
        demo::routes()
    } else {
        Router::new()
    };
    Router::new()
        .merge(api::routes())
        .merge(demo)
        .merge(patient::routes())
        .route("/health", get(health))
        .fallback(spa::app)
        .layer(middleware::from_fn_with_state(state.clone(), same_origin_posts))
        .layer(middleware::from_fn(security_headers))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

/// What a page may load: our own scripts, styles, images and fonts, nothing
/// from anywhere else, and no inline scripts.
const CONTENT_SECURITY_POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; \
     img-src 'self'; font-src 'self'; connect-src 'self'; manifest-src 'self'; form-action 'self'; \
     frame-ancestors 'none'; base-uri 'none'";

/// Security headers on every response.
async fn security_headers(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(CONTENT_SECURITY_POLICY),
    );
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(header::REFERRER_POLICY, HeaderValue::from_static("same-origin"));
    response
}

/// "ok" while the database answers, for an uptime monitor.
async fn health(State(state): State<AppState>) -> Response {
    match sqlx::query_scalar!(r#"select 1 as "one!""#)
        .fetch_one(&state.pool)
        .await
    {
        Ok(_) => "ok".into_response(),
        Err(err) => {
            tracing::error!(%err, "health check: the database didn't answer");
            (StatusCode::SERVICE_UNAVAILABLE, "unavailable").into_response()
        }
    }
}

/// Refuses changes whose `Origin` isn't our own.
async fn same_origin_posts(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let safe = matches!(*request.method(), Method::GET | Method::HEAD);
    let ours = request
        .headers()
        .get(header::ORIGIN)
        .is_some_and(|origin| origin.as_bytes() == state.origin.as_bytes());
    if safe || ours {
        next.run(request).await
    } else {
        (StatusCode::FORBIDDEN, "Forbidden").into_response()
    }
}

/// The `Set-Cookie` value that starts the session `secret`.
fn session_cookie_header(state: &AppState, secret: &str) -> String {
    let secure = if state.secure_cookies { "; Secure" } else { "" };
    format!(
        "{SESSION_COOKIE}={secret}; Path=/; Max-Age={}; HttpOnly; SameSite=Lax{secure}",
        crate::engine::accounts::SESSION_LIFETIME.whole_seconds()
    )
}

/// The session secret from the request's cookies.
fn session_cookie(parts: &Parts) -> Option<String> {
    parts
        .headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == SESSION_COOKIE)
        .map(|(_, value)| value.to_owned())
}
