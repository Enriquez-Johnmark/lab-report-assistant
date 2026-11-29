# Frontend

Status: `web/` created in M3 (2026-11-10) as a copy of Balanse's web shell, which follows Kompleto's `docs/frontend.md`; its principles, stack, folder layout and conventions apply here unchanged, with these differences:

- **Rust decides; React shows.** Who may approve, what blocks a draft and how many new drafts are left are the API's; the pages only show what it returns and ask it to act.
- **Values come from the lab data.** The results table shows the API's `results`, never text from a draft.
- **Dates** are shown in the viewer's own time zone.
- **shadcn command line:** `pnpm dlx shadcn@4.22.1 … -c web`, the same pinned version as Kompleto.
- **Browser tests** (`pnpm e2e`) run against a server with one clinic, its administrator and a physician; CI sets them up.

## The look (redesign, 2026-11-28)

The phlebotomy tray: specimen tubes colour-coded by their caps, and the lab's range printed beside every value. It replaces M7's teal-and-warm-grey report sheet, at the owner's request that each product have its own look; the method was Impeccable's playbooks (`docs/decisions.md`, 2026-11-28). The pages are an Operate surface: the world gives type, palette, density and one signature move; navigation and controls stay standard shadcn components. Values live in `web/src/styles/globals.css`; components never set colours of their own. The patient's page (`src/web/patient.rs`) follows the same rules; the PDF keeps its built-in Helvetica and its own layout.

- **Type:** Atkinson Hyperlegible Next, made for low-vision readers, for everything; Atkinson Hyperlegible Mono only for a result's value (bundled from `@fontsource-variable/atkinson-hyperlegible-next` and `-mono`, OFL; the patient's page uses copies in `web/public/fonts/`, `OFL.txt` beside them). A fixed scale about 1.15 apart (13, 15, 16, 18, 21, 24px); dense text is 15px. Headings and table headings in sentence case, never spaced capitals. Every table uses tabular figures.
- **The frame:** a deep lab-bench teal band across the top (changed from near-black ink at the owner's request, 2026-11-28; the token keeps its name, `--ink`) (the product and its tube-tray mark, then the clinic and who is logged in, the places beneath with a white underline on the current one). The login pages are a white card on the same teal; primary buttons are teal too, while text stays near-black ink. The page itself is pure white; the tray (a pale cool grey) is the second layer, for table heads and action bars.
- **Primary actions** are ink. The focus ring is a clear blue; on the ink band it is white.
- **Tube caps:** each kind of lab panel keeps one cap colour everywhere it is named, as a small tube beside its name (`components/panel-cap.tsx`, `lib/panels.ts`): grey for the hormone and metabolic screen, green for the basic metabolic panel, gold for lipids, lavender for HbA1c and thyroid, light blue for hormones. A panel with no colour gets an empty cap. The name is always there, so colour is never the only signal.
- **Meaning colours:** amber only for a value outside the lab's range (the value in bold deep amber, its mark, its flag); red only for what failed (a blocked draft, a notice not sent); green for sent, opened and approved. A caution about wording is an outlined band, not amber. Each always comes with words.
- **The signature move, the range bar** (`components/range-bar.tsx`): every result drawn on a track, the lab's range as a band, the value as a round mark, amber when the lab flags it outside. The API places it (`src/range_bar.rs`, `ResultRow.bar`), so the page only draws; it is hidden from screen readers because the value, the range and the flag say the same in words. It appears on the review page and the patient's report.
- **One corner rule:** controls 4px, sheets 6px; caps, bars, marks and flags fully round, like the tubes.
- **Hierarchy by space and rules, not boxes:** one sheet for a page's main work with its actions in a tray-tinted footer; everything else a plain section under a rule (`components/section.tsx`); no card inside a card.
- **Status in words:** a small dot plus words (`components/status.tsx`).
- **The checks and the decision, where they happen** (2026-11-28, `docs/ui-critique-2026-11-28.md`): a draft that passed says so at the top of the sheet, naming what code checked; a blocked one marks its failing rows in words; the approve button says what approving sends; an approved report says where its notice stands. In demo mode one line above the physician's queue says where to start.
- **The demo's login page** (2026-11-29): one white sheet on the teal, the email and password form first with a full-width "Log in", and the demo accounts beneath it in the tray: one bordered list, each account a button showing its role, email and the demo password, with a stethoscope or clipboard mark. Choosing one fills the form, marks the account "Filled in" (its mark turns teal) and moves focus to "Log in"; it never logs in by itself. The demo banner is left to the pages after logging in.
- **Browser surfaces:** a lavender-tinted text selection, a blue caret, ink checkboxes, quiet scrollbars; motion only for state, 150ms, and none under `prefers-reduced-motion`. Light only; there is no dark theme.

Before writing or reviewing React, read the skills in `.claude/skills/`:

| Skill | Use it for |
|---|---|
| `vercel-react-best-practices` | Performance: waterfalls, bundle size, re-renders. Read `rules/*.md`, not the compiled `AGENTS.md`, which is garbled in places upstream. These don't apply to a Vite app: every `server-*` rule, `async-api-routes`, `async-suspense-boundaries`, `bundle-dynamic-imports` (use `React.lazy`), `bundle-defer-third-party` and the `rendering-hydration-*` and `rendering-script-defer-async` rules. Where a rule uses SWR, read it as TanStack Query |
| `vercel-composition-patterns` | Component design: compound components, explicit variants, no boolean-prop piles, React 19 APIs. Its examples use React Native components; the patterns are the same on the web |
| `shadcn` | Adding, composing and styling shadcn/ui components. Skip its chat, registry, MCP and design-system files |
| `frontend-design` | Visual direction: palette, type and layout chosen for the subject, not templated defaults; plain, specific copy. A physician's review screen is calm and clear before it is distinctive |
| `web-design-guidelines` | Reviewing a page: accessibility, focus, forms, motion, typography and content rules, from its pinned `guidelines.md`. Its "Title Case for headings/buttons" rule doesn't apply: headings and buttons are in sentence case |
| `ui-taste` | Audits and polish passes: read `reference/audit.md` (look only), then `reference/polish.md`, `reference/craft.md`, `reference/operate.md`, `reference/distill.md` and the web parts of `reference/anti-slop-craft.md`. Polish keeps this product's look; it never smuggles in a redesign. Skip the iOS, native and mobile playbooks, the paid Uizze MCP (`find_ui_references`, `find_ui_materials`) and the image-first step (no image tool here: work from a screenshot of the current screen). Its `visual-evidence.json` receipts stay out of the repository |

Where a skill and this file disagree, this file wins.

## Where the skills come from

Copied unchanged from Kompleto on 2026-11-10, with the same entries in `skills-lock.json` (the hash covers each folder as installed, local changes included). Each was read in full before it was first added, and they hold guidance only, apart from the changes below.

| Skill | Source | Commit | Licence |
|---|---|---|---|
| `rust-best-practices` | github.com/apollographql/skills, `skills/rust-best-practices` | not recorded in Kompleto | MIT, declared in its `SKILL.md` |
| `vercel-react-best-practices` | github.com/vercel-labs/agent-skills, `skills/react-best-practices` | `063bee9` (2026-08-28) | MIT, declared in its `SKILL.md`; the repository has no licence file or copyright line |
| `vercel-composition-patterns` | the same repository, `skills/composition-patterns` | `063bee9` | MIT, as above |
| `shadcn` | github.com/shadcn-ui/ui, `skills/shadcn` | `25af02b` (2026-10-22) | MIT, Copyright (c) 2023 shadcn; the licence is in the folder as `LICENSE.md` |
| `frontend-design` | github.com/anthropics/skills, `skills/frontend-design` | `2c5958e` (2026-11-06) | Apache-2.0; the licence is in the folder as `LICENSE.txt` |
| `web-design-guidelines` | `guidelines.md` is `command.md` from github.com/vercel-labs/web-interface-guidelines | `434b7f9` (2026-10-05) | MIT, Copyright (c) 2025 Vercel Labs; the licence is in the folder as `LICENSE` |
| `tdd`, `grilling`, `grill-me`, `domain-modeling` | github.com/mattpocock/skills, `skills/engineering/tdd`, `skills/productivity/grilling`, `skills/productivity/grill-me`, `skills/engineering/domain-modeling` | `4ae2317` (2026-10-31) | MIT, Copyright (c) 2026 Matt Pocock; the licence is copied into each folder as `LICENSE` |
| `ui-taste` | uizze.sh (`https://uizze.sh/.well-known/skills/ui-taste/`), version 0.3.0 (`uizze-design-v14`), every file matching its `CHECKSUMS.sha256`; added 2026-11-10 | not published as a git commit; pinned by the folder hash in `skills-lock.json` | Apache-2.0 (`LICENSE`), adapted from Impeccable (Apache-2.0) and Appllama's skills (MIT); the notices are in `NOTICE` and `MODIFICATIONS.md` |

**`ui-taste` (added 2026-11-10)** is an unchanged copy, read in full first. It is Markdown guidance plus one optional script, `scripts/verify-visual-evidence.mjs`, which only reads local files to check a screenshot receipt. The upstream install command (`npx skills add https://uizze.sh/`) was not used, since it installs whatever is newest, unread; the files were downloaded from the same address and checked against the bundle's checksums.

**Local changes:**

- `shadcn/SKILL.md` (made in Kompleto): `allowed-tools` removed, which pre-approved every `shadcn` command with any arguments; the line that ran `npx shadcn@latest info` unpinned on every load removed. Run a pinned `pnpm dlx shadcn@<version> … -c web` by hand; the version is pinned here once `web/` exists.
- `web-design-guidelines/SKILL.md`: written locally. Upstream it downloads its rules from the guidelines repository's `main` branch each time it is used, so they could change unread; here it reads the pinned copy, `guidelines.md`.

**The workflow skills (added 2026-11-10)** are unchanged copies, read in full first; they hold guidance only and run nothing. The upstream install command (`npx skills@latest add mattpocock/skills`) was not used, since it installs whatever is newest, unread. How they apply here:

- `tdd`: its "seams" are this project's acceptance criteria, already agreed with the owner in `docs/product/spec.md`, so they aren't asked again. It refers to two skills not added here: `codebase-design` (optional vocabulary) and its own `code-review` (this session's built-in `code-review` skill is used instead).
- `grilling` (and `grill-me`, which only calls it): numbered rounds with a recommended answer for every owner decision.
- `domain-modeling`: `GLOSSARY.md` and `docs/adr/`, created when the first term or decision needs them.
