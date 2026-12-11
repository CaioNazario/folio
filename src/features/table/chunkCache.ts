import type { TableCell } from '@/lib/bindings/TableCell'
import type { TableRows } from '@/lib/bindings/TableRows'
import { CHUNK, MAX_CHUNKS } from './tableLayout'

/**
 * A run of rows, and how many rows the counting had found when it was read.
 * A partial chunk got fewer rows than it asked for and fewer than there are:
 * the core caps each answer by cells (specs/12-tabelas.md).
 */
export type Chunk = { rows: TableCell[][]; counted: number; partial: boolean }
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
  return new Map([[0, { rows: initial.rows, counted: initial.counted, partial: isPartial(initial.rows, 0, initial.counted) }]])
}

// `rows` of the chunk `index` are short of the rows the counting found.
export function isPartial(rows: TableCell[][], index: number, counted: number): boolean {
  return rows.length > 0 && rows.length < Math.min(CHUNK, counted - index * CHUNK)
}

// A chunk is stale when it holds fewer rows than the counting has reached
// since (it was read before those rows were found), or when it is partial.
export function isStale(chunk: Chunk | undefined, index: number, total: number): boolean {
  if (!chunk) return true
  const expected = Math.min(CHUNK, total - index * CHUNK)
  return chunk.rows.length < expected && (chunk.counted < total || chunk.partial)
}

// Drops the chunks farthest from `center` once there are more than the limit.
export function evict(chunks: Chunks, center: number) {
  while (chunks.size > MAX_CHUNKS) {
    const byDistance = [...chunks.keys()].sort((a, b) => Math.abs(b - center) - Math.abs(a - center))
    chunks.delete(byDistance[0])
  }
}
