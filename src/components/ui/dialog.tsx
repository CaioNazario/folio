import { X } from 'lucide-react'
import { Dialog as DialogPrimitive } from 'radix-ui'
import type { ReactNode } from 'react'
import { Button } from './button'

// Dialog (Design/specs/06-components.md): Radix closes it on Esc and outside
// click and returns focus to the opener. No enter or exit animation.

type DialogProps = {
  open: boolean
  onOpenChange: (open: boolean) => void
  title: string
  closeLabel: string
  children: ReactNode
}

export function Dialog({ open, onOpenChange, title, closeLabel, children }: DialogProps) {
  return (
    <DialogPrimitive.Root open={open} onOpenChange={onOpenChange}>
      <DialogPrimitive.Portal>
        {/* Centred by the grid, not by translate(-50%): a box of odd height
            would sit on half a pixel, and WebKitGTK blurs its text. */}
        <DialogPrimitive.Overlay className="fixed inset-0 z-50 grid place-items-center bg-bg/60">
        <DialogPrimitive.Content
          aria-describedby={undefined}
          className="z-50 flex max-h-[80vh] w-[min(440px,calc(100vw-32px))] flex-col gap-[14px] rounded-18 border border-bar bg-pop p-[18px] text-tx-2 shadow-pop outline-none"
        >
          <div className="flex items-center justify-between gap-[10px]">
            <DialogPrimitive.Title className="m-0 text-heading font-semibold tracking-[-0.005em] text-tx-1">{title}</DialogPrimitive.Title>
            <DialogPrimitive.Close asChild>
              <Button variant="iconSmall" title={closeLabel} aria-label={closeLabel}>
                <X />
              </Button>
            </DialogPrimitive.Close>
          </div>
          <div className="min-h-0 overflow-y-auto">{children}</div>
        </DialogPrimitive.Content>
        </DialogPrimitive.Overlay>
      </DialogPrimitive.Portal>
    </DialogPrimitive.Root>
  )
}
