import type { ReactNode } from "react"

import { Logo } from "@/components/logo"

/** A centred white sheet on the ink frame, under the logo: the login pages. */
export function CenteredLayout({ children }: { children: ReactNode }) {
  return (
    <div className="flex min-h-svh flex-col items-center justify-center gap-7 bg-ink p-4 text-ink-foreground">
      <Logo className="text-lg" />
      <div className="w-full max-w-sm text-foreground">{children}</div>
    </div>
  )
}
