# Decisions

Every decision the owner made, dated.

## 2026-11-10

- **A healthcare series:** four portfolio projects for health software, each in its own repository, built one at a time, each finished before the next: a lab report assistant, care follow-up reminders, a care-team message assistant and a record-access audit (`docs/research/README.md` §4). The evidence pack is a feature of all four, not a project of its own.
- **Generic:** no real company is named; the demos use a made-up clinic and made-up patients.
- **Languages:** the lab report assistant and the reminders in Rust on Nudgewright; the message assistant in TypeScript; the record-access audit in Python. The pages are React and TypeScript throughout.
- **Working name:** Lab Report Assistant (repository `lab-report-assistant`).
- **Brief:** approved (`docs/product/brief.md`), with a made-up clinic, **Example Women's Health**; lab tests: a metabolic panel, cholesterol, HbA1c, thyroid and a few hormone tests.
- **Licence:** all rights reserved, like Kompleto and Balanse, so it can be offered to a company on the owner's terms.
- **Spec Round 1** (`docs/product/spec.md`): our own generator of 20 made-up patients and 30 FHIR R4 lab reports with a made-up lab, Example Labs; the model sees only results (name, code, value, unit, range, flag), never identity, age or sex; the model writes no digits, and code shows the values in a table from the lab data; checks block missing or unknown results, digits, wrong direction and diagnosis or treatment wording; Claude Sonnet drafts, Haiku measured beside it; a physician's edits must cover every result, with diagnosis wording a warning only; the email carries no health information, only a signed link valid 30 days; measured on 40 hand-written bad drafts (all blocked) and Claude's recorded drafts of all 30 reports (at least 90% pass).
- **Spec Round 2:** a physician (approves) and an administrator (reads, can't approve), logging in by emailed link; Waiting, Review and Sent pages; at most two new drafts per report, then by hand; a patient page with the table, the explanations, how it was made and a made-up-demo banner; Nudgewright's append-only audit log, per report and clinic-wide; import by command or a demo button, drafting as a background job; an evidence pack built by CI that fails the build on a criterion with no passing test; runs on one machine with no hosting; Kompleto's tooling.
- **Spec Round 3:** 38 acceptance criteria (A1–H2); the spec is complete.
- **Skills:** the five React skills and `rust-best-practices`, pinned and recorded as in Kompleto (`docs/frontend.md`); `web-design-guidelines` reads a pinned copy of its rules, never the live ones. Kompleto, Balanse and the Review Triage Agent got `frontend-design` and `web-design-guidelines` too.
- **Architecture Round 1** (`docs/architecture.md`): one Rust crate on Nudgewright v0.4.5 with `fhir`, `demo_data`, `drafting`, `checks`, `review`, `delivery`, `evidence` and `web` modules; the clinic is the engine's tenant; one transaction approves the report's exact text and the notice email ([ADR 0001](adr/0001-one-approval-covers-the-report-and-the-notice.md)); physicians are this project's own table; Claude's answers recorded and keyed by the exact request; a committed wording list matched as whole words; a React app for staff and a server-rendered patient page; the evidence pack from M1, read from `cargo nextest` JUnit results; build order M1–M6.
- **Workflow skills:** Matt Pocock's `tdd`, `grilling` (with `grill-me`) and `domain-modeling`, pinned at `4ae2317` (MIT) and recorded in `docs/frontend.md`.
- **M5 result (2026-11-10):** Sonnet passes 27 of 30 demo drafts (90%, the G2 target) at US$0.0085 a report; Haiku 16 of 30 at US$0.0004. Sonnet stays the default. The checks were not tuned on these drafts.
- **UI polish with `ui-taste`:** Uizze's `ui-taste` skill (v0.3.0, Apache-2.0) is added, pinned and recorded, without the paid Uizze MCP. Every product gets an audit (look only, with real desktop and phone screenshots), then a polish pass that keeps its current look, one product at a time: Lab Report Assistant, Kompleto, Balanse, Review Triage Agent, Help Assistant, then the portfolio; each product's screenshots, video and portfolio page are remade before the next starts. Every rule that protects an acceptance criterion stays in code, and every test must still pass (owner: "yes to all").

## 2026-11-11

- **Version 2** (owner: "yes to all"): a clinical look of its own, made with `ui-taste` before the new features (M7); fetching lab reports from a FHIR server (M8); a second made-up clinic side by side (M9); PDF reports in the patient page's design (M10); then the showcase (M11). The details and 11 new acceptance criteria (I1–I5, J1–J2, K1–K4) are in `docs/product/spec.md`.
  - Tests use a fake FHIR server inside the tests, CI runs HAPI FHIR v8.4.0-1, and nothing is uploaded to public test servers.
  - There is no FHIR server login yet; SMART Backend Services is the next step.
  - Left out on purpose: patient replies and scheduling (they belong to Care Reminders and Care Message Assistant), other languages, a mobile app and payments.

## 2026-11-28

- **Each product gets its own look,** at the owner's request ("all of our projects and products are the same UI, make it different UI"); method: Impeccable's playbooks, followed by hand. Lab Report Assistant's is the phlebotomy tray: Atkinson Hyperlegible Next (and its Mono for values), a near-black ink frame on a pure white page, each lab panel in one tube-cap colour, amber and red only for out-of-range values and failures, and every result on a reference-range bar on the review page and the patient's report (`docs/frontend.md`). Pages, copy, behaviour and tests are unchanged; the PDF keeps its own layout.
