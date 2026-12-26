import { act, renderHook } from '@testing-library/react'
import { expect, test } from 'vitest'
import { useMainView } from './useMainView'

// What takes the main area (Design/specs/07-state-interactions.md, "view").

test('a late rename does not bring a document back over the trash', () => {
  const { result } = renderHook(() => useMainView())
  act(() => result.current.openDocument({ id: 'd-a', name: 'A.txt' }))
  act(() => result.current.openTrash())

  act(() => result.current.refresh({ id: 'd-a', name: 'B.txt' }))

  expect(result.current.openRef).toBeNull()
  expect(result.current.trash).toBe(true)
})
