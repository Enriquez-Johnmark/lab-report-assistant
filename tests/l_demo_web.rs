//! L1–L3: demo mode in the pages and the API: the one-click logins, the
//! patient's page from the physician's pages, and nothing of it outside
//! demo mode.

#![allow(clippy::unwrap_used, reason = "test code: a failed unwrap is a failed test")]

mod common;

use std::sync::Arc;

use common::{BASE_URL, Fake, app, call, clock, draft_now, log_in, master};
use lab_report_assistant::demo::{Demo, Settings};
use lab_report_assistant::engine::clock::FixedClock;
use lab_report_assistant::review::Reviews;
use lab_report_assistant::web::{AppState, router};
use serde_json::json;
use sqlx::PgPool;

/// Approves the first lab report in the list as the physician of `cookie`;
/// returns its ID and the path of the link its notice carries.
async fn approve_first(app: &axum::Router, pool: &PgPool, cookie: &str) -> (String, String) {
    let listed = call(app, "GET", "/api/lab-reports", None, Some(cookie)).await;
    let id = listed.body[0]["id"].as_str().unwrap().to_owned();
    let report = call(app, "GET", &format!("/api/lab-reports/{id}"), None, Some(cookie))
        .await
        .body;
    let body = json!({ "draft_id": report["draft"]["id"], "content_hash": report["draft"]["content_hash"] });
    let approved = call(
        app,
        "POST",
        &format!("/api/lab-reports/{id}/approve"),
        Some(body),
        Some(cookie),
    )
    .await;
    assert_eq!(approved.status, 204);
    let notice: String = sqlx::query_scalar(
        "select body_text from outbox_messages where subject like '%lab report%' order by created_at desc limit 1",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    let link = notice.split_whitespace().find(|word| word.contains("/r/")).unwrap();
    (id, link.trim_start_matches(BASE_URL).to_owned())
}

/// The web app in demo mode, with a first demo clinic made.
async fn demo_app(pool: &PgPool, clock: Arc<FixedClock>) -> (axum::Router, Demo) {
    let demo = Demo::new(pool.clone(), clock.clone(), Settings::default());
    demo.reset().await.unwrap();
    let state = AppState::new(pool.clone(), clock, BASE_URL)
        .with_master_key(&master())
        .with_demo(demo.clone());
    (router(state), demo)
}

#[sqlx::test(migrator = "lab_report_assistant::MIGRATOR")]
async fn l1_outside_demo_mode_the_demo_addresses_dont_exist_and_the_emailed_login_works(pool: PgPool) {
    let (demo, _) = demo_app(&pool, clock()).await;
    assert_eq!(call(&demo, "GET", "/api/demo", None, None).await.status, 200);

    let normal = app(&pool, clock());
    for (method, path) in [
        ("GET", "/api/demo"),
        ("POST", "/api/demo/enter"),
        ("POST", "/api/demo/reset"),
        (
            "GET",
            &format!("/api/demo/lab-reports/{}/patient-link", uuid::Uuid::nil()),
        ),
    ] {
        let answer = call(&normal, method, path, Some(json!({ "person": "physician" })), None).await;
        assert_eq!(answer.status, 404, "{method} {path}");
    }
    // The emailed-link login, as before.
    let clinic = common::clinic(&pool, clock()).await;
    let cookie = log_in(&normal, &pool, "admin@example.test").await;
    let me = call(&normal, "GET", "/api/me", None, Some(&cookie)).await;
    assert_eq!(me.body["email"], "admin@example.test");
    // The patient's page, from the notice, has no demo banner.
    call(&normal, "POST", "/api/demo-data", None, Some(&cookie)).await;
    draft_now(&pool, clock(), Fake(Ok)).await;
    Reviews::new(pool.clone(), clock())
        .add_physician(clinic, "dr.example@example.test", "Dr. Example", "admin@example.test")
        .await
        .unwrap();
    let doctor = log_in(&normal, &pool, "dr.example@example.test").await;
    let (_, link) = approve_first(&normal, &pool, &doctor).await;
    let page = page_text(&normal, &link).await;
    assert!(page.contains("Made-up demo: not a real patient") && !page.contains("Back to the demo"));
}

/// The text of the patient's page at `path`.
async fn page_text(app: &axum::Router, path: &str) -> String {
    use tower::ServiceExt;
    let request = axum::http::Request::get(path).body(axum::body::Body::empty()).unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), 200);
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 22).await.unwrap();
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[sqlx::test(migrator = "lab_report_assistant::MIGRATOR")]
async fn l2_each_enter_logs_in_to_the_newest_demo_clinic_with_no_email(pool: PgPool) {
    let clock = clock();
    let (app, demo) = demo_app(&pool, clock.clone()).await;
    let people = call(&app, "GET", "/api/demo", None, None).await.body;
    let listed: Vec<_> = people["people"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["person"].as_str().unwrap(), p["name"].as_str().unwrap()))
        .collect();
    assert_eq!(
        listed,
        [("physician", "Dr. Example"), ("administrator", "The administrator")]
    );

    clock.advance(time::Duration::minutes(10));
    demo.reset().await.unwrap();
    let emails_before: i64 = sqlx::query_scalar("select count(*) from outbox_messages")
        .fetch_one(&pool)
        .await
        .unwrap();
    for (person, role) in [("physician", "physician"), ("administrator", "administrator")] {
        let entered = call(&app, "POST", "/api/demo/enter", Some(json!({ "person": person })), None).await;
        assert_eq!(entered.status, 200);
        let cookie = entered.cookie.unwrap();
        let me = call(&app, "GET", "/api/me", None, Some(&cookie)).await.body;
        assert_eq!(me["role"], role);
        // The newest clinic: its 30 reports, not the first clinic's too.
        let reports = call(&app, "GET", "/api/lab-reports", None, Some(&cookie)).await.body;
        assert_eq!(reports.as_array().unwrap().len(), 30);
        // One visitor logging out leaves the shared session to the rest.
        call(&app, "POST", "/api/logout", None, Some(&cookie)).await;
        assert_eq!(call(&app, "GET", "/api/me", None, Some(&cookie)).await.status, 200);
    }
    let emails_after: i64 = sqlx::query_scalar("select count(*) from outbox_messages")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(emails_after, emails_before, "entering sends no email");
}

#[sqlx::test(migrator = "lab_report_assistant::MIGRATOR")]
async fn l3_an_approved_reports_patient_page_opens_from_the_physicians_pages_in_its_own_clinic_only(pool: PgPool) {
    let clock = clock();
    let (app, _) = demo_app(&pool, clock.clone()).await;
    draft_now(&pool, clock.clone(), Fake(Ok)).await;
    let entered = call(
        &app,
        "POST",
        "/api/demo/enter",
        Some(json!({ "person": "physician" })),
        None,
    )
    .await;
    let doctor = entered.cookie.unwrap();
    let listed = call(&app, "GET", "/api/lab-reports", None, Some(&doctor)).await;
    let waiting = listed.body[1]["id"].as_str().unwrap().to_owned();
    let link_of = |id: &str| format!("/api/demo/lab-reports/{id}/patient-link");

    let before = call(&app, "GET", &link_of(&waiting), None, Some(&doctor)).await;
    assert_eq!(before.status, 409, "no link before approval");
    let (approved, emailed) = approve_first(&app, &pool, &doctor).await;
    let link = call(&app, "GET", &link_of(&approved), None, Some(&doctor)).await;
    assert_eq!(link.status, 200);
    assert_eq!(
        link.body["url"],
        format!("{BASE_URL}{emailed}"),
        "the notice's own link"
    );

    let page = page_text(&app, &emailed).await;
    assert!(page.contains("Demo: made-up patients, made-up lab."), "{page}");
    assert!(page.contains("<a href=\"/\">Back to the demo</a>"), "{page}");

    // Another clinic's report is not found; and the API needs a login.
    common::clinic(&pool, clock.clone()).await;
    let other = log_in(&app, &pool, "admin@example.test").await;
    assert_eq!(
        call(&app, "GET", &link_of(&approved), None, Some(&other)).await.status,
        404
    );
    assert_eq!(call(&app, "GET", &link_of(&approved), None, None).await.status, 401);
}

#[sqlx::test(migrator = "lab_report_assistant::MIGRATOR")]
async fn l7_the_reset_button_refuses_within_the_cooldown_and_otherwise_gives_a_fresh_demo(pool: PgPool) {
    let clock = clock();
    let (app, _) = demo_app(&pool, clock.clone()).await;
    let entered = call(
        &app,
        "POST",
        "/api/demo/enter",
        Some(json!({ "person": "physician" })),
        None,
    )
    .await;
    let old = entered.cookie.unwrap();
    let first = call(&app, "GET", "/api/me", None, Some(&old)).await.body;

    clock.advance(time::Duration::minutes(4));
    let refused = call(&app, "POST", "/api/demo/reset", None, Some(&old)).await;
    assert_eq!(refused.status, 429);
    assert_eq!(
        refused.body["message"],
        "The demo was reset less than 10 minutes ago. The next reset is possible in 6 minutes."
    );

    clock.advance(time::Duration::minutes(6));
    let reset = call(&app, "POST", "/api/demo/reset", None, Some(&old)).await;
    assert_eq!(reset.status, 200);
    // The visitor's cookie is cleared, so they enter the fresh demo.
    assert_eq!(reset.cookie.as_deref(), Some("lab_session="));
    let entered = call(
        &app,
        "POST",
        "/api/demo/enter",
        Some(json!({ "person": "physician" })),
        None,
    )
    .await;
    let fresh = call(&app, "GET", "/api/me", None, entered.cookie.as_deref()).await;
    assert_eq!(fresh.status, 200);
    assert_ne!(
        call(&app, "GET", "/api/lab-reports", None, entered.cookie.as_deref())
            .await
            .body[0]["id"],
        call(&app, "GET", "/api/lab-reports", None, Some(&old)).await.body[0]["id"],
        "a new clinic's reports (first: {first})"
    );
}
