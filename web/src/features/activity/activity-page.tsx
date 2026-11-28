import { useQuery } from "@tanstack/react-query"
import { Link, useSearchParams } from "react-router"

import { api } from "@/api/client"
import type { AuditView } from "@/api/generated/AuditView"
import { activityKeys } from "@/app/query-keys"
import { PageHeader } from "@/components/page-header"
import { QueryError } from "@/components/query-error"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select"
import { Skeleton } from "@/components/ui/skeleton"
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table"
import { formatDateTime } from "@/lib/dates"
import { actionChoices, actionLabel } from "@/lib/labels"
import { useReports } from "@/features/reports/queries"

/** E3: the clinic's audit log, newest first, for the administrator; the
 *  filters live in the address so a filtered view can be shared. */
export function ActivityPage() {
  const [params, setParams] = useSearchParams()
  const actor = params.get("actor") ?? ""
  const action = params.get("action") ?? ""
  const activity = useQuery({
    queryKey: activityKeys.list(actor, action),
    queryFn: () =>
      api<AuditView[]>("GET", `/api/activity?${new URLSearchParams({ actor, action }).toString()}`),
  })
  // Each entry names its report by patient and test, from the clinic's list.
  const reports = useReports()
  const reportName = (id: string) => {
    const report = reports.data?.find((r) => r.id === id)
    return report ? `${report.patient_name} · ${report.name}` : "Open the report"
  }
  // Each person's name filters the log to their steps.
  const who = (actor: string) => {
    const next = new URLSearchParams(params)
    next.set("actor", actor)
    return (
      <Link
        to={{ search: `?${next.toString()}` }}
        aria-label={`Show only ${actor}'s steps`}
        className="underline decoration-input underline-offset-4 hover:decoration-foreground"
      >
        {actor}
      </Link>
    )
  }
  const what = (entry: AuditView) =>
    entry.lab_report ? (
      <Link
        to={`/reports/${entry.lab_report}`}
        className="underline decoration-input underline-offset-4 hover:decoration-foreground"
      >
        {reportName(entry.lab_report)}
      </Link>
    ) : (
      <span className="text-muted-foreground">{fetchSummary(entry.details)}</span>
    )
  const setFilter = (name: string, value: string) =>
    setParams((old) => {
      const next = new URLSearchParams(old)
      if (value) next.set(name, value)
      else next.delete(name)
      return next
    })

  return (
    <>
      <PageHeader
        title="Activity"
        description="Every step on every lab report, and every fetch from the FHIR server: who did it and when."
      />
      <div className="flex flex-wrap gap-3">
        <div className="flex flex-col gap-1.5">
          <label htmlFor="actor" className="text-sm font-medium">
            Person
          </label>
          <Input
            id="actor"
            type="email"
            spellCheck={false}
            placeholder="dr.example@example.test…"
            key={actor}
            defaultValue={actor}
            className="w-full sm:w-80"
            onBlur={(event) => setFilter("actor", event.target.value.trim())}
            onKeyDown={(event) => {
              if (event.key === "Enter") setFilter("actor", event.currentTarget.value.trim())
            }}
          />
        </div>
        <div className="flex flex-col gap-1.5">
          <label htmlFor="action" className="text-sm font-medium">
            Step
          </label>
          <NativeSelect
            id="action"
            value={action}
            onChange={(event) => setFilter("action", event.target.value)}
          >
            <NativeSelectOption value="">Every step</NativeSelectOption>
            {actionChoices.map(([code, label]) => (
              <NativeSelectOption key={code} value={code}>
                {label}
              </NativeSelectOption>
            ))}
          </NativeSelect>
        </div>
        {actor || action ? (
          <Button
            variant="ghost"
            className="self-end"
            render={<Link to="/activity" />}
            nativeButton={false}
          >
            Clear the filters
          </Button>
        ) : null}
      </div>
      {activity.isPending ? (
        <Skeleton className="h-64 w-full" />
      ) : activity.isError ? (
        <QueryError error={activity.error} />
      ) : activity.data.length === 0 ? (
        <p className="text-sm text-muted-foreground">
          {actor || action ? "Nothing matches these filters." : "Nothing has happened yet."}
        </p>
      ) : (
        <div className="overflow-hidden rounded-lg border bg-card">
          <div className="hidden md:block">
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>When</TableHead>
                  <TableHead>Step</TableHead>
                  <TableHead>Who</TableHead>
                  <TableHead>Lab report</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {activity.data.map((entry, index) => (
                  <TableRow key={`${entry.at}-${index}`}>
                    <TableCell className="text-muted-foreground tabular-nums">
                      {formatDateTime(entry.at)}
                    </TableCell>
                    <TableCell>{actionLabel(entry.action)}</TableCell>
                    <TableCell>{who(entry.actor)}</TableCell>
                    <TableCell className="min-w-64 whitespace-normal">{what(entry)}</TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </div>
          {/* On a phone, one block per entry, so who and which report stay on
              screen rather than off to the right of a table. */}
          <ol className="flex flex-col divide-y text-sm md:hidden">
            {activity.data.map((entry, index) => (
              <li key={`${entry.at}-${index}`} className="flex flex-col gap-1 px-4 py-3">
                <span className="flex flex-wrap items-baseline justify-between gap-x-3">
                  <span className="font-semibold">{actionLabel(entry.action)}</span>
                  <span className="text-xs text-muted-foreground tabular-nums">
                    {formatDateTime(entry.at)}
                  </span>
                </span>
                <span className="min-w-0 break-words">{what(entry)}</span>
                <span className="min-w-0 break-words text-muted-foreground">
                  by {who(entry.actor)}
                </span>
              </li>
            ))}
          </ol>
        </div>
      )}
    </>
  )
}

/** What a fetch from the FHIR server did, from its audit entry (I5). */
function fetchSummary(details: Record<string, unknown>) {
  if (typeof details.reason === "string") return details.reason
  const count = (key: string) => (typeof details[key] === "number" ? details[key] : 0)
  const refused =
    typeof details.refused_count === "number"
      ? details.refused_count
      : Array.isArray(details.refused)
        ? details.refused.length
        : 0
  return `${count("imported")} imported, ${count("skipped")} already here, ${refused} refused`
}
