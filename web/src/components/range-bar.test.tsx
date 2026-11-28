import { render } from "@testing-library/react"
import { describe, expect, it } from "vitest"

import { RangeBar } from "./range-bar"

describe("RangeBar", () => {
  it("draws the lab's range and the value where the API placed them", () => {
    const { container } = render(
      <RangeBar bar={{ band_start: 25, band_end: 75, mark: 94 }} outside />
    )
    const [, band, mark] = container.querySelectorAll("[data-slot=range-bar] span span")
    expect(band).toHaveStyle({ left: "25%", width: "50%" })
    expect(mark).toHaveStyle({ left: "94%" })
    expect(mark).toHaveAttribute("data-outside", "true")
  })

  it("is hidden from screen readers, since the words beside it say the same", () => {
    const { container } = render(
      <RangeBar bar={{ band_start: 0, band_end: 100, mark: 50 }} outside={false} />
    )
    expect(container.firstChild).toHaveAttribute("aria-hidden", "true")
  })
})
