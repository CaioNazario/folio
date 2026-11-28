import type { RelativePath } from '@/lib/bindings/RelativePath'
import type { DropPoint } from './api'
import type { Destination } from './types'

// The project or folder of the tree under the point where files were
// dropped: its row carries its path (specs/09-entrada.md, "Importação").
export function folderAt(point: DropPoint): Destination | null {
  const scale = window.devicePixelRatio || 1
  const element = document.elementFromPoint(point.x / scale, point.y / scale)
  const row = element?.closest<HTMLElement>('[data-drop-path]')
  const { dropPath, dropName } = row?.dataset ?? {}
  if (!dropPath) return null
  const path = JSON.parse(dropPath) as RelativePath
  return { key: `drop:${dropPath}`, path, label: dropName ?? '' }
}
