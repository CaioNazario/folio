import { BookOpen, ScrollText } from 'lucide-react'
import type { TFunction } from 'i18next'
import type { FontFamily } from '@/lib/bindings/FontFamily'
import type { Flow } from '@/lib/bindings/Flow'
import type { LineHeight } from '@/lib/bindings/LineHeight'
import type { ReadingStyle } from '@/lib/bindings/ReadingStyle'
import type { TextWidth } from '@/lib/bindings/TextWidth'
import type { Choice } from './ReadingSegmented'

/** The size of the text, in percent (specs/14-epub.md, "Preferências de leitura"). */
export const MIN_SIZE = 80
export const MAX_SIZE = 200
export const SIZE_STEP = 10

export const clampSize = (size: number) => Math.min(MAX_SIZE, Math.max(MIN_SIZE, size))

export const flowChoices = (t: TFunction): Choice<Flow>[] => [
  { value: 'paginated', label: t('epub.reading.paginated'), Icon: BookOpen },
  { value: 'scrolled', label: t('epub.reading.scrolled'), Icon: ScrollText },
]

export const styleChoices = (t: TFunction): Choice<ReadingStyle>[] => [
  { value: 'book', label: t('epub.reading.book') },
  { value: 'custom', label: t('epub.reading.custom') },
]

// Each family is written in its own font.
export const fontChoices = (t: TFunction): Choice<FontFamily>[] => [
  { value: 'book', label: t('epub.reading.fontBook') },
  { value: 'serif', label: t('epub.reading.serif'), style: { fontFamily: 'var(--font-serif)' } },
  { value: 'sans', label: t('epub.reading.sans'), style: { fontFamily: 'var(--font-sans)' } },
]

export const spacingChoices = (t: TFunction): Choice<LineHeight>[] => [
  { value: 'compact', label: t('epub.reading.compact') },
  { value: 'normal', label: t('epub.reading.normal') },
  { value: 'relaxed', label: t('epub.reading.relaxed') },
]

export const widthChoices = (t: TFunction): Choice<TextWidth>[] => [
  { value: 'narrow', label: t('epub.reading.narrow') },
  { value: 'medium', label: t('epub.reading.medium') },
  { value: 'wide', label: t('epub.reading.wide') },
]
