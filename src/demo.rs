//! The public demo (M12): with demo mode on, anyone with the link can try
//! the app as its physician or administrator, on made-up data.
//!
//! - A reset is a new demo clinic with the 30 made-up lab reports, never a
//!   deletion, so the append-only audit log stays as it is (L6). The
//!   one-click logins enter the newest.
//! - Each demo clinic's two people share one session each, made at the
//!   reset through the engine's own login; logging in with a demo account
//!   (its fixed email and the demo password, both shown on the login page)
//!   hands it to every visitor. It opens made-up data that the page gives
//!   anyone.
//! - `demo_clinics` is read before any clinic is known, like a login: the
//!   one lookup here not scoped to a clinic.

use std::sync::Arc;

use secrecy::{ExposeSecret, SecretString};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime, UtcOffset};

use crate::demo_data;
use crate::engine::accounts::{AccountError, Accounts, LoginError, Logins, Role, Session};
use crate::engine::clock::Clock;
use crate::engine::ids::{MessageId, TenantId};
use crate::engine::mail::Email;
use crate::engine::outbox::{BoxFuture, CheckFailed, NoExtraChecks, PreSendCheck};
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

/// The physician's demo account: the address a visitor logs in with,
/// whichever demo clinic is the newest.
pub const PHYSICIAN_EMAIL: &str = "dr.example@demo.example.test";

/// The administrator's demo account.
pub const ADMINISTRATOR_EMAIL: &str = "admin@demo.example.test";

/// What the pages call the administrator, who as the engine's account owner
/// has no name of their own (L2).
pub const ADMINISTRATOR_NAME: &str = "Administrator";

/// The demo password unless `DEMO_PASSWORD` sets another. It only opens
/// made-up data, and the login page shows it to everyone.
pub const DEFAULT_PASSWORD: &str = "made-up-data";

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
    /// The most live model drafts a day (L5).
    pub daily_drafts: i32,
    /// The password of both demo accounts (L2). Not a secret, since the
    /// login page shows it, but kept out of logs all the same.
    pub password: SecretString,
}

impl Default for Settings {
    /// No FHIR server, resets at most every 10 minutes, 200 live drafts a
    /// day and the [`DEFAULT_PASSWORD`].
    fn default() -> Self {
        Self {
            fhir_server: None,
            cooldown: Duration::minutes(10),
            daily_drafts: 200,
            password: DEFAULT_PASSWORD.into(),
        }
    }
}

/// Why demo mode won't start.
#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    /// A provider that delivers real email is set up (L4).
    #[error("demo mode sends no real email: unset RESEND_API_KEY")]
    RealMailer,
    /// Mail would go to a Mailpit elsewhere, which could pass it on (L4).
    #[error("demo mode sends email only to a Mailpit on this computer or beside it in Docker, not {0}")]
    MailpitElsewhere(String),
    /// A number that isn't one.
    #[error("{0} must be a whole number of at least 0")]
    NotANumber(&'static str),
    /// The demo's FHIR server's address.
    #[error("DEMO_FHIR_URL: {0}")]
    FhirServer(#[from] crate::fhir_server::AddressError),
}

impl Settings {
    /// Demo mode's settings from the variables `var` finds: `DEMO_FHIR_URL`,
    /// `DEMO_RESET_COOLDOWN_MINUTES`, `DEMO_DAILY_DRAFTS` and
    /// `DEMO_PASSWORD`. Refuses them
    /// unless mail goes to Mailpit (`MAILPIT_URL`, as `serve` uses it) on
    /// this computer or beside it in Docker (a host name with no dots), or
    /// nowhere, and never to Resend (L4).
    pub fn from_env(var: impl Fn(&str) -> Option<String>) -> Result<Self, SettingsError> {
        let set = |name: &str| var(name).filter(|value| !value.trim().is_empty());
        if set("RESEND_API_KEY").is_some() {
            return Err(SettingsError::RealMailer);
        }
        if let Some(mailpit) = set("MAILPIT_URL") {
            let host = reqwest::Url::parse(mailpit.trim())
                .ok()
                .and_then(|url| url.host_str().map(str::to_owned));
            let near = host.is_some_and(|host| {
                matches!(host.as_str(), "localhost" | "127.0.0.1" | "[::1]") || !host.contains(['.', ':'])
            });
            if !near {
                return Err(SettingsError::MailpitElsewhere(mailpit));
            }
        }
        // Each set number replaces the default.
        let number = |name: &'static str| {
            set(name)
                .map(|value| value.trim().parse::<i32>().ok().filter(|n| *n >= 0))
                .map(|n| n.ok_or(SettingsError::NotANumber(name)))
                .transpose()
        };
        let mut settings = Self::default();
        if let Some(url) = set("DEMO_FHIR_URL") {
            settings.fhir_server = Some(ServerAddress::parse(&url)?);
        }
        if let Some(minutes) = number("DEMO_RESET_COOLDOWN_MINUTES")? {
            settings.cooldown = Duration::minutes(minutes.into());
        }
        if let Some(drafts) = number("DEMO_DAILY_DRAFTS")? {
            settings.daily_drafts = drafts;
        }
        if let Some(password) = set("DEMO_PASSWORD") {
            settings.password = password.trim().into();
        }
        Ok(settings)
    }
}

/// The send-time check in demo mode (L4): nothing goes to an address
/// outside the domains reserved for tests and examples (RFC 2606), then
/// `inner`'s checks as usual. All the demo's people and patients are on them.
pub struct ReservedRecipients<C> {
    inner: C,
}

impl<C> ReservedRecipients<C> {
    /// `inner`'s checks, with the reserved domains first.
    pub fn new(inner: C) -> Self {
        Self { inner }
    }
}

impl<C: PreSendCheck> PreSendCheck for ReservedRecipients<C> {
    fn check<'a>(
        &'a self,
        tenant: TenantId,
        id: MessageId,
        email: &'a Email,
    ) -> BoxFuture<'a, Result<(), CheckFailed>> {
        Box::pin(async move {
            if !is_reserved(&email.to_address) {
                return Err(CheckFailed::Refused(
                    "demo mode sends email only to reserved test addresses".to_owned(),
                ));
            }
            self.inner.check(tenant, id, email).await
        })
    }
}

/// Whether `address` is on a domain reserved for tests and examples.
fn is_reserved(address: &str) -> bool {
    let Some((_, domain)) = address.trim().rsplit_once('@') else {
        return false;
    };
    let domain = domain.trim_end_matches('.').to_ascii_lowercase();
    [
        "test",
        "example",
        "invalid",
        "localhost",
        "example.com",
        "example.net",
        "example.org",
    ]
    .iter()
    .any(|reserved| domain == *reserved || domain.ends_with(&format!(".{reserved}")))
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

impl DemoPerson {
    /// The address of their demo account.
    pub fn email(self) -> &'static str {
        match self {
            Self::Physician => PHYSICIAN_EMAIL,
            Self::Administrator => ADMINISTRATOR_EMAIL,
        }
    }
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

    /// The password of both demo accounts, for the login page to show.
    pub fn password(&self) -> &str {
        self.settings.password.expose_secret()
    }

    /// The demo person whose account `email` and `password` log in to, if
    /// any. The address is read as a visitor might type it (any case, spaces
    /// around it). Every comparison is made, each in constant time, so the
    /// answer takes as long whichever part is wrong; nothing is read from
    /// the database, so a wrong guess costs nothing.
    pub fn account(&self, email: &str, password: &str) -> Option<DemoPerson> {
        let email = email.trim().to_ascii_lowercase();
        let password_matches = same(password.as_bytes(), self.password().as_bytes());
        let physician = same(email.as_bytes(), PHYSICIAN_EMAIL.as_bytes());
        let administrator = same(email.as_bytes(), ADMINISTRATOR_EMAIL.as_bytes());
        match (password_matches, physician, administrator) {
            (true, true, _) => Some(DemoPerson::Physician),
            (true, false, true) => Some(DemoPerson::Administrator),
            _ => None,
        }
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

    /// The name the pages show for `who` if they are a demo clinic's
    /// administrator, in place of that clinic's own address (L2).
    pub async fn administrator_name(&self, who: &Session) -> Result<Option<&'static str>, DemoError> {
        if who.role != Role::Owner {
            return Ok(None);
        }
        let demo_clinic = sqlx::query_scalar!(
            r#"select exists (select 1 from demo_clinics where tenant_id = $1) as "demo!""#,
            who.tenant.as_uuid(),
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(demo_clinic.then_some(ADMINISTRATOR_NAME))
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

/// Whether `a` and `b` are the same, in time that doesn't depend on where
/// they differ, nor on their lengths: their SHA-256 digests are compared
/// byte by byte, every byte.
fn same(a: &[u8], b: &[u8]) -> bool {
    let (a, b) = (Sha256::digest(a), Sha256::digest(b));
    a.iter().zip(b.iter()).fold(0, |differ, (x, y)| differ | (x ^ y)) == 0
}

/// "7 minutes", rounded up, so the wait is never said to be shorter than it is.
fn minutes(wait: Duration) -> String {
    match (wait.whole_seconds() + 59) / 60 {
        1 => "1 minute".to_owned(),
        n => format!("{n} minutes"),
    }
}
