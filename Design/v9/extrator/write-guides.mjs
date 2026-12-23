// The guides that cut across screens: type, colour, icons, previews, states.
import { colour, hex, num, pairs, shadow, TOKENS } from './format.mjs'
import { walk } from './write-screens.mjs'

const table = (head, rows) => `| ${head.join(' | ')} |\n|${head.map(() => '---').join('|')}|\n${rows.map(r => `| ${r.join(' | ')} |`).join('\n')}\n`
const family = css => css.split(',')[0].replaceAll('"', '')
const forEachNode = (trees, visit) => Object.entries(trees).forEach(([id, tree]) => walk(tree, (node, parent) => visit(node, parent, id)))

export function typography({ trees, fonts, vars }) {
  const names = pairs(vars), styles = new Map()
  forEachNode(trees, (node, _, id) => {
    if (!node.text && !node.value && !node.attrs.placeholder) return
    const { css, colors } = node
    if (!/^"?(Cantarell|Literata)/.test(css.fontFamily)) return // samples of the font menu
    const key = [family(css.fontFamily), num(css.fontSize), css.fontWeight, css.lineHeight === 'normal' ? 'normal' : num(css.lineHeight), css.fontStyle === 'normal' ? '–' : 'itálico', css.letterSpacing === 'normal' ? '–' : num(css.letterSpacing), css.fontVariantNumeric === 'normal' ? '–' : 'sim'].join('|')
    const use = styles.get(key) ?? { examples: new Map(), colors: new Set(), screens: new Set() }
    use.examples.set(node.label, node.text || node.attrs.placeholder || node.value)
    use.colors.add(colour(colors.dark.color, colors.light.color, names, '--tx'))
    use.screens.add(id)
    styles.set(key, use)
  })
  const rows = [...styles].sort(([a], [b]) => a.localeCompare(b, 'pt', { numeric: true })).map(([key, use]) => [...key.split('|'), [...use.colors].join('<br>'), [...use.examples].slice(0, 5).map(([label, text]) => `\`${label}\` ${text.replaceAll('|', '\\|').slice(0, 40)}`).join('<br>')])
  return { styles: rows.length, table: table(['Fonte', 'Tamanho', 'Peso', 'Linha', 'Estilo', 'Entre letras', 'Tabular', 'Cor (escuro · claro)', 'Onde'], rows), drawn: table(['Elemento', 'Fonte desenhada pelo navegador'], Object.entries(fonts).map(([q, f]) => [`\`${q}\``, f])) }
}

export const formatColours = ({ bundle }) => Object.fromEntries(Object.entries(bundle.formats).map(([f, [dark, light]]) => [f, [dark, hex(light)]]))
const long = v => /^#[0-9a-f]{3}$/i.test(v) ? `#${[...v.slice(1)].map(c => c + c).join('')}` : v.startsWith('#') ? v : `\`${v}\``

export function colours(data) {
  const { vars, bundle } = data
  const own = Object.keys(vars.dark).filter(name => TOKENS[name])
  const palette = own.map(name => [`\`${name}\``, `\`${TOKENS[name]}\``, long(vars.dark[name]), long(vars.light[name])])
  const names = pairs(vars), uses = new Map()
  const note = (kind, dark, light, label) => {
    if (hex(dark) === 'transparente' && hex(light) === 'transparente') return
    const key = `${kind}|${colour(dark, light, names, kind === 'Texto' ? '--tx' : '--')}`
    uses.set(key, (uses.get(key) ?? new Set()).add(label))
  }
  forEachNode(data.trees, ({ css, colors: { dark, light }, label, text, icon }) => {
    if (text || icon) note('Texto', dark.color, light.color, label)
    note('Fundo', dark.backgroundColor, light.backgroundColor, label)
    for (const side of ['Top', 'Right', 'Bottom', 'Left']) if (parseFloat(css[`border${side}Width`])) note('Borda', dark[`border${side}Color`], light[`border${side}Color`], label)
  })
  return {
    palette: table(['Referência', 'Token do app', 'Escuro', 'Claro'], palette),
    formats: table(['Formato', 'Escuro', 'Claro'], Object.entries(formatColours(data)).map(([f, c]) => [f, ...c])),
    inks: table(['Cor', 'Valor'], bundle.inks.slice(0, 5)),
    uses: table(['Tipo', 'Cor (escuro · claro)', 'Elementos'], [...uses].sort(([a], [b]) => a.localeCompare(b)).map(([key, labels]) => [...key.split('|'), [...labels].slice(0, 14).map(l => `\`${l}\``).join(' ') + (labels.size > 14 ? ` e mais ${labels.size - 14}` : '')])),
  }
}

export function icons({ trees, bundle }, lucide) {
  const uses = {}
  forEachNode(trees, (node, parent) => {
    if (!node.icon) return
    const use = uses[node.icon] ??= { sizes: new Set(), places: new Set() }
    use.sizes.add(num(node.w))
    use.places.add(parent.attrs['aria-label'] ?? parent.text ?? parent.label)
  })
  const rows = Object.entries(uses).sort(([a], [b]) => lucide[a].localeCompare(lucide[b])).map(([key, use]) => [`![](icones/${lucide[key]}.svg)`, `\`${lucide[key]}\``, [...use.sizes].join(', '), [...use.places].filter(Boolean).slice(0, 6).join(', ')])
  return { used: Object.keys(uses), unused: Object.keys(bundle.icons).filter(k => !uses[k]).map(k => lucide[k]), table: table(['Desenho', 'Lucide', 'Tamanho', 'Onde'], rows) }
}

export function previews({ trees, bundle }) {
  const places = new Map()
  forEachNode(trees, (node, parent, id) => {
    if (!node.art) return
    const kind = `${id}|${parent.label}|${num(parent.w)}`
    const place = places.get(kind) ?? { frame: parent, sizes: new Map() }
    place.sizes.set(node.art, node)
    places.set(kind, place)
  })
  const names = { 'biblioteca|span.mini|24': 'Sidebar (Favoritos e Recentes)', 'biblioteca|span.cv|66': 'Card "Continuar lendo"', 'biblioteca|span.cv|155,3': 'Grade', 'biblioteca-lista|span.cv|36': 'Lista', 'livro-sumario|div.cv|54': 'Sidebar do livro' }
  const nameOf = k => names[k] ?? (k.startsWith('informacoes-livro|div.art|') ? 'Informações, livro' : k.startsWith('informacoes-documento|div.art.doc|') ? 'Informações, outro documento' : null)
  const shown = [...places].filter(([k]) => nameOf(k)).flatMap(([k, { frame, sizes }]) => [...sizes].slice(0, nameOf(k) === 'Grade' ? 15 : 3).map(([art, n]) => [nameOf(k), art, `${num(frame.w)}×${num(frame.h)}`, `${num(n.w)}×${num(n.h)}`, num(n.css.borderTopLeftRadius), shadow(n.colors.dark.boxShadow)]))
  const docs = bundle.documents.map(d => [`[${d.id}](previas/${d.id}.svg)`, d.f, d.t, bundle.covers[d.id] ? 'capa 200×300' : /viewBox="0 0 (\d+) (\d+)"/.exec(bundle.pages[d.id]).slice(1).join('×')])
  return { docs: table(['Prévia', 'Formato', 'Documento', 'Tela do desenho'], docs), sizes: table(['Onde', 'Prévia', 'Caixa', 'Imagem', 'Raio da imagem', 'Sombra no escuro'], shown) }
}

const SAY = { color: 'texto', backgroundColor: 'fundo', borderTopColor: 'borda', boxShadow: 'sombra', opacity: 'opacidade', transform: 'transform', fontWeight: 'peso' }
export function states({ states: found, vars }) {
  const names = pairs(vars)
  const change = (base, look) => {
    const out = Object.entries(SAY).filter(([p]) => ['dark', 'light'].some(t => base[t][p] !== look[t][p])).map(([p, say]) => /olor/.test(p) ? `${say} ${colour(look.dark[p], look.light[p], names, p === 'color' ? '--tx' : '--')}` : `${say} ${look.dark[p]}`)
    if (look.dark.outlineStyle !== 'none' && look.dark.outlineStyle !== base.dark.outlineStyle) out.push(`contorno ${num(look.dark.outlineWidth)} ${colour(look.dark.outlineColor, look.light.outlineColor, names)}, afastado ${num(look.dark.outlineOffset)}`)
    return out.join('<br>') || 'sem mudança'
  }
  return table(['Elemento', 'Mouse em cima', 'Foco por teclado', 'Sendo pressionado'], Object.entries(found).map(([name, { selector, looks }]) => [`${name}<br>\`${selector}\``, change(looks.normal, looks.hover), change(looks.normal, looks.foco), change(looks.normal, looks.pressionado)]))
}

export function widths({ widths: found }, list, stateName) {
  return Object.entries(found).map(([id, probes]) => `### ${stateName(id)}\n\n${table(['Elemento', ...list.map(w => `${w - 30} px`)], Object.entries(probes).map(([q, by]) => [`\`${q}\``, ...list.map(w => by[w] ? `${num(by[w].w)}×${num(by[w].h)}${/grid|cont|dl$/.test(q) ? `<br>${by[w].columns.split(' ').length} col.` : ''}` : 'some')]))}`).join('\n')
}

// Lengths used by the sheet, with who uses them: radii, gaps, shadows.
export function scale({ rules, used }) {
  const collect = prop => {
    const found = new Map()
    for (const i of used) for (const m of rules[i].body.matchAll(new RegExp(`(?:^|; )${prop}: ([^;]+)`, 'g'))) found.set(m[1], (found.get(m[1]) ?? new Set()).add(rules[i].selector))
    return [...found].sort(([a], [b]) => parseFloat(a) - parseFloat(b)).map(([v, s]) => [`\`${v}\``, [...s].map(x => `\`${x}\``).join(' ')])
  }
  return ['border-radius', 'gap', 'box-shadow', 'transition', 'height'].map(prop => `### ${prop}\n\n${table(['Valor', 'Regras'], collect(prop))}`).join('\n')
}

export function sheet({ rules, used }) {
  const print = ({ scope, selector, body }) => `${scope ? `${scope} { ` : ''}${selector} { ${body} }${scope ? ' }' : ''}`
  const set = new Set(used)
  const skip = r => r.selector.startsWith('.review') || r.selector === '#still'
  return { used: rules.filter((r, i) => set.has(i) && !skip(r)).map(print).join('\n'), unused: rules.filter((r, i) => !set.has(i) && !skip(r)).map(r => `\`${r.selector}\``).join(' ') }
}
