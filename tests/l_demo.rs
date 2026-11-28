//! L6–L8: resetting the public demo: a new demo clinic each time, at most
//! one every cooldown for everyone, and once a day by itself.

#![allow(clippy::unwrap_used, reason = "test code: a failed unwrap is a failed test")]

mod common;

use common::{Fake, clock, draft_now};
use lab_report_assistant::demo::{Demo, DemoPerson, Settings};
use lab_report_assistant::engine::accounts::{Logins, Role};
use lab_report_assistant::lab_reports::{ClinicId, LabReports};
use sqlx::PgPool;

async fn audit_count(pool: &PgPool, clinic: ClinicId) -> i64 {
    sqlx::query_scalar("select count(*) from audit_events where tenant_id = $1")
        .bind(clinic.as_uuid())
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrator = "lab_report_assistant::MIGRATOR")]
async fn l6_a_reset_makes_a_new_demo_clinic_with_the_30_reports_and_the_logins_point_at_it(pool: PgPool) {
    let clock = clock();
    let demo = Demo::new(pool.clone(), clock.clone(), Settings::default());
    let first = demo.reset().await.unwrap();
    draft_now(&pool, clock.clone(), Fake(Ok)).await;
    let first_log = audit_count(&pool, first).await;

    clock.advance(time::Duration::minutes(11));
    let second = demo.reset().await.unwrap();
    assert_ne!(first, second);
    let reports = LabReports::new(pool.clone(), clock.clone());
    assert_eq!(reports.list(second).await.unwrap().len(), 30);
    // Drafting is the background job's, as after any import.
    assert_eq!(draft_now(&pool, clock.clone(), Fake(Ok)).await, 30);

    let logins = Logins::new(pool.clone(), clock.clone());
    for (person, role) in [
        (DemoPerson::Physician, Role::Staff),
        (DemoPerson::Administrator, Role::Owner),
    ] {
        let session = demo.session(person).await.unwrap().unwrap();
        let member = logins.session(&session).await.unwrap().unwrap();
        assert_eq!((member.tenant, member.role), (second, role));
    }
    // The old clinic is left as it was: its reports and its whole audit log.
    assert_eq!(reports.list(first).await.unwrap().len(), 30);
    assert_eq!(audit_count(&pool, first).await, first_log);
}

#[sqlx::test(migrator = "lab_report_assistant::MIGRATOR")]
async fn l7_a_reset_within_the_cooldown_is_refused_saying_when_the_next_is_possible(pool: PgPool) {
    let clock = clock();
    let demo = Demo::new(pool.clone(), clock.clone(), Settings::default());
    let first = demo.reset().await.unwrap();
    let physician = demo.session(DemoPerson::Physician).await.unwrap();

    clock.advance(time::Duration::minutes(3) + time::Duration::seconds(20));
    let refused = demo.reset().await.unwrap_err();
    assert_eq!(
        refused.to_string(),
        "The demo was reset less than 10 minutes ago. The next reset is possible in 7 minutes."
    );
    // Nothing changed: the logins still enter the same clinic.
    assert_eq!(demo.session(DemoPerson::Physician).await.unwrap(), physician);

    clock.advance(time::Duration::minutes(6));
    let refused = demo.reset().await.unwrap_err();
    assert!(refused.to_string().ends_with("possible in 1 minute."), "{refused}");
    clock.advance(time::Duration::minutes(1));
    assert_ne!(demo.reset().await.unwrap(), first);
}
