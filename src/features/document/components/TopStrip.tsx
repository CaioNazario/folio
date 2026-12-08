import type { FullscreenBars } from '../useFullscreenBars'

// The 56px strip at the top of the screen in fullscreen: a click or tap on it
// shows the bars. It sits below the bars and the drawer button.
export function TopStrip({ bars }: { bars: FullscreenBars }) {
  return <div data-testid="top-strip" onClick={bars.show} className="absolute inset-x-0 top-0 z-10 h-14" />
}
