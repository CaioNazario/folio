// Finds the Lucide name of each icon by its drawing, in the package the app uses.
import { readdirSync, readFileSync } from 'node:fs'

const FOLDER = new URL('../../../node_modules/lucide-react/dist/esm/icons/', import.meta.url)
const drawing = node => node.map(([tag, attrs]) => `<${tag} ${Object.entries(attrs).filter(([name]) => name !== 'key').map(([name, value]) => `${name}="${value}"`).join(' ')}/>`).join('')

export async function lucideNames(icons) {
  const byDrawing = new Map()
  for (const file of readdirSync(FOLDER).filter(f => f.endsWith('.mjs'))) {
    if (!readFileSync(new URL(file, FOLDER), 'utf8').includes('__iconData =')) continue
    const { __iconData } = await import(new URL(file, FOLDER))
    byDrawing.set(drawing(__iconData.node), __iconData.name)
  }
  return Object.fromEntries(Object.entries(icons).map(([key, html]) => [key, byDrawing.get(html) ?? '(não encontrado)']))
}
