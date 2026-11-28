import type { Cap } from "@/lib/panels"
import { panelCap } from "@/lib/panels"
import { cn } from "@/lib/utils"

const fill: Record<Cap, string> = {
  lavender: "fill-cap-lavender",
  gold: "fill-cap-gold",
  blue: "fill-cap-blue",
  grey: "fill-cap-grey",
  green: "fill-cap-green",
}

/** A lab panel's name beside a small tube in its cap colour. A panel with
 *  no cap colour gets an empty cap, so names still line up. */
export function PanelName({ name, className }: { name: string; className?: string }) {
  const cap = panelCap(name)
  return (
    <span className={cn("inline-flex items-center gap-2", className)}>
      <svg viewBox="0 0 12 16" aria-hidden="true" className="h-4 w-3 shrink-0">
        <rect
          x="1"
          y="0.5"
          width="10"
          height="5"
          rx="1.5"
          className={cap ? fill[cap] : "fill-none stroke-muted-foreground"}
        />
        <path
          d="M2.5 6.5h7v6a3.5 3.5 0 0 1-7 0z"
          className="fill-none stroke-muted-foreground"
          strokeWidth="1"
        />
      </svg>
      <span className="min-w-0">{name}</span>
    </span>
  )
}
