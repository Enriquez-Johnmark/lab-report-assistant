import { ExternalLinkIcon } from "lucide-react"

import { buttonVariants } from "@/components/ui/button"
import { useDemo, usePatientLink } from "@/features/demo/queries"

/** L3: in demo mode, the approved report's patient page, whose link is
 *  otherwise only in the emailed notice. Nothing outside demo mode. */
export function PatientPageLink({ id }: { id: string }) {
  const demo = useDemo()
  const link = usePatientLink(id, Boolean(demo.data))
  if (!demo.data || !link.data) return null
  return (
    <a href={link.data.url} className={buttonVariants({ className: "w-fit no-underline!" })}>
      <ExternalLinkIcon aria-hidden data-icon="inline-start" />
      Open the patient's page (demo only)
    </a>
  )
}
