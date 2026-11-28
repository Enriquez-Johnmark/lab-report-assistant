//! L5: the public demo's daily limit on live model drafts.

#![allow(clippy::unwrap_used, reason = "test code: a failed unwrap is a failed test")]

mod common;

use std::sync::Arc;

use common::{Fake, app, call, clinic, clock, log_in};
use lab_report_assistant::demo::DailyLimit;
use lab_report_assistant::demo_data;
use lab_report_assistant::drafts::{Drafter, work};
use lab_report_assistant::engine::clock::{Clock, FixedClock};
use lab_report_assistant::engine::jobs::Jobs;
use lab_report_assistant::lab_reports::{ClinicId, LabReportId, LabReports};
use lab_report_assistant::model::{DIR, Recorded};
use sqlx::PgPool;

/// Imports demo report `nth` and drafts it with the stand-in for Claude,
/// within a daily limit of one live draft, falling back on the recordings
/// in `recorded`.
async fn draft(pool: &PgPool, clock: &Arc<FixedClock>, clinic: ClinicId, nth: usize, recorded: &str) -> LabReportId {
    let report = LabReports::new(pool.clone(), clock.clone())
        .import(clinic, &demo_data::generate()[nth].json)
        .await
        .unwrap();
    let as_clock: Arc<dyn Clock> = clock.clone();
    let limit = DailyLimit::new(1, Recorded::new("claude-sonnet-5-5", std::path::Path::new(recorded)));
    let drafter = Drafter::new(pool.clone(), as_clock.clone(), Some(Fake(Ok))).with_daily_limit(limit);
    work(&Jobs::new(pool.clone(), as_clock), &drafter).await.unwrap();
    report
}

#[sqlx::test(migrator = "lab_report_assistant::MIGRATOR")]
async fn l5_live_drafts_stop_at_the_daily_limit_then_come_from_recordings_or_the_template_saying_so(pool: PgPool) {
    let clock = clock();
    let clinic = clinic(&pool, clock.clone()).await;
    let recordings = format!("{}/{DIR}", env!("CARGO_MANIFEST_DIR"));
    let none = tempfile::tempdir().unwrap();
    let live = draft(&pool, &clock, clinic, 0, &recordings).await;
    let recorded = draft(&pool, &clock, clinic, 1, &recordings).await;
    let template = draft(&pool, &clock, clinic, 2, none.path().to_str().unwrap()).await;
    // The next day (UTC) the limit starts again.
    clock.advance(time::Duration::hours(15));
    let next_day = draft(&pool, &clock, clinic, 3, &recordings).await;

    let app = app(&pool, clock.clone());
    let admin = log_in(&app, &pool, "admin@example.test").await;
    let mut seen = Vec::new();
    for report in [live, recorded, template, next_day] {
        let detail = call(&app, "GET", &format!("/api/lab-reports/{report}"), None, Some(&admin))
            .await
            .body;
        seen.push((
            detail["draft"]["source"].clone(),
            detail["draft"]["limit_notice"].clone(),
        ));
    }
    let reached = "Today's demo limit for live AI drafts is reached";
    assert_eq!(
        seen,
        [
            ("model".into(), serde_json::Value::Null),
            (
                "model".into(),
                format!("{reached}; this draft is Claude's recorded draft of this report, not a live one.").into()
            ),
            (
                "template".into(),
                format!("{reached}; this draft is from the template.").into()
            ),
            ("model".into(), serde_json::Value::Null),
        ]
    );
    // Only the two live drafts reached the model, and only they cost anything.
    let calls: i64 = sqlx::query_scalar("select count(*) from llm_calls")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(calls, 2);
}
