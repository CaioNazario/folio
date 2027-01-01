import { describe, expect, test } from 'vitest'
import { formatCalendarAge, formatDateTime, formatFullDateTime, formatRelativeTime, formatSize } from './format'

const NOW = new Date(2026, 2, 20, 12, 0)
const ago = (seconds: number) => new Date(NOW.getTime() - seconds * 1000)

describe('formatSize', () => {
  test.each([
    [42 * 1024, '42 KB', '42 KB'],
    [310 * 1024, '310 KB', '310 KB'],
    [4.1 * 1024 ** 2, '4,1 MB', '4.1 MB'],
    [3.2 * 1024 ** 3, '3,2 GB', '3.2 GB'],
    [512, '512 B', '512 B'],
  ])('%d bytes', (bytes, ptText, enText) => {
    expect(formatSize(bytes, 'pt-BR')).toBe(ptText)
    expect(formatSize(bytes, 'en')).toBe(enText)
  })
})

describe('formatRelativeTime', () => {
  test.each([
    [2 * 86400, 'há 2 d', '2d ago'],
    [11 * 86400, 'há 11 d', '11d ago'],
    [3 * 3600, 'há 3 h', '3h ago'],
    [5 * 60, 'há 5 min', '5m ago'],
    [10, 'agora', 'now'],
    [70 * 86400, 'há 2 meses', '2mo ago'],
  ])('%d seconds ago', (seconds, ptText, enText) => {
    expect(formatRelativeTime(ago(seconds), NOW, 'pt-BR')).toBe(ptText)
    expect(formatRelativeTime(ago(seconds), NOW, 'en')).toBe(enText)
  })
})

describe('formatCalendarAge', () => {
  const at1am = new Date(2026, 2, 20, 1, 0)

  test.each([
    [new Date(2026, 2, 20, 0, 10), 'hoje', 'today'],
    [new Date(2026, 2, 19, 23, 0), 'ontem', 'yesterday'],
    [new Date(2026, 2, 18, 12, 0), 'há 2 dias', '2 days ago'],
    [new Date(2026, 1, 18, 12, 0), 'há 30 dias', '30 days ago'],
    [new Date(2026, 1, 17, 12, 0), 'há 1 mês', '1 month ago'],
    [new Date(2026, 1, 3, 12, 0), 'há 1 mês', '1 month ago'],
    [new Date(2025, 2, 21, 12, 0), 'há 12 meses', '12 months ago'],
    [new Date(2025, 2, 20, 12, 0), 'há 1 ano', '1 year ago'],
    [new Date(2023, 2, 1, 12, 0), 'há 3 anos', '3 years ago'],
    [new Date(2026, 2, 25, 12, 0), 'hoje', 'today'],
  ])('counts calendar days: %s', (date, ptText, enText) => {
    expect(formatCalendarAge(date, at1am, 'pt-BR')).toBe(ptText)
    expect(formatCalendarAge(date, at1am, 'en')).toBe(enText)
  })

  test('says nothing of an impossible date', () => {
    expect(formatCalendarAge(new Date(9e15), at1am, 'pt-BR')).toBeNull()
  })
})

describe('formatDateTime', () => {
  test('formats day, short month and 24h time', () => {
    const date = new Date(2026, 2, 18, 21, 30)

    expect(formatDateTime(date, 'pt-BR')).toBe('18 mar, 21:30')
    expect(formatDateTime(date, 'en')).toBe('Mar 18, 21:30')
  })
})

describe('formatFullDateTime', () => {
  test('formats a full date with the year', () => {
    const date = new Date(2026, 2, 18, 21, 30)

    expect(formatFullDateTime(date, 'pt-BR')).toBe('18 de mar. de 2026, 21:30')
    expect(formatFullDateTime(date, 'en')).toBe('Mar 18, 2026, 21:30')
  })
})
