// Extracts the whole design of folio-v9.html into specs/ and telas/.
//   node Design/v9/extrator/run.mjs
// Needs Node 22, Chromium (or CHROMIUM=<binary>) and the project's node_modules.
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { openPage } from './browser.mjs'
import { collect } from './collect.mjs'
import { pairs, TOKENS } from './format.mjs'
import { lucideNames } from './lucide.mjs'
import { NARROW, STATES, WIDTHS } from './states.mjs'
import * as guides from './write-guides.mjs'
import { screenFile, textsOf } from './write-screens.mjs'

const V9 = fileURLToPath(new URL('../', import.meta.url))
const OUT = `${V9}specs/`
const NOTE = '<!-- Gerado por Design/v9/extrator/run.mjs. Não edite à mão: mude a referência ou o extrator e rode de novo. -->\n\n'
const prose = name => readFileSync(new URL(`textos/${name}.md`, import.meta.url), 'utf8').trim()
const save = (name, text) => writeFileSync(OUT + name, NOTE + text.trimEnd() + '\n')
const nameOf = id => STATES.find(s => s.id === id).name

function saveDrawings({ bundle }, lucide, used) {
  for (const key of used) writeFileSync(`${OUT}icones/${lucide[key]}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#808080" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">${bundle.icons[key]}</svg>\n`)
  for (const [id, svg] of Object.entries({ ...bundle.covers, ...bundle.pages })) writeFileSync(`${OUT}previas/${id}.svg`, svg.replace('<svg ', '<svg xmlns="http://www.w3.org/2000/svg" ') + '\n')
}

function saveGuides(data, lucide) {
  const type = guides.typography(data), colour = guides.colours(data), icon = guides.icons(data, lucide), preview = guides.previews(data), css = guides.sheet(data)
  save('01-tipografia.md', `# Tipografia\n\n${prose('tipografia')}\n\n## Fonte usada de fato\n\n${type.drawn}\n## Todos os estilos de texto (${type.styles})\n\n${type.table}`)
  save('02-cores.md', `# Cores\n\n## Paleta\n\n${colour.palette}\n## Formatos\n\nNo claro, a cor é a do escuro misturada com 42% de preto.\n\n${colour.formats}\n## Anotações\n\nIguais nos dois temas. O marca-texto usa a cor com transparência; os outros estilos, a cor cheia (\`08-css.md\`, \`mark\`).\n\n${colour.inks}\n## Onde cada cor aparece\n\n${colour.uses}`)
  save('03-icones.md', `# Ícones\n\nLucide, desenhados só com traço: espessura 1,8, pontas e cantos arredondados, sem preenchimento, na cor do texto (\`currentColor\`). O nome vem do pacote \`lucide-react\` do projeto, comparado pelo desenho.\n\n${icon.table}`)
  save('04-previas.md', `${prose('previas')}\n\n## Desenhos da referência\n\n${preview.docs}\n## Tamanho em cada lugar\n\n${preview.sizes}`)
  save('05-medidas.md', `# Raios, espaços, sombras e movimento\n\nTodos os valores que o CSS da referência usa, com as regras de cada um. Quando duas regras valem para o mesmo elemento, o valor final é o da spec da tela, em \`telas/\`. Movimento: só o que está em \`transition\`, e nada se move com "reduzir movimento" ligado.\n\n${guides.scale(data)}`)
  save('06-estados.md', `# Mouse, foco e pressionado\n\nLidos do navegador com cada estado forçado. A coluna diz só o que muda em relação ao normal.\n\n${guides.states(data)}`)
  save('07-larguras.md', `# Larguras\n\n${prose('larguras')}\n\n${guides.widths(data, WIDTHS, nameOf)}`)
  save('08-css.md', `# CSS da referência\n\nAs regras que valem para as telas extraídas. É para consulta: o app usa Tailwind e os tokens de \`02-cores.md\`.\n\n\`\`\`css\n${css.used}\n\`\`\`\n\n## Sobras\n\nRegras que nenhuma tela usa (edição, desenho, versões). **Não implementar:** ${css.unused}`)
  save('09-comportamento.md', prose('comportamento'))
  return { icon, type }
}

function saveScreens(data, lucide) {
  const ctx = { names: pairs(data.vars), lucide }
  for (const state of STATES) {
    const shots = [['escuro', state.id], ['claro', `${state.id}-claro`], ...(NARROW.includes(state.id) ? [['janela estreita', `${state.id}-estreito`]] : []), ...(state.id === 'biblioteca' ? [['janela estreita com a sidebar', 'biblioteca-estreito-sidebar']] : [])]
    save(`telas/${state.id}.md`, screenFile(state, data.trees[state.id], ctx, shots))
  }
  save('10-textos.md', `# Textos\n\nTudo o que está escrito em cada tela, inclusive rótulos de acessibilidade. Nomes de documentos são exemplos.\n\n${STATES.map(s => `## ${s.name}\n\n${[...textsOf(data.trees[s.id])].map(t => `- ${t}`).join('\n')}`).join('\n\n')}`)
}

// Values of Design/specs/01-tokens.md that differ from the reference.
const long = v => v.length === 4 ? `#${[...v.slice(1)].map(c => c + c).join('')}` : v
function divergences(data) {
  const spec = readFileSync(`${V9}../specs/01-tokens.md`, 'utf8'), found = []
  const check = (token, dark, light) => {
    const row = spec.match(new RegExp(`^\\| ${token} \\| ([^|]+) \\| ([^|]+) \\|`, 'm'))
    const want = `${long(dark)} · ${long(light)}`, have = row ? `${row[1].trim()} · ${row[2].trim()}` : 'ausente'
    if (have.toLowerCase() !== want.toLowerCase()) found.push(`DIVERGE ${token}: spec ${have}; referência ${want}`)
  }
  for (const [name, token] of Object.entries(TOKENS)) if (data.vars.dark[name]?.startsWith('#')) check(token, data.vars.dark[name], data.vars.light[name])
  for (const [format, [dark, light]] of Object.entries(guides.formatColours(data))) check(`--fmt-${format.toLowerCase()}`, dark, light)
  return found
}

const page = await openPage(new URL('../folio-v9.html', import.meta.url).href)
try {
  const data = await collect(page, `${V9}telas`)
  const lucide = await lucideNames(data.bundle.icons)
  rmSync(OUT, { recursive: true, force: true })
  for (const folder of ['telas', 'icones', 'previas']) mkdirSync(OUT + folder, { recursive: true })
  const { icon, type } = saveGuides(data, lucide)
  saveScreens(data, lucide)
  saveDrawings(data, lucide, icon.used)
  save('README.md', `${prose('indice')}\n\n## Telas\n\n${STATES.map(s => `- [${s.name}](telas/${s.id}.md)`).join('\n')}`)
  console.log(`${STATES.length} telas, ${icon.used.length} ícones, ${type.styles} estilos de texto, ${data.used.length} regras de CSS`)
  console.log(divergences(data).join('\n') || 'Design/specs/01-tokens.md bate com a referência')
} finally {
  await page.close()
}
