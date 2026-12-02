import { create } from 'zustand'
import { getServiceHub } from '@/hooks/useServiceHub'

export type LicenseStatus = {
  device_id: string
  activated: boolean
}

type LicenseState = {
  deviceId: string | null
  activated: boolean
  loading: boolean
  error: string | null
  load: () => Promise<void>
  activate: (code: string) => Promise<void>
}

export const useLicenseStore = create<LicenseState>()((set) => ({
  deviceId: null,
  activated: false,
  loading: true,
  error: null,
  load: async () => {
    set({ loading: true, error: null })
    try {
      const status = await getServiceHub()
        .core()
        .invoke<LicenseStatus>('get_license_status')
      set({
        deviceId: status.device_id,
        activated: status.activated,
        loading: false,
      })
    } catch (error) {
      const message =
        error instanceof Error ? error.message : String(error)
      set({ loading: false, error: message })
      throw error
    }
  },
  activate: async (code) => {
    set({ error: null })
    try {
      const status = await getServiceHub()
        .core()
        .invoke<LicenseStatus>('activate_license', { activationCode: code })
      set({
        deviceId: status.device_id,
        activated: status.activated,
        loading: false,
        error: null,
      })
    } catch (error) {
      const message =
        error instanceof Error ? error.message : String(error)
      set({ error: message })
      throw error
    }
  },
}))
