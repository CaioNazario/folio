import type { ActiveLanguage } from './language'

// Number, size and date formatting for the active language
// (Design/specs/11-i18n.md, "O que é traduzido").

export function formatNumber(value: number, language: ActiveLanguage): string {
  return new Intl.NumberFormat(language).format(value)
}

// 1 → "100%".
export function formatPercent(ratio: number, language: ActiveLanguage): string {
  return new Intl.NumberFormat(language, { style: 'percent' }).format(ratio)
}

const SIZE_UNITS = ['B', 'KB', 'MB', 'GB', 'TB']

// How far a document was read: 100% only once it was read to the end.
export function formatReadingProgress(ratio: number, language: ActiveLanguage): string {
  return formatPercent(ratio < 1 ? Math.min(ratio, 0.99) : ratio, language)
}

export function formatSize(bytes: number, language: ActiveLanguage): string {
  const exponent = bytes < 1024 ? 0 : Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), SIZE_UNITS.length - 1)
  const value = bytes / 1024 ** exponent
  const digits = exponent > 0 && value < 10 ? 1 : 0
  const number = new Intl.NumberFormat(language, { maximumFractionDigits: digits }).format(value)
  return `${number} ${SIZE_UNITS[exponent]}`
}

const MINUTE = 60
const HOUR = 60 * MINUTE
const DAY = 24 * HOUR
const MONTH = 30 * DAY
const YEAR = 365 * DAY

const RELATIVE_STEPS: [limit: number, unit: Intl.RelativeTimeFormatUnit, size: number][] = [
  [HOUR, 'minute', MINUTE],
  [DAY, 'hour', HOUR],
  [MONTH, 'day', DAY],
  [YEAR, 'month', MONTH],
  [Infinity, 'year', YEAR],
]

export function formatRelativeTime(date: Date, now: Date, language: ActiveLanguage): string {
  const seconds = Math.max(0, (now.getTime() - date.getTime()) / 1000)
  if (seconds < MINUTE) {
    return new Intl.RelativeTimeFormat(language, { style: 'narrow', numeric: 'auto' }).format(0, 'second')
  }
  const [, unit, size] = RELATIVE_STEPS.find(([limit]) => seconds < limit) ?? RELATIVE_STEPS[4]
  const text = new Intl.RelativeTimeFormat(language, { style: 'narrow' }).format(-Math.floor(seconds / size), unit)
  return language === 'pt-BR' ? adjustPortugueseRelative(text) : text
}

// The design writes "há 2 d" where ICU gives "há 2 dias", and drops the
// abbreviation dot ("há 5 min.").
function adjustPortugueseRelative(text: string): string {
  return text.replace(/ dias?$/, ' d').replace(/\.$/, '')
}

const DATE_TIME_OPTIONS: Intl.DateTimeFormatOptions = {
  day: 'numeric',
  month: 'short',
  hour: '2-digit',
  minute: '2-digit',
  hourCycle: 'h23',
}

export function formatDateTime(date: Date, language: ActiveLanguage): string {
  const formatter = new Intl.DateTimeFormat(language, DATE_TIME_OPTIONS)
  if (language === 'en') return formatter.format(date)
  // ICU gives "18 de mar., 21:30"; the design wants "18 mar, 21:30".
  const parts = Object.fromEntries(formatter.formatToParts(date).map((part) => [part.type, part.value]))
  return `${parts.day} ${parts.month.replace('.', '')}, ${parts.hour}:${parts.minute}`
}

const FULL_DATE_TIME_OPTIONS: Intl.DateTimeFormatOptions = { dateStyle: 'medium', timeStyle: 'short', hourCycle: 'h23' }

// "18 de mar. de 2026, 21:30": with the year, for Properties.
export function formatFullDateTime(date: Date, language: ActiveLanguage): string {
  return new Intl.DateTimeFormat(language, FULL_DATE_TIME_OPTIONS).format(date)
}

// The same, in UTC: a photo's date holds the camera's clock numbers as if
// they were UTC, so no time zone is applied (specs/13-imagens.md).
export function formatFullDateTimeUtc(date: Date, language: ActiveLanguage): string {
  return new Intl.DateTimeFormat(language, { ...FULL_DATE_TIME_OPTIONS, timeZone: 'UTC' }).format(date)
}

/** The year of a date, in the local calendar or, for a declared date, in UTC. */
export function formatYear(date: Date, language: ActiveLanguage, timeZone?: 'UTC'): string {
  return new Intl.DateTimeFormat(language, { year: 'numeric', timeZone }).format(date)
}

const calendarDay = (date: Date) => Date.UTC(date.getFullYear(), date.getMonth(), date.getDate())

function calendarStep(days: number): [number, Intl.RelativeTimeFormatUnit] {
  if (days < 31) return [days, 'day']
  if (days < 365) return [Math.floor(days / 30), 'month']
  return [Math.floor(days / 365), 'year']
}

// "hoje", "ontem", "há 2 dias", then months and years: how many calendar days
// ago, not how many hours (Design/specs/04-home.md, "Continuar lendo"). The
// future counts as today; null for a date past what a Date holds.
export function formatCalendarAge(date: Date, now: Date, language: ActiveLanguage): string | null {
  const days = Math.max(0, Math.round((calendarDay(now) - calendarDay(date)) / (DAY * 1000)))
  if (Number.isNaN(days)) return null
  const [count, unit] = calendarStep(days)
  // Words only for today and yesterday: "auto" would also say "anteontem".
  const numeric = days < 2 ? 'auto' : 'always'
  return new Intl.RelativeTimeFormat(language, { numeric }).format(0 - count, unit)
}
