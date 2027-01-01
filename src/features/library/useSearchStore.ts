import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { librarySearchStore } from './librarySearchStore'
import { useToday } from './useToday'

export function useSearchStore() {
  const { i18n } = useTranslation()
  const [store] = useState(() => librarySearchStore(() => i18n.language))
  useEffect(() => store.stop, [store])
  const today = useToday()
  useEffect(() => store.dayChanged(), [store, today])
  // The languages are searched by their name in the interface's.
  useEffect(() => store.askAgain(), [store, i18n.language])
  return store
}
