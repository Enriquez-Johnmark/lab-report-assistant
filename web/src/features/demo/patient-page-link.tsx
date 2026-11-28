import { ExternalLinkIcon } from "lucide-react"

import { useDemo, usePatientLink } from "@/features/demo/queries"

/** L3: in demo mode, the approved report's patient page, whose link is
 *  otherwise only in the emailed notice. Nothing outside demo mode. */
export function PatientPageLink({ id }: { id: string }) {
  const demo = useDemo()
  const link = usePatientLink(id, Boolean(demo.data))
  if (!demo.data || !link.data) return null
  return (
    <a
      href={link.data.url}
      className="inline-flex w-fit items-center gap-1.5 text-sm font-medium underline underline-offset-4 hover:text-foreground"
    >
      <ExternalLinkIcon aria-hidden className="size-4" />
      Open the patient's page (demo only)
    </a>
  )
}
