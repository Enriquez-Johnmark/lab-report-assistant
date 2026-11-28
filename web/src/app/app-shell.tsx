import { useMutation } from "@tanstack/react-query"
import { Navigate, NavLink, Outlet, useLocation } from "react-router"

import { api, ApiError } from "@/api/client"
import { useMe } from "@/app/queries"
import { Logo } from "@/components/logo"
import { Button } from "@/components/ui/button"
import { Skeleton } from "@/components/ui/skeleton"
import { cn } from "@/lib/utils"
import { DemoBanner } from "@/features/demo/demo-banner"

type NavItem = { to: string; label: string }

const reports: NavItem = { to: "/", label: "Lab reports" }
const sent: NavItem = { to: "/sent", label: "Sent" }
const activity: NavItem = { to: "/activity", label: "Activity" }

/** The logged-in frame: an ink band across the top (the product, then the
 *  clinic and who is logged in), with the places beneath it, and the page
 *  below on a white sheet. */
export function AppShell() {
  const me = useMe()
  // Only an ended session means logging in again; anything else (a deploy, a
  // dropped connection) is retried while the person stays where they are.
  if (me.error instanceof ApiError && me.error.isNotLoggedIn)
    return <Navigate to="/login" replace />
  const items = me.data?.role === "administrator" ? [reports, sent, activity] : [reports, sent]
  return (
    <div className="flex min-h-svh flex-col">
      <DemoBanner />
      <header className="bg-ink text-ink-foreground">
        <div className="mx-auto flex w-full max-w-6xl flex-wrap items-center justify-between gap-x-6 gap-y-3 px-4 pt-4 md:px-8">
          <Logo />
          <Account
            clinicName={me.data?.clinic_name}
            who={me.data ? (me.data.name ?? me.data.email) : undefined}
          />
        </div>
        <nav aria-label="Places" className="mx-auto w-full max-w-6xl px-4 md:px-8">
          <ul className="flex gap-7 overflow-x-auto pt-2">
            {items.map((item) => (
              <NavItemLink key={item.to} item={item} />
            ))}
          </ul>
        </nav>
      </header>
      <main className="mx-auto flex w-full max-w-6xl flex-1 flex-col gap-6 px-4 py-6 md:px-8 md:py-9">
        <Outlet />
      </main>
    </div>
  )
}

function NavItemLink({ item }: { item: NavItem }) {
  const { pathname, state } = useLocation()
  // A report belongs to the list it was opened from: Sent, or the queue.
  const onReport = pathname.startsWith("/reports")
  const fromSent = (state as { from?: string } | null)?.from === "sent"
  const isActive =
    item.to === "/"
      ? pathname === "/" || (onReport && !fromSent)
      : pathname.startsWith(item.to) || (item.to === "/sent" && onReport && fromSent)
  return (
    <li>
      <NavLink
        to={item.to}
        aria-current={isActive ? "page" : undefined}
        className={cn(
          "block border-b-[3px] py-2.5 text-sm whitespace-nowrap transition-colors duration-150 outline-none focus-visible:rounded-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink-foreground",
          isActive
            ? "border-ink-foreground font-semibold text-ink-foreground"
            : "border-transparent text-ink-muted hover:border-ink-line hover:text-ink-foreground"
        )}
      >
        {item.label}
      </NavLink>
    </li>
  )
}

function Account({ clinicName, who }: { clinicName?: string; who?: string }) {
  const logOut = useMutation({
    mutationFn: () => api("POST", "/api/logout"),
    onSettled: () => location.assign("/login"),
  })
  return (
    <div className="flex items-center gap-4">
      <div className="flex flex-col text-sm leading-tight sm:items-end">
        {clinicName ? (
          <span className="font-semibold">{clinicName}</span>
        ) : (
          <Skeleton className="h-4 w-32 bg-ink-line" />
        )}
        {who ? <span className="text-xs text-ink-muted">{who}</span> : null}
      </div>
      <Button variant="frame" size="sm" onClick={() => logOut.mutate()} disabled={logOut.isPending}>
        Log out
      </Button>
    </div>
  )
}
