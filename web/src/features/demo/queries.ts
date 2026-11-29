import { useMutation, useQuery } from "@tanstack/react-query"

import { api, ApiError } from "@/api/client"
import type { DemoInfo } from "@/api/generated/DemoInfo"
import type { DemoLoginRequest } from "@/api/generated/DemoLoginRequest"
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

/** Logs in to the demo with a demo account's email and the demo password,
 *  then opens the app afresh as them. The API refuses any other pair. */
export function useDemoLogin() {
  return useMutation({
    mutationFn: (account: DemoLoginRequest) => api("POST", "/api/demo/login", account),
    onSuccess: () => location.assign("/"),
  })
}

/** A fresh demo for everyone; the visitor then chooses who to log in as.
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
