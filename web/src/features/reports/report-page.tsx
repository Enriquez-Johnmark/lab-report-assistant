import {
  ArrowRightIcon,
  ChevronLeftIcon,
  CircleAlertIcon,
  CircleCheckIcon,
  InfoIcon,
  ShieldCheckIcon,
  TriangleAlertIcon,
} from "lucide-react"
import { useState } from "react"
import { Link, useLocation, useParams } from "react-router"

import type { LabReportDetail } from "@/api/generated/LabReportDetail"
import type { ResultRow } from "@/api/generated/ResultRow"
import { useMe } from "@/app/queries"
import { PageHeader } from "@/components/page-header"
import { PanelName } from "@/components/panel-cap"
import { RangeBar } from "@/components/range-bar"
import { QueryError } from "@/components/query-error"
import { SaveError } from "@/components/save-error"
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Section } from "@/components/section"
import { Skeleton } from "@/components/ui/skeleton"
import { Spinner } from "@/components/ui/spinner"
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table"
import { Textarea } from "@/components/ui/textarea"
import { formatDateTime } from "@/lib/dates"
import { cn } from "@/lib/utils"
import { actionLabel, flagLabel, sourceLabel } from "@/lib/labels"
import { PatientPageLink } from "@/features/demo/patient-page-link"
import { FhirSourceCard } from "@/features/reports/fhir-source"
import { RejectDialog } from "@/features/reports/reject-dialog"
import {
  useApprove,
  useReport,
  useReports,
  useSaveText,
  useTimeline,
} from "@/features/reports/queries"

/** One lab report: the lab's results beside the draft's explanations, the
 *  checks the draft failed, and the physician's actions. Every rule (who may
 *  approve, what blocks a draft) is the API's; this page only asks. */
export function ReportPage() {
  const { id = "" } = useParams()
  // Back to the list it was opened from, as the places in the header show.
  const fromSent = (useLocation().state as { from?: string } | null)?.from === "sent"
  const report = useReport(id)
  const me = useMe()
  const [mode, setMode] = useState<"read" | "edit" | "write">("read")

  if (report.isPending) return <Skeleton className="h-96 w-full" />
  if (report.isError) return <QueryError error={report.error} />
  const data = report.data
  const isPhysician = me.data?.role === "physician"

  return (
    <>
      <Link
        to={fromSent ? "/sent" : "/"}
        className="-mb-3 inline-flex w-fit items-center gap-1 text-sm text-muted-foreground underline-offset-4 hover:text-foreground hover:underline"
      >
        <ChevronLeftIcon aria-hidden className="size-4" />
        {fromSent ? "Sent" : "Lab reports"}
      </Link>
      <PageHeader
        title={data.patient_name}
        description={
          <span className="flex flex-wrap items-center gap-x-5 gap-y-1">
            <PanelName name={data.name} />
            <ResultCount results={data.results} />
          </span>
        }
      />
      {/* The report sheet: the draft's state, the lab's values beside the
          explanations, and what the physician can do with them. */}
      <section aria-label="Report" className="overflow-hidden rounded-lg border bg-card">
        <DraftStatus report={data} isPhysician={isPhysician} />
        {mode === "read" ? (
          <ResultsTable report={data} />
        ) : (
          <TextEditor
            key={`${data.draft?.id ?? "none"}-${mode}`}
            report={data}
            byHand={mode === "write"}
            onDone={() => setMode("read")}
          />
        )}
        {isPhysician && mode === "read" ? <Actions report={data} onEdit={setMode} /> : null}
        {!isPhysician && me.data ? (
          <p className="border-t bg-muted/50 px-4 py-3 text-sm text-muted-foreground">
            Only a physician can approve or change this report.
          </p>
        ) : null}
      </section>
      <FhirSourceCard id={id} />
      <Timeline id={id} />
    </>
  )
}

/** How many results there are, and how many the lab flags outside its
 *  range, so the physician knows what to look for before reading. */
function ResultCount({ results }: { results: ResultRow[] }) {
  const outside = results.filter((row) => row.flag !== "normal").length
  const total = `${results.length} ${results.length === 1 ? "result" : "results"}`
  if (outside === 0) return <span>{total}, all within the lab's range</span>
  return (
    <span className="inline-flex items-center gap-2">
      <span aria-hidden className="size-2 shrink-0 rounded-full bg-warning" />
      <span>
        {total},{" "}
        <span className="font-semibold text-warning-foreground">
          {outside} outside the lab's range
        </span>
      </span>
    </span>
  )
}

function DraftStatus({ report, isPhysician }: { report: LabReportDetail; isPhysician: boolean }) {
  const draft = report.draft
  if (!draft) {
    return (
      <div className="p-4">
        <Notice tone="info">
          <Spinner />
          <AlertTitle>Drafting</AlertTitle>
          <AlertDescription>The draft appears here when it's ready.</AlertDescription>
        </Notice>
      </div>
    )
  }
  return (
    <div className="flex flex-col gap-3 border-b px-4 py-3">
      <p className="text-sm text-muted-foreground">
        <span className="font-medium text-foreground">Draft {draft.attempt}</span> ·{" "}
        {sourceLabel(draft.source)}
      </p>
      {draft.rejected ? (
        <Notice tone="info">
          <Spinner />
          <AlertTitle>A new draft is being written</AlertTitle>
          <AlertDescription>
            You asked for a new draft. This one can't be approved; the new one appears here when
            it's ready.
          </AlertDescription>
        </Notice>
      ) : null}
      {report.approved_at ? (
        <Notice tone="approved">
          <CircleCheckIcon />
          <AlertTitle>Approved</AlertTitle>
          <AlertDescription className="flex flex-col gap-3">
            <p className="mb-0!">
              This exact text was approved on {formatDateTime(report.approved_at)}.{" "}
              <NoticeState id={report.id} />
            </p>
            <div className="flex flex-wrap items-center gap-x-5 gap-y-2">
              <PatientPageLink id={report.id} />
              {isPhysician ? <NextToReview id={report.id} /> : null}
            </div>
          </AlertDescription>
        </Notice>
      ) : null}
      {/* The same rule as the timeline's "Passed every check": a draft by
          Claude or the template with no failed check. The physician's own
          text is never put through the model's checks. Once approved, the
          approval says what matters and the timeline keeps the pass. */}
      {draft.source !== "physician" &&
      draft.failures.length === 0 &&
      !draft.rejected &&
      !report.approved_at ? (
        <Notice tone="passed">
          <ShieldCheckIcon />
          <AlertTitle>Passed every check</AlertTitle>
          <AlertDescription>
            Code checked it against the lab data: every result explained once, no numbers in the
            words, each value described as within, above or below the range just as the lab flags
            it, and no diagnosis, treatment or medication wording. Approving it is still a
            physician's decision.
          </AlertDescription>
        </Notice>
      ) : null}
      {draft.limit_notice ? (
        <Notice tone="info">
          <InfoIcon />
          <AlertTitle>Not a live draft</AlertTitle>
          <AlertDescription>{draft.limit_notice}</AlertDescription>
        </Notice>
      ) : null}
      {draft.blocked ? (
        <Notice tone="failed">
          <CircleAlertIcon />
          <AlertTitle>This draft failed a check, so it can't be approved</AlertTitle>
          <AlertDescription>
            <ul className="list-disc pl-4">
              {draft.failures.map((failure) => (
                <li key={failure}>{failure}</li>
              ))}
            </ul>
            <p className="mt-1 text-foreground">{nextSteps(isPhysician, report.new_drafts_left)}</p>
          </AlertDescription>
        </Notice>
      ) : null}
      {draft.warnings.length > 0 ? (
        <Notice tone="caution">
          <TriangleAlertIcon />
          <AlertTitle>Wording the model wouldn't be allowed</AlertTitle>
          <AlertDescription>
            <ul className="list-disc pl-4">
              {draft.warnings.map((warning) => (
                <li key={warning}>{warning}</li>
              ))}
            </ul>
            It can still be approved: a physician may write this.
          </AlertDescription>
        </Notice>
      ) : null}
    </div>
  )
}

/** Where the approved text's notice to the patient stands, from the
 *  report's timeline: the latest of queued, not delivered and opened. */
function NoticeState({ id }: { id: string }) {
  const timeline = useTimeline(id)
  const latest = timeline.data?.findLast((entry) => entry.action in noticeStates)
  return latest ? noticeStates[latest.action] : null
}

const noticeStates: Record<string, string> = {
  "lab_report.notice_queued": "A notice with a link to it is on its way to the patient.",
  "lab_report.not_delivered": "There's no email address for this patient, so no notice was sent.",
  "lab_report.opened": "The patient has opened it.",
}

/** After approving, the way to the next report waiting for a physician,
 *  in the queue's order, so the physician needn't go back to the list. */
function NextToReview({ id }: { id: string }) {
  const reports = useReports()
  const next = reports.data?.find((row) => row.status === "waiting" && row.id !== id)
  if (!next) return null
  return (
    <Link
      to={`/reports/${next.id}`}
      aria-label={`Next to review: ${next.patient_name}, ${next.name}`}
      className="inline-flex items-center gap-1 text-sm font-medium text-foreground underline underline-offset-4"
    >
      Next to review: {next.patient_name}
      <ArrowRightIcon aria-hidden className="size-4" />
    </Link>
  )
}

/** What can be done with a blocked draft, and by whom. */
function nextSteps(isPhysician: boolean, draftsLeft: number) {
  if (isPhysician)
    return draftsLeft > 0
      ? "Edit it, write it by hand, or ask for a new draft."
      : "Edit it or write it by hand."
  return draftsLeft > 0
    ? "A physician can edit it, write it by hand, or ask for a new draft."
    : "A physician can edit it or write it by hand."
}

/** A notice inside the report sheet: a tinted band, not a bordered box
 *  inside the sheet's own border. */
function Notice({
  tone,
  children,
}: {
  tone: "info" | "passed" | "approved" | "failed" | "caution"
  children: React.ReactNode
}) {
  // Amber is kept for values outside the range, so a caution about wording
  // is an outlined band in the sheet's own ink. Green fills only what was
  // approved; a passed check is the tray with a green mark.
  const styles = {
    info: "border-0 bg-muted",
    passed: "border-0 bg-muted *:[svg]:text-success",
    approved: "border-0 bg-success/[0.08] *:[svg]:text-success",
    failed: "border-0 bg-destructive/[0.06]",
    caution: "border-input bg-background",
  } as const
  const variant = tone === "failed" ? "destructive" : "default"
  return (
    <Alert variant={variant} className={styles[tone]}>
      {children}
    </Alert>
  )
}

/** The lab's values (from the lab data, never the model) beside each
 *  explanation: a table on wider screens, one block per result on a phone.
 *  Each value sits on its range bar; one outside the lab's range is set in
 *  bold amber, beside its flag in words. */
function ResultsTable({ report }: { report: LabReportDetail }) {
  const explanation = (result: string) =>
    report.draft?.explanations.find((e) => e.result === result)?.text
  // As on a printed lab report: "Within range" is quiet text; a value
  // outside the range is bold, with its flag in words on a tinted label.
  const flag = (row: ResultRow) =>
    row.flag === "normal" ? (
      <span className="text-xs text-muted-foreground">{flagLabel(row.flag)}</span>
    ) : (
      <Badge variant="warning">{flagLabel(row.flag)}</Badge>
    )
  const value = (row: ResultRow) => (
    <span className="whitespace-nowrap">
      <span
        className={cn(
          "font-mono tabular-nums",
          row.flag !== "normal" && "font-bold text-warning-foreground"
        )}
      >
        {row.value}
      </span>{" "}
      <span className="text-xs text-muted-foreground">{row.unit}</span>
    </span>
  )
  // A failed check names its test first ("Creatinine: …"), so its row is
  // marked, in words as well as red, where the physician reads it.
  const failed = (row: ResultRow) =>
    report.draft?.failures.some((failure) => failure.startsWith(`${row.test}: `)) ?? false
  const failedMark = (
    <span className="mt-1 flex items-center gap-1 text-xs font-medium text-destructive">
      <CircleAlertIcon aria-hidden className="size-3.5" />
      Failed a check
    </span>
  )
  const bar = (row: ResultRow, className?: string) =>
    row.bar ? (
      <RangeBar bar={row.bar} outside={row.flag !== "normal"} className={className} />
    ) : null
  return (
    <>
      <div className="hidden md:block">
        <Table>
          <TableHeader>
            <TableRow className="hover:bg-transparent">
              <TableHead className="w-44">Test</TableHead>
              <TableHead className="text-right">Result</TableHead>
              <TableHead className="w-48">Lab's range</TableHead>
              <TableHead className="min-w-64">Explanation for the patient</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {report.results.map((row) => (
              <TableRow
                key={row.result}
                className={cn(
                  "align-top hover:bg-transparent",
                  failed(row) && "bg-destructive/[0.04] hover:bg-destructive/[0.04]"
                )}
              >
                <TableCell className="py-3 font-medium whitespace-normal">
                  {row.test}
                  {failed(row) ? failedMark : null}
                </TableCell>
                <TableCell className="py-3 text-right">{value(row)}</TableCell>
                <TableCell className="py-3 whitespace-normal">
                  <span className="text-xs tabular-nums">{row.range}</span>
                  {bar(row, "my-1.5")}
                  <div>{flag(row)}</div>
                </TableCell>
                <TableCell className="py-3 leading-relaxed whitespace-normal">
                  {explanation(row.result) ?? "—"}
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </div>
      <ul className="flex flex-col divide-y md:hidden">
        {report.results.map((row) => (
          <li
            key={row.result}
            className={cn("flex flex-col gap-2 px-4 py-4", failed(row) && "bg-destructive/[0.04]")}
          >
            <div className="flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1">
              <span className="font-medium">
                {row.test}
                {failed(row) ? failedMark : null}
              </span>
              {value(row)}
            </div>
            {bar(row)}
            <div className="flex flex-wrap items-center gap-2 text-sm text-muted-foreground">
              <span>
                Lab's range <span className="text-foreground tabular-nums">{row.range}</span>
              </span>
              {flag(row)}
            </div>
            <p className="text-sm leading-relaxed">{explanation(row.result) ?? "—"}</p>
          </li>
        ))}
      </ul>
    </>
  )
}

/** The physician's own text for every result: an edit of the draft, or a
 *  fresh one written by hand. */
function TextEditor({
  report,
  byHand,
  onDone,
}: {
  report: LabReportDetail
  byHand: boolean
  onDone: () => void
}) {
  const [texts, setTexts] = useState<Record<string, string>>(() =>
    Object.fromEntries(
      report.results.map((row) => [
        row.result,
        byHand ? "" : (report.draft?.explanations.find((e) => e.result === row.result)?.text ?? ""),
      ])
    )
  )
  const save = useSaveText(report.id, byHand)
  const explanations = report.results.map((row) => ({
    result: row.result,
    text: texts[row.result] ?? "",
  }))

  return (
    <div className="flex flex-col gap-4 p-4">
      <h2 className="text-base font-semibold">
        {byHand ? "Write the report by hand" : "Edit the draft"}
      </h2>
      <div className="flex flex-col gap-4">
        {report.results.map((row) => (
          <div key={row.result} className="flex flex-col gap-1.5">
            <label htmlFor={`text-${row.result}`} className="text-sm font-medium">
              {row.test}{" "}
              <span className="font-normal text-muted-foreground tabular-nums">
                {row.value} {row.unit} · {flagLabel(row.flag)}
              </span>
            </label>
            <Textarea
              id={`text-${row.result}`}
              rows={2}
              value={texts[row.result] ?? ""}
              onChange={(event) =>
                setTexts((old) => ({ ...old, [row.result]: event.target.value }))
              }
            />
          </div>
        ))}
        {save.isError ? <SaveError error={save.error} /> : null}
        <div className="flex flex-wrap gap-2">
          <Button
            onClick={() => save.mutate({ explanations }, { onSuccess: onDone })}
            disabled={save.isPending}
          >
            {save.isPending ? <Spinner data-icon="inline-start" /> : null}
            Save the text
          </Button>
          <Button variant="outline" onClick={onDone} disabled={save.isPending}>
            Cancel
          </Button>
        </div>
      </div>
    </div>
  )
}

function Actions({
  report,
  onEdit,
}: {
  report: LabReportDetail
  onEdit: (mode: "edit" | "write") => void
}) {
  const approve = useApprove(report.id)
  const draft = report.draft
  const canApprove = draft && !draft.blocked && !draft.rejected && !report.approved_at
  return (
    <div className="flex flex-col gap-3 border-t bg-muted/50 px-4 py-3">
      {approve.isError ? <SaveError error={approve.error} /> : null}
      {canApprove ? (
        <p className="text-sm text-muted-foreground">
          Approving sends the patient a notice with a link to this exact text.
        </p>
      ) : null}
      <div className="flex flex-wrap gap-2">
        {canApprove ? (
          <Button
            onClick={() => approve.mutate({ draft_id: draft.id, content_hash: draft.content_hash })}
            disabled={approve.isPending}
          >
            {approve.isPending ? <Spinner data-icon="inline-start" /> : null}
            Approve this text
          </Button>
        ) : null}
        {draft ? (
          <Button variant="outline" onClick={() => onEdit("edit")}>
            Edit
          </Button>
        ) : null}
        <Button variant="outline" onClick={() => onEdit("write")}>
          Write by hand
        </Button>
        {draft && !draft.rejected ? (
          <RejectDialog id={report.id} draftsLeft={report.new_drafts_left} />
        ) : null}
      </div>
    </div>
  )
}

function Timeline({ id }: { id: string }) {
  const timeline = useTimeline(id)
  return (
    <Section title="Timeline">
      {timeline.isPending ? (
        <Skeleton className="h-24 w-full" />
      ) : timeline.isError ? (
        <QueryError error={timeline.error} />
      ) : (
        <ol className="flex flex-col gap-3 text-sm sm:gap-2">
          {timeline.data.map((entry, index) => (
            <li
              key={`${entry.at}-${index}`}
              className="grid gap-x-4 sm:grid-cols-[minmax(0,14rem)_minmax(0,1fr)]"
            >
              <span className="text-muted-foreground tabular-nums">{formatDateTime(entry.at)}</span>
              <span className="flex flex-wrap gap-x-2">
                <span className="font-semibold">{actionLabel(entry.action)}</span>
                <span className="text-muted-foreground">by {entry.actor}</span>
                {typeof entry.details.detail === "string" ? (
                  <span>{entry.details.detail}</span>
                ) : null}
              </span>
            </li>
          ))}
        </ol>
      )}
    </Section>
  )
}
