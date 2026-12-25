import { clsx, type ClassValue } from 'clsx'
import { extendTailwindMerge } from 'tailwind-merge'

// The type scale of styles.css: without it a `text-*` size passes for a color.
const TEXT_SIZES = ['micro', 'caption', 'meta', 'ui', 'subheading', 'heading', 'title', 'display']

const twMerge = extendTailwindMerge({ extend: { theme: { text: TEXT_SIZES } } })

// Combina classes do Tailwind resolvendo conflitos (padrão do shadcn/ui).
export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs))
}
