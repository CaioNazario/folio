// Runs inside the reference page: reads the rendered elements of a state.
export function installReader() {
  const PROPS = ['display', 'flexDirection', 'flexWrap', 'flexGrow', 'flexShrink', 'alignItems', 'justifyContent', 'gridTemplateColumns', 'columnGap', 'rowGap', 'paddingTop', 'paddingRight', 'paddingBottom', 'paddingLeft', 'marginTop', 'marginRight', 'marginBottom', 'marginLeft', 'borderTopWidth', 'borderRightWidth', 'borderBottomWidth', 'borderLeftWidth', 'borderTopStyle', 'borderBottomStyle', 'borderTopLeftRadius', 'borderTopRightRadius', 'borderBottomRightRadius', 'borderBottomLeftRadius', 'fontFamily', 'fontSize', 'fontWeight', 'fontStyle', 'fontVariantCaps', 'fontVariantNumeric', 'lineHeight', 'letterSpacing', 'textAlign', 'textIndent', 'textTransform', 'textOverflow', 'textDecorationLine', 'textDecorationStyle', 'textDecorationThickness', 'textUnderlineOffset', 'hyphens', 'whiteSpaceCollapse', 'textWrapMode', 'overflowX', 'overflowY', 'opacity', 'position', 'top', 'right', 'bottom', 'left', 'zIndex', 'transform', 'cursor', 'columnCount', 'webkitLineClamp', 'aspectRatio', 'transitionProperty', 'transitionDuration']
  const COLORS = ['color', 'backgroundColor', 'borderTopColor', 'borderRightColor', 'borderBottomColor', 'borderLeftColor', 'boxShadow', 'outlineColor', 'textDecorationColor', 'accentColor']
  const SVG = 'http://www.w3.org/2000/svg'
  const norm = html => html.replace(/\s+/g, ' ').replace(/><\/\w+>/g, '/>').trim()
  const iconOf = Object.fromEntries(Object.entries(ICON).map(([name, html]) => [draw(html), name]))
  const artOf = Object.fromEntries([...Object.entries(COV), ...Object.entries(TH)].map(([id, html]) => [draw(html), id]))
  function draw(html) {
    const box = document.createElement('div')
    box.innerHTML = html.startsWith('<svg') ? html : `<svg>${html}</svg>`
    return norm(box.firstChild.innerHTML)
  }
  const pick = (style, names) => Object.fromEntries(names.map(name => [name, style[name]]))
  const ownText = el => [...el.childNodes].filter(n => n.nodeType === 3).map(n => n.data.trim()).filter(Boolean).join(' … ')
  const attrs = el => Object.fromEntries([...el.attributes].filter(a => /^(aria-|role$|title$|placeholder$|type$|inputmode$|maxlength$)/.test(a.name)).map(a => [a.name, a.value]))
  const label = el => el.tagName.toLowerCase() + (el.id ? `#${el.id}` : '') + [...el.classList].filter(c => c !== 'solo').map(c => `.${c}`).join('')
  const shown = el => { const s = getComputedStyle(el); return s.display !== 'none' && s.visibility !== 'hidden' && el.getClientRects().length > 0 }

  function vector(el) {
    const key = norm(el.innerHTML)
    if (iconOf[key]) return { icon: iconOf[key] }
    return artOf[key] ? { art: artOf[key] } : { svg: el.outerHTML.slice(0, 600) }
  }
  function read(el, origin) {
    const box = el.getBoundingClientRect(), style = getComputedStyle(el)
    const node = { label: label(el), text: ownText(el), attrs: attrs(el), x: box.left - origin.left, y: box.top - origin.top, w: box.width, h: box.height, css: pick(style, PROPS), colors: {}, kids: [] }
    if ('value' in el && el.tagName !== 'BUTTON') node.value = el.value
    if (el.namespaceURI === SVG) return Object.assign(node, vector(el))
    node.kids = [...el.children].filter(shown).map(kid => read(kid, origin))
    return node
  }
  function paint(el, node, theme) {
    node.colors[theme] = pick(getComputedStyle(el), COLORS)
    if (el.namespaceURI !== SVG) [...el.children].filter(shown).forEach((kid, i) => paint(kid, node.kids[i], theme))
  }
  window.readTree = selector => {
    const el = document.querySelector(selector), origin = app.getBoundingClientRect()
    if (!el) throw Error(`sem ${selector}`)
    app.dataset.theme = 'dark'
    const tree = read(el, origin)
    for (const theme of ['light', 'dark']) { app.dataset.theme = theme; paint(el, tree, theme) }
    return tree
  }
  // Which rules of the style sheet reach something in the current state.
  const bare = selector => selector.replace(/::[\w-]+/g, '').replace(/:(hover|focus-visible|focus-within|focus|active|disabled)/g, '').trim() || '*'
  const parts = selector => { try { return !!document.querySelector(bare(selector)) } catch { return true } }
  const styleRules = (rules, scope = '') => [...rules].flatMap(r => r.cssRules && !r.selectorText ? styleRules(r.cssRules, `${r.media ? '@media' : '@container'} ${r.containerName ?? ''} ${r.media?.mediaText ?? r.containerQuery ?? ''}`.replace(/\s+/g, ' ').trim()) : [{ rule: r, scope }])
  window.allRules = () => [...document.styleSheets].flatMap(s => styleRules(s.cssRules)).filter(({ rule }) => rule.selectorText).map(({ rule, scope }) => ({ scope, selector: rule.selectorText, body: rule.style.cssText }))
  window.usedRules = () => ['dark', 'light'].flatMap(theme => { app.dataset.theme = theme; return usedNow() })
  const usedNow = () => allRules().map((r, i) => parts(r.selector) ? i : -1).filter(i => i >= 0)
  window.themeVars = theme => {
    app.dataset.theme = theme
    const names = new Set([...document.styleSheets].flatMap(s => styleRules(s.cssRules)).flatMap(({ rule }) => rule.style ? [...rule.style].filter(p => p.startsWith('--')) : []))
    const style = getComputedStyle(app)
    return Object.fromEntries([...names].map(name => [name, style.getPropertyValue(name).trim()]).filter(([, v]) => v))
  }
  window.colorOf = css => { const c = document.createElement('i'); c.style.color = css; app.append(c); const v = getComputedStyle(c).color; c.remove(); return v }
  window.probe = selectors => { const o = app.getBoundingClientRect(); return selectors.map(q => { const el = document.querySelector(q); if (!el || !shown(el)) return null; const b = el.getBoundingClientRect(); return { x: b.left - o.left, y: b.top - o.top, w: b.width, h: b.height, size: getComputedStyle(el).fontSize, columns: getComputedStyle(el).gridTemplateColumns } }) }
  window.bundle = () => ({ icons: ICON, covers: COV, pages: TH, formats: Object.fromEntries(Object.entries(FC).map(([f, c]) => [f, [c, colorOf(`color-mix(in srgb,${c} 58%,#000)`)]])), inks: INKS.map((c, i) => [INKN[i], c]), documents: D })
  const still = document.createElement('style')
  still.id = 'still'
  still.textContent = '#app *,#app{transition:none!important;caret-color:transparent}'
  window.freeze = on => on ? document.head.append(still) : still.remove()
}
