import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { useToast } from '@/components/ui/toast-context'
import type { TrashItem } from '@/lib/bindings/TrashItem'
import { useReportError } from '@/lib/useReportError'
import { emptyTrash, restoreFromTrash } from './api'

// "Restaurar" on a row and "Esvaziar lixeira", which asks first because it
// deletes for good (Design/specs/13-lixeira.md). `onChanged` lists everything
// again: a restored item shows up in the tree.
export function useTrashActions(onChanged: () => void) {
  const [asking, setAsking] = useState(false)
  const restore = useRestore(onChanged)
  const empty = useEmpty(() => {
    setAsking(false)
    onChanged()
  })
  return { asking, ask: () => setAsking(true), close: () => setAsking(false), restore, empty }
}

export type TrashActions = ReturnType<typeof useTrashActions>

function useRestore(onRestored: () => void) {
  const { t } = useTranslation()
  const { show } = useToast()
  const report = useReportError()
  return (item: TrashItem) =>
    void restoreFromTrash(item.id)
      .then(() => {
        show(t('trash.restored', { name: item.name }))
        onRestored()
      })
      .catch(report)
}

function useEmpty(onEmptied: () => void) {
  const { t } = useTranslation()
  const { show } = useToast()
  const report = useReportError()
  return () =>
    void emptyTrash()
      .then(() => {
        show(t('trash.emptied'))
        onEmptied()
      })
      .catch(report)
}
