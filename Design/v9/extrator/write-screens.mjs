// One file per state: the whole element tree, with every style that matters.
import { num, styleOf } from './format.mjs'

const box = n => `${num(n.w)}×${num(n.h)} em ${num(n.x)},${num(n.y)}`
const quote = t => `“${t.length > 160 ? `${t.slice(0, 160)}…` : t}”`

function wordsOf(node, lucide) {
  const own = [node.icon && `ícone \`${lucide[node.icon]}\``, node.art && `prévia ${node.art}`, node.text && quote(node.text)].filter(Boolean)
  return [...own, ...node.kids.flatMap(kid => wordsOf(kid, lucide))]
}
// Two siblings are the same piece when only content and position differ.
const shape = (node, parent, names) => JSON.stringify([node.label, styleOf(node, parent, names), !!node.icon, !!node.art, node.kids.map(k => shape(k, node, names))])

function line(node, parent, ctx) {
  const lucide = node.icon ? ` — ícone \`${ctx.lucide[node.icon]}\`` : ''
  const art = node.art ? ` — prévia [${node.art}](../previas/${node.art}.svg)` : ''
  const facts = [node.text && quote(node.text), node.value && `valor “${node.value}”`, ...Object.entries(node.attrs).map(([k, v]) => `${k}="${v}"`)].filter(Boolean).join(' · ')
  const style = styleOf(node, parent, ctx.names)
  return `**${node.label}**${lucide}${art} (${box(node)})${facts ? ` ${facts}` : ''}${style ? `<br>${style}` : ''}`
}

function tree(node, parent, ctx, depth = 0) {
  const out = [`${'  '.repeat(depth)}- ${line(node, parent, ctx)}`]
  for (let i = 0; i < node.kids.length;) {
    const first = shape(node.kids[i], node, ctx.names)
    let end = i + 1
    while (end < node.kids.length && shape(node.kids[end], node, ctx.names) === first) end++
    out.push(...tree(node.kids[i], node, ctx, depth + 1))
    if (end - i > 1) out.push(`${'  '.repeat(depth + 1)}- *mais ${end - i - 1} com a mesma aparência:* ${node.kids.slice(i + 1, end).map(k => `${box(k)} ${wordsOf(k, ctx.lucide).join(' ')}`).join('; ')}`)
    i = end
  }
  return out
}

export function screenFile(state, root, ctx, shots) {
  const images = shots.map(([label, file]) => `[${label}](../../telas/${file}.webp)`).join(' · ')
  return `# ${state.name}\n\nCapturas: ${images}\n\nCada linha é um elemento: classe na referência, tamanho e posição na janela de 1410 de largura, conteúdo e estilo. Só aparece o que o elemento define; tipografia e cor herdadas do pai não se repetem. Cores: \`token\` (escuro · claro). Medidas em px.\n\n${tree(root, null, ctx).join('\n')}\n`
}

export function textsOf(node, found = new Set()) {
  if (node.text) found.add(node.text)
  for (const name of ['title', 'aria-label', 'placeholder']) if (node.attrs[name]) found.add(`${name}: ${node.attrs[name]}`)
  node.kids.forEach(kid => textsOf(kid, found))
  return found
}
export const walk = (node, visit, parent = null) => { visit(node, parent); node.kids.forEach(kid => walk(kid, visit, node)) }
