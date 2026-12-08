import { act, renderHook } from '@testing-library/react'
import { expect, test } from 'vitest'
import { useReaderState } from '@/features/document/useReaderState'
import type { DocumentRef } from '@/features/sidebar/types'
import { useLeaveFullscreen } from './useLeaveFullscreen'
import { useMainView } from './useMainView'

// Fullscreen belongs to the document view (Design/specs/14-fullscreen.md, "Entrar e sair").

const doc = (id: string) => ({ id }) as DocumentRef

function setup() {
  const hook = renderHook(() => {
    const view = useMainView()
    const reader = useReaderState()
    useLeaveFullscreen(view.openRef, reader.exitFullscreen)
    return { view, reader }
  })
  act(() => hook.result.current.view.openDocument(doc('a')))
  act(() => hook.result.current.reader.toggleFullscreen())
  return hook.result
}

test.each([
  ['the Home', 'goHome'],
  ['the inbox', 'openInbox'],
  ['the trash', 'openTrash'],
] as const)('leaves fullscreen when going to %s', (_name, go) => {
  const result = setup()
  expect(result.current.reader.fullscreen).toBe(true)

  act(() => result.current.view[go]())

  expect(result.current.reader.fullscreen).toBe(false)
})

test('stays in fullscreen when opening another document', () => {
  const result = setup()
  act(() => result.current.view.openDocument(doc('b')))
  expect(result.current.reader.fullscreen).toBe(true)
})
