import { describe, expect, it, vi } from 'vitest'
import { enqueueCover } from './coverLoader'

function heldTasks(count: number) {
  const finish: (() => void)[] = []
  const tasks = Array.from({ length: count }, () =>
    vi.fn(() => new Promise<void>((resolve) => void finish.push(resolve))),
  )
  return { tasks, finish }
}

const settle = () => new Promise((resolve) => setTimeout(resolve, 0))

describe('enqueueCover', () => {
  it('starts the next task when one of the four ends', async () => {
    const { tasks, finish } = heldTasks(5)
    tasks.forEach(enqueueCover)
    expect(tasks[4]).not.toHaveBeenCalled()
    finish[0]()
    await settle()
    expect(tasks[4]).toHaveBeenCalled()
    finish.forEach((end) => end())
    await settle()
  })

  it('never starts a task taken out before its turn', async () => {
    const { tasks, finish } = heldTasks(5)
    const leave = tasks.map(enqueueCover)
    expect([leave[0](), leave[4]()]).toEqual([false, true])
    finish.forEach((end) => end())
    await settle()
    expect(tasks[4]).not.toHaveBeenCalled()
  })
})
