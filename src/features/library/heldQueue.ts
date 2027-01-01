import { MAX_WAIT_MS, type ScrollStillness } from './scrollStillness'

type Queue<T> = {
  stillness: ScrollStillness
  ask: () => Promise<T>
  /** Draws an answer; true when a list is on screen with it. */
  show: (answer: T) => boolean
  /** When the oldest request that no query has taken was made. */
  since: number | null
  listed: boolean
  running: boolean
  /** Counts the stops: what began before the last one asks and draws no more. */
  run: number
}

// The first list never waits. Null when there is nothing to wait for, so that
// nothing is put off.
const still = <T>(queue: Queue<T>, deadline: number) => (queue.listed ? queue.stillness.still(deadline) : null)

// One query for everything asked until now. An answer held for the scroll while
// another request arrived is dropped: the next query serves both, and keeps the
// deadline of the oldest.
async function serve<T>(queue: Queue<T>, oldest: number) {
  const run = queue.run
  const before = still(queue, oldest + MAX_WAIT_MS)
  if (before) await before
  if (run !== queue.run) return
  queue.since = null
  const answer = await queue.ask()
  const after = still(queue, oldest + MAX_WAIT_MS)
  if (after) await after
  if (run !== queue.run) return
  if (after && queue.since !== null) queue.since = oldest
  else queue.listed = queue.show(answer) || queue.listed
}

// One query at a time, so that an old answer never lands after a newer one.
async function drain<T>(queue: Queue<T>) {
  const run = queue.run
  queue.running = true
  while (run === queue.run && queue.since !== null) {
    // Requests of the same tick join.
    await Promise.resolve()
    if (run === queue.run) await serve(queue, queue.since)
  }
  if (run === queue.run) queue.running = false
}

/**
 * Asks on request. An update of a list on screen waits for the scroll to stop,
 * both to be asked for and to be shown, at most `MAX_WAIT_MS`. `stop` gives up
 * on what is waiting or on its way; a later request starts again. `ask` must not
 * reject.
 */
export function heldQueue<T>(stillness: ScrollStillness, ask: Queue<T>['ask'], show: Queue<T>['show']) {
  const queue: Queue<T> = { stillness, ask, show, since: null, listed: false, running: false, run: 0 }
  const request = () => {
    queue.since ??= performance.now()
    if (!queue.running) void drain(queue)
  }
  const stop = () => void Object.assign(queue, { run: queue.run + 1, since: null, running: false })
  return { request, stop }
}
