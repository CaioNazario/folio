import { X } from 'lucide-react'
import { Dialog as DialogPrimitive } from 'radix-ui'
import type { ReactNode } from 'react'
import { cn } from '@/lib/utils'
import { Button } from './button'

// Dialog (Design/specs/06-components.md): Radix closes it on Esc and outside
// click and returns focus to the opener. No enter or exit animation.

type DialogProps = {
  open: boolean
  onOpenChange: (open: boolean) => void
  title: string
  closeLabel: string
  children: ReactNode
  /** The children draw the whole box: the title is only read out and the close button floats. */
  bare?: boolean
}

export function Dialog({ open, onOpenChange, title, closeLabel, children, bare = false }: DialogProps) {
  return (
    <DialogPrimitive.Root open={open} onOpenChange={onOpenChange}>
      <DialogPrimitive.Portal>
        {/* Centred by the grid, not by translate(-50%): a box of odd height
            would sit on half a pixel, and WebKitGTK blurs its text. */}
        <DialogPrimitive.Overlay className="fixed inset-0 z-50 grid place-items-center bg-bg/60">
        <DialogPrimitive.Content
          aria-describedby={undefined}
          className={cn(
            'z-50 flex flex-col rounded-17 border border-bar bg-pop text-tx-2 shadow-pop outline-none',
            bare
              ? 'relative max-h-[88vh] w-[min(880px,calc(100vw-32px))] overflow-hidden'
              : 'max-h-[80vh] w-[min(440px,calc(100vw-32px))] gap-[14px] p-[18px]',
          )}
        >
          <div className={bare ? 'absolute top-2.5 right-2.5 z-10' : 'flex items-center justify-between gap-[10px]'}>
            <DialogPrimitive.Title className={bare ? 'sr-only' : 'm-0 text-heading font-semibold tracking-[-0.005em] text-tx-1'}>{title}</DialogPrimitive.Title>
            <DialogPrimitive.Close asChild>
              <Button variant="iconSmall" title={closeLabel} aria-label={closeLabel}>
                <X />
              </Button>
            </DialogPrimitive.Close>
          </div>
          <div className={bare ? 'flex min-h-0 flex-col' : 'min-h-0 overflow-y-auto'}>{children}</div>
        </DialogPrimitive.Content>
        </DialogPrimitive.Overlay>
      </DialogPrimitive.Portal>
    </DialogPrimitive.Root>
  )
}
