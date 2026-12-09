import { useCallback, useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { loadContent } from '@/features/document/documentData'
import type { OpenDocument, StageContent } from '@/features/document/types'
import { inboxSource } from './inboxData'
import type { InboxItem } from './types'

type Loaded = { key: string; content: StageContent }

/** Each retry or password is a new attempt. */
type Attempt = { count: number; password: string | null }

const LOADING: StageContent = { status: 'loading' }

// A file of the inbox in the Reader, as a preview (specs/09-entrada.md,
// "Ações"): its content comes from the inbox folder, and nothing is recorded,
// neither a recent nor a reading position.
export function usePreview(item: InboxItem) {
  const { t } = useTranslation()
  const [attempt, setAttempt] = useState<Attempt>({ count: 0, password: null })
  const [loaded, setLoaded] = useState<Loaded | null>(null)
  const key = `${item.key}:${attempt.count}`
  useEffect(() => {
    let current = true
    void loadContent(item, inboxSource(item.fileName), attempt.password).then((content) => {
      if (current) setLoaded({ key, content })
    })
    return () => {
      current = false
    }
  }, [item, key, attempt.password])
  const retry = useCallback(() => setAttempt((value) => ({ ...value, count: value.count + 1 })), [])
  const submitPassword = useCallback((password: string) => setAttempt(({ count }) => ({ count: count + 1, password })), [])
  const document: OpenDocument = { ...item, id: item.key, folders: [t('inbox.title')], derived: false, conversions: [], position: null }
  return { document, content: loaded?.key === key ? loaded.content : LOADING, retry, submitPassword }
}
