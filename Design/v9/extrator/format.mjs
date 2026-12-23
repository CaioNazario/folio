// Turns computed styles into the short notation of the specs.

// Variables of the reference and the app token with the same value (src/app/styles.css).
export const TOKENS = { '--bg': '--bg', '--rail': '--bg-rail', '--s1': '--surf-1', '--s2': '--surf-2', '--s3': '--surf-3', '--s4': '--surf-4', '--ln': '--line-3', '--ln2': '--bar', '--t1': '--tx-1', '--t2': '--tx-2', '--t3': '--tx-3', '--t4': '--tx-8', '--ac': '--accent', '--acT': '--accent-tx', '--paper': '--paper', '--ptx': '--paper-tx', '--pmut': '--paper-mut', '--prule': '--paper-rule', '--shadow': '--shadow-2', '--sh1': '--shadow-1' }

export const num = v => String(Math.round(parseFloat(v) * 10) / 10).replace('.', ',')
const byte = v => Math.round(v).toString(16).padStart(2, '0')

export function hex(css) {
  const values = css.match(/-?[\d.]+(?:e-?\d+)?/g)?.map(Number)
  if (!values || css === 'none') return css
  const unit = css.startsWith('color(') ? 255 : 1
  const [r, g, b, a = 1] = values
  if (a === 0) return 'transparente'
  return `#${byte(r * unit)}${byte(g * unit)}${byte(b * unit)}${a < 1 ? ` a ${Math.round(a * 100)}%` : ''}`
}

export function pairs(vars) {
  const names = new Map()
  for (const name of Object.keys(TOKENS)) if (vars.dark[name]?.startsWith('#')) {
    const key = `${full(vars.dark[name])} ${full(vars.light[name] ?? vars.dark[name])}`
    names.set(key, [...(names.get(key) ?? []), TOKENS[name]])
  }
  return names
}
const full = v => v.length === 4 ? `#${[...v.slice(1)].map(c => c + c).join('')}` : v.toLowerCase()

export function colour(dark, light, names, prefer = '') {
  const [d, l] = [hex(dark), hex(light)]
  const tokens = names.get(`${d} ${l}`)
  // The text and the accent have the same value: the use tells them apart.
  const token = tokens?.find(t => t.startsWith('--tx') === (prefer === '--tx')) ?? tokens?.[0]
  const value = d === l ? d : `${d} · ${l}`
  return token ? `\`${token}\` (${value})` : value
}

const four = (css, prop, tail = '') => ['Top', 'Right', 'Bottom', 'Left'].map(side => css[`${prop}${side}${tail}`])
export function sides(values) {
  const [t, r, b, l] = values.map(num)
  if (t === r && r === b && b === l) return t
  if (t === b && r === l) return `${t} ${r}`
  return r === l ? `${t} ${r} ${b}` : `${t} ${r} ${b} ${l}`
}
const some = values => values.some(v => parseFloat(v) !== 0)

const FAMILY = css => css.split(',')[0].replaceAll('"', '')
const px = v => v.endsWith('px') ? num(v) : v

function boxOf(css) {
  const out = []
  if (css.display.includes('flex')) out.push(`flex${css.flexDirection === 'column' ? ' em coluna' : ''}${css.flexWrap === 'wrap' ? ' com quebra' : ''}`)
  else if (css.display.includes('grid')) out.push(`grade de colunas ${css.gridTemplateColumns.split(' ').map(px).join(' ')}`)
  if (/flex|grid/.test(css.display)) {
    if (!['normal', 'stretch'].includes(css.alignItems)) out.push(`alinhar ${css.alignItems}`)
    if (css.justifyContent !== 'normal') out.push(`distribuir ${css.justifyContent}`)
  }
  const gaps = [css.rowGap, css.columnGap].map(v => v === 'normal' ? '0px' : v)
  if (/flex|grid/.test(css.display) && some(gaps)) out.push(`espaço ${gaps[0] === gaps[1] ? num(gaps[0]) : gaps.map(num).join(' ')}`)
  if (css.flexGrow !== '0') out.push(`cresce ${css.flexGrow}`)
  if (some(four(css, 'padding'))) out.push(`padding ${sides(four(css, 'padding'))}`)
  if (some(four(css, 'margin'))) out.push(`margem ${sides(four(css, 'margin'))}`)
  if (css.columnCount !== 'auto') out.push(`${css.columnCount} coluna de texto`)
  if (css.aspectRatio !== 'auto') out.push(`proporção ${css.aspectRatio}`)
  return out
}

function placeOf(css) {
  if (css.position === 'static' || css.position === 'relative') return css.zIndex === 'auto' ? [] : [`z ${css.zIndex}`]
  const at = ['top', 'right', 'bottom', 'left'].filter(side => css[side] !== 'auto').map(side => `${side} ${num(css[side])}`).join(', ')
  return [`posição ${css.position} (${at})${css.zIndex === 'auto' ? '' : `, z ${css.zIndex}`}`]
}

function surfaceOf({ css, colors: { dark, light } }, names) {
  const out = []
  if (hex(dark.backgroundColor) !== 'transparente' || hex(light.backgroundColor) !== 'transparente') out.push(`fundo ${colour(dark.backgroundColor, light.backgroundColor, names, '--')}`)
  const widths = four(css, 'border', 'Width')
  if (some(widths)) {
    const side = ['Top', 'Right', 'Bottom', 'Left'][widths.findIndex(w => parseFloat(w))]
    const where = widths.every(w => w === widths[0]) ? '' : ` só em ${['cima', 'direita', 'baixo', 'esquerda'].filter((_, i) => parseFloat(widths[i])).join(' e ')}`
    out.push(`borda ${num(widths.find(w => parseFloat(w)))}${where} ${colour(dark[`border${side}Color`], light[`border${side}Color`], names)}`)
  }
  const corners = ['TopLeft', 'TopRight', 'BottomRight', 'BottomLeft'].map(c => css[`border${c}Radius`])
  if (some(corners)) out.push(`raio ${corners.every(c => c === corners[0]) ? px(corners[0]) : corners.map(px).join(' ')}`)
  if (dark.boxShadow !== 'none') out.push(`sombra ${shadow(dark.boxShadow)}${dark.boxShadow === light.boxShadow ? '' : ` · ${shadow(light.boxShadow)}`}`)
  if (css.opacity !== '1') out.push(`opacidade ${css.opacity}`)
  if (css.transform !== 'none') out.push(`transform ${css.transform}`)
  return out
}
export const shadow = css => css === 'none' ? css : css.replace(/^(rgba?\([^)]*\)|color\([^)]*\)) (.*)$/, (_, c, rest) => `${rest.replaceAll('px', '')} ${hex(c)}`)

const INHERITED = {
  fontFamily: (v, c) => `fonte ${FAMILY(c.fontFamily)}`, fontSize: v => `tamanho ${num(v)}`, fontWeight: v => `peso ${v}`, fontStyle: v => v === 'normal' ? 'sem itálico' : 'itálico',
  lineHeight: v => `linha ${v === 'normal' ? v : num(v)}`, letterSpacing: v => `entre letras ${v === 'normal' ? 0 : num(v)}`, fontVariantCaps: v => `versalete ${v}`, fontVariantNumeric: v => v === 'normal' ? '' : 'algarismos tabulares',
  textAlign: v => `texto ${v}`, textIndent: v => `recuo ${num(v)}`, textTransform: v => `caixa ${v}`, hyphens: v => `hifenização ${v}`, textWrapMode: v => v === 'nowrap' ? 'sem quebra' : 'com quebra', cursor: v => `cursor ${v}`,
}
const PLAIN = { fontStyle: 'normal', letterSpacing: 'normal', fontVariantCaps: 'normal', fontVariantNumeric: 'normal', textAlign: 'start', textIndent: '0px', textTransform: 'none', hyphens: 'manual', textWrapMode: 'wrap', cursor: 'auto' }
function textOf({ css, colors: { dark, light } }, parent, names) {
  const out = []
  for (const [prop, say] of Object.entries(INHERITED)) if (css[prop] !== (parent ? parent.css[prop] : PLAIN[prop])) out.push(say(css[prop], css))
  if (!parent || dark.color !== parent.colors.dark.color || light.color !== parent.colors.light.color) out.push(`cor ${colour(dark.color, light.color, names, '--tx')}`)
  if (css.textOverflow === 'ellipsis') out.push('reticências')
  if (css.webkitLineClamp !== 'none') out.push(`até ${css.webkitLineClamp} linhas`)
  if (css.textDecorationLine !== 'none') out.push(`${css.textDecorationLine} ${css.textDecorationStyle} ${num(css.textDecorationThickness)} ${colour(dark.textDecorationColor, light.textDecorationColor, names)}, afastado ${px(css.textUnderlineOffset)}`)
  if (/auto|scroll/.test(css.overflowY)) out.push('rola na vertical')
  else if (css.overflowY === 'hidden') out.push('corta o que passa')
  return out.filter(Boolean)
}

export const styleOf = (node, parent, names) => node.icon || node.art || node.svg
  ? [...boxOf({ ...node.css, display: 'block' }), ...surfaceOf(node, names).filter(s => !s.startsWith('fundo'))].concat(node.icon ? [`cor ${colour(node.colors.dark.color, node.colors.light.color, names, '--tx')}`] : []).join(' · ')
  : [...boxOf(node.css), ...placeOf(node.css), ...surfaceOf(node, names), ...textOf(node, parent, names)].join(' · ')
