// The queue of the cover requests: at most four at a time, in the order the
// covers came near the view (Design/specs/04-home.md, "Capa").

const MAX_LOADS = 4

type Task = () => Promise<void>

const waiting: Task[] = []
let loading = 0

function startNext() {
  if (loading >= MAX_LOADS) return
  const task = waiting.shift()
  if (!task) return
  loading += 1
  void task().finally(() => {
    loading -= 1
    startNext()
  })
}

/**
 * Runs `task` when a slot is free. The function returned takes it out of the
 * queue and says so; a task that already started runs to its end.
 */
export function enqueueCover(task: Task): () => boolean {
  waiting.push(task)
  startNext()
  return () => {
    const at = waiting.indexOf(task)
    if (at >= 0) waiting.splice(at, 1)
    return at >= 0
  }
}
