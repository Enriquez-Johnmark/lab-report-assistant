import type { ReactNode } from "react"

import { Logo } from "@/components/logo"
import { DemoBanner } from "@/features/demo/demo-banner"

/** A centred white sheet on the ink frame, under the logo: the login pages. */
export function CenteredLayout({ children }: { children: ReactNode }) {
  return (
    <div className="flex min-h-svh flex-col bg-ink">
      <DemoBanner />
      <div className="flex flex-1 flex-col items-center justify-center gap-7 p-4 text-ink-foreground">
        <Logo className="text-lg" />
        <div className="w-full max-w-sm text-foreground">{children}</div>
      </div>
    </div>
  )
}
