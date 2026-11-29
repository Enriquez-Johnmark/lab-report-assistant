# Spec: Lab Report Assistant

Decided round by round with the owner; the single source for spec decisions. The brief is `brief.md`. Status: **complete** (Rounds 1–3 decided 2026-11-10, with 38 acceptance criteria; version 2, Round 1, decided 2026-11-11, adding 11; the public demo, decided 2026-11-28, adding 8; its demo accounts, decided 2026-11-29, adding 1), with 58 acceptance criteria.

## Words

- A **lab report** is one set of results from one draw: a FHIR `DiagnosticReport` and its `Observation`s.
- A **result** is one test's value, unit and the lab's **reference range**, with the lab's high or low **flag**.
- A **draft** is the plain-language text for one lab report, written by the model or a physician. A **patient report** is a draft a physician has **approved**.
- A **check** is a rule in code that a draft must pass before a physician sees it.

## Made-up lab data (Round 1, 2026-11-10)

- **Our own generator**, not Synthea: about **20 made-up patients and 30 lab reports** in FHIR R4, from a fixed seed, so the files are the same every time.
- The tests: a **metabolic panel, cholesterol, HbA1c, thyroid** and a few **hormone tests**.
- Reference ranges come from a made-up lab, **Example Labs**. Every file and page says the data is made up.
- The generator plants edge cases on purpose: values exactly on a range's edge, flagged values, and reports with many or few results.

## What the model sees (Round 1, 2026-11-10)

- Only the results: each test's **name, standard code, value, unit, the lab's range and flag**.
- **Never** a name, date of birth, record number, address, age or sex.

## The model writes no numbers (Round 1, 2026-11-10)

- For each result, the model writes one or two plain sentences: what the test measures, and whether the value is **within, above or below** the lab's range. It writes **no digits**.
- The values, units and ranges are shown beside its text, in a table **built by code from the lab data**. A wrong number in the text is therefore impossible, not just caught.
- **Claude Sonnet** drafts by default; **Claude Haiku** is measured beside it, and the README says whether it is good enough for its price.
- The answer comes back as structured data, one entry per result. Anything that doesn't parse fails the checks.

## Checks on every model draft (Round 1, 2026-11-10)

A draft is **blocked**, with the reason shown, if:

- a result has **no explanation**, or an explanation names a result that **isn't in the report**;
- its text contains a **digit**;
- the **direction is wrong**: "normal" or "within range" for a flagged value, or "high" or "low" for one within range;
- it uses **diagnosis, treatment or medication wording**: a list of condition and drug names, and phrases such as "you have", "this means you", "dose", "treatment".

A blocked draft can't be approved; the physician can write the report by hand instead.

## Physician edits (Round 1, 2026-11-10)

- An edited report must still **cover every result**.
- Diagnosis or treatment wording in a physician's edit gives a **warning, not a block**: a physician may diagnose; the model may not.
- The audit log records which text came from the model and which from the physician.

## Delivery (Round 1, 2026-11-10)

- The email carries **no health information**: "Your lab report from Example Women's Health is ready", and a **signed link** valid for **30 days**.
- The report is on the page the link opens; every opening is logged.

## How the checks are measured (Round 1, 2026-11-10)

| Set | What it holds | Target |
|---|---|---|
| Bad drafts | 40 hand-written drafts, each with one planted fault (a digit, a missing result, a wrong direction, diagnosis wording) | every one blocked |
| Claude's drafts | Claude's draft of each of the 30 lab reports, recorded so tests and CI need no API calls | at least 90% pass; every failure listed in the README |

## People and logins (Round 2, 2026-11-10)

- Two people, each logging in by an **emailed link**, using Nudgewright's accounts: **the physician**, who approves reports, and **the administrator**, who sees everything and reads the audit log but **can't approve**. Only a physician can approve; this is enforced in Rust.

## The physician's pages (Round 2, 2026-11-10)

- **Waiting:** lab reports to review, those that passed the checks first, then blocked ones with the reason.
- **Review:** the results table beside the draft, one explanation per result, the check results, and **edit**, **approve**, **reject** and **write by hand**.
- **Sent:** each delivered patient report and whether the patient has opened it.

## Rejecting a draft (Round 2, 2026-11-10)

- The physician can ask for a **new draft at most twice** per lab report; after that, the report is written by hand. The model never retries without limit.

## The patient's page (Round 2, 2026-11-10)

- Opened from the signed link with no login; readable on a phone.
- The results table and the explanations; how it was made ("Drafted with AI, reviewed and approved by Dr. Example on [date]"); "Questions? Contact your clinic", with no reply form; and a banner: "Made-up demo: not a real patient".

## The audit log (Round 2, 2026-11-10)

- Nudgewright's **append-only** audit log (the database refuses updates and deletes): import, draft, each check, edit, approve, reject, send and open, each with who and when.
- A **timeline per lab report**, and a **clinic-wide list** for the administrator, filtered by person and action.

## Bringing in lab reports (Round 2, 2026-11-10)

- A **command** imports FHIR files; a **"Load the demo data"** button loads the 30 made-up reports.
- **Drafting starts by itself** after import, as a background job, so a slow model call never holds up a page.

## The evidence pack (Round 2, 2026-11-10)

- Built by **CI on every push**: it reads the acceptance-criterion IDs from this spec and the results of the test run, and matches each criterion to the tests whose names start with its ID.
- **The build fails** if any criterion has no passing test.
- The page is kept with each CI run, and a copy goes into `docs/evidence/` at the end of each milestone.

## How it runs (Round 2, 2026-11-10)

- **On one machine only**, with no hosting: Postgres 17 and Mailpit in Docker, the app on 127.0.0.1. The showcase is screenshots and a walkthrough video, so no domain or server is needed.

## Tooling (Round 2, 2026-11-10)

- Rust 1.99.1, axum, sqlx, Nudgewright v0.4.5; the web app with pnpm, Vite, React and shadcn, with API types generated from Rust into TypeScript; Playwright browser tests; GitHub Actions.

## Acceptance criteria (Round 3, 2026-11-10)

Each criterion has a test whose name starts with its ID, e.g. `b4_a_draft_with_a_digit_is_blocked`. The evidence pack matches them.

### A. Data and privacy

- **A1** The generator writes the same 20 patients and 30 lab reports every time, valid FHIR R4, each marked as made up.
- **A2** A request to the model carries only each result's name, code, value, unit, range and flag: no name, birth date, record number, address, age or sex.
- **A3** CI fails if the repository names a real company or holds a real patient record.
- **A4** One clinic never sees another's data: every query is scoped to the clinic.

### B. Drafts and checks

- **B1** The model's answer is parsed into one entry per result; anything that doesn't parse is blocked.
- **B2** A draft missing an explanation for any result is blocked.
- **B3** A draft explaining a result that isn't in the lab report is blocked.
- **B4** A draft whose text contains a digit is blocked.
- **B5** A draft that calls a flagged value normal, or an in-range value high or low, is blocked.
- **B6** A draft with diagnosis, treatment or medication wording is blocked.
- **B7** The values, units and ranges shown come only from the lab data, never from the model.
- **B8** Every blocked draft shows the physician which check failed and for which result.

### C. Physician review

- **C1** Only the physician can approve; the administrator's approval is refused.
- **C2** A blocked draft can't be approved.
- **C3** An approval binds the exact text: if it changes afterwards, nothing is delivered until it is approved again.
- **C4** A physician's edit that leaves out a result can't be approved.
- **C5** Diagnosis wording in a physician's edit shows a warning but can be approved.
- **C6** A third new draft is refused; the report is then written by hand.
- **C7** A report written by hand passes the coverage check and can be approved.

### D. Delivery

- **D1** Nothing reaches the outbox without an approval.
- **D2** A crash during sending never sends a report twice.
- **D3** The email holds no test name, value or result, only the notice and the link.
- **D4** A changed, expired (older than 30 days) or other patient's link is refused.
- **D5** Each opening of the patient's page is logged.
- **D6** The patient's page shows how the report was made, who approved it and when, and the made-up-demo banner.

### E. Audit log

- **E1** Import, draft, each check, edit, approve, reject, send and open are each logged with who and when.
- **E2** The database refuses to change or delete an audit entry.
- **E3** A lab report's timeline lists its steps in order; the clinic-wide list filters by person and action.

### F. Logins and import

- **F1** Logging in works only through a fresh emailed link; every page and API except the patient's link needs a login.
- **F2** Importing a broken or non-lab FHIR file is refused with the reason, and imports nothing.
- **F3** After an import, a draft is made by a background job without the physician doing anything.
- **F4** "Load the demo data" loads the 30 lab reports once; pressing it again adds nothing.

### G. Measurement

- **G1** All 40 hand-written bad drafts are blocked, each by the check it was written to trip.
- **G2** At least 90% of Claude's recorded drafts pass the checks, and the report lists every one that didn't.
- **G3** The same report compares Sonnet and Haiku: pass rate and cost per report.
- **G4** Tests and CI run from the recorded answers, with no API key.

### H. Evidence pack

- **H1** Every acceptance criterion is matched to its tests and their results; a criterion with no passing test fails the build.
- **H2** The page names the commit it was built from and whether that commit is signed.

## Version 2 (Round 1, 2026-11-11)

Decided with the owner after the first version was done; the build order is in `docs/architecture.md` (M7–M11).

- **A clinical look first (M7).** The pages lose the stock template look, with the `ui-taste` skill's new-work, craft and anti-slop playbooks:
  - one deep clinical teal, spent only on the primary action and the current state, and one grey family;
  - amber and red only for values outside the range and blocked drafts, always with words;
  - an open-licence sans bundled with the app, a clear type scale, and tabular figures for every value;
  - one corner rule (controls 6px, panels 8px, status pills fully round), written into `docs/frontend.md`;
  - the review page reads like a report sheet;
  - the patient's page and the PDF share one design: a short letter from the clinic.

  Before-and-after screenshots and the skill's anti-slop counts go into `docs/ui-audit.md`. The look changes no rule.
- **Fetching from a FHIR server (M8).**
  - The administrator's "Fetch new lab reports" button, or the operator's command, asks the clinic's FHIR server for its lab reports (`DiagnosticReport`, category LAB) with their results and patient.
  - Each report goes through the same strict reader as a file; one already imported is skipped.
  - The server's address is set by the operator, per clinic: https only, except a server on this computer. Answers have a time limit and a size limit, since they are untrusted.
  - There is no login to the FHIR server in this version (test servers are open). SMART Backend Services is the documented next step.
  - A patient with no email is imported, and their approved report shows "no email to send to".
- **Where the FHIR server is.**
  - Tests use a small fake FHIR server inside the tests, with no network.
  - CI also runs one test against HAPI FHIR v8.4.0-1.
  - The demo uses a local HAPI FHIR server loaded with the made-up reports.
  - Nothing is ever uploaded to a public test server, since anyone can read them.
- **Several clinics (M9).** The demo gains a second made-up clinic, Example Family Clinic, with its own staff, reports and FHIR server address.
- **PDF reports (M10).**
  - The patient downloads their approved report as a PDF after "Show my report"; the physician can from the Sent page.
  - The PDF holds the exact approved text, the lab's values, the demo banner, and who approved it and when.
  - It is made on request and never stored, only while the approved text still stands; every download is logged.
- **Showcase (M11):** README, screenshots, walkthrough and portfolio page.

### I. Fetching from a FHIR server

- **I1** "Fetch new lab reports" imports every lab report on the clinic's FHIR server, with its results and patient, through the same reader as a file, and drafting starts.
- **I2** A report already imported from that server is skipped: fetching twice adds nothing.
- **I3** A report the reader refuses is skipped with its reason, and the others still import.
- **I4** Only an https address, or one on this computer, can be set; an answer that is too slow, too large or not FHIR imports nothing and says why.
- **I5** Every fetch is in the audit log: who started it, from which server, and how many reports were imported, skipped and refused.

### J. Several clinics

- **J1** With two clinics, each one's staff sees only its own lab reports, Sent list and activity, in the pages and the API.
- **J2** Fetching for one clinic reads only that clinic's FHIR server and imports only into that clinic.

### K. PDF reports

- **K1** The patient can download their approved report as a PDF after "Show my report"; the physician can from the Sent page.
- **K2** The PDF holds exactly the approved explanations, the lab's values and ranges, the demo banner, and who approved it and when.
- **K3** There is no PDF before approval, or once the approved text no longer stands.
- **K4** Every PDF download is in the audit log.

## The public demo (M12, 2026-11-28)

Decided with the owner on 2026-11-28: the app runs as a public demo that anyone with the link can try, with Claude drafting live on the owner's key. The build order is in `docs/architecture.md` (M12).

- **Demo mode** is set by the operator (`DEMO_MODE=1`) and is off by default. Outside it, nothing below exists and the emailed-link login is unchanged.
- **Demo accounts** (amended 2026-11-29; until then one "Enter" button each): the login page has an email and password form, and below it the demo's two accounts, each showing its role, email and the demo password: the **physician**, Dr. Example (review, edit, approve), and the **administrator** (fetch lab reports from the FHIR server, the activity log). Choosing an account fills the form; "Log in" enters the newest demo clinic, with no email sent. The password is the operator's setting (`DEMO_PASSWORD`, by default `made-up-data`), shown to everyone because it opens only made-up data. The patient needs no login: once a report is approved, its page and the Sent list offer "Open the patient's page (demo only)", the link that would otherwise only be in the emailed notice.
- **A banner on every page after logging in** (and on the patient's page): "Demo: made-up patients, made-up lab", with "Reset demo". The login page leaves it off (2026-11-29); its demo accounts say "Made-up clinic" instead.
- **No real email:** demo mode refuses to start unless mail goes to Mailpit (or nowhere), and nothing is sent to an address outside the reserved test domains (`.test`, `.example`, `.invalid`, `example.com`).
- **Live Claude, within a budget:** Claude Sonnet drafts with the owner's key, as before, at most `DEMO_DAILY_DRAFTS` (200) live drafts a day, counted from the Clock's day (UTC). Past that, a draft is Claude's recorded answer for the same request where one exists, else the template, and the review page says so. The limit of three model drafts per lab report stays. The owner also sets a monthly spending limit on a separate key in the Anthropic Console.
- **Reset demo:** gives a fresh demo with the 30 made-up lab reports, which wait for a visitor to ask Claude (amended 2026-11-29, below). A reset is a **new demo clinic**, and the demo accounts log in to the newest; nothing is deleted, so the audit log and every other record stay append-only. Resets are at most one every `DEMO_RESET_COOLDOWN_MINUTES` (10) for everyone, and a refused one says when the next is possible. The demo also resets by itself once a day (UTC).
- **Data:** the same 30 made-up lab reports, fetched from the demo's own FHIR server (`DEMO_FHIR_URL`, loaded with `load-made-up`), or from the built-in generator when that server can't be reached. No real data, ever.

### L. Public demo

- **L1** Outside demo mode the demo's addresses don't exist (404), the patient's page has no demo banner, and the emailed-link login works as before.
- **L2** In demo mode the login page lists the two demo accounts, the physician and the administrator, each with its email and the demo password (`DEMO_PASSWORD`); choosing one fills the form, and logging in with that pair enters the newest demo clinic with no email, and the header names the person, "Dr. Example" or "Administrator", not the demo clinic's own address. (Amended 2026-11-29; it was one "Enter" button each, and the header showed the administrator's address.)
- **L3** In demo mode an approved report's patient page can be opened from the physician's pages, only for the visitor's own clinic and never before approval; the patient's page shows the demo banner.
- **L4** Demo mode refuses to start unless mail goes to Mailpit or nowhere, and sends nothing to an address outside the reserved test domains.
- **L5** Live model drafts stop at the daily limit, counted from the Clock's day; past it a draft is the recorded answer where one exists, else the template, and the review page says so.
- **L6** A reset makes a new demo clinic with the 30 made-up lab reports, and the demo accounts log in to it; the old clinic and its audit log are left as they were. (Amended 2026-11-29; the reports were drafted in the background, and now wait for a visitor to ask, L10.)
- **L7** A reset within the cooldown is refused, saying when the next is possible.
- **L8** The demo resets by itself once a day by the Clock, and not again the same day.
- **L9** A demo login whose email and password don't match a demo account is refused with "That email and password don't match a demo account.", compared in constant time and without reading the database. (Added 2026-11-29.)

## The demo's live flow (2026-11-29)

Decided with the owner on 2026-11-29 ("fresh data, then Claude drafts it, so that anyone who tries our demo sees the workflow working"): a visitor sees each step happen rather than finished drafts. Demo mode only; outside it nothing changes.

- **A reset makes no model call.** The 30 made-up lab reports arrive as before, from the demo's FHIR server through the strict reader, but none is drafted. Each says **"Waiting for Claude"** in the list, and its page has the primary button **"Draft with Claude"**, which makes the live call. Only the first ask drafts: a second, even from another visitor at the same moment, makes no second call. Either demo account may ask; only the physician approves.
- **One recorded example stays:** lab report 27, drafted at the reset from Claude's recorded answer (no live call), which the checks blocked for diagnosis wording ("ovarian reserve"). Its row and page say **"Recorded example"**, so the visitor sees the checks catch a bad draft.
- **"Bring in a new lab report"** (both demo accounts, on the first page after logging in): the generator makes a new made-up patient's lab report, one of its five kinds with at least one value outside the lab's range, marked made up like the rest. It is posted to the demo's FHIR server, fetched from there through the clinic's FHIR fetch and the strict reader, and drafted live at once, so each visitor sees fresh data even when others have drafted everything. Without a FHIR server, or when it doesn't answer, the report comes straight from the generator, and the page says so.
- **The steps, as they happen:** a report's page in demo mode lists the steps in plain words and marks the current one: received from the clinic's FHIR server, checked by code, Claude is drafting, draft checked by code, waiting for a physician's approval. The page asks the API again every two seconds while Claude drafts, then lands on the report ready for the decision.
- **Limits:** the daily limit on live drafts stays (`DEMO_DAILY_DRAFTS`, 200, L5). Each visitor (a cookie of their own, since the demo accounts' sessions are shared) may ask for at most `DEMO_VISITOR_DRAFTS` (10) live drafts in `DEMO_VISITOR_WINDOW_MINUTES` (10): "Draft with Claude", "Bring in a new lab report" and "Ask for a new draft" each count. Past it: "You've used this demo's live drafts for now; try again in N minutes, or open a report someone already drafted."
- **"Try this"** on the first page: "1. Bring in a new lab report and watch Claude draft it. 2. Review it beside the lab's values, then approve it (as Dr. Example)."

### L. Public demo (continued)

- **L10** A reset makes no model call: its lab reports wait for Claude, except one recorded example, Claude's recorded draft that the checks blocked, labelled "Recorded example"; outside a demo clinic an import is still drafted by itself (F3).
- **L11** "Draft with Claude" drafts a waiting report live, once: a second ask, even from another visitor at the same moment, makes no second model call.
- **L12** "Bring in a new lab report" makes a new made-up lab report with the generator, posts it to the demo's FHIR server, fetches it from there and drafts it live; without the server it comes from the generator.
- **L13** One visitor's live drafts stop at the per-visitor limit, refused with when they can try again; other visitors are not held back.
- **L14** In demo mode a report's page says which step it is at: waiting for Claude, Claude drafting, checked, or waiting for approval.
