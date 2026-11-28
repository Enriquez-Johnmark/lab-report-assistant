import { describe, expect, it } from "vitest"

import { panelCap } from "./panels"

describe("panelCap", () => {
  it("gives each of the demo lab's panels its own cap", () => {
    const names = [
      "Hormone and metabolic screen",
      "Basic metabolic panel",
      "Lipid panel",
      "Hemoglobin A1c and thyroid",
      "Hormone panel",
    ]
    const caps = names.map(panelCap)
    expect(caps).toEqual(["grey", "green", "gold", "lavender", "blue"])
    expect(new Set(caps).size).toBe(names.length)
  })

  it("gives no cap to a panel it doesn't know", () => {
    expect(panelCap("Urinalysis")).toBeNull()
  })
})
