import { documentCover } from './api'
import { enqueueCover } from './coverLoader'
import { watchNearView } from './nearView'

/** `pending` until the answer arrives; `none` draws the template of the format. */
export type Cover = { url: string } | 'pending' | 'none'

type Show = (cover: Cover) => void

// One request for the cover of a document and the blob URL of its answer.
function coverJob(id: string, show: Show) {
  let url: string | undefined
  let discarded = false
  const run = async () => {
    // A failed request is a document without cover, with no message.
    const bytes = await documentCover(id).catch(() => null)
    if (discarded) return
    if (!bytes?.byteLength) return show('none')
    url = URL.createObjectURL(new Blob([bytes], { type: 'image/jpeg' }))
    show({ url })
  }
  const discard = () => {
    discarded = true
    if (url) URL.revokeObjectURL(url)
  }
  return { run, discard }
}

/**
 * Asks for the cover when `node` comes near the view; leaving before its turn
 * takes it out of the queue. The function returned discards the request.
 */
export function requestCoverWhenNear(node: Element, id: string, show: Show): () => void {
  const job = coverJob(id, show)
  let leave: (() => boolean) | undefined
  const stop = watchNearView(node, (near) => {
    if (near) leave ??= enqueueCover(job.run)
    else if (leave?.()) leave = undefined
  })
  return () => {
    stop()
    leave?.()
    job.discard()
  }
}
