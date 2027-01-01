import { Calendar } from 'lucide-react'
import { useDateText } from '../useDateText'
import { DateFields } from './DateFields'
import { FilterPopover } from './FilterPopover'

// The filter of the dates of the Home (Design/v9/specs/telas/menu-data.md).
export function DateFilterMenu() {
  return (
    <FilterPopover icon={Calendar} {...useDateText()} className="w-[280px]">
      <DateFields />
    </FilterPopover>
  )
}
