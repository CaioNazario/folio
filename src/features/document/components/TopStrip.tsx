import type { FullscreenBars } from '../useFullscreenBars'

// The 58px strip at the top of the screen in fullscreen: the pointer over it,
// or a click or tap on it, shows the header (Design/specs/14-fullscreen.md).
export function TopStrip({ bars }: { bars: FullscreenBars }) {
  return <div data-testid="top-strip" onPointerEnter={bars.show} onClick={() => bars.show()} className="absolute inset-x-0 top-0 z-10 h-[58px]" />
}
