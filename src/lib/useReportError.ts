import { useCallback } from 'react'
import { useTranslation } from 'react-i18next'
import { useToast } from '@/components/ui/toast-context'
import { errorMessage, isBridgeError } from '@/lib/i18n/errors'
import { PickerError } from '@/lib/pickerError'

// Shows a backend error or a failed system picker in a toast, in the active
// language; anything else goes to the log only.
export function useReportError() {
  const { show } = useToast()
  const { t } = useTranslation()
  return useCallback(
    (error: unknown) => {
      if (isBridgeError(error)) show(errorMessage(error), { tone: 'error' })
      else if (error instanceof PickerError) show(t('common.pickerFailed'), { tone: 'error' })
      else console.error(error)
    },
    [show, t],
  )
}
