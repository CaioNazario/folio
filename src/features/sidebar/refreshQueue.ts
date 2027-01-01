import type { RelativePath } from '@/lib/bindings/RelativePath'
import { whenFree } from '@/lib/hold'
import { pathKey } from './sidebarData'

/** The folders to reconcile; null for every expanded one. */
export type Asked = RelativePath[] | null

function merge(waiting: Asked | undefined, asked: Asked): Asked {
  if (waiting === undefined) return asked
  if (waiting === null || asked === null) return null
  return [...new Map([...waiting, ...asked].map((path) => [pathKey(path), path])).values()]
}

// One run at a time: what is asked for meanwhile, or while the screen is held,
// joins into a single next run. `run` must not reject.
export function refreshQueue(run: (asked: Asked) => Promise<void>) {
  let next: Asked | undefined
  let running = false
  async function drain() {
    running = true
    while (next !== undefined) {
      await whenFree()
      const asked = next
      next = undefined
      await run(asked)
    }
    running = false
  }
  return (asked: Asked) => {
    next = merge(next, asked)
    if (!running) void drain()
  }
}
