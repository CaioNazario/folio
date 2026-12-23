import { Copy, Highlighter, type LucideIcon, SpellCheck2, Strikethrough, Trash2, Underline } from 'lucide-react'
import { type KeyboardEvent, useMemo } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { Popover, PopoverAnchor, PopoverContent } from '@/components/ui/popover'
import { useToast } from '@/components/ui/toast-context'
import type { Annotation } from '@/lib/bindings/Annotation'
import type { AnnotationColor } from '@/lib/bindings/AnnotationColor'
import type { AnnotationStyle } from '@/lib/bindings/AnnotationStyle'
import { cn } from '@/lib/utils'
import { COLORS, STYLES } from '../annotationPaint'
import { SWATCH } from '../annotationSwatch'
import type { BalloonTarget } from '../useAnnotationBalloon'
import type { Annotations } from '../useAnnotations'

const ICONS: Record<AnnotationStyle, LucideIcon> = { highlight: Highlighter, underline: Underline, squiggly: SpellCheck2, strikethrough: Strikethrough }
// The longest note the backend keeps.
const NOTE_MAX = 10_000

type BalloonProps = {
  annotations: Annotations
  chapter: number
  target: BalloonTarget | null
  onTarget: (target: BalloonTarget | null) => void
}

// What the balloon does with the selected passage or the clicked annotation.
function useBalloonActions({ annotations, chapter, target, onTarget }: BalloonProps) {
  const { t } = useTranslation()
  const { show } = useToast()
  const item = target?.kind === 'mark' ? annotations.items.find((other) => other.id === target.id) : undefined
  const choose = async (style: AnnotationStyle, color: AnnotationColor) => {
    if (item) return annotations.edit(item, { style, color })
    if (target?.kind !== 'selection') return
    onTarget(null)
    window.getSelection()?.removeAllRanges()
    const added = await annotations.add({ chapter, ...target.passage, style, color, note: '' })
    if (added) onTarget({ kind: 'mark', id: added.id, rect: target.rect })
  }
  const copy = () => {
    const quote = target?.kind === 'selection' ? target.passage.quote : item?.quote
    void navigator.clipboard.writeText(quote ?? '').catch(() => show(t('epub.annotate.copyFailed'), { tone: 'error' }))
  }
  const remove = () => {
    if (item) annotations.remove(item.id)
    onTarget(null)
  }
  return { item, choose, copy, remove }
}

type ChoicesProps = ReturnType<typeof useBalloonActions>

function Choices({ item, choose, copy, remove }: ChoicesProps) {
  const { t } = useTranslation()
  return (
    <>
      <div className="flex items-center gap-1">
        {STYLES.map((style) => {
          const Icon = ICONS[style]
          return (
            <Button key={style} variant="icon" aria-pressed={item?.style === style} className="aria-pressed:bg-sel" title={t(`epub.annotate.styles.${style}`)} aria-label={t(`epub.annotate.styles.${style}`)} onClick={() => void choose(style, item?.color ?? 'yellow')}>
              <Icon />
            </Button>
          )
        })}
        <span aria-hidden="true" className="mx-1 h-5 w-px bg-line-8" />
        <Button variant="icon" title={t('epub.annotate.copy')} aria-label={t('epub.annotate.copy')} onClick={copy}>
          <Copy />
        </Button>
        {item && (
          <Button variant="icon" title={t('epub.annotate.delete')} aria-label={t('epub.annotate.delete')} onClick={remove}>
            <Trash2 />
          </Button>
        )}
      </div>
      <div className="flex justify-between">
        {COLORS.map((color) => (
          <Button key={color} variant="icon" aria-pressed={item?.color === color} className="aria-pressed:bg-sel" title={t(`epub.annotate.colors.${color}`)} aria-label={t(`epub.annotate.colors.${color}`)} onClick={() => void choose(item?.style ?? 'highlight', color)}>
            <span aria-hidden="true" className={cn('size-4 rounded-full', SWATCH[color])} />
          </Button>
        ))}
      </div>
    </>
  )
}

function Note({ item, annotations }: { item: Annotation; annotations: Annotations }) {
  const { t } = useTranslation()
  return (
    <textarea
      aria-label={t('epub.annotate.note')}
      placeholder={t('epub.annotate.notePlaceholder')}
      maxLength={NOTE_MAX}
      rows={3}
      value={item.note}
      onChange={(event) => annotations.edit(item, { note: event.target.value })}
      onBlur={annotations.flush}
      className="w-full resize-none border-t border-line-6 bg-transparent px-2 py-2 text-ui text-tx-1 outline-none placeholder:text-tx-8"
    />
  )
}

// Keys used in the balloon never turn the page behind it.
const keepKeys = (event: KeyboardEvent) => event.key !== 'Escape' && event.stopPropagation()

// The balloon next to a selection or a mark: style, color, copy and, on an
// annotation, its note and delete.
export function AnnotationBalloon(props: BalloonProps) {
  const { t } = useTranslation()
  const actions = useBalloonActions(props)
  const { target, onTarget, annotations } = props
  const anchor = useMemo(() => ({ current: { getBoundingClientRect: () => target?.rect ?? new DOMRect() } }), [target])
  const open = target !== null && (target.kind === 'selection' || actions.item !== undefined)
  return (
    <Popover open={open} onOpenChange={(next) => !next && onTarget(null)}>
      <PopoverAnchor virtualRef={anchor} />
      <PopoverContent aria-label={t('epub.annotate.title')} align="center" onKeyDown={keepKeys} onCloseAutoFocus={(event) => event.preventDefault()} className="flex w-[310px] flex-col gap-1">
        <Choices {...actions} />
        {actions.item && <Note item={actions.item} annotations={annotations} />}
      </PopoverContent>
    </Popover>
  )
}
