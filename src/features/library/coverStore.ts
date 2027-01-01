import { documentCover } from './api'
import { enqueueCover } from './coverLoader'

/** `pending` until the answer arrives; `none` draws the template of the format. */
export type Cover = { url: string } | 'pending' | 'none'

type Show = (cover: Cover) => void

type Entry = {
  cover: Cover
  readers: Set<Show>
  /** A request waits for its turn or for its answer. */
  asking: boolean
  /** Its turn came: it no longer leaves the queue. */
  started: boolean
  dequeue: () => boolean
}

// How many covers nobody shows are kept. A cover JPEG (at most 480 px wide)
// averages about 64 KB, so this holds some 13 MB.
export const MAX_IDLE_COVERS = 200

// One request and one blob URL for each version of a document, shared by
// everyone who shows it (Design/specs/04-home.md, "Capa"). An answer without
// image, empty or failed, is only kept while someone shows it: the core has its
// own record of the documents without cover.
export class CoverStore {
  private readonly entries = new Map<string, Entry>()
  /** The keys nobody shows, the one that left first at the front. */
  private readonly idle = new Set<string>()
  private readonly limit: number

  constructor(limit: number) {
    this.limit = limit
  }

  /**
   * Shows the cover under `key` to `show`, now and when it arrives, asking
   * again if the last answer had no image. `release` ends it; `leaveQueue` ends
   * it only while the request waits for its turn.
   */
  watch(key: string, id: string, show: Show) {
    const entry = this.entries.get(key) ?? this.open(key)
    this.idle.delete(key)
    entry.readers.add(show)
    if (typeof entry.cover !== 'object') this.ask(key, id, entry)
    show(entry.cover)
    const release = () => this.release(key, entry, show)
    const leaveQueue = () => {
      if (!entry.asking || entry.started) return false
      release()
      return true
    }
    return { release, leaveQueue }
  }

  /** Releases every cover, as the workspace closes. */
  clear() {
    for (const [key, entry] of this.entries) {
      entry.dequeue()
      this.drop(key)
    }
  }

  private open(key: string): Entry {
    const entry: Entry = { cover: 'pending', readers: new Set(), asking: false, started: false, dequeue: () => false }
    this.entries.set(key, entry)
    return entry
  }

  private ask(key: string, id: string, entry: Entry) {
    if (entry.asking) return
    entry.asking = true
    entry.started = false
    entry.dequeue = enqueueCover(() => this.load(key, id, entry))
  }

  // A failed request is a document without cover, with no message.
  private async load(key: string, id: string, entry: Entry) {
    entry.started = true
    const bytes = await documentCover(id).catch(() => null)
    if (this.entries.get(key) !== entry) return
    entry.asking = false
    entry.cover = bytes?.byteLength ? { url: URL.createObjectURL(new Blob([bytes], { type: 'image/jpeg' })) } : 'none'
    entry.readers.forEach((show) => show(entry.cover))
    if (entry.readers.size === 0) this.settle(key, entry)
  }

  private release(key: string, entry: Entry, show: Show) {
    if (this.entries.get(key) !== entry) return
    entry.readers.delete(show)
    if (entry.readers.size > 0) return
    // A request on its way settles the entry when it answers.
    if (!entry.asking || entry.dequeue()) this.settle(key, entry)
  }

  /** Nobody shows the entry: only an image is worth keeping. */
  private settle(key: string, entry: Entry) {
    if (typeof entry.cover === 'object') this.keep(key)
    else this.entries.delete(key)
  }

  private keep(key: string) {
    this.idle.add(key)
    for (const oldest of this.idle) {
      if (this.idle.size <= this.limit) return
      this.drop(oldest)
    }
  }

  private drop(key: string) {
    const cover = this.entries.get(key)?.cover
    if (typeof cover === 'object') URL.revokeObjectURL(cover.url)
    this.entries.delete(key)
    this.idle.delete(key)
  }
}
