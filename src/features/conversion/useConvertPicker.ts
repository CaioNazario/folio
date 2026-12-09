import { useCallback, useState } from 'react'
import { openDocument } from '@/features/document/api'
import { toOpenDocument } from '@/features/document/documentData'
import type { OpenDocument } from '@/features/document/types'
import { listDir } from '@/features/sidebar/api'
import type { FolderRef } from '@/features/sidebar/types'
import type { DirContents } from '@/lib/bindings/DirContents'
import type { Document } from '@/lib/bindings/Document'
import { useReportError } from '@/lib/useReportError'

// The folders of the workspace, entered one at a time: `trail` is the path
// from the root, null while the picker is closed.
function useFolderBrowser() {
  const report = useReportError()
  const [trail, setTrail] = useState<FolderRef[] | null>(null)
  const [contents, setContents] = useState<DirContents | null>(null)
  const browse = useCallback(
    (next: FolderRef[]) => {
      setTrail(next)
      setContents(null)
      listDir(next.at(-1)?.path ?? null).then(setContents).catch(report)
    },
    [report],
  )
  return { trail, contents, browse, close: () => setTrail(null) }
}

// "Converter arquivo" on the Home (Design/specs/04-home.md): a folder, then a
// document, then its new format. The chosen document outlives the dialog,
// for the password dialog of a protected one.
export function useConvertPicker() {
  const report = useReportError()
  const { trail, contents, browse, close } = useFolderBrowser()
  const [picked, setPicked] = useState<OpenDocument | null>(null)
  const steps = trail ?? []
  const start = () => {
    setPicked(null)
    browse([])
  }
  const pick = (document: Document) => void openDocument(document.id).then((view) => setPicked(toOpenDocument(view))).catch(report)
  const enter = (folder: FolderRef) => browse([...steps, folder])
  const goTo = (depth: number) => browse(steps.slice(0, depth))
  return { open: trail !== null, trail: steps, contents, picked, start, enter, goTo, pick, back: () => setPicked(null), close }
}

export type ConvertPicker = ReturnType<typeof useConvertPicker>
