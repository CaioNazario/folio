import { Expand, Shrink } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'

type FitContentButtonProps = { fitted: boolean; onToggle: () => void }

// "Ajustar ao conteúdo", beside the zoom buttons in Android's drawer layout
// (Design/specs/12-android.md, "Visualização de documento"): zooms until the
// page's text fills the width; pressed again, back to the zoom before.
export function FitContentButton({ fitted, onToggle }: FitContentButtonProps) {
  const { t } = useTranslation()
  const label = fitted ? t('document.stage.unfit') : t('document.stage.fitContent')
  return (
    <Button variant="iconSmall" title={label} aria-label={label} aria-pressed={fitted} onClick={onToggle} className="drawer:size-11">
      {fitted ? <Shrink /> : <Expand />}
    </Button>
  )
}
