import { useCallback, useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { useToast } from '@/components/ui/toast-context'
import type { ImportReport } from '@/lib/bindings/ImportReport'
import { useReportError } from '@/lib/useReportError'
import { importDocuments, onFilesDropped, pickImportFiles } from './api'
import { folderAt } from './dropTarget'
import { importText } from './importText'
import type { Destination } from './types'

// Copies `sources` into `destination` and tells how it went: a red dot when
// some file was left out.
function useRunImport(onImported: (report: ImportReport) => void) {
  const { t } = useTranslation()
  const { show } = useToast()
  const report = useReportError()
  return useCallback(
    (sources: string[], destination: Destination) =>
      void importDocuments(sources, destination.path)
        .then((result) => {
          const text = importText(result, destination.label, t)
          if (text) show(text, { tone: result.skipped + result.unreadable > 0 ? 'error' : 'success' })
          onImported(result)
        })
        .catch(report),
    [t, show, report, onImported],
  )
}

// Files dropped on the window, with the project or folder under them.
function useFileDrop(onDrop: (paths: string[], destination: Destination | null) => void) {
  useEffect(() => {
    const unlisten = onFilesDropped((paths, point) => onDrop(paths, folderAt(point)))
    return () => void unlisten.then((stop) => stop())
  }, [onDrop])
}

// Importing from anywhere on the disk, by the file picker or by dropping
// files on the window. Files dropped on a project or folder of the tree go
// there; otherwise the destination is asked first.
export function useImport(onImported: (report: ImportReport) => void) {
  const { t } = useTranslation()
  const report = useReportError()
  const run = useRunImport(onImported)
  const [pending, setPending] = useState<string[] | null>(null)
  const start = useCallback(
    (sources: string[], destination: Destination | null) => {
      if (sources.length === 0) return
      if (destination) run(sources, destination)
      else setPending(sources)
    },
    [run],
  )
  useFileDrop(start)
  const pick = () => void pickImportFiles(t('import.filter')).then((sources) => start(sources, null)).catch(report)
  const choose = (destination: Destination) => pending && run(pending, destination)
  return { asking: pending !== null, pick, choose, close: () => setPending(null) }
}
