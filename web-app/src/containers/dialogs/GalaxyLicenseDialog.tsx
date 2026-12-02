import { useState } from 'react'
import { useTranslation } from '@/i18n/react-i18next-compat'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'
import { useLicenseStore } from '@/hooks/useLicense'

export function GalaxyLicenseDialog({
  open,
  onOpenChange,
}: {
  open: boolean
  onOpenChange: (open: boolean) => void
}) {
  const { t } = useTranslation()
  const deviceId = useLicenseStore((state) => state.deviceId)
  const activated = useLicenseStore((state) => state.activated)
  const loading = useLicenseStore((state) => state.loading)
  const error = useLicenseStore((state) => state.error)
  const activate = useLicenseStore((state) => state.activate)
  const [code, setCode] = useState('')
  const [copyError, setCopyError] = useState('')
  const [submitting, setSubmitting] = useState(false)

  const copyDeviceId = async () => {
    if (!deviceId) return
    try {
      await navigator.clipboard.writeText(deviceId)
      setCopyError('')
    } catch (copyFailure) {
      console.error('Failed to copy device ID:', copyFailure)
      setCopyError(t('common:license.copyFailed'))
    }
  }

  const submitCode = async () => {
    setSubmitting(true)
    try {
      await activate(code)
      setCode('')
    } catch {
      // The store exposes the backend's verification error in the dialog.
    } finally {
      setSubmitting(false)
    }
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{t('common:license.title')}</DialogTitle>
          <DialogDescription>
            {activated
              ? t('common:license.activated')
              : t('common:license.description')}
          </DialogDescription>
        </DialogHeader>

        <div className="space-y-2">
          <label htmlFor="galaxy-device-id" className="text-sm font-medium">
            {t('common:license.deviceId')}
          </label>
          <div className="flex gap-2">
            <Input
              id="galaxy-device-id"
              data-testid="galaxy-device-id"
              readOnly
              value={deviceId ?? (loading ? t('common:license.loading') : '')}
              className="font-mono text-xs"
            />
            <Button
              type="button"
              variant="secondary"
              onClick={() => void copyDeviceId()}
              disabled={!deviceId}
            >
              {t('common:license.copy')}
            </Button>
          </div>
        </div>

        {!activated && (
          <div className="space-y-2">
            <label htmlFor="galaxy-activation-code" className="text-sm font-medium">
              {t('common:license.activationCode')}
            </label>
            <Input
              id="galaxy-activation-code"
              data-testid="galaxy-activation-code"
              value={code}
              onChange={(event) => setCode(event.target.value)}
              autoComplete="off"
            />
          </div>
        )}

        {(error || copyError) && (
          <p role="alert" className="text-sm text-destructive">
            {error
              ? t('common:license.activationFailed', { error })
              : copyError}
          </p>
        )}

        {!activated && (
          <DialogFooter>
            <Button
              type="button"
              onClick={() => void submitCode()}
              disabled={!code.trim() || loading || submitting}
            >
              {submitting
                ? t('common:license.activating')
                : t('common:license.activate')}
            </Button>
          </DialogFooter>
        )}
      </DialogContent>
    </Dialog>
  )
}
