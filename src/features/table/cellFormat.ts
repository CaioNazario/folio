import type { TableCell } from '@/lib/bindings/TableCell'
import type { ActiveLanguage } from '@/lib/i18n/language'

/** The texts a boolean cell shows, in the active language. */
export type BooleanTexts = { true: string; false: string }

// The text a typed cell shows (Design/specs/15-tabela.md, "Valores das
// células da planilha"). A value that does not parse is shown as it came.
export function formatCell(cell: TableCell, language: ActiveLanguage, booleans: BooleanTexts): string {
  switch (cell.kind) {
    case 'Number':
      return formatNumberCell(cell.text, language)
    case 'Date':
      return formatDateCell(cell.text, language)
    case 'Boolean':
      return cell.text === 'true' ? booleans.true : booleans.false
    default:
      return cell.text
  }
}

function formatNumberCell(text: string, language: ActiveLanguage): string {
  const value = Number(text)
  if (text.trim() === '' || !Number.isFinite(value)) return text
  return numberFormat(language).format(value)
}

const ISO_DATETIME = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2}):(\d{2})$/

/** The days a sheet counts from: a time alone sits on one of them. */
const DAY_ZERO = new Set(['1899-12-30', '1899-12-31', '1904-01-01'])

// A local date and time, read and written in UTC so that no timezone moves it.
function formatDateCell(text: string, language: ActiveLanguage): string {
  const parts = ISO_DATETIME.exec(text)?.slice(1).map(Number)
  if (!parts) return text
  const [year, month, day, hour, minute, second] = parts
  const date = new Date(Date.UTC(year, month - 1, day, hour, minute, second))
  const onlyTime = DAY_ZERO.has(text.slice(0, 10))
  const midnight = hour === 0 && minute === 0 && second === 0
  const kind = onlyTime ? timeKind(second) : dateKind(midnight, second)
  return dateFormat(language, kind).format(date).replace(',', '')
}

const DATE = { year: 'numeric', month: '2-digit', day: '2-digit' } as const

const MINUTES = { hour: '2-digit', minute: '2-digit' } as const
const SECONDS = { ...MINUTES, second: '2-digit' } as const

const DATE_OPTIONS = {
  date: DATE,
  dateMinutes: { ...DATE, ...MINUTES },
  dateSeconds: { ...DATE, ...SECONDS },
  minutes: MINUTES,
  seconds: SECONDS,
} as const

type DateKind = keyof typeof DATE_OPTIONS

const timeKind = (second: number): DateKind => (second === 0 ? 'minutes' : 'seconds')

const dateKind = (midnight: boolean, second: number): DateKind => {
  if (midnight) return 'date'
  return second === 0 ? 'dateMinutes' : 'dateSeconds'
}

// Making a formatter costs far more than using one, and every cell of a sheet
// goes through here: each one is made once.
function once<T>(make: (key: string) => T): (key: string) => T {
  const made = new Map<string, T>()
  return (key) => {
    const known = made.get(key) ?? make(key)
    made.set(key, known)
    return known
  }
}

const numberFormat = once((language) => new Intl.NumberFormat(language, { useGrouping: false, maximumFractionDigits: 10 }))

const dateFormatOf = once((key) => {
  const [language, kind] = key.split(' ')
  return new Intl.DateTimeFormat(language, { ...DATE_OPTIONS[kind as DateKind], timeZone: 'UTC' })
})

const dateFormat = (language: ActiveLanguage, kind: DateKind) => dateFormatOf(`${language} ${kind}`)
