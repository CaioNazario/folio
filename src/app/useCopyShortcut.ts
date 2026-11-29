import { useEffect } from 'react'

const isCopy = (event: KeyboardEvent) => (event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey && event.key.toLowerCase() === 'c'

// Ctrl+C on text copies text: inside a text field, or with text selected on
// the page.
function copiesText(target: EventTarget | null) {
  const inField = target instanceof Element && target.closest('input, textarea, [contenteditable="true"]') !== null
  return inField || (window.getSelection()?.toString() ?? '') !== ''
}

// Ctrl+C copies the file of the selected document (specs/10-compartilhamento.md,
// "Copiar arquivo"), unless it is copying text.
export function useCopyShortcut(selectedId: string | null, copy: (document: { id: string }) => void) {
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (selectedId === null || !isCopy(event) || copiesText(event.target)) return
      event.preventDefault()
      copy({ id: selectedId })
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [selectedId, copy])
}
