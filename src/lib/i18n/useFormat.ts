import { useTranslation } from 'react-i18next'
import { formatCalendarAge, formatDateTime, formatFullDateTime, formatFullDateTimeUtc, formatNumber, formatPercent, formatReadingProgress, formatRelativeTime, formatSize, formatYear } from './format'

// Formatters bound to the active language; re-render on language change.
export function useFormat() {
  const { i18n } = useTranslation()
  const language = i18n.language === 'en' ? 'en' : 'pt-BR'
  return {
    number: (value: number) => formatNumber(value, language),
    percent: (ratio: number) => formatPercent(ratio, language),
    readingProgress: (ratio: number) => formatReadingProgress(ratio, language),
    year: (date: Date, timeZone?: 'UTC') => formatYear(date, language, timeZone),
    size: (bytes: number) => formatSize(bytes, language),
    relativeTime: (date: Date, now: Date) => formatRelativeTime(date, now, language),
    calendarAge: (date: Date, now: Date) => formatCalendarAge(date, now, language),
    dateTime: (date: Date) => formatDateTime(date, language),
    fullDateTime: (date: Date) => formatFullDateTime(date, language),
    fullDateTimeUtc: (date: Date) => formatFullDateTimeUtc(date, language),
  }
}
