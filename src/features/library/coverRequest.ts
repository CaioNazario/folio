import type { CoverStore, Cover } from './coverStore'
import { watchNearView } from './nearView'

type CoverReader = { store: CoverStore; key: string; id: string; show: (cover: Cover) => void }

/**
 * Asks for the cover once `node` is near the view and its place is shown;
 * leaving either before its turn takes it out of the queue. A cover already
 * asked for is kept until `release`.
 */
export function coverRequest(node: Element, { store, key, id, show }: CoverReader) {
  let watched: ReturnType<CoverStore['watch']> | undefined
  let near = false
  let shown = false
  const sync = () => {
    if (near && shown) watched ??= store.watch(key, id, show)
    else if (watched?.leaveQueue()) watched = undefined
  }
  const setShown = (value: boolean) => {
    shown = value
    sync()
  }
  const stop = watchNearView(node, (value) => { near = value; sync() })
  const release = () => {
    stop()
    watched?.release()
  }
  return { setShown, release }
}
