import { ChevronDown } from 'lucide-react'
import { useRef } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import type { LibraryScope } from '@/lib/bindings/LibraryScope'
import { useSearchActions, useSearchValue } from '../librarySearch-context'

const SCOPES: LibraryScope[] = ['all', 'title', 'author', 'subject', 'description', 'publisher', 'language']

// A choice gives the focus back to the field; closing without one, to the button.
function useFocusAfterChoice(onChosen: () => void) {
  const choseRef = useRef(false)
  const onCloseAutoFocus = (event: Event) => {
    if (!choseRef.current) return
    choseRef.current = false
    event.preventDefault()
    onChosen()
  }
  return { choseRef, onCloseAutoFocus }
}

// Where the text is looked for (Design/v9/specs/telas/menu-campo.md).
export function SearchScopeMenu({ onChosen }: { onChosen: () => void }) {
  const { t } = useTranslation()
  const scope = useSearchValue(({ chosen }) => chosen.scope)
  const { setScope } = useSearchActions()
  const { choseRef, onCloseAutoFocus } = useFocusAfterChoice(onChosen)
  const choose = (next: string) => {
    choseRef.current = true
    setScope(next as LibraryScope)
  }
  const name = t(`library.scope.${scope}`)
  return (
    <DropdownMenu modal={false}>
      <DropdownMenuTrigger asChild>
        <Button className="h-9 rounded-8! text-subheading leading-[22.4px]" aria-label={t('library.searchingIn', { scope: name })}>
          {name}
          <ChevronDown aria-hidden="true" className="size-[18px]" />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent className="w-[210px]" onCloseAutoFocus={onCloseAutoFocus}>
        <DropdownMenuLabel aria-hidden="true">{t('library.searchIn')}</DropdownMenuLabel>
        <DropdownMenuRadioGroup aria-label={t('library.searchIn')} value={scope} onValueChange={choose}>
          {SCOPES.map((option) => (
            <DropdownMenuRadioItem key={option} value={option} className="android:min-h-11">
              {t(`library.scope.${option}`)}
            </DropdownMenuRadioItem>
          ))}
        </DropdownMenuRadioGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
