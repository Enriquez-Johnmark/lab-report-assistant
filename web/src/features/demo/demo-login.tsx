import { CircleCheckIcon } from "lucide-react"

import type { DemoPersonView } from "@/api/generated/DemoPersonView"
import { SaveError } from "@/components/save-error"
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Spinner } from "@/components/ui/spinner"
import { useEnterDemo } from "@/features/demo/queries"

/** L2: the login page in demo mode: the demo's people, each entered with
 *  one click and no email, and how to reach the patient's page. */
export function DemoLogin({ people, fresh }: { people: DemoPersonView[]; fresh: boolean }) {
  const enter = useEnterDemo()
  return (
    <Card>
      <CardHeader>
        <CardTitle>Try the demo</CardTitle>
        <CardDescription>
          A made-up clinic with made-up patients. Enter as either person; no email needed.
        </CardDescription>
      </CardHeader>
      <CardContent className="flex flex-col gap-5">
        {fresh ? (
          <Alert>
            <CircleCheckIcon />
            <AlertTitle>A fresh demo is ready</AlertTitle>
            <AlertDescription>Its 30 lab reports are being drafted now.</AlertDescription>
          </Alert>
        ) : null}
        <ul className="flex flex-col divide-y">
          {people.map((person) => (
            <li key={person.person} className="flex flex-col gap-2 py-3 first:pt-0">
              <span className="font-semibold">{person.name ?? "The administrator"}</span>
              <span className="text-sm text-muted-foreground">{person.does}</span>
              {/* The physician's path is the one to try first: their
                  button leads, the administrator's follows. */}
              <Button
                className="w-fit"
                variant={person.person === "physician" ? "default" : "outline"}
                onClick={() => enter.mutate(person.person)}
                disabled={enter.isPending}
              >
                {enter.isPending && enter.variables === person.person ? (
                  <Spinner data-icon="inline-start" />
                ) : null}
                Enter as {person.person === "physician" ? person.name : "the administrator"}
              </Button>
            </li>
          ))}
          <li className="flex flex-col gap-1 py-3 pb-0">
            <span className="font-semibold">The patient</span>
            <span className="text-sm text-muted-foreground">
              No login. Once Dr. Example approves a report, open it and choose "Open the patient's
              page".
            </span>
          </li>
        </ul>
        {enter.isError ? <SaveError error={enter.error} /> : null}
      </CardContent>
    </Card>
  )
}
