import { type ClipboardEvent, useId } from 'react'
import { useTranslation } from 'react-i18next'
import { Input } from '@/components/ui/input'
import type { ModifiedPeriod } from '@/lib/bindings/ModifiedPeriod'
import { useSearchActions, useSearchValue } from '../librarySearch-context'
import { FILTER_LINE } from './filterLine'

const PERIODS: ModifiedPeriod[] = ['any', 'last7Days', 'last30Days', 'thisYear', 'earlierYears']

const HEADING = 'm-0 mx-[11px] mt-2.5 mb-[5px] text-caption leading-[18.2px] font-bold text-tx-8'

const FOCUS = 'outline-none focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-link'

function ModifiedRadios() {
  const { t } = useTranslation()
  const chosen = useSearchValue((state) => state.chosen.modified)
  const { setModified } = useSearchActions()
  const group = useId()
  return (
    <div role="radiogroup" aria-labelledby={`${group}-heading`}>
      <h4 id={`${group}-heading`} className={HEADING}>
        {t('library.date.modified')}
      </h4>
      {PERIODS.map((period) => (
        <label key={period} className={FILTER_LINE}>
          {/* Only the chosen one is reached by Tab, also by the trap of the menu. */}
          <input type="radio" name={group} tabIndex={chosen === period ? 0 : -1} checked={chosen === period} onChange={() => setModified(period)} className={`m-0 size-[17px] shrink-0 cursor-pointer accent-link ${FOCUS}`} />
          <span className="flex-1">{t(`library.date.period.${period}`)}</span>
        </label>
      ))}
    </div>
  )
}

// A paste replaces the year, without the spaces around it: maxLength alone
// would refuse it over a full field and count the spaces.
function pastedYear(event: ClipboardEvent) {
  event.preventDefault()
  return event.clipboardData.getData('text').trim().slice(0, 4)
}

// The radius is forced: the merge of classes does not know the numbered radii,
// and that of the primitive would stay.
function YearField({ end }: { end: 'yearFrom' | 'yearTo' }) {
  const { t } = useTranslation()
  const typed = useSearchValue((state) => state.chosen[end])
  const { setYear } = useSearchActions()
  const key = end === 'yearFrom' ? 'from' : 'to'
  return (
    <Input
      value={typed}
      onChange={(event) => setYear(end, event.target.value)}
      onPaste={(event) => setYear(end, pastedYear(event))}
      maxLength={4}
      inputMode="numeric"
      placeholder={t(`library.date.${key}`)}
      aria-label={t(`library.date.${key}Year`)}
      className="h-9 w-[92px] rounded-7! border-bar bg-surf-1 text-tx-2 drawer:min-h-11 android:min-h-11"
    />
  )
}

// The two parts of the menu of the dates, which combine. It scrolls when the
// window is short.
export function DateFields() {
  const { t } = useTranslation()
  const heading = useId()
  return (
    <div className="min-h-0 overflow-y-auto">
      <ModifiedRadios />
      <div role="group" aria-labelledby={heading}>
        <h4 id={heading} className={HEADING}>
          {t('library.date.years')}
        </h4>
        <div className="flex items-center gap-2 px-2.5 pt-0.5 pb-2">
          <YearField end="yearFrom" />
          {t('library.date.between')}
          <YearField end="yearTo" />
        </div>
      </div>
    </div>
  )
}
