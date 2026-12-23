// Every state of the reference worth a spec: how to reach it and what to read.
// `root` limits the tree to the part that is new in that state.
const reset = `clearF();closeInfo();closePop();S.layout='grid';S.sort='Recentes';S.scope='Tudo';S.pg='pp';S.rs=18;S.zoom=1;app.classList.remove('noside');document.querySelector('.toast')?.remove();ACT.lib();`
const book = tab => `${reset}go('dom');S.tab='${tab}';sideDoc();`
const press = (q, before = '') => `${reset}${before}openPop($('${q}'));`

export const STATES = [
  { id: 'biblioteca', name: 'Biblioteca em grade', js: reset, root: '#app' },
  { id: 'biblioteca-lista', name: 'Biblioteca em lista', js: `${reset}S.layout='list';results();`, root: '#res' },
  { id: 'biblioteca-filtrada', name: 'Biblioteca filtrada', js: `${reset}S.flt.s=['Sistemas distribuídos'];render();`, root: '#main' },
  { id: 'biblioteca-dois-valores', name: 'Filtro com dois valores', js: `${reset}S.flt.a=['Machado de Assis','Jules Verne'];render();`, root: '#filters' },
  { id: 'biblioteca-vazia', name: 'Pesquisa sem resultado', js: `${reset}S.q='xyz';render();`, root: '#main' },
  { id: 'biblioteca-projeto', name: 'Projeto selecionado na sidebar', js: `${reset}S.flt.p=['Faculdade'];render();`, root: '#side' },
  { id: 'biblioteca-sem-sidebar', name: 'Biblioteca com a sidebar oculta', js: `${reset}app.classList.add('noside');lib();`, root: '.lt' },
  { id: 'menu-campo', name: 'Menu do campo de pesquisa', js: press('[data-v=scope]'), root: '.pop' },
  { id: 'menu-autor', name: 'Menu de filtro (Autor)', js: press('.fbtn[data-v=a]'), root: '.pop' },
  { id: 'menu-data', name: 'Menu de filtro (Data)', js: press('.fbtn[data-v=d]'), root: '.pop' },
  { id: 'menu-ordenar', name: 'Menu de ordenação', js: press('[data-v=sort]'), root: '.pop' },
  { id: 'menu-documento', name: 'Menu do documento', js: press('[data-v=card]'), root: '.pop' },
  { id: 'menu-fontes', name: 'Menu de fontes', js: press('[data-v=fonts]'), root: '.pop' },
  { id: 'menu-idioma', name: 'Menu de idioma', js: press('[data-v=lang]'), root: '.pop' },
  { id: 'menu-tema', name: 'Menu de tema', js: press('[data-v=theme]'), root: '.pop' },
  { id: 'aviso', name: 'Aviso (toast)', js: `${reset}toast('Trecho copiado');`, root: '.toast' },
  { id: 'informacoes-livro', name: 'Informações de um livro', js: `${reset}info('dom');`, root: '#over' },
  { id: 'informacoes-documento', name: 'Informações de um documento', js: `${reset}info('trab');`, root: '#over' },
  { id: 'informacoes-subtitulo', name: 'Informações de um livro com subtítulo', js: `${reset}info('moby');`, root: '.info .tx' },
  { id: 'livro-sumario', name: 'Livro com o sumário', js: book('toc'), root: '#app' },
  { id: 'livro-anotacoes', name: 'Livro com as anotações', js: book('ann'), root: '#side' },
  { id: 'livro-sem-anotacoes', name: 'Filtro de anotações sem resultado', js: `${book('ann')}$('#annq').value='xyz';sideBody('xyz');`, root: '#sb' },
  { id: 'livro-pagina-branca', name: 'Livro com a página branca', js: `${book('toc')}S.pg='pw';book($('#stage'));`, root: '.stage' },
  { id: 'livro-pagina-escura', name: 'Livro com a página escura', js: `${book('toc')}S.pg='pd';book($('#stage'));`, root: '.stage' },
  { id: 'livro-opcoes', name: 'Opções de leitura', js: `${book('toc')}openPop($('[data-v=aa]'));`, root: '.pop' },
  { id: 'anotacao-nova', name: 'Balão de anotação nova', js: `${book('ann')}{const p=$('.flow p');range=document.createRange();range.setStart(p.firstChild,0);range.setEnd(p.firstChild,40);actv=null;selPop(range.getClientRects()[0],null)}`, root: '.pop' },
  { id: 'anotacao-existente', name: 'Balão de anotação existente', js: `${book('ann')}{const m=$('mark[data-a=a2]');goEl(m);actv=NOTES.dom.find(a=>a.id==='a2');selPop(m.getClientRects()[0],actv)}`, root: '.pop' },
  { id: 'anotacao-tachada', name: 'Trecho tachado e trecho sublinhado', js: `${book('ann')}$('mark[data-a=a1]').className='st';goEl($('mark[data-a=a3]'));goEl($('mark[data-a=a1]'));`, root: '.stage' },
  { id: 'documento', name: 'Documento', js: `${reset}go('trab');`, root: '#app' },
  { id: 'menu-converter', name: 'Menu Converter', js: `${reset}go('trab');openPop($('[data-v=conv]'));`, root: '.pop' },
  { id: 'menu-mais', name: 'Menu Mais', js: `${reset}go('trab');openPop($('[data-v=more]'));`, root: '.pop' },
]

// Narrow windows: which states to capture and which elements to measure.
export const NARROW = ['biblioteca', 'biblioteca-lista', 'menu-autor', 'informacoes-livro', 'livro-sumario', 'livro-opcoes', 'anotacao-existente', 'documento']
export const WIDTHS = [1440, 1100, 900, 700, 560, 390]
export const PROBES = {
  biblioteca: ['#side', '.lib', '.lt h1', '.lt .pill', '.sline .search', '.filters', '.cont', '.cc', '.grid', '.card'],
  'biblioteca-lista': ['.list .card', '.list .card .clip', '.list .fmt'],
  'informacoes-livro': ['.info', '.info .art', '.info .tx', '.info dl'],
  'livro-sumario': ['#side', '.hb', '.hb .ti', '.cap', '.pn', '.hb .conv', '.book', '.flow', '.fab'],
  documento: ['.sheet', '.sheet h1'],
}
