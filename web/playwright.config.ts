import { defineConfig, devices } from "@playwright/test"

// Browser tests of the review journey, against a running Lab Report Assistant
// (the Rust server with the built app, Postgres and Mailpit) with one clinic,
// its administrator and a physician. CI sets them up; locally see e2e/README.md.
export default defineConfig({
  testDir: "e2e",
  fullyParallel: false,
  workers: 1,
  retries: 0,
  timeout: 90_000,
  reporter: process.env.CI ? "github" : "list",
  use: {
    baseURL: process.env.E2E_BASE_URL ?? "http://127.0.0.1:3000",
    trace: "retain-on-failure",
  },
  projects: [
    {
      name: "desktop",
      testIgnore: /demo\.spec\.ts/,
      use: {
        ...devices["Desktop Chrome"],
        launchOptions: { executablePath: process.env.CHROMIUM_PATH },
      },
    },
    {
      // The public demo (M12), against a second server in demo mode.
      name: "demo",
      testMatch: /demo\.spec\.ts/,
      use: {
        ...devices["Desktop Chrome"],
        baseURL: process.env.E2E_DEMO_BASE_URL ?? "http://127.0.0.1:3001",
        launchOptions: { executablePath: process.env.CHROMIUM_PATH },
      },
    },
  ],
})
