//! The public demo (M12): with demo mode on, anyone with the link can try
//! the app as its physician or administrator, on made-up data.
//!
//! - A reset is a new demo clinic with the 30 made-up lab reports, never a
//!   deletion, so the append-only audit log stays as it is (L6). The
//!   one-click logins enter the newest.
//! - Each demo clinic's two people share one session each, made at the
//!   reset through the engine's own login; "Enter" hands it to every
//!   visitor. It opens made-up data that the button gives anyone.
//! - `demo_clinics` is read before any clinic is known, like a login: the
//!   one lookup here not scoped to a clinic.

use std::sync::Arc;

use sqlx::PgPool;
use time::{Duration, OffsetDateTime, UtcOffset};

use crate::demo_data;
use crate::engine::accounts::{AccountError, Accounts, LoginError, Logins};
use crate::engine::clock::Clock;
use crate::engine::mail::Email;
use crate::engine::outbox::NoExtraChecks;
use crate::fhir_server::{FhirServers, ServerAddress};
use crate::lab_reports::{ClinicId, ImportError, LabReports};
use crate::model::Recorded;
use crate::review::{ReviewError, Reviews};

/// Who does a reset, in the audit log.
pub const ACTOR: &str = "demo";

/// The demo clinic's name, as in the rest of the demo.
const CLINIC_NAME: &str = "Example Women's Health";

/// The physician's name.
pub const PHYSICIAN_NAME: &str = "Dr. Example";

/// Held while a reset runs, so two resets never pass the checks together.
const RESET_LOCK: i64 = 0x6c61_625f_6465_6d6f;

/// Demo mode's settings, from the environment.
#[derive(Debug, Clone)]
pub struct Settings {
    /// The demo's FHIR server, loaded with the made-up reports; without one,
    /// or when it can't be reached, they come from the generator.
    pub fhir_server: Option<ServerAddress>,
    /// The least time between two visitors' resets, for everyone (L7).
    pub cooldown: Duration,
}

impl Default for Settings {
    /// No FHIR server, and resets at most every 10 minutes.
    fn default() -> Self {
        Self {
            fhir_server: None,
            cooldown: Duration::minutes(10),
        }
    }
}

/// The demo's daily limit on live model drafts (L5), and the recordings a
/// draft comes from past it.
pub struct DailyLimit {
    drafts: i32,
    recorded: Recorded,
}

impl DailyLimit {
    /// At most `drafts` live drafts a day; past that, `recorded`'s answers.
    pub fn new(drafts: i32, recorded: Recorded) -> Self {
        Self { drafts, recorded }
    }

    /// The recordings a draft comes from past the limit.
    pub fn recorded(&self) -> &Recorded {
        &self.recorded
    }

    /// Counts one live draft on the Clock's day (UTC), if the day's limit
    /// allows it. Taken before the call, in one statement, so parallel
    /// drafts can't pass the limit together; a call that fails still counts.
    pub async fn take(&self, pool: &PgPool, now: OffsetDateTime) -> Result<bool, sqlx::Error> {
        if self.drafts <= 0 {
            return Ok(false);
        }
        let taken = sqlx::query_scalar!(
            "insert into demo_live_drafts (day, drafts) values ($1, 1)
             on conflict (day) do update set drafts = demo_live_drafts.drafts + 1
             where demo_live_drafts.drafts < $2
             returning drafts",
            now.to_offset(UtcOffset::UTC).date(),
            self.drafts,
        )
        .fetch_optional(pool)
        .await?;
        Ok(taken.is_some())
    }
}

/// The two people a visitor can enter as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum DemoPerson {
    /// Dr. Example: review, edit, approve.
    Physician,
    /// The clinic's owner: fetching lab reports, the activity log.
    Administrator,
}

/// Why a demo step failed.
#[derive(Debug, thiserror::Error)]
pub enum DemoError {
    /// Creating the demo clinic failed.
    #[error(transparent)]
    Account(#[from] AccountError),
    /// Adding the physician failed.
    #[error(transparent)]
    Review(#[from] ReviewError),
    /// Importing a made-up report failed.
    #[error(transparent)]
    Import(#[from] ImportError),
    /// Logging a demo person in failed.
    #[error(transparent)]
    Login(#[from] LoginError),
    /// The last reset was less than the cooldown ago (L7).
    #[error(
        "The demo was reset less than {} minutes ago. The next reset is possible in {}.",
        .cooldown.whole_minutes(),
        minutes(*.wait)
    )]
    TooSoon {
        /// The cooldown.
        cooldown: Duration,
        /// How long until the next reset is possible.
        wait: Duration,
    },
    /// The engine wouldn't log a demo person in.
    #[error("the engine didn't log {0} in")]
    NotLoggedIn(String),
    /// The database failed.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// The public demo's clinics.
#[derive(Clone)]
pub struct Demo {
    pool: PgPool,
    clock: Arc<dyn Clock>,
    settings: Settings,
}

impl Demo {
    /// The demo in `pool`.
    pub fn new(pool: PgPool, clock: Arc<dyn Clock>, settings: Settings) -> Self {
        Self { pool, clock, settings }
    }

    /// Gives the demo a fresh clinic, which the one-click logins then enter,
    /// unless the last reset was less than the cooldown ago (L7).
    pub async fn reset(&self) -> Result<ClinicId, DemoError> {
        let cooldown = self.settings.cooldown;
        let made = self
            .reset_when(|newest, now| match newest.map(|at| at + cooldown - now) {
                Some(wait) if wait.is_positive() => Err(DemoError::TooSoon { cooldown, wait }),
                _ => Ok(true),
            })
            .await?;
        // Never `None`: the check above either says yes or refuses.
        made.ok_or_else(|| DemoError::Database(sqlx::Error::RowNotFound))
    }

    /// The nightly reset (L8): a fresh clinic when there is none yet, or the
    /// newest was made before the Clock's day began (UTC); `None` otherwise.
    /// A visitor's recent reset doesn't hold it back.
    pub async fn reset_if_due(&self) -> Result<Option<ClinicId>, DemoError> {
        self.reset_when(|newest, now| Ok(newest.is_none_or(|at| at.to_offset(UtcOffset::UTC).date() < now.date())))
            .await
    }

    /// Makes a new demo clinic if `due`, given when the newest was made and
    /// the time now, says so. One at a time: a second waits for the first,
    /// then sees it.
    async fn reset_when(
        &self,
        due: impl FnOnce(Option<OffsetDateTime>, OffsetDateTime) -> Result<bool, DemoError>,
    ) -> Result<Option<ClinicId>, DemoError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query!("select pg_advisory_xact_lock($1)", RESET_LOCK)
            .execute(&mut *tx)
            .await?;
        let newest = sqlx::query_scalar!("select max(created_at) from demo_clinics")
            .fetch_one(&mut *tx)
            .await?;
        if !due(newest, self.clock.now().to_offset(UtcOffset::UTC))? {
            return Ok(None);
        }
        let (clinic, physician, administrator) = self.new_clinic().await?;
        sqlx::query!(
            "insert into demo_clinics (tenant_id, physician_session, administrator_session, created_at)
             values ($1, $2, $3, $4)",
            clinic.as_uuid(),
            physician,
            administrator,
            self.clock.now(),
        )
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(Some(clinic))
    }

    /// The shared session of `person` in the newest demo clinic, if there is one.
    pub async fn session(&self, person: DemoPerson) -> Result<Option<String>, DemoError> {
        let newest = sqlx::query!(
            "select physician_session, administrator_session from demo_clinics order by created_at desc limit 1"
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(newest.map(|row| match person {
            DemoPerson::Physician => row.physician_session,
            DemoPerson::Administrator => row.administrator_session,
        }))
    }

    /// Whether `secret` is a demo person's shared session, which logging
    /// out must leave to the other visitors.
    pub async fn is_shared_session(&self, secret: &str) -> Result<bool, DemoError> {
        Ok(sqlx::query_scalar!(
            r#"select exists (select 1 from demo_clinics
                              where physician_session = $1 or administrator_session = $1) as "shared!""#,
            secret,
        )
        .fetch_one(&self.pool)
        .await?)
    }

    /// A demo clinic with its two people, its FHIR server and the 30 made-up
    /// lab reports, whose drafting the import queues; returns the clinic and
    /// the physician's and administrator's sessions.
    async fn new_clinic(&self) -> Result<(ClinicId, String, String), DemoError> {
        // Addresses log in to one account only, so each clinic has its own,
        // on a domain reserved for tests.
        let suffix = uuid::Uuid::now_v7().simple().to_string();
        let suffix = &suffix[suffix.len() - 8..];
        let administrator = format!("admin.{suffix}@demo.example.test");
        let physician = format!("dr.example.{suffix}@demo.example.test");
        let clinic = Accounts::new(self.pool.clone(), self.clock.clone())
            .create(CLINIC_NAME, &administrator)
            .await?;
        Reviews::new(self.pool.clone(), self.clock.clone())
            .add_physician(clinic, &physician, PHYSICIAN_NAME, ACTOR)
            .await?;
        if let Some(server) = &self.settings.fhir_server {
            let servers = FhirServers::new(self.pool.clone(), self.clock.clone());
            servers.set(clinic, server, ACTOR).await?;
            // A failed fetch is in the clinic's audit log; the generator,
            // below, fills in whatever didn't come.
            if let Err(err) = servers.fetch(clinic, ACTOR).await {
                tracing::warn!(%err, "the demo's FHIR server didn't answer; using the generator");
            }
        }
        let reports = LabReports::new(self.pool.clone(), self.clock.clone());
        for file in demo_data::generate() {
            match reports.import_as(clinic, &file.json, ACTOR).await {
                Ok(_) | Err(ImportError::AlreadyImported(_)) => {}
                Err(err) => return Err(err.into()),
            }
        }
        Ok((
            clinic,
            self.log_in(&physician).await?,
            self.log_in(&administrator).await?,
        ))
    }

    /// A session for `email`, through the engine's emailed-link login. The
    /// email, caught by Mailpit, carries no link: the demo uses it at once.
    async fn log_in(&self, email: &str) -> Result<String, DemoError> {
        let logins = Logins::new(self.pool.clone(), self.clock.clone());
        let mut token = None;
        let compose = |link: &crate::engine::accounts::LoginLink<'_>| {
            token = Some(link.token.to_owned());
            Email {
                to_address: link.to_address.to_owned(),
                from_name: link.account_name.to_owned(),
                reply_to: None,
                subject: "Logged in to the demo".to_owned(),
                body_text: "The demo logged you in with its own button. This email is only a record of it.\n"
                    .to_owned(),
            }
        };
        logins.send_link(email, compose, &NoExtraChecks).await?;
        let not_logged_in = || DemoError::NotLoggedIn(email.to_owned());
        let token = token.ok_or_else(not_logged_in)?;
        logins.log_in(&token).await?.ok_or_else(not_logged_in)
    }
}

/// "7 minutes", rounded up, so the wait is never said to be shorter than it is.
fn minutes(wait: Duration) -> String {
    match (wait.whole_seconds() + 59) / 60 {
        1 => "1 minute".to_owned(),
        n => format!("{n} minutes"),
    }
}
