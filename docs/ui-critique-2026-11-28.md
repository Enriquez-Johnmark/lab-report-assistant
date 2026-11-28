# UI critique, 2026-11-28 (before the demo goes public)

⚠️ DEGRADED: single-context (delegated run: Assessment A was done by hand in one context, with no separate reviewer; the detector, Assessment B, is unavailable)

A critique of the public demo with Impeccable's `critique` playbook and rubric, followed by hand: Impeccable's engine couldn't be downloaded in this session, so its detector (`impeccable detect`, Assessment B) and its browser overlay didn't run, and no snapshot was saved to `.impeccable/`. Everything below comes from walking the pages and reading the code. The polish that followed is listed at the end.

## What was inspected

- **Build:** `main` at `6dab98a`, served by `serve --recorded` in demo mode (`DEMO_MODE=1`), with a private Mailpit and a HAPI FHIR server holding the 30 made-up reports.
- **Browser:** Chromium (Playwright) at 1440×900 and 390×844.
- **The visitor's path:** the login page with its one-click logins, the demo banner and Reset demo, the waiting list (first arrival, then fully drafted), a draft that passed every check with a value above the range, the three blocked drafts, editing, asking for a new draft, approving, the patient's page (the button, then the report), Sent with its PDF, a page that doesn't exist, the administrator's list, Fetch new lab reports, Activity, a report as the administrator, and a broken patient link.
- **Not checked:** a screen reader, zoom above 100% and real phones.

## Design health score

| # | Heuristic | Score | Key issue |
|---|---|---|---|
| 1 | Visibility of system status | 3 | A draft that passed every check says nothing about it at the top; the pass is only in the timeline at the foot of the page. What approving did (a notice queued for the patient) is also only in the timeline |
| 2 | Match between system and the real world | 3 | Plain, careful words throughout; "by system", "by demo" and the demo's generated addresses leak through in the timeline and Activity |
| 3 | User control and freedom | 3 | Cancel on editing and in the dialog, a way back from every report; on an approved report the places show "Lab reports" while the way back says "Sent" |
| 4 | Consistency and standards | 3 | One button and status vocabulary; the patient's page sets the unit in the value's monospace, the review page doesn't |
| 5 | Error prevention | 3 | A blocked draft can't be approved and a changed text needs approving again; the approve button doesn't say what it will set off |
| 6 | Recognition rather than recall | 2 | A blocked draft names the failing test, but its row isn't marked, so the physician hunts for it; the queue's names are the only links and don't look like links; Activity's person filter wants an exact address the visitor can't know |
| 7 | Flexibility and efficiency | 2 | After approving, the physician goes back to the list for the next report, 27 times; no shortcut to the next one |
| 8 | Aesthetic and minimalist design | 3 | Calm, distinctive and clear; the range bars carry the page. The lab-data section's three-line description and identical import times on every row are noise |
| 9 | Recognise, diagnose, recover from errors | 3 | Failures are specific ("Creatinine: the text puts the value on another side of the lab's range than the lab does") but don't say what to do next |
| 10 | Help and documentation | 2 | The login page explains the two people well; once inside, nothing says where to start or where the human decision is |
| **Total** | | **27/40** | **Acceptable** (68%), close to Good |

## Design specificity

Authored for this product, not a template. The phlebotomy tray reads at a glance: the ink header, the tube-cap colours beside each panel, and every result drawn on its reference-range bar, with amber kept for values outside the range. Atkinson Hyperlegible suits a page a physician and a patient read closely. The weak spot isn't the look, it's that the product's main idea (code checks the AI, a physician decides) is visible only when a check fails.

## Overall impression

A founder entering as Dr. Example sees a clean, credible clinical tool and, after one click, a convincing review sheet. What they don't see is the proof: a passing draft looks exactly like an unchecked one, and the moment the physician's approval matters isn't marked. The biggest opportunity is to show the checks and the human decision where they happen.

## What's working

- **The range bar.** Every value on its range, the band and the mark, amber when outside, the flag in words. It makes 8 results scannable in seconds and is the product's signature.
- **Values come from the lab, words from Claude.** The table sets the lab's value, unit and range beside the explanation, so the physician checks one against the other without switching screens.
- **The patient's page.** A letter from the clinic: who approved it and how it was made, each value labelled in words, no diagnosis. It works on a phone.

## Priority issues

1. **[P1] The checks are invisible when they pass.** Why it matters: the claim that sets this product apart (code checks every number, range and word) is shown only on failure; a visitor reviewing passing drafts never sees it. Fix: a "Passed every check" band at the top of the sheet, naming what was checked, mirroring the timeline's entry. Command: `/impeccable clarify`, `/impeccable polish`.
2. **[P1] A blocked draft leaves the physician to find the row and guess the next step.** The notice names "Creatinine", but the table doesn't mark it, and nothing says what to do. Fix: mark the failing result's row in red with words, and end the notice with the way forward (edit it, write it by hand, or ask for a new draft). Command: `/impeccable clarify`.
3. **[P1] The first-run path and the human decision aren't signposted.** After entering, the visitor sees 30 rows and must guess that the names are links; the approve button doesn't say what it sets off; after approving, "Open the patient's page" is a small link inside the notice. Fix: one quiet line above the queue saying where to start and that the patient sees nothing until the physician approves; whole rows that open on click with a visible arrow; a sentence beside "Approve this text" saying what it sends; the patient's page as a button, and what happened to the notice. Command: `/impeccable onboard`.
4. **[P1] On a phone, Activity hides who did each step and on which report.** The table runs off to the right inside a clipped box. Fix: one block per entry on a phone, as the queue does. Command: `/impeccable adapt`.
5. **[P2] Reading a report takes more scanning than it should.** No summary of how many results sit outside the range; after approving there's no way to the next report; Activity's person filter asks for an address. Fix: a count of results outside the range in the sheet's head; a link to the next report waiting; each person in Activity a link that filters by them. Command: `/impeccable layout`, `/impeccable polish`.

## Persona red flags

**A healthcare founder, five minutes (project persona).** Their own product has AI organise labs for a physician who decides. Opens the demo, enters as Dr. Example, opens the first report: it passed, so the page shows a draft and four buttons, and no sign of the checks. Approves; the patient's page is a small underlined link. Leaves thinking "a nice review screen" rather than "code guards the AI and the physician decides".

**A physician with 27 reports (project persona).** Opens a blocked report, reads "Creatinine: …", scans eight rows to find it. Approves a report, presses "Lab reports", finds the next one, and repeats. On a phone, the value outside the range is clear, but the count of them isn't.

**Jordan (first-timer).** Patient names in the list don't look clickable (no underline, no arrow). "FHIR R4" in a section title is unexplained jargon, though its description helps.

**Sam (keyboard and screen reader).** Focus rings are visible and the range bars are hidden from screen readers with the same facts in words. A blocked row marked only by colour would fail Sam: the fix must carry words.

**Casey (phone).** Activity hides two of four columns; the demo banner takes two lines; the patient's report is long on a phone but readable.

## Minor observations

- The patient's page sets the unit in monospace with the value; the review page sets only the value in it.
- On an approved report the places show "Lab reports" active while the way back says "Sent".
- The lab-data section's description is three lines at 1440px; it can say the same in two.
- The administrator's header shows the demo's generated address in place of a name.
- The fetch result has no way to dismiss it (harmless).

## Questions to consider

- What if the checks were the first thing a passing draft showed, in the same place a failing one shows its failure?
- Does the visitor know, before pressing it, that "Approve this text" is the one thing that reaches the patient?
- Would a physician want the next report after approving, rather than the list?

Questions skipped: delegated run.

## What the polish changed

Each fix is its own commit on `main`; the list is in `git log` from `6dab98a`. The look (the phlebotomy tray, `docs/frontend.md`) is unchanged.
