import { useMutation, useQuery } from "@tanstack/react-query"

import { api, ApiError } from "@/api/client"
import type { DemoInfo } from "@/api/generated/DemoInfo"
import type { DemoPerson } from "@/api/generated/DemoPerson"
import type { PatientLink } from "@/api/generated/PatientLink"
import { demoKeys } from "@/app/query-keys"

/** The public demo's people, or null outside demo mode, where the API has
 *  no demo addresses at all (404). */
export function useDemo() {
  return useQuery({
    queryKey: demoKeys.info(),
    queryFn: async () => {
      try {
        return await api<DemoInfo>("GET", "/api/demo")
      } catch (error) {
        if (error instanceof ApiError && error.status === 404) return null
        throw error
      }
    },
    staleTime: Infinity,
  })
}

/** Enters the demo as one of its people, then opens the app afresh as them. */
export function useEnterDemo() {
  return useMutation({
    mutationFn: (person: DemoPerson) => api("POST", "/api/demo/enter", { person }),
    onSuccess: () => location.assign("/"),
  })
}

/** A fresh demo for everyone; the visitor then chooses who to enter as.
 *  The API refuses within the cooldown, saying when the next is possible. */
export function useResetDemo() {
  return useMutation({
    mutationFn: () => api("POST", "/api/demo/reset"),
    onSuccess: () => location.assign("/login?fresh"),
  })
}

/** The patient's link to an approved report, which outside the demo is
 *  only in the emailed notice. */
export function usePatientLink(id: string, enabled: boolean) {
  return useQuery({
    queryKey: demoKeys.patientLink(id),
    queryFn: () => api<PatientLink>("GET", `/api/demo/lab-reports/${id}/patient-link`),
    enabled,
  })
}
