import { QueryClient, QueryClientProvider } from "@tanstack/react-query"
import { render, screen } from "@testing-library/react"
import { MemoryRouter } from "react-router"
import { afterEach, describe, expect, it, vi } from "vitest"

import type { DemoInfo } from "@/api/generated/DemoInfo"
import type { LabReportRow } from "@/api/generated/LabReportRow"
import type { Me } from "@/api/generated/Me"

import { ReportsPage } from "./reports-page"

const physician: Me = {
  clinic_name: "Example Women's Health",
  email: "dr.example@example.test",
  role: "physician",
  name: "Dr. Example",
  fhir_server: null,
}

const rows: LabReportRow[] = [
  {
    id: "lr1",
    name: "Lipid panel",
    patient_name: "Iris Dizon (made up)",
    status: "waiting",
    imported_at: "2026-11-28T16:35:00Z",
    approved_at: null,
  },
]

const demo: DemoInfo = { people: [], password: "made-up-data" }

/** The queue as the physician, with the API stubbed; `answers` adds to it. */
function show(answers: Record<string, unknown>) {
  const all: Record<string, unknown> = {
    "/api/me": physician,
    "/api/lab-reports": rows,
    ...answers,
  }
  vi.stubGlobal(
    "fetch",
    vi.fn(async (path: string) =>
      path in all
        ? new Response(JSON.stringify(all[path]), { status: 200 })
        : new Response(JSON.stringify({ message: "Not found.", problems: [] }), { status: 404 })
    )
  )
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  render(
    <QueryClientProvider client={client}>
      <MemoryRouter initialEntries={["/"]}>
        <ReportsPage />
      </MemoryRouter>
    </QueryClientProvider>
  )
}

afterEach(() => vi.unstubAllGlobals())

describe("ReportsPage", () => {
  it("tells a demo's physician where to start and where the decision is", async () => {
    show({ "/api/demo": demo })
    expect(await screen.findByText(/Open a report that's ready to review/)).toBeVisible()
    expect(screen.getByText(/Nothing reaches the patient until you approve it/)).toBeVisible()
  })

  it("leaves loading the made-up data out of the demo, where the reports come from its FHIR server", async () => {
    const administrator = {
      ...physician,
      role: "administrator",
      name: null,
      fhir_server: "http://localhost:8090/fhir",
    }
    show({ "/api/demo": demo, "/api/me": administrator })
    expect(await screen.findByRole("button", { name: "Fetch new lab reports" })).toBeVisible()
    await screen.findByRole("link", { name: "Iris Dizon (made up)" })
    expect(screen.queryByRole("button", { name: "Load the demo data" })).toBeNull()
  })

  it("offers loading the made-up data outside demo mode", async () => {
    const administrator = { ...physician, role: "administrator", name: null }
    show({ "/api/me": administrator })
    expect(await screen.findByRole("button", { name: "Load the demo data" })).toBeVisible()
  })

  it("says nothing of the sort outside demo mode", async () => {
    show({})
    await screen.findByRole("link", { name: "Iris Dizon (made up)" })
    expect(screen.queryByText(/Open a report that's ready to review/)).toBeNull()
  })
})
