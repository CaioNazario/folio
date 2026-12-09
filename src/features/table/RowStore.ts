import type { TableRows } from '@/lib/bindings/TableRows'
import { tableRows } from './api'
import { type Chunks, evict, isStale, mergeProgress, type Progress, progressOf, seedChunks } from './chunkCache'
import { reportFailure } from './tableErrors'
import { CHUNK, chunkOf, chunksIn, type Range } from './tableLayout'

const widest = (rows: TableRows['rows']) => rows.reduce((most, row) => Math.max(most, row.length), 0)

// The rows of an open table: fetched by chunk as the grid asks for them and
// kept in a bounded cache, with the progress of the counting. A store lives
// as long as one header choice of one open table.
export class RowStore {
  version = 0
  progress: Progress
  /** The widest row seen: lines with extra fields add unnamed columns. */
  columnsSeen: number
  /** Runs when the file changed on disk. */
  private onChanged: () => void = () => {}
  private readonly id: string
  private readonly chunks: Chunks
  private readonly asked = new Set<number>()
  private readonly listeners = new Set<() => void>()

  constructor(id: string, initial: TableRows) {
    this.id = id
    this.chunks = seedChunks(initial)
    this.progress = progressOf(initial)
    this.columnsSeen = widest(initial.rows)
  }

  subscribe = (listener: () => void) => {
    this.listeners.add(listener)
    return () => this.listeners.delete(listener)
  }

  setOnChanged(callback: () => void) {
    this.onChanged = callback
  }

  getVersion = () => this.version

  row(index: number) {
    return this.chunks.get(chunkOf(index))?.rows[index % CHUNK]
  }

  // Asks for the chunks of `range` that are missing or older than the count.
  ensure(range: Range) {
    const total = this.progress.counted
    for (const index of chunksIn(range)) {
      if (!this.asked.has(index) && isStale(this.chunks.get(index), index, total)) this.fetch(index)
    }
  }

  // One row is enough: every answer carries the count so far.
  poll() {
    tableRows(this.id, 0, 1).then((answer) => this.merge(answer), (error: unknown) => this.fail(error))
  }

  private fetch(index: number) {
    this.asked.add(index)
    tableRows(this.id, index * CHUNK, CHUNK)
      .then((answer) => this.accept(index, answer), (error: unknown) => this.fail(error))
      .finally(() => this.asked.delete(index))
  }

  private accept(index: number, answer: TableRows) {
    this.chunks.set(index, { rows: answer.rows, counted: answer.counted })
    evict(this.chunks, index)
    this.columnsSeen = Math.max(this.columnsSeen, widest(answer.rows))
    this.merge(answer)
  }

  private merge(answer: TableRows) {
    this.progress = mergeProgress(this.progress, progressOf(answer))
    this.version += 1
    this.listeners.forEach((listener) => listener())
  }

  private fail(error: unknown) {
    reportFailure(error, this.onChanged)
  }
}
