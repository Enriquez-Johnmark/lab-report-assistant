import { QueryClient, QueryClientProvider } from "@tanstack/react-query"
import { render, screen } from "@testing-library/react"
import { MemoryRouter } from "react-router"
import { afterEach, describe, expect, it, vi } from "vitest"

import type { AuditView } from "@/api/generated/AuditView"

import { ActivityPage } from "./activity-page"

const entries: AuditView[] = [
  {
    at: "2026-11-28T16:36:00Z",
    actor: "dr.example@example.test",
    action: "lab_report.approved",
    lab_report: "lr1",
    details: {},
  },
]

function show() {
  vi.stubGlobal(
    "fetch",
    vi.fn(async (path: string) => {
      const body = path.startsWith("/api/activity")
        ? entries
        : path === "/api/lab-reports"
          ? [
              {
                id: "lr1",
                name: "Lipid panel",
                patient_name: "Iris Dizon (made up)",
                status: "queued",
                imported_at: "2026-11-28T16:35:00Z",
                approved_at: "2026-11-28T16:36:00Z",
              },
            ]
          : null
      return new Response(JSON.stringify(body ?? { message: "Not found.", problems: [] }), {
        status: body ? 200 : 404,
      })
    })
  )
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  render(
    <QueryClientProvider client={client}>
      <MemoryRouter initialEntries={["/activity"]}>
        <ActivityPage />
      </MemoryRouter>
    </QueryClientProvider>
  )
}

afterEach(() => vi.unstubAllGlobals())

describe("ActivityPage", () => {
  it("filters by a person from any of their entries, on a phone as on a wide screen", async () => {
    show()
    const links = await screen.findAllByRole("link", {
      name: "Show only dr.example@example.test's steps",
    })
    // The table's row and the phone's block.
    expect(links).toHaveLength(2)
    for (const link of links)
      expect(link).toHaveAttribute("href", "/activity?actor=dr.example%40example.test")
  })
})
