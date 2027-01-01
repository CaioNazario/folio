import { useTranslation } from 'react-i18next'
import { dates } from './chosen'
import { useSearchValue } from './librarySearch-context'

// The years go as they are, without a thousands separator.
function useYearsText() {
  const { t } = useTranslation()
  const from = useSearchValue(({ chosen }) => dates(chosen).yearFrom)
  const to = useSearchValue(({ chosen }) => dates(chosen).yearTo)
  if (from === undefined) return to === undefined ? undefined : t('library.date.until', { year: String(to) })
  if (to === undefined) return t('library.date.since', { year: String(from) })
  return from === to ? String(from) : t('library.date.range', { from: String(from), to: String(to) })
}

/** What the button of the dates says: the period, the years, or how many of the two. */
export function useDateText() {
  const { t } = useTranslation()
  const modified = useSearchValue(({ chosen }) => chosen.modified)
  const years = useYearsText()
  const period = modified === 'any' ? undefined : t(`library.date.period.${modified}`)
  const name = t('library.date.name')
  if (period && years) return { name, text: t('library.filter.several', { name, count: 2 }), active: true }
  const value = period ?? years
  if (!value) return { name, text: name, active: false }
  return { name, text: value, label: t('library.filter.one', { name, value }), active: true }
}
