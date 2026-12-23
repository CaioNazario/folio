import { useCallback, useEffect, useRef, useState } from 'react'
import type { Annotation } from '@/lib/bindings/Annotation'
import type { NewAnnotation } from '@/lib/bindings/NewAnnotation'
import { useReportError } from '@/lib/useReportError'
import { addAnnotation, deleteAnnotation, listAnnotations, updateAnnotation } from './api'

const SAVE_DELAY_MS = 400

export type AnnotationChange = Partial<Pick<Annotation, 'style' | 'color' | 'note'>>

const byPlace = (a: Annotation, b: Annotation) => a.chapter - b.chapter || a.start - b.start

// Writes to the backend, one after the other and in the order asked.
function useWriteQueue(report: (error: unknown) => void) {
  const queue = useRef(Promise.resolve())
  return useCallback((task: () => Promise<unknown>, failed?: () => void) => {
    queue.current = queue.current.then(task).then(
      () => undefined,
      (error: unknown) => {
        failed?.()
        report(error)
      },
    )
  }, [report])
}

// Edited annotations not yet written. A failed one stays pending, so the next
// flush tries again and no typed text is dropped.
function usePendingSaves(run: ReturnType<typeof useWriteQueue>) {
  const pending = useRef(new Map<string, Annotation>())
  const timer = useRef<number | undefined>(undefined)
  const flush = useCallback(() => {
    window.clearTimeout(timer.current)
    const edited = [...pending.current.values()]
    pending.current.clear()
    const keep = (item: Annotation) => pending.current.has(item.id) || pending.current.set(item.id, item)
    edited.forEach((item) => run(() => updateAnnotation(item), () => keep(item)))
  }, [run])
  const save = useCallback((item: Annotation, later: boolean) => {
    pending.current.set(item.id, item)
    window.clearTimeout(timer.current)
    if (later) timer.current = window.setTimeout(flush, SAVE_DELAY_MS)
    else flush()
  }, [flush])
  const forget = useCallback((id: string) => pending.current.delete(id), [])
  return { save, flush, forget }
}

function useSaver(report: (error: unknown) => void) {
  const run = useWriteQueue(report)
  const { save, flush, forget } = usePendingSaves(run)
  const drop = useCallback((id: string) => {
    forget(id)
    run(() => deleteAnnotation(id))
  }, [forget, run])
  useEffect(() => {
    window.addEventListener('beforeunload', flush)
    return () => {
      window.removeEventListener('beforeunload', flush)
      flush()
    }
  }, [flush])
  return { save, drop, flush }
}

function useLoaded(id: string, enabled: boolean, report: (error: unknown) => void) {
  const [items, setItems] = useState<Annotation[]>([])
  useEffect(() => {
    if (!enabled) return
    let current = true
    listAnnotations(id).then((list) => current && setItems(list ?? []), report)
    return () => {
      current = false
    }
  }, [id, enabled, report])
  return [items, setItems] as const
}

// The annotations of the open book. What is on screen is the newest version;
// the backend follows it.
export function useAnnotations(id: string, enabled: boolean) {
  const report = useReportError()
  const [items, setItems] = useLoaded(id, enabled, report)
  const { save, drop, flush } = useSaver(report)
  const add = async (annotation: NewAnnotation) => {
    const added = await addAnnotation(id, annotation).catch(report)
    if (added) setItems((list) => [...list, added].sort(byPlace))
    return added || null
  }
  const edit = (item: Annotation, change: AnnotationChange) => {
    const next = { ...item, ...change }
    setItems((list) => list.map((other) => (other.id === next.id ? next : other)))
    save(next, change.note !== undefined)
  }
  const remove = (annotationId: string) => {
    setItems((list) => list.filter((other) => other.id !== annotationId))
    drop(annotationId)
  }
  return { enabled, items, add, edit, remove, flush }
}

export type Annotations = ReturnType<typeof useAnnotations>
