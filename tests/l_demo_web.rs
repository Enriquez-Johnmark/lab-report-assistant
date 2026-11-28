//! L1–L3: demo mode in the pages and the API: the one-click logins, the
//! patient's page from the physician's pages, and nothing of it outside
//! demo mode.

#![allow(clippy::unwrap_used, reason = "test code: a failed unwrap is a failed test")]

mod common;

use std::sync::Arc;

use common::{BASE_URL, app, call, clock, log_in, master};
use lab_report_assistant::demo::{Demo, Settings};
use lab_report_assistant::engine::clock::FixedClock;
use lab_report_assistant::web::{AppState, router};
use serde_json::json;
use sqlx::PgPool;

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
    ] {
        let answer = call(&normal, method, path, Some(json!({ "person": "physician" })), None).await;
        assert_eq!(answer.status, 404, "{method} {path}");
    }
    // The emailed-link login, as before.
    common::clinic(&pool, clock()).await;
    let cookie = log_in(&normal, &pool, "admin@example.test").await;
    let me = call(&normal, "GET", "/api/me", None, Some(&cookie)).await;
    assert_eq!(me.body["email"], "admin@example.test");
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
