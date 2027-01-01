// Runs `run` one call at a time: requests made meanwhile, or in the same tick,
// join into a single next run, so an old answer never lands after a newer one.
// `run` must not reject.
export function coalesce(run: () => Promise<void>) {
  let asked = false
  let running = false
  async function drain() {
    running = true
    while (asked) {
      await Promise.resolve()
      asked = false
      await run()
    }
    running = false
  }
  return () => {
    asked = true
    if (!running) void drain()
  }
}

type Pace = { timer?: ReturnType<typeof setTimeout>; pending: boolean }

function fire(pace: Pace, run: () => void, ms: number) {
  pace.pending = false
  run()
  pace.timer = setTimeout(() => {
    pace.timer = undefined
    if (pace.pending) fire(pace, run, ms)
  }, ms)
}

// Runs `run` at once and then at most once every `ms`; a request made meanwhile
// runs when the interval ends, so the last one is never lost.
export function throttle(run: () => void, ms: number) {
  const pace: Pace = { pending: false }
  const request = () => {
    if (pace.timer === undefined) return fire(pace, run, ms)
    pace.pending = true
  }
  const cancel = () => {
    clearTimeout(pace.timer)
    pace.timer = undefined
  }
  return { request, cancel }
}
