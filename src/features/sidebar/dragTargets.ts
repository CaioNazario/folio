import type { RelativePath } from '@/lib/bindings/RelativePath'
import type { FolderRef } from './types'

/** The project or folder row under the point, from the drop data on its row. */
export function folderUnder(x: number, y: number): FolderRef | null {
  const row = document.elementFromPoint(x, y)?.closest<HTMLElement>('[data-drop-path]')
  const { dropPath, dropName } = row?.dataset ?? {}
  return dropPath ? { path: JSON.parse(dropPath) as RelativePath, name: dropName ?? '' } : null
}

export const outsideWindow = (x: number, y: number) => x < 0 || y < 0 || x >= window.innerWidth || y >= window.innerHeight

// The click that ends a drag must not open the row it started on; the guard
// goes away right after, in case no click comes.
export function swallowNextClick() {
  const stop = (event: MouseEvent) => {
    event.stopPropagation()
    event.preventDefault()
  }
  window.addEventListener('click', stop, { capture: true, once: true })
  setTimeout(() => window.removeEventListener('click', stop, { capture: true }), 0)
}

// A drag stopped by Esc still has the button down: the guard waits for its
// release. A new press means the release never reached the page.
export function swallowClickOnRelease() {
  const release = () => {
    window.removeEventListener('pointerdown', forget, true)
    swallowNextClick()
  }
  const forget = () => window.removeEventListener('pointerup', release, true)
  window.addEventListener('pointerup', release, { capture: true, once: true })
  window.addEventListener('pointerdown', forget, { capture: true, once: true })
}
