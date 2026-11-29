//! Demo mode in the real `serve` command: it refuses a real mailer (L4),
//! and otherwise makes the first demo clinic by itself (L8) and answers the
//! demo's addresses (L2).

#![allow(clippy::unwrap_used, reason = "test code: a failed unwrap is a failed test")]

use std::process::{Child, Command, Stdio};

use sqlx::PgPool;

async fn database_url(pool: &PgPool) -> String {
    let name: String = sqlx::query_scalar("select current_database()")
        .fetch_one(pool)
        .await
        .unwrap();
    let base = std::env::var("DATABASE_URL").unwrap();
    format!("{}/{name}", base.rsplit_once('/').unwrap().0)
}

struct Killed(Child);

impl Drop for Killed {
    fn drop(&mut self) {
        let _ = self.0.kill();
    }
}

/// `serve` in demo mode on `port`, with the extra variables.
async fn serve(pool: &PgPool, port: u16, extra: &[(&str, &str)]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_lab-report-assistant"));
    command
        .arg("serve")
        .env("DEMO_MODE", "1")
        .env("DATABASE_URL", database_url(pool).await)
        .env("BIND_ADDR", format!("127.0.0.1:{port}"))
        .env("MAILPIT_URL", "http://127.0.0.1:1")
        .env("MASTER_KEY", "ab".repeat(32))
        .env_remove("RESEND_API_KEY")
        .env_remove("DEMO_FHIR_URL")
        .env_remove("OWNER_ANTHROPIC_API_KEY")
        .env_remove("ANTHROPIC_API_KEY")
        .stdout(Stdio::null());
    for (name, value) in extra {
        command.env(name, value);
    }
    command
}

#[sqlx::test(migrations = false)]
async fn l4_serve_in_demo_mode_refuses_to_start_with_a_real_mailer(pool: PgPool) {
    let port = 41_000 + u16::try_from(std::process::id() % 1000).unwrap();
    let mut server = Killed(
        serve(&pool, port, &[("RESEND_API_KEY", "re_123")])
            .await
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut exited = None;
    for _ in 0..200 {
        exited = server.0.try_wait().unwrap();
        if exited.is_some() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert!(exited.is_some_and(|status| !status.success()), "it started: {exited:?}");
    let mut said = String::new();
    std::io::Read::read_to_string(&mut server.0.stderr.take().unwrap(), &mut said).unwrap();
    assert!(
        said.contains("demo mode sends no real email: unset RESEND_API_KEY"),
        "{said}"
    );
}

#[sqlx::test(migrations = false)]
async fn l8_serve_in_demo_mode_makes_the_first_demo_by_itself_and_answers_its_addresses(pool: PgPool) {
    let port = 40_000 + u16::try_from(std::process::id() % 1000).unwrap();
    let _server = Killed(serve(&pool, port, &[]).await.stderr(Stdio::null()).spawn().unwrap());
    let client = reqwest::Client::new();
    let base = format!("http://127.0.0.1:{port}");
    let mut entered = None;
    for _ in 0..150 {
        let answer = client
            .post(format!("{base}/api/demo/login"))
            .header("origin", &base)
            .json(&serde_json::json!({ "email": "dr.example@demo.example.test", "password": "made-up-data" }))
            .send()
            .await;
        if let Ok(answer) = answer.as_ref()
            && answer.status() == 200
        {
            entered = answer.headers().get("set-cookie").cloned();
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    let cookie = entered.expect("the demo never let anyone in");
    let cookie = cookie.to_str().unwrap().split(';').next().unwrap();
    let reports: serde_json::Value = client
        .get(format!("{base}/api/lab-reports"))
        .header("cookie", cookie)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(reports.as_array().unwrap().len(), 30);
}
