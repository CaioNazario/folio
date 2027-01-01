import { LayoutGrid, List } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { usePreferences } from '@/features/preferences/preferences-context'

// Goes from the grid to the list and back; it shows the view it leads to.
export function ViewToggle() {
  const { t } = useTranslation()
  const { library_view: view, setLibraryView } = usePreferences()
  const next = view === 'grid' ? 'list' : 'grid'
  const label = t(next === 'list' ? 'library.showAsList' : 'library.showAsGrid')
  const Icon = next === 'list' ? List : LayoutGrid
  return (
    <Button variant="icon" aria-label={label} title={label} className="[&_svg]:size-[18px]" onClick={() => setLibraryView(next)}>
      <Icon aria-hidden="true" />
    </Button>
  )
}
