import { ArrowLeftRight, FileText } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import type { DocumentFormat } from '../types'

type ConvertMenuProps = {
  conversions: DocumentFormat[]
  open: boolean
  onOpenChange: (open: boolean) => void
  onConvert: (format: DocumentFormat) => void
}

// "Converter" dropdown (Design/specs/05-document-view.md, 5.2). Lists only the
// conversions available for the open document. In Android's drawer layout
// its button hides, and "Converter para…" of Mais opens it (12-android.md).
export function ConvertMenu({ conversions, open, onOpenChange, onConvert }: ConvertMenuProps) {
  const { t } = useTranslation()
  return (
    <DropdownMenu open={open} onOpenChange={onOpenChange} modal={false}>
      <DropdownMenuTrigger asChild disabled={conversions.length === 0}>
        {/* In a narrow bar, the icon alone: the reference's 1000px of main
            area, less the 24px of padding of the bar. */}
        <Button title={t('document.convert')} aria-label={t('document.convert')} className="font-bold drawer:hidden [&_svg]:size-[18px]">
          <ArrowLeftRight aria-hidden="true" />
          <span className="@max-[977px]/bar:hidden">{t('document.convert')}</span>
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent className="w-[230px]">
        <DropdownMenuLabel>{t('document.convertTo')}</DropdownMenuLabel>
        {conversions.map((format) => (
          <DropdownMenuItem key={format} onSelect={() => onConvert(format)}>
            <FileText aria-hidden="true" />
            {t(`document.formats.${format}`)}
          </DropdownMenuItem>
        ))}
        <p className="mx-3 my-1.5 text-caption leading-[18.2px] text-tx-8">
          {t('document.convertNote')}
        </p>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
