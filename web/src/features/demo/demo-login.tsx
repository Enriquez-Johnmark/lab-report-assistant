import { zodResolver } from "@hookform/resolvers/zod"
import { CheckIcon, CircleCheckIcon, ClipboardListIcon, StethoscopeIcon } from "lucide-react"
import { useId, useRef, useState } from "react"
import { useForm, useWatch } from "react-hook-form"
import { z } from "zod"

import type { DemoInfo } from "@/api/generated/DemoInfo"
import type { DemoLoginRequest } from "@/api/generated/DemoLoginRequest"
import type { DemoPersonView } from "@/api/generated/DemoPersonView"
import { SaveError } from "@/components/save-error"
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Field, FieldError, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Spinner } from "@/components/ui/spinner"
import { useDemoLogin } from "@/features/demo/queries"

const schema = z.object({
  email: z.string().trim().min(1, "Enter the demo account's email."),
  password: z.string().min(1, "Enter the password."),
})

/** L2: the login page in demo mode: an email and password form, and the
 *  demo accounts beneath it. Choosing an account fills the form; logging in
 *  stays the visitor's own step. The API checks the pair (L9). */
export function DemoLogin({ info, fresh }: { info: DemoInfo; fresh: boolean }) {
  const logIn = useDemoLogin()
  const form = useForm<DemoLoginRequest>({
    resolver: zodResolver(schema),
    defaultValues: { email: "", password: "" },
  })
  const submit = useRef<HTMLButtonElement>(null)
  const [filled, setFilled] = useState("")
  const { errors } = form.formState
  const [email, password] = useWatch({ control: form.control, name: ["email", "password"] })
  const chosen = password === info.password ? email : undefined

  function fill(account: DemoPersonView) {
    form.setValue("email", account.email)
    form.setValue("password", info.password)
    form.clearErrors()
    logIn.reset()
    setFilled(`${owner(account)} email and password are filled in.`)
    submit.current?.focus()
  }

  return (
    <div className="overflow-hidden rounded-lg bg-card text-card-foreground shadow-[0_12px_32px_-12px_oklch(0.2_0.04_200/0.45)]">
      <div className="flex flex-col gap-5 p-5 sm:p-7">
        <div className="flex flex-col gap-1.5">
          <h1 className="text-2xl font-bold tracking-tight">Log in</h1>
          <p className="text-sm text-muted-foreground">
            Try the clinic as its physician or its administrator. Choose a demo account below to
            fill this in.
          </p>
        </div>
        {fresh ? (
          <Alert>
            <CircleCheckIcon />
            <AlertTitle>A fresh demo is ready</AlertTitle>
            <AlertDescription>Its 30 lab reports are being drafted now.</AlertDescription>
          </Alert>
        ) : null}
        <form onSubmit={form.handleSubmit((values) => logIn.mutate(values))} noValidate>
          <FieldGroup className="gap-4">
            <Field data-invalid={errors.email ? true : undefined}>
              <FieldLabel htmlFor="demo-email">Email</FieldLabel>
              <Input
                id="demo-email"
                type="email"
                autoComplete="username"
                spellCheck={false}
                className="h-10"
                aria-invalid={errors.email ? true : undefined}
                {...form.register("email")}
              />
              <FieldError errors={[errors.email]} />
            </Field>
            <Field data-invalid={errors.password ? true : undefined}>
              <FieldLabel htmlFor="demo-password">Password</FieldLabel>
              <Input
                id="demo-password"
                type="password"
                autoComplete="current-password"
                className="h-10"
                aria-invalid={errors.password ? true : undefined}
                {...form.register("password")}
              />
              <FieldError errors={[errors.password]} />
            </Field>
            {logIn.isError ? <SaveError error={logIn.error} /> : null}
            <Button
              ref={submit}
              type="submit"
              size="lg"
              className="mt-1 w-full"
              disabled={logIn.isPending}
            >
              {logIn.isPending ? <Spinner data-icon="inline-start" /> : null}
              {logIn.isPending ? "Logging in…" : "Log in"}
            </Button>
          </FieldGroup>
        </form>
        <p aria-live="polite" className="sr-only">
          {filled}
        </p>
      </div>
      <DemoAccounts info={info} chosen={chosen} onChoose={fill} />
    </div>
  )
}

/** "Dr. Example's" or "The administrator's". */
function owner(account: DemoPersonView) {
  return account.name ? `${account.name}'s` : `The ${account.role.toLowerCase()}'s`
}

/** The demo accounts, in the tray beneath the form: each one a button that
 *  fills the form with its email and the demo password, marked once the
 *  form holds them. */
function DemoAccounts({
  info,
  chosen,
  onChoose,
}: {
  info: DemoInfo
  chosen?: string
  onChoose: (account: DemoPersonView) => void
}) {
  return (
    <section
      aria-labelledby="demo-accounts"
      className="flex flex-col gap-3 border-t bg-secondary px-5 py-5 sm:px-7"
    >
      <div className="flex items-baseline justify-between gap-3">
        <h2 id="demo-accounts" className="text-sm font-semibold">
          Demo accounts
        </h2>
        <p className="text-xs text-muted-foreground">Made-up clinic</p>
      </div>
      <ul className="flex flex-col divide-y overflow-hidden rounded-md border bg-card">
        {info.people.map((account) => (
          <li key={account.person}>
            <AccountButton
              account={account}
              password={info.password}
              chosen={account.email === chosen}
              onChoose={onChoose}
            />
          </li>
        ))}
      </ul>
      <p className="text-xs text-muted-foreground">
        The patient needs no login: once Dr. Example approves a report, open it and choose "Open the
        patient's page".
      </p>
    </section>
  )
}

function AccountButton({
  account,
  password,
  chosen,
  onChoose,
}: {
  account: DemoPersonView
  password: string
  chosen: boolean
  onChoose: (account: DemoPersonView) => void
}) {
  const details = useId()
  const Icon = account.person === "physician" ? StethoscopeIcon : ClipboardListIcon
  const label = account.name
    ? `Use ${account.name}'s account (${account.role.toLowerCase()})`
    : `Use the ${account.role.toLowerCase()}'s account`
  return (
    <button
      type="button"
      aria-label={label}
      aria-describedby={`${details}-email ${details}-password`}
      onClick={() => onChoose(account)}
      data-chosen={chosen ? true : undefined}
      className="group flex w-full items-start gap-3 px-3.5 py-3 text-left transition-colors duration-150 outline-none hover:bg-muted focus-visible:relative focus-visible:z-10 focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:ring-inset data-chosen:bg-muted sm:px-4"
    >
      <span
        aria-hidden
        className="mt-0.5 flex size-8 shrink-0 items-center justify-center rounded-full bg-secondary text-foreground ring-1 ring-border group-data-chosen:bg-primary group-data-chosen:text-primary-foreground group-data-chosen:ring-primary"
      >
        <Icon className="size-4" />
      </span>
      <span className="flex min-w-0 flex-1 flex-col gap-0.5">
        <span className="flex flex-wrap items-baseline gap-x-2">
          <span className="font-semibold">{account.name ?? account.role}</span>
          {account.name ? (
            <span className="text-sm text-muted-foreground">{account.role}</span>
          ) : null}
        </span>
        <span className="flex flex-col text-sm">
          <span id={`${details}-email`} className="[overflow-wrap:anywhere]">
            {account.email}
          </span>
          <span id={`${details}-password`} className="text-muted-foreground">
            Password <span className="text-foreground">{password}</span>
          </span>
        </span>
      </span>
      {chosen ? (
        <span
          aria-hidden
          className="flex items-center gap-1 self-center text-sm font-semibold text-primary"
        >
          <CheckIcon className="size-4" />
          <span className="hidden sm:inline">Filled in</span>
        </span>
      ) : (
        <span
          key="fill"
          aria-hidden
          className="hidden self-center text-sm font-semibold text-primary opacity-0 transition-opacity duration-150 group-hover:opacity-100 group-focus-visible:opacity-100 sm:inline"
        >
          Fill in
        </span>
      )}
    </button>
  )
}
