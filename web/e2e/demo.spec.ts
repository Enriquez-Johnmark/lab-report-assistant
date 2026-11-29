import { expect, test, type Page } from "@playwright/test"

// The public demo (M12), against a server in demo mode (DEMO_MODE=1) with
// no cooldown between resets (DEMO_RESET_COOLDOWN_MINUTES=0); CI starts it
// beside the usual one.
test.describe.configure({ mode: "serial" })

/** Fills the login form from a demo account's card, then logs in. */
async function logInWith(page: Page, account: string) {
  await page.getByRole("button", { name: account }).click()
  await expect(page.getByLabel("Password")).not.toHaveValue("")
  await page.getByRole("button", { name: "Log in" }).click()
  await expect(page.getByRole("heading", { name: "Lab reports" })).toBeVisible()
}

test("a wrong email and password is refused, saying so", async ({ page }) => {
  await page.goto("/login")
  await page.getByLabel("Email").fill("dr.example@demo.example.test")
  await page.getByLabel("Password").fill("not-the-password")
  await page.getByRole("button", { name: "Log in" }).click()
  await expect(page.getByRole("alert")).toHaveText(
    "That email and password don't match a demo account."
  )
})

test("a visitor logs in as the physician, approves a draft, opens the patient's page and resets the demo", async ({
  page,
}) => {
  await page.goto("/login")
  // The login page leaves the banner to the pages after it.
  await expect(page.getByRole("heading", { name: "Log in" })).toBeVisible()
  await expect(page.getByText("Demo: made-up patients, made-up lab.")).toHaveCount(0)
  await logInWith(page, "Use Dr. Example's account (physician)")
  await expect(page.getByText("Demo: made-up patients, made-up lab.")).toBeVisible()
  // The demo drafts its reports in the background.
  await expect(page.getByText("Ready to review").first()).toBeVisible({ timeout: 60_000 })
  await page
    .getByRole("row")
    .filter({ hasText: "Ready to review" })
    .first()
    .getByRole("link")
    .click()
  // The report's page, not the list's, before reading the patient's name.
  await expect(page.getByRole("button", { name: "Approve this text" })).toBeVisible()
  const patient = (await page.getByRole("heading", { level: 1 }).textContent()) ?? ""
  await page.getByRole("button", { name: "Approve this text" }).click()
  await expect(page.getByText("This exact text was approved")).toBeVisible()

  // The patient's page, otherwise reached only from the emailed notice.
  await page.getByRole("link", { name: "Open the patient's page (demo only)" }).click()
  await page.getByRole("button", { name: "Show my report" }).click()
  await expect(page.getByRole("heading", { name: "Your lab report" })).toBeVisible()
  await expect(page.getByText(patient)).toBeVisible()
  await page.getByRole("link", { name: "Back to the demo" }).click()

  await page.getByRole("link", { name: "Sent" }).click()
  await expect(page.getByRole("row").filter({ hasText: patient })).toContainText("Opened")
  await page.getByRole("button", { name: "Reset demo" }).click()
  await expect(page.getByText("A fresh demo is ready")).toBeVisible()
  await logInWith(page, "Use Dr. Example's account (physician)")
  await page.getByRole("link", { name: "Sent" }).click()
  await expect(page.getByText("Nothing sent yet")).toBeVisible()
})

test("a visitor logs in as the administrator and reads the activity log", async ({ page }) => {
  await page.goto("/login")
  await logInWith(page, "Use the administrator's account")
  await page.getByRole("link", { name: "Activity" }).click()
  await expect(page.getByRole("cell", { name: "Imported", exact: true }).first()).toBeVisible()
})
