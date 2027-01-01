import { useEffect } from 'react'

// What the user is in the middle of (a drag, a name being typed): work that
// would change the screen under them waits until nothing holds it.

let holds = 0
const waiting: (() => void)[] = []

function release() {
  holds -= 1
  if (holds === 0) waiting.splice(0).forEach((resume) => resume())
}

/** Resolves once nothing holds the screen. */
export async function whenFree(): Promise<void> {
  while (holds > 0) await new Promise<void>((resume) => waiting.push(resume))
}

/** Holds the screen while `active`. */
export function useHold(active: boolean) {
  useEffect(() => {
    if (!active) return
    holds += 1
    return release
  }, [active])
}
