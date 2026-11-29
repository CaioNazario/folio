import { expect, test } from 'vitest'
import { backStep } from './backStep'

const state = { layerOpen: false, drawerOpen: false, atHome: true }

test('an open menu or dialog is dismissed first', () => {
  expect(backStep({ layerOpen: true, drawerOpen: true, atHome: false })).toBe('dismiss')
})

test('the drawer closes before the view changes', () => {
  expect(backStep({ ...state, drawerOpen: true, atHome: false })).toBe('closeDrawer')
})

test('a document, the inbox or the recents go back to the Home', () => {
  expect(backStep({ ...state, atHome: false })).toBe('home')
})

test('on the Home with nothing open, Android takes the press', () => {
  expect(backStep(state)).toBeNull()
})
