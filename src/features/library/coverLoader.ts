import { getDocumentCover } from './api'

// Cover bytes kept in memory, at most four requests at a time. A request
// nobody waits for anymore gives its turn away.
const MAX_REQUESTS = 4
const cache = new Map<string, Promise<ArrayBuffer | null>>()
const waiting: (() => void)[] = []
let running = 0

function takeTurn(): Promise<void> {
  if (running >= MAX_REQUESTS) return new Promise((resolve) => waiting.push(resolve))
  running += 1
  return Promise.resolve()
}

function endTurn() {
  const next = waiting.shift()
  if (next) return next()
  running -= 1
}

function request(id: string): Promise<ArrayBuffer | null> {
  const cached = cache.get(id)
  if (cached) return cached
  const made = getDocumentCover(id).then(
    (bytes) => (bytes?.byteLength ? bytes : null),
    // A failure is not kept: the next time the cover shows up, it asks again.
    () => (cache.delete(id), null),
  )
  cache.set(id, made)
  return made
}

export async function loadCover(id: string, signal: AbortSignal): Promise<ArrayBuffer | null> {
  const cached = cache.get(id)
  if (cached) return cached
  await takeTurn()
  try {
    return signal.aborted ? null : await request(id)
  } finally {
    endTurn()
  }
}

/** Drops the cover of a document whose file changed. */
export function forgetCover(id: string) {
  cache.delete(id)
}
