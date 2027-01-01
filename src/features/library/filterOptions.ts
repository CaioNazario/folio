import type { FilterCounts } from '@/lib/bindings/FilterCounts'
import type { Filter } from './chosen'
import { languageNames } from './languageNames'

/** A line of a filter's menu; the empty value is "without that data". */
export type FilterOption = { value: string; label: string; count: number }

/** What the values of a filter are called; `none` names the empty one. */
export function valueNames(values: string[], { filter, none, language }: { filter: Filter; none: string; language: string }) {
  // A Map: a value of a file may be named like a member of every object.
  const names = new Map(Object.entries(filter === 'languages' ? languageNames(values, language) : {}))
  const named = (value: string) => {
    if (value === '') return none
    if (filter === 'formats') return value.toUpperCase()
    // Standing alone in a menu, the name of a language starts in capital.
    const name = names.get(value)
    return name ? name.charAt(0).toLocaleUpperCase(language) + name.slice(1) : value
  }
  return values.map(named)
}

/** The values of a filter, the most frequent first and then by name. */
export function filterOptions(counts: FilterCounts[Filter], names: (values: string[]) => string[], language: string): FilterOption[] {
  const named = names(counts.map(({ value }) => value))
  const collator = new Intl.Collator(language)
  const options = counts.map(({ value, count }, at) => ({ value, count, label: named[at] }))
  return options.sort((a, b) => b.count - a.count || collator.compare(a.label, b.label))
}

const fold = (text: string) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()

/** Those whose name has `text`, whatever its accents and case. */
export function matching(options: FilterOption[], text: string): FilterOption[] {
  const wanted = fold(text.trim())
  return wanted ? options.filter(({ label }) => fold(label).includes(wanted)) : options
}
