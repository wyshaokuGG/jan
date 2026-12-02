import { redirect } from '@tanstack/react-router'
import { route } from '@/constants/routes'
import { useLicenseStore } from '@/hooks/useLicense'

export function ensureGalaxyActivated() {
  if (!useLicenseStore.getState().activated) {
    throw redirect({ to: route.home, replace: true })
  }
}
