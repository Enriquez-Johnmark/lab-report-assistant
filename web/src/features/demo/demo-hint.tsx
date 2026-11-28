import { InfoIcon } from "lucide-react"

import { useDemo } from "@/features/demo/queries"

/** In demo mode, above the physician's queue: where to start, and where the
 *  human decision is. A visitor has five minutes, and no one to ask.
 *  Nothing outside demo mode. */
export function DemoHint() {
  const demo = useDemo()
  if (!demo.data) return null
  return (
    <p className="flex items-start gap-2.5 rounded-md bg-muted px-4 py-3 text-sm">
      <InfoIcon aria-hidden className="mt-0.5 size-4 shrink-0 text-muted-foreground" />
      <span>
        Open a report that's ready to review to see Claude's draft beside the lab's own values.{" "}
        <span className="font-semibold">Nothing reaches the patient until you approve it.</span>
      </span>
    </p>
  )
}
