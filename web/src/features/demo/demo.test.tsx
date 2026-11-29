import { QueryClient, QueryClientProvider } from "@tanstack/react-query"
import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import type { ReactNode } from "react"
import { afterEach, describe, expect, it, vi } from "vitest"

import type { DemoInfo } from "@/api/generated/DemoInfo"

import { DemoBanner } from "./demo-banner"
import { LoginPage } from "@/features/login/login-page"

import { DemoLogin } from "./demo-login"

function wrap(children: ReactNode) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  return <QueryClientProvider client={client}>{children}</QueryClientProvider>
}

/** Answers each API path with a status and a JSON body. */
function answer(byPath: Record<string, [number, unknown]>) {
  vi.stubGlobal(
    "fetch",
    vi.fn(async (path: string) => {
      const [status, body] = byPath[path] ?? [404, { message: "Not found.", problems: [] }]
      return new Response(JSON.stringify(body), { status })
    })
  )
}

const info: DemoInfo = {
  people: [
    {
      person: "physician",
      role: "Physician",
      name: "Dr. Example",
      email: "dr.example@demo.example.test",
      does: "Reviews each draft.",
    },
    {
      person: "administrator",
      role: "Administrator",
      name: null,
      email: "admin@demo.example.test",
      does: "Fetches lab reports.",
    },
  ],
  password: "made-up-data",
}

afterEach(() => vi.unstubAllGlobals())

describe("DemoBanner", () => {
  it("is not there outside demo mode, where the API has no demo", async () => {
    answer({})
    const { container } = render(wrap(<DemoBanner />))
    await new Promise((resolve) => setTimeout(resolve, 20))
    expect(container).toBeEmptyDOMElement()
  })

  it("says the data is made up, and why a reset was refused", async () => {
    const waitMessage =
      "The demo was reset less than 10 minutes ago. The next reset is possible in 6 minutes."
    answer({
      "/api/demo": [200, info],
      "/api/demo/reset": [429, { message: waitMessage, problems: [] }],
    })
    render(wrap(<DemoBanner />))
    expect(await screen.findByText("Demo: made-up patients, made-up lab.")).toBeVisible()
    await userEvent.click(screen.getByRole("button", { name: "Reset demo" }))
    expect(await screen.findByRole("alert")).toHaveTextContent(waitMessage)
  })
})

describe("DemoLogin", () => {
  const fieldValues = () => [
    (screen.getByLabelText("Email") as HTMLInputElement).value,
    (screen.getByLabelText("Password") as HTMLInputElement).value,
  ]

  it("l2 lists each demo account with its role, email and the password, and fills the form with one", async () => {
    answer({})
    render(wrap(<DemoLogin info={info} fresh={false} />))
    expect(fieldValues()).toEqual(["", ""])
    const doctor = screen.getByRole("button", { name: "Use Dr. Example's account (physician)" })
    expect(doctor).toHaveTextContent("Physician")
    expect(doctor).toHaveTextContent("dr.example@demo.example.test")
    expect(doctor).toHaveTextContent("made-up-data")
    // A screen reader hears the email and the password as separate words.
    expect(doctor).toHaveAccessibleDescription("dr.example@demo.example.test Password made-up-data")
    expect(
      screen.getByRole("button", { name: "Use the administrator's account" })
    ).toHaveTextContent("admin@demo.example.test")
    expect(screen.getByText("Made-up clinic")).toBeVisible()

    await userEvent.click(screen.getByRole("button", { name: "Use the administrator's account" }))
    expect(fieldValues()).toEqual(["admin@demo.example.test", "made-up-data"])
    // Ready to log in, but not logged in: that is the visitor's own step.
    expect(screen.getByRole("button", { name: "Log in" })).toHaveFocus()
    expect(fetch).not.toHaveBeenCalled()
  })

  it("l2 logs in with the pair in the form", async () => {
    answer({ "/api/demo/login": [200, {}] })
    vi.stubGlobal("location", { ...location, assign: vi.fn() })
    render(wrap(<DemoLogin info={info} fresh={false} />))
    await userEvent.click(
      screen.getByRole("button", { name: "Use Dr. Example's account (physician)" })
    )
    await userEvent.click(screen.getByRole("button", { name: "Log in" }))
    await vi.waitFor(() => expect(location.assign).toHaveBeenCalledWith("/"))
    const [path, init] = vi.mocked(fetch).mock.calls[0] as [string, RequestInit]
    expect(path).toBe("/api/demo/login")
    expect(JSON.parse(init.body as string)).toEqual({
      email: "dr.example@demo.example.test",
      password: "made-up-data",
    })
  })

  it("l9 says when the email and password don't match a demo account", async () => {
    const refused = "That email and password don't match a demo account."
    answer({ "/api/demo/login": [401, { message: refused, problems: [] }] })
    render(wrap(<DemoLogin info={info} fresh={false} />))
    await userEvent.type(screen.getByLabelText("Email"), "dr.example@demo.example.test")
    await userEvent.type(screen.getByLabelText("Password"), "guess")
    await userEvent.click(screen.getByRole("button", { name: "Log in" }))
    expect(await screen.findByRole("alert")).toHaveTextContent(refused)
  })

  it("asks for both fields before asking the API", async () => {
    answer({})
    render(wrap(<DemoLogin info={info} fresh={false} />))
    await userEvent.click(screen.getByRole("button", { name: "Log in" }))
    expect(await screen.findByText("Enter the demo account's email.")).toBeVisible()
    expect(screen.getByText("Enter the password.")).toBeVisible()
    expect(fetch).not.toHaveBeenCalled()
  })

  it("says how to reach the patient's page", () => {
    answer({})
    render(wrap(<DemoLogin info={info} fresh={false} />))
    expect(screen.getByText(/Open the patient's page/)).toBeVisible()
  })
})

describe("LoginPage in demo mode", () => {
  it("leaves the demo banner to the pages after logging in", async () => {
    answer({ "/api/demo": [200, info] })
    render(wrap(<LoginPage />))
    expect(await screen.findByRole("heading", { name: "Log in" })).toBeVisible()
    expect(screen.queryByText("Demo: made-up patients, made-up lab.")).toBeNull()
    expect(screen.queryByRole("button", { name: "Reset demo" })).toBeNull()
  })
})
