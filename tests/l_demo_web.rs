//! L1–L3: demo mode in the pages and the API: the one-click logins, the
//! patient's page from the physician's pages, and nothing of it outside
//! demo mode.

#![allow(clippy::unwrap_used, reason = "test code: a failed unwrap is a failed test")]

mod common;

use std::sync::Arc;

use common::{BASE_URL, Fake, app, call, clock, draft_now, log_in, master};
use lab_report_assistant::demo::{Demo, DemoPerson, Settings};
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
    let (demo, people) = demo_app(&pool, clock()).await;
    assert_eq!(call(&demo, "GET", "/api/demo", None, None).await.status, 200);

    let normal = app(&pool, clock());
    for (method, path) in [
        ("GET", "/api/demo"),
        ("POST", "/api/demo/login"),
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
    assert_eq!(me.body["name"], serde_json::Value::Null, "an administrator has no name");
    // Nor does a demo clinic's administrator, outside demo mode.
    let session = people.session(DemoPerson::Administrator).await.unwrap().unwrap();
    let me = call(&normal, "GET", "/api/me", None, Some(&format!("lab_session={session}"))).await;
    assert_eq!(me.body["role"], "administrator");
    assert_eq!(me.body["name"], serde_json::Value::Null);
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

/// Logs in to the demo with `email` and `password`.
async fn demo_log_in(app: &axum::Router, email: &str, password: &str) -> common::Answer {
    let body = json!({ "email": email, "password": password });
    call(app, "POST", "/api/demo/login", Some(body), None).await
}

#[sqlx::test(migrator = "lab_report_assistant::MIGRATOR")]
async fn l2_each_demo_account_logs_in_to_the_newest_demo_clinic_with_its_email_and_the_demo_password(pool: PgPool) {
    let clock = clock();
    let (app, demo) = demo_app(&pool, clock.clone()).await;
    let info = call(&app, "GET", "/api/demo", None, None).await.body;
    let listed: Vec<_> = info["people"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["role"].as_str().unwrap(),
                p["name"].as_str(),
                p["email"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        listed,
        [
            ("Physician", Some("Dr. Example"), "dr.example@demo.example.test"),
            ("Administrator", None, "admin@demo.example.test"),
        ]
    );
    assert_eq!(info["password"], "made-up-data", "shown on the login page");
    // The password is the only way in: there is no button that skips it.
    let enter = call(
        &app,
        "POST",
        "/api/demo/enter",
        Some(json!({ "person": "physician" })),
        None,
    )
    .await;
    assert_eq!(enter.status, 404);

    clock.advance(time::Duration::minutes(10));
    demo.reset().await.unwrap();
    let emails_before: i64 = sqlx::query_scalar("select count(*) from outbox_messages")
        .fetch_one(&pool)
        .await
        .unwrap();
    for (email, role, name) in [
        ("dr.example@demo.example.test", "physician", "Dr. Example"),
        // As a visitor might type it.
        (" Admin@Demo.Example.Test ", "administrator", "Administrator"),
    ] {
        let entered = demo_log_in(&app, email, "made-up-data").await;
        assert_eq!(entered.status, 200);
        let cookie = entered.cookie.unwrap();
        let me = call(&app, "GET", "/api/me", None, Some(&cookie)).await.body;
        assert_eq!(me["role"], role);
        // The header names them, never the demo clinic's own address.
        assert_eq!(me["name"], name);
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
    assert_eq!(emails_after, emails_before, "logging in sends no email");
}

#[sqlx::test(migrator = "lab_report_assistant::MIGRATOR")]
async fn l2_the_operator_sets_the_demo_password_which_the_login_page_shows_and_no_log_prints(pool: PgPool) {
    let clock = clock();
    let settings = Settings::from_env(|name| (name == "DEMO_PASSWORD").then(|| " bench-teal ".to_owned())).unwrap();
    assert!(!format!("{settings:?}").contains("bench-teal"), "{settings:?}");
    let demo = Demo::new(pool.clone(), clock.clone(), settings);
    demo.reset().await.unwrap();
    let app = router(AppState::new(pool.clone(), clock, BASE_URL).with_demo(demo));

    let info = call(&app, "GET", "/api/demo", None, None).await.body;
    assert_eq!(info["password"], "bench-teal");
    let email = "dr.example@demo.example.test";
    assert_eq!(demo_log_in(&app, email, "bench-teal").await.status, 200);
    assert_eq!(demo_log_in(&app, email, "made-up-data").await.status, 401);
}

#[sqlx::test(migrator = "lab_report_assistant::MIGRATOR")]
async fn l9_a_demo_login_that_doesnt_match_a_demo_account_is_refused_without_reading_the_database(pool: PgPool) {
    let (app, demo) = demo_app(&pool, clock()).await;
    // The newest clinic's own address for the physician isn't a demo account's.
    let session = demo
        .session(lab_report_assistant::demo::DemoPerson::Physician)
        .await
        .unwrap()
        .unwrap();
    let me = call(&app, "GET", "/api/me", None, Some(&format!("lab_session={session}"))).await;
    let own = me.body["email"].as_str().unwrap().to_owned();
    // A refusal costs nothing: it answers with the database gone.
    pool.close().await;
    for (email, password) in [
        ("dr.example@demo.example.test", "wrong"),
        ("dr.example@demo.example.test", ""),
        ("dr.example@demo.example.test", "MADE-UP-DATA"),
        ("someone@demo.example.test", "made-up-data"),
        ("", "made-up-data"),
        (own.as_str(), "made-up-data"),
    ] {
        let refused = demo_log_in(&app, email, password).await;
        assert_eq!(refused.status, 401, "{email} {password}");
        assert_eq!(
            refused.body["message"],
            "That email and password don't match a demo account."
        );
        assert!(refused.cookie.is_none());
    }
}

#[sqlx::test(migrator = "lab_report_assistant::MIGRATOR")]
async fn l3_an_approved_reports_patient_page_opens_from_the_physicians_pages_in_its_own_clinic_only(pool: PgPool) {
    let clock = clock();
    let (app, _) = demo_app(&pool, clock.clone()).await;
    draft_now(&pool, clock.clone(), Fake(Ok)).await;
    let entered = demo_log_in(&app, "dr.example@demo.example.test", "made-up-data").await;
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
    let entered = demo_log_in(&app, "dr.example@demo.example.test", "made-up-data").await;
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
    let entered = demo_log_in(&app, "dr.example@demo.example.test", "made-up-data").await;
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
