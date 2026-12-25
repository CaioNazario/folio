import type { CSSProperties, ComponentType } from 'react'
import { cn } from '@/lib/utils'

export type Choice<T extends string> = { value: T; label: string; Icon?: ComponentType<{ className?: string }>; style?: CSSProperties }

type ReadingSegmentedProps<T extends string> = { label: string; choices: Choice<T>[]; value: T; onChange: (value: T) => void }

// Segmented group in the style of the theme group (Design/specs/03-sidebar.md, 3.4):
// each choice is a radio; the label is its accessible name.
export function ReadingSegmented<T extends string>({ label, choices, value, onChange }: ReadingSegmentedProps<T>) {
  return (
    <div role="radiogroup" aria-label={label} className="flex gap-0.5 rounded-14 border border-line-6 bg-surf-2 p-0.5">
      {choices.map(({ value: choice, label: text, Icon, style }) => (
        <button
          key={choice}
          type="button"
          role="radio"
          aria-checked={value === choice}
          style={style}
          onClick={() => onChange(choice)}
          className={cn(
            'flex min-h-6 flex-1 cursor-pointer items-center justify-center gap-1.5 rounded-10 px-2 py-0.5 text-meta drawer:min-h-10 drawer:text-ui transition-colors duration-150 ease-in-out outline-none focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-link',
            value === choice ? 'bg-surf-4 text-nav-accent' : 'text-tx-10',
          )}
        >
          {Icon && <Icon className="size-[15px]" />}
          {text}
        </button>
      ))}
    </div>
  )
}
