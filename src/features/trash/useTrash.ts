import { useCallback, useEffect, useState } from 'react'
import type { TrashItem } from '@/lib/bindings/TrashItem'
import { useReportError } from '@/lib/useReportError'
import { listTrash } from './api'

// The items of the trash, listed again whenever something changes them:
// `items` is null until the first answer (Design/specs/13-lixeira.md).
export function useTrash() {
  const report = useReportError()
  const [items, setItems] = useState<TrashItem[] | null>(null)
  const reload = useCallback(() => void listTrash().then((found) => setItems(found ?? [])).catch(report), [report])
  useEffect(() => {
    reload()
  }, [reload])
  return { items, reload }
}
