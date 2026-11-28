// Each kind of lab panel keeps one tube-cap colour everywhere it's named, as
// on a phlebotomy tray. The name always comes with it, so the colour is a
// way to find a panel at a glance, never the only way to tell them apart.

export type Cap = "lavender" | "gold" | "blue" | "grey" | "green"

// In order: a combined screen names other panels too, so it's matched first.
const caps: [RegExp, Cap][] = [
  [/screen/i, "grey"],
  [/lipid/i, "gold"],
  [/a1c|thyroid/i, "lavender"],
  [/metabolic/i, "green"],
  [/hormone/i, "blue"],
]

/** The cap colour of the panel called `name`, or none for a kind of panel
 *  the clinic's lab hasn't been given one. */
export function panelCap(name: string): Cap | null {
  return caps.find(([pattern]) => pattern.test(name))?.[1] ?? null
}
