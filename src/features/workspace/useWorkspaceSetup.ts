import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import type { BridgeError } from '@/lib/bindings/BridgeError'
import { isBridgeError } from '@/lib/i18n/errors'
import { PickerError } from '@/lib/pickerError'
import { createWorkspace, getDefaultWorkspaceDir, openWorkspace, pickWorkspaceDir } from './api'

// The directory to create, starting at the system default.
function useChosenDirectory() {
  const [path, setPath] = useState<string | null>(null)
  useEffect(() => {
    getDefaultWorkspaceDir().then(setPath).catch(console.error)
  }, [])
  return { path, setPath }
}

// The system picker for another directory; its failure shows on the card,
// since this screen comes before the shell and its toast.
function useChooser(path: string | null, onChosen: (path: string) => void) {
  const [pickerFailed, setPickerFailed] = useState(false)
  const choose = async () => {
    setPickerFailed(false)
    const chosen = await pickWorkspaceDir(path ?? '').catch((reason: unknown) => {
      if (!(reason instanceof PickerError)) throw reason
      setPickerFailed(true)
      return null
    })
    if (chosen) onChosen(chosen)
  }
  return { pickerFailed, choose }
}

// The choose-root dialog: default directory preselected, the system picker
// for another one, and the backend's reason when a choice is refused.
export function useWorkspaceSetup(onOpened: () => void) {
  const { t } = useTranslation()
  const { path, setPath } = useChosenDirectory()
  const [error, setError] = useState<BridgeError | null>(null)
  const run = (action: Promise<void>) =>
    action.then(onOpened).catch((reason: unknown) => (isBridgeError(reason) ? setError(reason) : console.error(reason)))
  const { pickerFailed, choose } = useChooser(path, (chosen) => {
    setPath(chosen)
    setError(null)
  })
  return {
    path,
    error,
    pickerFailed,
    choose,
    create: () => path && run(createWorkspace(path, t('workspace.setup.defaultProject'))),
    openAncestor: (ancestor: string) => run(openWorkspace(ancestor)),
  }
}
