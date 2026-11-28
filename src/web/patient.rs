//! The patient's page (D4–D6), server-rendered and opened from the notice's
//! signed link, with no login and no JavaScript.
//!
//! The link names a delivery, which names the clinic and the exact draft
//! approved: the page finds its clinic from the link before any is known,
//! the one lookup not scoped by a session. It shows the report only while
//! the link is under [`LINK_DAYS`] days old and the approved text still
//! stands (C3), and logs every opening (D5).
//!
//! Opening the link shows a "Show my report" button; only pressing it shows
//! the report and logs the opening, so email scanners and link previews,
//! which only fetch links, neither see the report nor count as the patient.

use axum::Router;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use serde_json::json;

use super::AppState;
use crate::delivery::LINK_DAYS;
use crate::html::escape;
use crate::lab_reports::{ClinicId, LabReportId};
use crate::letter::{Approved, Letter, approved_letter};
use crate::range_bar::RangeBar;

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/r/{token}", get(gate).post(page))
        .route("/r/{token}/pdf", post(pdf))
}

/// What the link was asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum View {
    /// Fetched: only the button, so scanners never see the report.
    Gate,
    /// "Show my report": the report, logged as opened.
    Page,
    /// "Download as PDF": the report as a PDF, logged (K1, K4).
    Pdf,
}

async fn gate(State(state): State<AppState>, Path(token): Path<String>) -> Response {
    respond(open(&state, &token, View::Gate).await)
}

async fn page(State(state): State<AppState>, Path(token): Path<String>) -> Response {
    respond(open(&state, &token, View::Page).await)
}

async fn pdf(State(state): State<AppState>, Path(token): Path<String>) -> Response {
    respond(open(&state, &token, View::Pdf).await)
}

fn respond(opened: Result<Response, sqlx::Error>) -> Response {
    match opened {
        Ok(response) => response,
        Err(err) => {
            tracing::error!(%err, "the patient's page failed");
            message(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Something went wrong",
                "Please try again in a moment.",
            )
        }
    }
}

/// The page for `token`: refusals as they apply, then the button, the
/// report itself or its PDF, the last two logged.
async fn open(state: &AppState, token: &str, view: View) -> Result<Response, sqlx::Error> {
    let not_found = || {
        message(
            StatusCode::NOT_FOUND,
            "This link doesn't work",
            "Check that you opened the whole link from your clinic's email.",
        )
    };
    let Some(delivery) = state.delivery.as_ref().and_then(|d| d.delivery_of(token)) else {
        return Ok(not_found());
    };
    let Some(found) = sqlx::query!(
        "select v.tenant_id, v.lab_report_id, v.draft_id, v.expires_at, a.name as clinic_name
         from deliveries v join accounts a on a.tenant_id = v.tenant_id and a.closed_at is null
         where v.id = $1",
        delivery,
    )
    .fetch_optional(&state.pool)
    .await?
    else {
        return Ok(not_found());
    };
    let (clinic, report) = (ClinicId::from(found.tenant_id), LabReportId::from(found.lab_report_id));
    if state.clock.now() >= found.expires_at {
        return Ok(message(
            StatusCode::GONE,
            "This link has expired",
            &format!(
                "Links work for {LINK_DAYS} days. Contact {} for a new one.",
                escape(&found.clinic_name)
            ),
        ));
    }
    let letter = match approved_letter(
        &state.pool,
        &state.reports,
        clinic,
        &found.clinic_name,
        report,
        Some(found.draft_id),
    )
    .await?
    {
        Approved::Current(letter) => letter,
        Approved::No => return Ok(not_found()),
        Approved::Changed => {
            return Ok(message(
                StatusCode::GONE,
                "This report has been updated",
                &format!(
                    "Your physician changed it after this link was sent. {} will send you the new one.",
                    escape(&found.clinic_name)
                ),
            ));
        }
    };
    if view == View::Gate {
        let body = format!(
            "{}\n{}\n<h1>Your lab report is ready</h1>\n\
             <p>Your physician has reviewed it. Open it to read your results and what each one means.</p>\n\
             <form method=\"post\"><button type=\"submit\">Show my report</button></form>",
            banner(state),
            letterhead(&found.clinic_name)
        );
        return Ok((StatusCode::OK, document("Your lab report", &body)).into_response());
    }
    let action = if view == View::Pdf {
        "lab_report.pdf_downloaded"
    } else {
        "lab_report.opened"
    };
    crate::audit::record(
        &state.pool,
        clinic,
        state.clock.now(),
        "patient",
        action,
        report,
        json!({ "delivery_id": delivery }),
    )
    .await?;
    if view == View::Pdf {
        return Ok(pdf_response(&letter));
    }
    Ok((
        StatusCode::OK,
        document("Your lab report", &letter_page(&banner(state), &letter, token)),
    )
        .into_response())
}

/// The banner across the top: in demo mode (M12) the demo's, with the way
/// back to it (L3).
fn banner(state: &AppState) -> String {
    if state.demo.is_some() {
        "<p class=\"demo\">Demo: made-up patients, made-up lab. <a href=\"/\">Back to the demo</a></p>".to_owned()
    } else {
        "<p class=\"demo\">Made-up demo: not a real patient</p>".to_owned()
    }
}

/// The letter as a page, under `banner`, with the button that downloads it
/// as a PDF.
fn letter_page(banner: &str, letter: &Letter, token: &str) -> String {
    let mut rows = String::new();
    for row in &letter.rows {
        // Outside the range is said in words and set apart in style, never by colour alone.
        let (class, value_class) = if row.outside {
            ("flag out", "num out")
        } else {
            ("flag", "num")
        };
        rows.push_str(&format!(
            "<tr><th scope=\"row\">{}</th><td class=\"{value_class}\" data-label=\"Your value\">{}</td>\
             <td data-label=\"The lab's range\"><span class=\"num\">{}</span>{} <span class=\"{class}\">{}</span></td>\
             <td data-label=\"What it means\">{}</td></tr>\n",
            escape(&row.test),
            escape(&row.value),
            escape(&row.range),
            row.bar.map(|bar| range_bar(bar, row.outside)).unwrap_or_default(),
            row.flag,
            escape(&row.explanation),
        ));
    }
    format!(
        "{banner}\n{}\n\
         <h1>Your lab report</h1>\n<p class=\"who\">{} · {} · {}</p>\n<p class=\"made\">{}</p>\n\
         <table><thead><tr><th>Test</th><th>Your value</th><th>The lab's range</th><th>What it means</th></tr></thead>\n\
         <tbody>\n{rows}</tbody></table>\n\
         <form method=\"post\" action=\"/r/{}/pdf\"><button type=\"submit\" class=\"secondary\">Download as PDF</button></form>\n\
         <p class=\"close\">Questions? Contact {}. This page explains your results; it doesn't diagnose anything.</p>",
        letterhead(&letter.clinic),
        escape(&letter.patient),
        escape(&letter.report),
        escape(&letter.clinic),
        escape(&letter.made),
        escape(token),
        escape(&letter.clinic),
    )
}

/// The letter as a PDF download, never cached: it holds health information.
pub(super) fn pdf_response(letter: &Letter) -> Response {
    (
        [
            (axum::http::header::CONTENT_TYPE, "application/pdf"),
            (
                axum::http::header::CONTENT_DISPOSITION,
                "attachment; filename=\"lab-report.pdf\"",
            ),
            (axum::http::header::CACHE_CONTROL, "no-store"),
        ],
        crate::pdf::render(letter),
    )
        .into_response()
}

/// Where the value sits against the lab's range, drawn: the range as a band,
/// the value as a mark, amber when it is outside. The words beside it say
/// the same, so screen readers skip it. Only numbers go into it.
fn range_bar(bar: RangeBar, outside: bool) -> String {
    let mark = if outside { "mark out" } else { "mark" };
    format!(
        "<span class=\"bar\" aria-hidden=\"true\"><span class=\"band\" style=\"left:{}%;width:{}%\"></span>\
         <span class=\"{mark}\" style=\"left:{}%\"></span></span>",
        bar.band_start,
        bar.band_end - bar.band_start,
        bar.mark
    )
}

/// The clinic's name across the top, in the app's ink band.
fn letterhead(clinic: &str) -> String {
    format!(
        "<header class=\"letterhead\"><strong>{}</strong><span>Lab results</span></header>",
        escape(clinic)
    )
}

fn message(status: StatusCode, title: &str, text: &str) -> Response {
    (
        status,
        document(title, &format!("<h1>{}</h1>\n<p>{text}</p>", escape(title))),
    )
        .into_response()
}

/// A short letter from the clinic, in the app's look (`docs/frontend.md`):
/// an ink band with the clinic's name, a white sheet, each value on its
/// range bar, amber only for a value outside the range, always with words.
/// The fonts are the app's, served from `web/public/fonts/` (OFL, `OFL.txt`
/// beside them).
const STYLE: &str = "@font-face{font-family:'Atkinson Hyperlegible Next';font-weight:200 800;font-display:swap;\
     src:url(/fonts/atkinson-hyperlegible-next-latin.woff2) format('woff2')}\
     @font-face{font-family:'Atkinson Hyperlegible Mono';font-weight:200 800;font-display:swap;\
     src:url(/fonts/atkinson-hyperlegible-mono-latin.woff2) format('woff2')}*{box-sizing:border-box}\
     :root{--ink:oklch(0.22 0.02 260);--frame:oklch(0.37 0.06 200);--muted:oklch(0.46 0.018 260);--line:oklch(0.905 0.006 260);\
     --tray:oklch(0.968 0.005 260);--amber:oklch(0.74 0.15 65);--amber-ink:oklch(0.45 0.12 55);\
     --ring:oklch(0.52 0.15 262)}\
     html{overflow-x:clip}body{margin:0;padding:0 1rem 3rem;background:#fff;color:var(--ink);\
     font:17px/1.6 'Atkinson Hyperlegible Next',system-ui,-apple-system,'Segoe UI',sans-serif;\
     font-variant-numeric:tabular-nums;caret-color:var(--ring)}\
     ::selection{background:oklch(0.88 0.05 305)}\
     main{max-width:48rem;margin:0 auto}\
     .demo,.letterhead{margin:0 calc(50% - 50vw);padding:.5rem calc(50vw - 50%)}\
     .demo{background:var(--tray);border-bottom:1px solid var(--line);font-size:.875rem;font-weight:700}\
     .demo a{color:inherit;margin-left:.25rem;text-underline-offset:.2em}\
     .letterhead{display:flex;justify-content:space-between;align-items:baseline;gap:.25rem 1rem;flex-wrap:wrap;\
     margin-bottom:2rem;padding-top:1.25rem;padding-bottom:1.25rem;background:var(--frame);color:oklch(0.985 0.004 200)}\
     .letterhead strong{font-size:1.25rem}.letterhead span{color:oklch(0.78 0.015 260);font-size:.9375rem}\
     h1{font-size:1.75rem;line-height:1.25;margin:0 0 .5rem;text-wrap:balance}.who{margin:0;font-weight:600}\
     .made{color:var(--muted);margin:.25rem 0 0}p{text-wrap:pretty}\
     table{border-collapse:collapse;width:100%;margin:1.75rem 0}\
     th,td{border-bottom:1px solid var(--line);padding:1rem .75rem;text-align:left;vertical-align:top}\
     thead th{font-size:.8125rem;color:var(--muted);font-weight:700;background:var(--tray);padding-top:.625rem;padding-bottom:.625rem}\
     tbody th{font-weight:700;width:9.5rem}\
     .num{white-space:nowrap}\
     td.num{font-family:'Atkinson Hyperlegible Mono',ui-monospace,monospace;font-size:1.0625rem}.out{font-weight:800;color:var(--amber-ink)}\
     .bar{position:relative;display:block;width:9rem;height:1rem;margin:.5rem .4375rem .25rem}\
     .bar::before{content:'';position:absolute;left:-.4375rem;right:-.4375rem;top:50%;height:.375rem;margin-top:-.1875rem;border-radius:999px;background:oklch(0.955 0.004 260)}\
     .band{position:absolute;top:50%;height:.375rem;margin-top:-.1875rem;border-radius:999px;background:oklch(0.8 0.05 250)}\
     .mark{position:absolute;top:50%;width:.875rem;height:.875rem;margin:-.4375rem 0 0 -.4375rem;border-radius:999px;border:2px solid var(--ink);background:#fff}\
     .mark.out{border-color:var(--amber-ink);background:var(--amber)}\
     .flag{display:inline-block;font-size:.875rem;color:var(--muted);white-space:nowrap}\
     .flag.out{padding:0 .5rem;border-radius:999px;background:oklch(0.93 0.06 75);color:var(--amber-ink);font-weight:700}\
     .close{color:var(--muted);font-size:.9375rem;margin:0}\
     @media (max-width:40rem){body{font-size:16px}thead{display:none}\
     tr{display:grid;grid-template-columns:minmax(0,2fr) minmax(0,3fr);column-gap:1.25rem;padding:1rem 0;border-bottom:1px solid var(--line)}\
     th,td{display:block;border:0;padding:.15rem 0}tbody th{grid-column:1/-1;font-size:1.125rem;width:auto}\
     td:last-child{grid-column:1/-1;margin-top:.5rem}.bar{width:auto}\
     td[data-label]::before{content:attr(data-label);display:block;font:700 .8125rem/1.5 'Atkinson Hyperlegible Next',system-ui,sans-serif;color:var(--muted)}}\
     button{font:inherit;font-weight:700;min-height:2.75rem;padding:.625rem 1.25rem;border-radius:4px;border:1px solid var(--frame);\
     background:var(--frame);color:#fff;cursor:pointer;margin-top:.75rem;transition:background-color .15s,color .15s}\
     button:hover{background:oklch(0.32 0.02 260)}\
     button.secondary{background:#fff;color:var(--ink);border-color:oklch(0.82 0.01 260);margin:0 0 1.25rem}\
     button.secondary:hover{background:var(--tray)}button:focus-visible{outline:3px solid var(--ring);outline-offset:2px}\
     @media (prefers-reduced-motion:reduce){button{transition:none}}";

/// A whole page, never cached: it holds health information.
fn document(title: &str, body: &str) -> impl IntoResponse {
    let html = Html(format!(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <meta name=\"robots\" content=\"noindex\"><title>{}</title><style>{STYLE}</style></head>\
         <body>\n<main>\n{body}\n</main>\n</body></html>\n",
        escape(title)
    ));
    ([(axum::http::header::CACHE_CONTROL, "no-store")], html)
}
