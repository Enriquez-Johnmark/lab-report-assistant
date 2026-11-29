import type { ReactNode } from "react"

import { Logo } from "@/components/logo"
import { cn } from "@/lib/utils"

/** A centred white sheet on the ink frame, under the logo: the login pages.
 *  The demo banner stays off them; it belongs to the pages after logging
 *  in. A `wide` sheet holds the demo's form and its accounts. */
export function CenteredLayout({
  children,
  width = "narrow",
}: {
  children: ReactNode
  width?: "narrow" | "wide"
}) {
  return (
    <div className="flex min-h-svh flex-col items-center justify-center gap-7 bg-ink px-4 py-10 text-ink-foreground">
      <Logo className="text-lg" />
      <main
        className={cn("w-full text-foreground", width === "wide" ? "max-w-[27rem]" : "max-w-sm")}
      >
        {children}
      </main>
    </div>
  )
}
