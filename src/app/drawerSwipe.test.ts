import { expect, test } from 'vitest'
import { abandonsDrag, claimsDrag, drawerWidth, panelOffset, settlesOpen } from './drawerSwipe'

test('the panel is 320px wide, or 85% of a narrower screen', () => {
  expect(drawerWidth(1000)).toBe(320)
  expect(drawerWidth(360)).toBe(306)
})

test('a sideways drag toward the other side becomes the drawer’s after 10px', () => {
  expect(claimsDrag(11, 2, false)).toBe(true)
  expect(claimsDrag(9, 0, false)).toBe(false)
  expect(claimsDrag(-11, 2, true)).toBe(true)
})

test('a drag away from the other side, or too diagonal, is not the drawer’s', () => {
  expect(claimsDrag(-30, 0, false)).toBe(false)
  expect(claimsDrag(30, 0, true)).toBe(false)
  expect(claimsDrag(20, 15, false)).toBe(false)
})

test('a drag that starts vertical is a scroll', () => {
  expect(abandonsDrag(3, 12)).toBe(true)
  expect(abandonsDrag(12, 5)).toBe(false)
})

test('the panel follows the finger and stops at both sides', () => {
  expect(panelOffset(100, 300, false)).toBe(-200)
  expect(panelOffset(500, 300, false)).toBe(0)
  expect(panelOffset(-100, 300, true)).toBe(-100)
  expect(panelOffset(-500, 300, true)).toBe(-300)
})

test('released, the drawer goes to the nearer side unless flicked', () => {
  expect(settlesOpen(-100, 300, 0)).toBe(true)
  expect(settlesOpen(-200, 300, 0)).toBe(false)
  expect(settlesOpen(-250, 300, 0.8)).toBe(true)
  expect(settlesOpen(-50, 300, -0.8)).toBe(false)
})
