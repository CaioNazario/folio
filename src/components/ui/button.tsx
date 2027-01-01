import { cva, type VariantProps } from 'class-variance-authority'
import { Slot } from 'radix-ui'
import type * as React from 'react'
import { cn } from '@/lib/utils'

// Buttons (Design/specs/06-components.md, "Botões"; states in
// Design/v9/specs/06-estados.md). An open menu keeps its button pressed.
// The 44px touch size follows the platform, not the drawer layout: the first run
// shows before the Shell marks the layout (12-android.md, "Toque").
const SHAPE = 'h-[38px] rounded-10 px-4 text-ui font-semibold android:min-h-11'
const FILL = 'bg-surf-3 hover:bg-surf-4 active:bg-surf-4 data-[state=open]:bg-surf-4'

const buttonVariants = cva(
  'inline-flex shrink-0 cursor-pointer items-center justify-center gap-2 whitespace-nowrap outline-none focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-link disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0',
  {
    variants: {
      variant: {
        filled: `${SHAPE} ${FILL} text-tx-2`,
        primary: `${SHAPE} bg-link text-accent-tx`,
        danger: `${SHAPE} ${FILL} text-danger`,
        icon: 'size-[38px] android:size-11 rounded-9 text-tx-2 hover:bg-surf-3 active:bg-surf-3 disabled:opacity-35 data-[state=open]:bg-surf-4 data-[state=open]:text-tx-1',
        floating:
          'size-11 rounded-12 border border-bar bg-surf-2 text-tx-2 shadow-page hover:bg-surf-3 active:bg-surf-3 aria-disabled:cursor-default aria-disabled:[&_svg]:opacity-35 aria-disabled:hover:bg-surf-2 aria-disabled:active:bg-surf-2 [&_svg]:size-[18px]',
        text: 'min-h-[38px] android:min-h-11 rounded-8 px-3 text-ui text-tx-2 hover:bg-surf-3 active:bg-surf-3 data-[state=open]:bg-surf-3',
      },
    },
    defaultVariants: { variant: 'filled' },
  },
)

type ButtonProps = React.ComponentProps<'button'> & VariantProps<typeof buttonVariants> & { asChild?: boolean }

function Button({ className, variant, asChild = false, type = 'button', ...props }: ButtonProps) {
  const Comp = asChild ? Slot.Root : 'button'
  return (
    <Comp
      data-slot="button"
      type={asChild ? undefined : type}
      className={cn(buttonVariants({ variant }), className)}
      {...props}
    />
  )
}

export { Button }
