import { QueryClient, QueryClientProvider } from "@tanstack/react-query"
import { render, screen } from "@testing-library/react"
import { MemoryRouter, Route, Routes } from "react-router"
import { afterEach, describe, expect, it, vi } from "vitest"

import type { DraftView } from "@/api/generated/DraftView"
import type { LabReportDetail } from "@/api/generated/LabReportDetail"
import type { Me } from "@/api/generated/Me"

import { ReportPage } from "./report-page"

const physician: Me = {
  clinic_name: "Example Women's Health",
  email: "dr.example@example.test",
  role: "physician",
  name: "Dr. Example",
  fhir_server: null,
}

const draft: DraftView = {
  id: "d1",
  attempt: 1,
  source: "model",
  explanations: [
    {
      result: "r1",
      test: "Glucose",
      text: "This test measures sugar. Your value is within the lab's range.",
    },
    {
      result: "r2",
      test: "Creatinine",
      text: "This test measures a waste product. Your value is above the range.",
    },
  ],
  failures: [],
  warnings: [],
  blocked: false,
  rejected: false,
  content_hash: "h",
  limit_notice: null,
}

function report(changes: Partial<DraftView> = {}): LabReportDetail {
  return {
    id: "lr1",
    name: "Basic metabolic panel",
    patient_name: "Hana Quinto (made up)",
    results: [
      {
        result: "r1",
        test: "Glucose",
        value: "90",
        unit: "mg/dL",
        range: "70 to 99",
        flag: "normal",
        bar: null,
      },
      {
        result: "r2",
        test: "Creatinine",
        value: "1.26",
        unit: "mg/dL",
        range: "0.5 to 1.1",
        flag: "high",
        bar: null,
      },
    ],
    draft: { ...draft, ...changes },
    new_drafts_left: 2,
    approved_at: null,
  }
}

/** The review page for `detail`, as the physician, with the API stubbed. */
function show(detail: LabReportDetail, more: Record<string, unknown> = {}) {
  const answers: Record<string, unknown> = {
    "/api/me": physician,
    "/api/lab-reports/lr1": detail,
    "/api/lab-reports/lr1/timeline": [],
    ...more,
  }
  vi.stubGlobal(
    "fetch",
    vi.fn(async (path: string) =>
      path in answers
        ? new Response(JSON.stringify(answers[path]), { status: 200 })
        : new Response(JSON.stringify({ message: "Not found.", problems: [] }), { status: 404 })
    )
  )
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  render(
    <QueryClientProvider client={client}>
      <MemoryRouter initialEntries={["/reports/lr1"]}>
        <Routes>
          <Route path="/reports/:id" element={<ReportPage />} />
        </Routes>
      </MemoryRouter>
    </QueryClientProvider>
  )
}

afterEach(() => vi.unstubAllGlobals())

describe("ReportPage", () => {
  it("says a model's draft passed every check, and what was checked", async () => {
    show(report())
    expect(await screen.findByText("Passed every check")).toBeVisible()
    expect(screen.getByText(/no numbers in the words/)).toBeVisible()
  })

  it("marks a blocked draft's failing result and says what can be done", async () => {
    show(
      report({
        blocked: true,
        failures: ["Creatinine: the text puts the value on another side of the lab's range"],
      })
    )
    await screen.findByText("This draft failed a check, so it can't be approved")
    expect(
      screen.getByText("Edit it, write it by hand, or ask for a new draft.")
    ).toBeInTheDocument()
    // Once in the table and once in the phone's list, on Creatinine's row only.
    const marks = screen.getAllByText("Failed a check")
    expect(marks).toHaveLength(2)
    for (const mark of marks) expect(mark.closest("tr, li")).toHaveTextContent("Creatinine")
    expect(screen.queryByText("Passed every check")).toBeNull()
  })

  it("says beside the approve button what approving sends", async () => {
    show(report())
    expect(await screen.findByRole("button", { name: "Approve this text" })).toBeVisible()
    expect(
      screen.getByText("Approving sends the patient a notice with a link to this exact text.")
    ).toBeVisible()
  })

  it("says once approved where the notice is, and offers the next report to review", async () => {
    const at = "2026-11-28T16:36:00Z"
    show(
      { ...report(), approved_at: at },
      {
        "/api/lab-reports/lr1/timeline": [
          {
            at,
            actor: "dr.example@example.test",
            action: "lab_report.approved",
            lab_report: "lr1",
            details: {},
          },
          {
            at,
            actor: "system",
            action: "lab_report.notice_queued",
            lab_report: "lr1",
            details: {},
          },
        ],
        "/api/lab-reports": [
          {
            id: "lr1",
            name: "Basic metabolic panel",
            patient_name: "Hana Quinto (made up)",
            status: "queued",
            imported_at: at,
            approved_at: at,
          },
          {
            id: "lr2",
            name: "Lipid panel",
            patient_name: "Iris Dizon (made up)",
            status: "waiting",
            imported_at: at,
            approved_at: null,
          },
        ],
      }
    )
    expect(
      await screen.findByText(/A notice with a link to it is on its way to the patient\./)
    ).toBeVisible()
    expect(
      await screen.findByRole("link", { name: "Next to review: Iris Dizon (made up), Lipid panel" })
    ).toHaveAttribute("href", "/reports/lr2")
    // The approval supersedes the checks' band; the timeline keeps the pass.
    expect(screen.queryByText("Passed every check")).toBeNull()
  })

  it("counts the results outside the lab's range under the patient's name", async () => {
    show(report())
    // The words span two elements, the count in bold.
    const count = await screen.findAllByText(
      (_, element) => element?.textContent === "2 results, 1 outside the lab's range"
    )
    expect(count[0]).toBeVisible()
  })

  it("goes back to the list it was opened from, even once approved", async () => {
    show({ ...report(), approved_at: "2026-11-28T16:36:00Z" })
    expect(await screen.findByRole("link", { name: "Lab reports" })).toHaveAttribute("href", "/")
  })

  it("doesn't claim checks for text the physician wrote", async () => {
    show(report({ source: "physician" }))
    await screen.findByText(/Written by the physician/)
    expect(screen.queryByText("Passed every check")).toBeNull()
  })
})
