import type { RefObject } from 'react'
import { isAndroid } from '@/lib/platform'

/**
 * What takes the focus after the search and the filters are cleared, or a
 * search is tried again: the search field, but on Android, where that would
 * open the keyboard, the filters (Design/specs/12-android.md).
 */
export function useClearedFocus(fieldRef: RefObject<HTMLElement | null>, filtersRef: RefObject<HTMLElement | null>) {
  return isAndroid() ? filtersRef : fieldRef
}
