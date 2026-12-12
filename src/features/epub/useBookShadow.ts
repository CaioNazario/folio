import { useLayoutEffect, useRef, useState } from 'react'
import type { EpubChapter } from '@/lib/bindings/EpubChapter'

type Parts = { style: HTMLStyleElement; content: HTMLElement }

// The chapter lives in a shadow root, so the book's CSS never reaches the app
// and the app's never reaches the book (Design/specs/17-epub.md). One <style>
// holds the book's CSS and then the Folio's sheet; adoptedStyleSheets would
// not apply the book's @font-face (specs/14-epub.md, S11).
function build(host: HTMLElement, html: string): Parts {
  const root = host.shadowRoot ?? host.attachShadow({ mode: 'open' })
  const style = document.createElement('style')
  const content = document.createElement('div')
  content.className = 'folio-book'
  content.innerHTML = html
  root.replaceChildren(style, content)
  return { style, content }
}

function watchLayout(root: ShadowRoot, onLayout: () => void) {
  root.addEventListener('load', onLayout, true) // images and their size arrive late
  void document.fonts?.ready.then(onLayout)
  return () => root.removeEventListener('load', onLayout, true)
}

export type Loaded = { chapter: number; data: EpubChapter | null }
/** The chapter that is on the page: its element and its number. */
export type Mounted = { content: HTMLElement; chapter: number }

// Mounts the loaded chapter (nothing when it failed) and keeps the Folio's
// `sheet` after the book's CSS. `layout` changes whenever something loaded
// after the first layout (images, fonts).
export function useBookShadow(host: HTMLElement | null, loaded: Loaded | null, sheet: string) {
  const style = useRef<HTMLStyleElement | null>(null)
  const [mounted, setMounted] = useState<Mounted | null>(null)
  const [layout, setLayout] = useState(0)
  useLayoutEffect(() => {
    if (!host || !loaded) return
    if (!loaded.data) return clear(host, style, setMounted)
    const parts = build(host, loaded.data.html)
    style.current = parts.style
    // The DOM of the shadow root is an external system: the effect builds it and tells the render.
    // eslint-disable-next-line react-hooks/set-state-in-effect
    setMounted({ content: parts.content, chapter: loaded.chapter })
    return watchLayout(host.shadowRoot as ShadowRoot, () => setLayout((value) => value + 1))
  }, [host, loaded])
  useLayoutEffect(() => {
    if (style.current && loaded?.data) style.current.textContent = `${loaded.data.css}\n${sheet}`
  }, [loaded, sheet, mounted])
  return { mounted, layout }
}

function clear(host: HTMLElement, style: { current: HTMLStyleElement | null }, setMounted: (value: null) => void) {
  host.shadowRoot?.replaceChildren()
  style.current = null
  setMounted(null)
}
