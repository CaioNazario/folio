import type { ComponentProps } from 'react'

// The layer behind a sidebar that is over the content: clicking it closes.
// Pressing it leaves the focus in the panel, which then gives it back.
export function Scrim(props: ComponentProps<'div'>) {
  return <div aria-hidden="true" onMouseDown={(event) => event.preventDefault()} {...props} />
}
