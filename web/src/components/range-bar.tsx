import type { RangeBar as Bar } from "@/api/generated/RangeBar"
import { cn } from "@/lib/utils"

/** Where a value sits against the lab's range: the range as a band on a
 *  track, the value as a mark, amber when the lab flags it outside. The
 *  value, the range and the flag are always shown in words beside it, so
 *  the bar is hidden from screen readers. The API places it; this draws. */
export function RangeBar({
  bar,
  outside,
  className,
}: {
  bar: Bar
  outside: boolean
  className?: string
}) {
  return (
    <span aria-hidden="true" data-slot="range-bar" className={cn("block px-1.5", className)}>
      <span className="relative block h-4">
        <span className="absolute inset-x-0 top-1/2 h-1.5 -translate-y-1/2 rounded-full bg-range-track" />
        <span
          className="absolute top-1/2 h-1.5 -translate-y-1/2 rounded-full bg-range-band"
          style={{ left: `${bar.band_start}%`, width: `${bar.band_end - bar.band_start}%` }}
        />
        <span
          data-outside={outside || undefined}
          className={cn(
            "absolute top-1/2 size-3.5 -translate-x-1/2 -translate-y-1/2 rounded-full border-2",
            outside ? "border-warning-foreground bg-warning" : "border-ink bg-background"
          )}
          style={{ left: `${bar.mark}%` }}
        />
      </span>
    </span>
  )
}
