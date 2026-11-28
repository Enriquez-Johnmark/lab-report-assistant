import { expect, test } from "@playwright/test"

// The public demo (M12), against a server in demo mode (DEMO_MODE=1) with
// no cooldown between resets (DEMO_RESET_COOLDOWN_MINUTES=0); CI starts it
// beside the usual one.
test.describe.configure({ mode: "serial" })

test("a visitor enters as the physician, approves a draft, opens the patient's page and resets the demo", async ({
  page,
}) => {
  await page.goto("/login")
  await expect(page.getByText("Demo: made-up patients, made-up lab.")).toBeVisible()
  await page.getByRole("button", { name: "Enter as Dr. Example" }).click()
  await expect(page.getByRole("heading", { name: "Lab reports" })).toBeVisible()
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
  await page.getByRole("button", { name: "Enter as Dr. Example" }).click()
  await page.getByRole("link", { name: "Sent" }).click()
  await expect(page.getByText("Nothing sent yet")).toBeVisible()
})

test("a visitor enters as the administrator and reads the activity log", async ({ page }) => {
  await page.goto("/login")
  await page.getByRole("button", { name: "Enter as the administrator" }).click()
  await expect(page.getByRole("heading", { name: "Lab reports" })).toBeVisible()
  await page.getByRole("link", { name: "Activity" }).click()
  await expect(page.getByRole("cell", { name: "Imported", exact: true }).first()).toBeVisible()
})
