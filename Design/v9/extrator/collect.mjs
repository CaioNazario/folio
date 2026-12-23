// Walks every state of the reference and gathers what the specs are made of.
import { mkdirSync, readdirSync, unlinkSync, writeFileSync } from 'node:fs'
import { installReader } from './page.mjs'
import { NARROW, PROBES, STATES, WIDTHS } from './states.mjs'

const stateOf = id => STATES.find(s => s.id === id)

// The elements whose hover, focus and pressed looks are read, by state.
const INTERACTIVE = {
  biblioteca: { 'Linha da sidebar': '.row:not([aria-current=true])', 'Linha selecionada': '.row[aria-current=true]', 'Botão cheio': '.lt .pill', 'Botão de ícone': '.lt .ib', 'Botão do rodapé': '.sf2 .ib', Filtro: '.fbtn', 'Barra de pesquisa': { hover: '.sline .search', read: '.sline .search', focus: ['focus-within'] }, 'Campo dentro da pesquisa': '#q', 'Card Continuar lendo': '.cc', 'Item da grade': '.card>.open', 'Prévia do item da grade': { hover: '.card>.open', read: '.card .cv svg' }, 'Botão ⋮ do item': '.card .ib' },
  'biblioteca-filtrada': { 'Filtro ativo': '.fbtn.on', Limpar: '.fbtn[data-act=clear]' },
  'menu-autor': { 'Opção de menu com caixa': '.pop .opt' },
  'menu-documento': { 'Item de menu': '.pop .mi' },
  'informacoes-livro': { Etiqueta: '.tag', 'Botão principal': '.pri', Fechar: '.info .x' },
  'livro-sumario': { Aba: '.tabs button:not([aria-selected=true])', 'Aba ativa': '.tabs [aria-selected=true]', 'Botão Biblioteca': '#side .pill', 'Seta de virar página': '.turn', 'Botão flutuante': '.fab', 'Campo de página': '.pn input' },
  'livro-opcoes': { Segmento: '.pop .seg button:not([aria-pressed=true])', 'Segmento ativo': '.pop .seg [aria-pressed=true]' },
  'anotacao-existente': { 'Botão do balão': '.sel .ib:not([aria-pressed=true])', 'Botão do balão pressionado': '.sel .ib[aria-pressed=true]', 'Campo da nota': '.sel textarea' },
}
const LOOK = ['color', 'backgroundColor', 'borderTopColor', 'boxShadow', 'opacity', 'transform', 'outlineStyle', 'outlineWidth', 'outlineColor', 'outlineOffset', 'fontWeight']
const FORCED = { hover: ['hover'], foco: ['focus', 'focus-visible', 'focus-within'], pressionado: ['hover', 'active'] }

async function lookOf(page, selector) {
  const look = {}
  for (const theme of ['dark', 'light']) {
    look[theme] = await page.evaluate(`(()=>{app.dataset.theme='${theme}';const s=getComputedStyle(document.querySelector(${JSON.stringify(selector)}));return Object.fromEntries(${JSON.stringify(LOOK)}.map(p=>[p,s[p]]))})()`)
  }
  return look
}

async function interactionOf(page, target) {
  const { hover, read, focus } = typeof target === 'string' ? { hover: target, read: target } : target
  const { root } = await page.send('DOM.getDocument')
  const { nodeId } = await page.send('DOM.querySelector', { nodeId: root.nodeId, selector: hover })
  if (!nodeId) throw Error(`sem ${hover}`)
  const looks = { normal: await lookOf(page, read) }
  for (const [name, forced] of Object.entries(FORCED)) {
    const forcedPseudoClasses = name === 'foco' && focus ? focus : forced
    await page.send('CSS.forcePseudoState', { nodeId, forcedPseudoClasses })
    looks[name] = await lookOf(page, read)
  }
  await page.send('CSS.forcePseudoState', { nodeId, forcedPseudoClasses: [] })
  return { selector: read, looks }
}

async function interactions(page) {
  const found = {}
  for (const [id, targets] of Object.entries(INTERACTIVE)) {
    await page.evaluate(stateOf(id).js)
    for (const [name, target] of Object.entries(targets)) found[name] = await interactionOf(page, target)
  }
  return found
}

async function capture(page, folder, id, theme, suffix = '', script = js => js) {
  const { js, root } = stateOf(id)
  await page.evaluate(`app.dataset.theme='${theme}';${script(js)}`)
  await page.wait(60)
  // A menu is captured with its surroundings, not the whole window.
  const clip = await page.evaluate(`(()=>{const a=app.getBoundingClientRect(),b=document.querySelector('${root}').getBoundingClientRect(),m=${/pop|toast/.test(root) ? 90 : 9999};const x=Math.max(a.left,b.left-m),y=Math.max(a.top,b.top-m);return{x,y,width:Math.min(a.right,b.right+m)-x,height:Math.min(a.bottom,innerHeight,b.bottom+m)-y,scale:1}})()`)
  const { data } = await page.send('Page.captureScreenshot', { format: 'webp', quality: 100, clip })
  writeFileSync(`${folder}/${id}${suffix}.webp`, Buffer.from(data, 'base64'))
}

async function screens(page, folder) {
  const trees = {}, used = new Set()
  for (const { id, js, root } of STATES) {
    await page.evaluate(`app.dataset.theme='dark';${js}`)
    await page.wait(40)
    trees[id] = await page.evaluate(`readTree(${JSON.stringify(root)})`)
    for (const i of await page.evaluate('usedRules()')) used.add(i)
    await capture(page, folder, id, 'dark')
    await capture(page, folder, id, 'light', '-claro')
  }
  return { trees, used: [...used].sort((a, b) => a - b) }
}

async function widths(page, folder) {
  const found = {}
  for (const width of WIDTHS) {
    await page.resize(width, 978)
    await page.wait(250)
    for (const [id, selectors] of Object.entries(PROBES)) {
      await page.evaluate(narrow(id, width))
      await page.wait(30)
      const boxes = await page.evaluate(`probe(${JSON.stringify(selectors)})`)
      selectors.forEach((q, i) => ((found[id] ??= {})[q] ??= {})[width] = boxes[i])
    }
    if (width === 560) for (const id of NARROW) await capture(page, folder, id, 'dark', '-estreito', withoutSidebar)
    if (width === 560) await capture(page, folder, 'biblioteca', 'dark', '-estreito-sidebar')
  }
  await page.resize(1440, 978)
  await page.wait(250)
  return found
}
// Below 861px the reference starts without the sidebar, as when it is opened there.
const withoutSidebar = js => js.replaceAll("app.classList.remove('noside')", "app.classList.add('noside')")
const narrow = (id, width) => width <= 888 ? withoutSidebar(stateOf(id).js) : stateOf(id).js

async function drawnFonts(page) {
  const found = {}
  for (const [id, q] of [['biblioteca', '.lt h1'], ['biblioteca', '.row .grow'], ['biblioteca', '#side .sh b'], ['livro-sumario', '.flow p'], ['documento', '.sheet h1']]) {
    await page.evaluate(stateOf(id).js)
    const { root } = await page.send('DOM.getDocument')
    const { nodeId } = await page.send('DOM.querySelector', { nodeId: root.nodeId, selector: q })
    let fonts = []
    for (let i = 0; i < 20 && !fonts.length; i++) { // empty until the page is painted
      await page.wait(50)
      fonts = (await page.send('CSS.getPlatformFontsForNode', { nodeId })).fonts
    }
    found[q] = fonts.map(f => `${f.familyName}${f.isCustomFont ? ' (embutida)' : ''}`).join(', ')
  }
  return found
}

function emptied(folder) {
  mkdirSync(folder, { recursive: true })
  for (const file of readdirSync(folder)) if (/\.(png|webp)$/.test(file)) unlinkSync(`${folder}/${file}`)
  return folder
}

export async function collect(page, screensFolder) {
  const folder = emptied(screensFolder)
  await page.evaluate(`(${installReader})();freeze(true)`)
  const { trees, used } = await screens(page, folder)
  const rules = await page.evaluate('allRules()')
  const vars = { dark: await page.evaluate("themeVars('dark')"), light: await page.evaluate("themeVars('light')") }
  const bundle = await page.evaluate('bundle()')
  const fonts = await drawnFonts(page)
  const states = await interactions(page)
  return { trees, used, rules, vars, bundle, fonts, states, widths: await widths(page, folder) }
}
