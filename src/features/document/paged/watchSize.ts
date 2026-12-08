// Calls `refit` when the stage size changes (window, rotation, fullscreen),
// so a paged display keeps its zoom relative to the stage.
export function watchSize(container: HTMLElement, refit: () => void) {
  let size = `${container.clientWidth}x${container.clientHeight}`
  const observer = new ResizeObserver(() => {
    const now = `${container.clientWidth}x${container.clientHeight}`
    if (now === size) return
    size = now
    refit()
  })
  observer.observe(container)
  return () => observer.disconnect()
}
