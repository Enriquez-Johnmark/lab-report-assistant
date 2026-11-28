import { cn } from "@/lib/utils"

/** The app's name beside its mark: three specimen tubes in a tray, capped
 *  in the panel colours. The words take the colour of what's around them. */
export function Logo({ className }: { className?: string }) {
  return (
    <span className={cn("flex items-center gap-2.5 font-bold tracking-tight", className)}>
      <svg viewBox="0 0 24 24" aria-hidden="true" className="size-6 shrink-0">
        <rect x="3" y="2" width="5" height="4" rx="1.5" className="fill-cap-lavender" />
        <rect x="9.5" y="2" width="5" height="4" rx="1.5" className="fill-cap-gold" />
        <rect x="16" y="2" width="5" height="4" rx="1.5" className="fill-cap-green" />
        <path
          d="M4 7h3v12.5a1.5 1.5 0 0 1-3 0zM10.5 7h3v12.5a1.5 1.5 0 0 1-3 0zM17 7h3v12.5a1.5 1.5 0 0 1-3 0z"
          className="fill-current opacity-90"
        />
      </svg>
      Lab Report Assistant
    </span>
  )
}
