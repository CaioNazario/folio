import { Maximize, Minimize } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { cn } from '@/lib/utils'

const ICON = 'absolute transition-opacity duration-160 ease-in-out'

type FullscreenButtonProps = { fullscreen: boolean; onToggle: () => void; variant?: 'icon' | 'floating' }

// Fullscreen toggle with the maximize/minimize crossfade: floating over the
// stage to enter, in the header to leave (Design/specs/14-fullscreen.md).
export function FullscreenButton({ fullscreen, onToggle, variant = 'icon' }: FullscreenButtonProps) {
  const { t } = useTranslation()
  const label = fullscreen ? t('document.stage.exitFullscreen') : t('document.stage.enterFullscreen')
  return (
    <Button variant={variant} title={label} aria-label={label} onClick={onToggle} className="relative">
      <Maximize className={cn(ICON, fullscreen ? 'opacity-0' : 'opacity-100')} />
      <Minimize className={cn(ICON, fullscreen ? 'opacity-100' : 'opacity-0')} />
    </Button>
  )
}
