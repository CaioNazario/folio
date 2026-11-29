import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { Dialog } from '@/components/ui/dialog'
import type { Format } from '@/lib/bindings/Format'
import type { ConvertPicker } from '../useConvertPicker'
import { FolderBrowser } from './FolderBrowser'

type ConvertPickerDialogProps = { picker: ConvertPicker; onConvert: (format: Format) => void }

const OPTION = 'w-full cursor-pointer rounded-12 px-[9px] py-[7px] text-left text-[13px] text-tx-1 hover:bg-hover-3'

// "Converter arquivo" (Design/specs/04-home.md): the document, found folder
// by folder, then the formats it converts to, as in the Reader's menu.
export function ConvertPickerDialog({ picker, onConvert }: ConvertPickerDialogProps) {
  const { t } = useTranslation()
  const { picked } = picker
  return (
    <Dialog open={picker.open} onOpenChange={(open) => !open && picker.close()} title={t('conversion.picker.title')} closeLabel={t('conversion.picker.close')}>
      {!picked && <FolderBrowser picker={picker} />}
      {picked && (
        <div className="flex flex-col gap-2">
          <p className="m-0 truncate px-[9px] text-[13px] text-tx-3">{t('conversion.picker.convert', { name: picked.name })}</p>
          {picked.conversions.length === 0 && <p className="m-0 px-[9px] text-[12px] text-tx-8">{t('conversion.picker.none')}</p>}
          <ul aria-label={t('document.convertTo')} className="m-0 list-none p-0">
            {picked.conversions.map((format) => (
              <li key={format}>
                <button type="button" className={OPTION} onClick={() => onConvert(format)}>
                  {t(`document.formats.${format}`)}
                </button>
              </li>
            ))}
          </ul>
          <p className="m-0 border-t border-bar px-[9px] pt-[7px] text-[11px] leading-[1.45] text-tx-9">{t('document.convertNote')}</p>
          <Button className="self-start" onClick={picker.back}>
            {t('conversion.picker.back')}
          </Button>
        </div>
      )}
    </Dialog>
  )
}
