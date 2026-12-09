import type { TableCell } from '@/lib/bindings/TableCell'
import type { TableRows } from '@/lib/bindings/TableRows'
import { CHUNK, MAX_CHUNKS } from './tableLayout'

/** A run of rows, and how many rows the counting had found when it was read. */
export type Chunk = { rows: TableCell[][]; counted: number }
export type Chunks = Map<number, Chunk>

export type Progress = Pick<TableRows, 'counted' | 'complete' | 'failedAfterRow'>

export const progressOf = ({ counted, complete, failedAfterRow }: TableRows): Progress => ({ counted, complete, failedAfterRow })

// The counting only moves forward: a late answer never shrinks the total.
export function mergeProgress(previous: Progress, next: Progress): Progress {
  return {
    counted: Math.max(previous.counted, next.counted),
    complete: previous.complete || next.complete,
    failedAfterRow: next.failedAfterRow ?? previous.failedAfterRow,
  }
}

export function seedChunks(initial: TableRows): Chunks {
  return new Map([[0, { rows: initial.rows, counted: initial.counted }]])
}

// A chunk is stale when it holds fewer rows than the counting has reached
// since: it was read before those rows were found.
export function isStale(chunk: Chunk | undefined, index: number, total: number): boolean {
  if (!chunk) return true
  const expected = Math.min(CHUNK, total - index * CHUNK)
  return chunk.rows.length < expected && chunk.counted < total
}

// Drops the chunks farthest from `center` once there are more than the limit.
export function evict(chunks: Chunks, center: number) {
  while (chunks.size > MAX_CHUNKS) {
    const byDistance = [...chunks.keys()].sort((a, b) => Math.abs(b - center) - Math.abs(a - center))
    chunks.delete(byDistance[0])
  }
}
